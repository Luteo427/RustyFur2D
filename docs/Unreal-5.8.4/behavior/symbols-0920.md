# Записи 919001–920000

[По модулям](README.md) · [Предыдущий том](symbols-0919.md) · [Следующий том](symbols-0921.md)

<a id="sym-919001"></a>

## EncodeWorldTangentAndAnisotropy

Shaders/Private/DeferredShadingCommon.ush, строка 237 · function

```
float4 EncodeWorldTangentAndAnisotropy(float3 WorldTangent,float Anisotropy)
```

AST · строки 237–243

```
239 Возвращает float4( EncodeNormal(WorldTangent), Anisotropy * 0.5f + 0.5f )
```

<a id="sym-919002"></a>

## ComputeAngleFromRoughness

Shaders/Private/DeferredShadingCommon.ush, строка 245 · function

```
float ComputeAngleFromRoughness(float Roughness,const float Threshold=0.04f)
```

AST · строки 245–255

```
247 Ветка препроцессора — #if 1
248   Объявляет — float Angle = 3 * Square( Roughness );
249   Ветка препроцессора — #else
250     Объявляет — const float LogThreshold = log2( Threshold );
251     Объявляет — float Power = 0.5 / pow( Roughness, 4 ) - 0.5;
252     Объявляет — float Angle = acos( exp2( LogThreshold / Power ) );
254 Возвращает Angle
```

<a id="sym-919003"></a>

## ComputeRoughnessFromAngle

Shaders/Private/DeferredShadingCommon.ush, строка 257 · function

```
float ComputeRoughnessFromAngle(float Angle,const float Threshold=0.04f)
```

AST · строки 257–267

```
259 Ветка препроцессора — #if 1
260   Объявляет — float Roughness = sqrt( 0.33333 * Angle );
261   Ветка препроцессора — #else
262     Объявляет — const float LogThreshold = log2( Threshold );
263     Объявляет — float Power = LogThreshold / log2( cos( Angle ) );
264     Объявляет — float Roughness = sqrt( sqrt( 2 / (Power * 4 + 2) ) );
266 Возвращает Roughness
```

<a id="sym-919004"></a>

## AddAngleToRoughness

Shaders/Private/DeferredShadingCommon.ush, строка 269 · function

```
float AddAngleToRoughness(float Angle,float Roughness)
```

AST · строки 269–272

```
271 Возвращает saturate( sqrt( Square( Roughness ) + 0.33333 * Angle ) )
```

<a id="sym-919005"></a>

## Encode71

Shaders/Private/DeferredShadingCommon.ush, строка 277 · function

```
float Encode71(float Scalar,uint Mask)
```

AST · строки 277–282

```
279 Возвращает 127.0f / 255.0f * saturate(Scalar) + 128.0f / 255.0f * Mask
```

<a id="sym-919006"></a>

## Decode71

Shaders/Private/DeferredShadingCommon.ush, строка 288 · function

```
float Decode71(float Scalar,out uint Mask)
```

AST · строки 288–293

```
290 Записывает в Mask значение (uint)(Scalar > 0.5f)
292 Возвращает (Scalar - 0.5f * Mask) * 2.0f
```

<a id="sym-919007"></a>

## EncodeShadingModelIdAndSelectiveOutputMask

Shaders/Private/DeferredShadingCommon.ush, строка 295 · function

```
float EncodeShadingModelIdAndSelectiveOutputMask(uint ShadingModelId,uint SelectiveOutputMask)
```

AST · строки 295–299

```
297 Объявляет — uint Value = (ShadingModelId & SHADINGMODELID_MASK) | SelectiveOutputMask;
298 Возвращает (float)Value / (float)0xFF
```

<a id="sym-919008"></a>

## DecodeShadingModelId

Shaders/Private/DeferredShadingCommon.ush, строка 301 · function

```
uint DecodeShadingModelId(float InPackedChannel)
```

AST · строки 301–304

```
303 Возвращает ((uint)round(InPackedChannel * (float)0xFF)) & SHADINGMODELID_MASK
```

<a id="sym-919009"></a>

## DecodeSelectiveOutputMask

Shaders/Private/DeferredShadingCommon.ush, строка 306 · function

```
uint DecodeSelectiveOutputMask(float InPackedChannel)
```

AST · строки 306–309

```
308 Возвращает ((uint)round(InPackedChannel * (float)0xFF)) & ~SHADINGMODELID_MASK
```

<a id="sym-919010"></a>

## IsEyeModel

Shaders/Private/DeferredShadingCommon.ush, строка 311 · function

```
bool IsEyeModel(int ShadingModel)
```

AST · строки 311–318

```
313 Ветка препроцессора — #if FORCE_SIMPLE_SHADING || SUBSTRATE_FASTPATH
314   Возвращает false
315   Ветка препроцессора — #else
316     Возвращает ShadingModel == SHADINGMODELID_EYE
```

<a id="sym-919011"></a>

## IsSubsurfaceModel

Shaders/Private/DeferredShadingCommon.ush, строка 320 · function

```
bool IsSubsurfaceModel(int ShadingModel)
```

AST · строки 320–333

```
322 Ветка препроцессора — #if FORCE_SIMPLE_SHADING || SUBSTRATE_FASTPATH
323   Возвращает false
324   Ветка препроцессора — #else
325     Возвращает ShadingModel == SHADINGMODELID_SUBSURFACE || ShadingModel == SHADINGMODELID_PREINTEGRATED_SKIN || ShadingModel == SHADINGMODELID_SUBSURFACE_PROFILE || ShadingModel == SHADINGMODELID_TWOSIDED_FOLIAGE || ShadingModel == SHADINGMODELID_HAIR || ShadingModel == SHADINGMODELID_EYE || ShadingModel == SHADINGMODELID_SUBSTRATE_TOON
```

<a id="sym-919012"></a>

## UseSubsurfaceProfile

Shaders/Private/DeferredShadingCommon.ush, строка 335 · function

```
bool UseSubsurfaceProfile(int ShadingModel)
```

AST · строки 335–343

```
337 Ветка препроцессора — #if FORCE_SIMPLE_SHADING || SUBSTRATE_FASTPATH
338   Возвращает false
339   Ветка препроцессора — #else
340     Возвращает ShadingModel == SHADINGMODELID_SUBSURFACE_PROFILE || ShadingModel == SHADINGMODELID_EYE
```

<a id="sym-919013"></a>

## HasCustomGBufferData

Shaders/Private/DeferredShadingCommon.ush, строка 345 · function

```
bool HasCustomGBufferData(int ShadingModelID)
```

AST · строки 345–360

```
347 Ветка препроцессора — #if FORCE_SIMPLE_SHADING || SUBSTRATE_FASTPATH
348   Возвращает false
349   Ветка препроцессора — #else
350     Возвращает ShadingModelID == SHADINGMODELID_SUBSURFACE || ShadingModelID == SHADINGMODELID_PREINTEGRATED_SKIN || ShadingModelID == SHADINGMODELID_CLEAR_COAT || ShadingModelID == SHADINGMODELID_SUBSURFACE_PROFILE || ShadingModelID == SHADINGMODELID_TWOSIDED_FOLIAGE || ShadingModelID == SHADINGMODELID_HAIR || ShadingModelID == SHADINGMODELID_CLOTH || ShadingModelID == SHADINGMODELID_EYE || ShadingModelID == SHADINGMODELID_SUBSTRATE_TOON
```

<a id="sym-919014"></a>

## HasAnisotropy

Shaders/Private/DeferredShadingCommon.ush, строка 362 · function

```
bool HasAnisotropy(int SelectiveOutputMask)
```

AST · строки 362–365

```
364 Возвращает (SelectiveOutputMask & HAS_ANISOTROPY_MASK) != 0
```

<a id="sym-919015"></a>

## LegacyShadingModelSupportsAnisotropy

Shaders/Private/DeferredShadingCommon.ush, строка 370 · function

```
bool LegacyShadingModelSupportsAnisotropy(uint ShadingModelID)
```

AST · строки 370–376

```
373 Возвращает ShadingModelID == SHADINGMODELID_DEFAULT_LIT || ShadingModelID == SHADINGMODELID_CLEAR_COAT || ShadingModelID == SHADINGMODELID_SUBSTRATE_TOON
```

<a id="sym-919016"></a>

## CastContactShadow

Shaders/Private/DeferredShadingCommon.ush, строка 441 · function

```
bool CastContactShadow(FGBufferData GBufferData)
```

AST · строки 441–448

```
443 Объявляет — uint PackedAlpha = (uint)(GBufferData.PerObjectGBufferData * 3.999f);
444 Объявляет — bool bCastContactShadowBit = PackedAlpha & 1;
446 Объявляет — bool bShadingModelCastContactShadows = (GBufferData.ShadingModelID != SHADINGMODELID_EYE);
447 Возвращает bCastContactShadowBit && bShadingModelCastContactShadows
```

<a id="sym-919017"></a>

## HasDynamicIndirectShadowCasterRepresentation

Shaders/Private/DeferredShadingCommon.ush, строка 450 · function

```
bool HasDynamicIndirectShadowCasterRepresentation(FGBufferData GBufferData)
```

AST · строки 450–454

```
452 Объявляет — uint PackedAlpha = (uint)(GBufferData.PerObjectGBufferData * 3.999f);
453 Возвращает (PackedAlpha & 2) != 0
```

<a id="sym-919018"></a>

## IsFirstPerson

Shaders/Private/DeferredShadingCommon.ush, строка 456 · function

```
bool IsFirstPerson(FGBufferData GBufferData)
```

AST · строки 456–463

```
458 Ветка препроцессора — #if !ALLOW_STATIC_LIGHTING
459   Возвращает (GBufferData.SelectiveOutputMask & IS_FIRST_PERSON_MASK) != 0
460   Ветка препроцессора — #else
461     Возвращает false
```

<a id="sym-919019"></a>

## HasPrecShadowMask

Shaders/Private/DeferredShadingCommon.ush, строка 465 · function

```
bool HasPrecShadowMask(FGBufferData GBufferData)
```

AST · строки 465–472

```
467 Ветка препроцессора — #if ALLOW_STATIC_LIGHTING
468   Возвращает !(GBufferData.SelectiveOutputMask & SKIP_PRECSHADOW_MASK)
469   Ветка препроцессора — #else
470     Возвращает false
```

<a id="sym-919020"></a>

## HasZeroPrecShadowMask

Shaders/Private/DeferredShadingCommon.ush, строка 474 · function

```
bool HasZeroPrecShadowMask(FGBufferData GBufferData)
```

AST · строки 474–481

```
476 Ветка препроцессора — #if ALLOW_STATIC_LIGHTING
477   Возвращает GBufferData.SelectiveOutputMask & ZERO_PRECSHADOW_MASK
478   Ветка препроцессора — #else
479     Возвращает false
```

<a id="sym-919021"></a>

## CheckerFromPixelPos

Shaders/Private/DeferredShadingCommon.ush, строка 486 · function

```
bool CheckerFromPixelPos(uint2 PixelPos)
```

AST · строки 486–497

```
490 Объявляет — uint TemporalAASampleIndex = uint(View.TemporalAAParams.x);
492 Ветка препроцессора — #if FEATURE_LEVEL >= FEATURE_LEVEL_SM4
493   Возвращает (PixelPos.x + PixelPos.y + TemporalAASampleIndex) % 2
494   Ветка препроцессора — #else
495     Возвращает (uint)(fmod(PixelPos.x + PixelPos.y + TemporalAASampleIndex, 2)) != 0
```

<a id="sym-919022"></a>

## CheckerFromSceneColorUV

Shaders/Private/DeferredShadingCommon.ush, строка 502 · function

```
bool CheckerFromSceneColorUV(float2 UVSceneColor)
```

AST · строки 502–508

```
505 Объявляет — uint2 PixelPos = uint2(UVSceneColor * View.BufferSizeAndInvSize.xy);
507 Возвращает CheckerFromPixelPos(PixelPos)
```

<a id="sym-919023"></a>

## SetGBufferForUnlit

Shaders/Private/DeferredShadingCommon.ush, строка 526 · function

```
void SetGBufferForUnlit(out float4 OutGBufferB)
```

AST · строки 526–530

```
528 Записывает в OutGBufferB значение 0
529 Записывает в OutGBufferB.a значение EncodeShadingModelIdAndSelectiveOutputMask(SHADINGMODELID_UNLIT, 0)
```

<a id="sym-919024"></a>

## ComputeIndirectLightingSampleE

Shaders/Private/DeferredShadingCommon.ush, строка 534 · function

```
float4 ComputeIndirectLightingSampleE(uint2 TracingPixelCoord,uint TracingRayIndex,uint TracingRayCount)
```

AST · строки 534–543

```
537 Объявляет — uint2 Seed0 = Rand3DPCG16(int3(TracingPixelCoord, View.StateFrameIndexMod8)).xy;
538 Объявляет — uint2 Seed1 = Rand3DPCG16(int3(TracingPixelCoord + 17, View.StateFrameIndexMod8)).xy;
540 Возвращает float4( Hammersley16(TracingRayIndex, TracingRayCount, Seed0), Hammersley16(TracingRayIndex, TracingRayCount, Seed1))
```

<a id="sym-919025"></a>

## MobileEncodeIdAndColorChannel

Shaders/Private/DeferredShadingCommon.ush, строка 553 · function

```
float MobileEncodeIdAndColorChannel(uint Id,float Color,bool b10Bits)
```

AST · строки 553–565

```
555 Если (b10Bits)
557   Объявляет — uint ColorValue = (uint)round(clamp(Color, 0.0, 1.0) * 63.0) << 4;
558   Возвращает (float)(ColorValue | (Id & 0x0F)) / 1023.0
560 Иначе
562   Объявляет — uint ColorValue = (uint)round(clamp(Color, 0.0, 1.0) * 31.0) << 3;
563   Возвращает (float)(ColorValue | (Id & 0x07)) / 255.0
```

<a id="sym-919026"></a>

## MobileDecodeId

Shaders/Private/DeferredShadingCommon.ush, строка 567 · function

```
uint MobileDecodeId(float InPackedChannel,bool b10Bits)
```

AST · строки 567–577

```
569 Если (b10Bits)
571   Возвращает ((uint)round(InPackedChannel * 1023.0)) & 0x0F
573 Иначе
575   Возвращает ((uint)round(InPackedChannel * 255.0)) & 0x07
```

<a id="sym-919027"></a>

## MobileDecodeColorChannel

Shaders/Private/DeferredShadingCommon.ush, строка 579 · function

```
float MobileDecodeColorChannel(float InPackedChannel,bool b10Bits)
```

AST · строки 579–589

```
581 Если (b10Bits)
583   Возвращает ((uint)(InPackedChannel * 1023.0) >> 4) / 63.0
585 Иначе
587   Возвращает ((uint)(InPackedChannel * 255.0) >> 3) / 31.0
```

<a id="sym-919028"></a>

## MobileEncodeGBuffer

Shaders/Private/DeferredShadingCommon.ush, строка 592 · function

```
void MobileEncodeGBuffer(FGBufferData GBuffer,out half4 OutGBufferA,out half4 OutGBufferB,out half4 OutGBufferC,out half4 OutGBufferD)
```

AST · строки 592–715

```
600 Если (GBuffer.ShadingModelID == SHADINGMODELID_UNLIT)
602   Записывает в OutGBufferA значение 0
603   Записывает в OutGBufferB значение 0
604   Записывает в OutGBufferC значение 0
605   Записывает в OutGBufferD значение 0
607 Иначе
609   Ветка препроцессора — #if MOBILE_EXTENDED_GBUFFER && !ALLOW_STATIC_LIGHTING
610     Записывает в OutGBufferA.rgb значение EncodeNormal(GBuffer.WorldNormal)
611     Ветка препроцессора — #else
612       Записывает в OutGBufferA.rg значение UnitVectorToOctahedron(normalize(GBuffer.WorldNormal)) * 0.5 + 0.5
613       Ветка препроцессора — #if ALLOW_STATIC_LIGHTING
614         Записывает в OutGBufferA.b значение EncodeIndirectIrradiance(GBuffer.IndirectIrradiance)
615         Ветка препроцессора — #else
616           Записывает в OutGBufferA.b значение 1
619   Записывает в OutGBufferA.a значение GBuffer.PerObjectGBufferData
621   Записывает в OutGBufferB.r значение GBuffer.Metallic
622   Записывает в OutGBufferB.g значение GBuffer.Specular
624   Записывает в OutGBufferB.b значение max(0.015625, GBuffer.Roughness)
625   Записывает в OutGBufferB.a значение GBuffer.ShadingModelID / 255.0
627   Записывает в OutGBufferC.rgb значение EncodeBaseColor( GBuffer.BaseColor )
628   Ветка препроцессора — #if ALLOW_STATIC_LIGHTING
629     Записывает в OutGBufferC.a значение GBuffer.PrecomputedShadowFactors.x
630     Ветка препроцессора — #else
631       Записывает в OutGBufferC.a значение GBuffer.GBufferAO
633   Записывает в OutGBufferD значение GBuffer.CustomData
635   Ветка препроцессора — #if MOBILE_SHADINGMODEL_SUPPORT
636     Ветка препроцессора — #if MOBILE_EXTENDED_GBUFFER
637       Если (GBuffer.ShadingModelID == SHADINGMODELID_EYE)
640         Записывает в OutGBufferD.x значение MobileEncodeIdAndColorChannel(GBuffer.CustomData.x, GBuffer.Curvature, false)
642       Ветка препроцессора — #else
643         Если (GBuffer.ShadingModelID == SHADINGMODELID_SUBSURFACE || GBuffer.ShadingModelID == SHADINGMODELID_PREINTEGRATED_SKIN)
647           Записывает в OutGBufferA.b значение MobileEncodeIdAndColorChannel(GBuffer.ShadingModelID, GBuffer.CustomData.a, true)
648           Записывает в OutGBufferB.a значение GBuffer.CustomData.r
649           Записывает в OutGBufferC.a значение GBuffer.CustomData.g
650           Записывает в OutGBufferB.r значение GBuffer.CustomData.b
652         Иначе
652           Если (GBuffer.ShadingModelID == SHADINGMODELID_CLEAR_COAT)
655             Записывает в OutGBufferA.b значение MobileEncodeIdAndColorChannel(GBuffer.ShadingModelID, 0, true)
656             Записывает в OutGBufferB.a значение GBuffer.CustomData.x
657             Записывает в OutGBufferC.a значение GBuffer.CustomData.y
659           Иначе
659             Если (GBuffer.ShadingModelID == SHADINGMODELID_SUBSURFACE_PROFILE)
662               Записывает в OutGBufferA.b значение MobileEncodeIdAndColorChannel(GBuffer.ShadingModelID, GBuffer.CustomData.a, true)
663               Записывает в OutGBufferB.a значение GBuffer.CustomData.r
664               Записывает в OutGBufferC.a значение GBuffer.Curvature
666             Иначе
666               Если (GBuffer.ShadingModelID == SHADINGMODELID_HAIR)
669                 Записывает в OutGBufferA.b значение MobileEncodeIdAndColorChannel(GBuffer.ShadingModelID, GBuffer.CustomData.z, true)
670                 Записывает в OutGBufferB.a значение GBuffer.CustomData.x
671                 Записывает в OutGBufferC.a значение GBuffer.CustomData.y
673               Иначе
673                 Если (GBuffer.ShadingModelID == SHADINGMODELID_TWOSIDED_FOLIAGE)
676                   Записывает в OutGBufferA.b значение MobileEncodeIdAndColorChannel(GBuffer.ShadingModelID, 0, true)
677                   Записывает в OutGBufferB.a значение GBuffer.CustomData.r
678                   Записывает в OutGBufferC.a значение GBuffer.CustomData.g
679                   Записывает в OutGBufferB.r значение GBuffer.CustomData.b
681                 Иначе
681                   Если (GBuffer.ShadingModelID == SHADINGMODELID_CLOTH)
684                     Записывает в OutGBufferA.b значение MobileEncodeIdAndColorChannel(GBuffer.ShadingModelID, GBuffer.CustomData.a, true)
685                     Записывает в OutGBufferB.a значение GBuffer.CustomData.r
686                     Записывает в OutGBufferC.a значение GBuffer.CustomData.g
687                     Записывает в OutGBufferB.r значение GBuffer.CustomData.b
689                   Иначе
689                     Если (GBuffer.ShadingModelID == SHADINGMODELID_EYE)
692                       Записывает в OutGBufferA.b значение MobileEncodeIdAndColorChannel(GBuffer.ShadingModelID, GBuffer.CustomData.w, true)
694                       Записывает в OutGBufferB.a значение MobileEncodeIdAndColorChannel(GBuffer.CustomData.x, GBuffer.Curvature, false)
695                       Записывает в OutGBufferC.a значение GBuffer.CustomData.y
696                       Записывает в OutGBufferB.g значение GBuffer.CustomData.z
698                     Иначе
698                       Если (GBuffer.ShadingModelID == SHADINGMODELID_SUBSTRATE_TOON)
701                         Записывает в OutGBufferC.a значение GBuffer.CustomData.a
704                         Записывает в OutGBufferA.b значение MobileEncodeIdAndColorChannel(GBuffer.ShadingModelID, 0, true)
707                       Иначе
710                         Записывает в OutGBufferA.b значение MobileEncodeIdAndColorChannel(GBuffer.ShadingModelID, 0, true)
```

<a id="sym-919029"></a>

## MobileDecodeGBuffer

Shaders/Private/DeferredShadingCommon.ush, строка 717 · function

```
FGBufferData MobileDecodeGBuffer(half4 InGBufferA,half4 InGBufferB,half4 InGBufferC,half4 InGBufferD)
```

AST · строки 717–860

```
719 Объявляет — FGBufferData GBuffer = (FGBufferData)0;
721 Ветка препроцессора — #if MOBILE_EXTENDED_GBUFFER && !ALLOW_STATIC_LIGHTING
722   Записывает в GBuffer.WorldNormal значение normalize(DecodeNormal(InGBufferA.rgb))
723   Ветка препроцессора — #else
724     Записывает в GBuffer.WorldNormal значение OctahedronToUnitVector(InGBufferA.rg * 2.0 - 1.0)
725     Ветка препроцессора — #if ALLOW_STATIC_LIGHTING
726       Записывает в GBuffer.IndirectIrradiance значение DecodeIndirectIrradiance(InGBufferA.b)
727       Ветка препроцессора — #else
728         Записывает в GBuffer.IndirectIrradiance значение 1
731 Записывает в GBuffer.PerObjectGBufferData значение InGBufferA.a
733 Записывает в GBuffer.Metallic значение InGBufferB.r
734 Записывает в GBuffer.Specular значение InGBufferB.g
735 Записывает в GBuffer.Roughness значение InGBufferB.b
739 Записывает в GBuffer.ShadingModelID значение MOBILE_SHADINGMODEL_SUPPORT ? (uint)round(InGBufferB.a * 255.0f) : SHADINGMODELID_DEFAULT_LIT
740 Записывает в GBuffer.SelectiveOutputMask значение 0
741 Записывает в GBuffer.BaseColor значение DecodeBaseColor(InGBufferC.rgb)
742 Ветка препроцессора — #if ALLOW_STATIC_LIGHTING
743   Записывает в GBuffer.GBufferAO значение 1
744   Записывает в GBuffer.PrecomputedShadowFactors значение half4(InGBufferC.a, 1, 1, 1)
745   Ветка препроцессора — #else
746     Записывает в GBuffer.GBufferAO значение InGBufferC.a
747     Записывает в GBuffer.PrecomputedShadowFactors значение 1.0
750 Записывает в GBuffer.StoredBaseColor значение GBuffer.BaseColor
751 Записывает в GBuffer.StoredMetallic значение GBuffer.Metallic
752 Записывает в GBuffer.StoredSpecular значение GBuffer.Specular
754 Ветка препроцессора — #if MOBILE_SHADINGMODEL_SUPPORT
755   Ветка препроцессора — #if MOBILE_EXTENDED_GBUFFER
756     Записывает в GBuffer.CustomData значение HasCustomGBufferData(GBuffer.ShadingModelID) ? InGBufferD : 0
757     Если (GBuffer.ShadingModelID == SHADINGMODELID_EYE)
759       Записывает в GBuffer.Curvature значение MobileDecodeColorChannel(InGBufferD.x, false)
761     Ветка препроцессора — #else
762       Записывает в GBuffer.ShadingModelID значение MobileDecodeId(InGBufferA.b, true)
764       Если (GBuffer.ShadingModelID == SHADINGMODELID_SUBSURFACE || GBuffer.ShadingModelID == SHADINGMODELID_PREINTEGRATED_SKIN)
767         Записывает в GBuffer.CustomData.a значение MobileDecodeColorChannel(InGBufferA.b, true)
768         Записывает в GBuffer.CustomData.r значение InGBufferB.a
769         Записывает в GBuffer.CustomData.g значение InGBufferC.a
770         Записывает в GBuffer.CustomData.b значение InGBufferB.r
771         Записывает в GBuffer.GBufferAO значение 1
772         Записывает в GBuffer.Metallic значение 0
774       Иначе
774         Если (GBuffer.ShadingModelID == SHADINGMODELID_CLEAR_COAT)
776           Записывает в GBuffer.CustomData.x значение InGBufferB.a
777           Записывает в GBuffer.CustomData.y значение InGBufferC.a
778           Записывает в GBuffer.GBufferAO значение 1
780         Иначе
780           Если (GBuffer.ShadingModelID == SHADINGMODELID_SUBSURFACE_PROFILE)
782             Записывает в GBuffer.CustomData.a значение MobileDecodeColorChannel(InGBufferA.b, true)
783             Записывает в GBuffer.CustomData.r значение InGBufferB.a
784             Записывает в GBuffer.Curvature значение InGBufferC.a
785             Записывает в GBuffer.GBufferAO значение 1
787           Иначе
787             Если (GBuffer.ShadingModelID == SHADINGMODELID_HAIR)
789               Записывает в GBuffer.CustomData.z значение MobileDecodeColorChannel(InGBufferA.b, true)
790               Записывает в GBuffer.CustomData.x значение InGBufferB.a
791               Записывает в GBuffer.CustomData.y значение InGBufferC.a
792               Записывает в GBuffer.GBufferAO значение 1
794             Иначе
794               Если (GBuffer.ShadingModelID == SHADINGMODELID_TWOSIDED_FOLIAGE)
796                 Записывает в GBuffer.CustomData.r значение InGBufferB.a
797                 Записывает в GBuffer.CustomData.g значение InGBufferC.a
798                 Записывает в GBuffer.CustomData.b значение InGBufferB.r
799                 Записывает в GBuffer.GBufferAO значение 1
800                 Записывает в GBuffer.Metallic значение 0
802               Иначе
802                 Если (GBuffer.ShadingModelID == SHADINGMODELID_CLOTH)
804                   Записывает в GBuffer.CustomData.a значение MobileDecodeColorChannel(InGBufferA.b, true)
805                   Записывает в GBuffer.CustomData.r значение InGBufferB.a
806                   Записывает в GBuffer.CustomData.g значение InGBufferC.a
807                   Записывает в GBuffer.CustomData.b значение InGBufferB.r
808                   Записывает в GBuffer.GBufferAO значение 1
809                   Записывает в GBuffer.Metallic значение 0
811                 Иначе
811                   Если (GBuffer.ShadingModelID == SHADINGMODELID_EYE)
813                     Записывает в GBuffer.CustomData.w значение MobileDecodeColorChannel(InGBufferA.b, true)
814                     Записывает в GBuffer.CustomData.x значение MobileDecodeId(InGBufferB.a, false)
815                     Записывает в GBuffer.CustomData.y значение InGBufferC.a
816                     Записывает в GBuffer.CustomData.z значение InGBufferB.g
817                     Записывает в GBuffer.Curvature значение MobileDecodeColorChannel(InGBufferB.a, false)
819                     Записывает в GBuffer.GBufferAO значение 1
820                     Записывает в GBuffer.Specular значение 0.5f
822                   Иначе
822                     Если (GBuffer.ShadingModelID == SHADINGMODELID_SUBSTRATE_TOON)
825                       Записывает в GBuffer.CustomData.a значение InGBufferC.a
827                       Записывает в GBuffer.CustomData.rgb значение 0.0f.xxx
831                       Записывает в GBuffer.GBufferAO значение 1
835   Если (GBuffer.ShadingModelID == SHADINGMODELID_EYE)
837     Записывает в GBuffer.Metallic значение 0.0
838     Ветка препроцессора — #if IRIS_NORMAL
839       Записывает в GBuffer.Specular значение 0.25
846 Записывает в GBuffer.SpecularColor значение ComputeF0(GBuffer.Specular, GBuffer.BaseColor, GBuffer.Metallic)
847 Записывает в GBuffer.DiffuseColor значение GBuffer.BaseColor - GBuffer.BaseColor * GBuffer.Metallic
850 Ветка препроцессора — #if USE_DEVELOPMENT_SHADERS
854   Записывает в GBuffer.DiffuseColor значение GBuffer.DiffuseColor * View.DiffuseOverrideParameter.www + View.DiffuseOverrideParameter.xyz
855   Записывает в GBuffer.SpecularColor значение GBuffer.SpecularColor * View.SpecularOverrideParameter.w + View.SpecularOverrideParameter.xyz
859 Возвращает GBuffer
```

<a id="sym-919030"></a>

## MobileFetchGBuffer

Shaders/Private/DeferredShadingCommon.ush, строка 874 · function

```
void MobileFetchGBuffer(in float2 UV,out half4 GBufferA,out half4 GBufferB,out half4 GBufferC,out half4 GBufferD,out float SceneDepth)
```

AST · строки 874–917

```
876 Ветка препроцессора — #if (VULKAN_PROFILE && FRAMEBUFFER_FETCH_ACCESS)
877   Записывает в GBufferA значение VulkanSubpassFetch1()
878   Записывает в GBufferB значение VulkanSubpassFetch2()
879   Записывает в GBufferC значение VulkanSubpassFetch3()
880   Ветка препроцессора — #if MOBILE_EXTENDED_GBUFFER
881     Записывает в GBufferD значение VulkanSubpassFetch4()
882     Ветка препроцессора — #else
883       Записывает в GBufferD значение 0
885   Ветка препроцессора — #elif (METAL_ES3_1_PROFILE && !MAC && FRAMEBUFFER_FETCH_ACCESS)
886     Записывает в GBufferA значение SubpassFetchRGBA_1()
887     Записывает в GBufferB значение SubpassFetchRGBA_2()
888     Записывает в GBufferC значение SubpassFetchRGBA_3()
889     Ветка препроцессора — #if MOBILE_EXTENDED_GBUFFER
890       Записывает в GBufferD значение SubpassFetchRGBA_4()
891       Ветка препроцессора — #else
892         Записывает в GBufferD значение 0
894     Ветка препроцессора — #elif (USE_GLES_FBF_DEFERRED && FRAMEBUFFER_FETCH_ACCESS)
895       Записывает в GBufferA значение GLSubpassFetch1()
896       Записывает в GBufferB значение GLSubpassFetch2()
897       Записывает в GBufferC значение GLSubpassFetch3()
898       Записывает в GBufferD значение 0
899       Ветка препроцессора — #else
900         Записывает в GBufferA значение Texture2DSampleLevel(MobileSceneTextures.GBufferATexture, MobileSceneTextures.GBufferATextureSampler, UV, 0)
901         Записывает в GBufferB значение Texture2DSampleLevel(MobileSceneTextures.GBufferBTexture, MobileSceneTextures.GBufferBTextureSampler, UV, 0)
902         Записывает в GBufferC значение Texture2DSampleLevel(MobileSceneTextures.GBufferCTexture, MobileSceneTextures.GBufferCTextureSampler, UV, 0)
903         Ветка препроцессора — #if MOBILE_EXTENDED_GBUFFER
904           Записывает в GBufferD значение Texture2DSampleLevel(MobileSceneTextures.GBufferDTexture, MobileSceneTextures.GBufferDTextureSampler, UV, 0)
905           Ветка препроцессора — #else
906             Записывает в GBufferD значение 0
910 Ветка препроцессора — #if (FRAMEBUFFER_FETCH_ACCESS && VULKAN_PROFILE)
911   Записывает в SceneDepth значение ConvertFromDeviceZ(VulkanSubpassDepthFetch())
912   Ветка препроцессора — #elif (FRAMEBUFFER_FETCH_ACCESS && !MAC && (USE_SCENE_DEPTH_AUX || USE_GLES_FBF_DEFERRED))
913     Записывает в SceneDepth значение ConvertFromDeviceZ(DepthbufferFetchES2())
914     Ветка препроцессора — #else
915       Записывает в SceneDepth значение ConvertFromDeviceZ(MobileSceneTextures.SceneDepthTexture.SampleLevel(MobileSceneTextures.SceneDepthTextureSampler, UV, 0).r)
```

<a id="sym-919031"></a>

## MobileFetchAndDecodeGBuffer

Shaders/Private/DeferredShadingCommon.ush, строка 920 · function

```
FGBufferData MobileFetchAndDecodeGBuffer(in float2 UV,in float2 PixelPos,uint ViewId)
```

AST с фрагментами · строки 920–945

```
922 Объявляет — FGBufferData GBuffer = (FGBufferData)0;
923 Ветка препроцессора — #if MOBILE_DEFERRED_SHADING
924   Объявляет — float SceneDepth = 0;
925   Объявляет — half4 GBufferA = 0;
926   Объявляет — half4 GBufferB = 0;
927   Объявляет — half4 GBufferC = 0;
928   Объявляет — half4 GBufferD = 0;
929   Вызывает MobileFetchGBuffer(UV, GBufferA, GBufferB, GBufferC, GBufferD, SceneDepth)
930   Записывает в GBuffer значение MobileDecodeGBuffer(GBufferA, GBufferB, GBufferC, GBufferD)
931   Записывает в GBuffer.Depth значение SceneDepth
932   Ветка препроцессора — #else
933     Записывает в GBuffer.Depth значение CalcSceneDepth(UV)
935 Ветка препроцессора — #if MOBILE_MULTI_VIEW
936   Записывает в GBuffer.CustomDepth значение ConvertFromDeviceZ(MobileSceneTextures.CustomDepthTextureArray.Load(int4(PixelPos.xy, ViewId, 0)).r)
937   Записывает в GBuffer.CustomStencil значение MobileSceneTextures.CustomStencilTextureArray.Load(int4(PixelPos.xy, ViewId, 0))
937   Операция — STENCIL_COMPONENT_SWIZZLE
938   Ветка препроцессора — #else
939     Записывает в GBuffer.CustomDepth значение ConvertFromDeviceZ(MobileSceneTextures.CustomDepthTexture.Load(int3(PixelPos.xy, 0)).r)
940     Записывает в GBuffer.CustomStencil значение MobileSceneTextures.CustomStencilTexture.Load(int3(PixelPos.xy, 0))
940     Операция — STENCIL_COMPONENT_SWIZZLE
944 Возвращает GBuffer
```

<a id="sym-919032"></a>

## MobileFetchAndDecodeGBuffer

Shaders/Private/DeferredShadingCommon.ush, строка 947 · function

```
FGBufferData MobileFetchAndDecodeGBuffer(in float2 UV,in float2 PixelPos)
```

Возвращает результат MobileFetchAndDecodeGBuffer с аргументами UV, PixelPos, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 947–950

```
949 Возвращает MobileFetchAndDecodeGBuffer(UV, PixelPos, 0)
```

<a id="sym-919033"></a>

## GetGBufferData

Shaders/Private/DeferredShadingCommon.ush, строка 953 · function

```
FGBufferData GetGBufferData(float2 UV,bool bGetNormalizedNormal=true,bool bForceUnlitOrDefaultLit=false)
```

AST · строки 953–962

```
955 Объявляет — float2 PixelPos = trunc(UV * View.BufferSizeAndInvSize.xy * View.BufferToSceneTextureScale.xy);
956 Объявляет — FGBufferData GBuffer = MobileFetchAndDecodeGBuffer(UV, PixelPos);
957 Если (bGetNormalizedNormal)
959   Записывает в GBuffer.WorldNormal значение normalize(GBuffer.WorldNormal)
961 Возвращает GBuffer
```

<a id="sym-919034"></a>

## EncodeGBuffer

Shaders/Private/DeferredShadingCommon.ush, строка 968 · function

```
void EncodeGBuffer(FGBufferData GBuffer,out float4 OutGBufferA,out float4 OutGBufferB,out float4 OutGBufferC,out float4 OutGBufferD,out float4 OutGBufferE,out float4 OutGBufferVelocity,float QuantizationBias=0)
```

AST · строки 968–1033

```
979 Ветка препроцессора — #if SHADING_PATH_MOBILE
980   Вызывает MobileEncodeGBuffer(GBuffer, OutGBufferA, OutGBufferB, OutGBufferC, OutGBufferD)
981   Записывает в OutGBufferE значение 0
982   Записывает в OutGBufferVelocity значение 0
983   Ветка препроцессора — #else
984     Если (GBuffer.ShadingModelID == SHADINGMODELID_UNLIT)
986       Записывает в OutGBufferA значение 0
987       Вызывает SetGBufferForUnlit(OutGBufferB)
988       Записывает в OutGBufferC значение 0
989       Записывает в OutGBufferD значение 0
990       Записывает в OutGBufferE значение 0
992     Иначе
994       Ветка препроцессора — #if 1
995         Записывает в OutGBufferA.rgb значение EncodeNormal( GBuffer.WorldNormal )
996         Записывает в OutGBufferA.a значение GBuffer.PerObjectGBufferData
997         Ветка препроцессора — #else
998           Объявляет — float3 Normal = GBuffer.WorldNormal;
999           Объявляет — uint NormalFace = 0;
1000           Вызывает EncodeNormal( Normal, NormalFace )
1002           Записывает в OutGBufferA.rg значение Normal.xy
1003           Записывает в OutGBufferA.b значение 0
1004           Записывает в OutGBufferA.a значение GBuffer.PerObjectGBufferData
1007       Записывает в OutGBufferB.r значение GBuffer.Metallic
1008       Записывает в OutGBufferB.g значение GBuffer.Specular
1009       Записывает в OutGBufferB.b значение GBuffer.Roughness
1010       Записывает в OutGBufferB.a значение EncodeShadingModelIdAndSelectiveOutputMask(GBuffer.ShadingModelID, GBuffer.SelectiveOutputMask)
1012       Записывает в OutGBufferC.rgb значение EncodeBaseColor( GBuffer.BaseColor )
1014       Ветка препроцессора — #if GBUFFER_HAS_DIFFUSE_SAMPLE_OCCLUSION
1015         Записывает в OutGBufferC.a значение float(GBuffer.DiffuseIndirectSampleOcclusion) * (1.0f / 255.0f)
1016         Ветка препроцессора — #elif ALLOW_STATIC_LIGHTING
1018           Записывает в OutGBufferC.a значение EncodeIndirectIrradiance(GBuffer.IndirectIrradiance * GBuffer.GBufferAO) + QuantizationBias * (1.0 / 255.0)
1019           Ветка препроцессора — #else
1020             Записывает в OutGBufferC.a значение GBuffer.GBufferAO
1023       Записывает в OutGBufferD значение GBuffer.CustomData
1024       Записывает в OutGBufferE значение GBuffer.PrecomputedShadowFactors
1027     Ветка препроцессора — #if WRITES_VELOCITY_TO_GBUFFER
1028       Записывает в OutGBufferVelocity значение GBuffer.Velocity
1029       Ветка препроцессора — #else
1030         Записывает в OutGBufferVelocity значение 0
```

<a id="sym-919035"></a>

## AdjustBaseColorAndSpecularColorForSubsurfaceProfileLighting

Shaders/Private/DeferredShadingCommon.ush, строка 1038 · function

```
bool AdjustBaseColorAndSpecularColorForSubsurfaceProfileLighting(inout float3 BaseColor,inout float Specular,bool bChecker)
```

AST · строки 1038–1056

```
1040 Ветка препроцессора — #if SUBSURFACE_CHANNEL_MODE == 0
1043   Объявляет — const bool bCheckerboardRequired = View.bSubsurfacePostprocessEnabled > 0;
1044   Ветка препроцессора — #else
1045     Объявляет — const bool bCheckerboardRequired = View.bSubsurfacePostprocessEnabled > 0 && View.bCheckerboardSubsurfaceProfileRendering > 0 && ALLOW_SSS_MATERIAL_OVERRIDE && ALLOW_SSS_MATERIAL_CHECKERBOARD_OVERRIDE;
1046     Записывает в BaseColor значение (ALLOW_SSS_MATERIAL_OVERRIDE && View.bSubsurfacePostprocessEnabled) ? float3(1, 1, 1) : BaseColor
1048 Если (bCheckerboardRequired)
1052   Записывает в BaseColor значение bChecker
1053   Обновляет Specular операцией *= с !bChecker
1055 Возвращает bCheckerboardRequired
```

<a id="sym-919036"></a>

## AdjustBaseColorAndSpecularColorForSubsurfaceProfileLighting

Shaders/Private/DeferredShadingCommon.ush, строка 1057 · function

```
void AdjustBaseColorAndSpecularColorForSubsurfaceProfileLighting(inout float3 BaseColor,inout float3 SpecularColor,inout float Specular,bool bChecker)
```

AST · строки 1057–1071

```
1061 Ветка препроцессора — #if MATERIALBLENDING_TRANSLUCENT || !ALLOW_SSS_MATERIAL_OVERRIDE
1062   Завершает вызов без значения
1063   Ветка препроцессора — #else
1064     Объявляет — const bool bCheckerboardRequired = AdjustBaseColorAndSpecularColorForSubsurfaceProfileLighting(BaseColor, Specular, bChecker);
1065     Если (bCheckerboardRequired)
1068       Обновляет SpecularColor операцией *= с !bChecker
```

<a id="sym-919037"></a>

## DecodeGBufferData

Shaders/Private/DeferredShadingCommon.ush, строка 1076 · function

```
FGBufferData DecodeGBufferData(float4 InGBufferA,float4 InGBufferB,float4 InGBufferC,float4 InGBufferD,float4 InGBufferE,float4 InGBufferF,float4 InGBufferVelocity,float CustomNativeDepth,uint CustomStencil,float SceneDepth,bool bGetNormalizedNormal,bool bChecker)
```

AST с фрагментами · строки 1076–1186

```
1090 Объявляет — FGBufferData GBuffer;
1092 Записывает в GBuffer.WorldNormal значение DecodeNormal( InGBufferA.xyz )
1093 Если (bGetNormalizedNormal)
1095   Записывает в GBuffer.WorldNormal значение normalize(GBuffer.WorldNormal)
1098 Записывает в GBuffer.PerObjectGBufferData значение InGBufferA.a
1099 Записывает в GBuffer.Metallic значение InGBufferB.r
1100 Записывает в GBuffer.Specular значение InGBufferB.g
1101 Записывает в GBuffer.Roughness значение InGBufferB.b
1105 Записывает в GBuffer.ShadingModelID значение DecodeShadingModelId(InGBufferB.a)
1106 Записывает в GBuffer.SelectiveOutputMask значение DecodeSelectiveOutputMask(InGBufferB.a)
1108 Записывает в GBuffer.BaseColor значение DecodeBaseColor(InGBufferC.rgb)
1110 Ветка препроцессора — #if GBUFFER_HAS_DIFFUSE_SAMPLE_OCCLUSION
1111   Записывает в GBuffer.DiffuseIndirectSampleOcclusion значение 255 * InGBufferC.a
1112   Записывает в GBuffer.GBufferAO значение saturate(1.0 - float(countbits(GBuffer.DiffuseIndirectSampleOcclusion)) * rcp(float(INDIRECT_SAMPLE_COUNT)))
1113   Записывает в GBuffer.IndirectIrradiance значение 1
1114   Ветка препроцессора — #elif ALLOW_STATIC_LIGHTING
1115     Записывает в GBuffer.GBufferAO значение 1
1116     Записывает в GBuffer.DiffuseIndirectSampleOcclusion значение 0x0
1117     Записывает в GBuffer.IndirectIrradiance значение DecodeIndirectIrradiance(InGBufferC.a)
1118     Ветка препроцессора — #else
1119       Записывает в GBuffer.GBufferAO значение InGBufferC.a
1120       Записывает в GBuffer.DiffuseIndirectSampleOcclusion значение 0x0
1121       Записывает в GBuffer.IndirectIrradiance значение 1
1124 Записывает в GBuffer.CustomData значение HasCustomGBufferData(GBuffer.ShadingModelID) ? InGBufferD : 0
1127 Ветка препроцессора — #if ALLOW_STATIC_LIGHTING
1128   Записывает в GBuffer.PrecomputedShadowFactors значение HasPrecShadowMask(GBuffer) ? InGBufferE : (HasZeroPrecShadowMask(GBuffer) ? 0 : 1)
1129   Ветка препроцессора — #else
1130     Записывает в GBuffer.PrecomputedShadowFactors значение half(1.0f)
1132 Записывает в GBuffer.CustomDepth значение ConvertFromDeviceZ(CustomNativeDepth)
1133 Записывает в GBuffer.CustomStencil значение CustomStencil
1134 Записывает в GBuffer.Depth значение SceneDepth
1136 Записывает в GBuffer.StoredBaseColor значение GBuffer.BaseColor
1137 Записывает в GBuffer.StoredMetallic значение GBuffer.Metallic
1138 Записывает в GBuffer.StoredSpecular значение GBuffer.Specular
1140 Объявляет — FLATTEN if (IsEyeModel(GBuffer.ShadingModelID))
1143 Записывает в GBuffer.Metallic значение 0.0
1144 Ветка препроцессора — #if IRIS_NORMAL
1145   Записывает в GBuffer.Specular значение 0.25
1151 Записывает в GBuffer.SpecularColor значение ComputeF0(GBuffer.Specular, GBuffer.BaseColor, GBuffer.Metallic)
1153 Если (UseSubsurfaceProfile(GBuffer.ShadingModelID))
1155   Вызывает AdjustBaseColorAndSpecularColorForSubsurfaceProfileLighting(GBuffer.BaseColor, GBuffer.SpecularColor, GBuffer.Specular, bChecker)
1158 Записывает в GBuffer.DiffuseColor значение GBuffer.BaseColor - GBuffer.BaseColor * GBuffer.Metallic
1160 Ветка препроцессора — #if USE_DEVELOPMENT_SHADERS
1163   Записывает в GBuffer.DiffuseColor значение GBuffer.DiffuseColor * View.DiffuseOverrideParameter.www + View.DiffuseOverrideParameter.xyz
1164   Записывает в GBuffer.SpecularColor значение GBuffer.SpecularColor * View.SpecularOverrideParameter.w + View.SpecularOverrideParameter.xyz
1170 Объявляет — bool bHasAnisoProp = HasAnisotropy(GBuffer.SelectiveOutputMask);
1172 Записывает в GBuffer.WorldTangent значение bHasAnisoProp ? DecodeNormal(InGBufferF.rgb) : 0
1173 Записывает в GBuffer.Anisotropy значение bHasAnisoProp ? InGBufferF.a * 2.0f - 1.0f : 0
1175 Если (bGetNormalizedNormal && bHasAnisoProp)
1177   Записывает в GBuffer.WorldTangent значение normalize(GBuffer.WorldTangent)
1181 Записывает в GBuffer.Velocity значение !(GBuffer.SelectiveOutputMask & SKIP_VELOCITY_MASK) ? InGBufferVelocity : 0
1183 Записывает в GBuffer.NormalDistribution значение 0.0
1185 Возвращает GBuffer
```

<a id="sym-919038"></a>

## ExtractSubsurfaceColor

Shaders/Private/DeferredShadingCommon.ush, строка 1188 · function

```
float3 ExtractSubsurfaceColor(FGBufferData BufferData)
```

Возвращает результат Square с аргументами BufferData.CustomData.rgb. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1188–1191

```
1190 Возвращает Square(BufferData.CustomData.rgb)
```

<a id="sym-919039"></a>

## ExtractSubsurfaceProfileInt

Shaders/Private/DeferredShadingCommon.ush, строка 1193 · function

```
uint ExtractSubsurfaceProfileInt(float ProfileNormFloat)
```

Возвращает результат uint с аргументами ProfileNormFloat * 255.0f + 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1193–1196

```
1195 Возвращает uint(ProfileNormFloat * 255.0f + 0.5f)
```

<a id="sym-919040"></a>

## ExtractSubsurfaceProfileInt

Shaders/Private/DeferredShadingCommon.ush, строка 1198 · function

```
uint ExtractSubsurfaceProfileInt(FGBufferData BufferData)
```

Возвращает результат ExtractSubsurfaceProfileInt с аргументами BufferData.CustomData.r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1198–1201

```
1200 Возвращает ExtractSubsurfaceProfileInt(BufferData.CustomData.r)
```

<a id="sym-919041"></a>

## ConvertSubsurfaceProfileToFloat

Shaders/Private/DeferredShadingCommon.ush, строка 1203 · function

```
float ConvertSubsurfaceProfileToFloat(uint InProfileIdUint)
```

AST · строки 1203–1206

```
1205 Возвращает (0xFF & InProfileIdUint) * (1.f / 255.f)
```

<a id="sym-919042"></a>

## ShouldUseHairComplexTransmittance

Shaders/Private/DeferredShadingCommon.ush, строка 1208 · function

```
bool ShouldUseHairComplexTransmittance(FGBufferData GBuffer)
```

Результат определяет оператор > для левого операнда GBuffer.CustomData.a и правого операнда 0.

AST · строки 1208–1211

```
1210 Возвращает GBuffer.CustomData.a > 0
```

<a id="sym-919043"></a>

## GetGBufferDataUint

Shaders/Private/DeferredShadingCommon.ush, строка 1218 · function

```
FGBufferData GetGBufferDataUint(uint2 PixelPos,bool bGetNormalizedNormal=true)
```

AST с фрагментами · строки 1218–1248

```
1220 Ветка препроцессора — #if GBUFFER_REFACTOR
1221   Возвращает DecodeGBufferDataUint(PixelPos,bGetNormalizedNormal)
1222   Ветка препроцессора — #else
1223     Объявляет — float4 GBufferA = SceneTexturesStruct.GBufferATexture.Load(int3(PixelPos, 0));
1224     Объявляет — float4 GBufferB = SceneTexturesStruct.GBufferBTexture.Load(int3(PixelPos, 0));
1225     Объявляет — float4 GBufferC = SceneTexturesStruct.GBufferCTexture.Load(int3(PixelPos, 0));
1226     Объявляет — float4 GBufferD = SceneTexturesStruct.GBufferDTexture.Load(int3(PixelPos, 0));
1227     Объявляет — float CustomNativeDepth = SceneTexturesStruct.CustomDepthTexture.Load(int3(PixelPos, 0)).r;
1228     Объявляет — uint CustomStencil = SceneTexturesStruct.CustomStencilTexture.Load(int3(PixelPos, 0))
1228     Операция — STENCIL_COMPONENT_SWIZZLE
1230     Ветка препроцессора — #if ALLOW_STATIC_LIGHTING
1231       Объявляет — float4 GBufferE = SceneTexturesStruct.GBufferETexture.Load(int3(PixelPos, 0));
1232       Ветка препроцессора — #else
1233         Объявляет — float4 GBufferE = 1;
1236     Объявляет — float4 GBufferF = SceneTexturesStruct.GBufferFTexture.Load(int3(PixelPos, 0));
1238     Ветка препроцессора — #if WRITES_VELOCITY_TO_GBUFFER
1239       Объявляет — float4 GBufferVelocity = SceneTexturesStruct.GBufferVelocityTexture.Load(int3(PixelPos, 0));
1240       Ветка препроцессора — #else
1241         Объявляет — float4 GBufferVelocity = 0;
1244     Объявляет — float SceneDepth = CalcSceneDepth(PixelPos);
1246     Возвращает DecodeGBufferData(GBufferA, GBufferB, GBufferC, GBufferD, GBufferE, GBufferF, GBufferVelocity, SGGX, CustomNativeDepth, CustomStencil, SceneDepth, bGetNormalizedNormal, CheckerFromPixelPos(PixelPos))
```

<a id="sym-919044"></a>

## GetScreenSpaceDataUint

Shaders/Private/DeferredShadingCommon.ush, строка 1252 · function

```
FScreenSpaceData GetScreenSpaceDataUint(uint2 PixelPos,bool bGetNormalizedNormal=true)
```

AST · строки 1252–1262

```
1254 Объявляет — FScreenSpaceData Out;
1256 Записывает в Out.GBuffer значение GetGBufferDataUint(PixelPos, bGetNormalizedNormal)
1258 Объявляет — float4 ScreenSpaceAO = Texture2DSampleLevel(SceneTexturesStruct.ScreenSpaceAOTexture, SceneTexturesStruct_ScreenSpaceAOTextureSampler, (PixelPos + 0.5f) * View.BufferSizeAndInvSize.zw, 0);
1259 Записывает в Out.AmbientOcclusion значение ScreenSpaceAO.r
1261 Возвращает Out
```

<a id="sym-919045"></a>

## GetGBufferDataFromSceneTextures

Shaders/Private/DeferredShadingCommon.ush, строка 1268 · function

```
FGBufferData GetGBufferDataFromSceneTextures(float2 UV,bool bGetNormalizedNormal=true,bool bForceUnlitOrDefaultLit=false)
```

AST · строки 1268–1290

```
1270 Ветка препроцессора — #if GBUFFER_REFACTOR
1271   Возвращает DecodeGBufferDataSceneTextures(UV,bGetNormalizedNormal,bForceUnlitOrDefaultLit)
1272   Ветка препроцессора — #else
1273     Объявляет — float4 GBufferA = GBufferATexture.SampleLevel(GBufferATextureSampler, UV, 0);
1274     Объявляет — float4 GBufferB = GBufferBTexture.SampleLevel(GBufferBTextureSampler, UV, 0);
1275     Объявляет — float4 GBufferC = GBufferCTexture.SampleLevel(GBufferCTextureSampler, UV, 0);
1276     Объявляет — float4 GBufferD = GBufferDTexture.SampleLevel(GBufferDTextureSampler, UV, 0);
1277     Объявляет — float4 GBufferE = GBufferETexture.SampleLevel(GBufferETextureSampler, UV, 0);
1278     Объявляет — float4 GBufferF = GBufferFTexture.SampleLevel(GBufferFTextureSampler, UV, 0);
1279     Объявляет — float4 GBufferVelocity = GBufferVelocityTexture.SampleLevel(GBufferVelocityTextureSampler, UV, 0);
1281     Объявляет — uint CustomStencil = 0;
1282     Объявляет — float CustomNativeDepth = 0;
1284     Объявляет — float DeviceZ = SampleDeviceZFromSceneTextures(UV);
1286     Объявляет — float SceneDepth = ConvertFromDeviceZ(DeviceZ);
1288     Возвращает DecodeGBufferData(GBufferA, GBufferB, GBufferC, GBufferD, GBufferE, GBufferF, GBufferVelocity, SGGX, CustomNativeDepth, CustomStencil, SceneDepth, bGetNormalizedNormal, CheckerFromSceneColorUV(UV))
```

<a id="sym-919046"></a>

## GetSceneLightingChannel

Shaders/Private/DeferredShadingCommon.ush, строка 1293 · function

```
uint GetSceneLightingChannel(uint2 PixelCoord)
```

AST · строки 1293–1301

```
1295 Вложенное определение — BRANCH
1300 Возвращает ~0
```

<a id="sym-919047"></a>

## GetGBufferData

Shaders/Private/DeferredShadingCommon.ush, строка 1305 · function

```
FGBufferData GetGBufferData(float2 UV,bool bGetNormalizedNormal=true,bool bForceUnlitOrDefaultLit=false)
```

AST с фрагментами · строки 1305–1339

```
1307 Ветка препроцессора — #if GBUFFER_REFACTOR
1308   Возвращает DecodeGBufferDataUV(UV,bGetNormalizedNormal,bForceUnlitOrDefaultLit)
1309   Ветка препроцессора — #else
1310     Объявляет — float4 GBufferA = Texture2DSampleLevel(SceneTexturesStruct.GBufferATexture, SceneTexturesStruct_GBufferATextureSampler, UV, 0);
1311     Объявляет — float4 GBufferB = Texture2DSampleLevel(SceneTexturesStruct.GBufferBTexture, SceneTexturesStruct_GBufferBTextureSampler, UV, 0);
1312     Объявляет — float4 GBufferC = Texture2DSampleLevel(SceneTexturesStruct.GBufferCTexture, SceneTexturesStruct_GBufferCTextureSampler, UV, 0);
1313     Объявляет — float4 GBufferD = Texture2DSampleLevel(SceneTexturesStruct.GBufferDTexture, SceneTexturesStruct_GBufferDTextureSampler, UV, 0);
1314     Объявляет — float CustomNativeDepth = Texture2DSampleLevel(SceneTexturesStruct.CustomDepthTexture, SceneTexturesStruct_CustomDepthTextureSampler, UV, 0).r;
1318     Объявляет — int2 IntUV = (int2)trunc(UV * View.BufferSizeAndInvSize.xy * View.BufferToSceneTextureScale.xy);
1319     Объявляет — uint CustomStencil = SceneTexturesStruct.CustomStencilTexture.Load(int3(IntUV, 0))
1319     Операция — STENCIL_COMPONENT_SWIZZLE
1321     Ветка препроцессора — #if ALLOW_STATIC_LIGHTING
1322       Объявляет — float4 GBufferE = Texture2DSampleLevel(SceneTexturesStruct.GBufferETexture, SceneTexturesStruct_GBufferETextureSampler, UV, 0);
1323       Ветка препроцессора — #else
1324         Объявляет — float4 GBufferE = 1;
1327     Объявляет — float4 GBufferF = Texture2DSampleLevel(SceneTexturesStruct.GBufferFTexture, SceneTexturesStruct_GBufferFTextureSampler, UV, 0);
1329     Ветка препроцессора — #if WRITES_VELOCITY_TO_GBUFFER
1330       Объявляет — float4 GBufferVelocity = Texture2DSampleLevel(SceneTexturesStruct.GBufferVelocityTexture, SceneTexturesStruct_GBufferVelocityTextureSampler, UV, 0);
1331       Ветка препроцессора — #else
1332         Объявляет — float4 GBufferVelocity = 0;
1335     Объявляет — float SceneDepth = CalcSceneDepth(UV);
1337     Возвращает DecodeGBufferData(GBufferA, GBufferB, GBufferC, GBufferD, GBufferE, GBufferF, GBufferVelocity, CustomNativeDepth, CustomStencil, SceneDepth, bGetNormalizedNormal, CheckerFromSceneColorUV(UV))
```

<a id="sym-919048"></a>

## GetShadingModelId

Shaders/Private/DeferredShadingCommon.ush, строка 1343 · function

```
uint GetShadingModelId(float2 UV)
```

AST · строки 1343–1346

```
1345 Возвращает DecodeShadingModelId(Texture2DSampleLevel(SceneTexturesStruct.GBufferBTexture, SceneTexturesStruct_GBufferBTextureSampler, UV, 0).a)
```

<a id="sym-919049"></a>

## GetScreenSpaceData

Shaders/Private/DeferredShadingCommon.ush, строка 1350 · function

```
FScreenSpaceData GetScreenSpaceData(float2 UV,bool bGetNormalizedNormal=true,bool bForceUnlitOrDefaultLit=false)
```

AST · строки 1350–1360

```
1352 Объявляет — FScreenSpaceData Out;
1354 Записывает в Out.GBuffer значение GetGBufferData(UV, bGetNormalizedNormal, bForceUnlitOrDefaultLit)
1355 Объявляет — float4 ScreenSpaceAO = Texture2DSampleLevel(SceneTexturesStruct.ScreenSpaceAOTexture, SceneTexturesStruct_ScreenSpaceAOTextureSampler, UV, 0);
1357 Записывает в Out.AmbientOcclusion значение ScreenSpaceAO.r
1359 Возвращает Out
```

<a id="sym-919050"></a>

## AOMultiBounce

Shaders/Private/DeferredShadingCommon.ush, строка 1364 · function

```
half3 AOMultiBounce(half3 BaseColor,half AO)
```

AST · строки 1364–1370

```
1366 Объявляет — half3 a = 2.0404 * BaseColor - 0.3324;
1367 Объявляет — half3 b = -4.7951 * BaseColor + 0.6417;
1368 Объявляет — half3 c = 2.7552 * BaseColor + 0.6903;
1369 Возвращает max(AO, ((AO * a + b) * AO + c) * AO)
```

<a id="sym-919051"></a>

## ComputeCircleOfConfusion

Shaders/Private/DepthOfFieldCommon.ush, строка 17 · function

```
float ComputeCircleOfConfusion(float SceneDepth)
```

AST с фрагментами · строки 17–49

```
20 Объявляет — FLATTEN if(SceneDepth > View.DepthOfFieldFocalDistance)
22 Записывает в SceneDepth значение View.DepthOfFieldFocalDistance + max(0, SceneDepth - View.DepthOfFieldFocalDistance - View.DepthOfFieldFocalRegion)
26 Объявляет — float D = SceneDepth;
28 Объявляет — float F = View.DepthOfFieldFocalLength;
30 Объявляет — float P = View.DepthOfFieldFocalDistance;
32 Объявляет — float Aperture = View.DepthOfFieldScale;
36 Обновляет P операцией *= с 0.001f / 100.0f
37 Обновляет D операцией *= с 0.001f / 100.0f
46 Объявляет — float CoCRadius = Aperture * F * (P - D) / (D * (P - F));
48 Возвращает saturate(abs(CoCRadius))
```

<a id="sym-919052"></a>

## ComputeCircleOfConfusionNorm

Shaders/Private/DepthOfFieldCommon.ush, строка 54 · function

```
float ComputeCircleOfConfusionNorm(float SceneDepth)
```

AST с фрагментами · строки 54–66

```
57 Объявляет — FLATTEN if(SceneDepth > View.DepthOfFieldFocalDistance)
59 Записывает в SceneDepth значение View.DepthOfFieldFocalDistance + max(0, SceneDepth - View.DepthOfFieldFocalDistance - View.DepthOfFieldFocalRegion)
63 Объявляет — half TransitionRegion = (SceneDepth < View.DepthOfFieldFocalDistance) ? View.DepthOfFieldNearTransitionRegion : View.DepthOfFieldFarTransitionRegion;
65 Возвращает saturate(abs(SceneDepth - View.DepthOfFieldFocalDistance) / TransitionRegion)
```

<a id="sym-919053"></a>

## CalcUnfocusedPercentCustomBound

Shaders/Private/DepthOfFieldCommon.ush, строка 73 · function

```
half CalcUnfocusedPercentCustomBound(float SceneDepth,float MaxBlurNear,float MaxBlurFar)
```

AST · строки 73–80

```
75 Объявляет — half MaxUnfocusedPercent = (SceneDepth < View.DepthOfFieldFocalDistance) ? MaxBlurNear : MaxBlurFar;
77 Объявляет — half Unbound = ComputeCircleOfConfusionNorm(SceneDepth);
79 Возвращает min(MaxUnfocusedPercent, Unbound)
```

<a id="sym-919054"></a>

## StereoSetupPS

Shaders/Private/DepthOnlyPixelShader.usf, строка 34 · prototype

```
StereoSetupPS(StereoInput)
```

Реализация для этой записи пока не установлена.

<a id="sym-919055"></a>

## CalcMaterialParametersEx

Shaders/Private/DepthOnlyPixelShader.usf, строка 42 · prototype

```
CalcMaterialParametersEx(MaterialParameters,PixelMaterialInputs,SvPosition,ScreenPosition,bIsFrontFace,TranslatedWorldPosition,PixelPositionExcludingWPO)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 956](symbols-0919.md#sym-918371) · [строка 211](symbols-0922.md#sym-921022) · [строка 78](symbols-0924.md#sym-923028) · [строка 64](symbols-0925.md#sym-924039)

<a id="sym-919056"></a>

## CalcMaterialParameters

Shaders/Private/DepthOnlyPixelShader.usf, строка 44 · prototype

```
CalcMaterialParameters(MaterialParameters,PixelMaterialInputs,SvPosition,bIsFrontFace)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 966](symbols-0919.md#sym-918371) · [строка 255](symbols-0919.md#sym-918927) · [строка 382](symbols-0919.md#sym-918930) · [строка 469](symbols-0919.md#sym-918932)

<a id="sym-919057"></a>

## ApplyPixelDepthOffsetToMaterialParameters

Shaders/Private/DepthOnlyPixelShader.usf, строка 53 · prototype

```
ApplyPixelDepthOffsetToMaterialParameters(MaterialParameters,PixelMaterialInputs,OutDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-919058"></a>

## SubstrateUpdateTree

Shaders/Private/DepthOnlyPixelShader.usf, строка 75 · prototype

```
SubstratePixelHeader. SubstrateUpdateTree(V,Settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-919059"></a>

## GetMaterialCoverageAndClipping

Shaders/Private/DepthOnlyPixelShader.usf, строка 96 · prototype

```
GetMaterialCoverageAndClipping(MaterialParameters,PixelMaterialInputs)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 997](symbols-0919.md#sym-918371) · [строка 4596](symbols-0925.md#sym-924372) · [строка 203](symbols-0929.md#sym-928815)

<a id="sym-919060"></a>

## StereoSetupVF

Shaders/Private/DepthOnlyVertexShader.usf, строка 42 · prototype

```
StereoSetupVF(Input,StereoOutput)
```

[Одноимённые определения макроса](macros.md#macro-1854)

Употребления имени в той же области · [строка 44](symbols-0925.md#sym-924829)

<a id="sym-919061"></a>

## ComputeCocRadiusToBokehEdgeFactor

Shaders/Private/DiaphragmDOF/DOFBokehLUT.usf, строка 77 · function

```
float ComputeCocRadiusToBokehEdgeFactor(float PixelAngle)
```

AST · строки 77–120

```
79 Объявляет — float EdgeId = floor(PixelAngle * rcp(2 * PI) * float(BladeCount));
80 Объявляет — float EdgeAngle = (EdgeId + 0.5) * (2 * PI) * rcp(float(BladeCount));
82 Объявляет — float Alpha = PixelAngle - EdgeAngle;
84 Объявляет — float CocRadiusToBokehEdgeFactor;
85 Если (BOKEH_SHAPE == BOKEH_SHAPE_CIRCLE)
88   Записывает в CocRadiusToBokehEdgeFactor значение 1
90 Иначе
90   Если (BOKEH_SHAPE == BOKEH_SHAPE_STRAIGHT_BLADES)
92     Записывает в CocRadiusToBokehEdgeFactor значение CocRadiusToIncircleRadius / cos(Alpha)
94   Иначе
94     Если (BOKEH_SHAPE == BOKEH_SHAPE_ROUNDED_BLADES)
104       Объявляет — const float a = 1;
105       Объявляет — float b = 2 * DiaphragmBladeCenterOffset * cos(Alpha);
106       Объявляет — float c = DiaphragmBladeCenterOffset * DiaphragmBladeCenterOffset - DiaphragmBladeRadius * DiaphragmBladeRadius;
108       Объявляет — float Delta = b * b - 4 * a * c;
114       Объявляет — float t = (-b + sqrt(Delta)) * rcp(2 * a);
116       Записывает в CocRadiusToBokehEdgeFactor значение t
119 Возвращает CocRadiusToBokehEdgeFactor
```

<a id="sym-919062"></a>

## RingCoordinateFromCartesianCoordinate

Shaders/Private/DiaphragmDOF/DOFBokehLUT.usf, строка 123 · function

```
void RingCoordinateFromCartesianCoordinate(const float2 C,out float OutRingRadius,out float OutRingSampleId)
```

AST с фрагментами · строки 123–151

```
125 Объявляет — float2 DialC = C;
126 Объявляет — float DialId = 0;
128 Объявляет — UNROLL for (uint i = 0;
129 Операция — i < 3
129 Фрагмент с неоднозначным синтаксисом — i++)
131 Объявляет — FLATTEN if (DialC.x < 0.0 || DialC.y < 0.0)
134 Записывает в DialC значение float2(DialC.y, -DialC.x)
135 Обновляет DialId операцией += с 1
139 Записывает в OutRingRadius значение max(abs(DialC.x), abs(DialC.y))
140 Записывает в OutRingSampleId значение DialId * 2 * OutRingRadius
142 Объявляет — FLATTEN if (DialC.x > DialC.y)
145 Обновляет OutRingSampleId операцией += с DialC.y
147 Операция — else { OutRingSampleId += 2 * OutRingRadius - DialC.x; }
```

<a id="sym-919063"></a>

## RingCoordinateFromCartesianCoordinate

Shaders/Private/DiaphragmDOF/DOFBokehLUT.usf, строка 214 · prototype

```
RingCoordinateFromCartesianCoordinate(RelativePosFromCenter,RingRadius,RingSampleId)
```

Вхождение вызова · строки 214–214

```
214 В теле другой функции вызывается RingCoordinateFromCartesianCoordinate(RelativePosFromCenter, RingRadius, RingSampleId). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919064"></a>

## GetBufferCountForCocTileLayour

Shaders/Private/DiaphragmDOF/DOFCocTileCommon.ush, строка 34 · function

```
uint GetBufferCountForCocTileLayour(uint Layout)
```

AST · строки 34–41

```
36 Если (Layout == COC_TILE_LAYOUT_FGD_SEP_BGD)
38   Возвращает 2
40 Возвращает 1
```

<a id="sym-919065"></a>

## InitCocTileSample

Shaders/Private/DiaphragmDOF/DOFCocTileCommon.ush, строка 71 · function

```
void InitCocTileSample(out FCocTileSample Sample)
```

AST · строки 71–79

```
73 Записывает в Sample.FgdMinCoc значение 0
74 Записывает в Sample.FgdMaxCoc значение 0
75 Записывает в Sample.BgdMinCoc значение 0
76 Записывает в Sample.BgdMaxCoc значение 0
77 Записывает в Sample.BgdMinIntersectableCoc значение EXTREMELY_LARGE_COC_RADIUS
78 Записывает в Sample.BgdMinConservativeCloserGoemetryDistance значение 0
```

<a id="sym-919066"></a>

## EncodeCocTileSample

Shaders/Private/DiaphragmDOF/DOFCocTileCommon.ush, строка 84 · function

```
void EncodeCocTileSample(in FCocTileSample Sample,in uint Layout,out float4 Raw[COC_TILE_MAX_BUFFER_COUNT])
```

AST · строки 84–101

```
86 Цикл — for (uint i = 0; i < COC_TILE_MAX_BUFFER_COUNT; i++)
88   Записывает в Raw[i] значение 0
91 Если (static_condition(Layout == COC_TILE_LAYOUT_FGD_BGD))
93   Записывает в Raw[0].rg значение float2(Sample.FgdMinCoc, Sample.FgdMaxCoc)
94   Записывает в Raw[0].ba значение float2(Sample.BgdMinCoc, Sample.BgdMaxCoc)
96 Иначе
96   Если (static_condition(Layout == COC_TILE_LAYOUT_FGD_SEP_BGD))
98     Записывает в Raw[0].rg значение float2(Sample.FgdMinCoc, Sample.FgdMaxCoc)
99     Записывает в Raw[1] значение float4(Sample.BgdMaxCoc, Sample.BgdMinCoc, Sample.BgdMinIntersectableCoc, Sample.BgdMinConservativeCloserGoemetryDistance)
```

<a id="sym-919067"></a>

## DecodeCocTileSample

Shaders/Private/DiaphragmDOF/DOFCocTileCommon.ush, строка 106 · function

```
void DecodeCocTileSample(in float4 Raw[COC_TILE_MAX_BUFFER_COUNT],in uint Layout,out FCocTileSample Sample)
```

AST · строки 106–126

```
108 Вызывает InitCocTileSample(Sample)
110 Если (static_condition(Layout == COC_TILE_LAYOUT_FGD_BGD))
112   Записывает в Sample.FgdMinCoc значение Raw[0].r
113   Записывает в Sample.FgdMaxCoc значение Raw[0].g
114   Записывает в Sample.BgdMinCoc значение Raw[0].b
115   Записывает в Sample.BgdMaxCoc значение Raw[0].a
117 Иначе
117   Если (static_condition(Layout == COC_TILE_LAYOUT_FGD_SEP_BGD))
119     Записывает в Sample.FgdMinCoc значение Raw[0].r
120     Записывает в Sample.FgdMaxCoc значение Raw[0].g
121     Записывает в Sample.BgdMinCoc значение Raw[1].g
122     Записывает в Sample.BgdMaxCoc значение Raw[1].r
123     Записывает в Sample.BgdMinIntersectableCoc значение Raw[1].b
124     Записывает в Sample.BgdMinConservativeCloserGoemetryDistance значение Raw[1].a
```

<a id="sym-919068"></a>

## LoadCocTile

Shaders/Private/DiaphragmDOF/DOFCocTileCommon.ush, строка 133 · function

```
FCocTileSample LoadCocTile(const uint Layout,Texture2D Buffer0,Texture2D Buffer1,int2 TilePos)
```

AST · строки 133–142

```
135 Объявляет — float4 PackedSample[COC_TILE_MAX_BUFFER_COUNT];
136 Записывает в PackedSample[0] значение Buffer0[TilePos]
137 Записывает в PackedSample[1] значение Buffer1[TilePos]
139 Объявляет — FCocTileSample UnpackedSample;
140 Вызывает DecodeCocTileSample(PackedSample, Layout, UnpackedSample)
141 Возвращает UnpackedSample
```

<a id="sym-919069"></a>

## EncodeCocTileSample

Shaders/Private/DiaphragmDOF/DOFCocTileDilate.usf, строка 250 · prototype

```
EncodeCocTileSample(OutSample,CocTileLayout,RawOutput)
```

Вхождение вызова · строки 250–250

```
250 В теле другой функции вызывается EncodeCocTileSample(OutSample, CocTileLayout, RawOutput). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919070"></a>

## InitCocTileSampleFromCocRadius

Shaders/Private/DiaphragmDOF/DOFCocTileFlatten.usf, строка 46 · function

```
void InitCocTileSampleFromCocRadius(float CocRadius,out FCocTileSample OutA)
```

AST · строки 46–56

```
48 Вызывает InitCocTileSample(OutA)
50 Записывает в OutA.FgdMinCoc значение min(CocRadius, 0)
51 Записывает в OutA.FgdMaxCoc значение OutA.FgdMinCoc
53 Записывает в OutA.BgdMinCoc значение max(CocRadius, 0)
54 Записывает в OutA.BgdMaxCoc значение OutA.BgdMinCoc
55 Записывает в OutA.BgdMinIntersectableCoc значение (CocRadius > 0) ? CocRadius : EXTREMELY_LARGE_COC_RADIUS
```

<a id="sym-919071"></a>

## ReduceOperator

Shaders/Private/DiaphragmDOF/DOFCocTileFlatten.usf, строка 58 · function

```
void ReduceOperator(inout FCocTileSample A,in const FCocTileSample B)
```

AST · строки 58–66

```
60 Записывает в A.FgdMinCoc значение min(A.FgdMinCoc, B.FgdMinCoc)
61 Записывает в A.FgdMaxCoc значение max(A.FgdMaxCoc, B.FgdMaxCoc)
63 Записывает в A.BgdMinCoc значение min(A.BgdMinCoc, B.BgdMinCoc)
64 Записывает в A.BgdMaxCoc значение max(A.BgdMaxCoc, B.BgdMaxCoc)
65 Записывает в A.BgdMinIntersectableCoc значение min(A.BgdMinIntersectableCoc, B.BgdMinIntersectableCoc)
```

<a id="sym-919072"></a>

## LoadFromLds

Shaders/Private/DiaphragmDOF/DOFCocTileFlatten.usf, строка 75 · function

```
FCocTileSample LoadFromLds(uint i)
```

AST · строки 75–91

```
77 Объявляет — float4 Raw[2];
78 Записывает в Raw[0] значение Shared0[i]
79 Записывает в Raw[1] значение 0
81 Если (LDS_LAYOUT == COC_TILE_LAYOUT_FGD_SEP_BGD)
83   Записывает в Raw[0] значение Shared0[i]
84   Записывает в Raw[1].rg значение Shared0[i].ba
85   Записывает в Raw[1].b значение Shared1[i]
88 Объявляет — FCocTileSample Sample;
89 Вызывает DecodeCocTileSample(Raw, LDS_LAYOUT, Sample)
90 Возвращает Sample
```

<a id="sym-919073"></a>

## StoreToLds

Shaders/Private/DiaphragmDOF/DOFCocTileFlatten.usf, строка 93 · function

```
void StoreToLds(uint i,in const FCocTileSample Sample)
```

AST · строки 93–107

```
95 Объявляет — float4 Raw[COC_TILE_MAX_BUFFER_COUNT];
96 Вызывает EncodeCocTileSample(Sample, LDS_LAYOUT, Raw)
98 Если (LDS_LAYOUT == COC_TILE_LAYOUT_FGD_SEP_BGD)
100   Записывает в Shared0[i] значение float4(Raw[0].rg, Raw[1].rg)
101   Записывает в Shared1[i] значение Raw[1].b
103 Иначе
105   Записывает в Shared0[i] значение Raw[0]
```

<a id="sym-919074"></a>

## InitCocTileSampleFromCocRadius

Shaders/Private/DiaphragmDOF/DOFCocTileFlatten.usf, строка 155 · prototype

```
InitCocTileSampleFromCocRadius(CocRadii[i],SecondTileSample)
```

Вхождение вызова · строки 155–155

```
155 В теле другой функции вызывается InitCocTileSampleFromCocRadius(CocRadii[i], SecondTileSample). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919075"></a>

## ReduceOperator

Shaders/Private/DiaphragmDOF/DOFCocTileFlatten.usf, строка 156 · prototype

```
ReduceOperator(TileSample,SecondTileSample)
```

Вхождение вызова · строки 156–156

```
156 В теле другой функции вызывается ReduceOperator(TileSample, SecondTileSample). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919076"></a>

## InitCocTileSampleFromCocRadius

Shaders/Private/DiaphragmDOF/DOFCocTileFlatten.usf, строка 176 · prototype

```
InitCocTileSampleFromCocRadius(CocRadius,TileSample)
```

Вхождение вызова · строки 176–176

```
176 В теле другой функции вызывается InitCocTileSampleFromCocRadius(CocRadius, TileSample). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919077"></a>

## StoreToLds

Shaders/Private/DiaphragmDOF/DOFCocTileFlatten.usf, строка 186 · prototype

```
StoreToLds(GroupIndex,Local)
```

Комментарий исходника

```
LDS setup.
```

<a id="sym-919078"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DiaphragmDOF/DOFCocTileFlatten.usf, строка 187 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919079"></a>

## ReduceOperator

Shaders/Private/DiaphragmDOF/DOFCocTileFlatten.usf, строка 200 · prototype

```
ReduceOperator(Local,Other)
```

Вхождение вызова · строки 200–200

```
200 В теле другой функции вызывается ReduceOperator(Local, Other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919080"></a>

## StoreToLds

Shaders/Private/DiaphragmDOF/DOFCocTileFlatten.usf, строка 201 · prototype

```
StoreToLds(GroupIndex,Local)
```

Вхождение вызова · строки 201–201

```
201 В теле другой функции вызывается StoreToLds(GroupIndex, Local). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919081"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DiaphragmDOF/DOFCocTileFlatten.usf, строка 204 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919082"></a>

## EncodeCocTileSample

Shaders/Private/DiaphragmDOF/DOFCocTileFlatten.usf, строка 216 · prototype

```
EncodeCocTileSample(Local,LDS_LAYOUT,RawOutput)
```

Вхождение вызова · строки 216–216

```
216 В теле другой функции вызывается EncodeCocTileSample(Local, LDS_LAYOUT, RawOutput). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919083"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DiaphragmDOF/DOFCocTileFlatten.usf, строка 241 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919084"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DiaphragmDOF/DOFCocTileFlatten.usf, строка 275 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919085"></a>

## EncodeCocTileSample

Shaders/Private/DiaphragmDOF/DOFCocTileFlatten.usf, строка 303 · prototype

```
EncodeCocTileSample(OutputTileSample,LDS_LAYOUT,RawOutput)
```

Вхождение вызова · строки 303–303

```
303 В теле другой функции вызывается EncodeCocTileSample(OutputTileSample, LDS_LAYOUT, RawOutput). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919086"></a>

## GetCocOffset

Shaders/Private/DiaphragmDOF/DOFCommon.ush, строка 188 · function

```
float GetCocOffset(float CocRadius)
```

AST · строки 188–204

```
190 Объявляет — float DynamicOffset = 0.0;
191 Вложенное определение — BRANCH if (bCocEnableDynamicRadiusOffset)
203 Возвращает DynamicOffset
```

<a id="sym-919087"></a>

## SceneDepthToCocRadius

Shaders/Private/DiaphragmDOF/DOFCommon.ush, строка 209 · function

```
float SceneDepthToCocRadius(float SceneDepth)
```

AST · строки 209–226

```
211 Объявляет — const float Focus = View.DepthOfFieldFocalDistance;
214 Объявляет — float CocRadius = ((SceneDepth - Focus) / SceneDepth) * CocInfinityRadius;
216 Ветка препроцессора — #if WITH_DYNAMIC_COC_OFFSET
217   Записывает в CocRadius значение CocRadius + GetCocOffset(CocRadius)
221 Объявляет — float DepthBlurAbsRadius = (1.0 - exp2(-SceneDepth * DepthBlurExponent)) * DepthBlurRadius;
223 Объявляет — float ReturnCoc = max(abs(CocRadius), DepthBlurAbsRadius) * sign(CocRadius);
225 Возвращает clamp(ReturnCoc, CocMinRadius, CocMaxRadius)
```

<a id="sym-919088"></a>

## IsForeground

Shaders/Private/DiaphragmDOF/DOFCommon.ush, строка 229 · function

```
bool IsForeground(float CocRadius)
```

Результат определяет оператор < для левого операнда CocRadius и правого операнда 0.0f.

AST · строки 229–232

```
231 Возвращает CocRadius < 0.0f
```

<a id="sym-919089"></a>

## Luma4

Shaders/Private/DiaphragmDOF/DOFCommon.ush, строка 235 · function

```
float Luma4(float3 Color)
```

AST · строки 235–238

```
237 Возвращает (Color.g * 2.0) + (Color.r + Color.b)
```

<a id="sym-919090"></a>

## SafeRcp

Shaders/Private/DiaphragmDOF/DOFCommon.ush, строка 241 · function

```
float SafeRcp(float x,float d=0.0)
```

AST · строки 241–244

```
243 Возвращает x > 0.0 ? rcp(x) : d
```

<a id="sym-919091"></a>

## SaturateWithAffineTransformation

Shaders/Private/DiaphragmDOF/DOFCommon.ush, строка 253 · function

```
float SaturateWithAffineTransformation(float x,float2 AffineTransformation)
```

Возвращает результат saturate с аргументами x * AffineTransformation.x + AffineTransformation.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–257

```
256 Возвращает saturate(x * AffineTransformation.x + AffineTransformation.y)
```

<a id="sym-919092"></a>

## DownsampleSceneColorWithCoc

Shaders/Private/DiaphragmDOF/DOFDownsample.usf, строка 77 · prototype

```
DownsampleSceneColorWithCoc(DownsampleParams,SceneColors,CocRadii,OutColor,OutCocRadius)
```

Вхождение вызова · строки 77–77

```
77 В теле другой функции вызывается DownsampleSceneColorWithCoc(DownsampleParams, SceneColors, CocRadii, OutColor, OutCocRadius). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919093"></a>

## DownsampleCoc

Shaders/Private/DiaphragmDOF/DOFDownsample.ush, строка 26 · function

```
float DownsampleCoc(float CocRadii[4])
```

AST · строки 26–110

```
30 Объявляет — float mi = min(min(CocRadii[0], CocRadii[1]), min(CocRadii[2], CocRadii[3]));
31 Объявляет — float ma = max(max(CocRadii[0], CocRadii[1]), max(CocRadii[2], CocRadii[3]));
32 Объявляет — float ami = min(min(abs(CocRadii[0]), abs(CocRadii[1])), min(abs(CocRadii[2]), abs(CocRadii[3])));
33 Объявляет — float ama = max(max(abs(CocRadii[0]), abs(CocRadii[1])), max(abs(CocRadii[2]), abs(CocRadii[3])));
35 Ветка препроцессора — #if DOWNSAMPLE_COC_OPERATOR == 0
38   Объявляет — float OutCocRadius = ma;
40   Ветка препроцессора — #elif DOWNSAMPLE_COC_OPERATOR == 1
43     Объявляет — float OutCocRadius = (mi + ma) / 2;
45     Ветка препроцессора — #elif DOWNSAMPLE_COC_OPERATOR == 2
49       Объявляет — float OutCocRadius = CocRadii[0];
50       Если (abs(OutCocRadius) > CocRadii[1])
50         Записывает в OutCocRadius значение CocRadii[1]
51       Если (abs(OutCocRadius) > CocRadii[2])
51         Записывает в OutCocRadius значение CocRadii[2]
52       Если (abs(OutCocRadius) > CocRadii[3])
52         Записывает в OutCocRadius значение CocRadii[3]
54       Ветка препроцессора — #elif DOWNSAMPLE_COC_OPERATOR == 3
57         Объявляет — float OutCocRadius = CocRadii[0];
58         Если (abs(OutCocRadius) > abs(CocRadii[1]))
58           Записывает в OutCocRadius значение CocRadii[1]
59         Если (abs(OutCocRadius) > abs(CocRadii[2]))
59           Записывает в OutCocRadius значение CocRadii[2]
60         Если (abs(OutCocRadius) > abs(CocRadii[3]))
60           Записывает в OutCocRadius значение CocRadii[3]
62         Ветка препроцессора — #elif DOWNSAMPLE_COC_OPERATOR == 4
64           Объявляет — float OutCocRadius = mi;
66           Ветка препроцессора — #elif DOWNSAMPLE_COC_OPERATOR == 5
69             Объявляет — float OutCocRadius = (ami + ama) / 2;
71             Ветка препроцессора — #elif DOWNSAMPLE_COC_OPERATOR == 6
74               Объявляет — float OutCocRadius = CocRadii[0];
75               Если (abs(OutCocRadius) < abs(CocRadii[1]))
75                 Записывает в OutCocRadius значение CocRadii[1]
76               Если (abs(OutCocRadius) < abs(CocRadii[2]))
76                 Записывает в OutCocRadius значение CocRadii[2]
77               Если (abs(OutCocRadius) < abs(CocRadii[3]))
77                 Записывает в OutCocRadius значение CocRadii[3]
79               Ветка препроцессора — #elif DOWNSAMPLE_COC_OPERATOR == 7
81                 Объявляет — float A = CocRadii[0];
82                 Если (abs(A) < abs(CocRadii[1]))
82                   Записывает в A значение CocRadii[1]
83                 Если (abs(A) < abs(CocRadii[2]))
83                   Записывает в A значение CocRadii[2]
84                 Если (abs(A) < abs(CocRadii[3]))
84                   Записывает в A значение CocRadii[3]
85                 Объявляет — float B = CocRadii[0];
86                 Если (abs(B) > abs(CocRadii[1]))
86                   Записывает в B значение CocRadii[1]
87                 Если (abs(B) > abs(CocRadii[2]))
87                   Записывает в B значение CocRadii[2]
88                 Если (abs(B) > abs(CocRadii[3]))
88                   Записывает в B значение CocRadii[3]
89                 Объявляет — float OutCocRadius = (A + B) / 2;
91                 Ветка препроцессора — #elif DOWNSAMPLE_COC_OPERATOR == 8
93                   Объявляет — float OutCocRadius = dot(0.25f, max(0, CocQuad));
95                   Ветка препроцессора — #elif DOWNSAMPLE_COC_OPERATOR == 9
98                     Объявляет — float OutCocRadius = CocRadii[0];
99                     Если (abs(OutCocRadius) > CocRadii[1])
99                       Записывает в OutCocRadius значение CocRadii[1]
100                     Если (abs(OutCocRadius) > CocRadii[2])
100                       Записывает в OutCocRadius значение CocRadii[2]
101                     Если (abs(OutCocRadius) > CocRadii[3])
101                       Записывает в OutCocRadius значение CocRadii[3]
102                     Если (OutCocRadius > 0)
102                       Записывает в OutCocRadius значение dot(0.25f, max(0, CocQuad))
104                     Ветка препроцессора — #else
105                       Операция — #error unknown DOWNSAMPLE_COC_OPERATOR.
109 Возвращает OutCocRadius
```

<a id="sym-919094"></a>

## HdrWeight4

Shaders/Private/DiaphragmDOF/DOFDownsample.ush, строка 114 · function

```
float HdrWeight4(float3 Color,float Exposure)
```

AST · строки 114–119

```
116 Обновляет Exposure операцией *= с View.PreExposure
118 Возвращает rcp(Luma4(Color) * Exposure + 4.0)
```

<a id="sym-919095"></a>

## ComputeDownsamplingBilateralWeight

Shaders/Private/DiaphragmDOF/DOFDownsample.ush, строка 136 · function

```
float ComputeDownsamplingBilateralWeight(FCocDownsampleParams DownsampleParams,float OutCocRadius,float SampleCocRadius,float3 SampleColor=0)
```

AST · строки 136–164

```
144 Объявляет — float ScaleFactor = 64.0 * DownsampleParams.CocRadiusMultiplier;
150 Ветка препроцессора — #if 1
151   Объявляет — float BilateralWeight = saturate(1.0 - (OutCocRadius - SampleCocRadius) * ScaleFactor);
152   Ветка препроцессора — #else
154     Объявляет — float BilateralWeight = saturate(1.0 - abs(OutCocRadius - SampleCocRadius) * ScaleFactor);
157 Объявляет — float ColorWeight = 1;
158 Если (DownsampleParams.bDoColorBasedWeighting)
160   Записывает в ColorWeight значение HdrWeight4(SampleColor, DownsampleParams.FrameExposureScale)
163 Возвращает BilateralWeight * ColorWeight
```

<a id="sym-919096"></a>

## DownsampleSceneColorWithCoc

Shaders/Private/DiaphragmDOF/DOFDownsample.ush, строка 168 · function

```
void DownsampleSceneColorWithCoc(FCocDownsampleParams DownsampleParams,float4 Color[4],float CocRadii[4],out float4 OutColor,out float OutCocRadius)
```

AST · строки 168–193

```
174 Записывает в OutCocRadius значение DownsampleCoc(CocRadii)
176 Объявляет — float4 BilateralWeights = float4( ComputeDownsamplingBilateralWeight(DownsampleParams, OutCocRadius, CocRadii[0], Color[0].rgb), ComputeDownsamplingBilateralWeight(DownsampleParams, OutCocRadius, CocRadii[1], Color[1].rgb), ComputeDownsamplingBilateralWeight(DownsampleParams, OutCocRadius, CocRadii[2], Color[2].rgb), ComputeDownsamplingBilateralWeight(DownsampleParams, OutCocRadius, CocRadii[3], Color[3].rgb));
182 Объявляет — float WeightSum = dot(float4(1, 1, 1, 1), BilateralWeights);
185 Объявляет — float WeightNormalizationFactor = rcp(WeightSum);
188 Записывает в OutColor значение WeightNormalizationFactor * ( Color[0] * BilateralWeights.x + Color[1] * BilateralWeights.y + Color[2] * BilateralWeights.z + Color[3] * BilateralWeights.w)
```

<a id="sym-919097"></a>

## DownsampleCoc_Wave8x8

Shaders/Private/DiaphragmDOF/DOFDownsample.ush, строка 203 · function

```
float DownsampleCoc_Wave8x8(float CocRadius,const uint ReductionScale)
```

AST · строки 203–259

```
205 Объявляет — float OutCocRadius = CocRadius;
207 Ветка препроцессора — #if DOWNSAMPLE_COC_OPERATOR == 2
209   Объявляет — float OtherCocRadius = WaveBroadcast( InitWaveBroadcastLaneGroup( /* LaneGroupSize = */ 2 * ReductionScale, /* InnerLaneGroupSize = */ 1 * ReductionScale, /* InnerLaneGroupId = */ 1), OutCocRadius);
215   Если (abs(OutCocRadius) > OtherCocRadius)
215     Записывает в OutCocRadius значение OtherCocRadius
218   Записывает в OtherCocRadius значение WaveBroadcast( InitWaveBroadcastLaneGroup( /* LaneGroupSize = */ 16 * ReductionScale, /* InnerLaneGroupSize = */ 8 * ReductionScale, /* InnerLaneGroupId = */ 1), OutCocRadius)
224   Если (abs(OutCocRadius) > OtherCocRadius)
224     Записывает в OutCocRadius значение OtherCocRadius
228   Записывает в OutCocRadius значение WaveBroadcast( InitWaveBroadcastLaneGroup( /* LaneGroupSize = */ 2 * ReductionScale, /* InnerLaneGroupSize = */ 1 * ReductionScale, /* InnerLaneGroupId = */ 0), OutCocRadius)
235   Записывает в OutCocRadius значение WaveBroadcast( InitWaveBroadcastLaneGroup( /* LaneGroupSize = */ 16 * ReductionScale, /* InnerLaneGroupSize = */ 8 * ReductionScale, /* InnerLaneGroupId = */ 0), OutCocRadius)
242   Ветка препроцессора — #elif DOWNSAMPLE_COC_OPERATOR == 4
244     Объявляет — float OtherCocRadius = WaveBroadcast( InitWaveSwapWithinLaneGroup(/* LaneGroupSize = */ 2 * ReductionScale), OutCocRadius);
247     Записывает в OutCocRadius значение min(OutCocRadius, OtherCocRadius)
250     Записывает в OtherCocRadius значение WaveBroadcast( InitWaveSwapWithinLaneGroup(/* LaneGroupSize = */ 16 * ReductionScale), OutCocRadius)
253     Записывает в OutCocRadius значение min(OutCocRadius, OtherCocRadius)
254     Ветка препроцессора — #else
255       Операция — #error Unimplemented.
258 Возвращает OutCocRadius
```

<a id="sym-919098"></a>

## Sum2x2WithinWave8x8

Shaders/Private/DiaphragmDOF/DOFDownsample.ush, строка 266 · function

```
float Sum2x2WithinWave8x8(float x,const uint ReductionScale)
```

AST · строки 266–282

```
268 Объявляет — float y = x + WaveBroadcast( InitWaveBroadcastLaneGroup( /* LaneGroupSize = */ 2 * ReductionScale, /* InnerLaneGroupSize = */ ReductionScale, /* InnerLaneGroupId = */ 1), x);
275 Объявляет — float z = y + WaveBroadcast( InitWaveBroadcastLaneGroup( /* LaneGroupSize = */ 16 * ReductionScale, /* InnerLaneGroupSize = */ 8 * ReductionScale, /* InnerLaneGroupId = */ 1), y);
281 Возвращает z
```

<a id="sym-919099"></a>

## CreateGatherAccumulator

Shaders/Private/DiaphragmDOF/DOFGatherAccumulator.ush, строка 93 · function

```
FGatherAccumulator CreateGatherAccumulator(in FGatherInputParameters GatherParameters,in FLargerConvolution LargerConvolution)
```

AST · строки 93–152

```
97 Объявляет — FGatherAccumulator Accumulator;
99 Записывает в Accumulator.GatherParameters значение GatherParameters
103 Записывает в Accumulator.LargerConvolution значение LargerConvolution
105 Записывает в Accumulator.LayerProcessing значение DIM_LAYER_PROCESSING
107 Ветка препроцессора — #if GATHER_ACCUMULATOR_METHOD == GATHER_ACCUMULATOR_METHOD_JIMENEZ2014
109   Записывает в Accumulator.IntersectionSum значение 0
110   Записывает в Accumulator.ForegroundSum значение 0
111   Записывает в Accumulator.bIsHoleFillingForForeground значение false
112   Записывает в Accumulator.CenterCocRadius значение 0.0
113   Цикл — for (uint k = 0; k < 2; k++)
115     Записывает в Accumulator.Layer[k] значение 0
116     Записывает в Accumulator.LayerWeight[k] значение 0
117     Записывает в Accumulator.LayerSampleCount[k] значение 0
120   Ветка препроцессора — #elif GATHER_ACCUMULATOR_METHOD == GATHER_ACCUMULATOR_METHOD_RINGBINNING
122     Записывает в Accumulator.PreviousColor значение 0
123     Записывает в Accumulator.PreviousCocRadius значение 0
124     Записывает в Accumulator.PreviousCocRadiusSquare значение 0
125     Записывает в Accumulator.PreviousWeight значение 0
127     Записывает в Accumulator.CurrentColor значение 0
128     Записывает в Accumulator.CurrentCocRadius значение 0
129     Записывает в Accumulator.CurrentCocRadiusSquare значение 0
130     Записывает в Accumulator.CurrentWeight значение 0
132     Записывает в Accumulator.CurrentTranslucency значение 0
134     Ветка препроцессора — #elif GATHER_ACCUMULATOR_METHOD == GATHER_ACCUMULATOR_METHOD_SIMPLE
136       Записывает в Accumulator.Color значение 0
137       Записывает в Accumulator.ColorWeight значение 0
138       Записывает в Accumulator.Opacity значение 0
139       Записывает в Accumulator.OpacityWeight значение 0
140       Записывает в Accumulator.DistanceToClosestForeground значение EXTREMELY_LARGE_COC_RADIUS
144 Ветка препроцессора — #if CONFIG_LAYER_GATHERING
146   Записывает в Accumulator.FarBorderingRadius значение 0
147   Записывает в Accumulator.CloseBorderingRadius значение 0
151 Возвращает Accumulator
```

<a id="sym-919100"></a>

## ComputeBackgroundSampleOpacity

Shaders/Private/DiaphragmDOF/DOFGatherAccumulator.ush, строка 166 · function

```
float ComputeBackgroundSampleOpacity(in const FGatherInputParameters GatherParameters,float CocRadius)
```

Возвращает результат saturate с аргументами GatherParameters.MaxRecombineAbsCocRadius - CocRadius. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–170

```
169 Возвращает saturate(GatherParameters.MaxRecombineAbsCocRadius - CocRadius)
```

<a id="sym-919101"></a>

## ComputeSampleDerivates

Shaders/Private/DiaphragmDOF/DOFGatherAccumulator.ush, строка 172 · function

```
FGatherSampleDerivedParameters ComputeSampleDerivates(in FGatherAccumulator Accumulator,in FGatherSample A)
```

AST · строки 172–203

```
174 Объявляет — FGatherSampleDerivedParameters DerivedA;
175 Записывает в DerivedA.Weight значение ComputeSampleWeight(A.CocRadius)
182 Если (Accumulator.LayerProcessing == LAYER_PROCESSING_FOREGROUND_HOLE_FILLING)
185   Записывает в DerivedA.Weight значение 1
187   Записывает в DerivedA.Opacity значение 1
189   Записывает в DerivedA.IsConsidered значение IsConsideredCocRadius(Accumulator.GatherParameters, A.CocRadius)
191 Иначе
191   Если (Accumulator.LayerProcessing == LAYER_PROCESSING_SLIGHT_OUT_OF_FOCUS)
193     Записывает в DerivedA.Opacity значение ComputeBackgroundSampleOpacity(Accumulator.GatherParameters, A.CocRadius)
194     Записывает в DerivedA.IsConsidered значение saturate(Accumulator.GatherParameters.MaxRecombineAbsCocRadius - abs(A.CocRadius))
202 Возвращает DerivedA
```

<a id="sym-919102"></a>

## HoleFillCloserSample

Shaders/Private/DiaphragmDOF/DOFGatherAccumulator.ush, строка 205 · function

```
void HoleFillCloserSample(in FGatherAccumulator Accumulator,inout FGatherSample A,inout FGatherSampleDerivedParameters DerivedA,in FGatherSample Closer,in FGatherSampleDerivedParameters DerivedCloser)
```

AST · строки 205–238

```
210 Если (Accumulator.LayerProcessing == LAYER_PROCESSING_FOREGROUND_ONLY)
212   Записывает в A.Intersection значение Closer.Intersection
213   Записывает в DerivedA.Weight значение DerivedCloser.Weight
215   Ветка препроцессора — #if 1 // Used with LAYER_PROCESSING_FOREGROUND_HOLE_FILLING
217     Ветка препроцессора — #elif 0 // looks nice over slight out of focus, but looks bad over large background out of focus.
218       Записывает в Opacity[1] значение Opacity[0] * ComputeBackgroundSampleOpacity(Accumulator.GatherParameters, S[1].CocRadius)
219       Записывает в IsConsidered[1] значение Opacity[1] * IsConsidered[0]
221       Ветка препроцессора — #else
222         Записывает в DerivedA.IsConsidered значение DerivedCloser.IsConsidered
223         Записывает в DerivedA.Opacity значение DerivedCloser.Opacity
226 Иначе
226   Если (Accumulator.LayerProcessing == LAYER_PROCESSING_FOREGROUND_HOLE_FILLING)
228     Записывает в A.Intersection значение Closer.Intersection
229     Записывает в DerivedA.Weight значение DerivedCloser.Weight
231     Записывает в DerivedA.Opacity значение DerivedCloser.Opacity
233   Иначе
233     Если (Accumulator.LayerProcessing == LAYER_PROCESSING_SLIGHT_OUT_OF_FOCUS)
235       Записывает в A.Intersection значение Closer.Intersection
236       Записывает в DerivedA.Weight значение DerivedCloser.Weight
```

<a id="sym-919103"></a>

## AccumulateSample

Shaders/Private/DiaphragmDOF/DOFGatherAccumulator.ush, строка 241 · function

```
void AccumulateSample(inout FGatherAccumulator Accumulator,in FGatherSample A,in FGatherSampleDerivedParameters DerivedA)
```

AST · строки 241–263

```
247 Если (Accumulator.LayerProcessing == LAYER_PROCESSING_FOREGROUND_HOLE_FILLING && A.CocRadius < -(Accumulator.GatherParameters.MaxRecombineAbsCocRadius - 1))
250   Записывает в Accumulator.DistanceToClosestForeground значение min(Accumulator.DistanceToClosestForeground, A.Distance)
252 Иначе
254   Объявляет — float ColorWeight = A.Intersection * DerivedA.Weight * DerivedA.IsConsidered;
255   Объявляет — float OpacityWeight = A.Intersection;
257   Обновляет Accumulator.Color операцией += с A.Color * ColorWeight
258   Обновляет Accumulator.ColorWeight операцией += с ColorWeight
260   Обновляет Accumulator.Opacity операцией += с OpacityWeight * DerivedA.Opacity
261   Обновляет Accumulator.OpacityWeight операцией += с OpacityWeight
```

<a id="sym-919104"></a>

## AccumulateCenterSample

Shaders/Private/DiaphragmDOF/DOFGatherAccumulator.ush, строка 266 · function

```
void AccumulateCenterSample(inout FGatherAccumulator Accumulator,in FGatherSample A)
```

AST · строки 266–270

```
268 Объявляет — FGatherSampleDerivedParameters DerivedA = ComputeSampleDerivates(Accumulator, A);
269 Вызывает AccumulateSample(Accumulator, A, DerivedA)
```

<a id="sym-919105"></a>

## AccumulateCenterSampleAsItsOwnRing

Shaders/Private/DiaphragmDOF/DOFGatherAccumulator.ush, строка 272 · function

```
void AccumulateCenterSampleAsItsOwnRing(inout FGatherAccumulator Accumulator,in FGatherSample A)
```

Передаёт управление AccumulateCenterSample с аргументами /* inout */ Accumulator, A. Сам вызов записан как отдельная инструкция.

AST · строки 272–275

```
274 Вызывает AccumulateCenterSample(/* inout */ Accumulator, A)
```

<a id="sym-919106"></a>

## AmendAccumulatedRingsWeight

Shaders/Private/DiaphragmDOF/DOFGatherAccumulator.ush, строка 278 · function

```
void AmendAccumulatedRingsWeight(inout FGatherAccumulator Accumulator,in FGatherInputParameters NewGatherParameters,float AccumulatedWeightMultiplier)
```

AST · строки 278–284

```
282 Пустое тело функции.
```

<a id="sym-919107"></a>

## StartRingSamples

Shaders/Private/DiaphragmDOF/DOFGatherAccumulator.ush, строка 287 · function

```
void StartRingSamples(inout FGatherAccumulator Accumulator,in FGatherRingInfos RingInfos)
```

AST · строки 287–290

```
288 Пустое тело функции.
```

<a id="sym-919108"></a>

## AccumulateMirrorSamples

Shaders/Private/DiaphragmDOF/DOFGatherAccumulator.ush, строка 293 · function

```
void AccumulateMirrorSamples(inout FGatherAccumulator Accumulator,in FGatherSample A,in FGatherSample B)
```

AST · строки 293–329

```
295 Объявляет — FGatherSampleDerivedParameters DerivedA = ComputeSampleDerivates(Accumulator, A);
296 Объявляет — FGatherSampleDerivedParameters DerivedB = ComputeSampleDerivates(Accumulator, B);
299 Ветка препроцессора — #if DIM_LAYER_PROCESSING == LAYER_PROCESSING_FOREGROUND_HOLE_FILLING
301   Если (IsForeground(A.CocRadius) && B.CocRadius > A.CocRadius)
303     Записывает в B.Intersection значение max(B.Intersection, A.Intersection)
305   Иначе
305     Если (IsForeground(B.CocRadius) && A.CocRadius > B.CocRadius)
307       Записывает в A.Intersection значение max(B.Intersection, A.Intersection)
310   Ветка препроцессора — #elif DIM_LAYER_PROCESSING == LAYER_PROCESSING_SLIGHT_OUT_OF_FOCUS
312     Если (B.CocRadius > A.CocRadius)
314       Записывает в B.Intersection значение A.Intersection
315       Записывает в DerivedB.Weight значение DerivedA.Weight
317     Иначе
319       Записывает в A.Intersection значение B.Intersection
320       Записывает в DerivedA.Weight значение DerivedB.Weight
323     Ветка препроцессора — #else
324       Операция — #error Unimplemented hole filling.
327 Вызывает AccumulateSample(Accumulator, A, DerivedA)
328 Вызывает AccumulateSample(Accumulator, B, DerivedB)
```

<a id="sym-919109"></a>

## EndRingSamples

Shaders/Private/DiaphragmDOF/DOFGatherAccumulator.ush, строка 332 · function

```
void EndRingSamples(inout FGatherAccumulator Accumulator,in FGatherRingInfos RingInfos)
```

AST · строки 332–335

```
333 Пустое тело функции.
```

<a id="sym-919110"></a>

## ResolveAccumulatorOutputs

Shaders/Private/DiaphragmDOF/DOFGatherAccumulator.ush, строка 338 · function

```
void ResolveAccumulatorOutputs(in FGatherAccumulator Accumulator,in FGatherResolveInfos GatherResolveInfos,out FAccumulatorOutput Output)
```

AST · строки 338–366

```
344 Записывает в Output значение CreateAccumulatorOutput()
346 Объявляет — float4 NormalizedColor = Accumulator.Color * SafeRcp(Accumulator.ColorWeight);
347 Объявляет — float NormalizedOpacity = Accumulator.Opacity * SafeRcp(Accumulator.OpacityWeight);
349 Ветка препроцессора — #if DIM_LAYER_PROCESSING == LAYER_PROCESSING_FOREGROUND_HOLE_FILLING
350   Если (Accumulator.DistanceToClosestForeground != EXTREMELY_LARGE_COC_RADIUS && Accumulator.ColorWeight > 0)
352     Объявляет — float Translucency = Accumulator.DistanceToClosestForeground / Accumulator.GatherParameters.KernelRadius;
353     Объявляет — float Opacity = 1 - Translucency;
355     Записывает в Output.ForegroundHoleFillingColor значение NormalizedColor * Opacity
356     Записывает в Output.ForegroundHoleFillingAlpha значение Translucency
358   Ветка препроцессора — #elif DIM_LAYER_PROCESSING == LAYER_PROCESSING_SLIGHT_OUT_OF_FOCUS
360     Записывает в Output.SlightFocusColor значение NormalizedColor
361     Записывает в Output.SlightFocusOpacity значение NormalizedOpacity
363     Ветка препроцессора — #else
364       Операция — #error Unsupported.
```

<a id="sym-919111"></a>

## ComputeSampleLayer

Shaders/Private/DiaphragmDOF/DOFGatherAccumulator.ush, строка 376 · function

```
float ComputeSampleLayer(in FGatherAccumulator Accumulator,in FGatherSample A)
```

AST · строки 376–388

```
378 Объявляет — const float CocLayerTransition = 0.5;
379 Объявляет — const float CocLayer0Thickness = 0.0;
381 Объявляет — float LayerId = saturate((A.CocRadius - Accumulator.GatherParameters.ClosestCocRadius - CocLayer0Thickness) * CocLayerTransition);
383 Ветка препроцессора — #if CONFIG_ACCUMULATOR_FULL_ALU
384   Возвращает smoothstep(0.0, 1.0, LayerId)
385   Ветка препроцессора — #else
386     Возвращает LayerId
```

<a id="sym-919112"></a>

## ComputeForegroundFading

Shaders/Private/DiaphragmDOF/DOFGatherAccumulator.ush, строка 390 · function

```
float ComputeForegroundFading(in const FGatherInputParameters GatherParameters,float CocRadius)
```

AST · строки 390–393

```
392 Возвращает saturate((-CocRadius) - (GatherParameters.MaxRecombineAbsCocRadius - 1.0))
```

<a id="sym-919113"></a>

## AccumulateSample

Shaders/Private/DiaphragmDOF/DOFGatherAccumulator.ush, строка 396 · function

```
void AccumulateSample(inout FGatherAccumulator Accumulator,in FGatherSample A,float Weight)
```

AST · строки 396–432

```
398 Ветка препроцессора — #if DIM_LAYER_PROCESSING == LAYER_PROCESSING_FOREGROUND_ONLY
399   Если (!IsForeground(A.CocRadius))
401     Записывает в A.Intersection значение 0.0
403   Обновляет A.Intersection операцией *= с saturate((-A.CocRadius) - (Accumulator.GatherParameters.MaxRecombineAbsCocRadius - 1.0))
405   Ветка препроцессора — #elif DIM_LAYER_PROCESSING == LAYER_PROCESSING_BACKGROUND_ONLY
406     Если (IsForeground(A.CocRadius))
408       Записывает в A.Intersection значение 0.0
410     Иначе
410       Если (Accumulator.bIsHoleFillingForForeground)
412         Записывает в A.Intersection значение 1.0
419 Объявляет — float IsInLayer1 = ComputeSampleLayer(Accumulator, A);
420 Объявляет — float IsInLayer0 = 1.0 - IsInLayer1;
422 Обновляет Accumulator.Layer[1] операцией += с A.Color * (IsInLayer1 * A.Intersection * Weight)
423 Обновляет Accumulator.LayerWeight[1] операцией += с IsInLayer1 * A.Intersection * Weight
424 Обновляет Accumulator.LayerSampleCount[1] операцией += с IsInLayer1
426 Обновляет Accumulator.Layer[0] операцией += с A.Color * (IsInLayer0 * A.Intersection * Weight)
427 Обновляет Accumulator.LayerWeight[0] операцией += с IsInLayer0 * A.Intersection * Weight
428 Обновляет Accumulator.LayerSampleCount[0] операцией += с IsInLayer0
430 Обновляет Accumulator.IntersectionSum операцией += с A.Intersection
431 Обновляет Accumulator.ForegroundSum операцией += с (IsForeground(A.CocRadius) ? 1.0 : 0.0) * saturate((-A.CocRadius) - (Accumulator.GatherParameters.MaxRecombineAbsCocRadius - 1.0))
```

<a id="sym-919114"></a>

## AccumulateCenterSample

Shaders/Private/DiaphragmDOF/DOFGatherAccumulator.ush, строка 435 · function

```
void AccumulateCenterSample(inout FGatherAccumulator Accumulator,in FGatherSample A)
```

AST · строки 435–447

```
438 Обновляет A.Intersection операцией *= с ComputeForegroundFading(Accumulator.GatherParameters, A.CocRadius)
441 Ветка препроцессора — #if 1
442   Объявляет — float WeightA = ComputeSampleWeight(A.CocRadius);
443   Вызывает AccumulateSample(Accumulator, A, WeightA)
444   Записывает в Accumulator.bIsHoleFillingForForeground значение IsForeground(A.CocRadius)
445   Записывает в Accumulator.CenterCocRadius значение A.CocRadius
```

<a id="sym-919115"></a>

## AccumulateCenterSampleAsItsOwnRing

Shaders/Private/DiaphragmDOF/DOFGatherAccumulator.ush, строка 449 · function

```
void AccumulateCenterSampleAsItsOwnRing(inout FGatherAccumulator Accumulator,in FGatherSample A)
```

Передаёт управление AccumulateCenterSample с аргументами /* inout */ Accumulator, A. Сам вызов записан как отдельная инструкция.

AST · строки 449–452

```
451 Вызывает AccumulateCenterSample(/* inout */ Accumulator, A)
```

<a id="sym-919116"></a>

## AmendAccumulatedRingsWeight

Shaders/Private/DiaphragmDOF/DOFGatherAccumulator.ush, строка 455 · function

```
void AmendAccumulatedRingsWeight(inout FGatherAccumulator Accumulator,in FGatherInputParameters NewGatherParameters,float AccumulatedWeightMultiplier)
```

AST · строки 455–461

```
459 Пустое тело функции.
```

<a id="sym-919117"></a>

## StartRingSamples

Shaders/Private/DiaphragmDOF/DOFGatherAccumulator.ush, строка 463 · function

```
void StartRingSamples(inout FGatherAccumulator Accumulator,in FGatherRingInfos RingInfos)
```

AST · строки 463–466

```
464 Пустое тело функции.
```

<a id="sym-919118"></a>

## AccumulateMirrorSamples

Shaders/Private/DiaphragmDOF/DOFGatherAccumulator.ush, строка 469 · function

```
void AccumulateMirrorSamples(inout FGatherAccumulator Accumulator,in FGatherSample A,in FGatherSample B)
```

AST · строки 469–499

```
471 Объявляет — float WeightA = ComputeSampleWeight(A.CocRadius);
472 Объявляет — float WeightB = ComputeSampleWeight(B.CocRadius);
475 Ветка препроцессора — #if DIM_LAYER_PROCESSING == LAYER_PROCESSING_FOREGROUND_ONLY
478   Обновляет A.Intersection операцией *= с ComputeForegroundFading(Accumulator.GatherParameters, A.CocRadius)
479   Обновляет B.Intersection операцией *= с ComputeForegroundFading(Accumulator.GatherParameters, B.CocRadius)
482   Если (B.CocRadius > A.CocRadius)
484     Записывает в B.Intersection значение A.Intersection
485     Записывает в B.CocRadius значение A.CocRadius
486     Записывает в WeightB значение WeightA
488   Иначе
490     Записывает в A.Intersection значение B.Intersection
491     Записывает в A.CocRadius значение B.CocRadius
492     Записывает в WeightA значение WeightB
497 Вызывает AccumulateSample(Accumulator, A, WeightA)
498 Вызывает AccumulateSample(Accumulator, B, WeightB)
```

<a id="sym-919119"></a>

## EndRingSamples

Shaders/Private/DiaphragmDOF/DOFGatherAccumulator.ush, строка 501 · function

```
void EndRingSamples(inout FGatherAccumulator Accumulator,in FGatherRingInfos RingInfos)
```

AST · строки 501–504

```
502 Пустое тело функции.
```

<a id="sym-919120"></a>

## ResolveAccumulatorOutputs

Shaders/Private/DiaphragmDOF/DOFGatherAccumulator.ush, строка 507 · function

```
void ResolveAccumulatorOutputs(in FGatherAccumulator Accumulator,in FGatherResolveInfos GatherResolveInfos,out FAccumulatorOutput Output)
```

AST · строки 507–557

```
513 Записывает в Output значение CreateAccumulatorOutput()
516 Объявляет — float TotalSampleCount = GatherResolveInfos.SamplesCount;
521 Объявляет — float KernelWeight = ComputeSampleWeight(Accumulator.GatherParameters.KernelRadius * ((Accumulator.GatherParameters.RingCount + 0.5) / Accumulator.GatherParameters.RingCount));
522 Объявляет — float KernelArea = rcp(KernelWeight);
523 Объявляет — float Layer0Opacity = saturate( (Accumulator.LayerWeight[1] == 0 ? 1 : 0) + ((1.0 / float(TotalSampleCount)) * KernelArea * Accumulator.LayerWeight[0]));
527 Ветка препроцессора — #if 1
528   Записывает в Output.ForegroundColor значение lerp( Accumulator.Layer[1] * SafeRcp(Accumulator.LayerWeight[1]), Accumulator.Layer[0] * SafeRcp(Accumulator.LayerWeight[0]), Layer0Opacity)
533   Ветка препроцессора — #else
534     Записывает в Output.ForegroundColor значение (Accumulator.Layer[0] + Accumulator.Layer[1]) * SafeRcp(Accumulator.LayerWeight[0] + Accumulator.LayerWeight[1])
538 Ветка препроцессора — #if 0
539   Записывает в Output.ForegroundAlpha значение saturate(Accumulator.IntersectionSum / float(TotalSampleCount))
541   Ветка препроцессора — #else
544     Записывает в Output.ForegroundAlpha значение Accumulator.ForegroundSum * rcp(float(TotalSampleCount))
548     Записывает в Output.ForegroundAlpha значение (Accumulator.LayerWeight[0] + Accumulator.LayerWeight[1]) > 0.0 ? Output.ForegroundAlpha : 0.0
552 Записывает в Output.BackgroundColor значение Output.ForegroundColor
556 Записывает в Output.BackgroundWeight значение Accumulator.LayerWeight[0] + Accumulator.LayerWeight[1]
```

<a id="sym-919121"></a>

## AccumulateSample

Shaders/Private/DiaphragmDOF/DOFGatherAccumulator.ush, строка 620 · function

```
void AccumulateSample(inout FGatherAccumulator Accumulator,in FGatherSample A,float Weight)
```

AST · строки 620–686

```
622 Ветка препроцессора — #if DIM_LAYER_PROCESSING == LAYER_PROCESSING_BACKGROUND_ONLY
623   Если (IsForeground(A.CocRadius))
625     Записывает в A.Intersection значение 0.0
636 Объявляет — float IsConsidered = IsConsideredCocRadius(Accumulator.GatherParameters, A.CocRadius);
639 Объявляет — float bBelongsToPrevious = saturate(A.CocRadius - Accumulator.BorderingRadius + 0.5);
641 Ветка препроцессора — #if CONFIG_ACCUMULATOR_FULL_ALU
642   Записывает в bBelongsToPrevious значение smoothstep(0.0, 1.0, bBelongsToPrevious)
646 Если (Accumulator.bIsFirstRing)
648   Записывает в bBelongsToPrevious значение 0.0
651 Объявляет — float bBelongsToCurrent = 1.0 - bBelongsToPrevious;
653 Ветка препроцессора — #if CONFIG_LAYER_GATHERING
654   Если (!Accumulator.bIsFirstRing)
656     Объявляет — float M = 1;
657     Обновляет M операцией *= с 1 - saturate(A.CocRadius - Accumulator.FarBorderingRadius + 0.5)
658     Обновляет M операцией *= с saturate(A.CocRadius - Accumulator.CloseBorderingRadius + 0.5)
660     Обновляет bBelongsToCurrent операцией *= с saturate(A.CocRadius - Accumulator.CloseBorderingRadius + 0.5)
661     Обновляет bBelongsToPrevious операцией *= с 1 - saturate(A.CocRadius - Accumulator.FarBorderingRadius + 0.5)
665 Объявляет — float CurrentWeight = (A.Intersection * IsConsidered * Weight) * bBelongsToCurrent;
667 Обновляет Accumulator.CurrentColor операцией += с A.Color * CurrentWeight
668 Обновляет Accumulator.CurrentCocRadius операцией += с A.CocRadius * CurrentWeight
669 Обновляет Accumulator.CurrentCocRadiusSquare операцией += с A.CocRadius * (A.CocRadius * CurrentWeight)
670 Обновляет Accumulator.CurrentWeight операцией += с CurrentWeight
672 Объявляет — float PreviousWeight = (A.Intersection * IsConsidered * Weight) * bBelongsToPrevious;
674 Обновляет Accumulator.PreviousColor операцией += с A.Color * PreviousWeight
675 Обновляет Accumulator.PreviousCocRadius операцией += с A.CocRadius * PreviousWeight
676 Обновляет Accumulator.PreviousCocRadiusSquare операцией += с A.CocRadius * (A.CocRadius * PreviousWeight)
677 Обновляет Accumulator.PreviousWeight операцией += с PreviousWeight
681 Объявляет — float SampleTranslucency = saturate(A.CocRadius - Accumulator.BorderingRadius);
684 Обновляет Accumulator.CurrentTranslucency операцией += с SampleTranslucency
```

<a id="sym-919122"></a>

## MergeCurrentBucketIntoPreviousBucket

Shaders/Private/DiaphragmDOF/DOFGatherAccumulator.ush, строка 689 · function

```
void MergeCurrentBucketIntoPreviousBucket(inout FGatherAccumulator Accumulator,float SampleCount)
```

AST · строки 689–717

```
693 Если (Accumulator.CurrentWeight == 0.0)
695   Завершает вызов без значения
699 Объявляет — float CurrentRingOpacity = saturate(1 - Accumulator.CurrentTranslucency * rcp(SampleCount));
702 Объявляет — float PreviousCocRadius = Accumulator.PreviousCocRadius * rcp(Accumulator.PreviousWeight);
703 Объявляет — float CurrentCocRadius = Accumulator.CurrentCocRadius * rcp(Accumulator.CurrentWeight);
707 Объявляет — float bOccludingCoc = saturate((PreviousCocRadius - CurrentCocRadius));
710 Объявляет — float PreviousBucketFactor = (Accumulator.PreviousWeight == 0.0) ? 0.0 : (1.0 - CurrentRingOpacity * bOccludingCoc);
713 Записывает в Accumulator.PreviousColor значение Accumulator.PreviousColor * PreviousBucketFactor + Accumulator.CurrentColor
714 Записывает в Accumulator.PreviousCocRadius значение Accumulator.PreviousCocRadius * PreviousBucketFactor + Accumulator.CurrentCocRadius
715 Записывает в Accumulator.PreviousCocRadiusSquare значение Accumulator.PreviousCocRadiusSquare * PreviousBucketFactor + Accumulator.CurrentCocRadiusSquare
716 Записывает в Accumulator.PreviousWeight значение Accumulator.PreviousWeight * PreviousBucketFactor + Accumulator.CurrentWeight
```

<a id="sym-919123"></a>

## AccumulateCenterSample

Shaders/Private/DiaphragmDOF/DOFGatherAccumulator.ush, строка 720 · function

```
void AccumulateCenterSample(inout FGatherAccumulator Accumulator,in FGatherSample A)
```

AST · строки 720–724

```
722 Объявляет — float WeightA = ComputeSampleWeight(A.CocRadius);
723 Вызывает AccumulateSample(Accumulator, A, WeightA)
```

<a id="sym-919124"></a>

## AccumulateCenterSampleAsItsOwnRing

Shaders/Private/DiaphragmDOF/DOFGatherAccumulator.ush, строка 727 · function

```
void AccumulateCenterSampleAsItsOwnRing(inout FGatherAccumulator Accumulator,in FGatherSample A)
```

AST · строки 727–742

```
730 Объявляет — const float CocRadiusError = CONFIG_COC_RADIUS_CORRECTION ? 1.0 : 0.0;
733 Записывает в Accumulator.BorderingRadius значение (0.5 + CocRadiusError) * Accumulator.GatherParameters.KernelRadius * rcp(0.5 + Accumulator.GatherParameters.RingCount)
736 Записывает в Accumulator.bIsFirstRing значение LARGEST_RINGS_FIRST == 0
739 Вызывает AccumulateCenterSample(Accumulator, A)
741 Вызывает MergeCurrentBucketIntoPreviousBucket(Accumulator, 1.0)
```

<a id="sym-919125"></a>

## AmendAccumulatedRingsWeight

Shaders/Private/DiaphragmDOF/DOFGatherAccumulator.ush, строка 745 · function

```
void AmendAccumulatedRingsWeight(inout FGatherAccumulator Accumulator,in FGatherInputParameters NewGatherParameters,float AccumulatedWeightMultiplier)
```

AST · строки 745–755

```
750 Записывает в Accumulator.GatherParameters значение NewGatherParameters
751 Обновляет Accumulator.PreviousColor операцией *= с AccumulatedWeightMultiplier
752 Обновляет Accumulator.PreviousCocRadius операцией *= с AccumulatedWeightMultiplier
753 Обновляет Accumulator.PreviousCocRadiusSquare операцией *= с AccumulatedWeightMultiplier
754 Обновляет Accumulator.PreviousWeight операцией *= с AccumulatedWeightMultiplier
```

<a id="sym-919126"></a>

## StartRingSamples

Shaders/Private/DiaphragmDOF/DOFGatherAccumulator.ush, строка 758 · function

```
void StartRingSamples(inout FGatherAccumulator Accumulator,in FGatherRingInfos RingInfos)
```

AST · строки 758–772

```
760 Записывает в Accumulator.bIsFirstRing значение RingInfos.bIsFirstRing
763 Объявляет — const float CocRadiusError = CONFIG_COC_RADIUS_CORRECTION ? 1.0 : 0.0;
765 Записывает в Accumulator.BorderingRadius значение (RingInfos.RingId + (1.5 + CocRadiusError)) * (Accumulator.GatherParameters.KernelRadius * rcp(0.5 + Accumulator.GatherParameters.RingCount))
767 Ветка препроцессора — #if CONFIG_SGPR_HINTS
769   Записывает в Accumulator.BorderingRadius значение ToScalarMemory(Accumulator.BorderingRadius)
```

<a id="sym-919127"></a>

## AccumulateMirrorSamples

Shaders/Private/DiaphragmDOF/DOFGatherAccumulator.ush, строка 775 · function

```
void AccumulateMirrorSamples(inout FGatherAccumulator Accumulator,in FGatherSample A,in FGatherSample B)
```

AST · строки 775–785

```
780 Объявляет — float WeightA = ComputeSampleWeight(A.CocRadius);
781 Объявляет — float WeightB = ComputeSampleWeight(B.CocRadius);
783 Вызывает AccumulateSample(Accumulator, A, WeightA)
784 Вызывает AccumulateSample(Accumulator, B, WeightB)
```

<a id="sym-919128"></a>

## EndRingSamples

Shaders/Private/DiaphragmDOF/DOFGatherAccumulator.ush, строка 788 · function

```
void EndRingSamples(inout FGatherAccumulator Accumulator,in FGatherRingInfos RingInfos)
```

AST · строки 788–809

```
790 Если (static_condition(RingInfos.bIsFirstRing))
793   Записывает в Accumulator.PreviousColor значение Accumulator.CurrentColor
794   Записывает в Accumulator.PreviousCocRadius значение Accumulator.CurrentCocRadius
795   Записывает в Accumulator.PreviousCocRadiusSquare значение Accumulator.CurrentCocRadiusSquare
796   Записывает в Accumulator.PreviousWeight значение Accumulator.CurrentWeight
798 Иначе
800   Вызывает MergeCurrentBucketIntoPreviousBucket(Accumulator, RingInfos.SampleCount)
804 Записывает в Accumulator.CurrentColor значение 0
805 Записывает в Accumulator.CurrentCocRadius значение 0
806 Записывает в Accumulator.CurrentCocRadiusSquare значение 0
807 Записывает в Accumulator.CurrentWeight значение 0
808 Записывает в Accumulator.CurrentTranslucency значение 0
```

<a id="sym-919129"></a>

## ResolveAccumulatorOutputs

Shaders/Private/DiaphragmDOF/DOFGatherAccumulator.ush, строка 812 · function

```
void ResolveAccumulatorOutputs(in FGatherAccumulator Accumulator,in FGatherResolveInfos GatherResolveInfos,out FAccumulatorOutput Output)
```

AST · строки 812–829

```
818 Записывает в Output значение CreateAccumulatorOutput()
820 Объявляет — float InvWeight = SafeRcp(Accumulator.PreviousWeight);
824 Записывает в Output.BackgroundColor значение Accumulator.PreviousColor * InvWeight
825 Записывает в Output.BackgroundWeight значение Accumulator.PreviousWeight
827 Записывает в Output.BackgroundCocAvgAndSquareAvg.x значение Accumulator.PreviousCocRadius * InvWeight
828 Записывает в Output.BackgroundCocAvgAndSquareAvg.y значение Accumulator.PreviousCocRadiusSquare * InvWeight
```

<a id="sym-919130"></a>

## ComputeSampleWeight

Shaders/Private/DiaphragmDOF/DOFGatherCommon.ush, строка 273 · function

```
float ComputeSampleWeight(float CocRadius)
```

AST · строки 273–282

```
275 Ветка препроцессора — #if CONFIG_WEIGHT_SAMPLE_FROM_COC
276   Объявляет — const float PixelRadius = 0.25;
277   Возвращает min(rcp(PI * CocRadius * CocRadius), rcp(PI * PixelRadius * PixelRadius))
279   Ветка препроцессора — #else
280     Возвращает 1.0
```

<a id="sym-919131"></a>

## IsConsideredCocRadius

Shaders/Private/DiaphragmDOF/DOFGatherCommon.ush, строка 425 · function

```
float IsConsideredCocRadius(in const FGatherInputParameters GatherParameters,float SampleCocRadius)
```

AST · строки 425–434

```
430 Возвращает ( SaturateWithAffineTransformation(SampleCocRadius, GatherParameters.ConsiderCocRadiusAffineTransformation0) * SaturateWithAffineTransformation(SampleCocRadius, GatherParameters.ConsiderCocRadiusAffineTransformation1) * SaturateWithAffineTransformation(abs(SampleCocRadius), GatherParameters.ConsiderAbsCocRadiusAffineTransformation))
```

<a id="sym-919132"></a>

## CreateAccumulatorOutput

Shaders/Private/DiaphragmDOF/DOFGatherCommon.ush, строка 437 · function

```
FAccumulatorOutput CreateAccumulatorOutput()
```

AST · строки 437–450

```
439 Объявляет — FAccumulatorOutput AccumulatorOutput;
440 Записывает в AccumulatorOutput.ForegroundColor значение 0
441 Записывает в AccumulatorOutput.ForegroundAlpha значение 0
442 Записывает в AccumulatorOutput.ForegroundHoleFillingColor значение 0
443 Записывает в AccumulatorOutput.ForegroundHoleFillingAlpha значение 1
444 Записывает в AccumulatorOutput.BackgroundColor значение 0
445 Записывает в AccumulatorOutput.BackgroundWeight значение 0
446 Записывает в AccumulatorOutput.BackgroundCocAvgAndSquareAvg значение 0
447 Записывает в AccumulatorOutput.SlightFocusColor значение 0
448 Записывает в AccumulatorOutput.SlightFocusOpacity значение 0
449 Возвращает AccumulatorOutput
```

<a id="sym-919133"></a>

## GetDiskSampleOnUnitCirle

Shaders/Private/DiaphragmDOF/DOFGatherKernel.ush, строка 37 · function

```
float2 GetDiskSampleOnUnitCirle(uint RingId,uint RingSampleIteration,uint RingSampleId)
```

AST · строки 37–54

```
39 Объявляет — float SampleRingPos = RingSampleId;
43 Ветка препроцессора — #if 1
44   Обновляет SampleRingPos операцией += с (RingId - 2 * (RingId / 2)) * 0.5
47 Ветка препроцессора — #if CONFIG_SLIGHT_RING_ROTATION
48   Обновляет SampleRingPos операцией += с (RingId + 1) * 0.2
51 Объявляет — float SampleAngle = PI * SampleRingPos / float(RingSampleIteration);
53 Возвращает float2(cos(SampleAngle), sin(SampleAngle))
```

<a id="sym-919134"></a>

## GetSampleRotationMatrix

Shaders/Private/DiaphragmDOF/DOFGatherKernel.ush, строка 57 · function

```
float2x2 GetSampleRotationMatrix(uint RingSampleIteration)
```

AST · строки 57–67

```
59 Объявляет — float RotationAngle = PI / float(RingSampleIteration);
61 Объявляет — float C = cos(RotationAngle);
62 Объявляет — float S = sin(RotationAngle);
64 Возвращает float2x2( float2( C, S), float2(-S, C))
```

<a id="sym-919135"></a>

## AmendAccumulatedRingsWeight

Shaders/Private/DiaphragmDOF/DOFGatherKernel.ush, строка 77 · function

```
void AmendAccumulatedRingsWeight(inout FFastAccumulatorOutput FastAccumulator,const float AccumulatedWeightMultiplier)
```

AST · строки 77–80

```
79 Обновляет FastAccumulator.Color операцией *= с AccumulatedWeightMultiplier
```

<a id="sym-919136"></a>

## ComputeSampleIntersection

Shaders/Private/DiaphragmDOF/DOFGatherKernel.ush, строка 120 · function

```
float ComputeSampleIntersection(FPrivateKernelSharedScope KernelScope,float SampleCocRadius,float SampleDistance)
```

AST · строки 120–155

```
123 Ветка препроцессора — #if 1
126   Объявляет — const float Offset = 0.5;
128   Ветка препроцессора — #if DIM_LAYER_PROCESSING == LAYER_PROCESSING_SLIGHT_OUT_OF_FOCUS
132     Объявляет — const float Multiplier = 4.0;
133     Ветка препроцессора — #else
134       Объявляет — const float Multiplier = KernelScope.IntersectionMultiplier;
137   Возвращает saturate((abs(SampleCocRadius) - SampleDistance) * Multiplier + Offset)
140   Ветка препроцессора — #elif 0
142     Объявляет — const float IntersectionSharpen = 0.5 * 0.5;
145     Возвращает saturate((abs(SampleCocRadius) - SampleDistance) * IntersectionSharpen)
147     Ветка препроцессора — #else // Hard cut of.
148       Если (SampleDistance > abs(SampleCocRadius))
150         Возвращает 0.0
152       Возвращает 1.0
```

<a id="sym-919137"></a>

## GetRingSamplingPairCount

Shaders/Private/DiaphragmDOF/DOFGatherKernel.ush, строка 159 · function

```
uint GetRingSamplingPairCount(const uint KernelSamplingDensityMode,uint RingId)
```

AST · строки 159–169

```
161 Если (static_condition(KernelSamplingDensityMode == KERNEL_DENSITY_CONSTANT_HEXAWEB) || static_condition(KernelSamplingDensityMode == KERNEL_DENSITY_LOWER_IN_CENTER_HEXAWEB))
164   Возвращает (RingId + 1) * 3
168 Возвращает (RingId + 1) * 4
```

<a id="sym-919138"></a>

## GetKernelSampleCount

Shaders/Private/DiaphragmDOF/DOFGatherKernel.ush, строка 172 · function

```
uint GetKernelSampleCount(const uint KernelSamplingDensityMode,uint RingCount)
```

AST · строки 172–182

```
174 Если (static_condition(KernelSamplingDensityMode == KERNEL_DENSITY_CONSTANT_HEXAWEB) || static_condition(KernelSamplingDensityMode == KERNEL_DENSITY_LOWER_IN_CENTER_HEXAWEB))
177   Возвращает 1 + 3 * RingCount * (RingCount + 1)
181 Возвращает 1 + 4 * RingCount * (RingCount + 1)
```

<a id="sym-919139"></a>

## FetchGatherSample

Shaders/Private/DiaphragmDOF/DOFGatherKernel.ush, строка 186 · function

```
FGatherSample FetchGatherSample(in FPrivateKernelSharedScope KernelScope,float2 SampleUV)
```

AST · строки 186–246

```
188 Ветка препроцессора — #if CONFIG_MIRRORED_SAMPLER
190   Записывает в SampleUV значение max(SampleUV, -SampleUV)
191   Ветка препроцессора — #if CONFIG_CLAMP_INPUT_BUFFER_UV
192     Записывает в SampleUV значение min(SampleUV, 2.0 * KernelScope.GatherInputMaxUV - SampleUV)
193     Ветка препроцессора — #else
194       Записывает в SampleUV значение min(SampleUV, 2.0 - SampleUV)
197   Ветка препроцессора — #elif CONFIG_CLAMP_INPUT_BUFFER_UV
199     Записывает в SampleUV значение min(SampleUV, KernelScope.GatherInputMaxUV)
203 Записывает в SampleUV значение min(SampleUV, KernelScope.GatherInputMaxUV)
205 Объявляет — float4 RawSample0 = 0;
206 Объявляет — float4 RawSample1 = 0;
208 Если (KernelScope.bBilinearSampleInput)
210   Записывает в RawSample0 значение GatherInput_SceneColor.SampleLevel( GlobalBilinearClampedSampler, SampleUV, KernelScope.GatherInputMipLevel)
212   Записывает в RawSample1 значение GatherInput_SeparateCoc.SampleLevel( GlobalBilinearClampedSampler, SampleUV, KernelScope.GatherInputMipLevel)
215 Иначе
217   Записывает в RawSample0 значение GatherInput_SceneColor.SampleLevel( GlobalPointClampedSampler, SampleUV, KernelScope.GatherInputMipLevel)
219   Записывает в RawSample1 значение GatherInput_SeparateCoc.SampleLevel( GlobalPointClampedSampler, SampleUV, KernelScope.GatherInputMipLevel)
223 Объявляет — FGatherSample Sample;
224 Ветка препроцессора — #if CONFIG_GATHER_INPUT_LAYOUT == GATHER_INPUT_LAYOUT_RGB_COC
226   Записывает в Sample.Color значение float4(RawSample0.rgb, 1)
227   Записывает в Sample.CocRadius значение RawSample0.a
229   Ветка препроцессора — #elif CONFIG_GATHER_INPUT_LAYOUT == GATHER_INPUT_LAYOUT_RGB_ALPHA_COC
231     Записывает в Sample.Color значение RawSample0
232     Записывает в Sample.CocRadius значение RawSample1.r
234     Ветка препроцессора — #elif CONFIG_GATHER_INPUT_LAYOUT == GATHER_INPUT_LAYOUT_RGB_SEPARATE_COC
236       Записывает в Sample.Color значение float4(RawSample0.rgb, 1)
237       Записывает в Sample.CocRadius значение RawSample1.r
239       Ветка препроцессора — #else
240         Операция — #error Unknown gather input layout.
243 Записывает в Sample.Distance значение 0.0
244 Записывает в Sample.Intersection значение 1.0
245 Возвращает Sample
```

<a id="sym-919140"></a>

## UpdateRuntimeKernelScope

Shaders/Private/DiaphragmDOF/DOFGatherKernel.ush, строка 250 · function

```
void UpdateRuntimeKernelScope(in FGatherInputParameters GatherParameters,inout FPrivateKernelSharedScope KernelScope)
```

AST · строки 250–361

```
255 Объявляет — const float UnitSampleRadius = rcp(GatherParameters.RingCount + 0.5);
258 Ветка препроцессора — #if CONFIG_MIP_LEVEL_METHOD == MIP_LEVEL_METHOD_INTERLEAVED_OFFSET
260   Объявляет — float2 RandomCircle = (0.48 * sqrt(GatherParameters.Random[0])) * float2(cos(2 * PI * GatherParameters.Random[1]), sin(2 * PI * GatherParameters.Random[1]));
262   Объявляет — float MipLevel = floor(0.5 + log2(GatherParameters.KernelRadius * UnitSampleRadius));
264   Ветка препроцессора — #elif CONFIG_MIP_LEVEL_METHOD == MIP_LEVEL_METHOD_CONSERVATIVE_NO_RANDOM
265     Объявляет — float2 RandomCircle = 0;
267     Объявляет — float MipLevel = ceil(log2(GatherParameters.KernelRadius * UnitSampleRadius));
269     Ветка препроцессора — #else
270       Операция — #error Unknown mip level technic.
275 Ветка препроцессора — #if DEBUG_NO_RANDOM_OFFSET
276   Записывает в RandomCircle значение 0
280 Ветка препроцессора — #if DEBUG_FORCE_GATHER_HIGHEST_MIP_LEVEL
281   Записывает в MipLevel значение 0
285 Если (static_condition(KernelScope.bKenrelHasEnoughSamples))
287   Записывает в MipLevel значение 0
291 Объявляет — float KernelRandomRange = GatherParameters.KernelRadius * UnitSampleRadius;
292 Если (static_condition(KernelScope.bBilinearSampleInput))
294   Записывает в KernelRandomRange значение max(GatherParameters.KernelRadius - GatherParameters.MaxRingCount - pow(2.0, uint(MipLevel)), 0.0) * UnitSampleRadius
298 Если (static_condition(KernelScope.bKenrelHasEnoughSamples))
300   Записывает в KernelRandomRange значение 0
303 Записывает в KernelScope.KernelCenterUV значение GatherParameters.InputBufferCenterUV + (RandomCircle * KernelRandomRange) * GatherInputSize.zw
305 Записывает в KernelScope.PetzvalTransform значение 0
306 Если (Petzval != 0)
308   Объявляет — const float2 BokehCenter = GatherParameters.ViewportUV * 2.0 - 1.0;
310   Объявляет — const float Radius = PetzvalExclusionBoxRadius * min(PetzvalExclusionBoxExtents.x, PetzvalExclusionBoxExtents.y);
311   Объявляет — const float2 BoxToBokeh = sign(BokehCenter) * max(abs(BokehCenter) - PetzvalExclusionBoxExtents + Radius, 0.0);
312   Объявляет — float BokehDistance = max(0.0, length(BoxToBokeh));
313   Объявляет — const float2 Normal = BoxToBokeh / BokehDistance;
314   Записывает в BokehDistance значение max(0.0, BokehDistance - Radius)
316   Если (BokehDistance > 0)
318     Объявляет — const float PetzvalIntensity = pow(BokehDistance, PetzvalFalloffPower);
320     Объявляет — const float PetzvalStretchFactor = rcp(1 + abs(Petzval) * PetzvalIntensity);
322     Объявляет — const float2 Tangent = float2(Normal.y, -Normal.x);
323     Объявляет — const float2x2 ToSagittalSpace = {Normal.x, Normal.y, Tangent.x, Tangent.y};
324     Объявляет — bool bMask = Petzval > 0;
325     Объявляет — const float2x2 Scale = { bMask ? PetzvalStretchFactor : 1.0, // Sagittal 0.0, 0.0, !bMask ? PetzvalStretchFactor : 1.0 // Tangential };
330     Записывает в KernelScope.PetzvalTransform значение mul(mul(ToSagittalSpace, Scale), transpose(ToSagittalSpace))
332   Иначе
334     Объявляет — const float2x2 Identity = { 1, 0, 0, 1 };
335     Записывает в KernelScope.PetzvalTransform значение Identity
339 Записывает в KernelScope.SampleCountToSamplePosition значение GatherParameters.KernelRadius * UnitSampleRadius
341 Объявляет — float MipTexelSize = pow(2.0, uint(MipLevel));
342 Записывает в KernelScope.GatherInputMaxUV значение (GatherInputViewportSize.xy - 0.5 * MipTexelSize) * GatherInputSize.zw
343 Записывает в KernelScope.GatherInputMipLevel значение MipLevel
344 Записывает в KernelScope.IntersectionMultiplier значение rcp(MipTexelSize)
347 Если (static_condition(KernelScope.bKenrelHasEnoughSamples))
349   Записывает в KernelScope.SampleCountToSamplePosition значение 1
353 Ветка препроцессора — #if CONFIG_SGPR_HINTS
355   Записывает в KernelScope.SampleCountToSamplePosition значение ToScalarMemory(KernelScope.SampleCountToSamplePosition)
356   Записывает в KernelScope.GatherInputMaxUV значение ToScalarMemory(KernelScope.GatherInputMaxUV)
357   Записывает в KernelScope.GatherInputMipLevel значение ToScalarMemory(KernelScope.GatherInputMipLevel)
358   Записывает в KernelScope.IntersectionMultiplier значение ToScalarMemory(KernelScope.IntersectionMultiplier)
```

<a id="sym-919141"></a>

## ApplyApproxPetzval

Shaders/Private/DiaphragmDOF/DOFGatherKernel.ush, строка 368 · function

```
float2 ApplyApproxPetzval(in FPrivateKernelSharedScope KernelScope,float2 SampleUV)
```

AST с фрагментами · строки 368–380

```
370 Ветка препроцессора — #if CONFIG_PETZVAL
371   Если (Petzval != 0)
373     Возвращает mul(SampleUV, KernelScope.PetzvalTransform)
375   Фрагмент с неоднозначным синтаксисом — else
378 Возвращает SampleUV
```

<a id="sym-919142"></a>

## SampleConstFromBatchConst

Shaders/Private/DiaphragmDOF/DOFGatherKernel.ush, строка 383 · function

```
float2 SampleConstFromBatchConst(const uint BatchSampleId,float2 BatchConst)
```

AST · строки 383–398

```
395 Если (BatchSampleId == 1)
396   Возвращает float2(-BatchConst.y, BatchConst.x)
397 Возвращает BatchConst
```

<a id="sym-919143"></a>

## GatherRingSamples

Shaders/Private/DiaphragmDOF/DOFGatherKernel.ush, строка 402 · function

```
void GatherRingSamples(in FGatherInputParameters GatherParameters,in FPrivateKernelSharedScope KernelScope,in uint RingId,in bool bIsFirstRing,inout FGatherAccumulator Accumulator,inout FFastAccumulatorOutput FastAccumulator)
```

AST с фрагментами · строки 402–606

```
411 Объявляет — const uint RingSamplePairCount = GetRingSamplingPairCount(GatherParameters.KernelSamplingDensityMode, RingId);
415 Объявляет — const uint SamplePairBatchSize = (RingSamplePairCount % 2) ? 1 : 2;
418 Объявляет — const uint BatchCount = RingSamplePairCount / SamplePairBatchSize;
421 Объявляет — const uint RingDistance = uint(RingId + 1);
423 Объявляет — float RingRadius = ToScalarMemory(RingDistance * KernelScope.SampleCountToSamplePosition);
425 Ветка препроцессора — #if CONFIG_SGPR_HINTS
427   Записывает в GatherParameters.KernelRadius значение ToScalarMemory(GatherParameters.KernelRadius)
432 Объявляет — const float2x2 SampleRotationMatrix = GetSampleRotationMatrix(RingSamplePairCount);
435 Объявляет — const float2 FirstCircleUnitPos = GetDiskSampleOnUnitCirle(RingId, RingSamplePairCount, /* BatchId = */ 0);
438 Объявляет — float2 FirstCircleSamplePosOffset = FirstCircleUnitPos * RingRadius;
441 Объявляет — float2 CurrentCircleUnitPos = FirstCircleUnitPos;
442 Объявляет — float2 CurrentCircleSamplePosOffset = FirstCircleSamplePosOffset;
444 Ветка препроцессора — #if CONFIG_SGPR_HINTS
446   Записывает в CurrentCircleUnitPos значение ToScalarMemory(CurrentCircleUnitPos)
447   Записывает в CurrentCircleSamplePosOffset значение ToScalarMemory(CurrentCircleSamplePosOffset)
452 Цикл — for (uint BatchId = 0; BatchId < BatchCount; BatchId++)
452   Операция — 
453 Ветка препроцессора — #if defined(WORKARROUND_UE_58394)
454   Операция — WORKARROUND_UE_58394
458 Записывает в CurrentCircleUnitPos значение mul(CurrentCircleUnitPos, SampleRotationMatrix)
459 Записывает в CurrentCircleSamplePosOffset значение mul(CurrentCircleSamplePosOffset, SampleRotationMatrix)
461 Ветка препроцессора — #if CONFIG_SGPR_HINTS
463   Записывает в CurrentCircleUnitPos значение ToScalarMemory(CurrentCircleUnitPos)
464   Записывает в CurrentCircleSamplePosOffset значение ToScalarMemory(CurrentCircleSamplePosOffset)
468 Объявляет — float2 BatchCirleUnitPos = CurrentCircleUnitPos;
469 Объявляет — float2 BatchCircleSamplePosOffset = CurrentCircleSamplePosOffset;
487 Объявляет — float2 BatchSquarePos;
488 Если (BatchId < RingDistance)
490   Записывает в BatchSquarePos.x значение RingDistance
491   Записывает в BatchSquarePos.y значение BatchId
493 Иначе
493   Если (BatchId < RingDistance * 3)
495     Записывает в BatchSquarePos.x значение float(RingDistance) - float(BatchId - RingDistance)
496     Записывает в BatchSquarePos.y значение RingDistance
498   Иначе
500     Записывает в BatchSquarePos.x значение -float(RingDistance)
501     Записывает в BatchSquarePos.y значение RingDistance - (BatchId - RingDistance * 3)
505 Цикл — for (uint BatchSampleId = 0; BatchSampleId < SamplePairBatchSize; BatchSampleId++)
508   Объявляет — float2 CirleUnitPos = SampleConstFromBatchConst(BatchSampleId, BatchCirleUnitPos);
509   Объявляет — const float2 SquarePos = SampleConstFromBatchConst(BatchSampleId, BatchSquarePos);
510   Объявляет — float2 CircleSamplePosOffset = SampleConstFromBatchConst(BatchSampleId, BatchCircleSamplePosOffset);
512   Объявляет — float2 SamplePosOffset[2];
513   Объявляет — float SampleDistance;
515   Ветка препроцессора — #if DIM_BOKEH_SIMULATION != BOKEH_SIMULATION_DISABLED && CONFIG_KERNEL_LAYOUT == KERNEL_LAYOUT_SCALABLE_DISK
517     Объявляет — const float2 LookUpUV[2] = { 0.5 + (0.5 + CONFIG_POINT_MIRROR_BOKEH * SquarePos) / float(BOKEH_LUT_SIZE), 0.5 + (0.5 - CONFIG_POINT_MIRROR_BOKEH * SquarePos) / float(BOKEH_LUT_SIZE), };
522     Записывает в SamplePosOffset[0] значение KernelScope.SampleCountToSamplePosition * BokehLUT.SampleLevel(GlobalBilinearWrappedSampler, LookUpUV[0], 0).xy
524     Ветка препроцессора — #if DIM_BOKEH_SIMULATION == BOKEH_SIMULATION_SIMMETRIC && 0
525       Записывает в SamplePosOffset[1] значение -SamplePosOffset[0]
526       Ветка препроцессора — #else
527         Записывает в SamplePosOffset[1] значение KernelScope.SampleCountToSamplePosition * BokehLUT.SampleLevel( GlobalBilinearWrappedSampler, LookUpUV[1], 0).xy
531     Записывает в SampleDistance значение RingRadius
533     Ветка препроцессора — #elif CONFIG_KERNEL_LAYOUT == KERNEL_LAYOUT_ALIGNED_SQUARE
536       Записывает в SamplePosOffset[0] значение SquarePos * KernelScope.SampleCountToSamplePosition
539       Если (static_condition(KernelScope.bKenrelHasEnoughSamples && (length(SquarePos) > GatherParameters.MaxRingCount + 0.5)))
541         Переходит к следующей итерации — continue;
544       Записывает в SamplePosOffset[1] значение -SamplePosOffset[0]
545       Записывает в SampleDistance значение length(SamplePosOffset[0] * float2(CocSqueeze, 1.0))
547       Ветка препроцессора — #elif CONFIG_KERNEL_LAYOUT == KERNEL_LAYOUT_SCALABLE_DISK
550         Записывает в SamplePosOffset[0] значение CircleSamplePosOffset
551         Обновляет SamplePosOffset[0].x операцией *= с CocInvSqueeze
553         Записывает в SamplePosOffset[1] значение -SamplePosOffset[0]
554         Записывает в SampleDistance значение RingRadius
556         Ветка препроцессора — #else
557           Операция — #error Unknown gathering kernel layout.
563   Объявляет — FGatherSample Sample[2];
564   Объявляет — UNROLL for (uint k = 0;
565   Операция — k < 2
565   Фрагмент с неоднозначным синтаксисом — k++)
567   Объявляет — const float SampleSign = (k == 0) ? 1.0 : -1.0;
569   Записывает в SamplePosOffset[k] значение ApplyApproxPetzval(KernelScope, SamplePosOffset[k])
572   Объявляет — float2 SampleUV = KernelScope.KernelCenterUV + SamplePosOffset[k] * GatherInputSize.zw;
575   Записывает в Sample[k] значение FetchGatherSample(KernelScope, SampleUV)
577   Ветка препроцессора — #if DIM_BOKEH_SIMULATION != BOKEH_SIMULATION_DISABLED && CONFIG_KERNEL_LAYOUT == KERNEL_LAYOUT_ALIGNED_SQUARE
579     Объявляет — const float LookUpRadius = 0.5 - 1.0 / float(BOKEH_LUT_SIZE);
581     Ветка препроцессора — #if DIM_BOKEH_SIMULATION == BOKEH_SIMULATION_SIMMETRIC
582       Объявляет — const float2 LookUpUV = LookUpRadius * CirleUnitPos;
583       Ветка препроцессора — #elif DIM_BOKEH_SIMULATION == BOKEH_SIMULATION_GENERAL
584         Объявляет — const float2 LookUpUV = (SampleSign * LookUpRadius) * CirleUnitPos;
585         Ветка препроцессора — #else
586           Операция — #error Unknown bokeh simulation.
589     Объявляет — float4 LookupSample = BokehLUT.SampleLevel(GlobalBilinearWrappedSampler, LookUpUV, 0);
590     Объявляет — float CocRadiusToBokehEdgeDistance = LookupSample.x;
592     Обновляет Sample[k].CocRadius операцией *= с CocRadiusToBokehEdgeDistance
596   Записывает в Sample[k].Distance значение SampleDistance
597   Записывает в Sample[k].Intersection значение ComputeSampleIntersection(KernelScope, Sample[k].CocRadius, SampleDistance)
599   Обновляет FastAccumulator.Color операцией += с Sample[k].Color
603   Вызывает AccumulateMirrorSamples(Accumulator, Sample[0], Sample[1])
```

<a id="sym-919144"></a>

## GatherRing

Shaders/Private/DiaphragmDOF/DOFGatherKernel.ush, строка 609 · function

```
void GatherRing(in FGatherInputParameters GatherParameters,in FPrivateKernelSharedScope KernelScope,in uint RingId,in bool bIsFirstRing,inout FGatherAccumulator Accumulator,inout FFastAccumulatorOutput FastAccumulator)
```

AST · строки 609–649

```
618 Объявляет — const uint RingSamplePairCount = GetRingSamplingPairCount(GatherParameters.KernelSamplingDensityMode, uint(RingId));
621 Объявляет — const uint RingDistance = uint(RingId + 1);
623 Объявляет — FGatherRingInfos RingInfos;
624 Записывает в RingInfos.RingId значение RingId
625 Записывает в RingInfos.bIsFirstRing значение bIsFirstRing
626 Записывает в RingInfos.Radius значение RingDistance * KernelScope.SampleCountToSamplePosition
627 Записывает в RingInfos.SampleCount значение RingSamplePairCount * 2
628 Записывает в RingInfos.Weight значение RingInfos.SampleCount * ComputeSampleWeight(RingInfos.Radius)
630 Ветка препроцессора — #if CONFIG_SGPR_HINTS
632   Записывает в RingInfos.Radius значение ToScalarMemory(RingInfos.Radius)
637 Вызывает StartRingSamples(Accumulator, RingInfos)
639 Вызывает GatherRingSamples( GatherParameters, KernelScope, RingId, bIsFirstRing, /* inout */ Accumulator, /* inout */ FastAccumulator)
648 Вызывает EndRingSamples(Accumulator, RingInfos)
```

<a id="sym-919145"></a>

## GatherSamplesAndResolve

Shaders/Private/DiaphragmDOF/DOFGatherKernel.ush, строка 652 · function

```
uint GatherSamplesAndResolve(in FGatherInputParameters GatherParameters,in FGatherAccumulator Accumulator,out FAccumulatorOutput AccumulatorOutput,out FFastAccumulatorOutput FastAccumulator)
```

AST с фрагментами · строки 652–1044

```
658 Объявляет — uint DebugGatherDensityChanges = 0;
660 Ветка препроцессора — #if DEBUG_FORCE_LOW_RING_COUNT
661   Записывает в GatherParameters.MaxRingCount значение 2
664 Объявляет — FPrivateKernelSharedScope KernelScope;
668 Записывает в KernelScope.bKenrelHasEnoughSamples значение DIM_LAYER_PROCESSING == LAYER_PROCESSING_SLIGHT_OUT_OF_FOCUS
669 Записывает в KernelScope.bBilinearSampleInput значение ( static_condition(GatherParameters.bFastGathering) && !KernelScope.bKenrelHasEnoughSamples)
675 Вызывает UpdateRuntimeKernelScope(GatherParameters, /* inout */ KernelScope)
678 Записывает в FastAccumulator.Color значение 0
681 Объявляет — const bool bLargestRingFirst = LARGEST_RINGS_FIRST || GatherParameters.KernelSamplingDensityMode != KERNEL_DENSITY_CONSTANT;
684 Если (!bLargestRingFirst)
686   Объявляет — FGatherSample CenterSample = FetchGatherSample(KernelScope, KernelScope.KernelCenterUV);
688   Вызывает AccumulateCenterSampleAsItsOwnRing(Accumulator, CenterSample)
689   Обновляет FastAccumulator.Color операцией += с CenterSample.Color
693 Объявляет — bool bIsFirstRing = LARGEST_RINGS_FIRST != 0;
695 Объявляет — FGatherResolveInfos GatherResolveInfos;
698 Объявляет — const float LargeKernelRadius = 1 + 2 * GatherParameters.MaxRingCount;
699 Объявляет — const float SmallKernelRadius = 1 + 2 * (GatherParameters.MaxRingCount - GatherParameters.DensityChangeRingCount);
701 Объявляет — const float RadiusDownScaleFactor = SmallKernelRadius / LargeKernelRadius;
706 Если (static_condition(GatherParameters.KernelSamplingDensityMode == KERNEL_DENSITY_CONSTANT) || static_condition(GatherParameters.KernelSamplingDensityMode == KERNEL_DENSITY_CONSTANT_HEXAWEB))
709   Ветка препроцессора — #if LARGEST_RINGS_FIRST
710     Цикл — for (int RingId = GatherParameters.MaxRingCount - 1; RingId >= 0; RingId--) #else
712       Цикл — for (int RingId = 0; RingId < int(GatherParameters.MaxRingCount); RingId++)
712         Операция — 
715   Вызывает GatherRing( GatherParameters, KernelScope, uint(RingId), bIsFirstRing, /* inout */ Accumulator, /* inout */ FastAccumulator)
723   Записывает в bIsFirstRing значение false
726   Записывает в GatherResolveInfos.SamplesCount значение GetKernelSampleCount(GatherParameters.KernelSamplingDensityMode, GatherParameters.MaxRingCount)
728 Иначе
728   Если (static_condition(GatherParameters.KernelSamplingDensityMode == KERNEL_DENSITY_CONSTANT_DYNAMIC_RING_COUNT))
730     Ветка препроцессора — #if LARGEST_RINGS_FIRST
731       Цикл — for (int RingId = GatherParameters.MaxRingCount - 1; RingId >= 0; RingId--) #else
733         Цикл — for (uint RingId = 0; RingId < uint(GatherParameters.MaxRingCount); RingId++)
733           Операция — 
736     Вызывает GatherRing( GatherParameters, KernelScope, uint(RingId), bIsFirstRing, /* inout */ Accumulator, /* inout */ FastAccumulator)
744     Записывает в bIsFirstRing значение false
747     Записывает в GatherResolveInfos.SamplesCount значение GetKernelSampleCount(GatherParameters.KernelSamplingDensityMode, GatherParameters.MaxRingCount)
749   Иначе
749     Если (static_condition(GatherParameters.KernelSamplingDensityMode == KERNEL_DENSITY_HIGHER_IN_CENTER_DISK))
753       Объявляет — int LowerRingId = GatherParameters.MaxRingCount - GatherParameters.DensityChangeRingCount;
755       Объявляет — int RingId;
757       Вызывает UNROLL_N(5)
758       Цикл — for (RingId = GatherParameters.MaxRingCount - 1; RingId >= LowerRingId; RingId--)
760         Вызывает GatherRing( GatherParameters, KernelScope, uint(RingId), bIsFirstRing, /* inout */ Accumulator, /* inout */ FastAccumulator)
768         Записывает в bIsFirstRing значение false
771       Объявляет — LOOP for (uint SamplingDensityChangeId = 0;
772       Операция — SamplingDensityChangeId < GatherParameters.MaxDensityChangeCount
772       Фрагмент с неоднозначным синтаксисом — SamplingDensityChangeId++)
774       Объявляет — float MipTexelSize = pow(2.0, uint(KernelScope.GatherInputMipLevel));
776       Объявляет — const float MinConvolutionRadius = GatherParameters.MaxRingCount;
777       Объявляет — const float SmallestConvolutionRadius = GatherParameters.KernelRadius * RadiusDownScaleFactor + MipTexelSize;
779       Объявляет — bool bChangeDensity = ( GatherParameters.KernelRadius * RadiusDownScaleFactor > MinConvolutionRadius && GatherParameters.MinIntersectableCocRadiusAbs < SmallestConvolutionRadius);
783       Вложенное определение — BRANCH
818       Операция — else { break
824 Вызывает UNROLL_N(5)
825 Цикл — for (; RingId >= 0; RingId--)
827   Вызывает GatherRing( GatherParameters, KernelScope, uint(RingId), /* bIsFirstRing = */ false, /* inout */ Accumulator, /* inout */ FastAccumulator)
837 Записывает в GatherResolveInfos.SamplesCount значение GetKernelSampleCount(GatherParameters.KernelSamplingDensityMode, GatherParameters.MaxRingCount)
```

<a id="sym-919146"></a>

## StoreAccumulatorOutput

Shaders/Private/DiaphragmDOF/DOFGatherPass.usf, строка 61 · function

```
void StoreAccumulatorOutput(in uint2 OutputPixelPosition,in FAccumulatorOutput AccumulatorOutput)
```

AST · строки 61–140

```
63 Если (any(OutputPixelPosition >= ViewportRect.zw))
64   Завершает вызов без значения
66 Объявляет — float4 OutScatterOcclusion = 0;
67 Ветка препроцессора — #if DIM_LAYER_PROCESSING == LAYER_PROCESSING_BACKGROUND_ONLY && CONFIG_GENERATE_SCATTER_OCCLUSION_BUFFER
69   Объявляет — float CocRadiusAvg = AccumulatorOutput.BackgroundCocAvgAndSquareAvg.x;
72   Объявляет — float CocRadiusVariance = max(0.0, AccumulatorOutput.BackgroundCocAvgAndSquareAvg.y - AccumulatorOutput.BackgroundCocAvgAndSquareAvg.x * AccumulatorOutput.BackgroundCocAvgAndSquareAvg.x);
75   Объявляет — float CocRadiusStdDeviation = sqrt(CocRadiusVariance);
77   Записывает в OutScatterOcclusion.x значение CocRadiusAvg
78   Записывает в OutScatterOcclusion.y значение max(CocRadiusVariance, 1)
83 Ветка препроцессора — #if CONFIG_DOF_ALPHA
85   Ветка препроцессора — #if DIM_LAYER_PROCESSING == LAYER_PROCESSING_FOREGROUND_ONLY
86     Записывает в ConvolutionOutput_SceneColor[OutputPixelPosition] значение AccumulatorOutput.ForegroundColor * AccumulatorOutput.ForegroundAlpha
87     Записывает в ConvolutionOutput_SeparateAlpha[OutputPixelPosition] значение AccumulatorOutput.ForegroundAlpha
89     Ветка препроцессора — #elif DIM_LAYER_PROCESSING == LAYER_PROCESSING_FOREGROUND_HOLE_FILLING
90       Записывает в ConvolutionOutput_SceneColor[OutputPixelPosition] значение AccumulatorOutput.ForegroundHoleFillingColor
91       Записывает в ConvolutionOutput_SeparateAlpha[OutputPixelPosition] значение AccumulatorOutput.ForegroundHoleFillingAlpha
93       Ветка препроцессора — #elif DIM_LAYER_PROCESSING == LAYER_PROCESSING_BACKGROUND_ONLY
94         Записывает в ConvolutionOutput_SceneColor[OutputPixelPosition] значение AccumulatorOutput.BackgroundColor
95         Записывает в ConvolutionOutput_SeparateAlpha[OutputPixelPosition] значение AccumulatorOutput.BackgroundWeight > 0 ? 1 : 0
97         Ветка препроцессора — #elif DIM_LAYER_PROCESSING == LAYER_PROCESSING_SLIGHT_OUT_OF_FOCUS
98           Записывает в ConvolutionOutput_SceneColor[OutputPixelPosition] значение float4( AccumulatorOutput.SlightFocusColor.rgb, AccumulatorOutput.SlightFocusOpacity)
102           Ветка препроцессора — #else
103             Операция — #error Unknown layer processing.
107   Ветка препроцессора — #else // !CONFIG_DOF_ALPHA
109     Ветка препроцессора — #if DIM_LAYER_PROCESSING == LAYER_PROCESSING_FOREGROUND_ONLY
110       Записывает в ConvolutionOutput_SceneColor[OutputPixelPosition] значение float4( AccumulatorOutput.ForegroundColor.rgb * AccumulatorOutput.ForegroundAlpha, AccumulatorOutput.ForegroundAlpha)
114       Ветка препроцессора — #elif DIM_LAYER_PROCESSING == LAYER_PROCESSING_FOREGROUND_HOLE_FILLING
115         Записывает в ConvolutionOutput_SceneColor[OutputPixelPosition] значение float4( AccumulatorOutput.ForegroundHoleFillingColor.rgb, AccumulatorOutput.ForegroundHoleFillingAlpha)
119         Ветка препроцессора — #elif DIM_LAYER_PROCESSING == LAYER_PROCESSING_BACKGROUND_ONLY
120           Записывает в ConvolutionOutput_SceneColor[OutputPixelPosition] значение float4( AccumulatorOutput.BackgroundColor.rgb, AccumulatorOutput.BackgroundWeight > 0 ? 1 : 0)
124           Ветка препроцессора — #elif DIM_LAYER_PROCESSING == LAYER_PROCESSING_SLIGHT_OUT_OF_FOCUS
125             Записывает в ConvolutionOutput_SceneColor[OutputPixelPosition] значение float4( AccumulatorOutput.SlightFocusColor.rgb, AccumulatorOutput.SlightFocusOpacity)
129             Ветка препроцессора — #else
130               Операция — #error Unknown layer processing.
136 Ветка препроцессора — #if CONFIG_GENERATE_SCATTER_OCCLUSION_BUFFER
137   Записывает в ScatterOcclusionOutput[OutputPixelPosition] значение OutScatterOcclusion
```

<a id="sym-919147"></a>

## StoreAccumulatorOutput

Shaders/Private/DiaphragmDOF/DOFGatherPass.usf, строка 303 · prototype

```
StoreAccumulatorOutput(OutputPixelPosition,AccumulatorOutput)
```

Вхождение вызова · строки 303–303

```
303 В теле другой функции вызывается StoreAccumulatorOutput(OutputPixelPosition, AccumulatorOutput). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919148"></a>

## GatherSamplesAndResolve

Shaders/Private/DiaphragmDOF/DOFGatherPass.usf, строка 329 · prototype

```
GatherSamplesAndResolve(GatherParameters,UnusedAccumulator,UnusedAccumulatorOutput,FastAccumulatorOutput)
```

Вхождение вызова · строки 329–329

```
329 В теле другой функции вызывается GatherSamplesAndResolve(GatherParameters, UnusedAccumulator, UnusedAccumulatorOutput, FastAccumulatorOutput). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919149"></a>

## StoreAccumulatorOutput

Shaders/Private/DiaphragmDOF/DOFGatherPass.usf, строка 363 · prototype

```
StoreAccumulatorOutput(OutputPixelPosition,AccumulatorOutput)
```

Вхождение вызова · строки 363–363

```
363 В теле другой функции вызывается StoreAccumulatorOutput(OutputPixelPosition, AccumulatorOutput). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919150"></a>

## StoreAccumulatorOutput

Shaders/Private/DiaphragmDOF/DOFGatherPass.usf, строка 458 · prototype

```
StoreAccumulatorOutput(OutputPixelPosition,AccumulatorOutput)
```

Вхождение вызова · строки 458–458

```
458 В теле другой функции вызывается StoreAccumulatorOutput(OutputPixelPosition, AccumulatorOutput). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919151"></a>

## InferGatherTileSuggestion

Shaders/Private/DiaphragmDOF/DOFGatherTileSuggest.ush, строка 44 · function

```
FGatheringTileSuggestion InferGatherTileSuggestion(in FCocTileSample CocTileInfos,const uint LayerProcessing)
```

AST · строки 44–142

```
48 Объявляет — FGatheringTileSuggestion OutSuggestion;
50 Объявляет — bool bIsComplexTile;
53 Записывает в OutSuggestion.MinIntersectableCocRadiusAbs значение EXTREMELY_LARGE_COC_RADIUS
55 Если (LayerProcessing == LAYER_PROCESSING_FOREGROUND_ONLY)
58   Записывает в OutSuggestion.MinCocRadiusAbs значение -CocTileInfos.FgdMaxCoc
61   Записывает в OutSuggestion.MaxCocRadiusAbs значение -CocTileInfos.FgdMinCoc
64   Записывает в OutSuggestion.ClosestCocRadius значение CocTileInfos.FgdMinCoc
66 Иначе
66   Если (LayerProcessing == LAYER_PROCESSING_FOREGROUND_HOLE_FILLING)
69     Записывает в OutSuggestion.MinCocRadiusAbs значение -CocTileInfos.FgdMaxCoc
73     Записывает в OutSuggestion.MaxCocRadiusAbs значение -CocTileInfos.FgdMinCoc
76     Записывает в OutSuggestion.ClosestCocRadius значение CocTileInfos.FgdMinCoc
78   Иначе
78     Если (LayerProcessing == LAYER_PROCESSING_BACKGROUND_ONLY)
81       Записывает в OutSuggestion.MinCocRadiusAbs значение CocTileInfos.BgdMinCoc
84       Записывает в OutSuggestion.MinIntersectableCocRadiusAbs значение CocTileInfos.BgdMinIntersectableCoc
87       Записывает в OutSuggestion.MaxCocRadiusAbs значение CocTileInfos.BgdMaxCoc
90       Записывает в OutSuggestion.ClosestCocRadius значение CocTileInfos.BgdMinCoc
92     Иначе
95       Если (CocTileInfos.FgdMinCoc == 0 && CocTileInfos.BgdMaxCoc == 0)
97         Записывает в OutSuggestion.MinCocRadiusAbs значение EXTREMELY_LARGE_COC_RADIUS
99       Иначе
99         Если (CocTileInfos.FgdMinCoc == 0)
101           Записывает в OutSuggestion.MinCocRadiusAbs значение CocTileInfos.BgdMinCoc
103         Иначе
103           Если (CocTileInfos.BgdMaxCoc == 0)
105             Записывает в OutSuggestion.MinCocRadiusAbs значение -CocTileInfos.FgdMaxCoc
107           Иначе
109             Записывает в OutSuggestion.MinCocRadiusAbs значение min(-CocTileInfos.FgdMaxCoc, CocTileInfos.BgdMinCoc)
112       Записывает в OutSuggestion.MaxCocRadiusAbs значение max(-CocTileInfos.FgdMinCoc, CocTileInfos.BgdMaxCoc)
114       Записывает в OutSuggestion.ClosestCocRadius значение CocTileInfos.FgdMinCoc < 0 ? CocTileInfos.FgdMinCoc : CocTileInfos.BgdMinCoc
118 Объявляет — float FastGatheringCocError = OutSuggestion.MaxCocRadiusAbs * FAST_GATHERING_COC_ERROR;
121 Если (LayerProcessing == LAYER_PROCESSING_FOREGROUND_HOLE_FILLING)
124   Записывает в OutSuggestion.bCanEarlyReturn значение ( OutSuggestion.MaxCocRadiusAbs - OutSuggestion.MinCocRadiusAbs < FastGatheringCocError || OutSuggestion.MinCocRadiusAbs > MAX_RECOMBINE_ABS_COC_RADIUS || (OutSuggestion.MaxCocRadiusAbs <= MinGatherRadius))
129 Иначе
129   Если (LayerProcessing == LAYER_PROCESSING_SLIGHT_OUT_OF_FOCUS)
131     Записывает в OutSuggestion.bCanEarlyReturn значение (OutSuggestion.MinCocRadiusAbs > SlightOutOfFocusRadiusBoundary)
133   Иначе
135     Записывает в OutSuggestion.bCanEarlyReturn значение (OutSuggestion.MaxCocRadiusAbs <= MinGatherRadius)
139 Записывает в OutSuggestion.bCanDofastGathering значение OutSuggestion.MaxCocRadiusAbs - OutSuggestion.MinCocRadiusAbs < FastGatheringCocError
141 Возвращает OutSuggestion
```

<a id="sym-919152"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DiaphragmDOF/DOFHybridScatterCompilation.usf, строка 76 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

Комментарий исходника

```
Group sync for ScatterGroupCount to be available.
```

<a id="sym-919153"></a>

## ComputeLuminanceOnlyBasedScatterFactor

Shaders/Private/DiaphragmDOF/DOFHybridScatterCompilation.ush, строка 38 · function

```
float ComputeLuminanceOnlyBasedScatterFactor(in const FHybridScatterInputs Parameters)
```

AST · строки 38–46

```
40 Объявляет — const float MinimalPerceivedLuma4 = 0.4;
42 Объявляет — float PerceivedLuma4 = Parameters.FrameExposureScale * Luma4(Parameters.Color.rgb);
44 Возвращает saturate(PerceivedLuma4 * rcp(MinimalPerceivedLuma4) - 1.0)
```

<a id="sym-919154"></a>

## ComputeNeighborBasedScatterFactor

Shaders/Private/DiaphragmDOF/DOFHybridScatterCompilation.ush, строка 49 · function

```
float ComputeNeighborBasedScatterFactor(in const FHybridScatterInputs Parameters)
```

AST с фрагментами · строки 49–102

```
52 Объявляет — float ScatterFactor = 0;
55 Объявляет — const float Threshold = 0.7;
57 Объявляет — float LinearScale = rcp(Parameters.FrameExposureScale);
58 Объявляет — float LinearColorMaximum = NeighborCompareMaxColor * LinearScale;
60 Объявляет — float4 SaturatedColor = min(Parameters.Color, LinearColorMaximum);
62 Объявляет — UNROLL for (uint i = 0;
63 Операция — i < 4
63 Фрагмент с неоднозначным синтаксисом — i++)
65 Объявляет — const float2 Offset = kOffsetsCross3x3[i];
66 Если (all(Offset == 0))
68   Переходит к следующей итерации — continue;
71 Объявляет — float2 SampleUV = Parameters.BufferUV + Offset * Parameters.NeighborhoodComparisonBufferInvExtent;
72 Записывает в SampleUV значение clamp(SampleUV, Parameters.NeighborhoodComparisonViewRectUV.xy, Parameters.NeighborhoodComparisonViewRectUV.zw)
74 Объявляет — float4 SampleColor = Parameters.NeighborhoodComparisonBuffer.SampleLevel(GlobalPointClampedSampler, SampleUV, 0);
75 Объявляет — float SampleCoc = SampleColor.a;
77 Записывает в SampleColor значение min(SampleColor, LinearColorMaximum)
80 Объявляет — float4 ColorDiff = max(SaturatedColor - SampleColor, 0);
83 Объявляет — float MajorDiff = max3(ColorDiff.r, ColorDiff.g, ColorDiff.b) * (Parameters.FrameExposureScale);
85 Объявляет — float SampleScatterFactor = saturate(MajorDiff * rcp(Threshold) - 1.0);
88 Объявляет — float ConsiderSample = 1;
90 Если (i == 0)
92   Записывает в ScatterFactor значение SampleScatterFactor * ConsiderSample
94 Иначе
96   Записывает в ScatterFactor значение max(ScatterFactor, SampleScatterFactor * ConsiderSample)
101 Возвращает ScatterFactor
```

<a id="sym-919155"></a>

## HalfSafeRcp

Shaders/Private/DiaphragmDOF/DOFHybridScatterPixelShader.usf, строка 39 · function

```
half2 HalfSafeRcp(half2 Value)
```

AST · строки 39–45

```
41 Возвращает half2( Value.x > 0.0 ? rcp(Value.x) : 0.0, Value.y > 0.0 ? rcp(Value.y) : 0.0 )
```

<a id="sym-919156"></a>

## dpv_mul_vec_mat

Shaders/Private/DiaphragmDOF/DOFHybridScatterPixelShader.usf, строка 47 · function

```
half2x2 dpv_mul_vec_mat(half2x2 InVector,half2x2 InMatrix)
```

AST · строки 47–53

```
49 Возвращает dpv_interleave_registers( mul(dpv_lo(InVector), InMatrix), mul(dpv_hi(InVector), InMatrix) )
```

<a id="sym-919157"></a>

## GetPixelVisibility_DPV

Shaders/Private/DiaphragmDOF/DOFHybridScatterPixelShader.usf, строка 56 · function

```
half2 GetPixelVisibility_DPV(half2x2 PixelOffset,uint2 VignetteDataOffset)
```

AST с фрагментами · строки 56–106

```
58 Ветка препроцессора — #if CONFIG_VIGNETTE
59   Объявляет — bool bOpticalVignetting = BarrelLength >= 0;
60   Если (bOpticalVignetting)
62     Объявляет — float4 VignetteData[VIGNETTE_DATA_PER_PIXEL][DPV_PIXEL_PER_LANE] = { { ScatterDrawList[VignetteDataOffset[0] + 0], ScatterDrawList[VignetteDataOffset[1] + 0] }, { ScatterDrawList[VignetteDataOffset[0] + 1], ScatterDrawList[VignetteDataOffset[1] + 1] } };
73     Объявляет — uint2 BarrelData[DPV_PIXEL_PER_LANE] = { asuint(VignetteData[0][0].xy), asuint(VignetteData[0][1].xy) };
78     Объявляет — uint2 ProjectedMatteBoxFlags[MAX_MATTE_BOX_FLAGS][DPV_PIXEL_PER_LANE] = { { asuint(VignetteData[0][0].zw), asuint(VignetteData[0][1].zw) }, { asuint(VignetteData[1][0].xy), asuint(VignetteData[1][1].xy) }, { asuint(VignetteData[1][0].zw), asuint(VignetteData[1][1].zw) } };
93     Объявляет — half2x2 SamplePositionAtBarrelEnd;
94     Объявляет — half2 Visibility = HitTestProjectedCylinder_DPV(PixelOffset, BarrelData, BarrelRadius, /* out */ SamplePositionAtBarrelEnd);
96     Объявляет — UNROLL for (int Index = 0;
97     Операция — Index < MAX_MATTE_BOX_FLAGS
97     Фрагмент с неоднозначным синтаксисом — ++Index)
99     Обновляет Visibility операцией *= с HitTestProjectedMatteBoxFlag_DPV(SamplePositionAtBarrelEnd, ProjectedMatteBoxFlags[Index])
102     Возвращает Visibility
105 Возвращает half2(1.0, 1.0)
```

<a id="sym-919158"></a>

## CalcPetzvalTransform

Shaders/Private/DiaphragmDOF/DOFHybridScatterVertexShader.usf, строка 37 · function

```
float2x2 CalcPetzvalTransform(float2 BokehCenter)
```

AST · строки 37–71

```
39 Объявляет — float2x2 Transform = {1,0,0,1};
40 Ветка препроцессора — #if CONFIG_PETZVAL
41   Если (Petzval != 0)
43     Объявляет — const float Radius = PetzvalExclusionBoxRadius * min(PetzvalExclusionBoxExtents.x, PetzvalExclusionBoxExtents.y);
44     Объявляет — const float2 BoxToBokeh = sign(BokehCenter) * max(abs(BokehCenter) - PetzvalExclusionBoxExtents + Radius, 0.0);
45     Объявляет — float BokehDistance = max(0.0, length(BoxToBokeh));
46     Объявляет — const float2 Normal = BoxToBokeh / BokehDistance;
47     Записывает в BokehDistance значение max(0.0, BokehDistance - Radius)
49     Если (BokehDistance > 0)
51       Объявляет — const float2 Tangent = float2(Normal.y, -Normal.x);
53       Объявляет — const float Intensity = pow(BokehDistance, PetzvalFalloffPower);
54       Объявляет — const float Stretch = 1 + abs(Petzval) * Intensity;
56       Объявляет — float2x2 ToSaggitalSpace = { Normal.x, Normal.y, Tangent.x, Tangent.y };
58       Объявляет — bool bMask = Petzval > 0;
59       Объявляет — float XStretch = bMask ? Stretch : 1.0;
60       Объявляет — float YStretch = !bMask ? Stretch : 1.0;
61       Объявляет — float2x2 StretchTransform = { XStretch, 0, 0, YStretch };
66       Записывает в Transform значение mul(mul(ToSaggitalSpace, StretchTransform), transpose(ToSaggitalSpace))
70 Возвращает Transform
```

<a id="sym-919159"></a>

## LMHOperator

Shaders/Private/DiaphragmDOF/DOFPostfiltering.usf, строка 45 · function

```
void LMHOperator(float4 A,float4 B,float4 C,out float4 L,out float4 M,out float4 H)
```

AST · строки 45–56

```
48 Объявляет — float4 X = min(B, C);
49 Объявляет — float4 Y = max(B, C);
51 Записывает в L значение min(A, X)
52 Объявляет — float4 Z = max(A, X);
54 Записывает в M значение min(Z, Y)
55 Записывает в H значение max(Z, Y)
```

<a id="sym-919160"></a>

## Median

Shaders/Private/DiaphragmDOF/DOFPostfiltering.usf, строка 59 · function

```
float4 Median(float4 A,float4 B,float4 C)
```

AST · строки 59–65

```
62 Объявляет — float4 L, M, H;
63 Вызывает LMHOperator(A, B, C, L, M, H)
64 Возвращает M
```

<a id="sym-919161"></a>

## Median9

Shaders/Private/DiaphragmDOF/DOFPostfiltering.usf, строка 68 · function

```
float4 Median9(float4 In[9])
```

AST · строки 68–88

```
71 Объявляет — float4 L0[3];
72 Объявляет — float4 M0[3];
73 Объявляет — float4 H0[3];
74 Цикл — for (uint j = 0; j < 3; j++)
76   Вызывает LMHOperator(In[j * 3 + 0], In[j * 3 + 1], In[j * 3 + 2], L0[j], M0[j], H0[j])
81 Объявляет — float4 M1[3];
82 Записывает в M1[0] значение max(max(L0[0], L0[1]), L0[2])
83 Записывает в M1[1] значение Median(M0[0], M0[1], M0[2])
84 Записывает в M1[2] значение min(min(H0[0], H0[1]), H0[2])
87 Возвращает Median(M1[0], M1[1], M1[2])
```

<a id="sym-919162"></a>

## SampleInputBuffer

Shaders/Private/DiaphragmDOF/DOFPostfiltering.usf, строка 92 · function

```
float4 SampleInputBuffer(Texture2D Tex,float2 SampleUV)
```

AST · строки 92–101

```
95 Если (true)
97   Записывает в SampleUV значение min(SampleUV, MaxInputBufferUV)
100 Возвращает Tex.SampleLevel(GlobalPointClampedSampler, min(SampleUV, MaxInputBufferUV), 0)
```

<a id="sym-919163"></a>

## SampleMedian3x3

Shaders/Private/DiaphragmDOF/DOFPostfiltering.usf, строка 105 · function

```
float4 SampleMedian3x3(Texture2D Tex,float2 TexInvSize,float2 BufferUV)
```

AST · строки 105–115

```
108 Объявляет — float4 InSamples[9];
109 Цикл — for (uint i = 0; i < 9; i++)
111   Записывает в InSamples[i] значение SampleInputBuffer(Tex, BufferUV + float2(kOffsets3x3[i]) * TexInvSize)
114 Возвращает Median9(InSamples)
```

<a id="sym-919164"></a>

## SampleMax3x3

Shaders/Private/DiaphragmDOF/DOFPostfiltering.usf, строка 119 · function

```
float4 SampleMax3x3(Texture2D Tex,float2 TexInvSize,float2 BufferUV)
```

AST · строки 119–138

```
121 Объявляет — float4 Max;
122 Цикл — for (uint i = 0; i < 9; i++)
124   Объявляет — float4 Sample = SampleInputBuffer(Tex, BufferUV + float2(kOffsets3x3[i]) * TexInvSize);
126   Если (i == 0)
128     Записывает в Max значение Sample
130   Иначе
133     Записывает в Max значение max(Max, Sample)
137 Возвращает Max
```

<a id="sym-919165"></a>

## PostfilterInput

Shaders/Private/DiaphragmDOF/DOFPostfiltering.usf, строка 142 · function

```
float4 PostfilterInput(Texture2D Tex,float2 TexInvSize,float2 BufferUV)
```

AST · строки 142–154

```
144 Ветка препроцессора — #if DIM_POSTFILTER_METHOD == 1 // median
145   Возвращает SampleMedian3x3(Tex, TexInvSize, BufferUV)
147   Ветка препроцессора — #elif DIM_POSTFILTER_METHOD == 2 // max
148     Возвращает SampleMax3x3(Tex, TexInvSize, BufferUV)
150     Ветка препроцессора — #else
151       Операция — #error Unknown postfiltering method.
```

<a id="sym-919166"></a>

## SampleWorldDepth

Shaders/Private/DiaphragmDOF/DOFRecombine.usf, строка 203 · function

```
float SampleWorldDepth(float2 BufferUV)
```

AST · строки 203–206

```
205 Возвращает ConvertFromDeviceZ(SceneDepthTexture.SampleLevel(GlobalPointClampedSampler, BufferUV, 0).x)
```

<a id="sym-919167"></a>

## NoizNorm

Shaders/Private/DiaphragmDOF/DOFRecombine.usf, строка 209 · function

```
float NoizNorm(float2 N,float X)
```

AST · строки 209–213

```
211 Обновляет N операцией += с X
212 Возвращает frac(sin(dot(N.xy,float2(12.9898, 78.233)))*43758.5453)
```

<a id="sym-919168"></a>

## RotVec

Shaders/Private/DiaphragmDOF/DOFRecombine.usf, строка 215 · function

```
float2 RotVec(float Radius,float Radians)
```

AST · строки 215–218

```
217 Возвращает Radius * float2(cos(Radians), sin(Radians))
```

<a id="sym-919169"></a>

## AmendAdditiveColorWithMaxTranslucency

Shaders/Private/DiaphragmDOF/DOFRecombine.usf, строка 220 · function

```
void AmendAdditiveColorWithMaxTranslucency(inout float4 Color,inout float Translucency,float MaxTranslucency)
```

AST · строки 220–228

```
222 Если (Translucency < 1)
224   Объявляет — float NewTranslucency = min(Translucency, MaxTranslucency);
225   Обновляет Color операцией *= с (1 - NewTranslucency) / (1 - Translucency)
226   Записывает в Translucency значение NewTranslucency
```

<a id="sym-919170"></a>

## ComputeSampleWeight

Shaders/Private/DiaphragmDOF/DOFRecombine.usf, строка 235 · function

```
float ComputeSampleWeight(float CocRadius)
```

AST · строки 235–252

```
237 Ветка препроцессора — #if 0
238   Возвращает 1
240   Ветка препроцессора — #else
241     Объявляет — const float PixelRadius = FullResPixelDistanceToCocDistance(0.5);
243     Объявляет — const float MaximumWeight = rcp((4 * PI) * PixelRadius * PixelRadius);
245     Объявляет — float Weight = min(rcp((4 * PI) * CocRadius * CocRadius), MaximumWeight);
250     Возвращает Weight
```

<a id="sym-919171"></a>

## ComputeSampleIntersection

Shaders/Private/DiaphragmDOF/DOFRecombine.usf, строка 254 · function

```
float ComputeSampleIntersection(float SampleCocRadius,float SampleDistance)
```

AST · строки 254–278

```
256 Ветка препроцессора — #if 0 // DEBUG
257   Возвращает SampleDistance < SampleCocRadius ? 1 : 0
261 Объявляет — const float Multiplier = 4.0;
265 Объявляет — const float LinearOffset = 0.5;
268 Объявляет — const float MinimalAbsCocRadius = 0.25;
270 Объявляет — float AbsCocRadius = max(abs(SampleCocRadius), MinimalAbsCocRadius);
273 Объявляет — float LinearIntersection = saturate((AbsCocRadius - SampleDistance) * Multiplier + LinearOffset);
277 Возвращает smoothstep(0, 1, LinearIntersection)
```

<a id="sym-919172"></a>

## ComputeBackgroundSampleOpacity

Shaders/Private/DiaphragmDOF/DOFRecombine.usf, строка 281 · function

```
float ComputeBackgroundSampleOpacity(float CocRadius)
```

Возвращает результат saturate с аргументами MaxRecombineAbsCocRadius - CocRadius. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–285

```
284 Возвращает saturate(MaxRecombineAbsCocRadius - CocRadius)
```

<a id="sym-919173"></a>

## IsConsideredBackgroundSample

Shaders/Private/DiaphragmDOF/DOFRecombine.usf, строка 288 · function

```
float IsConsideredBackgroundSample(float CocRadius)
```

AST · строки 288–291

```
290 Возвращает ComputeBackgroundSampleOpacity(CocRadius) * saturate((CocRadius - 0.125) * 8)
```

<a id="sym-919174"></a>

## ComputeInFocusOpacity

Shaders/Private/DiaphragmDOF/DOFRecombine.usf, строка 294 · function

```
float ComputeInFocusOpacity(float CocRadius)
```

AST · строки 294–298

```
297 Возвращает saturate(2 - 4 * abs(CocRadius))
```

<a id="sym-919175"></a>

## ComputeForegroundSampleOpacity

Shaders/Private/DiaphragmDOF/DOFRecombine.usf, строка 301 · function

```
float ComputeForegroundSampleOpacity(float CocRadius)
```

Возвращает результат saturate с аргументами -1 - 8 * CocRadius. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–304

```
303 Возвращает saturate(-1 - 8 * CocRadius)
```

<a id="sym-919176"></a>

## IsConsideredForegroundSample

Shaders/Private/DiaphragmDOF/DOFRecombine.usf, строка 307 · function

```
float IsConsideredForegroundSample(float CocRadius)
```

AST · строки 307–310

```
309 Возвращает ComputeForegroundSampleOpacity(CocRadius) * saturate(MaxRecombineAbsCocRadius + CocRadius)
```

<a id="sym-919177"></a>

## CreateFullResGatherAccumulator

Shaders/Private/DiaphragmDOF/DOFRecombine.usf, строка 355 · function

```
FFullResGatherAccumulator CreateFullResGatherAccumulator(in FFullResGatherParameters GatherParameters)
```

AST · строки 355–367

```
357 Объявляет — FFullResGatherAccumulator Accumulator;
358 Записывает в Accumulator.Parameters значение GatherParameters
360 Записывает в Accumulator.Color значение 0.0
361 Записывает в Accumulator.ColorWeight значение 0.0
362 Записывает в Accumulator.Opacity значение 0.0
363 Записывает в Accumulator.OpacityWeight значение 0.0
364 Записывает в Accumulator.LayerProcessing значение LAYER_PROCESSING_BACKGROUND_ONLY
366 Возвращает Accumulator
```

<a id="sym-919178"></a>

## ComputeSampleDerivates

Shaders/Private/DiaphragmDOF/DOFRecombine.usf, строка 376 · function

```
FGatherSampleDerivedParameters ComputeSampleDerivates(in FFullResGatherAccumulator Accumulator,in FGatherSample A)
```

AST · строки 376–406

```
378 Объявляет — FGatherSampleDerivedParameters DerivedA;
379 Записывает в DerivedA.Weight значение ComputeSampleWeight(A.CocRadius)
381 Если (Accumulator.LayerProcessing == LAYER_PROCESSING_FOREGROUND_ONLY)
383   Записывает в DerivedA.Opacity значение ComputeForegroundSampleOpacity(A.CocRadius)
384   Записывает в DerivedA.IsConsidered значение IsConsideredForegroundSample(A.CocRadius)
386 Иначе
386   Если (Accumulator.LayerProcessing == LAYER_PROCESSING_FOREGROUND_HOLE_FILLING)
389     Записывает в DerivedA.Weight значение 1
391     Записывает в DerivedA.Opacity значение ComputeForegroundSampleOpacity(A.CocRadius)
392     Записывает в DerivedA.IsConsidered значение 1 - IsConsideredForegroundSample(A.CocRadius)
394   Иначе
394     Если (Accumulator.LayerProcessing == LAYER_PROCESSING_SLIGHT_OUT_OF_FOCUS)
396       Записывает в DerivedA.Opacity значение ComputeBackgroundSampleOpacity(A.CocRadius)
397       Записывает в DerivedA.IsConsidered значение saturate(MaxRecombineAbsCocRadius - abs(A.CocRadius))
399     Иначе
399       Если (Accumulator.LayerProcessing == LAYER_PROCESSING_BACKGROUND_ONLY)
401         Записывает в DerivedA.Opacity значение ComputeBackgroundSampleOpacity(A.CocRadius)
402         Записывает в DerivedA.IsConsidered значение IsConsideredBackgroundSample(A.CocRadius)
405 Возвращает DerivedA
```

<a id="sym-919179"></a>

## HoleFillCloserSample

Shaders/Private/DiaphragmDOF/DOFRecombine.usf, строка 408 · function

```
void HoleFillCloserSample(in FFullResGatherAccumulator Accumulator,inout FGatherSample A,inout FGatherSampleDerivedParameters DerivedA,in FGatherSample Closer,in FGatherSampleDerivedParameters DerivedCloser)
```

AST · строки 408–441

```
413 Если (Accumulator.LayerProcessing == LAYER_PROCESSING_FOREGROUND_ONLY)
415   Записывает в A.Intersection значение Closer.Intersection
416   Записывает в DerivedA.Weight значение DerivedCloser.Weight
418   Ветка препроцессора — #if 1 // Used with LAYER_PROCESSING_FOREGROUND_HOLE_FILLING
420     Ветка препроцессора — #elif 0 // looks nice over slight out of focus, but looks bad over large background out of focus.
421       Записывает в Opacity[1] значение Opacity[0] * ComputeBackgroundSampleOpacity(S[1].CocRadius)
422       Записывает в IsConsidered[1] значение Opacity[1] * IsConsidered[0]
424       Ветка препроцессора — #else
425         Записывает в DerivedA.IsConsidered значение DerivedCloser.IsConsidered
426         Записывает в DerivedA.Opacity значение DerivedCloser.Opacity
429 Иначе
429   Если (Accumulator.LayerProcessing == LAYER_PROCESSING_FOREGROUND_HOLE_FILLING)
431     Записывает в A.Intersection значение Closer.Intersection
432     Записывает в DerivedA.Weight значение DerivedCloser.Weight
434     Записывает в DerivedA.Opacity значение DerivedCloser.Opacity
436   Иначе
436     Если (Accumulator.LayerProcessing == LAYER_PROCESSING_SLIGHT_OUT_OF_FOCUS)
438       Записывает в A.Intersection значение Closer.Intersection
439       Записывает в DerivedA.Weight значение DerivedCloser.Weight
```

<a id="sym-919180"></a>

## AccumulateSample

Shaders/Private/DiaphragmDOF/DOFRecombine.usf, строка 443 · function

```
void AccumulateSample(inout FFullResGatherAccumulator Accumulator,in FGatherSample A,in FGatherSampleDerivedParameters DerivedA)
```

AST · строки 443–470

```
448 Объявляет — float ColorWeight = A.Intersection * DerivedA.Weight * DerivedA.IsConsidered;
449 Объявляет — float OpacityWeight = A.Intersection;
451 Если (Accumulator.LayerProcessing == LAYER_PROCESSING_BACKGROUND_ONLY)
454   Обновляет DerivedA.Opacity операцией *= с DerivedA.Weight * rcp(ComputeSampleWeight(Accumulator.Parameters.KernelPixelRadius * 0.5))
456 Иначе
456   Если (Accumulator.LayerProcessing == LAYER_PROCESSING_SLIGHT_OUT_OF_FOCUS)
460   Иначе
460     Если (1)
462       Обновляет DerivedA.Opacity операцией *= с DerivedA.Weight * rcp(ComputeSampleWeight(Accumulator.Parameters.KernelPixelRadius * 0.5))
465 Обновляет Accumulator.Color операцией += с ColorWeight * A.Color
466 Обновляет Accumulator.ColorWeight операцией += с ColorWeight
468 Обновляет Accumulator.Opacity операцией += с OpacityWeight * DerivedA.Opacity
469 Обновляет Accumulator.OpacityWeight операцией += с OpacityWeight
```

<a id="sym-919181"></a>

## AccumulateMirrorSamples

Shaders/Private/DiaphragmDOF/DOFRecombine.usf, строка 473 · function

```
void AccumulateMirrorSamples(inout FFullResGatherAccumulator Accumulator,in FGatherSample S[2])
```

AST с фрагментами · строки 473–509

```
475 Объявляет — FGatherSampleDerivedParameters DerivedS[2];
477 Объявляет — UNROLL for (uint i = 0;
478 Операция — i < 2
478 Фрагмент с неоднозначным синтаксисом — i++)
480 Записывает в DerivedS[i] значение ComputeSampleDerivates(Accumulator, S[i])
484 Ветка препроцессора — #if 1
485   Если (S[1].CocRadius > S[0].CocRadius)
487     Вызывает HoleFillCloserSample(Accumulator, S[1], DerivedS[1], S[0], DerivedS[0])
489   Иначе
489     Если (S[0].CocRadius > S[1].CocRadius)
491       Вызывает HoleFillCloserSample(Accumulator, S[0], DerivedS[0], S[1], DerivedS[1])
493   Ветка препроцессора — #else
494     Если (IsForeground(S[0].CocRadius) && S[1].CocRadius > S[0].CocRadius)
496       Вызывает HoleFillCloserSample(Accumulator, S[1], DerivedS[1], S[0], DerivedS[0])
498     Иначе
498       Если (IsForeground(S[1].CocRadius) && S[0].CocRadius > S[1].CocRadius)
500         Вызывает HoleFillCloserSample(Accumulator, S[0], DerivedS[0], S[1], DerivedS[1])
504 Объявляет — UNROLL for (uint j = 0;
505 Операция — j < 2
505 Фрагмент с неоднозначным синтаксисом — j++)
507 Вызывает AccumulateSample(Accumulator, S[j], DerivedS[j])
```

<a id="sym-919182"></a>

## AccumulateCenterSample

Shaders/Private/DiaphragmDOF/DOFRecombine.usf, строка 512 · function

```
void AccumulateCenterSample(inout FFullResGatherAccumulator Accumulator,in FGatherSample A)
```

AST · строки 512–520

```
514 Объявляет — FGatherSampleDerivedParameters DerivedA = ComputeSampleDerivates(Accumulator, A);
517 Записывает в DerivedA.IsConsidered значение 1
519 Вызывает AccumulateSample(Accumulator, A, DerivedA)
```

<a id="sym-919183"></a>

## ResolveAccumulator

Shaders/Private/DiaphragmDOF/DOFRecombine.usf, строка 523 · function

```
void ResolveAccumulator(in FFullResGatherAccumulator Accumulator,out float4 OutGatherBackgroundUnpremultipliedColor,out float OutGatherBackgroundOpacity)
```

AST · строки 523–547

```
528 Объявляет — const float SampleCount = 1.0 + 2.0 * Accumulator.Parameters.SamplePairCount;
530 Объявляет — float Opacity;
531 Если (Accumulator.LayerProcessing == LAYER_PROCESSING_SLIGHT_OUT_OF_FOCUS)
534   Записывает в Opacity значение saturate(Accumulator.Opacity * SafeRcp(Accumulator.OpacityWeight))
536 Иначе
536   Если (Accumulator.LayerProcessing == LAYER_PROCESSING_BACKGROUND_ONLY || 1)
538     Записывает в Opacity значение saturate(Accumulator.Opacity * SafeRcp(Accumulator.OpacityWeight))
540   Иначе
542     Записывает в Opacity значение saturate(Accumulator.Opacity * SafeRcp(SampleCount))
545 Записывает в OutGatherBackgroundOpacity значение Accumulator.ColorWeight > 0 ? Opacity : 0
546 Записывает в OutGatherBackgroundUnpremultipliedColor значение Accumulator.Color * (SafeRcp(Accumulator.ColorWeight))
```

<a id="sym-919184"></a>

## FetchAndAccumulateSamplePair

Shaders/Private/DiaphragmDOF/DOFRecombine.usf, строка 554 · function

```
void FetchAndAccumulateSamplePair(in const FRecombineInputParameters InputParameters,in float2 PixelOffset,inout FFullResGatherAccumulator Accumulator)
```

AST с фрагментами · строки 554–614

```
561 Ветка препроцессора — #if DIM_BOKEH_SIMULATION == BOKEH_SIMULATION_DISABLED
562   Записывает в PixelOffset значение sign(PixelOffset) * floor(abs(PixelOffset) + 0.5)
566 Объявляет — float SampleDistance = FullResPixelDistanceToCocDistance(length(PixelOffset));
569 Объявляет — float2 SceneBufferUVOffset = PixelOffset * SceneColorExtentAndInvExtent.zw * float2(CocInvSqueeze, 1.0);
572 Объявляет — FGatherSample Sample[2];
574 Объявляет — UNROLL for (uint k = 0;
575 Операция — k < 2
575 Фрагмент с неоднозначным синтаксисом — k++)
577 Объявляет — const float SampleSign = (k == 0) ? 1.0 : -1.0;
580 Ветка препроцессора — #if DIM_BOKEH_SIMULATION != BOKEH_SIMULATION_DISABLED
581   Если (k == 0 || DIM_BOKEH_SIMULATION == BOKEH_SIMULATION_GENERAL)
583     Объявляет — const float InvLutSize = rcp(float(BOKEH_LUT_SIZE));
585     Объявляет — float2 LookupUV = (0.5 + 0.5 * InvLutSize) + PixelOffset * (SampleSign * InvLutSize) * float2(CocInvSqueeze, 1.0);
586     Объявляет — float4 LookupSample = BokehLUT.SampleLevel(GlobalPointClampedSampler, LookupUV, 0);
587     Записывает в SampleDistance значение LookupSample.x
591 Объявляет — float2 BufferUV = InputParameters.SceneBufferUV + SampleSign * SceneBufferUVOffset;
592 Записывает в BufferUV значение clamp(BufferUV, SceneColorViewRectUV.xy, SceneColorViewRectUV.zw)
595 Ветка препроцессора — #if CONFIG_FETCH_FULLRES_COC_FROM_ALPHA
596   Записывает в Sample[k].Color значение SceneColorInput.SampleLevel(GlobalPointClampedSampler, BufferUV, 0)
597   Записывает в Sample[k].CocRadius значение Sample[k].Color.a * EncodedCocRadiusToRecombineCocRadius
598   Ветка препроцессора — #else
599     Записывает в Sample[k].Color значение SceneColorInput.SampleLevel(GlobalPointClampedSampler, BufferUV, 0)
600     Записывает в Sample[k].CocRadius значение SceneDepthToCocRadius(SampleWorldDepth(BufferUV))
604 Записывает в Sample[k].Color.a значение 1 - Sample[k].Color.a
606 Ветка препроцессора — #if DIM_LAYER_PROCESSING == LAYER_PROCESSING_BACKGROUND_ONLY
607   Записывает в Sample[k].CocRadius значение max(Sample[k].CocRadius, 0)
610 Записывает в Sample[k].Intersection значение ComputeSampleIntersection(Sample[k].CocRadius, SampleDistance)
613 Вызывает AccumulateMirrorSamples(Accumulator, Sample)
```

<a id="sym-919185"></a>

## GatherToAccumulator

Shaders/Private/DiaphragmDOF/DOFRecombine.usf, строка 616 · function

```
void GatherToAccumulator(in const FRecombineInputParameters InputParameters,in const FFullResGatherParameters GatherParameters,inout FFullResGatherAccumulator Accumulator)
```

Границы Ctags с фрагментами · строки 616–666

```
648 Объявляет — LOOP for(uint SamplePairId = 0;
649 Операция — SamplePairId < GatherParameters.SamplePairCount
649 Фрагмент с неоднозначным синтаксисом — SamplePairId++)
651 Объявляет — float2 E = Hammersley16(SamplePairId, CONFIG_GATHER_PAIR_COUNT, InputParameters.Seed0);
652 Объявляет — float2 DiskRandom = UniformSampleDiskConcentricApprox(E);
654 Объявляет — float2 PixelOffset = GatherParameters.KernelPixelRadius * DiskRandom;
659 Если (any(abs(PixelOffset) <= 0.5) && 0)
661   Записывает в PixelOffset значение clamp(PixelOffset * SafeRcp(max(abs(PixelOffset.x), abs(PixelOffset.y))), -1, 1)
664 Вызывает FetchAndAccumulateSamplePair(InputParameters, PixelOffset, Accumulator)
```

<a id="sym-919186"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DiaphragmDOF/DOFRecombine.usf, строка 768 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919187"></a>

## InterlockedMax

Shaders/Private/DiaphragmDOF/DOFRecombine.usf, строка 824 · prototype

```
InterlockedMax(SharedMaxConsideredAbsCocRadius,asuint (MaxConsideredAbsCocRadius),Unused)
```

Вхождение вызова · строки 824–824

```
824 В теле другой функции вызывается InterlockedMax(SharedMaxConsideredAbsCocRadius, asuint(MaxConsideredAbsCocRadius), Unused). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919188"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DiaphragmDOF/DOFRecombine.usf, строка 826 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919189"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DiaphragmDOF/DOFRecombine.usf, строка 834 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919190"></a>

## AccumulateCenterSample

Shaders/Private/DiaphragmDOF/DOFRecombine.usf, строка 910 · prototype

```
AccumulateCenterSample(Accumulator,CenterSample)
```

Комментарий исходника

```
Accumulate center sample first to reduce VGPR pressure.
```

<a id="sym-919191"></a>

## GatherToAccumulator

Shaders/Private/DiaphragmDOF/DOFRecombine.usf, строка 913 · prototype

```
GatherToAccumulator(InputParameters,GatherParameters,Accumulator)
```

Комментарий исходника

```
TODO: Adaptive number of sample.
```

<a id="sym-919192"></a>

## ResolveAccumulator

Shaders/Private/DiaphragmDOF/DOFRecombine.usf, строка 983 · prototype

```
ResolveAccumulator(Accumulator,GatherBackgroundUnpremultipliedColor,GatherBackgroundOpacity)
```

Комментарий исходника

```
Resolve full res gather.
```

<a id="sym-919193"></a>

## AmendAdditiveColorWithMaxTranslucency

Shaders/Private/DiaphragmDOF/DOFRecombine.usf, строка 1044 · prototype

```
AmendAdditiveColorWithMaxTranslucency(HoleFillingAdditiveColor,HoleFillingTranslucency,MaxTranslucency)
```

Вхождение вызова · строки 1044–1044

```
1044 В теле другой функции вызывается AmendAdditiveColorWithMaxTranslucency(HoleFillingAdditiveColor, HoleFillingTranslucency, MaxTranslucency). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919194"></a>

## AmendAdditiveColorWithMaxTranslucency

Shaders/Private/DiaphragmDOF/DOFRecombine.usf, строка 1076 · prototype

```
AmendAdditiveColorWithMaxTranslucency(GatherForegroundAdditiveColor,GatherForegroundTranslucency,MaxTranslucency)
```

Реализация для этой записи пока не установлена.

<a id="sym-919195"></a>

## ReadReductionInputFromLDS

Shaders/Private/DiaphragmDOF/DOFReduce.usf, строка 148 · function

```
FReductionInput ReadReductionInputFromLDS(uint OutId,uint ReduceBankSize)
```

AST с фрагментами · строки 148–172

```
150 Объявляет — FReductionInput Result;
153 Объявляет — UNROLL for (uint i = 0;
154 Операция — i < 4
154 Фрагмент с неоднозначным синтаксисом — i++)
156 Объявляет — uint InSharedId = OutId + i * ReduceBankSize;
158 Ветка препроцессора — #if CONFIG_GATHER_INPUT_LAYOUT == GATHER_INPUT_LAYOUT_RGB_ALPHA_COC
160   Записывает в Result.Colors[i] значение GroupSharedArray[InSharedId]
161   Записывает в Result.CocRadii[i] значение GroupSharedArray2[InSharedId]
163   Ветка препроцессора — #else
165     Записывает в Result.Colors[i] значение GroupSharedArray[InSharedId]
166     Записывает в Result.CocRadii[i] значение Result.Colors[i].a
171 Возвращает Result
```

<a id="sym-919196"></a>

## WriteReductionOutputToLDS

Shaders/Private/DiaphragmDOF/DOFReduce.usf, строка 174 · function

```
void WriteReductionOutputToLDS(FReductionOutput Output,uint OutId)
```

AST · строки 174–187

```
177 Ветка препроцессора — #if CONFIG_GATHER_INPUT_LAYOUT == GATHER_INPUT_LAYOUT_RGB_ALPHA_COC
179   Записывает в GroupSharedArray[OutId] значение Output.Color
180   Записывает в GroupSharedArray2[OutId] значение Output.CocRadius
182   Ветка препроцессора — #else
184     Записывает в GroupSharedArray[OutId] значение float4(Output.Color.rgb, Output.CocRadius)
```

<a id="sym-919197"></a>

## ReduceOperator

Shaders/Private/DiaphragmDOF/DOFReduce.usf, строка 189 · function

```
FReductionOutput ReduceOperator(FReductionInput Input,FCocDownsampleParams DownsampleParams,uint OutId)
```

AST · строки 189–201

```
192 Объявляет — float4 OutColor;
193 Объявляет — float OutCocRadius;
194 Вызывает DownsampleSceneColorWithCoc(DownsampleParams, Input.Colors, Input.CocRadii, OutColor, OutCocRadius)
196 Объявляет — FReductionOutput Output;
197 Записывает в Output.Color значение OutColor
198 Записывает в Output.CocRadius значение OutCocRadius
200 Возвращает Output
```

<a id="sym-919198"></a>

## OutputMipLevel

Shaders/Private/DiaphragmDOF/DOFReduce.usf, строка 204 · function

```
void OutputMipLevel(const uint MipLevel,uint2 MipPixelPos,float4 Color,float CocRadius)
```

AST с фрагментами · строки 204–278

```
206 Ветка препроцессора — #if CONFIG_GATHER_INPUT_LAYOUT == GATHER_INPUT_LAYOUT_RGB_COC
207   Объявляет — float4 OutputSceneColor = float4(Color.rgb, CocRadius);
208   Ветка препроцессора — #elif CONFIG_GATHER_INPUT_LAYOUT == GATHER_INPUT_LAYOUT_RGB_SEPARATE_COC
209     Объявляет — float4 OutputSceneColor = float4(Color.rgb, 0);
210     Объявляет — float OutputSeparateCoc = CocRadius;
211     Ветка препроцессора — #else
212       Объявляет — float4 OutputSceneColor = Color;
213       Объявляет — float OutputSeparateCoc = CocRadius;
217 Ветка препроцессора — #if CONFIG_GATHER_INPUT_LAYOUT == GATHER_INPUT_LAYOUT_RGB_COC
219   Ветка препроцессора — #if !DIM_DISABLE_OUTPUT_MIP0
220     Если (MipLevel == 0)
222       Записывает в OutputMips_0_SceneColor[MipPixelPos] значение OutputSceneColor
225   Ветка препроцессора — #if DIM_REDUCE_MIP_COUNT > 1
226     Если (MipLevel == 1)
228       Записывает в OutputMips_1_SceneColor[MipPixelPos] значение OutputSceneColor
230     Ветка препроцессора — #if DIM_REDUCE_MIP_COUNT > 2
231       Объявляет — else if (MipLevel == 2)
233       Записывает в OutputMips_2_SceneColor[MipPixelPos] значение OutputSceneColor
235       Ветка препроцессора — #if DIM_REDUCE_MIP_COUNT > 3
236         Объявляет — else if (MipLevel == 3)
238         Записывает в OutputMips_3_SceneColor[MipPixelPos] значение OutputSceneColor
244   Ветка препроцессора — #elif CONFIG_GATHER_INPUT_LAYOUT == GATHER_INPUT_LAYOUT_RGB_ALPHA_COC || CONFIG_GATHER_INPUT_LAYOUT == GATHER_INPUT_LAYOUT_RGB_SEPARATE_COC
246     Ветка препроцессора — #if !DIM_DISABLE_OUTPUT_MIP0
247       Если (MipLevel == 0)
249         Записывает в OutputMips_0_SceneColor[MipPixelPos] значение OutputSceneColor
250         Записывает в OutputMips_0_SeparateCoc[MipPixelPos] значение OutputSeparateCoc
253     Ветка препроцессора — #if DIM_REDUCE_MIP_COUNT > 1
254       Если (MipLevel == 1)
256         Записывает в OutputMips_1_SceneColor[MipPixelPos] значение OutputSceneColor
257         Записывает в OutputMips_1_SeparateCoc[MipPixelPos] значение OutputSeparateCoc
259       Ветка препроцессора — #if DIM_REDUCE_MIP_COUNT > 2
260         Объявляет — else if (MipLevel == 2)
262         Записывает в OutputMips_2_SceneColor[MipPixelPos] значение OutputSceneColor
263         Записывает в OutputMips_2_SeparateCoc[MipPixelPos] значение OutputSeparateCoc
265         Ветка препроцессора — #if DIM_REDUCE_MIP_COUNT > 3
266           Объявляет — else if (MipLevel == 3)
268           Записывает в OutputMips_3_SceneColor[MipPixelPos] значение OutputSceneColor
269           Записывает в OutputMips_3_SeparateCoc[MipPixelPos] значение OutputSeparateCoc
275     Ветка препроцессора — #else
276       Операция — #error Unknown gather input layout.
```

<a id="sym-919199"></a>

## ApplyBokehGatherDistinctionFilter

Shaders/Private/DiaphragmDOF/DOFReduce.usf, строка 286 · function

```
float ApplyBokehGatherDistinctionFilter(float CocRadius,float4 Color,float FrameExposureScale)
```

AST · строки 286–299

```
288 Если (BokehGatherDistinctionLimit != 0)
291   Объявляет — float PerceivedLuma = Luma4(Color.rgb) * FrameExposureScale;
292   Объявляет — float BokehDistinction = abs(CocRadius) * PerceivedLuma;
293   Возвращает smoothstep(BokehGatherDistinctionLimit + 200, BokehGatherDistinctionLimit - 200, BokehDistinction)
295 Иначе
297   Возвращает 1
```

<a id="sym-919200"></a>

## ComputeVignetteData

Shaders/Private/DiaphragmDOF/DOFReduce.usf, строка 301 · function

```
void ComputeVignetteData(uint2 DispatchThreadId,float CocRadius,out float4 Output[VIGNETTE_DATA_PER_PIXEL])
```

AST с фрагментами · строки 301–329

```
303 Объявляет — const float2 DrawPosition = (DispatchThreadId & 0xFFFFFFFE) + 0.5;
304 Объявляет — const float2 BokehCenterScreenPos = ScatteringScaling * DrawPosition;
305 Объявляет — const float2 BokehCenterClipPos = (BokehCenterScreenPos * ScatteringViewportSize.zw) * 2.0 - 1.0;
306 Объявляет — const float3 ObjectDirection = normalize(-float3(BokehCenterClipPos * (SensorSize*0.5), -LensImageDistance));
308 Объявляет — const float Focus = View.DepthOfFieldFocalDistance;
309 Объявляет — const float2 Barrel = asfloat(ProjectAndPackCylinder( CocRadius, BokehCenterClipPos, BarrelRadius, BarrelLength, SensorSize, Focus, Aperture, CocInfinityRadius, LensImageDistance));
320 Объявляет — float2 ProjectedMatteBoxFlags[MAX_MATTE_BOX_FLAGS];
321 Объявляет — UNROLL for (int Index = 0;
322 Операция — Index < MAX_MATTE_BOX_FLAGS
322 Фрагмент с неоднозначным синтаксисом — ++Index)
324 Записывает в ProjectedMatteBoxFlags[Index] значение asfloat(ProjectAndPackMatteBoxFlag(ObjectDirection, BarrelRadius, BarrelLength, MatteBoxPlanes[Index]))
327 Записывает в Output[0] значение float4(Barrel, ProjectedMatteBoxFlags[0])
328 Записывает в Output[1] значение float4(ProjectedMatteBoxFlags[1], ProjectedMatteBoxFlags[2])
```

<a id="sym-919201"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DiaphragmDOF/DOFReduce.usf, строка 344 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919202"></a>

## InterlockedOr

Shaders/Private/DiaphragmDOF/DOFReduce.usf, строка 508 · prototype

```
InterlockedOr(SharedForegroundScatterGroupMask,ScatteringGroupMask,Unused)
```

Вхождение вызова · строки 508–508

```
508 В теле другой функции вызывается InterlockedOr(SharedForegroundScatterGroupMask, ScatteringGroupMask, Unused). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919203"></a>

## InterlockedOr

Shaders/Private/DiaphragmDOF/DOFReduce.usf, строка 515 · prototype

```
InterlockedOr(SharedBackgroundScatterGroupMask,ScatteringGroupMask,Unused)
```

Вхождение вызова · строки 515–515

```
515 В теле другой функции вызывается InterlockedOr(SharedBackgroundScatterGroupMask, ScatteringGroupMask, Unused). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919204"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DiaphragmDOF/DOFReduce.usf, строка 518 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919205"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DiaphragmDOF/DOFReduce.usf, строка 539 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919206"></a>

## InterlockedAdd

Shaders/Private/DiaphragmDOF/DOFReduce.usf, строка 565 · prototype

```
InterlockedAdd(OutScatterDrawIndirectParameters[1+0* IndirectParameterSize],ScatteringGroupCount,SharedForegroundAtomic)
```

Вхождение вызова · строки 565–565

```
565 В теле другой функции вызывается InterlockedAdd(OutScatterDrawIndirectParameters[1 + 0 * IndirectParameterSize], ScatteringGroupCount, SharedForegroundAtomic). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919207"></a>

## InterlockedAdd

Shaders/Private/DiaphragmDOF/DOFReduce.usf, строка 572 · prototype

```
InterlockedAdd(OutScatterDrawIndirectParameters[1+1* IndirectParameterSize],ScatteringGroupCount,SharedBackgroundAtomic)
```

Вхождение вызова · строки 572–572

```
572 В теле другой функции вызывается InterlockedAdd(OutScatterDrawIndirectParameters[1 + 1 * IndirectParameterSize], ScatteringGroupCount, SharedBackgroundAtomic). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919208"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DiaphragmDOF/DOFReduce.usf, строка 579 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919209"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DiaphragmDOF/DOFReduce.usf, строка 582 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919210"></a>

## ComputeVignetteData

Shaders/Private/DiaphragmDOF/DOFReduce.usf, строка 615 · prototype

```
ComputeVignetteData(DispatchThreadId,ScatterCocRadius,VignetteData)
```

Вхождение вызова · строки 615–615

```
615 В теле другой функции вызывается ComputeVignetteData(DispatchThreadId, ScatterCocRadius, VignetteData). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919211"></a>

## ComputeVignetteData

Shaders/Private/DiaphragmDOF/DOFReduce.usf, строка 654 · prototype

```
ComputeVignetteData(DispatchThreadId,ScatterCocRadius,VignetteData)
```

Вхождение вызова · строки 654–654

```
654 В теле другой функции вызывается ComputeVignetteData(DispatchThreadId, ScatterCocRadius, VignetteData). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919212"></a>

## WriteReductionOutputToLDS

Shaders/Private/DiaphragmDOF/DOFReduce.usf, строка 695 · prototype

```
WriteReductionOutputToLDS(ReductionInit,GroupThreadIndex)
```

Вхождение вызова · строки 695–695

```
695 В теле другой функции вызывается WriteReductionOutputToLDS(ReductionInit, GroupThreadIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919213"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DiaphragmDOF/DOFReduce.usf, строка 708 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919214"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DiaphragmDOF/DOFReduce.usf, строка 717 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919215"></a>

## WriteReductionOutputToLDS

Shaders/Private/DiaphragmDOF/DOFReduce.usf, строка 721 · prototype

```
WriteReductionOutputToLDS(ReductionOutput,GroupThreadIndex)
```

Вхождение вызова · строки 721–721

```
721 В теле другой функции вызывается WriteReductionOutputToLDS(ReductionOutput, GroupThreadIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919216"></a>

## MortonLikeDecode

Shaders/Private/DiaphragmDOF/DOFSetup.usf, строка 76 · function

```
uint2 MortonLikeDecode(uint Index)
```

AST · строки 76–82

```
78 Объявляет — uint2 Result;
79 Записывает в Result.x значение (((Index >> 2) & 0x0007) & 0xFFFE) | (Index & 0x0001)
80 Записывает в Result.y значение ((Index >> 1) & 0x0003) | (((Index >> 3) & 0x0007) & 0xFFFC)
81 Возвращает Result
```

<a id="sym-919217"></a>

## FSoftwareQuad::Setup

Shaders/Private/DiaphragmDOF/DOFSetup.usf, строка 96 · function

```
void FSoftwareQuad::Setup(uint2 GroupId,uint GroupThreadIndex)
```

AST · строки 96–123

```
98 Объявляет — uint GroupWaveIndex = 0;
99 Если (WaveGetLaneCount() < THREADGROUP_SIZE_TOTAL)
101   Если (GroupThreadIndex == 0)
103     Записывает в GroupNumWaves значение 0
105   Вызывает GroupMemoryBarrierWithGroupSync()
107   Если (WaveIsFirstLane())
109     Вызывает InterlockedAdd(GroupNumWaves, 1, GroupWaveIndex)
111   Записывает в GroupWaveIndex значение WaveReadLaneFirst(GroupWaveIndex)
114 Объявляет — uint2 GroupSize = uint2(THREADGROUP_SIZE_X, THREADGROUP_SIZE_Y);
117 Объявляет — uint GroupLane = (GroupWaveIndex * WaveGetLaneCount()) + WaveGetLaneIndex();
120 Записывает в LocalPixelPosition значение (GroupSize * GroupId) + MortonLikeDecode(GroupLane)
121 Записывает в WaveQuadLeaderLane значение WaveGetLaneIndex() & (~(4 - 1))
122 Записывает в bIsLeaderLane значение (WaveGetLaneIndex() & (4 - 1)) == 0
```

<a id="sym-919218"></a>

## FSoftwareQuad::IsLeader

Shaders/Private/DiaphragmDOF/DOFSetup.usf, строка 125 · function

```
bool FSoftwareQuad::IsLeader()
```

AST · строки 125–128

```
127 Возвращает bIsLeaderLane
```

<a id="sym-919219"></a>

## FSoftwareQuad::GetLocalPixelPosition

Shaders/Private/DiaphragmDOF/DOFSetup.usf, строка 130 · function

```
uint2 FSoftwareQuad::GetLocalPixelPosition()
```

AST · строки 130–133

```
132 Возвращает LocalPixelPosition
```

<a id="sym-919220"></a>

## FSoftwareQuad::SetLocalPixel

Shaders/Private/DiaphragmDOF/DOFSetup.usf, строка 135 · function

```
void FSoftwareQuad::SetLocalPixel(float4 Color,float CocRadius)
```

AST · строки 135–139

```
137 Записывает в LocalColor значение Color
138 Записывает в LocalCocRadius значение CocRadius
```

<a id="sym-919221"></a>

## FSoftwareQuad::Sync

Shaders/Private/DiaphragmDOF/DOFSetup.usf, строка 141 · function

```
void FSoftwareQuad::Sync()
```

AST · строки 141–142

```
142 Пустое тело функции.
```

<a id="sym-919222"></a>

## FSoftwareQuad::GetPixel

Shaders/Private/DiaphragmDOF/DOFSetup.usf, строка 144 · function

```
void FSoftwareQuad::GetPixel(uint PixelIndex,out float4 Color,out float CocRadius)
```

AST · строки 144–166

```
148 Ветка препроцессора — #if COMPILER_SUPPORTS_WAVE_SWIZZLE_GCN
149   Объявляет — const uint AndMask = ~(4 - 1);
150   Объявляет — const uint OrMask = PixelIndex;
151   Записывает в Color.r значение asfloat(WaveLaneSwizzleGCN(asuint(LocalColor.r), AndMask, OrMask, 0))
152   Записывает в Color.g значение asfloat(WaveLaneSwizzleGCN(asuint(LocalColor.g), AndMask, OrMask, 0))
153   Записывает в Color.b значение asfloat(WaveLaneSwizzleGCN(asuint(LocalColor.b), AndMask, OrMask, 0))
154   Записывает в Color.a значение asfloat(WaveLaneSwizzleGCN(asuint(LocalColor.a), AndMask, OrMask, 0))
155   Записывает в CocRadius значение asfloat(WaveLaneSwizzleGCN(asuint(LocalCocRadius), AndMask, OrMask, 0))
156   Ветка препроцессора — #elif COMPILER_SUPPORTS_WAVE_SWIZZLE_RDNA
157     Записывает в Color.r значение asfloat(WaveLaneRotateSwizzleRDNA(asuint(LocalColor.r), PixelIndex, 0))
158     Записывает в Color.g значение asfloat(WaveLaneRotateSwizzleRDNA(asuint(LocalColor.g), PixelIndex, 0))
159     Записывает в Color.b значение asfloat(WaveLaneRotateSwizzleRDNA(asuint(LocalColor.b), PixelIndex, 0))
160     Записывает в Color.a значение asfloat(WaveLaneRotateSwizzleRDNA(asuint(LocalColor.a), PixelIndex, 0))
161     Записывает в CocRadius значение asfloat(WaveLaneRotateSwizzleRDNA(asuint(LocalCocRadius), PixelIndex, 0))
162     Ветка препроцессора — #else
163       Записывает в Color значение WaveReadLaneAt(LocalColor, WaveQuadLeaderLane + PixelIndex)
164       Записывает в CocRadius значение WaveReadLaneAt(LocalCocRadius, WaveQuadLeaderLane + PixelIndex)
```

<a id="sym-919223"></a>

## FSoftwareQuad::Setup

Shaders/Private/DiaphragmDOF/DOFSetup.usf, строка 180 · function

```
void FSoftwareQuad::Setup(uint2 GroupId,uint GroupThreadIndex)
```

AST · строки 180–189

```
182 Объявляет — uint2 GroupSize = uint2(THREADGROUP_SIZE_X, THREADGROUP_SIZE_Y);
185 Записывает в GroupLaneIndex значение GroupThreadIndex
186 Записывает в LocalPixelPosition значение (GroupSize * GroupId) + MortonLikeDecode(GroupThreadIndex)
187 Записывает в QuadLeaderLane значение GroupThreadIndex & (~(4 - 1))
188 Записывает в bIsLeaderLane значение (GroupThreadIndex & (4 - 1)) == 0
```

<a id="sym-919224"></a>

## FSoftwareQuad::IsLeader

Shaders/Private/DiaphragmDOF/DOFSetup.usf, строка 191 · function

```
bool FSoftwareQuad::IsLeader()
```

AST · строки 191–194

```
193 Возвращает bIsLeaderLane
```

<a id="sym-919225"></a>

## FSoftwareQuad::GetLocalPixelPosition

Shaders/Private/DiaphragmDOF/DOFSetup.usf, строка 196 · function

```
uint2 FSoftwareQuad::GetLocalPixelPosition()
```

AST · строки 196–199

```
198 Возвращает LocalPixelPosition
```

<a id="sym-919226"></a>

## FSoftwareQuad::SetLocalPixel

Shaders/Private/DiaphragmDOF/DOFSetup.usf, строка 201 · function

```
void FSoftwareQuad::SetLocalPixel(float4 Color,float CocRadius)
```

AST · строки 201–205

```
203 Записывает в SoftQuadColors[GroupLaneIndex] значение Color
204 Записывает в SoftQuadCocRadius[GroupLaneIndex] значение CocRadius
```

<a id="sym-919227"></a>

## FSoftwareQuad::Sync

Shaders/Private/DiaphragmDOF/DOFSetup.usf, строка 207 · function

```
void FSoftwareQuad::Sync()
```

Передаёт управление GroupMemoryBarrierWithGroupSync без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает GroupMemoryBarrierWithGroupSync()
```

<a id="sym-919228"></a>

## FSoftwareQuad::GetPixel

Shaders/Private/DiaphragmDOF/DOFSetup.usf, строка 212 · function

```
void FSoftwareQuad::GetPixel(uint PixelIndex,out float4 Color,out float CocRadius)
```

AST · строки 212–222

```
214 Записывает в Color значение 0
215 Записывает в CocRadius значение 0
217 Если (IsLeader())
219   Записывает в Color значение SoftQuadColors[QuadLeaderLane+PixelIndex]
220   Записывает в CocRadius значение SoftQuadCocRadius[QuadLeaderLane+PixelIndex]
```

<a id="sym-919229"></a>

## SetupDOF

Shaders/Private/DiaphragmDOF/DOFSetup.usf, строка 228 · function

```
FDOFSetupOutput SetupDOF(FDOFSetupParameters Parameters,uint2 GroupId,uint GroupThreadIndex,uint2 DispatchThreadId)
```

Текст тела в диапазоне Ctags · строки 228–391

```
235 Строка реализации — FDOFSetupOutput Output = (FDOFSetupOutput)0;
237 Условие в исходнике — if(Parameters.bOutputFullRes && Parameters.bOutputHalfRes)
239 Строка реализации — uint2 GroupSize = uint2(THREADGROUP_SIZE_X, THREADGROUP_SIZE_Y);
240 Условие в исходнике — if(any((GroupId * GroupSize) >= View.ViewRectMinAndSize.zw))
242 Возвращает — return Output;
250 Строка реализации — FSoftwareQuad Quad;
251 Строка реализации — Quad.Setup(GroupId, GroupThreadIndex);
253 Строка реализации — uint2 InputPixelPosition = uint2(View.ViewRectMin.xy) + min(Quad.GetLocalPixelPosition(), View.ViewRectMinAndSize.zw);
254 Строка реализации — Output.FullResOutputPixelPosition = uint2(View.ViewRectMin.xy) + Quad.GetLocalPixelPosition();
256 Строка реализации — Output.bFullResIsValid = all(Quad.GetLocalPixelPosition() < View.ViewRectMinAndSize.zw);
259 Строка реализации — float2 SceneBufferUV = (InputPixelPosition + 0.5) * View.BufferSizeAndInvSize.zw;
261 Условие в исходнике — if (true)
263 Строка реализации — SceneBufferUV = clamp(SceneBufferUV, View.BufferBilinearUVMinMax.xy, View.BufferBilinearUVMinMax.zw);
266 Строка реализации — float4 SceneColor = Parameters.SceneColorTexture.SampleLevel(GlobalPointClampedSampler, SceneBufferUV, 0);
267 Строка реализации — float DeviceZ = Parameters.SceneDepthTexture.SampleLevel(GlobalPointClampedSampler, SceneBufferUV, 0).r;
268 Строка реализации — float CocRadius = SceneDepthToCocRadius(ConvertFromDeviceZ(DeviceZ));
271 Строка реализации — Output.FullResColor = SceneColor;
272 Строка реализации — Output.FullResCocRadius = CocRadius;
274 Строка реализации — Quad.SetLocalPixel(SceneColor, CocRadius);
275 Строка реализации — Quad.Sync();
277 Строка реализации — float4 SceneColors[4];
278 Строка реализации — float CocRadii[4];
280 Строка реализации — UNROLL
281 Цикл — for (uint Index = 0; Index < 4; Index++)
283 Строка реализации — Quad.GetPixel(Index, /* out */ SceneColors[Index], /* out */ CocRadii[Index]);
286 Строка реализации — BRANCH
287 Условие в исходнике — if (Quad.IsLeader())
289 Строка реализации — Output.bHalfResIsValid = true;
290 Строка реализации — Output.HalfResOutputPixelPosition = InputPixelPosition / 2;
292 Строка реализации — FCocDownsampleParams DownsampleParams;
293 Строка реализации — DownsampleParams.CocRadiusMultiplier = 1.0;
294 Строка реализации — DownsampleParams.FrameExposureScale = 1.0;
295 Строка реализации — DownsampleParams.bDoColorBasedWeighting = false;
297 Строка реализации — DownsampleSceneColorWithCoc(DownsampleParams, SceneColors, CocRadii, Output.HalfResColor, Output.HalfResCocRadius);
300 Альтернативная ветвь — else if(Parameters.bOutputFullRes && !Parameters.bOutputHalfRes)
302 Условие в исходнике — if(any(DispatchThreadId >= View.ViewRectMinAndSize.zw))
304 Возвращает — return Output;
307 Строка реализации — Output.bFullResIsValid = true;
309 Строка реализации — uint2 InputPixelPosition = View.ViewRectMin.xy + DispatchThreadId;
311 Строка реализации — Output.FullResOutputPixelPosition = InputPixelPosition;
312 Строка реализации — float2 SceneBufferUV = (InputPixelPosition + 0.5) * View.BufferSizeAndInvSize.zw;
314 Строка реализации — Output.FullResColor = Parameters.SceneColorTexture.SampleLevel(GlobalPointClampedSampler, SceneBufferUV, 0);
316 Строка реализации — float DeviceZ = Parameters.SceneDepthTexture.SampleLevel(GlobalPointClampedSampler, SceneBufferUV, 0).r;
317 Строка реализации — Output.FullResCocRadius = SceneDepthToCocRadius(ConvertFromDeviceZ(DeviceZ));
319 Альтернативная ветвь — else if(!Parameters.bOutputFullRes && Parameters.bOutputHalfRes)
321 Строка реализации — uint2 HalfResViewSize = uint2(
322 Строка реализации — DivideAndRoundUp(View.ViewRectMinAndSize.z, 2),
323 Строка реализации — DivideAndRoundUp(View.ViewRectMinAndSize.w, 2)
324 Строка реализации — );
325 Условие в исходнике — if(any(DispatchThreadId >= HalfResViewSize))
327 Возвращает — return Output;
330 Строка реализации — Output.bHalfResIsValid = true;
332 Строка реализации — Output.HalfResOutputPixelPosition = (View.ViewRectMin.xy / 2) + DispatchThreadId;
333 Строка реализации — float2 SceneBufferUV = (float2(View.ViewRectMin.xy) + 2.0 * (DispatchThreadId + 0.5)) * View.BufferSizeAndInvSize.zw;
334 Строка реализации — float2 SceneBufferUVOffset = View.BufferSizeAndInvSize.zw * 0.5;
336 Строка реализации — FCocDownsampleParams DownsampleParams;
337 Строка реализации — DownsampleParams.CocRadiusMultiplier = 1.0;
338 Строка реализации — DownsampleParams.FrameExposureScale = 1.0;
339 Строка реализации — DownsampleParams.bDoColorBasedWeighting = false;
341 Строка реализации — uint2 GroupSize = uint2(THREADGROUP_SIZE_X, THREADGROUP_SIZE_Y);
342 Строка реализации — uint2 ViewportSize = uint2(
343 Строка реализации — DivideAndRoundUp(View.ViewRectMinAndSize.z, 2),
344 Строка реализации — DivideAndRoundUp(View.ViewRectMinAndSize.w, 2));
345 Строка реализации — bool bIsBorderPixel = any(GroupId * GroupSize + GroupSize >= ViewportSize);
347 Строка реализации — float CocRadii[4];
348 Строка реализации — float4 SceneColors[4];
350 Строка реализации — BRANCH
351 Условие в исходнике — if (!bIsBorderPixel)
354 Строка реализации — float4 SceneDepthGather = Parameters.SceneDepthTexture.Gather(GlobalPointClampedSampler, SceneBufferUV);
355 Строка реализации — CocRadii[0] = SceneDepthToCocRadius(ConvertFromDeviceZ(SceneDepthGather.w));
356 Строка реализации — CocRadii[1] = SceneDepthToCocRadius(ConvertFromDeviceZ(SceneDepthGather.z));
357 Строка реализации — CocRadii[2] = SceneDepthToCocRadius(ConvertFromDeviceZ(SceneDepthGather.x));
358 Строка реализации — CocRadii[3] = SceneDepthToCocRadius(ConvertFromDeviceZ(SceneDepthGather.y));
361 Цикл — for (uint i = 0; i < 4; i++)
363 Строка реализации — float2 SampleUV = SceneBufferUV + SceneBufferUVOffset * float2(kOffsetsCross3x3[i]);
364 Строка реализации — SceneColors[i] = Parameters.SceneColorTexture.SampleLevel(GlobalPointClampedSampler, SampleUV, 0);
367 Альтернативная ветвь — else
371 Цикл — for (uint i = 0; i < 4; i++)
373 Строка реализации — float2 SampleUV = SceneBufferUV + SceneBufferUVOffset * float2(kOffsetsCross3x3[i]);
375 Условие в исходнике — if (true)
377 Строка реализации — SampleUV = clamp(SampleUV, View.BufferBilinearUVMinMax.xy, View.BufferBilinearUVMinMax.zw);
380 Строка реализации — SceneColors[i] = Parameters.SceneColorTexture.SampleLevel(GlobalPointClampedSampler, SampleUV, 0);
382 Строка реализации — float SampleDeviceZ = Parameters.SceneDepthTexture.SampleLevel(GlobalPointClampedSampler, SampleUV, 0).r;
383 Строка реализации — CocRadii[i] = SceneDepthToCocRadius(ConvertFromDeviceZ(SampleDeviceZ));
387 Строка реализации — DownsampleSceneColorWithCoc(DownsampleParams, SceneColors, CocRadii, Output.HalfResColor, Output.HalfResCocRadius);
390 Возвращает — return Output;
```

<a id="sym-919230"></a>

## HitTestCylinder

Shaders/Private/DiaphragmDOF/DOFVignetteCommon.ush, строка 13 · function

```
float HitTestCylinder(float2 RayOrigin,float3 RayDirection,float BarrelRadius,float BarrelLength)
```

AST · строки 13–31

```
15 Объявляет — const float2 P = RayOrigin;
16 Объявляет — const float3 D = RayDirection;
18 Объявляет — const float A = dot(D.xy, D.xy);
19 Объявляет — const float B = 2.0 * dot(D.xy, P.xy);
20 Объявляет — const float C = dot(P.xy, P.xy) - BarrelRadius*BarrelRadius;
21 Объявляет — const float Det = B * B - 4 * A * C;
22 Объявляет — const float SqrtDet = sqrt(Det);
23 Объявляет — const float Inv2A = rcp(2 * A);
24 Объявляет — const float T1 = (-B + SqrtDet) * Inv2A;
25 Объявляет — const float T2 = (-B - SqrtDet) * Inv2A;
26 Объявляет — const float L1 = T1 * D.z;
27 Объявляет — const float L2 = T2 * D.z;
28 Объявляет — const float L = min(T1 > 0 ? L1 : 1e20, T2 > 0 ? L2 : 1e20);
29 Объявляет — const float HitOnBarrel = BarrelLength - L;
30 Возвращает HitOnBarrel
```

<a id="sym-919231"></a>

## ProjectAndPackCylinder

Shaders/Private/DiaphragmDOF/DOFVignetteCommon.ush, строка 35 · function

```
uint2 ProjectAndPackCylinder(const float CocRadius,const float2 BokehCenterClipPos,const float BarrelRadius,const float BarrelLength,const float2 SensorSize,const float Focus,const float Aperture,const float CocInfinityRadius,const float LensImageDistance)
```

AST · строки 35–58

```
47 Объявляет — const float SampleDepth = Focus / (1.0 - (CocRadius / CocInfinityRadius));
48 Объявляет — const float CocRadiusAtBarrelEnd = lerp(Aperture/2, 0, BarrelRadius/SampleDepth);
49 Объявляет — const float Factor = -1.0 * CocRadiusAtBarrelEnd / abs(CocRadius);
51 Объявляет — const float2 CocCenterAtBarrelEnd = BokehCenterClipPos * (SensorSize * 0.5) * (BarrelLength / LensImageDistance) * -1;
53 Объявляет — uint Packed0 = PackFloat2ToUInt(CocCenterAtBarrelEnd);
54 Объявляет — uint Packed1 = asuint(Factor);
55 Объявляет — uint2 Packed = uint2(Packed0, Packed1);
57 Возвращает Packed
```

<a id="sym-919232"></a>

## HitTestProjectedCylinder

Shaders/Private/DiaphragmDOF/DOFVignetteCommon.ush, строка 60 · function

```
float HitTestProjectedCylinder(const float2 PixelOffset,const float2 BarrelData,const float BarrelRadius,out float2 SamplePositionAtBarrelEnd)
```

AST · строки 60–72

```
67 Объявляет — const float2 CocCenterAtBarrelEnd = UnpackFloat2FromUInt(asuint(BarrelData.x));
68 Объявляет — const float Factor = BarrelData.y;
70 Записывает в SamplePositionAtBarrelEnd значение CocCenterAtBarrelEnd + /*sign(CocRadius) */ PixelOffset * Factor
71 Возвращает dot(SamplePositionAtBarrelEnd, SamplePositionAtBarrelEnd) < BarrelRadius*BarrelRadius
```

<a id="sym-919233"></a>

## HitTestProjectedCylinder_DPV

Shaders/Private/DiaphragmDOF/DOFVignetteCommon.ush, строка 74 · function

```
half2 HitTestProjectedCylinder_DPV(const half2x2 PixelOffset,const uint2 BarrelData[2],const float BarrelRadius,out half2x2 SamplePositionAtBarrelEnd)
```

AST · строки 74–90

```
81 Объявляет — const half2x2 CocCenterAtBarrelEnd = dpv_interleave_registers( half2(UnpackFloat2FromUInt(BarrelData[0].x)), half2(UnpackFloat2FromUInt(BarrelData[1].x)) );
85 Объявляет — const half2 Factor = dpv_interleave_registers(half(asfloat(BarrelData[0].y)), half(asfloat(BarrelData[1].y)));
87 Записывает в SamplePositionAtBarrelEnd значение dpv_add(CocCenterAtBarrelEnd, dpv_mul(PixelOffset, Factor))
88 Объявляет — const half BarrelRadiusSqr = half(BarrelRadius*BarrelRadius);
89 Возвращает saturate(BarrelRadiusSqr - dpv_dot(SamplePositionAtBarrelEnd, SamplePositionAtBarrelEnd))
```

<a id="sym-919234"></a>

## HitTestMatteBoxFlag

Shaders/Private/DiaphragmDOF/DOFVignetteCommon.ush, строка 95 · function

```
float HitTestMatteBoxFlag(float3 RayOrigin,float3 RayDirection,float BarrelRadius,float BarrelLength,uint4 FlagDefinition)
```

AST · строки 95–128

```
97 Объявляет — float2 Unpacked0 = UnpackFloat2FromUInt(FlagDefinition.x);
98 Объявляет — float2 Unpacked1 = UnpackFloat2FromUInt(FlagDefinition.y);
100 Объявляет — float SinPlanePitch = Unpacked0.x;
101 Объявляет — float CosPlanePitch = Unpacked0.y;
102 Объявляет — float SinPlaneRoll = Unpacked1.x;
103 Объявляет — float CosPlaneRoll = Unpacked1.y;
105 Объявляет — float RcpSinPlanePitch = asfloat(FlagDefinition.z);
106 Объявляет — float PlaneLength = asfloat(FlagDefinition.w);
108 Если (PlaneLength > 0)
110   Объявляет — float3 PlaneNormal = float3(CosPlaneRoll*SinPlanePitch, SinPlaneRoll*SinPlanePitch, CosPlanePitch);
111   Объявляет — float PlaneDist = SinPlanePitch*BarrelRadius + CosPlanePitch*BarrelLength;
113   Объявляет — float HitAngle = dot(RayDirection, PlaneNormal);
114   Если (HitAngle != 0)
116     Объявляет — float Hit = (-dot(PlaneNormal, RayOrigin) + PlaneDist) / HitAngle;
117     Если (Hit > 0)
119       Объявляет — float3 HitPoint = RayOrigin + Hit * RayDirection;
121       Объявляет — bool bIsHit = BarrelLength < HitPoint.z && HitPoint.z < (BarrelLength + SinPlanePitch*PlaneLength);
122       Возвращает !bIsHit
127 Возвращает 1
```

<a id="sym-919235"></a>

## ProjectAndPackMatteBoxFlag

Shaders/Private/DiaphragmDOF/DOFVignetteCommon.ush, строка 132 · function

```
uint2 ProjectAndPackMatteBoxFlag(const float3 ObjectDirection,const float BarrelRadius,const float BarrelLength,const uint4 FlagDefinition)
```

AST · строки 132–172

```
139 Объявляет — float2 Unpacked0 = UnpackFloat2FromUInt(FlagDefinition.x);
140 Объявляет — float2 Unpacked1 = UnpackFloat2FromUInt(FlagDefinition.y);
142 Объявляет — float SinPitch = Unpacked0.x;
143 Объявляет — float CosPitch = Unpacked0.y;
144 Объявляет — float SinRoll = Unpacked1.x;
145 Объявляет — float CosRoll = Unpacked1.y;
147 Объявляет — float RcpSinPlanePitch = asfloat(FlagDefinition.z);
148 Объявляет — float FlagLength = asfloat(FlagDefinition.w);
151 Объявляет — float3 FlagPoint = float3( CosRoll * (BarrelRadius - CosPitch * FlagLength), SinRoll * (BarrelRadius - CosPitch * FlagLength), BarrelLength + FlagLength * SinPitch);
157 Объявляет — float Step = (FlagLength * SinPitch) / ObjectDirection.z;
158 Объявляет — float2 BarrelPoint = (FlagPoint - ObjectDirection * Step).xy;
161 Объявляет — float3 FlagPlaneNormal = float3( CosRoll * SinPitch, SinRoll * SinPitch, CosPitch);
165 Объявляет — float2 EdgeDirection = float2(FlagPlaneNormal.y, -FlagPlaneNormal.x);
167 Объявляет — uint Packed0 = PackFloat2ToUInt(BarrelPoint);
168 Объявляет — uint Packed1 = PackFloat2ToUInt(EdgeDirection);
169 Объявляет — uint2 Packed = uint2(Packed0, Packed1);
171 Возвращает Packed
```

<a id="sym-919236"></a>

## HitTestProjectedMatteBoxFlag

Shaders/Private/DiaphragmDOF/DOFVignetteCommon.ush, строка 174 · function

```
float HitTestProjectedMatteBoxFlag(const float2 SamplePositionAtBarrelEnd,const uint2 PackedProjectedMatteBoxFlag)
```

AST · строки 174–187

```
179 Объявляет — float2 BarrelPoint = UnpackFloat2FromUInt(PackedProjectedMatteBoxFlag.x);
180 Объявляет — float2 EdgeDirection = UnpackFloat2FromUInt(PackedProjectedMatteBoxFlag.y);
183 Объявляет — float2 Delta = SamplePositionAtBarrelEnd - BarrelPoint;
184 Объявляет — float Angle = Delta.x * EdgeDirection.y - Delta.y * EdgeDirection.x;
186 Возвращает Angle > 0
```

<a id="sym-919237"></a>

## HitTestProjectedMatteBoxFlag_DPV

Shaders/Private/DiaphragmDOF/DOFVignetteCommon.ush, строка 189 · function

```
half2 HitTestProjectedMatteBoxFlag_DPV(const half2x2 SamplePositionAtBarrelEnd,const uint2 PackedProjectedMatteBoxFlag[2])
```

AST · строки 189–209

```
194 Объявляет — half2x2 BarrelPoint = dpv_interleave_registers( (half2)UnpackFloat2FromUInt(PackedProjectedMatteBoxFlag[0].x), (half2)UnpackFloat2FromUInt(PackedProjectedMatteBoxFlag[1].x) );
198 Объявляет — half2x2 EdgeDirection = dpv_interleave_registers( (half2)UnpackFloat2FromUInt(PackedProjectedMatteBoxFlag[0].y), (half2)UnpackFloat2FromUInt(PackedProjectedMatteBoxFlag[1].y) );
204 Объявляет — half2x2 Delta = dpv_sub(SamplePositionAtBarrelEnd, BarrelPoint);
205 Объявляет — half2 Angle = dpv_cross(Delta, EdgeDirection);
207 Объявляет — const half Sharpness = 128.0;
208 Возвращает saturate(Angle * Sharpness)
```

<a id="sym-919238"></a>

## GetShortRangeGI

Shaders/Private/DiffuseIndirectComposite.usf, строка 171 · function

```
float3 GetShortRangeGI(uint2 PixelPos)
```

AST · строки 171–180

```
173 Объявляет — float3 Lighting = 0;
175 Ветка препроцессора — #if DIM_SHORT_RANGE_GI
176   Записывает в Lighting значение ShortRangeGITexture[uint3(PixelPos, 0)]
179 Возвращает Lighting
```

<a id="sym-919239"></a>

## GetShadingOcclusion

Shaders/Private/DiffuseIndirectComposite.usf, строка 182 · function

```
FShadingOcclusion GetShadingOcclusion(uint2 PixelPos,uint2 LumenBufferCoord,uint InBSDFIndex,float3 V,float3 N,float Roughness,float3 DiffuseColor,float InAO,bool bIsFoliage)
```

AST · строки 182–218

```
184 Объявляет — FShadingOcclusion Out = (FShadingOcclusion)0;
185 Записывает в Out.SpecularOcclusion значение 1
186 Записывает в Out.DiffuseOcclusion значение 1
188 Объявляет — uint2 ShortRangeAOCoord = ShortRangeAODownsampleFactor == LumenGIDownsampleFactor ? LumenBufferCoord : PixelPos;
190 Ветка препроцессора — #if DIM_APPLY_DIFFUSE_INDIRECT == DIM_APPLY_DIFFUSE_INDIRECT_SCREEN_PROBE_GATHER
191   Ветка препроцессора — #if DIM_SCREEN_BENT_NORMAL_MODE == 2
192     Объявляет — const float3 BentNormal = UnpackScreenBentNormal(ShortRangeAOTexture[uint3(ShortRangeAOCoord, InBSDFIndex)]);
193     Объявляет — const float AO = saturate(length(BentNormal));
194     Записывает в Out.SpecularOcclusion значение CalculateSpecularOcclusion(N, Roughness, AO, V, BentNormal)
195     Записывает в Out.DiffuseOcclusion значение AOMultiBounce(min(DiffuseColor, LumenMaxAOMultibounceAlbedo), AO)
196     Ветка препроцессора — #elif DIM_SCREEN_BENT_NORMAL_MODE == 1
197       Объявляет — const float3 BentNormal = N;
198       Объявляет — const float AO = ShortRangeAOTexture[uint3(ShortRangeAOCoord, InBSDFIndex)];
199       Записывает в Out.SpecularOcclusion значение CalculateSpecularOcclusion(N, Roughness, AO, V, BentNormal)
200       Записывает в Out.DiffuseOcclusion значение AOMultiBounce(min(DiffuseColor, LumenMaxAOMultibounceAlbedo), AO)
201       Ветка препроцессора — #else
202         Записывает в Out.SpecularOcclusion значение InAO
203         Записывает в Out.DiffuseOcclusion значение InAO
206   Записывает в Out.DiffuseOcclusion значение lerp(1, Out.DiffuseOcclusion, LumenAmbientOcclusionIntensity)
208   Если (bIsFoliage)
210     Записывает в Out.DiffuseOcclusion значение lerp(1, Out.DiffuseOcclusion, LumenFoliageOcclusionStrength)
213   Ветка препроцессора — #else
214     Записывает в Out.DiffuseOcclusion значение 1
217 Возвращает Out
```

<a id="sym-919240"></a>

## AddContrastAndSpecularScale

Shaders/Private/DiffuseIndirectComposite.usf, строка 220 · function

```
float3 AddContrastAndSpecularScale(float3 In)
```

AST · строки 220–225

```
223 Записывает в In значение pow(In * (1.f / 0.18f), LumenReflectionContrast) * 0.18f
224 Возвращает In * LumenReflectionSpecularScale
```

<a id="sym-919241"></a>

## MixSpecularAndRoughReflections

Shaders/Private/DiffuseIndirectComposite.usf, строка 227 · function

```
float3 MixSpecularAndRoughReflections(float InRoughness,bool bHasBackfaceDiffuse,float4 SpecularReflections,float3 RoughReflections)
```

AST · строки 227–244

```
229 Объявляет — const float FadeAlpha = LumenCombineReflectionsAlpha(InRoughness, bHasBackfaceDiffuse);
230 Объявляет — float3 Lighting = bLumenReflectionInputIsSSR ? RoughReflections : RoughReflections * (1 - FadeAlpha);
232 Если (bLumenReflectionInputIsSSR > 0)
235   Записывает в Lighting значение lerp(Lighting, SpecularReflections.rgb, SpecularReflections.a)
238 Иначе
238   Если (FadeAlpha > 0.0f)
240     Обновляет Lighting операцией += с SpecularReflections.rgb * FadeAlpha
243 Возвращает AddContrastAndSpecularScale(Lighting)
```

<a id="sym-919242"></a>

## CombineRoughSpecular

Shaders/Private/DiffuseIndirectComposite.usf, строка 246 · function

```
float3 CombineRoughSpecular(FGBufferData GBuffer,bool bHasBackfaceDiffuse,float NoV,float4 RayTracedReflections,float3 RoughReflections,float3 SpecularColor,float3 EnvBRDF)
```

AST · строки 246–259

```
248 Объявляет — float3 Lighting;
250 Если (GBuffer.ShadingModelID == SHADINGMODELID_CLEAR_COAT)
252   Записывает в Lighting значение ClearCoatLayerCombine(GBuffer, NoV, AddContrastAndSpecularScale(RayTracedReflections.xyz), AddContrastAndSpecularScale(RoughReflections), SpecularColor)
254 Иначе
256   Записывает в Lighting значение MixSpecularAndRoughReflections(GBuffer.Roughness, bHasBackfaceDiffuse, RayTracedReflections, RoughReflections) * EnvBRDF
258 Возвращает Lighting
```

<a id="sym-919243"></a>

## GetSSSCheckerboadSpecularScale

Shaders/Private/DiffuseIndirectComposite.usf, строка 261 · function

```
float GetSSSCheckerboadSpecularScale(uint2 PixelPos,bool bNeedsSeparateLightAccumulation)
```

AST · строки 261–273

```
263 Объявляет — float SpecularScale = 1.0f;
264 Если (bNeedsSeparateLightAccumulation && View.bSubsurfacePostprocessEnabled > 0 && View.bCheckerboardSubsurfaceProfileRendering > 0)
267   Объявляет — bool bChecker = CheckerFromPixelPos(PixelPos);
270   Записывает в SpecularScale значение !bChecker
272 Возвращает SpecularScale
```

<a id="sym-919244"></a>

## SubstrateIndirectLighting

Shaders/Private/DiffuseIndirectComposite.usf, строка 279 · function

```
FSubstrateDeferredLighting SubstrateIndirectLighting(uint2 PixelPos,uint2 LumenBufferCoord,FSubstrateMaterialContainer MaterialBuffer,inout FSubstrateAddressing SubstrateAddressing,FSubstratePixelHeader SubstratePixelHeader,in float3 V,in float InAO,in float3 InputDiffuseLighting,in float4 InputSpecularLighting)
```

AST с фрагментами · строки 279–360

```
290 Объявляет — FSubstrateDeferredLighting Out = GetInitialisedSubstrateDeferredLighting();
291 Объявляет — const FSubstrateIntegrationSettings Settings = InitSubstrateIntegrationSettings(false /*bForceFullyRough*/, Substrate.bRoughDiffuse, Substrate.PeelLayersAboveDepth, Substrate.bRoughnessTracking);
293 Вложенное определение — Substrate_for(uint ClosureIndex = 0, ClosureIndex < SubstratePixelHeader.ClosureCount, ++ClosureIndex)
359 Возвращает Out
```

<a id="sym-919245"></a>

## UpsampleLegacySSGI

Shaders/Private/DiffuseIndirectComposite.usf, строка 365 · function

```
float3 UpsampleLegacySSGI(uint2 PixelPos,float2 SceneBufferUV,FLumenMaterialData Material)
```

AST · строки 365–438

```
368 Объявляет — FSSDKernelConfig KernelConfig = CreateKernelConfig();
370 Ветка препроцессора — #if DEBUG_OUTPUT
372   Записывает в KernelConfig.DebugPixelPosition значение PixelPos
373   Записывает в KernelConfig.DebugEventCounter значение 0
378 Записывает в KernelConfig.bSampleKernelCenter значение true
379 Записывает в KernelConfig.BufferLayout значение CONFIG_SIGNAL_INPUT_LAYOUT
380 Записывает в KernelConfig.bUnroll значение true
382 Ветка препроцессора — #if DIM_UPSCALE_SSGI
384   Записывает в KernelConfig.SampleSet значение SAMPLE_SET_2X2_BILINEAR
385   Записывает в KernelConfig.BilateralDistanceComputation значение SIGNAL_WORLD_FREQUENCY_REF_METADATA_ONLY
386   Записывает в KernelConfig.WorldBluringDistanceMultiplier значение 16.0
388   Записывает в KernelConfig.BilateralSettings[0] значение BILATERAL_POSITION_BASED(3)
391   Записывает в KernelConfig.BufferSizeAndInvSize значение View.BufferSizeAndInvSize * float4(0.5, 0.5, 2.0, 2.0)
392   Записывает в KernelConfig.BufferBilinearUVMinMax значение View.BufferBilinearUVMinMax
394   Ветка препроцессора — #else
396     Записывает в KernelConfig.SampleSet значение SAMPLE_SET_1X1
397     Записывает в KernelConfig.bNormalizeSample значение true
400     Записывает в KernelConfig.BufferSizeAndInvSize значение View.BufferSizeAndInvSize
401     Записывает в KernelConfig.BufferBilinearUVMinMax значение View.BufferBilinearUVMinMax
406 Записывает в KernelConfig.BufferUV значение SceneBufferUV
409 Записывает в KernelConfig.CompressedRefSceneMetadata значение MaterialToCompressedSceneMetadata(Material.SceneDepth, Material.WorldNormal, Material.Roughness, Material.ShadingID)
410 Записывает в KernelConfig.RefBufferUV значение SceneBufferUV
411 Записывает в KernelConfig.RefSceneMetadataLayout значение METADATA_BUFFER_LAYOUT_DISABLED
413 Записывает в KernelConfig.HammersleySeed значение Rand3DPCG16(int3(PixelPos, View.StateFrameIndexMod8)).xy
415 Объявляет — FSSDSignalAccumulatorArray UncompressedAccumulators = CreateSignalAccumulatorArray();
416 Объявляет — FSSDCompressedSignalAccumulatorArray CompressedAccumulators = CompressAccumulatorArray( UncompressedAccumulators, CONFIG_ACCUMULATOR_VGPR_COMPRESSION);
419 Вызывает AccumulateKernel( KernelConfig, DiffuseIndirect_Textures_0, DiffuseIndirect_Textures_1, DiffuseIndirect_Textures_2, DiffuseIndirect_Textures_3, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators)
430 Объявляет — FSSDSignalSample Sample;
431 Ветка препроцессора — #if DIM_UPSCALE_SSGI
432   Записывает в Sample значение NormalizeToOneSample(UncompressedAccumulators.Array[0].Moment1)
433   Ветка препроцессора — #else
434     Записывает в Sample значение UncompressedAccumulators.Array[0].Moment1
437 Возвращает Sample.SceneColor.rgb
```

<a id="sym-919246"></a>

## RemapClearCoatDiffuseAndSpecularColor

Shaders/Private/DiffuseIndirectComposite.usf, строка 569 · prototype

```
RemapClearCoatDiffuseAndSpecularColor(GBuffer,NoV,DiffuseColor,SpecularColor)
```

Вхождение вызова · строки 569–569

```
569 В теле другой функции вызывается RemapClearCoatDiffuseAndSpecularColor(GBuffer, NoV, DiffuseColor, SpecularColor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919247"></a>

## GetLinearColor

Shaders/Private/DisplayMappingPixelShader.usf, строка 38 · function

```
float3 GetLinearColor(float3 InColor)
```

AST · строки 38–45

```
40 Ветка препроцессора — #if DISPLAY_MAPPING_INPUT_IS_LINEAR
41   Возвращает InColor
42   Ветка препроцессора — #else
43     Возвращает sRGBToLinear(InColor)
```

<a id="sym-919248"></a>

## GetPackedClipmap

Shaders/Private/DistanceField/GlobalDistanceField.usf, строка 58 · function

```
FPackedClipmap GetPackedClipmap(uint PackedClipmapIndex)
```

AST · строки 58–74

```
60 Объявляет — FPackedClipmapData ClipmapData = PackedClipmapBuffer[PackedClipmapIndex];
62 Объявляет — FPackedClipmap PackedClipmap;
64 Записывает в PackedClipmap.TranslatedWorldCenter значение ClipmapData.TranslatedWorldCenter
65 Записывает в PackedClipmap.WorldExtent значение ClipmapData.WorldExtent
67 Записывает в PackedClipmap.MeshSDFRadiusThreshold значение ClipmapData.MeshSDFRadiusThreshold
68 Записывает в PackedClipmap.InfluenceRadiusSq значение ClipmapData.InfluenceRadiusSq
70 Записывает в PackedClipmap.ClipmapIndex значение ClipmapData.ClipmapIndex
71 Записывает в PackedClipmap.bReadbackHasPendingStreaming значение ClipmapData.Flags != 0
73 Возвращает PackedClipmap
```

<a id="sym-919249"></a>

## SetSharedCullGridMaskBit

Shaders/Private/DistanceField/GlobalDistanceField.usf, строка 210 · function

```
void SetSharedCullGridMaskBit(uint3 LocalGridCoord)
```

AST · строки 210–222

```
212 Объявляет — uint BitIndex = LocalGridCoord.x + (LocalGridCoord.y + LocalGridCoord.z * CULL_GRID_FACTOR) * CULL_GRID_FACTOR;
213 Если (BitIndex >= 32)
215   Обновляет BitIndex операцией -= с 32
216   Вызывает InterlockedOr(SharedCullGridMask[1], 1u << BitIndex)
218 Иначе
220   Вызывает InterlockedOr(SharedCullGridMask[0], 1u << BitIndex)
```

<a id="sym-919250"></a>

## IsSharedCullGridMaskBitSet

Shaders/Private/DistanceField/GlobalDistanceField.usf, строка 224 · function

```
bool IsSharedCullGridMaskBitSet(uint3 LocalGridCoord)
```

AST · строки 224–236

```
226 Объявляет — uint BitIndex = LocalGridCoord.x + (LocalGridCoord.y + LocalGridCoord.z * CULL_GRID_FACTOR) * CULL_GRID_FACTOR;
227 Если (BitIndex >= 32)
229   Обновляет BitIndex операцией -= с 32
230   Возвращает (SharedCullGridMask[1] & (1u << BitIndex)) != 0
232 Иначе
234   Возвращает (SharedCullGridMask[0] & (1u << BitIndex)) != 0
```

<a id="sym-919251"></a>

## IsAnySharedCullGridMaskBitSet

Shaders/Private/DistanceField/GlobalDistanceField.usf, строка 238 · function

```
bool IsAnySharedCullGridMaskBitSet()
```

AST · строки 238–241

```
240 Возвращает SharedCullGridMask[0] != 0 || SharedCullGridMask[1] != 0
```

<a id="sym-919252"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceField/GlobalDistanceField.usf, строка 262 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919253"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceField/GlobalDistanceField.usf, строка 292 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919254"></a>

## SetSharedCullGridMaskBit

Shaders/Private/DistanceField/GlobalDistanceField.usf, строка 316 · prototype

```
SetSharedCullGridMaskBit(LocalPageGridCoord)
```

Вхождение вызова · строки 316–316

```
316 В теле другой функции вызывается SetSharedCullGridMaskBit(LocalPageGridCoord). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919255"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceField/GlobalDistanceField.usf, строка 322 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919256"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceField/GlobalDistanceField.usf, строка 448 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919257"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceField/GlobalDistanceField.usf, строка 455 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919258"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceField/GlobalDistanceField.usf, строка 462 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919259"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceField/GlobalDistanceField.usf, строка 469 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919260"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceField/GlobalDistanceField.usf, строка 476 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919261"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceField/GlobalDistanceField.usf, строка 483 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919262"></a>

## InterlockedAdd

Shaders/Private/DistanceField/GlobalDistanceField.usf, строка 555 · prototype

```
InterlockedAdd(RWPageComposeIndirectArgBuffer[0],GLOBAL_DISTANCE_FIELD_PAGE_GROUP_NUM,DestIndex)
```

Вхождение вызова · строки 555–555

```
555 В теле другой функции вызывается InterlockedAdd(RWPageComposeIndirectArgBuffer[0], GLOBAL_DISTANCE_FIELD_PAGE_GROUP_NUM, DestIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919263"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceField/GlobalDistanceField.usf, строка 639 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919264"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceField/GlobalDistanceField.usf, строка 660 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919265"></a>

## InterlockedAdd

Shaders/Private/DistanceField/GlobalDistanceField.usf, строка 665 · prototype

```
InterlockedAdd(RWCullGridAllocator[0],NumObjectsGridCell,GridCellStartOffset)
```

Употребления имени в той же области · [строка 464](symbols-0919.md#sym-918531) · [строка 754](symbols-0919.md#sym-918536) · [строка 269](symbols-0920.md#sym-919421) · [строка 20](symbols-0921.md#sym-920023)

Комментарий исходника

```
Allocate space in the array for our objects
```

<a id="sym-919266"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceField/GlobalDistanceField.usf, строка 671 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919267"></a>

## CompositeMeshSDF

Shaders/Private/DistanceField/GlobalDistanceFieldCompositeObjects.usf, строка 46 · function

```
void CompositeMeshSDF(uint ObjectIndex,FDFVector3 VoxelWorldCenter,inout float MinDistance,inout bool bVoxelHasOneSidedMeshes,inout bool bVoxelHasTwoSidedMeshes)
```

AST · строки 46–74

```
48 Объявляет — float MaxEarlyOutDistance = 0.0f;
50 Ветка препроцессора — #if COMPOSITE_COVERAGE_ATLAS
52   Записывает в MaxEarlyOutDistance значение ClipmapVoxelExtent * ONE_SIDED_BAND_SIZE
55 Объявляет — float MaxQueryDistance = min(InfluenceRadius, max(MinDistance, MaxEarlyOutDistance));
57 Объявляет — FDFObjectData DFObjectData = LoadDFObjectData(ObjectIndex);
58 Объявляет — float DistanceToOccluder = DistanceToNearestSurfaceForObject(DFObjectData, VoxelWorldCenter, MaxQueryDistance);
59 Записывает в MinDistance значение min(MinDistance, DistanceToOccluder)
61 Ветка препроцессора — #if COMPOSITE_COVERAGE_ATLAS
62   Если (abs(DistanceToOccluder) < ClipmapVoxelExtent * ONE_SIDED_BAND_SIZE)
64     Если (DFObjectData.bMostlyTwoSided)
66       Записывает в bVoxelHasTwoSidedMeshes значение true
68     Иначе
70       Записывает в bVoxelHasOneSidedMeshes значение true
```

<a id="sym-919268"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceField/GlobalDistanceFieldCompositeObjects.usf, строка 89 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919269"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceField/GlobalDistanceFieldCompositeObjects.usf, строка 141 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919270"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceField/GlobalDistanceFieldCompositeObjects.usf, строка 159 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919271"></a>

## CompositeMeshSDF

Shaders/Private/DistanceField/GlobalDistanceFieldCompositeObjects.usf, строка 167 · prototype

```
CompositeMeshSDF(ObjectIndex,VoxelWorldCenter,MinDistance,bVoxelHasOneSidedMeshes,bVoxelHasTwoSidedMeshes)
```

Вхождение вызова · строки 167–167

```
167 В теле другой функции вызывается CompositeMeshSDF(ObjectIndex, VoxelWorldCenter, MinDistance, bVoxelHasOneSidedMeshes, bVoxelHasTwoSidedMeshes). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919272"></a>

## CompositeMeshSDF

Shaders/Private/DistanceField/GlobalDistanceFieldCompositeObjects.usf, строка 176 · prototype

```
CompositeMeshSDF(ObjectIndex,VoxelWorldCenter,MinDistance,bVoxelHasOneSidedMeshes,bVoxelHasTwoSidedMeshes)
```

Вхождение вызова · строки 176–176

```
176 В теле другой функции вызывается CompositeMeshSDF(ObjectIndex, VoxelWorldCenter, MinDistance, bVoxelHasOneSidedMeshes, bVoxelHasTwoSidedMeshes). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919273"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceField/GlobalDistanceFieldCompositeObjects.usf, строка 182 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919274"></a>

## InterlockedOr

Shaders/Private/DistanceField/GlobalDistanceFieldCompositeObjects.usf, строка 236 · prototype

```
InterlockedOr(SharedCompositeMask,GLOBAL_DISTANCE_FIELD_PAGE_COVERAGE_BIT)
```

Вхождение вызова · строки 236–236

```
236 В теле другой функции вызывается InterlockedOr(SharedCompositeMask, GLOBAL_DISTANCE_FIELD_PAGE_COVERAGE_BIT). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919275"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceField/GlobalDistanceFieldCompositeObjects.usf, строка 249 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919276"></a>

## InterlockedOr

Shaders/Private/DistanceField/GlobalDistanceFieldCompositeObjects.usf, строка 254 · prototype

```
InterlockedOr(RWPageTableCombinedTexture[PageTableTextureCoord],SharedCompositeMask)
```

Вхождение вызова · строки 254–254

```
254 В теле другой функции вызывается InterlockedOr(RWPageTableCombinedTexture[PageTableTextureCoord], SharedCompositeMask). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919277"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceField/GlobalDistanceFieldCompositeObjects.usf, строка 318 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919278"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceField/GlobalDistanceFieldCompositeObjects.usf, строка 344 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919279"></a>

## SortObjectGridCell

Shaders/Private/DistanceField/GlobalDistanceFieldCompositeObjects.usf, строка 365 · prototype

```
SortObjectGridCell(ObjectGridCell)
```

Вхождение вызова · строки 365–365

```
365 В теле другой функции вызывается SortObjectGridCell(ObjectGridCell). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919280"></a>

## Newline

Shaders/Private/DistanceField/GlobalDistanceFieldDebug.usf, строка 114 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 114–114

```
114 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919281"></a>

## Print

Shaders/Private/DistanceField/GlobalDistanceFieldDebug.usf, строка 117 · prototype

```
Print(Context,GlobalDistanceFieldMaxPageNum)
```

Вхождение вызова · строки 117–117

```
117 В теле другой функции вызывается Print(Context, GlobalDistanceFieldMaxPageNum). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919282"></a>

## Newline

Shaders/Private/DistanceField/GlobalDistanceFieldDebug.usf, строка 118 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 118–118

```
118 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919283"></a>

## Print

Shaders/Private/DistanceField/GlobalDistanceFieldDebug.usf, строка 121 · prototype

```
Print(Context,NumAllocPages,FontRed)
```

Вхождение вызова · строки 121–121

```
121 В теле другой функции вызывается Print(Context, NumAllocPages, FontRed). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919284"></a>

## Newline

Shaders/Private/DistanceField/GlobalDistanceFieldDebug.usf, строка 122 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 122–122

```
122 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919285"></a>

## Print

Shaders/Private/DistanceField/GlobalDistanceFieldDebug.usf, строка 125 · prototype

```
Print(Context,NumFreePages,FontGreen)
```

Вхождение вызова · строки 125–125

```
125 В теле другой функции вызывается Print(Context, NumFreePages, FontGreen). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919286"></a>

## Newline

Shaders/Private/DistanceField/GlobalDistanceFieldDebug.usf, строка 126 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 126–126

```
126 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919287"></a>

## Print

Shaders/Private/DistanceField/GlobalDistanceFieldDebug.usf, строка 129 · prototype

```
Print(Context,PageStatsBuffer[0])
```

Вхождение вызова · строки 129–129

```
129 В теле другой функции вызывается Print(Context, PageStatsBuffer[0]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919288"></a>

## Newline

Shaders/Private/DistanceField/GlobalDistanceFieldDebug.usf, строка 130 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 130–130

```
130 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919289"></a>

## Print

Shaders/Private/DistanceField/GlobalDistanceFieldDebug.usf, строка 133 · prototype

```
Print(Context,PageStatsBuffer[1])
```

Вхождение вызова · строки 133–133

```
133 В теле другой функции вызывается Print(Context, PageStatsBuffer[1]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919290"></a>

## Newline

Shaders/Private/DistanceField/GlobalDistanceFieldDebug.usf, строка 134 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 134–134

```
134 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919291"></a>

## Print

Shaders/Private/DistanceField/GlobalDistanceFieldDebug.usf, строка 137 · prototype

```
Print(Context,PageStatsBuffer[2],FontOrange)
```

Вхождение вызова · строки 137–137

```
137 В теле другой функции вызывается Print(Context, PageStatsBuffer[2], FontOrange). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919292"></a>

## Newline

Shaders/Private/DistanceField/GlobalDistanceFieldDebug.usf, строка 138 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 138–138

```
138 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919293"></a>

## SampleHeightfield

Shaders/Private/DistanceField/GlobalDistanceFieldHeightfields.usf, строка 39 · function

```
FHeightfieldSample SampleHeightfield(FDFVector3 PreViewTranslation,FDFVector3 VoxelWorldCenter,float VoxelWorldExtent)
```

AST · строки 39–81

```
41 Объявляет — FHeightfieldSample Sample;
42 Записывает в Sample.bValid значение false
43 Записывает в Sample.HeightfieldIndex значение NumHeightfields
44 Записывает в Sample.TranslatedWorldPosition значение float3(0.0f, 0.0f, 0.0f)
45 Записывает в Sample.WorldNormal значение float3(0.0f, 0.0f, 0.0f)
47 Цикл — for (uint HeightfieldIndex = 0; HeightfieldIndex < NumHeightfields; HeightfieldIndex++)
49   Объявляет — float3 LocalPosition = DFMultiplyAffineDemote(VoxelWorldCenter, GetWorldToLocal(HeightfieldIndex));
50   Объявляет — float4 MinMaxHeightfieldUV;
51   Объявляет — float2 HeightfieldUV = GetHeightfieldUV(HeightfieldIndex, LocalPosition.xy, MinMaxHeightfieldUV);
53   Если (all(HeightfieldUV >= MinMaxHeightfieldUV.xy) && all(HeightfieldUV <= MinMaxHeightfieldUV.zw))
55     Записывает в Sample.HeightfieldIndex значение HeightfieldIndex
56     Выходит из ближайшего цикла или switch — break;
60 Если (Sample.HeightfieldIndex < NumHeightfields)
62   Объявляет — float3 LocalPosition = DFMultiplyAffineDemote(VoxelWorldCenter, GetWorldToLocal(Sample.HeightfieldIndex));
63   Объявляет — float4 MinMaxHeightfieldUV;
64   Объявляет — float2 HeightfieldUV = GetHeightfieldUV(Sample.HeightfieldIndex, LocalPosition.xy, MinMaxHeightfieldUV);
66   Если (all(HeightfieldUV >= MinMaxHeightfieldUV.xy) && all(HeightfieldUV <= MinMaxHeightfieldUV.zw))
68     Объявляет — float HeightfieldVisibility;
69     Объявляет — FDFVector3 WorldHeightfieldShadingPosition = GetHeightfieldWorldPositionAndNormal(Sample.HeightfieldIndex, LocalPosition.xy, HeightfieldUV, VoxelWorldExtent, Sample.WorldNormal, HeightfieldVisibility);
70     Записывает в Sample.TranslatedWorldPosition значение DFFastToTranslatedWorld(WorldHeightfieldShadingPosition, PreViewTranslation)
73     Если (HeightfieldVisibility > 0.5f)
75       Записывает в Sample.bValid значение true
80 Возвращает Sample
```

<a id="sym-919294"></a>

## ComputeHeightfieldDistance

Shaders/Private/DistanceField/GlobalDistanceFieldHeightfields.usf, строка 83 · function

```
float ComputeHeightfieldDistance(FHeightfieldSample HeightfieldSample,float3 TranslatedWorldPosition)
```

AST · строки 83–97

```
86 Объявляет — float DistanceToHeightfieldPlane = dot(HeightfieldSample.WorldNormal, TranslatedWorldPosition - HeightfieldSample.TranslatedWorldPosition);
89 Объявляет — const float MinInteriorDistance = -HeightfieldThickness;
90 Если (DistanceToHeightfieldPlane < MinInteriorDistance)
92   Записывает в DistanceToHeightfieldPlane значение MinInteriorDistance - DistanceToHeightfieldPlane
95 Объявляет — float HeightfieldMinDistance = clamp(DistanceToHeightfieldPlane, -InfluenceRadius, InfluenceRadius);
96 Возвращает HeightfieldMinDistance
```

<a id="sym-919295"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceField/GlobalDistanceFieldHeightfields.usf, строка 139 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919296"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceField/GlobalDistanceFieldHeightfields.usf, строка 146 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919297"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceField/GlobalDistanceFieldHeightfields.usf, строка 153 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919298"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceField/GlobalDistanceFieldHeightfields.usf, строка 160 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919299"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceField/GlobalDistanceFieldHeightfields.usf, строка 167 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919300"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceField/GlobalDistanceFieldHeightfields.usf, строка 174 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919301"></a>

## SortObjectGridCell

Shaders/Private/DistanceField/GlobalDistanceFieldHeightfields.usf, строка 331 · prototype

```
SortObjectGridCell(GridCell)
```

Вхождение вызова · строки 331–331

```
331 В теле другой функции вызывается SortObjectGridCell(GridCell). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919302"></a>

## Eikonal1

Shaders/Private/DistanceField/GlobalDistanceFieldMip.usf, строка 17 · function

```
float Eikonal1(float X,float Step)
```

AST · строки 17–20

```
19 Возвращает X + Step
```

<a id="sym-919303"></a>

## Eikonal2

Shaders/Private/DistanceField/GlobalDistanceFieldMip.usf, строка 22 · function

```
float Eikonal2(float X,float Y,float Step)
```

AST · строки 22–28

```
24 Объявляет — float SumU = X + Y;
25 Объявляет — float SumUSq = X * X + Y * Y;
26 Объявляет — float DistanceSq = SumU * SumU - 2.0f * (SumUSq - Step * Step);
27 Возвращает (1.0f / 2.0f) * (SumU + sqrt(DistanceSq))
```

<a id="sym-919304"></a>

## Eikonal3

Shaders/Private/DistanceField/GlobalDistanceFieldMip.usf, строка 30 · function

```
float Eikonal3(float X,float Y,float Z,float Step)
```

AST · строки 30–36

```
32 Объявляет — float SumU = X + Y + Z;
33 Объявляет — float SumUSq = X * X + Y * Y + Z * Z;
34 Объявляет — float DistanceSq = SumU * SumU - 3.0f * (SumUSq - Step * Step);
35 Возвращает (1.0f / 3.0f) * (SumU + sqrt(DistanceSq))
```

<a id="sym-919305"></a>

## LoadPrevDistanceFieldValue

Shaders/Private/DistanceField/GlobalDistanceFieldMip.usf, строка 45 · function

```
float LoadPrevDistanceFieldValue(int3 MipCoord,int3 Offset)
```

AST · строки 45–76

```
47 Записывает в MipCoord значение clamp(MipCoord + Offset, 0, (int)ClipmapMipResolution - 1)
49 Ветка препроцессора — #if READ_PAGES
51   Объявляет — float3 ScrolledClipmapUV = (MipCoord + 0.5f) * OneOverClipmapMipResolution;
52   Записывает в ScrolledClipmapUV значение frac(ScrolledClipmapUV + ClipmapUVScrollOffset)
53   Записывает в ScrolledClipmapUV значение frac(ScrolledClipmapUV)
55   Объявляет — int3 PageTableTextureCoord = saturate(ScrolledClipmapUV) * GlobalDistanceFieldClipmapSizeInPages + int3(0, 0, ClipmapIndex * GlobalDistanceFieldClipmapSizeInPages);
56   Объявляет — FGlobalDistanceFieldPage Page = UnpackGlobalDistanceFieldPage(PageTableTexture.Load(int4(PageTableTextureCoord, 0)));
58   Объявляет — float DistanceFieldValue = 1.0f;
59   Если (Page.bValid)
61     Объявляет — float3 PageUV = ComputeGlobalDistanceFieldPageUV(ScrolledClipmapUV, Page);
62     Записывает в DistanceFieldValue значение Texture3DSampleLevel(PageAtlasTexture, DistanceFieldSampler, PageUV, 0).x
63     Если (DistanceFieldValue < 1.0f)
65       Записывает в DistanceFieldValue значение DistanceFieldValue * CoarseDistanceFieldValueScale + CoarseDistanceFieldValueBias
69   Возвращает DistanceFieldValue
70   Ветка препроцессора — #else
72     Обновляет MipCoord.z операцией += с PrevClipmapOffsetZ
73     Возвращает PrevMipTexture[MipCoord].x
```

<a id="sym-919306"></a>

## InitObjectGridCell

Shaders/Private/DistanceField/GlobalDistanceFieldObjectGrid.ush, строка 14 · function

```
FObjectGridCell InitObjectGridCell()
```

AST · строки 14–19

```
16 Объявляет — FObjectGridCell GridCell;
17 Записывает в GridCell.PackedIndex4 значение uint4(DISTANCE_FIELD_OBJECT_GRID_INVALID_ID, DISTANCE_FIELD_OBJECT_GRID_INVALID_ID, DISTANCE_FIELD_OBJECT_GRID_INVALID_ID, DISTANCE_FIELD_OBJECT_GRID_INVALID_ID)
18 Возвращает GridCell
```

<a id="sym-919307"></a>

## PackObjectGridCellIndex

Shaders/Private/DistanceField/GlobalDistanceFieldObjectGrid.ush, строка 27 · function

```
uint PackObjectGridCellIndex(uint GPUSceneInstanceIndex,float Distance,float ObjectGridCellWorldExtent,float MaxQueryDistance)
```

AST · строки 27–33

```
29 Объявляет — float NormalizedPackedDistance = saturate((Distance + 0.25f * ObjectGridCellWorldExtent) / (MaxQueryDistance + 0.25f * ObjectGridCellWorldExtent));
30 Объявляет — uint PackedDistanceUInt = uint(clamp(NormalizedPackedDistance * (0xFF + 1.0f), 0, 0xFF));
31 Объявляет — uint GridCellElement = (GPUSceneInstanceIndex & 0xFFFFFF) | (PackedDistanceUInt << 24);
32 Возвращает GridCellElement
```

<a id="sym-919308"></a>

## UnpackObjectGridCellIndex

Shaders/Private/DistanceField/GlobalDistanceFieldObjectGrid.ush, строка 36 · function

```
FObjectGridCellIndex UnpackObjectGridCellIndex(uint PackedIndex)
```

AST · строки 36–42

```
38 Объявляет — FObjectGridCellIndex ObjectGridCellIndex;
39 Записывает в ObjectGridCellIndex.bValid значение PackedIndex < DISTANCE_FIELD_OBJECT_GRID_INVALID_ID
40 Записывает в ObjectGridCellIndex.GPUSceneInstanceIndex значение PackedIndex & 0xFFFFFF
41 Возвращает ObjectGridCellIndex
```

<a id="sym-919309"></a>

## AddToObjectGridCell

Shaders/Private/DistanceField/GlobalDistanceFieldObjectGrid.ush, строка 45 · function

```
void AddToObjectGridCell(inout FObjectGridCell ObjectGridCell,uint GPUSceneInstanceIndex,float Distance,float ObjectGridCellWorldExtent,float MaxQueryDistance)
```

AST · строки 45–69

```
47 Если (abs(Distance) < MaxQueryDistance)
49   Объявляет — uint PackedIndexToInsert = PackObjectGridCellIndex(GPUSceneInstanceIndex, Distance, ObjectGridCellWorldExtent, MaxQueryDistance);
51   Объявляет — uint MaxPackedIndex = 0;
52   Цикл — for (uint IndexInList = 0; IndexInList < DISTANCE_FIELD_OBJECT_GRID_CELL_SIZE; ++IndexInList)
54     Записывает в MaxPackedIndex значение max(MaxPackedIndex, ObjectGridCell.PackedIndex4[IndexInList])
57   Если (PackedIndexToInsert < MaxPackedIndex)
59     Цикл — for (uint IndexInList = 0; IndexInList < DISTANCE_FIELD_OBJECT_GRID_CELL_SIZE; ++IndexInList)
61       Если (ObjectGridCell.PackedIndex4[IndexInList] == MaxPackedIndex)
63         Записывает в ObjectGridCell.PackedIndex4[IndexInList] значение PackedIndexToInsert
64         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-919310"></a>

## SortObjectGridCell

Shaders/Private/DistanceField/GlobalDistanceFieldObjectGrid.ush, строка 72 · function

```
void SortObjectGridCell(inout FObjectGridCell ObjectGridCell)
```

AST · строки 72–84

```
74 Цикл — for (uint PassIndex = 0; PassIndex < DISTANCE_FIELD_OBJECT_GRID_CELL_SIZE - 1; ++PassIndex)
76   Цикл — for (uint ElementIndex = 0; ElementIndex < DISTANCE_FIELD_OBJECT_GRID_CELL_SIZE - PassIndex - 1; ++ElementIndex)
78     Объявляет — uint MinIndex = min(ObjectGridCell.PackedIndex4[ElementIndex], ObjectGridCell.PackedIndex4[ElementIndex + 1]);
79     Объявляет — uint MaxIndex = max(ObjectGridCell.PackedIndex4[ElementIndex], ObjectGridCell.PackedIndex4[ElementIndex + 1]);
80     Записывает в ObjectGridCell.PackedIndex4[ElementIndex] значение MinIndex
81     Записывает в ObjectGridCell.PackedIndex4[ElementIndex + 1] значение MaxIndex
```

<a id="sym-919311"></a>

## GlobalDistanceFieldPageLinearIndexToPageAtlasOffset

Shaders/Private/DistanceField/GlobalDistanceFieldShared.ush, строка 111 · function

```
uint3 GlobalDistanceFieldPageLinearIndexToPageAtlasOffset(FGlobalDistanceFieldPage Page)
```

AST · строки 111–124

```
113 Объявляет — uint3 PageAtlasOffset;
119 Записывает в PageAtlasOffset.x значение Page.PageIndex & 0x7F
120 Записывает в PageAtlasOffset.y значение (Page.PageIndex >> 7) & 0x7F
121 Записывает в PageAtlasOffset.z значение Page.PageIndex >> 14
123 Возвращает PageAtlasOffset
```

<a id="sym-919312"></a>

## PackGlobalDistanceFieldPage

Shaders/Private/DistanceField/GlobalDistanceFieldShared.ush, строка 126 · function

```
uint PackGlobalDistanceFieldPage(FGlobalDistanceFieldPage Page)
```

AST · строки 126–135

```
128 Объявляет — uint PackedPage = GLOBAL_DISTANCE_FIELD_INVALID_PAGE_ID;
129 Если (Page.bValid)
131   Записывает в PackedPage значение Page.PageIndex & 0x00FFFFFF
132   Обновляет PackedPage операцией |= с Page.bCoverage ? GLOBAL_DISTANCE_FIELD_PAGE_COVERAGE_BIT : 0
134 Возвращает PackedPage
```

<a id="sym-919313"></a>

## UnpackGlobalDistanceFieldPage

Shaders/Private/DistanceField/GlobalDistanceFieldShared.ush, строка 137 · function

```
FGlobalDistanceFieldPage UnpackGlobalDistanceFieldPage(uint PackedPage)
```

AST · строки 137–144

```
139 Объявляет — FGlobalDistanceFieldPage Page;
140 Записывает в Page.PageIndex значение PackedPage & 0x00FFFFFF
141 Записывает в Page.bCoverage значение PackedPage & GLOBAL_DISTANCE_FIELD_PAGE_COVERAGE_BIT
142 Записывает в Page.bValid значение PackedPage < GLOBAL_DISTANCE_FIELD_INVALID_PAGE_ID
143 Возвращает Page
```

<a id="sym-919314"></a>

## GetGlobalDistanceFieldPage

Shaders/Private/DistanceField/GlobalDistanceFieldShared.ush, строка 146 · function

```
FGlobalDistanceFieldPage GetGlobalDistanceFieldPage(float3 VolumeUV,uint ClipmapIndex)
```

AST · строки 146–151

```
148 Объявляет — int4 PageTableCoord = int4(saturate(VolumeUV) * GlobalDistanceFieldClipmapSizeInPages + int3(0, 0, ClipmapIndex * GlobalDistanceFieldClipmapSizeInPages), 0);
149 Объявляет — uint PackedPage = GlobalDistanceFieldPageTableTexture.Load(PageTableCoord);
150 Возвращает UnpackGlobalDistanceFieldPage(PackedPage)
```

<a id="sym-919315"></a>

## ComputeGlobalDistanceFieldPageUV

Shaders/Private/DistanceField/GlobalDistanceFieldShared.ush, строка 153 · function

```
void ComputeGlobalDistanceFieldPageUV(float3 VolumeUV,FGlobalDistanceFieldPage Page,out float3 OutPageUV,out float3 OutCoveragePageUV)
```

AST · строки 153–163

```
155 Объявляет — uint3 PageAtlasOffset = GlobalDistanceFieldPageLinearIndexToPageAtlasOffset(Page);
156 Объявляет — float3 VolumePageUV = frac(VolumeUV * GlobalDistanceFieldClipmapSizeInPages);
158 Объявляет — float3 PageAtlasCoord = PageAtlasOffset * GLOBAL_DISTANCE_FIELD_PAGE_RESOLUTION_IN_ATLAS + VolumePageUV * GLOBAL_DISTANCE_FIELD_PAGE_RESOLUTION + 0.5f;
159 Записывает в OutPageUV значение PageAtlasCoord * GlobalDistanceFieldInvPageAtlasSize
161 Объявляет — float3 CoveragePageAtlasCoord = PageAtlasOffset * GLOBAL_DISTANCE_FIELD_COVERAGE_PAGE_RESOLUTION_IN_ATLAS + VolumePageUV * GLOBAL_DISTANCE_FIELD_COVERAGE_PAGE_RESOLUTION + 0.5f;
162 Записывает в OutCoveragePageUV значение CoveragePageAtlasCoord * GlobalDistanceFieldInvCoverageAtlasSize
```

<a id="sym-919316"></a>

## ComputeGlobalDistanceFieldPageUV

Shaders/Private/DistanceField/GlobalDistanceFieldShared.ush, строка 165 · function

```
float3 ComputeGlobalDistanceFieldPageUV(float3 VolumeUV,FGlobalDistanceFieldPage Page)
```

AST · строки 165–172

```
167 Объявляет — uint3 PageAtlasOffset = GlobalDistanceFieldPageLinearIndexToPageAtlasOffset(Page);
168 Объявляет — float3 VolumePageUV = frac(VolumeUV * GlobalDistanceFieldClipmapSizeInPages);
169 Объявляет — float3 PageAtlasCoord = PageAtlasOffset * GLOBAL_DISTANCE_FIELD_PAGE_RESOLUTION_IN_ATLAS + VolumePageUV * GLOBAL_DISTANCE_FIELD_PAGE_RESOLUTION + 0.5f;
170 Объявляет — float3 PageUV = PageAtlasCoord * GlobalDistanceFieldInvPageAtlasSize;
171 Возвращает PageUV
```

<a id="sym-919317"></a>

## ComputeGlobalDistanceFieldCoveragePageUV

Shaders/Private/DistanceField/GlobalDistanceFieldShared.ush, строка 174 · function

```
float3 ComputeGlobalDistanceFieldCoveragePageUV(float3 VolumeUV,FGlobalDistanceFieldPage Page)
```

AST · строки 174–181

```
176 Объявляет — uint3 PageAtlasOffset = GlobalDistanceFieldPageLinearIndexToPageAtlasOffset(Page);
177 Объявляет — float3 VolumePageUV = frac(VolumeUV * GlobalDistanceFieldClipmapSizeInPages);
178 Объявляет — float3 CoveragePageAtlasCoord = PageAtlasOffset * GLOBAL_DISTANCE_FIELD_COVERAGE_PAGE_RESOLUTION_IN_ATLAS + VolumePageUV * GLOBAL_DISTANCE_FIELD_COVERAGE_PAGE_RESOLUTION + 0.5f;
179 Объявляет — float3 CoveragePageUV = CoveragePageAtlasCoord * GlobalDistanceFieldInvCoverageAtlasSize;
180 Возвращает CoveragePageUV
```

<a id="sym-919318"></a>

## EncodeGlobalDistanceFieldPageDistance

Shaders/Private/DistanceField/GlobalDistanceFieldShared.ush, строка 183 · function

```
float EncodeGlobalDistanceFieldPageDistance(float Distance,float ClipmapInfluenceRange)
```

AST · строки 183–186

```
185 Возвращает saturate(Distance / (2.0f * ClipmapInfluenceRange) + 0.5f)
```

<a id="sym-919319"></a>

## DecodeGlobalDistanceFieldPageDistance

Shaders/Private/DistanceField/GlobalDistanceFieldShared.ush, строка 188 · function

```
float DecodeGlobalDistanceFieldPageDistance(float EncodedDistance,float ClipmapInfluenceRange)
```

AST · строки 188–191

```
190 Возвращает (EncodedDistance * 2.0f - 1.0f) * ClipmapInfluenceRange
```

<a id="sym-919320"></a>

## ComputeGlobalUV

Shaders/Private/DistanceField/GlobalDistanceFieldShared.ush, строка 193 · function

```
float3 ComputeGlobalUV(float3 TranslatedWorldPosition,uint ClipmapIndex)
```

AST · строки 193–200

```
196 Объявляет — float4 TranslatedWorldToUVAddAndMul = GlobalVolumeTranslatedWorldToUVAddAndMul[ClipmapIndex];
197 Объявляет — float3 UV = frac(TranslatedWorldPosition * TranslatedWorldToUVAddAndMul.www + TranslatedWorldToUVAddAndMul.xyz);
198 Записывает в UV значение frac(UV)
199 Возвращает UV
```

<a id="sym-919321"></a>

## ComputeGlobalMipUV

Shaders/Private/DistanceField/GlobalDistanceFieldShared.ush, строка 202 · function

```
float3 ComputeGlobalMipUV(float3 TranslatedWorldPosition,uint ClipmapIndex)
```

AST · строки 202–212

```
204 Объявляет — float3 MipUV = saturate(TranslatedWorldPosition * GlobalDistanceFieldMipTranslatedWorldToUVScale[ClipmapIndex].xyz + GlobalDistanceFieldMipTranslatedWorldToUVBias[ClipmapIndex].xyz);
207 Объявляет — float MipUVMinZ = GlobalDistanceFieldMipTranslatedWorldToUVScale[ClipmapIndex].w;
208 Объявляет — float MipUVMaxZ = GlobalDistanceFieldMipTranslatedWorldToUVBias[ClipmapIndex].w;
209 Записывает в MipUV.z значение clamp(MipUV.z, MipUVMinZ, MipUVMaxZ)
211 Возвращает MipUV
```

<a id="sym-919322"></a>

## GetDistanceToNearestSurfaceGlobal

Shaders/Private/DistanceField/GlobalDistanceFieldShared.ush, строка 214 · function

```
float GetDistanceToNearestSurfaceGlobal(float3 TranslatedWorldPosition)
```

AST · строки 214–247

```
216 Объявляет — float Distance = 0.0f;
218 Цикл — for (uint ClipmapIndex = 0; ClipmapIndex < NumGlobalSDFClipmaps; ClipmapIndex++)
220   Объявляет — float DistanceFromClipmap = ComputeDistanceFromBoxToPointInside(GlobalVolumeTranslatedCenterAndExtent[ClipmapIndex].xyz, GlobalVolumeTranslatedCenterAndExtent[ClipmapIndex].www, TranslatedWorldPosition);
221   Объявляет — const float ClipmapVoxelExtent = GlobalVolumeTranslatedCenterAndExtent[ClipmapIndex].w * GlobalVolumeTexelSize;
222   Объявляет — const float ClipmapInfluenceRange = 2.0f * GLOBAL_DISTANCE_FIELD_INFLUENCE_RANGE_IN_VOXELS * ClipmapVoxelExtent;
224   Записывает в Distance значение ClipmapInfluenceRange
226   Если (DistanceFromClipmap > ClipmapVoxelExtent)
228     Объявляет — float3 ClipmapVolumeUV = ComputeGlobalUV(TranslatedWorldPosition, ClipmapIndex);
230     Объявляет — FGlobalDistanceFieldPage Page = GetGlobalDistanceFieldPage(ClipmapVolumeUV, ClipmapIndex);
231     Если (Page.bValid)
233       Объявляет — float3 PageUV = ComputeGlobalDistanceFieldPageUV(ClipmapVolumeUV, Page);
235       Объявляет — float DistanceFieldValue = Texture3DSampleLevel(GlobalDistanceFieldPageAtlasTexture, GlobalDistanceFieldPageAtlasTextureSampler, PageUV, 0).x;
237       Если (DistanceFieldValue < 1.0f)
239         Записывает в Distance значение DecodeGlobalDistanceFieldPageDistance(DistanceFieldValue, ClipmapInfluenceRange)
240         Выходит из ближайшего цикла или switch — break;
246 Возвращает Distance
```

<a id="sym-919323"></a>

## SampleGlobalDistanceField

Shaders/Private/DistanceField/GlobalDistanceFieldShared.ush, строка 249 · function

```
float SampleGlobalDistanceField(float3 TranslatedWorldPosition,float MaxDistance,int MinClipmapIndex)
```

AST · строки 249–272

```
251 Цикл — for (uint ClipmapIndex = MinClipmapIndex; ClipmapIndex < NumGlobalSDFClipmaps; ++ClipmapIndex)
253   Объявляет — const float ClipmapInfluenceRange = GLOBAL_DISTANCE_FIELD_INFLUENCE_RANGE_IN_VOXELS * 2.0f * GlobalVolumeTranslatedCenterAndExtent[ClipmapIndex].w * GlobalVolumeTexelSize;
255   Объявляет — float3 ClipmapVolumeUV = ComputeGlobalUV(TranslatedWorldPosition, ClipmapIndex);
256   Объявляет — FGlobalDistanceFieldPage Page = GetGlobalDistanceFieldPage(ClipmapVolumeUV, ClipmapIndex);
258   Если (Page.bValid)
260     Объявляет — float3 PageUV = ComputeGlobalDistanceFieldPageUV(ClipmapVolumeUV, Page);
262     Объявляет — float DistanceFieldValue = Texture3DSampleLevel(GlobalDistanceFieldPageAtlasTexture, GlobalDistanceFieldPageAtlasTextureSampler, PageUV, 0).x;
264     Если (DistanceFieldValue < 1.0f)
266       Возвращает DecodeGlobalDistanceFieldPageDistance(DistanceFieldValue, ClipmapInfluenceRange)
271 Возвращает MaxDistance
```

<a id="sym-919324"></a>

## GlobalDistanceFieldSampleClipmap

Shaders/Private/DistanceField/GlobalDistanceFieldShared.ush, строка 274 · function

```
float GlobalDistanceFieldSampleClipmap(float3 ClipmapVolumeUV,uint ClipmapIndex)
```

AST · строки 274–289

```
276 Объявляет — float DistanceFieldValue = 1.0f;
279 Записывает в ClipmapVolumeUV значение frac(ClipmapVolumeUV)
281 Объявляет — FGlobalDistanceFieldPage Page = GetGlobalDistanceFieldPage(ClipmapVolumeUV, ClipmapIndex);
282 Если (Page.bValid)
284   Объявляет — float3 PageUV = ComputeGlobalDistanceFieldPageUV(ClipmapVolumeUV, Page);
285   Записывает в DistanceFieldValue значение Texture3DSampleLevel(GlobalDistanceFieldPageAtlasTexture, GlobalDistanceFieldPageAtlasTextureSampler, PageUV, 0).x
288 Возвращает DistanceFieldValue
```

<a id="sym-919325"></a>

## GlobalDistanceFieldPageCentralDiff

Shaders/Private/DistanceField/GlobalDistanceFieldShared.ush, строка 291 · function

```
float3 GlobalDistanceFieldPageCentralDiff(float3 ClipmapVolumeUV,uint ClipmapIndex)
```

AST · строки 291–303

```
293 Объявляет — float3 TexelOffset = 0.5f * GlobalVolumeTexelSize;
295 Объявляет — float R = GlobalDistanceFieldSampleClipmap(ClipmapVolumeUV + float3(+TexelOffset.x, 0, 0), ClipmapIndex);
296 Объявляет — float L = GlobalDistanceFieldSampleClipmap(ClipmapVolumeUV + float3(-TexelOffset.x, 0, 0), ClipmapIndex);
297 Объявляет — float F = GlobalDistanceFieldSampleClipmap(ClipmapVolumeUV + float3(0, +TexelOffset.y, 0), ClipmapIndex);
298 Объявляет — float B = GlobalDistanceFieldSampleClipmap(ClipmapVolumeUV + float3(0, -TexelOffset.y, 0), ClipmapIndex);
299 Объявляет — float U = GlobalDistanceFieldSampleClipmap(ClipmapVolumeUV + float3(0, 0, +TexelOffset.z), ClipmapIndex);
300 Объявляет — float D = GlobalDistanceFieldSampleClipmap(ClipmapVolumeUV + float3(0, 0, -TexelOffset.z), ClipmapIndex);
302 Возвращает float3(R - L, F - B, U - D)
```

<a id="sym-919326"></a>

## ComputeGlobalDistanceFieldNormal

Shaders/Private/DistanceField/GlobalDistanceFieldShared.ush, строка 305 · function

```
float3 ComputeGlobalDistanceFieldNormal(float3 SampleTranslatedWorldPosition,uint ClipmapIndex,float3 FallbackNormal)
```

AST · строки 305–312

```
307 Объявляет — float3 ClipmapVolumeUV = ComputeGlobalUV(SampleTranslatedWorldPosition, ClipmapIndex);
308 Объявляет — float3 DistanceFieldGradient = GlobalDistanceFieldPageCentralDiff(ClipmapVolumeUV, ClipmapIndex);
309 Объявляет — float DistanceFieldGradientLength = length(DistanceFieldGradient);
310 Объявляет — float3 DistanceFieldNormal = DistanceFieldGradientLength > 0.001f ? DistanceFieldGradient / DistanceFieldGradientLength : FallbackNormal;
311 Возвращает DistanceFieldNormal
```

<a id="sym-919327"></a>

## GetDistanceFieldGradientGlobal

Shaders/Private/DistanceField/GlobalDistanceFieldShared.ush, строка 316 · function

```
float3 GetDistanceFieldGradientGlobal(float3 TranslatedWorldPosition)
```

AST · строки 316–356

```
318 Объявляет — float3 Gradient = float3(0, 0, 0.001f);
320 Цикл — for (uint ClipmapIndex = 0; ClipmapIndex < NumGlobalSDFClipmaps; ClipmapIndex++)
322   Объявляет — const float ClipmapVoxelExtent = GlobalVolumeTranslatedCenterAndExtent[ClipmapIndex].w * GlobalVolumeTexelSize;
323   Объявляет — const float DistanceFromClipmap = ComputeDistanceFromBoxToPointInside(GlobalVolumeTranslatedCenterAndExtent[ClipmapIndex].xyz, GlobalVolumeTranslatedCenterAndExtent[ClipmapIndex].www, TranslatedWorldPosition);
325   Если (DistanceFromClipmap >= ClipmapVoxelExtent)
327     Объявляет — const float3 ClipmapVolumeUV = ComputeGlobalUV(TranslatedWorldPosition, ClipmapIndex);
328     Объявляет — FGlobalDistanceFieldPage Page = GetGlobalDistanceFieldPage(ClipmapVolumeUV, ClipmapIndex);
330     Если (Page.bValid)
332       Объявляет — float3 PageUV = ComputeGlobalDistanceFieldPageUV(ClipmapVolumeUV, Page);
334       Объявляет — float DistanceFieldValue = Texture3DSampleLevel(GlobalDistanceFieldPageAtlasTexture, GlobalDistanceFieldPageAtlasTextureSampler, PageUV, 0).x;
337       Если (DistanceFieldValue < 0.9f)
339         Объявляет — float3 PageCentralDiff = GlobalDistanceFieldPageCentralDiff(ClipmapVolumeUV, ClipmapIndex);
341         Объявляет — const float ClipmapInfluenceRange = GLOBAL_DISTANCE_FIELD_INFLUENCE_RANGE_IN_VOXELS * 2.0f * ClipmapVoxelExtent;
342         Объявляет — const float PageDistanceDecodeFactor = 2.0f * ClipmapInfluenceRange;
343         Объявляет — float ClipmapExtent = GlobalVolumeTranslatedCenterAndExtent[ClipmapIndex].w;
346         Объявляет — const float BackwardsCompatibilityFactor = 128.0f * GlobalVolumeTexelSize;
347         Записывает в Gradient значение PageDistanceDecodeFactor * PageCentralDiff / (ClipmapExtent * BackwardsCompatibilityFactor)
349         Выходит из ближайшего цикла или switch — break;
355 Возвращает Gradient
```

<a id="sym-919328"></a>

## CalculateDistanceFieldApproxAO

Shaders/Private/DistanceField/GlobalDistanceFieldShared.ush, строка 358 · function

```
float CalculateDistanceFieldApproxAO(float3 TranslatedWorldPosition,float3 WorldNormal,uint NumSteps,float StepDistance,float StepScale,float DistanceBias,float MaxDistance)
```

AST · строки 358–395

```
361 Объявляет — int MinClipmapIndex = -1;
363 Цикл — for (uint ClipmapIndex = 0; ClipmapIndex < NumGlobalSDFClipmaps; ++ClipmapIndex)
365   Объявляет — float DistanceFromClipmap = ComputeDistanceFromBoxToPointInside(GlobalVolumeTranslatedCenterAndExtent[ClipmapIndex].xyz, GlobalVolumeTranslatedCenterAndExtent[ClipmapIndex].www, TranslatedWorldPosition);
366   Если (DistanceFromClipmap > MaxDistance)
368     Записывает в MinClipmapIndex значение ClipmapIndex
369     Выходит из ближайшего цикла или switch — break;
373 Если (MinClipmapIndex < 0)
375   Возвращает 1.0f
378 Объявляет — float Occlusion = 0.0f;
379 Объявляет — float W = 0.5f;
380 Объявляет — float TotalW = 0.0f;
382 Цикл — for (uint StepIndex = 0; StepIndex < NumSteps; ++StepIndex)
384   Объявляет — const float CurrentDistance = StepDistance + DistanceBias;
385   Объявляет — const float Dist = max(0.0f, SampleGlobalDistanceField(TranslatedWorldPosition + WorldNormal * CurrentDistance, CurrentDistance, MinClipmapIndex));
387   Обновляет Occlusion операцией += с W * Dist / CurrentDistance
388   Обновляет TotalW операцией += с W
389   Обновляет W операцией *= с 0.5f
391   Обновляет StepDistance операцией *= с StepScale
394 Возвращает saturate(Occlusion / TotalW)
```

<a id="sym-919329"></a>

## GetDistanceToNearestSurfaceGlobal

Shaders/Private/DistanceField/GlobalDistanceFieldShared.ush, строка 399 · function

```
float GetDistanceToNearestSurfaceGlobal(float3 TranslatedWorldPosition)
```

AST · строки 399–402

```
401 Возвращает MaxGlobalDFAOConeDistance
```

<a id="sym-919330"></a>

## GetDistanceFieldGradientGlobal

Shaders/Private/DistanceField/GlobalDistanceFieldShared.ush, строка 404 · function

```
float3 GetDistanceFieldGradientGlobal(float3 TranslatedWorldPosition)
```

Возвращает результат float3 с аргументами 0, 0, .001f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 404–407

```
406 Возвращает float3(0, 0, .001f)
```

<a id="sym-919331"></a>

## CalculateDistanceFieldApproxAO

Shaders/Private/DistanceField/GlobalDistanceFieldShared.ush, строка 409 · function

```
float CalculateDistanceFieldApproxAO(float3 TranslatedWorldPosition,float3 WorldNormal,uint NumSteps,float StepDistance,float StepScale,float DistanceBias,float MaxDistance)
```

AST · строки 409–412

```
411 Возвращает 1.0f
```

<a id="sym-919332"></a>

## GetDistanceToNearestSurfaceGlobal

Shaders/Private/DistanceField/GlobalDistanceFieldShared.ush, строка 416 · function

```
float GetDistanceToNearestSurfaceGlobal(FDFVector3 WorldPosition)
```

AST · строки 416–420

```
418 Объявляет — const float3 TranslatedWorldPosition = DFFastToTranslatedWorld(WorldPosition, ResolvedView.PreViewTranslation);
419 Возвращает GetDistanceToNearestSurfaceGlobal(TranslatedWorldPosition)
```

<a id="sym-919333"></a>

## GetDistanceToNearestSurfaceGlobal

Shaders/Private/DistanceField/GlobalDistanceFieldShared.ush, строка 422 · function

```
float GetDistanceToNearestSurfaceGlobal(FLWCVector3 WorldPosition)
```

AST · строки 422–425

```
424 Возвращает GetDistanceToNearestSurfaceGlobal(DFFromTileOffset(WorldPosition))
```

<a id="sym-919334"></a>

## GetDistanceFieldGradientGlobal

Shaders/Private/DistanceField/GlobalDistanceFieldShared.ush, строка 427 · function

```
float3 GetDistanceFieldGradientGlobal(FDFVector3 WorldPosition)
```

AST · строки 427–431

```
429 Объявляет — const float3 TranslatedWorldPosition = DFFastToTranslatedWorld(WorldPosition, ResolvedView.PreViewTranslation);
430 Возвращает GetDistanceFieldGradientGlobal(TranslatedWorldPosition)
```

<a id="sym-919335"></a>

## GetDistanceFieldGradientGlobal

Shaders/Private/DistanceField/GlobalDistanceFieldShared.ush, строка 433 · function

```
float3 GetDistanceFieldGradientGlobal(FLWCVector3 WorldPosition)
```

AST · строки 433–436

```
435 Возвращает GetDistanceFieldGradientGlobal(DFFromTileOffset(WorldPosition))
```

<a id="sym-919336"></a>

## CalculateDistanceFieldApproxAO

Shaders/Private/DistanceField/GlobalDistanceFieldShared.ush, строка 438 · function

```
float CalculateDistanceFieldApproxAO(FDFVector3 WorldPosition,float3 WorldNormal,uint NumSteps,float StepDistance,float StepScale,float DistanceBias,float MaxDistance)
```

AST · строки 438–442

```
440 Объявляет — const float3 TranslatedWorldPosition = DFFastToTranslatedWorld(WorldPosition, ResolvedView.PreViewTranslation);
441 Возвращает CalculateDistanceFieldApproxAO(TranslatedWorldPosition, WorldNormal, NumSteps, StepDistance, StepScale, DistanceBias, MaxDistance)
```

<a id="sym-919337"></a>

## CalculateDistanceFieldApproxAO

Shaders/Private/DistanceField/GlobalDistanceFieldShared.ush, строка 444 · function

```
float CalculateDistanceFieldApproxAO(FLWCVector3 WorldPosition,float3 WorldNormal,uint NumSteps,float StepDistance,float StepScale,float DistanceBias,float MaxDistance)
```

AST · строки 444–448

```
446 Объявляет — const float3 TranslatedWorldPosition = LWCToFloat(LWCAdd(WorldPosition, ResolvedView.TileOffset.PreViewTranslation));
447 Возвращает CalculateDistanceFieldApproxAO(TranslatedWorldPosition, WorldNormal, NumSteps, StepDistance, StepScale, DistanceBias, MaxDistance)
```

<a id="sym-919338"></a>

## UnpackPageUpdateTile

Shaders/Private/DistanceField/GlobalDistanceFieldUpdate.ush, строка 7 · function

```
uint3 UnpackPageUpdateTile(uint PackedPageTile)
```

AST · строки 7–14

```
9 Объявляет — uint3 GridCoord;
10 Записывает в GridCoord.x значение PackedPageTile & 0xFF
11 Записывает в GridCoord.y значение (PackedPageTile >> 8) & 0xFF
12 Записывает в GridCoord.z значение (PackedPageTile >> 16) & 0xFF
13 Возвращает GridCoord
```

<a id="sym-919339"></a>

## PackPageUpdateTile

Shaders/Private/DistanceField/GlobalDistanceFieldUpdate.ush, строка 16 · function

```
uint PackPageUpdateTile(uint3 GridCoord)
```

AST · строки 16–19

```
18 Возвращает GridCoord.x | (GridCoord.y << 8) | (GridCoord.z << 16)
```

<a id="sym-919340"></a>

## PageGridCoordToPageTableTextureCoord

Shaders/Private/DistanceField/GlobalDistanceFieldUpdate.ush, строка 27 · function

```
uint3 PageGridCoordToPageTableTextureCoord(uint3 PageGridCoord)
```

AST · строки 27–35

```
29 Объявляет — float3 PageTranslatedWorldCenter = PageGridCoord * PageCoordToPageTranslatedWorldCenterScale + PageCoordToPageTranslatedWorldCenterBias;
31 Объявляет — float3 ClipmapUV = frac(PageTranslatedWorldCenter * ClipmapVolumeTranslatedWorldToUVAddAndMul.www + ClipmapVolumeTranslatedWorldToUVAddAndMul.xyz);
33 Объявляет — int3 PageTableTextureCoord = clamp(saturate(ClipmapUV) * PageGridResolution, 0, PageGridResolution - 1) + int3(0, 0, PageTableClipmapOffsetZ);
34 Возвращает PageTableTextureCoord
```

<a id="sym-919341"></a>

## ComputeSquaredDistanceBetweenAABBs

Shaders/Private/DistanceField/GlobalDistanceFieldUpdate.ush, строка 37 · function

```
float ComputeSquaredDistanceBetweenAABBs(float3 CenterA,float3 ExtentA,float3 CenterB,float3 ExtentB)
```

AST · строки 37–41

```
39 Объявляет — float3 AxisDistances = max(abs(CenterB - CenterA) - (ExtentA + ExtentB), 0);
40 Возвращает dot(AxisDistances, AxisDistances)
```

<a id="sym-919342"></a>

## ComputeGlobalDistanceFieldClipmapIndex

Shaders/Private/DistanceField/GlobalDistanceFieldUtils.ush, строка 15 · function

```
uint ComputeGlobalDistanceFieldClipmapIndex(float3 TranslatedWorldPosition)
```

AST · строки 15–31

```
17 Объявляет — uint FoundClipmapIndex = 0;
19 Цикл — for (uint ClipmapIndex = 0; ClipmapIndex < NumGlobalSDFClipmaps; ClipmapIndex++)
21   Объявляет — float DistanceFromClipmap = ComputeDistanceFromBoxToPointInside(GlobalVolumeTranslatedCenterAndExtent[ClipmapIndex].xyz, GlobalVolumeTranslatedCenterAndExtent[ClipmapIndex].www, TranslatedWorldPosition);
23   Если (DistanceFromClipmap > GlobalVolumeTranslatedCenterAndExtent[ClipmapIndex].w * GlobalVolumeTexelSize)
25     Записывает в FoundClipmapIndex значение ClipmapIndex
26     Выходит из ближайшего цикла или switch — break;
30 Возвращает FoundClipmapIndex
```

<a id="sym-919343"></a>

## SetupGlobalSDFTraceInput

Shaders/Private/DistanceField/GlobalDistanceFieldUtils.ush, строка 57 · function

```
FGlobalSDFTraceInput SetupGlobalSDFTraceInput(float3 InTranslatedWorldRayStart,float3 InWorldRayDirection,float InMinTraceDistance,float InMaxTraceDistance,float InStepFactor,float InMinStepFactor)
```

AST · строки 57–73

```
59 Объявляет — FGlobalSDFTraceInput TraceInput;
60 Записывает в TraceInput.TranslatedWorldRayStart значение InTranslatedWorldRayStart
61 Записывает в TraceInput.WorldRayDirection значение InWorldRayDirection
62 Записывает в TraceInput.MinTraceDistance значение InMinTraceDistance
63 Записывает в TraceInput.MaxTraceDistance значение InMaxTraceDistance
64 Записывает в TraceInput.StepFactor значение InStepFactor
65 Записывает в TraceInput.MinStepFactor значение InMinStepFactor
66 Записывает в TraceInput.bExpandSurfaceUsingRayTimeInsteadOfMaxDistance значение true
67 Записывает в TraceInput.InitialMaxDistance значение 0
68 Записывает в TraceInput.VoxelSizeRelativeBias значение 0.0f
69 Записывает в TraceInput.VoxelSizeRelativeRayEndBias значение 0.0f
70 Записывает в TraceInput.bDitheredTransparency значение false
71 Записывает в TraceInput.DitherScreenCoord значение float2(0, 0)
72 Возвращает TraceInput
```

<a id="sym-919344"></a>

## GlobalSDFTraceResultIsHit

Shaders/Private/DistanceField/GlobalDistanceFieldUtils.ush, строка 85 · function

```
bool GlobalSDFTraceResultIsHit(FGlobalSDFTraceResult TraceResult)
```

Результат определяет оператор >= для левого операнда TraceResult.HitTime и правого операнда 0.0f.

AST · строки 85–88

```
87 Возвращает TraceResult.HitTime >= 0.0f
```

<a id="sym-919345"></a>

## RayTraceGlobalDistanceField

Shaders/Private/DistanceField/GlobalDistanceFieldUtils.ush, строка 90 · function

```
FGlobalSDFTraceResult RayTraceGlobalDistanceField(FGlobalSDFTraceInput TraceInput)
```

AST с фрагментами · строки 90–200

```
92 Объявляет — FGlobalSDFTraceResult TraceResult;
93 Записывает в TraceResult.HitTime значение -1.0f
94 Записывает в TraceResult.HitClipmapIndex значение 0
95 Записывает в TraceResult.TotalStepsTaken значение 0
96 Записывает в TraceResult.ExpandSurfaceAmount значение 0
98 Объявляет — float TraceNoise = InterleavedGradientNoise(TraceInput.DitherScreenCoord.xy, View.StateFrameIndexMod8);
99 Объявляет — uint MinClipmapIndex = ComputeGlobalDistanceFieldClipmapIndex(TraceInput.TranslatedWorldRayStart + TraceInput.MinTraceDistance * TraceInput.WorldRayDirection);
100 Объявляет — float MaxDistance = TraceInput.InitialMaxDistance;
101 Объявляет — float MinRayTime = TraceInput.MinTraceDistance;
103 Объявляет — LOOP for (uint ClipmapIndex = MinClipmapIndex;
104 Операция — ClipmapIndex < NumGlobalSDFClipmaps && TraceResult.HitTime < 0.0f
104 Фрагмент с неоднозначным синтаксисом — ++ClipmapIndex)
106 Объявляет — float ClipmapVoxelExtent = GlobalVolumeTranslatedCenterAndExtent[ClipmapIndex].w * GlobalVolumeTexelSize;
107 Объявляет — float MinStepSize = TraceInput.MinStepFactor * ClipmapVoxelExtent;
108 Объявляет — float ExpandSurfaceDistance = ClipmapVoxelExtent;
109 Объявляет — float ClipmapRayBias = ClipmapVoxelExtent * TraceInput.VoxelSizeRelativeBias;
110 Объявляет — float ClipmapRayLength = TraceInput.MaxTraceDistance - ClipmapVoxelExtent * TraceInput.VoxelSizeRelativeRayEndBias;
112 Объявляет — float3 GlobalVolumeTranslatedCenter = GlobalVolumeTranslatedCenterAndExtent[ClipmapIndex].xyz;
113 Объявляет — float GlobalVolumeExtent = GlobalVolumeTranslatedCenterAndExtent[ClipmapIndex].w - ClipmapVoxelExtent;
114 Объявляет — float3 TranslatedWorldRayEnd = TraceInput.TranslatedWorldRayStart + TraceInput.WorldRayDirection * ClipmapRayLength;
115 Объявляет — float2 IntersectionTimes = LineBoxIntersect(TraceInput.TranslatedWorldRayStart, TranslatedWorldRayEnd, GlobalVolumeTranslatedCenter - GlobalVolumeExtent.xxx, GlobalVolumeTranslatedCenter + GlobalVolumeExtent.xxx);
116 Обновляет IntersectionTimes.xy операцией *= с ClipmapRayLength
117 Записывает в IntersectionTimes.x значение max(IntersectionTimes.x, MinRayTime)
118 Записывает в IntersectionTimes.x значение max(IntersectionTimes.x, ClipmapRayBias)
120 Если (IntersectionTimes.x < IntersectionTimes.y)
123   Записывает в MinRayTime значение IntersectionTimes.y
125   Объявляет — float SampleRayTime = IntersectionTimes.x;
126   Объявляет — const float ClipmapInfluenceRange = GLOBAL_DISTANCE_FIELD_INFLUENCE_RANGE_IN_VOXELS * 2.0f * GlobalVolumeTranslatedCenterAndExtent[ClipmapIndex].w * GlobalVolumeTexelSize;
128   Объявляет — uint StepIndex = 0;
129   Объявляет — const uint MaxSteps = 256;
131   Объявляет — LOOP for (;
132   Операция — StepIndex < MaxSteps
132   Фрагмент с неоднозначным синтаксисом — ++StepIndex)
134   Объявляет — float3 SampleTranslatedWorldPosition = TraceInput.TranslatedWorldRayStart + TraceInput.WorldRayDirection * SampleRayTime;
136   Объявляет — float3 ClipmapVolumeUV = ComputeGlobalUV(SampleTranslatedWorldPosition, ClipmapIndex);
137   Объявляет — float3 MipUV = ComputeGlobalMipUV(SampleTranslatedWorldPosition, ClipmapIndex);
139   Объявляет — float DistanceFieldMipValue = Texture3DSampleLevel(GlobalDistanceFieldMipTexture, GlobalDistanceFieldMipTextureSampler, MipUV, 0).x;
140   Объявляет — float DistanceField = DecodeGlobalDistanceFieldPageDistance(DistanceFieldMipValue, GlobalDistanceFieldMipFactor * ClipmapInfluenceRange);
141   Объявляет — float Coverage = 1;
142   Объявляет — FGlobalDistanceFieldPage Page = GetGlobalDistanceFieldPage(ClipmapVolumeUV, ClipmapIndex);
144   Если (Page.bValid && DistanceFieldMipValue < GlobalDistanceFieldMipTransition)
146     Объявляет — float3 PageUV = ComputeGlobalDistanceFieldPageUV(ClipmapVolumeUV, Page);
148     Ветка препроцессора — #if GLOBALSDF_USE_COVERAGE_BASED_EXPAND
149       Если (Page.bCoverage)
151         Ветка препроцессора — #if GLOBALSDF_SIMPLE_COVERAGE_BASED_EXPAND
152           Записывает в Coverage значение 0
153           Ветка препроцессора — #else
154             Объявляет — float3 CoveragePageUV;
155             Вызывает ComputeGlobalDistanceFieldPageUV(ClipmapVolumeUV, Page, PageUV, CoveragePageUV)
156             Записывает в Coverage значение Texture3DSampleLevel(GlobalDistanceFieldCoverageAtlasTexture, GlobalDistanceFieldCoverageAtlasTextureSampler, CoveragePageUV, 0).x
161     Объявляет — float DistanceFieldValue = Texture3DSampleLevel(GlobalDistanceFieldPageAtlasTexture, GlobalDistanceFieldPageAtlasTextureSampler, PageUV, 0).x;
162     Записывает в DistanceField значение DecodeGlobalDistanceFieldPageDistance(DistanceFieldValue, ClipmapInfluenceRange)
165   Записывает в MaxDistance значение max(DistanceField, MaxDistance)
167   Объявляет — float ExpandSurfaceTime = TraceInput.bExpandSurfaceUsingRayTimeInsteadOfMaxDistance ? SampleRayTime - ClipmapRayBias : MaxDistance;
168   Объявляет — float ExpandSurfaceScale = lerp(NotCoveredExpandSurfaceScale, CoveredExpandSurfaceScale, Coverage);
170   Объявляет — const float ExpandSurfaceFalloff = 2.0f * ExpandSurfaceDistance;
171   Объявляет — const float ExpandSurfaceAmount = ExpandSurfaceDistance * saturate(ExpandSurfaceTime / ExpandSurfaceFalloff) * ExpandSurfaceScale;
173   Объявляет — float StepNoise = InterleavedGradientNoise(TraceInput.DitherScreenCoord.xy, View.StateFrameIndexMod8 * MaxSteps + StepIndex);
175   Если (DistanceField < ExpandSurfaceAmount && (!TraceInput.bDitheredTransparency || (StepNoise * (1 - Coverage) <= DitheredTransparencyStepThreshold && TraceNoise * (1 - Coverage) <= DitheredTransparencyTraceThreshold)))
178     Записывает в TraceResult.HitTime значение max(SampleRayTime + DistanceField - ExpandSurfaceAmount, 0.0f)
179     Записывает в TraceResult.HitClipmapIndex значение ClipmapIndex
180     Записывает в TraceResult.ExpandSurfaceAmount значение ExpandSurfaceAmount
181     Выходит из ближайшего цикла или switch — break;
184   Объявляет — float LocalMinStepSize = MinStepSize * lerp(NotCoveredMinStepScale, 1.0f, Coverage);
185   Объявляет — float StepDistance = max(DistanceField * TraceInput.StepFactor, LocalMinStepSize);
186   Обновляет SampleRayTime операцией += с StepDistance
189   Если (SampleRayTime > IntersectionTimes.y || TraceResult.HitTime >= 0.0f)
191     Выходит из ближайшего цикла или switch — break;
195   Обновляет TraceResult.TotalStepsTaken операцией += с StepIndex
199 Возвращает TraceResult
```

<a id="sym-919346"></a>

## ClipRayToStartOutsideGlobalSDF

Shaders/Private/DistanceField/GlobalDistanceFieldUtils.ush, строка 202 · function

```
void ClipRayToStartOutsideGlobalSDF(inout float3 TranslatedRayOrigin,float3 RayDirection,inout float RayLength)
```

AST · строки 202–221

```
204 Объявляет — uint ClipmapIndex = NumGlobalSDFClipmaps - 1;
206 Объявляет — float3 TranslatedWorldRayEnd = TranslatedRayOrigin + RayDirection * RayLength;
207 Объявляет — float ClipmapVoxelExtent = GlobalVolumeTranslatedCenterAndExtent[ClipmapIndex].w * GlobalVolumeTexelSize;
208 Объявляет — float GlobalVolumeExtent = GlobalVolumeTranslatedCenterAndExtent[ClipmapIndex].w - ClipmapVoxelExtent;
209 Объявляет — float3 GlobalVolumeTranslatedCenter = GlobalVolumeTranslatedCenterAndExtent[ClipmapIndex].xyz;
210 Объявляет — float2 IntersectionTimes = LineBoxIntersect(TranslatedRayOrigin, TranslatedWorldRayEnd, GlobalVolumeTranslatedCenter - GlobalVolumeExtent.xxx, GlobalVolumeTranslatedCenter + GlobalVolumeExtent.xxx);
212 Если (IntersectionTimes.x < IntersectionTimes.y)
216   Записывает в IntersectionTimes.y значение max((32.f / 31.f) * IntersectionTimes.y - 1.f / 31.f, 0)
218   Обновляет TranslatedRayOrigin операцией += с RayDirection * IntersectionTimes.y * RayLength
219   Записывает в RayLength значение max(RayLength * (1.0f - IntersectionTimes.y), 0)
```

<a id="sym-919347"></a>

## GetAOMaxDistance

Shaders/Private/DistanceFieldAOShared.ush, строка 27 · function

```
float GetAOMaxDistance()
```

Возвращает результат max с аргументами AOObjectMaxDistance, AOGlobalMaxOcclusionDistance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает max(AOObjectMaxDistance, AOGlobalMaxOcclusionDistance)
```

<a id="sym-919348"></a>

## GetStepOffset

Shaders/Private/DistanceFieldAOShared.ush, строка 32 · function

```
float GetStepOffset(float StepIndex)
```

AST · строки 32–39

```
37 Объявляет — float temp = AOStepExponentScale * StepIndex;
38 Возвращает AOStepScale * (temp * temp + 1)
```

<a id="sym-919349"></a>

## EncodeDownsampledGBuffer

Shaders/Private/DistanceFieldAOShared.ush, строка 46 · function

```
float4 EncodeDownsampledGBuffer(in float3 WorldNormal,float SceneDepth)
```

AST · строки 46–53

```
48 Ветка препроцессора — #if METAL_ES3_1_PROFILE
50   Записывает в SceneDepth значение min(SceneDepth, 65500.0f)
52 Возвращает float4(WorldNormal, SceneDepth)
```

<a id="sym-919350"></a>

## GetDownsampledGBuffer

Shaders/Private/DistanceFieldAOShared.ush, строка 55 · function

```
void GetDownsampledGBuffer(float2 ScreenUV,out float3 OutNormal,out float OutDepth)
```

AST · строки 55–60

```
57 Объявляет — float4 TextureValue = Texture2DSampleLevel(DistanceFieldNormalTexture, DistanceFieldNormalSampler, ScreenUV, 0);
58 Записывает в OutNormal значение TextureValue.xyz
59 Записывает в OutDepth значение TextureValue.w
```

<a id="sym-919351"></a>

## GetDownsampledDepth

Shaders/Private/DistanceFieldAOShared.ush, строка 62 · function

```
float GetDownsampledDepth(float2 ScreenUV)
```

AST · строки 62–65

```
64 Возвращает abs(Texture2DSampleLevel(DistanceFieldNormalTexture, DistanceFieldNormalSampler, ScreenUV, 0).w)
```

<a id="sym-919352"></a>

## FindBestAxisVectors2

Shaders/Private/DistanceFieldAOShared.ush, строка 76 · function

```
void FindBestAxisVectors2(float3 InZAxis,out float3 OutXAxis,out float3 OutYAxis)
```

AST · строки 76–81

```
78 Объявляет — float3 UpVector = abs(InZAxis.z) < 0.999 ? float3(0,0,1) : float3(1,0,0);
79 Записывает в OutXAxis значение normalize( cross( UpVector, InZAxis ) )
80 Записывает в OutYAxis значение cross( InZAxis, OutXAxis )
```

<a id="sym-919353"></a>

## ComputeBentNormal

Shaders/Private/DistanceFieldAOShared.ush, строка 83 · function

```
float3 ComputeBentNormal(float3 RecordWorldNormal,uint RelativeRecordIndex)
```

AST · строки 83–104

```
85 Объявляет — float3 TangentX;
86 Объявляет — float3 TangentY;
87 Вызывает FindBestAxisVectors2(RecordWorldNormal, TangentX, TangentY)
89 Объявляет — float3 UnoccludedDirection = 0;
91 Цикл — for (uint ConeIndex = 0; ConeIndex < NUM_CONE_DIRECTIONS; ConeIndex++)
93   Объявляет — float3 ConeDirection = SampleDirections[ConeIndex].xyz;
94   Объявляет — float3 RotatedConeDirection = ConeDirection.x * TangentX + ConeDirection.y * TangentY + ConeDirection.z * RecordWorldNormal;
96   Объявляет — float ConeVisibility = RecordConeVisibility[RelativeRecordIndex * NUM_CONE_DIRECTIONS + ConeIndex];
97   Обновляет UnoccludedDirection операцией += с ConeVisibility * RotatedConeDirection
100 Объявляет — float InvNumSamples = 1.0f / (float)NUM_CONE_DIRECTIONS;
101 Записывает в UnoccludedDirection значение UnoccludedDirection * (BentNormalNormalizeFactor * InvNumSamples)
103 Возвращает UnoccludedDirection
```

<a id="sym-919354"></a>

## UpsampleDFAO

Shaders/Private/DistanceFieldAOShared.ush, строка 113 · function

```
FUpsampleDFAOOutput UpsampleDFAO(float2 BufferUV,float SceneDepth)
```

AST · строки 113–164

```
115 Объявляет — FUpsampleDFAOOutput UpsampleDFAOOutput;
117 Объявляет — float2 DistanceFieldUVs = min(BufferUV, AOBufferBilinearUVMax);
119 Операция — #define BILATERAL_UPSAMPLE 1
120 Ветка препроцессора — #if BILATERAL_UPSAMPLE
121   Объявляет — float2 LowResBufferSize = floor(View.BufferSizeAndInvSize.xy / AO_DOWNSAMPLE_FACTOR);
122   Объявляет — float2 LowResTexelSize = 1.0f / LowResBufferSize;
123   Объявляет — float2 Corner00UV = floor(DistanceFieldUVs * LowResBufferSize - .5f) / LowResBufferSize + .5f * LowResTexelSize;
124   Объявляет — float2 BilinearWeights = (DistanceFieldUVs - Corner00UV) * LowResBufferSize;
126   Объявляет — float4 TextureValues00 = Texture2DSampleLevel(BentNormalAOTexture, BentNormalAOSampler, Corner00UV, 0);
127   Объявляет — float4 TextureValues10 = Texture2DSampleLevel(BentNormalAOTexture, BentNormalAOSampler, Corner00UV + float2(LowResTexelSize.x, 0), 0);
128   Объявляет — float4 TextureValues01 = Texture2DSampleLevel(BentNormalAOTexture, BentNormalAOSampler, Corner00UV + float2(0, LowResTexelSize.y), 0);
129   Объявляет — float4 TextureValues11 = Texture2DSampleLevel(BentNormalAOTexture, BentNormalAOSampler, Corner00UV + LowResTexelSize, 0);
131   Объявляет — float4 CornerWeights = float4( (1 - BilinearWeights.y) * (1 - BilinearWeights.x), (1 - BilinearWeights.y) * BilinearWeights.x, BilinearWeights.y * (1 - BilinearWeights.x), BilinearWeights.y * BilinearWeights.x);
137   Объявляет — float Epsilon = .0001f;
139   Объявляет — float4 CornerDepths = float4(TextureValues00.w, TextureValues10.w, TextureValues01.w, TextureValues11.w);
140   Объявляет — float4 DepthWeights = 1.0f / (abs(CornerDepths - SceneDepth.xxxx) + Epsilon);
141   Объявляет — float4 FinalWeights = CornerWeights * DepthWeights;
143   Объявляет — float InvWeight = 1.0f / dot(FinalWeights, 1);
145   Объявляет — float3 InterpolatedResult = (FinalWeights.x * TextureValues00.xyz + FinalWeights.y * TextureValues10.xyz + FinalWeights.z * TextureValues01.xyz + FinalWeights.w * TextureValues11.xyz) * InvWeight;
152   Объявляет — float3 BentNormal = InterpolatedResult.xyz;
154   Ветка препроцессора — #else
155     Объявляет — float3 BentNormal = Texture2DSampleLevel(BentNormalAOTexture, BentNormalAOSampler, DistanceFieldUVs, 0).xyz;
159 Записывает в UpsampleDFAOOutput.BentNormal значение BentNormal
161 Записывает в UpsampleDFAOOutput.FadeAlpha значение saturate((AOMaxViewDistance - SceneDepth) * DistanceFadeScale)
163 Возвращает UpsampleDFAOOutput
```

<a id="sym-919355"></a>

## ApplyDFAO

Shaders/Private/DistanceFieldAOShared.ush, строка 166 · function

```
float3 ApplyDFAO(FUpsampleDFAOOutput UpsampleDFAOOutput,float3 WorldNormal)
```

Возвращает результат lerp с аргументами WorldNormal, UpsampleDFAOOutput.BentNormal, UpsampleDFAOOutput.FadeAlpha. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает lerp(WorldNormal, UpsampleDFAOOutput.BentNormal, UpsampleDFAOOutput.FadeAlpha)
```

<a id="sym-919356"></a>

## UpsampleDFAO

Shaders/Private/DistanceFieldAOShared.ush, строка 171 · function

```
float3 UpsampleDFAO(float2 BufferUV,float SceneDepth,float3 WorldNormal)
```

AST · строки 171–175

```
173 Объявляет — FUpsampleDFAOOutput UpsampleDFAOOutput = UpsampleDFAO(BufferUV, SceneDepth);
174 Возвращает ApplyDFAO(UpsampleDFAOOutput, WorldNormal)
```

<a id="sym-919357"></a>

## ComputeTileCoordinateFromScreenGrid

Shaders/Private/DistanceFieldAOShared.ush, строка 197 · function

```
uint2 ComputeTileCoordinateFromScreenGrid(uint2 OutputCoordinate)
```

AST · строки 197–201

```
199 Объявляет — uint2 TileCoordinate = OutputCoordinate * TRACE_DOWNSAMPLE_FACTOR / CULLED_TILE_SIZEX;
200 Возвращает TileCoordinate
```

<a id="sym-919358"></a>

## GetBaseLevelScreenUVFromScreenGrid

Shaders/Private/DistanceFieldAOShared.ush, строка 203 · function

```
float2 GetBaseLevelScreenUVFromScreenGrid(uint2 OutputCoordinate,float JitterScale)
```

AST · строки 203–207

```
205 Объявляет — float2 BaseLevelScreenUV = (OutputCoordinate * TRACE_DOWNSAMPLE_FACTOR + JitterOffset * JitterScale + float2(.5f, .5f)) * BaseLevelTexelSize;
206 Возвращает BaseLevelScreenUV
```

<a id="sym-919359"></a>

## GetBaseLevelScreenUVFromScreenGrid

Shaders/Private/DistanceFieldAOShared.ush, строка 209 · function

```
float2 GetBaseLevelScreenUVFromScreenGrid(uint2 OutputCoordinate)
```

Возвращает результат GetBaseLevelScreenUVFromScreenGrid с аргументами OutputCoordinate, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает GetBaseLevelScreenUVFromScreenGrid(OutputCoordinate, 1)
```

<a id="sym-919360"></a>

## GetScreenUVFromScreenGrid

Shaders/Private/DistanceFieldAOShared.ush, строка 214 · function

```
float2 GetScreenUVFromScreenGrid(uint2 OutputCoordinate,float JitterScale)
```

AST · строки 214–218

```
216 Объявляет — float2 ScreenUV = ((OutputCoordinate * TRACE_DOWNSAMPLE_FACTOR + JitterOffset * JitterScale) * AO_DOWNSAMPLE_FACTOR + View.ViewRectMin.xy + float2(.5f, .5f)) * View.BufferSizeAndInvSize.zw;
217 Возвращает ScreenUV
```

<a id="sym-919361"></a>

## GetScreenUVFromScreenGrid

Shaders/Private/DistanceFieldAOShared.ush, строка 220 · function

```
float2 GetScreenUVFromScreenGrid(uint2 OutputCoordinate)
```

Возвращает результат GetScreenUVFromScreenGrid с аргументами OutputCoordinate, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает GetScreenUVFromScreenGrid(OutputCoordinate, 1)
```

<a id="sym-919362"></a>

## ComputeHistoryWeightBasedOnPosition

Shaders/Private/DistanceFieldLightingPost.usf, строка 27 · function

```
float ComputeHistoryWeightBasedOnPosition(float2 ScreenPosition,float SceneDepth,float2 OldScreenPosition,float HistoryCameraDepth)
```

AST · строки 27–36

```
29 Объявляет — float3 TranslatedWorldPosition = mul(float4(GetScreenPositionForProjectionType(ScreenPosition, SceneDepth), SceneDepth, 1), View.ScreenToTranslatedWorld).xyz;
30 Объявляет — float3 PrevPositionTranslatedWorld = mul(float4(GetScreenPositionForProjectionType(OldScreenPosition, HistoryCameraDepth), HistoryCameraDepth, 1), View.PrevScreenToTranslatedWorld).xyz;
32 Объявляет — float DistanceToHistoryValue = length(PrevPositionTranslatedWorld - TranslatedWorldPosition);
33 Объявляет — float RelativeHistoryDistanceThreshold = HistoryDistanceThreshold / 1000.0f;
35 Возвращает DistanceToHistoryValue / SceneDepth > RelativeHistoryDistanceThreshold ? 0.0f : 1.0f
```

<a id="sym-919363"></a>

## GetNormalWeights

Shaders/Private/DistanceFieldLightingPost.usf, строка 44 · function

```
float4 GetNormalWeights(float2 Corner00UV,float2 LowResTexelSize,float3 WorldNormal)
```

AST · строки 44–77

```
46 Объявляет — float4 NormalWeights;
49 Объявляет — float3 SampleWorldNormal;
50 Объявляет — float Unused;
51 Вызывает GetDownsampledGBuffer(Corner00UV, SampleWorldNormal, Unused)
52 Записывает в NormalWeights.x значение dot(SampleWorldNormal, WorldNormal)
56 Объявляет — float3 SampleWorldNormal;
57 Объявляет — float Unused;
58 Вызывает GetDownsampledGBuffer(Corner00UV + float2(LowResTexelSize.x, 0), SampleWorldNormal, Unused)
59 Записывает в NormalWeights.y значение dot(SampleWorldNormal, WorldNormal)
63 Объявляет — float3 SampleWorldNormal;
64 Объявляет — float Unused;
65 Вызывает GetDownsampledGBuffer(Corner00UV + float2(0, LowResTexelSize.y), SampleWorldNormal, Unused)
66 Записывает в NormalWeights.z значение dot(SampleWorldNormal, WorldNormal)
70 Объявляет — float3 SampleWorldNormal;
71 Объявляет — float Unused;
72 Вызывает GetDownsampledGBuffer(Corner00UV + LowResTexelSize, SampleWorldNormal, Unused)
73 Записывает в NormalWeights.w значение dot(SampleWorldNormal, WorldNormal)
76 Возвращает max(NormalWeights, .0001f)
```

<a id="sym-919364"></a>

## ComputeSampleWeightBasedOnPosition

Shaders/Private/DistanceFieldLightingPost.usf, строка 79 · function

```
float ComputeSampleWeightBasedOnPosition(float4 ReferencePlane,float2 SampleScreenUV,float SampleDepth)
```

AST · строки 79–89

```
81 Объявляет — float2 SampleScreenPosition = ApplyScreenTransform(SampleScreenUV, UVToScreenPos);
82 Объявляет — float3 SampleTranslatedWorldPosition = mul(float4(GetScreenPositionForProjectionType(SampleScreenPosition, SampleDepth), SampleDepth, 1), PrimaryView.ScreenToTranslatedWorld).xyz;
84 Объявляет — float PlaneDistance = dot(ReferencePlane, float4(SampleTranslatedWorldPosition, 1));
86 Объявляет — float Epsilon = .0001f;
87 Объявляет — float RelativeDistance = 1000 * abs(PlaneDistance) / SampleDepth;
88 Возвращает min(10.0f / (RelativeDistance + Epsilon), 1)
```

<a id="sym-919365"></a>

## GeometryAwareUpsample

Shaders/Private/DistanceFieldLightingPost.usf, строка 91 · function

```
void GeometryAwareUpsample(float4 UVAndScreenPos,out float4 OutBentNormal)
```

AST · строки 91–150

```
93 Объявляет — float3 WorldNormal;
94 Объявляет — float SceneDepth;
95 Вызывает GetDownsampledGBuffer(UVAndScreenPos.xy, WorldNormal, SceneDepth)
97 Объявляет — float3 TranslatedWorldPosition = mul(float4(GetScreenPositionForProjectionType(UVAndScreenPos.zw, SceneDepth), SceneDepth, 1), PrimaryView.ScreenToTranslatedWorld).xyz;
99 Объявляет — float4 ReferencePlane = float4(WorldNormal, -dot(TranslatedWorldPosition, WorldNormal));
101 Объявляет — float2 LowResBufferSize = BentNormalBufferAndTexelSize.xy;
102 Объявляет — float2 LowResTexelSize = BentNormalBufferAndTexelSize.zw;
103 Объявляет — float2 Corner00UV = floor((UVAndScreenPos.xy - DistanceFieldGBufferJitterOffset) * LowResBufferSize) * LowResTexelSize;
104 Объявляет — float2 BilinearWeights = (UVAndScreenPos.xy - Corner00UV - DistanceFieldGBufferJitterOffset) * LowResBufferSize;
105 Объявляет — float2 LowResCorner00UV = Corner00UV + .5f * LowResTexelSize;
107 Объявляет — float4 TextureValues00 = Texture2DSampleLevel(BentNormalAOTexture, BentNormalAOSampler, LowResCorner00UV, 0);
108 Объявляет — float4 TextureValues10 = Texture2DSampleLevel(BentNormalAOTexture, BentNormalAOSampler, LowResCorner00UV + float2(LowResTexelSize.x, 0), 0);
109 Объявляет — float4 TextureValues01 = Texture2DSampleLevel(BentNormalAOTexture, BentNormalAOSampler, LowResCorner00UV + float2(0, LowResTexelSize.y), 0);
110 Объявляет — float4 TextureValues11 = Texture2DSampleLevel(BentNormalAOTexture, BentNormalAOSampler, LowResCorner00UV + LowResTexelSize, 0);
112 Объявляет — float4 CornerWeights = float4( (1 - BilinearWeights.y) * (1 - BilinearWeights.x), (1 - BilinearWeights.y) * BilinearWeights.x, BilinearWeights.y * (1 - BilinearWeights.x), BilinearWeights.y * BilinearWeights.x);
118 Объявляет — float4 CornerDepths = float4(TextureValues00.w, TextureValues10.w, TextureValues01.w, TextureValues11.w);
120 Объявляет — float4 PositionWeights;
121 Записывает в PositionWeights.x значение ComputeSampleWeightBasedOnPosition(ReferencePlane, LowResCorner00UV, CornerDepths.x)
122 Записывает в PositionWeights.y значение ComputeSampleWeightBasedOnPosition(ReferencePlane, LowResCorner00UV + float2(LowResTexelSize.x, 0), CornerDepths.y)
123 Записывает в PositionWeights.z значение ComputeSampleWeightBasedOnPosition(ReferencePlane, LowResCorner00UV + float2(0, LowResTexelSize.y), CornerDepths.z)
124 Записывает в PositionWeights.w значение ComputeSampleWeightBasedOnPosition(ReferencePlane, LowResCorner00UV + LowResTexelSize, CornerDepths.w)
127 Объявляет — float Epsilon = .0001f;
130 Объявляет — float2 FullResCorner00UV = Corner00UV + DistanceFieldGBufferJitterOffset + 0.5f * DistanceFieldGBufferTexelSize;
131 Объявляет — float4 NormalWeights = GetNormalWeights(FullResCorner00UV, LowResTexelSize, WorldNormal);
133 Объявляет — float4 FinalWeights = CornerWeights * PositionWeights * NormalWeights;
135 Объявляет — float InvSafeWeight = 1.0f / max(dot(FinalWeights, 1), .00001f);
137 Объявляет — float3 AverageBentNormal = (FinalWeights.x * TextureValues00.xyz + FinalWeights.y * TextureValues10.xyz + FinalWeights.z * TextureValues01.xyz + FinalWeights.w * TextureValues11.xyz) * InvSafeWeight;
144 Записывает в OutBentNormal значение float4(AverageBentNormal, SceneDepth)
146 Объявляет — float BentNormalLength = length(OutBentNormal.rgb);
147 Объявляет — float3 NormalizedBentNormal = OutBentNormal.rgb / max(BentNormalLength, .0001f);
148 Записывает в OutBentNormal.rgb значение NormalizedBentNormal * BentNormalLength
```

<a id="sym-919366"></a>

## GeometryAwareUpsample

Shaders/Private/DistanceFieldLightingPost.usf, строка 157 · prototype

```
GeometryAwareUpsample(UVAndScreenPos,OutBentNormal)
```

Вхождение вызова · строки 157–157

```
157 В теле другой функции вызывается GeometryAwareUpsample(UVAndScreenPos, OutBentNormal). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919367"></a>

## GeometryAwareUpsample

Shaders/Private/DistanceFieldLightingPost.usf, строка 167 · prototype

```
GeometryAwareUpsample(UVAndScreenPos,NewValue)
```

Вхождение вызова · строки 167–167

```
167 В теле другой функции вызывается GeometryAwareUpsample(UVAndScreenPos, NewValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919368"></a>

## LoadDFAssetData

Shaders/Private/DistanceFieldLightingShared.ush, строка 103 · function

```
FDFAssetData LoadDFAssetData(StructuredBuffer<float4> AssetDataBuffer,uint Offset)
```

AST · строки 103–121

```
105 Объявляет — uint4 Vector0 = asuint(AssetDataBuffer[Offset + 0]);
106 Объявляет — float4 Vector1 = AssetDataBuffer[Offset + 1];
107 Объявляет — float4 Vector2 = AssetDataBuffer[Offset + 2];
109 Объявляет — FDFAssetData Data;
110 Записывает в Data.IndirectionDimensions.x значение Vector0.x & INDIRECTION_DIMENSION_MASK
111 Записывает в Data.IndirectionDimensions.y значение (Vector0.x >> 10) & INDIRECTION_DIMENSION_MASK
112 Записывает в Data.IndirectionDimensions.z значение (Vector0.x >> 20) & INDIRECTION_DIMENSION_MASK
113 Записывает в Data.NumMips значение Vector0.x >> 30
114 Записывает в Data.IndirectionTableOffset значение Vector0.y
116 Записывает в Data.DistanceFieldToVolumeScaleBias значение float2(Vector1.w, Vector2.w)
117 Записывает в Data.VolumeToIndirectionScale значение Vector1.xyz
118 Записывает в Data.VolumeToIndirectionAdd значение Vector2.xyz
120 Возвращает Data
```

<a id="sym-919369"></a>

## LoadDFAssetData

Shaders/Private/DistanceFieldLightingShared.ush, строка 124 · function

```
FDFAssetData LoadDFAssetData(uint AssetIndex,uint ReversedMipIndex)
```

Возвращает результат LoadDFAssetData с аргументами SceneDistanceFieldAssetData, AssetIndex * DF_ASSET_DATA_STRIDE + ReversedMipIndex * DF_ASSET_DATA_MIP_STRIDE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает LoadDFAssetData(SceneDistanceFieldAssetData, AssetIndex * DF_ASSET_DATA_STRIDE + ReversedMipIndex * DF_ASSET_DATA_MIP_STRIDE)
```

<a id="sym-919370"></a>

## LoadDFAssetDataHighestResolution

Shaders/Private/DistanceFieldLightingShared.ush, строка 131 · function

```
FDFAssetData LoadDFAssetDataHighestResolution(uint AssetIndex)
```

AST · строки 131–135

```
133 Объявляет — uint NumMips = LoadDFAssetData(AssetIndex, 0).NumMips;
134 Возвращает LoadDFAssetData(AssetIndex, NumMips - 1)
```

<a id="sym-919371"></a>

## GetCulledNumObjects

Shaders/Private/DistanceFieldLightingShared.ush, строка 143 · function

```
uint GetCulledNumObjects()
```

Возвращает результат индексирования ObjectIndirectArguments значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа ObjectIndirectArguments.

AST · строки 143–147

```
146 Возвращает ObjectIndirectArguments[1]
```

<a id="sym-919372"></a>

## LoadDFObjectBounds

Shaders/Private/DistanceFieldLightingShared.ush, строка 176 · function

```
FDFObjectBounds LoadDFObjectBounds(uint ObjectIndex)
```

AST · строки 176–201

```
178 Объявляет — FDFObjectBounds Bounds;
180 Объявляет — float4 Vector0 = SceneObjectBounds[ObjectIndex * DF_OBJECT_BOUNDS_STRIDE + 0];
181 Объявляет — float3 PositionHigh = Vector0.xyz;
183 Объявляет — float4 Vector1 = SceneObjectBounds[ObjectIndex * DF_OBJECT_BOUNDS_STRIDE + 1];
184 Объявляет — float3 PositionLow = Vector1.xyz;
186 Записывает в Bounds.Center значение MakeDFVector3(PositionHigh, PositionLow)
187 Записывает в Bounds.SphereRadius значение Vector1.w
189 Объявляет — float4 Vector2 = SceneObjectBounds[ObjectIndex * DF_OBJECT_BOUNDS_STRIDE + 2];
190 Записывает в Bounds.BoxExtent значение Vector2.xyz
192 Объявляет — uint Flags = asuint(Vector2.w);
193 Записывает в Bounds.OftenMoving значение Flags & 1U
194 Записывает в Bounds.bCastShadow значение (Flags & 2U) != 0U
195 Записывает в Bounds.bIsNaniteMesh значение (Flags & 4U) != 0U
196 Записывает в Bounds.bEmissiveLightSource значение (Flags & 8U) != 0U
197 Записывает в Bounds.bVisible значение (Flags & 16U) != 0U
198 Записывает в Bounds.bAffectIndirectLightingWhileHidden значение (Flags & 32U) != 0U
200 Возвращает Bounds
```

<a id="sym-919373"></a>

## LoadHeightfieldObjectBounds

Shaders/Private/DistanceFieldLightingShared.ush, строка 211 · function

```
FHeightfieldObjectBounds LoadHeightfieldObjectBounds(uint ObjectIndex)
```

AST · строки 211–230

```
213 Объявляет — FHeightfieldObjectBounds Bounds;
215 Объявляет — float4 Vector0 = SceneHeightfieldObjectBounds[ObjectIndex * HEIGHTFIELD_OBJECT_BOUNDS_STRIDE + 0];
216 Объявляет — float4 Vector1 = SceneHeightfieldObjectBounds[ObjectIndex * HEIGHTFIELD_OBJECT_BOUNDS_STRIDE + 1];
218 Объявляет — float3 PositionHigh = Vector0.xyz;
219 Объявляет — float3 RelativeWorldPosition = Vector1.xyz;
221 Записывает в Bounds.BoxOrigin значение DFTwoSum(PositionHigh, RelativeWorldPosition)
223 Объявляет — float4 Vector2 = SceneHeightfieldObjectBounds[ObjectIndex * HEIGHTFIELD_OBJECT_BOUNDS_STRIDE + 2];
224 Записывает в Bounds.BoxExtent значение Vector2.xyz
226 Объявляет — uint Flags = asuint(Vector2.w);
227 Записывает в Bounds.bInAtlas значение Flags & 1U
229 Возвращает Bounds
```

<a id="sym-919374"></a>

## LoadDFObjectDataFromBuffer

Shaders/Private/DistanceFieldLightingShared.ush, строка 265 · function

```
FDFObjectData LoadDFObjectDataFromBuffer(StructuredBuffer<float4> SourceBuffer,uint ObjectIndex)
```

AST · строки 265–301

```
267 Объявляет — float3 PositionHigh = SourceBuffer[ObjectIndex * DF_OBJECT_DATA_STRIDE + 0].xyz;
269 Объявляет — FDFObjectData Data;
271 Объявляет — float4 V0 = SourceBuffer[ObjectIndex * DF_OBJECT_DATA_STRIDE + 1];
272 Объявляет — float4 V1 = SourceBuffer[ObjectIndex * DF_OBJECT_DATA_STRIDE + 2];
273 Объявляет — float4 V2 = SourceBuffer[ObjectIndex * DF_OBJECT_DATA_STRIDE + 3];
274 Объявляет — float4x4 RelativeWorldToVolume = transpose(float4x4(V0, V1, V2, float4(0.0f, 0.0f, 0.0f, 1.0f)));
276 Записывает в Data.WorldToVolume значение MakeDFInverseMatrix4x3(PositionHigh, RelativeWorldToVolume)
278 Объявляет — float4 Vector3 = SourceBuffer[ObjectIndex * DF_OBJECT_DATA_STRIDE + 4];
279 Записывает в Data.VolumePositionExtent значение Vector3.xyz
280 Записывает в Data.VolumeSurfaceBias значение abs(Vector3.w)
281 Записывает в Data.bMostlyTwoSided значение Vector3.w < 0.0f
283 Объявляет — float4 Vector4 = SourceBuffer[ObjectIndex * DF_OBJECT_DATA_STRIDE + 5];
284 Записывает в Data.MinMaxDrawDistance2 значение Vector4.xy
285 Записывает в Data.SelfShadowBias значение Vector4.z
286 Записывает в Data.GPUSceneInstanceIndex значение asuint(Vector4.w)
288 Записывает в V0 значение SourceBuffer[ObjectIndex * DF_OBJECT_DATA_STRIDE + 6]
289 Записывает в V1 значение SourceBuffer[ObjectIndex * DF_OBJECT_DATA_STRIDE + 7]
290 Записывает в V2 значение SourceBuffer[ObjectIndex * DF_OBJECT_DATA_STRIDE + 8]
291 Объявляет — float4x4 VolumeToRelativeWorld = transpose(float4x4(V0, V1, V2, float4(0.0f, 0.0f, 0.0f, 1.0f)));
293 Записывает в Data.VolumeToWorld значение MakeDFMatrix(PositionHigh, VolumeToRelativeWorld)
295 Объявляет — float4 Vector8 = SourceBuffer[ObjectIndex * DF_OBJECT_DATA_STRIDE + 9];
296 Записывает в Data.VolumeToWorldScale значение Vector8.xyz
297 Записывает в Data.VolumeScale значение min(Data.VolumeToWorldScale.x, min(Data.VolumeToWorldScale.y, Data.VolumeToWorldScale.z))
298 Записывает в Data.AssetIndex значение asuint(Vector8.w)
300 Возвращает Data
```

<a id="sym-919375"></a>

## LoadHeightfieldObjectDataFromBuffer

Shaders/Private/DistanceFieldLightingShared.ush, строка 311 · function

```
FHeightfieldObjectData LoadHeightfieldObjectDataFromBuffer(StructuredBuffer<float4> SourceBuffer,uint ObjectIndex)
```

AST · строки 311–329

```
313 Объявляет — FHeightfieldObjectData Data;
315 Объявляет — float3 PositionHigh = SourceBuffer[ObjectIndex * HEIGHTFIELD_OBJECT_DATA_STRIDE + 0].xyz;
317 Объявляет — float4 V0 = SourceBuffer[ObjectIndex * HEIGHTFIELD_OBJECT_DATA_STRIDE + 1];
318 Объявляет — float4 V1 = SourceBuffer[ObjectIndex * HEIGHTFIELD_OBJECT_DATA_STRIDE + 2];
319 Объявляет — float4 V2 = SourceBuffer[ObjectIndex * HEIGHTFIELD_OBJECT_DATA_STRIDE + 3];
320 Объявляет — float4x4 RelativeWorldToVolume = transpose(float4x4(V0, V1, V2, float4(0.0f, 0.0f, 0.0f, 1.0f)));
322 Записывает в Data.WorldToLocal значение MakeDFInverseMatrix4x3(PositionHigh, RelativeWorldToVolume)
324 Записывает в Data.SizeScale значение SourceBuffer[ObjectIndex * HEIGHTFIELD_OBJECT_DATA_STRIDE + 4]
325 Записывает в Data.AtlasUVScaleBias значение SourceBuffer[ObjectIndex * HEIGHTFIELD_OBJECT_DATA_STRIDE + 5]
326 Записывает в Data.VisibilityAtlasUVScaleBias значение SourceBuffer[ObjectIndex * HEIGHTFIELD_OBJECT_DATA_STRIDE + 6]
328 Возвращает Data
```

<a id="sym-919376"></a>

## LoadDFObjectData

Shaders/Private/DistanceFieldLightingShared.ush, строка 334 · function

```
FDFObjectData LoadDFObjectData(uint ObjectIndex)
```

Возвращает результат LoadDFObjectDataFromBuffer с аргументами SceneObjectData, ObjectIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–337

```
336 Возвращает LoadDFObjectDataFromBuffer(SceneObjectData, ObjectIndex)
```

<a id="sym-919377"></a>

## LoadHeightfieldObjectData

Shaders/Private/DistanceFieldLightingShared.ush, строка 339 · function

```
FHeightfieldObjectData LoadHeightfieldObjectData(uint ObjectIndex)
```

Возвращает результат LoadHeightfieldObjectDataFromBuffer с аргументами SceneHeightfieldObjectData, ObjectIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–342

```
341 Возвращает LoadHeightfieldObjectDataFromBuffer(SceneHeightfieldObjectData, ObjectIndex)
```

<a id="sym-919378"></a>

## ViewFrustumIntersectSphere

Shaders/Private/DistanceFieldLightingShared.ush, строка 347 · function

```
bool ViewFrustumIntersectSphere(float3 SphereOrigin,float SphereRadius)
```

AST · строки 347–361

```
349 Цикл — for (uint PlaneIndex = 0; PlaneIndex < NumConvexHullPlanes; PlaneIndex++)
351   Объявляет — float4 PlaneData = ViewFrustumConvexHull[PlaneIndex];
352   Объявляет — float PlaneDistance = dot(PlaneData.xyz, SphereOrigin) - PlaneData.w;
354   Если (PlaneDistance > SphereRadius)
356     Возвращает false
360 Возвращает true
```

<a id="sym-919379"></a>

## ViewFrustumIntersectAABB

Shaders/Private/DistanceFieldLightingShared.ush, строка 363 · function

```
bool ViewFrustumIntersectAABB(float3 BoxCenter,float3 BoxExtent)
```

AST · строки 363–379

```
365 Цикл — for (uint PlaneIndex = 0; PlaneIndex < NumConvexHullPlanes; PlaneIndex++)
367   Объявляет — float4 PlaneData = ViewFrustumConvexHull[PlaneIndex];
369   Объявляет — float PlaneDistance = dot(PlaneData.xyz, BoxCenter) - PlaneData.w;
370   Объявляет — float ProjectedExtent = dot(BoxExtent, abs(PlaneData.xyz));
372   Если (PlaneDistance > ProjectedExtent)
374     Возвращает false
378 Возвращает true
```

<a id="sym-919380"></a>

## SampleDistanceFieldBrickTexture

Shaders/Private/DistanceFieldLightingShared.ush, строка 381 · function

```
float SampleDistanceFieldBrickTexture(float3 UV)
```

AST · строки 381–388

```
383 Ветка препроцессора — #if SUPPORTS_INDEPENDENT_SAMPLERS && !USE_DISTANCE_FIELD_SAMPLER
384   Возвращает Texture3DSampleLevel(DistanceFieldBrickTexture, GlobalBilinearWrappedSampler, UV, 0).x
385   Ветка препроцессора — #else
386     Возвращает Texture3DSampleLevel(DistanceFieldBrickTexture, DistanceFieldSampler, UV, 0).x
```

<a id="sym-919381"></a>

## SampleSparseMeshSignedDistanceField

Shaders/Private/DistanceFieldLightingShared.ush, строка 392 · function

```
float SampleSparseMeshSignedDistanceField(float3 SampleVolumePosition,FDFAssetData DFAssetData)
```

AST · строки 392–436

```
395 Объявляет — float3 IndirectionPos = SampleVolumePosition * DFAssetData.VolumeToIndirectionScale + DFAssetData.VolumeToIndirectionAdd;
397 Объявляет — int3 IndirectionCoord = IndirectionPos;
398 Ветка препроцессора — #if OFFSET_DATA_STRUCT == 0
399   Объявляет — uint IndirectionIndex = (IndirectionCoord.z * DFAssetData.IndirectionDimensions.y + IndirectionCoord.y) * DFAssetData.IndirectionDimensions.x + IndirectionCoord.x;
401   Объявляет — uint BrickIndex = DistanceFieldIndirectionTable.Load((DFAssetData.IndirectionTableOffset + IndirectionIndex) * 4);
402   Объявляет — bool ValidBrick = BrickIndex != INVALID_BRICK_INDEX;
403   Ветка препроцессора — #elif OFFSET_DATA_STRUCT == 1
404     Объявляет — uint IndirectionIndex = (IndirectionCoord.z * DFAssetData.IndirectionDimensions.y + IndirectionCoord.y) * DFAssetData.IndirectionDimensions.x + IndirectionCoord.x;
405     Объявляет — float4 BrickOffset = DistanceFieldIndirection2Table.Load(DFAssetData.IndirectionTableOffset + IndirectionIndex);
406     Объявляет — bool ValidBrick = BrickOffset.w > 0;
407     Ветка препроцессора — #else
408       Объявляет — float4 BrickOffset = DistanceFieldIndirectionAtlas.Load(int4(IndirectionCoord, 0));
409       Объявляет — bool ValidBrick = BrickOffset.w > 0;
412 Объявляет — float MaxEncodedDistance = DFAssetData.DistanceFieldToVolumeScaleBias.x + DFAssetData.DistanceFieldToVolumeScaleBias.y;
413 Объявляет — float DistanceField = MaxEncodedDistance;
416 Если (ValidBrick)
419   Объявляет — float3 BrickLocalUV = IndirectionPos - IndirectionCoord;
421   Ветка препроцессора — #if OFFSET_DATA_STRUCT == 0
423     Объявляет — float3 BrickOffset = uint3( BrickIndex & DistanceFieldBrickAtlasMask.x, (BrickIndex >> DistanceFieldBrickAtlasSizeLog2.x) & DistanceFieldBrickAtlasMask.y, BrickIndex >> (DistanceFieldBrickAtlasSizeLog2.x + DistanceFieldBrickAtlasSizeLog2.y));
429   Объявляет — float3 AtlasUV = BrickOffset.xyz * DistanceFieldBrickOffsetToAtlasUVScale + BrickLocalUV * DistanceFieldUniqueDataBrickSizeInAtlasTexels + DistanceFieldBrickAtlasHalfTexelSize;
430   Объявляет — float EncodedDistanceField = SampleDistanceFieldBrickTexture(AtlasUV);
432   Записывает в DistanceField значение EncodedDistanceField * DFAssetData.DistanceFieldToVolumeScaleBias.x + DFAssetData.DistanceFieldToVolumeScaleBias.y
435 Возвращает DistanceField
```

<a id="sym-919382"></a>

## DistanceToMeshSurfaceStandaloneApproximate

Shaders/Private/DistanceFieldLightingShared.ush, строка 441 · function

```
float DistanceToMeshSurfaceStandaloneApproximate(float3 SampleVolumePosition,FDFObjectData DFObjectData)
```

AST · строки 441–447

```
444 Объявляет — FDFAssetData DFAssetMipData = LoadDFAssetData(DFObjectData.AssetIndex, 0);
445 Объявляет — float DistanceField = SampleSparseMeshSignedDistanceField(SampleVolumePosition, DFAssetMipData);
446 Возвращает DistanceField
```

<a id="sym-919383"></a>

## DistanceToMeshSurfaceStandalone

Shaders/Private/DistanceFieldLightingShared.ush, строка 452 · function

```
float DistanceToMeshSurfaceStandalone(float3 SampleVolumePosition,FDFObjectData DFObjectData)
```

AST · строки 452–472

```
454 Объявляет — uint NumMips = LoadDFAssetData(DFObjectData.AssetIndex, 0).NumMips;
455 Объявляет — float DistanceField = 0;
458 Цикл — for (uint ReversedMipIndex = 0; ReversedMipIndex < NumMips; ReversedMipIndex++)
460   Объявляет — FDFAssetData DFAssetMipData = LoadDFAssetData(DFObjectData.AssetIndex, ReversedMipIndex);
461   Записывает в DistanceField значение SampleSparseMeshSignedDistanceField(SampleVolumePosition, DFAssetMipData)
463   Объявляет — float MaxEncodedDistance = DFAssetMipData.DistanceFieldToVolumeScaleBias.x + DFAssetMipData.DistanceFieldToVolumeScaleBias.y;
465   Если (abs(DistanceField) > .25 * MaxEncodedDistance)
467     Выходит из ближайшего цикла или switch — break;
471 Возвращает DistanceField
```

<a id="sym-919384"></a>

## CalculateMeshSDFGradient

Shaders/Private/DistanceFieldLightingShared.ush, строка 476 · function

```
float3 CalculateMeshSDFGradient(float3 SampleVolumePosition,FDFAssetData DFAssetData)
```

AST · строки 476–492

```
478 Объявляет — float3 VirtualUVVoxelSize = 1.0f / float3(DistanceFieldUniqueDataBrickSize);
479 Объявляет — float3 VolumeSpaceVoxelSize = VirtualUVVoxelSize / DFAssetData.VolumeToIndirectionScale;
482 Объявляет — float3 VoxelOffset = 0.5f * VolumeSpaceVoxelSize;
483 Объявляет — float R = SampleSparseMeshSignedDistanceField(float3(SampleVolumePosition.x + VoxelOffset.x, SampleVolumePosition.y, SampleVolumePosition.z), DFAssetData);
484 Объявляет — float L = SampleSparseMeshSignedDistanceField(float3(SampleVolumePosition.x - VoxelOffset.x, SampleVolumePosition.y, SampleVolumePosition.z), DFAssetData);
485 Объявляет — float F = SampleSparseMeshSignedDistanceField(float3(SampleVolumePosition.x, SampleVolumePosition.y + VoxelOffset.y, SampleVolumePosition.z), DFAssetData);
486 Объявляет — float B = SampleSparseMeshSignedDistanceField(float3(SampleVolumePosition.x, SampleVolumePosition.y - VoxelOffset.y, SampleVolumePosition.z), DFAssetData);
487 Объявляет — float U = SampleSparseMeshSignedDistanceField(float3(SampleVolumePosition.x, SampleVolumePosition.y, SampleVolumePosition.z + VoxelOffset.z), DFAssetData);
488 Объявляет — float D = SampleSparseMeshSignedDistanceField(float3(SampleVolumePosition.x, SampleVolumePosition.y, SampleVolumePosition.z - VoxelOffset.z), DFAssetData);
490 Объявляет — float3 Gradient = float3(R - L, F - B, U - D);
491 Возвращает Gradient
```

<a id="sym-919385"></a>

## SampleHeightFieldAtlas

Shaders/Private/DistanceFieldLightingShared.ush, строка 497 · function

```
float SampleHeightFieldAtlas(float2 UV)
```

AST · строки 497–505

```
499 Ветка препроцессора — #if SUPPORTS_INDEPENDENT_SAMPLERS && !USE_DISTANCE_FIELD_SAMPLER
500   Объявляет — float4 SampleValue = Texture2DSampleLevel(HeightFieldTexture, GlobalBilinearWrappedSampler, UV, 0);
501   Ветка препроцессора — #else
502     Объявляет — float4 SampleValue = Texture2DSampleLevel(HeightFieldTexture, DistanceFieldSampler, UV, 0);
504 Возвращает DecodePackedHeight(SampleValue.xy)
```

<a id="sym-919386"></a>

## SampleHFVisibilityTexture

Shaders/Private/DistanceFieldLightingShared.ush, строка 507 · function

```
float SampleHFVisibilityTexture(float2 UV)
```

AST · строки 507–514

```
509 Ветка препроцессора — #if SUPPORTS_INDEPENDENT_SAMPLERS && !USE_DISTANCE_FIELD_SAMPLER
510   Возвращает Texture2DSampleLevel(HFVisibilityTexture, GlobalBilinearWrappedSampler, UV, 0).r
511   Ветка препроцессора — #else
512     Возвращает Texture2DSampleLevel(HFVisibilityTexture, DistanceFieldSampler, UV, 0).r
```

<a id="sym-919387"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceFieldObjectCulling.usf, строка 43 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919388"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceFieldObjectCulling.usf, строка 69 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919389"></a>

## InterlockedAdd

Shaders/Private/DistanceFieldObjectCulling.usf, строка 73 · prototype

```
InterlockedAdd(RWObjectIndirectArguments[1],NumGroupObjects,GroupBaseIndex)
```

Вхождение вызова · строки 73–73

```
73 В теле другой функции вызывается InterlockedAdd(RWObjectIndirectArguments[1], NumGroupObjects, GroupBaseIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919390"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceFieldObjectCulling.usf, строка 76 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919391"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceFieldObjectCulling.usf, строка 94 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919392"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceFieldObjectCulling.usf, строка 144 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919393"></a>

## InterlockedMin

Shaders/Private/DistanceFieldObjectCulling.usf, строка 151 · prototype

```
InterlockedMin(IntegerTileMinZ,asuint (SceneDepth))
```

Вхождение вызова · строки 151–151

```
151 В теле другой функции вызывается InterlockedMin(IntegerTileMinZ, asuint(SceneDepth)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919394"></a>

## InterlockedMax

Shaders/Private/DistanceFieldObjectCulling.usf, строка 152 · prototype

```
InterlockedMax(IntegerTileMaxZ,asuint (SceneDepth))
```

Вхождение вызова · строки 152–152

```
152 В теле другой функции вызывается InterlockedMax(IntegerTileMaxZ, asuint(SceneDepth)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919395"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceFieldObjectCulling.usf, строка 155 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919396"></a>

## InterlockedMin

Shaders/Private/DistanceFieldObjectCulling.usf, строка 166 · prototype

```
InterlockedMin(IntegerTileMinZ2,asuint (SceneDepth))
```

Вхождение вызова · строки 166–166

```
166 В теле другой функции вызывается InterlockedMin(IntegerTileMinZ2, asuint(SceneDepth)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919397"></a>

## InterlockedMax

Shaders/Private/DistanceFieldObjectCulling.usf, строка 171 · prototype

```
InterlockedMax(IntegerTileMaxZ2,asuint (SceneDepth))
```

Вхождение вызова · строки 171–171

```
171 В теле другой функции вызывается InterlockedMax(IntegerTileMaxZ2, asuint(SceneDepth)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919398"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceFieldObjectCulling.usf, строка 174 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919399"></a>

## IntersectObjectWithConeDepthRange

Shaders/Private/DistanceFieldObjectCulling.usf, строка 262 · function

```
bool IntersectObjectWithConeDepthRange(float3 TileConeVertex,float3 TileConeAxis,float TileConeAngleCos,float TileConeAngleSin,float2 ConeDepthRange,float2 ConeAxisDistanceMinMax,uint ObjectIndex)
```

AST с фрагментами · строки 262–309

```
271 Объявляет — BRANCH if (ConeAxisDistanceMinMax.x > ConeDepthRange.x && ConeAxisDistanceMinMax.y < ConeDepthRange.y)
274 Операция — #define USE_DISTANCE_FIELD_FOR_OBJECT_CULLING 1
275 Ветка препроцессора — #if USE_DISTANCE_FIELD_FOR_OBJECT_CULLING
276   Объявляет — FDFObjectData DFObjectData = LoadDFObjectData(ObjectIndex);
277   Объявляет — float4x4 TranslatedWorldToVolume = DFFastToTranslatedWorld(DFObjectData.WorldToVolume, PrimaryView.PreViewTranslation);
280   Объявляет — float3 ViewTileBoundingSphereCenter = TileConeVertex + TileConeAxis * (.5f * (ConeDepthRange.x + ConeDepthRange.y));
281   Объявляет — float3 TranslatedWorldTileBoundingSphereCenter = mul(float4(ViewTileBoundingSphereCenter.xyz, 1), View.ViewToTranslatedWorld).xyz;
282   Объявляет — float DistanceAlongAxis = .5f * (ConeDepthRange.y - ConeDepthRange.x);
283   Объявляет — float FarDepthDistanceToEdgeOfCone = ConeDepthRange.y * TileConeAngleSin / TileConeAngleCos;
284   Объявляет — float TileBoundingSphereRadius = sqrt(DistanceAlongAxis * DistanceAlongAxis + FarDepthDistanceToEdgeOfCone * FarDepthDistanceToEdgeOfCone);
286   Объявляет — float3 VolumeTileBoundingSphereCenter = mul(float4(TranslatedWorldTileBoundingSphereCenter, 1), TranslatedWorldToVolume).xyz;
287   Объявляет — float BoxDistance = ComputeDistanceFromBoxToPoint(-DFObjectData.VolumePositionExtent, DFObjectData.VolumePositionExtent, VolumeTileBoundingSphereCenter) * DFObjectData.VolumeScale;
289   Объявляет — BRANCH if (BoxDistance < TileBoundingSphereRadius + AOObjectMaxDistance)
292   Объявляет — float3 ClampedSamplePosition = clamp(VolumeTileBoundingSphereCenter, -DFObjectData.VolumePositionExtent, DFObjectData.VolumePositionExtent);
293   Объявляет — float DistanceToClamped = length(VolumeTileBoundingSphereCenter - ClampedSamplePosition);
294   Объявляет — float DistanceToOccluder = (DistanceToMeshSurfaceStandalone(ClampedSamplePosition, DFObjectData) + DistanceToClamped) * DFObjectData.VolumeScale;
296   Объявляет — BRANCH if (DistanceToOccluder < TileBoundingSphereRadius + AOObjectMaxDistance)
299   Возвращает true
303   Ветка препроцессора — #else
304     Возвращает true
308 Возвращает false
```

<a id="sym-919400"></a>

## InterlockedAdd

Shaders/Private/DistanceFieldObjectCulling.usf, строка 399 · prototype

```
InterlockedAdd(RWObjectTilesIndirectArguments[0],NumConeTraceThreadGroups,StartOffsetThreadGroups)
```

Вхождение вызова · строки 399–399

```
399 В теле другой функции вызывается InterlockedAdd(RWObjectTilesIndirectArguments[0], NumConeTraceThreadGroups, StartOffsetThreadGroups). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919401"></a>

## HemisphereConeTraceAgainstTileCulledObjects

Shaders/Private/DistanceFieldScreenGridLighting.usf, строка 72 · function

```
void HemisphereConeTraceAgainstTileCulledObjects(uint ObjectIndex,uint OutputBaseIndex,FDFVector3 WorldShadingPosition,float SceneDepth,float3 WorldNormal,float3 TangentX,float3 TangentY)
```

AST с фрагментами · строки 72–192

```
74 Объявляет — float MaxWorldStepOffset = GetStepOffset(NUM_CONE_STEPS);
75 Объявляет — float InvMaxOcclusionDistance = 1.0f / AOObjectMaxDistance;
77 Ветка препроцессора — #if USE_GLOBAL_DISTANCE_FIELD
78   Записывает в InvMaxOcclusionDistance значение 1.0f / AOGlobalMaxOcclusionDistance
81 Объявляет — FDFObjectBounds ObjectBounds = LoadDFObjectBounds(ObjectIndex);
83 Объявляет — const float3 CenterToCamera = DFFastSubtractDemote(ObjectBounds.Center, WorldShadingPosition);
84 Объявляет — float ObjectDistanceSq = dot(CenterToCamera, CenterToCamera);
86 Объявляет — BRANCH // Skip tracing objects with a small projected angle if (ObjectBounds.SphereRadius * ObjectBounds.SphereRadius / ObjectDistanceSq > Square(.25f))
90 Объявляет — FDFObjectData DFObjectData = LoadDFObjectData(ObjectIndex);
92 Объявляет — float3 VolumeShadingPosition = DFMultiplyAffineDemote(WorldShadingPosition, DFObjectData.WorldToVolume);
93 Объявляет — float BoxDistance = ComputeDistanceFromBoxToPoint(-DFObjectData.VolumePositionExtent, DFObjectData.VolumePositionExtent, VolumeShadingPosition) * DFObjectData.VolumeScale;
95 Объявляет — BRANCH if (BoxDistance < AOObjectMaxDistance)
98 Объявляет — float ObjectOccluderRadius = length(DFObjectData.VolumePositionExtent) * .5f * DFObjectData.VolumeScale;
99 Объявляет — float SelfShadowScale = 1.0f / max(DFObjectData.SelfShadowBias, .0001f);
101 Объявляет — const uint MaxMipIndex = LoadDFAssetData(DFObjectData.AssetIndex, 0).NumMips - 1;
103 Ветка препроцессора — #if SDF_TRACING_TRAVERSE_MIPS
104   Объявляет — uint ReversedMipIndex = MaxMipIndex;
105   Ветка препроцессора — #else
107     Объявляет — uint ReversedMipIndex = min(1u, MaxMipIndex);
109 Объявляет — FDFAssetData DFAssetData = LoadDFAssetData(DFObjectData.AssetIndex, ReversedMipIndex);
111 Объявляет — LOOP for (uint ConeIndex = 0;
112 Операция — ConeIndex < NUM_CONE_DIRECTIONS
112 Фрагмент с неоднозначным синтаксисом — ConeIndex++)
114 Объявляет — float3 ConeDirection = SampleDirections[ConeIndex].xyz;
115 Объявляет — float3 RotatedConeDirection = ConeDirection.x * TangentX + ConeDirection.y * TangentY + ConeDirection.z * WorldNormal;
116 Объявляет — float3 ScaledLocalConeDirection = DFMultiplyVector(RotatedConeDirection, DFObjectData.WorldToVolume);
118 Объявляет — float MinVisibility = 1;
119 Объявляет — float WorldStepOffset = GetStepOffset(0);
121 Ветка препроцессора — #if USE_GLOBAL_DISTANCE_FIELD
122   Обновляет WorldStepOffset операцией += с 2
125 Объявляет — float CurrentStepOffset = WorldStepOffset;
127 Объявляет — LOOP for (uint StepIndex = 0;
128 Операция — StepIndex < NUM_CONE_STEPS && WorldStepOffset < MaxWorldStepOffset
128 Фрагмент с неоднозначным синтаксисом — StepIndex++)
130 Объявляет — float3 StepSamplePosition = VolumeShadingPosition + ScaledLocalConeDirection * WorldStepOffset;
131 Объявляет — float3 ClampedSamplePosition = fastClamp(StepSamplePosition, -DFObjectData.VolumePositionExtent, DFObjectData.VolumePositionExtent);
132 Объявляет — float DistanceField = SampleSparseMeshSignedDistanceField(ClampedSamplePosition, DFAssetData);
134 Ветка препроцессора — #if SDF_TRACING_TRAVERSE_MIPS
135   Объявляет — float MaxEncodedDistance = DFAssetData.DistanceFieldToVolumeScaleBias.x + DFAssetData.DistanceFieldToVolumeScaleBias.y;
138   Если (abs(DistanceField) > MaxEncodedDistance && ReversedMipIndex > 0)
140     Операция — ReversedMipIndex--
141     Записывает в DFAssetData значение LoadDFAssetData(DFObjectData.AssetIndex, ReversedMipIndex)
144   Иначе
144     Если (abs(DistanceField) < .25f * MaxEncodedDistance && ReversedMipIndex < MaxMipIndex)
146       Обновляет DistanceField операцией -= с 6.0f * DFObjectData.VolumeSurfaceBias
147       Операция — ReversedMipIndex++
148       Записывает в DFAssetData значение LoadDFAssetData(DFObjectData.AssetIndex, ReversedMipIndex)
152 Объявляет — float DistanceToClamped = lengthFast(StepSamplePosition - ClampedSamplePosition);
153 Объявляет — float DistanceToOccluder = (DistanceField + DistanceToClamped) * DFObjectData.VolumeScale;
155 Объявляет — float SphereRadius = WorldStepOffset * TanConeHalfAngle;
156 Объявляет — float InvSphereRadius = rcpFast(SphereRadius);
159 Объявляет — float Visibility = saturate(DistanceToOccluder * InvSphereRadius);
162 Объявляет — float SmallObjectVisibility = 1 - saturate(ObjectOccluderRadius * InvSphereRadius);
165 Объявляет — float SelfShadowVisibility = 1 - saturate(WorldStepOffset * SelfShadowScale);
168 Объявляет — float OccluderDistanceFraction = (WorldStepOffset + DistanceToOccluder) * InvMaxOcclusionDistance;
169 Объявляет — float DistanceFadeout = saturate(OccluderDistanceFraction * OccluderDistanceFraction * .6f);
171 Записывает в Visibility значение max(Visibility, max(SmallObjectVisibility, max(SelfShadowVisibility, DistanceFadeout)))
172 Записывает в MinVisibility значение min(Visibility, MinVisibility)
174 Объявляет — float MinStepScale = .6f;
176 Ветка препроцессора — #if USE_GLOBAL_DISTANCE_FIELD
177   Записывает в MinStepScale значение 2
180 Объявляет — float NextStepOffset = GetStepOffset(StepIndex + 1);
181 Объявляет — float MinStepSize = MinStepScale * (NextStepOffset - CurrentStepOffset);
182 Записывает в CurrentStepOffset значение NextStepOffset
183 Обновляет WorldStepOffset операцией += с max(DistanceToOccluder, MinStepSize)
186 Ветка препроцессора — #if !PASS_THROUGH_DEBUG_VALUE
187   Вызывает InterlockedMin(RWScreenGridConeVisibility[ConeIndex * ScreenGridConeVisibilitySize.x * ScreenGridConeVisibilitySize.y + OutputBaseIndex], asuint(MinVisibility))
```

<a id="sym-919402"></a>

## GetDownsampledGBuffer

Shaders/Private/DistanceFieldScreenGridLighting.usf, строка 221 · prototype

```
GetDownsampledGBuffer(BaseLevelScreenUV,WorldNormal,SceneDepth)
```

Вхождение вызова · строки 221–221

```
221 В теле другой функции вызывается GetDownsampledGBuffer(BaseLevelScreenUV, WorldNormal, SceneDepth). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919403"></a>

## FindBestAxisVectors2

Shaders/Private/DistanceFieldScreenGridLighting.usf, строка 225 · prototype

```
FindBestAxisVectors2(WorldNormal,TangentX,TangentY)
```

Вхождение вызова · строки 225–225

```
225 В теле другой функции вызывается FindBestAxisVectors2(WorldNormal, TangentX, TangentY). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919404"></a>

## HemisphereConeTraceAgainstTileCulledObjects

Shaders/Private/DistanceFieldScreenGridLighting.usf, строка 233 · prototype

```
HemisphereConeTraceAgainstTileCulledObjects(ObjectIndex,OutputBaseIndex,WorldShadingPosition,SceneDepth,WorldNormal,TangentX,TangentY)
```

Вхождение вызова · строки 233–233

```
233 В теле другой функции вызывается HemisphereConeTraceAgainstTileCulledObjects(ObjectIndex, OutputBaseIndex, WorldShadingPosition, SceneDepth, WorldNormal, TangentX, TangentY). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919405"></a>

## HemisphereConeTraceAgainstGlobalDistanceFieldClipmap

Shaders/Private/DistanceFieldScreenGridLighting.usf, строка 243 · function

```
void HemisphereConeTraceAgainstGlobalDistanceFieldClipmap(uniform uint ClipmapIndex,uint OutputBaseIndex,float3 TranslatedWorldPosition,float SceneDepth,float3 WorldNormal,float3 TangentX,float3 TangentY)
```

AST с фрагментами · строки 243–308

```
252 Объявляет — const float VoxelExtent = GlobalVolumeTranslatedCenterAndExtent[ClipmapIndex].w * GlobalVolumeTexelSize;
253 Объявляет — const float MinStepSize = VoxelExtent;
254 Объявляет — const float InvAOGlobalMaxOcclusionDistance = 1.0f / AOGlobalMaxOcclusionDistance;
256 Объявляет — float InitialOffset = VoxelExtent * 2.0f;
257 Объявляет — float ConeTraceLeakFill = 1.0f;
259 Ветка препроцессора — #if CONE_TRACE_OBJECTS
260   Записывает в InitialOffset значение max(InitialOffset, GetStepOffset(NUM_CONE_STEPS))
261   Ветка препроцессора — #else
264     Объявляет — float3 TranslatedWorldSamplePosition = TranslatedWorldPosition + WorldNormal * InitialOffset;
265     Объявляет — float DistanceToOccluder = SampleGlobalDistanceField(TranslatedWorldSamplePosition, AOGlobalMaxOcclusionDistance, ClipmapIndex);
266     Записывает в ConeTraceLeakFill значение saturate(Pow2(DistanceToOccluder / InitialOffset)) * 0.4f + 0.6f
270 Объявляет — LOOP for (uint ConeIndex = 0;
271 Операция — ConeIndex < NUM_CONE_DIRECTIONS
271 Фрагмент с неоднозначным синтаксисом — ConeIndex++)
273 Объявляет — float3 ConeDirection = SampleDirections[ConeIndex].xyz;
274 Объявляет — float3 RotatedConeDirection = ConeDirection.x * TangentX + ConeDirection.y * TangentY + ConeDirection.z * WorldNormal;
276 Объявляет — float MinVisibility = 1;
277 Объявляет — float WorldStepOffset = InitialOffset;
279 Объявляет — LOOP for (uint StepIndex = 0;
280 Операция — StepIndex < NUM_CONE_STEPS && WorldStepOffset < AOGlobalMaxOcclusionDistance
280 Фрагмент с неоднозначным синтаксисом — StepIndex++)
282 Объявляет — float3 TranslatedWorldSamplePosition = TranslatedWorldPosition + RotatedConeDirection * WorldStepOffset;
283 Объявляет — float DistanceToOccluder = SampleGlobalDistanceField(TranslatedWorldSamplePosition, AOGlobalMaxOcclusionDistance, ClipmapIndex);
284 Объявляет — float SphereRadius = WorldStepOffset * TanConeHalfAngle;
285 Объявляет — float InvSphereRadius = rcpFast(SphereRadius);
288 Объявляет — float Visibility = saturate(DistanceToOccluder * InvSphereRadius);
290 Объявляет — float OccluderDistanceFraction = (WorldStepOffset + DistanceToOccluder) * InvAOGlobalMaxOcclusionDistance;
293 Записывает в Visibility значение max(Visibility, saturate(OccluderDistanceFraction * OccluderDistanceFraction * 0.6f))
295 Записывает в MinVisibility значение min(MinVisibility, Visibility)
297 Обновляет WorldStepOffset операцией += с max(DistanceToOccluder, MinStepSize)
300 Обновляет MinVisibility операцией *= с ConeTraceLeakFill
302 Ветка препроцессора — #if PASS_THROUGH_DEBUG_VALUE
304   Ветка препроцессора — #else
305     Вызывает InterlockedMin(RWScreenGridConeVisibility[ConeIndex * ScreenGridConeVisibilitySize.x * ScreenGridConeVisibilitySize.y + OutputBaseIndex], asuint(MinVisibility))
```

<a id="sym-919406"></a>

## HemisphereConeTraceAgainstGlobalDistanceField

Shaders/Private/DistanceFieldScreenGridLighting.usf, строка 310 · function

```
void HemisphereConeTraceAgainstGlobalDistanceField(uint OutputBaseIndex,float3 TranslatedWorldPosition,float SceneDepth,float3 WorldNormal,float3 TangentX,float3 TangentY)
```

AST · строки 310–328

```
312 Объявляет — int MinClipmapIndex = -1;
314 Цикл — for (uint ClipmapIndex = 0; ClipmapIndex < NumGlobalSDFClipmaps; ++ClipmapIndex)
316   Объявляет — float DistanceFromClipmap = ComputeDistanceFromBoxToPointInside(GlobalVolumeTranslatedCenterAndExtent[ClipmapIndex].xyz, GlobalVolumeTranslatedCenterAndExtent[ClipmapIndex].www, TranslatedWorldPosition);
317   Если (DistanceFromClipmap > AOGlobalMaxOcclusionDistance)
319     Записывает в MinClipmapIndex значение ClipmapIndex
320     Выходит из ближайшего цикла или switch — break;
324 Если (MinClipmapIndex >= 0)
326   Вызывает HemisphereConeTraceAgainstGlobalDistanceFieldClipmap(MinClipmapIndex, OutputBaseIndex, TranslatedWorldPosition, SceneDepth, WorldNormal, TangentX, TangentY)
```

<a id="sym-919407"></a>

## GetDownsampledGBuffer

Shaders/Private/DistanceFieldScreenGridLighting.usf, строка 349 · prototype

```
GetDownsampledGBuffer(BaseLevelScreenUV,WorldNormal,SceneDepth)
```

Вхождение вызова · строки 349–349

```
349 В теле другой функции вызывается GetDownsampledGBuffer(BaseLevelScreenUV, WorldNormal, SceneDepth). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919408"></a>

## FindBestAxisVectors2

Shaders/Private/DistanceFieldScreenGridLighting.usf, строка 353 · prototype

```
FindBestAxisVectors2(WorldNormal,TangentX,TangentY)
```

Вхождение вызова · строки 353–353

```
353 В теле другой функции вызывается FindBestAxisVectors2(WorldNormal, TangentX, TangentY). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919409"></a>

## HemisphereConeTraceAgainstGlobalDistanceField

Shaders/Private/DistanceFieldScreenGridLighting.usf, строка 362 · prototype

```
HemisphereConeTraceAgainstGlobalDistanceField(OutputBaseIndex,TranslatedWorldPosition,SceneDepth,WorldNormal,TangentX,TangentY)
```

Вхождение вызова · строки 362–362

```
362 В теле другой функции вызывается HemisphereConeTraceAgainstGlobalDistanceField(OutputBaseIndex, TranslatedWorldPosition, SceneDepth, WorldNormal, TangentX, TangentY). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919410"></a>

## GetDownsampledGBuffer

Shaders/Private/DistanceFieldScreenGridLighting.usf, строка 389 · prototype

```
GetDownsampledGBuffer(BaseLevelScreenUV,WorldNormal,SceneDepth)
```

Вхождение вызова · строки 389–389

```
389 В теле другой функции вызывается GetDownsampledGBuffer(BaseLevelScreenUV, WorldNormal, SceneDepth). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919411"></a>

## FindBestAxisVectors2

Shaders/Private/DistanceFieldScreenGridLighting.usf, строка 394 · prototype

```
FindBestAxisVectors2(WorldNormal,TangentX,TangentY)
```

Вхождение вызова · строки 394–394

```
394 В теле другой функции вызывается FindBestAxisVectors2(WorldNormal, TangentX, TangentY). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919412"></a>

## ShadowConvexHullIntersectSphere

Shaders/Private/DistanceFieldShadowing.usf, строка 40 · function

```
bool ShadowConvexHullIntersectSphere(float3 SphereOrigin,float SphereRadius)
```

AST · строки 40–54

```
42 Цикл — for (uint PlaneIndex = 0; PlaneIndex < NumShadowHullPlanes; PlaneIndex++)
44   Объявляет — float4 PlaneData = ShadowConvexHull[PlaneIndex];
45   Объявляет — float PlaneDistance = dot(PlaneData.xyz, SphereOrigin) - PlaneData.w;
47   Если (PlaneDistance > SphereRadius)
49     Возвращает false
53 Возвращает true
```

<a id="sym-919413"></a>

## ShadowConvexHullIntersectBox

Shaders/Private/DistanceFieldShadowing.usf, строка 56 · function

```
bool ShadowConvexHullIntersectBox(float3 BoxOrigin,float3 BoxExtent)
```

AST · строки 56–71

```
58 Цикл — for (uint PlaneIndex = 0; PlaneIndex < NumShadowHullPlanes; ++PlaneIndex)
60   Объявляет — float4 PlaneData = ShadowConvexHull[PlaneIndex];
61   Объявляет — float PlaneDistance = dot(PlaneData.xyz, BoxOrigin) - PlaneData.w;
62   Объявляет — float PushOut = dot(abs(PlaneData.xyz), BoxExtent);
64   Если (PlaneDistance > PushOut)
66     Возвращает false
70 Возвращает true
```

<a id="sym-919414"></a>

## GetNumSceneObjects

Shaders/Private/DistanceFieldShadowing.usf, строка 73 · function

```
uint GetNumSceneObjects()
```

AST · строки 73–80

```
75 Ветка препроцессора — #if (DISTANCEFIELD_PRIMITIVE_TYPE == DFPT_SignedDistanceField)
76   Возвращает NumSceneObjects
77   Ветка препроцессора — #else
78     Возвращает NumSceneHeightfieldObjects
```

<a id="sym-919415"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceFieldShadowing.usf, строка 100 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919416"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceFieldShadowing.usf, строка 180 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919417"></a>

## InterlockedAdd

Shaders/Private/DistanceFieldShadowing.usf, строка 190 · prototype

```
InterlockedAdd(GroupNumIntersectingObjects,NumIntersectingObjects,TileStartOffset)
```

Вхождение вызова · строки 190–190

```
190 В теле другой функции вызывается InterlockedAdd(GroupNumIntersectingObjects, NumIntersectingObjects, TileStartOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919418"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceFieldShadowing.usf, строка 193 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919419"></a>

## InterlockedAdd

Shaders/Private/DistanceFieldShadowing.usf, строка 197 · prototype

```
InterlockedAdd(RWNextStartOffset[0],GroupNumIntersectingObjects,GroupStartOffset)
```

Вхождение вызова · строки 197–197

```
197 В теле другой функции вызывается InterlockedAdd(RWNextStartOffset[0], GroupNumIntersectingObjects, GroupStartOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919420"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceFieldShadowing.usf, строка 200 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919421"></a>

## HandleShadowTileObjectIntersection

Shaders/Private/DistanceFieldShadowing.usf, строка 266 · function

```
void HandleShadowTileObjectIntersection(uint TileIndex,uint ObjectIndex)
```

AST · строки 266–282

```
268 Ветка препроцессора — #if SCATTER_CULLING_COUNT_PASS
269   Вызывает InterlockedAdd(RWShadowTileNumCulledObjects[TileIndex], 1U)
270   Ветка препроцессора — #else
271     Объявляет — uint ArrayIndex;
272     Вызывает InterlockedAdd(RWShadowTileNumCulledObjects[TileIndex], 1U, ArrayIndex)
274     Ветка препроцессора — #if COMPACT_CULLED_SHADOW_OBJECTS
275       Объявляет — uint StartOffset = ShadowTileStartOffsets[TileIndex];
276       Ветка препроцессора — #else
277         Объявляет — uint StartOffset = TileIndex * ShadowMaxObjectsPerTile;
279     Объявляет — uint DataIndex = (ArrayIndex + StartOffset);
280     Записывает в RWShadowTileArrayData[DataIndex] значение ObjectIndex
```

<a id="sym-919422"></a>

## GetObjectViewSpaceBox

Shaders/Private/DistanceFieldShadowing.usf, строка 293 · function

```
FObjectViewSpaceBox GetObjectViewSpaceBox(uint ObjectIndex)
```

AST · строки 293–334

```
295 Объявляет — float3 MinViewSpacePosition = float3(2000000, 2000000, 2000000);
296 Объявляет — float3 MaxViewSpacePosition = float3(-2000000, -2000000, -2000000);
297 Объявляет — float3 ViewSpaceBoundsVertices[8];
299 Цикл — for (uint i = 0; i < 8; i++)
301   Объявляет — float3 UnitBoxVertex;
302   Записывает в UnitBoxVertex.x значение i & 0x1 ? 1.0f : -1.0f
303   Записывает в UnitBoxVertex.y значение i & 0x2 ? 1.0f : -1.0f
304   Записывает в UnitBoxVertex.z значение i & 0x4 ? 1.0f : -1.0f
306   Ветка препроцессора — #if (DISTANCEFIELD_PRIMITIVE_TYPE == DFPT_SignedDistanceField)
307     Объявляет — FDFObjectData DFObjectData = LoadDFObjectData(ObjectIndex);
308     Объявляет — float3 TranslatedWorldBoundsPosition = DFTransformLocalToTranslatedWorld(UnitBoxVertex * DFObjectData.VolumePositionExtent, DFObjectData.VolumeToWorld, PrimaryView.PreViewTranslation).xyz;
309     Ветка препроцессора — #else
310       Объявляет — FHeightfieldObjectBounds HeightfieldObjectBounds = LoadHeightfieldObjectBounds(ObjectIndex);
311       Объявляет — float3 TranslatedWorldBoundsPosition = UnitBoxVertex * HeightfieldObjectBounds.BoxExtent + DFFastToTranslatedWorld(HeightfieldObjectBounds.BoxOrigin, PrimaryView.PreViewTranslation);
314   Объявляет — float3 ViewSpacePosition = mul(float4(TranslatedWorldBoundsPosition, 1.0f), TranslatedWorldToShadow).xyz;
315   Записывает в MinViewSpacePosition значение min(MinViewSpacePosition, ViewSpacePosition)
316   Записывает в MaxViewSpacePosition значение max(MaxViewSpacePosition, ViewSpacePosition)
317   Записывает в ViewSpaceBoundsVertices[i] значение ViewSpacePosition
320 Объявляет — float3 ObjectXAxis = (ViewSpaceBoundsVertices[1] - ViewSpaceBoundsVertices[0]) / 2.0f;
321 Объявляет — float3 ObjectYAxis = (ViewSpaceBoundsVertices[2] - ViewSpaceBoundsVertices[0]) / 2.0f;
322 Объявляет — float3 ObjectZAxis = (ViewSpaceBoundsVertices[4] - ViewSpaceBoundsVertices[0]) / 2.0f;
324 Обновляет MinViewSpacePosition.xy операцией -= с ObjectExpandScale * MAX_TRACE_SPHERE_RADIUS
325 Обновляет MaxViewSpacePosition.xy операцией += с ObjectExpandScale * MAX_TRACE_SPHERE_RADIUS
327 Объявляет — FObjectViewSpaceBox ViewBox;
328 Записывает в ViewBox.Min значение MinViewSpacePosition
329 Записывает в ViewBox.Max значение MaxViewSpacePosition
330 Записывает в ViewBox.XAxis значение ObjectXAxis / max(dot(ObjectXAxis, ObjectXAxis), .0001f)
331 Записывает в ViewBox.YAxis значение ObjectYAxis / max(dot(ObjectYAxis, ObjectYAxis), .0001f)
332 Записывает в ViewBox.ZAxis значение ObjectZAxis / max(dot(ObjectZAxis, ObjectZAxis), .0001f)
333 Возвращает ViewBox
```

<a id="sym-919423"></a>

## CullObjectsToTileWithGather

Shaders/Private/DistanceFieldShadowing.usf, строка 436 · function

```
void CullObjectsToTileWithGather(float SceneDepth,uint ThreadIndex,uint2 GroupId,float TraceDistance,float MinDepth,float MaxDepth,out uint NumIntersectingObjects,out uint GroupIndex)
```

AST с фрагментами · строки 436–602

```
447 Если (ThreadIndex == 0)
449   Записывает в IntegerTileMinZ значение 0x7F7FFFFF
450   Записывает в IntegerTileMaxZ значение 0
451   Записывает в IntegerTileMinZ2 значение 0x7F7FFFFF
452   Записывает в IntegerTileMaxZ2 значение 0
453   Записывает в TileNumObjects0 значение 0
454   Записывает в TileNumObjects1 значение 0
457 Вызывает GroupMemoryBarrierWithGroupSync()
459 Если (SceneDepth > MinDepth && SceneDepth < MaxDepth)
464   Вызывает InterlockedMin(IntegerTileMinZ, asuint(SceneDepth))
465   Вызывает InterlockedMax(IntegerTileMaxZ, asuint(SceneDepth))
468 Вызывает GroupMemoryBarrierWithGroupSync()
470 Объявляет — float MinTileZ = asfloat(IntegerTileMinZ);
471 Объявляет — float MaxTileZ = asfloat(IntegerTileMaxZ);
473 Объявляет — float HalfZ = .5f * (MinTileZ + MaxTileZ);
477 Если (SceneDepth >= HalfZ && SceneDepth < MaxDepth)
479   Вызывает InterlockedMin(IntegerTileMinZ2, asuint(SceneDepth))
482 Если (SceneDepth <= HalfZ && SceneDepth > MinDepth)
484   Вызывает InterlockedMax(IntegerTileMaxZ2, asuint(SceneDepth))
487 Вызывает GroupMemoryBarrierWithGroupSync()
489 Объявляет — float MinTileZ2 = asfloat(IntegerTileMinZ2);
490 Объявляет — float MaxTileZ2 = asfloat(IntegerTileMaxZ2);
492 Объявляет — float3 ViewTileMin;
493 Объявляет — float3 ViewTileMax;
495 Объявляет — float3 ViewTileMin2;
496 Объявляет — float3 ViewTileMax2;
498 Объявляет — float ExpandRadius = 0;
501 Объявляет — float2 TileSize = 2 * ScissorRectMinAndSize.zw / ((float2)View_ViewSizeAndInvSize.xy * NumGroups);
502 Объявляет — float2 ScissorRectMin = float2(-1,-1) + 2 * (ScissorRectMinAndSize.xy - View_ViewRectMin.xy) * View_ViewSizeAndInvSize.zw;
504 Объявляет — float2 ScreenTileMin = (GroupId.xy * TileSize + ScissorRectMin) * float2(1, -1);
505 Объявляет — float2 ScreenTileMax = ((GroupId.xy + 1) * TileSize + ScissorRectMin) * float2(1, -1);
509 Ветка препроцессора — #if STEREO_RENDERING
511   Записывает в ViewTileMin.xy значение min(mul(float4(ScreenTileMin * MinTileZ, MinTileZ, 1), ScreenToView).xy, mul(float4(ScreenTileMin * MaxTileZ2, MaxTileZ2, 1), ScreenToView).xy) - ExpandRadius
512   Записывает в ViewTileMax.xy значение max(mul(float4(ScreenTileMax * MinTileZ, MinTileZ, 1), ScreenToView).xy, mul(float4(ScreenTileMax * MaxTileZ2, MaxTileZ2, 1), ScreenToView).xy) + ExpandRadius
513   Записывает в ViewTileMin2.xy значение min(mul(float4(ScreenTileMin * MinTileZ2, MinTileZ2, 1), ScreenToView).xy, mul(float4(ScreenTileMin * MaxTileZ, MaxTileZ, 1), ScreenToView).xy) - ExpandRadius
514   Записывает в ViewTileMax2.xy значение max(mul(float4(ScreenTileMax * MinTileZ2, MinTileZ2, 1), ScreenToView).xy, mul(float4(ScreenTileMax * MaxTileZ, MaxTileZ, 1), ScreenToView).xy) + ExpandRadius
515   Ветка препроцессора — #else
519     Объявляет — float2 TanViewFOV = GetTanHalfFieldOfView();
520     Записывает в ViewTileMin.xy значение min(MinTileZ * ScreenTileMin * TanViewFOV, MaxTileZ2 * ScreenTileMin * TanViewFOV) - ExpandRadius
521     Записывает в ViewTileMax.xy значение max(MinTileZ * ScreenTileMax * TanViewFOV, MaxTileZ2 * ScreenTileMax * TanViewFOV) + ExpandRadius
522     Записывает в ViewTileMin2.xy значение min(MinTileZ2 * ScreenTileMin * TanViewFOV, MaxTileZ * ScreenTileMin * TanViewFOV) - ExpandRadius
523     Записывает в ViewTileMax2.xy значение max(MinTileZ2 * ScreenTileMax * TanViewFOV, MaxTileZ * ScreenTileMax * TanViewFOV) + ExpandRadius
525 Записывает в ViewTileMin.z значение MinTileZ - ExpandRadius
526 Записывает в ViewTileMax.z значение MaxTileZ2 + ExpandRadius
527 Записывает в ViewTileMin2.z значение MinTileZ2 - ExpandRadius
528 Записывает в ViewTileMax2.z значение MaxTileZ + ExpandRadius
531 Объявляет — float3 ViewGroup0Center = (ViewTileMax + ViewTileMin) / 2;
532 Объявляет — float3 TranslatedWorldGroup0Center = mul(float4(ViewGroup0Center, 1), View.ViewToTranslatedWorld).xyz;
533 Объявляет — float Group0BoundingRadius = length(ViewGroup0Center - ViewTileMax);
535 Объявляет — float3 ViewGroup1Center = (ViewTileMax2 + ViewTileMin2) / 2;
536 Объявляет — float3 TranslatedWorldGroup1Center = mul(float4(ViewGroup1Center, 1), View.ViewToTranslatedWorld).xyz;
537 Объявляет — float Group1BoundingRadius = length(ViewGroup1Center - ViewTileMax2);
539 Ветка препроцессора — #if POINT_LIGHT
540   Объявляет — float3 LightVector0 = LightTranslatedPositionAndInvRadius.xyz - TranslatedWorldGroup0Center;
541   Объявляет — float LightVector0Length = length(LightVector0);
542   Объявляет — float3 LightVector1 = LightTranslatedPositionAndInvRadius.xyz - TranslatedWorldGroup1Center;
543   Объявляет — float LightVector1Length = length(LightVector1);
544   Объявляет — float3 LightDirection0 = LightVector0 / LightVector0Length;
545   Объявляет — float3 LightDirection1 = LightVector1 / LightVector1Length;
545   Операция — ;
546   Объявляет — float RayLength0 = LightVector0Length;
547   Объявляет — float RayLength1 = LightVector1Length;
550   Объявляет — bool bTileShouldComputeShadowing = LightVector0Length < 1.0f / LightTranslatedPositionAndInvRadius.w + Group0BoundingRadius || LightVector1Length < 1.0f / LightTranslatedPositionAndInvRadius.w + Group1BoundingRadius;
552   Ветка препроцессора — #else
553     Объявляет — float3 LightDirection0 = LightDirection;
554     Объявляет — float3 LightDirection1 = LightDirection;
555     Объявляет — float RayLength0 = TraceDistance;
556     Объявляет — float RayLength1 = TraceDistance;
559     Объявляет — bool bTileShouldComputeShadowing = MaxTileZ > MinDepth && MinTileZ < MaxDepth;
562 Вложенное определение — BRANCH
598 Вызывает GroupMemoryBarrierWithGroupSync()
600 Записывает в GroupIndex значение SceneDepth > MaxTileZ2 ? 1 : 0
601 Записывает в NumIntersectingObjects значение min(GroupIndex == 0 ? TileNumObjects0 : TileNumObjects1, (uint)MAX_INTERSECTING_OBJECTS)
```

<a id="sym-919424"></a>

## GetShadowTileCulledData

Shaders/Private/DistanceFieldShadowing.usf, строка 663 · prototype

```
GetShadowTileCulledData(OpaqueTranslatedWorldPosition,CulledDataParameter,NumIntersectingObjects)
```

Вхождение вызова · строки 663–663

```
663 В теле другой функции вызывается GetShadowTileCulledData(OpaqueTranslatedWorldPosition, CulledDataParameter, NumIntersectingObjects). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919425"></a>

## UpsampleShadowFactors

Shaders/Private/DistanceFieldShadowing.usf, строка 830 · prototype

```
UpsampleShadowFactors(SVPos,ScissorRectMinAndSize,OneOverDownsampleFactor,MinDepth,MaxDepth,ShadowFactorsTexture,ShadowFactorsSampler,ShadowFactorsUVBilinearMax,Output,SceneDepth)
```

Вхождение вызова · строки 830–830

```
830 В теле другой функции вызывается UpsampleShadowFactors(SVPos, ScissorRectMinAndSize, OneOverDownsampleFactor, MinDepth, MaxDepth, ShadowFactorsTexture, ShadowFactorsSampler, ShadowFactorsUVBilinearMax, Output, SceneDepth). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919426"></a>

## GetShadowTileHead

Shaders/Private/DistanceFieldShadowingShared.ush, строка 14 · function

```
uint2 GetShadowTileHead(uint2 TileCoordinate,Buffer<uint> InShadowTileNumCulledObjects,Buffer<uint> InShadowTileStartOffsets)
```

AST с фрагментами · строки 14–25

```
16 Объявляет — uint TileIndex = TileCoordinate.y * ShadowTileListGroupSize.x + TileCoordinate.x;
18 Фрагмент с неоднозначным синтаксисом — return uint2(
19 Ветка препроцессора — #if COMPACT_CULLED_SHADOW_OBJECTS
20   Операция — InShadowTileStartOffsets[TileIndex], #else TileIndex * ShadowMaxObjectsPerTile, #endif InShadowTileNumCulledObjects[TileIndex]
```

<a id="sym-919427"></a>

## GetShadowTileCulledDataEx

Shaders/Private/DistanceFieldShadowingShared.ush, строка 29 · function

```
void GetShadowTileCulledDataEx(float3 TranslatedWorldPosition,Buffer<uint> InShadowTileNumCulledObjects,Buffer<uint> InShadowTileStartOffsets,out uint CulledDataStart,out uint NumIntersectingObjects)
```

AST · строки 29–41

```
32 Объявляет — float4 HomogeneousShadowPosition = mul(float4(TranslatedWorldPosition, 1), TranslatedWorldToShadow);
33 Объявляет — float2 NormalizedShadowPosition = HomogeneousShadowPosition.xy * .5f + .5f;
34 Записывает в NormalizedShadowPosition.y значение 1 - NormalizedShadowPosition.y
36 Объявляет — uint2 TilePosition = (uint2)(NormalizedShadowPosition * ShadowTileListGroupSize);
38 Объявляет — uint2 TileHead = GetShadowTileHead(TilePosition, InShadowTileNumCulledObjects, InShadowTileStartOffsets);
39 Записывает в CulledDataStart значение TileHead.x
40 Записывает в NumIntersectingObjects значение TileHead.y
```

<a id="sym-919428"></a>

## GetShadowTileCulledData

Shaders/Private/DistanceFieldShadowingShared.ush, строка 51 · function

```
void GetShadowTileCulledData(float3 TranslatedWorldPosition,out uint CulledDataStart,out uint NumIntersectingObjects)
```

Передаёт управление GetShadowTileCulledDataEx с аргументами TranslatedWorldPosition, ShadowTileNumCulledObjects, ShadowTileStartOffsets, CulledDataStart, NumIntersectingObjects. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает GetShadowTileCulledDataEx(TranslatedWorldPosition, ShadowTileNumCulledObjects, ShadowTileStartOffsets, CulledDataStart, NumIntersectingObjects)
```

<a id="sym-919429"></a>

## GetHeightfieldShadowTileCulledData

Shaders/Private/DistanceFieldShadowingShared.ush, строка 56 · function

```
void GetHeightfieldShadowTileCulledData(float3 TranslatedWorldPosition,out uint CulledDataStart,out uint NumIntersectingObjects)
```

Передаёт управление GetShadowTileCulledDataEx с аргументами TranslatedWorldPosition, HeightfieldShadowTileNumCulledObjects, HeightfieldShadowTileStartOffsets, CulledDataStart, NumIntersectingObjects. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает GetShadowTileCulledDataEx(TranslatedWorldPosition, HeightfieldShadowTileNumCulledObjects, HeightfieldShadowTileStartOffsets, CulledDataStart, NumIntersectingObjects)
```

<a id="sym-919430"></a>

## ShadowRayTraceThroughCulledObjects

Shaders/Private/DistanceFieldShadowingShared.ush, строка 66 · function

```
float ShadowRayTraceThroughCulledObjects(float3 TranslatedWorldRayStart,float3 TranslatedWorldRayEnd,float MaxRayTime,float TanLightAngle,float MinSphereRadius,float MaxSphereRadius,float SubsurfaceDensity,uint CulledDataParameter,uint NumIntersectingObjects,uniform bool bUseCulling,uniform bool bUseScatterTileCulling,bool bUseSubsurfaceTransmission,bool bExpandSurface)
```

AST с фрагментами · строки 66–221

```
81 Объявляет — float MinConeVisibility = 1;
82 Объявляет — float3 WorldRayUnitDirection = normalize(TranslatedWorldRayEnd - TranslatedWorldRayStart);
84 Объявляет — LOOP for (uint ListObjectIndex = 0;
85 Операция — ListObjectIndex < NumIntersectingObjects
85 Фрагмент с неоднозначным синтаксисом — ListObjectIndex++)
87 Объявляет — uint ObjectIndex;
89 Если (bUseCulling)
91   Если (bUseScatterTileCulling)
93     Объявляет — uint CulledDataStart = CulledDataParameter;
94     Записывает в ObjectIndex значение ShadowTileArrayData.Load(ListObjectIndex + CulledDataStart)
96   Иначе
98     Объявляет — uint GroupIndex = CulledDataParameter;
99     Записывает в ObjectIndex значение IntersectingObjectIndices[MAX_INTERSECTING_OBJECTS * GroupIndex + ListObjectIndex]
102 Иначе
104   Записывает в ObjectIndex значение ListObjectIndex
108 Объявляет — FDFObjectData DFObjectData = LoadDFObjectData(ObjectIndex);
109 Объявляет — float4x4 TranslatedWorldToVolume = DFFastToTranslatedWorld(DFObjectData.WorldToVolume, PrimaryView.PreViewTranslation);
111 Объявляет — float3 VolumeRayStart = mul(float4(TranslatedWorldRayStart, 1), TranslatedWorldToVolume).xyz;
112 Объявляет — float3 VolumeRayEnd = mul(float4(TranslatedWorldRayEnd, 1), TranslatedWorldToVolume).xyz;
113 Объявляет — float3 VolumeRayDirection = VolumeRayEnd - VolumeRayStart;
114 Объявляет — float VolumeRayLength = length(VolumeRayDirection);
115 Обновляет VolumeRayDirection операцией /= с VolumeRayLength
118 Объявляет — float WorldToVolumeScale = 1.0f / max3(DFObjectData.VolumeToWorldScale.x, DFObjectData.VolumeToWorldScale.y, DFObjectData.VolumeToWorldScale.z);
119 Объявляет — float VolumeMinSphereRadius = MinSphereRadius * WorldToVolumeScale;
120 Объявляет — float VolumeMaxSphereRadius = MaxSphereRadius * WorldToVolumeScale;
121 Объявляет — float SelfShadowScale = 1.0f / max(DFObjectData.SelfShadowBias * WorldToVolumeScale, .0001f);
124 Объявляет — float ObjectCenterDistanceAlongRay = dot(-VolumeRayStart, VolumeRayDirection);
125 Объявляет — float LocalConeRadiusAtObject = min(TanLightAngle * max(ObjectCenterDistanceAlongRay, 0), VolumeMaxSphereRadius);
127 Объявляет — float2 IntersectionTimes = LineBoxIntersect(VolumeRayStart, VolumeRayEnd, -DFObjectData.VolumePositionExtent - LocalConeRadiusAtObject, DFObjectData.VolumePositionExtent + LocalConeRadiusAtObject);
129 Объявляет — BRANCH if (IntersectionTimes.x < IntersectionTimes.y)
132 Объявляет — FDFAssetData DFAssetData = LoadDFAssetDataHighestResolution(DFObjectData.AssetIndex);
134 Объявляет — const uint NumMips = LoadDFAssetData(DFObjectData.AssetIndex, 0).NumMips;
135 Объявляет — const float ExpandSurfaceDistance = DFObjectData.VolumeSurfaceBias * (exp2(DF_MAX_NUM_MIPS - NumMips) + (DFObjectData.bMostlyTwoSided ? TwoSidedMeshDistanceBiasScale - 1 : 0));
136 Объявляет — const float ExpandSurfaceFalloff = 2.0f * ExpandSurfaceDistance;
138 Объявляет — float MaxEncodedDistance = DFAssetData.DistanceFieldToVolumeScaleBias.x + DFAssetData.DistanceFieldToVolumeScaleBias.y;
140 Если (bExpandSurface || DFObjectData.bMostlyTwoSided)
142   Обновляет MaxEncodedDistance операцией -= с ExpandSurfaceDistance
146 Записывает в VolumeMaxSphereRadius значение min(VolumeMaxSphereRadius, MaxEncodedDistance)
148 Объявляет — float SampleRayTime = IntersectionTimes.x * VolumeRayLength;
149 Ветка препроцессора — #if DF_SHADOW_QUALITY == 2
150   Объявляет — uint MaxSteps = 64;
151   Ветка препроцессора — #elif DF_SHADOW_QUALITY == 1
152     Объявляет — uint MaxSteps = 32;
153     Ветка препроцессора — #else
154       Объявляет — uint MaxSteps = 20;
156 Объявляет — float MinStepSize = 1.0f / (4 * MaxSteps);
158 Объявляет — uint StepIndex = 0;
160 Объявляет — LOOP for (;
161 Операция — StepIndex < MaxSteps
161 Фрагмент с неоднозначным синтаксисом — StepIndex++)
163 Объявляет — float3 SampleVolumePosition = VolumeRayStart + VolumeRayDirection * SampleRayTime;
164 Объявляет — float3 ClampedSamplePosition = clamp(SampleVolumePosition, -DFObjectData.VolumePositionExtent, DFObjectData.VolumePositionExtent);
165 Объявляет — float DistanceToClamped = length(ClampedSamplePosition - SampleVolumePosition);
166 Объявляет — float DistanceField = SampleSparseMeshSignedDistanceField(ClampedSamplePosition, DFAssetData) + DistanceToClamped;
168 Если (bExpandSurface || DFObjectData.bMostlyTwoSided)
172   Объявляет — const float ExpandSurfaceAmount = ExpandSurfaceDistance * saturate(SampleRayTime / ExpandSurfaceFalloff);
173   Обновляет DistanceField операцией -= с ExpandSurfaceAmount
177 Объявляет — float SelfShadowVisibility = 1 - saturate(SampleRayTime * SelfShadowScale);
179 Объявляет — float SphereRadius = clamp(TanLightAngle * SampleRayTime, VolumeMinSphereRadius, VolumeMaxSphereRadius);
180 Объявляет — float StepVisibility = max(saturate(DistanceField / SphereRadius), SelfShadowVisibility);
182 Если (bUseSubsurfaceTransmission)
186   Объявляет — float Thickness = SampleRayTime * DFObjectData.VolumeScale;
187   Объявляет — float SubsurfaceVisibility = saturate(exp(-Thickness * SubsurfaceDensity));
192   Записывает в StepVisibility значение max(StepVisibility, SubsurfaceVisibility)
195 Записывает в MinConeVisibility значение min(MinConeVisibility, StepVisibility)
197 Объявляет — float StepDistance = max(abs(DistanceField), MinStepSize);
198 Обновляет SampleRayTime операцией += с StepDistance
201 Если (MinConeVisibility < .01f || SampleRayTime > IntersectionTimes.y * VolumeRayLength)
204   Выходит из ближайшего цикла или switch — break;
209 Записывает в MinConeVisibility значение min(MinConeVisibility, (1 - StepIndex / (float)MaxSteps))
213 Если (MinConeVisibility < .01f)
215   Записывает в MinConeVisibility значение 0.0f
216   Выходит из ближайшего цикла или switch — break;
220 Возвращает MinConeVisibility
```

<a id="sym-919431"></a>

## RayTraceHeightfieldLocal

Shaders/Private/DistanceFieldShadowingShared.ush, строка 223 · function

```
float RayTraceHeightfieldLocal(float3 LocalRayStart,float3 LocalRayUnitDirection,float StartRayTime,float EndRayTime,float4 AtlasUVScaleBias,float4 VisUVScaleBias,float TanLightAngle,float LocalSelfShadowScale,float LocalMaxSphereRadius)
```

AST с фрагментами · строки 223–301

```
234 Ветка препроцессора — #if DF_SHADOW_QUALITY == 2
235   Объявляет — float MaxSteps = 32;
236   Ветка препроцессора — #elif DF_SHADOW_QUALITY == 1
237     Объявляет — float MaxSteps = 16;
238     Ветка препроцессора — #else
239       Объявляет — float MaxSteps = 8;
242 Объявляет — float StepRayTime = (EndRayTime - StartRayTime) / MaxSteps;
243 Объявляет — float SampleRayTime = StartRayTime;
244 Объявляет — float MinConeVisibility = 1.0;
245 Объявляет — float MinConeVisibility2 = VisUVScaleBias.x > 0.0 ? 1.0 : 0.0;
247 Цикл — for (float StepIndex = 0; StepIndex < MaxSteps; ++StepIndex)
249   Объявляет — float3 StepPosition = LocalRayStart + LocalRayUnitDirection * SampleRayTime;
250   Объявляет — float2 StepUV = StepPosition.xy * AtlasUVScaleBias.xy + AtlasUVScaleBias.zw;
251   Объявляет — float StepHeight = SampleHeightFieldAtlas(StepUV);
253   Объявляет — float SelfShadowVisibility = 1 - saturate(SampleRayTime * LocalSelfShadowScale);
254   Объявляет — float SphereRadius = clamp(TanLightAngle * SampleRayTime, 0.0001, LocalMaxSphereRadius);
256   Обновляет SampleRayTime операцией += с StepRayTime
258   Объявляет — float Distance = StepPosition.z - StepHeight;
259   Объявляет — float StepVisibility = max(saturate(Distance / SphereRadius), SelfShadowVisibility);
261   Записывает в MinConeVisibility значение min(MinConeVisibility, StepVisibility)
263   Ветка препроцессора — #if DF_SHADOW_QUALITY == 2
265     Если (VisUVScaleBias.x > 0.0)
267       Объявляет — float2 StepVisUV = StepPosition.xy * VisUVScaleBias.xy + VisUVScaleBias.zw;
268       Объявляет — float StepVis = SampleHFVisibilityTexture(StepVisUV);
269       Объявляет — bool bIsHole = StepVis > 0.0;
272       Если (bIsHole && Distance > 0.0)
274         Выходит из ближайшего цикла или switch — break;
278       Если (!bIsHole)
280         Объявляет — float StepVisibility2 = max(saturate(-Distance / SphereRadius), SelfShadowVisibility);
281         Записывает в MinConeVisibility2 значение min(MinConeVisibility2, StepVisibility2)
285     Если (max(MinConeVisibility, MinConeVisibility2) < 0.01)
287       Выходит из ближайшего цикла или switch — break;
291 Возвращает max(MinConeVisibility, MinConeVisibility2)
292 Операция — #else
293 Если (MinConeVisibility < 0.01)
295   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-919432"></a>

## ShadowRayTraceThroughCulledHeightFieldObjects

Shaders/Private/DistanceFieldShadowingShared.ush, строка 303 · function

```
float ShadowRayTraceThroughCulledHeightFieldObjects(float3 TranslatedWorldRayStart,float3 TranslatedWorldRayEnd,float TanLightAngle,float MaxSphereRadius,float SelfShadowFadeDistance,uint CulledDataParameter,uint NumIntersectingObjects,uniform bool bUseCulling,uniform bool bUseScatterTileCulling)
```

AST · строки 303–391

```
314 Объявляет — float MinConeVisibility = 1.0;
316 Цикл — for (uint ListObjectIndex = 0; ListObjectIndex < NumIntersectingObjects; ++ListObjectIndex)
318   Объявляет — uint ObjectIndex;
320   Если (bUseCulling)
322     Если (bUseScatterTileCulling)
324       Объявляет — uint CulledDataStart = CulledDataParameter;
325       Записывает в ObjectIndex значение ShadowTileArrayData.Load(ListObjectIndex + CulledDataStart)
327     Иначе
329       Объявляет — uint GroupIndex = CulledDataParameter;
330       Записывает в ObjectIndex значение IntersectingObjectIndices[MAX_INTERSECTING_OBJECTS * GroupIndex + ListObjectIndex]
333   Иначе
335     Записывает в ObjectIndex значение ListObjectIndex
338   Объявляет — FHeightfieldObjectData HeightfieldObject = LoadHeightfieldObjectData(ObjectIndex);
339   Объявляет — float4x4 TranslatedWorldToLocal = DFFastToTranslatedWorld(HeightfieldObject.WorldToLocal, PrimaryView.PreViewTranslation);
340   Объявляет — float2 HeightFieldSize = HeightfieldObject.SizeScale.xy;
341   Объявляет — float WorldToLocalScale = HeightfieldObject.SizeScale.z;
343   Объявляет — float3 LocalRayStart = mul(float4(TranslatedWorldRayStart, 1.0), TranslatedWorldToLocal).xyz;
344   Объявляет — float3 LocalRayEnd = mul(float4(TranslatedWorldRayEnd, 1.0), TranslatedWorldToLocal).xyz;
346   Объявляет — float3 LocalBoundsMin = float3(0, 0, DecodePackedHeight(float2(0, 0)));
347   Объявляет — float3 LocalBoundsMax = float3(HeightFieldSize, DecodePackedHeight(float2(1, 1)));
349   Объявляет — float2 IntersectionNearFar = LineBoxIntersect(LocalRayStart, LocalRayEnd, LocalBoundsMin, LocalBoundsMax);
350   Объявляет — bool bValidIntersection = IntersectionNearFar.y > IntersectionNearFar.x;
352   Если (bValidIntersection)
354     Объявляет — float4 AtlasUVScaleBias = HeightfieldObject.AtlasUVScaleBias;
355     Ветка препроцессора — #if DF_SHADOW_QUALITY == 2
356       Объявляет — float4 VisUVScaleBias = HeightfieldObject.VisibilityAtlasUVScaleBias;
357       Ветка препроцессора — #else
358         Объявляет — float4 VisUVScaleBias = float4(0, 0, 0, 0);
360     Объявляет — float3 LocalRayDirection = LocalRayEnd - LocalRayStart;
361     Объявляет — float LocalRayLength = length(LocalRayDirection);
362     Объявляет — float3 LocalRayUnitDirection = LocalRayDirection / LocalRayLength;
363     Объявляет — float StartRayTime = LocalRayLength * IntersectionNearFar.x;
364     Объявляет — float EndRayTime = LocalRayLength * IntersectionNearFar.y;
366     Объявляет — float LocalSelfShadowScale = 1.0 / (SelfShadowFadeDistance * WorldToLocalScale);
367     Объявляет — float LocalMaxSphereRadius = MaxSphereRadius * WorldToLocalScale;
369     Объявляет — float TempVisibility = RayTraceHeightfieldLocal( LocalRayStart, LocalRayUnitDirection, StartRayTime, EndRayTime, AtlasUVScaleBias, VisUVScaleBias, TanLightAngle, LocalSelfShadowScale, LocalMaxSphereRadius);
380     Записывает в MinConeVisibility значение min(MinConeVisibility, TempVisibility)
382     Если (MinConeVisibility < 0.01)
384       Записывает в MinConeVisibility значение 0
385       Выходит из ближайшего цикла или switch — break;
390 Возвращает MinConeVisibility
```

<a id="sym-919433"></a>

## ComputeSquaredDistanceBetweenAABBs

Shaders/Private/DistanceFieldStreaming.usf, строка 123 · function

```
float ComputeSquaredDistanceBetweenAABBs(float3 CenterA,float3 ExtentA,float3 CenterB,float3 ExtentB)
```

AST · строки 123–127

```
125 Объявляет — float3 AxisDistances = max(abs(CenterB - CenterA) - (ExtentA + ExtentB), 0);
126 Возвращает dot(AxisDistances, AxisDistances)
```

<a id="sym-919434"></a>

## InterlockedMax

Shaders/Private/DistanceFieldStreaming.usf, строка 172 · prototype

```
InterlockedMax(RWDistanceFieldAssetWantedNumMips[DFObjectData.AssetIndex],WantedNumMips)
```

Вхождение вызова · строки 172–172

```
172 В теле другой функции вызывается InterlockedMax(RWDistanceFieldAssetWantedNumMips[DFObjectData.AssetIndex], WantedNumMips). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919435"></a>

## RayTraceThroughTileCulledDistanceFields

Shaders/Private/DistanceFieldVisualization.usf, строка 21 · function

```
void RayTraceThroughTileCulledDistanceFields(float3 TranslatedWorldRayStart,float3 WorldRayDirection,float MaxRayTime,out float MinRayTime,out float TotalStepsTaken,out uint HitCulledObjectIndex)
```

AST с фрагментами · строки 21–121

```
23 Записывает в MinRayTime значение MaxRayTime
24 Записывает в TotalStepsTaken значение 0
25 Записывает в HitCulledObjectIndex значение 0xFFFFFFFF
27 Объявляет — LOOP for (uint ListObjectIndex = 0;
28 Операция — ListObjectIndex < min(NumIntersectingObjects, (uint)MAX_INTERSECTING_OBJECTS)
28 Фрагмент с неоднозначным синтаксисом — ListObjectIndex++)
30 Объявляет — uint ObjectIndex = IntersectingObjectIndices[ListObjectIndex];
31 Объявляет — FDFObjectData DFObjectData = LoadDFObjectData(ObjectIndex);
32 Объявляет — float4x4 TranslatedWorldToVolume = DFFastToTranslatedWorld(DFObjectData.WorldToVolume, PrimaryView.PreViewTranslation);
34 Объявляет — float3 VolumeRayStart = mul(float4(TranslatedWorldRayStart, 1.0f), TranslatedWorldToVolume).xyz;
35 Объявляет — float3 TranslatedWorldRayEnd = TranslatedWorldRayStart + WorldRayDirection * MaxRayTime;
36 Объявляет — float3 VolumeRayEnd = mul(float4(TranslatedWorldRayEnd, 1.0f), TranslatedWorldToVolume).xyz;
37 Объявляет — float3 VolumeRayDirection = VolumeRayEnd - VolumeRayStart;
38 Объявляет — float VolumeRayLength = length(VolumeRayDirection);
39 Обновляет VolumeRayDirection операцией /= с VolumeRayLength
41 Объявляет — float2 VolumeSpaceIntersectionTimes = LineBoxIntersect(VolumeRayStart, VolumeRayEnd, -DFObjectData.VolumePositionExtent, DFObjectData.VolumePositionExtent) * VolumeRayLength;
43 Если (VolumeSpaceIntersectionTimes.x < VolumeSpaceIntersectionTimes.y && VolumeSpaceIntersectionTimes.x < VolumeRayLength)
45   Объявляет — uint ReversedMipIndex = 0;
46   Объявляет — FDFAssetData DFAssetMipData = LoadDFAssetData(DFObjectData.AssetIndex, ReversedMipIndex);
47   Объявляет — uint MaxMipIndex = DFAssetMipData.NumMips - 1;
49   Ветка препроцессора — #if !SDF_TRACING_TRAVERSE_MIPS
50     Записывает в ReversedMipIndex значение MaxMipIndex
51     Записывает в DFAssetMipData значение LoadDFAssetData(DFObjectData.AssetIndex, ReversedMipIndex)
54   Объявляет — float SampleRayTime = VolumeSpaceIntersectionTimes.x;
55   Объявляет — uint StepIndex = 0;
56   Объявляет — uint MaxSteps = 64;
57   Объявляет — bool bHit = false;
59   Объявляет — LOOP for (;
60   Операция — StepIndex < MaxSteps
60   Фрагмент с неоднозначным синтаксисом — StepIndex++)
62   Объявляет — float3 SampleVolumePosition = VolumeRayStart + VolumeRayDirection * SampleRayTime;
63   Объявляет — float DistanceField = SampleSparseMeshSignedDistanceField(SampleVolumePosition, DFAssetMipData);
67   Объявляет — float ExpandSurfaceDistance = DFObjectData.VolumeSurfaceBias;
68   Объявляет — const float ExpandSurfaceFalloff = 2.0f * ExpandSurfaceDistance;
69   Объявляет — const float ExpandSurfaceAmount = ExpandSurfaceDistance * saturate(SampleRayTime / ExpandSurfaceFalloff);
71   Ветка препроцессора — #if SDF_TRACING_TRAVERSE_MIPS
73     Объявляет — float MaxEncodedDistance = DFAssetMipData.DistanceFieldToVolumeScaleBias.x + DFAssetMipData.DistanceFieldToVolumeScaleBias.y;
75     Если (abs(DistanceField) > MaxEncodedDistance && ReversedMipIndex > 0)
77       Операция — ReversedMipIndex--
78       Записывает в DFAssetMipData значение LoadDFAssetData(DFObjectData.AssetIndex, ReversedMipIndex)
80     Иначе
80       Если (abs(DistanceField) < .25f * MaxEncodedDistance && ReversedMipIndex < MaxMipIndex)
82         Обновляет DistanceField операцией -= с 6.0f * DFObjectData.VolumeSurfaceBias
83         Операция — ReversedMipIndex++
84         Записывает в DFAssetMipData значение LoadDFAssetData(DFObjectData.AssetIndex, ReversedMipIndex)
86     Фрагмент с неоднозначным синтаксисом — else
89   Если (DistanceField < ExpandSurfaceAmount && ReversedMipIndex == MaxMipIndex)
91     Записывает в bHit значение true
93     Записывает в SampleRayTime значение clamp(SampleRayTime + DistanceField - ExpandSurfaceAmount, VolumeSpaceIntersectionTimes.x, VolumeSpaceIntersectionTimes.y)
94     Выходит из ближайшего цикла или switch — break;
97   Объявляет — float MinStepSize = 1.0f / (16 * MaxSteps);
98   Объявляет — float StepDistance = max(DistanceField, MinStepSize);
99   Обновляет SampleRayTime операцией += с StepDistance
101   Если (SampleRayTime > VolumeSpaceIntersectionTimes.y + ExpandSurfaceAmount)
103     Выходит из ближайшего цикла или switch — break;
107   Если (bHit || StepIndex == MaxSteps)
109     Объявляет — const float NewHitDistance = length(VolumeRayDirection * SampleRayTime * DFObjectData.VolumeToWorldScale);
111     Если (NewHitDistance < MinRayTime)
113       Записывает в HitCulledObjectIndex значение ObjectIndex
114       Записывает в MinRayTime значение NewHitDistance
118   Обновляет TotalStepsTaken операцией += с max(StepIndex, 1u)
```

<a id="sym-919436"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceFieldVisualization.usf, строка 162 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919437"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/DistanceFieldVisualization.usf, строка 205 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-919438"></a>

## RayTraceThroughTileCulledDistanceFields

Shaders/Private/DistanceFieldVisualization.usf, строка 212 · prototype

```
RayTraceThroughTileCulledDistanceFields(TranslatedWorldRayStart,WorldRayDirection,TraceDistance,MinRayTime,TotalStepsTaken,HitCulledObjectIndex)
```

Комментарий исходника

```
Trace once to find the distance to first intersection
```

<a id="sym-919439"></a>

## ClipOccludedPixel

Shaders/Private/DistortAccumulatePS.usf, строка 44 · function

```
void ClipOccludedPixel(float PixelZ,float SceneZ)
```

AST · строки 44–48

```
46 Объявляет — float ClipDepth = PixelZ - SceneZ;
47 Вызывает clip(ClipDepth)
```

<a id="sym-919440"></a>

## StereoSetupPS

Shaders/Private/DistortAccumulatePS.usf, строка 66 · prototype

```
StereoSetupPS(StereoInput)
```

Вхождение вызова · строки 66–66

```
66 В теле другой функции вызывается StereoSetupPS(StereoInput). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919441"></a>

## CalcMaterialParameters

Shaders/Private/DistortAccumulatePS.usf, строка 77 · prototype

```
CalcMaterialParameters(MaterialParameters,PixelMaterialInputs,SvPosition,bIsFrontFace)
```

Вхождение вызова · строки 77–77

```
77 В теле другой функции вызывается CalcMaterialParameters(MaterialParameters, PixelMaterialInputs, SvPosition, bIsFrontFace). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919442"></a>

## SubstrateUpdateTree

Shaders/Private/DistortAccumulatePS.usf, строка 142 · prototype

```
SubstratePixelHeader. SubstrateUpdateTree(V,Settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-919443"></a>

## PostProcessUVDistortion

Shaders/Private/DistortAccumulatePS.usf, строка 227 · prototype

```
PostProcessUVDistortion(MaterialParameters,PixelMaterialInputs,DistortSceneDepth,BufferUVDistortion,RefractionData)
```

Комментарий исходника

```
Post process UV distortion according to depth
```

<a id="sym-919444"></a>

## TexToPixCoords

Shaders/Private/DistortApplyScreenPS.usf, строка 63 · function

```
int2 TexToPixCoords(float2 TexCoord)
```

AST · строки 63–67

```
65 Объявляет — float2 SampleCoords = (TexCoord.xy * View.BufferSizeAndInvSize.xy);
66 Возвращает int2(SampleCoords)
```

<a id="sym-919445"></a>

## ComputeBufferUVDistortion

Shaders/Private/DistortionCommon.ush, строка 9 · function

```
float2 ComputeBufferUVDistortion(in FMaterialPixelParameters MaterialParameters,in FPixelMaterialInputs PixelMaterialInputs,in ViewState ResolvedView,in half3 WorldNormal,in float InMaterialIOR,in float4 DistortionParameters,in float2 ScreenUV,in FMaterialRefractionData RefractionData,in bool TryToClip,in uint EyeIndex)
```

AST · строки 9–84

```
14 Объявляет — half3 ViewNormal = normalize(TransformWorldVectorToView(WorldNormal));
16 Ветка препроцессора — #if REFRACTION_USE_PIXEL_NORMAL_OFFSET
17   Объявляет — half3 ViewVertexNormal = TransformTangentVectorToView(MaterialParameters, float3(0, 0, 1));
19   Объявляет — float2 ViewportUVDistortion = (ViewVertexNormal.xy - ViewNormal.xy) * (GetMaterialRefractionPixelNormalStrength(RefractionData) - 1);
21   Ветка препроцессора — #elif REFRACTION_USE_INDEX_OF_REFRACTION
23     Объявляет — float AirIOR = 1.0f;
24     Ветка препроцессора — #if SUBSTRATE_OPTIMIZED_UNLIT
25       Объявляет — float MaterialIOR = GetUnlitMaterialRefractionIOR(RefractionData);
26       Ветка препроцессора — #else
27         Объявляет — float MaterialIOR = GetMaterialRefractionIOR(RefractionData);
29     Объявляет — float2 ViewportUVDistortion = ViewNormal.xy * (MaterialIOR - AirIOR);
31     Ветка препроцессора — #elif REFRACTION_USE_INDEX_OF_REFRACTION_FROM_F0
33       Объявляет — float AirIOR = 1.0f;
34       Ветка препроцессора — #if SUBSTRATE_OPTIMIZED_UNLIT
35         Объявляет — float MaterialIOR = GetUnlitMaterialRefractionIOR(RefractionData);
36         Ветка препроцессора — #else
37           Объявляет — float MaterialIOR = InMaterialIOR;
39       Объявляет — float2 ViewportUVDistortion = ViewNormal.xy * (MaterialIOR - AirIOR);
41       Ветка препроцессора — #elif REFRACTION_USE_2D_OFFSET
42         Объявляет — float2 ViewportUVDistortion = GetMaterialRefraction2DOffset(RefractionData);
44         Ветка препроцессора — #elif REFRACTION_USE_NONE
45           Объявляет — float2 ViewportUVDistortion = 0.0f;
47           Ветка препроцессора — #else
48             Операция — #error Unkown refraction mode.
51 Объявляет — float2 BufferUVDistortion = ViewportUVDistortion * ResolvedView.ViewSizeAndInvSize.xy * ResolvedView.BufferSizeAndInvSize.zw;
56 Объявляет — const float2 FullResolutionDistortionPixelSize = ResolvedView.BufferSizeAndInvSize.zw;
57 Если (TryToClip && all(abs(BufferUVDistortion) < FullResolutionDistortionPixelSize))
60   Вызывает clip(-1.0f)
64 Ветка препроцессора — #if INSTANCED_STEREO
65   Объявляет — float InvTanHalfFov = DistortionParameters[EyeIndex];
66   Объявляет — float Ratio = DistortionParameters.z / DistortionParameters.w;
67   Ветка препроцессора — #else
68     Объявляет — float InvTanHalfFov = DistortionParameters.x;
69     Объявляет — float Ratio = DistortionParameters.y;
78 Объявляет — float2 FovFix = float2(InvTanHalfFov, Ratio*InvTanHalfFov);
80 Объявляет — const float OffsetFudgeFactor = 0.00023;
81 Обновляет BufferUVDistortion операцией *= с DistortionParameters.zw * float2(OffsetFudgeFactor, -OffsetFudgeFactor) * FovFix
83 Возвращает BufferUVDistortion
```

<a id="sym-919446"></a>

## PostProcessUVDistortion

Shaders/Private/DistortionCommon.ush, строка 87 · function

```
void PostProcessUVDistortion(in FMaterialPixelParameters MaterialParameters,in FPixelMaterialInputs PixelMaterialInputs,in float DistortSceneDepth,inout float2 BufferUVDistortion,in FMaterialRefractionData RefractionData)
```

AST · строки 87–102

```
92 Объявляет — float Bias = -RefractionData.RefractionDepthBias;
93 Объявляет — float Range = clamp(abs(Bias * 0.5f), 0, 50);
94 Объявляет — float Z = DistortSceneDepth;
95 Объявляет — float ZCompare = MaterialParameters.ScreenPosition.w;
96 Объявляет — float InvWidth = 1.0f / max(1.0f, Range);
97 Обновляет BufferUVDistortion операцией *= с saturate((Z - ZCompare) * InvWidth + Bias)
100 Объявляет — static const half DistortionScaleBias = 4.0f;
101 Обновляет BufferUVDistortion операцией *= с DistortionScaleBias
```

<a id="sym-919447"></a>

## GetDitherValue

Shaders/Private/DitheredTransitionStencil.usf, строка 18 · function

```
half GetDitherValue(float2 InPosition)
```

AST · строки 18–26

```
20 Объявляет — float RandCos = cos(dot(floor(InPosition), float2(347.83451793f,3343.28371963f)));
21 Объявляет — float RandomVal = frac(RandCos * 1000.f);
22 Объявляет — half RetVal = (DitheredTransitionFactor < 0.f) ? (DitheredTransitionFactor + 1.f > RandomVal) : (DitheredTransitionFactor < RandomVal);
25 Возвращает (RetVal - 0.001f)
```

<a id="sym-919448"></a>

## DFAdd

Shaders/Private/DoubleFloat.ush, строка 38 · prototype

```
FDFType DFAdd(FDFType Lhs,FDFType Rhs)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 188](symbols-0920.md#sym-919595) · [строка 189](symbols-0920.md#sym-919596) · [строка 190](symbols-0920.md#sym-919597) · [строка 191](symbols-0920.md#sym-919598)

<a id="sym-919449"></a>

## DFAdd

Shaders/Private/DoubleFloat.ush, строка 39 · prototype

```
FDFType DFAdd(FDFType Lhs,FFloatType Rhs)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 188](symbols-0920.md#sym-919595) · [строка 189](symbols-0920.md#sym-919596) · [строка 190](symbols-0920.md#sym-919597) · [строка 191](symbols-0920.md#sym-919598)

<a id="sym-919450"></a>

## DFSubtract

Shaders/Private/DoubleFloat.ush, строка 40 · prototype

```
FDFType DFSubtract(FDFType Lhs,FDFType Rhs)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 888](symbols-0920.md#sym-919689) · [строка 912](symbols-0920.md#sym-919691)

<a id="sym-919451"></a>

## DFSubtract

Shaders/Private/DoubleFloat.ush, строка 41 · prototype

```
FDFType DFSubtract(FDFType Lhs,FFloatType Rhs)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 888](symbols-0920.md#sym-919689) · [строка 912](symbols-0920.md#sym-919691)

<a id="sym-919452"></a>

## DFMultiply

Shaders/Private/DoubleFloat.ush, строка 42 · prototype

```
FDFType DFMultiply(FDFType Lhs,FDFType Rhs)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 356](symbols-0920.md#sym-919625) · [строка 379](symbols-0920.md#sym-919628) · [строка 963](symbols-0920.md#sym-919697)

<a id="sym-919453"></a>

## DFMultiply

Shaders/Private/DoubleFloat.ush, строка 43 · prototype

```
FDFType DFMultiply(FDFType Lhs,FFloatType Rhs)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 356](symbols-0920.md#sym-919625) · [строка 379](symbols-0920.md#sym-919628) · [строка 963](symbols-0920.md#sym-919697)

<a id="sym-919454"></a>

## DFDivide

Shaders/Private/DoubleFloat.ush, строка 44 · prototype

```
FDFType DFDivide(FDFType Lhs,FDFType Rhs)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 424](symbols-0920.md#sym-919632) · [строка 441](symbols-0920.md#sym-919633) · [строка 715](symbols-0920.md#sym-919674) · [строка 240](symbols-0920.md#sym-919740)

<a id="sym-919455"></a>

## DFDivide

Shaders/Private/DoubleFloat.ush, строка 45 · prototype

```
FDFType DFDivide(FDFType Lhs,FFloatType Rhs)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 424](symbols-0920.md#sym-919632) · [строка 441](symbols-0920.md#sym-919633) · [строка 715](symbols-0920.md#sym-919674) · [строка 240](symbols-0920.md#sym-919740)

<a id="sym-919456"></a>

## DFNegate

Shaders/Private/DoubleFloat.ush, строка 46 · prototype

```
FDFType DFNegate(FDFType V)
```

Реализация для этой записи пока не установлена.

<a id="sym-919457"></a>

## DFGreater

Shaders/Private/DoubleFloat.ush, строка 47 · prototype

```
FBoolType DFGreater(FDFType Lhs,FFloatType Rhs)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 616](symbols-0920.md#sym-919658)

<a id="sym-919458"></a>

## DFLess

Shaders/Private/DoubleFloat.ush, строка 48 · prototype

```
FBoolType DFLess(FDFType Lhs,FFloatType Rhs)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 615](symbols-0920.md#sym-919657)

<a id="sym-919459"></a>

## DFDemote

Shaders/Private/DoubleFloat.ush, строка 49 · prototype

```
FFloatType DFDemote(FDFType V)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 461](symbols-0920.md#sym-919636) · [строка 478](symbols-0920.md#sym-919637) · [строка 167](symbols-0920.md#sym-919731) · [строка 176](symbols-0920.md#sym-919733)

<a id="sym-919460"></a>

## FDFScalar::Demote

Shaders/Private/DoubleFloat.ush, строка 71 · function

```
FFloatType FDFScalar::Demote()
```

Возвращает результат DFDemote с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает DFDemote(this)
```

<a id="sym-919461"></a>

## MakeDFVector

Shaders/Private/DoubleFloat.ush, строка 83 · function

```
FDFScalar MakeDFVector(FDFScalar X)
```

AST · строки 83–83

```
83 Возвращает X
```

<a id="sym-919462"></a>

## DFGetComponent

Shaders/Private/DoubleFloat.ush, строка 85 · function

```
FDFScalar DFGetComponent(float V,int C)
```

Возвращает результат MakeDFScalar с аргументами V, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает MakeDFScalar(V, 0)
```

<a id="sym-919463"></a>

## DFGetComponent

Shaders/Private/DoubleFloat.ush, строка 86 · function

```
FDFScalar DFGetComponent(FDFScalar V,int C)
```

AST · строки 86–86

```
86 Возвращает V
```

<a id="sym-919464"></a>

## DFLength

Shaders/Private/DoubleFloat.ush, строка 88 · function

```
float DFLength(float V)
```

Возвращает результат abs с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает abs(V)
```

<a id="sym-919465"></a>

## DFNormalize

Shaders/Private/DoubleFloat.ush, строка 89 · function

```
float DFNormalize(float V)
```

AST · строки 89–89

```
89 Возвращает (float)sign(V)
```

<a id="sym-919466"></a>

## DFLength

Shaders/Private/DoubleFloat.ush, строка 90 · function

```
FDFScalar DFLength(FDFScalar V)
```

Возвращает результат DFAbs с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает DFAbs(V)
```

<a id="sym-919467"></a>

## DFNormalize

Shaders/Private/DoubleFloat.ush, строка 91 · function

```
FDFScalar DFNormalize(FDFScalar V)
```

Возвращает результат DFPromote с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает DFPromote(V)
```

<a id="sym-919468"></a>

## DFNormalizeDemote

Shaders/Private/DoubleFloat.ush, строка 92 · function

```
float DFNormalizeDemote(FDFScalar V)
```

Возвращает результат DFSign с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает DFSign(V)
```

<a id="sym-919469"></a>

## MakeDFVector

Shaders/Private/DoubleFloat.ush, строка 112 · function

```
FDFVector2 MakeDFVector(FDFScalar X,FDFScalar Y)
```

AST · строки 112–112

```
112 Возвращает MakeDFVector2(float2(X.High, Y.High), float2(X.Low, Y.Low))
```

<a id="sym-919470"></a>

## MakeDFVector

Shaders/Private/DoubleFloat.ush, строка 132 · function

```
FDFVector3 MakeDFVector(FDFScalar X,FDFScalar Y,FDFScalar Z)
```

AST · строки 132–132

```
132 Возвращает MakeDFVector3(float3( X.High, Y.High, Z.High), float3( X.Low, Y.Low, Z.Low))
```

<a id="sym-919471"></a>

## MakeDFVector

Shaders/Private/DoubleFloat.ush, строка 133 · function

```
FDFVector3 MakeDFVector(FDFScalar X,FDFVector2 YZ)
```

AST · строки 133–133

```
133 Возвращает MakeDFVector3(float3( X.High, YZ.High), float3( X.Low, YZ.Low))
```

<a id="sym-919472"></a>

## MakeDFVector

Shaders/Private/DoubleFloat.ush, строка 134 · function

```
FDFVector3 MakeDFVector(FDFVector2 XY,FDFScalar Z)
```

AST · строки 134–134

```
134 Возвращает MakeDFVector3(float3(XY.High, Z.High), float3(XY.Low, Z.Low))
```

<a id="sym-919473"></a>

## MakeDFVector

Shaders/Private/DoubleFloat.ush, строка 154 · function

```
FDFVector4 MakeDFVector(FDFScalar X,FDFScalar Y,FDFScalar Z,FDFScalar W)
```

AST · строки 154–154

```
154 Возвращает MakeDFVector4(float4( X.High, Y.High, Z.High, W.High), float4( X.Low, Y.Low, Z.Low, W.Low))
```

<a id="sym-919474"></a>

## MakeDFVector

Shaders/Private/DoubleFloat.ush, строка 155 · function

```
FDFVector4 MakeDFVector(FDFScalar X,FDFScalar Y,FDFVector2 ZW)
```

AST · строки 155–155

```
155 Возвращает MakeDFVector4(float4( X.High, Y.High, ZW.High), float4( X.Low, Y.Low, ZW.Low))
```

<a id="sym-919475"></a>

## MakeDFVector

Shaders/Private/DoubleFloat.ush, строка 156 · function

```
FDFVector4 MakeDFVector(FDFScalar X,FDFVector2 YZ,FDFScalar W)
```

AST · строки 156–156

```
156 Возвращает MakeDFVector4(float4( X.High, YZ.High, W.High), float4( X.Low, YZ.Low, W.Low))
```

<a id="sym-919476"></a>

## MakeDFVector

Shaders/Private/DoubleFloat.ush, строка 157 · function

```
FDFVector4 MakeDFVector(FDFVector2 XY,FDFScalar Z,FDFScalar W)
```

AST · строки 157–157

```
157 Возвращает MakeDFVector4(float4( XY.High, Z.High, W.High), float4( XY.Low, Z.Low, W.Low))
```

<a id="sym-919477"></a>

## MakeDFVector

Shaders/Private/DoubleFloat.ush, строка 158 · function

```
FDFVector4 MakeDFVector(FDFVector2 XY,FDFVector2 ZW)
```

AST · строки 158–158

```
158 Возвращает MakeDFVector4(float4( XY.High, ZW.High), float4( XY.Low, ZW.Low))
```

<a id="sym-919478"></a>

## MakeDFVector

Shaders/Private/DoubleFloat.ush, строка 159 · function

```
FDFVector4 MakeDFVector(FDFScalar X,FDFVector3 YZW)
```

AST · строки 159–159

```
159 Возвращает MakeDFVector4(float4( X.High, YZW.High), float4( X.Low, YZW.Low))
```

<a id="sym-919479"></a>

## MakeDFVector

Shaders/Private/DoubleFloat.ush, строка 160 · function

```
FDFVector4 MakeDFVector(FDFVector3 XYZ,FDFScalar W)
```

AST · строки 160–160

```
160 Возвращает MakeDFVector4(float4(XYZ.High, W.High), float4(XYZ.Low, W.Low))
```

<a id="sym-919480"></a>

## MakeDFVector

Shaders/Private/DoubleFloat.ush, строка 162 · function

```
FDFVector4 MakeDFVector(FDFVector3 In,float W)
```

AST · строки 162–162

```
162 Возвращает MakeDFVector4(float4(In.High, W), float4(In.Low, 0))
```

<a id="sym-919481"></a>

## DFGetXYZ

Shaders/Private/DoubleFloat.ush, строка 170 · function

```
FDFVector3 DFGetXYZ(FDFVector4 V)
```

Возвращает результат MakeDFVector3 с аргументами V.High.xyz, V.Low.xyz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает MakeDFVector3(V.High.xyz, V.Low.xyz)
```

<a id="sym-919482"></a>

## DFSwizzle

Shaders/Private/DoubleFloat.ush, строка 177 · function

```
FDFScalar DFSwizzle(FDFScalar V,int C0)
```

AST · строки 177–177

```
177 Возвращает V
```

<a id="sym-919483"></a>

## DFSwizzle

Shaders/Private/DoubleFloat.ush, строка 178 · function

```
FDFScalar DFSwizzle(FDFVector2 V,int C0)
```

Возвращает результат DFGetComponent с аргументами V, C0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–178

```
178 Возвращает DFGetComponent(V, C0)
```

<a id="sym-919484"></a>

## DFSwizzle

Shaders/Private/DoubleFloat.ush, строка 179 · function

```
FDFScalar DFSwizzle(FDFVector3 V,int C0)
```

Возвращает результат DFGetComponent с аргументами V, C0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–179

```
179 Возвращает DFGetComponent(V, C0)
```

<a id="sym-919485"></a>

## DFSwizzle

Shaders/Private/DoubleFloat.ush, строка 180 · function

```
FDFScalar DFSwizzle(FDFVector4 V,int C0)
```

Возвращает результат DFGetComponent с аргументами V, C0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает DFGetComponent(V, C0)
```

<a id="sym-919486"></a>

## DFSwizzle

Shaders/Private/DoubleFloat.ush, строка 182 · function

```
FDFVector2 DFSwizzle(FDFScalar V,int C0,int C1)
```

Возвращает результат MakeDFVector с аргументами V, V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает MakeDFVector(V, V)
```

<a id="sym-919487"></a>

## DFSwizzle

Shaders/Private/DoubleFloat.ush, строка 183 · function

```
FDFVector2 DFSwizzle(FDFVector2 V,int C0,int C1)
```

AST · строки 183–183

```
183 Возвращает MakeDFVector(DFGetComponent(V, C0), DFGetComponent(V, C1))
```

<a id="sym-919488"></a>

## DFSwizzle

Shaders/Private/DoubleFloat.ush, строка 184 · function

```
FDFVector2 DFSwizzle(FDFVector3 V,int C0,int C1)
```

AST · строки 184–184

```
184 Возвращает MakeDFVector(DFGetComponent(V, C0), DFGetComponent(V, C1))
```

<a id="sym-919489"></a>

## DFSwizzle

Shaders/Private/DoubleFloat.ush, строка 185 · function

```
FDFVector2 DFSwizzle(FDFVector4 V,int C0,int C1)
```

AST · строки 185–185

```
185 Возвращает MakeDFVector(DFGetComponent(V, C0), DFGetComponent(V, C1))
```

<a id="sym-919490"></a>

## DFSwizzle

Shaders/Private/DoubleFloat.ush, строка 187 · function

```
FDFVector3 DFSwizzle(FDFScalar V,int C0,int C1,int C2)
```

Возвращает результат MakeDFVector с аргументами V, V, V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–187

```
187 Возвращает MakeDFVector(V, V, V)
```

<a id="sym-919491"></a>

## DFSwizzle

Shaders/Private/DoubleFloat.ush, строка 188 · function

```
FDFVector3 DFSwizzle(FDFVector2 V,int C0,int C1,int C2)
```

AST · строки 188–188

```
188 Возвращает MakeDFVector(DFGetComponent(V, C0), DFGetComponent(V, C1), DFGetComponent(V, C2))
```

<a id="sym-919492"></a>

## DFSwizzle

Shaders/Private/DoubleFloat.ush, строка 189 · function

```
FDFVector3 DFSwizzle(FDFVector3 V,int C0,int C1,int C2)
```

AST · строки 189–189

```
189 Возвращает MakeDFVector(DFGetComponent(V, C0), DFGetComponent(V, C1), DFGetComponent(V, C2))
```

<a id="sym-919493"></a>

## DFSwizzle

Shaders/Private/DoubleFloat.ush, строка 190 · function

```
FDFVector3 DFSwizzle(FDFVector4 V,int C0,int C1,int C2)
```

AST · строки 190–190

```
190 Возвращает MakeDFVector(DFGetComponent(V, C0), DFGetComponent(V, C1), DFGetComponent(V, C2))
```

<a id="sym-919494"></a>

## DFSwizzle

Shaders/Private/DoubleFloat.ush, строка 192 · function

```
FDFVector4 DFSwizzle(FDFScalar V,int C0,int C1,int C2,int C3)
```

Возвращает результат MakeDFVector с аргументами V, V, V, V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–192

```
192 Возвращает MakeDFVector(V, V, V, V)
```

<a id="sym-919495"></a>

## DFSwizzle

Shaders/Private/DoubleFloat.ush, строка 193 · function

```
FDFVector4 DFSwizzle(FDFVector2 V,int C0,int C1,int C2,int C3)
```

AST · строки 193–193

```
193 Возвращает MakeDFVector(DFGetComponent(V, C0), DFGetComponent(V, C1), DFGetComponent(V, C2), DFGetComponent(V, C3))
```

<a id="sym-919496"></a>

## DFSwizzle

Shaders/Private/DoubleFloat.ush, строка 194 · function

```
FDFVector4 DFSwizzle(FDFVector3 V,int C0,int C1,int C2,int C3)
```

AST · строки 194–194

```
194 Возвращает MakeDFVector(DFGetComponent(V, C0), DFGetComponent(V, C1), DFGetComponent(V, C2), DFGetComponent(V, C3))
```

<a id="sym-919497"></a>

## DFSwizzle

Shaders/Private/DoubleFloat.ush, строка 195 · function

```
FDFVector4 DFSwizzle(FDFVector4 V,int C0,int C1,int C2,int C3)
```

AST · строки 195–195

```
195 Возвращает MakeDFVector(DFGetComponent(V, C0), DFGetComponent(V, C1), DFGetComponent(V, C2), DFGetComponent(V, C3))
```

<a id="sym-919498"></a>

## DFDistance

Shaders/Private/DoubleFloat.ush, строка 198 · function

```
FDFScalar DFDistance(FDFScalar A,FDFScalar B)
```

AST · строки 198–198

```
198 Возвращает DFAbs(DFSubtract(A, B))
```

<a id="sym-919499"></a>

## DFDistance

Shaders/Private/DoubleFloat.ush, строка 199 · function

```
FDFScalar DFDistance(FDFVector2 A,FDFVector2 B)
```

AST · строки 199–199

```
199 Возвращает DFLength(DFSubtract(A, B))
```

<a id="sym-919500"></a>

## DFDistance

Shaders/Private/DoubleFloat.ush, строка 200 · function

```
FDFScalar DFDistance(FDFVector3 A,FDFVector3 B)
```

AST · строки 200–200

```
200 Возвращает DFLength(DFSubtract(A, B))
```

<a id="sym-919501"></a>

## DFDistance

Shaders/Private/DoubleFloat.ush, строка 201 · function

```
FDFScalar DFDistance(FDFVector4 A,FDFVector4 B)
```

AST · строки 201–201

```
201 Возвращает DFLength(DFSubtract(A, B))
```

<a id="sym-919502"></a>

## Make4x3Matrix

Shaders/Private/DoubleFloat.ush, строка 212 · function

```
float4x4 Make4x3Matrix(float4x4 M)
```

AST · строки 212–221

```
215 Объявляет — float4x4 Result;
216 Записывает в Result[0] значение float4(M[0].xyz, 0.0f)
217 Записывает в Result[1] значение float4(M[1].xyz, 0.0f)
218 Записывает в Result[2] значение float4(M[2].xyz, 0.0f)
219 Записывает в Result[3] значение float4(M[3].xyz, 1.0f)
220 Возвращает Result
```

<a id="sym-919503"></a>

## MakeTranslationMatrix

Shaders/Private/DoubleFloat.ush, строка 223 · function

```
float4x4 MakeTranslationMatrix(float3 Offset)
```

AST · строки 223–231

```
225 Объявляет — float4x4 Result;
226 Записывает в Result[0] значение float4(1.0f, 0.0f, 0.0f, 0.0f)
227 Записывает в Result[1] значение float4(0.0f, 1.0f, 0.0f, 0.0f)
228 Записывает в Result[2] значение float4(0.0f, 0.0f, 1.0f, 0.0f)
229 Записывает в Result[3] значение float4(Offset, 1.0f)
230 Возвращает Result
```

<a id="sym-919504"></a>

## MakeDFMatrix4x3

Shaders/Private/DoubleFloat.ush, строка 233 · function

```
FDFMatrix MakeDFMatrix4x3(float3 PostTranslation,float4x4 InMatrix)
```

AST · строки 233–239

```
235 Объявляет — FDFMatrix Result;
236 Записывает в Result.PostTranslation значение PostTranslation
237 Записывает в Result.M значение Make4x3Matrix(InMatrix)
238 Возвращает Result
```

<a id="sym-919505"></a>

## MakeDFMatrix

Shaders/Private/DoubleFloat.ush, строка 241 · function

```
FDFMatrix MakeDFMatrix(float3 PostTranslation,float4x4 InMatrix)
```

AST · строки 241–247

```
243 Объявляет — FDFMatrix Result;
244 Записывает в Result.PostTranslation значение PostTranslation
245 Записывает в Result.M значение InMatrix
246 Возвращает Result
```

<a id="sym-919506"></a>

## DFGetOrigin

Shaders/Private/DoubleFloat.ush, строка 249 · function

```
FDFVector3 DFGetOrigin(FDFMatrix InMatrix)
```

AST · строки 249–258

```
251 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
252   Возвращает DFPromote(InMatrix.PostTranslation + InMatrix.M[3].xyz)
253   Ветка препроцессора — #elif UE_DF_NO_FAST_MATH
254     Возвращает DFTwoSum(InMatrix.PostTranslation, InMatrix.M[3].xyz)
255     Ветка препроцессора — #else
256       Возвращает DFFastTwoSum(InMatrix.PostTranslation, InMatrix.M[3].xyz)
```

<a id="sym-919507"></a>

## MakeDFInverseMatrix

Shaders/Private/DoubleFloat.ush, строка 270 · function

```
FDFInverseMatrix MakeDFInverseMatrix(float3 PreTranslation,float4x4 InMatrix)
```

AST · строки 270–279

```
272 Объявляет — FDFInverseMatrix Result;
273 Записывает в Result.PreTranslation значение PreTranslation
274 Записывает в Result.M значение InMatrix
275 Ветка препроцессора — #if !COMPILER_SUPPORTS_HLSL2021
276   Записывает в Result.Dummy значение 0
278 Возвращает Result
```

<a id="sym-919508"></a>

## MakeDFInverseMatrix4x3

Shaders/Private/DoubleFloat.ush, строка 281 · function

```
FDFInverseMatrix MakeDFInverseMatrix4x3(float3 PreTranslation,float4x4 InMatrix)
```

AST · строки 281–290

```
283 Объявляет — FDFInverseMatrix Result;
284 Записывает в Result.PreTranslation значение PreTranslation
285 Записывает в Result.M значение Make4x3Matrix(InMatrix)
286 Ветка препроцессора — #if !COMPILER_SUPPORTS_HLSL2021
287   Записывает в Result.Dummy значение 0
289 Возвращает Result
```

<a id="sym-919509"></a>

## DFMultiply

Shaders/Private/DoubleFloat.ush, строка 292 · function

```
FDFVector3 DFMultiply(float3 Vector,FDFMatrix InMatrix)
```

AST · строки 292–298

```
294 Объявляет — float4 Result = mul(float4(Vector, 1), InMatrix.M);
295 Обновляет Result операцией /= с Result.w
296 Объявляет — FDFVector3 V = DFTwoSum(InMatrix.PostTranslation, Result.xyz);
297 Возвращает V
```

<a id="sym-919510"></a>

## DFMultiplyAffine

Shaders/Private/DoubleFloat.ush, строка 302 · function

```
FDFVector3 DFMultiplyAffine(float3 Vector,FDFMatrix InMatrix)
```

AST · строки 302–307

```
304 Объявляет — float4 Result = mul(float4(Vector, 1), InMatrix.M);
305 Объявляет — FDFVector3 V = DFTwoSum(InMatrix.PostTranslation, Result.xyz);
306 Возвращает V
```

<a id="sym-919511"></a>

## DFMultiply

Shaders/Private/DoubleFloat.ush, строка 309 · function

```
FDFVector4 DFMultiply(float4 Vector,FDFMatrix InMatrix)
```

AST · строки 309–314

```
311 Объявляет — float4 Result = mul(Vector, InMatrix.M);
312 Объявляет — FDFVector4 V = DFTwoSum(float4(InMatrix.PostTranslation, 0), Result);
313 Возвращает V
```

<a id="sym-919512"></a>

## DFMultiplyDemote

Shaders/Private/DoubleFloat.ush, строка 316 · function

```
float3 DFMultiplyDemote(FDFVector3 Vector,FDFInverseMatrix InMatrix)
```

AST · строки 316–322

```
318 Объявляет — float3 V = DFFastSubtractDemote(Vector, InMatrix.PreTranslation);
319 Объявляет — float4 Result = mul(float4(V, 1), InMatrix.M);
320 Обновляет Result операцией /= с Result.w
321 Возвращает Result.xyz
```

<a id="sym-919513"></a>

## DFFastMultiplyDemote

Shaders/Private/DoubleFloat.ush, строка 324 · function

```
float3 DFFastMultiplyDemote(FDFVector3 Vector,FDFInverseMatrix InMatrix)
```

AST · строки 324–330

```
326 Объявляет — float3 V = DFFastLocalSubtractDemote(Vector, InMatrix.PreTranslation);
327 Объявляет — float4 Result = mul(float4(V, 1), InMatrix.M);
328 Обновляет Result операцией /= с Result.w
329 Возвращает Result.xyz
```

<a id="sym-919514"></a>

## DFMultiplyAffineDemote

Shaders/Private/DoubleFloat.ush, строка 334 · function

```
float3 DFMultiplyAffineDemote(FDFVector3 Vector,FDFInverseMatrix InMatrix)
```

AST · строки 334–339

```
336 Объявляет — float3 V = DFFastSubtractDemote(Vector, InMatrix.PreTranslation);
337 Объявляет — float4 Result = mul(float4(V, 1), InMatrix.M);
338 Возвращает Result.xyz
```

<a id="sym-919515"></a>

## DFFastMultiplyAffineDemote

Shaders/Private/DoubleFloat.ush, строка 343 · function

```
float3 DFFastMultiplyAffineDemote(FDFVector3 Vector,FDFInverseMatrix InMatrix)
```

AST · строки 343–348

```
345 Объявляет — float3 V = DFFastLocalSubtractDemote(Vector, InMatrix.PreTranslation);
346 Объявляет — float4 Result = mul(float4(V, 1), InMatrix.M);
347 Возвращает Result.xyz
```

<a id="sym-919516"></a>

## DFMultiplyDemote

Shaders/Private/DoubleFloat.ush, строка 350 · function

```
float4 DFMultiplyDemote(FDFVector4 Vector,FDFInverseMatrix InMatrix)
```

AST · строки 350–354

```
352 Объявляет — float4 V = DFFastSubtractDemote(Vector, float4(InMatrix.PreTranslation, 0));
353 Возвращает mul(V, InMatrix.M)
```

<a id="sym-919517"></a>

## DFFastMultiplyDemote

Shaders/Private/DoubleFloat.ush, строка 356 · function

```
float4 DFFastMultiplyDemote(FDFVector4 Vector,FDFInverseMatrix InMatrix)
```

AST · строки 356–360

```
358 Объявляет — float4 V = DFFastLocalSubtractDemote(Vector, float4(InMatrix.PreTranslation, 0));
359 Возвращает mul(V, InMatrix.M)
```

<a id="sym-919518"></a>

## DFMultiply

Shaders/Private/DoubleFloat.ush, строка 362 · function

```
FDFInverseMatrix DFMultiply(FDFInverseMatrix Lhs,float4x4 Rhs)
```

AST · строки 362–367

```
364 Объявляет — float4x4 M = mul(Lhs.M, Rhs);
365 Объявляет — float3 PreTranslation = Lhs.PreTranslation;
366 Возвращает MakeDFInverseMatrix(PreTranslation, M)
```

<a id="sym-919519"></a>

## DFMultiply

Shaders/Private/DoubleFloat.ush, строка 368 · function

```
FDFMatrix DFMultiply(float4x4 Lhs,FDFMatrix Rhs)
```

AST · строки 368–373

```
370 Объявляет — float4x4 M = mul(Lhs, Rhs.M);
371 Объявляет — float3 PostTranslation = Rhs.PostTranslation;
372 Возвращает MakeDFMatrix(PostTranslation, M)
```

<a id="sym-919520"></a>

## MultiplyAffineTranslation

Shaders/Private/DoubleFloat.ush, строка 377 · function

```
float4x4 MultiplyAffineTranslation(float4x4 M,float3 Translation)
```

AST · строки 377–383

```
379 Объявляет — float4x4 Result = M;
381 Обновляет Result[3].xyz операцией += с Translation
382 Возвращает Result
```

<a id="sym-919521"></a>

## MultiplyTranslation

Shaders/Private/DoubleFloat.ush, строка 385 · function

```
float4x4 MultiplyTranslation(float4x4 M,float3 Translation)
```

AST · строки 385–388

```
387 Возвращает mul(M, MakeTranslationMatrix(Translation))
```

<a id="sym-919522"></a>

## MultiplyTranslation

Shaders/Private/DoubleFloat.ush, строка 390 · function

```
float4x4 MultiplyTranslation(float3 Translation,float4x4 M)
```

AST · строки 390–393

```
392 Возвращает mul(MakeTranslationMatrix(Translation), M)
```

<a id="sym-919523"></a>

## DFMultiplyTranslationDemote

Shaders/Private/DoubleFloat.ush, строка 396 · function

```
float4x4 DFMultiplyTranslationDemote(FDFMatrix Lhs,FDFVector3 Rhs)
```

AST · строки 396–401

```
398 Объявляет — float3 Translation = DFFastAddDemote(Lhs.PostTranslation, Rhs);
399 Объявляет — float4x4 Result = MultiplyTranslation(Lhs.M, Translation);
400 Возвращает Result
```

<a id="sym-919524"></a>

## DFMultiplyAffineTranslationDemote

Shaders/Private/DoubleFloat.ush, строка 404 · function

```
float4x4 DFMultiplyAffineTranslationDemote(FDFMatrix Lhs,FDFVector3 Rhs)
```

AST · строки 404–409

```
406 Объявляет — float3 Translation = DFFastAddDemote(Lhs.PostTranslation, Rhs);
407 Объявляет — float4x4 Result = MultiplyAffineTranslation(Lhs.M, Translation);
408 Возвращает Result
```

<a id="sym-919525"></a>

## DFFastMultiplyTranslationDemote

Shaders/Private/DoubleFloat.ush, строка 413 · function

```
float4x4 DFFastMultiplyTranslationDemote(FDFMatrix Lhs,FDFVector3 Rhs)
```

AST · строки 413–422

```
415 Ветка препроцессора — #if UE_DF_NO_FAST_MATH
416   Возвращает DFMultiplyTranslationDemote(Lhs, Rhs)
417   Ветка препроцессора — #else
418     Объявляет — float3 Translation = DFFastLocalSubtractDemote(Lhs.PostTranslation, DFNegate(Rhs));
419     Объявляет — float4x4 Result = MultiplyTranslation(Lhs.M, Translation);
420     Возвращает Result
```

<a id="sym-919526"></a>

## DFFastMultiplyAffineTranslationDemote

Shaders/Private/DoubleFloat.ush, строка 426 · function

```
float4x4 DFFastMultiplyAffineTranslationDemote(FDFMatrix Lhs,FDFVector3 Rhs)
```

AST · строки 426–435

```
428 Ветка препроцессора — #if UE_DF_NO_FAST_MATH
429   Возвращает DFMultiplyAffineTranslationDemote(Lhs, Rhs)
430   Ветка препроцессора — #else
431     Объявляет — float3 Translation = DFFastLocalSubtractDemote(Lhs.PostTranslation, DFNegate(Rhs));
432     Объявляет — float4x4 Result = MultiplyAffineTranslation(Lhs.M, Translation);
433     Возвращает Result
```

<a id="sym-919527"></a>

## DFMultiplyTranslationDemote

Shaders/Private/DoubleFloat.ush, строка 437 · function

```
float4x4 DFMultiplyTranslationDemote(FDFMatrix Lhs,float3 Rhs)
```

AST · строки 437–442

```
439 Объявляет — float3 Translation = INVARIANT_ADD(Lhs.PostTranslation, Rhs);
440 Объявляет — float4x4 Result = MultiplyTranslation(Lhs.M, Translation);
441 Возвращает Result
```

<a id="sym-919528"></a>

## DFMultiplyAffineTranslationDemote

Shaders/Private/DoubleFloat.ush, строка 443 · function

```
float4x4 DFMultiplyAffineTranslationDemote(FDFMatrix Lhs,float3 Rhs)
```

AST · строки 443–448

```
445 Объявляет — float3 Translation = INVARIANT_ADD(Lhs.PostTranslation, Rhs);
446 Объявляет — float4x4 Result = MultiplyAffineTranslation(Lhs.M, Translation);
447 Возвращает Result
```

<a id="sym-919529"></a>

## DFMultiplyTranslation

Shaders/Private/DoubleFloat.ush, строка 450 · function

```
FDFMatrix DFMultiplyTranslation(FDFMatrix Lhs,float3 Rhs)
```

AST · строки 450–461

```
452 Объявляет — FDFVector3 Translation = DFTwoSum(Lhs.PostTranslation, Rhs);
454 Объявляет — float3 PostTranslation = Translation.High;
455 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
456   Объявляет — float4x4 M = Lhs.M;
457   Ветка препроцессора — #else
458     Объявляет — float4x4 M = MultiplyTranslation(Lhs.M, Translation.Low);
460 Возвращает MakeDFMatrix(PostTranslation, M)
```

<a id="sym-919530"></a>

## DFMultiplyAffineTranslation

Shaders/Private/DoubleFloat.ush, строка 464 · function

```
FDFMatrix DFMultiplyAffineTranslation(FDFMatrix Lhs,float3 Rhs)
```

AST · строки 464–475

```
466 Объявляет — FDFVector3 Translation = DFTwoSum(Lhs.PostTranslation, Rhs);
468 Объявляет — float3 PostTranslation = Translation.High;
469 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
470   Объявляет — float4x4 M = Lhs.M;
471   Ветка препроцессора — #else
472     Объявляет — float4x4 M = MultiplyAffineTranslation(Lhs.M, Translation.Low);
474 Возвращает MakeDFMatrix(PostTranslation, M)
```

<a id="sym-919531"></a>

## DFMultiplyTranslation

Shaders/Private/DoubleFloat.ush, строка 476 · function

```
FDFMatrix DFMultiplyTranslation(float4x4 Lhs,FDFVector3 Rhs)
```

AST · строки 476–487

```
478 Объявляет — FDFVector3 Translation = Rhs;
480 Объявляет — float3 PostTranslation = Translation.High;
481 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
482   Объявляет — float4x4 M = Lhs;
483   Ветка препроцессора — #else
484     Объявляет — float4x4 M = MultiplyTranslation(Lhs, Translation.Low);
486 Возвращает MakeDFMatrix(PostTranslation, M)
```

<a id="sym-919532"></a>

## DFMultiplyAffineTranslation

Shaders/Private/DoubleFloat.ush, строка 488 · function

```
FDFMatrix DFMultiplyAffineTranslation(float4x4 Lhs,FDFVector3 Rhs)
```

AST · строки 488–499

```
490 Объявляет — FDFVector3 Translation = Rhs;
492 Объявляет — float3 PostTranslation = Translation.High;
493 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
494   Объявляет — float4x4 M = Lhs;
495   Ветка препроцессора — #else
496     Объявляет — float4x4 M = MultiplyAffineTranslation(Lhs, Translation.Low);
498 Возвращает MakeDFMatrix(PostTranslation, M)
```

<a id="sym-919533"></a>

## DFMultiplyTranslation

Shaders/Private/DoubleFloat.ush, строка 502 · function

```
FDFInverseMatrix DFMultiplyTranslation(FDFVector3 Lhs,FDFInverseMatrix Rhs)
```

AST · строки 502–513

```
504 Объявляет — FDFVector3 Translation = DFFastAdd(Lhs, -Rhs.PreTranslation);
506 Объявляет — float3 PreTranslation = -Translation.High;
507 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
508   Объявляет — float4x4 M = Rhs.M;
509   Ветка препроцессора — #else
510     Объявляет — float4x4 M = MultiplyTranslation(Translation.Low, Rhs.M);
512 Возвращает MakeDFInverseMatrix(PreTranslation, M)
```

<a id="sym-919534"></a>

## DFMultiplyTranslationAffine

Shaders/Private/DoubleFloat.ush, строка 514 · function

```
FDFInverseMatrix DFMultiplyTranslationAffine(FDFVector3 Lhs,FDFInverseMatrix Rhs)
```

Возвращает результат DFMultiplyTranslation с аргументами Lhs, Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 514–517

```
516 Возвращает DFMultiplyTranslation(Lhs, Rhs)
```

<a id="sym-919535"></a>

## DFMultiplyTranslationDemote

Shaders/Private/DoubleFloat.ush, строка 519 · function

```
float4x4 DFMultiplyTranslationDemote(FDFVector3 Lhs,FDFInverseMatrix Rhs)
```

AST · строки 519–524

```
521 Объявляет — float3 Translation = DFFastAddDemote(Lhs, -Rhs.PreTranslation);
522 Объявляет — float4x4 Result = MultiplyTranslation(Translation, Rhs.M);
523 Возвращает Result
```

<a id="sym-919536"></a>

## DFMultiplyTranslationAffineDemote

Shaders/Private/DoubleFloat.ush, строка 525 · function

```
float4x4 DFMultiplyTranslationAffineDemote(FDFVector3 Lhs,FDFInverseMatrix Rhs)
```

Возвращает результат DFMultiplyTranslationDemote с аргументами Lhs, Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 525–528

```
527 Возвращает DFMultiplyTranslationDemote(Lhs, Rhs)
```

<a id="sym-919537"></a>

## DFFastMultiplyTranslationDemote

Shaders/Private/DoubleFloat.ush, строка 533 · function

```
float4x4 DFFastMultiplyTranslationDemote(FDFVector3 Lhs,FDFInverseMatrix Rhs)
```

AST · строки 533–542

```
535 Ветка препроцессора — #if UE_DF_NO_FAST_MATH
536   Возвращает DFMultiplyTranslationDemote(Lhs, Rhs)
537   Ветка препроцессора — #else
538     Объявляет — float3 Translation = DFFastLocalSubtractDemote(Lhs, Rhs.PreTranslation);
539     Объявляет — float4x4 Result = MultiplyTranslation(Translation, Rhs.M);
540     Возвращает Result
```

<a id="sym-919538"></a>

## DFFastMultiplyTranslationAffineDemote

Shaders/Private/DoubleFloat.ush, строка 543 · function

```
float4x4 DFFastMultiplyTranslationAffineDemote(FDFVector3 Lhs,FDFInverseMatrix Rhs)
```

Возвращает результат DFFastMultiplyTranslationDemote с аргументами Lhs, Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 543–546

```
545 Возвращает DFFastMultiplyTranslationDemote(Lhs, Rhs)
```

<a id="sym-919539"></a>

## DFMultiplyTranslation

Shaders/Private/DoubleFloat.ush, строка 548 · function

```
FDFInverseMatrix DFMultiplyTranslation(float3 Lhs,FDFInverseMatrix Rhs)
```

AST · строки 548–559

```
550 Объявляет — FDFVector3 Translation = DFTwoSum(Lhs, -Rhs.PreTranslation);
552 Объявляет — float3 PreTranslation = -Translation.High;
553 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
554   Объявляет — float4x4 M = Rhs.M;
555   Ветка препроцессора — #else
556     Объявляет — float4x4 M = MultiplyTranslation(Translation.Low, Rhs.M);
558 Возвращает MakeDFInverseMatrix(PreTranslation, M)
```

<a id="sym-919540"></a>

## DFMultiplyTranslationAffine

Shaders/Private/DoubleFloat.ush, строка 560 · function

```
FDFInverseMatrix DFMultiplyTranslationAffine(float3 Lhs,FDFInverseMatrix Rhs)
```

Возвращает результат DFMultiplyTranslation с аргументами Lhs, Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 560–563

```
562 Возвращает DFMultiplyTranslation(Lhs, Rhs)
```

<a id="sym-919541"></a>

## DFMultiplyTranslation

Shaders/Private/DoubleFloat.ush, строка 565 · function

```
FDFInverseMatrix DFMultiplyTranslation(FDFVector3 Lhs,float4x4 Rhs)
```

AST · строки 565–574

```
567 Объявляет — float3 PreTranslation = -Lhs.High;
568 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
569   Объявляет — float4x4 M = Rhs;
570   Ветка препроцессора — #else
571     Объявляет — float4x4 M = MultiplyTranslation(Lhs.Low, Rhs);
573 Возвращает MakeDFInverseMatrix(PreTranslation, M)
```

<a id="sym-919542"></a>

## DFMultiplyTranslationAffine

Shaders/Private/DoubleFloat.ush, строка 575 · function

```
FDFInverseMatrix DFMultiplyTranslationAffine(FDFVector3 Lhs,float4x4 Rhs)
```

Возвращает результат DFMultiplyTranslation с аргументами Lhs, Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 575–578

```
577 Возвращает DFMultiplyTranslation(Lhs, Rhs)
```

<a id="sym-919543"></a>

## DFToFloat3x3

Shaders/Private/DoubleFloat.ush, строка 580 · function

```
float3x3 DFToFloat3x3(FDFMatrix Value)
```

AST · строки 580–583

```
582 Возвращает (float3x3)Value.M
```

<a id="sym-919544"></a>

## DFToFloat3x3

Shaders/Private/DoubleFloat.ush, строка 585 · function

```
float3x3 DFToFloat3x3(FDFInverseMatrix Value)
```

AST · строки 585–588

```
587 Возвращает (float3x3)Value.M
```

<a id="sym-919545"></a>

## DFMultiplyVector

Shaders/Private/DoubleFloat.ush, строка 590 · function

```
float3 DFMultiplyVector(float3 Vector,FDFMatrix InMatrix)
```

AST · строки 590–593

```
592 Возвращает mul(Vector, (float3x3)InMatrix.M)
```

<a id="sym-919546"></a>

## DFMultiplyVector

Shaders/Private/DoubleFloat.ush, строка 595 · function

```
float3 DFMultiplyVector(float3 Vector,FDFInverseMatrix InMatrix)
```

AST · строки 595–598

```
597 Возвращает mul(Vector, (float3x3)InMatrix.M)
```

<a id="sym-919547"></a>

## DFPromote

Shaders/Private/DoubleFloat.ush, строка 600 · function

```
FDFMatrix DFPromote(FDFMatrix Value)
```

AST · строки 600–600

```
600 Возвращает Value
```

<a id="sym-919548"></a>

## DFPromoteInverse

Shaders/Private/DoubleFloat.ush, строка 601 · function

```
FDFInverseMatrix DFPromoteInverse(FDFInverseMatrix Value)
```

AST · строки 601–601

```
601 Возвращает Value
```

<a id="sym-919549"></a>

## DFPromote

Shaders/Private/DoubleFloat.ush, строка 602 · function

```
FDFMatrix DFPromote(float4x4 Value)
```

AST · строки 602–602

```
602 Возвращает MakeDFMatrix((float3)0, Value)
```

<a id="sym-919550"></a>

## DFPromoteInverse

Shaders/Private/DoubleFloat.ush, строка 603 · function

```
FDFInverseMatrix DFPromoteInverse(float4x4 Value)
```

AST · строки 603–603

```
603 Возвращает MakeDFInverseMatrix((float3)0, Value)
```

<a id="sym-919551"></a>

## DFDemote

Shaders/Private/DoubleFloat.ush, строка 605 · function

```
float4x4 DFDemote(FDFMatrix V)
```

Возвращает результат MultiplyTranslation с аргументами V.M, V.PostTranslation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 605–608

```
607 Возвращает MultiplyTranslation(V.M, V.PostTranslation)
```

<a id="sym-919552"></a>

## DFDemoteAffine

Shaders/Private/DoubleFloat.ush, строка 612 · function

```
float4x4 DFDemoteAffine(FDFMatrix V)
```

Возвращает результат MultiplyAffineTranslation с аргументами V.M, V.PostTranslation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 612–615

```
614 Возвращает MultiplyAffineTranslation(V.M, V.PostTranslation)
```

<a id="sym-919553"></a>

## DFDemote

Shaders/Private/DoubleFloat.ush, строка 617 · function

```
float4x4 DFDemote(float4x4 V)
```

AST · строки 617–620

```
619 Возвращает V
```

<a id="sym-919554"></a>

## DFDemote

Shaders/Private/DoubleFloat.ush, строка 622 · function

```
float4x4 DFDemote(FDFInverseMatrix V)
```

Возвращает результат MultiplyTranslation с аргументами -V.PreTranslation, V.M. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 622–625

```
624 Возвращает MultiplyTranslation(-V.PreTranslation, V.M)
```

<a id="sym-919555"></a>

## DFTransformLocalToTranslatedWorld

Shaders/Private/DoubleFloat.ush, строка 627 · function

```
float4 DFTransformLocalToTranslatedWorld(float3 LocalPosition,FDFMatrix LocalToWorld,FDFVector3 PreViewTranslation)
```

AST · строки 627–639

```
630 Объявляет — float3 RotatedScaledPosition = FMA(LocalPosition.xxx, LocalToWorld.M[0].xyz, FMA(LocalPosition.yyy, LocalToWorld.M[1].xyz, LocalPosition.zzz * LocalToWorld.M[2].xyz));
632 Ветка препроцессора — #if UE_DF_NO_FAST_MATH
633   Объявляет — float3 TranslatedWorldPositionOrigin = DFAddDemote(DFGetOrigin(LocalToWorld), PreViewTranslation);
634   Ветка препроцессора — #else
635     Объявляет — float3 TranslatedWorldPositionOrigin = DFFastLocalSubtractDemote(LocalToWorld.PostTranslation, DFNegate(PreViewTranslation)) + LocalToWorld.M[3].xyz;
638 Возвращает float4(RotatedScaledPosition + TranslatedWorldPositionOrigin, 1.0f)
```

<a id="sym-919556"></a>

## DFFastToTranslatedWorld

Shaders/Private/DoubleFloat.ush, строка 642 · function

```
float3 DFFastToTranslatedWorld(FDFVector3 WorldPosition,FDFVector3 PreViewTranslation)
```

AST · строки 642–645

```
644 Возвращает DFFastLocalSubtractDemote(WorldPosition, DFNegate(PreViewTranslation))
```

<a id="sym-919557"></a>

## DFFastToTranslatedWorld

Shaders/Private/DoubleFloat.ush, строка 647 · function

```
float3 DFFastToTranslatedWorld(float3 WorldPosition,FDFVector3 PreViewTranslation)
```

AST · строки 647–650

```
649 Возвращает DFFastLocalSubtractDemote(WorldPosition, DFNegate(PreViewTranslation))
```

<a id="sym-919558"></a>

## DFFastToTranslatedWorld

Shaders/Private/DoubleFloat.ush, строка 653 · function

```
float4x4 DFFastToTranslatedWorld(FDFInverseMatrix WorldToLocal,FDFVector3 PreViewTranslation)
```

AST · строки 653–656

```
655 Возвращает DFFastMultiplyTranslationAffineDemote(DFNegate(PreViewTranslation), WorldToLocal)
```

<a id="sym-919559"></a>

## DFFastToTranslatedWorld

Shaders/Private/DoubleFloat.ush, строка 659 · function

```
float4x4 DFFastToTranslatedWorld(FDFMatrix LocalToWorld,FDFVector3 PreViewTranslation)
```

Возвращает результат DFFastMultiplyAffineTranslationDemote с аргументами LocalToWorld, PreViewTranslation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 659–662

```
661 Возвращает DFFastMultiplyAffineTranslationDemote(LocalToWorld, PreViewTranslation)
```

<a id="sym-919560"></a>

## DFMultiplyLHSAndFastTwoSum

Shaders/Private/DoubleFloat.ush, строка 664 · function

```
FDFVector3 DFMultiplyLHSAndFastTwoSum(float3 Lhs,float Factor,float3 Rhs)
```

AST · строки 664–669

```
666 Объявляет — const float3 S = INVARIANT_FMA(Lhs, Factor, Rhs);
667 Объявляет — const float3 E = INVARIANT_SUB(Rhs, INVARIANT_FMA(-Lhs, Factor, S));
668 Возвращает MakeDFVector3(S, E)
```

<a id="sym-919561"></a>

## WaveReadLaneAt

Shaders/Private/DoubleFloat.ush, строка 672 · function

```
FDFMatrix WaveReadLaneAt(FDFMatrix In,uint SrcIndex)
```

AST · строки 672–681

```
674 Объявляет — FDFMatrix Result;
675 Записывает в Result.M[0] значение WaveReadLaneAt(In.M[0], SrcIndex)
676 Записывает в Result.M[1] значение WaveReadLaneAt(In.M[1], SrcIndex)
677 Записывает в Result.M[2] значение WaveReadLaneAt(In.M[2], SrcIndex)
678 Записывает в Result.M[3] значение WaveReadLaneAt(In.M[3], SrcIndex)
679 Записывает в Result.PostTranslation значение WaveReadLaneAt(In.PostTranslation, SrcIndex)
680 Возвращает Result
```

<a id="sym-919562"></a>

## WaveReadLaneAt

Shaders/Private/DoubleFloat.ush, строка 683 · function

```
FDFInverseMatrix WaveReadLaneAt(FDFInverseMatrix In,uint SrcIndex)
```

AST · строки 683–692

```
685 Объявляет — FDFInverseMatrix Result;
686 Записывает в Result.M[0] значение WaveReadLaneAt(In.M[0], SrcIndex)
687 Записывает в Result.M[1] значение WaveReadLaneAt(In.M[1], SrcIndex)
688 Записывает в Result.M[2] значение WaveReadLaneAt(In.M[2], SrcIndex)
689 Записывает в Result.M[3] значение WaveReadLaneAt(In.M[3], SrcIndex)
690 Записывает в Result.PreTranslation значение WaveReadLaneAt(In.PreTranslation, SrcIndex)
691 Возвращает Result
```

<a id="sym-919563"></a>

## DFHashPCG

Shaders/Private/DoubleFloat.ush, строка 695 · function

```
uint4 DFHashPCG(FDFVector2 In)
```

AST · строки 695–699

```
697 Объявляет — int4 V1 = asint(float4(In.High.x, In.High.y, In.Low.x, In.Low.y));
698 Возвращает Rand4DPCG32(V1)
```

<a id="sym-919564"></a>

## DFHash_LCG

Shaders/Private/DoubleFloat.ush, строка 701 · function

```
uint DFHash_LCG(FDFVector2 In)
```

AST · строки 701–711

```
703 Объявляет — const uint M = 1664525u;
704 Объявляет — const uint A = 1013904223u;
705 Объявляет — uint V1 = asuint(In.High.x) + asuint(In.High.y) + asuint(In.Low.x) + asuint(In.Low.y);
707 Объявляет — uint V2 = V1 * M + A;
709 Объявляет — uint V3 = V2 * M + A;
710 Возвращает V3
```

<a id="sym-919565"></a>

## DFHashPCG

Shaders/Private/DoubleFloat.ush, строка 716 · function

```
uint3 DFHashPCG(FDFVector3 In)
```

AST · строки 716–725

```
718 Объявляет — int3 V1 = asint(In.High);
719 Объявляет — int3 V2 = asint(In.Low);
721 Объявляет — uint3 H1 = Rand3DPCG32(V1);
722 Объявляет — uint3 H2 = Rand3DPCG32(H1 + V2);
724 Возвращает H2
```

<a id="sym-919566"></a>

## DFHash_LCG

Shaders/Private/DoubleFloat.ush, строка 728 · function

```
uint DFHash_LCG(FDFVector3 In)
```

AST · строки 728–738

```
730 Объявляет — const uint M = 1664525u;
731 Объявляет — const uint A = 1013904223u;
732 Объявляет — uint V1 = asuint(In.High.x) + asuint(In.High.y) + asuint(In.High.z) + asuint(In.Low.x) + asuint(In.Low.y) + asuint(In.Low.z);
734 Объявляет — uint V2 = V1 * M + A;
736 Объявляет — uint V3 = V2 * M + A;
737 Возвращает V3
```

<a id="sym-919567"></a>

## DFHash_PCG

Shaders/Private/DoubleFloat.ush, строка 740 · function

```
uint4 DFHash_PCG(FDFVector4 In)
```

AST · строки 740–749

```
742 Объявляет — int4 V1 = asint(In.High);
743 Объявляет — int4 V2 = asint(In.Low);
745 Объявляет — uint4 H1 = Rand4DPCG32(V1);
746 Объявляет — uint4 H2 = Rand4DPCG32(H1 + V2);
748 Возвращает H2
```

<a id="sym-919568"></a>

## DFHash_LCG

Shaders/Private/DoubleFloat.ush, строка 751 · function

```
uint DFHash_LCG(FDFVector4 In)
```

AST · строки 751–761

```
753 Объявляет — const uint M = 1664525u;
754 Объявляет — const uint A = 1013904223u;
755 Объявляет — uint V1 = asuint(In.High.x) + asuint(In.High.y) + asuint(In.High.z) + asuint(In.High.w) + asuint(In.Low.x) + asuint(In.Low.y) + asuint(In.Low.z) + asuint(In.Low.w);
757 Объявляет — uint V2 = V1 * M + A;
759 Объявляет — uint V3 = V2 * M + A;
760 Возвращает V3
```

<a id="sym-919569"></a>

## DFConstructor

Shaders/Private/DoubleFloatOperations.ush, строка 5 · function

```
FDFType DFConstructor(FFloatType High,FFloatType Low)
```

AST · строки 5–11

```
7 Объявляет — FDFType Result;
8 Записывает в Result.High значение High
9 Записывает в Result.Low значение Low
10 Возвращает Result
```

<a id="sym-919570"></a>

## DFPromote

Shaders/Private/DoubleFloatOperations.ush, строка 13 · function

```
FDFType DFPromote(FDFType Value)
```

AST · строки 13–13

```
13 Возвращает Value
```

<a id="sym-919571"></a>

## DFPromote

Shaders/Private/DoubleFloatOperations.ush, строка 16 · function

```
FDFType DFPromote(FFloatType Value)
```

AST · строки 16–16

```
16 Возвращает DFConstructor(Value, (FFloatType)0)
```

<a id="sym-919572"></a>

## DFDemote

Shaders/Private/DoubleFloatOperations.ush, строка 20 · function

```
FFloatType DFDemote(FDFType Value)
```

AST · строки 20–20

```
20 Возвращает Value.High + Value.Low
```

<a id="sym-919573"></a>

## DFDemote

Shaders/Private/DoubleFloatOperations.ush, строка 22 · function

```
FFloatType DFDemote(FFloatType Value)
```

AST · строки 22–22

```
22 Возвращает Value
```

<a id="sym-919574"></a>

## DFNegate

Shaders/Private/DoubleFloatOperations.ush, строка 24 · function

```
FDFType DFNegate(FDFType Value)
```

Возвращает результат DFConstructor с аргументами -Value.High, -Value.Low. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает DFConstructor(-Value.High, -Value.Low)
```

<a id="sym-919575"></a>

## DFSign

Shaders/Private/DoubleFloatOperations.ush, строка 29 · function

```
FFloatType DFSign(FDFType Value)
```

AST · строки 29–32

```
31 Возвращает (FFloatType)sign(Value.High)
```

<a id="sym-919576"></a>

## DFAbs

Shaders/Private/DoubleFloatOperations.ush, строка 34 · function

```
FDFType DFAbs(FDFType Value)
```

AST · строки 34–38

```
36 Объявляет — const FFloatType Sign = DFSign(Value);
37 Возвращает DFConstructor(Sign * Value.High, Sign * Value.Low)
```

<a id="sym-919577"></a>

## DFTwoSum

Shaders/Private/DoubleFloatOperations.ush, строка 46 · function

```
FDFType DFTwoSum(FFloatType Lhs,FFloatType Rhs)
```

AST · строки 46–59

```
48 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
49   Возвращает DFPromote(Lhs + Rhs)
50   Ветка препроцессора — #else
51     Объявляет — const FFloatType S = INVARIANT_ADD(Lhs, Rhs);
52     Объявляет — const FFloatType V = INVARIANT_SUB(S, Lhs);
53     Объявляет — const FFloatType Q = INVARIANT_SUB(S, V);
54     Объявляет — const FFloatType R = INVARIANT_SUB(Lhs, Q);
55     Объявляет — const FFloatType T = INVARIANT_SUB(Rhs, V);
56     Объявляет — const FFloatType Y = INVARIANT_ADD(R, T);
57     Возвращает DFConstructor(S, Y)
```

<a id="sym-919578"></a>

## DFFastTwoSum

Shaders/Private/DoubleFloatOperations.ush, строка 65 · function

```
FDFType DFFastTwoSum(FFloatType Lhs,FFloatType Rhs)
```

AST · строки 65–75

```
67 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
68   Возвращает DFPromote(Lhs + Rhs)
69   Ветка препроцессора — #else
70     Объявляет — const FFloatType S = INVARIANT_ADD(Lhs, Rhs);
71     Объявляет — const FFloatType T = INVARIANT_SUB(S, Lhs);
72     Объявляет — const FFloatType E = INVARIANT_SUB(Rhs, T);
73     Возвращает DFConstructor(S, E)
```

<a id="sym-919579"></a>

## DFAdd

Shaders/Private/DoubleFloatOperations.ush, строка 78 · function

```
FDFType DFAdd(FFloatType Lhs,FFloatType Rhs)
```

Возвращает результат DFTwoSum с аргументами Lhs, Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает DFTwoSum(Lhs, Rhs)
```

<a id="sym-919580"></a>

## DFFastAdd

Shaders/Private/DoubleFloatOperations.ush, строка 79 · function

```
FDFType DFFastAdd(FFloatType Lhs,FFloatType Rhs)
```

Возвращает результат DFTwoSum с аргументами Lhs, Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает DFTwoSum(Lhs, Rhs)
```

<a id="sym-919581"></a>

## DFAdd

Shaders/Private/DoubleFloatOperations.ush, строка 82 · function

```
FDFType DFAdd(FDFType Lhs,FDFType Rhs)
```

AST · строки 82–97

```
84 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
85   Возвращает DFPromote(Lhs.High + Rhs.High)
86   Ветка препроцессора — #else
88     Объявляет — FDFType S = DFTwoSum(Lhs.High, Rhs.High);
89     Объявляет — const FDFType T = DFTwoSum(Lhs.Low, Rhs.Low);
91     Обновляет S.Low операцией += с T.High
92     Записывает в S значение DFFastTwoSum(S.High, S.Low)
93     Обновляет S.Low операцией += с T.Low
94     Записывает в S значение DFFastTwoSum(S.High, S.Low)
95     Возвращает S
```

<a id="sym-919582"></a>

## DFAdd

Shaders/Private/DoubleFloatOperations.ush, строка 100 · function

```
FDFType DFAdd(FDFType Lhs,FFloatType Rhs)
```

AST · строки 100–109

```
102 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
103   Возвращает DFPromote(Lhs.High + Rhs)
104   Ветка препроцессора — #else
105     Объявляет — const FDFType S = DFTwoSum(Lhs.High, Rhs);
106     Объявляет — const FFloatType T = Lhs.Low + S.Low;
107     Возвращает DFFastTwoSum(S.High, T)
```

<a id="sym-919583"></a>

## DFAdd

Shaders/Private/DoubleFloatOperations.ush, строка 111 · function

```
FDFType DFAdd(FFloatType Lhs,FDFType Rhs)
```

Возвращает результат DFAdd с аргументами Rhs, Lhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает DFAdd(Rhs, Lhs)
```

<a id="sym-919584"></a>

## DFAddDemote

Shaders/Private/DoubleFloatOperations.ush, строка 113 · function

```
FFloatType DFAddDemote(FDFType Lhs,FDFType Rhs)
```

AST · строки 113–127

```
115 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
116   Возвращает Lhs.High + Rhs.High
117   Ветка препроцессора — #else
119     Объявляет — FDFType S = DFTwoSum(Lhs.High, Rhs.High);
120     Объявляет — const FDFType T = DFTwoSum(Lhs.Low, Rhs.Low);
122     Обновляет S.Low операцией += с T.High
123     Записывает в S значение DFFastTwoSum(S.High, S.Low)
124     Обновляет S.Low операцией += с T.Low
125     Возвращает S.High + S.Low
```

<a id="sym-919585"></a>

## DFAddDemote

Shaders/Private/DoubleFloatOperations.ush, строка 129 · function

```
FFloatType DFAddDemote(FDFType Lhs,FFloatType Rhs)
```

AST · строки 129–138

```
131 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
132   Возвращает Lhs.High + Rhs
133   Ветка препроцессора — #else
134     Объявляет — const FDFType S = DFTwoSum(Lhs.High, Rhs);
135     Объявляет — const FFloatType T = Lhs.Low + S.Low;
136     Возвращает S.High + T
```

<a id="sym-919586"></a>

## DFAddDemote

Shaders/Private/DoubleFloatOperations.ush, строка 140 · function

```
FFloatType DFAddDemote(FFloatType Lhs,FDFType Rhs)
```

Возвращает результат DFAddDemote с аргументами Rhs, Lhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает DFAddDemote(Rhs, Lhs)
```

<a id="sym-919587"></a>

## DFAddDemote

Shaders/Private/DoubleFloatOperations.ush, строка 141 · function

```
FFloatType DFAddDemote(FFloatType Lhs,FFloatType Rhs)
```

AST · строки 141–141

```
141 Возвращает Lhs + Rhs
```

<a id="sym-919588"></a>

## DFFastAdd

Shaders/Private/DoubleFloatOperations.ush, строка 143 · function

```
FDFType DFFastAdd(FDFType Lhs,FDFType Rhs)
```

AST · строки 143–153

```
145 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
146   Возвращает DFPromote(Lhs.High + Rhs.High)
147   Ветка препроцессора — #else
148     Объявляет — FDFType S = DFTwoSum(Lhs.High, Rhs.High);
149     Обновляет S.Low операцией += с Lhs.Low + Rhs.Low
150     Записывает в S значение DFFastTwoSum(S.High, S.Low)
151     Возвращает S
```

<a id="sym-919589"></a>

## DFFastAdd

Shaders/Private/DoubleFloatOperations.ush, строка 155 · function

```
FDFType DFFastAdd(FDFType Lhs,FFloatType Rhs)
```

AST · строки 155–165

```
157 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
158   Возвращает DFPromote(Lhs.High + Rhs)
159   Ветка препроцессора — #else
160     Объявляет — FDFType S = DFTwoSum(Lhs.High, Rhs);
161     Обновляет S.Low операцией += с Lhs.Low
162     Записывает в S значение DFFastTwoSum(S.High, S.Low)
163     Возвращает S
```

<a id="sym-919590"></a>

## DFFastAdd

Shaders/Private/DoubleFloatOperations.ush, строка 167 · function

```
FDFType DFFastAdd(FFloatType Lhs,FDFType Rhs)
```

Возвращает результат DFFastAdd с аргументами Rhs, Lhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–167

```
167 Возвращает DFFastAdd(Rhs, Lhs)
```

<a id="sym-919591"></a>

## DFFastAddDemote

Shaders/Private/DoubleFloatOperations.ush, строка 169 · function

```
FFloatType DFFastAddDemote(FDFType Lhs,FDFType Rhs)
```

AST · строки 169–178

```
171 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
172   Возвращает Lhs.High + Rhs.High
173   Ветка препроцессора — #else
174     Объявляет — FDFType S = DFTwoSum(Lhs.High, Rhs.High);
175     Обновляет S.Low операцией += с Lhs.Low + Rhs.Low
176     Возвращает S.High + S.Low
```

<a id="sym-919592"></a>

## DFFastAddDemote

Shaders/Private/DoubleFloatOperations.ush, строка 180 · function

```
FFloatType DFFastAddDemote(FDFType Lhs,FFloatType Rhs)
```

Возвращает результат DFAddDemote с аргументами Lhs, Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает DFAddDemote(Lhs, Rhs)
```

<a id="sym-919593"></a>

## DFFastAddDemote

Shaders/Private/DoubleFloatOperations.ush, строка 181 · function

```
FFloatType DFFastAddDemote(FFloatType Lhs,FDFType Rhs)
```

Возвращает результат DFFastAddDemote с аргументами Rhs, Lhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–181

```
181 Возвращает DFFastAddDemote(Rhs, Lhs)
```

<a id="sym-919594"></a>

## DFFastAddDemote

Shaders/Private/DoubleFloatOperations.ush, строка 182 · function

```
FFloatType DFFastAddDemote(FFloatType Lhs,FFloatType Rhs)
```

AST · строки 182–182

```
182 Возвращает Rhs + Lhs
```

<a id="sym-919595"></a>

## DFSubtract

Shaders/Private/DoubleFloatOperations.ush, строка 188 · function

```
FDFType DFSubtract(FFloatType Lhs,FFloatType Rhs)
```

Возвращает результат DFAdd с аргументами Lhs, -Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–188

```
188 Возвращает DFAdd(Lhs, -Rhs)
```

<a id="sym-919596"></a>

## DFSubtract

Shaders/Private/DoubleFloatOperations.ush, строка 189 · function

```
FDFType DFSubtract(FDFType Lhs,FDFType Rhs)
```

AST · строки 189–189

```
189 Возвращает DFAdd(Lhs, DFNegate(Rhs))
```

<a id="sym-919597"></a>

## DFSubtract

Shaders/Private/DoubleFloatOperations.ush, строка 190 · function

```
FDFType DFSubtract(FDFType Lhs,FFloatType Rhs)
```

Возвращает результат DFAdd с аргументами Lhs, -Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–190

```
190 Возвращает DFAdd(Lhs, -Rhs)
```

<a id="sym-919598"></a>

## DFSubtract

Shaders/Private/DoubleFloatOperations.ush, строка 191 · function

```
FDFType DFSubtract(FFloatType Lhs,FDFType Rhs)
```

AST · строки 191–191

```
191 Возвращает DFAdd(Lhs, DFNegate(Rhs))
```

<a id="sym-919599"></a>

## DFSubtractDemote

Shaders/Private/DoubleFloatOperations.ush, строка 193 · function

```
FFloatType DFSubtractDemote(FFloatType Lhs,FFloatType Rhs)
```

AST · строки 193–193

```
193 Возвращает Lhs - Rhs
```

<a id="sym-919600"></a>

## DFSubtractDemote

Shaders/Private/DoubleFloatOperations.ush, строка 194 · function

```
FFloatType DFSubtractDemote(FDFType Lhs,FDFType Rhs)
```

AST · строки 194–194

```
194 Возвращает DFAddDemote(Lhs, DFNegate(Rhs))
```

<a id="sym-919601"></a>

## DFSubtractDemote

Shaders/Private/DoubleFloatOperations.ush, строка 195 · function

```
FFloatType DFSubtractDemote(FDFType Lhs,FFloatType Rhs)
```

Возвращает результат DFAddDemote с аргументами Lhs, -Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–195

```
195 Возвращает DFAddDemote(Lhs, -Rhs)
```

<a id="sym-919602"></a>

## DFSubtractDemote

Shaders/Private/DoubleFloatOperations.ush, строка 196 · function

```
FFloatType DFSubtractDemote(FFloatType Lhs,FDFType Rhs)
```

AST · строки 196–196

```
196 Возвращает DFAddDemote(Lhs, DFNegate(Rhs))
```

<a id="sym-919603"></a>

## DFFastSubtract

Shaders/Private/DoubleFloatOperations.ush, строка 198 · function

```
FDFType DFFastSubtract(FFloatType Lhs,FFloatType Rhs)
```

Возвращает результат DFFastAdd с аргументами Lhs, -Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–198

```
198 Возвращает DFFastAdd(Lhs, -Rhs)
```

<a id="sym-919604"></a>

## DFFastSubtract

Shaders/Private/DoubleFloatOperations.ush, строка 199 · function

```
FDFType DFFastSubtract(FDFType Lhs,FDFType Rhs)
```

AST · строки 199–199

```
199 Возвращает DFFastAdd(Lhs, DFNegate(Rhs))
```

<a id="sym-919605"></a>

## DFFastSubtract

Shaders/Private/DoubleFloatOperations.ush, строка 200 · function

```
FDFType DFFastSubtract(FDFType Lhs,FFloatType Rhs)
```

Возвращает результат DFFastAdd с аргументами Lhs, -Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–200

```
200 Возвращает DFFastAdd(Lhs, -Rhs)
```

<a id="sym-919606"></a>

## DFFastSubtract

Shaders/Private/DoubleFloatOperations.ush, строка 201 · function

```
FDFType DFFastSubtract(FFloatType Lhs,FDFType Rhs)
```

AST · строки 201–201

```
201 Возвращает DFFastAdd(Lhs, DFNegate(Rhs))
```

<a id="sym-919607"></a>

## DFFastSubtractDemote

Shaders/Private/DoubleFloatOperations.ush, строка 203 · function

```
FFloatType DFFastSubtractDemote(FFloatType Lhs,FFloatType Rhs)
```

AST · строки 203–203

```
203 Возвращает Lhs - Rhs
```

<a id="sym-919608"></a>

## DFFastSubtractDemote

Shaders/Private/DoubleFloatOperations.ush, строка 204 · function

```
FFloatType DFFastSubtractDemote(FDFType Lhs,FDFType Rhs)
```

AST · строки 204–204

```
204 Возвращает DFFastAddDemote(Lhs, DFNegate(Rhs))
```

<a id="sym-919609"></a>

## DFFastSubtractDemote

Shaders/Private/DoubleFloatOperations.ush, строка 205 · function

```
FFloatType DFFastSubtractDemote(FDFType Lhs,FFloatType Rhs)
```

Возвращает результат DFFastAddDemote с аргументами Lhs, -Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–205

```
205 Возвращает DFFastAddDemote(Lhs, -Rhs)
```

<a id="sym-919610"></a>

## DFFastSubtractDemote

Shaders/Private/DoubleFloatOperations.ush, строка 206 · function

```
FFloatType DFFastSubtractDemote(FFloatType Lhs,FDFType Rhs)
```

AST · строки 206–206

```
206 Возвращает DFFastAddDemote(Lhs, DFNegate(Rhs))
```

<a id="sym-919611"></a>

## DFFastLocalSubtractDemote

Shaders/Private/DoubleFloatOperations.ush, строка 214 · function

```
FFloatType DFFastLocalSubtractDemote(FDFType Lhs,FDFType Rhs)
```

AST · строки 214–226

```
216 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
217   Возвращает Lhs.High - Rhs.High
218   Ветка препроцессора — #elif UE_DF_NO_FAST_MATH
219     Возвращает DFSubtractDemote(Lhs, Rhs)
220     Ветка препроцессора — #else
221       Объявляет — const FFloatType High = INVARIANT_SUB(Lhs.High, Rhs.High);
222       Объявляет — const FFloatType Low = INVARIANT_SUB(Lhs.Low, Rhs.Low);
223       Объявляет — const FFloatType Sum = INVARIANT_ADD(High, Low);
224       Возвращает Sum
```

<a id="sym-919612"></a>

## DFFastLocalSubtractDemote

Shaders/Private/DoubleFloatOperations.ush, строка 228 · function

```
FFloatType DFFastLocalSubtractDemote(FDFType Lhs,FFloatType Rhs)
```

AST · строки 228–239

```
230 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
231   Возвращает Lhs.High - Rhs
232   Ветка препроцессора — #elif UE_DF_NO_FAST_MATH
233     Возвращает DFSubtractDemote(Lhs, Rhs)
234     Ветка препроцессора — #else
235       Объявляет — const FFloatType High = INVARIANT_SUB(Lhs.High, Rhs);
236       Объявляет — const FFloatType Sum = INVARIANT_ADD(High, Lhs.Low);
237       Возвращает Sum
```

<a id="sym-919613"></a>

## DFFastLocalSubtractDemote

Shaders/Private/DoubleFloatOperations.ush, строка 241 · function

```
FFloatType DFFastLocalSubtractDemote(FFloatType Lhs,FDFType Rhs)
```

AST · строки 241–244

```
243 Возвращает DFFastLocalSubtractDemote(DFPromote(Lhs), Rhs)
```

<a id="sym-919614"></a>

## DFTwoProductNoFMA

Shaders/Private/DoubleFloatOperations.ush, строка 251 · function

```
FDFType DFTwoProductNoFMA(FFloatType Lhs,FFloatType Rhs)
```

AST · строки 251–265

```
253 Объявляет — const FFloatType Constant = 4097;
254 Объявляет — const FFloatType Px = INVARIANT_MUL(Lhs, Constant);
255 Объявляет — const FFloatType Hx = INVARIANT_ADD(INVARIANT_SUB(Lhs, Px), Px);
256 Объявляет — const FFloatType Tx = INVARIANT_SUB(Lhs, Hx);
257 Объявляет — const FFloatType Py = INVARIANT_MUL(Rhs, Constant);
258 Объявляет — const FFloatType Hy = INVARIANT_ADD(INVARIANT_SUB(Rhs, Py), Py);
259 Объявляет — const FFloatType Ty = INVARIANT_SUB(Rhs, Hy);
260 Объявляет — const FFloatType P = INVARIANT_MUL(Hx, Hy);
261 Объявляет — const FFloatType Q = INVARIANT_ADD(INVARIANT_MUL(Hx, Ty), INVARIANT_MUL(Tx, Hy));
262 Объявляет — const FFloatType Z = INVARIANT_ADD(P, Q);
263 Объявляет — const FFloatType E = INVARIANT_ADD(INVARIANT_ADD(INVARIANT_SUB(P, Z), Q), INVARIANT_MUL(Tx, Ty));
264 Возвращает DFFastTwoSum(Z, E)
```

<a id="sym-919615"></a>

## DFTwoProduct

Shaders/Private/DoubleFloatOperations.ush, строка 269 · function

```
FDFType DFTwoProduct(FFloatType Lhs,FFloatType Rhs)
```

AST · строки 269–280

```
271 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
272   Возвращает DFPromote(Lhs * Rhs)
273   Ветка препроцессора — #elif !PLATFORM_SUPPORTS_FMA
274     Возвращает DFTwoProductNoFMA(Lhs, Rhs)
275     Ветка препроцессора — #else
276       Объявляет — const FFloatType P = Lhs * Rhs;
277       Объявляет — const FFloatType E = INVARIANT_FMA(Lhs, Rhs, -P);
278       Возвращает DFConstructor(P, E)
```

<a id="sym-919616"></a>

## DFMultiply

Shaders/Private/DoubleFloatOperations.ush, строка 283 · function

```
FDFType DFMultiply(FFloatType Lhs,FFloatType Rhs)
```

Возвращает результат DFTwoProduct с аргументами Lhs, Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–283

```
283 Возвращает DFTwoProduct(Lhs, Rhs)
```

<a id="sym-919617"></a>

## DFMultiply

Shaders/Private/DoubleFloatOperations.ush, строка 287 · function

```
FDFType DFMultiply(FDFType Lhs,FDFType Rhs)
```

AST · строки 287–299

```
289 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
290   Возвращает DFPromote(Lhs.High * Rhs.High)
291   Ветка препроцессора — #else
292     Объявляет — const FDFType P = DFTwoProduct(Lhs.High, Rhs.High);
293     Объявляет — FFloatType T = INVARIANT_MUL(Lhs.High, Rhs.Low);
294     Записывает в T значение INVARIANT_FMA(Lhs.Low, Rhs.High, T)
295     Записывает в T значение INVARIANT_ADD(T, P.Low)
297     Возвращает DFFastTwoSum(P.High, T)
```

<a id="sym-919618"></a>

## DFMultiply

Shaders/Private/DoubleFloatOperations.ush, строка 303 · function

```
FDFType DFMultiply(FDFType Lhs,FFloatType Rhs)
```

AST · строки 303–312

```
305 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
306   Возвращает DFPromote(Lhs.High * Rhs)
307   Ветка препроцессора — #else
308     Объявляет — FDFType P = DFTwoProduct(Lhs.High, Rhs);
309     Объявляет — FFloatType T = INVARIANT_FMA(Lhs.Low, Rhs, P.Low);
310     Возвращает DFFastTwoSum(P.High, T)
```

<a id="sym-919619"></a>

## DFMultiply

Shaders/Private/DoubleFloatOperations.ush, строка 314 · function

```
FDFType DFMultiply(FFloatType Lhs,FDFType Rhs)
```

Возвращает результат DFMultiply с аргументами Rhs, Lhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–314

```
314 Возвращает DFMultiply(Rhs, Lhs)
```

<a id="sym-919620"></a>

## DFMultiplyDemote

Shaders/Private/DoubleFloatOperations.ush, строка 316 · function

```
FFloatType DFMultiplyDemote(FDFType Lhs,FDFType Rhs)
```

AST · строки 316–328

```
318 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
319   Возвращает Lhs.High * Rhs.High
320   Ветка препроцессора — #else
321     Объявляет — const FDFType P = DFTwoProduct(Lhs.High, Rhs.High);
322     Объявляет — FFloatType T = INVARIANT_MUL(Lhs.High, Rhs.Low);
323     Записывает в T значение INVARIANT_FMA(Lhs.Low, Rhs.High, T)
324     Записывает в T значение INVARIANT_ADD(T, P.Low)
325     Объявляет — const FFloatType S = INVARIANT_ADD(P.High, T);
326     Возвращает S
```

<a id="sym-919621"></a>

## DFMultiplyDemote

Shaders/Private/DoubleFloatOperations.ush, строка 330 · function

```
FFloatType DFMultiplyDemote(FDFType Lhs,FFloatType Rhs)
```

AST · строки 330–340

```
332 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
333   Возвращает Lhs.High * Rhs
334   Ветка препроцессора — #else
335     Объявляет — FDFType P = DFTwoProduct(Lhs.High, Rhs);
336     Записывает в P.Low значение INVARIANT_FMA(Lhs.Low, Rhs, P.Low)
337     Объявляет — const FFloatType S = INVARIANT_ADD(P.High, P.Low);
338     Возвращает S
```

<a id="sym-919622"></a>

## DFMultiplyDemote

Shaders/Private/DoubleFloatOperations.ush, строка 342 · function

```
FFloatType DFMultiplyDemote(FFloatType Lhs,FDFType Rhs)
```

Возвращает результат DFMultiplyDemote с аргументами Rhs, Lhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–342

```
342 Возвращает DFMultiplyDemote(Rhs, Lhs)
```

<a id="sym-919623"></a>

## DFMultiplyDemote

Shaders/Private/DoubleFloatOperations.ush, строка 343 · function

```
FFloatType DFMultiplyDemote(FFloatType Lhs,FFloatType Rhs)
```

AST · строки 343–343

```
343 Возвращает Lhs * Rhs
```

<a id="sym-919624"></a>

## DFMultiplyByPow2

Shaders/Private/DoubleFloatOperations.ush, строка 347 · function

```
FDFType DFMultiplyByPow2(FDFType Lhs,FFloatType Rhs)
```

AST · строки 347–354

```
349 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
350   Возвращает DFPromote(Lhs.High * Rhs)
351   Ветка препроцессора — #else
352     Возвращает DFConstructor(Lhs.High * Rhs, Lhs.Low * Rhs)
```

<a id="sym-919625"></a>

## DFSqr

Shaders/Private/DoubleFloatOperations.ush, строка 356 · function

```
FDFType DFSqr(FDFType V)
```

Возвращает результат DFMultiply с аргументами V, V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–356

```
356 Возвращает DFMultiply(V, V)
```

<a id="sym-919626"></a>

## DFSqr

Shaders/Private/DoubleFloatOperations.ush, строка 357 · function

```
FDFType DFSqr(FFloatType V)
```

Возвращает результат DFTwoProduct с аргументами V, V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–357

```
357 Возвращает DFTwoProduct(V, V)
```

<a id="sym-919627"></a>

## DFFastDivide

Shaders/Private/DoubleFloatOperations.ush, строка 363 · prototype

```
FDFType DFFastDivide(FDFType Lhs,FDFType Rhs)
```

[Разбор связанной реализации](symbols-0920.md#sym-919632)

<a id="sym-919628"></a>

## DFDivide

Shaders/Private/DoubleFloatOperations.ush, строка 366 · function

```
FDFType DFDivide(FDFType Lhs,FDFType Rhs)
```

AST · строки 366–381

```
368 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
369   Возвращает DFPromote(Lhs.High / Rhs.High)
370   Ветка препроцессора — #elif !PLATFORM_SUPPORTS_FMA
371     Возвращает DFFastDivide(Lhs, Rhs)
372     Ветка препроцессора — #else
373       Объявляет — const FFloatType Th = INVARIANT_DIV(1.0, Rhs.High);
374       Объявляет — const FFloatType Rh = INVARIANT_FMA(-Rhs.High, Th, (FFloatType)1);
375       Объявляет — const FFloatType Rl = INVARIANT_MUL(-Rhs.Low, Th);
376       Объявляет — const FDFType E = DFFastTwoSum(Rh, Rl);
377       Объявляет — const FDFType D = DFMultiply(E, Th);
378       Объявляет — const FDFType M = DFAdd(D, Th);
379       Возвращает DFMultiply(Lhs, M)
```

<a id="sym-919629"></a>

## DFDivide

Shaders/Private/DoubleFloatOperations.ush, строка 384 · function

```
FDFType DFDivide(FDFType Lhs,FFloatType Rhs)
```

AST · строки 384–397

```
386 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
387   Возвращает DFPromote(Lhs.High / Rhs)
388   Ветка препроцессора — #else
389     Объявляет — const FFloatType Th = INVARIANT_DIV(Lhs.High, Rhs);
390     Объявляет — const FDFType P = DFTwoProduct(Th, Rhs);
391     Объявляет — const FFloatType Dh = INVARIANT_SUB(Lhs.High, P.High);
392     Объявляет — const FFloatType Dt = INVARIANT_SUB(Dh, P.Low);
393     Объявляет — const FFloatType D = INVARIANT_ADD(Dt, Lhs.Low);
394     Объявляет — const FFloatType Tl = INVARIANT_DIV(D, Rhs);
395     Возвращает DFFastTwoSum(Th, Tl)
```

<a id="sym-919630"></a>

## DFDivide

Shaders/Private/DoubleFloatOperations.ush, строка 399 · function

```
FDFType DFDivide(FFloatType Lhs,FFloatType Rhs)
```

AST · строки 399–406

```
401 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
402   Возвращает DFPromote(Lhs / Rhs)
403   Ветка препроцессора — #else
404     Возвращает DFDivide(DFPromote(Lhs), Rhs)
```

<a id="sym-919631"></a>

## DFDivide

Shaders/Private/DoubleFloatOperations.ush, строка 408 · function

```
FDFType DFDivide(FFloatType Lhs,FDFType Rhs)
```

AST · строки 408–415

```
410 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
411   Возвращает DFPromote(Lhs / Rhs.High)
412   Ветка препроцессора — #else
413     Возвращает DFDivide(DFPromote(Lhs), Rhs)
```

<a id="sym-919632"></a>

## DFFastDivide

Shaders/Private/DoubleFloatOperations.ush, строка 419 · function

```
FDFType DFFastDivide(FDFType Lhs,FDFType Rhs)
```

AST · строки 419–434

```
421 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
422   Возвращает DFPromote(Lhs.High / Rhs.High)
423   Ветка препроцессора — #elif UE_DF_NO_FAST_MATH
424     Возвращает DFDivide(Lhs, Rhs)
425     Ветка препроцессора — #else
426       Объявляет — const FFloatType Th = INVARIANT_DIV(Lhs.High, Rhs.High);
427       Объявляет — const FDFType R = DFMultiply(Rhs, Th);
428       Объявляет — const FFloatType Ph = INVARIANT_SUB(Lhs.High, R.High);
429       Объявляет — const FFloatType Dl = INVARIANT_SUB(Lhs.Low, R.Low);
430       Объявляет — const FFloatType D = INVARIANT_ADD(Ph, Dl);
431       Объявляет — const FFloatType Tl = INVARIANT_DIV(D, Rhs.High);
432       Возвращает DFFastTwoSum(Th, Tl)
```

<a id="sym-919633"></a>

## DFFastDivide

Shaders/Private/DoubleFloatOperations.ush, строка 436 · function

```
FDFType DFFastDivide(FDFType Lhs,FFloatType Rhs)
```

AST · строки 436–451

```
438 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
439   Возвращает DFPromote(Lhs.High / Rhs)
440   Ветка препроцессора — #elif UE_DF_NO_FAST_MATH && PLATFORM_SUPPORTS_FMA
441     Возвращает DFDivide(Lhs, Rhs)
442     Ветка препроцессора — #else
443       Объявляет — const FFloatType Th = INVARIANT_DIV(Lhs.High, Rhs);
444       Объявляет — const FDFType R = DFTwoProduct(Rhs, Th);
445       Объявляет — const FFloatType Ph = INVARIANT_SUB(Lhs.High, R.High);
446       Объявляет — const FFloatType Dl = INVARIANT_SUB(Lhs.Low, R.Low);
447       Объявляет — const FFloatType D = INVARIANT_ADD(Ph, Dl);
448       Объявляет — const FFloatType Tl = INVARIANT_DIV(D, Rhs);
449       Возвращает DFFastTwoSum(Th, Tl)
```

<a id="sym-919634"></a>

## DFFastDivide

Shaders/Private/DoubleFloatOperations.ush, строка 453 · function

```
FDFType DFFastDivide(FFloatType Lhs,FDFType Rhs)
```

AST · строки 453–453

```
453 Возвращает DFFastDivide(DFPromote(Lhs), Rhs)
```

<a id="sym-919635"></a>

## DFFastDivide

Shaders/Private/DoubleFloatOperations.ush, строка 454 · function

```
FDFType DFFastDivide(FFloatType Lhs,FFloatType Rhs)
```

AST · строки 454–454

```
454 Возвращает DFFastDivide(DFPromote(Lhs), Rhs)
```

<a id="sym-919636"></a>

## DFFastDivideDemote

Shaders/Private/DoubleFloatOperations.ush, строка 456 · function

```
FFloatType DFFastDivideDemote(FDFType Lhs,FDFType Rhs)
```

AST · строки 456–471

```
458 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
459   Возвращает Lhs.High / Rhs.High
460   Ветка препроцессора — #elif UE_DF_NO_FAST_MATH
461     Возвращает DFDemote(DFDivide(Lhs, Rhs))
462     Ветка препроцессора — #else
463       Объявляет — const FFloatType Th = INVARIANT_DIV(Lhs.High, Rhs.High);
464       Объявляет — const FDFType R = DFMultiply(Rhs, Th);
465       Объявляет — const FFloatType Ph = INVARIANT_SUB(Lhs.High, R.High);
466       Объявляет — const FFloatType Dl = INVARIANT_SUB(Lhs.Low, R.Low);
467       Объявляет — const FFloatType D = INVARIANT_ADD(Ph, Dl);
468       Объявляет — const FFloatType Tl = INVARIANT_DIV(D, Rhs.High);
469       Возвращает Th + Tl
```

<a id="sym-919637"></a>

## DFFastDivideDemote

Shaders/Private/DoubleFloatOperations.ush, строка 473 · function

```
FFloatType DFFastDivideDemote(FDFType Lhs,FFloatType Rhs)
```

AST · строки 473–488

```
475 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
476   Возвращает Lhs.High / Rhs
477   Ветка препроцессора — #elif UE_DF_NO_FAST_MATH
478     Возвращает DFDemote(DFDivide(Lhs, Rhs))
479     Ветка препроцессора — #else
480       Объявляет — const FFloatType Th = INVARIANT_DIV(Lhs.High, Rhs);
481       Объявляет — const FDFType R = DFTwoProduct(Rhs, Th);
482       Объявляет — const FFloatType Ph = INVARIANT_SUB(Lhs.High, R.High);
483       Объявляет — const FFloatType Dl = INVARIANT_SUB(Lhs.Low, R.Low);
484       Объявляет — const FFloatType D = INVARIANT_ADD(Ph, Dl);
485       Объявляет — const FFloatType Tl = INVARIANT_DIV(D, Rhs);
486       Возвращает Th + Tl
```

<a id="sym-919638"></a>

## DFFastDivideDemote

Shaders/Private/DoubleFloatOperations.ush, строка 490 · function

```
FFloatType DFFastDivideDemote(FFloatType Lhs,FDFType Rhs)
```

AST · строки 490–490

```
490 Возвращает DFFastDivideDemote(DFPromote(Lhs), Rhs)
```

<a id="sym-919639"></a>

## DFFastDivideDemote

Shaders/Private/DoubleFloatOperations.ush, строка 491 · function

```
FFloatType DFFastDivideDemote(FFloatType Lhs,FFloatType Rhs)
```

AST · строки 491–491

```
491 Возвращает Lhs / Rhs
```

<a id="sym-919640"></a>

## DFDivideByPow2

Shaders/Private/DoubleFloatOperations.ush, строка 495 · function

```
FDFType DFDivideByPow2(FDFType Lhs,FFloatType Rhs)
```

AST · строки 495–502

```
497 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
498   Возвращает DFPromote(Lhs.High / Rhs)
499   Ветка препроцессора — #else
500     Возвращает DFConstructor(Lhs.High / Rhs, Lhs.Low / Rhs)
```

<a id="sym-919641"></a>

## DFRcp

Shaders/Private/DoubleFloatOperations.ush, строка 504 · function

```
FDFType DFRcp(FDFType V)
```

AST · строки 504–504

```
504 Возвращает DFFastDivide((FFloatType)1.0, V)
```

<a id="sym-919642"></a>

## DFRcpDemote

Shaders/Private/DoubleFloatOperations.ush, строка 505 · function

```
FFloatType DFRcpDemote(FDFType V)
```

Возвращает результат rcp с аргументами V.High. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 505–505

```
505 Возвращает rcp(V.High)
```

<a id="sym-919643"></a>

## DFEqualsApprox

Shaders/Private/DoubleFloatOperations.ush, строка 511 · function

```
FBoolType DFEqualsApprox(FDFType Lhs,FDFType Rhs,float Threshold)
```

AST · строки 511–514

```
513 Возвращает DFSubtractDemote(Lhs, Rhs) < Threshold
```

<a id="sym-919644"></a>

## DFEqualsApprox

Shaders/Private/DoubleFloatOperations.ush, строка 515 · function

```
FBoolType DFEqualsApprox(FDFType Lhs,FFloatType Rhs,float Threshold)
```

AST · строки 515–518

```
517 Возвращает DFSubtractDemote(Lhs, Rhs) < Threshold
```

<a id="sym-919645"></a>

## DFEqualsApprox

Shaders/Private/DoubleFloatOperations.ush, строка 519 · function

```
FBoolType DFEqualsApprox(FFloatType Lhs,FDFType Rhs,float Threshold)
```

AST · строки 519–522

```
521 Возвращает DFSubtractDemote(Lhs, Rhs) < Threshold
```

<a id="sym-919646"></a>

## DFEquals

Shaders/Private/DoubleFloatOperations.ush, строка 524 · function

```
FBoolType DFEquals(FDFType Lhs,FDFType Rhs)
```

AST · строки 524–535

```
526 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
527   Возвращает Lhs.High == Rhs.High
528   Ветка препроцессора — #else
529     Ветка препроцессора — #if COMPILER_SUPPORTS_HLSL2021
530       Возвращает and(Lhs.High == Rhs.High, Lhs.Low == Rhs.Low)
531       Ветка препроцессора — #else
532         Возвращает Lhs.High == Rhs.High && Lhs.Low == Rhs.Low
```

<a id="sym-919647"></a>

## DFEquals

Shaders/Private/DoubleFloatOperations.ush, строка 536 · function

```
FBoolType DFEquals(FDFType Lhs,FFloatType Rhs)
```

AST · строки 536–539

```
538 Возвращает DFEquals(Lhs, DFPromote(Rhs))
```

<a id="sym-919648"></a>

## DFEquals

Shaders/Private/DoubleFloatOperations.ush, строка 540 · function

```
FBoolType DFEquals(FFloatType Lhs,FDFType Rhs)
```

AST · строки 540–543

```
542 Возвращает DFEquals(DFPromote(Lhs), Rhs)
```

<a id="sym-919649"></a>

## DFNotEquals

Shaders/Private/DoubleFloatOperations.ush, строка 546 · function

```
FBoolType DFNotEquals(FDFType Lhs,FDFType Rhs)
```

AST · строки 546–557

```
548 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
549   Возвращает Lhs.High != Rhs.High
550   Ветка препроцессора — #else
551     Ветка препроцессора — #if COMPILER_SUPPORTS_HLSL2021
552       Возвращает or(Lhs.High != Rhs.High, Lhs.Low != Rhs.Low)
553       Ветка препроцессора — #else
554         Возвращает Lhs.High != Rhs.High || Lhs.Low != Rhs.Low
```

<a id="sym-919650"></a>

## DFSelect

Shaders/Private/DoubleFloatOperations.ush, строка 559 · function

```
FDFType DFSelect(FBoolType S,FDFType Lhs,FDFType Rhs)
```

AST · строки 559–559

```
559 Возвращает DFConstructor(select(S, Lhs.High, Rhs.High), select(S, Lhs.Low, Rhs.Low))
```

<a id="sym-919651"></a>

## DFSelect

Shaders/Private/DoubleFloatOperations.ush, строка 560 · function

```
FDFType DFSelect(FBoolType S,FDFType Lhs,FFloatType Rhs)
```

AST · строки 560–560

```
560 Возвращает DFConstructor(select(S, Lhs.High, Rhs), select(S, Lhs.Low, (FFloatType)0))
```

<a id="sym-919652"></a>

## DFSelect

Shaders/Private/DoubleFloatOperations.ush, строка 561 · function

```
FDFType DFSelect(FBoolType S,FFloatType Lhs,FDFType Rhs)
```

AST · строки 561–561

```
561 Возвращает DFConstructor(select(S, Lhs, Rhs.High), select(S, (FFloatType)0, Rhs.Low))
```

<a id="sym-919653"></a>

## DFGreater

Shaders/Private/DoubleFloatOperations.ush, строка 563 · function

```
FBoolType DFGreater(FDFType Lhs,FDFType Rhs)
```

AST · строки 563–574

```
565 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
566   Возвращает Lhs.High > Rhs.High
567   Ветка препроцессора — #else
568     Ветка препроцессора — #if COMPILER_SUPPORTS_HLSL2021
569       Возвращает or(Lhs.High > Rhs.High, and(Lhs.High == Rhs.High, Lhs.Low > Rhs.Low))
570       Ветка препроцессора — #else
571         Возвращает Lhs.High > Rhs.High || (Lhs.High == Rhs.High && Lhs.Low > Rhs.Low)
```

<a id="sym-919654"></a>

## DFLess

Shaders/Private/DoubleFloatOperations.ush, строка 576 · function

```
FBoolType DFLess(FDFType Lhs,FDFType Rhs)
```

AST · строки 576–587

```
578 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
579   Возвращает Lhs.High < Rhs.High
580   Ветка препроцессора — #else
581     Ветка препроцессора — #if COMPILER_SUPPORTS_HLSL2021
582       Возвращает or(Lhs.High < Rhs.High, and(Lhs.High == Rhs.High, Lhs.Low < Rhs.Low))
583       Ветка препроцессора — #else
584         Возвращает Lhs.High < Rhs.High || (Lhs.High == Rhs.High && Lhs.Low < Rhs.Low)
```

<a id="sym-919655"></a>

## DFGreater

Shaders/Private/DoubleFloatOperations.ush, строка 589 · function

```
FBoolType DFGreater(FDFType Lhs,FFloatType Rhs)
```

AST · строки 589–600

```
591 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
592   Возвращает Lhs.High > Rhs
593   Ветка препроцессора — #else
594     Ветка препроцессора — #if COMPILER_SUPPORTS_HLSL2021
595       Возвращает or(Lhs.High > Rhs, and(Lhs.High == Rhs, Lhs.Low > 0.0))
596       Ветка препроцессора — #else
597         Возвращает Lhs.High > Rhs || (Lhs.High == Rhs && Lhs.Low > 0.0)
```

<a id="sym-919656"></a>

## DFLess

Shaders/Private/DoubleFloatOperations.ush, строка 602 · function

```
FBoolType DFLess(FDFType Lhs,FFloatType Rhs)
```

AST · строки 602–613

```
604 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
605   Возвращает Lhs.High < Rhs
606   Ветка препроцессора — #else
607     Ветка препроцессора — #if COMPILER_SUPPORTS_HLSL2021
608       Возвращает or(Lhs.High < Rhs, and(Lhs.High == Rhs, Lhs.Low < 0.0))
609       Ветка препроцессора — #else
610         Возвращает Lhs.High < Rhs || (Lhs.High == Rhs && Lhs.Low < 0.0)
```

<a id="sym-919657"></a>

## DFGreater

Shaders/Private/DoubleFloatOperations.ush, строка 615 · function

```
FBoolType DFGreater(FFloatType Lhs,FDFType Rhs)
```

Возвращает результат DFLess с аргументами Rhs, Lhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 615–615

```
615 Возвращает DFLess(Rhs, Lhs)
```

<a id="sym-919658"></a>

## DFLess

Shaders/Private/DoubleFloatOperations.ush, строка 616 · function

```
FBoolType DFLess(FFloatType Lhs,FDFType Rhs)
```

Возвращает результат DFGreater с аргументами Rhs, Lhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 616–616

```
616 Возвращает DFGreater(Rhs, Lhs)
```

<a id="sym-919659"></a>

## DFGreaterEqual

Shaders/Private/DoubleFloatOperations.ush, строка 618 · function

```
FBoolType DFGreaterEqual(FDFType Lhs,FDFType Rhs)
```

AST · строки 618–618

```
618 Возвращает !DFLess(Lhs, Rhs)
```

<a id="sym-919660"></a>

## DFGreaterEqual

Shaders/Private/DoubleFloatOperations.ush, строка 619 · function

```
FBoolType DFGreaterEqual(FDFType Lhs,FFloatType Rhs)
```

AST · строки 619–619

```
619 Возвращает !DFLess(Lhs, Rhs)
```

<a id="sym-919661"></a>

## DFGreaterEqual

Shaders/Private/DoubleFloatOperations.ush, строка 620 · function

```
FBoolType DFGreaterEqual(FFloatType Lhs,FDFType Rhs)
```

AST · строки 620–620

```
620 Возвращает !DFLess(Lhs, Rhs)
```

<a id="sym-919662"></a>

## DFLessEqual

Shaders/Private/DoubleFloatOperations.ush, строка 622 · function

```
FBoolType DFLessEqual(FDFType Lhs,FFloatType Rhs)
```

AST · строки 622–622

```
622 Возвращает !DFGreater(Lhs, Rhs)
```

<a id="sym-919663"></a>

## DFLessEqual

Shaders/Private/DoubleFloatOperations.ush, строка 623 · function

```
FBoolType DFLessEqual(FDFType Lhs,FDFType Rhs)
```

AST · строки 623–623

```
623 Возвращает !DFGreater(Lhs, Rhs)
```

<a id="sym-919664"></a>

## DFLessEqual

Shaders/Private/DoubleFloatOperations.ush, строка 624 · function

```
FBoolType DFLessEqual(FFloatType Lhs,FDFType Rhs)
```

AST · строки 624–624

```
624 Возвращает !DFGreater(Lhs, Rhs)
```

<a id="sym-919665"></a>

## DFMin

Shaders/Private/DoubleFloatOperations.ush, строка 626 · function

```
FDFType DFMin(FDFType Lhs,FDFType Rhs)
```

AST · строки 626–629

```
628 Возвращает DFSelect(DFLess(Lhs, Rhs), Lhs, Rhs)
```

<a id="sym-919666"></a>

## DFMin

Shaders/Private/DoubleFloatOperations.ush, строка 631 · function

```
FDFType DFMin(FDFType Lhs,FFloatType Rhs)
```

AST · строки 631–634

```
633 Возвращает DFSelect(DFLess(Lhs, Rhs), Lhs, DFPromote(Rhs))
```

<a id="sym-919667"></a>

## DFMin

Shaders/Private/DoubleFloatOperations.ush, строка 636 · function

```
FDFType DFMin(FFloatType Lhs,FDFType Rhs)
```

AST · строки 636–639

```
638 Возвращает DFSelect(DFLess(Lhs, Rhs), DFPromote(Lhs), Rhs)
```

<a id="sym-919668"></a>

## DFMax

Shaders/Private/DoubleFloatOperations.ush, строка 641 · function

```
FDFType DFMax(FDFType Lhs,FDFType Rhs)
```

AST · строки 641–644

```
643 Возвращает DFSelect(DFLess(Lhs, Rhs), Rhs, Lhs)
```

<a id="sym-919669"></a>

## DFMax

Shaders/Private/DoubleFloatOperations.ush, строка 646 · function

```
FDFType DFMax(FDFType Lhs,FFloatType Rhs)
```

AST · строки 646–649

```
648 Возвращает DFSelect(DFLess(Lhs, Rhs), DFPromote(Rhs), Lhs)
```

<a id="sym-919670"></a>

## DFMax

Shaders/Private/DoubleFloatOperations.ush, строка 651 · function

```
FDFType DFMax(FFloatType Lhs,FDFType Rhs)
```

AST · строки 651–654

```
653 Возвращает DFSelect(DFLess(Lhs, Rhs), Rhs, DFPromote(Lhs))
```

<a id="sym-919671"></a>

## DFClamp

Shaders/Private/DoubleFloatOperations.ush, строка 657 · function

```
FDFType DFClamp(FDFType X,FDFType A,FDFType B)
```

AST · строки 657–660

```
659 Возвращает DFMin(DFMax(X, A), B)
```

<a id="sym-919672"></a>

## DFSqrt

Shaders/Private/DoubleFloatOperations.ush, строка 674 · function

```
FDFType DFSqrt(FDFType V)
```

AST · строки 674–693

```
676 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
677   Возвращает DFPromote(sqrt(V.High))
678   Ветка препроцессора — #else
679     Объявляет — const FFloatType Sh = sqrt(V.High);
680     Объявляет — const FFloatType P1 = INVARIANT_FMA(-Sh, Sh, V.High);
681     Объявляет — const FFloatType P2 = INVARIANT_ADD(V.Low, P1);
683     Объявляет — const FFloatType Sl = INVARIANT_DIV(P2, (2.0 * Sh));
684     Возвращает DFFastTwoSum(Sh, Sl)
```

<a id="sym-919673"></a>

## DFSqrtDemote

Shaders/Private/DoubleFloatOperations.ush, строка 696 · function

```
FFloatType DFSqrtDemote(FDFType V)
```

AST · строки 696–708

```
698 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
699   Возвращает sqrt(V.High)
700   Ветка препроцессора — #else
701     Объявляет — const FFloatType Sh = sqrt(V.High);
702     Объявляет — const FFloatType P1 = INVARIANT_FMA(-Sh, Sh, V.High);
703     Объявляет — const FFloatType P2 = INVARIANT_ADD(V.Low, P1);
705     Объявляет — const FFloatType Sl = INVARIANT_DIV(P2, (2.0 * Sh));
706     Возвращает Sh + Sl
```

<a id="sym-919674"></a>

## DFRsqrt

Shaders/Private/DoubleFloatOperations.ush, строка 710 · function

```
FDFType DFRsqrt(FDFType V)
```

AST · строки 710–717

```
712 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
713   Возвращает DFPromote(rsqrt(V.High))
714   Ветка препроцессора — #else
715     Возвращает DFDivide((FFloatType)1.0, DFSqrt(V))
```

<a id="sym-919675"></a>

## DFRsqrtDemote

Shaders/Private/DoubleFloatOperations.ush, строка 718 · function

```
FFloatType DFRsqrtDemote(FDFType V)
```

Возвращает результат rsqrt с аргументами V.High. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 718–718

```
718 Возвращает rsqrt(V.High)
```

<a id="sym-919676"></a>

## DFSin

Shaders/Private/DoubleFloatOperations.ush, строка 720 · function

```
FFloatType DFSin(FDFType V)
```

AST · строки 720–731

```
722 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
723   Возвращает sin(V.High)
724   Ветка препроцессора — #else
725     Объявляет — FFloatType Sh, Ch;
726     Вызывает sincos(V.High, Sh, Ch)
727     Объявляет — FFloatType Sl, Cl;
728     Вызывает sincos(V.Low, Sl, Cl)
729     Возвращает Sh*Cl + Ch*Sl
```

<a id="sym-919677"></a>

## DFCos

Shaders/Private/DoubleFloatOperations.ush, строка 733 · function

```
FFloatType DFCos(FDFType V)
```

AST · строки 733–744

```
735 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
736   Возвращает cos(V.High)
737   Ветка препроцессора — #else
738     Объявляет — FFloatType Sh, Ch;
739     Вызывает sincos(V.High, Sh, Ch)
740     Объявляет — FFloatType Sl, Cl;
741     Вызывает sincos(V.Low, Sl, Cl)
742     Возвращает Ch*Cl - Sh*Sl
```

<a id="sym-919678"></a>

## DFSinCos

Shaders/Private/DoubleFloatOperations.ush, строка 746 · function

```
void DFSinCos(FDFType V,out FFloatType Sin,out FFloatType Cos)
```

AST · строки 746–758

```
748 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
749   Вызывает sincos(V.High, Sin, Cos)
750   Ветка препроцессора — #else
751     Объявляет — FFloatType Sh, Ch;
752     Вызывает sincos(V.High, Sh, Ch)
753     Объявляет — FFloatType Sl, Cl;
754     Вызывает sincos(V.Low, Sl, Cl)
755     Записывает в Sin значение FMA(Sh, Cl, Ch*Sl)
756     Записывает в Cos значение FMA(Ch, Cl, -Sh*Sl)
```

<a id="sym-919679"></a>

## DFTan

Shaders/Private/DoubleFloatOperations.ush, строка 760 · function

```
FFloatType DFTan(FDFType V)
```

AST · строки 760–769

```
762 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
763   Возвращает tan(V.High)
764   Ветка препроцессора — #else
765     Объявляет — FFloatType Th = tan(V.High);
766     Объявляет — FFloatType Tl = tan(V.Low);
767     Возвращает (Th + Tl) / (1.0 - Th * Tl)
```

<a id="sym-919680"></a>

## DFAsin

Shaders/Private/DoubleFloatOperations.ush, строка 771 · function

```
FFloatType DFAsin(FDFType V)
```

AST · строки 771–774

```
773 Возвращает asin(DFDemote(V))
```

<a id="sym-919681"></a>

## DFAcos

Shaders/Private/DoubleFloatOperations.ush, строка 776 · function

```
FFloatType DFAcos(FDFType V)
```

AST · строки 776–779

```
778 Возвращает acos(DFDemote(V))
```

<a id="sym-919682"></a>

## DFAtan

Shaders/Private/DoubleFloatOperations.ush, строка 781 · function

```
FFloatType DFAtan(FDFType V)
```

AST · строки 781–784

```
783 Возвращает atan(DFDemote(V))
```

<a id="sym-919683"></a>

## DFModf

Shaders/Private/DoubleFloatOperations.ush, строка 786 · function

```
FFloatType DFModf(FDFType V,out FDFType Integer)
```

AST · строки 786–801

```
788 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
789   Записывает в Integer.Low значение 0
790   Возвращает modf(V.High, Integer.High)
791   Ветка препроцессора — #else
792     Объявляет — FFloatType IntHigh;
793     Объявляет — FFloatType FracHigh = modf(V.High, IntHigh);
794     Объявляет — FFloatType IntLow;
795     Объявляет — FFloatType FracLow = modf(V.Low, IntLow);
796     Объявляет — FFloatType IntSum;
797     Объявляет — FFloatType FracSum = modf(FracHigh + FracLow, IntSum);
798     Записывает в Integer значение DFTwoSum(IntHigh, IntLow + IntSum)
799     Возвращает FracSum
```

<a id="sym-919684"></a>

## DFModfDemote

Shaders/Private/DoubleFloatOperations.ush, строка 803 · function

```
FFloatType DFModfDemote(FDFType V,out FFloatType Integer)
```

AST · строки 803–817

```
805 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
806   Возвращает modf(V.High, Integer)
807   Ветка препроцессора — #else
808     Объявляет — FFloatType IntHigh;
809     Объявляет — FFloatType FracHigh = modf(V.High, IntHigh);
810     Объявляет — FFloatType IntLow;
811     Объявляет — FFloatType FracLow = modf(V.Low, IntLow);
812     Объявляет — FFloatType IntSum;
813     Объявляет — FFloatType FracSum = modf(FracHigh + FracLow, IntSum);
814     Записывает в Integer значение IntHigh + IntLow + IntSum
815     Возвращает FracSum
```

<a id="sym-919685"></a>

## DFCeil

Shaders/Private/DoubleFloatOperations.ush, строка 819 · function

```
FDFType DFCeil(FDFType V)
```

AST · строки 819–831

```
821 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
822   Возвращает DFPromote(ceil(V.High))
823   Ветка препроцессора — #else
824     Объявляет — FFloatType IntHigh;
825     Объявляет — FFloatType FracHigh = modf(V.High, IntHigh);
826     Объявляет — FFloatType IntLow;
827     Объявляет — FFloatType FracLow = modf(V.Low, IntLow);
828     Обновляет IntLow операцией += с ceil(FracHigh + FracLow)
829     Возвращает DFTwoSum(IntHigh, IntLow)
```

<a id="sym-919686"></a>

## DFFloor

Shaders/Private/DoubleFloatOperations.ush, строка 833 · function

```
FDFType DFFloor(FDFType V)
```

AST · строки 833–845

```
835 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
836   Возвращает DFPromote(floor(V.High))
837   Ветка препроцессора — #else
838     Объявляет — FFloatType IntHigh;
839     Объявляет — FFloatType FracHigh = modf(V.High, IntHigh);
840     Объявляет — FFloatType IntLow;
841     Объявляет — FFloatType FracLow = modf(V.Low, IntLow);
842     Обновляет IntLow операцией += с floor(FracHigh + FracLow)
843     Возвращает DFTwoSum(IntHigh, IntLow)
```

<a id="sym-919687"></a>

## DFRound

Shaders/Private/DoubleFloatOperations.ush, строка 847 · function

```
FDFType DFRound(FDFType V)
```

AST · строки 847–863

```
849 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
850   Возвращает DFPromote(round(V.High))
851   Ветка препроцессора — #else
852     Объявляет — FFloatType Sign = DFSign(V);
853     Объявляет — FDFType VAbs = DFConstructor(Sign*V.High, Sign*V.Low);
855     Объявляет — FFloatType IntHigh;
856     Объявляет — FFloatType FracHigh = modf(VAbs.High, IntHigh);
857     Объявляет — FFloatType IntLow;
858     Объявляет — FFloatType FracLow = modf(VAbs.Low, IntLow);
860     Обновляет IntLow операцией += с floor(FracHigh + FracLow + 0.5)
861     Возвращает DFTwoSum(Sign * IntHigh, Sign * IntLow)
```

<a id="sym-919688"></a>

## DFTrunc

Shaders/Private/DoubleFloatOperations.ush, строка 865 · function

```
FDFType DFTrunc(FDFType V)
```

AST · строки 865–881

```
867 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
868   Возвращает DFPromote(trunc(V.High))
869   Ветка препроцессора — #else
870     Объявляет — FFloatType Sign = DFSign(V);
871     Объявляет — FDFType VAbs = DFConstructor(Sign*V.High, Sign*V.Low);
873     Объявляет — FFloatType IntHigh;
874     Объявляет — FFloatType FracHigh = modf(VAbs.High, IntHigh);
875     Объявляет — FFloatType IntLow;
876     Объявляет — FFloatType FracLow = modf(VAbs.Low, IntLow);
878     Обновляет IntLow операцией += с floor(FracHigh + FracLow)
879     Возвращает DFTwoSum(Sign * IntHigh, Sign * IntLow)
```

<a id="sym-919689"></a>

## DFFrac

Shaders/Private/DoubleFloatOperations.ush, строка 883 · function

```
FDFType DFFrac(FDFType V)
```

AST · строки 883–890

```
885 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
886   Возвращает DFPromote(frac(V.High))
887   Ветка препроцессора — #else
888     Возвращает DFSubtract(V, DFFloor(V))
```

<a id="sym-919690"></a>

## DFFracDemote

Shaders/Private/DoubleFloatOperations.ush, строка 896 · function

```
FFloatType DFFracDemote(FDFType V)
```

AST · строки 896–903

```
898 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
899   Возвращает frac(V.High)
900   Ветка препроцессора — #else
901     Возвращает frac(frac(V.High) + frac(V.Low))
```

<a id="sym-919691"></a>

## DFFmod

Shaders/Private/DoubleFloatOperations.ush, строка 907 · function

```
FDFType DFFmod(FDFType Lhs,FFloatType Rhs)
```

AST · строки 907–914

```
909 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
910   Возвращает DFPromote(fmod(Lhs.High, Rhs))
911   Ветка препроцессора — #else
912     Возвращает DFSubtract(Lhs, DFMultiply(DFTrunc(DFDivide(Lhs, Rhs)), Rhs))
```

<a id="sym-919692"></a>

## DFFmodDemote

Shaders/Private/DoubleFloatOperations.ush, строка 916 · function

```
FFloatType DFFmodDemote(FDFType Lhs,FFloatType Rhs)
```

AST · строки 916–925

```
918 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
919   Возвращает fmod(Lhs.High, Rhs)
920   Ветка препроцессора — #else
923     Возвращает DFSubtractDemote(Lhs, DFMultiply(DFTrunc(DFDivide(Lhs, Rhs)), Rhs))
```

<a id="sym-919693"></a>

## DFFmodByPow2Demote

Shaders/Private/DoubleFloatOperations.ush, строка 927 · function

```
FFloatType DFFmodByPow2Demote(FDFType Lhs,FFloatType Rhs)
```

AST · строки 927–934

```
929 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
930   Возвращает fmod(Lhs.High, Rhs)
931   Ветка препроцессора — #else
932     Возвращает DFFracDemote(DFDivideByPow2(Lhs, Rhs)) * Rhs
```

<a id="sym-919694"></a>

## DFLerp

Shaders/Private/DoubleFloatOperations.ush, строка 936 · function

```
FDFType DFLerp(FDFType Lhs,FDFType Rhs,FFloatType S)
```

AST · строки 936–943

```
938 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
939   Возвращает DFPromote(lerp(Lhs.High, Rhs.High, S))
940   Ветка препроцессора — #else
941     Возвращает DFTwoSum(lerp(Lhs.High, Rhs.High, S), lerp(Lhs.Low, Rhs.Low, S))
```

<a id="sym-919695"></a>

## DFSaturate

Shaders/Private/DoubleFloatOperations.ush, строка 945 · function

```
FDFType DFSaturate(FDFType V)
```

AST · строки 945–954

```
947 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
948   Возвращает DFPromote(saturate(V.High))
949   Ветка препроцессора — #else
950     Записывает в V значение DFSelect(DFLess(V, 1.0), V, 1.0)
951     Записывает в V значение DFSelect(DFLess(V, 0.0), 0.0, V)
952     Возвращает V
```

<a id="sym-919696"></a>

## DFSaturateDemote

Shaders/Private/DoubleFloatOperations.ush, строка 955 · function

```
FFloatType DFSaturateDemote(FDFType V)
```

AST · строки 955–955

```
955 Возвращает saturate(DFDemote(V))
```

<a id="sym-919697"></a>

## DFSmoothStep

Shaders/Private/DoubleFloatOperations.ush, строка 957 · function

```
FDFType DFSmoothStep(FDFType Lhs,FDFType Rhs,FDFType S)
```

AST · строки 957–965

```
959 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
960   Возвращает DFPromote(smoothstep(Lhs.High, Rhs.High, S.High))
961   Ветка препроцессора — #else
962     Объявляет — FDFType T = DFSaturate(DFDivide(DFSubtract(S, Lhs), DFSubtract(Rhs, Lhs)));
963     Возвращает DFMultiply(DFSqr(T), DFSubtract(3.0f, DFMultiplyByPow2(T, 2.0f)))
```

<a id="sym-919698"></a>

## DFSmoothStepDemote

Shaders/Private/DoubleFloatOperations.ush, строка 966 · function

```
FFloatType DFSmoothStepDemote(FDFType Lhs,FDFType Rhs,FDFType S)
```

AST · строки 966–974

```
968 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
969   Возвращает smoothstep(Lhs.High, Rhs.High, S.High)
970   Ветка препроцессора — #else
971     Объявляет — FFloatType T = DFSaturateDemote(DFDivide(DFSubtract(S, Lhs), DFSubtract(Rhs, Lhs)));
972     Возвращает T*T*(3.0f - (2.0f*T))
```

<a id="sym-919699"></a>

## DFStep

Shaders/Private/DoubleFloatOperations.ush, строка 976 · function

```
FFloatType DFStep(FDFType Lhs,FDFType Rhs)
```

AST · строки 976–976

```
976 Возвращает select(DFGreaterEqual(Rhs, Lhs), (FFloatType)1.0f, (FFloatType)0.0f)
```

<a id="sym-919700"></a>

## DFStep

Shaders/Private/DoubleFloatOperations.ush, строка 977 · function

```
FFloatType DFStep(FDFType Lhs,FFloatType Rhs)
```

AST · строки 977–977

```
977 Возвращает select(DFGreaterEqual(Rhs, Lhs), (FFloatType)1.0f, (FFloatType)0.0f)
```

<a id="sym-919701"></a>

## DFStep

Shaders/Private/DoubleFloatOperations.ush, строка 978 · function

```
FFloatType DFStep(FFloatType Lhs,FDFType Rhs)
```

AST · строки 978–978

```
978 Возвращает select(DFGreaterEqual(Rhs, Lhs), (FFloatType)1.0f, (FFloatType)0.0f)
```

<a id="sym-919702"></a>

## DFDdx

Shaders/Private/DoubleFloatOperations.ush, строка 982 · function

```
FDFType DFDdx(FDFType V)
```

AST · строки 982–982

```
982 Возвращает (FDFType)0
```

<a id="sym-919703"></a>

## DFDdy

Shaders/Private/DoubleFloatOperations.ush, строка 983 · function

```
FDFType DFDdy(FDFType V)
```

AST · строки 983–983

```
983 Возвращает (FDFType)0
```

<a id="sym-919704"></a>

## DFDdxDemote

Shaders/Private/DoubleFloatOperations.ush, строка 984 · function

```
FFloatType DFDdxDemote(FDFType V)
```

AST · строки 984–984

```
984 Возвращает (FFloatType)0
```

<a id="sym-919705"></a>

## DFDdyDemote

Shaders/Private/DoubleFloatOperations.ush, строка 985 · function

```
FFloatType DFDdyDemote(FDFType V)
```

AST · строки 985–985

```
985 Возвращает (FFloatType)0
```

<a id="sym-919706"></a>

## DFDdx

Shaders/Private/DoubleFloatOperations.ush, строка 988 · function

```
FDFType DFDdx(FDFType V)
```

AST · строки 988–995

```
990 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
991   Возвращает DFPromote(ddx(V.High))
992   Ветка препроцессора — #else
993     Возвращает DFTwoSum(ddx(V.High), ddx(V.Low))
```

<a id="sym-919707"></a>

## DFDdy

Shaders/Private/DoubleFloatOperations.ush, строка 997 · function

```
FDFType DFDdy(FDFType V)
```

AST · строки 997–1004

```
999 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
1000   Возвращает DFPromote(ddy(V.High))
1001   Ветка препроцессора — #else
1002     Возвращает DFTwoSum(ddy(V.High), ddy(V.Low))
```

<a id="sym-919708"></a>

## DFDdxDemote

Shaders/Private/DoubleFloatOperations.ush, строка 1006 · function

```
FFloatType DFDdxDemote(FDFType V)
```

AST · строки 1006–1013

```
1008 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
1009   Возвращает ddx(V.High)
1010   Ветка препроцессора — #else
1011     Возвращает ddx(V.High) + ddx(V.Low)
```

<a id="sym-919709"></a>

## DFDdyDemote

Shaders/Private/DoubleFloatOperations.ush, строка 1015 · function

```
FFloatType DFDdyDemote(FDFType V)
```

AST · строки 1015–1022

```
1017 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
1018   Возвращает ddy(V.High)
1019   Ветка препроцессора — #else
1020     Возвращает ddy(V.High) + ddy(V.Low)
```

<a id="sym-919710"></a>

## DFBroadcastFunc

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 12 · prototype

```
FDFType DFBroadcastFunc(FDFScalar V)
```

[Разбор связанной реализации](symbols-0920.md#sym-919723)

<a id="sym-919711"></a>

## DFBroadcastFunc

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 13 · prototype

```
FFloatType DFBroadcastFunc(float V)
```

[Разбор связанной реализации](symbols-0920.md#sym-919724)

<a id="sym-919712"></a>

## DFGetComponent

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 14 · prototype

```
FDFScalar DFGetComponent(FDFType V,int C)
```

[Разбор связанной реализации](symbols-0920.md#sym-919722)

<a id="sym-919713"></a>

## DFNegate

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 15 · prototype

```
FDFType DFNegate(FDFType In)
```

Реализация для этой записи пока не установлена.

<a id="sym-919714"></a>

## DECLARE_VEC_VEC_OP

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 16 · prototype

```
DECLARE_VEC_VEC_OP(DFAdd)
```

[Одноимённые определения макроса](macros.md#macro-384)

<a id="sym-919715"></a>

## DECLARE_VEC_VEC_OP

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 17 · prototype

```
DECLARE_VEC_VEC_OP(DFSubtract)
```

[Одноимённые определения макроса](macros.md#macro-384)

<a id="sym-919716"></a>

## DECLARE_VEC_VEC_OP

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 18 · prototype

```
DECLARE_VEC_VEC_OP(DFMultiply)
```

[Одноимённые определения макроса](macros.md#macro-384)

<a id="sym-919717"></a>

## DECLARE_VEC_VEC_OP

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 19 · prototype

```
DECLARE_VEC_VEC_OP(DFDivide)
```

[Одноимённые определения макроса](macros.md#macro-384)

<a id="sym-919718"></a>

## DFGreater

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 20 · prototype

```
FBoolType DFGreater(FDFType Lhs,FFloatType Rhs)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 616](symbols-0920.md#sym-919658)

<a id="sym-919719"></a>

## DFLess

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 21 · prototype

```
FBoolType DFLess(FDFType Lhs,FFloatType Rhs)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 615](symbols-0920.md#sym-919657)

<a id="sym-919720"></a>

## DFDemote

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 22 · prototype

```
FFloatType DFDemote(FDFType In)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 461](symbols-0920.md#sym-919636) · [строка 478](symbols-0920.md#sym-919637) · [строка 167](symbols-0920.md#sym-919731) · [строка 176](symbols-0920.md#sym-919733)

<a id="sym-919721"></a>

## FDFType::Demote

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 51 · function

```
FFloatType FDFType::Demote()
```

Возвращает результат DFDemote с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает DFDemote(this)
```

<a id="sym-919722"></a>

## DFGetComponent

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 58 · function

```
FDFScalar DFGetComponent(FDFType V,int C)
```

Возвращает результат MakeDFScalar с аргументами V.High[C], V.Low[C]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает MakeDFScalar(V.High[C], V.Low[C])
```

<a id="sym-919723"></a>

## DFBroadcastFunc

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 62 · function

```
FDFType DFBroadcastFunc(FDFScalar V)
```

AST · строки 62–67

```
64 Объявляет — const FFloatType High = V.High;
65 Объявляет — const FFloatType Low = V.Low;
66 Возвращает DFConstructor(High, Low)
```

<a id="sym-919724"></a>

## DFBroadcastFunc

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 69 · function

```
FFloatType DFBroadcastFunc(float V)
```

AST · строки 69–73

```
71 Объявляет — const FFloatType Single = V;
72 Возвращает Single
```

<a id="sym-919725"></a>

## DEFINE_BROADCASTED_OP

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 85 · function

```
DEFINE_BROADCASTED_OP(FDFType,DFAdd)
```

Границы Ctags · строки 85–106

```
104 Объявляет — FFloatType RhsVect = Rhs;
105 Возвращает DFDivideByPow2(Lhs, RhsVect)
```

<a id="sym-919726"></a>

## DFVectorSum

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 108 · function

```
FDFScalar DFVectorSum(FDFType V)
```

AST с фрагментами · строки 108–127

```
110 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
111   Объявляет — float Result = V.High[0] + V.High[1];
112   Фрагмент с неоднозначным синтаксисом — [unroll]
113   Цикл — for (int i = 2; i < GNumComponents; ++i)
115     Записывает в Result значение Result + V.High[i]
117   Возвращает DFPromote(Result)
118   Ветка препроцессора — #else
119     Объявляет — FDFScalar Result = DFAdd(DFGetComponent(V, 0), DFGetComponent(V, 1));
120     Фрагмент с неоднозначным синтаксисом — [unroll]
121     Цикл — for (int i = 2; i < GNumComponents; ++i)
123       Записывает в Result значение DFAdd(Result, DFGetComponent(V, i))
125     Возвращает Result
```

<a id="sym-919727"></a>

## DFFastVectorSum

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 129 · function

```
FDFScalar DFFastVectorSum(FDFType V)
```

AST с фрагментами · строки 129–142

```
131 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
132   Возвращает DFVectorSum(V)
133   Ветка препроцессора — #else
134     Объявляет — FDFScalar Result = DFFastAdd(DFGetComponent(V, 0), DFGetComponent(V, 1));
135     Фрагмент с неоднозначным синтаксисом — [unroll]
136     Цикл — for (int i = 2; i < GNumComponents; ++i)
138       Записывает в Result значение DFFastAdd(Result, DFGetComponent(V, i))
140     Возвращает Result
```

<a id="sym-919728"></a>

## DFDot

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 144 · function

```
FDFScalar DFDot(FDFType Lhs,FFloatType Rhs)
```

AST · строки 144–151

```
146 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
147   Возвращает DFPromote(dot(Lhs.High, Rhs))
148   Ветка препроцессора — #else
149     Возвращает DFFastVectorSum(DFMultiply(Lhs, Rhs))
```

<a id="sym-919729"></a>

## DFDot

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 152 · function

```
FDFScalar DFDot(FFloatType Lhs,FDFType Rhs)
```

Возвращает результат DFDot с аргументами Rhs, Lhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает DFDot(Rhs, Lhs)
```

<a id="sym-919730"></a>

## DFDot

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 153 · function

```
FDFScalar DFDot(FDFType Lhs,FDFType Rhs)
```

AST · строки 153–160

```
155 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
156   Возвращает DFPromote(dot(Lhs.High, Rhs.High))
157   Ветка препроцессора — #else
158     Возвращает DFFastVectorSum(DFMultiply(Lhs, Rhs))
```

<a id="sym-919731"></a>

## DFDotDemote

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 162 · function

```
FFloatType DFDotDemote(FDFType Lhs,FFloatType Rhs)
```

AST · строки 162–169

```
164 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
165   Возвращает dot(Lhs.High, Rhs)
166   Ветка препроцессора — #else
167     Возвращает DFDemote(DFFastVectorSum(DFMultiply(Lhs, Rhs)))
```

<a id="sym-919732"></a>

## DFDotDemote

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 170 · function

```
FFloatType DFDotDemote(FFloatType Lhs,FDFType Rhs)
```

Возвращает результат DFDotDemote с аргументами Rhs, Lhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–170

```
170 Возвращает DFDotDemote(Rhs, Lhs)
```

<a id="sym-919733"></a>

## DFDotDemote

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 171 · function

```
FFloatType DFDotDemote(FDFType Lhs,FDFType Rhs)
```

AST · строки 171–178

```
173 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
174   Возвращает dot(Lhs.High, Rhs.High)
175   Ветка препроцессора — #else
176     Возвращает DFDemote(DFFastVectorSum(DFMultiply(Lhs, Rhs)))
```

<a id="sym-919734"></a>

## DFLengthSqr

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 180 · function

```
FDFScalar DFLengthSqr(FFloatType V)
```

AST · строки 180–187

```
182 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
183   Возвращает DFPromote(dot(V, V))
184   Ветка препроцессора — #else
185     Возвращает DFFastVectorSum(DFSqr(V))
```

<a id="sym-919735"></a>

## DFLength

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 189 · function

```
FDFScalar DFLength(FFloatType V)
```

AST · строки 189–196

```
191 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
192   Возвращает DFPromote(length(V))
193   Ветка препроцессора — #else
194     Возвращает DFSqrt(DFLengthSqr(V))
```

<a id="sym-919736"></a>

## DFLengthSqr

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 200 · function

```
FDFScalar DFLengthSqr(FDFType V)
```

AST · строки 200–207

```
202 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
203   Возвращает DFPromote(dot(V.High, V.High))
204   Ветка препроцессора — #else
205     Возвращает DFFastVectorSum(DFSqr(V))
```

<a id="sym-919737"></a>

## DFLength

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 208 · function

```
FDFScalar DFLength(FDFType V)
```

AST · строки 208–215

```
210 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
211   Возвращает DFPromote(length(V.High))
212   Ветка препроцессора — #else
213     Возвращает DFSqrt(DFLengthSqr(V))
```

<a id="sym-919738"></a>

## DFLengthDemote

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 217 · function

```
float DFLengthDemote(FDFType V)
```

AST · строки 217–224

```
219 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
220   Возвращает length(V.High)
221   Ветка препроцессора — #else
222     Возвращает DFSqrtDemote(DFLengthSqr(V))
```

<a id="sym-919739"></a>

## DFRcpLengthDemote

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 226 · function

```
float DFRcpLengthDemote(FDFType V)
```

AST · строки 226–233

```
228 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
229   Возвращает rcp(length(V.High))
230   Ветка препроцессора — #else
231     Возвращает DFRsqrtDemote(DFLengthSqr(V))
```

<a id="sym-919740"></a>

## DFNormalize

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 235 · function

```
FDFType DFNormalize(FFloatType V)
```

AST · строки 235–242

```
237 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
238   Возвращает DFPromote(normalize(V))
239   Ветка препроцессора — #else
240     Возвращает DFDivide(V, DFBroadcastFunc(DFLength(V)))
```

<a id="sym-919741"></a>

## DFNormalize

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 244 · function

```
FDFType DFNormalize(FDFType V)
```

AST · строки 244–251

```
246 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
247   Возвращает DFPromote(normalize(V.High))
248   Ветка препроцессора — #else
249     Возвращает DFFastDivide(V, DFLength(V))
```

<a id="sym-919742"></a>

## DFNormalizeDemote

Shaders/Private/DoubleFloatVectorDefinition.ush, строка 253 · function

```
FFloatType DFNormalizeDemote(FDFType V)
```

AST · строки 253–260

```
255 Ветка препроцессора — #if UE_DF_FORCE_FP32_OPS
256   Возвращает normalize(V.High)
257   Ветка препроцессора — #else
258     Возвращает V.High / length(V.High)
```

<a id="sym-919743"></a>

## GetDeviceZ

Shaders/Private/DownsampleDepthPixelShader.usf, строка 33 · function

```
float GetDeviceZ(float2 UV)
```

AST · строки 33–36

```
35 Возвращает DepthTexture.Sample(GlobalPointClampedSampler, min(UV, SourceMaxUV))
```

<a id="sym-919744"></a>

## TDual::operator +

Shaders/Private/DualNumber.ush, строка 11 · function

```
TDual<T> TDual::operator +(T B)
```

AST · строки 11–18

```
13 Объявляет — TDual<T> R;
14 Записывает в R.Value значение Value + B
15 Записывает в R.Value_dx значение Value_dx
16 Записывает в R.Value_dy значение Value_dy
17 Возвращает R
```

<a id="sym-919745"></a>

## TDual::operator -

Shaders/Private/DualNumber.ush, строка 20 · function

```
TDual<T> TDual::operator -(T B)
```

AST · строки 20–27

```
22 Объявляет — TDual<T> R;
23 Записывает в R.Value значение Value - B
24 Записывает в R.Value_dx значение Value_dx
25 Записывает в R.Value_dy значение Value_dy
26 Возвращает R
```

<a id="sym-919746"></a>

## TDual::operator *

Shaders/Private/DualNumber.ush, строка 29 · function

```
TDual<T> TDual::operator *(T B)
```

AST · строки 29–36

```
31 Объявляет — TDual<T> R;
32 Записывает в R.Value значение Value * B
33 Записывает в R.Value_dx значение Value_dx * B
34 Записывает в R.Value_dy значение Value_dy * B
35 Возвращает R
```

<a id="sym-919747"></a>

## TDual::operator +

Shaders/Private/DualNumber.ush, строка 38 · function

```
TDual<T> TDual::operator +(TDual<T> B)
```

AST · строки 38–45

```
40 Объявляет — TDual<T> R;
41 Записывает в R.Value значение Value + B.Value
42 Записывает в R.Value_dx значение Value_dx + B.Value_dx
43 Записывает в R.Value_dy значение Value_dy + B.Value_dy
44 Возвращает R
```

<a id="sym-919748"></a>

## TDual::operator -

Shaders/Private/DualNumber.ush, строка 47 · function

```
TDual<T> TDual::operator -(TDual<T> B)
```

AST · строки 47–54

```
49 Объявляет — TDual<T> R;
50 Записывает в R.Value значение Value - B.Value
51 Записывает в R.Value_dx значение Value_dx - B.Value_dx
52 Записывает в R.Value_dy значение Value_dy - B.Value_dy
53 Возвращает R
```

<a id="sym-919749"></a>

## TDual::operator *

Shaders/Private/DualNumber.ush, строка 56 · function

```
TDual<T> TDual::operator *(TDual<T> B)
```

AST · строки 56–63

```
58 Объявляет — TDual<T> R;
59 Записывает в R.Value значение Value * B.Value
60 Записывает в R.Value_dx значение Value_dx * B.Value + Value * B.Value_dx
61 Записывает в R.Value_dy значение Value_dy * B.Value + Value * B.Value_dy
62 Возвращает R
```

<a id="sym-919750"></a>

## TDual::operator /

Shaders/Private/DualNumber.ush, строка 65 · function

```
TDual<T> TDual::operator /(TDual<T> B)
```

AST · строки 65–75

```
67 Объявляет — TDual<T> R;
68 Записывает в R.Value значение Value / B.Value
69 Объявляет — T Denom = rcp(B.Value * B.Value);
70 Объявляет — T dFdA = B.Value * Denom;
71 Объявляет — T dFdB = -Value * Denom;
72 Записывает в R.Value_dx значение dFdA * Value_dx + dFdB * B.Value_dx
73 Записывает в R.Value_dy значение dFdA * Value_dy + dFdB * B.Value_dy
74 Возвращает R
```

<a id="sym-919751"></a>

## GetDeferredLightTranslatedWorldPosition

Shaders/Private/DynamicLightingCommon.ush, строка 11 · function

```
float3 GetDeferredLightTranslatedWorldPosition()
```

AST · строки 11–14

```
13 Возвращает DeferredLightUniforms.TranslatedWorldPosition
```

<a id="sym-919752"></a>

## RadialAttenuationMask

Shaders/Private/DynamicLightingCommon.ush, строка 20 · function

```
float RadialAttenuationMask(float3 WorldLightVector)
```

AST · строки 20–24

```
22 Объявляет — float NormalizeDistanceSquared = dot(WorldLightVector, WorldLightVector);
23 Возвращает 1.0f - saturate(NormalizeDistanceSquared)
```

<a id="sym-919753"></a>

## RadialAttenuation

Shaders/Private/DynamicLightingCommon.ush, строка 25 · function

```
float RadialAttenuation(float3 WorldLightVector,half FalloffExponent)
```

AST · строки 25–50

```
28 Возвращает pow(RadialAttenuationMask(WorldLightVector), FalloffExponent)
```

<a id="sym-919754"></a>

## SpotAttenuationMask

Shaders/Private/DynamicLightingCommon.ush, строка 58 · function

```
float SpotAttenuationMask(float3 L,float3 SpotDirection,float2 SpotAngles)
```

AST · строки 58–61

```
60 Возвращает saturate((dot(L, -SpotDirection) - SpotAngles.x) * SpotAngles.y)
```

<a id="sym-919755"></a>

## SpotAttenuation

Shaders/Private/DynamicLightingCommon.ush, строка 62 · function

```
float SpotAttenuation(float3 L,float3 SpotDirection,float2 SpotAngles)
```

AST · строки 62–66

```
64 Объявляет — float ConeAngleFalloff = Square(SpotAttenuationMask(L, SpotDirection, SpotAngles));
65 Возвращает ConeAngleFalloff
```

<a id="sym-919756"></a>

## GetNormalizedLightVector

Shaders/Private/DynamicLightingCommon.ush, строка 68 · function

```
float3 GetNormalizedLightVector(float3 TranslatedWorldPosition)
```

AST · строки 68–78

```
71 Объявляет — float3 Ret = DeferredLightUniforms.Direction;
73 Ветка препроцессора — #if RADIAL_ATTENUATION
74   Записывает в Ret значение normalize(GetDeferredLightTranslatedWorldPosition() - TranslatedWorldPosition)
77 Возвращает Ret
```

<a id="sym-919757"></a>

## GetLightInfluenceMask

Shaders/Private/DynamicLightingCommon.ush, строка 80 · function

```
float GetLightInfluenceMask(float3 TranslatedWorldPosition)
```

AST · строки 80–107

```
82 Объявляет — float LightMask = 1;
84 Если (DeferredLightUniforms.InvRadius > 0)
86   Объявляет — float3 ToLight = GetDeferredLightTranslatedWorldPosition() - TranslatedWorldPosition;
87   Объявляет — float DistanceSqr = dot(ToLight, ToLight);
88   Объявляет — float3 L = ToLight * rsqrt(DistanceSqr);
90   Если (DeferredLightUniforms.FalloffExponent == 0)
92     Записывает в LightMask значение saturate(1 - Square(DistanceSqr * Square(DeferredLightUniforms.InvRadius)))
95   Иначе
97     Записывает в LightMask значение RadialAttenuationMask(ToLight * DeferredLightUniforms.InvRadius)
100   Если (DeferredLightUniforms.SpotAngles.x > -2.0f)
102     Обновляет LightMask операцией *= с SpotAttenuationMask(L, -DeferredLightUniforms.Direction, DeferredLightUniforms.SpotAngles)
106 Возвращает LightMask > 0.0f ? 1.0f : 0.0f
```

<a id="sym-919758"></a>

## LoadDynamicMeshBounds

Shaders/Private/DynamicMeshBounds.ush, строка 13 · function

```
bool LoadDynamicMeshBounds(int DynamicMeshBoundsIndex,inout float3 LocalBoundsCenter,inout float3 LocalBoundsExtent)
```

AST · строки 13–31

```
15 Ветка препроцессора — #if ENABLE_DYNAMIC_MESH_BOUNDS && COMPILER_SUPPORTS_WAVE_VOTE
17   Если (DynamicMeshBoundsIndex >= 0 && DynamicMeshBoundsIndex < DynamicMeshBoundsMax)
19     Объявляет — float3 DynMin = float3(DynamicMeshBoundsBuffer[DynamicMeshBoundsIndex * 2 + 0].xyz);
20     Объявляет — float3 DynMax = float3(DynamicMeshBoundsBuffer[DynamicMeshBoundsIndex * 2 + 1].xyz);
22     Если (DynMin.x <= DynMax.x)
24       Записывает в LocalBoundsCenter значение (DynMin + DynMax) * 0.5f
25       Записывает в LocalBoundsExtent значение (DynMax - DynMin) * 0.5f
26       Возвращает true
30 Возвращает false
```

<a id="sym-919759"></a>

## EtcLuminance

Shaders/Private/ETCCompressionCommon.ush, строка 17 · function

```
float EtcLuminance(in float3 c)
```

AST · строки 17–20

```
19 Возвращает dot(c, float3(0.3f, 0.5f, 0.2f))
```

<a id="sym-919760"></a>

## EtcPackColorBits

Shaders/Private/ETCCompressionCommon.ush, строка 22 · function

```
uint EtcPackColorBits(in float3 FloatColor)
```

AST · строки 22–27

```
24 Объявляет — uint3 ColorScaled = uint3(round(saturate(FloatColor) * 255.f));
25 Объявляет — uint ColorPacked = (ColorScaled.r & 0x000000f8) | ((ColorScaled.g & 0x000000f8) << 8u) | ((ColorScaled.b & 0x000000f8) << 16u);
26 Возвращает ColorPacked
```

<a id="sym-919761"></a>

## EtcSwapEndian32

Shaders/Private/ETCCompressionCommon.ush, строка 29 · function

```
uint EtcSwapEndian32(in uint x)
```

AST · строки 29–36

```
31 Возвращает ((x & 0x0000ff) << 24u) | ((x & 0x00ff00) << 8u) | ((x & 0xff0000) >> 8u) | (x >> 24u)
```

<a id="sym-919762"></a>

## EtcGetYCoCgScale

Shaders/Private/ETCCompressionCommon.ush, строка 40 · function

```
float EtcGetYCoCgScale(float2 MinCoCg,float2 MaxCoCg)
```

AST · строки 40–48

```
42 Записывает в MinCoCg значение abs(MinCoCg - 128.f / 255.f)
43 Записывает в MaxCoCg значение abs(MaxCoCg - 128.f / 255.f)
45 Объявляет — float MaxComponent = max(max(MinCoCg.x, MinCoCg.y), max(MaxCoCg.x, MaxCoCg.y));
47 Возвращает (MaxComponent < 32.f / 255.f) ? 4.f : (MaxComponent < 64.f / 255.f) ? 2.f : 1.f
```

<a id="sym-919763"></a>

## EtcApplyYCoCgScale

Shaders/Private/ETCCompressionCommon.ush, строка 50 · function

```
void EtcApplyYCoCgScale(inout float2 CoCg,float Scale)
```

AST · строки 50–53

```
52 Записывает в CoCg значение (CoCg - 128.f / 255.f) * Scale + 128.f / 255.f
```

<a id="sym-919764"></a>

## EtcGetBlockWeights

Shaders/Private/ETCCompressionCommon.ush, строка 55 · function

```
uint EtcGetBlockWeights(in float3 Block[16],in float3 BaseColor,in uint TableIdx)
```

AST · строки 55–94

```
62 Объявляет — uint BlockWeights = 0;
64 Объявляет — float Distance0 = EtcParameters.RGB_DISTANCE_TABLES[TableIdx].z / 255.f;
65 Объявляет — float Distance1 = EtcParameters.RGB_DISTANCE_TABLES[TableIdx].w / 255.f;
67 Объявляет — float BaseLum = EtcLuminance(BaseColor);
68 Объявляет — float Lum1 = min(1.f, BaseLum + Distance1);
69 Объявляет — float Lum0 = BaseLum + Distance0;
70 Объявляет — float Lum3 = max(0.f, BaseLum - Distance1);
71 Объявляет — float Lum2 = BaseLum - Distance0;
73 Цикл — for (uint Y = 0; Y < 4; ++Y)
75   Цикл — for (uint X = 0; X < 4; ++X)
77     Объявляет — float3 Color = Block[4u * Y + X];
78     Объявляет — float ColorLum = EtcLuminance(Color);
79     Объявляет — uint EncIndex = 0u;
80     Если (ColorLum < BaseLum || ColorLum == 0.f)
82       Записывает в EncIndex значение (ColorLum - Lum3) < (Lum2 - ColorLum) ? 3u : 2u
84     Иначе
86       Записывает в EncIndex значение (Lum1 - ColorLum) < (ColorLum - Lum0) ? 1u : 0u
89     Объявляет — uint IndexInBlock = X * 4u + Y;
90     Обновляет BlockWeights операцией |= с ((EncIndex & 1u) << IndexInBlock) | ((EncIndex >> 1u) << (16u + IndexInBlock))
93 Возвращает BlockWeights
```

<a id="sym-919765"></a>

## EtcSelectRGBTableIndex

Shaders/Private/ETCCompressionCommon.ush, строка 96 · function

```
uint EtcSelectRGBTableIndex(float LuminanceR)
```

AST · строки 96–129

```
99 Объявляет — float Range = LuminanceR*255.f + 1.f;
100 Если (Range < 8.0)
102   Возвращает 0u
104 Иначе
104   Если (Range < 17.0)
106     Возвращает 1u
108   Иначе
108     Если (Range < 29.0)
110       Возвращает 2u
112     Иначе
112       Если (Range < 42.0)
114         Возвращает 3u
116       Иначе
116         Если (Range < 60.0)
118           Возвращает 4u
120         Иначе
120           Если (Range < 80.0)
122             Возвращает 5u
124           Иначе
124             Если (Range < 106.0)
126               Возвращает 6u
128 Возвращает 7u
```

<a id="sym-919766"></a>

## CompressBlock_ETC1S

Shaders/Private/ETCCompressionCommon.ush, строка 131 · function

```
uint2 CompressBlock_ETC1S(in float3 Block[16],bool bSRGB,bool bCoCg)
```

AST · строки 131–176

```
134 Объявляет — uint FlipBit = 0u;
135 Объявляет — uint BlockModeBits = (BLOCK_MODE_DIFFERENTIAL << 25u);
137 Объявляет — float3 BaseColorMin = 1;
138 Объявляет — float3 BaseColorMax = 0;
139 Объявляет — float3 BaseColorAvg = 0;
140 Цикл — for (int i = 0; i < 16; ++i)
142   Записывает в BaseColorMin значение min(BaseColorMin, Block[i])
143   Записывает в BaseColorMax значение max(BaseColorMax, Block[i])
144   Записывает в BaseColorAvg значение BaseColorAvg + Block[i]
146 Записывает в BaseColorAvg значение BaseColorAvg / 16.f
148 Объявляет — float3 BaseColor = (bSRGB ? LinearToSrgb(BaseColorAvg) : BaseColorAvg);
150 Объявляет — uint ColorBits = 0u;
151 Если (bCoCg)
153   Объявляет — float CoCgScale = EtcGetYCoCgScale(BaseColorMin.xy, BaseColorMax.xy);
154   Вызывает EtcApplyYCoCgScale(BaseColor.xy, CoCgScale)
155   Записывает в ColorBits значение EtcPackColorBits(BaseColor)
156   Обновляет ColorBits операцией |= с (((uint)CoCgScale - 1) << 19u)
158 Иначе
160   Записывает в ColorBits значение EtcPackColorBits(BaseColor)
163 Объявляет — float LumMin = EtcLuminance(BaseColorMin);
164 Объявляет — float LumMax = EtcLuminance(BaseColorMax);
165 Объявляет — float LumRange = (LumMax - LumMin) * 0.5f;
167 Объявляет — uint BlockTableIdx = EtcSelectRGBTableIndex(LumRange);
168 Объявляет — uint BlockWeights = EtcGetBlockWeights(Block, BaseColorAvg, BlockTableIdx);
172 Объявляет — uint ModeBits = (BlockTableIdx << 29u) | (BlockTableIdx << 26u) | (BlockModeBits) | (FlipBit << 24u) | ColorBits;
173 Объявляет — uint IndexBits = EtcSwapEndian32(BlockWeights);
175 Возвращает uint2(ModeBits, IndexBits)
```

<a id="sym-919767"></a>

## CompressBlock_ETC2_SRGB

Shaders/Private/ETCCompressionCommon.ush, строка 178 · function

```
uint2 CompressBlock_ETC2_SRGB(in float3 Block[16])
```

AST · строки 178–183

```
180 Объявляет — const bool bSRGB = true;
181 Объявляет — const bool bCoCg = false;
182 Возвращает CompressBlock_ETC1S(Block, bSRGB, bCoCg)
```

<a id="sym-919768"></a>

## CompressBlock_ETC2_RGB

Shaders/Private/ETCCompressionCommon.ush, строка 185 · function

```
uint2 CompressBlock_ETC2_RGB(in float3 Block[16])
```

AST · строки 185–190

```
187 Объявляет — const bool bSRGB = false;
188 Объявляет — const bool bCoCg = false;
189 Возвращает CompressBlock_ETC1S(Block, bSRGB, bCoCg)
```

<a id="sym-919769"></a>

## SelectAlphaMod

Shaders/Private/ETCCompressionCommon.ush, строка 192 · function

```
void SelectAlphaMod(in float SourceAlpha,in float EncodedAlpha,int IndexInTable,inout int SelectedIndex,inout float MinDif)
```

AST · строки 192–200

```
194 Объявляет — float Dif = abs(EncodedAlpha - SourceAlpha);
195 Если (Dif < MinDif)
197   Записывает в MinDif значение Dif
198   Записывает в SelectedIndex значение IndexInTable
```

<a id="sym-919770"></a>

## CompressBlock_ETC2_Alpha

Shaders/Private/ETCCompressionCommon.ush, строка 202 · function

```
uint2 CompressBlock_ETC2_Alpha(in float BlockA[16])
```

AST · строки 202–289

```
204 Объявляет — float MinAlpha = 1.f;
205 Объявляет — float MaxAlpha = 0.f;
206 Цикл — for (int k = 0; k < 16; ++k)
208   Объявляет — float A = BlockA[k];
209   Записывает в MinAlpha значение min(A, MinAlpha)
210   Записывает в MaxAlpha значение max(A, MaxAlpha)
213 Записывает в MinAlpha значение round(MinAlpha*255.f)
214 Записывает в MaxAlpha значение round(MaxAlpha*255.f)
216 Объявляет — float AlphaRange = MaxAlpha - MinAlpha;
217 Объявляет — const float MidRange = 21.f;
218 Объявляет — float Multiplier = clamp(round(AlphaRange/MidRange), 1.f, 15.f);
220 Объявляет — int TableIdx = 0;
221 Объявляет — float4 TableValueNeg = float4(0,0,0,0);
222 Объявляет — float4 TableValuePos = float4(0,0,0,0);
226 Объявляет — const int TablesToTest[5] = {15,11,6,2,0};
227 Цикл — for (int i = 0; i < 5; ++i)
229   Записывает в TableIdx значение TablesToTest[i]
230   Записывает в TableValuePos значение EtcParameters.ALPHA_DISTANCE_TABLES[TableIdx]
232   Объявляет — float TableRange = (TableValuePos.w*2 + 1)*Multiplier;
233   Объявляет — float Dif = TableRange - AlphaRange;
234   Если (Dif > 0.f)
236     Выходит из ближайшего цикла или switch — break;
239 Записывает в TableValueNeg значение -(TableValuePos + float4(1,1,1,1))
241 Обновляет TableValuePos операцией *= с Multiplier
242 Обновляет TableValueNeg операцией *= с Multiplier
245 Объявляет — float BaseValue = clamp(round(-TableValueNeg.w + MinAlpha), 0.f, 255.f);
247 Записывает в TableValueNeg значение TableValueNeg + BaseValue.xxxx
248 Записывает в TableValuePos значение TableValuePos + BaseValue.xxxx
249 Объявляет — uint2 BlockWeights = 0;
251 Цикл — for (int PixelIndex = 0; PixelIndex < 16; ++PixelIndex)
253   Объявляет — float Alpha = BlockA[PixelIndex]*255.f;
254   Объявляет — int SelectedIndex = 0;
255   Объявляет — float MinDif = 100000.f;
257   Если (Alpha < TableValuePos.x)
259     Вызывает SelectAlphaMod(Alpha, TableValueNeg.x, 0, SelectedIndex, MinDif)
260     Вызывает SelectAlphaMod(Alpha, TableValueNeg.y, 1, SelectedIndex, MinDif)
261     Вызывает SelectAlphaMod(Alpha, TableValueNeg.z, 2, SelectedIndex, MinDif)
262     Вызывает SelectAlphaMod(Alpha, TableValueNeg.w, 3, SelectedIndex, MinDif)
264   Иначе
266     Вызывает SelectAlphaMod(Alpha, TableValuePos.x, 4, SelectedIndex, MinDif)
267     Вызывает SelectAlphaMod(Alpha, TableValuePos.y, 5, SelectedIndex, MinDif)
268     Вызывает SelectAlphaMod(Alpha, TableValuePos.z, 6, SelectedIndex, MinDif)
269     Вызывает SelectAlphaMod(Alpha, TableValuePos.w, 7, SelectedIndex, MinDif)
273   Объявляет — int TransposedIndex = (PixelIndex >> 2) | ((PixelIndex & 3) << 2);
274   Объявляет — int StartBit = (15 - TransposedIndex) * 3;
275   Обновляет BlockWeights.x операцией |= с (StartBit < 32) ? SelectedIndex << StartBit : 0
276   Объявляет — int ShiftRight = (StartBit == 30) ? 2 : 0;
277   Объявляет — int ShiftLeft = (StartBit >= 32) ? StartBit - 32 : 0;
278   Обновляет BlockWeights.y операцией |= с (StartBit >= 30) ? (SelectedIndex >> ShiftRight) << ShiftLeft : 0
281 Объявляет — int MultiplierInt = Multiplier;
282 Объявляет — int BaseValueInt = BaseValue;
284 Объявляет — uint2 AlphaBits;
285 Записывает в AlphaBits.x значение EtcSwapEndian32(BlockWeights.y | (TableIdx << 16) | (MultiplierInt << 20) | (BaseValueInt << 24))
286 Записывает в AlphaBits.y значение EtcSwapEndian32(BlockWeights.x)
288 Возвращает AlphaBits
```

<a id="sym-919771"></a>

## CompressBlock_ETC2_RGBA

Shaders/Private/ETCCompressionCommon.ush, строка 291 · function

```
uint4 CompressBlock_ETC2_RGBA(in float3 BlockRGB[16],in float BlockA[16])
```

AST · строки 291–296

```
293 Объявляет — uint2 CompressedRGB = CompressBlock_ETC2_RGB(BlockRGB);
294 Объявляет — uint2 CompressedAlpha = CompressBlock_ETC2_Alpha(BlockA);
295 Возвращает uint4(CompressedAlpha, CompressedRGB)
```

<a id="sym-919772"></a>

## CompressBlock_ETC2_SRGBA

Shaders/Private/ETCCompressionCommon.ush, строка 298 · function

```
uint4 CompressBlock_ETC2_SRGBA(in float3 BlockRGB[16],in float BlockA[16])
```

AST · строки 298–303

```
300 Объявляет — uint2 CompressedRGB = CompressBlock_ETC2_SRGB(BlockRGB);
301 Объявляет — uint2 CompressedAlpha = CompressBlock_ETC2_Alpha(BlockA);
302 Возвращает uint4(CompressedAlpha, CompressedRGB)
```

<a id="sym-919773"></a>

## CompressBlock_ETC2_YCoCg

Shaders/Private/ETCCompressionCommon.ush, строка 305 · function

```
uint4 CompressBlock_ETC2_YCoCg(in float3 BlockRGB[16])
```

AST · строки 305–320

```
307 Объявляет — float BlockY[16];
308 Цикл — for (int i = 0; i < 16; ++i)
310   Объявляет — float3 YCoCg = RGB2YCoCg(BlockRGB[i]);
311   Записывает в BlockRGB[i] значение float3(YCoCg.yz, 0.0)
312   Записывает в BlockY[i] значение YCoCg.x
315 Объявляет — const bool bSRGB = false;
316 Объявляет — const bool bCoCg = true;
317 Объявляет — uint2 CompressedRGB = CompressBlock_ETC1S(BlockRGB, bSRGB, bCoCg);
318 Объявляет — uint2 CompressedAlpha = CompressBlock_ETC2_Alpha(BlockY);
319 Возвращает uint4(CompressedAlpha, CompressedRGB)
```

<a id="sym-919774"></a>

## CompressBlock_ETC2_RG

Shaders/Private/ETCCompressionCommon.ush, строка 322 · function

```
uint4 CompressBlock_ETC2_RG(in float BlockU[16],in float BlockV[16])
```

AST · строки 322–327

```
324 Объявляет — uint2 R = CompressBlock_ETC2_Alpha(BlockU);
325 Объявляет — uint2 G = CompressBlock_ETC2_Alpha(BlockV);
326 Возвращает uint4(R, G)
```

<a id="sym-919775"></a>

## EyeAdaptationLookupBuffer

Shaders/Private/EyeAdaptationCommon.ush, строка 10 · function

```
float4 EyeAdaptationLookupBuffer(StructuredBuffer<float4> InEyeAdaptation)
```

Возвращает результат индексирования InEyeAdaptation значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа InEyeAdaptation.

AST · строки 10–13

```
12 Возвращает InEyeAdaptation[0]
```

<a id="sym-919776"></a>

## EyeAdaptationLookup

Shaders/Private/EyeAdaptationCommon.ush, строка 29 · function

```
float EyeAdaptationLookup()
```

AST · строки 29–52

```
31 Ветка препроцессора — #if EYE_ADAPTATION_DISABLED
32   Возвращает 0.0f
33   Ветка препроцессора — #elif defined (EyeAdaptationStruct)
34     Ветка препроцессора — #if SHADING_PATH_DEFERRED
35       Возвращает EyeAdaptationLookupBuffer(EyeAdaptationStruct.EyeAdaptationBuffer).x
36       Ветка препроцессора — #elif SHADING_PATH_MOBILE
40         Возвращает ResolvedView.PreExposure
41         Ветка препроцессора — #else
42           Операция — #error Unknown shading path.
44     Ветка препроцессора — #elif EYE_ADAPTATION_LOOSE_PARAMETERS
45       Возвращает EyeAdaptationLookupBuffer(EyeAdaptationBuffer).x
46       Ветка препроцессора — #elif EYE_ADAPTATION_PREV_FRAME_EXPOSURE
48         Возвращает ResolvedView.PreExposure
49         Ветка препроцессора — #else
50           Возвращает 0.0f
```

<a id="sym-919777"></a>

## InverseExposureLerp

Shaders/Private/EyeAdaptationCommon.ush, строка 54 · function

```
float InverseExposureLerp(float Exposure,float Alpha)
```

AST · строки 54–70

```
56 Ветка препроцессора — #if EYE_ADAPTATION_DISABLED
57   Возвращает 1.0f
58   Ветка препроцессора — #else
66     Объявляет — float LerpLogScale = -Alpha * log(Exposure);
67     Объявляет — float Scale = exp(LerpLogScale);
68     Возвращает Scale
```

<a id="sym-919778"></a>

## EyeAdaptationInverseLookup

Shaders/Private/EyeAdaptationCommon.ush, строка 72 · function

```
float EyeAdaptationInverseLookup(float Alpha)
```

AST · строки 72–75

```
74 Возвращает InverseExposureLerp(EyeAdaptationLookup(), Alpha)
```

<a id="sym-919779"></a>

## EyeAdaptationInverseLookup

Shaders/Private/EyeAdaptationCommon.ush, строка 77 · function

```
float3 EyeAdaptationInverseLookup(float3 LightValue,float Alpha)
```

AST · строки 77–80

```
79 Возвращает LightValue * EyeAdaptationInverseLookup(Alpha)
```

<a id="sym-919780"></a>

## SCREEN_PASS_TEXTURE_VIEWPORT

Shaders/Private/FXAAShader.usf, строка 6 · prototype

```
SCREEN_PASS_TEXTURE_VIEWPORT(Input)
```

[Одноимённые определения макроса](macros.md#macro-1765)

<a id="sym-919781"></a>

## rsqrtFast

Shaders/Private/FastMathThirdParty.ush, строка 42 · function

```
float rsqrtFast(float x)
```

AST · строки 42–47

```
44 Объявляет — int i = asint(x);
45 Записывает в i значение 0x5f3759df - (i >> 1)
46 Возвращает asfloat(i)
```

<a id="sym-919782"></a>

## sqrtFast

Shaders/Private/FastMathThirdParty.ush, строка 52 · function

```
float sqrtFast(float x)
```

AST · строки 52–57

```
54 Объявляет — int i = asint(x);
55 Записывает в i значение 0x1FBD1DF5 + (i >> 1)
56 Возвращает asfloat(i)
```

<a id="sym-919783"></a>

## rcpFast

Shaders/Private/FastMathThirdParty.ush, строка 62 · function

```
float rcpFast(float x)
```

AST · строки 62–67

```
64 Объявляет — int i = asint(x);
65 Записывает в i значение 0x7EF311C2 - i
66 Возвращает asfloat(i)
```

<a id="sym-919784"></a>

## rcpFastNR1

Shaders/Private/FastMathThirdParty.ush, строка 73 · function

```
float rcpFastNR1(float x)
```

AST · строки 73–80

```
75 Объявляет — int i = asint(x);
76 Записывает в i значение 0x7EF311C3 - i
77 Объявляет — float xRcp = asfloat(i);
78 Записывает в xRcp значение xRcp * (-xRcp * x + 2.0f)
79 Возвращает xRcp
```

<a id="sym-919785"></a>

## lengthFast

Shaders/Private/FastMathThirdParty.ush, строка 82 · function

```
float lengthFast(float3 v)
```

AST · строки 82–86

```
84 Объявляет — float LengthSqr = dot(v,v);
85 Возвращает sqrtFast( LengthSqr )
```

<a id="sym-919786"></a>

## normalizeFast

Shaders/Private/FastMathThirdParty.ush, строка 88 · function

```
float3 normalizeFast(float3 v)
```

AST · строки 88–92

```
90 Объявляет — float LengthSqr = dot(v,v);
91 Возвращает v * rsqrtFast( LengthSqr )
```

<a id="sym-919787"></a>

## acosFast

Shaders/Private/FastMathThirdParty.ush, строка 108 · function

```
float acosFast(float inX)
```

AST · строки 108–114

```
110 Объявляет — float x = abs(inX);
111 Объявляет — float res = -0.156583f * x + (0.5 * PI);
112 Обновляет res операцией *= с sqrt(1.0f - x)
113 Возвращает (inX >= 0) ? res : PI - res
```

<a id="sym-919788"></a>

## acosFast

Shaders/Private/FastMathThirdParty.ush, строка 116 · function

```
float2 acosFast(float2 x)
```

AST · строки 116–119

```
118 Возвращает float2( acosFast(x.x), acosFast(x.y) )
```

<a id="sym-919789"></a>

## acosFast

Shaders/Private/FastMathThirdParty.ush, строка 121 · function

```
float3 acosFast(float3 x)
```

AST · строки 121–124

```
123 Возвращает float3( acosFast(x.x), acosFast(x.y), acosFast(x.z) )
```

<a id="sym-919790"></a>

## acosFast

Shaders/Private/FastMathThirdParty.ush, строка 126 · function

```
float4 acosFast(float4 x)
```

AST · строки 126–129

```
128 Возвращает float4( acosFast(x.x), acosFast(x.y), acosFast(x.z), acosFast(x.w) )
```

<a id="sym-919791"></a>

## asinFast

Shaders/Private/FastMathThirdParty.ush, строка 134 · function

```
float asinFast(float x)
```

AST · строки 134–137

```
136 Возвращает (0.5 * PI) - acosFast(x)
```

<a id="sym-919792"></a>

## asinFast

Shaders/Private/FastMathThirdParty.ush, строка 139 · function

```
float2 asinFast(float2 x)
```

AST · строки 139–142

```
141 Возвращает float2( asinFast(x.x), asinFast(x.y) )
```

<a id="sym-919793"></a>

## asinFast

Shaders/Private/FastMathThirdParty.ush, строка 144 · function

```
float3 asinFast(float3 x)
```

AST · строки 144–147

```
146 Возвращает float3( asinFast(x.x), asinFast(x.y), asinFast(x.z) )
```

<a id="sym-919794"></a>

## asinFast

Shaders/Private/FastMathThirdParty.ush, строка 149 · function

```
float4 asinFast(float4 x)
```

AST · строки 149–152

```
151 Возвращает float4( asinFast(x.x), asinFast(x.y), asinFast(x.z), asinFast(x.w) )
```

<a id="sym-919795"></a>

## atanFastPos

Shaders/Private/FastMathThirdParty.ush, строка 158 · function

```
float atanFastPos(float x)
```

AST · строки 158–167

```
160 Объявляет — float t0 = (x < 1.0f) ? x : 1.0f / x;
161 Объявляет — float t1 = t0 * t0;
162 Объявляет — float poly = 0.0872929f;
163 Записывает в poly значение -0.301895f + poly * t1
164 Записывает в poly значение 1.0f + poly * t1
165 Записывает в poly значение poly * t0
166 Возвращает (x < 1.0f) ? poly : (0.5 * PI) - poly
```

<a id="sym-919796"></a>

## atanFast

Shaders/Private/FastMathThirdParty.ush, строка 171 · function

```
float atanFast(float x)
```

AST · строки 171–175

```
173 Объявляет — float t0 = atanFastPos( abs(x) );
174 Возвращает (x < 0) ? -t0: t0
```

<a id="sym-919797"></a>

## atanFast

Shaders/Private/FastMathThirdParty.ush, строка 177 · function

```
float2 atanFast(float2 x)
```

AST · строки 177–180

```
179 Возвращает float2( atanFast(x.x), atanFast(x.y) )
```

<a id="sym-919798"></a>

## atanFast

Shaders/Private/FastMathThirdParty.ush, строка 182 · function

```
float3 atanFast(float3 x)
```

AST · строки 182–185

```
184 Возвращает float3( atanFast(x.x), atanFast(x.y), atanFast(x.z) )
```

<a id="sym-919799"></a>

## atanFast

Shaders/Private/FastMathThirdParty.ush, строка 187 · function

```
float4 atanFast(float4 x)
```

AST · строки 187–190

```
189 Возвращает float4( atanFast(x.x), atanFast(x.y), atanFast(x.z), atanFast(x.w) )
```

<a id="sym-919800"></a>

## atan2Fast

Shaders/Private/FastMathThirdParty.ush, строка 192 · function

```
float atan2Fast(float y,float x)
```

AST · строки 192–210

```
194 Объявляет — float t0 = max( abs(x), abs(y) );
195 Объявляет — float t1 = min( abs(x), abs(y) );
196 Объявляет — float t3 = t1 / t0;
197 Объявляет — float t4 = t3 * t3;
200 Записывает в t0 значение + 0.0872929
201 Записывает в t0 значение t0 * t4 - 0.301895
202 Записывает в t0 значение t0 * t4 + 1.0
203 Записывает в t3 значение t0 * t3
205 Записывает в t3 значение abs(y) > abs(x) ? (0.5 * PI) - t3 : t3
206 Записывает в t3 значение x < 0 ? PI - t3 : t3
207 Записывает в t3 значение y < 0 ? -t3 : t3
209 Возвращает t3
```

<a id="sym-919801"></a>

## atan2Fast

Shaders/Private/FastMathThirdParty.ush, строка 212 · function

```
float2 atan2Fast(float2 y,float2 x)
```

AST · строки 212–215

```
214 Возвращает float2( atan2Fast(y.x, x.x), atan2Fast(y.y, x.y) )
```

<a id="sym-919802"></a>

## atan2Fast

Shaders/Private/FastMathThirdParty.ush, строка 217 · function

```
float3 atan2Fast(float3 y,float3 x)
```

AST · строки 217–220

```
219 Возвращает float3( atan2Fast(y.x, x.x), atan2Fast(y.y, x.y), atan2Fast(y.z, x.z) )
```

<a id="sym-919803"></a>

## atan2Fast

Shaders/Private/FastMathThirdParty.ush, строка 222 · function

```
float4 atan2Fast(float4 y,float4 x)
```

AST · строки 222–225

```
224 Возвращает float4( atan2Fast(y.x, x.x), atan2Fast(y.y, x.y), atan2Fast(y.z, x.z), atan2Fast(y.w, x.w) )
```

<a id="sym-919804"></a>

## acosFast4

Shaders/Private/FastMathThirdParty.ush, строка 231 · function

```
float acosFast4(float inX)
```

AST · строки 231–246

```
233 Объявляет — float x1 = abs(inX);
234 Объявляет — float x2 = x1 * x1;
235 Объявляет — float x3 = x2 * x1;
236 Объявляет — float s;
238 Записывает в s значение -0.2121144f * x1 + 1.5707288f
239 Записывает в s значение 0.0742610f * x2 + s
240 Записывает в s значение -0.0187293f * x3 + s
241 Записывает в s значение sqrt(1.0f - x1) * s
245 Возвращает inX >= 0.0f ? s : PI - s
```

<a id="sym-919805"></a>

## asinFast4

Shaders/Private/FastMathThirdParty.ush, строка 251 · function

```
float asinFast4(float x)
```

AST · строки 251–254

```
253 Возвращает (0.5 * PI) - acosFast4(x)
```

<a id="sym-919806"></a>

## CosBetweenVectors

Shaders/Private/FastMathThirdParty.ush, строка 259 · function

```
float CosBetweenVectors(float3 A,float3 B)
```

AST · строки 259–263

```
262 Возвращает dot(A, B) * rsqrt(length2(A) * length2(B))
```

<a id="sym-919807"></a>

## AngleBetweenVectors

Shaders/Private/FastMathThirdParty.ush, строка 267 · function

```
float AngleBetweenVectors(float3 A,float3 B)
```

AST · строки 267–270

```
269 Возвращает acos(CosBetweenVectors(A, B))
```

<a id="sym-919808"></a>

## AngleBetweenVectorsFast

Shaders/Private/FastMathThirdParty.ush, строка 273 · function

```
float AngleBetweenVectorsFast(float3 A,float3 B)
```

AST · строки 273–276

```
275 Возвращает acosFast(CosBetweenVectors(A, B))
```

<a id="sym-919809"></a>

## SignFastInt

Shaders/Private/FastMathThirdParty.ush, строка 279 · function

```
int SignFastInt(float v)
```

AST · строки 279–282

```
281 Возвращает 1 - int((asuint(v) & 0x80000000) >> 30)
```

<a id="sym-919810"></a>

## SignFastInt

Shaders/Private/FastMathThirdParty.ush, строка 284 · function

```
int2 SignFastInt(float2 v)
```

AST · строки 284–287

```
286 Возвращает int2(SignFastInt(v.x), SignFastInt(v.y))
```

<a id="sym-919811"></a>

## SCREEN_PASS_TEXTURE_VIEWPORT

Shaders/Private/FilterPixelShader.usf, строка 31 · prototype

```
SCREEN_PASS_TEXTURE_VIEWPORT(Filter)
```

[Одноимённые определения макроса](macros.md#macro-1765)

<a id="sym-919812"></a>

## SampleFilterTexture

Shaders/Private/FilterPixelShader.usf, строка 36 · function

```
float4 SampleFilterTexture(float2 UV)
```

AST · строки 36–51

```
38 Ветка препроцессора — #if USE_MANUAL_UV_BORDER
39   Объявляет — float2 ClampedUV = clamp(UV, Filter_UVViewportBilinearMin, Filter_UVViewportBilinearMax);
41   Объявляет — float4 Sample = Texture2DSampleLevel(Filter_Texture, Filter_Sampler, ClampedUV, 0);
43   Объявляет — float2 TexelOffset = abs(ClampedUV - UV) * Filter_Extent;
45   Объявляет — float2 BilinearWeight = saturate(1.0f - TexelOffset);
47   Возвращает BilinearWeight.x * BilinearWeight.y * Sample
48   Ветка препроцессора — #else
49     Возвращает Texture2DSampleLevel(Filter_Texture, Filter_Sampler, UV, 0)
```

<a id="sym-919813"></a>

## SCREEN_PASS_TEXTURE_VIEWPORT

Shaders/Private/FilterPixelShader.usf, строка 55 · prototype

```
SCREEN_PASS_TEXTURE_VIEWPORT(Additive)
```

[Одноимённые определения макроса](macros.md#macro-1765)

<a id="sym-919814"></a>

## SampleAdditiveTexture

Shaders/Private/FilterPixelShader.usf, строка 59 · function

```
float4 SampleAdditiveTexture(float2 UV)
```

AST · строки 59–66

```
61 Ветка препроцессора — #if USE_MANUAL_UV_BORDER
62   Записывает в UV значение clamp(UV, Additive_UVViewportBilinearMin, Additive_UVViewportBilinearMax)
65 Возвращает Texture2DSampleLevel(Additive_Texture, Additive_Sampler, UV, 0)
```

<a id="sym-919815"></a>

## SCREEN_PASS_TEXTURE_VIEWPORT

Shaders/Private/FilterPixelShader.usf, строка 155 · prototype

```
SCREEN_PASS_TEXTURE_VIEWPORT(Output)
```

[Одноимённые определения макроса](macros.md#macro-1765)

<a id="sym-919816"></a>

## IsFirstPersonPixel

Shaders/Private/FirstPersonSelfShadow.usf, строка 9 · function

```
bool IsFirstPersonPixel(uint2 PixelPos)
```

AST · строки 9–22

```
11 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT
12   Объявляет — FSubstrateAddressing SubstrateAddressing = GetSubstratePixelDataByteOffset(PixelPos, uint2(View.BufferSizeAndInvSize.xy), Substrate.MaxBytesPerPixel);
13   Объявляет — FSubstratePixelHeader SubstratePixelHeader = UnpackSubstrateHeaderIn(Substrate.MaterialTextureArray, SubstrateAddressing, Substrate.TopLayerTexture);
14   Объявляет — const bool bIsFirstPerson = SubstratePixelHeader.IsFirstPerson();
15   Ветка препроцессора — #else
16     Объявляет — const float2 BufferUV = (PixelPos + 0.5f) * View.BufferSizeAndInvSize.zw;
17     Объявляет — const FGBufferData GBuffer = GetGBufferData(BufferUV);
18     Объявляет — const bool bIsFirstPerson = IsFirstPerson(GBuffer);
21 Возвращает bIsFirstPerson
```

<a id="sym-919817"></a>

## GetWorldNormal

Shaders/Private/FirstPersonSelfShadow.usf, строка 24 · function

```
float3 GetWorldNormal(uint2 PixelPos)
```

AST · строки 24–37

```
26 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1
27   Объявляет — const FSubstrateTopLayerData TopLayerData = SubstrateUnpackTopLayerData(Substrate.TopLayerTexture.Load(int3(PixelPos, 0)));
28   Объявляет — const float3 WorldNormal = TopLayerData.WorldNormal;
29   Ветка препроцессора — #else
31     Объявляет — const float2 BufferUV = (PixelPos + 0.5f) * View.BufferSizeAndInvSize.zw;
32     Объявляет — const FGBufferData GBuffer = GetGBufferData(BufferUV);
33     Объявляет — const float3 WorldNormal = GBuffer.WorldNormal;
36 Возвращает WorldNormal
```

<a id="sym-919818"></a>

## GetFirstPersonScreenTracingInputs

Shaders/Private/FirstPersonSelfShadow.usf, строка 154 · function

```
FFirstPersonScreenTracingInputs GetFirstPersonScreenTracingInputs(uint2 PixelPos)
```

AST · строки 154–188

```
156 Объявляет — FFirstPersonScreenTracingInputs Result;
158 Ветка препроцессора — #if RAW_FULL_RESOLUTION_FP_SELF_SHADOWS
160   Записывает в Result.FullResPixelPos значение PixelPos
161   Записывает в Result.FullResSVPos значение PixelPos + 0.5f
164   Объявляет — const bool bIsFirstPerson = IsFirstPersonPixel(Result.FullResPixelPos);
165   Если (!bIsFirstPerson)
167     Операция — discard
170   Записывает в Result.DeviceZ значение LookupDeviceZ(Result.FullResPixelPos)
171   Записывает в Result.SceneDepth значение ConvertFromDeviceZ(Result.DeviceZ)
172   Записывает в Result.WorldNormal значение GetWorldNormal(Result.FullResPixelPos)
174   Ветка препроцессора — #else // RAW_FULL_RESOLUTION_FP_SELF_SHADOWS
176     Объявляет — const float4 DownsampledInputs = DownsampledInputsTexture.Load(int3(PixelPos, 0));
177     Объявляет — const uint2 PixelOffset = uint2(DownsampledInputs.zw * 255.0f);
179     Записывает в Result.FullResPixelPos значение min(PixelPos * 2u + PixelOffset, View.ViewRectMinAndSize.zw) + View.ViewRectMinAndSize.xy
180     Записывает в Result.FullResSVPos значение Result.FullResPixelPos + 0.5f
181     Записывает в Result.DeviceZ значение DownsampledDepthTexture.Load(int3(PixelPos, 0)).x
182     Записывает в Result.SceneDepth значение ConvertFromDeviceZ(Result.DeviceZ)
183     Записывает в Result.WorldNormal значение OctahedronToUnitVector(DownsampledInputs.xy * 2.0f - 1.0f)
187 Возвращает Result
```

<a id="sym-919819"></a>

## EncodeOutput

Shaders/Private/FirstPersonSelfShadow.usf, строка 190 · function

```
float4 EncodeOutput(float Shadow,float HitDistance)
```

AST · строки 190–201

```
192 Ветка препроцессора — #if RAW_FULL_RESOLUTION_FP_SELF_SHADOWS
193   Возвращает EncodeLightAttenuation(Shadow)
194   Ветка препроцессора — #else
196     Объявляет — const float MaxPixelDistance = 64.0f;
197     Записывает в HitDistance значение (HitDistance >= 0.0f) ? (saturate(HitDistance / MaxPixelDistance) * FP_MAX_VALID_HIT_DISTANCE) : 1.0f
199     Возвращает HitDistance
```

<a id="sym-919820"></a>

## IsLightVisible

Shaders/Private/FirstPersonSelfShadow.usf, строка 203 · function

```
bool IsLightVisible(FDeferredLightData Light,float3 TranslatedWorldPosition,float3 Normal)
```

AST · строки 203–229

```
205 Если (!Light.bRadialLight)
207   Возвращает true
210 Объявляет — const float3 ToLight = Light.TranslatedWorldPosition - TranslatedWorldPosition;
211 Объявляет — const float InvDist = rsqrt(dot(ToLight, ToLight));
212 Объявляет — const float3 L = ToLight * InvDist;
214 Объявляет — const bool bInLightRadius = InvDist >= Light.InvRadius;
215 Объявляет — const bool bInLightCone = SpotAttenuationMask(L, -Light.Direction, Light.SpotAngles) > 0.0f;
217 Объявляет — bool bInLightRegion = bInLightRadius && bInLightCone;
219 Если (Light.bRectLight)
221   Объявляет — const bool bIsBehindRectLight = dot(ToLight, Light.Direction) < 0.0f;
222   Если (bIsBehindRectLight)
224     Записывает в bInLightRegion значение false
228 Возвращает bInLightRegion
```

<a id="sym-919821"></a>

## TraceFirstPersonScreenSpaceShadows

Shaders/Private/FirstPersonSelfShadow.usf, строка 231 · function

```
float TraceFirstPersonScreenSpaceShadows(FFirstPersonScreenTracingInputs Inputs,FDeferredLightData LightData,float3 TranslatedWorldPosition,out float3 OutHitUVz)
```

AST · строки 231–291

```
235 Объявляет — float NormalBias = 0.0f;
237 Объявляет — const float3 CornerTranslatedWorldPosition = SvPositionToTranslatedWorld(float4(Inputs.FullResSVPos + 0.5f, Inputs.DeviceZ, 1.0f));
239 Записывает в NormalBias значение abs(dot(CornerTranslatedWorldPosition - TranslatedWorldPosition, Inputs.WorldNormal)) * 2.0f
242 Объявляет — const float3 TranslatedRayOrigin = TranslatedWorldPosition + NormalBias * Inputs.WorldNormal;
243 Объявляет — const float4 RayStartClip = mul(float4(TranslatedRayOrigin, 1.0f), View.TranslatedWorldToClip);
246 Если (any(RayStartClip.xy < -RayStartClip.w) || any(RayStartClip.xy > RayStartClip.w))
248   Возвращает 1.0f
251 Объявляет — float3 RayWorldDirection;
252 Объявляет — float MaxWorldTraceDistance;
253 Если (LightData.bRadialLight)
255   Объявляет — const float3 ToLight = LightData.TranslatedWorldPosition - TranslatedRayOrigin;
256   Объявляет — const float LightDistance = length(ToLight);
257   Записывает в RayWorldDirection значение ToLight / LightDistance
258   Записывает в MaxWorldTraceDistance значение min(LightDistance, HZBMaxTraceDistance)
260 Иначе
262   Записывает в RayWorldDirection значение LightData.Direction
263   Записывает в MaxWorldTraceDistance значение min(1.0e27f, HZBMaxTraceDistance)
266 Объявляет — bool bHit = false;
267 Объявляет — bool bUncertain = false;
268 Объявляет — float3 OutLastVisibleScreenUV = 0.0f;
269 Объявляет — float OutHitTileZ = 0.0f;
271 Вызывает TraceHZB( SceneTexturesStruct.SceneDepthTexture, ClosestHZBTexture, HZBBaseTexelSize, HZBUVToScreenUVScaleBias, TranslatedRayOrigin, RayWorldDirection, MaxWorldTraceDistance, HZBUvFactorAndInvFactor, HZBMaxIterations, HZBRelativeDepthThickness, 0 /*NumThicknessStepsToDetermineCertainty*/, HZBMinimumTracingThreadOccupancy, bHit, bUncertain, OutHitUVz, OutLastVisibleScreenUV, OutHitTileZ)
290 Возвращает bHit || bUncertain ? 0.0f : 1.0f
```

<a id="sym-919822"></a>

## LoadInputs

Shaders/Private/FirstPersonSelfShadow.usf, строка 334 · function

```
FFirstPersonBlurInputs LoadInputs(uint2 PixelPos)
```

AST · строки 334–347

```
336 Объявляет — FFirstPersonBlurInputs Result = (FFirstPersonBlurInputs)0;
337 Записывает в Result.DeviceZ значение DepthTexture.Load(int3(PixelPos, 0)).x
338 Если (Result.DeviceZ != FarDepthValue)
340   Записывает в Result.SceneDepth значение ConvertFromDeviceZ(Result.DeviceZ)
342   Объявляет — const float PackedShadowAndHitDistance = InputsTexture.Load(int3(PixelPos, 0)).x;
343   Записывает в Result.HitDistance значение PackedShadowAndHitDistance != 1.0f ? (PackedShadowAndHitDistance / FP_MAX_VALID_HIT_DISTANCE) : -1.0f
344   Записывает в Result.ShadowFactor значение PackedShadowAndHitDistance != 1.0f ? 0.0f : 1.0f
346 Возвращает Result
```

<a id="sym-919823"></a>

## AccumulateSample

Shaders/Private/FirstPersonSelfShadow.usf, строка 357 · function

```
void AccumulateSample(inout FSampleAccumulator Accumulator,FFirstPersonBlurInputs CenterInputs,uint2 SamplePixelPos)
```

AST · строки 357–374

```
359 Объявляет — const FFirstPersonBlurInputs SampleInputs = LoadInputs(SamplePixelPos);
360 Если (SampleInputs.DeviceZ != FarDepthValue)
362   Объявляет — const float Scale = InvDepthThreshold;
363   Объявляет — const float DepthWeight = min(1.0f, 1.0f / (Scale * abs(CenterInputs.SceneDepth - SampleInputs.SceneDepth) + 1e-4f));
364   Объявляет — const float SampleWeight = DepthWeight;
366   Обновляет Accumulator.ShadowSum операцией += с SampleInputs.ShadowFactor * SampleWeight
367   Обновляет Accumulator.ShadowWeightSum операцией += с SampleWeight
368   Если (SampleInputs.HitDistance > 0.0f)
370     Обновляет Accumulator.HitDistanceSum операцией += с SampleInputs.HitDistance * SampleWeight
371     Обновляет Accumulator.HitDistanceWeightSum операцией += с SampleWeight
```

<a id="sym-919824"></a>

## GatherDepths

Shaders/Private/FirstPersonSelfShadow.usf, строка 429 · function

```
float4 GatherDepths(float2 UV)
```

Возвращает результат DownsampledDepthTexture.GatherRed с аргументами GlobalBilinearClampedSampler, UV. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–432

```
431 Возвращает DownsampledDepthTexture.GatherRed(GlobalBilinearClampedSampler, UV)
```

<a id="sym-919825"></a>

## GatherShadowFactors

Shaders/Private/FirstPersonSelfShadow.usf, строка 434 · function

```
float4 GatherShadowFactors(float2 UV)
```

Возвращает результат ShadowFactorsTexture.GatherRed с аргументами GlobalBilinearClampedSampler, UV. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–437

```
436 Возвращает ShadowFactorsTexture.GatherRed(GlobalBilinearClampedSampler, UV)
```

<a id="sym-919826"></a>

## GetBilinearWeights

Shaders/Private/FirstPersonSelfShadow.usf, строка 439 · function

```
float4 GetBilinearWeights(float2 DownsampledSVPos)
```

AST · строки 439–450

```
441 Объявляет — const float2 DownsampledCoordFrac = frac(DownsampledSVPos - 0.5f);
442 Объявляет — const float4 BilinearWeights = float4( (1.0f - DownsampledCoordFrac.x) * DownsampledCoordFrac.y, DownsampledCoordFrac.x * DownsampledCoordFrac.y, DownsampledCoordFrac.x * (1.0f - DownsampledCoordFrac.y), (1.0f - DownsampledCoordFrac.x) * (1.0f - DownsampledCoordFrac.y) );
449 Возвращает BilinearWeights
```

<a id="sym-919827"></a>

## GetDepthWeights

Shaders/Private/FirstPersonSelfShadow.usf, строка 452 · function

```
float4 GetDepthWeights(float FullResSceneDepth,float4 DownsampledDeviceZ)
```

AST · строки 452–466

```
454 Объявляет — const float4 DownsampledSceneDepths = float4( ConvertFromDeviceZ(DownsampledDeviceZ.x), ConvertFromDeviceZ(DownsampledDeviceZ.y), ConvertFromDeviceZ(DownsampledDeviceZ.z), ConvertFromDeviceZ(DownsampledDeviceZ.w));
460 Объявляет — const float4 DepthWeights = min(1.0f, 1.0f / (InvDepthThreshold * abs(FullResSceneDepth - DownsampledSceneDepths) + 1e-4f));
463 Объявляет — const float4 FirstPersonDepthWeights = select(DownsampledDeviceZ != FarDepthValue, 1.0f, 0.0f);
465 Возвращает DepthWeights * FirstPersonDepthWeights
```

<a id="sym-919828"></a>

## EvaluateFSSSParameter

Shaders/Private/FogScreenSpaceScattering.ush, строка 22 · function

```
FFogSSSParameters EvaluateFSSSParameter(float FogTransmittanceToScene,const float SceneDepthCentimeters)
```

AST · строки 22–37

```
24 Объявляет — FFogSSSParameters FSSSParams;
26 Записывает в FSSSParams.SceneDepthMeter значение SceneDepthCentimeters * CENTIMETER_TO_METER
28 Записывает в FSSSParams.Albedo значение saturate(1.0f)
30 Записывает в FSSSParams.Extinction значение -log(max(0.0000001f, FogTransmittanceToScene)) / max(FSSSParams.SceneDepthMeter, 0.001f)
31 Записывает в FSSSParams.Scattering значение FSSSParams.Extinction * FSSSParams.Albedo
32 Записывает в FSSSParams.Absorption значение FSSSParams.Extinction - FSSSParams.Scattering
34 Записывает в FSSSParams.Coverage значение saturate(1.0f - FogTransmittanceToScene)
36 Возвращает FSSSParams
```

<a id="sym-919829"></a>

## FSSS_W

Shaders/Private/FogScreenSpaceScattering.ush, строка 42 · function

```
float FSSS_W(float Absorption,float Scattering,float s)
```

AST · строки 42–60

```
45 Объявляет — const float g = 0.0f;
46 Объявляет — const float A = 2.0f * Absorption / (3.0f * s);
47 Объявляет — const float B = 4.0f / (3.0f * s * s * s * Scattering * (1.0 - g));
49 Если ((Absorption == 0 && Scattering == 0))
51   Возвращает 0.0
53 Иначе
53   Если ((A + B) == 0)
55     Возвращает MaxHalfFloat
58 Объявляет — const float Ws = sqrt(0.5 / (A + B));
59 Возвращает Ws
```

<a id="sym-919830"></a>

## GetSampleCoordAndWeight

Shaders/Private/FogSeparateComposition.usf, строка 136 · function

```
float3 GetSampleCoordAndWeight(int2 O,int2 S)
```

AST с фрагментами · строки 136–152

```
138 Объявляет — float WeightSum = 0.0f;
139 Объявляет — float2 Coord = 0.0f;
140 Объявляет — UNROLL for(int Y = 0;
141 Операция — Y < S.y
141 Фрагмент с неоднозначным синтаксисом — Y++)
143 Объявляет — UNROLL for(int X = 0;
144 Операция — X < S.x
144 Фрагмент с неоднозначным синтаксисом — X++)
146 Объявляет — uint Index = (O.y + Y) * 5 + (O.x + X);
147 Обновляет Coord операцией += с GaussianOffsets[Index] * GaussianWeights[Index]
148 Обновляет WeightSum операцией += с GaussianWeights[Index]
151 Возвращает float3(Coord / WeightSum, WeightSum)
```

<a id="sym-919831"></a>

## FSSSCombineSourceTextures

Shaders/Private/FogSeparateComposition.ush, строка 13 · function

```
float4 FSSSCombineSourceTextures(float4 SourceTextureColor,float SourceTextureColor2)
```

Возвращает результат float4 с аргументами SourceTextureColor.rgb, SourceTextureColor2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает float4(SourceTextureColor.rgb, SourceTextureColor2)
```

<a id="sym-919832"></a>

## FSSSFullResolutionSample

Shaders/Private/FogSeparateComposition.ush, строка 18 · function

```
float4 FSSSFullResolutionSample(float2 FullResLocalCoord)
```

AST · строки 18–51

```
20 Объявляет — const float2 Data1 = FSSSGlobals.FogSeparateCompositionTexture1[FullResLocalCoord].xy;
21 Объявляет — const float W = Data1.x;
22 Если (W <= 0.0f)
24   Вызывает clip(-1)
26   Возвращает 0.0f
30 Объявляет — const float FogTransmittanceMip0 = Data1.y;
31 Объявляет — const float FogCoverageMip0 = saturate(1.0f - FogTransmittanceMip0);
34 Объявляет — const float MinBlurMip = 1.0f;
39 Объявляет — const float Mip = FogCoverageMip0 * FSSSGlobals.FSSSSpreadScale * clamp(log2(W / 2), MinBlurMip, FSSSGlobals.FSSSMaxMip);
42 Объявляет — const float FadeBasedOnW = saturate(W);
45 Объявляет — float CloudTransmittance = FSSSGlobals.FogSeparateCompositionTexture0.SampleLevel(FSSSGlobals.FogSeparateCompositionTexture0Sampler, FullResLocalCoord * FSSSGlobals.TexelCoordToUVs, 0).a;
46 Объявляет — float3 SourceTextureColorMip = FSSSGlobals.FogSeparateCompositionTexture0.SampleLevel(FSSSGlobals.FogSeparateCompositionTexture0Sampler, FullResLocalCoord * FSSSGlobals.TexelCoordToUVs, Mip).rgb;
48 Возвращает float4( lerp(0, SourceTextureColorMip, FadeBasedOnW), FogTransmittanceMip0 * CloudTransmittance)
```

<a id="sym-919833"></a>

## UpdateNearestSample

Shaders/Private/ForwardLightingCommon.ush, строка 56 · function

```
void UpdateNearestSample(float Z,float2 UV,float FullResZ,inout float MinDist,inout float2 NearestUV)
```

AST с фрагментами · строки 56–66

```
58 Объявляет — float DepthDelta = abs(Z - FullResZ);
60 Объявляет — FLATTEN if (DepthDelta < MinDist)
63 Записывает в MinDist значение DepthDelta
64 Записывает в NearestUV значение UV
```

<a id="sym-919834"></a>

## CalculateNearestResolvedDepthScreenUV

Shaders/Private/ForwardLightingCommon.ush, строка 68 · function

```
float2 CalculateNearestResolvedDepthScreenUV(float2 ScreenUV,float SceneDepth)
```

AST · строки 68–106

```
70 Объявляет — float2 EffectiveScreenUV = ScreenUV;
72 Если (View.NumSceneColorMSAASamples > 1)
74   Объявляет — int2 IntScreenUV = int2(trunc(ScreenUV * View.BufferSizeAndInvSize.xy));
76   Объявляет — float DeferredShadowingDepth = ConvertFromDeviceZ(OpaqueBasePass.ResolvedSceneDepthTexture.Load(int3(IntScreenUV, 0)).r);
77   Объявляет — float RelativeDepthThreshold = .01f;
82   Если (abs(DeferredShadowingDepth - SceneDepth) / SceneDepth > RelativeDepthThreshold)
84     Объявляет — float2 TexelSize = View.BufferSizeAndInvSize.zw;
85     Объявляет — float MinDist = 1.e8f;
87     Объявляет — float2 LeftUV = ScreenUV + float2(-TexelSize.x, 0);
88     Объявляет — float LeftDepth = ConvertFromDeviceZ(OpaqueBasePass.ResolvedSceneDepthTexture.Load(int3(IntScreenUV.x - 1, IntScreenUV.y, 0)).r);
89     Вызывает UpdateNearestSample(LeftDepth, LeftUV, SceneDepth, MinDist, EffectiveScreenUV)
91     Объявляет — float2 UpUV = ScreenUV + float2(0, TexelSize.y);
92     Объявляет — float UpDepth = ConvertFromDeviceZ(OpaqueBasePass.ResolvedSceneDepthTexture.Load(int3(IntScreenUV.x, IntScreenUV.y + 1, 0)).r);
93     Вызывает UpdateNearestSample(UpDepth, UpUV, SceneDepth, MinDist, EffectiveScreenUV)
95     Объявляет — float2 RightUV = ScreenUV + float2(TexelSize.x, 0);
96     Объявляет — float RightDepth = ConvertFromDeviceZ(OpaqueBasePass.ResolvedSceneDepthTexture.Load(int3(IntScreenUV.x + 1, IntScreenUV.y, 0)).r);
97     Вызывает UpdateNearestSample(RightDepth, RightUV, SceneDepth, MinDist, EffectiveScreenUV)
99     Объявляет — float2 BottomUV = ScreenUV + float2(0, -TexelSize.y);
100     Объявляет — float BottomDepth = ConvertFromDeviceZ(OpaqueBasePass.ResolvedSceneDepthTexture.Load(int3(IntScreenUV.x, IntScreenUV.y - 1, 0)).r);
101     Вызывает UpdateNearestSample(BottomDepth, BottomUV, SceneDepth, MinDist, EffectiveScreenUV)
105 Возвращает EffectiveScreenUV
```

<a id="sym-919835"></a>

## GetForwardDynamicShadowFactors

Shaders/Private/ForwardLightingCommon.ush, строка 108 · function

```
float4 GetForwardDynamicShadowFactors(float2 ScreenUV)
```

AST с фрагментами · строки 108–119

```
110 Объявляет — int2 IntScreenUV = int2(trunc(ScreenUV * View.BufferSizeAndInvSize.xy));
111 Объявляет — float4 Value = 1.0f;
113 Объявляет — BRANCH if (OpaqueBasePass.UseForwardScreenSpaceShadowMask)
116 Записывает в Value значение OpaqueBasePass.ForwardScreenSpaceShadowMaskTexture.Load(int3(IntScreenUV, 0))
118 Возвращает DecodeLightAttenuation(Value)
```

<a id="sym-919836"></a>

## GetIndirectOcclusion

Shaders/Private/ForwardLightingCommon.ush, строка 121 · function

```
float GetIndirectOcclusion(float2 ScreenUV,bool bHasDynamicIndirectShadowCasterRepresentation)
```

AST · строки 121–135

```
123 Объявляет — float IndirectOcclusion;
125 Объявляет — uint IndirectOcclusionWidth, IndirectOcclusionHeight;
126 Вызывает OpaqueBasePass.IndirectOcclusionTexture.GetDimensions(IndirectOcclusionWidth, IndirectOcclusionHeight)
128 Объявляет — int2 IntScreenUV = int2(trunc(ScreenUV * float2(IndirectOcclusionWidth, IndirectOcclusionHeight)));
129 Записывает в IndirectOcclusion значение OpaqueBasePass.IndirectOcclusionTexture.Load(int3(IntScreenUV, 0)).x
132 Записывает в IndirectOcclusion значение lerp(1, IndirectOcclusion, bHasDynamicIndirectShadowCasterRepresentation ? View.IndirectCapsuleSelfShadowingIntensity : 1)
134 Возвращает IndirectOcclusion
```

<a id="sym-919837"></a>

## GetForwardDirectLightingSplit

Shaders/Private/ForwardLightingCommon.ush, строка 137 · function

```
FDeferredLightingSplit GetForwardDirectLightingSplit(uint2 PixelPos,uint GridIndex,float3 TranslatedWorldPosition,float3 CameraVector,FGBufferData GBufferData,float2 ScreenUV,uint PrimitiveId,uint EyeIndex,bool bExcludeMegaLights,float Dither,float InDirectionalLightCloudShadow,float3 InDirectionalLightAtmosphereTransmittance,inout float OutDirectionalLightShadow,bool bSeparateMainDirLightLuminance,inout float3 SeparatedMainDirLightLuminance,bool bSkipDirLightVirtualShadowMapEvaluation)
```

AST с фрагментами · строки 137–377

```
143 Объявляет — float4 DynamicShadowFactors = 1;
145 Ветка препроцессора — #if MATERIALBLENDING_SOLID || MATERIALBLENDING_MASKED
146   Записывает в DynamicShadowFactors значение GetForwardDynamicShadowFactors(ScreenUV)
149 Объявляет — FDeferredLightingSplit DirectLighting;
150 Записывает в DirectLighting.DiffuseLighting значение 0
151 Записывает в DirectLighting.SpecularLighting значение 0
152 Записывает в DirectLighting.LightingLuminance значение 0
154 Объявляет — float SpecularScale = 1;
155 Ветка препроцессора — #if TRANSLUCENCY_ANY_VOLUMETRIC
157   Записывает в SpecularScale значение 0
160 Объявляет — uint LightingChannelMask = GetPrimitive_LightingChannelMask(PrimitiveId);
162 Объявляет — const FDirectionalLightData DirectionalLightData = GetDirectionalLightData();
164 Объявляет — BRANCH if (DirectionalLightData.HasDirectionalLight && (!bExcludeMegaLights || !DirectionalLightData.bHandledByMegaLights) #if MATERIALBLENDING_ANY_TRANSLUCENT && DirectionalLightData.bAffectsTranslucentLighting #endif )
172 Объявляет — half4 PreviewShadowMapChannelMask = 1;
173 Объявляет — uint DirLightingChannelMask = LIGHTING_CHANNEL_MASK;
174 Объявляет — FDeferredLightData LightData = ConvertToDeferredLight(DirectionalLightData, SpecularScale, PreviewShadowMapChannelMask, DirLightingChannelMask);
175 Ветка препроцессора — #if USE_HAIR_COMPLEX_TRANSMITTANCE
176   Если (GBufferData.ShadingModelID == SHADINGMODELID_HAIR)
178     Записывает в LightData.HairTransmittance значение EvaluateDualScattering(GBufferData, -CameraVector, LightData.Direction)
183 Ветка препроцессора — #if DISABLE_FORWARD_DIRECTIONAL_LIGHT_SHADOW
184   Объявляет — float4 LightAttenuation = float4(1, 1, 1, 1);
185   Ветка препроцессора — #elif ((MATERIALBLENDING_SOLID || MATERIALBLENDING_MASKED) && !MATERIAL_SHADINGMODEL_SINGLELAYERWATER)
186     Объявляет — float DynamicShadowing = dot(PreviewShadowMapChannelMask, DynamicShadowFactors);
191     Объявляет — float PerObjectShadowing = LightData.DistanceFadeMAD.y < 0.0f ? 1.0f : DynamicShadowing;
192     Объявляет — float WholeSceneShadowing = LightData.DistanceFadeMAD.y < 0.0f ? DynamicShadowing : 1.0f;
194     Объявляет — float4 LightAttenuation = float4(WholeSceneShadowing.xx, PerObjectShadowing.xx);
195     Ветка препроцессора — #else
196       Записывает в LightData.ShadowedBits значение 1
197       Записывает в LightData.ShadowMapChannelMask.x значение 1
198       Ветка препроцессора — #if TRANSLUCENCY_LIGHTING_SURFACE_FORWARDSHADING
199         Записывает в GBufferData.PrecomputedShadowFactors.x значение ComputeDirectionalLightStaticShadowing(TranslatedWorldPosition).x
200         Ветка препроцессора — #else
201           Записывает в GBufferData.PrecomputedShadowFactors.x значение 1
203       Объявляет — bool bUnused = false;
204       Объявляет — float DynamicShadowFactor = ComputeDirectionalLightDynamicShadowing(TranslatedWorldPosition, GBufferData.Depth, bUnused);
206       Ветка препроцессора — #if VIRTUAL_SHADOW_MAP
207         Объявляет — BRANCH if ( !bSkipDirLightVirtualShadowMapEvaluation && ForwardLightStruct.DirectionalLightVSM != INDEX_NONE )
210         Ветка препроцессора — #if SUPPORT_VSM_FOWARD_QUALITY == 1 || MATERIAL_ENABLE_TRANSLUCENT_HIGH_QUALITY_DIRECTIONAL_LIGHT_SHADOW
212           Объявляет — const FLightShaderParameters DirectionalLight = ConvertToLightShaderParameters(LightData);
214           Объявляет — const float ScreenRayLengthWorld = VirtualShadowMap.ScreenRayLength * View.ClipToView[1][1] * GBufferData.Depth;
215           Объявляет — float SMRTRayOffset = ScreenRayLengthWorld;
217           Объявляет — FVirtualShadowMapSampleResult VirtualShadowMapSample = TraceDirectional( ForwardLightStruct.DirectionalLightVSM, DirectionalLight, PixelPos, GBufferData.Depth, TranslatedWorldPosition, SMRTRayOffset, Dither, GBufferData.WorldNormal);
227           Вызывает FilterVirtualShadowMapSampleResult(PixelPos, VirtualShadowMapSample)
229           Обновляет DynamicShadowFactor операцией *= с VirtualShadowMapSample.ShadowFactor
231           Ветка препроцессора — #else
233             Объявляет — FVirtualShadowMapSampleResult VirtualShadowMapSample = SampleVirtualShadowMapDirectional( ForwardLightStruct.DirectionalLightVSM, TranslatedWorldPosition );
234             Обновляет DynamicShadowFactor операцией *= с VirtualShadowMapSample.ShadowFactor
240       Объявляет — float4 LightAttenuation = float4(DynamicShadowFactor.x, DynamicShadowFactor.x, 1, 1);
243 Объявляет — FDeferredLightingSplit NewLighting = GetDynamicLightingSplit(TranslatedWorldPosition, -CameraVector, GBufferData, 1, LightData, LightAttenuation, Dither, uint2(0,0), OutDirectionalLightShadow);
245 Вложенное определение — FLATTEN
272 Ветка препроцессора — #if !DISABLE_FORWARD_LOCAL_LIGHTS
274   Объявляет — const FCulledLightsGridHeader CulledLightsGridHeader = GetCulledLightsGridHeader(GridIndex);
276   Объявляет — uint NumLightsInGridCell = CulledLightsGridHeader.NumLights;
278   Если (bExcludeMegaLights)
280     Записывает в NumLightsInGridCell значение CulledLightsGridHeader.NumLights - CulledLightsGridHeader.NumMegaLights
285   Записывает в NumLightsInGridCell значение min(NumLightsInGridCell, GetMaxLightsPerCell())
287   Объявляет — LOOP for (uint GridLightListIndex = 0;
288   Операция — GridLightListIndex < NumLightsInGridCell
288   Фрагмент с неоднозначным синтаксисом — GridLightListIndex++)
290   Объявляет — half4 PreviewShadowMapChannelMask = 1;
291   Объявляет — uint LocalLightingChannelMask = LIGHTING_CHANNEL_MASK;
292   Объявляет — const FLocalLightData LocalLight = GetLocalLightDataFromGrid(CulledLightsGridHeader.DataStartIndex + GridLightListIndex, EyeIndex);
294   Ветка препроцессора — #if MATERIALBLENDING_ANY_TRANSLUCENT
295     Если (UnpackAffectsTranslucentLighting(LocalLight) == 0)
297       Переходит к следующей итерации — continue;
301   Объявляет — FDeferredLightData LightData = ConvertToDeferredLight(LocalLight, SpecularScale, PreviewShadowMapChannelMask, LocalLightingChannelMask);
304   Записывает в LightData.bRectLight значение LightData.bRectLight && SUPPORT_RECTLIGHT_ON_FORWARD_LIT_TRANSLUCENT
305   Ветка препроцессора — #if USE_HAIR_COMPLEX_TRANSMITTANCE
306     Если (GBufferData.ShadingModelID == SHADINGMODELID_HAIR)
308       Записывает в LightData.HairTransmittance значение EvaluateDualScattering(GBufferData, -CameraVector, LightData.Direction)
311   Ветка препроцессора — #if USE_IES_PROFILE
312     Обновляет LightData.Color операцией *= с ComputeLightProfileMultiplier(TranslatedWorldPosition, LightData.TranslatedWorldPosition, -LightData.Direction, LightData.Tangent, LightData.IESAtlasIndex)
315   Объявляет — float DynamicShadowing = dot(PreviewShadowMapChannelMask, DynamicShadowFactors);
316   Объявляет — float4 LightAttenuation = float4(1, 1, DynamicShadowing.x, DynamicShadowing.x);
318   Ветка препроцессора — #if VIRTUAL_SHADOW_MAP && (SUPPORT_SHADOWED_LOCAL_LIGHT_ON_FORWARD_LIT_TRANSLUCENT || MATERIAL_ENABLE_TRANSLUCENT_LOCAL_LIGHT_SHADOW)
319     Объявляет — BRANCH if (LocalLight.Internal.VirtualShadowMapId != INDEX_NONE)
322     Объявляет — float DynamicShadowFactor = 1.f;
323     Записывает в LightData.ShadowedBits значение 1
324     Ветка препроцессора — #if SUPPORT_VSM_FOWARD_QUALITY == 1 || MATERIAL_ENABLE_TRANSLUCENT_HIGH_QUALITY_LOCAL_LIGHT_SHADOW
326       Объявляет — const FLightShaderParameters LocalLightShaderParameters = ConvertToLightShaderParameters(LightData);
328       Объявляет — const float ScreenRayLengthWorld = VirtualShadowMap.ScreenRayLength * View.ClipToView[1][1] * GBufferData.Depth;
329       Объявляет — float SMRTRayOffset = ScreenRayLengthWorld;
331       Объявляет — FVirtualShadowMapSampleResult VirtualShadowMapSample = TraceLocalLight( LocalLight.Internal.VirtualShadowMapId, LocalLightShaderParameters, PixelPos, GBufferData.Depth, TranslatedWorldPosition, SMRTRayOffset, Dither, GBufferData.WorldNormal);
341       Вызывает FilterVirtualShadowMapSampleResult(PixelPos, VirtualShadowMapSample)
343       Обновляет DynamicShadowFactor операцией *= с VirtualShadowMapSample.ShadowFactor
345       Ветка препроцессора — #else
347         Объявляет — FVirtualShadowMapSampleResult VirtualShadowMapSample = SampleVirtualShadowMapLocal(LocalLight.Internal.VirtualShadowMapId, TranslatedWorldPosition);
348         Обновляет DynamicShadowFactor операцией *= с VirtualShadowMapSample.ShadowFactor
352     Записывает в LightAttenuation значение DynamicShadowFactor
356   Объявляет — float SurfaceShadow = 1.0f;
357   Объявляет — FDeferredLightingSplit NewLighting = GetDynamicLightingSplit(TranslatedWorldPosition, -CameraVector, GBufferData, 1, LightData, LightAttenuation, Dither, uint2(0,0), SurfaceShadow);
359   Вложенное определение — FLATTEN
370 Если (ForwardLightStruct.DirectLightingShowFlag == 0)
372   Записывает в DirectLighting.DiffuseLighting значение 0.0f
373   Записывает в DirectLighting.SpecularLighting значение 0.0f
376 Возвращает DirectLighting
```

<a id="sym-919838"></a>

## GetForwardDirectLightingForVertexLighting

Shaders/Private/ForwardLightingCommon.ush, строка 379 · function

```
float3 GetForwardDirectLightingForVertexLighting(uint GridIndex,float3 TranslatedWorldPosition,float SceneDepth,float3 WorldNormal,uint EyeIndex,float InDirectionalLightCloudShadow)
```

AST с фрагментами · строки 379–439

```
381 Объявляет — float3 DirectLighting = 0;
383 Объявляет — float3 DiffuseColor = 1.0f;
385 Объявляет — const FDirectionalLightData DirectionalLightData = GetDirectionalLightData();
387 Объявляет — BRANCH if (DirectionalLightData.HasDirectionalLight)
390 Объявляет — float3 N = WorldNormal;
391 Объявляет — float3 L = DirectionalLightData.DirectionalLightDirection;
392 Объявляет — float NoL = saturate(dot(N, L));
394 Объявляет — float3 LightColor = DirectionalLightData.DirectionalLightColor;
396 Ветка препроцессора — #if NON_DIRECTIONAL_DIRECT_LIGHTING
397   Записывает в NoL значение 1.0f
400 Объявляет — float ShadowFactor = ComputeDirectionalLightStaticShadowing(TranslatedWorldPosition);
401 Объявляет — bool bUnused = false;
402 Обновляет ShadowFactor операцией *= с ComputeDirectionalLightDynamicShadowing(TranslatedWorldPosition, SceneDepth, bUnused)
404 Ветка препроцессора — #if ENABLE_FORWARD_CLOUD_SHADOW
405   Обновляет ShadowFactor операцией *= с InDirectionalLightCloudShadow
409 Объявляет — float3 DiffuseLighting = Diffuse_Lambert(DiffuseColor);
410 Обновляет DirectLighting операцией += с LightColor * (NoL * ShadowFactor) * DiffuseLighting
413 Объявляет — const FCulledLightsGridHeader CulledLightsGridHeader = GetCulledLightsGridHeader(GridIndex);
417 Объявляет — const uint NumLightsInGridCell = min(CulledLightsGridHeader.NumLights, GetMaxLightsPerCell());
419 Объявляет — LOOP for (uint GridLightListIndex = 0;
420 Операция — GridLightListIndex < NumLightsInGridCell
420 Фрагмент с неоднозначным синтаксисом — GridLightListIndex++)
422 Объявляет — const FLocalLightData LocalLight = GetLocalLightDataFromGrid(CulledLightsGridHeader.DataStartIndex + GridLightListIndex, EyeIndex);
423 Объявляет — const FSimpleDeferredLightData LightData = ConvertToSimpleLight(LocalLight);
426 Объявляет — float3 CameraVector = 0;
427 Объявляет — float3 SpecularColor = 0;
428 Объявляет — float Roughness = 1.0f;
429 Обновляет DirectLighting операцией += с GetSimpleDynamicLighting(TranslatedWorldPosition, CameraVector, WorldNormal, 1, DiffuseColor, SpecularColor, Roughness, LightData)
433 Если (ForwardLightStruct.DirectLightingShowFlag == 0)
435   Записывает в DirectLighting значение 0.0f
438 Возвращает DirectLighting
```

<a id="sym-919839"></a>

## MortonCode

Shaders/Private/ForwardLightingCommon.ush, строка 441 · function

```
uint MortonCode(uint x)
```

AST · строки 441–448

```
445 Записывает в x значение (x ^ (x << 2)) & 0x33333333
446 Записывает в x значение (x ^ (x << 1)) & 0x55555555
447 Возвращает x
```

<a id="sym-919840"></a>

## GetImageBasedReflectionSpecular

Shaders/Private/ForwardLightingCommon.ush, строка 461 · function

```
half3 GetImageBasedReflectionSpecular(FMaterialPixelParameters MaterialParameters,float3 RayDirection,half Roughness,half IndirectIrradiance,uint GridIndex,int SingleCaptureIndex)
```

AST с фрагментами · строки 461–568

```
463 Объявляет — float3 SpecularIBL;
464 Объявляет — bool bUseLumenFrontLayerReflection = false;
466 Ветка препроцессора — #if (TRANSLUCENCY_LIGHTING_SURFACE_FORWARDSHADING || TRANSLUCENCY_LIGHTING_SURFACE_LIGHTINGVOLUME) && MATERIALBLENDING_ANY_TRANSLUCENT && PROJECT_SUPPORTS_LUMEN && !FORWARD_SHADING
468   Записывает в bUseLumenFrontLayerReflection значение UseFrontLayerReflection(MaterialParameters.ViewBufferUV, MaterialParameters.ScreenPosition.w, MATERIAL_TRANSLUCENT_PASS_AFTERMOTIONBLUR)
470   Объявляет — FRadianceCacheCoverage LumenRadianceCacheCoverage = InitRadianceCacheCoverage();
471   Записывает в LumenRadianceCacheCoverage.bValid значение false
474   Если (FinalProbeResolution > 0 && !bUseLumenFrontLayerReflection)
476     Объявляет — float ClipmapDitherRandom = InterleavedGradientNoise(MaterialParameters.SvPosition.xy, View.StateFrameIndexMod8);
477     Записывает в LumenRadianceCacheCoverage значение GetRadianceCacheCoverage(GetTranslatedWorldPosition(MaterialParameters), RayDirection, ClipmapDitherRandom)
480   Если (bUseLumenFrontLayerReflection)
482     Записывает в SpecularIBL значение SampleFrontLayerReflection(MaterialParameters.ViewBufferUV)
484   Иначе
484     Если (LumenRadianceCacheCoverage.bValid)
486       Объявляет — float ConeHalfAngle = 0;
487       Записывает в SpecularIBL значение SampleRadianceCacheInterpolated(LumenRadianceCacheCoverage, GetTranslatedWorldPosition(MaterialParameters), RayDirection, ConeHalfAngle, /*RandomScalarForStochasticInterpolation*/ 0.5f).Radiance
490   Фрагмент с неоднозначным синтаксисом — else
493 Объявляет — FCulledReflectionCapturesGridHeader CulledReflectionCapturesGridHeader = GetCulledReflectionCapturesGridHeader(GridIndex);
495 Объявляет — const bool bCompositeSkylight = true;
496 Записывает в SpecularIBL значение CompositeReflectionCapturesAndSkylightTWS( 1.0f, MaterialParameters.WorldPosition_CamRelative, RayDirection, Roughness, IndirectIrradiance, 1.0f, 0.0f, CulledReflectionCapturesGridHeader.NumReflectionCaptures, CulledReflectionCapturesGridHeader.DataStartIndex, SingleCaptureIndex, bCompositeSkylight)
510 Ветка препроцессора — #if MATERIAL_SSR && !FORWARD_SHADING
511   Если ( View.CameraCut == 0 && TranslucentBasePass.SSRQuality > 0 && !bUseLumenFrontLayerReflection)
513     Объявляет — float StepOffset = InterleavedGradientNoise( MaterialParameters.SvPosition.xy, View.StateFrameIndexMod8 );
514     Обновляет StepOffset операцией -= с 0.5
516     Объявляет — bool bDebugPrint = false;
518     Объявляет — float3 HitUVz;
519     Объявляет — float Level = 0;
521     Объявляет — bool bHit = RayCast( TranslucentBasePass.HZBTexture, TranslucentBasePass.HZBSampler, MaterialParameters.WorldPosition_CamRelative, RayDirection, Roughness, MaterialParameters.ScreenPosition.w, 12, StepOffset, TranslucentBasePass.HZBUvFactorAndInvFactor, bDebugPrint, HitUVz, Level );
531     Вложенное определение — BRANCH if( bHit )
552 Объявляет — float3 SpecularLighting = SpecularIBL.rgb;
555 Ветка препроцессора — #if !FORWARD_SHADING || MATERIAL_PLANAR_FORWARD_REFLECTIONS
557   Объявляет — BRANCH if (abs(dot(PlanarReflectionStruct.ReflectionPlane.xyz, 1)) > .0001f)
561   Объявляет — float4 PlanarReflection = ComputePlanarReflections(MaterialParameters.WorldPosition_CamRelative, MaterialParameters.WorldNormal, Roughness);
563   Записывает в SpecularLighting значение PlanarReflection.rgb + (1 - PlanarReflection.a) * SpecularLighting
567 Возвращает SpecularLighting
```

<a id="sym-919841"></a>

## GetImageBasedReflectionLighting

Shaders/Private/ForwardLightingCommon.ush, строка 570 · function

```
half3 GetImageBasedReflectionLighting(FMaterialPixelParameters MaterialParameters,half Roughness,half3 SpecularColor,half IndirectIrradiance,uint GridIndex,int SingleCaptureIndex)
```

AST · строки 570–586

```
572 Объявляет — float3 N = MaterialParameters.WorldNormal;
573 Объявляет — float3 V = MaterialParameters.CameraVector;
575 Объявляет — float3 RayDirection = 2 * dot(V, N) * N - V;
576 Объявляет — half NoV = saturate(dot(N, V));
578 Объявляет — const float3 SpecularLighting = GetImageBasedReflectionSpecular(MaterialParameters, RayDirection, Roughness, IndirectIrradiance, GridIndex, SingleCaptureIndex);
580 Ветка препроцессора — #if MATERIAL_USE_PREINTEGRATED_GF
581   Записывает в SpecularColor значение EnvBRDF(SpecularColor, Roughness, NoV)
582   Ветка препроцессора — #else
583     Записывает в SpecularColor значение EnvBRDFApprox(SpecularColor, Roughness, NoV)
585 Возвращает SpecularLighting * SpecularColor
```

<a id="sym-919842"></a>

## ComputeDirectionalLightStaticShadowing

Shaders/Private/ForwardShadowingCommon.ush, строка 9 · function

```
float ComputeDirectionalLightStaticShadowing(float3 TranslatedWorldPosition)
```

AST с фрагментами · строки 9–47

```
11 Объявляет — float ShadowFactor = 1;
12 Ветка препроцессора — #if ALLOW_STATIC_LIGHTING
13   Объявляет — BRANCH if (ForwardDirLightShadowStruct.DirectionalLightUseStaticShadowing > 0)
17   Объявляет — float4 HomogeneousShadowPosition = mul(float4(TranslatedWorldPosition, 1), ForwardDirLightShadowStruct.DirectionalLightTranslatedWorldToStaticShadow);
18   Объявляет — float2 ShadowUVs = HomogeneousShadowPosition.xy / HomogeneousShadowPosition.w;
21   Если (all(and(ShadowUVs >= 0, ShadowUVs <= 1)))
23     Операция — #define FILTER_STATIC_SHADOWING 0
24     Ветка препроцессора — #if FILTER_STATIC_SHADOWING
25       Объявляет — FPCFSamplerSettings Settings;
26       Записывает в Settings.ShadowDepthTexture значение ForwardDirLightShadowStruct.DirectionalLightStaticShadowmap
27       Записывает в Settings.ShadowDepthTextureSampler значение ForwardDirLightShadowStruct.StaticShadowmapSampler
28       Записывает в Settings.ShadowBufferSize значение ForwardDirLightShadowStruct.DirectionalLightStaticShadowBufferSize
29       Записывает в Settings.SceneDepth значение 1 - HomogeneousShadowPosition.z
30       Записывает в Settings.TransitionScale значение 40
31       Записывает в Settings.bSubsurface значение false
33       Записывает в Settings.bTreatMaxDepthUnshadowed значение true
34       Записывает в Settings.DensityMulConstant значение 0
35       Записывает в Settings.ProjectionDepthBiasParameters значение float2(0, 0)
37       Записывает в ShadowFactor значение Manual1x1PCF(ShadowUVs, Settings)
38       Ветка препроцессора — #else
40         Объявляет — float ShadowDepth = Texture2DSampleLevel(ForwardDirLightShadowStruct.DirectionalLightStaticShadowmap, ForwardDirLightShadowStruct.StaticShadowmapSampler, ShadowUVs, 0).x;
41         Записывает в ShadowFactor значение HomogeneousShadowPosition.z < ShadowDepth || ShadowDepth > .99f
46 Возвращает ShadowFactor
```

<a id="sym-919843"></a>

## GetForwardLightingCascadeIndex

Shaders/Private/ForwardShadowingCommon.ush, строка 53 · function

```
uint GetForwardLightingCascadeIndex(float4 CascadeEndDepths,float SceneDepth)
```

AST · строки 53–57

```
55 Объявляет — float4 Count = float4(SceneDepth.xxxx >= CascadeEndDepths);
56 Возвращает uint(Count.x + Count.y + Count.z + Count.w)
```

<a id="sym-919844"></a>

## ComputeDirectionalLightDynamicShadowing

Shaders/Private/ForwardShadowingCommon.ush, строка 59 · function

```
float ComputeDirectionalLightDynamicShadowing(float3 TranslatedWorldPosition,float SceneDepth,inout bool bShadowingFromValidUVArea)
```

AST · строки 59–104

```
61 Объявляет — float ShadowFactor = 1;
62 Записывает в bShadowingFromValidUVArea значение false
64 Объявляет — const uint NumCascades = ForwardDirLightShadowStruct.NumDirectionalLightCascades;
65 Если (NumCascades > 0)
67   Объявляет — uint CascadeIndex = GetForwardLightingCascadeIndex(ForwardDirLightShadowStruct.CascadeEndDepths, SceneDepth);
68   Если (CascadeIndex < NumCascades)
71     Объявляет — float4 HomogeneousShadowPosition = mul(float4(TranslatedWorldPosition, 1), ForwardDirLightShadowStruct.DirectionalLightTranslatedWorldToShadowMatrix[CascadeIndex]);
72     Объявляет — float2 ShadowUVs = HomogeneousShadowPosition.xy / HomogeneousShadowPosition.w;
73     Объявляет — float4 ShadowmapMinMax = ForwardDirLightShadowStruct.DirectionalLightShadowmapMinMax[CascadeIndex];
76     Если (all(and(ShadowUVs >= ShadowmapMinMax.xy, ShadowUVs <= ShadowmapMinMax.zw)))
78       Ветка препроцессора — #if FILTER_DIRECTIONAL_LIGHT_SHADOWING
79         Объявляет — FPCFSamplerSettings Settings;
80         Записывает в Settings.ShadowDepthTexture значение ForwardDirLightShadowStruct.DirectionalLightShadowmapAtlas
81         Записывает в Settings.ShadowDepthTextureSampler значение ForwardDirLightShadowStruct.ShadowmapSampler
82         Записывает в Settings.ShadowBufferSize значение ForwardDirLightShadowStruct.DirectionalLightShadowmapAtlasBufferSize
83         Записывает в Settings.SceneDepth значение 1 - HomogeneousShadowPosition.z
84         Записывает в Settings.TransitionScale значение 4000
85         Записывает в Settings.bSubsurface значение false
86         Записывает в Settings.bTreatMaxDepthUnshadowed значение false
87         Записывает в Settings.DensityMulConstant значение 0
88         Записывает в Settings.ProjectionDepthBiasParameters значение float2(0, 0)
90         Записывает в ShadowFactor значение Manual1x1PCF(ShadowUVs, Settings)
91         Ветка препроцессора — #else
93           Объявляет — float ShadowDepth = Texture2DSampleLevel(ForwardDirLightShadowStruct.DirectionalLightShadowmapAtlas, ForwardDirLightShadowStruct.ShadowmapSampler, ShadowUVs, 0).x;
94           Записывает в ShadowFactor значение 1 - HomogeneousShadowPosition.z < ShadowDepth - ForwardDirLightShadowStruct.DirectionalLightDepthBias.x
98       Записывает в bShadowingFromValidUVArea значение true
103 Возвращает ShadowFactor
```

<a id="sym-919845"></a>

## MainVS

Shaders/Private/FrontLayerTranslucency.usf, строка 42 · function

```
void MainVS(FVertexFactoryInput Input,out FFrontLayerTranslucencyGBufferVSToPS Output)
```

AST с фрагментами · строки 42–68

```
47 Объявляет — uint EyeIndex = 0;
48 Записывает в ResolvedView значение ResolveView()
50 Объявляет — FVertexFactoryIntermediates VFIntermediates = GetVertexFactoryIntermediates(Input);
51 Объявляет — float4 WorldPositionExcludingWPO = VertexFactoryGetWorldPosition(Input, VFIntermediates);
52 Объявляет — float4 WorldPosition = WorldPositionExcludingWPO;
53 Объявляет — float4 ClipSpacePosition;
55 Объявляет — float3x3 TangentToLocal = VertexFactoryGetTangentToLocal(Input, VFIntermediates);
56 Объявляет — FMaterialVertexParameters VertexParameters = GetMaterialVertexParameters(Input, VFIntermediates, WorldPosition.xyz, TangentToLocal);
58 Операция — ISOLATE { WorldPosition.xyz += GetMaterialWorldPositionOffset(VertexParameters)
61 Вызывает ApplyMaterialFirstPersonTransform(VertexParameters, WorldPosition.xyz)
62 Объявляет — float4 RasterizedWorldPosition = VertexFactoryGetRasterizedWorldPosition(Input, VFIntermediates, WorldPosition);
63 Записывает в ClipSpacePosition значение INVARIANT(mul(RasterizedWorldPosition, ResolvedView.TranslatedWorldToClip))
64 Записывает в Output.Position значение INVARIANT(ClipSpacePosition)
```

<a id="sym-919846"></a>

## CalcMaterialParametersEx

Shaders/Private/FrontLayerTranslucency.usf, строка 103 · prototype

```
CalcMaterialParametersEx(MaterialParameters,PixelMaterialInputs,SvPosition,ScreenPosition,bIsFrontFace,TranslatedWorldPosition,TranslatedWorldPosition)
```

Вхождение вызова · строки 103–103

```
103 В теле другой функции вызывается CalcMaterialParametersEx(MaterialParameters, PixelMaterialInputs, SvPosition, ScreenPosition, bIsFrontFace, TranslatedWorldPosition, TranslatedWorldPosition). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919847"></a>

## SubstrateUpdateTree

Shaders/Private/FrontLayerTranslucency.usf, строка 133 · prototype

```
SubstratePixelHeader. SubstrateUpdateTree(SubstrateData,V,Settings,TotalCoverage,TotalTransmittancePreCoverage)
```

Реализация для этой записи пока не установлена.

<a id="sym-919848"></a>

## GetMaterialCoverageAndClipping

Shaders/Private/FrontLayerTranslucency.usf, строка 186 · prototype

```
GetMaterialCoverageAndClipping(MaterialParameters,PixelMaterialInputs)
```

Вхождение вызова · строки 186–186

```
186 В теле другой функции вызывается GetMaterialCoverageAndClipping(MaterialParameters, PixelMaterialInputs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919849"></a>

## ApplyPixelDepthOffsetToMaterialParameters

Shaders/Private/FrontLayerTranslucency.usf, строка 189 · prototype

```
ApplyPixelDepthOffsetToMaterialParameters(MaterialParameters,PixelMaterialInputs,OutDepth)
```

Вхождение вызова · строки 189–189

```
189 В теле другой функции вызывается ApplyPixelDepthOffsetToMaterialParameters(MaterialParameters, PixelMaterialInputs, OutDepth). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919850"></a>

## InitFrontLayerTileIndirectArgsCS

Shaders/Private/FrontLayerTranslucency.usf, строка 295 · function

```
[numthreads (1,1,1)]void InitFrontLayerTileIndirectArgsCS()
```

Передаёт управление WriteDispatchIndirectArgs с аргументами RWTileIndirectArgs, 0, TileAllocator[0], 1, 1. Сам вызов записан как отдельная инструкция.

AST · строки 295–298

```
297 Вызывает WriteDispatchIndirectArgs(RWTileIndirectArgs, 0, TileAllocator[0], 1, 1)
```

<a id="sym-919851"></a>

## UseFrontLayerReflection

Shaders/Private/FrontLayerTranslucencyShared.ush, строка 15 · function

```
bool UseFrontLayerReflection(float2 BufferUV,float SceneDepth,bool bIsTranslucencyAfterMotionBlur)
```

AST · строки 15–42

```
17 Если (bIsTranslucencyAfterMotionBlur)
22   Возвращает false
25 Объявляет — bool bValid = false;
27 Ветка препроцессора — #if TRANSLUCENT_WRITING_FRONT_LAYER_TRANSPARENCY
28   Если (FrontLayerTranslucencyStruct.ReflectionEnabled > 0)
30     Объявляет — float SingleLayerDeviceZ = Texture2DSampleLevel(FrontLayerTranslucencyStruct.SceneDepth, GlobalPointClampedSampler, BufferUV, 0.0f).x;
31     Объявляет — float DeviceZ = ConvertToDeviceZ(SceneDepth);
34     Если (abs(asint(SingleLayerDeviceZ) - asint(DeviceZ)) <= FrontLayerTranslucencyStruct.RelativeDepthThreshold)
36       Записывает в bValid значение true
41 Возвращает bValid
```

<a id="sym-919852"></a>

## SampleFrontLayerReflection

Shaders/Private/FrontLayerTranslucencyShared.ush, строка 44 · function

```
float3 SampleFrontLayerReflection(float2 BufferUV)
```

AST · строки 44–50

```
46 Объявляет — const float3 Radiance = Texture2DArraySample(FrontLayerTranslucencyStruct.Reflection, GlobalPointClampedSampler, float3(BufferUV, 0.0f)).xyz * View.OneOverPreExposure;
49 Возвращает (pow(max(0.f, Radiance * (1.f / 0.18f)), FrontLayerTranslucencyStruct.Contrast) * 0.18f) * FrontLayerTranslucencyStruct.SpecularScale
```

<a id="sym-919853"></a>

## UseFrontLayerDirectLighting

Shaders/Private/FrontLayerTranslucencyShared.ush, строка 52 · function

```
bool UseFrontLayerDirectLighting(float2 BufferUV,float SceneDepth,bool bIsTranslucencyAfterMotionBlur)
```

AST · строки 52–79

```
54 Если (bIsTranslucencyAfterMotionBlur)
59   Возвращает false
62 Объявляет — bool bValid = false;
64 Ветка препроцессора — #if TRANSLUCENT_WRITING_FRONT_LAYER_TRANSPARENCY
65   Если (FrontLayerTranslucencyStruct.DirectLightingEnabled > 0)
67     Объявляет — float SingleLayerDeviceZ = Texture2DSampleLevel(FrontLayerTranslucencyStruct.SceneDepth, GlobalPointClampedSampler, BufferUV, 0.0f).x;
68     Объявляет — float DeviceZ = ConvertToDeviceZ(SceneDepth);
71     Если (abs(asint(SingleLayerDeviceZ) - asint(DeviceZ)) <= FrontLayerTranslucencyStruct.RelativeDepthThreshold)
73       Записывает в bValid значение true
78 Возвращает bValid
```

<a id="sym-919854"></a>

## SampleFrontLayerDirectLighting

Shaders/Private/FrontLayerTranslucencyShared.ush, строка 81 · function

```
float3 SampleFrontLayerDirectLighting(float2 BufferUV)
```

AST · строки 81–84

```
83 Возвращает Texture2DSample(FrontLayerTranslucencyStruct.DirectLighting, GlobalPointClampedSampler, BufferUV).xyz * View.OneOverPreExposure
```

<a id="sym-919855"></a>

## CalcFroxelSliceFromDeviceZ

Shaders/Private/Froxel/Froxel.ush, строка 24 · function

```
int CalcFroxelSliceFromDeviceZ(float DeviceZ)
```

AST · строки 24–42

```
26 Объявляет — float DeviceZScaleBias = DeviceZ * FroxelClipToViewTransformScale + FroxelClipToViewTransformBias;
28 Если (bFroxelIsOrtho)
30   Объявляет — int K = int(floor((DeviceZScaleBias - FroxelNear) * FroxelInvRadius));
31   Возвращает K
35 Если (DeviceZ == 0.0f)
37   Возвращает FROXEL_INVALID_SLICE
40 Объявляет — int K = int(floor(log2(rcp(DeviceZScaleBias) * FroxelRecNearScale) * FroxelRecLog2DepthScale1));
41 Возвращает K
```

<a id="sym-919856"></a>

## GetViewDepthFromFroxelSlice

Shaders/Private/Froxel/Froxel.ush, строка 44 · function

```
float GetViewDepthFromFroxelSlice(float SliceZ)
```

AST · строки 44–51

```
46 Если (bFroxelIsOrtho)
48   Возвращает SliceZ * FroxelRadius + FroxelNear
50 Возвращает FroxelNear * pow(FroxelDepthScale1, SliceZ)
```

<a id="sym-919857"></a>

## GetViewDepthFromFroxelSlice

Shaders/Private/Froxel/Froxel.ush, строка 53 · function

```
float GetViewDepthFromFroxelSlice(int SliceZ)
```

AST · строки 53–56

```
55 Возвращает GetViewDepthFromFroxelSlice(float(SliceZ))
```

<a id="sym-919858"></a>

## GetClipDepthFromFroxelSlice

Shaders/Private/Froxel/Froxel.ush, строка 58 · function

```
float GetClipDepthFromFroxelSlice(float SliceZ)
```

AST · строки 58–68

```
60 Объявляет — float ViewDepth = GetViewDepthFromFroxelSlice(SliceZ);
62 Объявляет — float TmpViewDepth = ViewDepth - FroxelClipToViewTransformBias;
63 Если (!bFroxelIsOrtho)
65   Записывает в TmpViewDepth значение rcp(TmpViewDepth)
67 Возвращает TmpViewDepth * FroxelViewToClipTransformScale
```

<a id="sym-919859"></a>

## PackFroxel

Shaders/Private/Froxel/Froxel.ush, строка 70 · function

```
FPackedFroxel PackFroxel(int3 Froxel)
```

AST · строки 70–76

```
72 Объявляет — FPackedFroxel Result;
73 Записывает в Result.XY значение uint(Froxel.x) | (uint(Froxel.y) << 16u)
74 Записывает в Result.Z значение Froxel.z
75 Возвращает Result
```

<a id="sym-919860"></a>

## UnpackFroxel

Shaders/Private/Froxel/Froxel.ush, строка 78 · function

```
int3 UnpackFroxel(FPackedFroxel PackedFroxel)
```

AST · строки 78–86

```
80 Объявляет — int3 Result;
81 Записывает в Result.x значение int(BitFieldExtractU32(PackedFroxel.XY, 16, 0))
82 Записывает в Result.y значение int(BitFieldExtractU32(PackedFroxel.XY, 16, 16))
83 Записывает в Result.z значение PackedFroxel.Z
85 Возвращает Result
```

<a id="sym-919861"></a>

## GetFroxelViewSpaceCenter

Shaders/Private/Froxel/Froxel.ush, строка 88 · function

```
float3 GetFroxelViewSpaceCenter(int3 Froxel)
```

AST · строки 88–97

```
90 Объявляет — float ViewSpaceCenterZ = GetViewDepthFromFroxelSlice(float(Froxel.z) + 0.5f);
91 Объявляет — float2 TmpXY = (float2(Froxel.xy) + 0.5f) * FroxelToViewScaleBias.xy + FroxelToViewScaleBias.zw;
92 Если (bFroxelIsOrtho)
94   Возвращает float3(TmpXY, ViewSpaceCenterZ)
96 Возвращает float3(TmpXY * ViewSpaceCenterZ, ViewSpaceCenterZ)
```

<a id="sym-919862"></a>

## GetFroxelViewSpaceAABB

Shaders/Private/Froxel/Froxel.ush, строка 105 · function

```
FFroxelViewBounds GetFroxelViewSpaceAABB(int3 Froxel)
```

AST · строки 105–142

```
107 Объявляет — float2 MinXY = ((float2(Froxel.xy)) * FroxelToViewScaleBias.xy + FroxelToViewScaleBias.zw);
108 Объявляет — float2 MaxXY = MinXY + FroxelToViewScaleBias.xy;
110 Объявляет — float MinViewZ = GetViewDepthFromFroxelSlice(Froxel.z);
111 Объявляет — FFroxelViewBounds Result;
112 Если (bFroxelIsOrtho)
114   Записывает в Result.Min.xy значение MinXY
115   Записывает в Result.Min.z значение MinViewZ
116   Записывает в Result.Max.xy значение MaxXY
117   Записывает в Result.Max.z значение MinViewZ + FroxelRadius
118   Возвращает Result
121 Если (abs(MinXY.x) > abs(MaxXY.x))
123   Вызывает Swap(MinXY.x, MaxXY.x)
125 Если (abs(MinXY.y) > abs(MaxXY.y))
127   Вызывает Swap(MinXY.y, MaxXY.y)
130 Объявляет — float MaxViewZ = MinViewZ * FroxelDepthScale1;
133 Объявляет — float2 ExtNear = MinXY * MinViewZ;
134 Объявляет — float2 ExtFar = MaxXY * MaxViewZ;
136 Записывает в Result.Min.xy значение min(ExtNear, ExtFar)
137 Записывает в Result.Min.z значение MinViewZ
138 Записывает в Result.Max.xy значение max(ExtNear, ExtFar)
139 Записывает в Result.Max.z значение MaxViewZ
141 Возвращает Result
```

<a id="sym-919863"></a>

## GetFroxelClipBounds

Shaders/Private/Froxel/Froxel.ush, строка 150 · function

```
FFroxelClipBounds GetFroxelClipBounds(int3 Froxel)
```

AST · строки 150–163

```
152 Объявляет — float MinDeviceZ = GetClipDepthFromFroxelSlice(Froxel.z);
153 Объявляет — float MaxDeviceZ = GetClipDepthFromFroxelSlice(Froxel.z + 1.0f);
155 Объявляет — float2 MinClipSpaceXY = ((float2(Froxel.xy)) * FroxelToClipScaleBias.xy + FroxelToClipScaleBias.zw);
156 Объявляет — float2 MaxClipSpaceXY = MinClipSpaceXY + FroxelToClipScaleBias.xy;
158 Объявляет — FFroxelClipBounds Result;
159 Записывает в Result.ClipMin значение float3(MinClipSpaceXY, MinDeviceZ)
160 Записывает в Result.ClipMax значение float3(MaxClipSpaceXY, MaxDeviceZ)
162 Возвращает Result
```

<a id="sym-919864"></a>

## GroupActiveAnyTrue

Shaders/Private/Froxel/FroxelBuild.ush, строка 20 · function

```
bool GroupActiveAnyTrue(bool bValue)
```

AST · строки 20–50

```
22 Ветка препроцессора — #if FEATURE_LEVEL >= FEATURE_LEVEL_SM6 || PLATFORM_SUPPORTS_SM6_0_WAVE_OPERATIONS
23   Объявляет — bool bWaveValue = WaveActiveAnyTrue(bValue);
24   Объявляет — const uint LaneCount = WaveGetLaneCount();
26   Если (LaneCount >= FROXEL_HASH_THREAD_GROUP_SIZE)
28     Возвращает bWaveValue
31   Если (!WaveIsFirstLane())
33     Записывает в bWaveValue значение false
35   Ветка препроцессора — #else
36     Объявляет — bool bWaveValue = bValue;
40 Записывает в GroupShared_FroxelAnyTrue значение 0
41 Вызывает GroupMemoryBarrierWithGroupSync()
42 Если (bWaveValue)
44   Записывает в GroupShared_FroxelAnyTrue значение 1
46 Вызывает GroupMemoryBarrierWithGroupSync()
47 Объявляет — bool bResult = GroupShared_FroxelAnyTrue != 0;
48 Вызывает GroupMemoryBarrierWithGroupSync()
49 Возвращает bResult
```

<a id="sym-919865"></a>

## EmitFroxel

Shaders/Private/Froxel/FroxelBuild.ush, строка 52 · function

```
void EmitFroxel(int3 Froxel)
```

AST · строки 52–58

```
55 Объявляет — uint WriteOffset = 0;
56 Вызывает WaveInterlockedAddScalarInGroups(OutFroxelArgs[FroxelArgsOffset * FroxelArgsStride + 3], OutFroxelArgs[FroxelArgsOffset * FroxelArgsStride], 64, 1, WriteOffset)
57 Записывает в OutFroxels[WriteOffset] значение PackFroxel(Froxel)
```

<a id="sym-919866"></a>

## EmitValidFroxel

Shaders/Private/Froxel/FroxelBuild.ush, строка 60 · function

```
void EmitValidFroxel(int3 Froxel)
```

AST · строки 60–66

```
62 Если (Froxel.z != FROXEL_INVALID_SLICE)
64   Вызывает EmitFroxel(Froxel)
```

<a id="sym-919867"></a>

## WriteHashedSlice

Shaders/Private/Froxel/FroxelBuild.ush, строка 68 · function

```
void WriteHashedSlice(uint PackedSliceId)
```

AST · строки 68–74

```
70 Если (PackedSliceId < FROXEL_INVALID_PACKED_SLICE)
72   Записывает в FROXEL_SHARED_HASH_BUFFER_VAR[PackedSliceId % FROXEL_HASH_BUFFER_SIZE] значение PackedSliceId
```

<a id="sym-919868"></a>

## CheckHashedSlice

Shaders/Private/Froxel/FroxelBuild.ush, строка 76 · function

```
void CheckHashedSlice(inout uint PackedSliceId,inout bool bAnyValidLeft)
```

AST · строки 76–89

```
78 Если (PackedSliceId < FROXEL_INVALID_PACKED_SLICE)
80   Если (FROXEL_SHARED_HASH_BUFFER_VAR[PackedSliceId % FROXEL_HASH_BUFFER_SIZE] == PackedSliceId)
82     Записывает в PackedSliceId значение FROXEL_INVALID_PACKED_SLICE
85 Если (PackedSliceId < FROXEL_INVALID_PACKED_SLICE)
87   Записывает в bAnyValidLeft значение true
```

<a id="sym-919869"></a>

## HashReduceFroxels

Shaders/Private/Froxel/FroxelBuild.ush, строка 92 · function

```
void HashReduceFroxels(int MaxValid,uint GroupThreadIndex,uint LocalLinearTileId,uint2 GroupTileOffset,uint4 SortedSlices)
```

AST с фрагментами · строки 92–162

```
95 Записывает в SortedSlices.x значение (uint(SortedSlices.x) << 2u) | LocalLinearTileId
96 Если (MaxValid > 1)
98   Записывает в SortedSlices.y значение (uint(SortedSlices.y) << 2u) | LocalLinearTileId
100 Если (MaxValid > 2)
102   Записывает в SortedSlices.z значение (uint(SortedSlices.z) << 2u) | LocalLinearTileId
104 Если (MaxValid > 3)
106   Записывает в SortedSlices.w значение (uint(SortedSlices.w) << 2u) | LocalLinearTileId
109 Объявляет — LOOP for (int Iter = 0;
110 Операция — Iter < 4
110 Фрагмент с неоднозначным синтаксисом — ++Iter)
112 Записывает в FROXEL_SHARED_HASH_BUFFER_VAR[GroupThreadIndex] значение FROXEL_INVALID_PACKED_SLICE
113 Вызывает GroupMemoryBarrierWithGroupSync()
114 Записывает в GroupShared_FroxelWorkLeft значение 0
117 Вызывает WriteHashedSlice(SortedSlices.x)
118 Если (MaxValid > 1)
120   Вызывает WriteHashedSlice(SortedSlices.y)
122 Если (MaxValid > 2)
124   Вызывает WriteHashedSlice(SortedSlices.z)
126 Если (MaxValid > 3)
128   Вызывает WriteHashedSlice(SortedSlices.w)
130 Вызывает GroupMemoryBarrierWithGroupSync()
133 Объявляет — bool bAnyValidLeft = false;
134 Вызывает CheckHashedSlice(SortedSlices.x, bAnyValidLeft)
135 Если (MaxValid > 1)
137   Вызывает CheckHashedSlice(SortedSlices.y, bAnyValidLeft)
139 Если (MaxValid > 2)
141   Вызывает CheckHashedSlice(SortedSlices.z, bAnyValidLeft)
143 Если (MaxValid > 3)
145   Вызывает CheckHashedSlice(SortedSlices.w, bAnyValidLeft)
148 Объявляет — uint PackedId = FROXEL_SHARED_HASH_BUFFER_VAR[GroupThreadIndex];
149 Если (PackedId < FROXEL_INVALID_PACKED_SLICE)
151   Объявляет — uint2 FinishedLocalTileId = uint2(PackedId & 1u, (PackedId & 2u) >> 1u);
152   Объявляет — int3 FinishedFroxel = int3(GroupTileOffset + FinishedLocalTileId, int(PackedId >> 2u) - int(FROXEL_PACKED_SLICE_BIAS));
154   Вызывает EmitFroxel(FinishedFroxel)
157 Если (GroupActiveAnyTrue(bAnyValidLeft))
159   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-919870"></a>

## CompSwap

Shaders/Private/Froxel/FroxelBuild.ush, строка 164 · function

```
void CompSwap(inout uint A,inout uint B)
```

AST · строки 164–170

```
166 Если (A > B)
168   Вызывает Swap(A, B)
```

<a id="sym-919871"></a>

## HashBuildFroxelsFromDeviceZ

Shaders/Private/Froxel/FroxelBuild.ush, строка 172 · function

```
void HashBuildFroxelsFromDeviceZ(float4 DeviceZ,uint GroupThreadIndex,uint LocalLinearTileId,uint2 GroupTileOffset)
```

AST · строки 172–217

```
174 Объявляет — int4 Slice2x2;
175 Записывает в Slice2x2.x значение CalcFroxelSliceFromDeviceZ(DeviceZ.x)
176 Записывает в Slice2x2.y значение CalcFroxelSliceFromDeviceZ(DeviceZ.y)
177 Записывает в Slice2x2.z значение CalcFroxelSliceFromDeviceZ(DeviceZ.z)
178 Записывает в Slice2x2.w значение CalcFroxelSliceFromDeviceZ(DeviceZ.w)
180 Объявляет — uint4 SortedSlices = uint4(Slice2x2 + FROXEL_PACKED_SLICE_BIAS);
183 Вызывает CompSwap(SortedSlices.x, SortedSlices.z)
184 Вызывает CompSwap(SortedSlices.y, SortedSlices.w)
185 Вызывает CompSwap(SortedSlices.x, SortedSlices.y)
186 Вызывает CompSwap(SortedSlices.z, SortedSlices.w)
187 Вызывает CompSwap(SortedSlices.y, SortedSlices.z)
190 Записывает в SortedSlices.w значение select(SortedSlices.w != SortedSlices.z, SortedSlices.w, FROXEL_INVALID_SLICE)
191 Записывает в SortedSlices.z значение select(SortedSlices.z != SortedSlices.y, SortedSlices.z, FROXEL_INVALID_SLICE)
192 Записывает в SortedSlices.y значение select(SortedSlices.y != SortedSlices.x, SortedSlices.y, FROXEL_INVALID_SLICE)
195 Вызывает CompSwap(SortedSlices.y, SortedSlices.w)
196 Вызывает CompSwap(SortedSlices.y, SortedSlices.z)
197 Вызывает CompSwap(SortedSlices.z, SortedSlices.w)
200 Если (GroupActiveAnyTrue(SortedSlices.w < FROXEL_INVALID_SLICE))
202   Вызывает HashReduceFroxels(4, GroupThreadIndex, LocalLinearTileId, GroupTileOffset, SortedSlices)
205 Иначе
205   Если (GroupActiveAnyTrue(SortedSlices.z < FROXEL_INVALID_SLICE))
207     Вызывает HashReduceFroxels(3, GroupThreadIndex, LocalLinearTileId, GroupTileOffset, SortedSlices)
209   Иначе
209     Если (GroupActiveAnyTrue(SortedSlices.y < FROXEL_INVALID_SLICE))
211       Вызывает HashReduceFroxels(2, GroupThreadIndex, LocalLinearTileId, GroupTileOffset, SortedSlices)
213     Иначе
213       Если (GroupActiveAnyTrue(SortedSlices.x < FROXEL_INVALID_SLICE))
215         Вызывает HashReduceFroxels(1, GroupThreadIndex, LocalLinearTileId, GroupTileOffset, SortedSlices)
```

<a id="sym-919872"></a>

## HashBuildFroxelsFromDeviceZ

Shaders/Private/Froxel/FroxelBuild.ush, строка 219 · function

```
void HashBuildFroxelsFromDeviceZ(float DeviceZ,uint GroupThreadIndex,uint LocalLinearTileId,uint2 GroupTileOffset)
```

AST · строки 219–230

```
221 Объявляет — int4 SortedSlices;
223 Записывает в SortedSlices.x значение CalcFroxelSliceFromDeviceZ(DeviceZ) + FROXEL_PACKED_SLICE_BIAS
224 Записывает в SortedSlices.y значение SortedSlices.z = SortedSlices.w = FROXEL_INVALID_SLICE
226 Если (GroupActiveAnyTrue(SortedSlices.x < FROXEL_INVALID_SLICE))
228   Вызывает HashReduceFroxels(1, GroupThreadIndex, LocalLinearTileId, GroupTileOffset, SortedSlices)
```

<a id="sym-919873"></a>

## FxaaLuma

Shaders/Private/Fxaa3_11.ush, строка 711 · function

```
FxaaFloat FxaaLuma(FxaaFloat4 rgba)
```

AST · строки 711–714

```
713 Возвращает dot(rgba.rgb, FxaaFloat3(0.299f, 0.587f, 0.114f))
```

<a id="sym-919874"></a>

## FxaaLuma

Shaders/Private/Fxaa3_11.ush, строка 717 · function

```
FxaaFloat FxaaLuma(FxaaFloat4 rgba)
```

AST · строки 717–717

```
717 Возвращает rgba.w
```

<a id="sym-919875"></a>

## FxaaLuma

Shaders/Private/Fxaa3_11.ush, строка 722 · function

```
FxaaFloat FxaaLuma(FxaaFloat4 rgba)
```

AST · строки 722–722

```
722 Возвращает rgba.y
```

<a id="sym-919876"></a>

## FxaaPixelShader

Shaders/Private/Fxaa3_11.ush, строка 735 · function

```
FxaaFloat4 FxaaPixelShader(FxaaFloat2 pos,FxaaFloat4 fxaaConsolePosPos,FxaaTex tex,FxaaTex fxaaConsole360TexExpBiasNegOne,FxaaTex fxaaConsole360TexExpBiasNegTwo,FxaaFloat2 fxaaQualityRcpFrame,FxaaFloat4 fxaaConsoleRcpFrameOpt,FxaaFloat4 fxaaConsoleRcpFrameOpt2,FxaaFloat4 fxaaConsole360RcpFrameOpt2,FxaaFloat fxaaQualitySubpix,FxaaFloat fxaaQualityEdgeThreshold,FxaaFloat fxaaQualityEdgeThresholdMin,FxaaFloat fxaaConsoleEdgeSharpness,FxaaFloat fxaaConsoleEdgeThreshold,FxaaFloat fxaaConsoleEdgeThresholdMin,FxaaFloat4 fxaaConsole360ConstDir)
```

AST с фрагментами · строки 735–1252

```
894 Объявляет — FxaaFloat2 posM;
895 Записывает в posM.x значение pos.x
896 Записывает в posM.y значение pos.y
897 Ветка препроцессора — #if (FXAA_GATHER4_ALPHA == 1)
898   Ветка препроцессора — #if (FXAA_DISCARD == 0)
899     Объявляет — FxaaFloat4 rgbyM = FxaaTexTop(tex, posM);
900     Ветка препроцессора — #if (FXAA_GREEN_AS_LUMA == 0)
901       Операция — #define lumaM FxaaLuma(rgbyM)
902       Ветка препроцессора — #else
903         Операция — #define lumaM rgbyM.y
906   Ветка препроцессора — #if (FXAA_GREEN_AS_LUMA == 0)
907     Объявляет — FxaaFloat4 luma4A = FxaaTexAlpha4(tex, posM);
908     Объявляет — FxaaFloat4 luma4B = FxaaTexOffAlpha4(tex, posM, FxaaInt2(-1, -1));
909     Ветка препроцессора — #else
910       Объявляет — FxaaFloat4 luma4A = FxaaTexGreen4(tex, posM);
911       Объявляет — FxaaFloat4 luma4B = FxaaTexOffGreen4(tex, posM, FxaaInt2(-1, -1));
913   Ветка препроцессора — #if (FXAA_DISCARD == 1)
914     Операция — #define lumaM luma4A.w
916   Операция — #define lumaE luma4A.z
917   Операция — #define lumaS luma4A.x
918   Операция — #define lumaSE luma4A.y
919   Операция — #define lumaNW luma4B.w
920   Операция — #define lumaN luma4B.z
921   Операция — #define lumaW luma4B.x
922   Ветка препроцессора — #else
923     Объявляет — FxaaFloat4 rgbyM = FxaaTexTop(tex, posM);
924     Ветка препроцессора — #if (FXAA_GREEN_AS_LUMA == 0)
925       Операция — #define lumaM FxaaLuma(rgbyM)
926       Ветка препроцессора — #else
927         Операция — #define lumaM rgbyM.y
929     Объявляет — FxaaFloat lumaS = FxaaLuma(FxaaTexOff(tex, posM, FxaaInt2( 0, 1), fxaaQualityRcpFrame.xy));
930     Объявляет — FxaaFloat lumaE = FxaaLuma(FxaaTexOff(tex, posM, FxaaInt2( 1, 0), fxaaQualityRcpFrame.xy));
931     Объявляет — FxaaFloat lumaN = FxaaLuma(FxaaTexOff(tex, posM, FxaaInt2( 0,-1), fxaaQualityRcpFrame.xy));
932     Объявляет — FxaaFloat lumaW = FxaaLuma(FxaaTexOff(tex, posM, FxaaInt2(-1, 0), fxaaQualityRcpFrame.xy));
935 Объявляет — FxaaFloat maxSM = max(lumaS, lumaM);
936 Объявляет — FxaaFloat minSM = min(lumaS, lumaM);
937 Объявляет — FxaaFloat maxESM = max(lumaE, maxSM);
938 Объявляет — FxaaFloat minESM = min(lumaE, minSM);
939 Объявляет — FxaaFloat maxWN = max(lumaN, lumaW);
940 Объявляет — FxaaFloat minWN = min(lumaN, lumaW);
941 Объявляет — FxaaFloat rangeMax = max(maxWN, maxESM);
942 Объявляет — FxaaFloat rangeMin = min(minWN, minESM);
943 Объявляет — FxaaFloat rangeMaxScaled = rangeMax * fxaaQualityEdgeThreshold;
944 Объявляет — FxaaFloat range = rangeMax - rangeMin;
945 Объявляет — FxaaFloat rangeMaxClamped = max(fxaaQualityEdgeThresholdMin, rangeMaxScaled);
946 Объявляет — FxaaBool earlyExit = range < rangeMaxClamped;
948 Если (earlyExit)
948   Операция — 
949 Ветка препроцессора — #if (FXAA_DISCARD == 1)
950   Операция — FxaaDiscard
951   Ветка препроцессора — #else
952     Возвращает rgbyM
955 Ветка препроцессора — #if (FXAA_GATHER4_ALPHA == 0)
956   Объявляет — FxaaFloat lumaNW = FxaaLuma(FxaaTexOff(tex, posM, FxaaInt2(-1,-1), fxaaQualityRcpFrame.xy));
957   Объявляет — FxaaFloat lumaSE = FxaaLuma(FxaaTexOff(tex, posM, FxaaInt2( 1, 1), fxaaQualityRcpFrame.xy));
958   Объявляет — FxaaFloat lumaNE = FxaaLuma(FxaaTexOff(tex, posM, FxaaInt2( 1,-1), fxaaQualityRcpFrame.xy));
959   Объявляет — FxaaFloat lumaSW = FxaaLuma(FxaaTexOff(tex, posM, FxaaInt2(-1, 1), fxaaQualityRcpFrame.xy));
960   Ветка препроцессора — #else
961     Объявляет — FxaaFloat lumaNE = FxaaLuma(FxaaTexOff(tex, posM, FxaaInt2(1, -1), fxaaQualityRcpFrame.xy));
962     Объявляет — FxaaFloat lumaSW = FxaaLuma(FxaaTexOff(tex, posM, FxaaInt2(-1, 1), fxaaQualityRcpFrame.xy));
965 Объявляет — FxaaFloat lumaNS = lumaN + lumaS;
966 Объявляет — FxaaFloat lumaWE = lumaW + lumaE;
967 Объявляет — FxaaFloat subpixRcpRange = 1.0/range;
968 Объявляет — FxaaFloat subpixNSWE = lumaNS + lumaWE;
969 Объявляет — FxaaFloat edgeHorz1 = (-2.0 * lumaM) + lumaNS;
970 Объявляет — FxaaFloat edgeVert1 = (-2.0 * lumaM) + lumaWE;
972 Объявляет — FxaaFloat lumaNESE = lumaNE + lumaSE;
973 Объявляет — FxaaFloat lumaNWNE = lumaNW + lumaNE;
974 Объявляет — FxaaFloat edgeHorz2 = (-2.0 * lumaE) + lumaNESE;
975 Объявляет — FxaaFloat edgeVert2 = (-2.0 * lumaN) + lumaNWNE;
977 Объявляет — FxaaFloat lumaNWSW = lumaNW + lumaSW;
978 Объявляет — FxaaFloat lumaSWSE = lumaSW + lumaSE;
979 Объявляет — FxaaFloat edgeHorz4 = (abs(edgeHorz1) * 2.0) + abs(edgeHorz2);
980 Объявляет — FxaaFloat edgeVert4 = (abs(edgeVert1) * 2.0) + abs(edgeVert2);
981 Объявляет — FxaaFloat edgeHorz3 = (-2.0 * lumaW) + lumaNWSW;
982 Объявляет — FxaaFloat edgeVert3 = (-2.0 * lumaS) + lumaSWSE;
983 Объявляет — FxaaFloat edgeHorz = abs(edgeHorz3) + edgeHorz4;
984 Объявляет — FxaaFloat edgeVert = abs(edgeVert3) + edgeVert4;
986 Объявляет — FxaaFloat subpixNWSWNESE = lumaNWSW + lumaNESE;
987 Объявляет — FxaaFloat lengthSign = fxaaQualityRcpFrame.x;
988 Объявляет — FxaaBool horzSpan = edgeHorz >= edgeVert;
989 Объявляет — FxaaFloat subpixA = subpixNSWE * 2.0 + subpixNWSWNESE;
991 Если (!horzSpan)
991   Записывает в lumaN значение lumaW
992 Если (!horzSpan)
992   Записывает в lumaS значение lumaE
993 Если (horzSpan)
993   Записывает в lengthSign значение fxaaQualityRcpFrame.y
994 Объявляет — FxaaFloat subpixB = (subpixA * (1.0/12.0)) - lumaM;
996 Объявляет — FxaaFloat gradientN = lumaN - lumaM;
997 Объявляет — FxaaFloat gradientS = lumaS - lumaM;
998 Объявляет — FxaaFloat lumaNN = lumaN + lumaM;
999 Объявляет — FxaaFloat lumaSS = lumaS + lumaM;
1000 Объявляет — FxaaBool pairN = abs(gradientN) >= abs(gradientS);
1001 Объявляет — FxaaFloat gradient = max(abs(gradientN), abs(gradientS));
1002 Если (pairN)
1002   Записывает в lengthSign значение -lengthSign
1003 Объявляет — FxaaFloat subpixC = FxaaSat(abs(subpixB) * subpixRcpRange);
1005 Объявляет — FxaaFloat2 posB;
1006 Записывает в posB.x значение posM.x
1007 Записывает в posB.y значение posM.y
1008 Объявляет — FxaaFloat2 offNP;
1009 Записывает в offNP.x значение (!horzSpan) ? 0.0 : fxaaQualityRcpFrame.x
1010 Записывает в offNP.y значение ( horzSpan) ? 0.0 : fxaaQualityRcpFrame.y
1011 Если (!horzSpan)
1011   Обновляет posB.x операцией += с lengthSign * 0.5
1012 Если ( horzSpan)
1012   Обновляет posB.y операцией += с lengthSign * 0.5
1014 Объявляет — FxaaFloat2 posN;
1015 Записывает в posN.x значение posB.x - offNP.x * FXAA_QUALITY__P0
1016 Записывает в posN.y значение posB.y - offNP.y * FXAA_QUALITY__P0
1017 Объявляет — FxaaFloat2 posP;
1018 Записывает в posP.x значение posB.x + offNP.x * FXAA_QUALITY__P0
1019 Записывает в posP.y значение posB.y + offNP.y * FXAA_QUALITY__P0
1020 Объявляет — FxaaFloat subpixD = ((-2.0)*subpixC) + 3.0;
1021 Объявляет — FxaaFloat lumaEndN = FxaaLuma(FxaaTexTop(tex, posN));
1022 Объявляет — FxaaFloat subpixE = subpixC * subpixC;
1023 Объявляет — FxaaFloat lumaEndP = FxaaLuma(FxaaTexTop(tex, posP));
1025 Если (!pairN)
1025   Записывает в lumaNN значение lumaSS
1026 Объявляет — FxaaFloat gradientScaled = gradient * 1.0/4.0;
1027 Объявляет — FxaaFloat lumaMM = lumaM - lumaNN * 0.5;
1028 Объявляет — FxaaFloat subpixF = subpixD * subpixE;
1029 Объявляет — FxaaBool lumaMLTZero = lumaMM < 0.0;
1031 Обновляет lumaEndN операцией -= с lumaNN * 0.5
1032 Обновляет lumaEndP операцией -= с lumaNN * 0.5
1033 Объявляет — FxaaBool doneN = abs(lumaEndN) >= gradientScaled;
1034 Объявляет — FxaaBool doneP = abs(lumaEndP) >= gradientScaled;
1035 Если (!doneN)
1035   Обновляет posN.x операцией -= с offNP.x * FXAA_QUALITY__P1
1036 Если (!doneN)
1036   Обновляет posN.y операцией -= с offNP.y * FXAA_QUALITY__P1
1037 Объявляет — FxaaBool doneNP = (!doneN) || (!doneP);
1038 Если (!doneP)
1038   Обновляет posP.x операцией += с offNP.x * FXAA_QUALITY__P1
1039 Если (!doneP)
1039   Обновляет posP.y операцией += с offNP.y * FXAA_QUALITY__P1
1041 Если (doneNP)
1042   Если (!doneN)
1042     Записывает в lumaEndN значение FxaaLuma(FxaaTexTop(tex, posN.xy))
1043   Если (!doneP)
1043     Записывает в lumaEndP значение FxaaLuma(FxaaTexTop(tex, posP.xy))
1044   Если (!doneN)
1044     Записывает в lumaEndN значение lumaEndN - lumaNN * 0.5
1045   Если (!doneP)
1045     Записывает в lumaEndP значение lumaEndP - lumaNN * 0.5
1046   Записывает в doneN значение abs(lumaEndN) >= gradientScaled
1047   Записывает в doneP значение abs(lumaEndP) >= gradientScaled
1048   Если (!doneN)
1048     Обновляет posN.x операцией -= с offNP.x * FXAA_QUALITY__P2
1049   Если (!doneN)
1049     Обновляет posN.y операцией -= с offNP.y * FXAA_QUALITY__P2
1050   Записывает в doneNP значение (!doneN) || (!doneP)
1051   Если (!doneP)
1051     Обновляет posP.x операцией += с offNP.x * FXAA_QUALITY__P2
1052   Если (!doneP)
1052     Обновляет posP.y операцией += с offNP.y * FXAA_QUALITY__P2
1054   Ветка препроцессора — #if (FXAA_QUALITY__PS > 3)
1055     Если (doneNP)
1056       Если (!doneN)
1056         Записывает в lumaEndN значение FxaaLuma(FxaaTexTop(tex, posN.xy))
1057       Если (!doneP)
1057         Записывает в lumaEndP значение FxaaLuma(FxaaTexTop(tex, posP.xy))
1058       Если (!doneN)
1058         Записывает в lumaEndN значение lumaEndN - lumaNN * 0.5
1059       Если (!doneP)
1059         Записывает в lumaEndP значение lumaEndP - lumaNN * 0.5
1060       Записывает в doneN значение abs(lumaEndN) >= gradientScaled
1061       Записывает в doneP значение abs(lumaEndP) >= gradientScaled
1062       Если (!doneN)
1062         Обновляет posN.x операцией -= с offNP.x * FXAA_QUALITY__P3
1063       Если (!doneN)
1063         Обновляет posN.y операцией -= с offNP.y * FXAA_QUALITY__P3
1064       Записывает в doneNP значение (!doneN) || (!doneP)
1065       Если (!doneP)
1065         Обновляет posP.x операцией += с offNP.x * FXAA_QUALITY__P3
1066       Если (!doneP)
1066         Обновляет posP.y операцией += с offNP.y * FXAA_QUALITY__P3
1068       Ветка препроцессора — #if (FXAA_QUALITY__PS > 4)
1069         Если (doneNP)
1070           Если (!doneN)
1070             Записывает в lumaEndN значение FxaaLuma(FxaaTexTop(tex, posN.xy))
1071           Если (!doneP)
1071             Записывает в lumaEndP значение FxaaLuma(FxaaTexTop(tex, posP.xy))
1072           Если (!doneN)
1072             Записывает в lumaEndN значение lumaEndN - lumaNN * 0.5
1073           Если (!doneP)
1073             Записывает в lumaEndP значение lumaEndP - lumaNN * 0.5
1074           Записывает в doneN значение abs(lumaEndN) >= gradientScaled
1075           Записывает в doneP значение abs(lumaEndP) >= gradientScaled
1076           Если (!doneN)
1076             Обновляет posN.x операцией -= с offNP.x * FXAA_QUALITY__P4
1077           Если (!doneN)
1077             Обновляет posN.y операцией -= с offNP.y * FXAA_QUALITY__P4
1078           Записывает в doneNP значение (!doneN) || (!doneP)
1079           Если (!doneP)
1079             Обновляет posP.x операцией += с offNP.x * FXAA_QUALITY__P4
1080           Если (!doneP)
1080             Обновляет posP.y операцией += с offNP.y * FXAA_QUALITY__P4
1082           Ветка препроцессора — #if (FXAA_QUALITY__PS > 5)
1083             Если (doneNP)
1084               Если (!doneN)
1084                 Записывает в lumaEndN значение FxaaLuma(FxaaTexTop(tex, posN.xy))
1085               Если (!doneP)
1085                 Записывает в lumaEndP значение FxaaLuma(FxaaTexTop(tex, posP.xy))
1086               Если (!doneN)
1086                 Записывает в lumaEndN значение lumaEndN - lumaNN * 0.5
1087               Если (!doneP)
1087                 Записывает в lumaEndP значение lumaEndP - lumaNN * 0.5
1088               Записывает в doneN значение abs(lumaEndN) >= gradientScaled
1089               Записывает в doneP значение abs(lumaEndP) >= gradientScaled
1090               Если (!doneN)
1090                 Обновляет posN.x операцией -= с offNP.x * FXAA_QUALITY__P5
1091               Если (!doneN)
1091                 Обновляет posN.y операцией -= с offNP.y * FXAA_QUALITY__P5
1092               Записывает в doneNP значение (!doneN) || (!doneP)
1093               Если (!doneP)
1093                 Обновляет posP.x операцией += с offNP.x * FXAA_QUALITY__P5
1094               Если (!doneP)
1094                 Обновляет posP.y операцией += с offNP.y * FXAA_QUALITY__P5
1096               Ветка препроцессора — #if (FXAA_QUALITY__PS > 6)
1097                 Если (doneNP)
1098                   Если (!doneN)
1098                     Записывает в lumaEndN значение FxaaLuma(FxaaTexTop(tex, posN.xy))
1099                   Если (!doneP)
1099                     Записывает в lumaEndP значение FxaaLuma(FxaaTexTop(tex, posP.xy))
1100                   Если (!doneN)
1100                     Записывает в lumaEndN значение lumaEndN - lumaNN * 0.5
1101                   Если (!doneP)
1101                     Записывает в lumaEndP значение lumaEndP - lumaNN * 0.5
1102                   Записывает в doneN значение abs(lumaEndN) >= gradientScaled
1103                   Записывает в doneP значение abs(lumaEndP) >= gradientScaled
1104                   Если (!doneN)
1104                     Обновляет posN.x операцией -= с offNP.x * FXAA_QUALITY__P6
1105                   Если (!doneN)
1105                     Обновляет posN.y операцией -= с offNP.y * FXAA_QUALITY__P6
1106                   Записывает в doneNP значение (!doneN) || (!doneP)
1107                   Если (!doneP)
1107                     Обновляет posP.x операцией += с offNP.x * FXAA_QUALITY__P6
1108                   Если (!doneP)
1108                     Обновляет posP.y операцией += с offNP.y * FXAA_QUALITY__P6
1110                   Ветка препроцессора — #if (FXAA_QUALITY__PS > 7)
1111                     Если (doneNP)
1112                       Если (!doneN)
1112                         Записывает в lumaEndN значение FxaaLuma(FxaaTexTop(tex, posN.xy))
1113                       Если (!doneP)
1113                         Записывает в lumaEndP значение FxaaLuma(FxaaTexTop(tex, posP.xy))
1114                       Если (!doneN)
1114                         Записывает в lumaEndN значение lumaEndN - lumaNN * 0.5
1115                       Если (!doneP)
1115                         Записывает в lumaEndP значение lumaEndP - lumaNN * 0.5
1116                       Записывает в doneN значение abs(lumaEndN) >= gradientScaled
1117                       Записывает в doneP значение abs(lumaEndP) >= gradientScaled
1118                       Если (!doneN)
1118                         Обновляет posN.x операцией -= с offNP.x * FXAA_QUALITY__P7
1119                       Если (!doneN)
1119                         Обновляет posN.y операцией -= с offNP.y * FXAA_QUALITY__P7
1120                       Записывает в doneNP значение (!doneN) || (!doneP)
1121                       Если (!doneP)
1121                         Обновляет posP.x операцией += с offNP.x * FXAA_QUALITY__P7
1122                       Если (!doneP)
1122                         Обновляет posP.y операцией += с offNP.y * FXAA_QUALITY__P7
1124                       Ветка препроцессора — #if (FXAA_QUALITY__PS > 8)
1125                         Если (doneNP)
1126                           Если (!doneN)
1126                             Записывает в lumaEndN значение FxaaLuma(FxaaTexTop(tex, posN.xy))
1127                           Если (!doneP)
1127                             Записывает в lumaEndP значение FxaaLuma(FxaaTexTop(tex, posP.xy))
1128                           Если (!doneN)
1128                             Записывает в lumaEndN значение lumaEndN - lumaNN * 0.5
1129                           Если (!doneP)
1129                             Записывает в lumaEndP значение lumaEndP - lumaNN * 0.5
1130                           Записывает в doneN значение abs(lumaEndN) >= gradientScaled
1131                           Записывает в doneP значение abs(lumaEndP) >= gradientScaled
1132                           Если (!doneN)
1132                             Обновляет posN.x операцией -= с offNP.x * FXAA_QUALITY__P8
1133                           Если (!doneN)
1133                             Обновляет posN.y операцией -= с offNP.y * FXAA_QUALITY__P8
1134                           Записывает в doneNP значение (!doneN) || (!doneP)
1135                           Если (!doneP)
1135                             Обновляет posP.x операцией += с offNP.x * FXAA_QUALITY__P8
1136                           Если (!doneP)
1136                             Обновляет posP.y операцией += с offNP.y * FXAA_QUALITY__P8
1138                           Ветка препроцессора — #if (FXAA_QUALITY__PS > 9)
1139                             Если (doneNP)
1140                               Если (!doneN)
1140                                 Записывает в lumaEndN значение FxaaLuma(FxaaTexTop(tex, posN.xy))
1141                               Если (!doneP)
1141                                 Записывает в lumaEndP значение FxaaLuma(FxaaTexTop(tex, posP.xy))
1142                               Если (!doneN)
1142                                 Записывает в lumaEndN значение lumaEndN - lumaNN * 0.5
1143                               Если (!doneP)
1143                                 Записывает в lumaEndP значение lumaEndP - lumaNN * 0.5
1144                               Записывает в doneN значение abs(lumaEndN) >= gradientScaled
1145                               Записывает в doneP значение abs(lumaEndP) >= gradientScaled
1146                               Если (!doneN)
1146                                 Обновляет posN.x операцией -= с offNP.x * FXAA_QUALITY__P9
1147                               Если (!doneN)
1147                                 Обновляет posN.y операцией -= с offNP.y * FXAA_QUALITY__P9
1148                               Записывает в doneNP значение (!doneN) || (!doneP)
1149                               Если (!doneP)
1149                                 Обновляет posP.x операцией += с offNP.x * FXAA_QUALITY__P9
1150                               Если (!doneP)
1150                                 Обновляет posP.y операцией += с offNP.y * FXAA_QUALITY__P9
1152                               Ветка препроцессора — #if (FXAA_QUALITY__PS > 10)
1153                                 Если (doneNP)
1154                                   Если (!doneN)
1154                                     Записывает в lumaEndN значение FxaaLuma(FxaaTexTop(tex, posN.xy))
1155                                   Если (!doneP)
1155                                     Записывает в lumaEndP значение FxaaLuma(FxaaTexTop(tex, posP.xy))
1156                                   Если (!doneN)
1156                                     Записывает в lumaEndN значение lumaEndN - lumaNN * 0.5
1157                                   Если (!doneP)
1157                                     Записывает в lumaEndP значение lumaEndP - lumaNN * 0.5
1158                                   Записывает в doneN значение abs(lumaEndN) >= gradientScaled
1159                                   Записывает в doneP значение abs(lumaEndP) >= gradientScaled
1160                                   Если (!doneN)
1160                                     Обновляет posN.x операцией -= с offNP.x * FXAA_QUALITY__P10
1161                                   Если (!doneN)
1161                                     Обновляет posN.y операцией -= с offNP.y * FXAA_QUALITY__P10
1162                                   Записывает в doneNP значение (!doneN) || (!doneP)
1163                                   Если (!doneP)
1163                                     Обновляет posP.x операцией += с offNP.x * FXAA_QUALITY__P10
1164                                   Если (!doneP)
1164                                     Обновляет posP.y операцией += с offNP.y * FXAA_QUALITY__P10
1166                                   Ветка препроцессора — #if (FXAA_QUALITY__PS > 11)
1167                                     Если (doneNP)
1168                                       Если (!doneN)
1168                                         Записывает в lumaEndN значение FxaaLuma(FxaaTexTop(tex, posN.xy))
1169                                       Если (!doneP)
1169                                         Записывает в lumaEndP значение FxaaLuma(FxaaTexTop(tex, posP.xy))
1170                                       Если (!doneN)
1170                                         Записывает в lumaEndN значение lumaEndN - lumaNN * 0.5
1171                                       Если (!doneP)
1171                                         Записывает в lumaEndP значение lumaEndP - lumaNN * 0.5
1172                                       Записывает в doneN значение abs(lumaEndN) >= gradientScaled
1173                                       Записывает в doneP значение abs(lumaEndP) >= gradientScaled
1174                                       Если (!doneN)
1174                                         Обновляет posN.x операцией -= с offNP.x * FXAA_QUALITY__P11
1175                                       Если (!doneN)
1175                                         Обновляет posN.y операцией -= с offNP.y * FXAA_QUALITY__P11
1176                                       Записывает в doneNP значение (!doneN) || (!doneP)
1177                                       Если (!doneP)
1177                                         Обновляет posP.x операцией += с offNP.x * FXAA_QUALITY__P11
1178                                       Если (!doneP)
1178                                         Обновляет posP.y операцией += с offNP.y * FXAA_QUALITY__P11
1180                                       Ветка препроцессора — #if (FXAA_QUALITY__PS > 12)
1181                                         Если (doneNP)
1182                                           Если (!doneN)
1182                                             Записывает в lumaEndN значение FxaaLuma(FxaaTexTop(tex, posN.xy))
1183                                           Если (!doneP)
1183                                             Записывает в lumaEndP значение FxaaLuma(FxaaTexTop(tex, posP.xy))
1184                                           Если (!doneN)
1184                                             Записывает в lumaEndN значение lumaEndN - lumaNN * 0.5
1185                                           Если (!doneP)
1185                                             Записывает в lumaEndP значение lumaEndP - lumaNN * 0.5
1186                                           Записывает в doneN значение abs(lumaEndN) >= gradientScaled
1187                                           Записывает в doneP значение abs(lumaEndP) >= gradientScaled
1188                                           Если (!doneN)
1188                                             Обновляет posN.x операцией -= с offNP.x * FXAA_QUALITY__P12
1189                                           Если (!doneN)
1189                                             Обновляет posN.y операцией -= с offNP.y * FXAA_QUALITY__P12
1190                                           Записывает в doneNP значение (!doneN) || (!doneP)
1191                                           Если (!doneP)
1191                                             Обновляет posP.x операцией += с offNP.x * FXAA_QUALITY__P12
1192                                           Если (!doneP)
1192                                             Обновляет posP.y операцией += с offNP.y * FXAA_QUALITY__P12
1226 Объявляет — FxaaFloat dstN = posM.x - posN.x;
1227 Объявляет — FxaaFloat dstP = posP.x - posM.x;
1228 Если (!horzSpan)
1228   Записывает в dstN значение posM.y - posN.y
1229 Если (!horzSpan)
1229   Записывает в dstP значение posP.y - posM.y
1231 Объявляет — FxaaBool goodSpanN = (lumaEndN < 0.0) != lumaMLTZero;
1232 Объявляет — FxaaFloat spanLength = (dstP + dstN);
1233 Объявляет — FxaaBool goodSpanP = (lumaEndP < 0.0) != lumaMLTZero;
1234 Объявляет — FxaaFloat spanLengthRcp = 1.0/spanLength;
1236 Объявляет — FxaaBool directionN = dstN < dstP;
1237 Объявляет — FxaaFloat dstMin = min(dstN, dstP);
1238 Объявляет — FxaaBool goodSpan = directionN ? goodSpanN : goodSpanP;
1239 Объявляет — FxaaFloat subpixG = subpixF * subpixF;
1240 Объявляет — FxaaFloat pixelOffset = (dstMin * (-spanLengthRcp)) + 0.5;
1241 Объявляет — FxaaFloat subpixH = subpixG * fxaaQualitySubpix;
1243 Объявляет — FxaaFloat pixelOffsetGood = goodSpan ? pixelOffset : 0.0;
1244 Объявляет — FxaaFloat pixelOffsetSubpix = max(pixelOffsetGood, subpixH);
1245 Если (!horzSpan)
1245   Обновляет posM.x операцией += с pixelOffsetSubpix * lengthSign
1246 Если ( horzSpan)
1246   Обновляет posM.y операцией += с pixelOffsetSubpix * lengthSign
1247 Ветка препроцессора — #if ((FXAA_DISCARD == 1) || 1)
1248   Возвращает FxaaTexTop(tex, posM)
1249   Ветка препроцессора — #else
1250     Возвращает FxaaFloat4(FxaaTexTop(tex, posM).xyz, lumaM)
```

<a id="sym-919877"></a>

## FxaaPixelShader

Shaders/Private/Fxaa3_11.ush, строка 1272 · function

```
FxaaFloat4 FxaaPixelShader(FxaaFloat2 pos,FxaaFloat4 fxaaConsolePosPos,FxaaTex tex,FxaaTex fxaaConsole360TexExpBiasNegOne,FxaaTex fxaaConsole360TexExpBiasNegTwo,FxaaFloat2 fxaaQualityRcpFrame,FxaaFloat4 fxaaConsoleRcpFrameOpt,FxaaFloat4 fxaaConsoleRcpFrameOpt2,FxaaFloat4 fxaaConsole360RcpFrameOpt2,FxaaFloat fxaaQualitySubpix,FxaaFloat fxaaQualityEdgeThreshold,FxaaFloat fxaaQualityEdgeThresholdMin,FxaaFloat fxaaConsoleEdgeSharpness,FxaaFloat fxaaConsoleEdgeThreshold,FxaaFloat fxaaConsoleEdgeThresholdMin,FxaaFloat4 fxaaConsole360ConstDir)
```

AST · строки 1272–1347

```
1292 Объявляет — FxaaFloat lumaNw = FxaaLuma(FxaaTexTop(tex, fxaaConsolePosPos.xy));
1293 Объявляет — FxaaFloat lumaSw = FxaaLuma(FxaaTexTop(tex, fxaaConsolePosPos.xw));
1294 Объявляет — FxaaFloat lumaNe = FxaaLuma(FxaaTexTop(tex, fxaaConsolePosPos.zy));
1295 Объявляет — FxaaFloat lumaSe = FxaaLuma(FxaaTexTop(tex, fxaaConsolePosPos.zw));
1297 Объявляет — FxaaFloat4 rgbyM = FxaaTexTop(tex, pos.xy);
1298 Ветка препроцессора — #if (FXAA_GREEN_AS_LUMA == 0)
1299   Объявляет — FxaaFloat lumaM = FxaaLuma(rgbyM);
1300   Ветка препроцессора — #else
1301     Объявляет — FxaaFloat lumaM = rgbyM.y;
1304 Объявляет — FxaaFloat lumaMaxNwSw = max(lumaNw, lumaSw);
1305 Обновляет lumaNe операцией += с 1.0/384.0
1306 Объявляет — FxaaFloat lumaMinNwSw = min(lumaNw, lumaSw);
1308 Объявляет — FxaaFloat lumaMaxNeSe = max(lumaNe, lumaSe);
1309 Объявляет — FxaaFloat lumaMinNeSe = min(lumaNe, lumaSe);
1311 Объявляет — FxaaFloat lumaMax = max(lumaMaxNeSe, lumaMaxNwSw);
1312 Объявляет — FxaaFloat lumaMin = min(lumaMinNeSe, lumaMinNwSw);
1314 Объявляет — FxaaFloat lumaMaxScaled = lumaMax * fxaaConsoleEdgeThreshold;
1316 Объявляет — FxaaFloat lumaMinM = min(lumaMin, lumaM);
1317 Объявляет — FxaaFloat lumaMaxScaledClamped = max(fxaaConsoleEdgeThresholdMin, lumaMaxScaled);
1318 Объявляет — FxaaFloat lumaMaxM = max(lumaMax, lumaM);
1319 Объявляет — FxaaFloat dirSwMinusNe = lumaSw - lumaNe;
1320 Объявляет — FxaaFloat lumaMaxSubMinM = lumaMaxM - lumaMinM;
1321 Объявляет — FxaaFloat dirSeMinusNw = lumaSe - lumaNw;
1322 Если (lumaMaxSubMinM < lumaMaxScaledClamped)
1322   Возвращает rgbyM
1324 Объявляет — FxaaFloat2 dir;
1325 Записывает в dir.x значение dirSwMinusNe + dirSeMinusNw
1326 Записывает в dir.y значение dirSwMinusNe - dirSeMinusNw
1328 Объявляет — FxaaFloat2 dir1 = normalize(dir.xy);
1329 Объявляет — FxaaFloat4 rgbyN1 = FxaaTexTop(tex, pos.xy - dir1 * fxaaConsoleRcpFrameOpt.zw);
1330 Объявляет — FxaaFloat4 rgbyP1 = FxaaTexTop(tex, pos.xy + dir1 * fxaaConsoleRcpFrameOpt.zw);
1332 Объявляет — FxaaFloat dirAbsMinTimesC = min(abs(dir1.x), abs(dir1.y)) * fxaaConsoleEdgeSharpness;
1333 Объявляет — FxaaFloat2 dir2 = clamp(dir1.xy / dirAbsMinTimesC, -2.0, 2.0);
1335 Объявляет — FxaaFloat4 rgbyN2 = FxaaTexTop(tex, pos.xy - dir2 * fxaaConsoleRcpFrameOpt2.zw);
1336 Объявляет — FxaaFloat4 rgbyP2 = FxaaTexTop(tex, pos.xy + dir2 * fxaaConsoleRcpFrameOpt2.zw);
1338 Объявляет — FxaaFloat4 rgbyA = rgbyN1 + rgbyP1;
1339 Объявляет — FxaaFloat4 rgbyB = ((rgbyN2 + rgbyP2) * 0.25) + (rgbyA * 0.25);
1341 Ветка препроцессора — #if (FXAA_GREEN_AS_LUMA == 0)
1342   Объявляет — FxaaBool twoTap = (FxaaLuma(rgbyB) < lumaMin) || (FxaaLuma(rgbyB) > lumaMax);
1343   Ветка препроцессора — #else
1344     Объявляет — FxaaBool twoTap = (rgbyB.y < lumaMin) || (rgbyB.y > lumaMax);
1346 Если (twoTap)
1346   Записывает в rgbyB.xyz значение rgbyA.xyz * 0.5
1347 Возвращает rgbyB
```

<a id="sym-919878"></a>

## FxaaPixelShader

Shaders/Private/Fxaa3_11.ush, строка 1368 · function

```
[reduceTempRegUsage (4)]float4 FxaaPixelShader(FxaaFloat2 pos,FxaaFloat4 fxaaConsolePosPos,FxaaTex tex,FxaaTex fxaaConsole360TexExpBiasNegOne,FxaaTex fxaaConsole360TexExpBiasNegTwo,FxaaFloat2 fxaaQualityRcpFrame,FxaaFloat4 fxaaConsoleRcpFrameOpt,FxaaFloat4 fxaaConsoleRcpFrameOpt2,FxaaFloat4 fxaaConsole360RcpFrameOpt2,FxaaFloat fxaaQualitySubpix,FxaaFloat fxaaQualityEdgeThreshold,FxaaFloat fxaaQualityEdgeThresholdMin,FxaaFloat fxaaConsoleEdgeSharpness,FxaaFloat fxaaConsoleEdgeThreshold,FxaaFloat fxaaConsoleEdgeThresholdMin,FxaaFloat4 fxaaConsole360ConstDir)
```

Текст тела в диапазоне Ctags · строки 1368–1443

```
1388 Строка реализации — float4 lumaNwNeSwSe;
1389 Директива препроцессора — #if (FXAA_GREEN_AS_LUMA == 0)
1390 Строка реализации — asm {
1391 Строка реализации — tfetch2D lumaNwNeSwSe.w___, tex, pos.xy, OffsetX = -0.5, OffsetY = -0.5, UseComputedLOD=false
1392 Строка реализации — tfetch2D lumaNwNeSwSe._w__, tex, pos.xy, OffsetX =  0.5, OffsetY = -0.5, UseComputedLOD=false
1393 Строка реализации — tfetch2D lumaNwNeSwSe.__w_, tex, pos.xy, OffsetX = -0.5, OffsetY =  0.5, UseComputedLOD=false
1394 Строка реализации — tfetch2D lumaNwNeSwSe.___w, tex, pos.xy, OffsetX =  0.5, OffsetY =  0.5, UseComputedLOD=false
1396 Директива препроцессора — #else
1397 Строка реализации — asm {
1398 Строка реализации — tfetch2D lumaNwNeSwSe.y___, tex, pos.xy, OffsetX = -0.5, OffsetY = -0.5, UseComputedLOD=false
1399 Строка реализации — tfetch2D lumaNwNeSwSe._y__, tex, pos.xy, OffsetX =  0.5, OffsetY = -0.5, UseComputedLOD=false
1400 Строка реализации — tfetch2D lumaNwNeSwSe.__y_, tex, pos.xy, OffsetX = -0.5, OffsetY =  0.5, UseComputedLOD=false
1401 Строка реализации — tfetch2D lumaNwNeSwSe.___y, tex, pos.xy, OffsetX =  0.5, OffsetY =  0.5, UseComputedLOD=false
1403 Директива препроцессора — #endif
1405 Строка реализации — lumaNwNeSwSe.y += 1.0/384.0;
1406 Строка реализации — float2 lumaMinTemp = min(lumaNwNeSwSe.xy, lumaNwNeSwSe.zw);
1407 Строка реализации — float2 lumaMaxTemp = max(lumaNwNeSwSe.xy, lumaNwNeSwSe.zw);
1408 Строка реализации — float lumaMin = min(lumaMinTemp.x, lumaMinTemp.y);
1409 Строка реализации — float lumaMax = max(lumaMaxTemp.x, lumaMaxTemp.y);
1411 Строка реализации — float4 rgbyM = tex2Dlod(tex, float4(pos.xy, 0.0, 0.0));
1412 Директива препроцессора — #if (FXAA_GREEN_AS_LUMA == 0)
1413 Строка реализации — float lumaMinM = min(lumaMin, rgbyM.w);
1414 Строка реализации — float lumaMaxM = max(lumaMax, rgbyM.w);
1415 Директива препроцессора — #else
1416 Строка реализации — float lumaMinM = min(lumaMin, rgbyM.y);
1417 Строка реализации — float lumaMaxM = max(lumaMax, rgbyM.y);
1418 Директива препроцессора — #endif
1419 Условие в исходнике — if((lumaMaxM - lumaMinM) < max(fxaaConsoleEdgeThresholdMin, lumaMax * fxaaConsoleEdgeThreshold)) return rgbyM;
1421 Строка реализации — float2 dir;
1422 Строка реализации — dir.x = dot(lumaNwNeSwSe, fxaaConsole360ConstDir.yyxx);
1423 Строка реализации — dir.y = dot(lumaNwNeSwSe, fxaaConsole360ConstDir.xyxy);
1424 Строка реализации — dir = normalize(dir);
1426 Строка реализации — float4 dir1 = dir.xyxy * fxaaConsoleRcpFrameOpt.xyzw;
1428 Строка реализации — float4 dir2;
1429 Строка реализации — float dirAbsMinTimesC = min(abs(dir.x), abs(dir.y)) * fxaaConsoleEdgeSharpness;
1430 Строка реализации — dir2 = saturate(fxaaConsole360ConstDir.zzww * dir.xyxy / dirAbsMinTimesC + 0.5);
1431 Строка реализации — dir2 = dir2 * fxaaConsole360RcpFrameOpt2.xyxy + fxaaConsole360RcpFrameOpt2.zwzw;
1433 Строка реализации — float4 rgbyN1 = tex2Dlod(fxaaConsole360TexExpBiasNegOne, float4(pos.xy + dir1.xy, 0.0, 0.0));
1434 Строка реализации — float4 rgbyP1 = tex2Dlod(fxaaConsole360TexExpBiasNegOne, float4(pos.xy + dir1.zw, 0.0, 0.0));
1435 Строка реализации — float4 rgbyN2 = tex2Dlod(fxaaConsole360TexExpBiasNegTwo, float4(pos.xy + dir2.xy, 0.0, 0.0));
1436 Строка реализации — float4 rgbyP2 = tex2Dlod(fxaaConsole360TexExpBiasNegTwo, float4(pos.xy + dir2.zw, 0.0, 0.0));
1438 Строка реализации — float4 rgbyA = rgbyN1 + rgbyP1;
1439 Строка реализации — float4 rgbyB = rgbyN2 + rgbyP2 * 0.5 + rgbyA;
1441 Строка реализации — float4 rgbyR = ((rgbyB.w - lumaMax) > 0.0) ? rgbyA : rgbyB;
1442 Строка реализации — rgbyR = ((rgbyB.w - lumaMin) > 0.0) ? rgbyR : rgbyA;
1443 Возвращает — return rgbyR;
```

<a id="sym-919879"></a>

## FxaaPixelShader

Shaders/Private/Fxaa3_11.ush, строка 1612 · function

```
half4 FxaaPixelShader(FxaaFloat2 pos,FxaaFloat4 fxaaConsolePosPos,FxaaTex tex,FxaaTex fxaaConsole360TexExpBiasNegOne,FxaaTex fxaaConsole360TexExpBiasNegTwo,FxaaFloat2 fxaaQualityRcpFrame,FxaaFloat4 fxaaConsoleRcpFrameOpt,FxaaFloat4 fxaaConsoleRcpFrameOpt2,FxaaFloat4 fxaaConsole360RcpFrameOpt2,FxaaFloat fxaaQualitySubpix,FxaaFloat fxaaQualityEdgeThreshold,FxaaFloat fxaaQualityEdgeThresholdMin,FxaaFloat fxaaConsoleEdgeSharpness,FxaaFloat fxaaConsoleEdgeThreshold,FxaaFloat fxaaConsoleEdgeThresholdMin,FxaaFloat4 fxaaConsole360ConstDir)
```

AST · строки 1612–1731

```
1633 Объявляет — half4 dir;
1634 Объявляет — half4 lumaNe = h4tex2Dlod(tex, half4(fxaaConsolePosPos.zy, 0, 0));
1635 Ветка препроцессора — #if (FXAA_GREEN_AS_LUMA == 0)
1636   Обновляет lumaNe.w операцией += с half(1.0/512.0)
1637   Записывает в dir.x значение -lumaNe.w
1638   Записывает в dir.z значение -lumaNe.w
1639   Ветка препроцессора — #else
1640     Обновляет lumaNe.y операцией += с half(1.0/512.0)
1641     Записывает в dir.x значение -lumaNe.y
1642     Записывает в dir.z значение -lumaNe.y
1646 Объявляет — half4 lumaSw = h4tex2Dlod(tex, half4(fxaaConsolePosPos.xw, 0, 0));
1647 Ветка препроцессора — #if (FXAA_GREEN_AS_LUMA == 0)
1648   Обновляет dir.x операцией += с lumaSw.w
1649   Обновляет dir.z операцией += с lumaSw.w
1650   Ветка препроцессора — #else
1651     Обновляет dir.x операцией += с lumaSw.y
1652     Обновляет dir.z операцией += с lumaSw.y
1656 Объявляет — half4 lumaNw = h4tex2Dlod(tex, half4(fxaaConsolePosPos.xy, 0, 0));
1657 Ветка препроцессора — #if (FXAA_GREEN_AS_LUMA == 0)
1658   Обновляет dir.x операцией -= с lumaNw.w
1659   Обновляет dir.z операцией += с lumaNw.w
1660   Ветка препроцессора — #else
1661     Обновляет dir.x операцией -= с lumaNw.y
1662     Обновляет dir.z операцией += с lumaNw.y
1666 Объявляет — half4 lumaSe = h4tex2Dlod(tex, half4(fxaaConsolePosPos.zw, 0, 0));
1667 Ветка препроцессора — #if (FXAA_GREEN_AS_LUMA == 0)
1668   Обновляет dir.x операцией += с lumaSe.w
1669   Обновляет dir.z операцией -= с lumaSe.w
1670   Ветка препроцессора — #else
1671     Обновляет dir.x операцией += с lumaSe.y
1672     Обновляет dir.z операцией -= с lumaSe.y
1676 Объявляет — half4 dir1_pos;
1677 Записывает в dir1_pos.xy значение normalize(dir.xyz).xz
1678 Объявляет — half dirAbsMinTimesC = min(abs(dir1_pos.x), abs(dir1_pos.y)) * half(FXAA_CONSOLE__PS3_EDGE_SHARPNESS);
1681 Объявляет — half4 dir2_pos;
1682 Записывает в dir2_pos.xy значение clamp(dir1_pos.xy / dirAbsMinTimesC, half(-2.0), half(2.0))
1683 Записывает в dir1_pos.zw значение pos.xy
1684 Записывает в dir2_pos.zw значение pos.xy
1685 Объявляет — half4 temp1N;
1686 Записывает в temp1N.xy значение dir1_pos.zw - dir1_pos.xy * fxaaConsoleRcpFrameOpt.zw
1689 Записывает в temp1N значение h4tex2Dlod(tex, half4(temp1N.xy, 0.0, 0.0))
1690 Объявляет — half4 rgby1;
1691 Записывает в rgby1.xy значение dir1_pos.zw + dir1_pos.xy * fxaaConsoleRcpFrameOpt.zw
1694 Записывает в rgby1 значение h4tex2Dlod(tex, half4(rgby1.xy, 0.0, 0.0))
1695 Записывает в rgby1 значение (temp1N + rgby1) * 0.5
1698 Объявляет — half4 temp2N;
1699 Записывает в temp2N.xy значение dir2_pos.zw - dir2_pos.xy * fxaaConsoleRcpFrameOpt2.zw
1700 Записывает в temp2N значение h4tex2Dlod(tex, half4(temp2N.xy, 0.0, 0.0))
1703 Объявляет — half4 rgby2;
1704 Записывает в rgby2.xy значение dir2_pos.zw + dir2_pos.xy * fxaaConsoleRcpFrameOpt2.zw
1705 Записывает в rgby2 значение h4tex2Dlod(tex, half4(rgby2.xy, 0.0, 0.0))
1706 Записывает в rgby2 значение (temp2N + rgby2) * 0.5
1710 Ветка препроцессора — #if (FXAA_GREEN_AS_LUMA == 0)
1711   Объявляет — half lumaMin = min(min(lumaNw.w, lumaSw.w), min(lumaNe.w, lumaSe.w));
1712   Объявляет — half lumaMax = max(max(lumaNw.w, lumaSw.w), max(lumaNe.w, lumaSe.w));
1713   Ветка препроцессора — #else
1714     Объявляет — half lumaMin = min(min(lumaNw.y, lumaSw.y), min(lumaNe.y, lumaSe.y));
1715     Объявляет — half lumaMax = max(max(lumaNw.y, lumaSw.y), max(lumaNe.y, lumaSe.y));
1717 Записывает в rgby2 значение (rgby2 + rgby1) * 0.5
1720 Ветка препроцессора — #if (FXAA_GREEN_AS_LUMA == 0)
1721   Объявляет — bool twoTapLt = rgby2.w < lumaMin;
1722   Объявляет — bool twoTapGt = rgby2.w > lumaMax;
1723   Ветка препроцессора — #else
1724     Объявляет — bool twoTapLt = rgby2.y < lumaMin;
1725     Объявляет — bool twoTapGt = rgby2.y > lumaMax;
1729 Если (twoTapLt || twoTapGt)
1729   Записывает в rgby2 значение rgby1
1731 Возвращает rgby2
```

<a id="sym-919880"></a>

## FxaaPixelShader

Shaders/Private/Fxaa3_11.ush, строка 1921 · function

```
half4 FxaaPixelShader(FxaaFloat2 pos,FxaaFloat4 fxaaConsolePosPos,FxaaTex tex,FxaaTex fxaaConsole360TexExpBiasNegOne,FxaaTex fxaaConsole360TexExpBiasNegTwo,FxaaFloat2 fxaaQualityRcpFrame,FxaaFloat4 fxaaConsoleRcpFrameOpt,FxaaFloat4 fxaaConsoleRcpFrameOpt2,FxaaFloat4 fxaaConsole360RcpFrameOpt2,FxaaFloat fxaaQualitySubpix,FxaaFloat fxaaQualityEdgeThreshold,FxaaFloat fxaaQualityEdgeThresholdMin,FxaaFloat fxaaConsoleEdgeSharpness,FxaaFloat fxaaConsoleEdgeThreshold,FxaaFloat fxaaConsoleEdgeThresholdMin,FxaaFloat4 fxaaConsole360ConstDir)
```

AST · строки 1921–2059

```
1942 Объявляет — half4 rgbyNe = h4tex2Dlod(tex, half4(fxaaConsolePosPos.zy, 0, 0));
1943 Ветка препроцессора — #if (FXAA_GREEN_AS_LUMA == 0)
1944   Объявляет — half lumaNe = rgbyNe.w + half(1.0/512.0);
1945   Ветка препроцессора — #else
1946     Объявляет — half lumaNe = rgbyNe.y + half(1.0/512.0);
1950 Объявляет — half4 lumaSw = h4tex2Dlod(tex, half4(fxaaConsolePosPos.xw, 0, 0));
1951 Ветка препроцессора — #if (FXAA_GREEN_AS_LUMA == 0)
1952   Объявляет — half lumaSwNegNe = lumaSw.w - lumaNe;
1953   Ветка препроцессора — #else
1954     Объявляет — half lumaSwNegNe = lumaSw.y - lumaNe;
1958 Объявляет — half4 lumaNw = h4tex2Dlod(tex, half4(fxaaConsolePosPos.xy, 0, 0));
1959 Ветка препроцессора — #if (FXAA_GREEN_AS_LUMA == 0)
1960   Объявляет — half lumaMaxNwSw = max(lumaNw.w, lumaSw.w);
1961   Объявляет — half lumaMinNwSw = min(lumaNw.w, lumaSw.w);
1962   Ветка препроцессора — #else
1963     Объявляет — half lumaMaxNwSw = max(lumaNw.y, lumaSw.y);
1964     Объявляет — half lumaMinNwSw = min(lumaNw.y, lumaSw.y);
1968 Объявляет — half4 lumaSe = h4tex2Dlod(tex, half4(fxaaConsolePosPos.zw, 0, 0));
1969 Ветка препроцессора — #if (FXAA_GREEN_AS_LUMA == 0)
1970   Объявляет — half dirZ = lumaNw.w + lumaSwNegNe;
1971   Объявляет — half dirX = -lumaNw.w + lumaSwNegNe;
1972   Ветка препроцессора — #else
1973     Объявляет — half dirZ = lumaNw.y + lumaSwNegNe;
1974     Объявляет — half dirX = -lumaNw.y + lumaSwNegNe;
1978 Объявляет — half3 dir;
1979 Записывает в dir.y значение 0.0
1980 Ветка препроцессора — #if (FXAA_GREEN_AS_LUMA == 0)
1981   Записывает в dir.x значение lumaSe.w + dirX
1982   Записывает в dir.z значение -lumaSe.w + dirZ
1983   Объявляет — half lumaMinNeSe = min(lumaNe, lumaSe.w);
1984   Ветка препроцессора — #else
1985     Записывает в dir.x значение lumaSe.y + dirX
1986     Записывает в dir.z значение -lumaSe.y + dirZ
1987     Объявляет — half lumaMinNeSe = min(lumaNe, lumaSe.y);
1991 Объявляет — half4 dir1_pos;
1992 Записывает в dir1_pos.xy значение normalize(dir).xz
1993 Объявляет — half dirAbsMinTimes8 = min(abs(dir1_pos.x), abs(dir1_pos.y)) * half(FXAA_CONSOLE__PS3_EDGE_SHARPNESS);
1996 Объявляет — half4 dir2_pos;
1997 Записывает в dir2_pos.xy значение clamp(dir1_pos.xy / dirAbsMinTimes8, half(-2.0), half(2.0))
1998 Записывает в dir1_pos.zw значение pos.xy
1999 Записывает в dir2_pos.zw значение pos.xy
2000 Ветка препроцессора — #if (FXAA_GREEN_AS_LUMA == 0)
2001   Объявляет — half lumaMaxNeSe = max(lumaNe, lumaSe.w);
2002   Ветка препроцессора — #else
2003     Объявляет — half lumaMaxNeSe = max(lumaNe, lumaSe.y);
2007 Объявляет — half4 temp1N;
2008 Записывает в temp1N.xy значение dir1_pos.zw - dir1_pos.xy * fxaaConsoleRcpFrameOpt.zw
2009 Записывает в temp1N значение h4tex2Dlod(tex, half4(temp1N.xy, 0.0, 0.0))
2010 Объявляет — half lumaMax = max(lumaMaxNwSw, lumaMaxNeSe);
2011 Объявляет — half lumaMin = min(lumaMinNwSw, lumaMinNeSe);
2014 Объявляет — half4 rgby1;
2015 Записывает в rgby1.xy значение dir1_pos.zw + dir1_pos.xy * fxaaConsoleRcpFrameOpt.zw
2016 Записывает в rgby1 значение h4tex2Dlod(tex, half4(rgby1.xy, 0.0, 0.0))
2017 Записывает в rgby1 значение (temp1N + rgby1) * 0.5
2020 Объявляет — half4 rgbyM = h4tex2Dlod(tex, half4(pos.xy, 0.0, 0.0));
2021 Ветка препроцессора — #if (FXAA_GREEN_AS_LUMA == 0)
2022   Объявляет — half lumaMaxM = max(lumaMax, rgbyM.w);
2023   Объявляет — half lumaMinM = min(lumaMin, rgbyM.w);
2024   Ветка препроцессора — #else
2025     Объявляет — half lumaMaxM = max(lumaMax, rgbyM.y);
2026     Объявляет — half lumaMinM = min(lumaMin, rgbyM.y);
2030 Объявляет — half4 temp2N;
2031 Записывает в temp2N.xy значение dir2_pos.zw - dir2_pos.xy * fxaaConsoleRcpFrameOpt2.zw
2032 Записывает в temp2N значение h4tex2Dlod(tex, half4(temp2N.xy, 0.0, 0.0))
2033 Объявляет — half4 rgby2;
2034 Записывает в rgby2.xy значение dir2_pos.zw + dir2_pos.xy * fxaaConsoleRcpFrameOpt2.zw
2035 Объявляет — half lumaRangeM = (lumaMaxM - lumaMinM) / FXAA_CONSOLE__PS3_EDGE_THRESHOLD;
2038 Записывает в rgby2 значение h4tex2Dlod(tex, half4(rgby2.xy, 0.0, 0.0))
2039 Записывает в rgby2 значение (temp2N + rgby2) * 0.5
2042 Записывает в rgby2 значение (rgby2 + rgby1) * 0.5
2045 Ветка препроцессора — #if (FXAA_GREEN_AS_LUMA == 0)
2046   Объявляет — bool twoTapLt = rgby2.w < lumaMin;
2047   Объявляет — bool twoTapGt = rgby2.w > lumaMax;
2048   Ветка препроцессора — #else
2049     Объявляет — bool twoTapLt = rgby2.y < lumaMin;
2050     Объявляет — bool twoTapGt = rgby2.y > lumaMax;
2052 Объявляет — bool earlyExit = lumaRangeM < lumaMax;
2053 Объявляет — bool twoTap = twoTapLt || twoTapGt;
2056 Если (twoTap)
2056   Записывает в rgby2 значение rgby1
2057 Если (earlyExit)
2057   Записывает в rgby2 значение rgbyM
2059 Возвращает rgby2
```

<a id="sym-919881"></a>

## SquareInline

Shaders/Private/GBufferHelpers.ush, строка 22 · function

```
float SquareInline(float X)
```

AST · строки 22–25

```
24 Возвращает X * X
```

<a id="sym-919882"></a>

## EncodeNormalHelper

Shaders/Private/GBufferHelpers.ush, строка 27 · function

```
float3 EncodeNormalHelper(float3 SrcNormal,float QuantizationBias)
```

AST · строки 27–30

```
29 Возвращает SrcNormal * .5f + .5f
```

<a id="sym-919883"></a>

## DecodeNormalHelper

Shaders/Private/GBufferHelpers.ush, строка 32 · function

```
float3 DecodeNormalHelper(float3 SrcNormal)
```

AST · строки 32–35

```
34 Возвращает SrcNormal * 2.0f - 1.0f
```

<a id="sym-919884"></a>

## EncodeQuantize6

Shaders/Private/GBufferHelpers.ush, строка 38 · function

```
uint EncodeQuantize6(float Value,float QuantizationBias)
```

AST · строки 38–41

```
40 Возвращает min(uint(saturate(Value) * 63.0f + .5f + QuantizationBias),63u)
```

<a id="sym-919885"></a>

## DecodeQuantize6

Shaders/Private/GBufferHelpers.ush, строка 43 · function

```
float DecodeQuantize6(uint Value)
```

AST · строки 43–46

```
45 Возвращает float(Value) / 63.0f
```

<a id="sym-919886"></a>

## EncodeQuantize6Sqrt

Shaders/Private/GBufferHelpers.ush, строка 48 · function

```
uint EncodeQuantize6Sqrt(float Value,float QuantizationBias)
```

AST · строки 48–51

```
50 Возвращает min(uint(sqrt(saturate(Value)) * 63.0f + .5f + QuantizationBias),63u)
```

<a id="sym-919887"></a>

## DecodeQuantize6Sqrt

Shaders/Private/GBufferHelpers.ush, строка 53 · function

```
float DecodeQuantize6Sqrt(uint Value)
```

AST · строки 53–56

```
55 Возвращает SquareInline(float(Value) / 63.0f)
```

<a id="sym-919888"></a>

## EncodeQuantize5

Shaders/Private/GBufferHelpers.ush, строка 58 · function

```
uint EncodeQuantize5(float Value,float QuantizationBias)
```

AST · строки 58–61

```
60 Возвращает min(uint(saturate(Value) * 31.0f + .5f + QuantizationBias),31u)
```

<a id="sym-919889"></a>

## DecodeQuantize5

Shaders/Private/GBufferHelpers.ush, строка 63 · function

```
float DecodeQuantize5(uint Value)
```

AST · строки 63–66

```
65 Возвращает float(Value) / 31.0f
```

<a id="sym-919890"></a>

## EncodeQuantize5Sqrt

Shaders/Private/GBufferHelpers.ush, строка 68 · function

```
uint EncodeQuantize5Sqrt(float Value,float QuantizationBias)
```

AST · строки 68–71

```
70 Возвращает min(uint(sqrt(saturate(Value)) * 31.0f + .5f + QuantizationBias),31u)
```

<a id="sym-919891"></a>

## DecodeQuantize5Sqrt

Shaders/Private/GBufferHelpers.ush, строка 73 · function

```
float DecodeQuantize5Sqrt(uint Value)
```

AST · строки 73–76

```
75 Возвращает SquareInline(float(Value) / 31.0f)
```

<a id="sym-919892"></a>

## EncodeQuantize4

Shaders/Private/GBufferHelpers.ush, строка 78 · function

```
uint EncodeQuantize4(float Value,float QuantizationBias)
```

AST · строки 78–81

```
80 Возвращает min(uint(saturate(Value) * 15.0f + .5f + QuantizationBias),15u)
```

<a id="sym-919893"></a>

## DecodeQuantize4

Shaders/Private/GBufferHelpers.ush, строка 83 · function

```
float DecodeQuantize4(uint Value)
```

AST · строки 83–86

```
85 Возвращает float(Value) / 15.0f
```

<a id="sym-919894"></a>

## EncodeQuantize4Sqrt

Shaders/Private/GBufferHelpers.ush, строка 88 · function

```
uint EncodeQuantize4Sqrt(float Value,float QuantizationBias)
```

AST · строки 88–91

```
90 Возвращает min(uint(sqrt(saturate(Value)) * 15.0f + .5f + QuantizationBias),15u)
```

<a id="sym-919895"></a>

## DecodeQuantize4Sqrt

Shaders/Private/GBufferHelpers.ush, строка 93 · function

```
float DecodeQuantize4Sqrt(uint Value)
```

AST · строки 93–96

```
95 Возвращает SquareInline(float(Value) / 15.0f)
```

<a id="sym-919896"></a>

## EncodeQuantize3

Shaders/Private/GBufferHelpers.ush, строка 99 · function

```
uint EncodeQuantize3(float Value,float QuantizationBias)
```

AST · строки 99–102

```
101 Возвращает min(uint(saturate(Value) * 7.0f + .5f + QuantizationBias),7u)
```

<a id="sym-919897"></a>

## DecodeQuantize3

Shaders/Private/GBufferHelpers.ush, строка 104 · function

```
float DecodeQuantize3(uint Value)
```

AST · строки 104–107

```
106 Возвращает float(Value) / 7.0f
```

<a id="sym-919898"></a>

## EncodeQuantize3Sqrt

Shaders/Private/GBufferHelpers.ush, строка 109 · function

```
uint EncodeQuantize3Sqrt(float Value,float QuantizationBias)
```

AST · строки 109–112

```
111 Возвращает min(uint(sqrt(saturate(Value)) * 7.0f + .5f + QuantizationBias),7u)
```

<a id="sym-919899"></a>

## DecodeQuantize3Sqrt

Shaders/Private/GBufferHelpers.ush, строка 114 · function

```
float DecodeQuantize3Sqrt(uint Value)
```

AST · строки 114–117

```
116 Возвращает SquareInline(float(Value) / 7.0f)
```

<a id="sym-919900"></a>

## EncodeQuantize2

Shaders/Private/GBufferHelpers.ush, строка 119 · function

```
uint EncodeQuantize2(float Value,float QuantizationBias)
```

AST · строки 119–122

```
121 Возвращает min(uint(saturate(Value) * 3.0f + .5f + QuantizationBias),3u)
```

<a id="sym-919901"></a>

## DecodeQuantize2

Shaders/Private/GBufferHelpers.ush, строка 124 · function

```
float DecodeQuantize2(uint Value)
```

AST · строки 124–127

```
126 Возвращает float(Value) / 3.0f
```

<a id="sym-919902"></a>

## EncodeQuantize2Sqrt

Shaders/Private/GBufferHelpers.ush, строка 129 · function

```
uint EncodeQuantize2Sqrt(float Value,float QuantizationBias)
```

AST · строки 129–132

```
131 Возвращает min(uint(sqrt(saturate(Value)) * 3.0f + .5f + QuantizationBias),3u)
```

<a id="sym-919903"></a>

## DecodeQuantize2Sqrt

Shaders/Private/GBufferHelpers.ush, строка 134 · function

```
float DecodeQuantize2Sqrt(uint Value)
```

AST · строки 134–137

```
136 Возвращает SquareInline(float(Value) / 3.0f)
```

<a id="sym-919904"></a>

## EncodeQuantize1

Shaders/Private/GBufferHelpers.ush, строка 139 · function

```
uint EncodeQuantize1(float Value,float QuantizationBias)
```

AST · строки 139–142

```
141 Возвращает min(uint(saturate(Value) * 1.0f + .5f + QuantizationBias),1u)
```

<a id="sym-919905"></a>

## DecodeQuantize1

Shaders/Private/GBufferHelpers.ush, строка 144 · function

```
float DecodeQuantize1(uint Value)
```

AST · строки 144–147

```
146 Возвращает float(Value) / 1.0f
```

<a id="sym-919906"></a>

## EncodeQuantize1Sqrt

Shaders/Private/GBufferHelpers.ush, строка 149 · function

```
uint EncodeQuantize1Sqrt(float Value,float QuantizationBias)
```

AST · строки 149–152

```
151 Возвращает min(uint(sqrt(saturate(Value)) * 1.0f + .5f + QuantizationBias),1u)
```

<a id="sym-919907"></a>

## DecodeQuantize1Sqrt

Shaders/Private/GBufferHelpers.ush, строка 154 · function

```
float DecodeQuantize1Sqrt(uint Value)
```

AST · строки 154–157

```
156 Возвращает SquareInline(float(Value) / 1.0f)
```

<a id="sym-919908"></a>

## EncodeQuantize565

Shaders/Private/GBufferHelpers.ush, строка 160 · function

```
uint3 EncodeQuantize565(float3 Value,float QuantizationBias)
```

AST · строки 160–167

```
162 Объявляет — uint3 Ret;
163 Записывает в Ret.x значение EncodeQuantize5(Value.x,QuantizationBias)
164 Записывает в Ret.y значение EncodeQuantize6(Value.y,QuantizationBias)
165 Записывает в Ret.z значение EncodeQuantize5(Value.z,QuantizationBias)
166 Возвращает Ret
```

<a id="sym-919909"></a>

## DecodeQuantize565

Shaders/Private/GBufferHelpers.ush, строка 169 · function

```
float3 DecodeQuantize565(uint3 Value)
```

AST · строки 169–176

```
171 Объявляет — float3 Ret;
172 Записывает в Ret.x значение DecodeQuantize5(Value.x)
173 Записывает в Ret.y значение DecodeQuantize6(Value.y)
174 Записывает в Ret.z значение DecodeQuantize5(Value.z)
175 Возвращает Ret
```

<a id="sym-919910"></a>

## EncodeQuantize565Sqrt

Shaders/Private/GBufferHelpers.ush, строка 178 · function

```
uint3 EncodeQuantize565Sqrt(float3 Value,float QuantizationBias)
```

AST · строки 178–185

```
180 Объявляет — uint3 Ret;
181 Записывает в Ret.x значение EncodeQuantize5Sqrt(Value.x,QuantizationBias)
182 Записывает в Ret.y значение EncodeQuantize6Sqrt(Value.y,QuantizationBias)
183 Записывает в Ret.z значение EncodeQuantize5Sqrt(Value.z,QuantizationBias)
184 Возвращает Ret
```

<a id="sym-919911"></a>

## DecodeQuantize565Sqrt

Shaders/Private/GBufferHelpers.ush, строка 187 · function

```
float3 DecodeQuantize565Sqrt(uint3 Value)
```

AST · строки 187–194

```
189 Объявляет — float3 Ret;
190 Записывает в Ret.x значение DecodeQuantize5Sqrt(Value.x)
191 Записывает в Ret.y значение DecodeQuantize6Sqrt(Value.y)
192 Записывает в Ret.z значение DecodeQuantize5Sqrt(Value.z)
193 Возвращает Ret
```

<a id="sym-919912"></a>

## EncodeQuantize444

Shaders/Private/GBufferHelpers.ush, строка 197 · function

```
uint3 EncodeQuantize444(float3 Value,float QuantizationBias)
```

AST · строки 197–204

```
199 Объявляет — uint3 Ret;
200 Записывает в Ret.x значение EncodeQuantize4(Value.x,QuantizationBias)
201 Записывает в Ret.y значение EncodeQuantize4(Value.y,QuantizationBias)
202 Записывает в Ret.z значение EncodeQuantize4(Value.z,QuantizationBias)
203 Возвращает Ret
```

<a id="sym-919913"></a>

## DecodeQuantize444

Shaders/Private/GBufferHelpers.ush, строка 206 · function

```
float3 DecodeQuantize444(uint3 Value)
```

AST · строки 206–213

```
208 Объявляет — float3 Ret;
209 Записывает в Ret.x значение DecodeQuantize4(Value.x)
210 Записывает в Ret.y значение DecodeQuantize4(Value.y)
211 Записывает в Ret.z значение DecodeQuantize4(Value.z)
212 Возвращает Ret
```

<a id="sym-919914"></a>

## EncodeQuantize444Sqrt

Shaders/Private/GBufferHelpers.ush, строка 215 · function

```
uint3 EncodeQuantize444Sqrt(float3 Value,float QuantizationBias)
```

AST · строки 215–222

```
217 Объявляет — uint3 Ret;
218 Записывает в Ret.x значение EncodeQuantize4Sqrt(Value.x,QuantizationBias)
219 Записывает в Ret.y значение EncodeQuantize4Sqrt(Value.y,QuantizationBias)
220 Записывает в Ret.z значение EncodeQuantize4Sqrt(Value.z,QuantizationBias)
221 Возвращает Ret
```

<a id="sym-919915"></a>

## DecodeQuantize444Sqrt

Shaders/Private/GBufferHelpers.ush, строка 224 · function

```
float3 DecodeQuantize444Sqrt(uint3 Value)
```

AST · строки 224–231

```
226 Объявляет — float3 Ret;
227 Записывает в Ret.x значение DecodeQuantize4Sqrt(Value.x)
228 Записывает в Ret.y значение DecodeQuantize4Sqrt(Value.y)
229 Записывает в Ret.z значение DecodeQuantize4Sqrt(Value.z)
230 Возвращает Ret
```

<a id="sym-919916"></a>

## EncodeQuantize332

Shaders/Private/GBufferHelpers.ush, строка 234 · function

```
uint3 EncodeQuantize332(float3 Value,float QuantizationBias)
```

AST · строки 234–241

```
236 Объявляет — uint3 Ret;
237 Записывает в Ret.x значение EncodeQuantize3(Value.x,QuantizationBias)
238 Записывает в Ret.y значение EncodeQuantize3(Value.y,QuantizationBias)
239 Записывает в Ret.z значение EncodeQuantize2(Value.z,QuantizationBias)
240 Возвращает Ret
```

<a id="sym-919917"></a>

## DecodeQuantize332

Shaders/Private/GBufferHelpers.ush, строка 243 · function

```
float3 DecodeQuantize332(uint3 Value)
```

AST · строки 243–250

```
245 Объявляет — float3 Ret;
246 Записывает в Ret.x значение DecodeQuantize3(Value.x)
247 Записывает в Ret.y значение DecodeQuantize3(Value.y)
248 Записывает в Ret.z значение DecodeQuantize2(Value.z)
249 Возвращает Ret
```

<a id="sym-919918"></a>

## EncodeQuantize332Sqrt

Shaders/Private/GBufferHelpers.ush, строка 252 · function

```
uint3 EncodeQuantize332Sqrt(float3 Value,float QuantizationBias)
```

AST · строки 252–259

```
254 Объявляет — uint3 Ret;
255 Записывает в Ret.x значение EncodeQuantize3Sqrt(Value.x,QuantizationBias)
256 Записывает в Ret.y значение EncodeQuantize3Sqrt(Value.y,QuantizationBias)
257 Записывает в Ret.z значение EncodeQuantize2Sqrt(Value.z,QuantizationBias)
258 Возвращает Ret
```

<a id="sym-919919"></a>

## DecodeQuantize332Sqrt

Shaders/Private/GBufferHelpers.ush, строка 261 · function

```
float3 DecodeQuantize332Sqrt(uint3 Value)
```

AST · строки 261–268

```
263 Объявляет — float3 Ret;
264 Записывает в Ret.x значение DecodeQuantize3Sqrt(Value.x)
265 Записывает в Ret.y значение DecodeQuantize3Sqrt(Value.y)
266 Записывает в Ret.z значение DecodeQuantize2Sqrt(Value.z)
267 Возвращает Ret
```

<a id="sym-919920"></a>

## EnvBRDFApproxFullyRoughHelper

Shaders/Private/GBufferHelpers.ush, строка 271 · function

```
void EnvBRDFApproxFullyRoughHelper(inout float3 DiffuseColor,inout float3 SpecularColor)
```

AST · строки 271–277

```
274 Обновляет DiffuseColor операцией += с SpecularColor * 0.45
275 Записывает в SpecularColor значение 0
```

<a id="sym-919921"></a>

## EnvBRDFApproxFullyRoughHelper

Shaders/Private/GBufferHelpers.ush, строка 279 · function

```
void EnvBRDFApproxFullyRoughHelper(inout float3 DiffuseColor,inout float SpecularColor)
```

AST · строки 279–283

```
281 Обновляет DiffuseColor операцией += с SpecularColor * 0.45
282 Записывает в SpecularColor значение 0
```

<a id="sym-919922"></a>

## GBufferPreEncode

Shaders/Private/GBufferHelpers.ush, строка 292 · function

```
void GBufferPreEncode(inout FGBufferData GBuffer,bool bChecker,float GeometricAARoughness,inout half3 OriginalBaseColor,inout half OriginalSpecular,inout half OriginalMetallic,float QuantizationBias)
```

AST с фрагментами · строки 292–357

```
294 Ветка препроцессора — #if MATERIAL_NORMAL_CURVATURE_TO_ROUGHNESS
295   Записывает в GBuffer.Roughness значение max(GBuffer.Roughness, GeometricAARoughness)
297   Ветка препроцессора — #if MATERIAL_SHADINGMODEL_CLEAR_COAT
298     Если (GBuffer.ShadingModelID == SHADINGMODELID_CLEAR_COAT)
300       Записывает в GBuffer.CustomData.y значение max(GBuffer.CustomData.y, GeometricAARoughness)
305 Ветка препроцессора — #if USES_GBUFFER_HELPER && (MATERIAL_SHADINGMODEL_SUBSURFACE_PROFILE || MATERIAL_SHADINGMODEL_EYE)
308   Если (UseSubsurfaceProfile(GBuffer.ShadingModelID))
310     Объявляет — const bool bCheckerboardRequired = View.bSubsurfacePostprocessEnabled > 0 && View.bCheckerboardSubsurfaceProfileRendering > 0;
311     Записывает в OriginalBaseColor значение View.bSubsurfacePostprocessEnabled ? float3(1, 1, 1) : OriginalBaseColor
312     Если (bCheckerboardRequired)
317       Записывает в OriginalBaseColor значение bChecker
319       Обновляет GBuffer.SpecularColor операцией *= с !bChecker
320       Обновляет OriginalSpecular операцией *= с !bChecker
326 Записывает в GBuffer.DiffuseColor значение OriginalBaseColor - OriginalBaseColor * OriginalMetallic
328 Ветка препроцессора — #if USE_DEVELOPMENT_SHADERS
331   Записывает в GBuffer.DiffuseColor значение GBuffer.DiffuseColor * View.DiffuseOverrideParameter.w + View.DiffuseOverrideParameter.xyz
332   Записывает в GBuffer.SpecularColor значение GBuffer.SpecularColor * View.SpecularOverrideParameter.w + View.SpecularOverrideParameter.xyz
336 Ветка препроцессора — #if !FORCE_FULLY_ROUGH_HELPER
337   Если (View.RenderingReflectionCaptureMask)
337     Операция — 
340 Вызывает EnvBRDFApproxFullyRoughHelper(GBuffer.DiffuseColor, GBuffer.SpecularColor)
346 Ветка препроцессора — #if GBUFFER_HAS_DIFFUSE_SAMPLE_OCCLUSION
347   Записывает в GBuffer.GenericAO значение float(GBuffer.DiffuseIndirectSampleOcclusion) * (1.0f / 255.0f)
348   Ветка препроцессора — #elif ALLOW_STATIC_LIGHTING
350     Записывает в GBuffer.GenericAO значение EncodeIndirectIrradiance(GBuffer.IndirectIrradiance * GBuffer.GBufferAO) + QuantizationBias * (1.0 / 255.0)
351     Ветка препроцессора — #else
352       Записывает в GBuffer.GenericAO значение GBuffer.GBufferAO
```

<a id="sym-919923"></a>

## AdjustBaseColorAndSpecularColorForSubsurfaceProfileLightingCopyHack

Shaders/Private/GBufferHelpers.ush, строка 361 · function

```
void AdjustBaseColorAndSpecularColorForSubsurfaceProfileLightingCopyHack(inout float3 BaseColor,inout float3 SpecularColor,inout float Specular,bool bChecker)
```

AST · строки 361–388

```
365 Ветка препроцессора — #if MATERIALBLENDING_TRANSLUCENT || !ALLOW_SSS_MATERIAL_OVERRIDE || !SUBSTRATE_SSS_MATERIAL_OVERRIDE
366   Завершает вызов без значения
367   Ветка препроцессора — #else
369     Ветка препроцессора — #if SUBSURFACE_CHANNEL_MODE == 0
372       Объявляет — const bool bCheckerboardRequired = View.bSubsurfacePostprocessEnabled > 0 && ALLOW_SSS_MATERIAL_CHECKERBOARD_OVERRIDE;
373       Ветка препроцессора — #else
374         Объявляет — const bool bCheckerboardRequired = View.bSubsurfacePostprocessEnabled > 0 && View.bCheckerboardSubsurfaceProfileRendering > 0 && ALLOW_SSS_MATERIAL_CHECKERBOARD_OVERRIDE;
375         Записывает в BaseColor значение View.bSubsurfacePostprocessEnabled ? float3(1, 1, 1) : BaseColor
377     Если (bCheckerboardRequired)
382       Записывает в BaseColor значение bChecker
384       Обновляет SpecularColor операцией *= с !bChecker
385       Обновляет Specular операцией *= с !bChecker
```

<a id="sym-919924"></a>

## GBufferPostDecode

Shaders/Private/GBufferHelpers.ush, строка 394 · function

```
void GBufferPostDecode(inout FGBufferData Ret,bool bChecker,bool bGetNormalizedNormal)
```

AST с фрагментами · строки 394–482

```
396 Ветка препроцессора — #if FORCE_SIMPLE_SHADING || SUBSTRATE_FASTPATH
397   Записывает в Ret.ShadingModelID значение Ret.ShadingModelID == SHADINGMODELID_DEFAULT_LIT ? SHADINGMODELID_DEFAULT_LIT : SHADINGMODELID_UNLIT
400 Записывает в Ret.CustomData значение HasCustomGBufferData(Ret.ShadingModelID) ? Ret.CustomData : half(0.0f)
403 Ветка препроцессора — #if ALLOW_STATIC_LIGHTING
404   Записывает в Ret.PrecomputedShadowFactors значение !(Ret.SelectiveOutputMask & 0x2) ? Ret.PrecomputedShadowFactors : ((Ret.SelectiveOutputMask & 0x4) ? half(0.0f) : half(1.0f))
405   Ветка препроцессора — #else
406     Записывает в Ret.PrecomputedShadowFactors значение half(1.0f)
408 Записывает в Ret.Velocity значение !(Ret.SelectiveOutputMask & 0x8) ? Ret.Velocity : half(0.0f)
409 Объявляет — bool bHasAnisotropy = (Ret.SelectiveOutputMask & 0x1);
411 Записывает в Ret.StoredBaseColor значение Ret.BaseColor
412 Записывает в Ret.StoredMetallic значение Ret.Metallic
413 Записывает в Ret.StoredSpecular значение Ret.Specular
415 Ветка препроцессора — #if GBUFFER_HAS_DIFFUSE_SAMPLE_OCCLUSION
416   Записывает в Ret.DiffuseIndirectSampleOcclusion значение 255 * Ret.GenericAO
417   Записывает в Ret.GBufferAO значение saturate(1.0 - float(countbits(Ret.DiffuseIndirectSampleOcclusion)) * rcp(float(INDIRECT_SAMPLE_COUNT)))
418   Записывает в Ret.IndirectIrradiance значение 1
419   Ветка препроцессора — #elif ALLOW_STATIC_LIGHTING
420     Записывает в Ret.GBufferAO значение 1
421     Записывает в Ret.DiffuseIndirectSampleOcclusion значение 0x0
422     Записывает в Ret.IndirectIrradiance значение half(DecodeIndirectIrradiance(Ret.GenericAO.x))
423     Ветка препроцессора — #else
424       Записывает в Ret.GBufferAO значение Ret.GenericAO
425       Записывает в Ret.DiffuseIndirectSampleOcclusion значение 0x0
426       Записывает в Ret.IndirectIrradiance значение 1
429 Если (bGetNormalizedNormal)
431   Записывает в Ret.WorldNormal значение normalize(Ret.WorldNormal)
434 Объявляет — FLATTEN if (IsEyeModel(Ret.ShadingModelID))
437 Записывает в Ret.Metallic значение 0.0
438 Ветка препроцессора — #if IRIS_NORMAL
439   Записывает в Ret.Specular значение 0.25
445 Записывает в Ret.SpecularColor значение ComputeF0(Ret.Specular, Ret.BaseColor, Ret.Metallic)
447 Если (UseSubsurfaceProfile(Ret.ShadingModelID))
449   Вызывает AdjustBaseColorAndSpecularColorForSubsurfaceProfileLightingCopyHack(Ret.BaseColor, Ret.SpecularColor, Ret.Specular, bChecker)
452 Записывает в Ret.DiffuseColor значение Ret.BaseColor - Ret.BaseColor * Ret.Metallic
454 Ветка препроцессора — #if USE_DEVELOPMENT_SHADERS
457   Записывает в Ret.DiffuseColor значение Ret.DiffuseColor * View.DiffuseOverrideParameter.www + View.DiffuseOverrideParameter.xyz
458   Записывает в Ret.SpecularColor значение Ret.SpecularColor * View.SpecularOverrideParameter.w + View.SpecularOverrideParameter.xyz
463 Если (bHasAnisotropy)
465   Записывает в Ret.WorldTangent значение half3(DecodeNormal(Ret.WorldTangent))
466   Записывает в Ret.Anisotropy значение half(Ret.Anisotropy * 2.0f - 1.0f)
468   Если (bGetNormalizedNormal)
470     Записывает в Ret.WorldTangent значение normalize(Ret.WorldTangent)
473 Иначе
475   Записывает в Ret.WorldTangent значение 0
476   Записывает в Ret.Anisotropy значение 0
481 Записывает в Ret.SelectiveOutputMask значение Ret.SelectiveOutputMask << 4
```

<a id="sym-919925"></a>

## DrawRectangle

Shaders/Private/GPUBenchmark.usf, строка 23 · prototype

```
DrawRectangle(InPosition,UV,OutPosition,OutUV)
```

Вхождение вызова · строки 23–23

```
23 В теле другой функции вызывается DrawRectangle(InPosition, UV, OutPosition, OutUV). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919926"></a>

## ConvertToLuma

Shaders/Private/GPUFastFourierTransform.usf, строка 85 · function

```
float ConvertToLuma(in float3 ColorValue)
```

AST · строки 85–89

```
88 Возвращает dot(ColorValue, float3(0.2126, 0.7152, 0.0722))
```

<a id="sym-919927"></a>

## FilterPixel

Shaders/Private/GPUFastFourierTransform.usf, строка 98 · function

```
bool FilterPixel(in float3 Filter,inout float4 PixelValue)
```

AST · строки 98–113

```
100 Объявляет — bool bIsChanged = false;
101 Объявляет — float Luma = ConvertToLuma(PixelValue.xyz);
103 Если (Luma > Filter.x)
105   Объявляет — float TargetLuma = Filter.z * (Luma - Filter.x) + Filter.x;
106   Записывает в TargetLuma значение min(TargetLuma, Filter.y)
108   Обновляет PixelValue.rgb операцией *= с (TargetLuma / Luma)
109   Записывает в bIsChanged значение true
112 Возвращает bIsChanged
```

<a id="sym-919928"></a>

## Coord

Shaders/Private/GPUFastFourierTransform.usf, строка 122 · function

```
uint2 Coord(in uint2 P,in bool bHorizontal)
```

AST · строки 122–125

```
124 Возвращает (bHorizontal) ? P : uint2(P.y, P.x)
```

<a id="sym-919929"></a>

## BitReverse

Shaders/Private/GPUFastFourierTransform.usf, строка 127 · function

```
uint BitReverse(in uint Idx,in uint BitRange)
```

AST · строки 127–136

```
129 Объявляет — uint ReversedValue = reversebits(Idx);
133 Обновляет ReversedValue операцией >>= с (32-BitRange)
135 Возвращает ReversedValue
```

<a id="sym-919930"></a>

## ScrubNaNs

Shaders/Private/GPUFastFourierTransform.usf, строка 138 · function

```
void ScrubNaNs(inout float4 InOutValue,bool bScrubNaNs)
```

AST · строки 138–144

```
140 Если (bScrubNaNs)
142   Записывает в InOutValue значение -min(-InOutValue, float4(0.f, 0.f, 0.f,0.f))
```

<a id="sym-919931"></a>

## GetKernelSum

Shaders/Private/GPUFastFourierTransform.usf, строка 148 · function

```
void GetKernelSum(in Texture2DType KernelTexture,in bool bIsHorizontal,uint NumScanlines,inout Complex Integral[2])
```

AST · строки 148–163

```
152 Если (!bIsHorizontal)
154   Записывает в Integral[0] значение KernelTexture[uint2(0, 0)].xz
155   Записывает в Integral[1] значение KernelTexture[uint2(NumScanlines-2, 0)].xz
158 Иначе
160   Записывает в Integral[0] значение KernelTexture[uint2(0, 0)].xz
161   Записывает в Integral[1] значение KernelTexture[uint2(0, NumScanlines-2)].xz
```

<a id="sym-919932"></a>

## CopyDataSrcWindowToLocal

Shaders/Private/GPUFastFourierTransform.usf, строка 240 · prototype

```
CopyDataSrcWindowToLocal(LocalBuffer,bIsHorizontal,ScanIdx,Head,Stride,SrcRectMin,SrcRectMax)
```

Комментарий исходника

```
Read from an image buffer
```

<a id="sym-919933"></a>

## GroupSharedFFT

Shaders/Private/GPUFastFourierTransform.usf, строка 246 · prototype

```
GroupSharedFFT(bIsForward,LocalBuffer,SignalLength,ThreadIdx)
```

Вхождение вызова · строки 246–246

```
246 В теле другой функции вызывается GroupSharedFFT(bIsForward, LocalBuffer, SignalLength, ThreadIdx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919934"></a>

## CopyDataLocalToDstWindow

Shaders/Private/GPUFastFourierTransform.usf, строка 253 · prototype

```
CopyDataLocalToDstWindow(LocalBuffer,bIsHorizontal,ScanIdx,Head,Stride,DstExtent)
```

Комментарий исходника

```
Write image space data.
FFTMemoryBarrier();
```

<a id="sym-919935"></a>

## ModifyInput

Shaders/Private/GPUFastFourierTransform.usf, строка 270 · function

```
void ModifyInput(inout Complex LocalBuffer[2][RADIX])
```

AST · строки 270–285

```
273 Цикл — for (uint r = 0; r < RADIX; ++r)
275   Объявляет — float4 InputColor = float4(LocalBuffer[0][r].x, LocalBuffer[0][r].y, LocalBuffer[1][r].x, LocalBuffer[1][r].y);
277   Объявляет — bool bIsChanged = FilterPixel(BrightPixelGain, InputColor);
279   Если (bIsChanged)
281     Записывает в LocalBuffer[0][r] значение InputColor.xy
282     Записывает в LocalBuffer[1][r] значение InputColor.zw
```

<a id="sym-919936"></a>

## CopyDataSrcWindowToLocal

Shaders/Private/GPUFastFourierTransform.usf, строка 368 · prototype

```
CopyDataSrcWindowToLocal(LocalBuffer,bIsHorizontal,ScanIdx,Head,Stride,SrcRect)
```

Вхождение вызова · строки 368–368

```
368 В теле другой функции вызывается CopyDataSrcWindowToLocal(LocalBuffer, bIsHorizontal, ScanIdx, Head, Stride, SrcRect). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919937"></a>

## ScrubNANs

Shaders/Private/GPUFastFourierTransform.usf, строка 373 · prototype

```
ScrubNANs(LocalBuffer)
```

Вхождение вызова · строки 373–373

```
373 В теле другой функции вызывается ScrubNANs(LocalBuffer). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919938"></a>

## ModifyInput

Shaders/Private/GPUFastFourierTransform.usf, строка 378 · prototype

```
ModifyInput(LocalBuffer)
```

Комментарий исходника

```
The input colors may be modified to boost the bright pixels.
```

<a id="sym-919939"></a>

## ReadTwoForOneFrequencyData

Shaders/Private/GPUFastFourierTransform.usf, строка 384 · prototype

```
ReadTwoForOneFrequencyData(bIsHorizontal,LocalBuffer,ScanIdx,Head,Stride,SignalLength)
```

Комментарий исходника

```
Read a frequency space buffer with two-for-one data layout
```

<a id="sym-919940"></a>

## GroupSharedFFT

Shaders/Private/GPUFastFourierTransform.usf, строка 390 · prototype

```
GroupSharedFFT(bIsForward,LocalBuffer,SignalLength,ThreadIdx)
```

Вхождение вызова · строки 390–390

```
390 В теле другой функции вызывается GroupSharedFFT(bIsForward, LocalBuffer, SignalLength, ThreadIdx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919941"></a>

## WriteTwoForOneFrequencyData

Shaders/Private/GPUFastFourierTransform.usf, строка 398 · prototype

```
WriteTwoForOneFrequencyData(bIsHorizontal,LocalBuffer,ScanIdx,Head,Stride,SignalLength)
```

Комментарий исходника

```
Write a frequency space buffer with two-for-one data layout
FFTMemoryBarrier();
```

<a id="sym-919942"></a>

## ScrubNANs

Shaders/Private/GPUFastFourierTransform.usf, строка 407 · prototype

```
ScrubNANs(LocalBuffer)
```

Комментарий исходника

```
This is specialized for images, where floating point errors may have
resulted in (very very small) negative color values.
```

<a id="sym-919943"></a>

## CopyDataLocalToDstWindow

Shaders/Private/GPUFastFourierTransform.usf, строка 418 · prototype

```
CopyDataLocalToDstWindow(LocalBuffer,bIsHorizontal,ScanIdx,Head,Stride,DstRect)
```

Вхождение вызова · строки 418–418

```
418 В теле другой функции вызывается CopyDataLocalToDstWindow(LocalBuffer, bIsHorizontal, ScanIdx, Head, Stride, DstRect). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919944"></a>

## CopyFilterTextureToFilterBuffer

Shaders/Private/GPUFastFourierTransform.usf, строка 452 · function

```
void CopyFilterTextureToFilterBuffer(inout Complex Filter[2][RADIX],bool bIsHorizontal,in uint N,in uint Head,in uint Stride,in uint ScanIdx)
```

AST с фрагментами · строки 452–478

```
454 Если (bIsHorizontal)
456   Объявляет — uint2 Pixel = uint2(Head, ScanIdx);
457   Объявляет — UNROLL for (uint r = 0;
458   Операция — r < RADIX
458   Фрагмент с неоднозначным синтаксисом — ++r, Pixel.x += Stride)
460   Объявляет — float4 TextureValue = FilterTexture[Pixel];
461   Записывает в Filter[0][r] значение TextureValue.xy
462   Записывает в Filter[1][r] значение TextureValue.zw
466 Иначе
468   Объявляет — uint2 Pixel = uint2(ScanIdx, Head);
469   Объявляет — UNROLL for (uint r = 0;
470   Операция — r < RADIX
470   Фрагмент с неоднозначным синтаксисом — ++r, Pixel.y += Stride)
472   Объявляет — float4 TextureValue = FilterTexture[Pixel];
473   Записывает в Filter[0][r] значение TextureValue.xy
474   Записывает в Filter[1][r] значение TextureValue.zw
```

<a id="sym-919945"></a>

## ComplexMultTexture

Shaders/Private/GPUFastFourierTransform.usf, строка 480 · function

```
void ComplexMultTexture(bool bUseAlpha,bool bIsGAGroup,in Complex Filter[2][RADIX],inout Complex LocalBuffer[2][RADIX])
```

AST с фрагментами · строки 480–493

```
482 Объявляет — UNROLL for (uint r = 0;
482 Операция — r < RADIX
482 Фрагмент с неоднозначным синтаксисом — ++r)
484 Записывает в LocalBuffer[0][r] значение ComplexMult(LocalBuffer[0][r], Filter[0][r])
486 Если (bUseAlpha || !bIsGAGroup)
488   Объявляет — UNROLL for (uint r = 0;
488   Операция — r < RADIX
488   Фрагмент с неоднозначным синтаксисом — ++r)
490   Записывает в LocalBuffer[1][r] значение ComplexMult(LocalBuffer[1][r], Filter[1][r])
```

<a id="sym-919946"></a>

## ComplexMultTexture

Shaders/Private/GPUFastFourierTransform.usf, строка 494 · function

```
void ComplexMultTexture(bool bIsHorizontal,bool bUseAlpha,bool bIsGAGroup,in uint N,in uint Head,in uint Stride,in uint ScanIdx,inout Complex LocalBuffer[2][RADIX])
```

AST · строки 494–500

```
496 Объявляет — Complex Filter[2][RADIX];
497 Вызывает CopyFilterTextureToFilterBuffer(Filter, bIsHorizontal, N, Head, Stride, ScanIdx)
499 Вызывает ComplexMultTexture( bUseAlpha, bIsGAGroup, Filter, LocalBuffer)
```

<a id="sym-919947"></a>

## ApplyTint

Shaders/Private/GPUFastFourierTransform.usf, строка 504 · function

```
void ApplyTint(in Complex Tint,inout Complex LocalBuffer[2][RADIX])
```

AST · строки 504–508

```
506 Цикл — for (uint r = 0; r < RADIX; ++r)
506   Обновляет LocalBuffer[0][r] операцией *= с Tint.x
507 Цикл — for (uint r = 0; r < RADIX; ++r)
507   Обновляет LocalBuffer[1][r] операцией *= с Tint.y
```

<a id="sym-919948"></a>

## CopyFilterTextureToFilterBuffer

Shaders/Private/GPUFastFourierTransform.usf, строка 610 · prototype

```
CopyFilterTextureToFilterBuffer(Filter,bIsHorizontal,SignalLength,Head,Stride,ScanIdx)
```

Вхождение вызова · строки 610–610

```
610 В теле другой функции вызывается CopyFilterTextureToFilterBuffer(Filter, bIsHorizontal, SignalLength, Head, Stride, ScanIdx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919949"></a>

## CopyDataSrcWindowToLocal

Shaders/Private/GPUFastFourierTransform.usf, строка 616 · prototype

```
CopyDataSrcWindowToLocal(LocalBuffer,bIsHorizontal,ScanIdx,Head,Stride,SrcRectMin,SrcRectMax)
```

Вхождение вызова · строки 616–616

```
616 В теле другой функции вызывается CopyDataSrcWindowToLocal(LocalBuffer, bIsHorizontal, ScanIdx, Head, Stride, SrcRectMin, SrcRectMax). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919950"></a>

## GroupSharedFFT

Shaders/Private/GPUFastFourierTransform.usf, строка 622 · prototype

```
GroupSharedFFT(bIsForward,LocalBuffer,SignalLength,Head)
```

Вхождение вызова · строки 622–622

```
622 В теле другой функции вызывается GroupSharedFFT(bIsForward, LocalBuffer, SignalLength, Head). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919951"></a>

## ComplexMultTexture

Shaders/Private/GPUFastFourierTransform.usf, строка 630 · prototype

```
ComplexMultTexture(bUseAlpha,bIsGAGroup,Filter,LocalBuffer)
```

Вхождение вызова · строки 630–630

```
630 В теле другой функции вызывается ComplexMultTexture( bUseAlpha, bIsGAGroup, Filter, LocalBuffer). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919952"></a>

## GetKernelSum

Shaders/Private/GPUFastFourierTransform.usf, строка 637 · prototype

```
GetKernelSum(FilterTexture,bIsHorizontal,NumScanlines,Norm)
```

Вхождение вызова · строки 637–637

```
637 В теле другой функции вызывается GetKernelSum(FilterTexture, bIsHorizontal, NumScanlines, Norm). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919953"></a>

## ApplyTint

Shaders/Private/GPUFastFourierTransform.usf, строка 672 · prototype

```
ApplyTint(Tint,LocalBuffer)
```

Вхождение вызова · строки 672–672

```
672 В теле другой функции вызывается ApplyTint(Tint, LocalBuffer). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919954"></a>

## CopyDataLocalToDstWindow

Shaders/Private/GPUFastFourierTransform.usf, строка 677 · prototype

```
CopyDataLocalToDstWindow(LocalBuffer,bIsHorizontal,ScanIdx,Head,Stride,DstExtent)
```

Вхождение вызова · строки 677–677

```
677 В теле другой функции вызывается CopyDataLocalToDstWindow(LocalBuffer, bIsHorizontal, ScanIdx, Head, Stride, DstExtent). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919955"></a>

## WindowRead

Shaders/Private/GPUFastFourierTransform.usf, строка 704 · function

```
float4 WindowRead(in uint2 Texel,in uint4 Window,in Texture2DType SrcTexture)
```

AST · строки 704–720

```
707 Объявляет — bool bNotIn = !(Texel.x < Window.z) || (Texel.x < Window.x) || !(Texel.y < Window.w) || (Texel.y < Window.y);
712 Если (bNotIn)
714   Возвращает float4(0.f, 0.f, 0.f, 0.f)
716 Иначе
718   Возвращает SrcTexture[Texel]
```

<a id="sym-919956"></a>

## PartialBitReverse

Shaders/Private/GPUFastFourierTransform.usf, строка 753 · function

```
uint PartialBitReverse(in uint InValue,in uint BitReverseCount,in uint BitRange)
```

AST · строки 753–768

```
755 Объявляет — uint Result = 0;
756 Объявляет — uint Tmp = InValue;
757 Цикл — for (uint i = 0; i < BitReverseCount; ++i)
759   Объявляет — uint LowBit = Tmp & 0x1;
760   Записывает в Tmp значение Tmp >> 1
761   Записывает в Result значение Result << 1
762   Обновляет Result операцией |= с LowBit
764 Записывает в Result значение Result << (BitRange - BitReverseCount)
765 Обновляет Result операцией |= с Tmp
767 Возвращает Result
```

<a id="sym-919957"></a>

## InversePartialBitReverse

Shaders/Private/GPUFastFourierTransform.usf, строка 770 · function

```
uint InversePartialBitReverse(in uint InValue,in uint BitReverseCount,in uint BitRange)
```

AST · строки 770–795

```
774 Объявляет — uint ResultValue;
776 Если (false && BitReverseCount == 1)
778   Объявляет — uint HalfTransformLength = 1u << (BitRange -1);
779   Если (InValue < HalfTransformLength )
781     Записывает в ResultValue значение 2 * InValue
783   Иначе
785     Записывает в ResultValue значение 2 * (InValue - HalfTransformLength) + 1
790 Записывает в ResultValue значение BitReverse(InValue, BitRange)
791 Записывает в ResultValue значение PartialBitReverse(ResultValue, BitReverseCount, BitRange)
792 Записывает в ResultValue значение BitReverse(ResultValue, BitRange)
794 Возвращает ResultValue
```

<a id="sym-919958"></a>

## ScrubNaNs

Shaders/Private/GPUFastFourierTransform.usf, строка 868 · prototype

```
ScrubNaNs(SrcValueA,bScrubNaNs)
```

Вхождение вызова · строки 868–868

```
868 В теле другой функции вызывается ScrubNaNs(SrcValueA, bScrubNaNs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919959"></a>

## ScrubNaNs

Shaders/Private/GPUFastFourierTransform.usf, строка 874 · prototype

```
ScrubNaNs(SrcValueB,bScrubNaNs)
```

Вхождение вызова · строки 874–874

```
874 В теле другой функции вызывается ScrubNaNs(SrcValueB, bScrubNaNs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919960"></a>

## ScrubNaNs

Shaders/Private/GPUFastFourierTransform.usf, строка 891 · prototype

```
ScrubNaNs(SrcValueB,bScrubNaNs)
```

Вхождение вызова · строки 891–891

```
891 В теле другой функции вызывается ScrubNaNs(SrcValueB, bScrubNaNs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919961"></a>

## ScrubNaNs

Shaders/Private/GPUFastFourierTransform.usf, строка 893 · prototype

```
ScrubNaNs(SrcValueA,bScrubNaNs)
```

Вхождение вызова · строки 893–893

```
893 В теле другой функции вызывается ScrubNaNs(SrcValueA, bScrubNaNs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919962"></a>

## FFTMemoryBarrier

Shaders/Private/GPUFastFourierTransform.usf, строка 969 · prototype

```
FFTMemoryBarrier()
```

[Одноимённые определения макроса](macros.md#macro-552)

Употребления имени в той же области · [строка 283](symbols-0920.md#sym-919978) · [строка 436](symbols-0920.md#sym-919979) · [строка 401](symbols-0920.md#sym-919993) · [строка 512](symbols-0921.md#sym-920004)

<a id="sym-919963"></a>

## GroupSharedFFT

Shaders/Private/GPUFastFourierTransform.usf, строка 982 · prototype

```
GroupSharedFFT(bIsForward,LocalBuffer,SignalLength,ThreadIdx)
```

Вхождение вызова · строки 982–982

```
982 В теле другой функции вызывается GroupSharedFFT(bIsForward, LocalBuffer, SignalLength, ThreadIdx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919964"></a>

## CopyDataLocalToDstWindow

Shaders/Private/GPUFastFourierTransform.usf, строка 986 · prototype

```
CopyDataLocalToDstWindow(LocalBuffer,bIsHorizontal,ScanIdx,Head,Stride,Window)
```

Вхождение вызова · строки 986–986

```
986 В теле другой функции вызывается CopyDataLocalToDstWindow(LocalBuffer, bIsHorizontal, ScanIdx, Head, Stride, Window). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919965"></a>

## ScrubNaNs

Shaders/Private/GPUFastFourierTransform.usf, строка 1099 · prototype

```
ScrubNaNs(SrcValueB,bScrubNaNs)
```

Вхождение вызова · строки 1099–1099

```
1099 В теле другой функции вызывается ScrubNaNs(SrcValueB, bScrubNaNs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919966"></a>

## ScrubNaNs

Shaders/Private/GPUFastFourierTransform.usf, строка 1111 · prototype

```
ScrubNaNs(SrcValueA,bScrubNaNs)
```

Вхождение вызова · строки 1111–1111

```
1111 В теле другой функции вызывается ScrubNaNs(SrcValueA, bScrubNaNs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919967"></a>

## ScrubNaNs

Shaders/Private/GPUFastFourierTransform.usf, строка 1137 · prototype

```
ScrubNaNs(SrcValueB,bScrubNaNs)
```

Вхождение вызова · строки 1137–1137

```
1137 В теле другой функции вызывается ScrubNaNs(SrcValueB, bScrubNaNs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919968"></a>

## ScrubNaNs

Shaders/Private/GPUFastFourierTransform.usf, строка 1141 · prototype

```
ScrubNaNs(SrcValueA,bScrubNaNs)
```

Вхождение вызова · строки 1141–1141

```
1141 В теле другой функции вызывается ScrubNaNs(SrcValueA, bScrubNaNs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919969"></a>

## FilterPixel

Shaders/Private/GPUFastFourierTransform.usf, строка 1337 · prototype

```
FilterPixel(BrightPixelGain,SrcValue)
```

Вхождение вызова · строки 1337–1337

```
1337 В теле другой функции вызывается FilterPixel(BrightPixelGain, SrcValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919970"></a>

## GetKernelSum

Shaders/Private/GPUFastFourierTransform.usf, строка 1395 · prototype

```
GetKernelSum(KnlSRV,bIsHorizontal,NumScanlines,Norm)
```

Вхождение вызова · строки 1395–1395

```
1395 В теле другой функции вызывается GetKernelSum(KnlSRV, bIsHorizontal, NumScanlines, Norm). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-919971"></a>

## ScrubNANs

Shaders/Private/GPUFastFourierTransform2DCore.ush, строка 40 · function

```
void ScrubNANs(inout Complex LocalBuffer[2][RADIX])
```

AST с фрагментами · строки 40–50

```
43 Объявляет — UNROLL for (uint r = 0;
44 Операция — r < RADIX
44 Фрагмент с неоднозначным синтаксисом — ++r)
47 Записывает в LocalBuffer[0][r] значение -min(-LocalBuffer[0][r], Complex(0,0) )
48 Записывает в LocalBuffer[1][r] значение -min(-LocalBuffer[1][r], Complex(0,0) )
```

<a id="sym-919972"></a>

## CopyDataSrcToLocal

Shaders/Private/GPUFastFourierTransform2DCore.ush, строка 55 · function

```
void CopyDataSrcToLocal(inout Complex LocalBuffer[2][RADIX],bool bIsHorizontal,uint ScanIdx,uint Loc,uint Stride)
```

AST с фрагментами · строки 55–79

```
57 Если (bIsHorizontal)
59   Объявляет — uint2 Pixel = uint2(Loc, ScanIdx);
60   Объявляет — UNROLL for (uint i = 0;
61   Операция — i < RADIX
61   Фрагмент с неоднозначным синтаксисом — ++i, Pixel.x += Stride)
63   Объявляет — float4 SrcValue = SrcTexture[Pixel];
64   Записывает в LocalBuffer[0][ i ] значение SrcValue.xy
65   Записывает в LocalBuffer[1][ i ] значение SrcValue.zw
68 Иначе
70   Объявляет — uint2 Pixel = uint2(ScanIdx, Loc);
71   Объявляет — UNROLL for (uint i = 0;
72   Операция — i < RADIX
72   Фрагмент с неоднозначным синтаксисом — ++i, Pixel.y += Stride)
74   Объявляет — float4 SrcValue = SrcTexture[Pixel];
75   Записывает в LocalBuffer[0][ i ] значение SrcValue.xy
76   Записывает в LocalBuffer[1][ i ] значение SrcValue.zw
```

<a id="sym-919973"></a>

## CopyDataLocalToDst

Shaders/Private/GPUFastFourierTransform2DCore.ush, строка 83 · function

```
void CopyDataLocalToDst(in Complex LocalBuffer[2][RADIX],bool bIsHorizontal,uint ScanIdx,uint Loc,uint Stride)
```

AST с фрагментами · строки 83–110

```
86 Если (bIsHorizontal)
88   Объявляет — uint2 Pixel = uint2(Loc, ScanIdx);
89   Объявляет — UNROLL for (uint r = 0;
90   Операция — r < RADIX
90   Фрагмент с неоднозначным синтаксисом — ++r, Pixel.x += Stride)
92   Объявляет — float4 DstValue;
93   Записывает в DstValue.xy значение LocalBuffer[0][r]
94   Записывает в DstValue.zw значение LocalBuffer[1][r]
95   Записывает в DstTexture[Pixel] значение DstValue
98 Иначе
100   Объявляет — uint2 Pixel = uint2(ScanIdx, Loc);
101   Объявляет — UNROLL for (uint r = 0;
102   Операция — r < RADIX
102   Фрагмент с неоднозначным синтаксисом — ++r, Pixel.y += Stride)
104   Объявляет — float4 DstValue;
105   Записывает в DstValue.xy значение LocalBuffer[0][r]
106   Записывает в DstValue.zw значение LocalBuffer[1][r]
107   Записывает в DstTexture[Pixel] значение DstValue
```

<a id="sym-919974"></a>

## CopyDataSrcWindowToLocal

Shaders/Private/GPUFastFourierTransform2DCore.ush, строка 115 · function

```
void CopyDataSrcWindowToLocal(inout Complex LocalBuffer[2][RADIX],bool bIsHorizontal,in uint ScanIdx,uint Loc,uint Stride,uint4 Window)
```

AST с фрагментами · строки 115–163

```
117 Цикл — for (uint i = 0; i < RADIX; ++i)
117   Записывает в LocalBuffer[0][ i ] значение float2(0.f, 0.f)
118 Цикл — for (uint i = 0; i < RADIX; ++i)
118   Записывает в LocalBuffer[1][ i ] значение float2(0.f, 0.f)
120 Если (bIsHorizontal)
123   Объявляет — uint2 Pixel = uint2(Loc, ScanIdx) + Window.xy;
124   Объявляет — UNROLL for (uint i = 0;
125   Операция — i < RADIX
125   Фрагмент с неоднозначным синтаксисом — ++i, Pixel.x += Stride)
127   Объявляет — bool InWindow = Pixel.x < Window.z;
128   Если (InWindow)
130     Объявляет — float4 SrcValue = SrcTexture[Pixel];
131     Записывает в LocalBuffer[0][ i ] значение SrcValue.xy
132     Записывает в LocalBuffer[1][ i ] значение SrcValue.zw
134   Иначе
136     Записывает в LocalBuffer[0][ i ] значение 0.0
137     Записывает в LocalBuffer[1][ i ] значение 0.0
142 Иначе
145   Объявляет — uint2 Pixel = uint2(ScanIdx, Loc) + Window.xy;
146   Объявляет — UNROLL for (uint i = 0;
147   Операция — i < RADIX
147   Фрагмент с неоднозначным синтаксисом — ++i, Pixel.y += Stride)
149   Объявляет — bool InWindow = Pixel.y < Window.w;
150   Если (InWindow)
152     Объявляет — float4 SrcValue = SrcTexture[Pixel];
153     Записывает в LocalBuffer[0][ i ] значение SrcValue.xy
154     Записывает в LocalBuffer[1][ i ] значение SrcValue.zw
156   Иначе
158     Записывает в LocalBuffer[0][ i ] значение 0.0
159     Записывает в LocalBuffer[1][ i ] значение 0.0
```

<a id="sym-919975"></a>

## CopyDataSrcWindowToLocal

Shaders/Private/GPUFastFourierTransform2DCore.ush, строка 169 · function

```
void CopyDataSrcWindowToLocal(inout Complex LocalBuffer[2][RADIX],bool bIsHorizontal,uint ScanIdx,uint Loc,uint Stride,uint2 WindowMin,uint2 WindowMax)
```

AST с фрагментами · строки 169–214

```
171 Цикл — for (uint i = 0; i < RADIX; ++i)
171   Записывает в LocalBuffer[0][ i ] значение float2(0.f, 0.f)
172 Цикл — for (uint i = 0; i < RADIX; ++i)
172   Записывает в LocalBuffer[1][ i ] значение float2(0.f, 0.f)
174 Если (bIsHorizontal)
176   Объявляет — uint2 Pixel = uint2(Loc, ScanIdx) + uint2(WindowMin.x, 0);
177   Объявляет — UNROLL for (uint i = 0;
178   Операция — i < RADIX
178   Фрагмент с неоднозначным синтаксисом — ++i, Pixel.x += Stride)
180   Объявляет — bool InWindow = Pixel.x < WindowMax.x;
181   Если (InWindow)
183     Объявляет — float4 SrcValue = SrcTexture[Pixel];
184     Записывает в LocalBuffer[0][ i ] значение SrcValue.xy
185     Записывает в LocalBuffer[1][ i ] значение SrcValue.zw
187   Иначе
189     Записывает в LocalBuffer[0][ i ] значение 0.0
190     Записывает в LocalBuffer[1][ i ] значение 0.0
194 Иначе
196   Объявляет — uint2 Pixel = uint2(ScanIdx, Loc) + uint2(0, WindowMin.y);
197   Объявляет — UNROLL for (uint i = 0;
198   Операция — i < RADIX
198   Фрагмент с неоднозначным синтаксисом — ++i, Pixel.y += Stride)
200   Объявляет — bool InWindow = Pixel.y < WindowMax.y;
201   Если (InWindow)
203     Объявляет — float4 SrcValue = SrcTexture[Pixel];
204     Записывает в LocalBuffer[0][ i ] значение SrcValue.xy
205     Записывает в LocalBuffer[1][ i ] значение SrcValue.zw
207   Иначе
209     Записывает в LocalBuffer[0][ i ] значение 0.0
210     Записывает в LocalBuffer[1][ i ] значение 0.0
```

<a id="sym-919976"></a>

## CopyDataLocalToDstWindow

Shaders/Private/GPUFastFourierTransform2DCore.ush, строка 218 · function

```
void CopyDataLocalToDstWindow(in Complex LocalBuffer[2][RADIX],bool bIsHorizontal,in uint ScanIdx,uint Loc,uint Stride,uint4 ROIRect)
```

AST с фрагментами · строки 218–250

```
221 Если (bIsHorizontal)
224   Объявляет — uint2 Pixel = uint2(Loc + ROIRect.x, ScanIdx + ROIRect.y);
226   Вызывает UNROLL_N(RADIX)
227   Цикл — for (uint r = 0; r < RADIX && Pixel.x < ROIRect.z; ++r, Pixel.x += Stride)
229     Объявляет — float4 DstValue;
230     Записывает в DstValue.xy значение LocalBuffer[0][r]
231     Записывает в DstValue.zw значение LocalBuffer[1][r]
233     Записывает в DstTexture[Pixel] значение DstValue
236 Иначе
238   Объявляет — uint2 Pixel = uint2(ScanIdx + ROIRect.x, Loc + ROIRect.y);
240   Вызывает UNROLL_N(RADIX)
241   Цикл — for (uint r = 0; r < RADIX && Pixel.y < ROIRect.w; ++r, Pixel.y += Stride)
243     Объявляет — float4 DstValue;
244     Записывает в DstValue.xy значение LocalBuffer[0][r]
245     Записывает в DstValue.zw значение LocalBuffer[1][r]
247     Записывает в DstTexture[Pixel] значение DstValue
```

<a id="sym-919977"></a>

## CopyDataLocalToDstWindow

Shaders/Private/GPUFastFourierTransform2DCore.ush, строка 255 · function

```
void CopyDataLocalToDstWindow(in Complex LocalBuffer[2][RADIX],bool bIsHorizontal,uint ScanIdx,uint Loc,uint Stride,uint2 Extent)
```

AST · строки 255–259

```
257 Объявляет — uint4 ROIRect = uint4(0, 0, Extent.x, Extent.y);
258 Вызывает CopyDataLocalToDstWindow(LocalBuffer, bIsHorizontal, ScanIdx, Loc, Stride, ROIRect)
```

<a id="sym-919978"></a>

## WriteTwoForOneFrequencyData

Shaders/Private/GPUFastFourierTransform2DCore.ush, строка 280 · function

```
void WriteTwoForOneFrequencyData(in bool bIsHorizontal,inout Complex LocalBuffer[2][RADIX],uint ScanIdx,uint Loc,uint Stride,uint N)
```

AST с фрагментами · строки 280–358

```
283 Вызывает FFTMemoryBarrier()
287 Вызывает SplitTwoForOne(LocalBuffer, Loc, Stride, N)
289 Объявляет — const bool bIsFirstElement = (Loc == 0);
290 Объявляет — const uint Non2 = N / 2;
291 Если (bIsHorizontal)
293   Объявляет — uint2 Pixel = uint2(Loc, ScanIdx);
294   Объявляет — float4 DstValue;
295   Объявляет — UNROLL for (uint r = 0;
296   Операция — r < RADIX
296   Фрагмент с неоднозначным синтаксисом — ++r, Pixel.x += Stride)
300   Записывает в DstValue.xy значение LocalBuffer[ 0 ][ r ]
301   Записывает в DstValue.zw значение LocalBuffer[ 1 ][ r ]
302   Записывает в DstTexture[Pixel] значение DstValue
306   Если (Pixel.x == Non2)
308     Записывает в DstTexture[Pixel] значение float4(DstValue.x, 0.f, DstValue.z, 0.f)
309     Записывает в DstTexture[uint2(N + 1, Pixel.y)] значение float4(DstValue.y, 0.f, DstValue.w, 0.f)
315   Если (bIsFirstElement)
317     Записывает в DstValue.xy значение LocalBuffer[ 0 ][ 0 ]
318     Записывает в DstValue.zw значение LocalBuffer[ 1 ][ 0 ]
320     Записывает в DstTexture[uint2(0, Pixel.y)] значение float4(DstValue.x, 0.f, DstValue.z, 0.f)
321     Записывает в DstTexture[uint2(N, Pixel.y)] значение float4(DstValue.y, 0.f, DstValue.w, 0.f)
324 Иначе
326   Объявляет — uint2 Pixel = uint2(ScanIdx, Loc);
327   Объявляет — float4 DstValue;
328   Объявляет — UNROLL for (uint r = 0;
329   Операция — r < RADIX
329   Фрагмент с неоднозначным синтаксисом — ++r, Pixel.y += Stride)
332   Записывает в DstValue.xy значение LocalBuffer[ 0 ][ r ]
333   Записывает в DstValue.zw значение LocalBuffer[ 1 ][ r ]
334   Записывает в DstTexture[Pixel] значение DstValue
339   Если (Pixel.y == Non2)
341     Записывает в DstTexture[Pixel] значение float4(DstValue.x, 0.f, DstValue.z, 0.f)
342     Записывает в DstTexture[uint2(Pixel.x, N + 1)] значение float4(DstValue.y, 0.f, DstValue.w, 0.f)
349   Если (bIsFirstElement)
351     Записывает в DstValue.xy значение LocalBuffer[ 0 ][ 0 ]
352     Записывает в DstValue.zw значение LocalBuffer[ 1 ][ 0 ]
354     Записывает в DstTexture[uint2(Pixel.x, 0)] значение float4(DstValue.x, 0.f, DstValue.z, 0.f)
355     Записывает в DstTexture[uint2(Pixel.x, N)] значение float4(DstValue.y, 0.f, DstValue.w, 0.f)
```

<a id="sym-919979"></a>

## ReadTwoForOneFrequencyData

Shaders/Private/GPUFastFourierTransform2DCore.ush, строка 364 · function

```
void ReadTwoForOneFrequencyData(bool bIsHorizontal,inout Complex LocalBuffer[2][RADIX],in uint ScanIdx,in uint Loc,in uint Stride,in uint N)
```

AST с фрагментами · строки 364–438

```
366 Объявляет — const bool bIsFirstElement = (Loc == 0);
367 Объявляет — const uint Non2 = N / 2;
369 Если (bIsHorizontal)
372   Объявляет — float4 NValue = SrcTexture[uint2(N, ScanIdx)];
373   Объявляет — float4 NppValue = SrcTexture[uint2(N +1, ScanIdx)];
375   Объявляет — uint2 Pixel = uint2(Loc, ScanIdx);
376   Объявляет — UNROLL for (uint i = 0;
377   Операция — i < RADIX
377   Фрагмент с неоднозначным синтаксисом — ++i, Pixel.x += Stride)
379   Объявляет — float4 SrcValue = SrcTexture[Pixel];
380   Записывает в LocalBuffer[ 0 ][ i ] значение SrcValue.xy
381   Записывает в LocalBuffer[ 1 ][ i ] значение SrcValue.zw
383   Если ( Pixel.x == Non2)
386     Объявляет — float4 TmpValue = NppValue;
387     Обновляет LocalBuffer[ 0 ][ i ] операцией += с NppValue.yx
388     Обновляет LocalBuffer[ 1 ][ i ] операцией += с NppValue.wz
393   Если (bIsFirstElement)
395     Объявляет — float4 LastSrcValue = SrcTexture[uint2(N, Pixel.y)];
396     Обновляет LocalBuffer[ 0 ][ 0 ] операцией += с NValue.yx
397     Обновляет LocalBuffer[ 1 ][ 0 ] операцией += с NValue.wz
401 Иначе
404   Объявляет — float4 NValue = SrcTexture[uint2(ScanIdx, N)];
405   Объявляет — float4 NppValue = SrcTexture[uint2(ScanIdx, N + 1)];
407   Объявляет — uint2 Pixel = uint2(ScanIdx, Loc);
408   Объявляет — UNROLL for (uint i = 0;
409   Операция — i < RADIX
409   Фрагмент с неоднозначным синтаксисом — ++i, Pixel.y += Stride)
411   Объявляет — float4 SrcValue = SrcTexture[Pixel];
412   Записывает в LocalBuffer[ 0 ][ i ] значение SrcValue.xy
413   Записывает в LocalBuffer[ 1 ][ i ] значение SrcValue.zw
415   Если ( Pixel.y == Non2)
418     Обновляет LocalBuffer[ 0 ][ i ] операцией += с NppValue.yx
419     Обновляет LocalBuffer[ 1 ][ i ] операцией += с NppValue.wz
423   Если (bIsFirstElement)
425     Обновляет LocalBuffer[ 0 ][ 0 ] операцией += с NValue.yx
426     Обновляет LocalBuffer[ 1 ][ 0 ] операцией += с NValue.wz
433 Вызывает MergeTwoForOne(LocalBuffer, Loc, Stride, N)
436 Вызывает FFTMemoryBarrier()
```

<a id="sym-919980"></a>

## ComplexMult

Shaders/Private/GPUFastFourierTransformCore.ush, строка 39 · function

```
Complex ComplexMult(in Complex A,in Complex B)
```

Возвращает результат Complex с аргументами A.x * B.x - A.y * B.y, A.x * B.y + B.x * A.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает Complex(A.x * B.x - A.y * B.y, A.x * B.y + B.x * A.y)
```

<a id="sym-919981"></a>

## ComplexConjugate

Shaders/Private/GPUFastFourierTransformCore.ush, строка 44 · function

```
Complex ComplexConjugate(in Complex Z)
```

Возвращает результат Complex с аргументами Z.x, -Z.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает Complex(Z.x, -Z.y)
```

<a id="sym-919982"></a>

## ForwardScale

Shaders/Private/GPUFastFourierTransformCore.ush, строка 90 · function

```
float ForwardScale(uint ArrayLength)
```

AST · строки 90–97

```
92 Ветка препроцессора — #if NORMALIZE_ORDER == 1
93   Возвращает float(1)
94   Ветка препроцессора — #else
95     Возвращает (float(1) / float(ArrayLength) )
```

<a id="sym-919983"></a>

## InverseScale

Shaders/Private/GPUFastFourierTransformCore.ush, строка 99 · function

```
float InverseScale(uint ArrayLength)
```

AST · строки 99–106

```
101 Ветка препроцессора — #if NORMALIZE_ORDER == 1
102   Возвращает ( float(1) / float(ArrayLength) )
103   Ветка препроцессора — #else
104     Возвращает float(1)
```

<a id="sym-919984"></a>

## Radix2FFT

Shaders/Private/GPUFastFourierTransformCore.ush, строка 116 · function

```
void Radix2FFT(in bool bIsForward,inout Complex V0,inout Complex V1)
```

AST · строки 116–128

```
118 Ветка препроцессора — #if 0
121   Объявляет — Complex Tmp = V1;
122   Записывает в V1 значение V0 - Tmp
123   Записывает в V0 значение V0 + Tmp
126 Записывает в V0 значение V0 + V1
127 Записывает в V1 значение V0 - V1 - V1
```

<a id="sym-919985"></a>

## Radix2FFT

Shaders/Private/GPUFastFourierTransformCore.ush, строка 130 · function

```
void Radix2FFT(in bool bIsForward,inout Complex V[2])
```

AST · строки 130–134

```
132 Записывает в V[0] значение V[0] + V[1]
133 Записывает в V[1] значение V[0] - V[1] - V[1]
```

<a id="sym-919986"></a>

## Radix3FFT

Shaders/Private/GPUFastFourierTransformCore.ush, строка 136 · function

```
void Radix3FFT(in bool bIsForward,inout Complex V[3])
```

AST · строки 136–160

```
138 Объявляет — Complex Tmp0 = V[0] + V[1] + V[2];
141 Объявляет — Complex CS2PiOn3 = Complex(-0.5, 0.5 * sqrt(3.f));
144 Объявляет — Complex CS4PiOn3 = Complex(-0.5, -0.5 * sqrt(3.f));
146 Если (bIsForward)
148   Объявляет — Complex Tmp1 = V[0] + ComplexMult(CS2PiOn3, V[1]) + ComplexMult(CS4PiOn3, V[2]);
149   Записывает в V[2] значение V[0] + ComplexMult(CS4PiOn3, V[1]) + ComplexMult(CS2PiOn3, V[2])
150   Записывает в V[1] значение Tmp1
151   Записывает в V[0] значение Tmp0
153 Иначе
155   Объявляет — Complex Tmp1 = V[0] + ComplexMult(CS4PiOn3, V[1]) + ComplexMult(CS2PiOn3, V[2]);
156   Записывает в V[2] значение V[0] + ComplexMult(CS2PiOn3, V[1]) + ComplexMult(CS4PiOn3, V[2])
157   Записывает в V[1] значение Tmp1
158   Записывает в V[0] значение Tmp0
```

<a id="sym-919987"></a>

## Radix4FFT

Shaders/Private/GPUFastFourierTransformCore.ush, строка 163 · function

```
void Radix4FFT(in bool bIsForward,inout Complex V0,inout Complex V1,inout Complex V2,inout Complex V3)
```

AST · строки 163–206

```
166 Вызывает Radix2FFT(bIsForward, V0, V2)
167 Вызывает Radix2FFT(bIsForward, V1, V3)
170 Объявляет — Complex Tmp;
171 Объявляет — Complex TmpV1 = V1;
173 Если (bIsForward)
175   Записывает в Tmp значение Complex(-V3.y, V3.x)
177 Иначе
180   Записывает в Tmp значение Complex(V3.y, -V3.x)
184 Ветка препроцессора — #if 0
188   Объявляет — Complex Rslt[4];
189   Записывает в Rslt[0] значение V0 + V1
190   Записывает в Rslt[1] значение V2 + Tmp
191   Записывает в Rslt[2] значение V0 - V1
192   Записывает в Rslt[3] значение V2 - Tmp
194   Записывает в V0 значение Rslt[0]
195   Записывает в V1 значение Rslt[1]
196   Записывает в V2 значение Rslt[2]
197   Записывает в V3 значение Rslt[3]
201 Записывает в V0 значение V0 + TmpV1
202 Записывает в V1 значение V2 + Tmp
203 Записывает в V3 значение V2 - Tmp
204 Записывает в V2 значение V0 - TmpV1 - TmpV1
```

<a id="sym-919988"></a>

## Radix4FFT

Shaders/Private/GPUFastFourierTransformCore.ush, строка 209 · function

```
void Radix4FFT(in bool bIsForward,inout Complex V[4])
```

AST · строки 209–236

```
212 Записывает в V[0] значение V[0] + V[2]
213 Записывает в V[1] значение V[1] + V[3]
214 Записывает в V[2] значение V[0] - V[2] - V[2]
215 Записывает в V[3] значение V[1] - V[3] - V[3]
218 Объявляет — Complex Tmp;
219 Объявляет — Complex TmpV1 = V[1];
221 Если (bIsForward)
223   Записывает в Tmp значение Complex(-V[3].y, V[3].x)
225 Иначе
228   Записывает в Tmp значение Complex(V[3].y, -V[3].x)
231 Записывает в V[0] значение V[0] + TmpV1
232 Записывает в V[1] значение V[2] + Tmp
233 Записывает в V[3] значение V[2] - Tmp
234 Записывает в V[2] значение V[0] - TmpV1 - TmpV1
```

<a id="sym-919989"></a>

## Radix8FFT

Shaders/Private/GPUFastFourierTransformCore.ush, строка 239 · function

```
void Radix8FFT(in bool bIsForward,inout Complex V0,inout Complex V1,inout Complex V2,inout Complex V3,inout Complex V4,inout Complex V5,inout Complex V6,inout Complex V7)
```

AST · строки 239–297

```
242 Вызывает Radix4FFT(bIsForward, V0, V2, V4, V6)
243 Вызывает Radix4FFT(bIsForward, V1, V3, V5, V7)
245 Объявляет — Complex Twiddle;
247 Объявляет — float InvSqrtTwo = float(1.f) / sqrt(2.f);
248 Если (bIsForward)
250   Записывает в Twiddle значение Complex(InvSqrtTwo, InvSqrtTwo)
252 Иначе
254   Записывает в Twiddle значение Complex(InvSqrtTwo, -InvSqrtTwo)
259 Объявляет — Complex Rslt[8];
260 Объявляет — Complex Tmp = ComplexMult(Twiddle, V3);
262 Записывает в Rslt[0] значение V0 + V1
263 Записывает в Rslt[4] значение V0 - V1
265 Записывает в Rslt[1] значение V2 + Tmp
266 Записывает в Rslt[5] значение V2 - Tmp
268 Если (bIsForward)
271   Записывает в Rslt[2] значение Complex(V4.x - V5.y, V4.y + V5.x)
273   Записывает в Rslt[6] значение Complex(V4.x + V5.y, V4.y - V5.x)
275 Иначе
278   Записывает в Rslt[2] значение Complex(V4.x + V5.y, V4.y - V5.x)
280   Записывает в Rslt[6] значение Complex(V4.x - V5.y, V4.y + V5.x)
283 Записывает в Twiddle.x значение -Twiddle.x
284 Записывает в Tmp значение ComplexMult(Twiddle, V7)
286 Записывает в Rslt[3] значение V6 + Tmp
287 Записывает в Rslt[7] значение V6 - Tmp
289 Записывает в V0 значение Rslt[0]
290 Записывает в V1 значение Rslt[1]
291 Записывает в V2 значение Rslt[2]
292 Записывает в V3 значение Rslt[3]
293 Записывает в V4 значение Rslt[4]
294 Записывает в V5 значение Rslt[5]
295 Записывает в V6 значение Rslt[6]
296 Записывает в V7 значение Rslt[7]
```

<a id="sym-919990"></a>

## RadixFFT

Shaders/Private/GPUFastFourierTransformCore.ush, строка 305 · function

```
void RadixFFT(in bool bIsForward,inout Complex v[RADIX])
```

AST · строки 305–328

```
307 Ветка препроцессора — #if (RADIX == 2)
309   Вызывает Radix2FFT(bIsForward, v)
312 Ветка препроцессора — #if (RADIX == 3)
313   Вызывает Radix3FFT(bIsForward, v)
316 Ветка препроцессора — #if (RADIX == 4)
318   Вызывает Radix4FFT(bIsForward, v)
321 Ветка препроцессора — #if (RADIX == 8)
322   Вызывает Radix8FFT(bIsForward, v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
325 Ветка препроцессора — #if (RADIX != 2 && RADIX != 4 && RADIX !=8 && RADIX != 3)
326   Операция — #error "Undefined radix length!"
```

<a id="sym-919991"></a>

## Expand

Shaders/Private/GPUFastFourierTransformCore.ush, строка 335 · function

```
uint Expand(in uint j,in uint Ns,in uint R)
```

AST · строки 335–337

```
336 Возвращает (j / Ns) * Ns * R + (j % Ns)
```

<a id="sym-919992"></a>

## CopyLocalToGroupShared

Shaders/Private/GPUFastFourierTransformCore.ush, строка 380 · function

```
void CopyLocalToGroupShared(in Complex Local[RADIX],in uint Head,in uint Stride)
```

AST · строки 380–395

```
383 Цикл — for (uint r = 0, i = Head; r < RADIX; ++r, i += Stride)
385   Записывает в SharedReal[ i ] значение Local[ r ].x
390 Цикл — for (uint r = 0, i = Head; r < RADIX; ++r, i += Stride)
392   Записывает в SharedImag[ i ] значение Local[ r ].y
```

<a id="sym-919993"></a>

## CopyLocalToGroupSharedWSync

Shaders/Private/GPUFastFourierTransformCore.ush, строка 397 · function

```
void CopyLocalToGroupSharedWSync(in Complex Local[RADIX],in uint Head,in uint Stride)
```

AST · строки 397–402

```
399 Вызывает CopyLocalToGroupShared(Local, Head, Stride)
401 Вызывает FFTMemoryBarrier()
```

<a id="sym-919994"></a>

## CopyGroupSharedToLocal

Shaders/Private/GPUFastFourierTransformCore.ush, строка 404 · function

```
void CopyGroupSharedToLocal(inout Complex Local[RADIX],in uint Head,in uint Stride)
```

AST · строки 404–419

```
407 Цикл — for (uint r = 0, i = Head; r < RADIX; ++r, i += Stride)
409   Записывает в Local[ r ].x значение SharedReal[ i ]
414 Цикл — for (uint r = 0, i = Head; r < RADIX; ++r, i += Stride)
416   Записывает в Local[ r ].y значение SharedImag[ i ]
```

<a id="sym-919995"></a>

## TransposeData

Shaders/Private/GPUFastFourierTransformCore.ush, строка 426 · function

```
void TransposeData(inout Complex Local[RADIX],uint AHead,uint AStride,uint BHead,uint BStride)
```

AST · строки 426–431

```
428 Вызывает CopyLocalToGroupSharedWSync(Local, AHead, AStride)
430 Вызывает CopyGroupSharedToLocal(Local, BHead, BStride)
```

<a id="sym-919996"></a>

## CopyLocalXToGroupShared

Shaders/Private/GPUFastFourierTransformCore.ush, строка 438 · function

```
void CopyLocalXToGroupShared(in Complex Local[RADIX],in uint Head,in uint Stride,in uint BankSkip)
```

AST с фрагментами · строки 438–446

```
440 Объявляет — uint i = Head;
441 Объявляет — UNROLL for (uint r = 0;
441 Операция — r < RADIX
441 Фрагмент с неоднозначным синтаксисом — ++r, i += Stride)
443 Объявляет — uint j = i + (i / NUM_BANKS) * BankSkip;
444 Записывает в SharedReal[ j ] значение Local[ r ].x
```

<a id="sym-919997"></a>

## CopyLocalYToGroupShared

Shaders/Private/GPUFastFourierTransformCore.ush, строка 448 · function

```
void CopyLocalYToGroupShared(in Complex Local[RADIX],in uint Head,in uint Stride,in uint BankSkip)
```

AST с фрагментами · строки 448–456

```
450 Объявляет — uint i = Head;
451 Объявляет — UNROLL for (uint r = 0;
451 Операция — r < RADIX
451 Фрагмент с неоднозначным синтаксисом — ++r, i += Stride)
453 Объявляет — uint j = i + (i / NUM_BANKS) * BankSkip;
454 Записывает в SharedReal[ j ] значение Local[ r ].y
```

<a id="sym-919998"></a>

## CopyGroupSharedToLocalX

Shaders/Private/GPUFastFourierTransformCore.ush, строка 459 · function

```
void CopyGroupSharedToLocalX(inout Complex Local[RADIX],in uint Head,in uint Stride,in uint BankSkip)
```

AST с фрагментами · строки 459–468

```
461 Объявляет — uint i = Head;
462 Объявляет — UNROLL for (uint r = 0;
462 Операция — r < RADIX
462 Фрагмент с неоднозначным синтаксисом — ++r, i += Stride)
464 Объявляет — uint j = i + (i / NUM_BANKS) * BankSkip;
465 Записывает в Local[ r ].x значение SharedReal[ j ]
```

<a id="sym-919999"></a>

## CopyGroupSharedToLocalY

Shaders/Private/GPUFastFourierTransformCore.ush, строка 471 · function

```
void CopyGroupSharedToLocalY(inout Complex Local[RADIX],in uint Head,in uint Stride,in uint BankSkip)
```

AST с фрагментами · строки 471–480

```
473 Объявляет — uint i = Head;
474 Объявляет — UNROLL for (uint r = 0;
474 Операция — r < RADIX
474 Фрагмент с неоднозначным синтаксисом — ++r, i += Stride)
476 Объявляет — uint j = i + (i / NUM_BANKS) * BankSkip;
477 Записывает в Local[ r ].y значение SharedReal[ j ]
```

<a id="sym-920000"></a>

## CopyLocalXToGroupShared

Shaders/Private/GPUFastFourierTransformCore.ush, строка 482 · function

```
void CopyLocalXToGroupShared(in Complex Local[RADIX],in uint Head,in uint Stride)
```

Передаёт управление CopyLocalXToGroupShared с аргументами Local, Head, Stride, 0. Сам вызов записан как отдельная инструкция.

AST · строки 482–485

```
484 Вызывает CopyLocalXToGroupShared(Local, Head, Stride, 0)
```

