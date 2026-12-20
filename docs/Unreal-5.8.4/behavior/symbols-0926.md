# Записи 925001–926000

[По модулям](README.md) · [Предыдущий том](symbols-0925.md) · [Следующий том](symbols-0927.md)

<a id="sym-925001"></a>

## DecodeHierarchyAssemblyTransformBoneInfluence

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 626 · function

```
FBoneInfluence DecodeHierarchyAssemblyTransformBoneInfluence(uint BufferOffsetDwords,uint InfluenceIndex)
```

AST · строки 626–630

```
628 Объявляет — const uint PackedBoneInfluence = HierarchyBuffer.Load((BufferOffsetDwords + InfluenceIndex) * 4);
629 Возвращает DecodeBoneInfluence(PackedBoneInfluence)
```

<a id="sym-925002"></a>

## DecodeHierarchyAssemblyTransformBoneInfluenceHeader

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 639 · function

```
FNaniteAssemblyBoneInfluenceHeader DecodeHierarchyAssemblyTransformBoneInfluenceHeader(uint TransformBufferOffset,uint NumTransforms,uint TransformIndex)
```

AST · строки 639–654

```
643 Объявляет — const uint HeaderBufferOffset = TransformBufferOffset + NumTransforms * NANITE_ASSEMBLY_TRANSFORM_SIZE_DWORDS;
644 Объявляет — const uint PackedHeader = HierarchyBuffer.Load((HeaderBufferOffset + TransformIndex) * 4);
645 Объявляет — const uint NumInfluences = PackedHeader >> 24u;
646 Объявляет — const uint OffsetOrIndex = PackedHeader & 0x00FFFFFFu;
648 Объявляет — FNaniteAssemblyBoneInfluenceHeader Header;
649 Записывает в Header.NumInfluences значение NumInfluences
650 Записывает в Header.SingleBoneIndex значение select(NumInfluences == 1, OffsetOrIndex, 0xFFFFFFFFu)
651 Записывает в Header.InfluenceBufferOffset значение select(NumInfluences <= 1, 0xFFFFFFFFu, HeaderBufferOffset + NumTransforms + OffsetOrIndex)
653 Возвращает Header
```

<a id="sym-925003"></a>

## GetNaniteFallbackTangent

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 656 · function

```
float3 GetNaniteFallbackTangent(float3 TangentZ)
```

AST · строки 656–663

```
658 Объявляет — const float Sign = TangentZ.z >= 0.0f ? 1.0f : -1.0f;
659 Объявляет — const float A = -rcp(Sign + TangentZ.z);
660 Объявляет — const float B = TangentZ.x * TangentZ.y * A;
662 Возвращает float3(1.0f + Sign * A * TangentZ.x * TangentZ.x, Sign * B, -Sign * TangentZ.x)
```

<a id="sym-925004"></a>

## DecodeImplicitTangents

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 665 · function

```
void DecodeImplicitTangents(inout FNaniteRawAttributeData RawAttributeData[1],float3 Positions[1],FCluster Cluster)
```

AST · строки 665–668

```
667 Записывает в RawAttributeData[0].TangentXAndSign значение float4(GetNaniteFallbackTangent(RawAttributeData[0].TangentZ), 1.0f)
```

<a id="sym-925005"></a>

## DecodeImplicitTangents

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 670 · function

```
void DecodeImplicitTangents(inout FNaniteRawAttributeData RawAttributeData[3],float3 Positions[3],FCluster Cluster)
```

AST с фрагментами · строки 670–722

```
672 Объявляет — BRANCH if (!Cluster.bHasTangents)
675 Объявляет — float2 TexCoord10 = RawAttributeData[1].TexCoords[0] - RawAttributeData[0].TexCoords[0];
676 Объявляет — float2 TexCoord20 = RawAttributeData[2].TexCoords[0] - RawAttributeData[0].TexCoords[0];
678 Объявляет — bool TangentXValid = abs(TexCoord10.x) + abs(TexCoord20.x) > 1e-6;
680 Вложенное определение — BRANCH
713 Операция — else { UNROLL for (uint i = 0; i < 3
716 Фрагмент с неоднозначным синтаксисом — i++)
718 Записывает в RawAttributeData[i].TangentXAndSign значение float4(GetNaniteFallbackTangent(RawAttributeData[i].TangentZ), 1.0f)
```

<a id="sym-925006"></a>

## DecodeImplicitTangents

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 725 · function

```
void DecodeImplicitTangents(inout FNaniteRawAttributeData RawAttributeData[2],float3 Positions[2],FCluster Cluster)
```

AST с фрагментами · строки 725–738

```
727 Объявляет — BRANCH if (!Cluster.bHasTangents)
730 Объявляет — const float3 T = normalize(Positions[1] - Positions[0]);
731 Фрагмент с неоднозначным синтаксисом — [unroll]
732 Цикл — for (uint i = 0; i < 2; i++)
734   Записывает в RawAttributeData[i].TangentXAndSign значение float4(GetTangentBasis(T)[0], 1)
735   Записывает в RawAttributeData[i].TangentZ значение T
```

<a id="sym-925007"></a>

## GetRawAttributeData

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 743 · function

```
void GetRawAttributeData(inout FNaniteRawAttributeData RawAttributeData[N],FCluster Cluster,float3 LocalPositions[N],uint3 VertIndices,uint CompileTimeMaxTexCoords)
```

AST с фрагментами · строки 743–888

```
751 Записывает в CompileTimeMaxTexCoords значение max(1, min(NANITE_MAX_UVS, CompileTimeMaxTexCoords))
753 Объявляет — const uint DecodeInfoOffset = Cluster.PageBaseAddress + Cluster.DecodeInfoOffset;
754 Объявляет — const uint AttributeDataOffset = Cluster.PageBaseAddress + Cluster.AttributeOffset;
756 Объявляет — float2 TexCoords[NANITE_MAX_UVS];
757 Объявляет — uint i;
758 Объявляет — UNROLL for (i = 0;
759 Операция — i < N
759 Фрагмент с неоднозначным синтаксисом — i++)
761 Записывает в RawAttributeData[i] значение (FNaniteRawAttributeData)0
762 Записывает в TexCoords[i] значение 0.0f
765 Ветка препроцессора — #if NANITE_USE_UNCOMPRESSED_VERTEX_DATA
766   Объявляет — uint3 ReadOffset = AttributeDataOffset + VertIndices * Cluster.BitsPerAttribute / 8;
767   Объявляет — UNROLL for(i = 0;
768   Операция — i < N
768   Фрагмент с неоднозначным синтаксисом — i++)
770   Записывает в RawAttributeData[i].TangentZ значение asfloat(ClusterPageData.Load3(ReadOffset[i]))
771   Обновляет ReadOffset[i] операцией += с 12
772   Если (Cluster.bHasTangents)
774     Записывает в RawAttributeData[i].TangentXAndSign значение asfloat(ClusterPageData.Load4(ReadOffset[i]))
775     Обновляет ReadOffset[i] операцией += с 16
777   Если (Cluster.bCurve && Cluster.bHasCurveRadius)
779     Записывает в RawAttributeData[i].CurveRadius значение asfloat(ClusterPageData.Load(ReadOffset[i]))
780     Обновляет ReadOffset[i] операцией += с 4
782   Записывает в RawAttributeData[i].Color значение float4(UnpackToUint4(ClusterPageData.Load(ReadOffset[i]), 8)) * (1.0f / 255.0f)
783   Обновляет ReadOffset[i] операцией += с 4
786   Объявляет — UNROLL for (uint TexCoordIndex = 0;
787   Операция — TexCoordIndex < CompileTimeMaxTexCoords
787   Фрагмент с неоднозначным синтаксисом — TexCoordIndex++)
789   Если (TexCoordIndex < Cluster.NumUVs)
791     Объявляет — UNROLL for (uint i = 0;
792     Операция — i < N
792     Фрагмент с неоднозначным синтаксисом — i++)
794     Записывает в TexCoords[i] значение asfloat(ClusterPageData.Load2(ReadOffset[i]))
796     Обновляет ReadOffset операцией += с 8
799   Объявляет — UNROLL for (uint i = 0;
800   Операция — i < N
800   Фрагмент с неоднозначным синтаксисом — i++)
802   Записывает в RawAttributeData[i].TexCoords[TexCoordIndex] значение TexCoords[i]
805   Ветка препроцессора — #else
806     Объявляет — const uint CompileTimeMaxAttributeBits = CalculateMaxAttributeBits(CompileTimeMaxTexCoords, Cluster.CompileTimeCouldBeCurve);
810     Объявляет — uint4 ColorMin = uint4(UnpackByte0(Cluster.ColorMin), UnpackByte1(Cluster.ColorMin), UnpackByte2(Cluster.ColorMin), UnpackByte3(Cluster.ColorMin));
811     Объявляет — const uint4 NumComponentBits = UnpackToUint4(Cluster.ColorBits, 4);
813     Объявляет — FBitStreamReaderState AttributeStream[N];
814     Объявляет — UNROLL for (i = 0;
815     Операция — i < N
815     Фрагмент с неоднозначным синтаксисом — i++)
817     Записывает в AttributeStream[i] значение BitStreamReader_Create_Aligned(AttributeDataOffset, VertIndices[i] * Cluster.BitsPerAttribute, CompileTimeMaxAttributeBits)
819     Объявляет — const uint NormalBits = BitStreamReader_Read_RO(ClusterPageData, AttributeStream[i], 2 * Cluster.NormalPrecision, 2 * NANITE_MAX_NORMAL_QUANTIZATION_BITS);
820     Объявляет — const float3 TangentZ = UnpackNormal(NormalBits, Cluster.NormalPrecision);
821     Записывает в RawAttributeData[i].TangentZ значение TangentZ
823     Объявляет — const uint NumTangentBits = Cluster.bHasTangents ? (Cluster.TangentPrecision + 1) : 0u;
824     Объявляет — const uint TangentAngleAndSignBits = BitStreamReader_Read_RO(ClusterPageData, AttributeStream[i], NumTangentBits, NANITE_MAX_TANGENT_QUANTIZATION_BITS + 1);
826     Объявляет — BRANCH if (Cluster.bHasTangents)
829     Объявляет — const bool bTangentYSign = (TangentAngleAndSignBits & (1u << Cluster.TangentPrecision)) != 0;
830     Объявляет — const uint TangentAngleBits = BitFieldExtractU32(TangentAngleAndSignBits, Cluster.TangentPrecision, 0);
831     Записывает в RawAttributeData[i].TangentXAndSign значение float4(UnpackTangentX(TangentZ, TangentAngleBits, Cluster.TangentPrecision), bTangentYSign ? -1.0f : 1.0f)
833     Операция — else { RawAttributeData[i].TangentXAndSign = 0.0f
838     Ветка препроцессора — #if NANITE_CURVE_DATA
839       Если (Cluster.CompileTimeCouldBeCurve)
841         Объявляет — const uint CurveRadiusBits = Cluster.bCurve && Cluster.bHasCurveRadius ? Cluster.CurveRadiusBits : 0;
842         Объявляет — const uint CurveRadiusDelta = BitStreamReader_Read_RO(ClusterPageData, AttributeStream[i], CurveRadiusBits, NANITE_MAX_CURVE_RADIUS_QUANTIZATION_BITS);
843         Записывает в RawAttributeData[i].CurveRadius значение float(CurveRadiusDelta) * Cluster.CurveRadiusScale
847     Объявляет — const uint4 ColorDelta = BitStreamReader_Read4_RO(ClusterPageData, AttributeStream[i], NumComponentBits, NANITE_MAX_COLOR_QUANTIZATION_BITS);
848     Записывает в RawAttributeData[i].Color значение float4(ColorMin + ColorDelta) * (1.0f / 255.0f)
849     Фрагмент с неоднозначным синтаксисом — }
851     Объявляет — UNROLL for (uint TexCoordIndex = 0;
852     Операция — TexCoordIndex < CompileTimeMaxTexCoords
852     Фрагмент с неоднозначным синтаксисом — ++TexCoordIndex)
854     Объявляет — uint2 UVHeaderData = 0u;
855     Если (TexCoordIndex < Cluster.NumUVs)
857       Записывает в UVHeaderData значение ClusterPageData.Load2(DecodeInfoOffset + TexCoordIndex * SIZEOF_PACKED_UV_HEADER)
860     Объявляет — const FUVHeader UVHeader = UnpackUVHeader(UVHeaderData);
862     Объявляет — uint2 UVBits[N];
863     Объявляет — UNROLL for (uint i = 0;
864     Операция — i < N
864     Фрагмент с неоднозначным синтаксисом — i++)
866     Записывает в UVBits[i] значение BitStreamReader_Read2_RO(ClusterPageData, AttributeStream[i], UVHeader.NumBits, NANITE_MAX_TEXCOORD_COMPONENT_BITS)
869     Объявляет — BRANCH if (TexCoordIndex < Cluster.NumUVs)
872     Объявляет — UNROLL for (uint i = 0;
873     Операция — i < N
873     Фрагмент с неоднозначным синтаксисом — i++)
875     Записывает в TexCoords[i] значение UnpackTexCoord(UVBits[i], UVHeader)
879     Объявляет — UNROLL for (uint j = 0;
880     Операция — j < N
880     Фрагмент с неоднозначным синтаксисом — j++)
882     Записывает в RawAttributeData[j].TexCoords[TexCoordIndex] значение TexCoords[j]
887 Вызывает DecodeImplicitTangents(RawAttributeData, LocalPositions, Cluster)
```

<a id="sym-925008"></a>

## NaniteTangentToLocal

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 890 · function

```
half3x3 NaniteTangentToLocal(float4 TangentXAndSign,float3 UnnormalizedTangentZ)
```

AST · строки 890–894

```
892 Объявляет — const float3 TangentY = cross(UnnormalizedTangentZ.xyz, TangentXAndSign.xyz) * TangentXAndSign.w;
893 Возвращает float3x3(TangentXAndSign.xyz, TangentY, UnnormalizedTangentZ)
```

<a id="sym-925009"></a>

## GetTexCoord

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 896 · function

```
TDual<float2> GetTexCoord(FCluster Cluster,uint3 TriIndices,FBarycentrics Barycentrics,uint TexCoordIndex)
```

AST · строки 896–942

```
903 Если (Cluster.NumUVs == 0)
904   Возвращает (TDual< float2 >)0
906 Записывает в TexCoordIndex значение min(TexCoordIndex, Cluster.NumUVs - 1)
909 Объявляет — const uint DecodeInfoOffset = Cluster.PageBaseAddress + Cluster.DecodeInfoOffset;
910 Объявляет — const uint AttributeDataOffset = Cluster.PageBaseAddress + Cluster.AttributeOffset;
912 Ветка препроцессора — #if NANITE_USE_UNCOMPRESSED_VERTEX_DATA
913   Объявляет — uint3 ReadOffset = AttributeDataOffset + TriIndices * Cluster.BitsPerAttribute / 8;
914   Обновляет ReadOffset операцией += с 12 + 4 + TexCoordIndex * 8
915   Ветка препроцессора — #else
916     Объявляет — const uint4 NumColorComponentBits = UnpackToUint4(Cluster.ColorBits, 4);
918     Объявляет — const uint UVBitOffset = ((Cluster.UVBitOffsets >> (TexCoordIndex * 8u)) & 0xFFu);
919     Объявляет — const uint BitOffset = 2 * Cluster.NormalPrecision + dot(NumColorComponentBits, 1u) + UVBitOffset;
921     Объявляет — FBitStreamReaderState AttributeStream0 = BitStreamReader_Create_Aligned(AttributeDataOffset, BitOffset + TriIndices.x * Cluster.BitsPerAttribute, 2 * NANITE_MAX_TEXCOORD_COMPONENT_BITS);
922     Объявляет — FBitStreamReaderState AttributeStream1 = BitStreamReader_Create_Aligned(AttributeDataOffset, BitOffset + TriIndices.y * Cluster.BitsPerAttribute, 2 * NANITE_MAX_TEXCOORD_COMPONENT_BITS);
923     Объявляет — FBitStreamReaderState AttributeStream2 = BitStreamReader_Create_Aligned(AttributeDataOffset, BitOffset + TriIndices.z * Cluster.BitsPerAttribute, 2 * NANITE_MAX_TEXCOORD_COMPONENT_BITS);
926 Ветка препроцессора — #if NANITE_USE_UNCOMPRESSED_VERTEX_DATA
927   Объявляет — float2 TexCoord0 = asfloat(ClusterPageData.Load2(ReadOffset.x));
928   Объявляет — float2 TexCoord1 = asfloat(ClusterPageData.Load2(ReadOffset.y));
929   Объявляет — float2 TexCoord2 = asfloat(ClusterPageData.Load2(ReadOffset.z));
930   Ветка препроцессора — #else
931     Объявляет — const FUVHeader UVHeader = GetUVHeader(ClusterPageData, DecodeInfoOffset, TexCoordIndex);
932     Объявляет — uint2 UVBits0 = BitStreamReader_Read2_RO(ClusterPageData, AttributeStream0, UVHeader.NumBits, NANITE_MAX_TEXCOORD_COMPONENT_BITS);
933     Объявляет — uint2 UVBits1 = BitStreamReader_Read2_RO(ClusterPageData, AttributeStream1, UVHeader.NumBits, NANITE_MAX_TEXCOORD_COMPONENT_BITS);
934     Объявляет — uint2 UVBits2 = BitStreamReader_Read2_RO(ClusterPageData, AttributeStream2, UVHeader.NumBits, NANITE_MAX_TEXCOORD_COMPONENT_BITS);
936     Объявляет — float2 TexCoord0 = UnpackTexCoord(UVBits0, UVHeader);
937     Объявляет — float2 TexCoord1 = UnpackTexCoord(UVBits1, UVHeader);
938     Объявляет — float2 TexCoord2 = UnpackTexCoord(UVBits2, UVHeader);
941 Возвращает Lerp( TexCoord0, TexCoord1, TexCoord2, Barycentrics )
```

<a id="sym-925010"></a>

## IterateClusterSegments

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 952 · function

```
void IterateClusterSegments(FCluster Cluster,ByteAddressBuffer InClusterPageData,inout ClusterSegmentProcessor Processor)
```

AST с фрагментами · строки 952–988

```
954 Вложенное определение — BRANCH
972 Операция — else { uint TableOffset = Cluster.PageBaseAddress + Cluster.MaterialTableOffset * 4
975 Объявляет — LOOP for (uint TableEntry = 0;
975 Операция — TableEntry < Cluster.MaterialTableLength
975 Фрагмент с неоднозначным синтаксисом — ++TableEntry)
977 Объявляет — uint EncodedRange = InClusterPageData.Load(TableOffset);
978 Обновляет TableOffset операцией += с 4
980 Объявляет — uint TriStart;
981 Объявляет — uint TriLength;
982 Объявляет — uint MaterialIndex;
983 Вызывает DecodeMaterialRange(EncodedRange, TriStart, TriLength, MaterialIndex)
985 Вызывает Processor.Process(TriStart, TriLength, MaterialIndex)
```

<a id="sym-925011"></a>

## TransformNodeCullingBounds

Shaders/Private/Nanite/NaniteClusterCulling.usf, строка 110 · function

```
void TransformNodeCullingBounds(FNaniteView NaniteView,FPrimitiveSceneData PrimitiveData,FInstanceSceneData InstanceData,FCluster Cluster,FHierarchyNodeSlice HierarchyNodeSlice,bool bCompileTimeCluster,bool bIsAssemblyPart,uint CullingFlags,bool bEnableWPOBoundsExpansion,inout FNodeCullingBounds Bounds)
```

AST с фрагментами · строки 110–245

```
125 Ветка препроцессора — #if USE_SPLINEDEFORM
129   Объявляет — bool bLoop = (PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_SPLINE_MESH) != 0 && (InstanceData.Flags & INSTANCE_SCENE_DATA_FLAG_HAS_PAYLOAD_EXTENSION) != 0;
131   Вложенное определение — LOOP
162 Объявляет — const bool bFallbackRaster = (CullingFlags & NANITE_CULLING_FLAG_FALLBACK_RASTER);
163 Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET
164   Объявляет — const bool bIsShadowPass = true;
165   Ветка препроцессора — #else
166     Объявляет — const bool bIsShadowPass = (RenderFlags & NANITE_RENDER_FLAG_IS_SHADOW_PASS) != 0;
168 Объявляет — const float3 LocalWPOExtent = GetLocalMaxWPOExtent(PrimitiveData, InstanceData, bEnableWPOBoundsExpansion);
169 Обновляет Bounds.BoxExtent операцией += с LocalWPOExtent + GetMaxMaterialDisplacementExtent(PrimitiveData, bFallbackRaster, bIsShadowPass)
171 Если ((PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_SKINNED_MESH) != 0 && !bIsAssemblyPart // TODO: Nanite-Assemblies: Remove this when part bone transforms are accessible && GetInstanceViewData(InstanceData.InstanceId, NaniteView.SceneRendererPrimaryViewId).bIsDeforming)
175   Вложенное определение — BRANCH
202   Объявляет — else if (HierarchyNodeSlice.NumBones > 0 #if DEBUG_FLAGS && (DebugFlags & NANITE_DEBUG_FLAG_DISABLE_SKINNED_NODE_BOUNDS) == 0 #endif )
208   Объявляет — const FSkinningHeader SkinningHeader = LoadSkinningHeader(InstanceData.PrimitiveId);
210   Объявляет — float3 BoundsMin = 1e20f;
211   Объявляет — float3 BoundsMax = -1e20f;
213   Цикл — for (uint i = 0; i < HierarchyNodeSlice.NumBones; ++i)
215     Объявляет — const uint PackedBoneIndices = HierarchyBuffer.Load((PrimitiveData.NaniteHierarchyOffset + HierarchyNodeSlice.BoneIndicesOffsetInDwords + (i >> 1u)) * 4);
216     Объявляет — const uint BoneIndex = BitFieldExtractU32(PackedBoneIndices, NANITE_MAX_BONE_INDEX_BITS, (i & 1u) ? NANITE_MAX_BONE_INDEX_BITS : 0u);
217     Объявляет — const float4x3 BoneTransform = LoadSkinningBoneTransform(GetSkinningBoneTransformOffset(SkinningHeader, InstanceData.SkinningData, false) + BoneIndex);
219     Объявляет — const float3 Center = mul(float4(Bounds.BoxCenter, 1.0f), BoneTransform);
220     Объявляет — const float3 Delta = mul(Bounds.BoxExtent, abs((float3x3)BoneTransform));
222     Записывает в BoundsMin значение min(BoundsMin, Center - Delta)
223     Записывает в BoundsMax значение max(BoundsMax, Center + Delta)
226   Записывает в Bounds.BoxCenter значение (BoundsMax + BoundsMin) * 0.5f
227   Записывает в Bounds.BoxExtent значение (BoundsMax - BoundsMin) * 0.5f
229   Операция — else { // Fallback when per-node bone indices are unavailable // Use conservative instance bounds to maintain monotonicity with parent nodes. Bounds.BoxExtent = InstanceData.LocalBoundsExtent
235   Записывает в Bounds.BoxCenter значение InstanceData.LocalBoundsCenter
```

<a id="sym-925012"></a>

## GetInclusiveRectArea

Shaders/Private/Nanite/NaniteClusterCulling.usf, строка 248 · function

```
uint GetInclusiveRectArea(uint4 Rect)
```

AST · строки 248–256

```
250 Если (all(Rect.zw >= Rect.xy))
252   Объявляет — uint2 Size = Rect.zw - Rect.xy;
253   Возвращает (Size.x + 1) * (Size.y + 1)
255 Возвращает 0
```

<a id="sym-925013"></a>

## ShouldVisitChildInternal

Shaders/Private/Nanite/NaniteClusterCulling.usf, строка 258 · function

```
bool ShouldVisitChildInternal(FNaniteView NaniteView,FInstanceSceneData InstanceData,FInstanceDynamicData DynamicData,FNodeCullingBounds Bounds,FHierarchyNodeSlice HierarchyNodeSlice,inout float Priority)
```

AST · строки 258–285

```
267 Объявляет — float2 ProjectedEdgeScales = GetProjectedEdgeScales(NaniteView, InstanceData, DynamicData, Bounds.Sphere);
268 Объявляет — float UniformScale = Bounds.MeshMinDeformScale * min3( InstanceData.NonUniformScale.x, InstanceData.NonUniformScale.y, InstanceData.NonUniformScale.z );
269 Объявляет — float Threshold = NaniteView.LODScale * UniformScale * HierarchyNodeSlice.MaxParentLODError;
270 Если ( ProjectedEdgeScales.x <= Threshold )
272   Записывает в Priority значение Threshold / ProjectedEdgeScales.x
274   Объявляет — bool bSkipMinLODCulling = false;
275   Ветка препроцессора — #if DEBUG_FLAGS
276     Обновляет bSkipMinLODCulling операцией |= с (DebugFlags & (NANITE_DEBUG_FLAG_DISABLE_CULL_MIN_LOD | NANITE_DEBUG_FLAG_DRAW_ONLY_ROOT_DATA)) != 0u
279   Возвращает bSkipMinLODCulling || !HierarchyNodeSlice.bLeaf || (ProjectedEdgeScales.y >= NaniteView.LODScale * UniformScale * HierarchyNodeSlice.MinLODError)
281 Иначе
283   Возвращает false
```

<a id="sym-925014"></a>

## SmallEnoughToDraw

Shaders/Private/Nanite/NaniteClusterCulling.usf, строка 287 · function

```
bool SmallEnoughToDraw(FNaniteView NaniteView,FInstanceSceneData InstanceData,FInstanceDynamicData DynamicData,FNodeCullingBounds Bounds,float LODError,float EdgeLength,inout bool bUseHWRaster)
```

AST · строки 287–312

```
297 Объявляет — float ProjectedEdgeScale = GetProjectedEdgeScales( NaniteView, InstanceData, DynamicData, Bounds.Sphere ).x;
298 Объявляет — float UniformScale = Bounds.MeshMinDeformScale * min3( InstanceData.NonUniformScale.x, InstanceData.NonUniformScale.y, InstanceData.NonUniformScale.z );
299 Объявляет — bool bVisible = ProjectedEdgeScale > UniformScale * LODError * NaniteView.LODScale;
301 Если (RenderFlags & NANITE_RENDER_FLAG_FORCE_HW_RASTER)
303   Записывает в bUseHWRaster значение true
305 Иначе
307   Объявляет — float HWEdgeScale = InstanceData.NonUniformScale.w * Bounds.NodeMaxDeformScale;
308   Обновляет bUseHWRaster операцией |= с ProjectedEdgeScale < HWEdgeScale * abs( EdgeLength ) * NaniteView.LODScaleHW
311 Возвращает bVisible
```

<a id="sym-925015"></a>

## DepthToBucket

Shaders/Private/Nanite/NaniteClusterCulling.usf, строка 314 · function

```
uint DepthToBucket(float Z)
```

AST · строки 314–327

```
316 Объявляет — const float ClampedZ = clamp(Z, DepthBucketsMinZ, DepthBucketsMaxZ);
317 Ветка препроцессора — #if 1
319   Объявляет — const float A = 1.0f / (log2(DepthBucketsMaxZ) - log2(DepthBucketsMinZ));
320   Объявляет — const float B = -log2(DepthBucketsMinZ) * A;
321   Объявляет — const float T = log2(ClampedZ) * A + B;
322   Ветка препроцессора — #else
323     Объявляет — const float T = (ClampedZ - DepthBucketsMinZ) / (DepthBucketsMaxZ - DepthBucketsMinZ);
325 Объявляет — int DepthBucket = floor(T * NANITE_NUM_DEPTH_BUCKETS_PER_BLOCK);
326 Возвращает (uint)clamp(DepthBucket, 0, (int)NANITE_NUM_DEPTH_BUCKETS_PER_BLOCK - 1)
```

<a id="sym-925016"></a>

## LoadAssemblyTransform

Shaders/Private/Nanite/NaniteClusterCulling.usf, строка 329 · function

```
float4x4 LoadAssemblyTransform(uint TransformIndex)
```

AST · строки 329–348

```
331 Ветка препроцессора — #if NANITE_ASSEMBLY_DATA
332   Объявляет — const uint BufferAddress = TransformIndex * (uint)sizeof(float3x4);
333   Объявляет — const float3x4 TransposedTransform = InOutAssemblyTransforms.Load<float3x4>(BufferAddress);
334   Возвращает transpose(float4x4( TransposedTransform[0], TransposedTransform[1], TransposedTransform[2], float4(0, 0, 0, 1) ))
340   Ветка препроцессора — #else
341     Возвращает float4x4( float4(1, 0, 0, 0), float4(0, 1, 0, 0), float4(0, 0, 1, 0), float4(0, 0, 0, 1) )
```

<a id="sym-925017"></a>

## FNaniteTraversalClusterCullCallback::Init

Shaders/Private/Nanite/NaniteClusterCulling.usf, строка 369 · function

```
void FNaniteTraversalClusterCullCallback::Init(uint InChildIndex,uint InLocalNodeIndex,uint GroupNodeFetchIndex)
```

AST · строки 369–383

```
371 Записывает в ChildIndex значение InChildIndex
372 Записывает в LocalNodeIndex значение InLocalNodeIndex
374 Объявляет — const uint4 NodeData = GetGroupNodeData(GroupNodeFetchIndex);
376 Записывает в CandidateNode значение UnpackCandidateNode(NodeData, bIsPostPass)
378 Записывает в NaniteView значение GetNaniteView(CandidateNode.ViewId)
380 Записывает в InstanceData значение GetInstanceSceneDataUnchecked(CandidateNode.InstanceId)
382 Записывает в AssemblyTransformIndex значение CandidateNode.AssemblyTransformIndex
```

<a id="sym-925018"></a>

## FNaniteTraversalClusterCullCallback::GetHierarchyNodeOffset

Shaders/Private/Nanite/NaniteClusterCulling.usf, строка 385 · function

```
uint FNaniteTraversalClusterCullCallback::GetHierarchyNodeOffset()
```

AST · строки 385–388

```
387 Возвращает ::GetHierarchyNodeOffset(InstanceData.NaniteHierarchyOffset, CandidateNode.NodeIndex)
```

<a id="sym-925019"></a>

## FNaniteTraversalClusterCullCallback::ShouldVisitChild

Shaders/Private/Nanite/NaniteClusterCulling.usf, строка 390 · function

```
bool FNaniteTraversalClusterCullCallback::ShouldVisitChild(FHierarchyNodeSlice HierarchyNodeSlice,bool bInVisible)
```

AST с фрагментами · строки 390–567

```
392 Записывает в bVisible значение bInVisible
394 Ветка препроцессора — #if CULLING_PASS == CULLING_PASS_OCCLUSION_POST
395   Если ((CandidateNode.EnabledBitmask & (1u << ChildIndex)) == 0u)
397     Записывает в bVisible значение false
401 Записывает в StreamingPriority значение 0.0f
403 Объявляет — bool bOccluded = false;
405 Объявляет — float4x4 AssemblyTransform = (float4x4)0;
406 Объявляет — float4x4 UnskinnedAssemblyTransform = (float4x4)0;
408 Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveData(InstanceData.PrimitiveId);
409 Объявляет — bool bWriteAssemblyTransform = false;
410 Объявляет — bool bHasAssemblyTransform = IsValidAssemblyTransformIndex(AssemblyTransformIndex);
412 Объявляет — const FInstanceViewData InstanceViewData = GetInstanceViewData(InstanceData.InstanceId, NaniteView.SceneRendererPrimaryViewId);
413 Объявляет — const bool bSkinned = (PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_SKINNED_MESH) != 0;
414 Объявляет — const bool bActiveSkinning = bSkinned && InstanceViewData.bIsDeforming;
416 Вложенное определение — BRANCH
```

<a id="sym-925020"></a>

## FNaniteTraversalClusterCullCallback::OnPreProcessNodeBatch

Shaders/Private/Nanite/NaniteClusterCulling.usf, строка 569 · function

```
void FNaniteTraversalClusterCullCallback::OnPreProcessNodeBatch(uint GroupIndex)
```

AST · строки 569–577

```
571 Ветка препроцессора — #if CULLING_PASS == CULLING_PASS_OCCLUSION_MAIN
572   Если (GroupIndex < NANITE_MAX_BVH_NODES_PER_GROUP)
574     Записывает в GroupOccludedBitmask[GroupIndex] значение 0u
```

<a id="sym-925021"></a>

## FNaniteTraversalClusterCullCallback::OnPostNodeVisit

Shaders/Private/Nanite/NaniteClusterCulling.usf, строка 579 · function

```
void FNaniteTraversalClusterCullCallback::OnPostNodeVisit(FHierarchyNodeSlice HierarchyNodeSlice)
```

AST · строки 579–607

```
581 Если (bVisible && HierarchyNodeSlice.bLeaf)
583   Вызывает RequestPageRange(OutStreamingRequests, InstanceData.NaniteRuntimeResourceID, HierarchyNodeSlice.ResourcePageRangeKey, NaniteView.StreamingPriorityCategory, StreamingPriority)
586 Ветка препроцессора — #if CULLING_PASS == CULLING_PASS_OCCLUSION_MAIN
587   Если (ChildIndex == 0 && GroupOccludedBitmask[LocalNodeIndex])
589     Объявляет — uint OccludedNodesOffset;
590     Вызывает WaveInterlockedAddScalar_(QueueState[0].PassState[1].NodeWriteOffset, 1, OccludedNodesOffset)
591     Вызывает WaveInterlockedAddScalar(QueueState[0].PassState[1].NodeCount, 1)
593     Если (OccludedNodesOffset < MaxNodes)
595       Объявляет — FCandidateNode Node;
596       Записывает в Node.Flags значение CandidateNode.Flags & ~NANITE_CULLING_FLAG_TEST_LOD
597       Записывает в Node.ViewId значение CandidateNode.ViewId
598       Записывает в Node.InstanceId значение CandidateNode.InstanceId
599       Записывает в Node.NodeIndex значение CandidateNode.NodeIndex
600       Записывает в Node.EnabledBitmask значение GroupOccludedBitmask[LocalNodeIndex]
601       Записывает в Node.AssemblyTransformIndex значение AssemblyTransformIndex
603       Вызывает OPTIONAL_COHERENT(StoreCandidateNodeData)(CandidateNodes, OccludedNodesOffset, PackCandidateNode(Node), true)
```

<a id="sym-925022"></a>

## FNaniteTraversalClusterCullCallback::StoreChildNode

Shaders/Private/Nanite/NaniteClusterCulling.usf, строка 609 · function

```
void FNaniteTraversalClusterCullCallback::StoreChildNode(uint StoreIndex,FHierarchyNodeSlice HierarchyNodeSlice)
```

AST · строки 609–620

```
611 Объявляет — FCandidateNode Node;
612 Записывает в Node.Flags значение CandidateNode.Flags | NANITE_CULLING_FLAG_TEST_LOD
613 Записывает в Node.ViewId значение CandidateNode.ViewId
614 Записывает в Node.InstanceId значение CandidateNode.InstanceId
615 Записывает в Node.NodeIndex значение HierarchyNodeSlice.ChildStartReference
616 Записывает в Node.EnabledBitmask значение NANITE_BVH_NODE_ENABLE_MASK
617 Записывает в Node.AssemblyTransformIndex значение AssemblyTransformIndex
619 Вызывает OPTIONAL_COHERENT(StoreCandidateNodeData)(CandidateNodes, StoreIndex, PackCandidateNode(Node), bIsPostPass)
```

<a id="sym-925023"></a>

## FNaniteTraversalClusterCullCallback::StoreCluster

Shaders/Private/Nanite/NaniteClusterCulling.usf, строка 622 · function

```
void FNaniteTraversalClusterCullCallback::StoreCluster(uint StoreIndex,FHierarchyNodeSlice HierarchyNodeSlice,uint ClusterIndex)
```

AST · строки 622–636

```
624 Записывает в StoreIndex значение bIsPostPass ? (MaxCandidateClusters - 1 - StoreIndex) : StoreIndex
626 Объявляет — FVisibleCluster CandidateCluster;
627 Записывает в CandidateCluster.Flags значение CandidateNode.Flags | NANITE_CULLING_FLAG_TEST_LOD
628 Записывает в CandidateCluster.ViewId значение CandidateNode.ViewId
629 Записывает в CandidateCluster.InstanceId значение CandidateNode.InstanceId
630 Записывает в CandidateCluster.PageIndex значение HierarchyNodeSlice.ChildStartReference >> NANITE_MAX_CLUSTERS_PER_PAGE_BITS
631 Записывает в CandidateCluster.ClusterIndex значение ClusterIndex
632 Записывает в CandidateCluster.AssemblyTransformIndex значение AssemblyTransformIndex
633 Записывает в CandidateCluster.DepthBucket значение 0
635 Вызывает OPTIONAL_COHERENT(StoreVisibleCluster)(CandidateClusters, StoreIndex, CandidateCluster, false)
```

<a id="sym-925024"></a>

## FNaniteTraversalClusterCullCallback::LoadPackedCluster

Shaders/Private/Nanite/NaniteClusterCulling.usf, строка 638 · function

```
uint4 FNaniteTraversalClusterCullCallback::LoadPackedCluster(uint CandidateIndex)
```

AST · строки 638–643

```
640 Объявляет — const uint LoadIndex = bIsPostPass ? (MaxCandidateClusters - 1 - CandidateIndex) : CandidateIndex;
642 Возвращает OPTIONAL_COHERENT(LoadVisibleClusterData)(CandidateClusters, LoadIndex, false)
```

<a id="sym-925025"></a>

## FNaniteTraversalClusterCullCallback::IsNodeDataReady

Shaders/Private/Nanite/NaniteClusterCulling.usf, строка 645 · function

```
bool FNaniteTraversalClusterCullCallback::IsNodeDataReady(uint4 RawData)
```

Возвращает результат all с аргументами RawData != 0xFFFFFFFFu. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 645–648

```
647 Возвращает all(RawData != 0xFFFFFFFFu)
```

<a id="sym-925026"></a>

## FNaniteTraversalClusterCullCallback::LoadCandidateNodeDataToGroup

Shaders/Private/Nanite/NaniteClusterCulling.usf, строка 650 · function

```
bool FNaniteTraversalClusterCullCallback::LoadCandidateNodeDataToGroup(uint NodeIndex,uint GroupIndex,bool bCheckIfReady=true)
```

AST · строки 650–661

```
652 Объявляет — uint4 NodeData = OPTIONAL_COHERENT(LoadCandidateNodeData)(CandidateNodes, NodeIndex, bIsPostPass);
654 Объявляет — bool bNodeReady = IsNodeDataReady(NodeData);
655 Если (!bCheckIfReady || bNodeReady)
657   Вызывает SetGroupNodeData(GroupIndex, NodeData)
660 Возвращает bNodeReady
```

<a id="sym-925027"></a>

## FNaniteTraversalClusterCullCallback::ClearCandidateNodeData

Shaders/Private/Nanite/NaniteClusterCulling.usf, строка 663 · function

```
void FNaniteTraversalClusterCullCallback::ClearCandidateNodeData(uint NodeIndex)
```

AST · строки 663–666

```
665 Вызывает ::OPTIONAL_COHERENT(StoreCandidateNodeData)(CandidateNodes, NodeIndex, 0xFFFFFFFFu, bIsPostPass)
```

<a id="sym-925028"></a>

## FNaniteTraversalClusterCullCallback::AddToClusterBatch

Shaders/Private/Nanite/NaniteClusterCulling.usf, строка 669 · function

```
void FNaniteTraversalClusterCullCallback::AddToClusterBatch(uint BatchIndex,uint Num)
```

AST · строки 669–673

```
671 Вызывает checkSlow(BatchIndex < GetMaxClusterBatches())
672 Вызывает ClusterBatches.InterlockedAdd(GetClusterBatchesOffset(bIsPostPass) + BatchIndex * 4, Num)
```

<a id="sym-925029"></a>

## FNaniteTraversalClusterCullCallback::ClearClusterBatch

Shaders/Private/Nanite/NaniteClusterCulling.usf, строка 675 · function

```
void FNaniteTraversalClusterCullCallback::ClearClusterBatch(uint BatchIndex)
```

AST · строки 675–679

```
677 Вызывает checkSlow(BatchIndex < GetMaxClusterBatches())
678 Вызывает ClusterBatches.Store(GetClusterBatchesOffset(bIsPostPass) + BatchIndex * 4, 0)
```

<a id="sym-925030"></a>

## FNaniteTraversalClusterCullCallback::LoadClusterBatch

Shaders/Private/Nanite/NaniteClusterCulling.usf, строка 681 · function

```
uint FNaniteTraversalClusterCullCallback::LoadClusterBatch(uint BatchIndex)
```

AST · строки 681–685

```
683 Вызывает checkSlow(BatchIndex < GetMaxClusterBatches())
684 Возвращает ClusterBatches.Load(GetClusterBatchesOffset(bIsPostPass) + BatchIndex * 4)
```

<a id="sym-925031"></a>

## FNaniteTraversalClusterCullCallback::EmitVisibleCluster

Shaders/Private/Nanite/NaniteClusterCulling.usf, строка 688 · function

```
void FNaniteTraversalClusterCullCallback::EmitVisibleCluster(bool bUseHWRaster,uint2 TotalPrevDrawClusters,uint HWClusterCounterIndex,FVisibleCluster VisibleCluster)
```

AST · строки 688–720

```
690 Если (bUseHWRaster)
692   Объявляет — uint ClusterOffsetHW = 0;
693   Вызывает WaveInterlockedAddScalar_(VisibleClustersArgsSWHW[HWClusterCounterIndex], 1, ClusterOffsetHW)
695   Объявляет — uint VisibleClusterOffsetHW = ClusterOffsetHW;
696   Обновляет VisibleClusterOffsetHW операцией += с TotalPrevDrawClusters.y
697   Ветка препроцессора — #if CULLING_PASS == CULLING_PASS_OCCLUSION_POST
698     Обновляет VisibleClusterOffsetHW операцией += с OffsetClustersArgsSWHW[HWClusterCounterIndex]
700   Если (VisibleClusterOffsetHW < MaxVisibleClusters)
702     Вызывает StoreVisibleCluster(OutVisibleClustersSWHW, (MaxVisibleClusters - 1) - VisibleClusterOffsetHW, VisibleCluster, VIRTUAL_TEXTURE_TARGET)
705 Иначе
707   Объявляет — uint ClusterOffsetSW = 0;
708   Вызывает WaveInterlockedAddScalar_(VisibleClustersArgsSWHW[0], 1, ClusterOffsetSW)
710   Объявляет — uint VisibleClusterOffsetSW = ClusterOffsetSW;
711   Обновляет VisibleClusterOffsetSW операцией += с TotalPrevDrawClusters.x
712   Ветка препроцессора — #if CULLING_PASS == CULLING_PASS_OCCLUSION_POST
713     Обновляет VisibleClusterOffsetSW операцией += с OffsetClustersArgsSWHW[0]
715   Если (VisibleClusterOffsetSW < MaxVisibleClusters)
717     Вызывает StoreVisibleCluster(OutVisibleClustersSWHW, VisibleClusterOffsetSW, VisibleCluster, VIRTUAL_TEXTURE_TARGET)
```

<a id="sym-925032"></a>

## FNaniteTraversalClusterCullCallback::ProcessCluster

Shaders/Private/Nanite/NaniteClusterCulling.usf, строка 722 · function

```
void FNaniteTraversalClusterCullCallback::ProcessCluster(uint4 PackedCluster)
```

AST с фрагментами · строки 722–965

```
724 Объявляет — FVisibleCluster VisibleCluster = UnpackVisibleCluster(PackedCluster, false);
725 Объявляет — FInstanceSceneData InstanceData = GetInstanceSceneDataUnchecked(VisibleCluster.InstanceId);
726 Объявляет — FNaniteView NaniteView = GetNaniteView(VisibleCluster.ViewId);
727 Объявляет — FCluster Cluster = GetCluster(VisibleCluster.PageIndex, VisibleCluster.ClusterIndex);
728 Объявляет — FInstanceDynamicData DynamicData = CalculateInstanceDynamicData(NaniteView, InstanceData, true);
729 Объявляет — FInstanceViewData InstanceViewData = GetInstanceViewData(InstanceData.InstanceId, NaniteView.SceneRendererPrimaryViewId);
730 Объявляет — const uint HWClusterCounterIndex = GetHWClusterCounterIndex(RenderFlags);
731 Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveData(InstanceData.PrimitiveId);
732 Объявляет — FNodeCullingBounds ClusterBounds = InitNodeCullingBounds(InstanceData, Cluster);
733 Объявляет — const bool bIsAssemblyPartCluster = IsAssemblyPartCluster(VisibleCluster);
734 Объявляет — const bool bActiveSkinning = Cluster.bSkinning && InstanceViewData.bIsDeforming;
736 Если (bIsAssemblyPartCluster)
738   Объявляет — const float4x4 AssemblyTransform = LoadAssemblyTransform(VisibleCluster.AssemblyTransformIndex);
739   Вложенное определение — BRANCH
745   Операция — else { ClusterBounds = TransformNodeCullingBounds(ClusterBounds, AssemblyTransform, AssemblyTransform)
```

<a id="sym-925033"></a>

## CalculateSafeRasterizerArgs

Shaders/Private/Nanite/NaniteClusterCulling.usf, строка 989 · function

```
[numthreads (1,1,1)]void CalculateSafeRasterizerArgs()
```

AST с фрагментами · строки 989–1035

```
991 Объявляет — int ClusterOffsetSW = 0;
992 Объявляет — int ClusterOffsetHW = 0;
994 Объявляет — BRANCH if ((RenderFlags & NANITE_RENDER_FLAG_HAS_PREV_DRAW_DATA) != 0u)
997 Объявляет — const uint2 TotalPrevDrawClusters = InTotalPrevDrawClusters[0];
998 Записывает в ClusterOffsetSW значение TotalPrevDrawClusters.x
999 Записывает в ClusterOffsetHW значение TotalPrevDrawClusters.y
1002 Объявляет — const uint HWClusterCounterIndex = GetHWClusterCounterIndex(RenderFlags);
1004 Ветка препроцессора — #if IS_POST_PASS
1005   Обновляет ClusterOffsetSW операцией += с OffsetClustersArgsSWHW[0]
1006   Обновляет ClusterOffsetHW операцией += с OffsetClustersArgsSWHW[HWClusterCounterIndex]
1009 Объявляет — int NumClustersSW = InRasterizerArgsSWHW[0];
1010 Объявляет — int NumClustersHW = InRasterizerArgsSWHW[HWClusterCounterIndex];
1012 Объявляет — const int TotalClustersSW = ClusterOffsetSW + NumClustersSW;
1013 Объявляет — const int TotalClustersHW = ClusterOffsetHW + NumClustersHW;
1015 Если (TotalClustersSW + TotalClustersHW > (int)MaxVisibleClusters)
1022   Объявляет — const int MaxClustersSW = max((int)MaxVisibleClusters - ClusterOffsetSW - TotalClustersHW, 0);
1023   Объявляет — const int MaxClustersHW = max((int)MaxVisibleClusters - ClusterOffsetHW - TotalClustersSW, 0);
1025   Записывает в NumClustersSW значение min(NumClustersSW, MaxClustersSW)
1026   Записывает в NumClustersHW значение min(NumClustersHW, MaxClustersHW)
1029 Объявляет — const uint ArgsOffset = 0u;
1030 Вызывает WriteDispatchArgsSWHW(OutSafeRasterizerArgsSWHW, ArgsOffset, NumClustersSW, NumClustersHW)
1031 Записывает в OutClusterCountSWHW[0] значение uint2(NumClustersSW, NumClustersHW)
1032 Записывает в OutClusterClassifyArgs[0] значение ((NumClustersSW + NumClustersHW) + 63u) / 64u
1033 Записывает в OutClusterClassifyArgs[1] значение 1
1034 Записывает в OutClusterClassifyArgs[2] значение 1
```

<a id="sym-925034"></a>

## InitArgs

Shaders/Private/Nanite/NaniteClusterCulling.usf, строка 1045 · function

```
[numthreads (1,1,1)]void InitArgs()
```

AST · строки 1045–1083

```
1047 Объявляет — const uint HWClusterCounterIndex = GetHWClusterCounterIndex(RenderFlags);
1049 Объявляет — uint2 DrawnClusterCounts = 0;
1051 Записывает в OutQueueState[0].TotalClusters значение 0
1052 Записывает в OutQueueState[0].AssemblyTransformsWriteOffset значение 0
1053 Цикл — for (uint i = 0; i < 2; i++)
1055   Записывает в OutQueueState[0].PassState[i].ClusterBatchReadOffset значение 0
1056   Записывает в OutQueueState[0].PassState[i].ClusterWriteOffset значение 0
1057   Записывает в OutQueueState[0].PassState[i].NodeReadOffset значение 0
1058   Записывает в OutQueueState[0].PassState[i].NodeWriteOffset значение 0
1059   Записывает в OutQueueState[0].PassState[i].NodeCount значение 0
1062 Обновляет DrawnClusterCounts операцией += с uint2(InOutMainPassRasterizeArgsSWHW[0], InOutMainPassRasterizeArgsSWHW[HWClusterCounterIndex])
1064 Объявляет — const uint ArgsOffset = 0u;
1065 Вызывает WriteRasterizerArgsSWHW(InOutMainPassRasterizeArgsSWHW, ArgsOffset, 0, 0)
1067 Ветка препроцессора — #if OCCLUSION_CULLING
1068   Записывает в OutOccludedInstancesArgs[0] значение 0
1069   Записывает в OutOccludedInstancesArgs[1] значение 1
1070   Записывает в OutOccludedInstancesArgs[2] значение 1
1071   Записывает в OutOccludedInstancesArgs[3] значение 0
1073   Обновляет DrawnClusterCounts операцией += с uint2(InOutPostPassRasterizeArgsSWHW[0], InOutPostPassRasterizeArgsSWHW[HWClusterCounterIndex])
1075   Вызывает WriteRasterizerArgsSWHW(InOutPostPassRasterizeArgsSWHW, ArgsOffset, 0, 0)
1078 Ветка препроцессора — #if DRAW_PASS_INDEX == 1
1079   Записывает в InOutTotalPrevDrawClusters[ 0 ] значение DrawnClusterCounts
1080   Ветка препроцессора — #elif DRAW_PASS_INDEX == 2
1081     Обновляет InOutTotalPrevDrawClusters[ 0 ] операцией += с DrawnClusterCounts
```

<a id="sym-925035"></a>

## InitClusterCullArgs

Shaders/Private/Nanite/NaniteClusterCulling.usf, строка 1090 · function

```
[numthreads (1,1,1)]void InitClusterCullArgs()
```

AST · строки 1090–1096

```
1092 Объявляет — const uint NumCandidateClusters = min(OutQueueState[0].PassState[InitIsPostPass].ClusterWriteOffset, MaxCandidateClusters);
1093 Записывает в OutClusterCullArgs[0] значение (NumCandidateClusters + NANITE_PERSISTENT_CLUSTER_CULLING_GROUP_SIZE - 1) / NANITE_PERSISTENT_CLUSTER_CULLING_GROUP_SIZE
1094 Записывает в OutClusterCullArgs[1] значение 1
1095 Записывает в OutClusterCullArgs[2] значение 1
```

<a id="sym-925036"></a>

## FeedbackStatus

Shaders/Private/Nanite/NaniteClusterCulling.usf, строка 1138 · function

```
[numthreads (1,1,1)]void FeedbackStatus()
```

AST · строки 1138–1151

```
1140 Объявляет — const uint HWClusterCounterIndex = GetHWClusterCounterIndex(RenderFlags);
1142 Объявляет — const uint PeakNodes = max(OutQueueState[0].PassState[0].NodeWriteOffset, OutQueueState[0].PassState[1].NodeWriteOffset);
1143 Объявляет — const uint PeakCandidateClusters = max(OutQueueState[0].PassState[0].ClusterWriteOffset, OutQueueState[0].PassState[1].ClusterWriteOffset);
1144 Объявляет — const uint PeakVisibleClusters = max( InMainRasterizerArgsSWHW[0] + InMainRasterizerArgsSWHW[HWClusterCounterIndex], InPostRasterizerArgsSWHW[0] + InPostRasterizerArgsSWHW[HWClusterCounterIndex]);
1147 Объявляет — FGPUMessageWriter Mw = GPUMessageBegin(StatusMessageId, 3U);
1148 Вызывает GPUMessageWriteItem(Mw, PeakNodes)
1149 Вызывает GPUMessageWriteItem(Mw, PeakCandidateClusters)
1150 Вызывает GPUMessageWriteItem(Mw, PeakVisibleClusters)
```

<a id="sym-925037"></a>

## PackCandidateClusterRT

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 52 · function

```
uint4 PackCandidateClusterRT(uint ClusterIdx,FCandidateCluster CandidateCluster)
```

AST · строки 52–61

```
54 Объявляет — uint4 RawData = 0;
55 Объявляет — uint BitPos = 0;
56 Вызывает WriteBits(RawData, BitPos, CandidateCluster.PageIndex, NANITE_MAX_GPU_PAGES_BITS)
57 Вызывает WriteBits(RawData, BitPos, CandidateCluster.ClusterIndex, NANITE_MAX_CLUSTERS_PER_PAGE_BITS)
58 Вызывает WriteBits(RawData, BitPos, CandidateCluster.RequestIndex, 20)
59 Вызывает WriteBits(RawData, BitPos, CandidateCluster.AssemblyTransformIndex, NANITE_ASSEMBLY_TRANSFORM_INDEX_BITS)
60 Возвращает RawData
```

<a id="sym-925038"></a>

## UnpackCandidateClusterRT

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 63 · function

```
FCandidateCluster UnpackCandidateClusterRT(uint4 RawData)
```

AST · строки 63–74

```
65 Объявляет — uint BitPos = 0;
67 Объявляет — FCandidateCluster CandidateCluster;
68 Записывает в CandidateCluster.PageIndex значение ReadBits(RawData, BitPos, NANITE_MAX_GPU_PAGES_BITS)
69 Записывает в CandidateCluster.ClusterIndex значение ReadBits(RawData, BitPos, NANITE_MAX_CLUSTERS_PER_PAGE_BITS)
70 Записывает в CandidateCluster.RequestIndex значение ReadBits(RawData, BitPos, 20)
71 Записывает в CandidateCluster.AssemblyTransformIndex значение ReadBits(RawData, BitPos, NANITE_ASSEMBLY_TRANSFORM_INDEX_BITS)
73 Возвращает CandidateCluster
```

<a id="sym-925039"></a>

## PackCandidateNodeRT

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 83 · function

```
uint4 PackCandidateNodeRT(FCandidateNodeRT Node)
```

AST · строки 83–96

```
87 Объявляет — uint4 RawData = 0;
88 Записывает в RawData.x значение Node.NodeIndex
89 Записывает в RawData.y значение Node.RequestIndex
90 Записывает в RawData.z значение Node.AssemblyTransformIndex
91 Записывает в RawData.w значение 0
93 Вызывает checkSlow(RawData.x != 0xFFFFFFFFu && RawData.y != 0xFFFFFFFFu && RawData.z != 0xFFFFFFFFu)
95 Возвращает RawData
```

<a id="sym-925040"></a>

## UnpackCandidateNodeRT

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 98 · function

```
FCandidateNodeRT UnpackCandidateNodeRT(uint4 RawData)
```

AST · строки 98–106

```
100 Объявляет — FCandidateNodeRT Node;
101 Записывает в Node.NodeIndex значение RawData.x
102 Записывает в Node.RequestIndex значение RawData.y
103 Записывает в Node.AssemblyTransformIndex значение RawData.z
105 Возвращает Node
```

<a id="sym-925041"></a>

## GetCandidateNodeSizeRT

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 108 · function

```
uint GetCandidateNodeSizeRT()
```

AST · строки 108–108

```
108 Возвращает 12u
```

<a id="sym-925042"></a>

## GetCandidateClusterSizeRT

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 109 · function

```
uint GetCandidateClusterSizeRT()
```

AST · строки 109–109

```
109 Возвращает 12u
```

<a id="sym-925043"></a>

## LoadCandidateClusterRT

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 111 · function

```
FCandidateCluster LoadCandidateClusterRT(ByteAddressBuffer CandidateClusters,uint ClusterIndex)
```

AST · строки 111–115

```
113 Объявляет — uint4 RawData = uint4(CandidateClusters.Load3(ClusterIndex * GetCandidateClusterSizeRT()), 0u);
114 Возвращает UnpackCandidateClusterRT(RawData)
```

<a id="sym-925044"></a>

## StorePackedCandidateClusterRT

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 117 · function

```
void StorePackedCandidateClusterRT(RWByteAddressBuffer CandidateClusters,uint ClusterIndex,uint4 PackedCluster)
```

AST · строки 117–120

```
119 Вызывает CandidateClusters.Store3(ClusterIndex * GetCandidateClusterSizeRT(), PackedCluster.xyz)
```

<a id="sym-925045"></a>

## StoreCandidateClusterNoCheckRT

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 122 · function

```
void StoreCandidateClusterNoCheckRT(RWByteAddressBuffer CandidateClusters,uint ClusterIndex,FCandidateCluster CandidateCluster)
```

AST · строки 122–126

```
124 Объявляет — uint4 RawData = PackCandidateClusterRT(ClusterIndex, CandidateCluster);
125 Вызывает CandidateClusters.Store3(ClusterIndex * GetCandidateClusterSizeRT(), RawData.xyz)
```

<a id="sym-925046"></a>

## StoreCandidateClusterRT

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 128 · function

```
void StoreCandidateClusterRT(RWByteAddressBuffer CandidateClusters,uint ClusterIndex,FCandidateCluster CandidateCluster)
```

AST · строки 128–132

```
130 Вызывает checkSlow(ClusterIndex < MaxCandidateClusters)
131 Вызывает StoreCandidateClusterNoCheckRT(CandidateClusters, ClusterIndex, CandidateCluster)
```

<a id="sym-925047"></a>

## LoadCandidateNodeDataRT

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 134 · function

```
uint4 LoadCandidateNodeDataRT(RWByteAddressBuffer InNodes,uint NodeIndex)
```

AST · строки 134–138

```
136 Вызывает checkSlow(NodeIndex < MaxNodes)
137 Возвращает uint4(InNodes.Load2(NodeIndex * GetCandidateNodeSizeRT()), 0, 0)
```

<a id="sym-925048"></a>

## StoreCandidateNodeDataRT

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 140 · function

```
void StoreCandidateNodeDataRT(RWByteAddressBuffer InNodes,uint NodeIndex,uint4 RawData)
```

AST · строки 140–144

```
142 Вызывает checkSlow(NodeIndex < MaxNodes)
143 Вызывает InNodes.Store2(NodeIndex * GetCandidateNodeSizeRT(), RawData.xy)
```

<a id="sym-925049"></a>

## StoreCandidateNodeRT

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 146 · function

```
void StoreCandidateNodeRT(RWByteAddressBuffer InNodes,uint NodeIndex,FCandidateNodeRT Node)
```

AST · строки 146–150

```
148 Вызывает checkSlow(NodeIndex < MaxNodes)
149 Вызывает StoreCandidateNodeDataRT(InNodes, NodeIndex, PackCandidateNodeRT(Node))
```

<a id="sym-925050"></a>

## ClearCandidateNodeRT

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 152 · function

```
void ClearCandidateNodeRT(RWByteAddressBuffer InNodes,uint NodeIndex)
```

AST · строки 152–156

```
154 Вызывает checkSlow(NodeIndex < MaxNodes)
155 Вызывает StoreCandidateNodeDataRT(InNodes, NodeIndex, 0xFFFFFFFFu)
```

<a id="sym-925051"></a>

## FTraversalCallback::Init

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 180 · function

```
void FTraversalCallback::Init(uint InChildIndex,uint InLocalNodeIndex,uint GroupNodeFetchIndex)
```

AST · строки 180–189

```
182 Объявляет — const uint4 NodeData = GetGroupNodeData(GroupNodeFetchIndex);
184 Записывает в CandidateNode значение UnpackCandidateNodeRT(NodeData)
186 Записывает в RequestData значение CutRequests[CandidateNode.RequestIndex]
188 Записывает в AssemblyTransformIndex значение CandidateNode.AssemblyTransformIndex
```

<a id="sym-925052"></a>

## FTraversalCallback::GetHierarchyNodeOffset

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 191 · function

```
uint FTraversalCallback::GetHierarchyNodeOffset()
```

AST · строки 191–194

```
193 Возвращает ::GetHierarchyNodeOffset(RequestData.HierarchyOffset, CandidateNode.NodeIndex)
```

<a id="sym-925053"></a>

## FTraversalCallback::ShouldVisitChild

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 196 · function

```
bool FTraversalCallback::ShouldVisitChild(FHierarchyNodeSlice HierarchyNodeSlice,bool bInVisible)
```

AST с фрагментами · строки 196–228

```
198 Объявляет — bool bShouldVisitChild = bInVisible;
200 Вложенное определение — BRANCH
214 Вложенное определение — BRANCH
227 Возвращает bShouldVisitChild
```

<a id="sym-925054"></a>

## FTraversalCallback::OnPreProcessNodeBatch

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 230 · function

```
void FTraversalCallback::OnPreProcessNodeBatch(uint GroupIndex)
```

AST · строки 230–233

```
231 Пустое тело функции.
```

<a id="sym-925055"></a>

## FTraversalCallback::OnPostNodeVisit

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 235 · function

```
void FTraversalCallback::OnPostNodeVisit(FHierarchyNodeSlice HierarchyNodeSlice)
```

AST · строки 235–238

```
236 Пустое тело функции.
```

<a id="sym-925056"></a>

## FTraversalCallback::StoreChildNode

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 240 · function

```
void FTraversalCallback::StoreChildNode(uint StoreIndex,FHierarchyNodeSlice HierarchyNodeSlice)
```

AST · строки 240–248

```
242 Объявляет — FCandidateNodeRT Node;
243 Записывает в Node.NodeIndex значение HierarchyNodeSlice.ChildStartReference
244 Записывает в Node.RequestIndex значение CandidateNode.RequestIndex
245 Записывает в Node.AssemblyTransformIndex значение AssemblyTransformIndex
247 Вызывает StoreCandidateNodeRT(Nodes, StoreIndex, Node)
```

<a id="sym-925057"></a>

## FTraversalCallback::StoreCluster

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 250 · function

```
void FTraversalCallback::StoreCluster(uint StoreIndex,FHierarchyNodeSlice HierarchyNodeSlice,uint ClusterIndex)
```

AST · строки 250–259

```
252 Объявляет — FCandidateCluster CandidateCluster;
253 Записывает в CandidateCluster.RequestIndex значение CandidateNode.RequestIndex
254 Записывает в CandidateCluster.PageIndex значение HierarchyNodeSlice.ChildStartReference >> NANITE_MAX_CLUSTERS_PER_PAGE_BITS
255 Записывает в CandidateCluster.ClusterIndex значение ClusterIndex
256 Записывает в CandidateCluster.AssemblyTransformIndex значение AssemblyTransformIndex
258 Вызывает StoreCandidateClusterNoCheckRT(CandidateClusters, StoreIndex, CandidateCluster)
```

<a id="sym-925058"></a>

## FTraversalCallback::LoadPackedCluster

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 261 · function

```
uint4 FTraversalCallback::LoadPackedCluster(uint CandidateIndex)
```

AST · строки 261–265

```
263 Вызывает checkSlow(CandidateIndex < MaxCandidateClusters)
264 Возвращает uint4(CandidateClusters.Load3(CandidateIndex * GetCandidateClusterSizeRT()), 0u)
```

<a id="sym-925059"></a>

## FTraversalCallback::IsNodeDataReady

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 267 · function

```
bool FTraversalCallback::IsNodeDataReady(uint4 RawData)
```

AST · строки 267–270

```
269 Возвращает RawData.x != 0xFFFFFFFFu && RawData.y != 0xFFFFFFFFu && RawData.z != 0xFFFFFFFFu
```

<a id="sym-925060"></a>

## FTraversalCallback::LoadCandidateNodeDataToGroup

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 272 · function

```
bool FTraversalCallback::LoadCandidateNodeDataToGroup(uint NodeIndex,uint GroupIndex,bool bCheckIfReady=true)
```

AST · строки 272–283

```
274 Объявляет — uint4 NodeData = LoadCandidateNodeDataRT(Nodes, NodeIndex);
276 Объявляет — bool bNodeReady = IsNodeDataReady(NodeData);
277 Если (!bCheckIfReady || bNodeReady)
279   Вызывает SetGroupNodeData(GroupIndex, NodeData)
282 Возвращает bNodeReady
```

<a id="sym-925061"></a>

## FTraversalCallback::ClearCandidateNodeData

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 285 · function

```
void FTraversalCallback::ClearCandidateNodeData(uint NodeIndex)
```

Передаёт управление ClearCandidateNodeRT с аргументами Nodes, NodeIndex. Сам вызов записан как отдельная инструкция.

AST · строки 285–288

```
287 Вызывает ClearCandidateNodeRT(Nodes, NodeIndex)
```

<a id="sym-925062"></a>

## FTraversalCallback::AddToClusterBatch

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 290 · function

```
void FTraversalCallback::AddToClusterBatch(uint BatchIndex,uint Num)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 290–293

```
292 Вызывает check(false)
```

<a id="sym-925063"></a>

## FTraversalCallback::ClearClusterBatch

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 295 · function

```
void FTraversalCallback::ClearClusterBatch(uint BatchIndex)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 295–298

```
297 Вызывает check(false)
```

<a id="sym-925064"></a>

## FTraversalCallback::LoadClusterBatch

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 300 · function

```
uint FTraversalCallback::LoadClusterBatch(uint BatchIndex)
```

AST · строки 300–304

```
302 Вызывает check(false)
303 Возвращает 0
```

<a id="sym-925065"></a>

## FTraversalCallback::ProcessCluster

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 306 · function

```
void FTraversalCallback::ProcessCluster(uint4 PackedCluster)
```

AST · строки 306–346

```
308 Объявляет — const FCandidateCluster CandidateCluster = UnpackCandidateClusterRT(PackedCluster);
309 Объявляет — const FCluster Cluster = GetCluster(CandidateCluster.PageIndex, CandidateCluster.ClusterIndex);
310 Объявляет — const FGeometryClusterCutRequest RequestData = CutRequests[CandidateCluster.RequestIndex];
312 Объявляет — bool bSmallEnoughToDraw;
313 Если (UseReferenceErrors)
315   Объявляет — const float ReferenceError = asfloat(ReferenceErrors[RequestData.RuntimeResourceID]);
316   Записывает в bSmallEnoughToDraw значение ReferenceError > Cluster.LODError
318 Иначе
320   Записывает в bSmallEnoughToDraw значение MinCutError > Cluster.LODError
323 Объявляет — bool bVisible = bSmallEnoughToDraw || (Cluster.Flags & NANITE_CLUSTER_FLAG_STREAMING_LEAF);
325 Вложенное определение — BRANCH
```

<a id="sym-925066"></a>

## IsBLASCacheHit

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 377 · function

```
bool IsBLASCacheHit(FNaniteRayTracingASCacheEntry CacheEntry,FNaniteRayTracingASCacheMetadata Metadata,float ReferenceError,float RelativeErrorTolerance)
```

AST · строки 377–395

```
383 Если (CacheEntry.ByteSize == 0)
384   Возвращает false
386 Если (Metadata.UpdateSequenceId != CacheEntry.UpdateSequenceId)
387   Возвращает false
389 Объявляет — float CachedError = asfloat(Metadata.Key);
390 Объявляет — float ErrorDiff = abs(ReferenceError - CachedError);
391 Объявляет — float MaxError = max(ReferenceError, CachedError);
393 Объявляет — bool Result = (MaxError < 1e-6f) ? true : (ErrorDiff / MaxError <= RelativeErrorTolerance);
394 Возвращает Result
```

<a id="sym-925067"></a>

## StoreCandidateNodeRT

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 459 · prototype

```
StoreCandidateNodeRT(Nodes,NodeOffset,Node)
```

Вхождение вызова · строки 459–459

```
459 В теле другой функции вызывается StoreCandidateNodeRT(Nodes, NodeOffset, Node). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925068"></a>

## StatsBufferInterlockedInc

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 467 · prototype

```
StatsBufferInterlockedInc(NANITERT_STAT_BLAS_BUILD_COUNT)
```

Вхождение вызова · строки 467–467

```
467 В теле другой функции вызывается StatsBufferInterlockedInc(NANITERT_STAT_BLAS_BUILD_COUNT). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925069"></a>

## StatsBufferInterlockedInc

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 516 · prototype

```
StatsBufferInterlockedInc(NANITERT_STAT_CLAS_BUILD_COUNT)
```

Вхождение вызова · строки 516–516

```
516 В теле другой функции вызывается StatsBufferInterlockedInc(NANITERT_STAT_CLAS_BUILD_COUNT). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925070"></a>

## InterlockedAdd

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 668 · prototype

```
InterlockedAdd(RWAllocator[0],NumRequiredBlocks)
```

Употребления имени в той же области · [строка 464](symbols-0919.md#sym-918531) · [строка 754](symbols-0919.md#sym-918536) · [строка 269](symbols-0920.md#sym-919421) · [строка 20](symbols-0921.md#sym-920023)

Комментарий исходника

```
unable to allocate enough free blocks
```

<a id="sym-925071"></a>

## StatsBufferInterlockedInc

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 837 · prototype

```
StatsBufferInterlockedInc(NANITERT_STAT_BLAS_UNUSED_COUNT)
```

Вхождение вызова · строки 837–837

```
837 В теле другой функции вызывается StatsBufferInterlockedInc(NANITERT_STAT_BLAS_UNUSED_COUNT). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925072"></a>

## StatsBufferInterlockedInc

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 846 · prototype

```
StatsBufferInterlockedInc(NANITERT_STAT_BLAS_CACHED_COUNT)
```

Вхождение вызова · строки 846–846

```
846 В теле другой функции вызывается StatsBufferInterlockedInc(NANITERT_STAT_BLAS_CACHED_COUNT). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925073"></a>

## StatsBufferInterlockedAdd

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 878 · prototype

```
StatsBufferInterlockedAdd(NANITERT_STAT_BLAS_CACHED_SIZE,BLASSize)
```

Вхождение вызова · строки 878–878

```
878 В теле другой функции вызывается StatsBufferInterlockedAdd(NANITERT_STAT_BLAS_CACHED_SIZE, BLASSize). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925074"></a>

## StatsBufferInterlockedAdd

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 883 · prototype

```
StatsBufferInterlockedAdd(NANITERT_STAT_BLAS_STAGING_SIZE,BLASSize)
```

Комментарий исходника

```
Transient BLAS stays in staging buffer at its build address
```

<a id="sym-925075"></a>

## PrintSizeMBAndPercent

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1009 · function

```
void PrintSizeMBAndPercent(inout FShaderPrintContext Context,float SizeBytes,float BufferSizeBytes)
```

AST · строки 1009–1017

```
1011 Объявляет — float Fraction = (BufferSizeBytes > 0.0f) ? saturate(SizeBytes / BufferSizeBytes) : 0.0f;
1012 Объявляет — FFontColor Color = InitFontColor(ColorMapTurbo(Fraction) * 0.8 + 0.2);
1013 Вызывает Print(Context, SizeBytes / (1024.0f * 1024.0f), Color, 6, 2)
1014 Вызывает Print(Context, TEXT(" MB ("))
1015 Вызывает Print(Context, (int)(Fraction * 100.0f), Color, 3)
1016 Вызывает Print(Context, TEXT("%)"))
```

<a id="sym-925076"></a>

## Newline

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1025 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1025–1025

```
1025 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925077"></a>

## Newline

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1028 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1028–1028

```
1028 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925078"></a>

## Newline

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1041 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1041–1041

```
1041 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925079"></a>

## Newline

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1045 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1045–1045

```
1045 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925080"></a>

## Newline

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1059 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1059–1059

```
1059 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925081"></a>

## Print

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1063 · prototype

```
Print(Context,NumCLAS)
```

Вхождение вызова · строки 1063–1063

```
1063 В теле другой функции вызывается Print(Context, NumCLAS). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925082"></a>

## Newline

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1064 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1064–1064

```
1064 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925083"></a>

## Print

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1067 · prototype

```
Print(Context,StatsBuffer[NANITERT_STAT_CLAS_BUILD_COUNT])
```

Вхождение вызова · строки 1067–1067

```
1067 В теле другой функции вызывается Print(Context, StatsBuffer[NANITERT_STAT_CLAS_BUILD_COUNT]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925084"></a>

## Newline

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1068 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1068–1068

```
1068 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925085"></a>

## Newline

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1073 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1073–1073

```
1073 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925086"></a>

## Print

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1082 · prototype

```
Print(Context,BinValue)
```

Вхождение вызова · строки 1082–1082

```
1082 В теле другой функции вызывается Print(Context, BinValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925087"></a>

## Print

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1084 · prototype

```
Print(Context,BinCount)
```

Вхождение вызова · строки 1084–1084

```
1084 В теле другой функции вызывается Print(Context, BinCount). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925088"></a>

## Newline

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1085 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1085–1085

```
1085 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925089"></a>

## Newline

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1091 · prototype

```
Newline(Context)
```

Употребления имени в той же области · [строка 1957](symbols-0921.md#sym-920633) · [строка 241](symbols-0921.md#sym-920777) · [строка 1096](symbols-0921.md#sym-920888) · [строка 1144](symbols-0921.md#sym-920890)

Комментарий исходника

```
---------------------------------------
```

<a id="sym-925090"></a>

## Newline

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1097 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1097–1097

```
1097 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925091"></a>

## PrintSizeMBAndPercent

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1100 · prototype

```
PrintSizeMBAndPercent(Context,float (BLASCachedSize),float (BLASCacheBufferSize))
```

Вхождение вызова · строки 1100–1100

```
1100 В теле другой функции вызывается PrintSizeMBAndPercent(Context, float(BLASCachedSize), float(BLASCacheBufferSize)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925092"></a>

## Newline

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1101 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1101–1101

```
1101 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925093"></a>

## Newline

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1105 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1105–1105

```
1105 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925094"></a>

## PrintSizeMBAndPercent

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1109 · prototype

```
PrintSizeMBAndPercent(Context,float (BLASStagingSize),float (BLASStagingBufferSize))
```

Вхождение вызова · строки 1109–1109

```
1109 В теле другой функции вызывается PrintSizeMBAndPercent(Context, float(BLASStagingSize), float(BLASStagingBufferSize)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925095"></a>

## Newline

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1110 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1110–1110

```
1110 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925096"></a>

## Newline

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1114 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1114–1114

```
1114 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925097"></a>

## Print

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1117 · prototype

```
Print(Context,NumBLAS)
```

Вхождение вызова · строки 1117–1117

```
1117 В теле другой функции вызывается Print(Context, NumBLAS). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925098"></a>

## Newline

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1118 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1118–1118

```
1118 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925099"></a>

## Print

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1121 · prototype

```
Print(Context,StatsBuffer[NANITERT_STAT_BLAS_CACHED_COUNT])
```

Вхождение вызова · строки 1121–1121

```
1121 В теле другой функции вызывается Print(Context, StatsBuffer[NANITERT_STAT_BLAS_CACHED_COUNT]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925100"></a>

## Newline

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1122 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1122–1122

```
1122 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925101"></a>

## Print

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1125 · prototype

```
Print(Context,StatsBuffer[NANITERT_STAT_BLAS_BUILD_COUNT])
```

Вхождение вызова · строки 1125–1125

```
1125 В теле другой функции вызывается Print(Context, StatsBuffer[NANITERT_STAT_BLAS_BUILD_COUNT]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925102"></a>

## Newline

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1126 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1126–1126

```
1126 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925103"></a>

## Print

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1129 · prototype

```
Print(Context,StatsBuffer[NANITERT_STAT_BLAS_UNUSED_COUNT])
```

Вхождение вызова · строки 1129–1129

```
1129 В теле другой функции вызывается Print(Context, StatsBuffer[NANITERT_STAT_BLAS_UNUSED_COUNT]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925104"></a>

## Newline

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1130 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1130–1130

```
1130 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925105"></a>

## Newline

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1135 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1135–1135

```
1135 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925106"></a>

## Print

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1144 · prototype

```
Print(Context,BinValue)
```

Вхождение вызова · строки 1144–1144

```
1144 В теле другой функции вызывается Print(Context, BinValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925107"></a>

## Print

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1146 · prototype

```
Print(Context,BinCount)
```

Вхождение вызова · строки 1146–1146

```
1146 В теле другой функции вызывается Print(Context, BinCount). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925108"></a>

## Newline

Shaders/Private/Nanite/NaniteClusterRayTracing.usf, строка 1147 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1147–1147

```
1147 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925109"></a>

## StatsBufferWrite

Shaders/Private/Nanite/NaniteClusterRayTracingStats.ush, строка 13 · function

```
void StatsBufferWrite(uint Index,uint Value,bool bWriteEnabled=true)
```

AST · строки 13–21

```
15 Ветка препроцессора — #if NANITERT_GENERATE_STATS
16   Если (bWriteEnabled)
18     Записывает в OutStatsBuffer[Index] значение Value
```

<a id="sym-925110"></a>

## StatsBufferInterlockedAdd

Shaders/Private/Nanite/NaniteClusterRayTracingStats.ush, строка 23 · function

```
void StatsBufferInterlockedAdd(uint Index,uint Value,bool bWriteEnabled=true)
```

AST · строки 23–31

```
25 Ветка препроцессора — #if NANITERT_GENERATE_STATS
26   Если (bWriteEnabled)
28     Вызывает InterlockedAdd(OutStatsBuffer[Index], Value)
```

<a id="sym-925111"></a>

## StatsBufferInterlockedInc

Shaders/Private/Nanite/NaniteClusterRayTracingStats.ush, строка 33 · function

```
void StatsBufferInterlockedInc(uint Index,bool bWriteEnabled=true)
```

AST · строки 33–41

```
35 Ветка препроцессора — #if NANITERT_GENERATE_STATS
36   Если (bWriteEnabled)
38     Вызывает WaveInterlockedAddScalar(OutStatsBuffer[Index], 1U)
```

<a id="sym-925112"></a>

## GetCandidateNodeDwords

Shaders/Private/Nanite/NaniteCulling.ush, строка 31 · function

```
uint GetCandidateNodeDwords(bool bPostPass)
```

Возвращает результат NANITE_CANDIDATE_NODE_SIZE_DWORDS с аргументами bPostPass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает NANITE_CANDIDATE_NODE_SIZE_DWORDS(bPostPass)
```

<a id="sym-925113"></a>

## GetVisibleClusterDwords

Shaders/Private/Nanite/NaniteCulling.ush, строка 32 · function

```
uint GetVisibleClusterDwords(bool bHasPageData)
```

AST · строки 32–32

```
32 Возвращает NANITE_CANDIDATE_CLUSTER_SIZE_DWORDS + (bHasPageData ? 1u : 0u)
```

<a id="sym-925114"></a>

## GetCandidateNodesOffset

Shaders/Private/Nanite/NaniteCulling.ush, строка 34 · function

```
uint GetCandidateNodesOffset(bool bPostPass)
```

AST · строки 34–34

```
34 Возвращает bPostPass ? (MaxNodes * GetCandidateNodeDwords(false) * 4u) : 0u
```

<a id="sym-925115"></a>

## GetClusterBatchesOffset

Shaders/Private/Nanite/NaniteCulling.ush, строка 35 · function

```
uint GetClusterBatchesOffset(bool bPostPass)
```

AST · строки 35–35

```
35 Возвращает bPostPass ? (GetMaxClusterBatches() * 4u) : 0u
```

<a id="sym-925116"></a>

## STORE_COMPONENTS_FUNCTION

Shaders/Private/Nanite/NaniteCulling.ush, строка 49 · function

```
STORE_COMPONENTS_FUNCTION(RWCoherentByteAddressBuffer,StoreComponentsCoherent)
```

Границы Ctags · строки 49–84

```
71 Объявляет — uint4 RawData = 0;
72 Записывает в RawData.x значение (Node.InstanceId << NANITE_NUM_CULLING_FLAG_BITS) | Node.Flags
73 Записывает в RawData.y значение (Node.ViewId << NANITE_MAX_NODES_PER_PRIMITIVE_BITS) | Node.NodeIndex
74 Ветка препроцессора — #if NANITE_ASSEMBLY_DATA
75   Записывает в RawData.z значение Node.AssemblyTransformIndex
76   Записывает в RawData.w значение Node.EnabledBitmask
77   Ветка препроцессора — #else
78     Записывает в RawData.z значение Node.EnabledBitmask
81 Вызывает checkSlow(RawData.x != 0xFFFFFFFFu && RawData.y != 0xFFFFFFFFu && RawData.z != 0xFFFFFFFFu && RawData.w != 0xFFFFFFFFu)
83 Возвращает RawData
```

<a id="sym-925117"></a>

## UnpackCandidateNode

Shaders/Private/Nanite/NaniteCulling.ush, строка 86 · function

```
FCandidateNode UnpackCandidateNode(uint4 RawData,bool bHasEnabledMask)
```

AST · строки 86–102

```
88 Объявляет — FCandidateNode Node;
89 Записывает в Node.Flags значение BitFieldExtractU32(RawData.x, NANITE_NUM_CULLING_FLAG_BITS, 0)
90 Записывает в Node.InstanceId значение BitFieldExtractU32(RawData.x, NANITE_MAX_INSTANCES_BITS, NANITE_NUM_CULLING_FLAG_BITS)
91 Записывает в Node.NodeIndex значение BitFieldExtractU32(RawData.y, NANITE_MAX_NODES_PER_PRIMITIVE_BITS, 0)
92 Записывает в Node.ViewId значение BitFieldExtractU32(RawData.y, NANITE_MAX_VIEWS_PER_CULL_RASTERIZE_PASS_BITS, NANITE_MAX_NODES_PER_PRIMITIVE_BITS)
93 Ветка препроцессора — #if NANITE_ASSEMBLY_DATA
94   Записывает в Node.AssemblyTransformIndex значение RawData.z
95   Записывает в Node.EnabledBitmask значение bHasEnabledMask ? RawData.w : 0xFFFFFFFFu
96   Ветка препроцессора — #else
97     Записывает в Node.AssemblyTransformIndex значение NANITE_MAX_ASSEMBLY_TRANSFORMS
98     Записывает в Node.EnabledBitmask значение bHasEnabledMask ? RawData.z : 0xFFFFFFFFu
101 Возвращает Node
```

<a id="sym-925118"></a>

## LoadVisibleClusterDataCoherent

Shaders/Private/Nanite/NaniteCulling.ush, строка 105 · function

```
uint4 LoadVisibleClusterDataCoherent(RWCoherentByteAddressBuffer DataBuffer,uint ClusterIndex,bool bHasPageData)
```

AST · строки 105–109

```
107 Вызывает checkSlow(ClusterIndex < MaxCandidateClusters)
108 Возвращает LoadComponentsCoherent(DataBuffer, GetVisibleClusterDwords(bHasPageData), 0u, ClusterIndex)
```

<a id="sym-925119"></a>

## LoadVisibleClusterData

Shaders/Private/Nanite/NaniteCulling.ush, строка 111 · function

```
uint4 LoadVisibleClusterData(RWByteAddressBuffer DataBuffer,uint ClusterIndex,bool bHasPageData)
```

AST · строки 111–115

```
113 Вызывает checkSlow(ClusterIndex < MaxCandidateClusters)
114 Возвращает LoadComponents(DataBuffer, GetVisibleClusterDwords(bHasPageData), 0u, ClusterIndex)
```

<a id="sym-925120"></a>

## StoreVisibleClusterCoherent

Shaders/Private/Nanite/NaniteCulling.ush, строка 117 · function

```
void StoreVisibleClusterCoherent(RWCoherentByteAddressBuffer DataBuffer,uint ClusterIndex,FVisibleCluster VisibleCluster,bool bHasPageData)
```

AST · строки 117–121

```
119 Объявляет — const uint4 RawData = PackVisibleCluster(VisibleCluster, bHasPageData);
120 Вызывает StoreComponentsCoherent(DataBuffer, GetVisibleClusterDwords(bHasPageData), 0, ClusterIndex, RawData)
```

<a id="sym-925121"></a>

## StoreVisibleCluster

Shaders/Private/Nanite/NaniteCulling.ush, строка 123 · function

```
void StoreVisibleCluster(RWByteAddressBuffer DataBuffer,uint ClusterIndex,FVisibleCluster VisibleCluster,bool bHasPageData)
```

AST · строки 123–127

```
125 Объявляет — const uint4 RawData = PackVisibleCluster(VisibleCluster, bHasPageData);
126 Вызывает StoreComponents(DataBuffer, GetVisibleClusterDwords(bHasPageData), 0, ClusterIndex, RawData)
```

<a id="sym-925122"></a>

## CheckNodeIndexHelper

Shaders/Private/Nanite/NaniteCulling.ush, строка 131 · function

```
void CheckNodeIndexHelper(uint NodeIndex)
```

AST · строки 131–135

```
133 Объявляет — uint MaxNodesTmp = MaxNodes;
134 Вызывает checkSlow(NodeIndex < MaxNodesTmp)
```

<a id="sym-925123"></a>

## LoadCandidateNodeDataCoherent

Shaders/Private/Nanite/NaniteCulling.ush, строка 137 · function

```
uint4 LoadCandidateNodeDataCoherent(RWCoherentByteAddressBuffer DataBuffer,uint NodeIndex,bool bPostPass)
```

AST · строки 137–141

```
139 Вызывает CheckNodeIndexHelper(NodeIndex)
140 Возвращает LoadComponentsCoherent(DataBuffer, GetCandidateNodeDwords(bPostPass), GetCandidateNodesOffset(bPostPass), NodeIndex)
```

<a id="sym-925124"></a>

## LoadCandidateNodeData

Shaders/Private/Nanite/NaniteCulling.ush, строка 143 · function

```
uint4 LoadCandidateNodeData(RWByteAddressBuffer DataBuffer,uint NodeIndex,bool bPostPass)
```

AST · строки 143–147

```
145 Вызывает CheckNodeIndexHelper(NodeIndex)
146 Возвращает LoadComponents(DataBuffer, GetCandidateNodeDwords(bPostPass), GetCandidateNodesOffset(bPostPass), NodeIndex)
```

<a id="sym-925125"></a>

## StoreCandidateNodeDataCoherent

Shaders/Private/Nanite/NaniteCulling.ush, строка 149 · function

```
void StoreCandidateNodeDataCoherent(RWCoherentByteAddressBuffer DataBuffer,uint NodeIndex,uint4 RawData,bool bPostPass)
```

AST · строки 149–153

```
151 Вызывает CheckNodeIndexHelper(NodeIndex)
152 Вызывает StoreComponentsCoherent(DataBuffer, GetCandidateNodeDwords(bPostPass), GetCandidateNodesOffset(bPostPass), NodeIndex, RawData)
```

<a id="sym-925126"></a>

## StoreCandidateNodeData

Shaders/Private/Nanite/NaniteCulling.ush, строка 155 · function

```
void StoreCandidateNodeData(RWByteAddressBuffer DataBuffer,uint NodeIndex,uint4 RawData,bool bPostPass)
```

AST · строки 155–159

```
157 Вызывает CheckNodeIndexHelper(NodeIndex)
158 Вызывает StoreComponents(DataBuffer, GetCandidateNodeDwords(bPostPass), GetCandidateNodesOffset(bPostPass), NodeIndex, RawData)
```

<a id="sym-925127"></a>

## InitNodeCullingBounds

Shaders/Private/Nanite/NaniteCullingCommon.ush, строка 43 · function

```
FNodeCullingBounds InitNodeCullingBounds(FHierarchyNodeSlice HierarchyNodeSlice)
```

AST · строки 43–52

```
45 Объявляет — FNodeCullingBounds Bounds;
46 Записывает в Bounds.BoxCenter значение HierarchyNodeSlice.BoxBoundsCenter
47 Записывает в Bounds.BoxExtent значение HierarchyNodeSlice.BoxBoundsExtent
48 Записывает в Bounds.Sphere значение HierarchyNodeSlice.LODBounds
49 Записывает в Bounds.MeshMinDeformScale значение Bounds.NodeMaxDeformScale = 1.0f
51 Возвращает Bounds
```

<a id="sym-925128"></a>

## InitNodeCullingBounds

Shaders/Private/Nanite/NaniteCullingCommon.ush, строка 54 · function

```
FNodeCullingBounds InitNodeCullingBounds(FInstanceSceneData InstanceData,FCluster Cluster)
```

AST · строки 54–62

```
56 Объявляет — FNodeCullingBounds Bounds;
57 Записывает в Bounds.BoxCenter значение Cluster.BoxBoundsCenter
58 Записывает в Bounds.BoxExtent значение Cluster.BoxBoundsExtent
59 Записывает в Bounds.Sphere значение Cluster.LODBounds
60 Записывает в Bounds.MeshMinDeformScale значение Bounds.NodeMaxDeformScale = 1.0f
61 Возвращает Bounds
```

<a id="sym-925129"></a>

## TransformNodeCullingBounds

Shaders/Private/Nanite/NaniteCullingCommon.ush, строка 65 · function

```
FNodeCullingBounds TransformNodeCullingBounds(FNodeCullingBounds Bounds,float4x4 CullingTransform,float4x4 LODTransform)
```

AST · строки 65–85

```
67 Объявляет — const float3x3 CullingScaleRot = (float3x3)CullingTransform;
68 Объявляет — const float3x3 LODScaleRot = (float3x3)LODTransform;
69 Объявляет — const float3 LODScaleSq = { length2(LODScaleRot[0]), length2(LODScaleRot[1]), length2(LODScaleRot[2]) };
74 Объявляет — const float LODMaxScale = sqrt(max3(LODScaleSq.x, LODScaleSq.y, LODScaleSq.z));
76 Записывает в Bounds.BoxCenter значение mul(float4(Bounds.BoxCenter, 1.0f), CullingTransform).xyz
77 Записывает в Bounds.BoxExtent значение mul(Bounds.BoxExtent, abs(CullingScaleRot))
79 Записывает в Bounds.Sphere.xyz значение mul(float4(Bounds.Sphere.xyz, 1.0f), LODTransform).xyz
80 Обновляет Bounds.Sphere.w операцией *= с LODMaxScale
82 Записывает в Bounds.MeshMinDeformScale значение Bounds.NodeMaxDeformScale = LODMaxScale
84 Возвращает Bounds
```

<a id="sym-925130"></a>

## InitNodeCullingBounds

Shaders/Private/Nanite/NaniteCullingCommon.ush, строка 87 · function

```
FNodeCullingBounds InitNodeCullingBounds(FInstanceSceneData InstanceData,FInstanceViewData InstanceViewData,FVisibleCluster VisibleCluster,FCluster Cluster)
```

AST с фрагментами · строки 87–110

```
89 Объявляет — FNodeCullingBounds Bounds = InitNodeCullingBounds(InstanceData, Cluster);
91 Ветка препроцессора — #if NANITE_ASSEMBLY_DATA
92   Вложенное определение — BRANCH
109 Возвращает Bounds
```

<a id="sym-925131"></a>

## GetProjectedEdgeScales

Shaders/Private/Nanite/NaniteCullingCommon.ush, строка 112 · function

```
float2 GetProjectedEdgeScales(FNaniteView NaniteView,FInstanceSceneData InstanceData,FInstanceDynamicData DynamicData,float4 Bounds)
```

AST · строки 112–159

```
114 Если ( NaniteView.ViewToClip[ 3 ][ 3 ] >= 1.0f )
117   Возвращает float2( 1, 1 )
119 Объявляет — float3 Center = mul( float4( Bounds.xyz, 1.0f ), DynamicData.LocalToTranslatedWorld ).xyz;
120 Объявляет — float Radius = Bounds.w * InstanceData.NonUniformScale.w;
122 Объявляет — float ZNear = NaniteView.NearPlane;
123 Объявляет — float DistToClusterSq = length2( Center );
125 Объявляет — float Z = dot(NaniteView.ViewForward.xyz, Center);
126 Объявляет — float XSq = DistToClusterSq - Z * Z;
127 Объявляет — float X = sqrt( max(0.0f, XSq) );
128 Объявляет — float DistToTSq = DistToClusterSq - Radius * Radius;
129 Объявляет — float DistToT = sqrt( max(0.0f, DistToTSq) );
130 Объявляет — float ScaledCosTheta = DistToT;
131 Объявляет — float ScaledSinTheta = Radius;
132 Объявляет — float ScaleToUnit = rcp( DistToClusterSq );
133 Объявляет — float By = ( ScaledSinTheta * X + ScaledCosTheta * Z ) * ScaleToUnit;
134 Объявляет — float Ty = ( -ScaledSinTheta * X + ScaledCosTheta * Z ) * ScaleToUnit;
136 Объявляет — float H = ZNear - Z;
137 Если ( DistToTSq < 0.0f || By * DistToT < ZNear )
139   Объявляет — float Bx = max( X - sqrt( Radius * Radius - H * H ), 0.0f );
140   Записывает в By значение ZNear * rsqrt( Bx * Bx + ZNear * ZNear )
143 Если ( DistToTSq < 0.0f || Ty * DistToT < ZNear )
145   Объявляет — float Tx = X + sqrt( Radius * Radius - H * H );
146   Записывает в Ty значение ZNear * rsqrt( Tx * Tx + ZNear * ZNear )
149 Объявляет — bool bVisibleAngleSpansZero = Radius * Radius - XSq >= Square( max( H, 0 ) );
150 Объявляет — float MinZ = max( Z - Radius, ZNear );
151 Объявляет — float MaxZ = max( Z + Radius, ZNear );
152 Объявляет — float MinCosAngle = Ty;
153 Объявляет — float MaxCosAngle = bVisibleAngleSpansZero ? 1.0f : By;
155 Если (Z + Radius > ZNear)
156   Возвращает float2( MinZ * MinCosAngle, MaxZ * MaxCosAngle )
157 Иначе
158   Возвращает float2( 0.0f, 0.0f )
```

<a id="sym-925132"></a>

## GetProjectedEdgeScales_Offscreen

Shaders/Private/Nanite/NaniteCullingCommon.ush, строка 161 · function

```
float2 GetProjectedEdgeScales_Offscreen(FNaniteView NaniteView,FInstanceSceneData InstanceData,FInstanceDynamicData DynamicData,float4 Bounds)
```

AST · строки 161–204

```
163 Если ( NaniteView.ViewToClip[ 3 ][ 3 ] >= 1.0f )
166   Возвращает float2( 1, 1 )
168 Объявляет — float3 Center = mul( float4( Bounds.xyz, 1.0f ), DynamicData.LocalToTranslatedWorld ).xyz;
169 Объявляет — float Radius = Bounds.w * InstanceData.NonUniformScale.w;
171 Объявляет — float ZNear = NaniteView.NearPlane;
172 Объявляет — float DistToClusterSq = length2( Center );
174 Объявляет — float Z = sqrt(DistToClusterSq);
175 Объявляет — float DistToTSq = DistToClusterSq - Radius * Radius;
176 Объявляет — float DistToT = sqrt( max(0.0f, DistToTSq) );
177 Объявляет — float ScaledCosTheta = DistToT;
178 Объявляет — float ScaledSinTheta = Radius;
179 Объявляет — float ScaleToUnit = rcp( Z );
180 Объявляет — float By = ScaledCosTheta * ScaleToUnit;
181 Объявляет — float Ty = ScaledCosTheta * ScaleToUnit;
183 Объявляет — float H = ZNear - Z;
184 Если ( DistToTSq < 0.0f || By * DistToT < ZNear )
186   Записывает в By значение 1
189 Если ( DistToTSq < 0.0f || Ty * DistToT < ZNear )
191   Объявляет — float Tx = sqrt( Radius * Radius - H * H );
192   Записывает в Ty значение ZNear * rsqrt( Tx * Tx + ZNear * ZNear )
195 Объявляет — float MinZ = max( Z - Radius, ZNear );
196 Объявляет — float MaxZ = max( Z + Radius, ZNear );
197 Объявляет — float MinCosAngle = Ty;
198 Объявляет — float MaxCosAngle = By;
200 Если (Z + Radius > ZNear)
201   Возвращает float2( MinZ * MinCosAngle, MaxZ * MaxCosAngle )
202 Иначе
203   Возвращает float2( 0.0f, 0.0f )
```

<a id="sym-925133"></a>

## GetGlobalClipPlaneDistance

Shaders/Private/Nanite/NaniteCullingCommon.ush, строка 206 · function

```
float GetGlobalClipPlaneDistance(FNaniteView NaniteView,float3 TranslatedWorldPosition)
```

AST · строки 206–209

```
208 Возвращает dot(NaniteView.TranslatedGlobalClipPlane, float4(TranslatedWorldPosition, 1.0f))
```

<a id="sym-925134"></a>

## ApplyFirstPersonTransformToBounds

Shaders/Private/Nanite/NaniteCullingCommon.ush, строка 211 · function

```
void ApplyFirstPersonTransformToBounds(FNaniteView NaniteView,FInstanceSceneData InstanceData,inout float3 BoundsCenter,inout float3 BoundsExtent)
```

AST · строки 211–230

```
213 Объявляет — const float4x4 LocalToTranslatedWorld = DFFastToTranslatedWorld(InstanceData.LocalToWorld, NaniteView.PreViewTranslation);
214 Объявляет — const float4x4 TranslatedWorldToLocal = DFFastToTranslatedWorld(InstanceData.WorldToLocal, NaniteView.PreViewTranslation);
215 Объявляет — const float4x4 WorldToDeformedWorld = float4x4( NaniteView.FirstPersonTransform[0], 0.0f, NaniteView.FirstPersonTransform[1], 0.0f, NaniteView.FirstPersonTransform[2], 0.0f, 0.0f, 0.0f, 0.0f, 1.0f);
220 Объявляет — const float4x4 LocalToDeformedLocal = mul(mul(LocalToTranslatedWorld, WorldToDeformedWorld), TranslatedWorldToLocal);
222 Объявляет — const float3 FirstPersonBoxCenter = mul(float4(BoundsCenter, 1.0f), LocalToDeformedLocal).xyz;
223 Объявляет — const float3 FirstPersonBoxExtent = abs(BoundsExtent.x * LocalToDeformedLocal[0].xyz) + abs(BoundsExtent.y * LocalToDeformedLocal[1].xyz) + abs(BoundsExtent.z * LocalToDeformedLocal[2].xyz);
226 Объявляет — const float3 BoxMin = min(BoundsCenter - BoundsExtent, FirstPersonBoxCenter - FirstPersonBoxExtent);
227 Объявляет — const float3 BoxMax = max(BoundsCenter + BoundsExtent, FirstPersonBoxCenter + FirstPersonBoxExtent);
228 Записывает в BoundsCenter значение (BoxMin + BoxMax) * 0.5f
229 Записывает в BoundsExtent значение BoxMax - BoundsCenter
```

<a id="sym-925135"></a>

## FBoxCull::Init

Shaders/Private/Nanite/NaniteCullingCommon.ush, строка 278 · function

```
void FBoxCull::Init(const FNaniteView InNaniteView,const float3 InLocalBoxCenter,const float3 InLocalBoxExtent,const float4 InNonUniformScale,const float4x4 InLocalToTranslatedWorld,const float4x4 InPrevLocalToTranslatedWorld)
```

AST · строки 278–344

```
286 Записывает в NaniteView значение InNaniteView
287 Записывает в LocalBoxCenter значение InLocalBoxCenter
288 Записывает в LocalBoxExtent значение InLocalBoxExtent
289 Записывает в NonUniformScale значение InNonUniformScale
291 Записывает в LocalToTranslatedWorld значение InLocalToTranslatedWorld
292 Записывает в PrevLocalToTranslatedWorld значение InPrevLocalToTranslatedWorld
294 Записывает в bIsOrtho значение IsOrthoProjection( NaniteView.ViewToClip )
295 Записывает в bNearClip значение (NaniteView.Flags & NANITE_VIEW_FLAG_NEAR_CLIP) != 0u
296 Записывает в bViewHZB значение (NaniteView.Flags & NANITE_VIEW_FLAG_HZBTEST) != 0u
297 Записывает в bDistanceCull значение (NaniteView.Flags & NANITE_VIEW_FLAG_DISTANCE_CULL) != 0u
298 Записывает в bIsViewUncached значение (NaniteView.Flags & NANITE_VIEW_FLAG_UNCACHED) != 0u
299 Записывает в bMinScreenRadiusCull значение NANITE_CULLING_ENABLE_MIN_RADIUS_CULL != 0 && (NaniteView.Flags & NANITE_VIEW_MIN_SCREEN_RADIUS_CULL) != 0u
301 Ветка препроцессора — #if DEBUG_FLAGS
302   Записывает в bSkipCullFrustum значение (DebugFlags & NANITE_DEBUG_FLAG_DISABLE_CULL_FRUSTUM) != 0u
303   Записывает в bSkipCullHZB значение (DebugFlags & NANITE_DEBUG_FLAG_DISABLE_CULL_HZB) != 0u
304   Записывает в bSkipCullGlobalClipPlane значение (DebugFlags & NANITE_DEBUG_FLAG_DISABLE_CULL_GLOBAL_CLIP_PLANE) != 0u
305   Записывает в bSkipDrawDistance значение (DebugFlags & NANITE_DEBUG_FLAG_DISABLE_CULL_DRAW_DISTANCE) != 0u
306   Записывает в bSkipWPODisableDistance значение (DebugFlags & NANITE_DEBUG_FLAG_DISABLE_WPO_DISABLE_DISTANCE) != 0u
307   Записывает в bSkipPixelProgrammableDistance значение (DebugFlags & NANITE_DEBUG_FLAG_DISABLE_PIXEL_PROGRAMMABLE_DISTANCE) != 0u
308   Записывает в bSkipDisplacementFadeOutDistance значение (DebugFlags & NANITE_DEBUG_FLAG_DISABLE_DISPLACEMENT_FADE_OUT_DISTANCE) != 0u
309   Ветка препроцессора — #else
310     Записывает в bSkipCullFrustum значение false
311     Записывает в bSkipCullHZB значение false
312     Записывает в bSkipCullGlobalClipPlane значение false
313     Записывает в bSkipDrawDistance значение false
314     Записывает в bSkipWPODisableDistance значение false
315     Записывает в bSkipPixelProgrammableDistance значение false
316     Записывает в bSkipDisplacementFadeOutDistance значение false
319 Ветка препроцессора — #if MATERIAL_CACHE
320   Записывает в bSkipCullFrustum значение true
321   Записывает в bSkipCullHZB значение true
322   Записывает в bSkipCullGlobalClipPlane значение true
323   Записывает в bSkipDrawDistance значение true
326 Записывает в bIsVisible значение true
327 Записывает в bWasOccluded значение false
328 Записывает в bNeedsClipping значение false
329 Записывает в bEnableWPO значение false
330 Записывает в bFallbackRaster значение false
332 Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET
333   Записывает в PageFlagMask значение ~0u
335   Записывает в RectPages значение uint4(1U, 1U, 0U, 0U)
337   Записывает в bDetailGeometry значение false
339   Записывает в bIsStaticGeometry значение true
340   Записывает в bUseReceiverMask значение (NaniteView.Flags & NANITE_VIEW_FLAG_USE_RECEIVER_MASK) != 0u
341   Записывает в DynamicDepthCullRange значение NaniteView.DynamicDepthCullRange
342   Записывает в bUsePrefilteredDistantDepthCullRange значение (NaniteView.Flags & NANITE_VIEW_FLAG_PREFILTERED_DISTANT_DEPTH_CULL) != 0u
```

<a id="sym-925136"></a>

## FBoxCull::SetupCacheDependentState

Shaders/Private/Nanite/NaniteCullingCommon.ush, строка 347 · function

```
void FBoxCull::SetupCacheDependentState(bool bInCacheAsStatic,uint InstanceId,uint SceneRendererPrimaryViewId)
```

AST · строки 347–353

```
350 Записывает в bUseReceiverMask значение bUseReceiverMask && !bInCacheAsStatic
351 Записывает в PageFlagMask значение GetPageFlagMaskForRendering(bInCacheAsStatic, InstanceId, SceneRendererPrimaryViewId)
352 Записывает в bIsStaticGeometry значение bInCacheAsStatic
```

<a id="sym-925137"></a>

## FBoxCull::GlobalClipPlane

Shaders/Private/Nanite/NaniteCullingCommon.ush, строка 356 · function

```
void FBoxCull::GlobalClipPlane()
```

AST · строки 356–387

```
358 Ветка препроцессора — #if USE_GLOBAL_CLIP_PLANE
359   Вложенное определение — BRANCH
```

<a id="sym-925138"></a>

## FBoxCull::ViewDistanceInternal

Shaders/Private/Nanite/NaniteCullingCommon.ush, строка 399 · function

```
FDistanceCullSetup FBoxCull::ViewDistanceInternal(bool bTestViewDistance)
```

AST · строки 399–409

```
401 Объявляет — FDistanceCullSetup DistanceCullSetup;
402 Записывает в DistanceCullSetup.CenterTranslatedWorld значение mul( float4( LocalBoxCenter, 1.0f ), LocalToTranslatedWorld ).xyz
403 Записывает в DistanceCullSetup.Radius значение length( LocalBoxExtent * NonUniformScale.xyz )
404 Если ( bTestViewDistance )
406   Записывает в bIsVisible значение length2( DistanceCullSetup.CenterTranslatedWorld ) <= Square( NaniteView.RangeBasedCullingDistance + DistanceCullSetup.Radius )
408 Возвращает DistanceCullSetup
```

<a id="sym-925139"></a>

## FBoxCull::Distance

Shaders/Private/Nanite/NaniteCullingCommon.ush, строка 414 · function

```
void FBoxCull::Distance()
```

AST · строки 414–421

```
416 Вложенное определение — BRANCH
```

<a id="sym-925140"></a>

## FBoxCull::Distance

Shaders/Private/Nanite/NaniteCullingCommon.ush, строка 427 · function

```
void FBoxCull::Distance(FPrimitiveSceneData PrimitiveData)
```

AST · строки 427–449

```
429 Вложенное определение — BRANCH
```

<a id="sym-925141"></a>

## FBoxCull::DistanceConservative

Shaders/Private/Nanite/NaniteCullingCommon.ush, строка 455 · function

```
void FBoxCull::DistanceConservative(bool bDrawDistance,float MinDistanceSq,float MaxDistanceSq)
```

AST · строки 455–468

```
457 Вложенное определение — BRANCH
```

<a id="sym-925142"></a>

## FBoxCull::ProgrammableRasterDistance

Shaders/Private/Nanite/NaniteCullingCommon.ush, строка 470 · function

```
void FBoxCull::ProgrammableRasterDistance(FPrimitiveSceneData PrimitiveData)
```

AST · строки 470–478

```
473 Объявляет — const float3 CenterTranslatedWorld = mul( float4( LocalBoxCenter, 1.0f ), LocalToTranslatedWorld ).xyz;
474 Объявляет — const float Radius = length( LocalBoxExtent * NonUniformScale.xyz );
475 Объявляет — const float InstanceDrawDistSq = length2( CenterTranslatedWorld - NaniteView.CullingViewOriginTranslatedWorld);
477 Вызывает ProgrammableRasterDistanceInternal( PrimitiveData, CenterTranslatedWorld, Radius, InstanceDrawDistSq )
```

<a id="sym-925143"></a>

## FBoxCull::ProgrammableRasterDistanceInternal

Shaders/Private/Nanite/NaniteCullingCommon.ush, строка 480 · function

```
void FBoxCull::ProgrammableRasterDistanceInternal(FPrimitiveSceneData PrimitiveData,float3 CenterTranslatedWorld,float Radius,float InstanceDrawDistSq)
```

AST · строки 480–525

```
486 Объявляет — const bool bEvaluateWPO = (PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_EVALUATE_WORLD_POSITION_OFFSET) != 0u;
487 Объявляет — const bool bWPODisableDist = (PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_WPO_DISABLE_DISTANCE) != 0u;
489 Объявляет — const float PixelProgrammableDistanceSq = PrimitiveData.PixelProgrammableDistanceSquared;
490 Объявляет — const float DisplacementFadeOutSize = PrimitiveData.MaterialDisplacementFadeOutSize;
491 Объявляет — const bool bUseFallbackForWPO = PixelProgrammableDistanceSq <= 0.0f && DisplacementFadeOutSize <= 0.0f;
494 Записывает в bEnableWPO значение bEvaluateWPO && bIsVisible
495 Записывает в bFallbackRaster значение false
497 Вложенное определение — BRANCH
```

<a id="sym-925144"></a>

## FBoxCull::Frustum

Shaders/Private/Nanite/NaniteCullingCommon.ush, строка 527 · function

```
FFrustumCullData FBoxCull::Frustum()
```

AST · строки 527–556

```
530 Объявляет — FFrustumCullData FrustumCull = BoxCullFrustum( LocalBoxCenter, LocalBoxExtent, LocalToTranslatedWorld, NaniteView.TranslatedWorldToClip, NaniteView.ViewToClip, bIsOrtho, bNearClip, bSkipCullFrustum );
531 Записывает в bIsVisible значение bIsVisible && FrustumCull.bIsVisible
532 Записывает в bNeedsClipping значение bNeedsClipping || FrustumCull.bCrossesNearPlane || FrustumCull.bCrossesFarPlane
534 Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET
535   Если (bIsVisible && !bIsStaticGeometry && !bUsePrefilteredDistantDepthCullRange)
537     Записывает в bIsVisible значение FrustumCull.RectMax.z > DynamicDepthCullRange.x && FrustumCull.RectMin.z < DynamicDepthCullRange.y
540   Вложенное определение — BRANCH
555 Возвращает FrustumCull
```

<a id="sym-925145"></a>

## FBoxCull::ScreenSize

Shaders/Private/Nanite/NaniteCullingCommon.ush, строка 558 · function

```
bool FBoxCull::ScreenSize(float MinScreenSize,float MaxScreenSize)
```

AST с фрагментами · строки 558–593

```
560 Объявляет — BRANCH if (bIsVisible && (MinScreenSize != MaxScreenSize || bMinScreenRadiusCull))
567 Объявляет — float3 CenterTranslatedWorld = mul(float4(LocalBoxCenter, 1.0f), LocalToTranslatedWorld).xyz;
568 Объявляет — float InstanceDrawDistSq = length2(CenterTranslatedWorld - NaniteView.CullingViewOriginTranslatedWorld);
569 Объявляет — const float RadiusSq = length2( LocalBoxExtent * NonUniformScale.xyz );
571 Ветка препроцессора — #if NANITE_CULLING_ENABLE_MIN_RADIUS_CULL
572   Если (bMinScreenRadiusCull)
575     Если (RadiusSq < NaniteView.CullingViewMinRadiusTestFactorSq * InstanceDrawDistSq)
577       Записывает в bIsVisible значение false
578       Возвращает bIsVisible
582   Если (MinScreenSize != MaxScreenSize)
582     Операция — 
585 Объявляет — float ScreenSizeSq = NaniteView.CullingViewScreenMultipleSq * RadiusSq / max(InstanceDrawDistSq, 1.0f);
586 Объявляет — float MinScreenSizeSq = MinScreenSize * MinScreenSize;
587 Объявляет — float MaxScreenSizeSq = MaxScreenSize * MaxScreenSize;
588 Записывает в bIsVisible значение ScreenSizeSq >= MinScreenSizeSq && (MaxScreenSize == 0 || ScreenSizeSq < MaxScreenSizeSq)
592 Возвращает bIsVisible
```

<a id="sym-925146"></a>

## FBoxCull::HZB

Shaders/Private/Nanite/NaniteCullingCommon.ush, строка 595 · function

```
void FBoxCull::HZB(FFrustumCullData FrustumCull,bool bClampToPageLevel)
```

AST с фрагментами · строки 595–663

```
598 Ветка препроцессора — #if NANITE_MULTI_VIEW
599   Объявляет — FScreenRect Rect = GetScreenRect( NaniteView.ViewRect, FrustumCull, 4 );
600   Ветка препроцессора — #else
601     Объявляет — int4 HZBRect = int4( 0, 0, NaniteView.ViewRect.z - NaniteView.ViewRect.x, NaniteView.ViewRect.w - NaniteView.ViewRect.y );
602     Объявляет — FScreenRect Rect = GetScreenRect( HZBRect, FrustumCull, 4 );
604 Записывает в bIsVisible значение bIsVisible && Rect.bOverlapsPixelCenter
606 Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET
607   Вложенное определение — BRANCH
620 Ветка препроцессора — #if (CULLING_PASS == CULLING_PASS_NO_OCCLUSION && VIRTUAL_TEXTURE_TARGET) || CULLING_PASS == CULLING_PASS_OCCLUSION_MAIN
621   Объявляет — const bool bTreatUnmappedAsOccluded = (CULLING_PASS == CULLING_PASS_OCCLUSION_MAIN);
624   Объявляет — BRANCH if( bIsVisible && !bSkipCullHZB && bViewHZB )
629   Объявляет — const bool bSkipPrevCullFrustum = true;
630   Объявляет — const bool bPrevIsOrtho = IsOrthoProjection( NaniteView.PrevViewToClip );
632   Объявляет — FFrustumCullData PrevFrustumCull = BoxCullFrustum( LocalBoxCenter, LocalBoxExtent, PrevLocalToTranslatedWorld, NaniteView.PrevTranslatedWorldToClip, NaniteView.PrevViewToClip, bPrevIsOrtho, bNearClip, bSkipPrevCullFrustum );
634   Объявляет — BRANCH if (PrevFrustumCull.bIsVisible && !PrevFrustumCull.bCrossesNearPlane)
637   Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET
638     Объявляет — FScreenRect PrevRect = GetScreenRect(NaniteView.ViewRect, PrevFrustumCull, 4);
639     Записывает в bWasOccluded значение !IsVisibleMaskedHZB(NaniteView.TargetPrevLayerIndex, NaniteView.TargetMipLevel, PrevRect, bClampToPageLevel, bTreatUnmappedAsOccluded, 0U, 0xFFFFFFFF, bIsStaticGeometry)
640     Ветка препроцессора — #else
641       Объявляет — FScreenRect PrevRect = GetScreenRect(NaniteView.HZBTestViewRect, PrevFrustumCull, 4);
642       Записывает в bWasOccluded значение !IsVisibleHZB(PrevRect, true)
646   Ветка препроцессора — #elif CULLING_PASS == CULLING_PASS_OCCLUSION_POST
648     Объявляет — BRANCH if( bIsVisible && !bSkipCullHZB )
651     Объявляет — BRANCH if (!FrustumCull.bCrossesNearPlane)
654     Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET
656       Записывает в bWasOccluded значение !IsVisibleMaskedHZB(NaniteView.TargetLayerIndex, NaniteView.TargetMipLevel, Rect, bClampToPageLevel, true, 0U, PageFlagMask, bIsStaticGeometry)
657       Ветка препроцессора — #else
658         Записывает в bWasOccluded значение !IsVisibleHZB(Rect, true)
```

<a id="sym-925147"></a>

## FBoxCull::FrustumHZB

Shaders/Private/Nanite/NaniteCullingCommon.ush, строка 665 · function

```
void FBoxCull::FrustumHZB(bool bClampToPageLevel)
```

AST · строки 665–675

```
667 Ветка препроцессора — #if !MATERIAL_CACHE
668   Вложенное определение — BRANCH
```

<a id="sym-925148"></a>

## InterlockedAdd

Shaders/Private/Nanite/NaniteCurve.usf, строка 64 · prototype

```
InterlockedAdd(RWActiveTileCount[0],ActiveCount,ActiveOffset)
```

Вхождение вызова · строки 64–64

```
64 В теле другой функции вызывается InterlockedAdd(RWActiveTileCount[0], ActiveCount, ActiveOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925149"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Nanite/NaniteCurve.usf, строка 132 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-925150"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Nanite/NaniteCurve.usf, строка 142 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-925151"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Nanite/NaniteCurve.usf, строка 175 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-925152"></a>

## USUM_DECLARE

Shaders/Private/Nanite/NaniteCurve.usf, строка 277 · prototype

```
USUM_DECLARE(W)
```

[Одноимённые определения макроса](macros.md#macro-2012)

<a id="sym-925153"></a>

## USUM_INI

Shaders/Private/Nanite/NaniteCurve.usf, строка 313 · prototype

```
USUM_INI(W)
```

[Одноимённые определения макроса](macros.md#macro-2013)

Комментарий исходника

```
initialize unique contributions (for coverage)
```

<a id="sym-925154"></a>

## TilePrimitiveResolve

Shaders/Private/Nanite/NaniteCurve.usf, строка 338 · prototype

```
TilePrimitiveResolve(Prim,F,F_Pos,F_Ext)
```

Вхождение вызова · строки 338–338

```
338 В теле другой функции вызывается TilePrimitiveResolve(Prim, F, F_Pos, F_Ext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925155"></a>

## USUM_OUT

Shaders/Private/Nanite/NaniteCurve.usf, строка 394 · prototype

```
USUM_OUT(W)
```

[Одноимённые определения макроса](macros.md#macro-2014)

Комментарий исходника

```
sum unique contributions
```

<a id="sym-925156"></a>

## TilePrimitiveResolve

Shaders/Private/Nanite/NaniteCurve.usf, строка 470 · prototype

```
TilePrimitiveResolve(Prim,F,F_Pos,F_Ext)
```

Вхождение вызова · строки 470–470

```
470 В теле другой функции вызывается TilePrimitiveResolve(Prim, F, F_Pos, F_Ext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925157"></a>

## WriteOverdraw

Shaders/Private/Nanite/NaniteCurve.usf, строка 483 · prototype

```
Pixel. WriteOverdraw()
```

Реализация для этой записи пока не установлена.

<a id="sym-925158"></a>

## Write

Shaders/Private/Nanite/NaniteCurve.usf, строка 484 · prototype

```
Pixel. Write()
```

Реализация для этой записи пока не установлена.

<a id="sym-925159"></a>

## Newline

Shaders/Private/Nanite/NaniteCurve.usf, строка 541 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 541–541

```
541 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925160"></a>

## PrintLineN

Shaders/Private/Nanite/NaniteCurve.usf, строка 542 · prototype

```
PrintLineN(Ctx,TileCoord)
```

[Одноимённые определения макроса](macros.md#macro-1683)

Употребления имени в той же области · [строка 1049](symbols-0922.md#sym-921574) · [строка 1664](symbols-0922.md#sym-921601) · [строка 1762](symbols-0927.md#sym-926488) · [строка 248](symbols-0930.md#sym-929427)

<a id="sym-925161"></a>

## PrintLineN

Shaders/Private/Nanite/NaniteCurve.usf, строка 543 · prototype

```
PrintLineN(Ctx,TilePopulation)
```

[Одноимённые определения макроса](macros.md#macro-1683)

Употребления имени в той же области · [строка 1049](symbols-0922.md#sym-921574) · [строка 1664](symbols-0922.md#sym-921601) · [строка 1762](symbols-0927.md#sym-926488) · [строка 248](symbols-0930.md#sym-929427)

<a id="sym-925162"></a>

## Newline

Shaders/Private/Nanite/NaniteCurve.usf, строка 544 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 544–544

```
544 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925163"></a>

## Newline

Shaders/Private/Nanite/NaniteCurve.usf, строка 545 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 545–545

```
545 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925164"></a>

## PrintLineN

Shaders/Private/Nanite/NaniteCurve.usf, строка 546 · prototype

```
PrintLineN(Ctx,MinZ)
```

[Одноимённые определения макроса](macros.md#macro-1683)

Употребления имени в той же области · [строка 1049](symbols-0922.md#sym-921574) · [строка 1664](symbols-0922.md#sym-921601) · [строка 1762](symbols-0927.md#sym-926488) · [строка 248](symbols-0930.md#sym-929427)

<a id="sym-925165"></a>

## PrintLineN

Shaders/Private/Nanite/NaniteCurve.usf, строка 547 · prototype

```
PrintLineN(Ctx,MaxZ)
```

[Одноимённые определения макроса](macros.md#macro-1683)

Употребления имени в той же области · [строка 1049](symbols-0922.md#sym-921574) · [строка 1664](symbols-0922.md#sym-921601) · [строка 1762](symbols-0927.md#sym-926488) · [строка 248](symbols-0930.md#sym-929427)

<a id="sym-925166"></a>

## UnpackVisPixelX

Shaders/Private/Nanite/NaniteCurve.usf, строка 555 · prototype

```
UnpackVisPixelX(SegmentID,VisibleClusterIndex,CurveSegmentIndex)
```

Вхождение вызова · строки 555–555

```
555 В теле другой функции вызывается UnpackVisPixelX(SegmentID, VisibleClusterIndex, CurveSegmentIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925167"></a>

## PrintLine

Shaders/Private/Nanite/NaniteCurve.usf, строка 557 · prototype

```
PrintLine(Ctx,i)
```

[Одноимённые определения макроса](macros.md#macro-1682)

<a id="sym-925168"></a>

## PrintLine

Shaders/Private/Nanite/NaniteCurve.usf, строка 558 · prototype

```
PrintLine(Ctx,CurveSegmentIndex)
```

[Одноимённые определения макроса](macros.md#macro-1682)

<a id="sym-925169"></a>

## PrintLine

Shaders/Private/Nanite/NaniteCurve.usf, строка 559 · prototype

```
PrintLine(Ctx,VisibleClusterIndex)
```

[Одноимённые определения макроса](macros.md#macro-1682)

<a id="sym-925170"></a>

## PrintLine

Shaders/Private/Nanite/NaniteCurve.usf, строка 560 · prototype

```
PrintLine(Ctx,SegmentID)
```

[Одноимённые определения макроса](macros.md#macro-1682)

<a id="sym-925171"></a>

## Newline

Shaders/Private/Nanite/NaniteCurve.usf, строка 561 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 561–561

```
561 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925172"></a>

## GetTileCoord

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 57 · function

```
uint2 GetTileCoord(uint InTileIndex)
```

Возвращает результат uint2 с аргументами InTileIndex % NumTilesX, InTileIndex / NumTilesX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает uint2(InTileIndex % NumTilesX, InTileIndex / NumTilesX)
```

<a id="sym-925173"></a>

## GetTileMinMaxZ

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 69 · function

```
FMinMaxZ GetTileMinMaxZ()
```

AST · строки 69–76

```
71 Объявляет — FMinMaxZ Out;
72 Записывает в Out.MinZ значение asfloat(TileMinMaxZ[0])
73 Записывает в Out.MaxZ значение asfloat(TileMinMaxZ[1])
74 Записывает в Out.RangeZ значение max(Out.MaxZ - Out.MinZ, 1e-8f)
75 Возвращает Out
```

<a id="sym-925174"></a>

## SegmentClipHomogeneous

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 95 · function

```
bool SegmentClipHomogeneous(inout float4 ClipPosA,inout float4 ClipPosB,inout float4 ClipAuxA,inout float4 ClipAuxB)
```

AST с фрагментами · строки 95–210

```
109 Объявляет — static const float4 ClipPlanes[6] = { float4( 1.0, 0.0, 0.0, 1.0), // left ; inside if w+x >= 0 float4(-1.0, 0.0, 0.0, 1.0), // right ; inside if w-x >= 0 float4( 0.0, 1.0, 0.0, 1.0), // bottom ; inside if w+y >= 0 float4( 0.0, -1.0, 0.0, 1.0), // top ; inside if w-y >= 0 float4( 0.0, 0.0, 1.0, 1.0), // near ; inside if w+z >= 0 float4( 0.0, 0.0, -1.0, 1.0) // far ; inside if w-z >= 0 };
120 Объявляет — float DistA[6];
121 Объявляет — float DistB[6];
123 Объявляет — uint OutCodeA = 0;
124 Объявляет — uint OutCodeB = 0;
126 Фрагмент с неоднозначным синтаксисом — [unroll]
127 Цикл — for (uint i = 0; i != 6; i++)
129   Записывает в DistA[i] значение dot(ClipPlanes[i], ClipPosA)
130   Записывает в DistB[i] значение dot(ClipPlanes[i], ClipPosB)
132   Обновляет OutCodeA операцией |= с ((DistA[i] < 0.0) << i)
133   Обновляет OutCodeB операцией |= с ((DistB[i] < 0.0) << i)
137 Объявляет — bool bAccept = (OutCodeA | OutCodeB) == 0;
138 Объявляет — bool bReject = (OutCodeA & OutCodeB) != 0;
141 Если (WaveActiveAllTrue(bAccept | bReject))
143   Возвращает bAccept
147 Если (bAccept | bReject)
149   Возвращает bAccept
151 Иначе
154   Объявляет — float T0 = 0.0;
155   Объявляет — float T1 = 1.0;
158   Объявляет — uint OutCodeExclusive = (OutCodeA | OutCodeB) & 0x3Fu;
159   Цикл с условием — while (OutCodeExclusive)
162     Объявляет — uint i = firstbitlow(OutCodeExclusive);
163     Обновляет OutCodeExclusive операцией &= с (OutCodeExclusive - 1)
170     Объявляет — float T = DistA[i] / (DistA[i] - DistB[i]);
173     Если (OutCodeA & (1u << i))
175       Записывает в T0 значение max(T0, T)
177     Иначе
179       Записывает в T1 значение min(T1, T)
184   Ветка препроцессора — #if CLIP_AUX_PERSPECTIVE
185     Объявляет — float InvWA = 1.0 / ClipPosA.w;
186     Объявляет — float InvWB = 1.0 / ClipPosB.w;
187     Объявляет — float InvWDiff = InvWB - InvWA;
188     Обновляет ClipAuxA операцией *= с InvWA
189     Обновляет ClipAuxB операцией *= с InvWB
193   Объявляет — float4 V = ClipAuxB - ClipAuxA;
194   Записывает в ClipAuxB значение ClipAuxA + T1 * V
195   Записывает в ClipAuxA значение ClipAuxA + T0 * V
197   Ветка препроцессора — #if CLIP_AUX_PERSPECTIVE
198     Обновляет ClipAuxA операцией /= с (InvWA + T0 * InvWDiff)
199     Обновляет ClipAuxB операцией /= с (InvWA + T1 * InvWDiff)
203   Объявляет — float4 R = ClipPosB - ClipPosA;
204   Записывает в ClipPosB значение ClipPosA + T1 * R
205   Записывает в ClipPosA значение ClipPosA + T0 * R
208   Возвращает (T0 < T1)
```

<a id="sym-925175"></a>

## SegmentScreenToCell

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 212 · function

```
bool SegmentScreenToCell(inout FCurveSegment Seg,uint CellWidth)
```

AST · строки 212–222

```
214 Обновляет Seg.PosA операцией /= с float3(CellWidth, CellWidth, 1.0)
215 Обновляет Seg.PosB операцией /= с float3(CellWidth, CellWidth, 1.0)
217 Обновляет Seg.WidthA операцией /= с CellWidth
218 Обновляет Seg.WidthB операцией /= с CellWidth
221 Возвращает true
```

<a id="sym-925176"></a>

## SegmentScreenToTile

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 224 · function

```
bool SegmentScreenToTile(inout FCurveSegment Seg,uint CompileTimeTileWidth)
```

Возвращает результат SegmentScreenToCell с аргументами Seg, CompileTimeTileWidth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–228

```
227 Возвращает SegmentScreenToCell(Seg, CompileTimeTileWidth)
```

<a id="sym-925177"></a>

## TilePrimitivePack

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 281 · function

```
uint4 TilePrimitivePack(FTilePrimitive Prim)
```

AST с фрагментами · строки 281–406

```
283 Объявляет — const float SQRT2 = sqrt(2.0);
284 Объявляет — const float REACH = 0.5 * SQRT2;
285 Объявляет — const float COVER = 5.0 / TILE_WIDTH;
287 Объявляет — uint4 PackedPrim = uint4(0,0,0,0);
289 Ветка препроцессора — #if TILE_PRIM_ENCODE_REL_DEPTH
290   Объявляет — const FMinMaxZ MinMaxZ = GetTileMinMaxZ();
291   Объявляет — const float Prim_RelZMin = (Prim.Z_Min - MinMaxZ.MinZ) / MinMaxZ.RangeZ;
292   Объявляет — const float Prim_RelZMax = (Prim.Z_Max - MinMaxZ.MinZ) / MinMaxZ.RangeZ;
293   Ветка препроцессора — #else
294     Объявляет — const float Prim_RelZMin = Prim.Z_Min;
295     Объявляет — const float Prim_RelZMax = Prim.Z_Max;
298 Ветка препроцессора — #if TILE_PRIM_PACK == TILE_PRIM_PACK_16NW_8Wx_10Dx_7S_16Z
312   Операция — #define PACKBITS_W_SEL 1
313   Операция — #define PACKBITS_W_LO 7
314   Операция — #define PACKBITS_D_N 10
315   Операция — #define PACKBITS_S_MIN 7
316   Операция — #define PACKBITS_S_MAX 7
318   Объявляет — uint E_Sel = Prim.W_Max > Prim.W_Min;
319   Объявляет — float E_Hi = 0.5 * (E_Sel ? Prim.W_Max : Prim.W_Min);
320   Объявляет — float E_Lo = 0.5 * (E_Sel ? Prim.W_Min : Prim.W_Max);
322   Записывает в PackedPrim значение 0
323   Обновляет PackedPrim.x операцией |= с asuint(Prim.N.y) & 0x80000000u
324   Обновляет PackedPrim.x операцией |= с f32tof16(E_Hi) << 16
325   Обновляет PackedPrim.x операцией |= с f32tof16(Prim.N.x)
326   Объявляет — PACK_BEGIN PackedPrim.y = 0;
328   Обновляет PackedPrim.y операцией |= с PACK_ENC_FLAGS(PACKBITS_W_SEL, E_Sel)
329   Обновляет PackedPrim.y операцией |= с PACK_ENC_UNORM(PACKBITS_W_LO, E_Lo / E_Hi)
330   Обновляет PackedPrim.y операцией |= с PACK_ENC_RANGE(PACKBITS_D_N, abs(Prim.D_N) - E_Hi, -E_Hi, REACH)
331   Обновляет PackedPrim.y операцией |= с PACK_ENC_SDIST(PACKBITS_S_MIN, Prim.S_Min, REACH + COVER)
332   Обновляет PackedPrim.y операцией |= с PACK_ENC_SDIST(PACKBITS_S_MAX, Prim.S_Max, REACH + COVER)
333   Объявляет — PACK_END PackedPrim.z = 0;
335   Обновляет PackedPrim.z операцией |= с asuint(Prim.D_N) & 0x80000000u
336   Обновляет PackedPrim.z операцией |= с f32tof16(Prim_RelZMin) << 16
337   Обновляет PackedPrim.z операцией |= с f32tof16(Prim_RelZMax)
338   Записывает в PackedPrim.w значение Prim.ID
340   Ветка препроцессора — #elif TILE_PRIM_PACK == TILE_PRIM_PACK_16NDW_6S_10Z
354     Операция — #define PACKBITS_S_MIN 6
355     Операция — #define PACKBITS_S_MAX 6
356     Операция — #define PACKBITS_Z_MIN 10
357     Операция — #define PACKBITS_Z_MAX 10
359     Записывает в PackedPrim.x значение 0
360     Обновляет PackedPrim.x операцией |= с asuint(Prim.N.y) & 0x80000000u
361     Обновляет PackedPrim.x операцией |= с f32tof16(Prim.W_Min) << 16
362     Обновляет PackedPrim.x операцией |= с f32tof16(Prim.N.x)
363     Записывает в PackedPrim.y значение 0
364     Обновляет PackedPrim.y операцией |= с f32tof16(Prim.W_Max) << 16
365     Обновляет PackedPrim.y операцией |= с f32tof16(Prim.D_N)
366     Объявляет — PACK_BEGIN PackedPrim.z = 0;
368     Обновляет PackedPrim.z операцией |= с PACK_ENC_SDIST(PACKBITS_S_MIN, Prim.S_Min, REACH + COVER)
369     Обновляет PackedPrim.z операцией |= с PACK_ENC_SDIST(PACKBITS_S_MAX, Prim.S_Max, REACH + COVER)
370     Обновляет PackedPrim.z операцией |= с PACK_ENC_UNORM(PACKBITS_Z_MIN, Prim_RelZMin)
371     Обновляет PackedPrim.z операцией |= с PACK_ENC_UNORM(PACKBITS_Z_MAX, Prim_RelZMax)
372     Объявляет — PACK_END PackedPrim.w = Prim.ID;
375     Ветка препроцессора — #elif TILE_PRIM_PACK == TILE_PRIM_PACK_16NDWS_0Z
389       Записывает в PackedPrim.x значение 0
390       Обновляет PackedPrim.x операцией |= с asuint(Prim.N.y) & 0x80000000u
391       Обновляет PackedPrim.x операцией |= с f32tof16(Prim.W_Min) << 16
392       Обновляет PackedPrim.x операцией |= с f32tof16(Prim.N.x)
393       Записывает в PackedPrim.y значение 0
394       Обновляет PackedPrim.y операцией |= с f32tof16(Prim.W_Max) << 16
395       Обновляет PackedPrim.y операцией |= с f32tof16(Prim.D_N)
396       Записывает в PackedPrim.z значение 0
397       Обновляет PackedPrim.z операцией |= с f32tof16(Prim.S_Min) << 16
398       Обновляет PackedPrim.z операцией |= с f32tof16(Prim.S_Max)
399       Записывает в PackedPrim.w значение Prim.ID
401       Ветка препроцессора — #else
402         Операция — #error TILE_PRIM_PACK missing
405 Возвращает PackedPrim
```

<a id="sym-925178"></a>

## TilePrimitiveUnpack

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 408 · function

```
FTilePrimitive TilePrimitiveUnpack(uint4 PackedPrim)
```

AST с фрагментами · строки 408–485

```
410 Объявляет — const float SQRT2 = sqrt(2.0);
411 Объявляет — const float REACH = 0.5 * SQRT2;
412 Объявляет — const float COVER = 5.0 / TILE_WIDTH;
414 Объявляет — FTilePrimitive Prim;
416 Ветка препроцессора — #if TILE_PRIM_PACK == TILE_PRIM_PACK_16NW_8Wx_10Dx_7S_16Z
418   Объявляет — float N_x = f16tof32(PackedPrim.x);
419   Объявляет — float N_y = sqrt(1.0 - N_x * N_x);
419   Записывает в N_y значение asfloat(asuint(N_y) | (PackedPrim.x & 0x80000000u))
421   Объявляет — float E_Hi = f16tof32((PackedPrim.x >> 16) & 0x7FFFu);
422   Объявляет — float E_Lo;
423   Объявляет — uint E_Sel;
425   Записывает в Prim.N значение float2(N_x, N_y)
426   Записывает в Prim.N_Perp значение float2(-N_y, N_x)
427   Объявляет — PACK_BEGIN E_Sel = PACK_DEC_FLAGS(PACKBITS_W_SEL, PackedPrim.y);
429   Записывает в E_Lo значение PACK_DEC_UNORM(PACKBITS_W_LO, PackedPrim.y) * E_Hi
430   Записывает в Prim.D_N значение PACK_DEC_RANGE(PACKBITS_D_N, PackedPrim.y, -E_Hi, REACH) + E_Hi
430   Записывает в Prim.D_N значение asfloat(asuint(Prim.D_N) | (PackedPrim.z & 0x80000000u))
431   Записывает в Prim.S_Min значение PACK_DEC_SDIST(PACKBITS_S_MIN, PackedPrim.y, REACH + COVER)
432   Записывает в Prim.S_Max значение PACK_DEC_SDIST(PACKBITS_S_MAX, PackedPrim.y, REACH + COVER)
433   Объявляет — PACK_END Prim.Z_Min = f16tof32((PackedPrim.z >> 16) & 0x7FFFu);
435   Записывает в Prim.Z_Max значение f16tof32(PackedPrim.z)
436   Записывает в Prim.W_Min значение 2.0 * (E_Sel ? E_Lo : E_Hi)
437   Записывает в Prim.W_Max значение 2.0 * (E_Sel ? E_Hi : E_Lo)
438   Записывает в Prim.ID значение PackedPrim.w
440   Ветка препроцессора — #elif TILE_PRIM_PACK == TILE_PRIM_PACK_16NDW_6S_10Z
442     Объявляет — float N_x = f16tof32(PackedPrim.x);
443     Объявляет — float N_y = sqrt(1.0 - N_x * N_x);
443     Записывает в N_y значение asfloat(asuint(N_y) | (PackedPrim.x & 0x80000000u))
445     Записывает в Prim.N значение float2(N_x, N_y)
446     Записывает в Prim.N_Perp значение float2(-N_y, N_x)
447     Записывает в Prim.D_N значение f16tof32(PackedPrim.y)
448     Объявляет — PACK_BEGIN Prim.S_Min = PACK_DEC_SDIST(PACKBITS_S_MIN, PackedPrim.z, REACH + COVER);
450     Записывает в Prim.S_Max значение PACK_DEC_SDIST(PACKBITS_S_MAX, PackedPrim.z, REACH + COVER)
451     Записывает в Prim.Z_Min значение PACK_DEC_UNORM(PACKBITS_Z_MIN, PackedPrim.z)
452     Записывает в Prim.Z_Max значение PACK_DEC_UNORM(PACKBITS_Z_MAX, PackedPrim.z)
453     Объявляет — PACK_END Prim.W_Min = f16tof32((PackedPrim.x >> 16) & 0x7FFFu);
455     Записывает в Prim.W_Max значение f16tof32(PackedPrim.y >> 16)
456     Записывает в Prim.ID значение PackedPrim.w
458     Ветка препроцессора — #elif TILE_PRIM_PACK == TILE_PRIM_PACK_16NDWS_0Z
460       Объявляет — float N_x = f16tof32(PackedPrim.x);
461       Объявляет — float N_y = sqrt(1.0 - N_x * N_x);
461       Записывает в N_y значение asfloat(asuint(N_y) | (PackedPrim.x & 0x80000000u))
463       Записывает в Prim.N значение float2(N_x, N_y)
464       Записывает в Prim.N_Perp значение float2(-N_y, N_x)
465       Записывает в Prim.D_N значение f16tof32(PackedPrim.y)
466       Записывает в Prim.S_Min значение f16tof32(PackedPrim.z >> 16)
467       Записывает в Prim.S_Max значение f16tof32(PackedPrim.z)
468       Записывает в Prim.Z_Min значение 1.0
469       Записывает в Prim.Z_Max значение 1.0
470       Записывает в Prim.W_Min значение f16tof32((PackedPrim.x >> 16) & 0x7FFFu)
471       Записывает в Prim.W_Max значение f16tof32(PackedPrim.y >> 16)
472       Записывает в Prim.ID значение PackedPrim.w
474       Ветка препроцессора — #else
475         Операция — #error TILE_PRIM_PACK missing
478 Ветка препроцессора — #if TILE_PRIM_ENCODE_REL_DEPTH
479   Объявляет — const FMinMaxZ MinMaxZ = GetTileMinMaxZ();
480   Записывает в Prim.Z_Min значение Prim.Z_Min * MinMaxZ.RangeZ + MinMaxZ.MinZ
481   Записывает в Prim.Z_Max значение Prim.Z_Max * MinMaxZ.RangeZ + MinMaxZ.MinZ
484 Возвращает Prim
```

<a id="sym-925179"></a>

## TilePrimitivePrepare

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 487 · function

```
bool TilePrimitivePrepare(int i,int j,FCurveSegment Seg,inout FTilePrimitive Prim)
```

AST · строки 487–567

```
489 Объявляет — float2 Q = float2(j, i) + float2(0.5, 0.5);
490 Объявляет — float2 R = Seg.PosB.xy - Seg.PosA.xy;
491 Объявляет — float2 V = Seg.PosA.xy - Q;
494 Объявляет — float L = length(R);
495 Объявляет — float L_Inv = 1.0 / max(1e-7, L);
498 Объявляет — float2 N_Perp = R * L_Inv;
499 Объявляет — float2 N = float2(-N_Perp.y, N_Perp.x);
501 Ветка препроцессора — #if TILE_PRIM_PACK == TILE_PRIM_PACK_16NW_8Wx_10Dx_7S_16Z || \
505   Объявляет — float D_Perp = dot(V, N_Perp);
506   Объявляет — float D_Perp_Support = abs(N.x) + abs(N.y);
509   Объявляет — float S_Min = max(-D_Perp_Support, D_Perp);
510   Объявляет — float S_Max = min( D_Perp_Support, D_Perp + L);
513   Если (WaveActiveAnyTrue(S_Min < S_Max))
515     Объявляет — float T_Min = (S_Min - D_Perp) * L_Inv;
516     Объявляет — float T_Max = (S_Max - D_Perp) * L_Inv;
519     Объявляет — float W_Dif = Seg.WidthB - Seg.WidthA;
520     Объявляет — float W_Min = W_Dif * T_Min + Seg.WidthA;
521     Объявляет — float W_Max = W_Dif * T_Max + Seg.WidthA;
524     Объявляет — float Z_Dif = Seg.PosB.z - Seg.PosA.z;
525     Объявляет — float Z_Min = Z_Dif * T_Min + Seg.PosA.z;
526     Объявляет — float Z_Max = Z_Dif * T_Max + Seg.PosA.z;
529     Записывает в Prim.N значение N
530     Записывает в Prim.N_Perp значение N_Perp
531     Записывает в Prim.D_N значение dot(V, N)
532     Записывает в Prim.S_Min значение S_Min
533     Записывает в Prim.S_Max значение S_Max
534     Записывает в Prim.Z_Min значение Z_Min
535     Записывает в Prim.Z_Max значение Z_Max
536     Записывает в Prim.W_Min значение W_Min
537     Записывает в Prim.W_Max значение W_Max
538     Записывает в Prim.ID значение Seg.ID
542   Возвращает (S_Min < S_Max)
544   Ветка препроцессора — #elif TILE_PRIM_PACK == TILE_PRIM_PACK_16NDWS_0Z
547     Объявляет — float D_Perp = dot(V, N_Perp);
550     Записывает в Prim.N значение N
551     Записывает в Prim.N_Perp значение N_Perp
552     Записывает в Prim.D_N значение dot(V, N)
553     Записывает в Prim.S_Min значение D_Perp
554     Записывает в Prim.S_Max значение D_Perp + L
555     Записывает в Prim.Z_Min значение 0.0
556     Записывает в Prim.Z_Max значение 0.0
557     Записывает в Prim.W_Min значение Seg.WidthA
558     Записывает в Prim.W_Max значение Seg.WidthB
559     Записывает в Prim.ID значение Seg.ID
562     Возвращает true
564     Ветка препроцессора — #else
565       Операция — #error TILE_PRIM_PACK missing
```

<a id="sym-925180"></a>

## TilePrimitiveResolve

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 569 · function

```
void TilePrimitiveResolve(FTilePrimitive Prim,float2 V,out float3 V_Pos,out float2 V_Ext)
```

AST · строки 569–583

```
571 Объявляет — float S_Len = Prim.S_Max - Prim.S_Min;
572 Объявляет — float S_Ext = 0.5 * S_Len;
574 Объявляет — float V_S = Prim.S_Min + S_Ext + dot(V, Prim.N_Perp);
575 Объявляет — float V_T = saturate((S_Ext - V_S) / S_Len);
577 Записывает в V_Pos.x значение Prim.D_N - dot(V, Prim.N)
578 Записывает в V_Pos.y значение V_S
579 Записывает в V_Pos.z значение lerp(Prim.Z_Min, Prim.Z_Max, V_T)
581 Записывает в V_Ext.x значение lerp(Prim.W_Min, Prim.W_Max, V_T) * 0.5
582 Записывает в V_Ext.y значение S_Ext
```

<a id="sym-925181"></a>

## RasterizeSegmentSorted

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 596 · function

```
void RasterizeSegmentSorted(float2 P_0,float2 P_1,float w_0,float w_1,FRasterOp RasterOp)
```

AST · строки 596–692

```
599 Объявляет — float2 R = P_1 - P_0;
600 Объявляет — float2 N = normalize(R);
601 Объявляет — float2 N_abs = abs(N);
603 Объявляет — float d_tile = 0.5 * (N_abs.x + N_abs.y);
604 Объявляет — float d_cons = bConservative ? d_tile : 0.0;
606 Объявляет — float E = 1e-6;
607 Объявляет — float E_x = E * abs(R.x + 2.0 * d_cons * N.x);
608 Объявляет — float N_y_rcp = (N.y == 0.0 ? rcp(E) : rcp(N.y));
610 Объявляет — float b = N.x * N_y_rcp;
611 Объявляет — float w = 0.5 * max(w_0, w_1);
612 Объявляет — float s = (w + d_cons) * N_y_rcp * 2.0;
613 Объявляет — float h = (w + d_cons) * N.x;
614 Объявляет — float h_abs = abs(h);
617 Объявляет — float Y_0 = P_0.y - h_abs - (d_cons * N.y) - 0.5;
618 Объявляет — float Y_1 = P_1.y + h_abs + (d_cons * N.y) - 0.5;
620 Объявляет — float S_inc = b;
621 Объявляет — float S_0 = P_0.x - S_inc * h_abs - (d_cons * N.x) - 0.5 * s;
623 Объявляет — float S_1 = S_0;
625 Объявляет — float K_inc = (h == 0.0 ? 0.0 : -1.0 / (2.0 * h));
626 Объявляет — float K_0 = 0.0 - K_inc * h * (2.0 - abs(K_inc) * (Y_1 - Y_0 + E_x));
628 Объявляет — float K_1 = 1.0 - K_0;
630 Ветка препроцессора — #if RASTER_DEBUG
631   Объявляет — uint init_S_0 = asuint(S_0);
632   Объявляет — uint init_S_1 = asuint(S_1);
633   Объявляет — uint init_K_0 = asuint(K_0);
634   Объявляет — uint init_K_1 = asuint(K_1);
638 Ветка препроцессора — #if RASTER_CLAMP
639   Объявляет — int I_0 = max(floor(P_0.y - (w * N_abs.x)), 0);
640   Объявляет — int I_1 = min(floor(P_1.y + (w * N_abs.x)), NumTilesY - 1);
641   Ветка препроцессора — #else
642     Объявляет — int I_0 = floor(P_0.y - (w * N_abs.x));
643     Объявляет — int I_1 = floor(P_1.y + (w * N_abs.x));
646 Обновляет S_0 операцией += с (S_inc * I_0) - (S_inc * (Y_0)) + 0.5
647 Обновляет S_1 операцией += с (S_inc * I_0) - (S_inc * (Y_0)) - 0.5
648 Обновляет K_0 операцией += с (K_inc * I_0) - (K_inc * (Y_0 + Y_1 + E_x) / 2.0)
649 Обновляет K_1 операцией += с (K_inc * I_0) - (K_inc * (Y_0 + Y_1 + E_x) / 2.0)
651 Цикл — for (int i = I_0; i <= I_1; i++)
659   Объявляет — float x_0 = S_0 + s * saturate(K_0);
660   Объявляет — float x_1 = S_1 + s * saturate(K_1);
662   Ветка препроцессора — #if RASTER_CLAMP
663     Объявляет — int J_0 = max(floor(x_0), 0);
664     Объявляет — int J_1 = min(floor(x_1), NumTilesX - 1);
665     Ветка препроцессора — #else
666       Объявляет — int J_0 = floor(x_0);
667       Объявляет — int J_1 = floor(x_1);
670   Ветка препроцессора — #if RASTER_DEBUG
671     Вызывает InterlockedAdd(RWTileCount[(i - I_0) * 8 + 0], I_0)
672     Вызывает InterlockedAdd(RWTileCount[(i - I_0) * 8 + 1], I_1)
673     Вызывает InterlockedAdd(RWTileCount[(i - I_0) * 8 + 2], J_0)
674     Вызывает InterlockedAdd(RWTileCount[(i - I_0) * 8 + 3], J_1)
676     Вызывает InterlockedAdd(RWTileCount[(i - I_0) * 8 + 4], init_S_0)
677     Вызывает InterlockedAdd(RWTileCount[(i - I_0) * 8 + 5], init_S_1)
678     Вызывает InterlockedAdd(RWTileCount[(i - I_0) * 8 + 6], init_K_0)
679     Вызывает InterlockedAdd(RWTileCount[(i - I_0) * 8 + 7], init_K_1)
680     Ветка препроцессора — #else
681       Цикл — for (int j = J_0; j <= J_1; j++)
683         Вызывает RasterOp(i, j)
687   Обновляет S_0 операцией += с S_inc
688   Обновляет S_1 операцией += с S_inc
689   Обновляет K_0 операцией += с K_inc
690   Обновляет K_1 операцией += с K_inc
```

<a id="sym-925182"></a>

## RasterizeSegmentSorted

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 695 · function

```
void RasterizeSegmentSorted(FCurveSegment Seg,FRasterOp RasterOp)
```

AST · строки 695–698

```
697 Вызывает RasterizeSegmentSorted<bConservative>(Seg.PosA.xy, Seg.PosB.xy, Seg.WidthA, Seg.WidthB, RasterOp)
```

<a id="sym-925183"></a>

## RasterizeSegment

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 703 · function

```
void RasterizeSegment(float2 P_0,float2 P_1,float w_0,float w_1,FRasterOp RasterOp)
```

AST · строки 703–714

```
706 Если (P_0.y > P_1.y)
708   Вызывает Swap(P_0, P_1)
709   Вызывает Swap(w_0, w_1)
713 Вызывает RasterizeSegmentSorted<bConservative>(P_0, P_1, w_0, w_1, RasterOp)
```

<a id="sym-925184"></a>

## RasterizeSegment

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 717 · function

```
void RasterizeSegment(FCurveSegment Seg,FRasterOp RasterOp)
```

AST · строки 717–720

```
719 Вызывает RasterizeSegment<bConservative>(Seg.PosA.xy, Seg.PosB.xy, Seg.WidthA, Seg.WidthB, RasterOp)
```

<a id="sym-925185"></a>

## ComputeTileIndex

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 729 · function

```
uint ComputeTileIndex(FRaster InRaster,int i,int j)
```

AST · строки 729–757

```
731 Объявляет — uint OutTileIndex = INVALID_TILE_INDEX;
733 Ветка препроцессора — #if defined(VIRTUAL_TEXTURE_TARGET) && VIRTUAL_TEXTURE_TARGET
734   Объявляет — const uint2 PixelPos = uint2(j, i) * TILE_WIDTH;
735   Объявляет — const float2 vTranslation = 0;
736   Объявляет — FVisBufferPixel Pixel = CreateVisBufferPixel(PixelPos + vTranslation, 1 /*SourcePixelValue*/, 1 /*DeviceZ*/);
737   Записывает в Pixel.PhysicalPosition значение uint3(Pixel.Position, InRaster.ArrayIndex)
739   Объявляет — bool bWrite = true;
740   Если ( !InRaster.bSinglePage )
742     Объявляет — FCachedPageTable PageTranslation;
743     Если (!PageTranslation(Pixel))
745       Записывает в bWrite значение false
748   Объявляет — const uint2 WritePixelPos = Pixel.PhysicalPosition.xy;
749   Объявляет — const uint2 WriteTilePos = WritePixelPos / TILE_WIDTH;
750   Объявляет — const uint WriteTileIndex = WriteTilePos.x + WriteTilePos.y * NumTilesX;
751   Записывает в OutTileIndex значение bWrite ? WriteTileIndex : INVALID_TILE_INDEX
752   Ветка препроцессора — #else
753     Записывает в OutTileIndex значение i * NumTilesX + j
756 Возвращает OutTileIndex
```

<a id="sym-925186"></a>

## FRasterOpTileCount::operator ()

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 764 · function

```
void FRasterOpTileCount::operator ()(int i,int j)
```

AST · строки 764–784

```
766 Объявляет — const uint TileIndex = ComputeTileIndex(Raster, i, j);
768 Ветка препроцессора — #if RASTER_BATCH_ALLOC
769   Объявляет — uint4 TileLaneMask = WaveMatch(TileIndex);
770   Объявляет — int4 TileLaneHi4 = firstbithigh(TileLaneMask) | uint4(0, 0x20, 0x40, 0x60);
771   Объявляет — uint TileLaneHi = (uint)max(max3(TileLaneHi4.x, TileLaneHi4.y, TileLaneHi4.z), TileLaneHi4.w);
772   Объявляет — uint TileLaneOffset = WaveMultiPrefixCountBits(true, TileLaneMask);
774   Если (WaveGetLaneIndex() == TileLaneHi && TileIndex != INVALID_TILE_INDEX)
776     Вызывает InterlockedAdd(RWTileCount[TileIndex], TileLaneOffset + 1)
778   Ветка препроцессора — #else
779     Если (TileIndex != INVALID_TILE_INDEX)
781       Вызывает InterlockedAdd(RWTileCount[TileIndex], 1)
```

<a id="sym-925187"></a>

## FRasterOpTileWrite::operator ()

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 792 · function

```
void FRasterOpTileWrite::operator ()(int i,int j)
```

AST с фрагментами · строки 792–860

```
794 Объявляет — FTilePrimitive Prim = (FTilePrimitive)0;
797 Если (TilePrimitivePrepare(i, j, Seg, Prim))
799   Объявляет — const uint TileIndex = ComputeTileIndex(Raster, i, j);
800   Объявляет — const bool bValid = TileIndex != INVALID_TILE_INDEX;
802   Объявляет — uint TileDataBegin = 0;
803   Объявляет — uint TileDataWrite = 0;
805   Ветка препроцессора — #if RASTER_BATCH_ALLOC
806     Объявляет — uint TileLaneHi;
808     Объявляет — uint4 TileLaneMask = WaveMatch(TileIndex);
809     Объявляет — int4 TileLaneHi4 = firstbithigh(TileLaneMask) | uint4(0, 0x20, 0x40, 0x60);
810     Записывает в TileLaneHi значение (uint)max(max3(TileLaneHi4.x, TileLaneHi4.y, TileLaneHi4.z), TileLaneHi4.w)
811     Объявляет — uint TileLaneOffset = WaveMultiPrefixCountBits(true, TileLaneMask);
813     Если (WaveGetLaneIndex() == TileLaneHi && bValid)
815       Вызывает InterlockedAdd(RWTileCount[TileIndex], TileLaneOffset + 1, TileDataWrite)
818     Объявляет — uint TileOffsetValue = INVALID_TILE_INDEX;
819     Если (bValid)
821       Записывает в TileOffsetValue значение TileOffset[TileIndex]
823     Записывает в TileDataBegin значение WaveReadLaneAt(TileOffsetValue, TileLaneHi)
824     Записывает в TileDataWrite значение WaveReadLaneAt(TileDataWrite, TileLaneHi)
825     Обновляет TileDataWrite операцией += с TileLaneOffset
828     Ветка препроцессора — #else
829       Если (bValid)
831         Записывает в TileDataBegin значение TileOffset[TileIndex]
832         Вызывает InterlockedAdd(RWTileCount[TileIndex], 1, TileDataWrite)
836   Если (bValid)
839     Объявляет — uint WriteLimit = TileDataWrite >> 16;
840     Объявляет — uint WriteIndex = TileDataWrite & 0xFFFFu;
843     Если (WriteIndex < WriteLimit)
845       Записывает в RWTileSegment[TileDataBegin + WriteIndex] значение TilePrimitivePack(Prim)
847     Ветка препроцессора — #if RASTER_BATCH_ALLOC
848       Объявляет — else if (WaveGetLaneIndex() == TileLaneHi)
850       Вызывает InterlockedMin(RWTileCount[TileIndex], WriteLimit << 16 | WriteLimit)
852       Ветка препроцессора — #else
853         Операция — else { InterlockedMin(RWTileCount[TileIndex], WriteLimit << 16 | WriteLimit); }
```

<a id="sym-925188"></a>

## FRasterOpTileWriteConditional::operator ()

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 867 · function

```
void FRasterOpTileWriteConditional::operator ()(int i,int j)
```

AST · строки 867–873

```
869 Объявляет — float TileLODScale = 1.0 / TileHeat.Load(uint3(j, i, 0));
```

<a id="sym-925189"></a>

## SdSegment

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 880 · function

```
float SdSegment(float2 p,float r,float h)
```

AST · строки 880–896

```
882 Ветка препроцессора — #if 0
884   Объявляет — float2 q = float2(0.0, clamp(p.y, -h, h));
885   Возвращает length(p - q) - r
886   Ветка препроцессора — #elif 0
888     Объявляет — float2 d = abs(float2(p.x, p.y)) - float2(r, h);
889     Возвращает min(max(d.x, d.y), 0.0) + length(max(d, 0.0))
890     Ветка препроцессора — #else
892       Объявляет — float dx = abs(p.x) - r;
893       Объявляет — float dy = abs(p.y) - h;
894       Возвращает max(dx, dy)
```

<a id="sym-925190"></a>

## SliceHeightUnitSquare

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 899 · function

```
float SliceHeightUnitSquare(float2 n,float d)
```

AST · строки 899–906

```
901 Объявляет — float a = abs(n.x);
902 Объявляет — float b = abs(n.y);
903 Объявляет — float p = max(a, b);
904 Объявляет — float q = min(a, b);
905 Возвращает max(0.0, min(1.0 / p, (0.5 * (p + q) - abs(d)) / max(p * q, 1e-7)))
```

<a id="sym-925191"></a>

## FPCGHashOp::operator ()

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 915 · function

```
uint FPCGHashOp::operator ()(uint Key)
```

Возвращает результат PCGHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 915–918

```
917 Возвращает PCGHash(Key)
```

<a id="sym-925192"></a>

## BloomFilter

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 926 · function

```
bool BloomFilter(inout uint State[M>>5],uint Key,FHashOp HashOp)
```

AST с фрагментами · строки 926–946

```
928 Объявляет — uint H1 = HashOp(Key);
929 Объявляет — uint H2 = HashOp(Key ^ 0x9e3779b9u) | 1;
931 Объявляет — uint S = 0;
933 Фрагмент с неоднозначным синтаксисом — [unroll]
934 Цикл — for (uint i = 0; i != K; i++)
936   Объявляет — uint Idx = (H1 + i * H2) & (M - 1);
937   Объявляет — uint Bin = Idx >> 5;
938   Объявляет — uint Bit = 1u << (Idx & 31);
940   Обновляет S операцией += с ((State[Bin] & Bit) != 0)
942   Обновляет State[Bin] операцией |= с Bit
945 Возвращает (S == K)
```

<a id="sym-925193"></a>

## ParallelBroadcast

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 997 · function

```
PAR_DECL PAR_UINT ParallelBroadcast(uint x)
```

AST · строки 997–1000

```
999 Возвращает ((PAR_UINT)(x & LANE_MASK)) * LSB
```

<a id="sym-925194"></a>

## ParallelBroadcast

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 1004 · function

```
PAR_DECL PAR_UINT ParallelBroadcast(PAR_UINT,uint x)
```

AST · строки 1004–1007

```
1006 Возвращает ParallelBroadcast<PAR_ARGS>(x)
```

<a id="sym-925195"></a>

## ParallelPack

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 1011 · function

```
PAR_DECL PAR_UINT ParallelPack(uint x[NUM_LANES])
```

AST с фрагментами · строки 1011–1022

```
1013 Объявляет — PAR_UINT a = 0u;
1015 Фрагмент с неоднозначным синтаксисом — [unroll]
1016 Цикл — for (uint i = 0; i != NUM_LANES; i++)
1018   Обновляет a операцией |= с ((PAR_UINT)(x[i] & LANE_MASK)) << (LANE_BITS * (NUM_LANES - i - 1))
1021 Возвращает a
```

<a id="sym-925196"></a>

## ParallelPack

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 1026 · function

```
PAR_DECL PAR_UINT ParallelPack(PAR_UINT,uint x[NUM_LANES])
```

AST · строки 1026–1029

```
1028 Возвращает ParallelPack<PAR_ARGS>(x)
```

<a id="sym-925197"></a>

## ParallelConvert

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 1033 · function

```
PAR_DECL_TO PAR_UINT_TO ParallelConvert(PAR_UINT a)
```

AST с фрагментами · строки 1033–1048

```
1035 Объявляет — PAR_UINT_TO b = 0u;
1037 Объявляет — const uint NUM_LANES_TO = PAR_SPEC_TO::NUM_LANES;
1038 Объявляет — const uint LANE_BITS_TO = PAR_SPEC_TO::LANE_BITS;
1039 Объявляет — const uint LANE_MASK_TO = PAR_SPEC_TO::LANE_MASK & LANE_MASK;
1041 Фрагмент с неоднозначным синтаксисом — [unroll]
1042 Цикл — for (uint i = 0; i != NUM_LANES_TO; i++)
1044   Обновляет b операцией |= с ((PAR_UINT_TO)(a >> (i * LANE_BITS)) & LANE_MASK_TO) << (i * LANE_BITS_TO)
1047 Возвращает b
```

<a id="sym-925198"></a>

## UnmaskedParallelNZ

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 1052 · function

```
PAR_DECL PAR_UINT UnmaskedParallelNZ(PAR_UINT a)
```

AST · строки 1052–1066

```
1054 Ветка препроцессора — #if 1
1057   Объявляет — PAR_UINT c = ((a | MSB) - LSB) | a;
1058   Возвращает c
1059   Ветка препроцессора — #else
1062     Объявляет — PAR_UINT m = ~MSB;
1063     Объявляет — PAR_UINT c = ((a & m) + m) | a | m;
1064     Возвращает c
```

<a id="sym-925199"></a>

## UnmaskedParallelLT

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 1070 · function

```
PAR_DECL PAR_UINT UnmaskedParallelLT(PAR_UINT a,PAR_UINT b)
```

AST · строки 1070–1086

```
1072 Ветка препроцессора — #if 1
1075   Объявляет — PAR_UINT x = ~a;
1076   Объявляет — PAR_UINT c = (x & b) + (((x ^ b) >> 1) & ~MSB);
1077   Возвращает c
1078   Ветка препроцессора — #else
1081     Объявляет — PAR_UINT c = (((a | MSB) - (b & ~MSB)) | (a ^ b)) ^ (a | ~b);
1082     Возвращает c
```

<a id="sym-925200"></a>

## ParallelNZ

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 1090 · function

```
PAR_DECL PAR_UINT ParallelNZ(PAR_UINT a)
```

AST · строки 1090–1090

```
1090 Возвращает UnmaskedParallelNZ<PAR_ARGS>(a) & MSB
```

<a id="sym-925201"></a>

## ParallelEZ

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 1094 · function

```
PAR_DECL PAR_UINT ParallelEZ(PAR_UINT a)
```

AST · строки 1094–1094

```
1094 Возвращает ~UnmaskedParallelNZ<PAR_ARGS>(a) & MSB
```

<a id="sym-925202"></a>

## ParallelNE

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 1098 · function

```
PAR_DECL PAR_UINT ParallelNE(PAR_UINT a,PAR_UINT b)
```

AST · строки 1098–1098

```
1098 Возвращает UnmaskedParallelNZ<PAR_ARGS>(a ^ b) & MSB
```

<a id="sym-925203"></a>

## ParallelEQ

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 1102 · function

```
PAR_DECL PAR_UINT ParallelEQ(PAR_UINT a,PAR_UINT b)
```

AST · строки 1102–1102

```
1102 Возвращает ~UnmaskedParallelNZ<PAR_ARGS>(a ^ b) & MSB
```

<a id="sym-925204"></a>

## ParallelLT

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 1106 · function

```
PAR_DECL PAR_UINT ParallelLT(PAR_UINT a,PAR_UINT b)
```

AST · строки 1106–1106

```
1106 Возвращает UnmaskedParallelLT<PAR_ARGS>(a, b) & MSB
```

<a id="sym-925205"></a>

## ParallelLE

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 1110 · function

```
PAR_DECL PAR_UINT ParallelLE(PAR_UINT a,PAR_UINT b)
```

AST · строки 1110–1110

```
1110 Возвращает ~UnmaskedParallelLT<PAR_ARGS>(b, a) & MSB
```

<a id="sym-925206"></a>

## ParallelGT

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 1114 · function

```
PAR_DECL PAR_UINT ParallelGT(PAR_UINT a,PAR_UINT b)
```

AST · строки 1114–1114

```
1114 Возвращает UnmaskedParallelLT<PAR_ARGS>(b, a) & MSB
```

<a id="sym-925207"></a>

## ParallelGE

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 1118 · function

```
PAR_DECL PAR_UINT ParallelGE(PAR_UINT a,PAR_UINT b)
```

AST · строки 1118–1118

```
1118 Возвращает ~UnmaskedParallelLT<PAR_ARGS>(a, b) & MSB
```

<a id="sym-925208"></a>

## ParallelMax

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 1122 · function

```
PAR_DECL PAR_UINT ParallelMax(PAR_UINT a,PAR_UINT b)
```

AST · строки 1122–1127

```
1124 Объявляет — PAR_UINT h = ParallelLT<PAR_ARGS>(a, b);
1125 Объявляет — PAR_UINT m = (h >> (LANE_BITS - 1)) * LANE_MASK;
1126 Возвращает (a & ~m) | (b & m)
```

<a id="sym-925209"></a>

## ParallelMin

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 1131 · function

```
PAR_DECL PAR_UINT ParallelMin(PAR_UINT a,PAR_UINT b)
```

AST · строки 1131–1136

```
1133 Объявляет — PAR_UINT h = ParallelLT<PAR_ARGS>(a, b);
1134 Объявляет — PAR_UINT m = (h >> (LANE_BITS - 1)) * LANE_MASK;
1135 Возвращает (a & m) | (b & ~m)
```

<a id="sym-925210"></a>

## ParallelSortedInsert

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 1140 · function

```
PAR_DECL PAR_UINT ParallelSortedInsert(PAR_UINT a,uint x)
```

AST · строки 1140–1211

```
1142 Ветка препроцессора — #if 1
1158   Объявляет — PAR_UINT v = ParallelBroadcast<PAR_ARGS>(x);
1159   Объявляет — PAR_UINT hsb_gt = ParallelGT<PAR_ARGS>(a, v);
1161   Объявляет — PAR_UINT m_aa = (hsb_gt >> (LANE_BITS - 1)) * LANE_MASK;
1162   Объявляет — PAR_UINT m_bb = ~m_aa;
1164   Объявляет — PAR_UINT a_aa = (a & m_aa);
1165   Объявляет — PAR_UINT a_bb = (a & m_bb) << LANE_BITS;
1166   Объявляет — PAR_UINT a_xx = ((x & LANE_MASK) * (m_aa + 1));
1168   Возвращает a_aa | a_bb | a_xx
1169   Ветка препроцессора — #elif 0
1186     Объявляет — uint v = ParallelBroadcast(UINT8(x));
1187     Объявляет — uint hsb_gt = ParallelGT(a, v);
1189     Объявляет — uint k = firstbithigh(hsb_gt) + 1;
1190     Объявляет — uint m_aa = ((1u << k) - 1);
1192     Объявляет — uint a_bb_xx = ((((a >> k) << 8) | UINT8(x)) << k);
1193     Объявляет — uint a_aa = (a & m_aa);
1195     Возвращает a_aa | a_bb_xx
1196     Ветка препроцессора — #else
1197       Объявляет — uint v = ParallelBroadcast(UINT8(x));
1198       Объявляет — uint v_gt_hsb = ParallelGT(v, a);
1199       Объявляет — uint v_gt_lsb = v_gt_hsb >> 7;
1201       Объявляет — int i = firstbithigh(v_gt_lsb);
1203       Объявляет — uint m_gt = v_gt_lsb * 0xFFu;
1205       Объявляет — uint a_hi = a & ~m_gt;
1206       Объявляет — uint a_xx = (UINT8(x) << i) & m_gt;
1207       Объявляет — uint a_lo = (a & m_gt) >> 8;
1209       Возвращает a_hi | a_xx | a_lo
```

<a id="sym-925211"></a>

## ParallelSortedInsertWithPayload

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 1215 · function

```
PAR_DECL PAR_UINT ParallelSortedInsertWithPayload(PAR_UINT a,uint x,inout PAR_UINT b,uint y)
```

AST · строки 1215–1234

```
1217 Объявляет — PAR_UINT v = ParallelBroadcast<PAR_ARGS>(x);
1218 Объявляет — PAR_UINT hsb_gt = ParallelGT<PAR_ARGS>(a, v);
1220 Объявляет — PAR_UINT m_aa = (hsb_gt >> (LANE_BITS - 1)) * LANE_MASK;
1221 Объявляет — PAR_UINT m_bb = ~m_aa;
1223 Объявляет — PAR_UINT b_aa = (b & m_aa);
1224 Объявляет — PAR_UINT b_bb = (b & m_bb) << LANE_BITS;
1225 Объявляет — PAR_UINT b_xx = ((y & LANE_MASK) * (m_aa + 1));
1227 Записывает в b значение b_aa | b_bb | b_xx
1229 Объявляет — PAR_UINT a_aa = (a & m_aa);
1230 Объявляет — PAR_UINT a_bb = (a & m_bb) << LANE_BITS;
1231 Объявляет — PAR_UINT a_xx = ((x & LANE_MASK) * (m_aa + 1));
1233 Возвращает a_aa | a_bb | a_xx
```

<a id="sym-925212"></a>

## MultiParallelSortedInsert

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 1237 · function

```
PAR_DECL PAR_UINT4 MultiParallelSortedInsert(PAR_UINT4 a,uint x)
```

AST · строки 1237–1266

```
1239 Объявляет — PAR_UINT4 c = PAR_UINT4( ParallelSortedInsert<PAR_ARGS>(a.x, x), ParallelSortedInsert<PAR_ARGS>(a.y, x), ParallelSortedInsert<PAR_ARGS>(a.z, x), ParallelSortedInsert<PAR_ARGS>(a.w, x) );
1258 Объявляет — static const uint POS_HI = firstbithigh(LSB);
1260 Объявляет — PAR_UINT3 m_drop = (c.xyz > a.xyz) * LANE_MASK;
1261 Объявляет — PAR_UINT3 a_drop = (a.xyz >> POS_HI) & m_drop;
1263 Записывает в a значение PAR_UINT4(c.x, (c.yzw & ~m_drop) | a_drop)
1265 Возвращает a
```

<a id="sym-925213"></a>

## MultiParallelSortedInsertWithPayload

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 1269 · function

```
PAR_DECL PAR_UINT4 MultiParallelSortedInsertWithPayload(PAR_UINT4 a,uint x,inout PAR_UINT4 b,uint y)
```

AST · строки 1269–1288

```
1271 Объявляет — PAR_UINT4 d = b;
1272 Объявляет — PAR_UINT4 c = PAR_UINT4( ParallelSortedInsertWithPayload<PAR_ARGS>(a.x, x, d.x, y), ParallelSortedInsertWithPayload<PAR_ARGS>(a.y, x, d.y, y), ParallelSortedInsertWithPayload<PAR_ARGS>(a.z, x, d.z, y), ParallelSortedInsertWithPayload<PAR_ARGS>(a.w, x, d.w, y));
1278 Объявляет — static const uint POS_HI = firstbithigh(LSB);
1280 Объявляет — PAR_UINT3 m_drop = (c.xyz > a.xyz) * LANE_MASK;
1281 Объявляет — PAR_UINT3 b_drop = (b.xyz >> POS_HI) & m_drop;
1282 Объявляет — PAR_UINT3 a_drop = (a.xyz >> POS_HI) & m_drop;
1284 Записывает в b значение PAR_UINT4(d.x, (d.yzw & ~m_drop) | b_drop)
1285 Записывает в a значение PAR_UINT4(c.x, (c.yzw & ~m_drop) | a_drop)
1287 Возвращает a
```

<a id="sym-925214"></a>

## FParallel8xU4::Pack

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 1384 · function

```
uint FParallel8xU4::Pack(uint x,uint y,uint z,uint w,uint a,uint b,uint c,uint d)
```

AST · строки 1384–1391

```
1386 Возвращает (x & FLayout::LANE_MASK) << 28 | (y & FLayout::LANE_MASK) << 24 | (z & FLayout::LANE_MASK) << 20 | (w & FLayout::LANE_MASK) << 16 | (a & FLayout::LANE_MASK) << 12 | (b & FLayout::LANE_MASK) << 8 | (c & FLayout::LANE_MASK) << 4 | (d & FLayout::LANE_MASK)
```

<a id="sym-925215"></a>

## FParallel4xU8::Pack

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 1408 · function

```
uint FParallel4xU8::Pack(uint x,uint y,uint z,uint w)
```

AST · строки 1408–1415

```
1410 Возвращает (x & FLayout::LANE_MASK) << 24 | (y & FLayout::LANE_MASK) << 16 | (z & FLayout::LANE_MASK) << 8 | (w & FLayout::LANE_MASK)
```

<a id="sym-925216"></a>

## FParallel8xU8::Pack

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 1432 · function

```
uint64_t FParallel8xU8::Pack(uint x,uint y,uint z,uint w,uint a,uint b,uint c,uint d)
```

AST · строки 1432–1446

```
1434 Объявляет — uint64_t xyzw = (x & FLayout::LANE_MASK) << 24 | (y & FLayout::LANE_MASK) << 16 | (z & FLayout::LANE_MASK) << 8 | (w & FLayout::LANE_MASK);
1439 Объявляет — uint64_t abcd = (a & FLayout::LANE_MASK) << 24 | (b & FLayout::LANE_MASK) << 16 | (c & FLayout::LANE_MASK) << 8 | (d & FLayout::LANE_MASK);
1445 Возвращает xyzw << 32 | abcd
```

<a id="sym-925217"></a>

## FParallel4xU16::Pack

Shaders/Private/Nanite/NaniteCurveCommon.ush, строка 1463 · function

```
uint64_t FParallel4xU16::Pack(uint x,uint y,uint z,uint w)
```

AST · строки 1463–1473

```
1465 Объявляет — uint64_t xy = (x & FLayout::LANE_MASK) << 16 | (y & FLayout::LANE_MASK);
1468 Объявляет — uint64_t zw = (z & FLayout::LANE_MASK) << 16 | (w & FLayout::LANE_MASK);
1472 Возвращает xy << 32 | zw
```

<a id="sym-925218"></a>

## GetHWClusterCounterIndex

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 37 · function

```
uint GetHWClusterCounterIndex(uint InRenderFlags)
```

AST · строки 37–46

```
40 Ветка препроцессора — #ifdef NANITE_HW_COUNTER_INDEX
41   Возвращает NANITE_HW_COUNTER_INDEX
42   Ветка препроцессора — #else
44     Возвращает CondMask(InRenderFlags & (NANITE_RENDER_FLAG_MESH_SHADER | NANITE_RENDER_FLAG_PRIMITIVE_SHADER), 4u, 5u)
```

<a id="sym-925219"></a>

## WaveReadLaneAt

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 321 · function

```
FInstanceDynamicData WaveReadLaneAt(FInstanceDynamicData In,uint SrcIndex)
```

AST · строки 321–330

```
323 Объявляет — FInstanceDynamicData Result;
325 Записывает в Result.LocalToTranslatedWorld значение WaveReadLaneAtMatrix(In.LocalToTranslatedWorld, SrcIndex)
326 Записывает в Result.PrevLocalToTranslatedWorld значение WaveReadLaneAtMatrix(In.PrevLocalToTranslatedWorld, SrcIndex)
327 Записывает в Result.bHasMoved значение WaveReadLaneAt(In.bHasMoved, SrcIndex)
329 Возвращает Result
```

<a id="sym-925220"></a>

## IsPixelInRect

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 333 · function

```
bool IsPixelInRect(int2 PixelCoord,int4 Rect)
```

AST · строки 333–336

```
335 Возвращает all(PixelCoord >= Rect.xy) && all(PixelCoord < Rect.zw)
```

<a id="sym-925221"></a>

## ClipZFromLinearZ

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 338 · function

```
float ClipZFromLinearZ(FNaniteView NaniteView,float LinearZ)
```

AST · строки 338–341

```
340 Возвращает LinearZ * NaniteView.ViewToClip[2][2] + NaniteView.ViewToClip[3][2]
```

<a id="sym-925222"></a>

## PackPoolClusterRef

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 344 · function

```
uint PackPoolClusterRef(uint PageIndex,uint ClusterIndex)
```

AST · строки 344–350

```
346 Объявляет — const uint MaxStreamingPages = PageConstants.y;
347 Возвращает (min(PageIndex, MaxStreamingPages) << NANITE_STREAMING_PAGE_MAX_CLUSTERS_BITS) + ((uint)max((int)PageIndex - (int)MaxStreamingPages, 0) << NANITE_ROOT_PAGE_MAX_CLUSTERS_BITS) + ClusterIndex
```

<a id="sym-925223"></a>

## UnpackPoolClusterRef

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 352 · function

```
void UnpackPoolClusterRef(uint PackedClusterRef,inout uint PageIndex,inout uint ClusterIndex)
```

AST · строки 352–367

```
354 Объявляет — const uint MaxStreamingPages = PageConstants.y;
355 Объявляет — const uint MaxStreamingClusters = MaxStreamingPages << NANITE_STREAMING_PAGE_MAX_CLUSTERS_BITS;
356 Если (PackedClusterRef < MaxStreamingClusters)
358   Записывает в PageIndex значение PackedClusterRef >> NANITE_STREAMING_PAGE_MAX_CLUSTERS_BITS
359   Записывает в ClusterIndex значение PackedClusterRef & ((1u << NANITE_STREAMING_PAGE_MAX_CLUSTERS_BITS) - 1u)
361 Иначе
363   Обновляет PackedClusterRef операцией -= с MaxStreamingClusters
364   Записывает в PageIndex значение MaxStreamingPages + (PackedClusterRef >> NANITE_ROOT_PAGE_MAX_CLUSTERS_BITS)
365   Записывает в ClusterIndex значение PackedClusterRef & ((1u << NANITE_ROOT_PAGE_MAX_CLUSTERS_BITS) - 1u)
```

<a id="sym-925224"></a>

## PackVisibleCluster

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 369 · function

```
uint4 PackVisibleCluster(FVisibleCluster VisibleCluster,bool bHasPageData)
```

AST · строки 369–395

```
371 Объявляет — uint4 RawData = 0;
372 Объявляет — uint BitPos = 0;
374 Объявляет — const uint PackedClusterRef = PackPoolClusterRef(VisibleCluster.PageIndex, VisibleCluster.ClusterIndex);
376 Вызывает WriteBits(RawData, BitPos, VisibleCluster.Flags, NANITE_NUM_CULLING_FLAG_BITS)
377 Вызывает WriteBits(RawData, BitPos, VisibleCluster.ViewId, NANITE_MAX_VIEWS_PER_CULL_RASTERIZE_PASS_BITS)
378 Вызывает WriteBits(RawData, BitPos, VisibleCluster.InstanceId, NANITE_MAX_INSTANCES_BITS)
379 Вызывает WriteBits(RawData, BitPos, PackedClusterRef, NANITE_POOL_CLUSTER_REF_BITS)
380 Ветка препроцессора — #if NANITE_EXTENDED_VISIBLE_CLUSTERS
381   Вызывает WriteBits(RawData, BitPos, VisibleCluster.AssemblyTransformIndex, NANITE_ASSEMBLY_TRANSFORM_INDEX_BITS)
382   Вызывает WriteBits(RawData, BitPos, VisibleCluster.DepthBucket, NANITE_NUM_DEPTH_BUCKETS_PER_BLOCK_BITS)
386 Если (bHasPageData)
388   Вызывает WriteBits(RawData, BitPos, VisibleCluster.vPage.x, 13)
389   Вызывает WriteBits(RawData, BitPos, VisibleCluster.vPage.y, 13)
390   Объявляет — uint2 Delta = (VisibleCluster.vPageEnd - VisibleCluster.vPage) & 0x7;
391   Вызывает WriteBits(RawData, BitPos, Delta.x, 3)
392   Вызывает WriteBits(RawData, BitPos, Delta.y, 3)
394 Возвращает RawData
```

<a id="sym-925225"></a>

## UnpackVisibleCluster

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 397 · function

```
FVisibleCluster UnpackVisibleCluster(uint4 RawData,bool bHasPageData=false)
```

AST · строки 397–429

```
399 Объявляет — uint BitPos = 0;
400 Объявляет — FVisibleCluster VisibleCluster;
401 Записывает в VisibleCluster.Flags значение ReadBits( RawData, BitPos, NANITE_NUM_CULLING_FLAG_BITS )
402 Записывает в VisibleCluster.ViewId значение ReadBits( RawData, BitPos, NANITE_MAX_VIEWS_PER_CULL_RASTERIZE_PASS_BITS )
403 Записывает в VisibleCluster.InstanceId значение ReadBits( RawData, BitPos, NANITE_MAX_INSTANCES_BITS )
404 Объявляет — const uint PackedClusterRef = ReadBits( RawData, BitPos, NANITE_POOL_CLUSTER_REF_BITS );
405 Ветка препроцессора — #if NANITE_EXTENDED_VISIBLE_CLUSTERS
406   Записывает в VisibleCluster.AssemblyTransformIndex значение ReadBits( RawData, BitPos, NANITE_ASSEMBLY_TRANSFORM_INDEX_BITS )
407   Записывает в VisibleCluster.DepthBucket значение ReadBits( RawData, BitPos, NANITE_NUM_DEPTH_BUCKETS_PER_BLOCK_BITS )
408   Ветка препроцессора — #else
409     Записывает в VisibleCluster.AssemblyTransformIndex значение NANITE_MAX_ASSEMBLY_TRANSFORMS
410     Записывает в VisibleCluster.DepthBucket значение 0
413 Вызывает UnpackPoolClusterRef( PackedClusterRef, VisibleCluster.PageIndex, VisibleCluster.ClusterIndex )
415 Если ( bHasPageData )
417   Записывает в VisibleCluster.vPage.x значение ReadBits( RawData, BitPos, 13 )
418   Записывает в VisibleCluster.vPage.y значение ReadBits( RawData, BitPos, 13 )
419   Записывает в VisibleCluster.vPageEnd.x значение ReadBits( RawData, BitPos, 3 )
420   Записывает в VisibleCluster.vPageEnd.y значение ReadBits( RawData, BitPos, 3 )
421   Обновляет VisibleCluster.vPageEnd операцией += с VisibleCluster.vPage
423 Иначе
425   Записывает в VisibleCluster.vPage значение 0
428 Возвращает VisibleCluster
```

<a id="sym-925226"></a>

## GetVisibleCluster

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 431 · function

```
FVisibleCluster GetVisibleCluster(ByteAddressBuffer VisibleClusters,uint ClusterIdx,bool bHasPageData=false)
```

AST · строки 431–447

```
433 Объявляет — uint4 RawData;
434 Ветка препроцессора — #if NANITE_EXTENDED_VISIBLE_CLUSTERS
435   Если ( bHasPageData )
436     Записывает в RawData значение VisibleClusters.Load4( ClusterIdx * 16 )
437   Иначе
438     Записывает в RawData значение uint4( VisibleClusters.Load3( ClusterIdx * 12 ), 0 )
439   Ветка препроцессора — #else
440     Если ( bHasPageData )
441       Записывает в RawData значение uint4( VisibleClusters.Load3( ClusterIdx * 12 ), 0 )
442     Иначе
443       Записывает в RawData значение uint4( VisibleClusters.Load2( ClusterIdx * 8 ), 0, 0 )
446 Возвращает UnpackVisibleCluster(RawData, bHasPageData)
```

<a id="sym-925227"></a>

## GetVisibleCluster

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 449 · function

```
FVisibleCluster GetVisibleCluster(uint ClusterIdx,bool bHasPageData)
```

AST · строки 449–456

```
451 Ветка препроцессора — #if NANITE_USE_RAYTRACING_UNIFORM_BUFFER
452   Возвращает (FVisibleCluster)0
453   Ветка препроцессора — #else
454     Возвращает GetVisibleCluster( VisibleClustersSWHW, ClusterIdx, bHasPageData )
```

<a id="sym-925228"></a>

## GetVisibleCluster

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 458 · function

```
FVisibleCluster GetVisibleCluster(uint ClusterIndex)
```

Возвращает результат GetVisibleCluster с аргументами  ClusterIndex, false . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 458–461

```
460 Возвращает GetVisibleCluster( ClusterIndex, false )
```

<a id="sym-925229"></a>

## IsValidHierarchyAssemblyTransformIndex

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 463 · function

```
bool IsValidHierarchyAssemblyTransformIndex(uint Index)
```

AST · строки 463–471

```
466 Ветка препроцессора — #if NANITE_ASSEMBLY_DATA
467   Возвращает Index < NANITE_HIERARCHY_MAX_ASSEMBLY_TRANSFORMS
468   Ветка препроцессора — #else
469     Возвращает false
```

<a id="sym-925230"></a>

## IsValidAssemblyTransformIndex

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 473 · function

```
bool IsValidAssemblyTransformIndex(uint Index)
```

AST · строки 473–481

```
476 Ветка препроцессора — #if NANITE_ASSEMBLY_DATA
477   Возвращает Index < NANITE_MAX_ASSEMBLY_TRANSFORMS
478   Ветка препроцессора — #else
479     Возвращает false
```

<a id="sym-925231"></a>

## IsAssemblyPartCluster

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 483 · function

```
bool IsAssemblyPartCluster(FVisibleCluster VisibleCluster)
```

Возвращает результат IsValidAssemblyTransformIndex с аргументами VisibleCluster.AssemblyTransformIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 483–486

```
485 Возвращает IsValidAssemblyTransformIndex(VisibleCluster.AssemblyTransformIndex)
```

<a id="sym-925232"></a>

## UnpackCluster

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 488 · function

```
FCluster UnpackCluster(uint4 ClusterData[NANITE_NUM_PACKED_CLUSTER_FLOAT4S],FPageHeader PageHeader,uint PageBaseAddress,uint LocalClusterIndex,uint ClusterType)
```

AST с фрагментами · строки 488–625

```
490 Объявляет — FCluster Cluster;
491 Записывает в Cluster.PageBaseAddress значение PageBaseAddress
493 Записывает в Cluster.NumVerts значение BitFieldExtractU32(ClusterData[0].x, 14, 0)
494 Записывает в Cluster.PositionOffset значение BitFieldExtractU32(ClusterData[0].x, 18, 14)
495 Записывает в Cluster.NumTris значение BitFieldExtractU32(ClusterData[0].y, 8, 0)
496 Записывает в Cluster.IndexOffset значение BitFieldExtractU32(ClusterData[0].y, 24, 8)
498 Записывает в Cluster.ColorMin значение ClusterData[0].z
499 Записывает в Cluster.ColorBits значение BitFieldExtractU32(ClusterData[0].w, 16, 0)
500 Записывает в Cluster.GroupIndex значение BitFieldExtractU32(ClusterData[0].w, 16, 16)
502 Записывает в Cluster.PosStart значение ClusterData[1].xyz
503 Записывает в Cluster.BitsPerIndex значение BitFieldExtractU32(ClusterData[1].w, 3, 0) + 1
504 Записывает в Cluster.PosPrecision значение (int)BitFieldExtractU32(ClusterData[1].w, 6, 3) + NANITE_MIN_POSITION_PRECISION
505 Записывает в Cluster.PosBits.x значение BitFieldExtractU32(ClusterData[1].w, 5, 9)
506 Записывает в Cluster.PosBits.y значение BitFieldExtractU32(ClusterData[1].w, 5, 14)
507 Записывает в Cluster.PosBits.z значение BitFieldExtractU32(ClusterData[1].w, 5, 19)
508 Записывает в Cluster.NormalPrecision значение BitFieldExtractU32(ClusterData[1].w, 4, 24)
509 Записывает в Cluster.TangentPrecision значение BitFieldExtractU32(ClusterData[1].w, 4, 28)
510 Записывает в Cluster.PosScale значение asfloat(asint(1.0f) - (Cluster.PosPrecision << 23))
511 Записывает в Cluster.PosRcpScale значение asfloat(asint(1.0f) + (Cluster.PosPrecision << 23))
513 Записывает в Cluster.LODBounds значение asfloat(ClusterData[2])
515 Записывает в Cluster.BoxBoundsCenter значение asfloat(ClusterData[3].xyz)
516 Записывает в Cluster.LODError значение f16tof32(ClusterData[3].w)
517 Записывает в Cluster.EdgeLength значение f16tof32(ClusterData[3].w >> 16)
519 Записывает в Cluster.BoxBoundsExtent значение asfloat(ClusterData[4].xyz)
520 Записывает в Cluster.Flags значение BitFieldExtractU32(ClusterData[4].w, 4, 0)
521 Записывает в Cluster.NumClusterBoneInfluences значение BitFieldExtractU32(ClusterData[4].w, 5, 4)
523 Записывает в Cluster.AttributeOffset значение BitFieldExtractU32(ClusterData[5].x, 22, 0)
524 Записывает в Cluster.BitsPerAttribute значение BitFieldExtractU32(ClusterData[5].x, 10, 22)
525 Записывает в Cluster.DecodeInfoOffset значение BitFieldExtractU32(ClusterData[5].y, 22, 0)
526 Записывает в Cluster.bHasTangents значение BitFieldExtractU32(ClusterData[5].y, 1, 22)
527 Записывает в Cluster.bSkinning значение BitFieldExtractU32(ClusterData[5].y, 1, 23)
528 Записывает в Cluster.NumUVs значение BitFieldExtractU32(ClusterData[5].y, 3, 24)
529 Записывает в Cluster.ColorMode значение BitFieldExtractU32(ClusterData[5].y, 1, 27)
530 Записывает в Cluster.UVBitOffsets значение ClusterData[5].z
531 Объявляет — const uint MaterialEncoding = ClusterData[5].w;
533 Записывает в Cluster.ExtendedDataOffset значение BitFieldExtractU32(ClusterData[6].x, 22, 0)
534 Записывает в Cluster.ExtendedDataNum значение BitFieldExtractU32(ClusterData[6].x, 10, 22)
536 Записывает в Cluster.BrickDataOffset значение BitFieldExtractU32(ClusterData[6].y, 22, 0)
537 Записывает в Cluster.BrickDataNum значение BitFieldExtractU32(ClusterData[6].y, 10, 22)
539 Записывает в Cluster.NumCurves значение BitFieldExtractU32(ClusterData[6].z, 8, 0)
540 Записывает в Cluster.NumPointsPerCurve значение BitFieldExtractU32(ClusterData[6].z, 8, 8)
542 Записывает в Cluster.bVoxel значение (ClusterType == NANITE_CLUSTER_TYPE_TRIANGLES || ClusterType == NANITE_CLUSTER_TYPE_CURVES) ? false : ClusterType == NANITE_CLUSTER_TYPE_VOXELS ? true : (Cluster.NumTris == 0 && Cluster.NumCurves == 0) && NANITE_VOXEL_DATA
545 Записывает в Cluster.bCurve значение ClusterType == NANITE_CLUSTER_TYPE_CURVES ? true : (Cluster.NumCurves > 0) && NANITE_CURVE_DATA
546 Записывает в Cluster.CompileTimeCouldBeCurve значение ClusterType == NANITE_CLUSTER_TYPE_UNKNOWN || ClusterType == NANITE_CLUSTER_TYPE_CURVES
548 Записывает в Cluster.CurveRadiusScale значение Unpack10F(BitFieldExtractU32(ClusterData[6].z, 10, 16))
549 Записывает в Cluster.CurveRadiusBits значение BitFieldExtractU32(ClusterData[6].z, 4, 26)
550 Записывает в Cluster.bHasCurveRadius значение BitFieldExtractU32(ClusterData[6].z, 1, 30) && Cluster.bCurve
551 Записывает в Cluster.CurveFadingIndex значение BitFieldExtractU32(ClusterData[6].y, 10, 22)
552 Записывает в Cluster.ParentLODError значение f16tof32(ClusterData[6].w)
553 Записывает в Cluster.ParentSphereBoundRadius значение f16tof32(ClusterData[6].w>>16)
573 Объявляет — BRANCH if (MaterialEncoding < 0xFE000000u)
577 Записывает в Cluster.MaterialTableOffset значение 0
578 Записывает в Cluster.MaterialTableLength значение 0
579 Записывает в Cluster.Material0Index значение BitFieldExtractU32(MaterialEncoding, 6, 0)
580 Записывает в Cluster.Material1Index значение BitFieldExtractU32(MaterialEncoding, 6, 6)
581 Записывает в Cluster.Material2Index значение BitFieldExtractU32(MaterialEncoding, 6, 12)
582 Записывает в Cluster.Material0Length значение BitFieldExtractU32(MaterialEncoding, 7, 18) + 1
583 Записывает в Cluster.Material1Length значение BitFieldExtractU32(MaterialEncoding, 7, 25)
585 Записывает в Cluster.VertReuseBatchCountTableOffset значение 0
586 Записывает в Cluster.VertReuseBatchCountTableSize значение 0
587 Записывает в Cluster.VertReuseBatchInfo значение ClusterData[7]
589 Операция — else { // Slow global search path Cluster.MaterialTableOffset = BitFieldExtractU32(MaterialEncoding, 19, 0)
593 Записывает в Cluster.MaterialTableLength значение BitFieldExtractU32(MaterialEncoding, 6, 19) + 1
594 Записывает в Cluster.Material0Index значение 0
595 Записывает в Cluster.Material1Index значение 0
596 Записывает в Cluster.Material2Index значение 0
597 Записывает в Cluster.Material0Length значение 0
598 Записывает в Cluster.Material1Length значение 0
600 Записывает в Cluster.VertReuseBatchCountTableOffset значение ClusterData[7].x
601 Записывает в Cluster.VertReuseBatchCountTableSize значение ClusterData[7].y
602 Записывает в Cluster.VertReuseBatchInfo значение 0
```

<a id="sym-925233"></a>

## GPUPageIndexToGPUOffset

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 627 · function

```
uint GPUPageIndexToGPUOffset(uint PageIndex)
```

AST · строки 627–631

```
629 Объявляет — const uint MaxStreamingPages = PageConstants.y;
630 Возвращает (min(PageIndex, MaxStreamingPages) << NANITE_STREAMING_PAGE_GPU_SIZE_BITS) + ((uint)max((int)PageIndex - (int)MaxStreamingPages, 0) << NANITE_ROOT_PAGE_GPU_SIZE_BITS)
```

<a id="sym-925234"></a>

## UnpackPageHeader

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 633 · function

```
FPageHeader UnpackPageHeader(uint4 Data)
```

AST · строки 633–640

```
635 Объявляет — FPageHeader Header;
636 Записывает в Header.NumClusters значение BitFieldExtractU32(Data.x, 16, 0)
637 Записывает в Header.MaxClusterBoneInfluences значение BitFieldExtractU32(Data.x, 8, 16)
638 Записывает в Header.MaxVoxelBoneInfluences значение BitFieldExtractU32(Data.x, 8, 24)
639 Возвращает Header
```

<a id="sym-925235"></a>

## GetPageHeader

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 642 · function

```
FPageHeader GetPageHeader(ByteAddressBuffer InputBuffer,uint PageAddress)
```

AST · строки 642–645

```
644 Возвращает UnpackPageHeader(InputBuffer.Load4(PageAddress))
```

<a id="sym-925236"></a>

## GetPageHeader

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 647 · function

```
FPageHeader GetPageHeader(RWByteAddressBuffer InputBuffer,uint PageAddress)
```

AST · строки 647–650

```
649 Возвращает UnpackPageHeader(InputBuffer.Load4(PageAddress))
```

<a id="sym-925237"></a>

## GetCluster

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 652 · function

```
FCluster GetCluster(ByteAddressBuffer InputBuffer,FPageHeader PageHeader,uint SrcBaseOffset,uint ClusterIndex,uint ClusterType=NANITE_CLUSTER_TYPE_UNKNOWN)
```

AST с фрагментами · строки 652–665

```
654 Объявляет — const uint ClusterSOAStride = (PageHeader.NumClusters << 4);
655 Объявляет — const uint ClusterBaseAddress = SrcBaseOffset + ( ClusterIndex << 4 );
657 Объявляет — uint4 ClusterData[NANITE_NUM_PACKED_CLUSTER_FLOAT4S];
658 Объявляет — UNROLL for(int i = 0;
659 Операция — i < NANITE_NUM_PACKED_CLUSTER_FLOAT4S
659 Фрагмент с неоднозначным синтаксисом — i++)
661 Записывает в ClusterData[i] значение InputBuffer.Load4( ClusterBaseAddress + i * ClusterSOAStride + NANITE_GPU_PAGE_HEADER_SIZE )
664 Возвращает UnpackCluster(ClusterData, PageHeader, SrcBaseOffset, ClusterIndex, ClusterType)
```

<a id="sym-925238"></a>

## GetCluster

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 667 · function

```
FCluster GetCluster(RWByteAddressBuffer InputBuffer,FPageHeader PageHeader,uint PageBaseAddress,uint ClusterIndex,uint ClusterType=NANITE_CLUSTER_TYPE_UNKNOWN)
```

AST с фрагментами · строки 667–680

```
669 Объявляет — const uint ClusterSOAStride = (PageHeader.NumClusters << 4);
670 Объявляет — const uint ClusterBaseAddress = PageBaseAddress + (ClusterIndex << 4);
672 Объявляет — uint4 ClusterData[NANITE_NUM_PACKED_CLUSTER_FLOAT4S];
673 Объявляет — UNROLL for (int i = 0;
674 Операция — i < NANITE_NUM_PACKED_CLUSTER_FLOAT4S
674 Фрагмент с неоднозначным синтаксисом — i++)
676 Записывает в ClusterData[i] значение InputBuffer.Load4( ClusterBaseAddress + i * ClusterSOAStride + NANITE_GPU_PAGE_HEADER_SIZE )
679 Возвращает UnpackCluster(ClusterData, PageHeader, PageBaseAddress, ClusterIndex, ClusterType)
```

<a id="sym-925239"></a>

## GetCluster

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 682 · function

```
FCluster GetCluster(uint PageIndex,uint ClusterIndex,uint ClusterType=NANITE_CLUSTER_TYPE_UNKNOWN)
```

AST · строки 682–687

```
684 Объявляет — uint PageBaseAddress = GPUPageIndexToGPUOffset(PageIndex);
685 Объявляет — FPageHeader PageHeader = GetPageHeader(ClusterPageData, PageBaseAddress);
686 Возвращает GetCluster(ClusterPageData, PageHeader, PageBaseAddress, ClusterIndex, ClusterType)
```

<a id="sym-925240"></a>

## UnpackHierarchyNodeSlice

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 689 · function

```
FHierarchyNodeSlice UnpackHierarchyNodeSlice(uint4 RawData0,uint4 RawData1,uint4 RawData2,uint3 RawData3)
```

AST · строки 689–725

```
691 Объявляет — const uint4 Misc0 = RawData1;
692 Объявляет — const uint4 Misc1 = RawData2;
693 Объявляет — const uint3 Misc2 = RawData3;
695 Объявляет — FHierarchyNodeSlice Node;
696 Записывает в Node.LODBounds значение asfloat(RawData0)
698 Записывает в Node.BoxBoundsCenter значение asfloat(Misc0.xyz)
699 Записывает в Node.BoxBoundsExtent значение asfloat(Misc1.xyz)
701 Записывает в Node.MinLODError значение f16tof32(Misc0.w >> 16)
702 Записывает в Node.MaxParentLODError значение f16tof32(Misc0.w)
703 Записывает в Node.ChildStartReference значение Misc1.w
704 Записывает в Node.bLoaded значение (Misc1.w != 0xFFFFFFFFu)
706 Записывает в Node.AssemblyTransformIndex значение BitFieldExtractU32(Misc2.y, NANITE_HIERARCHY_ASSEMBLY_TRANSFORM_INDEX_BITS, 0)
707 Записывает в Node.NumChildren значение BitFieldExtractU32(Misc2.y, NANITE_MAX_CLUSTERS_PER_GROUP_BITS, NANITE_HIERARCHY_ASSEMBLY_TRANSFORM_INDEX_BITS)
709 Записывает в Node.bLeaf значение (Misc2.x != 0xFFFFFFFFu)
710 Если (Node.bLeaf)
712   Записывает в Node.ResourcePageRangeKey значение Misc2.x
713   Записывает в Node.bEnabled значение Node.ResourcePageRangeKey != NANITE_PAGE_RANGE_KEY_EMPTY_RANGE || Node.NumChildren > 0
715 Иначе
717   Записывает в Node.ResourcePageRangeKey значение NANITE_PAGE_RANGE_KEY_EMPTY_RANGE
718   Записывает в Node.bEnabled значение true
721 Записывает в Node.BoneIndicesOffsetInDwords значение BitFieldExtractU32(Misc2.z, NANITE_HIERARCHY_BONE_INDICES_OFFSET_BITS, 0)
722 Записывает в Node.NumBones значение BitFieldExtractU32(Misc2.z, NANITE_HIERARCHY_NUM_BONES_BITS, NANITE_HIERARCHY_BONE_INDICES_OFFSET_BITS)
724 Возвращает Node
```

<a id="sym-925241"></a>

## GetHierarchyNodeOffset

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 727 · function

```
uint GetHierarchyNodeOffset(uint RootOffset,uint NodeIndex)
```

AST · строки 727–730

```
729 Возвращает RootOffset + NodeIndex * NANITE_HIERARCHY_NODE_SLICE_SIZE_DWORDS
```

<a id="sym-925242"></a>

## GetHierarchyNodeSlice

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 732 · function

```
FHierarchyNodeSlice GetHierarchyNodeSlice(ByteAddressBuffer InputBuffer,uint NodeOffset,uint ChildIndex)
```

AST · строки 732–743

```
735 Объявляет — const uint BaseAddress = NodeOffset * 4;
737 Объявляет — const uint4 RawData0 = InputBuffer.Load4(BaseAddress + 16 * ChildIndex);
738 Объявляет — const uint4 RawData1 = InputBuffer.Load4(BaseAddress + (NANITE_MAX_BVH_NODE_FANOUT * 16) + 16 * ChildIndex);
739 Объявляет — const uint4 RawData2 = InputBuffer.Load4(BaseAddress + (NANITE_MAX_BVH_NODE_FANOUT * 32) + 16 * ChildIndex);
740 Объявляет — const uint3 RawData3 = InputBuffer.Load3(BaseAddress + (NANITE_MAX_BVH_NODE_FANOUT * 48) + 12 * ChildIndex);
742 Возвращает UnpackHierarchyNodeSlice(RawData0, RawData1, RawData2, RawData3)
```

<a id="sym-925243"></a>

## GetHierarchyNodeSlice

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 745 · function

```
FHierarchyNodeSlice GetHierarchyNodeSlice(RWByteAddressBuffer InputBuffer,uint NodeOffset,uint ChildIndex)
```

AST · строки 745–756

```
748 Объявляет — const uint BaseAddress = NodeOffset * 4;
750 Объявляет — const uint4 RawData0 = InputBuffer.Load4(BaseAddress + 16 * ChildIndex);
751 Объявляет — const uint4 RawData1 = InputBuffer.Load4(BaseAddress + (NANITE_MAX_BVH_NODE_FANOUT * 16) + 16 * ChildIndex);
752 Объявляет — const uint4 RawData2 = InputBuffer.Load4(BaseAddress + (NANITE_MAX_BVH_NODE_FANOUT * 32) + 16 * ChildIndex);
753 Объявляет — const uint3 RawData3 = InputBuffer.Load3(BaseAddress + (NANITE_MAX_BVH_NODE_FANOUT * 48) + 12 * ChildIndex);
755 Возвращает UnpackHierarchyNodeSlice(RawData0, RawData1, RawData2, RawData3)
```

<a id="sym-925244"></a>

## GetHierarchyNodeSlice

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 758 · function

```
FHierarchyNodeSlice GetHierarchyNodeSlice(uint NodeOffset,uint ChildIndex)
```

Возвращает результат GetHierarchyNodeSlice с аргументами HierarchyBuffer, NodeOffset, ChildIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 758–761

```
760 Возвращает GetHierarchyNodeSlice(HierarchyBuffer, NodeOffset, ChildIndex)
```

<a id="sym-925245"></a>

## StoreHierarchyNodeChildStartReference

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 763 · function

```
void StoreHierarchyNodeChildStartReference(RWByteAddressBuffer OutputBuffer,uint NodeOffset,uint ChildIndex,uint ChildStartReference)
```

AST · строки 763–767

```
765 Объявляет — const uint Address = NodeOffset * 4 + NANITE_MAX_BVH_NODE_FANOUT * 32 + 16 * ChildIndex + 12;
766 Вызывает OutputBuffer.Store(Address, ChildStartReference)
```

<a id="sym-925246"></a>

## DecodeSegmentIndices

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 769 · function

```
uint3 DecodeSegmentIndices(FCluster Cluster,uint TriIndex)
```

AST · строки 769–777

```
772 Объявляет — uint3 Out;
773 Записывает в Out.x значение TriIndex
774 Записывает в Out.y значение TriIndex + 1
775 Записывает в Out.z значение 0
776 Возвращает Out
```

<a id="sym-925247"></a>

## DecodeTriangleIndices

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 780 · function

```
uint3 DecodeTriangleIndices(FCluster Cluster,uint TriIndex)
```

AST · строки 780–799

```
782 Если ( Cluster.bVoxel )
784   Возвращает uint3( TriIndex, TriIndex, TriIndex )
786 Иначе
786   Если ( Cluster.bCurve )
788     Возвращает DecodeSegmentIndices(Cluster, TriIndex)
790 Объявляет — const uint BitsPerTriangle = Cluster.BitsPerIndex + 2 * 5;
792 Объявляет — FBitStreamReaderState BitStreamReader = BitStreamReader_Create_Aligned(Cluster.PageBaseAddress + Cluster.IndexOffset, TriIndex * BitsPerTriangle, 8 + 2*5);
794 Объявляет — uint BaseIndex = BitStreamReader_Read_RO(ClusterPageData, BitStreamReader, Cluster.BitsPerIndex, 8);
795 Объявляет — uint Delta0 = BitStreamReader_Read_RO(ClusterPageData, BitStreamReader, 5, 5);
796 Объявляет — uint Delta1 = BitStreamReader_Read_RO(ClusterPageData, BitStreamReader, 5, 5);
798 Возвращает BaseIndex + uint3(0, Delta0, Delta1)
```

<a id="sym-925248"></a>

## DecodeBrick

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 801 · function

```
FBrick DecodeBrick(FCluster Cluster,uint BrickIndex)
```

AST · строки 801–820

```
803 Объявляет — FBrick Brick;
804 Объявляет — const uint4 BrickData0 = ClusterPageData.Load4( Cluster.PageBaseAddress + Cluster.BrickDataOffset + 20 * BrickIndex );
805 Объявляет — const uint BrickData1 = ClusterPageData.Load ( Cluster.PageBaseAddress + Cluster.BrickDataOffset + 20 * BrickIndex + 16 );
807 Записывает в Brick.ReverseBrickBits значение BrickData0.xy
809 Записывает в Brick.BrickMax значение uint3(BitFieldExtractU32( BrickData0.z, 2, 0 ), BitFieldExtractU32( BrickData0.z, 2, 2 ), BitFieldExtractU32( BrickData0.z, 2, 4 ) ) + 1u
813 Записывает в Brick.StartPos значение int3( BitFieldExtractI32( BrickData0.z, 19, 6 ), BitFieldExtractI32( BitAlignU32( BrickData0.w, BrickData0.z, 25 ), 19, 0 ), BitFieldExtractI32( BrickData0.w, 19, 12 ) )
816 Записывает в Brick.VertOffset значение BrickData1 & 0xFFFFu
817 Записывает в Brick.BoneIndex значение BrickData1 >> 16
819 Возвращает Brick
```

<a id="sym-925249"></a>

## PackShadingMask

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 833 · function

```
uint PackShadingMask(uint ShadingBin,uint ShadingRate,bool bIsDecalReceiver,bool bHasRayTracingRepresentation,bool bCastShadow,uint LightingChannels)
```

AST · строки 833–850

```
842 Объявляет — uint Packed = 0x1;
843 Обновляет Packed операцией |= с (BitFieldMaskU32(3, 1) & (LightingChannels << 1u))
844 Обновляет Packed операцией |= с (BitFieldMaskU32(14, 4) & (ShadingBin << 4u))
845 Обновляет Packed операцией |= с select(bIsDecalReceiver, 1u << 18u, 0u)
846 Обновляет Packed операцией |= с select(bHasRayTracingRepresentation, 1u << 19u, 0u)
847 Обновляет Packed операцией |= с select(bCastShadow, 1u << 20u, 0u)
848 Обновляет Packed операцией |= с (BitFieldMaskU32(4, 21) & (ShadingRate << 21u))
849 Возвращает Packed
```

<a id="sym-925250"></a>

## PackShadingMask

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 852 · function

```
uint PackShadingMask(FShadingMask Mask)
```

Возвращает результат PackShadingMask с аргументами  Mask.ShadingBin, Mask.ShadingRate, Mask.bIsDecalReceiver, Mask.bHasRayTracingRepresentation, Mask.bCastShadow, Mask.LightingChannels . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 852–862

```
854 Возвращает PackShadingMask( Mask.ShadingBin, Mask.ShadingRate, Mask.bIsDecalReceiver, Mask.bHasRayTracingRepresentation, Mask.bCastShadow, Mask.LightingChannels )
```

<a id="sym-925251"></a>

## UnpackShadingMask

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 864 · function

```
FShadingMask UnpackShadingMask(uint Packed)
```

AST · строки 864–875

```
866 Объявляет — FShadingMask UnpackedMask;
867 Записывает в UnpackedMask.bIsNanitePixel значение BitFieldExtractU32(Packed.x, 1, 0) != 0
868 Записывает в UnpackedMask.LightingChannels значение BitFieldExtractU32(Packed.x, 3, 1)
869 Записывает в UnpackedMask.ShadingBin значение BitFieldExtractU32(Packed.x, 14, 4)
870 Записывает в UnpackedMask.bIsDecalReceiver значение BitFieldExtractU32(Packed.x, 1, 18) != 0
871 Записывает в UnpackedMask.bHasRayTracingRepresentation значение BitFieldExtractU32(Packed.x, 1, 19) != 0
872 Записывает в UnpackedMask.bCastShadow значение BitFieldExtractU32(Packed.x, 1, 20) != 0
873 Записывает в UnpackedMask.ShadingRate значение BitFieldExtractU32(Packed.x, 4, 21)
874 Возвращает UnpackedMask
```

<a id="sym-925252"></a>

## PackClusterIndexAndTriIndex

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 878 · function

```
uint PackClusterIndexAndTriIndex(uint VisibleClusterIndex,uint TriIndex)
```

AST · строки 878–881

```
880 Возвращает (VisibleClusterIndex << 7) | TriIndex
```

<a id="sym-925253"></a>

## UnpackClusterIndexAndTriIndex

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 883 · function

```
void UnpackClusterIndexAndTriIndex(uint In,out uint OutVisibleClusterIndex,out uint OutTriIndex)
```

AST · строки 883–887

```
885 Записывает в OutVisibleClusterIndex значение In >> 7
886 Записывает в OutTriIndex значение In & 0x7F
```

<a id="sym-925254"></a>

## PackVisPixelX

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 890 · function

```
uint PackVisPixelX(uint VisibleClusterIndex,uint TriIndex)
```

AST · строки 890–893

```
892 Возвращает ((VisibleClusterIndex + 1) << 8) | TriIndex
```

<a id="sym-925255"></a>

## UnpackVisPixelX

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 895 · function

```
void UnpackVisPixelX(uint Unpacked,out uint OutVisibleClusterIndex,out uint OutTriIndex)
```

AST · строки 895–899

```
897 Записывает в OutVisibleClusterIndex значение (Unpacked >> 8) - 1
898 Записывает в OutTriIndex значение Unpacked & 0xFF
```

<a id="sym-925256"></a>

## UnpackVisPixel

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 901 · function

```
void UnpackVisPixel(UlongType Pixel,out uint DepthInt,out uint VisibleClusterIndex,out uint TriIndex)
```

AST · строки 901–911

```
908 Объявляет — const uint2 Unpacked = UnpackUlongType(Pixel);
909 Вызывает UnpackVisPixelX(Unpacked.x, VisibleClusterIndex, TriIndex)
910 Записывает в DepthInt значение Unpacked.y
```

<a id="sym-925257"></a>

## UnpackDbgPixel

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 913 · function

```
void UnpackDbgPixel(UlongType Pixel,out uint DepthInt,out uint DebugValue)
```

AST · строки 913–922

```
919 Объявляет — const uint2 Unpacked = UnpackUlongType(Pixel);
920 Записывает в DebugValue значение Unpacked.x
921 Записывает в DepthInt значение Unpacked.y
```

<a id="sym-925258"></a>

## GetClusterPosition

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 924 · function

```
uint3 GetClusterPosition(uint VertIndex,FCluster Cluster)
```

AST · строки 924–939

```
926 Объявляет — const uint BitsPerVertex = Cluster.PosBits.x + Cluster.PosBits.y + Cluster.PosBits.z;
927 Объявляет — const uint BitOffset = MulU24( VertIndex, BitsPerVertex );
928 Объявляет — uint3 Data = ClusterPageData.Load3(Cluster.PageBaseAddress + Cluster.PositionOffset + ((BitOffset >> 5) << 2));
929 Объявляет — uint2 Packed = uint2(BitAlignU32(Data.y, Data.x, BitOffset), BitAlignU32(Data.z, Data.y, BitOffset));
931 Объявляет — uint3 Pos;
932 Записывает в Pos.x значение BitFieldExtractU32(Packed.x, Cluster.PosBits.x, 0)
933 Записывает в Packed.x значение BitAlignU32(Packed.y, Packed.x, Cluster.PosBits.x)
934 Обновляет Packed.y операцией >>= с Cluster.PosBits.x
935 Записывает в Pos.y значение BitFieldExtractU32(Packed.x, Cluster.PosBits.y, 0)
936 Записывает в Packed.x значение BitAlignU32(Packed.y, Packed.x, Cluster.PosBits.y)
937 Записывает в Pos.z значение BitFieldExtractU32(Packed.x, Cluster.PosBits.z, 0)
938 Возвращает Pos
```

<a id="sym-925259"></a>

## DecodePosition

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 941 · function

```
float3 DecodePosition(uint VertIndex,FCluster Cluster)
```

AST · строки 941–951

```
943 Если (Cluster.bVoxel)
944   Возвращает float3(0, 0, 0)
945 Ветка препроцессора — #if NANITE_USE_UNCOMPRESSED_VERTEX_DATA
946   Возвращает asfloat(ClusterPageData.Load3(Cluster.PageBaseAddress + Cluster.PositionOffset + VertIndex * 12))
947   Ветка препроцессора — #else
948     Объявляет — const uint3 ClusterPos = GetClusterPosition(VertIndex, Cluster);
949     Возвращает ((int3)ClusterPos + Cluster.PosStart) * Cluster.PosScale
```

<a id="sym-925260"></a>

## UnpackNaniteView

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 953 · function

```
FNaniteView UnpackNaniteView(FPackedNaniteView PackedView)
```

AST · строки 953–1017

```
955 Объявляет — const float3 ViewOriginHigh = { PackedView.ViewOriginHighX, PackedView.ViewOriginHighY, PackedView.ViewOriginHighZ };
962 Объявляет — FNaniteView NaniteView;
964 Записывает в NaniteView.SVPositionToTranslatedWorld значение PackedView.SVPositionToTranslatedWorld
965 Записывает в NaniteView.ViewToTranslatedWorld значение PackedView.ViewToTranslatedWorld
966 Записывает в NaniteView.ViewOriginHigh значение ViewOriginHigh
968 Записывает в NaniteView.TranslatedWorldToView значение PackedView.TranslatedWorldToView
969 Записывает в NaniteView.TranslatedWorldToClip значение PackedView.TranslatedWorldToClip
970 Записывает в NaniteView.ViewToClip значение PackedView.ViewToClip
971 Записывает в NaniteView.ClipToWorld значение MakeDFMatrix(ViewOriginHigh, PackedView.ClipToRelativeWorld)
973 Записывает в NaniteView.PrevTranslatedWorldToView значение PackedView.PrevTranslatedWorldToView
974 Записывает в NaniteView.PrevTranslatedWorldToClip значение PackedView.PrevTranslatedWorldToClip
975 Записывает в NaniteView.PrevViewToClip значение PackedView.PrevViewToClip
976 Записывает в NaniteView.PrevClipToWorld значение MakeDFMatrix(ViewOriginHigh, PackedView.PrevClipToRelativeWorld)
978 Записывает в NaniteView.TranslatedGlobalClipPlane значение PackedView.TranslatedGlobalClipPlane
980 Записывает в NaniteView.ViewRect значение PackedView.ViewRect
981 Записывает в NaniteView.ViewSizeAndInvSize значение PackedView.ViewSizeAndInvSize
982 Записывает в NaniteView.ClipSpaceScaleOffset значение PackedView.ClipSpaceScaleOffset
983 Записывает в NaniteView.MaterialCacheUnwrapMinAndInvSize значение PackedView.MaterialCacheUnwrapMinAndInvSize
984 Записывает в NaniteView.MaterialCachePageOffsetAndInvSize значение PackedView.MaterialCachePageOffsetAndInvSize
985 Записывает в NaniteView.PreViewTranslation значение MakeDFVector3(PackedView.PreViewTranslationHigh, PackedView.PreViewTranslationLow)
986 Записывает в NaniteView.PrevPreViewTranslation значение MakeDFVector3(PackedView.PrevPreViewTranslationHigh, PackedView.PrevPreViewTranslationLow)
987 Записывает в NaniteView.PrevPreViewTranslationHZB значение MakeDFVector3(PackedView.PrevPreViewTranslationHZBHigh, PackedView.PrevPreViewTranslationHZBLow)
988 Записывает в NaniteView.WorldCameraOrigin значение MakeDFVector3(ViewOriginHigh, PackedView.ViewOriginLow)
989 Записывает в NaniteView.CullingViewOriginTranslatedWorld значение PackedView.CullingViewOriginTranslatedWorld
990 Записывает в NaniteView.ViewForward значение PackedView.ViewForward
991 Записывает в NaniteView.NearPlane значение PackedView.NearPlane
992 Записывает в NaniteView.LODScale значение PackedView.LODScales.x
993 Записывает в NaniteView.LODScaleHW значение PackedView.LODScales.y
994 Записывает в NaniteView.CullingViewMinRadiusTestFactorSq значение PackedView.CullingViewMinRadiusTestFactorSq
995 Записывает в NaniteView.CullingViewScreenMultipleSq значение PackedView.CullingViewScreenMultipleSq
996 Записывает в NaniteView.StreamingPriorityCategory значение PackedView.StreamingPriorityCategory_AndFlags & NANITE_STREAMING_PRIORITY_CATEGORY_MASK
997 Записывает в NaniteView.Flags значение PackedView.StreamingPriorityCategory_AndFlags >> NANITE_NUM_STREAMING_PRIORITY_CATEGORY_BITS
999 Записывает в NaniteView.TargetLayerIndex значение PackedView.TargetLayerIdX_AndMipLevelY_AndNumMipLevelsZ.x
1000 Записывает в NaniteView.TargetMipLevel значение PackedView.TargetLayerIdX_AndMipLevelY_AndNumMipLevelsZ.y
1001 Записывает в NaniteView.TargetNumMipLevels значение PackedView.TargetLayerIdX_AndMipLevelY_AndNumMipLevelsZ.z
1002 Записывает в NaniteView.TargetPrevLayerIndex значение PackedView.TargetLayerIdX_AndMipLevelY_AndNumMipLevelsZ.w
1003 Записывает в NaniteView.RangeBasedCullingDistance значение PackedView.RangeBasedCullingDistance
1005 Записывает в NaniteView.HZBTestViewRect значение PackedView.HZBTestViewRect
1006 Записывает в NaniteView.InstanceOcclusionQueryMask значение PackedView.InstanceOcclusionQueryMask
1007 Записывает в NaniteView.bUseLightingChannelMask значение (PackedView.LightingChannelMask & 0x8u) > 0
1008 Записывает в NaniteView.LightingChannelMask значение (PackedView.LightingChannelMask & 0x7u)
1009 Записывает в NaniteView.FirstPersonTransform значение float3x3(PackedView.FirstPersonTransform0.xyz, float3(PackedView.FirstPersonTransform0.w, PackedView.FirstPersonTransform1.xy), float3(PackedView.FirstPersonTransform1.zw, PackedView.FirstPersonTransform2))
1010 Записывает в NaniteView.PrevFirstPersonTransform значение float3x3(PackedView.PrevFirstPersonTransform0.xyz, float3(PackedView.PrevFirstPersonTransform0.w, PackedView.PrevFirstPersonTransform1.xy), float3(PackedView.PrevFirstPersonTransform1.zw, PackedView.PrevFirstPersonTransform2))
1011 Записывает в NaniteView.InvFirstPersonTransform значение float3x3(PackedView.InvFirstPersonTransform0.xyz, float3(PackedView.InvFirstPersonTransform0.w, PackedView.InvFirstPersonTransform1.xy), float3(PackedView.InvFirstPersonTransform1.zw, PackedView.InvFirstPersonTransform2))
1013 Записывает в NaniteView.SceneRendererPrimaryViewId значение PackedView.SceneRendererPrimaryViewId
1014 Записывает в NaniteView.DynamicDepthCullRange значение PackedView.DynamicDepthCullRange
1015 Записывает в NaniteView.FrameIndex значение PackedView.FrameIndex
1016 Возвращает NaniteView
```

<a id="sym-925261"></a>

## GetNaniteView

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 1027 · function

```
FNaniteView GetNaniteView(uint ViewIndex)
```

AST · строки 1027–1095

```
1029 Ветка препроцессора — #if NANITE_USE_VIEW_UNIFORM_BUFFER
1030   Ветка препроцессора — #if INSTANCED_STEREO
1031     Объявляет — ViewState LocalView = GetInstancedView(ViewIndex);
1032     Ветка препроцессора — #else
1033       Объявляет — ViewState LocalView = GetPrimaryView();
1036   Объявляет — FNaniteView NaniteView;
1038   Записывает в NaniteView.SVPositionToTranslatedWorld значение LocalView.SVPositionToTranslatedWorld
1039   Записывает в NaniteView.ViewToTranslatedWorld значение LocalView.ViewToTranslatedWorld
1040   Записывает в NaniteView.ViewOriginHigh значение LocalView.ViewOriginHigh
1042   Записывает в NaniteView.TranslatedWorldToView значение LocalView.TranslatedWorldToView
1043   Записывает в NaniteView.TranslatedWorldToClip значение LocalView.TranslatedWorldToClip
1044   Записывает в NaniteView.ViewToClip значение LocalView.ViewToClip
1045   Записывает в NaniteView.ClipToWorld значение LocalView.ClipToWorld
1047   Записывает в NaniteView.PrevTranslatedWorldToView значение LocalView.PrevTranslatedWorldToView
1048   Записывает в NaniteView.PrevTranslatedWorldToClip значение LocalView.PrevTranslatedWorldToClip
1049   Записывает в NaniteView.PrevViewToClip значение LocalView.PrevViewToClip
1050   Записывает в NaniteView.PrevClipToWorld значение LocalView.PrevClipToWorld
1052   Записывает в NaniteView.TranslatedGlobalClipPlane значение LocalView.GlobalClippingPlane
1053   Записывает в NaniteView.ViewSizeAndInvSize значение LocalView.ViewSizeAndInvSize
1054   Записывает в NaniteView.ViewRect значение int4(int2(LocalView.ViewRectMin.xy + 0.5f), int2(LocalView.ViewRectMin.xy + LocalView.ViewSizeAndInvSize.xy + 0.5f))
1055   Записывает в NaniteView.PreViewTranslation значение LocalView.PreViewTranslation
1056   Записывает в NaniteView.PrevPreViewTranslation значение LocalView.PrevPreViewTranslation
1057   Записывает в NaniteView.WorldCameraOrigin значение LocalView.WorldCameraOrigin
1058   Записывает в NaniteView.ViewForward значение LocalView.ViewForward
1059   Записывает в NaniteView.NearPlane значение LocalView.NearPlane
1060   Записывает в NaniteView.LODScale значение 1.0f
1061   Записывает в NaniteView.LODScaleHW значение 1.0f
1062   Записывает в NaniteView.CullingViewMinRadiusTestFactorSq значение 0.0f
1063   Записывает в NaniteView.StreamingPriorityCategory значение 3
1064   Записывает в NaniteView.Flags значение NANITE_VIEW_FLAG_HZBTEST | NANITE_VIEW_FLAG_NEAR_CLIP
1066   Записывает в NaniteView.TargetLayerIndex значение -1
1067   Записывает в NaniteView.TargetMipLevel значение 0
1068   Записывает в NaniteView.TargetNumMipLevels значение 0
1069   Записывает в NaniteView.TargetPrevLayerIndex значение -1
1070   Записывает в NaniteView.RangeBasedCullingDistance значение 0.0f
1072   Записывает в NaniteView.HZBTestViewRect значение NaniteView.ViewRect
1073   Записывает в NaniteView.InstanceOcclusionQueryMask значение 0
1076   Записывает в NaniteView.LightingChannelMask значение 0x1
1078   Записывает в NaniteView.FirstPersonTransform значение (float3x3)LocalView.FirstPersonTransform
1079   Записывает в NaniteView.PrevFirstPersonTransform значение (float3x3)LocalView.PrevFirstPersonTransform
1080   Записывает в NaniteView.InvFirstPersonTransform значение (float3x3)LocalView.InvFirstPersonTransform
1081   Записывает в NaniteView.SceneRendererPrimaryViewId значение LocalView.GPUSceneViewId
1082   Записывает в NaniteView.FrameIndex значение LocalView.StateFrameIndex
1083   Ветка препроцессора — #else // !NANITE_USE_VIEW_UNIFORM_BUFFER
1085     Ветка препроцессора — #if NANITE_MULTI_VIEW
1086       Объявляет — FPackedNaniteView PackedView = InViews[ViewIndex];
1087       Ветка препроцессора — #else
1088         Объявляет — FPackedNaniteView PackedView = InViews[0];
1090     Объявляет — FNaniteView NaniteView = UnpackNaniteView(PackedView);
1094 Возвращает NaniteView
```

<a id="sym-925262"></a>

## PatchViewState

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 1098 · function

```
void PatchViewState(FNaniteView NaniteView,inout ViewState InOutView)
```

AST · строки 1098–1130

```
1100 Записывает в InOutView.SVPositionToTranslatedWorld значение NaniteView.SVPositionToTranslatedWorld
1101 Записывает в InOutView.ViewToTranslatedWorld значение NaniteView.ViewToTranslatedWorld
1102 Записывает в InOutView.ViewOriginHigh значение NaniteView.ViewOriginHigh
1104 Записывает в InOutView.TranslatedWorldToView значение NaniteView.TranslatedWorldToView
1105 Записывает в InOutView.TranslatedWorldToClip значение NaniteView.TranslatedWorldToClip
1106 Записывает в InOutView.ViewToClip значение NaniteView.ViewToClip
1107 Записывает в InOutView.ClipToWorld значение NaniteView.ClipToWorld
1109 Записывает в InOutView.PrevTranslatedWorldToView значение NaniteView.PrevTranslatedWorldToView
1110 Записывает в InOutView.PrevTranslatedWorldToClip значение NaniteView.PrevTranslatedWorldToClip
1111 Записывает в InOutView.PrevViewToClip значение NaniteView.PrevViewToClip
1112 Записывает в InOutView.PrevClipToWorld значение NaniteView.PrevClipToWorld
1114 Записывает в InOutView.ViewSizeAndInvSize значение NaniteView.ViewSizeAndInvSize
1115 Записывает в InOutView.ViewRectMin.xy значение NaniteView.ViewRect.xy - 0.5f
1116 Записывает в InOutView.PreViewTranslation значение NaniteView.PreViewTranslation
1117 Записывает в InOutView.PrevPreViewTranslation значение NaniteView.PrevPreViewTranslation
1118 Записывает в InOutView.WorldCameraOrigin значение NaniteView.WorldCameraOrigin
1119 Записывает в InOutView.ViewForward значение NaniteView.ViewForward
1120 Записывает в InOutView.NearPlane значение NaniteView.NearPlane
1121 Записывает в InOutView.StateFrameIndex значение NaniteView.FrameIndex
1122 Ветка препроцессора — #if VIEW_HAS_TILEOFFSET_DATA
1123   Записывает в InOutView.TileOffset.PreViewTranslation значение DFToTileOffset(InOutView.PreViewTranslation)
1124   Записывает в InOutView.TileOffset.PrevPreViewTranslation значение DFToTileOffset(InOutView.PrevPreViewTranslation)
1127   Записывает в InOutView.TileOffset.WorldCameraOrigin значение DFToTileOffset(InOutView.WorldCameraOrigin)
```

<a id="sym-925263"></a>

## GetProjectedEdgeLengthAtDepth

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 1132 · function

```
float GetProjectedEdgeLengthAtDepth(float InLength,float ViewZ,FNaniteView NaniteView)
```

AST · строки 1132–1136

```
1134 Объявляет — const bool bOrtho = NaniteView.ViewToClip[3][3] >= 1;
1135 Возвращает (InLength * NaniteView.LODScale) / (bOrtho ? 1.0f : ViewZ)
```

<a id="sym-925264"></a>

## GetdViewPosdXY

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 1138 · function

```
float GetdViewPosdXY(FNaniteView InView,float InSvPositionZ,bool bInv=false)
```

AST · строки 1138–1146

```
1140 Объявляет — const float Depth = InView.ViewToClip[3][2] / ( InSvPositionZ - InView.ViewToClip[2][2] );
1141 Объявляет — const bool bOrtho = InView.ViewToClip[3][3] >= 1;
1142 Объявляет — const float ViewToPixels = InView.ViewToClip[1][1] * InView.ViewSizeAndInvSize.y * 0.5f;
1143 Объявляет — const float dViewPos_dXY = (bOrtho ? 1.0f : Depth) / ViewToPixels;
1144 Объявляет — const float dXY_dViewPos = ViewToPixels / (bOrtho ? 1.0f : Depth);
1145 Возвращает bInv ? dXY_dViewPos : dViewPos_dXY
```

<a id="sym-925265"></a>

## WriteDispatchArgsSWHW

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 1148 · function

```
void WriteDispatchArgsSWHW(RWBuffer<uint> RasterizerArgsSWHW,uint ArgsOffset,uint NumClustersSW,uint NumClustersHW)
```

AST · строки 1148–1159

```
1150 Записывает в RasterizerArgsSWHW[ArgsOffset + 0] значение (NumClustersSW + 63u) / 64u
1151 Записывает в RasterizerArgsSWHW[ArgsOffset + 1] значение 1
1152 Записывает в RasterizerArgsSWHW[ArgsOffset + 2] значение 1
1153 Записывает в RasterizerArgsSWHW[ArgsOffset + 3] значение 0
1155 Записывает в RasterizerArgsSWHW[ArgsOffset + 4] значение (NumClustersHW + 63u) / 64u
1156 Записывает в RasterizerArgsSWHW[ArgsOffset + 5] значение 1
1157 Записывает в RasterizerArgsSWHW[ArgsOffset + 6] значение 1
1158 Записывает в RasterizerArgsSWHW[ArgsOffset + 7] значение 0
```

<a id="sym-925266"></a>

## WriteRasterizerArgsSWHW

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 1161 · function

```
void WriteRasterizerArgsSWHW(RWBuffer<uint> RasterizerArgsSWHW,uint ArgsOffset,uint NumClustersSW,uint NumClustersHW)
```

AST · строки 1161–1192

```
1163 Записывает в RasterizerArgsSWHW[ArgsOffset + 0] значение NumClustersSW
1164 Записывает в RasterizerArgsSWHW[ArgsOffset + 1] значение 1
1165 Записывает в RasterizerArgsSWHW[ArgsOffset + 2] значение 1
1166 Записывает в RasterizerArgsSWHW[ArgsOffset + 3] значение 0
1168 Объявляет — uint3 HWArgs;
1169 Если (RenderFlags & NANITE_RENDER_FLAG_MESH_SHADER)
1171   Записывает в HWArgs.x значение NumClustersHW
1172   Записывает в HWArgs.y значение 1
1173   Записывает в HWArgs.z значение 1
1175 Иначе
1175   Если (RenderFlags & NANITE_RENDER_FLAG_PRIMITIVE_SHADER)
1177     Записывает в HWArgs.x значение NumClustersHW
1178     Записывает в HWArgs.y значение 1
1179     Записывает в HWArgs.z значение 0
1181   Иначе
1183     Записывает в HWArgs.x значение NANITE_MAX_CLUSTER_TRIANGLES * 3
1184     Записывает в HWArgs.y значение NumClustersHW
1185     Записывает в HWArgs.z значение 0
1188 Записывает в RasterizerArgsSWHW[ArgsOffset + 4] значение HWArgs.x
1189 Записывает в RasterizerArgsSWHW[ArgsOffset + 5] значение HWArgs.y
1190 Записывает в RasterizerArgsSWHW[ArgsOffset + 6] значение HWArgs.z
1191 Записывает в RasterizerArgsSWHW[ArgsOffset + 7] значение 0
```

<a id="sym-925267"></a>

## LoadNaniteHierarchyAssemblyTransform

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 1196 · function

```
float4x4 LoadNaniteHierarchyAssemblyTransform(uint HierarchyBufferOffset,uint TransformIndex)
```

AST · строки 1196–1215

```
1198 Ветка препроцессора — #if NANITE_ASSEMBLY_DATA
1199   Объявляет — const uint BufferAddress = HierarchyBufferOffset * 4u + TransformIndex * (uint)sizeof(float3x4);
1200   Объявляет — const float3x4 TransposedTransform = HierarchyBuffer.Load<float3x4>(BufferAddress);
1201   Возвращает transpose(float4x4( TransposedTransform[0], TransposedTransform[1], TransposedTransform[2], float4(0, 0, 0, 1) ))
1207   Ветка препроцессора — #else
1208     Возвращает float4x4( float4(1, 0, 0, 0), float4(0, 1, 0, 0), float4(0, 0, 1, 0), float4(0, 0, 0, 1) )
```

<a id="sym-925268"></a>

## LoadNaniteAssemblyTransform

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 1217 · function

```
float4x4 LoadNaniteAssemblyTransform(uint TransformIndex)
```

AST · строки 1217–1236

```
1219 Ветка препроцессора — #if (NANITE_ASSEMBLY_DATA && !NANITE_USE_RAYTRACING_UNIFORM_BUFFER)
1220   Объявляет — const uint BufferAddress = TransformIndex * (uint)sizeof(float3x4);
1221   Объявляет — const float3x4 TransposedTransform = AssemblyTransforms.Load<float3x4>(BufferAddress);
1222   Возвращает transpose(float4x4( TransposedTransform[0], TransposedTransform[1], TransposedTransform[2], float4(0, 0, 0, 1) ))
1228   Ветка препроцессора — #else
1229     Возвращает float4x4( float4(1, 0, 0, 0), float4(0, 1, 0, 0), float4(0, 0, 1, 0), float4(0, 0, 0, 1) )
```

<a id="sym-925269"></a>

## InverseNaniteAssemblyTransform

Shaders/Private/Nanite/NaniteDataDecode.ush, строка 1238 · function

```
float4x4 InverseNaniteAssemblyTransform(float4x4 Input)
```

AST · строки 1238–1250

```
1241 Объявляет — float4x4 Output = Input;
1242 Обновляет Output[0].xyz операцией /= с length2( Output[0].xyz )
1243 Обновляет Output[1].xyz операцией /= с length2( Output[1].xyz )
1244 Обновляет Output[2].xyz операцией /= с length2( Output[2].xyz )
1245 Записывает в Output[3].xyz значение 0.0f
1246 Записывает в Output значение transpose( Output )
1247 Записывает в Output[3] значение mul( float4( -Input[3].xyz, 0.0f ), Output )
1249 Возвращает Output
```

<a id="sym-925270"></a>

## ApplyWireframeFilter

Shaders/Private/Nanite/NaniteDebugViews.usf, строка 39 · function

```
float3 ApplyWireframeFilter(uint2 PixelPosXY,uint DepthInt,float3 WireColor)
```

AST с фрагментами · строки 39–104

```
42 Объявляет — static int SobelX[] = { 1, 0, -1, 2, 0, -2, 1, 0, -1 };
49 Объявляет — static int SobelY[] = { 1, 2, 1, 0, 0, 0, -1, -2, -1 };
56 Объявляет — static uint2 UVSample[] = { {-1, 1}, {0, 1}, {1, 1}, {-1, 0}, {0, 0}, {1, 0}, {-1, -1}, {0, -1}, {1, -1} };
63 Объявляет — float2 DepthGrad = 0.0f;
64 Объявляет — uint2 BitGrad = 0x88888888;
66 Объявляет — uint DepthIntCurrent;
67 Объявляет — uint VisibleClusterIndexCurrent;
68 Объявляет — uint TriIndexCurrent;
70 Цикл — for (uint Tap = 0; Tap < 9u; ++Tap)
72   Объявляет — const UlongType VisPixelCurrent = VisBuffer64[PixelPosXY + UVSample[Tap]];
73   Вызывает UnpackVisPixel(VisPixelCurrent, DepthIntCurrent, VisibleClusterIndexCurrent, TriIndexCurrent)
75   Объявляет — float SampleDensityDepth = log2(ConvertFromDeviceZ(asfloat(DepthIntCurrent)) + 1.0f) * 10.0f;
77   Обновляет DepthGrad операцией += с float2(SobelX[Tap], SobelY[Tap]) * SampleDensityDepth
79   Объявляет — uint Bits = 0;
80   Цикл — for (uint BitIndex = 0; BitIndex < 8; ++BitIndex)
82     Обновляет Bits операцией |= с ((TriIndexCurrent >> BitIndex) & 1u) << (BitIndex * 4u)
85   Обновляет BitGrad.x операцией += с SobelX[Tap] * Bits
86   Обновляет BitGrad.y операцией += с SobelY[Tap] * Bits
89 Объявляет — float Wireframe = 0;
90 Цикл — for (uint BitIndex = 0; BitIndex < 8; ++BitIndex)
92   Объявляет — float2 Grad = (BitGrad >> (BitIndex * 4u)) & 0xF;
93   Записывает в Wireframe значение max(Wireframe, length(Grad - 8u))
95 Обновляет Wireframe операцией *= с 0.25f
97 Объявляет — BRANCH if (Wireframe == 0.0f)
100 Операция — discard
103 Возвращает saturate(WireColor * Wireframe)
```

<a id="sym-925271"></a>

## ReadMaterialDebugViewInfo

Shaders/Private/Nanite/NaniteDebugViews.usf, строка 116 · function

```
FNaniteMaterialDebugViewInfo ReadMaterialDebugViewInfo(uint ShadingBin)
```

AST · строки 116–133

```
118 Объявляет — FNaniteMaterialDebugViewInfo Result;
120 Объявляет — const uint Stride = MATERIAL_DEBUG_VIEW_INFO_STRIDE;
121 Объявляет — uint3 Data = DebugViewData.Load3(ShadingBin * Stride);
123 Записывает в Result.InstructionCountVS значение BitFieldExtractU32(Data.x, 16, 0)
124 Записывает в Result.InstructionCountPS значение BitFieldExtractU32(Data.x, 16, 16)
126 Записывает в Result.InstructionCountCS значение BitFieldExtractU32(Data.y, 16, 0)
127 Записывает в Result.LWCComplexityVS значение BitFieldExtractU32(Data.y, 16, 16)
129 Записывает в Result.LWCComplexityPS значение BitFieldExtractU32(Data.z, 16, 0)
130 Записывает в Result.LWCComplexityCS значение BitFieldExtractU32(Data.z, 16, 16)
132 Возвращает Result
```

<a id="sym-925272"></a>

## UnpackVisPixel

Shaders/Private/Nanite/NaniteDebugViews.usf, строка 149 · prototype

```
UnpackVisPixel(VisPixel,DepthInt,VisibleClusterIndex,TriIndex)
```

Вхождение вызова · строки 149–149

```
149 В теле другой функции вызывается UnpackVisPixel(VisPixel, DepthInt, VisibleClusterIndex, TriIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925273"></a>

## EncodeTileMinMaxDepth

Shaders/Private/Nanite/NaniteDepthExport.usf, строка 49 · function

```
uint EncodeTileMinMaxDepth(float MinDepth,float MaxDepth,uint PlatformConfig)
```

AST с фрагментами · строки 49–68

```
51 Вложенное определение — BRANCH
64 Операция — else { return EncodeTileMinMaxDepth(MinDepth, MaxDepth); }
```

<a id="sym-925274"></a>

## UnpackVisPixel

Shaders/Private/Nanite/NaniteDepthExport.usf, строка 91 · prototype

```
UnpackVisPixel(VisPixel,DepthInt,VisibleClusterIndex,TriIndex)
```

Вхождение вызова · строки 91–91

```
91 В теле другой функции вызывается UnpackVisPixel(VisPixel, DepthInt, VisibleClusterIndex, TriIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925275"></a>

## RasterizeDicedTri

Shaders/Private/Nanite/NaniteDice.ush, строка 12 · function

```
void RasterizeDicedTri(FRasterTri Tri,FRaster Raster,FMaterialShader Shader,uint PixelValue,uint2 VisualizeValues)
```

AST с фрагментами · строки 12–47

```
19 Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET && NANITE_LATE_VSM_PAGE_TRANSLATION
20   Если (!Raster.bSinglePage)
22     Объявляет — TNaniteWritePixel< FMaterialShader, FCachedPageTable > NaniteWritePixel = { Raster, Shader, PixelValue, VisualizeValues };
23     Вызывает RasterizeTri_Rect( Tri, NaniteWritePixel )
25   Фрагмент с неоднозначным синтаксисом — else
26   Ветка препроцессора — #elif VIRTUAL_TEXTURE_TARGET
27     Если (!Raster.bSinglePage)
29       Объявляет — TNaniteWritePixel< FMaterialShader, FFetchPageTable > NaniteWritePixel = { Raster, Shader, PixelValue, VisualizeValues, Shader.NaniteView.TargetMipLevel, CalcPageTableLevelOffset( Shader.NaniteView.TargetLayerIndex, Shader.NaniteView.TargetMipLevel ) };
39       Вызывает RasterizeTri_Rect( Tri, NaniteWritePixel )
41   Фрагмент с неоднозначным синтаксисом — else
44 Объявляет — TNaniteWritePixel< FMaterialShader > NaniteWritePixel = { Raster, Shader, PixelValue, VisualizeValues };
45 Вызывает RasterizeTri_Rect( Tri, NaniteWritePixel )
```

<a id="sym-925276"></a>

## FDiceTask::Init

Shaders/Private/Nanite/NaniteDice.ush, строка 70 · function

```
void FDiceTask::Init(float3 TessFactors,uint3 VertIndexes,uint TriIndex)
```

AST · строки 70–80

```
72 Вызывает TessellatedPatch.Init( TessFactors, VertIndexes, true )
74 Записывает в PatchData значение VertIndexes.x << 0
75 Обновляет PatchData операцией |= с VertIndexes.y << 8
76 Обновляет PatchData операцией |= с VertIndexes.z << 16
77 Обновляет PatchData операцией |= с TriIndex << 24
79 Записывает в CachedPackedSubpixelPosition значение 0.0f
```

<a id="sym-925277"></a>

## FDiceTask::CreateChild

Shaders/Private/Nanite/NaniteDice.ush, строка 82 · function

```
FDiceTask FDiceTask::CreateChild(uint ParentLaneIndex)
```

AST · строки 82–120

```
85 Объявляет — FDiceTask ChildTask;
86 Записывает в ChildTask.Raster значение Raster
87 Записывает в ChildTask.Shader значение Shader
88 Записывает в ChildTask.PixelValue значение PixelValue
89 Записывает в ChildTask.VisualizeValues значение VisualizeValues
90 Записывает в ChildTask.UVDensities значение UVDensities
91 Записывает в ChildTask.bReverseWinding значение bReverseWinding
93 Записывает в ChildTask.TessellatedPatch значение WaveReadLaneAt( TessellatedPatch, ParentLaneIndex )
94 Записывает в ChildTask.Encoded значение WaveReadLaneAt( Encoded, ParentLaneIndex )
95 Записывает в ChildTask.PatchData значение WaveReadLaneAt( PatchData, ParentLaneIndex )
97 Объявляет — uint3 PatchVertIndexes;
98 Записывает в PatchVertIndexes.x значение ( ChildTask.PatchData >> 0 ) & 0xff
99 Записывает в PatchVertIndexes.y значение ( ChildTask.PatchData >> 8 ) & 0xff
100 Записывает в PatchVertIndexes.z значение ( ChildTask.PatchData >> 16 ) & 0xff
102 Объявляет — FNaniteTransformedVert Verts[3];
103 Записывает в Verts[0] значение WaveReadLaneAt(Vert, PatchVertIndexes.x)
104 Записывает в Verts[1] значение WaveReadLaneAt(Vert, PatchVertIndexes.y)
105 Записывает в Verts[2] значение WaveReadLaneAt(Vert, PatchVertIndexes.z)
107 Ветка препроцессора — #if NANITE_TESSELLATION_DICE_USE_LDS
109   Цикл — for (uint Corner = 0; Corner < 3; ++Corner)
111     Объявляет — const uint SourceIndex = PatchVertIndexes[ Corner ];
112     Записывает в Verts[ Corner ].PointClip значение GroupPointPackedClip[ SourceIndex ]
113     Записывает в Verts[ Corner ].NormalClip значение GroupNormalPackedClip[ SourceIndex ]
117 Записывает в ChildTask.Shader.Verts значение Verts
119 Возвращает ChildTask
```

<a id="sym-925278"></a>

## FDiceTask::CacheToLDS

Shaders/Private/Nanite/NaniteDice.ush, строка 122 · function

```
void FDiceTask::CacheToLDS()
```

AST · строки 122–132

```
124 Ветка препроцессора — #if NANITE_TESSELLATION_DICE_USE_LDS
125   Объявляет — const uint LaneIndex = WaveGetLaneIndex();
127   Записывает в GroupPointPackedClip[LaneIndex] значение Vert.PointClip
128   Записывает в GroupNormalPackedClip[LaneIndex] значение Vert.NormalClip
130   Вызывает GroupMemoryBarrierWithGroupSync()
```

<a id="sym-925279"></a>

## FDiceTask::RunChild

Shaders/Private/Nanite/NaniteDice.ush, строка 135 · prototype

```
void FDiceTask::RunChild(inout FDiceTask ParentTask,bool bActive,uint LocalItemIndex)
```

[Разбор связанной реализации](symbols-0926.md#sym-925280)

<a id="sym-925280"></a>

## FDiceTask::RunChild

Shaders/Private/Nanite/NaniteDice.ush, строка 141 · function

```
void FDiceTask::RunChild(inout FDiceTask ParentTask,bool bActive,uint LocalItemIndex)
```

AST с фрагментами · строки 141–286

```
143 Если ( !bActive )
144   Записывает в LocalItemIndex значение 0u
146 Объявляет — uint PatchIndex = PatchData >> 24;
148 Объявляет — uint3 VertIndexes = TessellatedPatch.GetIndexes( LocalItemIndex );
150 Если ( bReverseWinding )
151   Записывает в VertIndexes.yz значение VertIndexes.zy
153 Объявляет — float4 Verts[3];
155 Ветка препроцессора — #if 1
156   Объявляет — const float3 TessFactors = TessellatedPatch.GetTessFactors();
158   Объявляет — FBarycentrics Barycentrics;
159   Записывает в Barycentrics.Value значение TessellatedPatch.GetVert( LocalItemIndex )
160   Записывает в Barycentrics.Value_dx значение 0
161   Записывает в Barycentrics.Value_dy значение 0
163   Объявляет — const bool bOrtho = IsOrthoProjection( Shader.NaniteView.ViewToClip );
165   Объявляет — float3 CornerPackedSubpixel0;
168   Вложенное определение — BRANCH
175   Операция — else { // Optimize out .z work and lane permutes const float3 PointPackedClip = Shader.EvaluateDomain( UVDensities, Barycentrics ).xyw; CornerPackedSubpixel0 = float3( PointPackedClip.xy / PointPackedClip.z, PointPackedClip.z ); }
182   Записывает в CornerPackedSubpixel0.xy значение CornerPackedSubpixel0.xy * Raster.ViewportScale + Raster.ViewportBias
183   Записывает в CornerPackedSubpixel0.xy значение floor( CornerPackedSubpixel0.xy )
185   Объявляет — const int3 RelativeVertIndexes = WaveGetLaneIndex() - ( LocalItemIndex - VertIndexes );
186   Объявляет — const uint3 ReadLaneIndex = uint3( RelativeVertIndexes ) & ( WaveGetLaneCount() - 1u );
188   Объявляет — float3 CornerPackedSubpixel1 = WaveReadLaneAt( ParentTask.CachedPackedSubpixelPosition, ReadLaneIndex.y );
189   Объявляет — float3 CornerPackedSubpixel2 = WaveReadLaneAt( ParentTask.CachedPackedSubpixelPosition, ReadLaneIndex.z );
191   Записывает в ParentTask.CachedPackedSubpixelPosition значение CornerPackedSubpixel0
193   Записывает в CornerPackedSubpixel1 значение select( RelativeVertIndexes.y >= 0, WaveReadLaneAt( ParentTask.CachedPackedSubpixelPosition, ReadLaneIndex.y ), CornerPackedSubpixel1 )
194   Записывает в CornerPackedSubpixel2 значение select( RelativeVertIndexes.z >= 0, WaveReadLaneAt( ParentTask.CachedPackedSubpixelPosition, ReadLaneIndex.z ), CornerPackedSubpixel2 )
196   Вложенное определение — BRANCH
203   Операция — else { Verts[0] = float4( CornerPackedSubpixel0.xy, float2( ClipZFromLinearZ( Shader.NaniteView, CornerPackedSubpixel0.z ), 1.0f ) / CornerPackedSubpixel0.z )
206   Записывает в Verts[1] значение float4( CornerPackedSubpixel1.xy, float2( ClipZFromLinearZ( Shader.NaniteView, CornerPackedSubpixel1.z ), 1.0f ) / CornerPackedSubpixel1.z )
207   Записывает в Verts[2] значение float4( CornerPackedSubpixel2.xy, float2( ClipZFromLinearZ( Shader.NaniteView, CornerPackedSubpixel2.z ), 1.0f ) / CornerPackedSubpixel2.z )
208   Фрагмент с неоднозначным синтаксисом — }
210   Ветка препроцессора — #elif 0
212     Объявляет — bool3 VertRead = false;
214     Объявляет — UNROLL for( uint k = 0;
215     Операция — k < 3
215     Фрагмент с неоднозначным синтаксисом — k++ )
217     Если ( FirstVert + VertIndexes[k] < NumCached )
219       Записывает в Verts[k] значение VertCache( FirstVert + VertIndexes[k] )
220       Записывает в VertRead[k] значение true
224     Вызывает GroupMemoryBarrier()
226     Объявляет — bool bNewVertex = PackedIndexes & (1 << 30);
227     Если ( bNewVertex )
229       Объявляет — uint MaxVertIndex = max3( VertIndexes.x, VertIndexes.y, VertIndexes.z );
231       Объявляет — float3 UVW = TessellatedPatch.GetVert( MaxVertIndex );
232       Записывает в UVW значение TransformBarycentrics( UVW )
234       Объявляет — FBarycentrics Barycentrics;
235       Записывает в Barycentrics.Value значение UVW
236       Записывает в Barycentrics.Value_dx значение 0
237       Записывает в Barycentrics.Value_dy значение 0
239       Записывает в VertCache( FirstVert + MaxVertIndex ) значение CalculateSubpixelCoordinates( Raster, Shader.EvaluateDomain( PatchIndex, Barycentrics ) )
242     Вызывает GroupMemoryBarrier()
244     Обновляет NumCached операцией += с WaveActiveCountBits( bNewVertex )
246     Объявляет — UNROLL for( uint k = 0;
247     Операция — k < 3
247     Фрагмент с неоднозначным синтаксисом — k++ )
249     Если ( !VertRead[k] )
250       Записывает в Verts[k] значение VertCache( FirstVert + VertIndexes[k] )
252     Ветка препроцессора — #else
253       Объявляет — float3 TessFactors = TessellatedPatch.GetTessFactors();
255       Объявляет — UNROLL for( uint i = 0;
256       Операция — i < 3
256       Фрагмент с неоднозначным синтаксисом — i++ )
258       Объявляет — FBarycentrics Barycentrics;
259       Записывает в Barycentrics.Value значение TessellatedPatch.GetVert( VertIndexes[i] )
260       Записывает в Barycentrics.Value_dx значение 0
261       Записывает в Barycentrics.Value_dy значение 0
263       Записывает в Verts[i] значение CalculateSubpixelCoordinates( Raster, Shader.EvaluateDomain( PatchIndex, Barycentrics ) )
267 Объявляет — FRasterTri Tri = SetupTriangle< NANITE_SUBPIXEL_SAMPLES, !NANITE_TWO_SIDED >( Raster.ScissorRect, Verts );
270 Если ( !bActive || min3( Verts[0].w, Verts[1].w, Verts[2].w ) < 0 )
271   Записывает в Tri.bIsValid значение false
273 Если ( Tri.bIsValid )
275   Ветка препроцессора — #if VISUALIZE
276     Записывает в VisualizeValues значение GetVisualizeValues(1u /*AddValue */, 0u /* SubPatch */, LocalItemIndex)
279   Вызывает RasterizeDicedTri( Tri, Raster, Shader, PixelValue | PatchIndex, VisualizeValues )
```

<a id="sym-925281"></a>

## FClusterSplitTask::Init

Shaders/Private/Nanite/NaniteDice.ush, строка 294 · prototype

```
void FClusterSplitTask::Init(float3 TessFactors,uint VisibleClusterIndex,uint TriIndex)
```

[Разбор связанной реализации](symbols-0926.md#sym-925284)

<a id="sym-925282"></a>

## FClusterSplitTask::CreateChild

Shaders/Private/Nanite/NaniteDice.ush, строка 296 · prototype

```
FClusterSplitTask FClusterSplitTask::CreateChild(uint ParentLaneIndex)
```

[Разбор связанной реализации](symbols-0926.md#sym-925285)

<a id="sym-925283"></a>

## FClusterSplitTask::RunChild

Shaders/Private/Nanite/NaniteDice.ush, строка 297 · prototype

```
void FClusterSplitTask::RunChild(inout FClusterSplitTask ParentTask,bool bActive,uint LocalItemIndex)
```

[Разбор связанной реализации](symbols-0926.md#sym-925286)

<a id="sym-925284"></a>

## FClusterSplitTask::Init

Shaders/Private/Nanite/NaniteDice.ush, строка 300 · function

```
void FClusterSplitTask::Init(float3 TessFactors,uint VisibleClusterIndex,uint TriIndex)
```

AST · строки 300–308

```
302 Записывает в Encoded.x значение PackClusterIndexAndTriIndex(VisibleClusterIndex, TriIndex)
303 Записывает в Encoded.y значение BarycentricMax
304 Записывает в Encoded.z значение BarycentricMax << 16
305 Записывает в Encoded.w значение 0
307 Вызывает TessellatedPatch.Init( TessFactors, Encoded.yzw, false )
```

<a id="sym-925285"></a>

## FClusterSplitTask::CreateChild

Shaders/Private/Nanite/NaniteDice.ush, строка 310 · function

```
FClusterSplitTask FClusterSplitTask::CreateChild(uint ParentLaneIndex)
```

AST · строки 310–316

```
312 Объявляет — FClusterSplitTask ChildTask;
313 Записывает в ChildTask.TessellatedPatch значение WaveReadLaneAt( TessellatedPatch, ParentLaneIndex )
314 Записывает в ChildTask.Encoded значение WaveReadLaneAt( Encoded, ParentLaneIndex )
315 Возвращает ChildTask
```

<a id="sym-925286"></a>

## FClusterSplitTask::RunChild

Shaders/Private/Nanite/NaniteDice.ush, строка 318 · function

```
void FClusterSplitTask::RunChild(inout FClusterSplitTask ParentTask,bool bActive,uint LocalItemIndex)
```

AST · строки 318–354

```
320 Если ( !bActive )
321   Завершает вызов без значения
322 Ветка препроцессора — #if 0
323   Записывает в Encoded.yzw значение TessellatedPatch.GetTriangleEncoded( LocalItemIndex )
324   Ветка препроцессора — #else
325     Объявляет — FSplitPatch Patch;
326     Вызывает Patch.Decode( Encoded )
328     Объявляет — uint3 VertIndexes = TessellatedPatch.GetIndexes( LocalItemIndex );
330     Цикл — for( int i = 0; i < 3; i++ )
332       Объявляет — float3 Barycentrics = TessellatedPatch.GetVert( VertIndexes[i] );
334       Записывает в Barycentrics значение Patch.Barycentrics[0] * Barycentrics.x + Patch.Barycentrics[1] * Barycentrics.y + Patch.Barycentrics[2] * Barycentrics.z
339       Записывает в Encoded[ i + 1 ] значение EncodeBarycentrics( Barycentrics )
343 Объявляет — uint WriteOffset = SplitWorkQueue.Add();
344 Если ( WriteOffset < SplitWorkQueue.Size )
346   Вызывает checkSlow( Encoded.x != ~0u && Encoded.y != ~0u && Encoded.z != ~0u && Encoded.w != ~0u )
352   Вызывает SplitWorkQueue.DataBuffer_Store4( WriteOffset * 16, Encoded )
```

<a id="sym-925287"></a>

## GetHitProxySearchId

Shaders/Private/Nanite/NaniteEditorCommon.ush, строка 15 · function

```
uint GetHitProxySearchId(FInstanceSceneData InstanceData,FVisibleCluster VisibleCluster,uint TriIndex)
```

AST с фрагментами · строки 15–33

```
17 Объявляет — uint SearchId = 0xFFFFFFFFu;
19 Ветка препроцессора — #if USE_EDITOR_SHADERS
20   Объявляет — BRANCH if ((InstanceData.Flags & INSTANCE_SCENE_DATA_FLAG_HAS_EDITOR_DATA) != 0u)
23   Записывает в SearchId значение InstanceData.EditorData.HitProxyPacked
25   Операция — else { FCluster ClusterData = GetCluster(VisibleCluster.PageIndex, VisibleCluster.ClusterIndex); SearchId = GetMaterialHitProxyId(ClusterData, InstanceData.PrimitiveId, TriIndex, MaterialHitProxyTable); }
32 Возвращает SearchId
```

<a id="sym-925288"></a>

## IsInstanceSelected

Shaders/Private/Nanite/NaniteEditorCommon.ush, строка 35 · function

```
bool IsInstanceSelected(FInstanceSceneData InstanceData,FVisibleCluster VisibleCluster,uint TriIndex)
```

AST с фрагментами · строки 35–57

```
37 Объявляет — bool bIsSelected = false;
39 Ветка препроцессора — #if USE_EDITOR_SHADERS
40   Объявляет — BRANCH if ((InstanceData.Flags & INSTANCE_SCENE_DATA_FLAG_HAS_EDITOR_DATA) != 0u)
47   Записывает в bIsSelected значение InstanceData.EditorData.bIsSelected
49   Объявляет — else if (NumEditorSelectedHitProxyIds > 0)
51   Объявляет — const uint SearchId = GetHitProxySearchId(InstanceData, VisibleCluster, TriIndex);
52   Записывает в bIsSelected значение BinarySearch(EditorSelectedHitProxyIds, 0, NumEditorSelectedHitProxyIds, SearchId)
56 Возвращает bIsSelected
```

<a id="sym-925289"></a>

## EmitCubemapShadowGS

Shaders/Private/Nanite/NaniteEmitShadow.usf, строка 78 · function

```
[maxvertexcount (3)]void EmitCubemapShadowGS(triangle FEmitCubemapShadowVSOut Input[3],inout TriangleStream<FEmitCubemapShadowGSOut> OutStream)
```

AST с фрагментами · строки 78–92

```
82 Объявляет — FEmitCubemapShadowGSOut Output;
83 Записывает в Output.RTIndex значение CubemapFaceIndex
85 Объявляет — UNROLL for (int VertexIndex = 0;
86 Операция — VertexIndex < 3
86 Фрагмент с неоднозначным синтаксисом — VertexIndex++)
88 Записывает в Output.Position значение Input[VertexIndex].Position
89 Вызывает OutStream.Append(Output)
91 Вызывает OutStream.RestartStrip()
```

<a id="sym-925290"></a>

## GetCustomStencilValue

Shaders/Private/Nanite/NaniteExportGBuffer.usf, строка 33 · function

```
uint GetCustomStencilValue(FPrimitiveSceneData PrimitiveData)
```

AST · строки 33–44

```
35 Объявляет — uint CustomStencilMask = (PrimitiveData.CustomStencilValueAndMask >> 8u) & 0xFFu;
36 Если (CustomStencilMask == 0)
40   Записывает в CustomStencilMask значение 0xFFu
43 Возвращает PrimitiveData.CustomStencilValueAndMask & CustomStencilMask
```

<a id="sym-925291"></a>

## UnpackVisPixel

Shaders/Private/Nanite/NaniteExportGBuffer.usf, строка 57 · prototype

```
UnpackVisPixel(VisPixel,DepthInt,VisibleClusterIndex,TriIndex)
```

Вхождение вызова · строки 57–57

```
57 В теле другой функции вызывается UnpackVisPixel(VisPixel, DepthInt, VisibleClusterIndex, TriIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925292"></a>

## UnpackVisPixel

Shaders/Private/Nanite/NaniteExportGBuffer.usf, строка 87 · prototype

```
UnpackVisPixel(VisPixel,DepthInt,VisibleClusterIndex,TriIndex)
```

Вхождение вызова · строки 87–87

```
87 В теле другой функции вызывается UnpackVisPixel(VisPixel, DepthInt, VisibleClusterIndex, TriIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925293"></a>

## UnpackVisPixel

Shaders/Private/Nanite/NaniteExportGBuffer.usf, строка 177 · prototype

```
UnpackVisPixel(VisPixel,DepthInt,VisibleClusterIndex,TriIndex)
```

Вхождение вызова · строки 177–177

```
177 В теле другой функции вызывается UnpackVisPixel(VisPixel, DepthInt, VisibleClusterIndex, TriIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925294"></a>

## UnpackVisPixel

Shaders/Private/Nanite/NaniteExportGBuffer.usf, строка 212 · prototype

```
UnpackVisPixel(VisPixel,DepthInt,VisibleClusterIndex,TriIndex)
```

Вхождение вызова · строки 212–212

```
212 В теле другой функции вызывается UnpackVisPixel(VisPixel, DepthInt, VisibleClusterIndex, TriIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925295"></a>

## UnpackVisPixel

Shaders/Private/Nanite/NaniteExportGBuffer.usf, строка 289 · prototype

```
UnpackVisPixel(VisPixel,DepthInt,VisibleClusterIndex,TriIndex)
```

Вхождение вызова · строки 289–289

```
289 В теле другой функции вызывается UnpackVisPixel(VisPixel, DepthInt, VisibleClusterIndex, TriIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925296"></a>

## UnpackVisPixel

Shaders/Private/Nanite/NaniteExportGBuffer.usf, строка 347 · prototype

```
UnpackVisPixel(VisPixel,DepthInt,VisibleClusterIndex,TriIndex)
```

Вхождение вызова · строки 347–347

```
347 В теле другой функции вызывается UnpackVisPixel(VisPixel, DepthInt, VisibleClusterIndex, TriIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925297"></a>

## ComputeCMaskIndexAndShift

Shaders/Private/Nanite/NaniteFastClear.usf, строка 36 · prototype

```
ComputeCMaskIndexAndShift(TileCoord,Index,Shift)
```

Вхождение вызова · строки 36–36

```
36 В теле другой функции вызывается ComputeCMaskIndexAndShift(TileCoord, Index, Shift). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925298"></a>

## MipLevelForRect

Shaders/Private/Nanite/NaniteHZBCull.ush, строка 40 · function

```
int MipLevelForRect(int4 RectPixels,int DesiredFootprintPixels)
```

AST · строки 40–69

```
42 Объявляет — const int MaxPixelOffset = DesiredFootprintPixels - 1;
43 Объявляет — const int MipOffset = (int)log2((float)DesiredFootprintPixels) - 1;
54 Объявляет — int2 MipLevelXY = firstbithigh(RectPixels.zw - RectPixels.xy);
58 Объявляет — int MipLevel = max(max(MipLevelXY.x, MipLevelXY.y) - MipOffset, 0);
66 Обновляет MipLevel операцией += с any((RectPixels.zw >> MipLevel) - (RectPixels.xy >> MipLevel) > MaxPixelOffset) ? 1 : 0
68 Возвращает MipLevel
```

<a id="sym-925299"></a>

## GetScreenRect

Shaders/Private/Nanite/NaniteHZBCull.ush, строка 71 · function

```
FScreenRect GetScreenRect(int4 ViewRect,float3 CullRectMin,float3 CullRectMax,int DesiredFootprintPixels)
```

AST · строки 71–107

```
73 Объявляет — FScreenRect Rect;
74 Записывает в Rect.Depth значение CullRectMax.z
78 Объявляет — float4 RectUV = saturate( float4( CullRectMin.xy, CullRectMax.xy ) * float2(0.5, -0.5).xyxy + 0.5 ).xwzy;
85 Объявляет — float2 ViewSize = ViewRect.zw - ViewRect.xy;
86 Записывает в Rect.Pixels значение int4( RectUV * ViewSize.xyxy + ViewRect.xyxy + float4(0.5f, 0.5f, -0.5f, -0.5f) )
87 Записывает в Rect.Pixels.xy значение max(Rect.Pixels.xy, ViewRect.xy)
88 Записывает в Rect.Pixels.zw значение min(Rect.Pixels.zw, ViewRect.zw - 1)
91 Записывает в Rect.bOverlapsPixelCenter значение all( Rect.Pixels.zw >= Rect.Pixels.xy )
95 Записывает в Rect.HZBTexels значение int4( Rect.Pixels.xy, max( Rect.Pixels.xy, Rect.Pixels.zw ) )
99 Записывает в Rect.HZBTexels значение Rect.HZBTexels >> 1
101 Записывает в Rect.HZBLevel значение MipLevelForRect( Rect.HZBTexels, DesiredFootprintPixels )
104 Обновляет Rect.HZBTexels операцией >>= с Rect.HZBLevel
106 Возвращает Rect
```

<a id="sym-925300"></a>

## GetScreenRect

Shaders/Private/Nanite/NaniteHZBCull.ush, строка 109 · function

```
FScreenRect GetScreenRect(int4 ViewRect,FFrustumCullData Cull,int DesiredFootprintPixels)
```

Возвращает результат GetScreenRect с аргументами ViewRect, Cull.RectMin, Cull.RectMax, DesiredFootprintPixels. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает GetScreenRect(ViewRect, Cull.RectMin, Cull.RectMax, DesiredFootprintPixels)
```

<a id="sym-925301"></a>

## LoadHZBRow4

Shaders/Private/Nanite/NaniteHZBCull.ush, строка 116 · function

```
float4 LoadHZBRow4(float4 XCoords,float YCoord,float MipLevel)
```

AST · строки 116–123

```
118 Возвращает float4( HZBTexture.SampleLevel(HZBSampler, float2(XCoords.x, YCoord), MipLevel).r, HZBTexture.SampleLevel(HZBSampler, float2(XCoords.y, YCoord), MipLevel).r, HZBTexture.SampleLevel(HZBSampler, float2(XCoords.z, YCoord), MipLevel).r, HZBTexture.SampleLevel(HZBSampler, float2(XCoords.w, YCoord), MipLevel).r)
```

<a id="sym-925302"></a>

## LoadHZBRow4

Shaders/Private/Nanite/NaniteHZBCull.ush, строка 125 · function

```
float4 LoadHZBRow4(float4 XCoords,float YCoord,float MipLevel,float ArrayIndex)
```

AST · строки 125–132

```
127 Возвращает float4( HZBTextureArray.SampleLevel(HZBSampler, float3(XCoords.x, YCoord, ArrayIndex), MipLevel).r, HZBTextureArray.SampleLevel(HZBSampler, float3(XCoords.y, YCoord, ArrayIndex), MipLevel).r, HZBTextureArray.SampleLevel(HZBSampler, float3(XCoords.z, YCoord, ArrayIndex), MipLevel).r, HZBTextureArray.SampleLevel(HZBSampler, float3(XCoords.w, YCoord, ArrayIndex), MipLevel).r)
```

<a id="sym-925303"></a>

## GetMinDepthFromHZB

Shaders/Private/Nanite/NaniteHZBCull.ush, строка 135 · function

```
float GetMinDepthFromHZB(FScreenRect Rect,bool bSample4x4)
```

AST · строки 135–193

```
139 Объявляет — float2 TexelSize = asfloat(0x7F000000 - asint(HZBSize) + (Rect.HZBLevel << 23));
141 Объявляет — float MipLevel = (float)Rect.HZBLevel;
143 Объявляет — float MinDepth;
144 Если ( bSample4x4 )
146   Ветка препроцессора — #if COMPILER_SUPPORTS_GATHER_LOD_RED
147     Объявляет — float4 GatherCoords;
148     Записывает в GatherCoords.xy значение (float2)Rect.HZBTexels.xy * TexelSize.xy + TexelSize.xy
149     Записывает в GatherCoords.zw значение max((float2)Rect.HZBTexels.zw * TexelSize.xy, GatherCoords.xy)
151     Объявляет — float4 Depth00 = HZBTexture.GatherLODRed(HZBSampler, GatherCoords.xy, MipLevel);
152     Объявляет — float4 Depth01 = HZBTexture.GatherLODRed(HZBSampler, GatherCoords.zy, MipLevel);
153     Объявляет — float4 Depth10 = HZBTexture.GatherLODRed(HZBSampler, GatherCoords.xw, MipLevel);
154     Объявляет — float4 Depth11 = HZBTexture.GatherLODRed(HZBSampler, GatherCoords.zw, MipLevel);
156     Объявляет — float4 Depth = min(min3(Depth00, Depth01, Depth10), Depth11);
158     Записывает в Depth.yz значение (Rect.HZBTexels.x == Rect.HZBTexels.z) ? 1.0f : Depth.yz
159     Записывает в Depth.xy значение (Rect.HZBTexels.y == Rect.HZBTexels.w) ? 1.0f : Depth.xy
160     Ветка препроцессора — #else
161       Объявляет — float4 XCoords = (min(Rect.HZBTexels.x + int4(0, 1, 2, 3), Rect.HZBTexels.z) + 0.5f) * TexelSize.x;
162       Объявляет — float4 YCoords = (min(Rect.HZBTexels.y + int4(0, 1, 2, 3), Rect.HZBTexels.w) + 0.5f) * TexelSize.y;
164       Объявляет — float4 Depth0 = LoadHZBRow4( XCoords, YCoords.x, MipLevel);
165       Объявляет — float4 Depth1 = LoadHZBRow4( XCoords, YCoords.y, MipLevel);
166       Объявляет — float4 Depth2 = LoadHZBRow4( XCoords, YCoords.z, MipLevel);
167       Объявляет — float4 Depth3 = LoadHZBRow4( XCoords, YCoords.w, MipLevel);
169       Объявляет — float4 Depth = min(min3(Depth0, Depth1, Depth2), Depth3);
171   Записывает в MinDepth значение min(min3(Depth.x, Depth.y, Depth.z), Depth.w)
173 Иначе
175   Объявляет — float4 Depth;
176   Ветка препроцессора — #if COMPILER_SUPPORTS_GATHER_LOD_RED
177     Объявляет — float2 Coords = Rect.HZBTexels.xy * TexelSize + TexelSize;
178     Записывает в Depth значение HZBTexture.GatherLODRed(HZBSampler, Coords.xy, MipLevel)
179     Ветка препроцессора — #else
180       Объявляет — float4 Coords = (Rect.HZBTexels + 0.5f) * TexelSize.xyxy;
181       Записывает в Depth.x значение HZBTexture.SampleLevel(HZBSampler, Coords.xw, MipLevel).r
182       Записывает в Depth.y значение HZBTexture.SampleLevel(HZBSampler, Coords.zw, MipLevel).r
183       Записывает в Depth.z значение HZBTexture.SampleLevel(HZBSampler, Coords.zy, MipLevel).r
184       Записывает в Depth.w значение HZBTexture.SampleLevel(HZBSampler, Coords.xy, MipLevel).r
186   Записывает в Depth.yz значение (Rect.HZBTexels.x == Rect.HZBTexels.z) ? 1.0f : Depth.yz
187   Записывает в Depth.xy значение (Rect.HZBTexels.y == Rect.HZBTexels.w) ? 1.0f : Depth.xy
189   Записывает в MinDepth значение min(min3(Depth.x, Depth.y, Depth.z), Depth.w)
192 Возвращает MinDepth
```

<a id="sym-925304"></a>

## IsVisibleHZB

Shaders/Private/Nanite/NaniteHZBCull.ush, строка 195 · function

```
bool IsVisibleHZB(FScreenRect Rect,bool bSample4x4)
```

AST · строки 195–201

```
197 Объявляет — const float MinDepth = GetMinDepthFromHZB(Rect, bSample4x4);
200 Возвращает Rect.Depth >= MinDepth
```

<a id="sym-925305"></a>

## GetMinDepthFromHZBArray

Shaders/Private/Nanite/NaniteHZBCull.ush, строка 203 · function

```
float GetMinDepthFromHZBArray(FScreenRect Rect,bool bSample4x4,float ArrayIndex)
```

AST · строки 203–263

```
207 Объявляет — float2 TexelSize = asfloat(0x7F000000 - asint(HZBSize) + (Rect.HZBLevel << 23));
209 Объявляет — float MipLevel = (float)Rect.HZBLevel;
211 Объявляет — float MinDepth;
212 Если ( bSample4x4 )
214   Ветка препроцессора — #if COMPILER_SUPPORTS_GATHER_LOD_RED
215     Объявляет — float4 GatherCoords;
216     Записывает в GatherCoords.xy значение (float2)Rect.HZBTexels.xy * TexelSize.xy + TexelSize.xy
217     Записывает в GatherCoords.zw значение max((float2)Rect.HZBTexels.zw * TexelSize.xy, GatherCoords.xy)
219     Объявляет — float4 Depth00 = HZBTextureArray.GatherLODRed(HZBSampler, float3(GatherCoords.xy, ArrayIndex), MipLevel);
220     Объявляет — float4 Depth01 = HZBTextureArray.GatherLODRed(HZBSampler, float3(GatherCoords.zy, ArrayIndex), MipLevel);
221     Объявляет — float4 Depth10 = HZBTextureArray.GatherLODRed(HZBSampler, float3(GatherCoords.xw, ArrayIndex), MipLevel);
222     Объявляет — float4 Depth11 = HZBTextureArray.GatherLODRed(HZBSampler, float3(GatherCoords.zw, ArrayIndex), MipLevel);
224     Объявляет — float4 Depth = min(min3(Depth00, Depth01, Depth10), Depth11);
226     Записывает в Depth.yz значение (Rect.HZBTexels.x == Rect.HZBTexels.z) ? 1.0f : Depth.yz
227     Записывает в Depth.xy значение (Rect.HZBTexels.y == Rect.HZBTexels.w) ? 1.0f : Depth.xy
229     Ветка препроцессора — #else
230       Объявляет — float4 XCoords = (min(Rect.HZBTexels.x + int4(0, 1, 2, 3), Rect.HZBTexels.z) + 0.5f) * TexelSize.x;
231       Объявляет — float4 YCoords = (min(Rect.HZBTexels.y + int4(0, 1, 2, 3), Rect.HZBTexels.w) + 0.5f) * TexelSize.y;
234       Объявляет — float4 Depth0 = LoadHZBRow4( XCoords, YCoords.x, MipLevel, ArrayIndex);
235       Объявляет — float4 Depth1 = LoadHZBRow4( XCoords, YCoords.y, MipLevel, ArrayIndex);
236       Объявляет — float4 Depth2 = LoadHZBRow4( XCoords, YCoords.z, MipLevel, ArrayIndex);
237       Объявляет — float4 Depth3 = LoadHZBRow4( XCoords, YCoords.w, MipLevel, ArrayIndex);
239       Объявляет — float4 Depth = min(min3(Depth0, Depth1, Depth2), Depth3);
241   Записывает в MinDepth значение min(min3(Depth.x, Depth.y, Depth.z), Depth.w)
243 Иначе
245   Объявляет — float4 Depth;
246   Ветка препроцессора — #if COMPILER_SUPPORTS_GATHER_LOD_RED
247     Объявляет — float2 Coords = Rect.HZBTexels.xy * TexelSize + TexelSize;
248     Записывает в Depth значение HZBTextureArray.GatherLODRed(HZBSampler, float3(Coords.xy, ArrayIndex), MipLevel)
249     Ветка препроцессора — #else
250       Объявляет — float4 Coords = (Rect.HZBTexels + 0.5f) * TexelSize.xyxy;
251       Записывает в Depth.x значение HZBTextureArray.SampleLevel(HZBSampler, float3(Coords.xw, ArrayIndex), MipLevel).r
252       Записывает в Depth.y значение HZBTextureArray.SampleLevel(HZBSampler, float3(Coords.zw, ArrayIndex), MipLevel).r
253       Записывает в Depth.z значение HZBTextureArray.SampleLevel(HZBSampler, float3(Coords.zy, ArrayIndex), MipLevel).r
254       Записывает в Depth.w значение HZBTextureArray.SampleLevel(HZBSampler, float3(Coords.xy, ArrayIndex), MipLevel).r
256   Записывает в Depth.yz значение (Rect.HZBTexels.x == Rect.HZBTexels.z) ? 1.0f : Depth.yz
257   Записывает в Depth.xy значение (Rect.HZBTexels.y == Rect.HZBTexels.w) ? 1.0f : Depth.xy
259   Записывает в MinDepth значение min(min3(Depth.x, Depth.y, Depth.z), Depth.w)
262 Возвращает MinDepth
```

<a id="sym-925306"></a>

## IsVisibleHZBArray

Shaders/Private/Nanite/NaniteHZBCull.ush, строка 265 · function

```
bool IsVisibleHZBArray(FScreenRect Rect,bool bSample4x4,int ArrayIndex)
```

AST · строки 265–271

```
267 Объявляет — const float MinDepth = GetMinDepthFromHZBArray(Rect, bSample4x4, float(ArrayIndex));
270 Возвращает Rect.Depth >= MinDepth
```

<a id="sym-925307"></a>

## IsVisibleHZB

Shaders/Private/Nanite/NaniteHZBCull.ush, строка 273 · function

```
bool IsVisibleHZB(FScreenRect Rect,float3 PlaneHZB)
```

AST · строки 273–332

```
277 Объявляет — float2 TexelSize = asfloat(0x7F000000 - asint(HZBSize) + (Rect.HZBLevel << 23));
279 Объявляет — float MipLevel = (float)Rect.HZBLevel;
281 Ветка препроцессора — #if COMPILER_SUPPORTS_GATHER_LOD_RED
283   Объявляет — float4 GatherCoords;
284   Записывает в GatherCoords.xy значение (float2)Rect.HZBTexels.xy * TexelSize.xy + TexelSize.xy
285   Записывает в GatherCoords.zw значение max((float2)Rect.HZBTexels.zw * TexelSize.xy, GatherCoords.xy)
287   Объявляет — float4 HZBDepth00 = HZBTexture.GatherLODRed(HZBSampler, GatherCoords.xy, MipLevel);
288   Объявляет — float4 HZBDepth01 = HZBTexture.GatherLODRed(HZBSampler, GatherCoords.zy, MipLevel);
289   Объявляет — float4 HZBDepth10 = HZBTexture.GatherLODRed(HZBSampler, GatherCoords.xw, MipLevel);
290   Объявляет — float4 HZBDepth11 = HZBTexture.GatherLODRed(HZBSampler, GatherCoords.zw, MipLevel);
292   Объявляет — float2 PlaneDepthDelta = 0.5 * TexelSize.xy * PlaneHZB.xy;
293   Объявляет — float4 PlaneDepthBase4;
294   Записывает в PlaneDepthBase4.x значение -PlaneDepthDelta.x + PlaneDepthDelta.y + PlaneHZB.z
295   Записывает в PlaneDepthBase4.y значение PlaneDepthDelta.x + PlaneDepthDelta.y + PlaneHZB.z
296   Записывает в PlaneDepthBase4.z значение PlaneDepthDelta.x - PlaneDepthDelta.y + PlaneHZB.z
297   Записывает в PlaneDepthBase4.w значение -PlaneDepthDelta.x - PlaneDepthDelta.y + PlaneHZB.z
299   Объявляет — float4 PlaneDepth00 = dot( PlaneHZB.xy, GatherCoords.xy ) + PlaneDepthBase4;
300   Объявляет — float4 PlaneDepth01 = dot( PlaneHZB.xy, GatherCoords.zy ) + PlaneDepthBase4;
301   Объявляет — float4 PlaneDepth10 = dot( PlaneHZB.xy, GatherCoords.xw ) + PlaneDepthBase4;
302   Объявляет — float4 PlaneDepth11 = dot( PlaneHZB.xy, GatherCoords.zw ) + PlaneDepthBase4;
304   Объявляет — bool4 bIsVisible00 = min( PlaneDepth00, Rect.Depth ) >= HZBDepth00;
305   Объявляет — bool4 bIsVisible01 = min( PlaneDepth01, Rect.Depth ) >= HZBDepth01;
306   Объявляет — bool4 bIsVisible10 = min( PlaneDepth10, Rect.Depth ) >= HZBDepth10;
307   Объявляет — bool4 bIsVisible11 = min( PlaneDepth11, Rect.Depth ) >= HZBDepth11;
309   Объявляет — bool4 bIsVisible = or(or(bIsVisible00, bIsVisible01), or(bIsVisible10, bIsVisible11));
311   Записывает в bIsVisible.yz значение (Rect.HZBTexels.x == Rect.HZBTexels.z) ? false : bIsVisible.yz
312   Записывает в bIsVisible.xy значение (Rect.HZBTexels.y == Rect.HZBTexels.w) ? false : bIsVisible.xy
314   Возвращает bIsVisible.x || bIsVisible.y || bIsVisible.z || bIsVisible.w
315   Ветка препроцессора — #else
316     Объявляет — bool bIsVisible = false;
317     Цикл — for( int y = Rect.HZBTexels.y; y <= Rect.HZBTexels.w; y++ )
319       Цикл — for( int x = Rect.HZBTexels.x; x <= Rect.HZBTexels.z; x++ )
321         Объявляет — float2 UV = ( float2(x,y) + 0.5 ) * TexelSize;
323         Объявляет — float HZBDepth = HZBTexture.SampleLevel( HZBSampler, UV, MipLevel ).r;
324         Объявляет — float PlaneDepth = dot( PlaneHZB, float3( UV, 1 ) );
326         Записывает в bIsVisible значение bIsVisible || min( PlaneDepth, Rect.Depth ) >= HZBDepth
330     Возвращает bIsVisible
```

<a id="sym-925308"></a>

## GetCubeFaceIndex

Shaders/Private/Nanite/NaniteHZBCull.ush, строка 335 · function

```
uint GetCubeFaceIndex(float3 Dir)
```

AST · строки 335–350

```
337 Ветка препроцессора — #if 1
338   Объявляет — uint Face;
339   Если ( abs(Dir.x) >= abs(Dir.y) && abs(Dir.x) >= abs(Dir.z) )
340     Записывает в Face значение Dir.x > 0 ? 0 : 1
341   Иначе
341     Если ( abs(Dir.y) > abs(Dir.z) )
342       Записывает в Face значение Dir.y > 0 ? 2 : 3
343     Иначе
344       Записывает в Face значение Dir.z > 0 ? 4 : 5
345   Ветка препроцессора — #else
347     Объявляет — uint Face = v_cubeid_f32( Dir );
349 Возвращает Face
```

<a id="sym-925309"></a>

## GetCubeFacePlane

Shaders/Private/Nanite/NaniteHZBCull.ush, строка 353 · function

```
float4 GetCubeFacePlane(float3 Dir)
```

AST · строки 353–366

```
355 Объявляет — uint Face = GetCubeFaceIndex( Dir );
356 Объявляет — uint Axis = Face >> 1;
358 Объявляет — float Sign = (Face & 1) ? -1 : 1;
360 Объявляет — float3 FaceNormal;
361 Записывает в FaceNormal.x значение Axis == 0 ? Sign : 0
362 Записывает в FaceNormal.y значение Axis == 1 ? Sign : 0
363 Записывает в FaceNormal.z значение Axis == 2 ? Sign : 0
365 Возвращает float4( FaceNormal, -1 )
```

<a id="sym-925310"></a>

## GetDominantFacePlane

Shaders/Private/Nanite/NaniteHZBCull.ush, строка 368 · function

```
float4 GetDominantFacePlane(float3 ViewOrigin,float3 BoundsCenter,float3 BoundsExtent)
```

AST · строки 368–385

```
370 Объявляет — float3 UnitCubeDir = ( ViewOrigin - BoundsCenter ) / BoundsExtent;
372 Объявляет — uint Face = GetCubeFaceIndex( UnitCubeDir );
373 Объявляет — uint Axis = Face >> 1;
375 Объявляет — float Sign = (Face & 1) ? -1 : 1;
377 Объявляет — float3 FaceNormal;
378 Записывает в FaceNormal.x значение Axis == 0 ? Sign : 0
379 Записывает в FaceNormal.y значение Axis == 1 ? Sign : 0
380 Записывает в FaceNormal.z значение Axis == 2 ? Sign : 0
382 Объявляет — float3 ClosestCorner = BoundsCenter + select(UnitCubeDir > 0, BoundsExtent, -BoundsExtent);
384 Возвращает float4( FaceNormal, dot( FaceNormal, -ClosestCorner ) )
```

<a id="sym-925311"></a>

## GetFacePlaneHZB

Shaders/Private/Nanite/NaniteHZBCull.ush, строка 387 · function

```
float3 GetFacePlaneHZB(float3 ViewOriginLocal,float4x4 ClipToLocal,float3 BoundsCenter,float3 BoundsExtent)
```

AST · строки 387–412

```
389 Объявляет — float4 PlaneLocal = GetDominantFacePlane( ViewOriginLocal, BoundsCenter, BoundsExtent );
394 Объявляет — float4 PlaneClip = mul( ClipToLocal, PlaneLocal );
399 Объявляет — float3 PlaneScreen = -PlaneClip.xyw / PlaneClip.z;
403 Объявляет — float3 PlaneUV = float3( PlaneScreen.xy * float2( 2, -2 ), dot( PlaneScreen, float3( -1, 1, 1 ) ) );
406 Объявляет — float3 PlaneHZB = float3( PlaneUV.xy * 2 * HZBSize.xy / HZBViewSize.xy, PlaneUV.z );
409 Обновляет PlaneHZB.z операцией += с dot( abs( PlaneHZB.xy ), 0.5 / HZBViewSize.xy )
411 Возвращает PlaneHZB
```

<a id="sym-925312"></a>

## BoxCullFrustumOrtho

Shaders/Private/Nanite/NaniteHZBCull.ush, строка 414 · function

```
FFrustumCullData BoxCullFrustumOrtho(float3 Center,float3 Extent,float4x4 LocalToWorld,float4x4 WorldToClip,bool bNearClip,bool bSkipFrustumCull)
```

AST · строки 414–442

```
416 Объявляет — FFrustumCullData Cull;
418 Объявляет — float3 CenterClip = mul( mul( float4( Center, 1 ), LocalToWorld ), WorldToClip ).xyz;
420 Объявляет — float3 ClipDelta = abs( Extent.x * mul(LocalToWorld[0], WorldToClip).xyz ) + abs( Extent.y * mul(LocalToWorld[1], WorldToClip).xyz ) + abs( Extent.z * mul(LocalToWorld[2], WorldToClip).xyz );
421 Записывает в Cull.RectMin значение CenterClip - ClipDelta
422 Записывает в Cull.RectMax значение CenterClip + ClipDelta
424 Записывает в Cull.bCrossesFarPlane значение Cull.RectMin.z < 0.0f
425 Записывает в Cull.bCrossesNearPlane значение Cull.RectMax.z > 1.0f
426 Записывает в Cull.bIsVisible значение Cull.RectMax.z > 0.0f
428 Если (bNearClip)
430   Записывает в Cull.bIsVisible значение Cull.bIsVisible && Cull.RectMin.z < 1.0f
433 Записывает в Cull.bFrustumSideCulled значение false
434 Если (!bSkipFrustumCull)
436   Объявляет — const bool bFrustumCull = any(or(Cull.RectMax.xy < -1.0f, Cull.RectMin.xy > 1.0f));
437   Записывает в Cull.bFrustumSideCulled значение Cull.bIsVisible && bFrustumCull
438   Записывает в Cull.bIsVisible значение Cull.bIsVisible && !bFrustumCull
441 Возвращает Cull
```

<a id="sym-925313"></a>

## BoxCullFrustumPerspective

Shaders/Private/Nanite/NaniteHZBCull.ush, строка 444 · function

```
FFrustumCullData BoxCullFrustumPerspective(float3 Center,float3 Extent,float4x4 LocalToWorld,float4x4 WorldToClip,float4x4 ViewToClip,bool bSkipFrustumCull)
```

AST с фрагментами · строки 444–540

```
446 Объявляет — FFrustumCullData Cull;
448 Объявляет — float4 DX = (2.0f * Extent.x) * mul(LocalToWorld[0], WorldToClip);
449 Объявляет — float4 DY = (2.0f * Extent.y) * mul(LocalToWorld[1], WorldToClip);
451 Объявляет — float MinW = +INFINITE_FLOAT;
452 Объявляет — float MaxW = -INFINITE_FLOAT;
453 Объявляет — float4 PlanesMin = 1.0f;
455 Записывает в Cull.RectMin значение float3(+1, +1, +1)
456 Записывает в Cull.RectMax значение float3(-1, -1, -1)
461 Операция — #define EVAL_POINTS(PC0, PC1) \ MinW = min3(MinW, PC0.w, PC1.w); \ MaxW = max3(MaxW, PC0.w, PC1.w); \ PlanesMin = min3(PlanesMin, float4(PC0.xy, -PC0.xy) - PC0.w, float4(PC1.xy, -PC1.xy) - PC1.w); \ float2 PS0 = PC0.xy / PC0.w; \ float2 PS1 = PC1.xy / PC1.w; \ Cull.RectMin.xy = min3(Cull.RectMin.xy, PS0, PS1); \ Cull.RectMax.xy = max3(Cull.RectMax.xy, PS0, PS1);
470 Объявляет — float4 PC000, PC100;
471 Операция — PLATFORM_SPECIFIC_ISOLATE { float4 DZ = (2.0f * Extent.z) * mul(LocalToWorld[2], WorldToClip)
474 Записывает в PC000 значение mul(mul(float4(Center - Extent, 1.0), LocalToWorld), WorldToClip)
475 Записывает в PC100 значение PC000 + DZ
476 Вызывает EVAL_POINTS(PC000, PC100)
```

<a id="sym-925314"></a>

## BoxCullFrustum

Shaders/Private/Nanite/NaniteHZBCull.ush, строка 543 · function

```
FFrustumCullData BoxCullFrustum(float3 Center,float3 Extent,float4x4 LocalToWorld,float4x4 WorldToClip,float4x4 ViewToClip,bool bIsOrtho,bool bNearClip,bool bSkipFrustumCull)
```

AST · строки 543–558

```
548 Вызывает checkSlow(bIsOrtho || bNearClip)
550 Если (bIsOrtho || !bNearClip)
552   Возвращает BoxCullFrustumOrtho( Center, Extent, LocalToWorld, WorldToClip, bNearClip, bSkipFrustumCull )
554 Иначе
556   Возвращает BoxCullFrustumPerspective( Center, Extent, LocalToWorld, WorldToClip, ViewToClip, bSkipFrustumCull )
```

<a id="sym-925315"></a>

## BoxCullFrustum

Shaders/Private/Nanite/NaniteHZBCull.ush, строка 560 · function

```
FFrustumCullData BoxCullFrustum(float3 Center,float3 Extent,float4x4 LocalToClip,float4x4 ViewToClip,bool bIsOrtho,bool bNearClip,bool bSkipFrustumCull)
```

AST · строки 560–563

```
562 Возвращает BoxCullFrustum(Center, Extent, float4x4(1,0,0,0, 0,1,0,0, 0,0,1,0, 0,0,0,1), LocalToClip, ViewToClip, bIsOrtho, bNearClip, bSkipFrustumCull)
```

<a id="sym-925316"></a>

## ProjectSphere

Shaders/Private/Nanite/NaniteHZBCull.ush, строка 565 · function

```
float2 ProjectSphere(float x,float z,float r,float ResultScale)
```

AST · строки 565–586

```
567 Ветка препроцессора — #if 1
568   Объявляет — float t = sqrt( x*x + z*z - r*r );
570   Объявляет — float A = ( t*z + r*x );
571   Объявляет — float B = ( t*z - r*x );
572   Обновляет ResultScale операцией /= с ( A * B )
574   Объявляет — float Min = ( t*x - r*z ) * B;
575   Объявляет — float Max = ( t*x + r*z ) * A;
577   Возвращает float2( Min, Max ) * ResultScale
578   Ветка препроцессора — #else
579     Объявляет — float t = sqrt( x*x + z*z - r*r );
581     Объявляет — float Min = ( t*x - r*z ) / ( t*z + r*x );
582     Объявляет — float Max = ( t*x + r*z ) / ( t*z - r*x );
584     Возвращает float2( Min, Max ) * ResultScale
```

<a id="sym-925317"></a>

## SphereToScreenRect

Shaders/Private/Nanite/NaniteHZBCull.ush, строка 589 · function

```
float4 SphereToScreenRect(float3 Center,float Radius,float4x4 ViewToClip)
```

AST · строки 589–595

```
591 Объявляет — float2 ExtentX = ProjectSphere( Center.x, Center.z, Radius, ViewToClip[0][0] ) + ViewToClip[2][0];
592 Объявляет — float2 ExtentY = ProjectSphere( Center.y, Center.z, Radius, ViewToClip[1][1] ) + ViewToClip[2][1];
594 Возвращает float4( ExtentX.x, ExtentY.x, ExtentX.y, ExtentY.y )
```

<a id="sym-925318"></a>

## ProjectSphereNearClip

Shaders/Private/Nanite/NaniteHZBCull.ush, строка 598 · function

```
float2 ProjectSphereNearClip(float x,float z,float r,float ResultScale,float ZNear)
```

AST · строки 598–628

```
600 Объявляет — float clen2 = x * x + z * z;
601 Объявляет — float t2 = clen2 - r * r;
602 Объявляет — float t = sqrt( t2 );
604 Объявляет — float scaled_cos_theta = t2;
605 Объявляет — float scaled_sin_theta = r * t;
608 Объявляет — float2 B = float2( scaled_cos_theta * x + scaled_sin_theta * z, -scaled_sin_theta * x + scaled_cos_theta * z );
610 Объявляет — float2 T = float2( scaled_cos_theta * x - scaled_sin_theta * z, scaled_sin_theta * x + scaled_cos_theta * z );
612 Объявляет — float h = ZNear - z;
613 Объявляет — float d = sqrt( r * r - h * h );
615 Если ( t2 < 0.0 || T.y < ZNear * clen2 )
617   Записывает в T.x значение x - d
618   Записывает в T.y значение ZNear
621 Если ( t2 < 0.0 || B.y < ZNear * clen2 )
623   Записывает в B.x значение x + d
624   Записывает в B.y значение ZNear
627 Возвращает float2( T.x / T.y, B.x / B.y ) * ResultScale
```

<a id="sym-925319"></a>

## SphereToScreenRectNearClip

Shaders/Private/Nanite/NaniteHZBCull.ush, строка 632 · function

```
float4 SphereToScreenRectNearClip(float3 Center,float Radius,float4x4 ViewToClip,float ZNear)
```

AST · строки 632–638

```
634 Объявляет — float2 ExtentX = ProjectSphereNearClip( Center.x, Center.z, Radius, ViewToClip[0][0], ZNear ) + ViewToClip[2][0];
635 Объявляет — float2 ExtentY = ProjectSphereNearClip( Center.y, Center.z, Radius, ViewToClip[1][1], ZNear ) + ViewToClip[2][1];
637 Возвращает float4( ExtentX.x, ExtentY.x, ExtentX.y, ExtentY.y )
```

<a id="sym-925320"></a>

## SphereToScreenRectOrtho

Shaders/Private/Nanite/NaniteHZBCull.ush, строка 640 · function

```
float4 SphereToScreenRectOrtho(float3 Center,float Radius,float4x4 ViewToClip)
```

AST · строки 640–646

```
642 Объявляет — float2 ExtentX = float2( Center.x - Radius, Center.x + Radius ) * ViewToClip[0][0] + ViewToClip[2][0];
643 Объявляет — float2 ExtentY = float2( Center.y - Radius, Center.y + Radius ) * ViewToClip[1][1] + ViewToClip[2][1];
645 Возвращает float4( ExtentX.x, ExtentY.x, ExtentX.y, ExtentY.y )
```

<a id="sym-925321"></a>

## SphereCullFrustum

Shaders/Private/Nanite/NaniteHZBCull.ush, строка 648 · function

```
FFrustumCullData SphereCullFrustum(float3 Center,float Radius,float4x4 ViewToClip,float ZNear,bool bNearClip,bool bSkipFrustumCull)
```

AST · строки 648–704

```
650 Объявляет — FFrustumCullData Cull;
652 Объявляет — float SphereMaxZ = Center.z + Radius;
653 Объявляет — float SphereMinZ = Center.z - Radius;
655 Записывает в Cull.bCrossesNearPlane значение false
656 Записывает в Cull.bCrossesFarPlane значение false
657 Записывает в Cull.bIsVisible значение true
659 Если (bNearClip)
662   Если (Cull.bIsVisible)
664     Записывает в Cull.bIsVisible значение (SphereMaxZ > ZNear)
669 Если (Cull.bIsVisible)
671   Записывает в Cull.bIsVisible значение (SphereMinZ * ViewToClip[2][2] + ViewToClip[3][2] > 0)
674 Записывает в Cull.bCrossesNearPlane значение ( SphereMinZ < ZNear )
675 Записывает в Cull.bCrossesFarPlane значение ( SphereMaxZ * ViewToClip[2][2] + ViewToClip[3][2] < 0 )
677 Объявляет — float Depth = ViewToClip[2][2] + ViewToClip[3][2] / SphereMinZ;
679 Объявляет — float4 Rect;
680 Если ( ViewToClip[3][3] >= 1 )
682   Записывает в Rect значение SphereToScreenRectOrtho( Center, Radius, ViewToClip )
683   Записывает в Depth значение SphereMinZ * ViewToClip[2][2] + ViewToClip[3][2]
685 Иначе
685   Если ( Cull.bCrossesNearPlane )
687     Записывает в Rect значение SphereToScreenRectNearClip( Center, Radius, ViewToClip, ZNear )
689   Иначе
691     Записывает в Rect значение SphereToScreenRect( Center, Radius, ViewToClip )
694 Записывает в Cull.RectMin значение float3( Rect.xy, 0 )
695 Записывает в Cull.RectMax значение float3( Rect.zw, Depth )
698 Если (Cull.bIsVisible && !bSkipFrustumCull /* for debugging */)
700   Записывает в Cull.bIsVisible значение all(Cull.RectMin.xy < 1) && all(Cull.RectMax.xy > -1)
703 Возвращает Cull
```

<a id="sym-925322"></a>

## GetGroupNodeData

Shaders/Private/Nanite/NaniteHierarchyTraversal.ush, строка 23 · function

```
uint4 GetGroupNodeData(uint NodeIndex)
```

Возвращает результат uint4 с аргументами GroupNodeData[NodeIndex], 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает uint4(GroupNodeData[NodeIndex], 0, 0)
```

<a id="sym-925323"></a>

## SetGroupNodeData

Shaders/Private/Nanite/NaniteHierarchyTraversal.ush, строка 24 · function

```
void SetGroupNodeData(uint NodeIndex,uint4 Data)
```

AST · строки 24–24

```
24 Записывает в GroupNodeData[NodeIndex] значение Data.xy
```

<a id="sym-925324"></a>

## GetGroupNodeData

Shaders/Private/Nanite/NaniteHierarchyTraversal.ush, строка 29 · function

```
uint4 GetGroupNodeData(uint NodeIndex)
```

Возвращает результат uint4 с аргументами GroupNodeData[NodeIndex], 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает uint4(GroupNodeData[NodeIndex], 0)
```

<a id="sym-925325"></a>

## SetGroupNodeData

Shaders/Private/Nanite/NaniteHierarchyTraversal.ush, строка 30 · function

```
void SetGroupNodeData(uint NodeIndex,uint4 Data)
```

AST · строки 30–30

```
30 Записывает в GroupNodeData[NodeIndex] значение Data.xyz
```

<a id="sym-925326"></a>

## GetGroupNodeData

Shaders/Private/Nanite/NaniteHierarchyTraversal.ush, строка 35 · function

```
uint4 GetGroupNodeData(uint NodeIndex)
```

Возвращает результат индексирования GroupNodeData значением NodeIndex. Проверка допустимости индекса внутри оператора [] зависит от типа GroupNodeData.

AST · строки 35–35

```
35 Возвращает GroupNodeData[NodeIndex]
```

<a id="sym-925327"></a>

## SetGroupNodeData

Shaders/Private/Nanite/NaniteHierarchyTraversal.ush, строка 36 · function

```
void SetGroupNodeData(uint NodeIndex,uint4 Data)
```

AST · строки 36–36

```
36 Записывает в GroupNodeData[NodeIndex] значение Data
```

<a id="sym-925328"></a>

## ProcessNodeBatch

Shaders/Private/Nanite/NaniteHierarchyTraversal.ush, строка 69 · function

```
void ProcessNodeBatch(uint BatchSize,uint GroupIndex,uint QueueStateIndex)
```

AST с фрагментами · строки 69–189

```
71 Объявляет — const uint LocalNodeIndex = (GroupIndex >> NANITE_MAX_BVH_NODE_FANOUT_BITS);
72 Объявляет — const uint ChildIndex = GroupIndex & NANITE_MAX_BVH_NODE_FANOUT_MASK;
73 Объявляет — const uint FetchIndex = min(LocalNodeIndex, BatchSize - 1);
75 Объявляет — FNaniteTraversalCallback TraversalCallback;
76 Вызывает TraversalCallback.Init(ChildIndex, LocalNodeIndex, FetchIndex)
78 Объявляет — const FHierarchyNodeSlice HierarchyNodeSlice = GetHierarchyNodeSlice(TraversalCallback.GetHierarchyNodeOffset(), ChildIndex);
80 Объявляет — bool bVisible = HierarchyNodeSlice.bEnabled;
81 Объявляет — bool bLoaded = HierarchyNodeSlice.bLoaded;
83 Если (LocalNodeIndex >= BatchSize)
85   Записывает в bVisible значение false
88 Записывает в bVisible значение TraversalCallback.ShouldVisitChild(HierarchyNodeSlice, bVisible)
90 Объявляет — uint CandidateNodesOffset = 0;
92 Объявляет — const bool bOutputChild = bVisible && bLoaded;
93 Объявляет — BRANCH if (bOutputChild && !HierarchyNodeSlice.bLeaf)
96 Вызывает WaveInterlockedAddScalar_(GroupNumCandidateNodes, 1, CandidateNodesOffset)
99 Вызывает GroupMemoryBarrierWithGroupSync()
101 Если (GroupIndex == 0)
103   Вызывает InterlockedAdd(QueueState[0].PassState[QueueStateIndex].NodeWriteOffset, GroupNumCandidateNodes, GroupCandidateNodesOffset)
104   Ветка препроцессора — #if NANITE_HIERARCHY_TRAVERSAL_TYPE == NANITE_CULLING_TYPE_PERSISTENT_NODES_AND_CLUSTERS
105     Вызывает InterlockedAdd(QueueState[0].PassState[QueueStateIndex].NodeCount, (int)GroupNumCandidateNodes)
106     Ветка препроцессора — #else
107       Объявляет — uint NumNodes = 0;
108       Вызывает InterlockedAdd(NextNodeIndirectArgs[(NodeLevel + 1) * NANITE_NODE_CULLING_ARG_COUNT + 3], GroupNumCandidateNodes, NumNodes)
109       Обновляет NumNodes операцией += с GroupNumCandidateNodes
110       Объявляет — const uint NumGroups = (NumNodes + NANITE_MAX_BVH_NODES_PER_GROUP - 1) / NANITE_MAX_BVH_NODES_PER_GROUP;
111       Вызывает InterlockedMax(NextNodeIndirectArgs[(NodeLevel + 1) * NANITE_NODE_CULLING_ARG_COUNT + 0], NumGroups)
115 Ветка препроцессора — #if NANITE_HIERARCHY_TRAVERSAL_TYPE == NANITE_CULLING_TYPE_PERSISTENT_NODES_AND_CLUSTERS
116   Вызывает AllMemoryBarrierWithGroupSync()
117   Ветка препроцессора — #else
118     Вызывает GroupMemoryBarrierWithGroupSync()
122 Если (bOutputChild && !HierarchyNodeSlice.bLeaf)
124   Обновляет CandidateNodesOffset операцией += с GroupCandidateNodesOffset
126   Если (CandidateNodesOffset < MaxNodes)
128     Вызывает TraversalCallback.StoreChildNode(CandidateNodesOffset, HierarchyNodeSlice)
132 Ветка препроцессора — #if NANITE_HIERARCHY_TRAVERSAL_TYPE == NANITE_CULLING_TYPE_PERSISTENT_NODES_AND_CLUSTERS
133   Вызывает DeviceMemoryBarrierWithGroupSync()
137 Если (bOutputChild && HierarchyNodeSlice.bLeaf)
139   Объявляет — uint NumClusters = HierarchyNodeSlice.NumChildren;
141   Ветка препроцессора — #if CHECK_AND_TRIM_CLUSTER_COUNT
142     Объявляет — uint ClusterIndex = 0;
143     Вызывает WaveInterlockedAdd_(QueueState[0].TotalClusters, NumClusters, ClusterIndex)
146     Объявляет — const uint ClusterIndexEnd = min(ClusterIndex + NumClusters, MaxCandidateClusters);
147     Записывает в NumClusters значение (uint)max((int)ClusterIndexEnd - (int)ClusterIndex, 0)
150   Объявляет — uint CandidateClustersOffset = 0;
151   Вызывает WaveInterlockedAdd_(QueueState[0].PassState[QueueStateIndex].ClusterWriteOffset, NumClusters, CandidateClustersOffset)
153   Объявляет — const uint BaseClusterIndex = HierarchyNodeSlice.ChildStartReference & NANITE_MAX_CLUSTERS_PER_PAGE_MASK;
154   Объявляет — const uint StartIndex = CandidateClustersOffset;
155   Объявляет — const uint EndIndex = min(CandidateClustersOffset + NumClusters, MaxCandidateClusters);
157   Цикл — for (uint Index = StartIndex; Index < EndIndex; Index++)
159     Вызывает TraversalCallback.StoreCluster(Index, HierarchyNodeSlice, BaseClusterIndex + (Index - StartIndex))
163   Ветка препроцессора — #if NANITE_HIERARCHY_TRAVERSAL_TYPE == NANITE_CULLING_TYPE_PERSISTENT_NODES_AND_CLUSTERS
164     Вызывает DeviceMemoryBarrier()
167     Цикл — for (uint Index = StartIndex; Index < EndIndex;)
169       Объявляет — const uint BatchIndex = Index / NANITE_PERSISTENT_CLUSTER_CULLING_GROUP_SIZE;
170       Объявляет — const uint NextIndex = (Index & ~(NANITE_PERSISTENT_CLUSTER_CULLING_GROUP_SIZE - 1u)) + NANITE_PERSISTENT_CLUSTER_CULLING_GROUP_SIZE;
171       Объявляет — const uint MaxIndex = min(NextIndex, EndIndex);
172       Объявляет — const uint Num = MaxIndex - Index;
173       Вызывает TraversalCallback.AddToClusterBatch(BatchIndex, Num)
174       Записывает в Index значение NextIndex
179 Ветка препроцессора — #if NANITE_HIERARCHY_TRAVERSAL_TYPE == NANITE_CULLING_TYPE_PERSISTENT_NODES_AND_CLUSTERS
180   Вызывает DeviceMemoryBarrierWithGroupSync()
181   Если (GroupIndex == 0)
184     Вызывает InterlockedAdd(QueueState[0].PassState[QueueStateIndex].NodeCount, -(int)BatchSize)
188 Вызывает TraversalCallback.OnPostNodeVisit(HierarchyNodeSlice)
```

<a id="sym-925329"></a>

## ProcessClusterBatch

Shaders/Private/Nanite/NaniteHierarchyTraversal.ush, строка 196 · function

```
void ProcessClusterBatch(uint BatchStartIndex,uint BatchSize,uint GroupIndex)
```

AST · строки 196–212

```
198 Объявляет — FNaniteTraversalCallback TraversalCallback;
200 Если (GroupIndex < BatchSize)
202   Объявляет — const uint CandidateIndex = BatchStartIndex * NANITE_PERSISTENT_CLUSTER_CULLING_GROUP_SIZE + GroupIndex;
203   Объявляет — const uint4 PackedCluster = TraversalCallback.LoadPackedCluster(CandidateIndex);
205   Вызывает TraversalCallback.ProcessCluster(PackedCluster)
208 Ветка препроцессора — #if NANITE_HIERARCHY_TRAVERSAL_TYPE == NANITE_CULLING_TYPE_PERSISTENT_NODES_AND_CLUSTERS
210   Вызывает TraversalCallback.ClearClusterBatch(BatchStartIndex)
```

<a id="sym-925330"></a>

## PersistentNodeAndClusterCull

Shaders/Private/Nanite/NaniteHierarchyTraversal.ush, строка 251 · function

```
void PersistentNodeAndClusterCull(uint GroupIndex,uint QueueStateIndex)
```

AST · строки 251–364

```
253 Объявляет — FNaniteTraversalCallback TraversalCallback;
255 Объявляет — bool bProcessNodes = true;
256 Объявляет — uint NodeBatchReadyOffset = NANITE_MAX_BVH_NODES_PER_GROUP;
257 Объявляет — uint NodeBatchStartIndex = 0;
258 Объявляет — uint ClusterBatchStartIndex = 0xFFFFFFFFu;
260 Цикл с условием — while(true)
262   Вызывает GroupMemoryBarrierWithGroupSync()
263   Если (GroupIndex == 0)
265     Записывает в GroupNumCandidateNodes значение 0
266     Записывает в GroupNodeMask значение 0
269   Вызывает TraversalCallback.OnPreProcessNodeBatch(GroupIndex)
271   Вызывает GroupMemoryBarrierWithGroupSync()
273   Объявляет — uint NodeReadyMask = 0;
274   Если (bProcessNodes)
276     Если (NodeBatchReadyOffset == NANITE_MAX_BVH_NODES_PER_GROUP)
279       Если (GroupIndex == 0)
281         Вызывает InterlockedAdd(QueueState[0].PassState[QueueStateIndex].NodeReadOffset, NANITE_MAX_BVH_NODES_PER_GROUP, GroupNodeBatchStartIndex)
283       Вызывает GroupMemoryBarrierWithGroupSync()
285       Записывает в NodeBatchReadyOffset значение 0
286       Записывает в NodeBatchStartIndex значение GroupNodeBatchStartIndex
287       Если (NodeBatchStartIndex >= MaxNodes)
290         Записывает в bProcessNodes значение false
291         Переходит к следующей итерации — continue;
296     Объявляет — const uint NodeIndex = NodeBatchStartIndex + NodeBatchReadyOffset + GroupIndex;
297     Объявляет — bool bNodeReady = (NodeBatchReadyOffset + GroupIndex < NANITE_MAX_BVH_NODES_PER_GROUP);
298     Если (bNodeReady)
300       Записывает в bNodeReady значение TraversalCallback.LoadCandidateNodeDataToGroup(NodeIndex, GroupIndex)
303     Если (bNodeReady)
305       Вызывает InterlockedOr(GroupNodeMask, 1u << GroupIndex)
307     Вызывает AllMemoryBarrierWithGroupSync()
308     Записывает в NodeReadyMask значение GroupNodeMask
311     Если (NodeReadyMask & 1u)
313       Объявляет — uint BatchSize = firstbitlow(~NodeReadyMask);
314       Вызывает ProcessNodeBatch<FNaniteTraversalCallback>(BatchSize, GroupIndex, QueueStateIndex)
315       Если (GroupIndex < BatchSize)
318         Вызывает TraversalCallback.ClearCandidateNodeData(NodeIndex)
321       Обновляет NodeBatchReadyOffset операцией += с BatchSize
322       Переходит к следующей итерации — continue;
329   Если (ClusterBatchStartIndex == 0xFFFFFFFFu)
331     Если (GroupIndex == 0)
333       Вызывает InterlockedAdd(QueueState[0].PassState[QueueStateIndex].ClusterBatchReadOffset, 1, GroupClusterBatchStartIndex)
335     Вызывает GroupMemoryBarrierWithGroupSync()
336     Записывает в ClusterBatchStartIndex значение GroupClusterBatchStartIndex
339   Если (!bProcessNodes && GroupClusterBatchStartIndex >= GetMaxClusterBatches())
340     Выходит из ближайшего цикла или switch — break;
342   Если (GroupIndex == 0)
344     Записывает в GroupNodeCount значение QueueState[0].PassState[QueueStateIndex].NodeCount
345     Записывает в GroupClusterBatchReadySize значение TraversalCallback.LoadClusterBatch(ClusterBatchStartIndex)
347   Вызывает GroupMemoryBarrierWithGroupSync()
349   Объявляет — uint ClusterBatchReadySize = GroupClusterBatchReadySize;
350   Если (!bProcessNodes && ClusterBatchReadySize == 0)
351     Выходит из ближайшего цикла или switch — break;
353   Если ((bProcessNodes && ClusterBatchReadySize == NANITE_PERSISTENT_CLUSTER_CULLING_GROUP_SIZE) || (!bProcessNodes && ClusterBatchReadySize > 0))
355     Вызывает ProcessClusterBatch<FNaniteTraversalCallback>(ClusterBatchStartIndex, ClusterBatchReadySize, GroupIndex)
356     Записывает в ClusterBatchStartIndex значение 0xFFFFFFFFu
359   Если (bProcessNodes && GroupNodeCount == 0)
361     Записывает в bProcessNodes значение false
```

<a id="sym-925331"></a>

## NodeCull

Shaders/Private/Nanite/NaniteHierarchyTraversal.ush, строка 372 · function

```
void NodeCull(uint GroupID,uint GroupIndex,uint QueueStateIndex)
```

AST · строки 372–410

```
375 Объявляет — const uint NumNodes = CurrentNodeIndirectArgs[NodeLevel * NANITE_NODE_CULLING_ARG_COUNT + 3];
376 Объявляет — const uint LevelStartIndex = CurrentNodeIndirectArgs[NodeLevel * NANITE_NODE_CULLING_ARG_COUNT + 4];
377 Объявляет — const uint LevelEndIndex = min(LevelStartIndex + NumNodes, MaxNodes);
379 Объявляет — const uint StartIndex = LevelStartIndex + GroupID * NANITE_MAX_BVH_NODES_PER_GROUP;
380 Объявляет — const uint ClampedStartIndex = min(StartIndex, LevelEndIndex);
381 Объявляет — const uint ClampedEndIndex = min(StartIndex + NANITE_MAX_BVH_NODES_PER_GROUP, LevelEndIndex);
383 Объявляет — uint BatchSize = ClampedEndIndex - ClampedStartIndex;
385 Если (GroupIndex == 0)
387   Записывает в GroupNumCandidateNodes значение 0
389   Если (GroupID == 0)
392     Записывает в NextNodeIndirectArgs[(NodeLevel + 1) * NANITE_NODE_CULLING_ARG_COUNT + 4] значение LevelEndIndex
396 Вызывает GroupMemoryBarrierWithGroupSync()
398 Объявляет — const uint NodeIndex = ClampedStartIndex + GroupIndex;
400 Объявляет — FNaniteTraversalCallback TraversalCallback;
401 Вызывает TraversalCallback.OnPreProcessNodeBatch(GroupIndex)
403 Если (GroupIndex < BatchSize)
405   Вызывает TraversalCallback.LoadCandidateNodeDataToGroup(NodeIndex, GroupIndex, false)
408 Вызывает GroupMemoryBarrierWithGroupSync()
409 Вызывает ProcessNodeBatch<FNaniteTraversalCallback>(BatchSize, GroupIndex, QueueStateIndex)
```

<a id="sym-925332"></a>

## ClusterCull

Shaders/Private/Nanite/NaniteHierarchyTraversal.ush, строка 417 · function

```
void ClusterCull(uint GroupID,uint GroupIndex,uint QueueStateIndex)
```

AST · строки 417–425

```
419 Объявляет — const uint ClampedNumCandidateClusters = min(QueueState[0].PassState[QueueStateIndex].ClusterWriteOffset, MaxCandidateClusters);
420 Объявляет — const uint ClampedStartIndex = min(GroupID * NANITE_PERSISTENT_CLUSTER_CULLING_GROUP_SIZE, ClampedNumCandidateClusters);
421 Объявляет — const uint ClampedEndIndex = min((GroupID + 1) * NANITE_PERSISTENT_CLUSTER_CULLING_GROUP_SIZE, ClampedNumCandidateClusters);
423 Объявляет — const uint BatchSize = ClampedEndIndex - ClampedStartIndex;
424 Вызывает ProcessClusterBatch<FNaniteTraversalCallback>(GroupID, BatchSize, GroupIndex)
```

<a id="sym-925333"></a>

## GetMaxClusterBatches

Shaders/Private/Nanite/NaniteHierarchyTraversalCommon.ush, строка 25 · function

```
uint GetMaxClusterBatches()
```

AST · строки 25–25

```
25 Возвращает MaxCandidateClusters / NANITE_PERSISTENT_CLUSTER_CULLING_GROUP_SIZE
```

<a id="sym-925334"></a>

## IsPrimitiveShown

Shaders/Private/Nanite/NaniteInstanceCulling.usf, строка 27 · function

```
MAX_OCCUPANCY DISABLE_TARGET_OCCUPANCY_WARNING bool IsPrimitiveShown(FPrimitiveSceneData PrimitiveData,uint RenderFlags,bool bIsShadowPass)
```

AST · строки 27–130

```
29 Объявляет — const bool bCastShadow = (PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_CAST_SHADOWS) != 0u;
31 Объявляет — const bool bForceHidden = (PrimitiveData.VisibilityFlags & PRIMITIVE_VISIBILITY_FLAG_FORCE_HIDDEN) != 0u;
32 Объявляет — const bool bVisibleInGame = (PrimitiveData.VisibilityFlags & PRIMITIVE_VISIBILITY_FLAG_VISIBLE_IN_GAME) != 0u;
33 Объявляет — const bool bVisibleInEditor = (PrimitiveData.VisibilityFlags & PRIMITIVE_VISIBILITY_FLAG_VISIBLE_IN_EDITOR) != 0u;
34 Объявляет — const bool bVisibleInMainPass = (PrimitiveData.VisibilityFlags & PRIMITIVE_VISIBILITY_FLAG_VISIBLE_IN_MAIN_PASS) != 0u;
35 Объявляет — const bool bVisibleInReflectionCaptures = (PrimitiveData.VisibilityFlags & PRIMITIVE_VISIBILITY_FLAG_VISIBLE_IN_REFLECTION_CAPTURES) != 0u;
38 Объявляет — const bool bVisibleInSceneCaptureOnly = (PrimitiveData.VisibilityFlags & PRIMITIVE_VISIBILITY_FLAG_VISIBLE_IN_SCENE_CAPTURE_ONLY) != 0u;
39 Объявляет — const bool bHiddenInSceneCapture = (PrimitiveData.VisibilityFlags & PRIMITIVE_VISIBILITY_FLAG_HIDDEN_IN_SCENE_CAPTURE) != 0u;
40 Объявляет — const bool bVisibleInRayTracing = (PrimitiveData.VisibilityFlags & PRIMITIVE_VISIBILITY_FLAG_VISIBLE_IN_RAY_TRACING) != 0u;
41 Объявляет — const bool bCastHiddenShadow = (PrimitiveData.VisibilityFlags & PRIMITIVE_VISIBILITY_FLAG_CAST_HIDDEN_SHADOW) != 0u;
42 Объявляет — const bool bVisibleInLumenScene = (PrimitiveData.VisibilityFlags & PRIMITIVE_VISIBILITY_FLAG_VISIBLE_IN_LUMEN_SCENE) != 0u;
44 Объявляет — const bool bIsSceneCapture = (RenderFlags & NANITE_RENDER_FLAG_IS_SCENE_CAPTURE) != 0u;
45 Объявляет — const bool bIsReflectionCapture = (RenderFlags & NANITE_RENDER_FLAG_IS_REFLECTION_CAPTURE) != 0u;
46 Объявляет — const bool bIsGameView = (RenderFlags & NANITE_RENDER_FLAG_IS_GAME_VIEW) != 0u;
47 Объявляет — const bool bEditorShowFlag = (RenderFlags & NANITE_RENDER_FLAG_EDITOR_SHOW_FLAG_ENABLED) != 0u;
48 Объявляет — const bool bGameShowFlag = (RenderFlags & NANITE_RENDER_FLAG_GAME_SHOW_FLAG_ENABLED) != 0u;
49 Объявляет — const bool bIsLumenCapture = (RenderFlags & NANITE_RENDER_FLAG_IS_LUMEN_CAPTURE) != 0u;
52 Объявляет — const bool bIsMainPass = !bIsLumenCapture && !bIsShadowPass && (CULLING_PASS != CULLING_PASS_EXPLICIT_LIST);
54 Если (RenderFlags & NANITE_RENDER_FLAG_DRAW_ONLY_RAYTRACING_FAR_FIELD)
56   Возвращает (PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_RAYTRACING_FAR_FIELD)
59 Если (bForceHidden)
62   Возвращает false
65 Если (bIsMainPass && !bVisibleInMainPass)
67   Возвращает false
70 Если (bIsShadowPass && !bCastShadow)
73   Возвращает false
76 Если (bIsLumenCapture)
79   Если (!bVisibleInLumenScene)
81     Возвращает false
85   Если (bVisibleInRayTracing)
87     Возвращает true
91 Если (bIsSceneCapture)
93   Если (bHiddenInSceneCapture)
95     Возвращает false
98 Иначе
98   Если (bVisibleInSceneCaptureOnly)
100     Возвращает false
103 Если (bIsShadowPass && bCastHiddenShadow)
105   Возвращает true
108 Если (bEditorShowFlag)
110   Если (!bVisibleInEditor)
112     Возвращает false
115 Иначе
117   Если (!bVisibleInGame)
119     Возвращает false
123   Если (!bIsGameView && bGameShowFlag && !bVisibleInEditor)
125     Возвращает false
129 Возвращает true
```

<a id="sym-925335"></a>

## WriteOccludedInstance

Shaders/Private/Nanite/NaniteInstanceCulling.usf, строка 169 · function

```
void WriteOccludedInstance(uint ViewId,uint InstanceId)
```

AST · строки 169–175

```
171 Объявляет — uint OccludedInstanceOffset = 0;
172 Вызывает WaveInterlockedAddScalarInGroups(OutOccludedInstancesArgs[3], OutOccludedInstancesArgs[0], 64, 1, OccludedInstanceOffset)
173 Записывает в OutOccludedInstances[OccludedInstanceOffset].ViewId значение ViewId
174 Записывает в OutOccludedInstances[OccludedInstanceOffset].InstanceId значение InstanceId
```

<a id="sym-925336"></a>

## LoadInstancePrimitiveIdAndFlags

Shaders/Private/Nanite/NaniteInstanceCulling.usf, строка 274 · prototype

```
LoadInstancePrimitiveIdAndFlags(InstanceId,PrimitiveId,InstanceFlags)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 74](symbols-0921.md#sym-920040) · [строка 105](symbols-0921.md#sym-920041) · [строка 183](symbols-0921.md#sym-920046) · [строка 94](symbols-0929.md#sym-928075)

<a id="sym-925337"></a>

## Distance

Shaders/Private/Nanite/NaniteInstanceCulling.usf, строка 374 · prototype

```
Cull. Distance(PrimitiveData)
```

Реализация для этой записи пока не установлена.

<a id="sym-925338"></a>

## GlobalClipPlane

Shaders/Private/Nanite/NaniteInstanceCulling.usf, строка 378 · prototype

```
Cull. GlobalClipPlane()
```

Реализация для этой записи пока не установлена.

<a id="sym-925339"></a>

## FrustumHZB

Shaders/Private/Nanite/NaniteInstanceCulling.usf, строка 394 · prototype

```
Cull. FrustumHZB(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-925340"></a>

## WriteOccludedInstance

Shaders/Private/Nanite/NaniteInstanceCulling.usf, строка 400 · prototype

```
WriteOccludedInstance(ViewId,InstanceId)
```

Реализация для этой записи пока не установлена.

<a id="sym-925341"></a>

## StoreCandidateNodeData

Shaders/Private/Nanite/NaniteInstanceCulling.usf, строка 445 · prototype

```
StoreCandidateNodeData(OutCandidateNodes,NodeOffset,PackCandidateNode (Node),bIsPostPass)
```

Реализация для этой записи пока не установлена.

<a id="sym-925342"></a>

## WriteOccludedChunk

Shaders/Private/Nanite/NaniteInstanceHierarchyCulling.usf, строка 27 · function

```
void WriteOccludedChunk(uint ChunkId,uint ViewGroupId,uint OccludedViewMask)
```

AST · строки 27–38

```
29 Объявляет — uint OccludedChunkOffset = 0;
30 Вызывает WaveInterlockedAddScalarInGroups(OutOccludedChunkArgs[3], OutOccludedChunkArgs[0], 64, 1, OccludedChunkOffset)
32 Объявляет — FOccludedChunkDraw OccDraw;
33 Записывает в OccDraw.ViewGroupId значение ViewGroupId
34 Записывает в OccDraw.OccludedViewMask значение OccludedViewMask
35 Записывает в OccDraw.ChunkId значение ChunkId
37 Записывает в OutOccludedChunkDraws[OccludedChunkOffset] значение OccDraw
```

<a id="sym-925343"></a>

## AppendInstanceCullingWorkGroup

Shaders/Private/Nanite/NaniteInstanceHierarchyCulling.usf, строка 52 · function

```
bool AppendInstanceCullingWorkGroup(uint ItemChunksOffset,uint ViewGroupId,uint ActiveViewMask,bool bIsStaticSceneGeometry)
```

AST с фрагментами · строки 52–80

```
54 Объявляет — uint InstanceGroupsOutOffset = 0;
55 Вложенное определение — BRANCH
60 Операция — else { WaveInterlockedAddScalar_(OutInstanceWorkArgs[4u], 1u, InstanceGroupsOutOffset)
64 Записывает в InstanceGroupsOutOffset значение MaxInstanceWorkGroups - InstanceGroupsOutOffset - 1u
```

<a id="sym-925344"></a>

## UpdateChunkPreCullStat

Shaders/Private/Nanite/NaniteInstanceHierarchyCulling.usf, строка 82 · function

```
void UpdateChunkPreCullStat(uint NumChunks,bool bShouldUpdate)
```

AST · строки 82–94

```
84 Ветка препроцессора — #if DEBUG_FLAGS
85   Если (bShouldUpdate && (RenderFlags & NANITE_RENDER_FLAG_WRITE_STATS) != 0u)
87     Ветка препроцессора — #if CULLING_PASS == CULLING_PASS_OCCLUSION_POST
88       Вызывает InterlockedAdd(OutStatsBuffer[0].NumPostHierarchyChunksPreCull, NumChunks)
89       Ветка препроцессора — #else
90         Вызывает InterlockedAdd(OutStatsBuffer[0].NumMainHierarchyChunksPreCull, NumChunks)
```

<a id="sym-925345"></a>

## ProcessChunk

Shaders/Private/Nanite/NaniteInstanceHierarchyCulling.usf, строка 106 · function

```
void ProcessChunk(uint ChunkId,uint ViewGroupId,uint InOccludedViewMask)
```

AST с фрагментами · строки 106–224

```
108 Объявляет — FViewDrawGroup ViewDrawGroup = InViewDrawRanges[ViewGroupId];
110 Объявляет — uint CellId = ExplicitChunkCellIds[ChunkId];
111 Объявляет — FSceneHiearchyCellData CellData = GetSceneHiearchyCellData(CellId);
113 Объявляет — const float LevelCellSize = CellData.BlockData.LevelCellSize;
114 Объявляет — FInstanceChunkAttributes ChunkAttributes = LoadInstanceChunkAttributes(ChunkId, LevelCellSize * 2.0f, LevelCellSize * 0.5f);
117 Объявляет — FCellHeader CellHeader = GetCellHeader(CellId);
118 Объявляет — const bool bIsStaticSceneGeometry = (ChunkId - CellHeader.ItemChunksOffset) < CellHeader.NumStaticChunks;
120 Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET
122   Если ((ChunkAttributes.AnyFlags & PCAF_ANY_CAST_SHADOW) == 0u)
124     Завершает вызов без значения
129 Если ((RenderFlags & NANITE_RENDER_FLAG_DRAW_ONLY_RAYTRACING_FAR_FIELD) && (ChunkAttributes.AnyFlags & PCAF_ANY_RAYTRACING_FAR_FIELD) == 0u)
131   Завершает вызов без значения
135 Объявляет — FAabb CellRelativeBounds = ChunkAttributes.Aabb;
136 Объявляет — float3 ImplicitBoundsMin = float3(CellData.LocalCellCoord) * LevelCellSize - (LevelCellSize * 0.5f).xxx;
137 Объявляет — float3 LocalBoundsCenter = (CellRelativeBounds.Min + CellRelativeBounds.Max) * 0.5f + ImplicitBoundsMin;
138 Объявляет — float3 LocalBoundsExtent = (CellRelativeBounds.Max - CellRelativeBounds.Min) * 0.5f;
139 Объявляет — float2 InstanceDrawDistanceMinMaxSquared = ChunkAttributes.InstanceDrawDistanceMinMaxSquared;
140 Объявляет — bool bHasDrawDistance = InstanceDrawDistanceMinMaxSquared.x < InstanceDrawDistanceMinMaxSquared.y;
142 Ветка препроцессора — #if CULLING_PASS == CULLING_PASS_OCCLUSION_MAIN
143   Объявляет — uint OutOccludedViewMask = 0U;
145 Объявляет — uint ActiveViewMask = 0U;
147 Цикл — for (uint ViewIndex = 0; ViewIndex < ViewDrawGroup.NumViews; ++ViewIndex)
149   Ветка препроцессора — #if CULLING_PASS == CULLING_PASS_OCCLUSION_POST
151     Если ((InOccludedViewMask & (1U << ViewIndex)) == 0U)
153       Переходит к следующей итерации — continue;
156   Объявляет — uint ViewId = ViewDrawGroup.FirstView + ViewIndex;
158   Объявляет — FNaniteView NaniteView = GetNaniteView(ViewId);
161   Объявляет — const bool bIsOrtho = IsOrthoProjection(NaniteView.ViewToClip);
162   Объявляет — const bool bNearClip = (NaniteView.Flags & NANITE_VIEW_FLAG_NEAR_CLIP) != 0u;
163   Объявляет — const bool bViewHZB = (NaniteView.Flags & NANITE_VIEW_FLAG_HZBTEST) != 0u;
164   Объявляет — const bool bIsViewUncached = (NaniteView.Flags & NANITE_VIEW_FLAG_UNCACHED) != 0u;
168   Объявляет — float4x4 LocalToTranslatedWorld = MakeTranslationMatrix(DFFastToTranslatedWorld(CellData.BlockData.WorldPos, NaniteView.PreViewTranslation));
169   Объявляет — float4x4 PrevLocalToTranslatedWorld = MakeTranslationMatrix(DFFastToTranslatedWorld(CellData.BlockData.WorldPos, NaniteView.PrevPreViewTranslationHZB));
171   Объявляет — FBoxCull Cull;
172   Вызывает Cull.Init(NaniteView, LocalBoundsCenter, LocalBoundsExtent, float4(1.0f, 1.0f, 1.0f, 1.0f), LocalToTranslatedWorld, PrevLocalToTranslatedWorld)
173   Если (CULLING_PASS == CULLING_PASS_OCCLUSION_POST)
175     Записывает в Cull.bSkipCullFrustum значение true
176     Записывает в Cull.bSkipCullGlobalClipPlane значение true
179   Ветка препроцессора — #if CULLING_PASS == CULLING_PASS_OCCLUSION_MAIN
180     Вызывает Cull.DistanceConservative(bHasDrawDistance, InstanceDrawDistanceMinMaxSquared.x, InstanceDrawDistanceMinMaxSquared.y)
181     Вызывает Cull.GlobalClipPlane()
183   Объявляет — BRANCH if( Cull.bIsVisible )
186   Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET
187     Записывает в Cull.PageFlagMask значение VSM_FLAG_ANY_UNCACHED
190     Записывает в Cull.bIsStaticGeometry значение true
194     Записывает в Cull.bUseReceiverMask значение Cull.bUseReceiverMask && Cull.bIsViewUncached
198   Объявляет — const bool bClampToPageLevel = false;
199   Вызывает Cull.FrustumHZB( bClampToPageLevel )
202   Ветка препроцессора — #if CULLING_PASS == CULLING_PASS_OCCLUSION_MAIN
203     Если ( Cull.bWasOccluded )
205       Обновляет OutOccludedViewMask операцией |= с 1U << ViewIndex
208   Если ( Cull.bIsVisible && !Cull.bWasOccluded )
210     Обновляет ActiveViewMask операцией |= с 1U << ViewIndex
214 Ветка препроцессора — #if CULLING_PASS == CULLING_PASS_OCCLUSION_MAIN
215   Если ( OutOccludedViewMask != 0u)
217     Вызывает WriteOccludedChunk(ChunkId, ViewGroupId, OutOccludedViewMask)
220 Если (ActiveViewMask != 0u)
222   Вызывает AppendInstanceCullingWorkGroup(ChunkId, ViewGroupId, ActiveViewMask, bIsStaticSceneGeometry)
```

<a id="sym-925346"></a>

## WorkGroupLoadBalancer_GetNumItems

Shaders/Private/Nanite/NaniteInstanceHierarchyCulling.usf, строка 238 · prototype

```
UpdateChunkPreCullStat (,WorkGroupSetup.DispatchThreadId==0u) WorkGroupLoadBalancer_GetNumItems()
```

Реализация для этой записи пока не установлена.

<a id="sym-925347"></a>

## ProcessChunk

Shaders/Private/Nanite/NaniteInstanceHierarchyCulling.usf, строка 286 · prototype

```
ProcessChunk(ChunkId,ViewGroupId,InOccludedViewMask)
```

Вхождение вызова · строки 286–286

```
286 В теле другой функции вызывается ProcessChunk(ChunkId, ViewGroupId, InOccludedViewMask). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925348"></a>

## InitArgs

Shaders/Private/Nanite/NaniteInstanceHierarchyCulling.usf, строка 318 · function

```
[numthreads (1,1,1)]void InitArgs()
```

AST · строки 318–349

```
320 Записывает в OutInstanceWorkArgs0[0] значение 0
321 Записывает в OutInstanceWorkArgs0[1] значение 1
322 Записывает в OutInstanceWorkArgs0[2] значение 1
323 Записывает в OutInstanceWorkArgs0[3] значение 0
326 Записывает в OutInstanceWorkArgs0[4] значение 0
327 Записывает в OutInstanceWorkArgs0[5] значение 1
328 Записывает в OutInstanceWorkArgs0[6] значение 1
329 Записывает в OutInstanceWorkArgs0[7] значение 0
331 Ветка препроцессора — #if OCCLUSION_CULLING
333   Записывает в OutOccludedChunkArgs[0] значение 0
334   Записывает в OutOccludedChunkArgs[1] значение 1
335   Записывает в OutOccludedChunkArgs[2] значение 1
336   Записывает в OutOccludedChunkArgs[3] значение 0
338   Записывает в OutInstanceWorkArgs1[0] значение 0
339   Записывает в OutInstanceWorkArgs1[1] значение 1
340   Записывает в OutInstanceWorkArgs1[2] значение 1
341   Записывает в OutInstanceWorkArgs1[3] значение 0
344   Записывает в OutInstanceWorkArgs1[4] значение 0
345   Записывает в OutInstanceWorkArgs1[5] значение 1
346   Записывает в OutInstanceWorkArgs1[6] значение 1
347   Записывает в OutInstanceWorkArgs1[7] значение 0
```

<a id="sym-925349"></a>

## InstanceHierarchySanitizeInstanceArgsCS

Shaders/Private/Nanite/NaniteInstanceHierarchyCulling.usf, строка 357 · function

```
[numthreads (1,1,1)]void InstanceHierarchySanitizeInstanceArgsCS()
```

AST · строки 357–364

```
359 Записывает в InOutInstanceWorkArgs[0] значение min(InOutInstanceWorkArgs[0], GroupWorkArgsMaxCount)
362 Объявляет — uint ClampedNumStatic = min(InOutInstanceWorkArgs[4], GroupWorkArgsMaxCount);
363 Записывает в InOutInstanceWorkArgs[4] значение ClampedNumStatic
```

<a id="sym-925350"></a>

## GetNaniteFilterFlags

Shaders/Private/Nanite/NanitePrimitiveFilter.usf, строка 26 · function

```
uint GetNaniteFilterFlags(const FPrimitiveSceneData PrimitiveData)
```

AST · строки 26–29

```
28 Возвращает PrimitiveData.PackedNaniteFlags
```

<a id="sym-925351"></a>

## PrintLeftAlign

Shaders/Private/Nanite/NanitePrintStats.usf, строка 46 · function

```
void PrintLeftAlign(inout FShaderPrintContext Context,uint Value)
```

AST · строки 46–65

```
48 Объявляет — int Len = 9;
50 Объявляет — uint Tmp = Value;
51 Цикл с условием — while (Tmp >= 10)
53   Обновляет Tmp операцией /= с 10
54   Операция — Len--
57 Цикл с условием — while (Len > 0)
59   Вызывает PrintSymbol(Context, _SPC_)
60   Операция — Len--
64 Вызывает Print(Context, Value)
```

<a id="sym-925352"></a>

## PrintStats

Shaders/Private/Nanite/NanitePrintStats.usf, строка 68 · function

```
[numthreads (1,1,1)]void PrintStats()
```

AST · строки 68–417

```
70 Объявляет — const uint HWClusterCounterIndex = GetHWClusterCounterIndex(RenderFlags);
72 Объявляет — const float TopMargin = 0.05f;
73 Объявляет — const float HeadlineX = 0.77f;
74 Объявляет — const float ItemX = 0.78f;
76 Объявляет — FShaderPrintContext Context = InitShaderPrintContext(true, float2(HeadlineX, TopMargin));
78 Ветка препроцессора — #if PRINT_PASS == 0
80   Записывает в Context.Pos.x значение HeadlineX
81   Вызывает Print(Context, TEXT("Main"), FontOrange)
82   Вызывает Newline(Context)
84   Если (InStatsBuffer[0].NumPrimaryViews > 0)
86     Записывает в Context.Pos.x значение ItemX
87     Вызывает Print(Context, TEXT("Pri Views "), FontYellow)
88     Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumPrimaryViews)
89     Вызывает Newline(Context)
91     Записывает в Context.Pos.x значение ItemX
92     Вызывает Print(Context, TEXT("Views     "), FontYellow)
93     Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumTotalViews)
94     Вызывает Newline(Context)
96   Записывает в Context.Pos.x значение ItemX
97   Вызывает Print(Context, TEXT("  H-Chunks"), FontYellow)
98   Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumMainHierarchyChunksPreCull)
99   Вызывает Newline(Context)
101   Записывает в Context.Pos.x значение ItemX
102   Вызывает Print(Context, TEXT("  Pre-Cull"), FontYellow)
103   Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumMainInstancesPreCull)
104   Вызывает Newline(Context)
106   Записывает в Context.Pos.x значение ItemX
107   Вызывает Print(Context, TEXT(" Post-Cull"), FontYellow)
108   Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumMainInstancesPostCull)
109   Вызывает Newline(Context)
111   Записывает в Context.Pos.x значение ItemX
112   Вызывает Print(Context, TEXT("NodeVisits"), FontYellow)
113   Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumMainVisitedNodes)
114   Вызывает Newline(Context)
116   Записывает в Context.Pos.x значение ItemX
117   Вызывает Print(Context, TEXT("Candidates"), FontYellow)
118   Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumMainCandidateClusters)
119   Вызывает Newline(Context)
121   Записывает в Context.Pos.x значение ItemX
122   Вызывает Print(Context, TEXT("ClustersSW"), FontYellow)
123   Вызывает PrintLeftAlign(Context, MainPassRasterizeArgsSWHW[0])
124   Вызывает Newline(Context)
126   Записывает в Context.Pos.x значение ItemX
127   Вызывает Print(Context, TEXT("ClustersHW"), FontYellow)
128   Вызывает PrintLeftAlign(Context, MainPassRasterizeArgsSWHW[HWClusterCounterIndex])
129   Вызывает Newline(Context)
131   Записывает в Context.Pos.x значение ItemX
132   Вызывает Print(Context, TEXT("  Clusters"), FontYellow)
133   Вызывает PrintLeftAlign(Context, MainPassRasterizeArgsSWHW[0] + MainPassRasterizeArgsSWHW[HWClusterCounterIndex])
134   Вызывает Newline(Context)
135   Вызывает Newline(Context)
136   Ветка препроцессора — #else
137     Обновляет Context.Pos.y операцией += с (InStatsBuffer[0].NumPrimaryViews > 0 ? 11 : 9) * ShaderPrintData.FontSpacing.y
140 Ветка препроцессора — #if TWO_PASS_CULLING
141   Ветка препроцессора — #if PRINT_PASS == 1
143     Записывает в Context.Pos.x значение HeadlineX
144     Вызывает Print(Context, TEXT("Post"), FontOrange)
145     Вызывает Newline(Context)
147     Записывает в Context.Pos.x значение ItemX
148     Вызывает Print(Context, TEXT("  H-Chunks"), FontYellow)
149     Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumPostHierarchyChunksPreCull)
150     Вызывает Newline(Context)
152     Записывает в Context.Pos.x значение ItemX
153     Вызывает Print(Context, TEXT("  Pre-Cull"), FontYellow)
154     Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumPostInstancesPreCull)
155     Вызывает Newline(Context)
157     Записывает в Context.Pos.x значение ItemX
158     Вызывает Print(Context, TEXT(" Post-Cull"), FontYellow)
159     Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumPostInstancesPostCull)
160     Вызывает Newline(Context)
162     Записывает в Context.Pos.x значение ItemX
163     Вызывает Print(Context, TEXT("NodeVisits"), FontYellow)
164     Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumPostVisitedNodes)
165     Вызывает Newline(Context)
167     Записывает в Context.Pos.x значение ItemX
168     Вызывает Print(Context, TEXT("Candidates"), FontYellow)
169     Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumPostCandidateClusters)
170     Вызывает Newline(Context)
172     Записывает в Context.Pos.x значение ItemX
173     Вызывает Print(Context, TEXT("ClustersSW"), FontYellow)
174     Вызывает PrintLeftAlign(Context, PostPassRasterizeArgsSWHW[0])
175     Вызывает Newline(Context)
177     Записывает в Context.Pos.x значение ItemX
178     Вызывает Print(Context, TEXT("ClustersHW"), FontYellow)
179     Вызывает PrintLeftAlign(Context, PostPassRasterizeArgsSWHW[HWClusterCounterIndex])
180     Вызывает Newline(Context)
182     Записывает в Context.Pos.x значение ItemX
183     Вызывает Print(Context, TEXT("  Clusters"), FontYellow)
184     Вызывает PrintLeftAlign(Context, PostPassRasterizeArgsSWHW[0] + PostPassRasterizeArgsSWHW[HWClusterCounterIndex])
185     Вызывает Newline(Context)
186     Вызывает Newline(Context)
187     Ветка препроцессора — #else
188       Обновляет Context.Pos.y операцией += с 9 * ShaderPrintData.FontSpacing.y
192 Ветка препроцессора — #if PRINT_PASS == 2
194   Записывает в Context.Pos.x значение HeadlineX
195   Вызывает Print(Context, TEXT("Total"), FontOrange)
196   Вызывает Newline(Context)
198   Записывает в Context.Pos.x значение ItemX
199   Вызывает Print(Context, TEXT("  Clusters"), FontYellow)
200   Ветка препроцессора — #if TWO_PASS_CULLING
201     Вызывает PrintLeftAlign(Context, MainPassRasterizeArgsSWHW[0] + MainPassRasterizeArgsSWHW[HWClusterCounterIndex] + PostPassRasterizeArgsSWHW[0] + PostPassRasterizeArgsSWHW[HWClusterCounterIndex])
202     Ветка препроцессора — #else
203       Вызывает PrintLeftAlign(Context, MainPassRasterizeArgsSWHW[0] + MainPassRasterizeArgsSWHW[HWClusterCounterIndex])
205   Вызывает Newline(Context)
207   Записывает в Context.Pos.x значение ItemX
208   Вызывает Print(Context, TEXT("      Tris"), FontYellow)
209   Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumTris)
210   Вызывает Newline(Context)
212   Записывает в Context.Pos.x значение ItemX
213   Вызывает Print(Context, TEXT("     Verts"), FontYellow)
214   Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumVerts)
215   Вызывает Newline(Context)
217   Записывает в Context.Pos.x значение ItemX
218   Вызывает Print(Context, TEXT("    Bricks"), FontYellow)
219   Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumBricks)
220   Вызывает Newline(Context)
222   Записывает в Context.Pos.x значение ItemX
223   Вызывает Print(Context, TEXT("    BrickT"), FontYellow)
224   Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumBrickThreads)
225   Вызывает Newline(Context)
227   Записывает в Context.Pos.x значение ItemX
228   Вызывает Print(Context, TEXT("LGE P-RECT"), FontYellow)
229   Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumLargePageRectClusters)
230   Ветка препроцессора — #else
231     Обновляет Context.Pos.y операцией += с 8 * ShaderPrintData.FontSpacing.y
234 Ветка препроцессора — #if PRINT_PASS == 3
237   Записывает в Context.Pos.x значение HeadlineX
238   Вызывает Print(Context, TEXT("Immediate"), FontOrange)
239   Вызывает Newline(Context)
241   Записывает в Context.Pos.x значение ItemX
242   Вызывает Print(Context, TEXT("   Patches"), FontYellow)
243   Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumImmediatePatches)
244   Вызывает Newline(Context)
246   Записывает в Context.Pos.x значение HeadlineX
247   Вызывает Print(Context, TEXT("Diced Tris"), FontOrange)
248   Вызывает Newline(Context)
250   Записывает в Context.Pos.x значение ItemX
251   Вызывает Print(Context, TEXT("  Clusters"), FontYellow)
252   Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumDicedTrianglesClusters)
253   Вызывает Newline(Context)
255   Записывает в Context.Pos.x значение ItemX
256   Вызывает Print(Context, TEXT("   Patches"), FontYellow)
257   Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumDicedTrianglesPatches)
258   Вызывает Newline(Context)
260   Записывает в Context.Pos.x значение HeadlineX
261   Вызывает Print(Context, TEXT("Split Patches"), FontOrange)
262   Вызывает Newline(Context)
264   Записывает в Context.Pos.x значение ItemX
265   Вызывает Print(Context, TEXT(" Candidate"), FontYellow)
266   Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumCandidateSplitPatches)
267   Вызывает Newline(Context)
269   Записывает в Context.Pos.x значение ItemX
270   Вызывает Print(Context, TEXT("   Visible"), FontYellow)
271   Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumVisibleSplitPatches)
272   Вызывает Newline(Context)
274   Записывает в Context.Pos.x значение HeadlineX
275   Вызывает Print(Context, TEXT("Assembly Parts"), FontOrange)
276   Вызывает Newline(Context)
278   Записывает в Context.Pos.x значение ItemX
279   Вызывает Print(Context, TEXT("   Visible"), FontYellow)
280   Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumAssemblyTransforms)
281   Вызывает Newline(Context)
282   Ветка препроцессора — #else
283     Обновляет Context.Pos.y операцией += с 12 * ShaderPrintData.FontSpacing.y
286 Ветка препроцессора — #if PRINT_PASS == 4
288   Записывает в Context.Pos.x значение HeadlineX
289   Вызывает Print(Context, TEXT("Raster Bins"), FontOrange)
290   Вызывает Newline(Context)
292   Записывает в Context.Pos.x значение ItemX
293   Вызывает Print(Context, TEXT("      Bins"), FontYellow)
294   Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumActiveRasterBins)
295   Вызывает Newline(Context)
297   Записывает в Context.Pos.x значение ItemX
298   Вызывает Print(Context, TEXT("    Groups"), FontYellow)
299   Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumActiveRasterGroups)
300   Вызывает Newline(Context)
302   Записывает в Context.Pos.x значение ItemX
303   Вызывает Print(Context, TEXT("  SW Empty"), FontYellow)
304   Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumEmptySWRasterGroups)
305   Вызывает Newline(Context)
307   Записывает в Context.Pos.x значение ItemX
308   Вызывает Print(Context, TEXT("  HW Empty"), FontYellow)
309   Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumEmptyHWRasterGroups)
310   Вызывает Newline(Context)
312   Записывает в Context.Pos.x значение ItemX
313   Вызывает Print(Context, TEXT("   MainInd"), FontYellow)
314   Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumMainPassIndirections)
315   Вызывает Newline(Context)
317   Записывает в Context.Pos.x значение ItemX
318   Вызывает Print(Context, TEXT("   PostInd"), FontYellow)
319   Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumPostPassIndirections)
320   Вызывает Newline(Context)
321   Вызывает Newline(Context)
324   Записывает в Context.Pos.x значение HeadlineX
325   Вызывает Print(Context, TEXT("Shading Bins"), FontOrange)
326   Вызывает Newline(Context)
328   Записывает в Context.Pos.x значение ItemX
329   Вызывает Print(Context, TEXT("      Bins"), FontYellow)
330   Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumTotalShadingBins)
331   Вызывает Newline(Context)
333   Если (InStatsBuffer[0].NumTotalShadingGroups != 0xFFFFFFFFu)
335     Записывает в Context.Pos.x значение ItemX
336     Вызывает Print(Context, TEXT("    Groups"), FontYellow)
337     Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumTotalShadingGroups)
338     Вызывает Newline(Context)
341   Записывает в Context.Pos.x значение ItemX
342   Вызывает Print(Context, TEXT("     Empty"), FontYellow)
343   Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumEmptyShadingDispatches)
344   Вызывает Newline(Context)
345   Вызывает Newline(Context)
348   Записывает в Context.Pos.x значение HeadlineX
349   Вызывает Print(Context, TEXT("Shading"), FontOrange)
350   Вызывает Newline(Context)
352   Записывает в Context.Pos.x значение ItemX
353   Вызывает Print(Context, TEXT("    Pixels"), FontYellow)
354   Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumNanitePixels)
355   Вызывает Newline(Context)
357   Записывает в Context.Pos.x значение ItemX
358   Вызывает Print(Context, TEXT(" QuadEvals"), FontYellow)
359   Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumShadedQuads)
360   Вызывает Newline(Context)
362   Записывает в Context.Pos.x значение ItemX
363   Вызывает Print(Context, TEXT("PixelEvals"), FontYellow)
364   Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumShadedPixels)
365   Вызывает Newline(Context)
367   Объявляет — const uint NumEvals = InStatsBuffer[0].NumShadedPixels + InStatsBuffer[0].NumShadedQuads * 4;
368   Записывает в Context.Pos.x значение ItemX
369   Вызывает Print(Context, TEXT("TotalEvals"), FontYellow)
370   Вызывает PrintLeftAlign(Context, NumEvals)
371   Вызывает Newline(Context)
373   Записывает в Context.Pos.x значение ItemX
374   Вызывает Print(Context, TEXT("   Helpers"), FontYellow)
375   Вызывает PrintLeftAlign(Context, InStatsBuffer[0].NumHelperLanes)
376   Вызывает Newline(Context)
378   Объявляет — const float HelperPct = float(InStatsBuffer[0].NumHelperLanes) / float(NumEvals);
380   Записывает в Context.Pos.x значение ItemX
381   Вызывает Print(Context, TEXT("  Helper %"), FontYellow)
382   Вызывает PrintLeftAlign(Context, uint(round(HelperPct * 100.0f)))
383   Ветка препроцессора — #else
384     Обновляет Context.Pos.y операцией += с 17 * ShaderPrintData.FontSpacing.y
387 Ветка препроцессора — #if PRINT_PASS == 5
388   Если (InStatsBuffer[0].Debug[0] || InStatsBuffer[0].Debug[1] || InStatsBuffer[0].Debug[2] || InStatsBuffer[0].Debug[3])
391     Записывает в Context.Pos.x значение HeadlineX
392     Вызывает Print(Context, TEXT("Debug"), FontOrange)
393     Вызывает Newline(Context)
395     Записывает в Context.Pos.x значение ItemX
396     Вызывает Print(Context, TEXT("    Debug0"), FontYellow)
397     Вызывает PrintLeftAlign(Context, InStatsBuffer[0].Debug[0])
398     Вызывает Newline(Context)
400     Записывает в Context.Pos.x значение ItemX
401     Вызывает Print(Context, TEXT("    Debug1"), FontYellow)
402     Вызывает PrintLeftAlign(Context, InStatsBuffer[0].Debug[1])
403     Вызывает Newline(Context)
405     Записывает в Context.Pos.x значение ItemX
406     Вызывает Print(Context, TEXT("    Debug2"), FontYellow)
407     Вызывает PrintLeftAlign(Context, InStatsBuffer[0].Debug[2])
408     Вызывает Newline(Context)
410     Записывает в Context.Pos.x значение ItemX
411     Вызывает Print(Context, TEXT("    Debug3"), FontYellow)
412     Вызывает PrintLeftAlign(Context, InStatsBuffer[0].Debug[3])
413     Вызывает Newline(Context)
414     Вызывает Newline(Context)
```

<a id="sym-925353"></a>

## CalculateClusterIndirectArgs

Shaders/Private/Nanite/NanitePrintStats.usf, строка 424 · function

```
[numthreads (1,1,1)]void CalculateClusterIndirectArgs()
```

AST · строки 424–444

```
426 Объявляет — const uint HWClusterCounterIndex = GetHWClusterCounterIndex(RenderFlags);
428 Объявляет — uint NumClustersSW = MainPassRasterizeArgsSWHW[0];
429 Объявляет — uint NumClustersHW = MainPassRasterizeArgsSWHW[HWClusterCounterIndex];
431 Ветка препроцессора — #if TWO_PASS_CULLING
432   Обновляет NumClustersSW операцией += с PostPassRasterizeArgsSWHW[0]
433   Обновляет NumClustersHW операцией += с PostPassRasterizeArgsSWHW[HWClusterCounterIndex]
436 Объявляет — uint NumClusters = NumClustersSW + NumClustersHW;
438 Записывает в OutClusterStatsArgs[0] значение (NumClusters + 63) / 64
439 Записывает в OutClusterStatsArgs[1] значение 1
440 Записывает в OutClusterStatsArgs[2] значение 1
442 Записывает в OutClusterStats[0] значение NumClustersHW
443 Записывает в OutClusterStats[1] значение NumClustersSW
```

<a id="sym-925354"></a>

## CalculateRasterStats

Shaders/Private/Nanite/NanitePrintStats.usf, строка 451 · function

```
[numthreads (1,1,1)]void CalculateRasterStats()
```

AST с фрагментами · строки 451–528

```
454 Записывает в OutStatsBuffer[0].NumMainVisitedNodes значение QueueState[0].PassState[0].NodeWriteOffset
455 Записывает в OutStatsBuffer[0].NumMainCandidateClusters значение QueueState[0].PassState[0].ClusterWriteOffset
456 Записывает в OutStatsBuffer[0].NumPostVisitedNodes значение QueueState[0].PassState[1].NodeWriteOffset
457 Записывает в OutStatsBuffer[0].NumPostCandidateClusters значение QueueState[0].PassState[1].ClusterWriteOffset
459 Записывает в OutStatsBuffer[0].NumAssemblyTransforms значение QueueState[0].AssemblyTransformsWriteOffset
461 Объявляет — uint NumEmptySWRasterGroups = 0;
462 Объявляет — uint NumEmptyHWRasterGroups = 0;
464 Объявляет — uint NumActiveRasterGroups = 0;
465 Объявляет — uint NumActiveRasterBins = 0;
466 Объявляет — uint NumMainPassIndirections = 0;
467 Объявляет — uint NumPostPassIndirections = 0;
469 Объявляет — LOOP for (uint BinIndex = 0;
470 Операция — BinIndex < NumMainPassRasterBins
470 Фрагмент с неоднозначным синтаксисом — ++BinIndex)
472 Если ((MainPassRasterBinMeta[BinIndex].MaterialFlags & NANITE_MATERIAL_FLAG_USED) != 0u)
474   Операция — NumActiveRasterBins++
475   Ветка препроцессора — #if TWO_PASS_CULLING
476     Операция — NumActiveRasterBins++
481 Объявляет — LOOP for (uint GroupIndex = 0;
482 Операция — GroupIndex < NumMainPassRasterGroups
482 Фрагмент с неоднозначным синтаксисом — ++GroupIndex)
484 Если ((MainPassRasterGroupMeta[GroupIndex].MaterialFlags_DepthBlock & NANITE_MATERIAL_FLAG_USED) != 0)
486   Объявляет — const uint SWCount = MainPassRasterGroupMeta[GroupIndex].SWCount;
487   Объявляет — const uint HWCount = MainPassRasterGroupMeta[GroupIndex].HWCount;
489   Обновляет NumEmptySWRasterGroups операцией += с (SWCount != 0u ? 0u : 1u)
490   Обновляет NumEmptyHWRasterGroups операцией += с (HWCount != 0u ? 0u : 1u)
492   Обновляет NumMainPassIndirections операцией += с SWCount + HWCount
493   Операция — NumActiveRasterGroups++
497 Ветка препроцессора — #if TWO_PASS_CULLING
498   Объявляет — LOOP for (uint GroupIndex = 0;
499   Операция — GroupIndex < NumPostPassRasterGroups
499   Фрагмент с неоднозначным синтаксисом — ++GroupIndex)
501   Если ((PostPassRasterGroupMeta[GroupIndex].MaterialFlags_DepthBlock & NANITE_MATERIAL_FLAG_USED) != 0)
503     Объявляет — const uint SWCount = PostPassRasterGroupMeta[GroupIndex].SWCount;
504     Объявляет — const uint HWCount = PostPassRasterGroupMeta[GroupIndex].HWCount;
506     Обновляет NumEmptySWRasterGroups операцией += с (SWCount != 0u ? 0u : 1u)
507     Обновляет NumEmptyHWRasterGroups операцией += с (HWCount != 0u ? 0u : 1u)
509     Обновляет NumPostPassIndirections операцией += с SWCount + HWCount
511     Операция — NumActiveRasterGroups++
516 Записывает в OutStatsBuffer[0].NumActiveRasterBins значение NumActiveRasterBins
517 Записывает в OutStatsBuffer[0].NumActiveRasterGroups значение NumActiveRasterGroups
518 Записывает в OutStatsBuffer[0].NumEmptySWRasterGroups значение NumEmptySWRasterGroups
519 Записывает в OutStatsBuffer[0].NumEmptyHWRasterGroups значение NumEmptyHWRasterGroups
520 Записывает в OutStatsBuffer[0].NumTotalShadingBins значение 0
521 Записывает в OutStatsBuffer[0].NumTotalShadingGroups значение 0
522 Записывает в OutStatsBuffer[0].NumEmptyShadingDispatches значение 0
523 Записывает в OutStatsBuffer[0].NumShadedQuads значение 0
524 Записывает в OutStatsBuffer[0].NumShadedPixels значение 0
525 Записывает в OutStatsBuffer[0].NumHelperLanes значение 0
526 Записывает в OutStatsBuffer[0].NumMainPassIndirections значение NumMainPassIndirections
527 Записывает в OutStatsBuffer[0].NumPostPassIndirections значение NumPostPassIndirections
```

<a id="sym-925355"></a>

## CalculateShadingStats

Shaders/Private/Nanite/NanitePrintStats.usf, строка 531 · function

```
[numthreads (1,1,1)]void CalculateShadingStats()
```

AST с фрагментами · строки 531–554

```
533 Объявляет — uint NumEmptyShadingDispatches = 0;
535 Объявляет — const uint NumShadingDispatches = NumShadingGroups != 0xFFFFFFFFu ? NumShadingGroups : NumShadingBins;
536 Объявляет — LOOP for (uint i = 0;
537 Операция — i < NumShadingDispatches
537 Фрагмент с неоднозначным синтаксисом — ++i)
539 Объявляет — const uint ArgCount = 4u;
540 Если (ShadingDispatchArgs.Load(i * ArgCount * 4u) == 0)
542   Операция — ++NumEmptyShadingDispatches
546 Записывает в OutStatsBuffer[0].NumTotalShadingBins значение NumShadingBins
547 Записывает в OutStatsBuffer[0].NumTotalShadingGroups значение NumShadingGroups
548 Записывает в OutStatsBuffer[0].NumEmptyShadingDispatches значение NumEmptyShadingDispatches
550 Записывает в OutStatsBuffer[0].NumNanitePixels значение ShadingBinStats[0].TotalNanitePixels
551 Записывает в OutStatsBuffer[0].NumShadedQuads значение ShadingBinStats[0].TotalShadedQuads
552 Записывает в OutStatsBuffer[0].NumShadedPixels значение ShadingBinStats[0].TotalShadedPixels
553 Записывает в OutStatsBuffer[0].NumHelperLanes значение ShadingBinStats[0].TotalHelperCount
```

<a id="sym-925356"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Nanite/NanitePrintStats.usf, строка 599 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-925357"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Nanite/NanitePrintStats.usf, строка 633 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-925358"></a>

## InterlockedAdd

Shaders/Private/Nanite/NanitePrintStats.usf, строка 648 · prototype

```
InterlockedAdd(OutPerformanceFeedbackBuffer[BufEntryOffset+VSM_NPF_ENTRY_HW_CLUSTERS],ClustersHW)
```

Вхождение вызова · строки 648–648

```
648 В теле другой функции вызывается InterlockedAdd(OutPerformanceFeedbackBuffer[BufEntryOffset + VSM_NPF_ENTRY_HW_CLUSTERS], ClustersHW). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925359"></a>

## InterlockedAdd

Shaders/Private/Nanite/NanitePrintStats.usf, строка 652 · prototype

```
InterlockedAdd(OutPerformanceFeedbackBuffer[BufEntryOffset+VSM_NPF_ENTRY_SW_CLUSTERS],ClustersSW)
```

Вхождение вызова · строки 652–652

```
652 В теле другой функции вызывается InterlockedAdd(OutPerformanceFeedbackBuffer[BufEntryOffset + VSM_NPF_ENTRY_SW_CLUSTERS], ClustersSW). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925360"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Nanite/NanitePrintStats.usf, строка 687 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-925361"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Nanite/NanitePrintStats.usf, строка 716 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-925362"></a>

## GetRasterBinMaterialFlags

Shaders/Private/Nanite/NaniteRasterBinning.usf, строка 46 · function

```
FNaniteMaterialFlags GetRasterBinMaterialFlags(uint RasterBin)
```

Возвращает результат GetRasterBinMaterialFlags с аргументами OutRasterBinMeta, RasterBin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает GetRasterBinMaterialFlags(OutRasterBinMeta, RasterBin)
```

<a id="sym-925363"></a>

## GetRasterBinGroup

Shaders/Private/Nanite/NaniteRasterBinning.usf, строка 51 · function

```
uint GetRasterBinGroup(uint RasterBinIndex)
```

AST · строки 51–58

```
53 Если (RasterBinIndex == NANITE_INVALID_RASTER_BIN)
55   Возвращает NANITE_INVALID_RASTER_GROUP
57 Возвращает OutRasterBinMeta[RasterBinIndex].GroupIndex
```

<a id="sym-925364"></a>

## GetRasterBinDepthBlock

Shaders/Private/Nanite/NaniteRasterBinning.usf, строка 60 · function

```
uint GetRasterBinDepthBlock(uint GroupIndex)
```

AST · строки 60–63

```
62 Возвращает OutRasterGroupMeta[GroupIndex].MaterialFlags_DepthBlock >> 16
```

<a id="sym-925365"></a>

## InitRasterGroup

Shaders/Private/Nanite/NaniteRasterBinning.usf, строка 65 · function

```
void InitRasterGroup(uint GroupIndex)
```

AST · строки 65–70

```
67 Записывает в OutRasterGroupMeta[GroupIndex].ClusterOffset значение 0
68 Записывает в OutRasterGroupMeta[GroupIndex].SWCount значение 0
69 Записывает в OutRasterGroupMeta[GroupIndex].HWCount значение 0
```

<a id="sym-925366"></a>

## GetRasterGroupCount

Shaders/Private/Nanite/NaniteRasterBinning.usf, строка 72 · function

```
uint2 GetRasterGroupCount(uint GroupIndex)
```

Возвращает результат uint2 с аргументами OutRasterGroupMeta[GroupIndex].SWCount, OutRasterGroupMeta[GroupIndex].HWCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает uint2(OutRasterGroupMeta[GroupIndex].SWCount, OutRasterGroupMeta[GroupIndex].HWCount)
```

<a id="sym-925367"></a>

## GetRasterGroupCapacity

Shaders/Private/Nanite/NaniteRasterBinning.usf, строка 77 · function

```
uint GetRasterGroupCapacity(uint GroupIndex)
```

AST · строки 77–81

```
79 Объявляет — const uint2 GroupCount = GetRasterGroupCount(GroupIndex);
80 Возвращает (GroupCount.x + GroupCount.y)
```

<a id="sym-925368"></a>

## SetRasterGroupOffset

Shaders/Private/Nanite/NaniteRasterBinning.usf, строка 83 · function

```
void SetRasterGroupOffset(uint GroupIndex,uint Offset)
```

AST · строки 83–86

```
85 Записывает в OutRasterGroupMeta[GroupIndex].ClusterOffset значение Offset
```

<a id="sym-925369"></a>

## GetRasterGroupOffset

Shaders/Private/Nanite/NaniteRasterBinning.usf, строка 88 · function

```
uint GetRasterGroupOffset(uint GroupIndex)
```

AST · строки 88–91

```
90 Возвращает OutRasterGroupMeta[GroupIndex].ClusterOffset
```

<a id="sym-925370"></a>

## GetRemappedRasterBinFromIndex

Shaders/Private/Nanite/NaniteRasterBinning.usf, строка 93 · function

```
uint GetRemappedRasterBinFromIndex(FNaniteView NaniteView,uint InRelativeMaterialIndex,uint InPrimitiveIndex,uint InRegularRasterBinCount,uint InRenderFlags,bool bFallbackRasterBin,bool bVoxel,bool bCurve,bool bIsDeforming)
```

AST · строки 93–117

```
104 Объявляет — FNaniteMaterialFlags MaterialFlags = (FNaniteMaterialFlags)0;
105 Объявляет — uint RasterBin = GetMaterialRasterBinAndFlagsFromIndex( OutRasterBinMeta, NaniteView, InRelativeMaterialIndex, InPrimitiveIndex, MeshPassIndex, InRegularRasterBinCount, bFallbackRasterBin, MaterialFlags );
116 Возвращает RemapRasterBin(RasterBin, InRenderFlags, MaterialFlags, bVoxel, bCurve, bIsDeforming)
```

<a id="sym-925371"></a>

## InitVisiblePatchesArgs

Shaders/Private/Nanite/NaniteRasterBinning.usf, строка 122 · function

```
[numthreads (1,1,1)]void InitVisiblePatchesArgs()
```

AST · строки 122–129

```
124 Объявляет — const uint NumVisiblePatches = min( RWVisiblePatchesArgs[3], MaxVisiblePatches );
126 Записывает в RWVisiblePatchesArgs[0] значение ( NumVisiblePatches + 63u ) / 64u
127 Записывает в RWVisiblePatchesArgs[1] значение 1
128 Записывает в RWVisiblePatchesArgs[2] значение 1
```

<a id="sym-925372"></a>

## InitRasterGroup

Shaders/Private/Nanite/NaniteRasterBinning.usf, строка 142 · prototype

```
InitRasterGroup(RasterGroupIndex)
```

Вхождение вызова · строки 142–142

```
142 В теле другой функции вызывается InitRasterGroup(RasterGroupIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925373"></a>

## AllocateRasterGroupRange

Shaders/Private/Nanite/NaniteRasterBinning.usf, строка 153 · function

```
uint AllocateRasterGroupRange(uint ClusterCount)
```

AST · строки 153–158

```
155 Объявляет — uint RangeStart;
156 Вызывает WaveInterlockedAdd_(OutRangeAllocator[0], ClusterCount, RangeStart)
157 Возвращает RangeStart
```

<a id="sym-925374"></a>

## SetRasterGroupOffset

Shaders/Private/Nanite/NaniteRasterBinning.usf, строка 167 · prototype

```
SetRasterGroupOffset(RasterGroupIndex,RasterGroupOffset)
```

Вхождение вызова · строки 167–167

```
167 В теле другой функции вызывается SetRasterGroupOffset(RasterGroupIndex, RasterGroupOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925375"></a>

## ExtractVertReuseBatchInfo

Shaders/Private/Nanite/NaniteRasterBinning.usf, строка 281 · function

```
uint ExtractVertReuseBatchInfo(uint2 PackedData,uint BitOffset)
```

AST · строки 281–290

```
283 Объявляет — uint BitConsumed = min(5, 32 - BitOffset);
284 Объявляет — uint BatchTriCount = BitFieldExtractU32(PackedData.x, BitConsumed, BitOffset);
285 Если (5 - BitConsumed > 0)
287   Обновляет BatchTriCount операцией |= с (BitFieldExtractU32(PackedData.y, 5 - BitConsumed, 0) << BitConsumed)
289 Возвращает BatchTriCount + 1
```

<a id="sym-925376"></a>

## DecodeVertReuseBatchInfo

Shaders/Private/Nanite/NaniteRasterBinning.usf, строка 292 · function

```
uint DecodeVertReuseBatchInfo(FCluster Cluster,uint BatchInfoOffset,uint BatchIndex,bool bInlined)
```

AST · строки 292–309

```
294 Объявляет — uint BitOffset = CondMask(bInlined, 12u, Cluster.VertReuseBatchCountTableSize * 4u) + (BatchInfoOffset + BatchIndex) * 5;
295 Объявляет — uint DwordOffset = BitOffset >> 5;
296 Обновляет BitOffset операцией -= с DwordOffset * 32
298 Объявляет — uint2 PackedData;
299 Если (bInlined)
301   Записывает в PackedData значение uint2(Cluster.VertReuseBatchInfo[DwordOffset], Cluster.VertReuseBatchInfo[DwordOffset + 1])
303 Иначе
305   Записывает в PackedData значение ClusterPageData.Load2(Cluster.PageBaseAddress + (Cluster.VertReuseBatchCountTableOffset + DwordOffset) * 4)
308 Возвращает ExtractVertReuseBatchInfo(PackedData, BitOffset)
```

<a id="sym-925377"></a>

## IncrementRasterGroupCount

Shaders/Private/Nanite/NaniteRasterBinning.usf, строка 312 · function

```
void IncrementRasterGroupCount(uint GroupIndex,bool bSoftware,uint BatchCount,uint FlatDepthBucket)
```

AST с фрагментами · строки 312–352

```
320 Объявляет — bool bDone = false;
321 Цикл с условием — while (WaveActiveAnyTrue(!bDone))
323   Если (!bDone)
325     Объявляет — const uint UniformGroupIndex = WaveReadLaneFirst(GroupIndex);
326     Объявляет — const bool bUniformSoftware = (bool)WaveReadLaneFirst((uint)bSoftware);
327     Если (GroupIndex == UniformGroupIndex && bSoftware == bUniformSoftware)
329       Если (bUniformSoftware)
331         Вызывает WaveInterlockedAdd(OutRasterGroupMeta[UniformGroupIndex].SWCount, BatchCount)
333       Иначе
335         Вызывает WaveInterlockedAdd(OutRasterGroupMeta[UniformGroupIndex].HWCount, BatchCount)
338       Записывает в bDone значение true
343 Ветка препроцессора — #if DEPTH_BUCKETING
344   Объявляет — BRANCH if (FlatDepthBucket != 0xFFFFFFFFu)
349   Вызывает InterlockedAdd(OutDepthBuckets[FlatDepthBucket], BatchCount)
```

<a id="sym-925378"></a>

## AllocateRasterGroupCluster

Shaders/Private/Nanite/NaniteRasterBinning.usf, строка 354 · function

```
uint AllocateRasterGroupCluster(uint GroupIndex,bool bSoftware,uint BatchCount,uint FlatDepthBucket)
```

AST с фрагментами · строки 354–403

```
356 Объявляет — uint ClusterOffset = 0u;
357 Объявляет — uint Offset = (GroupIndex * NANITE_RASTERIZER_ARG_COUNT);
359 Если (!bSoftware)
361   Обновляет Offset операцией += с CondMask((RenderFlags & NANITE_RENDER_FLAG_MESH_SHADER) || (RenderFlags & NANITE_RENDER_FLAG_PRIMITIVE_SHADER), 4u, 5u)
364 Объявляет — bool bDone = false;
365 Цикл с условием — while(WaveActiveAnyTrue(!bDone))
367   Если (!bDone)
369     Объявляет — const uint UniformOffset = WaveReadLaneFirst(Offset);
370     Если (Offset == UniformOffset)
372       Вызывает WaveInterlockedAdd_(OutRasterGroupArgsSWHW[UniformOffset], BatchCount, ClusterOffset)
373       Записывает в bDone значение true
378 Объявляет — const uint2 GroupCount = GetRasterGroupCount(GroupIndex);
379 Ветка препроцессора — #if DEPTH_BUCKETING
380   Объявляет — BRANCH if (FlatDepthBucket != 0xFFFFFFFFu)
386   Вызывает InterlockedAdd(OutDepthBuckets[FlatDepthBucket], BatchCount, ClusterOffset)
387   Записывает в ClusterOffset значение (!bSoftware ? GroupCount.x : 0u) + ClusterOffset
389   Операция — else
392 Если (bSoftware)
394   Записывает в ClusterOffset значение GroupCount.x - ClusterOffset - BatchCount
396 Иначе
398   Записывает в ClusterOffset значение GroupCount.x + ClusterOffset
402 Возвращает GetRasterGroupOffset(GroupIndex) + ClusterOffset
```

<a id="sym-925379"></a>

## ExportRasterGroup

Shaders/Private/Nanite/NaniteRasterBinning.usf, строка 406 · function

```
void ExportRasterGroup(uint RasterGroup,uint RasterBin,FNaniteMaterialFlags MaterialFlags,uint ClusterIndex,uint RangeStart,uint RangeEnd,uint BatchCount,uint BatchInfoOffset,FCluster Cluster,bool bBatchInfoInlined,bool bSoftware,uint DepthBucket)
```

AST · строки 406–494

```
408 Если (RasterGroup == NANITE_INVALID_RASTER_GROUP)
410   Завершает вызов без значения
415 Если (MinSupportedWaveSize < 32 && MaterialFlags.bPixelProgrammable)
418   Записывает в bSoftware значение false
421 Если (!MaterialFlags.bNoDerivativeOps)
424   Записывает в bSoftware значение false
427 Если (MaterialFlags.bTranslucent)
430   Записывает в bSoftware значение false
433 Ветка препроцессора — #if FORCE_BATCHING
434   Объявляет — const bool bForceBatching = true;
435   Ветка препроцессора — #else
436     Объявляет — const bool bForceBatching = false;
438 Объявляет — bool bUseBatch = !bSoftware && bUsePrimOrMeshShader && (bForceBatching || MaterialFlags.bVertexProgrammable || MaterialFlags.bTranslucent);
440 Если (MaterialFlags.bDisplacement)
443   Записывает в bSoftware значение true
444   Записывает в bUseBatch значение true
447 Если (Cluster.bVoxel)
449   Записывает в bSoftware значение true
450   Записывает в bUseBatch значение false
453 Если (Cluster.bCurve)
455   Записывает в bSoftware значение true
456   Записывает в bUseBatch значение false
459 Записывает в BatchCount значение CondMask(bUseBatch, BatchCount, 1u)
461 Объявляет — uint FlatDepthBucket = 0xFFFFFFFFu;
462 Ветка препроцессора — #if DEPTH_BUCKETING
463   Объявляет — uint DepthBlock = GetRasterBinDepthBlock(RasterBin);
464   Если (DepthBlock != 0u)
466     Обновляет DepthBlock операцией += с (bSoftware ? 0u : 1u) - 1u
467     Записывает в FlatDepthBucket значение DepthBlock * NANITE_NUM_DEPTH_BUCKETS_PER_BLOCK + DepthBucket
471 Ветка препроцессора — #if RASTER_BIN_COUNT
472   Вызывает IncrementRasterGroupCount(RasterGroup, bSoftware, BatchCount, FlatDepthBucket)
473   Ветка препроцессора — #elif RASTER_BIN_SCATTER
474     Объявляет — const uint GroupClusterMapping = AllocateRasterGroupCluster(RasterGroup, bSoftware, BatchCount, FlatDepthBucket);
477     Записывает в BatchCount значение min(GroupClusterMapping + BatchCount, MaxClusterIndirections) - min(GroupClusterMapping, MaxClusterIndirections)
479     Цикл — for (uint BatchIndex = 0; BatchIndex < BatchCount; ++BatchIndex)
481       Если (bUseBatch)
483         Объявляет — uint BatchTriCount = DecodeVertReuseBatchInfo(Cluster, BatchInfoOffset, BatchIndex, bBatchInfoInlined);
484         Записывает в RangeEnd значение RangeStart + BatchTriCount
487       Объявляет — const uint RangeNum = RangeEnd - RangeStart;
489       Записывает в OutRasterBinData[GroupClusterMapping + BatchIndex].x значение ClusterIndex
490       Записывает в OutRasterBinData[GroupClusterMapping + BatchIndex].y значение (RasterBin << 16) | (RangeStart << 8) | RangeNum
491       Записывает в RangeStart значение RangeEnd
```

<a id="sym-925380"></a>

## ScalarizeForEachMatching

Shaders/Private/Nanite/NaniteRasterBinning.usf, строка 497 · function

```
void ScalarizeForEachMatching(T Value,FFunction Function)
```

AST · строки 497–512

```
499 Объявляет — bool bDone = false;
500 Цикл с условием — while( WaveActiveAnyTrue( !bDone ) )
502   Если ( !bDone )
504     Объявляет — T UniformValue = WaveReadLaneFirst( Value );
505     Если ( UniformValue == Value )
507       Вызывает Function( UniformValue )
508       Записывает в bDone значение true
```

<a id="sym-925381"></a>

## IsNaniteMaterialMergingAllowed

Shaders/Private/Nanite/NaniteRasterBinning.usf, строка 514 · function

```
bool IsNaniteMaterialMergingAllowed(uint BinIndex,FNaniteMaterialFlags MaterialFlags)
```

AST · строки 514–517

```
516 Возвращает BinIndex != NANITE_INVALID_RASTER_BIN && !MaterialFlags.bDisplacement
```

<a id="sym-925382"></a>

## UnpackClusterIndexAndTriIndex

Shaders/Private/Nanite/NaniteRasterBinning.usf, строка 535 · prototype

```
UnpackClusterIndexAndTriIndex(PatchEncoded,VisibleClusterIndex,TriIndex)
```

Вхождение вызова · строки 535–535

```
535 В теле другой функции вызывается UnpackClusterIndexAndTriIndex(PatchEncoded, VisibleClusterIndex, TriIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925383"></a>

## ClearPixelPos

Shaders/Private/Nanite/NaniteRasterClear.usf, строка 17 · function

```
void ClearPixelPos(uint2 PixelPos)
```

AST · строки 17–28

```
19 Ветка препроцессора — #if RASTER_CLEAR_DEPTH
20   Записывает в OutDepthBuffer[PixelPos.xy] значение 0u
21   Ветка препроцессора — #else
22     Записывает в OutVisBuffer64[PixelPos.xy] значение PackUlongType(uint2(0u, 0u))
24 Ветка препроцессора — #if RASTER_CLEAR_DEBUG
25   Записывает в OutDbgBuffer64[PixelPos.xy] значение PackUlongType(uint2(0u, 0u))
26   Записывает в OutDbgBuffer32[PixelPos.xy] значение 0u
```

<a id="sym-925384"></a>

## ClearPixelPos

Shaders/Private/Nanite/NaniteRasterClear.usf, строка 44 · prototype

```
ClearPixelPos(uint2 (PixelX,PixelY))
```

Вхождение вызова · строки 44–44

```
44 В теле другой функции вызывается ClearPixelPos(uint2(PixelX, PixelY)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925385"></a>

## CalculateSubpixelCoordinates

Shaders/Private/Nanite/NaniteRasterizationCommon.ush, строка 60 · function

```
float4 CalculateSubpixelCoordinates(float2 ViewportScale,float2 ViewportBias,float4 PointClip)
```

AST · строки 60–66

```
62 Объявляет — float4 Subpixel = float4( PointClip.xyz, 1 ) / PointClip.w;
63 Записывает в Subpixel.xy значение Subpixel.xy * ViewportScale + ViewportBias
64 Записывает в Subpixel.xy значение floor(Subpixel.xy)
65 Возвращает Subpixel
```

<a id="sym-925386"></a>

## CalculateSubpixelCoordinates

Shaders/Private/Nanite/NaniteRasterizationCommon.ush, строка 68 · function

```
float4 CalculateSubpixelCoordinates(FRaster Raster,float4 PointClip)
```

Возвращает результат CalculateSubpixelCoordinates с аргументами  Raster.ViewportScale, Raster.ViewportBias, PointClip . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает CalculateSubpixelCoordinates( Raster.ViewportScale, Raster.ViewportBias, PointClip )
```

<a id="sym-925387"></a>

## GetPerspectiveCorrectBarycentrics

Shaders/Private/Nanite/NaniteRasterizationCommon.ush, строка 73 · function

```
float3 GetPerspectiveCorrectBarycentrics(float3 C,float3 InvW)
```

AST · строки 73–79

```
75 Объявляет — float3 CInvW = C * InvW;
76 Объявляет — float3 UVW = CInvW * rcp(CInvW.x + CInvW.y + CInvW.z);
78 Возвращает UVW
```

<a id="sym-925388"></a>

## CalculateBarycentrics

Shaders/Private/Nanite/NaniteRasterizationCommon.ush, строка 81 · function

```
FBarycentrics CalculateBarycentrics(FRasterTri Tri,float3 C,bool bPerspectiveCorrectDerivatives)
```

AST с фрагментами · строки 81–105

```
83 Объявляет — FBarycentrics Barycentrics = (FBarycentrics)0;
85 Объявляет — const float3 UVW = GetPerspectiveCorrectBarycentrics( C, Tri.InvW );
86 Записывает в Barycentrics.Value значение UVW
88 Вложенное определение — BRANCH
98 Операция — else { Barycentrics.Value_dx = Tri.Barycentrics_dx
101 Записывает в Barycentrics.Value_dy значение Tri.Barycentrics_dy
```

<a id="sym-925389"></a>

## FindNthSetBit

Shaders/Private/Nanite/NaniteRasterizationCommon.ush, строка 107 · function

```
int FindNthSetBit(uint Mask,int Index)
```

AST · строки 107–118

```
109 Объявляет — int Last = countbits( Mask ) - Index - 1;
111 Объявляет — uint p = 16;
112 Обновляет p операцией += с countbits( Mask >> p ) <= Last ? -8 : 8
113 Обновляет p операцией += с countbits( Mask >> p ) <= Last ? -4 : 4
114 Обновляет p операцией += с countbits( Mask >> p ) <= Last ? -2 : 2
115 Обновляет p операцией += с countbits( Mask >> p ) <= Last ? -1 : 1
116 Записывает в p значение countbits( Mask >> p ) == Last ? (p - 1) : p
117 Возвращает p
```

<a id="sym-925390"></a>

## FindNthSetBit

Shaders/Private/Nanite/NaniteRasterizationCommon.ush, строка 120 · function

```
int FindNthSetBit(uint2 Mask,int Index)
```

AST · строки 120–124

```
122 Объявляет — int LowPop = countbits( Mask.x );
123 Возвращает FindNthSetBit( Index < LowPop ? Mask.x : Mask.y, Index < LowPop ? Index : Index - LowPop ) + ( Index < LowPop ? 0 : 32 )
```

<a id="sym-925391"></a>

## MaskedBitCount2

Shaders/Private/Nanite/NaniteRasterizationCommon.ush, строка 132 · function

```
uint MaskedBitCount2(uint2 Bits,uint Index)
```

AST · строки 132–141

```
134 Объявляет — uint Mask = 1u << ( Index & 31 );
135 Обновляет Mask операцией -= с 1
137 Объявляет — uint A = Index < 32 ? Bits.x : Bits.y;
138 Объявляет — uint B = Index < 32 ? 0 : countbits( Bits.x );
140 Возвращает countbits( A & Mask ) + B
```

<a id="sym-925392"></a>

## DeduplicateVertIndexes

Shaders/Private/Nanite/NaniteRasterizationCommon.ush, строка 147 · function

```
void DeduplicateVertIndexes(uint3 VertIndexes,uint GroupThreadIndex,bool bTriValid,out uint OutNumUniqueVerts,out uint OutLaneVertIndex,out uint3 OutCornerLaneIndexes)
```

AST с фрагментами · строки 147–226

```
149 Объявляет — const uint LaneCount = WaveGetLaneCount();
152 Объявляет — uint BaseVertIndex;
153 Объявляет — BRANCH if( LaneCount < 32 )
156 Если (GroupThreadIndex == 0)
158   Записывает в GroupBaseVertIndex значение 0xFFFFFFFFu
159   Записывает в GroupUsedVertMask значение 0
161 Вызывает GroupMemoryBarrierWithGroupSync()
162 Если (bTriValid)
162   Вызывает WaveInterlockedMin(GroupBaseVertIndex, VertIndexes.x)
163 Вызывает GroupMemoryBarrierWithGroupSync()
164 Записывает в BaseVertIndex значение GroupBaseVertIndex
166 Операция — else { BaseVertIndex = WaveActiveMin(bTriValid ? VertIndexes.x : 0xFFFFFFFFu)
```

<a id="sym-925393"></a>

## TSlidingWindowVertexCache::Init

Shaders/Private/Nanite/NaniteRasterizationCommon.ush, строка 246 · function

```
void TSlidingWindowVertexCache::Init()
```

AST · строки 246–250

```
248 Записывает в NumCached значение 0
249 Записывает в bFirstPass значение true
```

<a id="sym-925394"></a>

## TSlidingWindowVertexCache::PullExisting

Shaders/Private/Nanite/NaniteRasterizationCommon.ush, строка 253 · function

```
uint TSlidingWindowVertexCache::PullExisting(uint3 VertIndexes)
```

AST с фрагментами · строки 253–276

```
255 Объявляет — BRANCH if( !bFirstPass )
258 Объявляет — UNROLL for( uint k = 0;
259 Операция — k < 3
259 Фрагмент с неоднозначным синтаксисом — k++ )
261 Записывает в TriangleVerts[k] значение WaveReadLaneAt( CachedVert, VertIndexes[k] & 31 )
262 Записывает в TriangleVertsRead[k] значение VertIndexes[k] < NumCached
266 Объявляет — uint MaxVertIndex = max( VertIndexes.y, VertIndexes.z );
267 Объявляет — uint WaveMaxVertIndex = WaveActiveMax( MaxVertIndex );
268 Объявляет — uint NewNumCached = min( WaveMaxVertIndex + 1, NumCached + 32 );
270 Объявляет — uint FirstUncachedLane = NumCached & 31;
271 Объявляет — uint LaneVertIndex = ( WaveGetLaneIndex() - FirstUncachedLane ) & 31;
272 Обновляет LaneVertIndex операцией += с NumCached
273 Записывает в NumCached значение NewNumCached
275 Возвращает LaneVertIndex
```

<a id="sym-925395"></a>

## TSlidingWindowVertexCache::PullRemaining

Shaders/Private/Nanite/NaniteRasterizationCommon.ush, строка 278 · function

```
uint TSlidingWindowVertexCache::PullRemaining(uint3 VertIndexes)
```

AST с фрагментами · строки 278–301

```
280 Объявляет — UNROLL for( uint k = 0;
281 Операция — k < 3
281 Фрагмент с неоднозначным синтаксисом — k++ )
283 Вложенное определение — BRANCH
288 Операция — else { FVertex TempVert = WaveReadLaneAt( CachedVert, VertIndexes[k] & 31 )
291 Если ( !TriangleVertsRead[k] )
292   Записывает в TriangleVerts[k] значение TempVert
```

<a id="sym-925396"></a>

## FNullTranslation::operator ()

Shaders/Private/Nanite/NaniteRasterizationCommon.ush, строка 307 · function

```
bool FNullTranslation::operator ()(inout FVisBufferPixel Pixel)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 307–310

```
309 Возвращает true
```

<a id="sym-925397"></a>

## TNaniteWritePixel::operator ()

Shaders/Private/Nanite/NaniteRasterizationCommon.ush, строка 322 · function

```
void TNaniteWritePixel::operator ()(uint2 PixelPos,float3 C,FRasterTri Tri)
```

AST с фрагментами · строки 322–370

```
324 Объявляет — float DeviceZ = Tri.DepthPlane.x + Tri.DepthPlane.y * C.y + Tri.DepthPlane.z * C.z;
326 Объявляет — FVisBufferPixel Pixel = CreateVisBufferPixel( PixelPos, PixelValue, DeviceZ );
328 Ветка препроцессора — #if VISUALIZE
329   Записывает в Pixel.VisualizeValues значение VisualizeValues
332 Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET
333   Записывает в Pixel.PhysicalPosition.xy значение Pixel.Position
334   Записывает в Pixel.PhysicalPosition.z значение Raster.ArrayIndex
336   Если ( !PageTranslation( Pixel ) )
338     Завершает вызов без значения
342 Вызывает Pixel.WriteOverdraw()
344 Ветка препроцессора — #if NANITE_PIXEL_PROGRAMMABLE && !NANITE_TESSELLATION
346   Ветка препроцессора — #if ENABLE_EARLY_Z_TEST
347     Объявляет — BRANCH if( !Pixel.EarlyDepthTest() )
350     Завершает вызов без значения
354   Объявляет — FBarycentrics Barycentrics = CalculateBarycentrics( Tri, C, false );
356   Объявляет — float4 SvPosition = float4( Pixel.Position.xy + 0.5, Pixel.Depth, 1.0 );
357   Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET
359     Записывает в SvPosition.xy значение SvPosition.xy - Raster.vTranslation
362   Объявляет — BRANCH if( !Shader.EvaluatePixel( Barycentrics, SvPosition, Tri.bBackFace, Pixel ) )
365   Завершает вызов без значения
369 Вызывает Pixel.Write()
```

<a id="sym-925398"></a>

## FMaterialShader::InitVertexParameters

Shaders/Private/Nanite/NaniteRasterizationCommon.ush, строка 392 · function

```
void FMaterialShader::InitVertexParameters(FNanitePostDeformVertex InputVert,float4x4 LocalToTranslatedWorld)
```

AST с фрагментами · строки 392–415

```
394 Ветка препроцессора — #if NANITE_VERTEX_PROGRAMMABLE || NANITE_PIXEL_PROGRAMMABLE
396   Объявляет — float3x3 LocalToWorld = DFToFloat3x3(InstanceData.LocalToWorld);
397   Объявляет — float3 InvScale = InstanceData.InvNonUniformScale;
398   Обновляет LocalToWorld[0] операцией *= с InvScale.x
399   Обновляет LocalToWorld[1] операцией *= с InvScale.y
400   Обновляет LocalToWorld[2] операцией *= с InvScale.z
402   Записывает в VertexParameters значение MakeInitializedMaterialVertexParameters()
403   Вызывает SetVertexParameterInstanceData(VertexParameters, InstanceData, PrimitiveData, true /* WPO */)
404   Вызывает SetVertexParameterAttributeData(VertexParameters, InputVert, LocalToTranslatedWorld, LocalToWorld, false /*bUsePrevPosition*/)
406   Ветка препроцессора — #if ENABLE_NEW_HLSL_GENERATOR
407     Объявляет — BRANCH if (IsFirstPerson_FromFlags(PrimitiveData.Flags) || (PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_EVALUATE_WORLD_POSITION_OFFSET) != 0u)
411     Вызывает EvaluateVertexMaterialAttributes(VertexParameters)
```

<a id="sym-925399"></a>

## FMaterialShader::InitVertexParameters

Shaders/Private/Nanite/NaniteRasterizationCommon.ush, строка 417 · function

```
void FMaterialShader::InitVertexParameters(FNanitePostDeformVertex InputVert)
```

Передаёт управление InitVertexParameters с аргументами InputVert, InstanceDynamicData.LocalToTranslatedWorld. Сам вызов записан как отдельная инструкция.

AST · строки 417–420

```
419 Вызывает InitVertexParameters(InputVert, InstanceDynamicData.LocalToTranslatedWorld)
```

<a id="sym-925400"></a>

## FMaterialShader::GetCustomizedUVs

Shaders/Private/Nanite/NaniteRasterizationCommon.ush, строка 423 · function

```
void FMaterialShader::GetCustomizedUVs(inout float2 OutCustomizedUVs[NUM_TEX_COORD_INTERPOLATORS])
```

AST · строки 423–427

```
425 Вызывает GetMaterialCustomizedUVs(VertexParameters, OutCustomizedUVs)
426 Вызывает GetCustomInterpolators(VertexParameters, OutCustomizedUVs)
```

<a id="sym-925401"></a>

## FMaterialShader::EvaluateWorldPositionOffset

Shaders/Private/Nanite/NaniteRasterizationCommon.ush, строка 430 · function

```
float3 FMaterialShader::EvaluateWorldPositionOffset()
```

AST с фрагментами · строки 430–441

```
432 Объявляет — float3 WorldPositionOffset = 0.0f;
433 Ветка препроцессора — #if NANITE_VERTEX_PROGRAMMABLE
434   Объявляет — BRANCH if ((PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_EVALUATE_WORLD_POSITION_OFFSET) != 0u)
437   Записывает в WorldPositionOffset значение GetMaterialWorldPositionOffset(VertexParameters)
440 Возвращает WorldPositionOffset
```

<a id="sym-925402"></a>

## FMaterialShader::ApplyFirstPersonTransform

Shaders/Private/Nanite/NaniteRasterizationCommon.ush, строка 443 · function

```
void FMaterialShader::ApplyFirstPersonTransform(inout float3 TranslatedWorldPosition,float3x3 FirstPersonTransform)
```

AST · строки 443–450

```
445 Если (IsFirstPerson_FromFlags(PrimitiveData.Flags))
447   Объявляет — const float InterpolationAlpha = GetMaterialFirstPersonInterpolationAlpha(VertexParameters);
448   Записывает в TranslatedWorldPosition значение lerp(TranslatedWorldPosition, mul(TranslatedWorldPosition, FirstPersonTransform), InterpolationAlpha)
```

<a id="sym-925403"></a>

## FMaterialShader::ApplyFirstPersonTransform

Shaders/Private/Nanite/NaniteRasterizationCommon.ush, строка 452 · function

```
void FMaterialShader::ApplyFirstPersonTransform(inout float3 TranslatedWorldPosition)
```

Передаёт управление ApplyFirstPersonTransform с аргументами TranslatedWorldPosition, NaniteView.FirstPersonTransform. Сам вызов записан как отдельная инструкция.

AST · строки 452–455

```
454 Вызывает ApplyFirstPersonTransform(TranslatedWorldPosition, NaniteView.FirstPersonTransform)
```

<a id="sym-925404"></a>

## FMaterialShader::InitDisplacement

Shaders/Private/Nanite/NaniteRasterizationCommon.ush, строка 458 · function

```
void FMaterialShader::InitDisplacement(FNaniteMaterialDisplacementParams InParams)
```

AST с фрагментами · строки 458–488

```
460 Записывает в DisplacementParams значение InParams
462 Ветка препроцессора — #if USES_DISPLACEMENT
463   Если (DisplacementParams.FadeSizeStop > 0.0f)
467     Объявляет — const float InstanceScale = InstanceData.NonUniformScale.w;
468     Объявляет — const float MaxDisplacement = GetAbsMaxMaterialDisplacement( PrimitiveData );
469     Объявляет — const float StartDepth = (MaxDisplacement * NaniteView.LODScale * InstanceScale) / DisplacementParams.FadeSizeStart;
470     Объявляет — const float StopDepth = (MaxDisplacement * NaniteView.LODScale * InstanceScale) / DisplacementParams.FadeSizeStop;
471     Записывает в DisplacementFadeSlope значение 1.0f / (StartDepth - StopDepth)
472     Записывает в DisplacementFadeOffset значение -StopDepth * DisplacementFadeSlope
474     Объявляет — const bool bIsOrtho = NaniteView.ViewToClip[3][3] >= 1.0f;
475     Если (bIsOrtho)
478       Записывает в DisplacementFadeOffset значение saturate(DisplacementFadeSlope + DisplacementFadeOffset)
479       Записывает в DisplacementFadeSlope значение 0.0f
482   Фрагмент с неоднозначным синтаксисом — else
485 Записывает в DisplacementFadeSlope значение 0.0f
486 Записывает в DisplacementFadeOffset значение 1.0f
```

<a id="sym-925405"></a>

## FMaterialShader::ApplyFallbackDisplacement

Shaders/Private/Nanite/NaniteRasterizationCommon.ush, строка 490 · function

```
bool FMaterialShader::ApplyFallbackDisplacement(inout FNanitePostDeformVertex InOutVert)
```

AST · строки 490–502

```
492 Ветка препроцессора — #if ENABLE_FALLBACK_DISPLACEMENT
496   Объявляет — const float Displacement = -DisplacementParams.Center * DisplacementParams.Magnitude;
497   Обновляет InOutVert.Position операцией += с InOutVert.TangentBasis.TangentZ * Displacement
498   Возвращает true
501 Возвращает false
```

<a id="sym-925406"></a>

## FMaterialShader::EvaluateDomain

Shaders/Private/Nanite/NaniteRasterizationCommon.ush, строка 506 · function

```
float4 FMaterialShader::EvaluateDomain(float4 UVDensities,FBarycentrics Barycentrics)
```

AST · строки 506–604

```
508 Объявляет — float3 PointPostDeform = Lerp( Verts[0].PointPostDeform, Verts[1].PointPostDeform, Verts[2].PointPostDeform, Barycentrics ).Value;
514 Объявляет — float4 BaseClip = Lerp( Verts[0].PointClip, Verts[1].PointClip, Verts[2].PointClip, Barycentrics ).Value;
521 Объявляет — float4 SvPosition;
522 Записывает в SvPosition.xyz значение BaseClip.xyz / BaseClip.w
523 Записывает в SvPosition.xy значение ( float2(0.5, -0.5) * SvPosition.xy + 0.5 ) * NaniteView.ViewSizeAndInvSize.xy + NaniteView.ViewRect.xy
524 Записывает в SvPosition.w значение 1
526 Объявляет — FVertexFactoryInterpolantsVSToPS Interpolants = (FVertexFactoryInterpolantsVSToPS)0;
527 Объявляет — FMaterialPixelParameters MaterialParameters = FetchNaniteMaterialPixelParameters( PrimitiveData, InstanceData, InstanceDynamicData, VertTransforms, NaniteView, Verts, Cluster, Barycentrics, Interpolants, SvPosition );
530 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS > 0
531   Цикл — for (uint TexCoordIndex = 0; TexCoordIndex < NUM_TEX_COORD_INTERPOLATORS; ++TexCoordIndex)
533     Объявляет — float2 Deriv = CalculateUVDerivativeForDomainPoint( NaniteView, BaseClip.w, InstanceData.NonUniformScale.w, UVDensities[TexCoordIndex] );
538     Записывает в MaterialParameters.TexCoords_DDX[TexCoordIndex] значение Deriv
539     Записывает в MaterialParameters.TexCoords_DDY[TexCoordIndex] значение Deriv
543 Объявляет — FPixelMaterialInputs PixelMaterialInputs;
544 Вызывает CalcMaterialParametersEx( MaterialParameters, PixelMaterialInputs, SvPosition, MaterialParameters.ScreenPosition, true, // bIsFrontFace MaterialParameters.WorldPosition_CamRelative, MaterialParameters.WorldPosition_NoOffsets_CamRelative )
553 Ветка препроцессора — #if USES_DISPLACEMENT
555   Объявляет — float NormalizedDisplacement = GetMaterialDisplacement(PixelMaterialInputs);
556   Объявляет — float DisplacementFade = saturate(BaseClip.w * DisplacementFadeSlope + DisplacementFadeOffset);
558   Ветка препроцессора — #if DEPTH_ONLY // AKA Shadows
559     Если (DisplacementFade < 1.0f)
563       Записывает в NormalizedDisplacement значение 0.0f
564       Записывает в DisplacementFade значение 1.0f
568   Объявляет — const float Displacement = (NormalizedDisplacement - DisplacementParams.Center) * DisplacementParams.Magnitude * DisplacementFade;
570   Ветка препроцессора — #if NANITE_TESSELLATION_NORMALIZE
571     Объявляет — float3 Normal = Lerp( Verts[0].NormalPostDeform, Verts[1].NormalPostDeform, Verts[2].NormalPostDeform, Barycentrics ).Value;
576     Записывает в Normal значение normalize( Normal )
578     Обновляет PointPostDeform операцией += с Normal * Displacement
579     Ветка препроцессора — #else // !NANITE_TESSELLATION_NORMALIZE
580       Объявляет — float4 NormalClip = Lerp( Verts[0].NormalClip, Verts[1].NormalClip, Verts[2].NormalClip, Barycentrics).Value;
586       Объявляет — float4 PointClip = BaseClip + NormalClip * Displacement;
590 Ветка препроцессора — #if !(USES_DISPLACEMENT && !NANITE_TESSELLATION_NORMALIZE)
591   Объявляет — float3 PointWorld = mul( float4( PointPostDeform, 1 ), InstanceDynamicData.LocalToTranslatedWorld ).xyz;
592   Объявляет — float4 PointClip = mul( float4( PointWorld, 1 ), NaniteView.TranslatedWorldToClip );
595 Ветка препроцессора — #if NANITE_PIXEL_PROGRAMMABLE && MATERIALBLENDING_MASKED
596   Если ( GetMaterialMask(PixelMaterialInputs) < 0.0 )
598     Записывает в PointClip.z значение -2.0
599     Записывает в PointClip.w значение -1.0
603 Возвращает PointClip
```

<a id="sym-925407"></a>

## FMaterialShader::EvaluatePixel

Shaders/Private/Nanite/NaniteRasterizationCommon.ush, строка 607 · function

```
bool FMaterialShader::EvaluatePixel(FBarycentrics Barycentrics,float4 SvPosition,bool bBackFace,inout FVisBufferPixel Pixel)
```

AST · строки 607–632

```
609 Объявляет — bool bValid = true;
611 Ветка препроцессора — #if NANITE_PIXEL_PROGRAMMABLE
612   Объявляет — FVertexFactoryInterpolantsVSToPS Interpolants = (FVertexFactoryInterpolantsVSToPS)0;
614   Объявляет — FMaterialPixelParameters MaterialParameters = FetchNaniteMaterialPixelParameters( PrimitiveData, InstanceData, InstanceDynamicData, VertTransforms, NaniteView, Verts, Cluster, Barycentrics, Interpolants, SvPosition );
615   Записывает в MaterialParameters.TwoSidedSign значение bBackFace ? -1.0f : 1.0f
617   Объявляет — FPixelMaterialInputs PixelMaterialInputs;
618   Вызывает CalcMaterialParameters(MaterialParameters, PixelMaterialInputs, SvPosition, true /*bIsFrontFace*/)
622   Ветка препроцессора — #if WANT_PIXEL_DEPTH_OFFSET && DEPTH_ONLY == 0 && !NANITE_TESSELLATION
623     Вызывает ApplyPixelDepthOffsetToMaterialParameters(MaterialParameters, PixelMaterialInputs, Pixel.Depth)
626   Ветка препроцессора — #if MATERIALBLENDING_MASKED
627     Записывает в bValid значение GetDitheredMaterialMask(PixelMaterialInputs, SvPosition.xy, GetPrimaryView().StateFrameIndex) >= 0.0
631 Возвращает bValid
```

<a id="sym-925408"></a>

## VsmPageTableStore

Shaders/Private/Nanite/NaniteRasterizationCommon.ush, строка 640 · function

```
void VsmPageTableStore(uint2 pPage,uint2 Coords)
```

AST · строки 640–645

```
642 Объявляет — uint pPagePacked = (pPage.y << 16) | pPage.x;
643 Объявляет — uint Index = Coords.y * NANITE_VSM_PAGE_TABLE_CACHE_DIM + Coords.x;
644 Записывает в GroupVsmPageTableCache[Index] значение pPagePacked
```

<a id="sym-925409"></a>

## VsmPageTableLoad

Shaders/Private/Nanite/NaniteRasterizationCommon.ush, строка 647 · function

```
uint2 VsmPageTableLoad(uint2 Coords)
```

AST · строки 647–652

```
649 Объявляет — uint Index = Coords.y * NANITE_VSM_PAGE_TABLE_CACHE_DIM + Coords.x;
650 Объявляет — uint pPagePacked = GroupVsmPageTableCache[Index];
651 Возвращает uint2(pPagePacked & 0xffff, pPagePacked >> 16)
```

<a id="sym-925410"></a>

## FetchAndCachePageTableEntry

Shaders/Private/Nanite/NaniteRasterizationCommon.ush, строка 654 · function

```
void FetchAndCachePageTableEntry(FNaniteView NaniteView,uint2 vPageStart,uint2 vPageEnd,uint CacheIndex)
```

AST · строки 654–663

```
656 Объявляет — uint2 CacheCoords = uint2(CacheIndex & 0x7, CacheIndex >> 3);
657 Если (all(vPageStart + CacheCoords <= vPageEnd))
659   Объявляет — FShadowPhysicalPage PhysicalPage = ShadowGetPhysicalPage( CalcPageOffset( NaniteView.TargetLayerIndex, NaniteView.TargetMipLevel, vPageStart + CacheCoords ) );
660   Объявляет — uint2 pPageAddress = PhysicalPage.bThisLODValidForRendering ? PhysicalPage.PhysicalAddress : 0xffff;
661   Вызывает VsmPageTableStore(pPageAddress, CacheCoords)
```

<a id="sym-925411"></a>

## FCachedPageTable::operator ()

Shaders/Private/Nanite/NaniteRasterizationCommon.ush, строка 667 · function

```
bool FCachedPageTable::operator ()(inout FVisBufferPixel Pixel)
```

AST · строки 667–678

```
669 Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET && NANITE_LATE_VSM_PAGE_TRANSLATION
670   Объявляет — uint2 pPage = VsmPageTableLoad(Pixel.Position / VSM_PAGE_SIZE);
671   Если (pPage.x == 0xffff)
673     Возвращает false
675   Записывает в Pixel.PhysicalPosition.xy значение pPage * VSM_PAGE_SIZE + (Pixel.Position & VSM_PAGE_SIZE_MASK)
677 Возвращает true
```

<a id="sym-925412"></a>

## FFetchPageTable::operator ()

Shaders/Private/Nanite/NaniteRasterizationCommon.ush, строка 688 · function

```
bool FFetchPageTable::operator ()(inout FVisBufferPixel Pixel)
```

AST · строки 688–698

```
690 Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET
691   Если ( !VirtualToPhysicalTexelForRendering( LevelOffset, MipLevel, Pixel.Position, Pixel.PhysicalPosition.xy ) )
694     Возвращает false
697 Возвращает true
```

<a id="sym-925413"></a>

## GetVisualizeValues

Shaders/Private/Nanite/NaniteRasterizationCommon.ush, строка 701 · function

```
uint2 GetVisualizeValues(uint AddValue,uint SubPatch,uint MicroTri)
```

AST · строки 701–722

```
703 Ветка препроцессора — #if VISUALIZE
704   Объявляет — uint VisualizeValueMax = 0;
705   Объявляет — uint VisualizeValueAdd = AddValue;
707   Ветка препроцессора — #if NANITE_TESSELLATION
708     Записывает в VisualizeValueMax значение 3
709     Ветка препроцессора — #elif SOFTWARE_RASTER
710       Записывает в VisualizeValueMax значение 2
711       Ветка препроцессора — #else
712         Записывает в VisualizeValueMax значение 1
715   Обновляет VisualizeValueMax операцией |= с (SubPatch & 0xffu) << 8u
716   Обновляет VisualizeValueMax операцией |= с (MicroTri & 0xffu) << 16u
718   Возвращает uint2(VisualizeValueMax, VisualizeValueAdd)
719   Ветка препроцессора — #else
720     Возвращает 0
```

<a id="sym-925414"></a>

## GetVisualizeValues

Shaders/Private/Nanite/NaniteRasterizationCommon.ush, строка 724 · function

```
uint2 GetVisualizeValues()
```

Возвращает результат GetVisualizeValues с аргументами 1u /* AddValue */, 0u /* SubPatch */, 0u /* MicroTri */. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 724–727

```
726 Возвращает GetVisualizeValues(1u /* AddValue */, 0u /* SubPatch */, 0u /* MicroTri */)
```

<a id="sym-925415"></a>

## GetRasterGroup

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 119 · function

```
GetRasterGroup()
```

Возвращает результат GetRootConstant0 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает GetRootConstant0()
```

<a id="sym-925416"></a>

## SetBindlessMaterial

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 127 · function

```
void SetBindlessMaterial(uint Index)
```

AST · строки 127–138

```
129 Ветка препроцессора — #if USE_MATERIAL_VS_UB
130   Ветка препроцессора — #if UB_HAS_DECL_MaterialVS
131     Записывает в MaterialVS значение GetMaterialVSConstants(Index)
133   Ветка препроцессора — #else
134     Ветка препроцессора — #if UB_HAS_DECL_Material
135       Записывает в Material значение GetMaterialConstants(Index)
```

<a id="sym-925417"></a>

## FetchClusterRef

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 156 · function

```
FClusterRef FetchClusterRef(const uint ClusterIndex)
```

AST · строки 156–181

```
158 Объявляет — const FNaniteRasterGroupMeta GroupMeta = RasterGroupMeta[GetRasterGroup()];
159 Объявляет — const uint RasterBinOffset = GroupMeta.ClusterOffset;
161 Объявляет — uint Offset;
162 Если (bHardware)
164   Объявляет — const uint RasterBinCapacity = GroupMeta.SWCount + GroupMeta.HWCount;
165   Записывает в Offset значение RasterBinOffset + ((RasterBinCapacity - 1) - ClusterIndex)
167 Иначе
169   Записывает в Offset значение RasterBinOffset + ClusterIndex
172 Объявляет — const uint2 PackedData = RasterBinData[Offset].xy;
174 Объявляет — FClusterRef ClusterRef;
175 Записывает в ClusterRef.TriRange.Start значение BitFieldExtractU32(PackedData.y, 8, 8)
176 Записывает в ClusterRef.TriRange.Num значение PackedData.y & 0xFFu
177 Записывает в ClusterRef.VisibleIndex значение PackedData.x
178 Записывает в ClusterRef.MaterialFlags значение GroupMeta.MaterialFlags_DepthBlock & 0xFFFFu
179 Записывает в ClusterRef.RasterBin значение PackedData.y >> 16
180 Возвращает ClusterRef
```

<a id="sym-925418"></a>

## ResolveView

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 183 · function

```
ViewState ResolveView(FNaniteView NaniteView)
```

AST · строки 183–218

```
185 Объявляет — ViewState Ret = ResolveView();
186 Записывает в Ret.SVPositionToTranslatedWorld значение NaniteView.SVPositionToTranslatedWorld
187 Записывает в Ret.ViewToTranslatedWorld значение NaniteView.ViewToTranslatedWorld
188 Записывает в Ret.TranslatedWorldToView значение NaniteView.TranslatedWorldToView
189 Записывает в Ret.TranslatedWorldToClip значение NaniteView.TranslatedWorldToClip
190 Записывает в Ret.ViewToClip значение NaniteView.ViewToClip
191 Записывает в Ret.ClipToWorld значение NaniteView.ClipToWorld
192 Записывает в Ret.PrevTranslatedWorldToView значение NaniteView.PrevTranslatedWorldToView
193 Записывает в Ret.PrevTranslatedWorldToClip значение NaniteView.PrevTranslatedWorldToClip
194 Записывает в Ret.PrevViewToClip значение NaniteView.PrevViewToClip
195 Записывает в Ret.PrevClipToWorld значение NaniteView.PrevClipToWorld
196 Записывает в Ret.ViewRectMin значение (float4)NaniteView.ViewRect
197 Записывает в Ret.ViewSizeAndInvSize значение NaniteView.ViewSizeAndInvSize
198 Записывает в Ret.PreViewTranslation значение NaniteView.PreViewTranslation
199 Записывает в Ret.PrevPreViewTranslation значение NaniteView.PrevPreViewTranslation
200 Записывает в Ret.ViewForward значение NaniteView.ViewForward
201 Записывает в Ret.ViewOriginHigh значение NaniteView.ViewOriginHigh
202 Записывает в Ret.NearPlane значение NaniteView.NearPlane
206 Записывает в Ret.WorldCameraOrigin значение DFFastSubtract(NaniteView.CullingViewOriginTranslatedWorld, NaniteView.PreViewTranslation)
208 Ветка препроцессора — #if VIEW_HAS_TILEOFFSET_DATA
209   Записывает в Ret.TileOffset.PreViewTranslation значение DFToTileOffset(Ret.PreViewTranslation)
210   Записывает в Ret.TileOffset.PrevPreViewTranslation значение DFToTileOffset(Ret.PrevPreViewTranslation)
213   Записывает в Ret.TileOffset.WorldCameraOrigin значение DFToTileOffset(Ret.WorldCameraOrigin)
217 Возвращает Ret
```

<a id="sym-925419"></a>

## ReverseWindingOrder

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 221 · function

```
bool ReverseWindingOrder(FNaniteView NaniteView,FPrimitiveSceneData PrimitiveData,FInstanceSceneData InstanceData)
```

AST · строки 221–240

```
225 Объявляет — float DeterminantSign = InstanceData.DeterminantSign;
226 Объявляет — bool bReverseInstanceCull = (DeterminantSign < 0.0f);
228 Ветка препроцессора — #if SUPPORT_REVERSE_CULLING_IN_NANITE
229   Если (PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_REVERSE_CULLING)
232     Записывает в bReverseInstanceCull значение !bReverseInstanceCull
236 Объявляет — bool bViewReverseCull = (NaniteView.Flags & NANITE_VIEW_FLAG_REVERSE_CULLING);
239 Возвращает (bReverseInstanceCull != bViewReverseCull)
```

<a id="sym-925420"></a>

## CreateRaster

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 245 · function

```
FRaster CreateRaster(FNaniteView NaniteView,FVisibleCluster VisibleCluster)
```

AST · строки 245–299

```
247 Объявляет — FRaster Raster;
248 Записывает в Raster.ScissorRect значение NaniteView.ViewRect
253 Записывает в Raster.ViewportScale значение float2(0.5, -0.5) * NaniteView.ViewSizeAndInvSize.xy
254 Записывает в Raster.ViewportBias значение 0.5 * NaniteView.ViewSizeAndInvSize.xy + NaniteView.ViewRect.xy
256 Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET
258   Записывает в Raster.vPage значение VisibleCluster.vPage
259   Записывает в Raster.pPage значение 0
260   Записывает в Raster.bSinglePage значение all( VisibleCluster.vPage == VisibleCluster.vPageEnd )
261   Если (Raster.bSinglePage)
263     Объявляет — FShadowPhysicalPage PhysicalPage = ShadowGetPhysicalPage( CalcPageOffset( NaniteView.TargetLayerIndex, NaniteView.TargetMipLevel, Raster.vPage ) );
264     Записывает в Raster.pPage значение PhysicalPage.bThisLODValidForRendering ? PhysicalPage.PhysicalAddress : 0xffff
268   Объявляет — const bool bCacheAsStatic = (VisibleCluster.Flags & NANITE_CULLING_FLAG_CACHE_AS_STATIC) != 0u;
269   Записывает в Raster.ArrayIndex значение bCacheAsStatic ? GetVirtualShadowMapStaticArrayIndex() : 0
271   Если (!Raster.bSinglePage)
273     Ветка препроцессора — #if NANITE_LATE_VSM_PAGE_TRANSLATION
274       Записывает в Raster.ScissorRect.xy значение 0
275       Записывает в Raster.ScissorRect.zw значение (VisibleCluster.vPageEnd - VisibleCluster.vPage) * VSM_PAGE_SIZE + VSM_PAGE_SIZE
276       Ветка препроцессора — #else
277         Записывает в Raster.vPage значение 0
278         Записывает в Raster.ScissorRect.xy значение VisibleCluster.vPage * VSM_PAGE_SIZE
279         Записывает в Raster.ScissorRect.zw значение VisibleCluster.vPageEnd * VSM_PAGE_SIZE + VSM_PAGE_SIZE
282   Иначе
284     Записывает в Raster.ScissorRect.xy значение Raster.pPage * VSM_PAGE_SIZE
285     Записывает в Raster.ScissorRect.zw значение Raster.ScissorRect.xy + VSM_PAGE_SIZE
288   Записывает в Raster.vTranslation значение ( (float2)Raster.pPage - (float2)Raster.vPage ) * VSM_PAGE_SIZE
289   Обновляет Raster.ViewportBias операцией += с Raster.vTranslation
292 Ветка препроцессора — #if !NANITE_VOXELS
293   Обновляет Raster.ViewportScale операцией *= с NANITE_SUBPIXEL_SAMPLES
294   Обновляет Raster.ViewportBias операцией *= с NANITE_SUBPIXEL_SAMPLES
295   Обновляет Raster.ViewportBias операцией += с 0.5f
298 Возвращает Raster
```

<a id="sym-925421"></a>

## SetGroupVert

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 313 · function

```
void SetGroupVert(uint Index,float3 Value)
```

AST · строки 313–318

```
315 Записывает в GroupVertsX[Index] значение Value.x
316 Записывает в GroupVertsY[Index] значение Value.y
317 Записывает в GroupVertsZ[Index] значение Value.z
```

<a id="sym-925422"></a>

## GetGroupVert

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 320 · function

```
float3 GetGroupVert(uint Index)
```

Возвращает результат float3 с аргументами GroupVertsX[Index], GroupVertsY[Index], GroupVertsZ[Index]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–323

```
322 Возвращает float3(GroupVertsX[Index], GroupVertsY[Index], GroupVertsZ[Index])
```

<a id="sym-925423"></a>

## StoreVertexToLDS

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 362 · function

```
void StoreVertexToLDS(uint VertexIndex,FCachedVertex Vertex)
```

AST · строки 362–391

```
364 Объявляет — const uint CacheIndex = VertexIndex & 63u;
366 Записывает в VertexCache_PointLocal[CacheIndex] значение Vertex.TransformedVert.PointLocal
367 Записывает в VertexCache_PointPostDeform[CacheIndex] значение Vertex.TransformedVert.PointPostDeform
368 Записывает в VertexCache_PrevPointPostDeform[CacheIndex] значение Vertex.TransformedVert.PrevPointPostDeform
369 Записывает в VertexCache_PointWorld[CacheIndex] значение Vertex.TransformedVert.PointWorld
370 Записывает в VertexCache_PointWorld_NoOffset[CacheIndex] значение Vertex.TransformedVert.PointWorld_NoOffset
371 Записывает в VertexCache_PointClip[CacheIndex] значение Vertex.TransformedVert.PointClip
372 Записывает в VertexCache_NormalClip[CacheIndex] значение Vertex.TransformedVert.NormalClip
373 Записывает в VertexCache_NormalPostDeform[CacheIndex] значение Vertex.TransformedVert.TangentBasis.TangentZ
374 Записывает в VertexCache_TangentXAndSignPostDeform[CacheIndex] значение Vertex.TransformedVert.TangentBasis.TangentXAndSign
375 Записывает в VertexCache_Color[CacheIndex] значение Vertex.TransformedVert.Color
377 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS > 0
378   Записывает в VertexCache_CustomizedUVs0[CacheIndex] значение Vertex.TransformedVert.CustomizedUVs[0]
380 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS > 1
381   Записывает в VertexCache_CustomizedUVs1[CacheIndex] значение Vertex.TransformedVert.CustomizedUVs[1]
383 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS > 2
384   Записывает в VertexCache_CustomizedUVs2[CacheIndex] значение Vertex.TransformedVert.CustomizedUVs[2]
386 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS > 3
387   Записывает в VertexCache_CustomizedUVs3[CacheIndex] значение Vertex.TransformedVert.CustomizedUVs[3]
390 Записывает в VertexCache_PointSubpixelClip[CacheIndex] значение Vertex.PointSubpixelClip
```

<a id="sym-925424"></a>

## LoadVertexFromLDS

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 394 · function

```
FCachedVertex LoadVertexFromLDS(uint VertexIndex)
```

AST · строки 394–427

```
396 Объявляет — const uint CacheIndex = VertexIndex & 63u;
398 Объявляет — FCachedVertex Result;
399 Записывает в Result.TransformedVert.VertIndex значение VertexIndex
400 Записывает в Result.TransformedVert.PointLocal значение VertexCache_PointLocal[CacheIndex]
401 Записывает в Result.TransformedVert.PointPostDeform значение VertexCache_PointPostDeform[CacheIndex]
402 Записывает в Result.TransformedVert.PrevPointPostDeform значение VertexCache_PrevPointPostDeform[CacheIndex]
403 Записывает в Result.TransformedVert.PointWorld значение VertexCache_PointWorld[CacheIndex]
404 Записывает в Result.TransformedVert.PointWorld_NoOffset значение VertexCache_PointWorld_NoOffset[CacheIndex]
405 Записывает в Result.TransformedVert.PointClip значение VertexCache_PointClip[CacheIndex]
406 Записывает в Result.TransformedVert.NormalClip значение VertexCache_NormalClip[CacheIndex]
407 Записывает в Result.TransformedVert.TangentBasis.TangentZ значение VertexCache_NormalPostDeform[CacheIndex]
408 Записывает в Result.TransformedVert.TangentBasis.TangentXAndSign значение VertexCache_TangentXAndSignPostDeform[CacheIndex]
409 Записывает в Result.TransformedVert.Color значение VertexCache_Color[CacheIndex]
411 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS > 0
412   Записывает в Result.TransformedVert.CustomizedUVs[0] значение VertexCache_CustomizedUVs0[CacheIndex]
414 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS > 1
415   Записывает в Result.TransformedVert.CustomizedUVs[1] значение VertexCache_CustomizedUVs1[CacheIndex]
417 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS > 2
418   Записывает в Result.TransformedVert.CustomizedUVs[2] значение VertexCache_CustomizedUVs2[CacheIndex]
420 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS > 3
421   Записывает в Result.TransformedVert.CustomizedUVs[3] значение VertexCache_CustomizedUVs3[CacheIndex]
424 Записывает в Result.PointSubpixelClip значение VertexCache_PointSubpixelClip[CacheIndex]
426 Возвращает Result
```

<a id="sym-925425"></a>

## ClusterRasterize

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 429 · function

```
void ClusterRasterize(uint GroupIndex,uint GroupThreadIndex)
```

AST с фрагментами · строки 429–883

```
431 Объявляет — const FClusterRef ClusterRef = FetchClusterRef<false>(GroupIndex);
432 Объявляет — FTriRange TriRange = ClusterRef.TriRange;
434 Ветка препроцессора — #if NANITE_BINDLESS
435   Вызывает SetBindlessMaterial(WaveReadLaneFirst(USE_MATERIAL_VS_UB ? RasterBinMeta[ClusterRef.RasterBin].MaterialCBIndexCS_Compact : RasterBinMeta[ClusterRef.RasterBin].MaterialCBIndexCS))
440 Объявляет — FVisibleCluster VisibleCluster = GetVisibleCluster( ClusterRef.VisibleIndex, VIRTUAL_TEXTURE_TARGET );
442 Объявляет — FPrimitiveSceneData PrimitiveData;
443 Объявляет — FInstanceSceneData InstanceData;
444 Вызывает GetNaniteMaterialSceneData(VisibleCluster, PrimitiveData, InstanceData)
446 Объявляет — FNaniteView NaniteView = GetNaniteView( VisibleCluster.ViewId );
447 Ветка препроцессора — #if ALWAYS_EVALUATE_WORLD_POSITION_OFFSET
448   Объявляет — const bool bEvaluateWPO = true;
449   Ветка препроцессора — #else
450     Объявляет — const bool bEvaluateWPO = (VisibleCluster.Flags & NANITE_CULLING_FLAG_ENABLE_WPO) != 0;
452 Объявляет — const bool bReverseWindingOrder = ReverseWindingOrder(NaniteView, PrimitiveData, InstanceData);
453 Объявляет — const bool bIsFirstPerson = IsFirstPerson_FromFlags(PrimitiveData.Flags);
455 Ветка препроцессора — #if NANITE_VERTEX_PROGRAMMABLE || NANITE_PIXEL_PROGRAMMABLE
456   Записывает в ResolvedView значение ResolveView(NaniteView)
459 Объявляет — FInstanceDynamicData InstanceDynamicData = CalculateInstanceDynamicData(NaniteView, InstanceData);
461 Объявляет — FCluster Cluster = GetCluster(VisibleCluster.PageIndex, VisibleCluster.ClusterIndex, NANITE_CLUSTER_TYPE_TRIANGLES);
463 Объявляет — FMaterialShader MaterialShader;
464 Записывает в MaterialShader.PrimitiveData значение PrimitiveData
465 Записывает в MaterialShader.InstanceData значение InstanceData
466 Записывает в MaterialShader.InstanceDynamicData значение InstanceDynamicData
467 Записывает в MaterialShader.NaniteView значение NaniteView
468 Записывает в MaterialShader.Cluster значение Cluster
469 Записывает в MaterialShader.VisibleCluster значение VisibleCluster
470 Записывает в MaterialShader.VertTransforms значение CalculateNaniteVertexTransforms( InstanceData, InstanceDynamicData, NaniteView )
472 Ветка препроцессора — #if MATERIAL_SHADER_HAS_DISPLACEMENT
473   Вызывает MaterialShader.InitDisplacement(RasterBinMeta[ClusterRef.RasterBin].MaterialDisplacementParams)
476 Объявляет — FRaster Raster = CreateRaster( NaniteView, VisibleCluster );
478 Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET && NANITE_LATE_VSM_PAGE_TRANSLATION
479   Если (!Raster.bSinglePage)
481     Объявляет — UNROLL for (uint Offset = 0;
482     Операция — Offset < NANITE_VSM_PAGE_TABLE_CACHE_DIM * NANITE_VSM_PAGE_TABLE_CACHE_DIM
482     Фрагмент с неоднозначным синтаксисом — Offset += THREADGROUP_SIZE)
484     Вызывает FetchAndCachePageTableEntry(NaniteView, VisibleCluster.vPage, VisibleCluster.vPageEnd, Offset + GroupThreadIndex)
486     Вызывает GroupMemoryBarrierWithGroupSync()
490 Ветка препроцессора — #if NANITE_TESSELLATION
491   Объявляет — float LowTessDistance = 0.0f;
492   Ветка препроцессора — #if USES_DISPLACEMENT
493     Записывает в LowTessDistance значение CalcDisplacementLowTessDistance(PrimitiveData, InstanceData, NaniteView)
496   Объявляет — uint TriIndex = TriRange.Start + GroupThreadIndex;
497   Объявляет — bool bTriValid = GroupThreadIndex < TriRange.Num;
499   Объявляет — uint3 VertIndexes = 0;
500   Если ( bTriValid )
502     Записывает в VertIndexes значение DecodeTriangleIndices(Cluster, TriIndex)
505   Объявляет — uint NumUniqueVerts;
506   Объявляет — uint LaneVertIndex;
507   Объявляет — uint3 VertLaneIndexes;
508   Вызывает DeduplicateVertIndexes( VertIndexes, GroupThreadIndex, bTriValid, NumUniqueVerts, LaneVertIndex, VertLaneIndexes )
510   Объявляет — FNaniteTransformedVert Vert;
511   Объявляет — float3 PointView;
513   Если (GroupThreadIndex < NumUniqueVerts)
515     Записывает в Vert значение FetchTransformedNaniteVertex( PrimitiveData, InstanceData, GetInstanceViewData(InstanceData.InstanceId, NaniteView.SceneRendererPrimaryViewId), MaterialShader.VertTransforms, Cluster, VisibleCluster, LaneVertIndex, bEvaluateWPO )
516     Записывает в PointView значение mul( float4( Vert.PointWorld, 1 ), NaniteView.TranslatedWorldToView ).xyz
519   Объявляет — float3 TriPointView[3];
520   Записывает в TriPointView[0] значение WaveReadLaneAt( PointView, VertLaneIndexes[0] )
521   Записывает в TriPointView[1] значение WaveReadLaneAt( PointView, VertLaneIndexes[1] )
522   Записывает в TriPointView[2] значение WaveReadLaneAt( PointView, VertLaneIndexes[2] )
524   Объявляет — float3 TessFactors = GetTessFactors( NaniteView, TriPointView, LowTessDistance );
526   Объявляет — const uint ImmediateSplitLimit = 8;
528   Объявляет — bool bCanDice = max3( TessFactors.x, TessFactors.y, TessFactors.z ) <= NANITE_TESSELLATION_TABLE_IMMEDIATE_SIZE;
530   Если ( WaveActiveAnyTrue( bCanDice ) )
532     Объявляет — FDiceTask DiceTask;
533     Записывает в DiceTask.Raster значение Raster
534     Записывает в DiceTask.Shader значение MaterialShader
535     Записывает в DiceTask.PixelValue значение PackVisPixelX(ClusterRef.VisibleIndex, 0)
536     Записывает в DiceTask.VisualizeValues значение GetVisualizeValues()
537     Записывает в DiceTask.UVDensities значение GetMaterialUVDensities( Cluster, InstanceData.PrimitiveId, TriRange.Start )
538     Записывает в DiceTask.bReverseWinding значение bReverseWindingOrder
539     Записывает в DiceTask.Vert значение Vert
541     Вызывает DiceTask.CacheToLDS()
543     Объявляет — uint NumVerts = 0;
544     Объявляет — uint NumTris = 0;
545     Если ( bTriValid && bCanDice )
547       Вызывает DiceTask.Init( TessFactors, VertLaneIndexes, TriIndex )
548       Записывает в NumVerts значение DiceTask.TessellatedPatch.GetNumVerts()
549       Записывает в NumTris значение DiceTask.TessellatedPatch.GetNumTris()
552     Объявляет — BRANCH if ((RenderFlags & NANITE_RENDER_FLAG_WRITE_STATS) != 0u)
555     Вызывает WaveInterlockedAdd(OutStatsBuffer[0].NumDicedTrianglesClusters, NumTris)
556     Вызывает WaveInterlockedAddScalar(OutStatsBuffer[0].NumImmediatePatches, 1)
559     Вызывает DistributeWork( DiceTask, GroupThreadIndex, NumTris )
562   Если ( VIRTUAL_TEXTURE_TARGET == 0 )
564     Объявляет — FClusterSplitTask SplitTask;
566     Объявляет — uint NumVerts = 0;
567     Объявляет — uint NumTris = 0;
568     Если ( bTriValid && !bCanDice )
570       Объявляет — float3 SplitFactors = min( GetSplitFactors( TessFactors ), ImmediateSplitLimit );
572       Вызывает SplitTask.Init( SplitFactors, ClusterRef.VisibleIndex, TriIndex )
573       Записывает в NumVerts значение SplitTask.TessellatedPatch.GetNumVerts()
574       Записывает в NumTris значение SplitTask.TessellatedPatch.GetNumTris()
577     Вызывает DistributeWork( SplitTask, GroupThreadIndex, NumTris )
579   Иначе
579     Если ( bTriValid && !bCanDice )
581       Объявляет — uint WriteOffset = SplitWorkQueue.Add();
582       Если ( WriteOffset < SplitWorkQueue.Size )
584         Объявляет — uint4 Encoded;
585         Записывает в Encoded.x значение PackClusterIndexAndTriIndex( ClusterRef.VisibleIndex, TriIndex )
586         Записывает в Encoded.y значение BarycentricMax
587         Записывает в Encoded.z значение BarycentricMax << 16
588         Записывает в Encoded.w значение 0
590         Вызывает checkSlow( Encoded.x != ~0u && Encoded.y != ~0u && Encoded.z != ~0u && Encoded.w != ~0u )
596         Вызывает SplitWorkQueue.DataBuffer_Store4( WriteOffset * 16, Encoded )
600   Ветка препроцессора — #elif NANITE_PIXEL_PROGRAMMABLE
604     Объявляет — FCachedVertex TriangleVerts[3];
605     Объявляет — FNaniteTransformedVert CachedTransformedVerts[2];
609     Объявляет — const bool bGroupsharedCache = !COMPILER_DXC;
611     Объявляет — uint NumCachedVerts = 0;
612     Цикл — for( uint FirstTriIndex = 0; FirstTriIndex < TriRange.Num; FirstTriIndex += 32 )
614       Объявляет — const uint LocalTriIndex = FirstTriIndex + GroupThreadIndex;
615       Объявляет — const uint TriIndex = TriRange.Start + LocalTriIndex;
616       Объявляет — const bool bTriValid = LocalTriIndex < TriRange.Num;
618       Объявляет — uint3 VertIndexes = 0;
619       Если ( bTriValid )
621         Записывает в VertIndexes значение DecodeTriangleIndices(Cluster, TriIndex)
622         Если ( bReverseWindingOrder )
623           Записывает в VertIndexes.yz значение VertIndexes.zy
626       Объявляет — UNROLL for( uint k = 0;
627       Операция — k < 3
627       Фрагмент с неоднозначным синтаксисом — k++ )
629       Объявляет — const uint Index = VertIndexes[k];
631       Вложенное определение — BRANCH
636       Операция — else { const FNaniteTransformedVert A = WaveReadLaneAt( CachedTransformedVerts[0], Index & 31 )
639       Объявляет — const FNaniteTransformedVert B = WaveReadLaneAt( CachedTransformedVerts[1], Index & 31 );
641       Объявляет — FCachedVertex Vert;
642       Если ( (Index - NumCachedVerts ) & 32 )
643         Записывает в Vert.TransformedVert значение A
644       Иначе
645         Записывает в Vert.TransformedVert значение B
647       Записывает в Vert.PointSubpixelClip значение VertexCache_PointSubpixelClip[Index & 63]
649       Записывает в TriangleVerts[k] значение Vert
653     Объявляет — const uint MaxVertIndex = max( VertIndexes.y, VertIndexes.z );
655     Цикл с условием — while( WaveActiveAnyTrue( MaxVertIndex >= NumCachedVerts ) )
659       Объявляет — const uint LaneVertIndex = NumCachedVerts + GroupThreadIndex;
661       Объявляет — FCachedVertex Vert;
663       Объявляет — BRANCH if( LaneVertIndex < Cluster.NumVerts ) // Ideally, we would be testing against the number of verts for the range, not the whole cluster.
666       Записывает в Vert.TransformedVert значение FetchTransformedNaniteVertex( PrimitiveData, InstanceData, GetInstanceViewData(InstanceData.InstanceId, NaniteView.SceneRendererPrimaryViewId), MaterialShader.VertTransforms, Cluster, VisibleCluster, LaneVertIndex, bEvaluateWPO )
667       Записывает в Vert.PointSubpixelClip значение CalculateSubpixelCoordinates( Raster, Vert.TransformedVert.PointClip )
670       Вызывает GroupMemoryBarrierWithGroupSync()
672       Вложенное определение — BRANCH
677       Операция — else { CachedTransformedVerts[1] = CachedTransformedVerts[0]
680       Записывает в CachedTransformedVerts[0] значение Vert.TransformedVert
682       Записывает в VertexCache_PointSubpixelClip[LaneVertIndex & 63] значение Vert.PointSubpixelClip
684       Вызывает GroupMemoryBarrierWithGroupSync()
687     Объявляет — UNROLL for( uint k = 0;
688     Операция — k < 3
688     Фрагмент с неоднозначным синтаксисом — k++ )
690     Объявляет — const uint Index = VertIndexes[k];
692     Объявляет — FCachedVertex Vert;
693     Если ( bGroupsharedCache )
695       Записывает в Vert значение LoadVertexFromLDS( Index )
697     Иначе
699       Записывает в Vert.TransformedVert значение WaveReadLaneAt( CachedTransformedVerts[0], Index & 31 )
700       Записывает в Vert.PointSubpixelClip значение VertexCache_PointSubpixelClip[Index & 63]
703     Если ( Index >= NumCachedVerts )
704       Записывает в TriangleVerts[k] значение Vert
707     Обновляет NumCachedVerts операцией += с 32
708     Фрагмент с неоднозначным синтаксисом — }
710     Объявляет — float4 Verts[3];
711     Объявляет — UNROLL for( uint k = 0;
712     Операция — k < 3
712     Фрагмент с неоднозначным синтаксисом — k++ )
714     Записывает в MaterialShader.Verts[k] значение TriangleVerts[k].TransformedVert
715     Записывает в Verts[k] значение TriangleVerts[k].PointSubpixelClip
718     Объявляет — FRasterTri Tri = SetupTriangle< NANITE_SUBPIXEL_SAMPLES, !NANITE_TWO_SIDED >( Raster.ScissorRect, Verts );
720     Если ( Tri.bIsValid && bTriValid )
722       Объявляет — const uint PixelValue = PackVisPixelX(ClusterRef.VisibleIndex, TriIndex);
724       Объявляет — uint2 VisualizeValues = GetVisualizeValues();
726       Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET && NANITE_LATE_VSM_PAGE_TRANSLATION
727         Если (!Raster.bSinglePage)
730           Объявляет — TNaniteWritePixel< FMaterialShader, FCachedPageTable > NaniteWritePixel;
731           Записывает в NaniteWritePixel.Raster значение Raster
732           Записывает в NaniteWritePixel.Shader значение MaterialShader
733           Записывает в NaniteWritePixel.PixelValue значение PixelValue
734           Записывает в NaniteWritePixel.VisualizeValues значение VisualizeValues
735           Вызывает RasterizeTri_Adaptive( Tri, NaniteWritePixel )
737         Фрагмент с неоднозначным синтаксисом — else
741       Объявляет — TNaniteWritePixel< FMaterialShader > NaniteWritePixel;
742       Записывает в NaniteWritePixel.Raster значение Raster
743       Записывает в NaniteWritePixel.Shader значение MaterialShader
744       Записывает в NaniteWritePixel.PixelValue значение PixelValue
745       Записывает в NaniteWritePixel.VisualizeValues значение VisualizeValues
746       Вызывает RasterizeTri_Adaptive( Tri, NaniteWritePixel )
749     Фрагмент с неоднозначным синтаксисом — }
751     Ветка препроцессора — #else
753       Ветка препроцессора — #if NANITE_PLATFORM_RASTER_STAGE_UNIFORMS_TO_LDS
756         Если (GroupThreadIndex == 0)
758           Записывает в GroupLocalToTranslatedWorld значение InstanceDynamicData.LocalToTranslatedWorld
759           Записывает в GroupTranslatedWorldToClip значение NaniteView.TranslatedWorldToClip
760           Записывает в GroupFirstPersonTransform значение NaniteView.FirstPersonTransform
761           Записывает в GroupViewportScale значение Raster.ViewportScale
762           Записывает в GroupViewportBias значение Raster.ViewportBias
763           Записывает в GroupScissorRect значение Raster.ScissorRect
765         Вызывает GroupMemoryBarrierWithGroupSync()
767         Операция — #define LOCAL_TO_TRANSLATED_WORLD GroupLocalToTranslatedWorld
768         Операция — #define TRANSLATED_WORLD_TO_CLIP GroupTranslatedWorldToClip
769         Операция — #define FIRST_PERSON_TRANSFORM GroupFirstPersonTransform
770         Операция — #define VIEWPORT_SCALE GroupViewportScale
771         Операция — #define VIEWPORT_BIAS GroupViewportBias
772         Операция — #define SCISSOR_RECT GroupScissorRect
773         Ветка препроцессора — #else
774           Операция — #define LOCAL_TO_TRANSLATED_WORLD InstanceDynamicData.LocalToTranslatedWorld
775           Операция — #define TRANSLATED_WORLD_TO_CLIP NaniteView.TranslatedWorldToClip
776           Операция — #define FIRST_PERSON_TRANSFORM NaniteView.FirstPersonTransform
777           Операция — #define VIEWPORT_SCALE Raster.ViewportScale
778           Операция — #define VIEWPORT_BIAS Raster.ViewportBias
779           Операция — #define SCISSOR_RECT Raster.ScissorRect
782       Объявляет — NANITE_PLATFORM_RASTER_VERT_LOOP_HINT for( uint i = 0;
783       Операция — i < VERTEX_CACHE_SIZE
783       Фрагмент с неоднозначным синтаксисом — i += THREADGROUP_SIZE )
785       Объявляет — const uint VertIndex = GroupThreadIndex + i;
787       Объявляет — BRANCH if (VertIndex >= Cluster.NumVerts) break;
792       Объявляет — FNanitePostDeformVertex InputVert = FetchAndDeformLocalNaniteVertex(PrimitiveData, InstanceData, GetInstanceViewData(InstanceData.InstanceId, NaniteView.SceneRendererPrimaryViewId), Cluster, VisibleCluster, VertIndex, NANITE_NUM_TEXCOORDS_TO_DECODE);
793       Ветка препроцессора — #if MATERIAL_SHADER_HAS_DISPLACEMENT
794         Вызывает MaterialShader.ApplyFallbackDisplacement(InputVert)
797       Объявляет — float3 PointTranslatedWorld = mul( float4( InputVert.Position, 1 ), LOCAL_TO_TRANSLATED_WORLD ).xyz;
798       Ветка препроцессора — #if NANITE_VERTEX_PROGRAMMABLE
800         Вложенное определение — BRANCH
807         Операция — else { MaterialShader.InitVertexParameters(InputVert, LOCAL_TO_TRANSLATED_WORLD)
810         Вызывает MaterialShader.ApplyFirstPersonTransform(PointTranslatedWorld, FIRST_PERSON_TRANSFORM)
811         Фрагмент с неоднозначным синтаксисом — }
812         Ветка препроцессора — #else
813           Вызывает MaterialShader.ApplyFirstPersonTransform(PointTranslatedWorld, FIRST_PERSON_TRANSFORM)
816       Объявляет — const float4 PointClip = mul( float4( PointTranslatedWorld, 1 ), TRANSLATED_WORLD_TO_CLIP );
818       Вызывает SetGroupVert( VertIndex, CalculateSubpixelCoordinates( VIEWPORT_SCALE, VIEWPORT_BIAS, PointClip ).xyz )
821       Вызывает GroupMemoryBarrierWithGroupSync()
823       Объявляет — UNROLL for( uint j = 0;
824       Операция — j < NANITE_MAX_CLUSTER_TRIANGLES
824       Фрагмент с неоднозначным синтаксисом — j += THREADGROUP_SIZE )
826       Объявляет — const uint ThreadIndex = GroupThreadIndex + j;
827       Объявляет — const uint TriIndex = ThreadIndex + TriRange.Start;
829       Объявляет — uint3 VertIndexes = DecodeTriangleIndices(Cluster, TriIndex);
830       Если ( bReverseWindingOrder )
831         Записывает в VertIndexes.yz значение VertIndexes.zy
833       Объявляет — float4 Verts[3];
834       Записывает в Verts[0] значение float4( GetGroupVert( VertIndexes.x ), 1 )
835       Записывает в Verts[1] значение float4( GetGroupVert( VertIndexes.y ), 1 )
836       Записывает в Verts[2] значение float4( GetGroupVert( VertIndexes.z ), 1 )
838       Объявляет — BRANCH if (ThreadIndex >= TriRange.Num) break;
842       Объявляет — FRasterTri Tri = SetupTriangle< NANITE_SUBPIXEL_SAMPLES, !NANITE_TWO_SIDED >( SCISSOR_RECT, Verts );
844       Если ( Tri.bIsValid )
846         Объявляет — const uint PixelValue = PackVisPixelX(ClusterRef.VisibleIndex, TriIndex);
848         Объявляет — uint2 VisualizeValues = GetVisualizeValues();
850         Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET && NANITE_LATE_VSM_PAGE_TRANSLATION
851           Если (!Raster.bSinglePage)
854             Объявляет — TNaniteWritePixel< FMaterialShader, FCachedPageTable > NaniteWritePixel;
855             Записывает в NaniteWritePixel.Raster значение Raster
856             Записывает в NaniteWritePixel.Shader значение MaterialShader
857             Записывает в NaniteWritePixel.PixelValue значение PixelValue
858             Записывает в NaniteWritePixel.VisualizeValues значение VisualizeValues
859             Вызывает RasterizeTri_Adaptive( Tri, NaniteWritePixel )
861           Фрагмент с неоднозначным синтаксисом — else
865         Объявляет — TNaniteWritePixel< FMaterialShader > NaniteWritePixel;
866         Записывает в NaniteWritePixel.Raster значение Raster
867         Записывает в NaniteWritePixel.Shader значение MaterialShader
868         Записывает в NaniteWritePixel.PixelValue значение PixelValue
869         Записывает в NaniteWritePixel.VisualizeValues значение VisualizeValues
870         Вызывает RasterizeTri_Adaptive( Tri, NaniteWritePixel )
875       Операция — #undef LOCAL_TO_TRANSLATED_WORLD
876       Операция — #undef TRANSLATED_WORLD_TO_CLIP
877       Операция — #undef FIRST_PERSON_TRANSFORM
878       Операция — #undef VIEWPORT_SCALE
879       Операция — #undef VIEWPORT_BIAS
880       Операция — #undef SCISSOR_RECT
```

<a id="sym-925426"></a>

## PatchRasterize

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 887 · function

```
void PatchRasterize(uint GroupID,uint GroupThreadIndex)
```

AST · строки 887–1118

```
889 Ветка препроцессора — #if NANITE_TESSELLATION
890   Если (GroupThreadIndex >= WaveGetLaneCount())
892     Завершает вызов без значения
894   Объявляет — const uint ThreadGroupSize = min(THREADGROUP_SIZE, WaveGetLaneCount());
896   Объявляет — const uint TotalPatches = RasterGroupMeta[GetRasterGroup()].SWCount;
898   Объявляет — const uint PatchStartIndex = min(GroupID * MaxPatchesPerGroup, TotalPatches);
899   Объявляет — const uint PatchEndIndex = min(PatchStartIndex + MaxPatchesPerGroup, TotalPatches);
900   Объявляет — const uint NumPatches = PatchEndIndex - PatchStartIndex;
903   Объявляет — uint4 Patches_EncodedPatch;
904   Объявляет — bool Patches_bReverseWindingOrders;
905   Объявляет — FInstanceSceneData Patches_InstanceData;
906   Объявляет — FInstanceDynamicData Patches_InstanceDynamicData;
907   Объявляет — FSplitPatch Patches_SplitPatch;
908   Объявляет — FTessellatedPatch Patches_TessellatedPatch;
909   Объявляет — FNaniteVertTransforms Patches_VertTransforms;
910   Объявляет — FNaniteTransformedVert Patches_Verts;
911   Объявляет — float4 Patches_UVDensities;
912   Объявляет — uint Patches_RasterBin;
914   Если (GroupThreadIndex < NumPatches * 3u)
916     Объявляет — const uint LocalPatchIndex = GroupThreadIndex / 3u;
917     Объявляет — const uint PatchCornerIndex = GroupThreadIndex - LocalPatchIndex * 3u;
919     Объявляет — const uint PatchIndex = PatchStartIndex + LocalPatchIndex;
920     Объявляет — const uint PatchStartLane = LocalPatchIndex * 3;
922     Объявляет — const FClusterRef ClusterRef = FetchClusterRef<false>(PatchIndex);
923     Объявляет — const uint VisibleIndex = ClusterRef.VisibleIndex;
925     Ветка препроцессора — #if NANITE_TESSELLATION_PATCH_REFS
926       Объявляет — const uint2 VisiblePatch = VisiblePatches.Load2(VisibleIndex * 8);
927       Записывает в Patches_EncodedPatch значение SplitWorkQueue.DataBuffer_Load4(VisiblePatch.x * 16)
928       Ветка препроцессора — #else
929         Записывает в Patches_EncodedPatch значение VisiblePatches.Load4(VisibleIndex * 16)
932     Вызывает Patches_SplitPatch.Decode(Patches_EncodedPatch)
934     Объявляет — const FVisibleCluster VisibleCluster = GetVisibleCluster(Patches_SplitPatch.VisibleClusterIndex, VIRTUAL_TEXTURE_TARGET);
935     Объявляет — const FCluster Cluster = GetCluster(VisibleCluster.PageIndex, VisibleCluster.ClusterIndex, NANITE_CLUSTER_TYPE_TRIANGLES);
937     Объявляет — FPrimitiveSceneData PrimitiveData;
938     Вызывает GetNaniteMaterialSceneData(VisibleCluster, PrimitiveData, Patches_InstanceData)
940     Объявляет — const FNaniteView NaniteView = GetNaniteView(VisibleCluster.ViewId);
942     Записывает в Patches_RasterBin значение ClusterRef.RasterBin
944     Объявляет — float LowTessDistance = 0.0f;
945     Ветка препроцессора — #if USES_DISPLACEMENT
946       Записывает в LowTessDistance значение CalcDisplacementLowTessDistance(PrimitiveData, Patches_InstanceData, NaniteView)
949     Ветка препроцессора — #if NANITE_VERTEX_PROGRAMMABLE || NANITE_PIXEL_PROGRAMMABLE
950       Записывает в ResolvedView значение ResolveView(NaniteView)
952       Ветка препроцессора — #if NANITE_BINDLESS
953         Вызывает SetBindlessMaterial(WaveReadLaneFirst(RasterBinMeta[Patches_RasterBin].MaterialCBIndexCS))
957     Записывает в Patches_InstanceDynamicData значение CalculateInstanceDynamicData(NaniteView, Patches_InstanceData)
959     Записывает в Patches_bReverseWindingOrders значение ReverseWindingOrder(NaniteView, PrimitiveData, Patches_InstanceData)
961     Ветка препроцессора — #if NANITE_VERTEX_PROGRAMMABLE || NANITE_PIXEL_PROGRAMMABLE
962       Записывает в Patches_VertTransforms значение CalculateNaniteVertexTransforms(Patches_InstanceData, Patches_InstanceDynamicData, NaniteView)
965     Ветка препроцессора — #if ALWAYS_EVALUATE_WORLD_POSITION_OFFSET
966       Объявляет — const bool bEvaluateWPO = true;
967       Ветка препроцессора — #else
968         Объявляет — const bool bEvaluateWPO = (VisibleCluster.Flags & NANITE_CULLING_FLAG_ENABLE_WPO) != 0;
971     Объявляет — const uint3 VertIndexes = DecodeTriangleIndices(Cluster, Patches_SplitPatch.TriIndex);
972     Записывает в Patches_Verts значение FetchTransformedNaniteVertex(PrimitiveData, Patches_InstanceData, GetInstanceViewData(Patches_InstanceData.InstanceId, NaniteView.SceneRendererPrimaryViewId), Patches_VertTransforms, Cluster, VisibleCluster, VertIndexes[PatchCornerIndex], bEvaluateWPO)
974     Записывает в Patches_UVDensities значение GetMaterialUVDensities(Cluster, Patches_InstanceData.PrimitiveId, Patches_SplitPatch.TriIndex)
976     Ветка препроцессора — #if NANITE_TESSELLATION_PATCH_REFS
977       Вызывает Patches_TessellatedPatch.Init(VisiblePatch.y, false)
978       Ветка препроцессора — #else
980         Объявляет — const float3 OuterPatchCornersView = mul(float4(Patches_Verts.PointWorld, 1), NaniteView.TranslatedWorldToView).xyz;
982         Объявляет — const float3 InnerPatchCornersView = WaveReadLaneAt(OuterPatchCornersView, PatchStartLane + 0) * Patches_SplitPatch.Barycentrics[PatchCornerIndex].x + WaveReadLaneAt(OuterPatchCornersView, PatchStartLane + 1) * Patches_SplitPatch.Barycentrics[PatchCornerIndex].y + WaveReadLaneAt(OuterPatchCornersView, PatchStartLane + 2) * Patches_SplitPatch.Barycentrics[PatchCornerIndex].z;
986         Объявляет — float3 CornersView[3];
987         Записывает в CornersView[0] значение WaveReadLaneAt(InnerPatchCornersView, PatchStartLane + 0)
988         Записывает в CornersView[1] значение WaveReadLaneAt(InnerPatchCornersView, PatchStartLane + 1)
989         Записывает в CornersView[2] значение WaveReadLaneAt(InnerPatchCornersView, PatchStartLane + 2)
991         Объявляет — const float3 TessFactors = GetTessFactors(NaniteView, CornersView, LowTessDistance);
992         Вызывает Patches_TessellatedPatch.Init(TessFactors, Patches_EncodedPatch.yzw, false)
993         Вызывает Patches_SplitPatch.Decode(Patches_EncodedPatch)
997   Цикл — for (uint i = 0; i < NumPatches; i++)
999     Объявляет — const uint PatchStartLane = i * 3;
1002     Объявляет — const bool bReverseWindingOrder = WaveReadLaneAt(Patches_bReverseWindingOrders, PatchStartLane);
1003     Объявляет — const FSplitPatch SplitPatch = WaveReadLaneAt(Patches_SplitPatch, PatchStartLane);
1004     Объявляет — const FTessellatedPatch TessellatedPatch = WaveReadLaneAt(Patches_TessellatedPatch, PatchStartLane);
1005     Объявляет — const float4 UVDensities = WaveReadLaneAt(Patches_UVDensities, PatchStartLane);
1006     Объявляет — const uint RasterBin = WaveReadLaneAt(Patches_RasterBin, PatchStartLane);
1009     Объявляет — const FInstanceSceneData InstanceData = WaveReadLaneAt(Patches_InstanceData, PatchStartLane);
1010     Объявляет — const FInstanceDynamicData InstanceDynamicData = WaveReadLaneAt(Patches_InstanceDynamicData, PatchStartLane);
1011     Объявляет — const FNaniteVertTransforms VertTransforms = WaveReadLaneAt(Patches_VertTransforms, PatchStartLane);
1013     Ветка препроцессора — #if VISUALIZE
1014       Объявляет — const uint4 PatchEncoded = WaveReadLaneAt(Patches_EncodedPatch, PatchStartLane);
1017     Объявляет — const FVisibleCluster VisibleCluster = GetVisibleCluster(SplitPatch.VisibleClusterIndex, VIRTUAL_TEXTURE_TARGET);
1018     Объявляет — const FCluster Cluster = GetCluster(VisibleCluster.PageIndex, VisibleCluster.ClusterIndex, NANITE_CLUSTER_TYPE_TRIANGLES);
1020     Объявляет — const FNaniteView NaniteView = GetNaniteView(VisibleCluster.ViewId);
1021     Ветка препроцессора — #if NANITE_VERTEX_PROGRAMMABLE || NANITE_PIXEL_PROGRAMMABLE
1022       Записывает в ResolvedView значение ResolveView(NaniteView)
1024       Ветка препроцессора — #if NANITE_BINDLESS
1025         Записывает в Material значение GetMaterialConstants(RasterBinMeta[RasterBin].MaterialCBIndexCS)
1029     Объявляет — FMaterialShader MaterialShader;
1030     Записывает в MaterialShader.PrimitiveData значение GetPrimitiveData(InstanceData.PrimitiveId)
1031     Записывает в MaterialShader.InstanceData значение InstanceData
1032     Записывает в MaterialShader.InstanceDynamicData значение InstanceDynamicData
1033     Записывает в MaterialShader.NaniteView значение NaniteView
1034     Записывает в MaterialShader.Cluster значение Cluster
1035     Записывает в MaterialShader.VisibleCluster значение VisibleCluster
1036     Записывает в MaterialShader.VertTransforms значение VertTransforms
1038     Записывает в MaterialShader.Verts[0] значение WaveReadLaneAt(Patches_Verts, PatchStartLane)
1039     Записывает в MaterialShader.Verts[1] значение WaveReadLaneAt(Patches_Verts, PatchStartLane + 1)
1040     Записывает в MaterialShader.Verts[2] значение WaveReadLaneAt(Patches_Verts, PatchStartLane + 2)
1043     Ветка препроцессора — #if MATERIAL_SHADER_HAS_DISPLACEMENT
1044       Вызывает MaterialShader.InitDisplacement(RasterBinMeta[RasterBin].MaterialDisplacementParams)
1047     Объявляет — uint PixelValue = PackVisPixelX(SplitPatch.VisibleClusterIndex, 0);
1049     Объявляет — uint NumVerts = TessellatedPatch.GetNumVerts();
1050     Объявляет — uint NumTris = TessellatedPatch.GetNumTris();
1052     Объявляет — FRaster Raster = CreateRaster( NaniteView, VisibleCluster );
1054     Вызывает GroupMemoryBarrierWithGroupSync()
1056     Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET && NANITE_LATE_VSM_PAGE_TRANSLATION
1057       Если (!Raster.bSinglePage)
1059         Цикл — for (uint Offset = 0; Offset < NANITE_VSM_PAGE_TABLE_CACHE_DIM * NANITE_VSM_PAGE_TABLE_CACHE_DIM; Offset += ThreadGroupSize)
1061           Вызывает FetchAndCachePageTableEntry(NaniteView, VisibleCluster.vPage, VisibleCluster.vPageEnd, Offset + GroupThreadIndex)
1063         Вызывает GroupMemoryBarrierWithGroupSync()
1067     Цикл — for( uint VertIndex = GroupThreadIndex; VertIndex < NumVerts; VertIndex += ThreadGroupSize )
1069       Объявляет — FBarycentrics Barycentrics;
1070       Записывает в Barycentrics.Value значение TessellatedPatch.GetVert( VertIndex )
1071       Записывает в Barycentrics.Value_dx значение 0
1072       Записывает в Barycentrics.Value_dy значение 0
1074       Записывает в Barycentrics значение SplitPatch.TransformBarycentrics( Barycentrics )
1076       Вызывает SetGroupVert( VertIndex, CalculateSubpixelCoordinates( Raster, MaterialShader.EvaluateDomain( UVDensities, Barycentrics ) ).xyz )
1079     Вызывает GroupMemoryBarrierWithGroupSync()
1081     Цикл — for( uint TriIndex = GroupThreadIndex; TriIndex < NumTris; TriIndex += ThreadGroupSize )
1083       Объявляет — uint3 VertIndexes = TessellatedPatch.GetIndexes( TriIndex );
1085       Если ( bReverseWindingOrder )
1086         Записывает в VertIndexes.yz значение VertIndexes.zy
1088       Объявляет — float4 Verts[3];
1089       Записывает в Verts[0] значение float4( GetGroupVert( VertIndexes.x ), 1 )
1090       Записывает в Verts[1] значение float4( GetGroupVert( VertIndexes.y ), 1 )
1091       Записывает в Verts[2] значение float4( GetGroupVert( VertIndexes.z ), 1 )
1093       Объявляет — FRasterTri Tri = SetupTriangle< NANITE_SUBPIXEL_SAMPLES, !NANITE_TWO_SIDED >( Raster.ScissorRect, Verts );
1095       Если ( max3( Verts[0].z, Verts[1].z, Verts[2].z ) > 1 )
1096         Записывает в Tri.bIsValid значение false
1098       Если ( Tri.bIsValid )
1100         Ветка препроцессора — #if VISUALIZE
1101           Объявляет — const uint SubPatch = (Rand3DPCG32(PatchEncoded.yzw).x & 0xff0000u) >> 16u;
1102           Объявляет — const uint MicroTri = TriIndex & 0xffu;
1103           Объявляет — const uint2 VisualizeValues = GetVisualizeValues(1u /* AddValue */, SubPatch, MicroTri);
1104           Ветка препроцессора — #else
1105             Объявляет — const uint2 VisualizeValues = uint2(0, 0);
1108         Вызывает RasterizeDicedTri( Tri, Raster, MaterialShader, PixelValue | SplitPatch.TriIndex, VisualizeValues )
```

<a id="sym-925427"></a>

## IntersectBox

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 1124 · function

```
bool IntersectBox(float3 RayOrigin,float3 RayDir,float3 BoxCenter,float3 BoxHalfSize,inout float OutIntersectionTime)
```

AST · строки 1124–1138

```
1126 Объявляет — float3 InvDir = rcp(RayDir);
1127 Объявляет — float3 LocalBoxCenter = BoxCenter - RayOrigin;
1128 Объявляет — float3 PlaneIntersect0 = (LocalBoxCenter - BoxHalfSize) * InvDir;
1129 Объявляет — float3 PlaneIntersect1 = (LocalBoxCenter + BoxHalfSize) * InvDir;
1130 Объявляет — float3 MinIntersection = min(PlaneIntersect0, PlaneIntersect1);
1131 Объявляет — float3 MaxIntersection = max(PlaneIntersect0, PlaneIntersect1);
1133 Объявляет — float MaxMin = max3(MinIntersection.x, MinIntersection.y, MinIntersection.z);
1134 Объявляет — float MinMax = min3(MaxIntersection.x, MaxIntersection.y, MaxIntersection.z);
1135 Записывает в OutIntersectionTime значение MaxMin
1137 Возвращает MaxMin < MinMax
```

<a id="sym-925428"></a>

## PlotPixel

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 1140 · function

```
void PlotPixel(FRaster Raster,int2 PixelCoord,uint PixelValue,float DeviceZ)
```

AST · строки 1140–1162

```
1142 Объявляет — FVisBufferPixel Pixel = CreateVisBufferPixel(PixelCoord, PixelValue, DeviceZ);
1144 Ветка препроцессора — #if VISUALIZE
1145   Записывает в Pixel.VisualizeValues значение GetVisualizeValues()
1148 Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET && NANITE_LATE_VSM_PAGE_TRANSLATION
1149   Записывает в Pixel.PhysicalPosition.xy значение Pixel.Position
1150   Записывает в Pixel.PhysicalPosition.z значение Raster.ArrayIndex
1151   Если (!Raster.bSinglePage)
1153     Объявляет — FCachedPageTable PageTranslation;
1154     Если (!PageTranslation(Pixel))
1156       Завершает вызов без значения
1160 Вызывает Pixel.WriteOverdraw()
1161 Вызывает Pixel.Write()
```

<a id="sym-925429"></a>

## GetLocalRay

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 1165 · function

```
FRay GetLocalRay(FNaniteView NaniteView,FInstanceSceneData InstanceData,float4 SvPosition)
```

AST · строки 1165–1189

```
1167 Объявляет — FDFVector3 RayWorldOrigin;
1168 Объявляет — float3 RayWorldDirection;
1170 Если ( bOrtho )
1172   Объявляет — float3 NearPoint = mul( float4( SvPosition.xy, 1, 1 ), NaniteView.SVPositionToTranslatedWorld ).xyz;
1173   Объявляет — float3 FarPoint = mul( float4( SvPosition.xy, 0, 1 ), NaniteView.SVPositionToTranslatedWorld ).xyz;
1174   Записывает в RayWorldOrigin значение DFFastSubtract( NearPoint, NaniteView.PreViewTranslation )
1175   Записывает в RayWorldDirection значение FarPoint - NearPoint
1177 Иначе
1179   Записывает в RayWorldOrigin значение NaniteView.WorldCameraOrigin
1180   Записывает в RayWorldDirection значение mul( float4( SvPosition.xy, 0, 1 ), NaniteView.SVPositionToTranslatedWorld ).xyz
1183 Объявляет — FRay RayLocal;
1184 Записывает в RayLocal.Origin значение DFMultiplyAffineDemote( RayWorldOrigin, InstanceData.WorldToLocal )
1185 Записывает в RayLocal.Direction значение DFMultiplyVector( RayWorldDirection, InstanceData.WorldToLocal )
1186 Записывает в RayLocal.Time[0] значение 0
1187 Записывает в RayLocal.Time[1] значение 1e24
1188 Возвращает RayLocal
```

<a id="sym-925430"></a>

## ProcessBrickPixel

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 1192 · function

```
void ProcessBrickPixel(FNaniteView NaniteView,FRaster Raster,FInstanceSceneData InstanceData,FRay Ray,int2 PixelPos,uint PixelValue,uint2 ReverseBrickBits,float3 LocalVoxelBoundsExtent,float VoxelSize,float RcpVoxelSize,float Bias)
```

AST с фрагментами · строки 1192–1275

```
1206 Объявляет — FVisBufferPixel Pixel = CreateVisBufferPixel( PixelPos, PixelValue, 0.0f /*Unused*/ );
1208 Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET
1209   Записывает в Pixel.PhysicalPosition.xy значение Pixel.Position
1210   Записывает в Pixel.PhysicalPosition.z значение Raster.ArrayIndex
1211   Если (!Raster.bSinglePage)
1213     Объявляет — FCachedPageTable PageTranslation;
1214     Вызывает PageTranslation(Pixel)
1218 Записывает в Ray.Time значение float2(0, 1e24f)
1220 Объявляет — const float Epsilon = 1e-8;
1221 Ветка препроцессора — #if 1
1222   Записывает в Ray.Direction значение select( abs( Ray.Direction ) < Epsilon, Epsilon, Ray.Direction )
1223   Ветка препроцессора — #elif 0
1224     Записывает в Ray.Direction значение asfloat( asuint( max( abs( Ray.Direction ), Epsilon ) ) | ( asuint( Ray.Direction ) & 0x80000000u ) )
1225     Ветка препроцессора — #elif 0
1226       Объявляет — float3 Replacement = select( Ray.Direction > 0, Epsilon, -Epsilon );
1227       Записывает в Ray.Direction значение select( abs( Ray.Direction ) < Epsilon, Replacement, Ray.Direction )
1230 Записывает в Ray.Time значение Intersect( Ray, LocalVoxelBoundsExtent, LocalVoxelBoundsExtent )
1233 Ветка препроцессора — #if VISUALIZE
1234   Записывает в Pixel.VisualizeValues значение GetVisualizeValues()
1237 Если ( Ray.Time[0] < Ray.Time[1] )
1239   Обновляет Ray.Time операцией += с float2( Bias, -Bias )
1241   Объявляет — FDDA DDA = InitDDA( Ray );
1242   Вызывает StartDDA( DDA, 1, Ray )
1244   Объявляет — const UlongType ReverseVoxelMask64 = PackUlongType( ReverseBrickBits );
1246   Объявляет — int Hit = 0;
1247   Объявляет — UNROLL for( uint Tests = 0;
1248   Операция — Tests < 3*3 + 1
1248   Фрагмент с неоднозначным синтаксисом — Tests++ )
1250   Ветка препроцессора — #if COMPILER_SUPPORTS_ULONG_TYPES
1251     Записывает в Hit значение UnpackUlongType( ReverseVoxelMask64 << DDA.VoxelIndex ).y
1252     Ветка препроцессора — #else
1253       Записывает в Hit значение ( DDA.VoxelIndex < 32 ? ReverseBrickBits.y : ReverseBrickBits.x ) << ( DDA.VoxelIndex & 31 )
1255   Объявляет — BRANCH if( Hit < 0 ) break;
1258   Вызывает StepDDA( DDA, 1 )
1259   Объявляет — BRANCH if (DDA.Time[0] >= DDA.Time[1]) break;
1263   Если ( Hit < 0 )
1265     Записывает в DDA.Time[0] значение 0.5 * ( DDA.Time[0] + NextTime( DDA ) )
1266     Если ( bOrtho )
1267       Записывает в Pixel.Depth значение 1 - DDA.Time[0]
1268     Иначе
1269       Записывает в Pixel.Depth значение NaniteView.ViewToClip[3][2] / DDA.Time[0] + NaniteView.ViewToClip[2][2]
1271     Вызывает Pixel.WriteOverdraw()
1272     Вызывает Pixel.Write()
```

<a id="sym-925431"></a>

## ProcessBrickPixelBatchFromQueue

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 1282 · function

```
void ProcessBrickPixelBatchFromQueue(inout int QueueNumElements,inout uint QueueReadOffset,FNaniteView NaniteView,FRaster Raster,FInstanceSceneData InstanceData,FCluster Cluster,uint VisibleIndex,float VoxelSize,float RcpVoxelSize,float Bias,float3 RayDirection,float3 RayDirection_dx,float3 RayDirection_dy,float3 RayOrigin,float3 RayOrigin_dx,float3 RayOrigin_dy,uint2 ReverseBrickBits,uint BrickMax_VertIndex,uint GroupThreadIndex)
```

AST с фрагментами · строки 1282–1360

```
1307 Объявляет — const uint ReadIndex = ( QueueReadOffset + GroupThreadIndex ) & 63;
1309 Объявляет — const uint PackedSourceLaneAndPixelPos = GroupSourceLaneAndPixelPos[ ReadIndex ];
1310 Объявляет — const uint SourceLane = PackedSourceLaneAndPixelPos & 31u;
1312 Объявляет — const int2 PixelPos = int2( BitFieldExtractU32( PackedSourceLaneAndPixelPos, 14, 5 ), BitFieldExtractU32( PackedSourceLaneAndPixelPos, 13, 19 ) );
1315 Объявляет — const float3 SourceRayOrigin = WaveReadLaneAt( RayOrigin, SourceLane );
1316 Объявляет — const uint2 SourceReverseBrickBits = WaveReadLaneAt( ReverseBrickBits, SourceLane );
1317 Объявляет — const uint SourceBrickMax_VertIndex = WaveReadLaneAt( BrickMax_VertIndex, SourceLane );
1319 Объявляет — const float3 SourceHalfBrickMax = float3( BitFieldExtractU32( SourceBrickMax_VertIndex, 8, 0 ), BitFieldExtractU32( SourceBrickMax_VertIndex, 8, 8 ), BitFieldExtractU32( SourceBrickMax_VertIndex, 8, 16 ) ) * 0.5f;
1323 Объявляет — const uint SourceVertIndex = SourceBrickMax_VertIndex >> 24;
1324 Объявляет — const uint SourcePixelValue = PackVisPixelX(VisibleIndex, SourceVertIndex);
1326 Объявляет — FRay Ray;
1327 Вложенное определение — BRANCH
1337 Операция — else { Ray.Origin = SourceRayOrigin
1341 Объявляет — const float3 SourceRayDirection = WaveReadLaneAt( RayDirection, SourceLane );
1342 Объявляет — const float3 SourceRayDirection_dx = WaveReadLaneAt( RayDirection_dx, SourceLane );
1343 Объявляет — const float3 SourceRayDirection_dy = WaveReadLaneAt( RayDirection_dy, SourceLane );
1345 Записывает в Ray.Direction значение SourceRayDirection + SourceRayDirection_dx * PixelPos.x + SourceRayDirection_dy * PixelPos.y
```

<a id="sym-925432"></a>

## OcclusionTestPixel

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 1362 · function

```
bool OcclusionTestPixel(FRaster Raster,int2 PixelPos,float Depth)
```

AST · строки 1362–1382

```
1364 Объявляет — FVisBufferPixel Pixel = CreateVisBufferPixel( PixelPos, 0, Depth );
1366 Объявляет — bool bActive = true;
1367 Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET
1368   Записывает в Pixel.PhysicalPosition.xy значение Pixel.Position
1369   Записывает в Pixel.PhysicalPosition.z значение Raster.ArrayIndex
1370   Если ( !Raster.bSinglePage )
1372     Объявляет — FCachedPageTable PageTranslation;
1373     Если ( !PageTranslation( Pixel ) )
1374       Записывает в bActive значение false
1378 Если ( bActive )
1379   Записывает в bActive значение Pixel.EarlyDepthTest()
1381 Возвращает bActive
```

<a id="sym-925433"></a>

## ApproximateScreenBounds

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 1392 · function

```
FBounds ApproximateScreenBounds(float3 LocalCenter,float3 LocalExtent,float4x4 LocalToClip,float4x4 ViewToClip)
```

AST с фрагментами · строки 1392–1477

```
1394 Объявляет — const float4 CenterClip = mul(float4(LocalCenter, 1.0), LocalToClip);
1396 Объявляет — FBounds ScreenBounds;
1398 Вложенное определение — BRANCH
1408 Операция — else { const float3 CenterScreen = CenterClip.xyz / CenterClip.w
1412 Ветка препроцессора — #if CONSTANT_DIR_RECT
1414   Объявляет — const float2 RayShear = CenterScreen.xy;
1415   Объявляет — const float2 ExtentClipXY = abs( LocalExtent.x * ( LocalToClip[0].xy - LocalToClip[0].w * RayShear ) ) + abs( LocalExtent.y * ( LocalToClip[1].xy - LocalToClip[1].w * RayShear ) ) + abs( LocalExtent.z * ( LocalToClip[2].xy - LocalToClip[2].w * RayShear ) );
1420   Объявляет — const float ExtentClipW = LocalExtent.x * LocalToClip[0].w + LocalExtent.y * LocalToClip[1].w + LocalExtent.z * LocalToClip[2].w;
1425   Объявляет — const float MinW = CenterClip.w - ExtentClipW;
1426   Объявляет — const float MaxW = CenterClip.w + ExtentClipW;
1429   Объявляет — const float2 Center = CenterClip.xy + ( MinW - CenterClip.w ) * RayShear;
1430   Записывает в ScreenBounds.Min.xy значение ( Center - ExtentClipXY ) / MinW
1431   Записывает в ScreenBounds.Max.xy значение ( Center + ExtentClipXY ) / MinW
1433   Объявляет — const float MinZ = ViewToClip[2][2] + ViewToClip[3][2] / MaxW;
1434   Объявляет — const float MaxZ = ViewToClip[2][2] + ViewToClip[3][2] / MinW;
1436   Записывает в ScreenBounds.Min.z значение MinZ
1437   Записывает в ScreenBounds.Max.z значение MaxZ
1438   Ветка препроцессора — #else
1439     Объявляет — const float4 DeltaX = ( 2.0f * LocalExtent.x ) * LocalToClip[0];
1440     Объявляет — const float4 DeltaY = ( 2.0f * LocalExtent.y ) * LocalToClip[1];
1441     Объявляет — const float4 DeltaZ = ( 2.0f * LocalExtent.z ) * LocalToClip[2];
1443     Объявляет — float MinW = +INFINITE_FLOAT;
1444     Объявляет — float MaxW = -INFINITE_FLOAT;
1446     Записывает в ScreenBounds.Min.xy значение +INFINITE_FLOAT
1447     Записывает в ScreenBounds.Max.xy значение -INFINITE_FLOAT
1449     Операция — #define EVAL_X01( _PointClip ) \ { \ const float4 Clip0 = ( _PointClip ); \ const float4 Clip1 = ( _PointClip ) + DeltaX; \ const float2 Screen0 = Clip0.xy / Clip0.w; \ const float2 Screen1 = Clip1.xy / Clip1.w; \ MinW = min3( MinW, Clip0.w, Clip1.w ); \ MaxW = max3( MaxW, Clip0.w, Clip1.w ); \ ScreenBounds.Min.xy = min3( ScreenBounds.Min.xy, Screen0, Screen1 ); \ ScreenBounds.Max.xy = max3( ScreenBounds.Max.xy, Screen0, Screen1 ); \ }
1461     Объявляет — const float4 Clip000 = CenterClip - 0.5f * ( DeltaX + DeltaY + DeltaZ );
1462     Вызывает EVAL_X01( Clip000 )
1463     Вызывает EVAL_X01( Clip000 + DeltaY )
1464     Вызывает EVAL_X01( Clip000 + DeltaZ )
1465     Вызывает EVAL_X01( Clip000 + DeltaY + DeltaZ )
1467     Объявляет — const float MinZ = MaxW * ViewToClip[2][2] + ViewToClip[3][2];
1468     Объявляет — const float MaxZ = MinW * ViewToClip[2][2] + ViewToClip[3][2];
1470     Записывает в ScreenBounds.Min.z значение MinZ / MaxW
1471     Записывает в ScreenBounds.Max.z значение MaxZ / MinW
1473     Операция — #undef EVAL_X01
```

<a id="sym-925434"></a>

## ClusterTraceBricks

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 1480 · function

```
void ClusterTraceBricks(uint VisibleIndex,uint GroupThreadIndex,FNaniteView NaniteView,FVisibleCluster VisibleCluster,FInstanceSceneData InstanceData,FCluster Cluster,FRaster Raster,FInstanceDynamicData InstanceDynamicData)
```

AST с фрагментами · строки 1480–1781

```
1482 Объявляет — float4 SvPositionStart = float4( 0.5, 0.5, 0, 1 );
1483 Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET
1484   Обновляет SvPositionStart.xy операцией -= с Raster.vTranslation.xy
1487 Объявляет — const float RcpVoxelSize = rcp( Cluster.LODError );
1490 Объявляет — FRay RayBase = GetLocalRay<bOrtho>( NaniteView, InstanceData, SvPositionStart );
1492 Объявляет — float3 RayDirection_dx, RayDirection_dy;
1493 Объявляет — float3 RayOrigin_dx, RayOrigin_dy;
1496 Объявляет — float3 Ray_dx = DFMultiplyVector( NaniteView.SVPositionToTranslatedWorld[0].xyz, InstanceData.WorldToLocal ) * RcpVoxelSize;
1497 Объявляет — float3 Ray_dy = DFMultiplyVector( NaniteView.SVPositionToTranslatedWorld[1].xyz, InstanceData.WorldToLocal ) * RcpVoxelSize;
1499 Вложенное определение — BRANCH
1507 Операция — else { RayOrigin_dx = 0
1510 Записывает в RayOrigin_dy значение 0
1511 Записывает в RayDirection_dx значение Ray_dx
1512 Записывает в RayDirection_dy значение Ray_dy
```

<a id="sym-925435"></a>

## ClusterTraceBricks

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 1783 · function

```
void ClusterTraceBricks(uint GroupID,uint GroupThreadIndex)
```

AST с фрагментами · строки 1783–1834

```
1785 Объявляет — const FClusterRef ClusterRef = FetchClusterRef<false>(GroupID);
1787 Ветка препроцессора — #if NANITE_BINDLESS
1788   Вызывает SetBindlessMaterial(WaveReadLaneFirst(RasterBinMeta[ClusterRef.RasterBin].MaterialCBIndexCS))
1791 Объявляет — FVisibleCluster VisibleCluster = GetVisibleCluster( ClusterRef.VisibleIndex, VIRTUAL_TEXTURE_TARGET );
1792 Объявляет — FInstanceSceneData InstanceData = GetInstanceSceneDataUnchecked( VisibleCluster.InstanceId );
1793 Объявляет — FNaniteView NaniteView = GetNaniteView( VisibleCluster.ViewId );
1794 Объявляет — FCluster Cluster = GetCluster( VisibleCluster.PageIndex, VisibleCluster.ClusterIndex, NANITE_CLUSTER_TYPE_VOXELS );
1795 Объявляет — FRaster Raster = CreateRaster( NaniteView, VisibleCluster );
1797 Ветка препроцессора — #if !USE_SKINNING
1798   Вложенное определение — BRANCH
1809 Объявляет — FInstanceDynamicData InstanceDynamicData = CalculateInstanceDynamicData( NaniteView, InstanceData );
1810 Объявляет — const bool bOrtho = IsOrthoProjection( NaniteView.ViewToClip );
1812 Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET && NANITE_LATE_VSM_PAGE_TRANSLATION
1813   Объявляет — BRANCH if( !Raster.bSinglePage )
1816   Объявляет — UNROLL for( uint Offset = 0;
1817   Операция — Offset < NANITE_VSM_PAGE_TABLE_CACHE_DIM * NANITE_VSM_PAGE_TABLE_CACHE_DIM
1817   Фрагмент с неоднозначным синтаксисом — Offset += THREADGROUP_SIZE )
1819   Вызывает FetchAndCachePageTableEntry( NaniteView, VisibleCluster.vPage, VisibleCluster.vPageEnd, Offset + GroupThreadIndex )
1821   Вызывает GroupMemoryBarrierWithGroupSync()
1825 Вложенное определение — BRANCH
1830 Операция — else { ClusterTraceBricks<false>( ClusterRef.VisibleIndex, GroupThreadIndex, NaniteView, VisibleCluster, InstanceData, Cluster, Raster, InstanceDynamicData ); }
```

<a id="sym-925436"></a>

## CurveDDACreateContext

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 1847 · function

```
FCurveDDA CurveDDACreateContext(float2 RayStart,float2 RayDir)
```

AST · строки 1847–1858

```
1849 Объявляет — const float2 RayDirRcp = 1.0f / RayDir;
1851 Объявляет — FCurveDDA Context;
1852 Записывает в Context.Coord значение floor(RayStart)
1853 Записывает в Context.DeltaDist значение abs(RayDirRcp)
1854 Записывает в Context.Step значение sign(RayDir)
1855 Записывает в Context.SideDist значение (Context.Coord - RayStart + max(Context.Step, 0.0f)) * RayDirRcp
1857 Возвращает Context
```

<a id="sym-925437"></a>

## CurveDDAAdvance

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 1860 · function

```
void CurveDDAAdvance(inout FCurveDDA Context)
```

AST · строки 1860–1872

```
1862 Если (Context.SideDist.x < Context.SideDist.y)
1864   Обновляет Context.SideDist.x операцией += с Context.DeltaDist.x
1865   Обновляет Context.Coord.x операцией += с Context.Step.x
1867 Иначе
1869   Обновляет Context.SideDist.y операцией += с Context.DeltaDist.y
1870   Обновляет Context.Coord.y операцией += с Context.Step.y
```

<a id="sym-925438"></a>

## InterpolateCubicBezier

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 1874 · function

```
float4 InterpolateCubicBezier(float4 P0,float4 P1,float4 P2,float4 P3,float Alpha)
```

AST · строки 1874–1884

```
1876 Объявляет — const float a = Alpha;
1877 Объявляет — const float a2 = a * a;
1878 Объявляет — const float a3 = a * a2;
1880 Объявляет — const float b = (1-Alpha);
1881 Объявляет — const float b2 = (b * b);
1882 Объявляет — const float b3 = (b * b2);
1883 Возвращает b3*P0 + (3*b2*a)*P1 + (3*b*a2)*P2 + a3*P3
```

<a id="sym-925439"></a>

## RasterizeSegmentImmediate

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 1890 · function

```
void RasterizeSegmentImmediate(FRaster Raster,int4 ViewRect,float4 Pos0,float4 Pos1,uint SourcePixelValue,float2 vTranslation,uint FrameIndex)
```

AST · строки 1890–1947

```
1898 Объявляет — uint2 Out = 0;
1899 Объявляет — FCurveDDA DDAContext = CurveDDACreateContext(Pos0.xy, normalize(Pos1.xy - Pos0.xy));
1900 Объявляет — const int2 StartCoord = (int2)floor(Pos0.xy);
1901 Объявляет — const int2 EndCoord = (int2)floor(Pos1.xy);
1903 Объявляет — const int2 Extent = abs(EndCoord - StartCoord);
1904 Объявляет — const int MaxStep = max(Extent.x, Extent.y);
1906 Цикл — for (int DDAIt = 0; DDAIt < 256; ++DDAIt)
1908   Объявляет — const int2 TileCoord = (int2)floor(DDAContext.Coord);
1909   Если (all(TileCoord >= ViewRect.xy) && all(TileCoord < ViewRect.zw))
1911     Объявляет — const uint2 PixelPos = TileCoord;
1912     Объявляет — const float S = DDAIt / float(MaxStep);
1914     Объявляет — FVisBufferPixel Pixel = CreateVisBufferPixel( PixelPos + vTranslation, SourcePixelValue, lerp(Pos0.z, Pos1.z, S));
1915     Объявляет — bool bWrite = true;
1916     Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET
1917       Записывает в Pixel.PhysicalPosition.xy значение Pixel.Position
1918       Записывает в Pixel.PhysicalPosition.z значение Raster.ArrayIndex
1919       Если (!Raster.bSinglePage)
1921         Объявляет — FCachedPageTable PageTranslation;
1922         Записывает в bWrite значение PageTranslation(Pixel)
1926     Ветка препроцессора — #if NANITE_CURVES_DITHERING && NANITE_MATERIAL_INCLUDES
1927       Объявляет — const float Coverage = saturate(lerp(Pos0.w, Pos1.w, S));
1928       Записывает в bWrite значение bWrite && GetDitheredCoverage(PixelPos, FrameIndex, Coverage) > 0
1931     Если (bWrite)
1933       Ветка препроцессора — #if VISUALIZE
1934         Записывает в Pixel.VisualizeValues значение GetVisualizeValues()
1936       Вызывает Pixel.WriteOverdraw()
1937       Вызывает Pixel.Write()
1941   Если (all(TileCoord == EndCoord))
1943     Выходит из ближайшего цикла или switch — break;
1945   Вызывает CurveDDAAdvance(DDAContext)
```

<a id="sym-925440"></a>

## DrawTangentBasis

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 1950 · function

```
void DrawTangentBasis(inout FShaderPrintContext Ctx,FInstanceDynamicData InstanceDynamicData,FCluster Cluster,FNaniteLocalVertex P0,float3 TWS_P0,float3 TWS_P1)
```

AST · строки 1950–1972

```
1952 Если (Cluster.bHasTangents)
1954   Объявляет — const float3 TWS_TX = mul(float4(P0.RawAttributeData.TangentXAndSign.xyz, 0.0f), InstanceDynamicData.LocalToTranslatedWorld).xyz;
1955   Объявляет — const float3 TWS_TZ = mul(float4(P0.RawAttributeData.TangentZ, 0.0f), InstanceDynamicData.LocalToTranslatedWorld).xyz;
1956   Объявляет — const float3 TWS_TY = cross(TWS_TX, TWS_TZ);
1957   Вызывает AddLineTWS(Ctx, TWS_P0, TWS_P0 + TWS_TX, ColorRed)
1958   Вызывает AddLineTWS(Ctx, TWS_P0, TWS_P0 + TWS_TY, ColorGreen)
1959   Вызывает AddLineTWS(Ctx, TWS_P0, TWS_P0 + TWS_TZ, ColorBlue)
1961 Иначе
1963   Объявляет — const float3 T = normalize(TWS_P1 - TWS_P0);
1964   Объявляет — const float3x3 TangentBasis = GetTangentBasis(T);
1965   Объявляет — const float3 TWS_TX = TangentBasis[0];
1966   Объявляет — const float3 TWS_TY = TangentBasis[1];
1967   Объявляет — const float3 TWS_TZ = TangentBasis[2];
1968   Вызывает AddLineTWS(Ctx, TWS_P0, TWS_P0 + TWS_TX, ColorRed)
1969   Вызывает AddLineTWS(Ctx, TWS_P0, TWS_P0 + TWS_TY, ColorGreen)
1970   Вызывает AddLineTWS(Ctx, TWS_P0, TWS_P0 + TWS_TZ, ColorBlue)
```

<a id="sym-925441"></a>

## TransformToScreen

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 1975 · function

```
float2 TransformToScreen(float4 ClipPos,uint2 InViewSize)
```

AST · строки 1975–1980

```
1977 Объявляет — const float2 NSS_P0 = (ClipPos.xy / ClipPos.w) * float2(0.5f,-0.5f) + float2(0.5f,0.5f);
1978 Объявляет — const float2 SS_P0 = NSS_P0.xy * InViewSize;
1979 Возвращает SS_P0
```

<a id="sym-925442"></a>

## PointToLineDistanceInPixels

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 1982 · function

```
float PointToLineDistanceInPixels(float2 P0,float2 L0,float2 Ps)
```

AST · строки 1982–1989

```
1984 Объявляет — float2 Ls = Ps - P0;
1985 Объявляет — float2 PsProj = dot(L0, Ls) * L0 + P0;
1986 Объявляет — float2 LsPerp = Ps - PsProj;
1987 Объявляет — float Dist2 = dot(LsPerp, LsPerp);
1988 Возвращает sqrt(Dist2)
```

<a id="sym-925443"></a>

## ComputeNumSegments

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 1991 · function

```
uint ComputeNumSegments(float MaxDistanceInPixels)
```

AST · строки 1991–1996

```
1993 Объявляет — const float D = 0.5f * log2(MaxDistanceInPixels / CurveSubdivisionThreshold);
1994 Объявляет — const uint NumSegments = 1u << uint(ceil(D));
1995 Возвращает clamp(NumSegments, 0, CurveSubdivisionMaxSegments)
```

<a id="sym-925444"></a>

## GetClusterMinMaxRect

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 1998 · function

```
uint4 GetClusterMinMaxRect(FCluster Cluster,FInstanceDynamicData InstanceDynamicData,FNaniteView NaniteView)
```

AST · строки 1998–2010

```
2000 Объявляет — const bool bIsOrtho = IsOrthoProjection( NaniteView.ViewToClip );
2001 Объявляет — const bool bNearClip = (NaniteView.Flags & NANITE_VIEW_FLAG_NEAR_CLIP) != 0u;
2002 Объявляет — const FFrustumCullData FrustumCull = BoxCullFrustum( Cluster.BoxBoundsCenter, Cluster.BoxBoundsExtent, InstanceDynamicData.LocalToTranslatedWorld, NaniteView.TranslatedWorldToClip, NaniteView.ViewToClip, bIsOrtho, bNearClip, true /*bSkipCullFrustum*/ );
2004 Объявляет — const float2 fMinRect = clamp(FrustumCull.RectMin.xy * float2(0.5f,-0.5f) + 0.5f, 0.f, 1.f);
2005 Объявляет — const float2 fMaxRect = clamp(FrustumCull.RectMax.xy * float2(0.5f,-0.5f) + 0.5f, 0.f, 1.f);
2007 Объявляет — const uint2 MinRect = floor(float2(fMinRect.x, fMaxRect.y) * float2(NumTilesX, NumTilesY));
2008 Объявляет — const uint2 MaxRect = ceil (float2(fMaxRect.x, fMinRect.y) * float2(NumTilesX, NumTilesY));
2009 Возвращает uint4(MinRect, MaxRect)
```

<a id="sym-925445"></a>

## RasterClusterBound

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 2012 · function

```
void RasterClusterBound(FCluster Cluster,FRaster Raster,uint2 MinRect,uint2 MaxRect,uint GroupThreadIndex,uint ThreadGroupSize)
```

AST · строки 2012–2027

```
2014 Объявляет — const uint2 RectExtent = uint2(MaxRect.x - MinRect.x, MaxRect.y - MinRect.y);
2015 Объявляет — const uint NumTiles = RectExtent.x * RectExtent.y;
2016 Объявляет — const uint LoopCount = DivideAndRoundUp(NumTiles, ThreadGroupSize);
2017 Цикл — for (uint LoopIt = 0; LoopIt < LoopCount; ++LoopIt)
2019   Объявляет — const uint TileIt = GroupThreadIndex + LoopIt * ThreadGroupSize;
2020   Объявляет — const uint2 TileCoord = MinRect + uint2(TileIt % RectExtent.x, TileIt / RectExtent.x);
2021   Если (TileIt < NumTiles)
2023     Объявляет — const uint TileIndex = ComputeTileIndex(Raster, TileCoord.y, TileCoord.x);
2024     Вызывает InterlockedAdd(RWTileCount[TileIndex], Cluster.NumCurves)
```

<a id="sym-925446"></a>

## BuildSegmentTrianglePoints

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 2031 · function

```
void BuildSegmentTrianglePoints(FRaster Raster,FNaniteView NaniteView,float3 PointTWS,float3 TangentTWS,float WorldRadius,inout float4 OutPointClip_Left,inout float4 OutPointClip_Right)
```

AST · строки 2031–2049

```
2040 Объявляет — const float3 RightTranslatedWorld = normalize(cross(TangentTWS, -NaniteView.ViewForward));
2041 Объявляет — const float3 PointTWS_0 = PointTWS + RightTranslatedWorld * WorldRadius;
2042 Объявляет — const float3 PointTWS_1 = PointTWS - RightTranslatedWorld * WorldRadius;
2044 Записывает в OutPointClip_Left значение mul( float4( PointTWS_0, 1 ), NaniteView.TranslatedWorldToClip )
2045 Записывает в OutPointClip_Right значение mul( float4( PointTWS_1, 1 ), NaniteView.TranslatedWorldToClip )
2047 Записывает в OutPointClip_Left значение CalculateSubpixelCoordinates(Raster, OutPointClip_Left)
2048 Записывает в OutPointClip_Right значение CalculateSubpixelCoordinates(Raster, OutPointClip_Right)
```

<a id="sym-925447"></a>

## RasterSegmentTriangle

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 2051 · function

```
void RasterSegmentTriangle(FRaster Raster,FMaterialShader MaterialShader,uint SourcePixelValue,float3 P0,float3 P1,float3 P2)
```

AST с фрагментами · строки 2051–2091

```
2057 Объявляет — float4 Verts[3];
2058 Записывает в Verts[0] значение float4(P0,1)
2059 Записывает в Verts[1] значение float4(P1,1)
2060 Записывает в Verts[2] значение float4(P2,1)
2062 Объявляет — FRasterTri Tri = SetupTriangle< NANITE_SUBPIXEL_SAMPLES, !NANITE_TWO_SIDED >( Raster.ScissorRect, Verts );
2064 Если ( Tri.bIsValid )
2066   Объявляет — const uint2 VisualizeValues = GetVisualizeValues();
2068   Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET && NANITE_LATE_VSM_PAGE_TRANSLATION
2069     Если (!Raster.bSinglePage)
2072       Объявляет — TNaniteWritePixel< FMaterialShader, FCachedPageTable > NaniteWritePixel;
2073       Записывает в NaniteWritePixel.Raster значение Raster
2074       Записывает в NaniteWritePixel.Shader значение MaterialShader
2075       Записывает в NaniteWritePixel.PixelValue значение SourcePixelValue
2076       Записывает в NaniteWritePixel.VisualizeValues значение VisualizeValues
2077       Вызывает RasterizeTri_Adaptive( Tri, NaniteWritePixel )
2079     Фрагмент с неоднозначным синтаксисом — else
2083   Объявляет — TNaniteWritePixel< FMaterialShader > NaniteWritePixel;
2084   Записывает в NaniteWritePixel.Raster значение Raster
2085   Записывает в NaniteWritePixel.Shader значение MaterialShader
2086   Записывает в NaniteWritePixel.PixelValue значение SourcePixelValue
2087   Записывает в NaniteWritePixel.VisualizeValues значение VisualizeValues
2088   Вызывает RasterizeTri_Adaptive( Tri, NaniteWritePixel )
```

<a id="sym-925448"></a>

## ComputeClusterLODTransition

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 2097 · function

```
float ComputeClusterLODTransition(FNaniteView NaniteView,FInstanceSceneData InstanceData,FInstanceDynamicData DynamicData,FCluster Cluster)
```

AST · строки 2097–2113

```
2103 Объявляет — const FNodeCullingBounds Bounds = InitNodeCullingBounds(InstanceData, Cluster);
2104 Объявляет — FNodeCullingBounds ParentBounds = Bounds;
2105 Записывает в ParentBounds.Sphere.w значение Cluster.ParentSphereBoundRadius
2107 Объявляет — float2 ParentProjectedEdgeScale = GetProjectedEdgeScales( NaniteView, InstanceData, DynamicData, ParentBounds.Sphere ).x;
2108 Объявляет — float UniformScale = Bounds.MeshMinDeformScale * min3( InstanceData.NonUniformScale.x, InstanceData.NonUniformScale.y, InstanceData.NonUniformScale.z );
2109 Объявляет — float ParentThreshold = NaniteView.LODScale * UniformScale * Cluster.ParentLODError;
2110 Объявляет — float Threshold = NaniteView.LODScale * UniformScale * Cluster.LODError;
2112 Возвращает 1.f - saturate((ParentProjectedEdgeScale.x - Threshold) / max(ParentThreshold - Threshold, 1.e-4f))
```

<a id="sym-925449"></a>

## WaveReadAdjacentLane

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 2131 · function

```
FTransformedCurvePoint WaveReadAdjacentLane(FTransformedCurvePoint In)
```

AST · строки 2131–2160

```
2133 Объявляет — FTransformedCurvePoint Out;
2134 Ветка препроцессора — #if NANITE_MATERIAL_INCLUDES && USE_SEGMENT_TRIANGLE
2137   Ветка препроцессора — #if COMPILER_SUPPORTS_WAVE_READCROSSLANE
2138     Записывает в Out.ClipPointLeft значение WaveReadCrossLane(In.ClipPointLeft, WaveGetLaneIndex()+1)
2139     Записывает в Out.ClipPointRight значение WaveReadCrossLane(In.ClipPointRight, WaveGetLaneIndex()+1)
2140     Ветка препроцессора — #else
2141       Записывает в Out.ClipPointLeft значение WaveReadLaneAt(In.ClipPointLeft, WaveGetLaneIndex()+1)
2142       Записывает в Out.ClipPointRight значение WaveReadLaneAt(In.ClipPointRight, WaveGetLaneIndex()+1)
2145   Ветка препроцессора — #else
2148     Ветка препроцессора — #if COMPILER_SUPPORTS_WAVE_READCROSSLANE
2149       Записывает в Out.WorldRadius значение WaveReadCrossLane(In.WorldRadius, WaveGetLaneIndex()+1)
2150       Записывает в Out.RadiusInPixel значение WaveReadCrossLane(In.RadiusInPixel, WaveGetLaneIndex()+1)
2151       Записывает в Out.ClipPoint значение WaveReadCrossLane(In.ClipPoint, WaveGetLaneIndex()+1)
2152       Ветка препроцессора — #else
2153         Записывает в Out.WorldRadius значение WaveReadLaneAt(In.WorldRadius, WaveGetLaneIndex()+1)
2154         Записывает в Out.RadiusInPixel значение WaveReadLaneAt(In.RadiusInPixel, WaveGetLaneIndex()+1)
2155         Записывает в Out.ClipPoint значение WaveReadLaneAt(In.ClipPoint, WaveGetLaneIndex()+1)
2159 Возвращает Out
```

<a id="sym-925450"></a>

## RasterizeClusterCurves

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 2163 · function

```
void RasterizeClusterCurves(uint GroupID,uint GroupThreadIndex,uint ThreadGroupSize,FSegmentOp SegmentOp,bool bComputeClusterMinMaxZ=false)
```

AST с фрагментами · строки 2163–2398

```
2165 Объявляет — const FClusterRef ClusterRef = FetchClusterRef<false>(GroupID);
2167 Объявляет — FVisibleCluster VisibleCluster = GetVisibleCluster( ClusterRef.VisibleIndex, VIRTUAL_TEXTURE_TARGET );
2168 Объявляет — FInstanceSceneData InstanceData = GetInstanceSceneDataUnchecked( VisibleCluster.InstanceId );
2169 Объявляет — FNaniteView NaniteView = GetNaniteView( VisibleCluster.ViewId );
2170 Ветка препроцессора — #if NANITE_VERTEX_PROGRAMMABLE || NANITE_PIXEL_PROGRAMMABLE
2171   Записывает в ResolvedView значение ResolveView(NaniteView)
2173 Объявляет — FCluster Cluster = GetCluster( VisibleCluster.PageIndex, VisibleCluster.ClusterIndex, NANITE_CLUSTER_TYPE_CURVES );
2174 Объявляет — FRaster Raster = CreateRaster( NaniteView, VisibleCluster );
2175 Объявляет — FInstanceDynamicData InstanceDynamicData = CalculateInstanceDynamicData( NaniteView, InstanceData );
2177 Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET && NANITE_LATE_VSM_PAGE_TRANSLATION
2178   Если (!Raster.bSinglePage)
2180     Объявляет — UNROLL for (uint Offset = 0;
2181     Операция — Offset < NANITE_VSM_PAGE_TABLE_CACHE_DIM * NANITE_VSM_PAGE_TABLE_CACHE_DIM
2181     Фрагмент с неоднозначным синтаксисом — Offset += ThreadGroupSize)
2183     Вызывает FetchAndCachePageTableEntry(NaniteView, VisibleCluster.vPage, VisibleCluster.vPageEnd, Offset + GroupThreadIndex)
2185     Вызывает GroupMemoryBarrierWithGroupSync()
2189 Ветка препроцессора — #if ALWAYS_EVALUATE_WORLD_POSITION_OFFSET
2190   Объявляет — const bool bEvaluateWPO = true;
2191   Ветка препроцессора — #else
2192     Объявляет — const bool bEvaluateWPO = (VisibleCluster.Flags & NANITE_CULLING_FLAG_ENABLE_WPO) != 0;
2195 Ветка препроцессора — #if NANITE_CURVES_DEBUG_DRAW
2196   Объявляет — FShaderPrintContext Ctx = InitShaderPrintContext(true, uint2(50, 50));
2199 Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET
2200   Объявляет — const uint4 ViewRect = uint4(VisibleCluster.vPage * VSM_PAGE_SIZE, VisibleCluster.vPageEnd * VSM_PAGE_SIZE + VSM_PAGE_SIZE);
2201   Ветка препроцессора — #else
2202     Объявляет — const uint4 ViewRect = uint4(0, 0, NaniteView.ViewSizeAndInvSize.xy);
2205 Объявляет — const uint NumPointPerCurve = Cluster.NumVerts / Cluster.NumCurves;
2206 Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveData(InstanceData.PrimitiveId);
2207 Объявляет — const FInstanceViewData InstanceViewData = GetInstanceViewData(InstanceData.InstanceId, NaniteView.SceneRendererPrimaryViewId);
2209 Ветка препроцессора — #if NANITE_MATERIAL_INCLUDES
2210   Объявляет — FMaterialShader MaterialShader;
2211   Записывает в MaterialShader.PrimitiveData значение PrimitiveData
2212   Записывает в MaterialShader.InstanceData значение InstanceData
2213   Записывает в MaterialShader.InstanceDynamicData значение InstanceDynamicData
2214   Записывает в MaterialShader.NaniteView значение NaniteView
2215   Записывает в MaterialShader.Cluster значение Cluster
2216   Записывает в MaterialShader.VisibleCluster значение VisibleCluster
2217   Записывает в MaterialShader.VertTransforms значение CalculateNaniteVertexTransforms( InstanceData, InstanceDynamicData, NaniteView )
2218   Объявляет — const float4x4 VertTransforms_TranslatedWorldToClip = MaterialShader.VertTransforms.TranslatedWorldToClip;
2219   Объявляет — const float3x3 VertTransforms_LocalToWorldNoScale = MaterialShader.VertTransforms.LocalToWorldNoScale;
2220   Ветка препроцессора — #else
2221     Объявляет — const float4x4 VertTransforms_TranslatedWorldToClip = NaniteView.TranslatedWorldToClip;
2222     Объявляет — const float4x4 VertTransforms_LocalToWorldNoScale = InstanceDynamicData.LocalToTranslatedWorld;
2227 Если (bComputeClusterMinMaxZ)
2229   Объявляет — const float InstanceUniformScale = min3( InstanceData.NonUniformScale.x, InstanceData.NonUniformScale.y, InstanceData.NonUniformScale.z );
2230   Объявляет — const float3 SphereBoundsCenterTranslatedWorld = mul(float4(Cluster.LODBounds.xyz, 1.0f), InstanceDynamicData.LocalToTranslatedWorld).xyz;
2231   Объявляет — const float SphereBoundScaledRadius = Cluster.LODBounds.w * InstanceUniformScale;
2233   Объявляет — const float3 SphereBoundsCenterView = mul(float4(SphereBoundsCenterTranslatedWorld, 1.f), NaniteView.TranslatedWorldToView).xyz;
2234   Объявляет — const float4 SphereBoundsNearClip = mul(float4(SphereBoundsCenterView - SphereBoundScaledRadius, 1.f), NaniteView.ViewToClip);
2235   Объявляет — const float4 SphereBoundsFarClip = mul(float4(SphereBoundsCenterView + SphereBoundScaledRadius, 1.f), NaniteView.ViewToClip);
2238   Вызывает InterlockedMin(RWTileMinMaxZ[0], asuint(SphereBoundsFarClip.z/SphereBoundsFarClip.w))
2239   Вызывает InterlockedMax(RWTileMinMaxZ[1], asuint(SphereBoundsNearClip.z/SphereBoundsNearClip.w))
2243 Ветка препроцессора — #if defined(CurveTileCount) && USE_CLUSTER_BOUNDS
2245   Объявляет — const uint4 ClusterMinMaxRect = GetClusterMinMaxRect(Cluster, InstanceDynamicData, NaniteView);
2247   Объявляет — const uint ClusterNumSegments = Cluster.NumVerts - Cluster.NumCurves;
2248   Объявляет — const uint2 ClusterRectExtent = ClusterMinMaxRect.zw - ClusterMinMaxRect.xy;
2249   Объявляет — const uint ClusterNumTiles = ClusterRectExtent.x * ClusterRectExtent.y;
2254   Объявляет — const bool bUseClusterBound = ClusterNumSegments > ClusterNumTiles || Cluster.NumCurves * max(ClusterRectExtent.x, ClusterRectExtent.y) > ClusterNumTiles;
2255   Если (bUseClusterBound)
2257     Вызывает RasterClusterBound(Cluster, Raster, ClusterMinMaxRect.xy, ClusterMinMaxRect.zw, GroupThreadIndex, ThreadGroupSize)
2258     Завершает вызов без значения
2265 Объявляет — const float TransitionFactor = ComputeClusterLODTransition(NaniteView, InstanceData, InstanceDynamicData, Cluster);
2266 Объявляет — const uint AdaptiveCurveCount = uint(TransitionFactor * (Cluster.NumCurves - Cluster.CurveFadingIndex));
2267 Объявляет — const uint VisibleCurveCount = Cluster.CurveFadingIndex + AdaptiveCurveCount;
2269 Объявляет — const uint NumPoints = Cluster.NumCurves * NumPointPerCurve;
2270 Объявляет — const uint LoopCount = DivideAndRoundUp(NumPoints, ThreadGroupSize);
2271 Цикл — for (uint LoopIt = 0; LoopIt < LoopCount; ++LoopIt)
2273   Объявляет — const uint PointIt = GroupThreadIndex + LoopIt * ThreadGroupSize;
2274   Объявляет — const uint CurveIt = PointIt / NumPointPerCurve;
2277   Объявляет — const bool bCull = CurveIt >= VisibleCurveCount;
2278   Если (bCull)
2280     Переходит к следующей итерации — continue;
2283   Объявляет — FTransformedCurvePoint TransformedCurvePoint0 = (FTransformedCurvePoint)0;
2287   Объявляет — const uint PointIndex0 = PointIt;
2288   Если (PointIt < NumPoints)
2290     Ветка препроцессора — #if NANITE_MATERIAL_INCLUDES
2291       Объявляет — const FNaniteTransformedVert Point0 = FetchTransformedNaniteVertex(PrimitiveData, InstanceData, GetInstanceViewData(InstanceData.InstanceId, NaniteView.SceneRendererPrimaryViewId), MaterialShader.VertTransforms, Cluster, VisibleCluster, PointIndex0, bEvaluateWPO );
2292       Объявляет — const float3 Point0_PointWorld = Point0.PointWorld;
2293       Объявляет — const float3 N0 = mul(Point0.TangentBasis.TangentZ, VertTransforms_LocalToWorldNoScale).xyz;
2294       Объявляет — float Radius0_World = Point0.CurveRadius * InstanceData.NonUniformScale.w;
2295       Ветка препроцессора — #else
2297         Объявляет — const FNanitePostDeformVertex PostDeformVertex0 = FetchAndDeformLocalNaniteVertex(PrimitiveData, InstanceData, InstanceViewData, Cluster, VisibleCluster, PointIndex0, 1 /*NANITE_NUM_TEXCOORDS_TO_DECODE*/);
2298         Объявляет — const float3 Point0_PointWorld = mul(float4(PostDeformVertex0.Position, 1), VertTransforms_LocalToWorldNoScale).xyz;
2299         Объявляет — const float3 N0 = mul(float4(PostDeformVertex0.TangentBasis.TangentZ, 0), VertTransforms_LocalToWorldNoScale).xyz;
2300         Объявляет — float Radius0_World = PostDeformVertex0.CurveRadius * InstanceData.NonUniformScale.w;
2303     Объявляет — const float4 PointClip = mul(float4(Point0_PointWorld, 1), VertTransforms_TranslatedWorldToClip);
2304     Объявляет — const float dXY_dViewPos0 = GetdViewPosdXY(NaniteView, (PointClip.z / PointClip.w), true /*bInv*/);
2305     Объявляет — const float RadiusInPixel0 = Radius0_World * dXY_dViewPos0;
2308     Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET
2309       Объявляет — const float MinWorldRadius0For1px = 0.5f / dXY_dViewPos0;
2310       Записывает в Radius0_World значение max(MinWorldRadius0For1px, Radius0_World)
2313     Ветка препроцессора — #if NANITE_MATERIAL_INCLUDES && USE_SEGMENT_TRIANGLE
2314       Объявляет — float4 Point0Clip_Left = 0;
2315       Объявляет — float4 Point0Clip_Right = 0;
2316       Вызывает BuildSegmentTrianglePoints(Raster, NaniteView, Point0_PointWorld, N0, Radius0_World, Point0Clip_Left, Point0Clip_Right)
2318       Записывает в TransformedCurvePoint0.ClipPointLeft значение Point0Clip_Left.xyz
2319       Записывает в TransformedCurvePoint0.ClipPointRight значение Point0Clip_Right.xyz
2320       Ветка препроцессора — #else
2321         Записывает в TransformedCurvePoint0.WorldRadius значение Radius0_World
2322         Записывает в TransformedCurvePoint0.RadiusInPixel значение RadiusInPixel0
2323         Записывает в TransformedCurvePoint0.ClipPoint значение mul(float4(Point0_PointWorld, 1), VertTransforms_TranslatedWorldToClip)
2332   Объявляет — FTransformedCurvePoint TransformedCurvePoint1 = WaveReadAdjacentLane(TransformedCurvePoint0);
2338   Если (CurveIt < Cluster.NumCurves && (PointIt % NumPointPerCurve) < NumPointPerCurve-1)
2343     Объявляет — float2 vTranslation = 0;
2344     Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET
2345       Записывает в vTranslation значение Raster.vTranslation.xy
2347     Объявляет — const uint SourceVertIndex = min(CurveIt*NumPointPerCurve + PointIt, NANITE_MAX_CLUSTER_TRIANGLES /*127u*/);
2348     Объявляет — const uint SourcePixelValue = PackVisPixelX(ClusterRef.VisibleIndex, SourceVertIndex);
2349     Ветка препроцессора — #if NANITE_MATERIAL_INCLUDES
2350       Ветка препроцессора — #if !USE_SEGMENT_TRIANGLE
2352         Объявляет — const float4 CS_Point0 = TransformedCurvePoint0.ClipPoint;
2353         Объявляет — const float4 CS_Point1 = TransformedCurvePoint1.ClipPoint;
2354         Объявляет — const float2 SS_P0 = TransformToScreen(CS_Point0, NaniteView.ViewSizeAndInvSize.xy);
2355         Объявляет — const float2 SS_P1 = TransformToScreen(CS_Point1, NaniteView.ViewSizeAndInvSize.xy);
2356         Объявляет — const float4 PosData0 = float4(SS_P0, CS_Point0.z / CS_Point0.w, TransformedCurvePoint0.RadiusInPixel);
2357         Объявляет — const float4 PosData1 = float4(SS_P1, CS_Point1.z / CS_Point1.w, TransformedCurvePoint1.RadiusInPixel);
2358         Вызывает RasterizeSegmentImmediate(Raster, ViewRect, PosData0, PosData1, SourcePixelValue, vTranslation, NaniteView.FrameIndex)
2360         Ветка препроцессора — #else
2362           Вызывает RasterSegmentTriangle(Raster, MaterialShader, SourcePixelValue, TransformedCurvePoint0.ClipPointLeft, TransformedCurvePoint0.ClipPointRight, TransformedCurvePoint1.ClipPointLeft)
2363           Вызывает RasterSegmentTriangle(Raster, MaterialShader, SourcePixelValue, TransformedCurvePoint0.ClipPointRight, TransformedCurvePoint1.ClipPointRight, TransformedCurvePoint1.ClipPointLeft)
2366       Ветка препроцессора — #else
2367         Объявляет — float4 Clip_CS_P0 = TransformedCurvePoint0.ClipPoint;
2368         Объявляет — float4 Clip_CS_P1 = TransformedCurvePoint1.ClipPoint;
2369         Объявляет — float4 Clip_Aux_0 = float4(2.0 * TransformedCurvePoint0.WorldRadius, 0.0, 0.0, 0.0);
2370         Объявляет — float4 Clip_Aux_1 = float4(2.0 * TransformedCurvePoint1.WorldRadius, 0.0, 0.0, 0.0);
2371         Если (SegmentClipHomogeneous(Clip_CS_P0, Clip_CS_P1, Clip_Aux_0, Clip_Aux_1))
2373           Объявляет — FCurveSegment Seg;
2374           Записывает в Seg.ID значение SourcePixelValue
2375           Записывает в Seg.PosA значение float3(TransformToScreen(Clip_CS_P0, NaniteView.ViewSizeAndInvSize.xy), Clip_CS_P0.z / Clip_CS_P0.w)
2376           Записывает в Seg.PosB значение float3(TransformToScreen(Clip_CS_P1, NaniteView.ViewSizeAndInvSize.xy), Clip_CS_P1.z / Clip_CS_P1.w)
2377           Записывает в Seg.WidthA значение Clip_Aux_0.x * GetdViewPosdXY(NaniteView, Seg.PosA.z, true /*bInv*/)
2378           Записывает в Seg.WidthB значение Clip_Aux_1.x * GetdViewPosdXY(NaniteView, Seg.PosB.z, true /*bInv*/)
2380           Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET
2381             Обновляет Seg.PosA.xy операцией += с vTranslation
2382             Обновляет Seg.PosB.xy операцией += с vTranslation
2387           Если (any(Seg.PosA != Seg.PosB))
2389             Вызывает SegmentOp(Raster, Seg)
```

<a id="sym-925451"></a>

## FSegmentOpVisibility::operator ()

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 2402 · function

```
void FSegmentOpVisibility::operator ()(FCurveSegment Seg)
```

AST · строки 2402–2405

```
2403 Пустое тело функции.
```

<a id="sym-925452"></a>

## ClusterRasterizeCurves

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 2408 · function

```
void ClusterRasterizeCurves(uint VisibleIndex,uint GroupThreadIndex)
```

AST · строки 2408–2412

```
2410 Объявляет — FSegmentOpVisibility SegmentOp;
2411 Вызывает RasterizeClusterCurves(VisibleIndex, GroupThreadIndex, THREADGROUP_SIZE, SegmentOp)
```

<a id="sym-925453"></a>

## ClusterTraceBricks

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 2431 · prototype

```
ClusterTraceBricks(GroupID,GroupIndex)
```

Вхождение вызова · строки 2431–2431

```
2431 В теле другой функции вызывается ClusterTraceBricks( GroupID, GroupIndex ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925454"></a>

## PackPrimitiveAttributes

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 2525 · function

```
PrimitiveAttributesPacked PackPrimitiveAttributes(PrimitiveAttributes In)
```

AST · строки 2525–2553

```
2527 Объявляет — uint4 PackedData = uint4(In.PixelValue, In.ViewId, 0u, 0u);
2529 Обновляет PackedData.y операцией |= с (In.bSwapVW ? (1u << 16) : 0u)
2531 Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET
2532   Обновляет PackedData.y операцией |= с (In.MipLevel << 18) | (In.ArrayIndex << 23)
2533   Записывает в PackedData.z значение In.LevelOffset
2537   Объявляет — const uint2 vPage = In.ViewRect.xy / VSM_PAGE_SIZE;
2538   Объявляет — const uint2 vPageEnd = (In.ViewRect.zw - VSM_PAGE_SIZE) / VSM_PAGE_SIZE;
2539   Объявляет — const uint2 vPageDelta = vPageEnd - vPage;
2542   Записывает в PackedData.w значение ((vPageDelta.y << 29u) | (vPageDelta.x << 26u) | (vPage.y << 13u) | vPage.x)
2543   Ветка препроцессора — #else
2544     Записывает в PackedData.zw значение uint2((In.ViewRect.y << 16u) | In.ViewRect.x, (In.ViewRect.w << 16u) | In.ViewRect.z)
2547 Объявляет — PrimitiveAttributesPacked Out;
2548 Записывает в Out.PackedData значение PackedData
2549 Ветка препроцессора — #if NANITE_BINDLESS_EXPORT
2550   Записывает в Out.MaterialCBIndex значение In.MaterialCBIndex
2552 Возвращает Out
```

<a id="sym-925455"></a>

## UnpackPrimitiveAttributes

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 2555 · function

```
PrimitiveAttributes UnpackPrimitiveAttributes(PrimitiveAttributesPacked In)
```

AST · строки 2555–2585

```
2557 Объявляет — const uint4 PackedData = In.PackedData;
2559 Объявляет — PrimitiveAttributes Out = (PrimitiveAttributes)0;
2560 Записывает в Out.PixelValue значение PackedData.x
2561 Записывает в Out.ViewId значение BitFieldExtractU32(PackedData.y, 16, 0)
2562 Записывает в Out.bSwapVW значение BitFieldExtractU32(PackedData.y, 1, 16)
2564 Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET
2565   Записывает в Out.MipLevel значение BitFieldExtractU32(PackedData.y, 5, 18)
2566   Записывает в Out.ArrayIndex значение PackedData.y >> 23
2567   Записывает в Out.LevelOffset значение PackedData.z
2569   Объявляет — const uint2 vPage = uint2(BitFieldExtractU32(PackedData.w, 13, 0), BitFieldExtractU32(PackedData.w, 13, 13));
2570   Объявляет — const uint2 vPageDelta = uint2(BitFieldExtractU32(PackedData.w, 3, 26), BitFieldExtractU32(PackedData.w, 3, 29));
2571   Объявляет — const uint2 vPageEnd = vPage + vPageDelta;
2572   Записывает в Out.ViewRect значение uint4(vPage * VSM_PAGE_SIZE, vPageEnd * VSM_PAGE_SIZE + VSM_PAGE_SIZE)
2573   Ветка препроцессора — #else
2574     Записывает в Out.ViewRect.x значение BitFieldExtractU32(PackedData.z, 16, 0)
2575     Записывает в Out.ViewRect.y значение BitFieldExtractU32(PackedData.z, 16, 16)
2576     Записывает в Out.ViewRect.z значение BitFieldExtractU32(PackedData.w, 16, 0)
2577     Записывает в Out.ViewRect.w значение BitFieldExtractU32(PackedData.w, 16, 16)
2580 Ветка препроцессора — #if NANITE_BINDLESS_EXPORT
2581   Записывает в Out.MaterialCBIndex значение In.MaterialCBIndex.x
2584 Возвращает Out
```

<a id="sym-925456"></a>

## MakePrimitiveAttributes

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 2587 · function

```
PrimitiveAttributes MakePrimitiveAttributes(FNaniteView NaniteView,FVisibleCluster VisibleCluster,uint PixelValue,bool bReverseWindingOrder,uint MaterialCBIndex)
```

AST · строки 2587–2615

```
2589 Объявляет — PrimitiveAttributes Out = (PrimitiveAttributes)0;
2591 Записывает в Out.PixelValue значение PixelValue
2592 Записывает в Out.ViewId значение VisibleCluster.ViewId
2594 Ветка препроцессора — #if BARYCENTRIC_MODE_SV_BARYCENTRICS || BARYCENTRIC_MODE_EXPORT
2597   Записывает в Out.bSwapVW значение bReverseWindingOrder
2600 Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET
2601   Записывает в Out.MipLevel значение NaniteView.TargetMipLevel
2602   Объявляет — const bool bCacheAsStatic = (VisibleCluster.Flags & NANITE_CULLING_FLAG_CACHE_AS_STATIC) != 0u;
2603   Записывает в Out.ArrayIndex значение bCacheAsStatic ? GetVirtualShadowMapStaticArrayIndex() : 0
2604   Записывает в Out.LevelOffset значение CalcPageTableLevelOffset(NaniteView.TargetLayerIndex, NaniteView.TargetMipLevel).GetPacked()
2605   Записывает в Out.ViewRect значение uint4(VisibleCluster.vPage * VSM_PAGE_SIZE, VisibleCluster.vPageEnd * VSM_PAGE_SIZE + VSM_PAGE_SIZE)
2606   Ветка препроцессора — #else
2607     Записывает в Out.ViewRect значение NaniteView.ViewRect
2610 Ветка препроцессора — #if NANITE_BINDLESS_EXPORT
2611   Записывает в Out.MaterialCBIndex значение MaterialCBIndex
2614 Возвращает Out
```

<a id="sym-925457"></a>

## CommonRasterizerVS

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 2617 · function

```
VSOut CommonRasterizerVS(FNaniteView NaniteView,FPrimitiveSceneData PrimitiveData,FInstanceSceneData InstanceData,FVisibleCluster VisibleCluster,FCluster Cluster,uint VertIndex,uint PixelValue,bool bReverseWindingOrder,uint MaterialCBIndex,uint RasterBin)
```

AST с фрагментами · строки 2617–2716

```
2619 Объявляет — VSOut Out;
2621 Объявляет — FNanitePostDeformVertex InputVert = FetchAndDeformLocalNaniteVertex(PrimitiveData, InstanceData, GetInstanceViewData(InstanceData.InstanceId, NaniteView.SceneRendererPrimaryViewId), Cluster, VisibleCluster, VertIndex, NANITE_NUM_TEXCOORDS_TO_DECODE_HW_VS);
2623 Объявляет — float3 WorldPositionOffset = 0.0f;
2624 Объявляет — FMaterialShader MaterialShader;
2625 Записывает в MaterialShader.PrimitiveData значение PrimitiveData
2626 Записывает в MaterialShader.InstanceData значение InstanceData
2627 Записывает в MaterialShader.InstanceDynamicData значение CalculateInstanceDynamicData(NaniteView, InstanceData)
2628 Записывает в MaterialShader.NaniteView значение NaniteView
2629 Записывает в MaterialShader.Cluster значение Cluster
2630 Записывает в MaterialShader.VisibleCluster значение VisibleCluster
2632 Ветка препроцессора — #if MATERIAL_SHADER_HAS_DISPLACEMENT
2633   Вызывает MaterialShader.InitDisplacement(RasterBinMeta[RasterBin].MaterialDisplacementParams)
2634   Вызывает MaterialShader.ApplyFallbackDisplacement(InputVert)
2637 Вызывает MaterialShader.InitVertexParameters(InputVert)
2639 Объявляет — BRANCH if ( (VisibleCluster.Flags & NANITE_CULLING_FLAG_ENABLE_WPO) != 0 )
2642 Записывает в WorldPositionOffset значение MaterialShader.EvaluateWorldPositionOffset()
2645 Объявляет — float3 PointTranslatedWorld = DFTransformLocalToTranslatedWorld(InputVert.Position, InstanceData.LocalToWorld, NaniteView.PreViewTranslation).xyz + WorldPositionOffset;
2646 Вызывает MaterialShader.ApplyFirstPersonTransform(PointTranslatedWorld)
2647 Объявляет — float4 PointClip = mul( float4( PointTranslatedWorld, 1 ), NaniteView.TranslatedWorldToClip );
2648 Объявляет — float2 UnwarpedClip = PointClip.xy;
2650 Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET
2651   Записывает в PointClip.xy значение NaniteView.ClipSpaceScaleOffset.xy * PointClip.xy + NaniteView.ClipSpaceScaleOffset.zw * PointClip.w
2654   Обновляет PointClip.xy операцией += с PointClip.w * ( float2(-2, 2) / VSM_RASTER_WINDOW_PAGES ) * VisibleCluster.vPage
2655   Ветка препроцессора — #else
2656     Записывает в PointClip.xy значение NaniteView.ClipSpaceScaleOffset.xy * PointClip.xy + NaniteView.ClipSpaceScaleOffset.zw * PointClip.w
2659 Ветка препроцессора — #if !NANITE_MESH_SHADER
2660   Записывает в Out.PrimitivePacked значение PackPrimitiveAttributes(MakePrimitiveAttributes(NaniteView, VisibleCluster, PixelValue, bReverseWindingOrder, MaterialCBIndex))
2663 Ветка препроцессора — #if NANITE_PIXEL_PROGRAMMABLE && NUM_TEX_COORD_INTERPOLATORS > 0
2664   Объявляет — float2 CustomizedUVs[NUM_TEX_COORD_INTERPOLATORS];
2665   Вызывает MaterialShader.GetCustomizedUVs(CustomizedUVs)
2668 Ветка препроцессора — #if NANITE_PIXEL_PROGRAMMABLE
2669   Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS > 1
2670     Записывает в Out.TexCoords.xy значение CustomizedUVs[0]
2671     Записывает в Out.TexCoords.zw значение CustomizedUVs[1]
2672     Ветка препроцессора — #elif NUM_TEX_COORD_INTERPOLATORS > 0
2673       Записывает в Out.TexCoords.xy значение CustomizedUVs[0]
2674       Записывает в Out.TexCoords.zw значение InputVert.TexCoords[1]
2675       Ветка препроцессора — #else
2676         Записывает в Out.TexCoords.xy значение InputVert.TexCoords[0]
2677         Записывает в Out.TexCoords.zw значение InputVert.TexCoords[1]
2681 Ветка препроцессора — #if MATERIAL_CACHE
2682   Объявляет — float2 MaterialCacheUV = InputVert.TexCoords[min(NANITE_MAX_UVS - 1, GetMaterialCacheUVCoordinateIndex(PrimitiveData))];
2683   Записывает в PointClip значение GetMaterialCacheUnwrapClipPosition( GetMaterialCacheTextureDescriptor(PrimitiveData), MaterialCacheUV, NaniteView.MaterialCacheUnwrapMinAndInvSize, NaniteView.MaterialCachePageOffsetAndInvSize )
2691 Ветка препроцессора — #if !PIXELSHADER
2692   Записывает в Out.Position значение PointClip
2694   Ветка препроцессора — #if STORE_CLIP_IN_INTERPOLATOR
2695     Записывает в Out.Clip.xy значение UnwarpedClip
2696     Записывает в Out.Clip.zw значение PointClip.zw
2699   Объявляет — const bool bNearClip = ((NaniteView.Flags & NANITE_VIEW_FLAG_NEAR_CLIP) != 0u);
2700   Если (!bNearClip)
2703     Записывает в Out.Position.z значение 0.5f * Out.Position.w
2707 Ветка препроцессора — #if BARYCENTRIC_MODE_INTRINSICS
2708   Записывает в Out.VertexID значение VertIndex
2711 Ветка препроцессора — #if USE_GLOBAL_CLIP_PLANE && !PIXELSHADER
2712   Записывает в Out.OutGlobalClipPlaneDistance значение GetGlobalClipPlaneDistance(NaniteView, PointTranslatedWorld)
2715 Возвращает Out
```

<a id="sym-925458"></a>

## PackTriangleExport

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 2739 · function

```
uint PackTriangleExport(uint3 TriangleIndices)
```

AST · строки 2739–2742

```
2741 Возвращает TriangleIndices.x | (TriangleIndices.y << 10) | (TriangleIndices.z << 20)
```

<a id="sym-925459"></a>

## UnpackTriangleExport

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 2744 · function

```
uint3 UnpackTriangleExport(uint Packed)
```

AST · строки 2744–2750

```
2746 Объявляет — const uint Index0 = (Packed & 0x3FF);
2747 Объявляет — const uint Index1 = (Packed >> 10) & 0x3FF;
2748 Объявляет — const uint Index2 = (Packed >> 20);
2749 Возвращает uint3(Index0, Index1, Index2)
```

<a id="sym-925460"></a>

## HWRasterizeVS

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 2782 · function

```
HWRasterizeVS(PrimitiveInput Input)
```

AST · строки 2782–3012

```
2784 Объявляет — const uint LaneIndex = WaveGetLaneIndex();
2785 Объявляет — const uint LaneCount = WaveGetLaneCount();
2787 Ветка препроцессора — #if NANITE_VERT_REUSE_BATCH
2788   Объявляет — const uint GroupThreadID = LaneIndex;
2789   Объявляет — uint LocalClusterIndex = WaveReadLaneAt(Input.Index, 0);
2790   Ветка препроцессора — #else
2791     Объявляет — const uint GroupThreadID = LaneIndex + Input.WaveIndex * LaneCount;
2793     Если (GroupThreadID == 0)
2796       Записывает в LDS.S.ClusterIndex значение Input.Index
2799     Вызывает GroupMemoryBarrierWithGroupSync()
2800     Объявляет — uint LocalClusterIndex = LDS.S.ClusterIndex;
2803 Объявляет — const FClusterRef ClusterRef = FetchClusterRef<true>(LocalClusterIndex);
2804 Объявляет — FTriRange TriRange = ClusterRef.TriRange;
2806 Ветка препроцессора — #if NANITE_BINDLESS
2807   Вызывает SetBindlessMaterial(WaveReadLaneFirst(USE_MATERIAL_VS_UB ? RasterBinMeta[ClusterRef.RasterBin].MaterialCBIndexVS_Compact : RasterBinMeta[ClusterRef.RasterBin].MaterialCBIndexVS))
2811 Ветка препроцессора — #if NANITE_BINDLESS_EXPORT
2812   Объявляет — const uint MaterialCBIndex = RasterBinMeta[ClusterRef.RasterBin].MaterialCBIndexPS;
2813   Ветка препроцессора — #else
2814     Объявляет — const uint MaterialCBIndex = 0;
2819 Объявляет — FVisibleCluster VisibleCluster = GetVisibleCluster( ClusterRef.VisibleIndex, VIRTUAL_TEXTURE_TARGET );
2821 Объявляет — FPrimitiveSceneData PrimitiveData;
2822 Объявляет — FInstanceSceneData InstanceData;
2823 Вызывает GetNaniteMaterialSceneData(VisibleCluster, PrimitiveData, InstanceData)
2825 Объявляет — FNaniteView NaniteView = GetNaniteView( VisibleCluster.ViewId );
2826 Объявляет — const bool bReverseWindingOrder = ReverseWindingOrder(NaniteView, PrimitiveData, InstanceData);
2828 Ветка препроцессора — #if NANITE_VERTEX_PROGRAMMABLE
2829   Записывает в ResolvedView значение ResolveView(NaniteView)
2832 Объявляет — FCluster Cluster = GetCluster(VisibleCluster.PageIndex, VisibleCluster.ClusterIndex, NANITE_CLUSTER_TYPE_TRIANGLES);
2834 Ветка препроцессора — #if NANITE_VERT_REUSE_BATCH
2835   Ветка препроцессора — #if VERTEX_TO_TRIANGLE_MASKS
2836     Записывает в GroupVertToTriMasks[GroupThreadID] значение 0
2839   Объявляет — const uint TriIndex = TriRange.Start + GroupThreadID;
2841   Объявляет — bool bTriValid = GroupThreadID < TriRange.Num;
2843   Объявляет — uint3 VertIndexes = 0;
2844   Если (bTriValid)
2846     Записывает в VertIndexes значение DecodeTriangleIndices(Cluster, TriIndex)
2848     Если ( bReverseWindingOrder )
2849       Записывает в VertIndexes.yz значение VertIndexes.zy
2852   Объявляет — uint NumUniqueVerts;
2853   Объявляет — uint3 VertLaneIndexes;
2854   Объявляет — uint LaneVertIndex;
2855   Вызывает DeduplicateVertIndexes(VertIndexes, GroupThreadID, bTriValid, NumUniqueVerts, LaneVertIndex, VertLaneIndexes)
2857   Объявляет — PrimitiveOutput PrimOutput;
2858   Записывает в PrimOutput.VertCount значение NumUniqueVerts
2859   Записывает в PrimOutput.PrimCount значение TriRange.Num
2861   Если (GroupThreadID < NumUniqueVerts)
2863     Объявляет — const uint PixelValue = PackVisPixelX(ClusterRef.VisibleIndex, 0);
2864     Записывает в PrimOutput.Out значение CommonRasterizerVS(NaniteView, PrimitiveData, InstanceData, VisibleCluster, Cluster, LaneVertIndex, PixelValue, bReverseWindingOrder, MaterialCBIndex, ClusterRef.RasterBin)
2867   Если (bTriValid)
2869     Записывает в PrimOutput.PrimExport значение PackTriangleExport(VertLaneIndexes)
2872   Ветка препроцессора — #if VERTEX_TO_TRIANGLE_MASKS
2873     Если (bTriValid)
2875       Вызывает InterlockedOr(GroupVertToTriMasks[VertLaneIndexes.x], 1 << GroupThreadID)
2876       Вызывает InterlockedOr(GroupVertToTriMasks[VertLaneIndexes.y], 1 << GroupThreadID)
2877       Вызывает InterlockedOr(GroupVertToTriMasks[VertLaneIndexes.z], 1 << GroupThreadID)
2880     Вызывает GroupMemoryBarrier()
2882     Если (GroupThreadID < NumUniqueVerts)
2884       Записывает в PrimOutput.Out.ToTriangleMask_TriRangeStart значение uint2(GroupVertToTriMasks[GroupThreadID], TriRange.Start)
2888   Ветка препроцессора — #else // !NANITE_VERT_REUSE_BATCH
2889     Объявляет — uint NumExportVertices = Cluster.NumVerts;
2890     Объявляет — bool bNeedsCompaction = (TriRange.Num != Cluster.NumTris);
2892     Объявляет — uint SrcVertexIndex = GroupThreadID;
2893     Объявляет — uint3 VertIndexes = 0;
2894     Если (GroupThreadID < TriRange.Num)
2896       Записывает в VertIndexes значение DecodeTriangleIndices(Cluster, TriRange.Start + GroupThreadID)
2897       Если ( bReverseWindingOrder )
2898         Записывает в VertIndexes.yz значение VertIndexes.zy
2901     Вложенное определение — BRANCH
2963     Объявляет — PrimitiveOutput PrimOutput;
2964     Записывает в PrimOutput.VertCount значение NumExportVertices
2965     Записывает в PrimOutput.PrimCount значение TriRange.Num
2967     Если (GroupThreadID < TriRange.Num)
2969       Записывает в PrimOutput.PrimExport значение PackTriangleExport(VertIndexes)
2972     Если (GroupThreadID < NumExportVertices)
2974       Объявляет — const uint PixelValue = PackVisPixelX(ClusterRef.VisibleIndex, 0);
2975       Записывает в PrimOutput.Out значение CommonRasterizerVS(NaniteView, PrimitiveData, InstanceData, VisibleCluster, Cluster, SrcVertexIndex, PixelValue, bReverseWindingOrder, MaterialCBIndex, ClusterRef.RasterBin)
2978     Ветка препроцессора — #if VERTEX_TO_TRIANGLE_MASKS
2979       Вызывает GroupMemoryBarrierWithGroupSync()
2981       Если (GroupThreadID < NumExportVertices)
2983         Записывает в LDS.VertexToTriangleMasks[GroupThreadID][0] значение 0
2984         Записывает в LDS.VertexToTriangleMasks[GroupThreadID][1] значение 0
2985         Записывает в LDS.VertexToTriangleMasks[GroupThreadID][2] значение 0
2986         Записывает в LDS.VertexToTriangleMasks[GroupThreadID][3] значение 0
2989       Вызывает GroupMemoryBarrierWithGroupSync()
2990       Если (GroupThreadID < TriRange.Num)
2992         Объявляет — const uint TriangleID = TriRange.Start + GroupThreadID;
2993         Объявляет — const uint DwordIndex = (TriangleID >> 5) & 3;
2994         Объявляет — const uint TriangleMask = 1 << (TriangleID & 31);
2995         Вызывает InterlockedOr(LDS.VertexToTriangleMasks[VertIndexes.x][DwordIndex], TriangleMask)
2996         Вызывает InterlockedOr(LDS.VertexToTriangleMasks[VertIndexes.y][DwordIndex], TriangleMask)
2997         Вызывает InterlockedOr(LDS.VertexToTriangleMasks[VertIndexes.z][DwordIndex], TriangleMask)
3000       Вызывает GroupMemoryBarrierWithGroupSync()
3001       Если (GroupThreadID < NumExportVertices)
3003         Записывает в PrimOutput.Out.ToTriangleMasks значение uint4( LDS.VertexToTriangleMasks[GroupThreadID][0], LDS.VertexToTriangleMasks[GroupThreadID][1], LDS.VertexToTriangleMasks[GroupThreadID][2], LDS.VertexToTriangleMasks[GroupThreadID][3])
3011 Возвращает PrimOutput
```

<a id="sym-925461"></a>

## MESH_SHADER_TRIANGLE_ATTRIBUTES

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 3023 · function

```
MESH_SHADER_TRIANGLE_ATTRIBUTES(NANITE_MESH_SHADER_TG_SIZE)
```

Границы Ctags с фрагментами · строки 3023–3155

```
3041 Объявляет — bool bValidIndex = true;
3043 Ветка препроцессора — #if PLATFORM_REQUIRES_UNWRAPPED_MESH_SHADER_ARGS
3044   Объявляет — uint DrawClusterIndex = GroupID.x;
3045   Ветка препроцессора — #else
3047     Объявляет — uint DrawClusterIndex = GetUnWrappedDispatchGroupId(GroupID);
3048     Объявляет — BRANCH if (GroupID.y > 0 || GroupID.z > 0)
3052     Записывает в bValidIndex значение (DrawClusterIndex < RasterGroupMeta[GetRasterGroup()].HWCount)
3060 Объявляет — FTriRange TriRange;
3061 Объявляет — FVisibleCluster VisibleCluster;
3062 Объявляет — FInstanceSceneData InstanceData;
3063 Объявляет — FPrimitiveSceneData PrimitiveData;
3064 Объявляет — FNaniteView NaniteView;
3066 Объявляет — uint NumUniqueVerts = 0;
3067 Объявляет — uint3 VertIndexes = 0;
3068 Записывает в TriRange.Num значение 0
3069 Объявляет — uint TriIndex = 0;
3070 Объявляет — FCluster Cluster;
3071 Объявляет — uint LaneVertIndex = 0;
3072 Объявляет — bool bReverseWindingOrder = false;
3073 Объявляет — FClusterRef ClusterRef = FetchClusterRef<true>(DrawClusterIndex);
3075 Ветка препроцессора — #if NANITE_BINDLESS
3076   Вызывает SetBindlessMaterial(WaveReadLaneFirst(USE_MATERIAL_VS_UB ? RasterBinMeta[ClusterRef.RasterBin].MaterialCBIndexVS_Compact : RasterBinMeta[ClusterRef.RasterBin].MaterialCBIndexVS))
3080 Ветка препроцессора — #if NANITE_BINDLESS_EXPORT
3081   Объявляет — const uint MaterialCBIndex = RasterBinMeta[ClusterRef.RasterBin].MaterialCBIndexPS;
3082   Ветка препроцессора — #else
3083     Объявляет — const uint MaterialCBIndex = 0;
3086 Вложенное определение — BRANCH
3123 Вызывает SetMeshOutputCounts(NumUniqueVerts, TriRange.Num)
3125 Вложенное определение — BRANCH
```

<a id="sym-925462"></a>

## GetNaniteMaterialSceneData

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 3194 · prototype

```
GetNaniteMaterialSceneData(VisibleCluster,PrimitiveData,InstanceData)
```

Вхождение вызова · строки 3194–3194

```
3194 В теле другой функции вызывается GetNaniteMaterialSceneData(VisibleCluster, PrimitiveData, InstanceData). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925463"></a>

## QuadActiveAnyTrue

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 3226 · function

```
bool QuadActiveAnyTrue(bool Expr)
```

AST · строки 3226–3244

```
3238 Объявляет — const uint UIntExpr = (uint)Expr;
3239 Объявляет — uint Result = UIntExpr;
3240 Обновляет Result операцией |= с QuadReadAcrossX(UIntExpr)
3241 Обновляет Result операцией |= с QuadReadAcrossY(UIntExpr)
3242 Обновляет Result операцией |= с QuadReadAcrossDiagonal(UIntExpr)
3243 Возвращает Result != 0u
```

<a id="sym-925464"></a>

## WriteOverdraw

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 3356 · prototype

```
Pixel. WriteOverdraw()
```

Реализация для этой записи пока не установлена.

<a id="sym-925465"></a>

## CalcMaterialParameters

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 3450 · prototype

```
CalcMaterialParameters(MaterialParameters,PixelMaterialInputs,SvPosition,true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 966](symbols-0919.md#sym-918371) · [строка 255](symbols-0919.md#sym-918927) · [строка 382](symbols-0919.md#sym-918930) · [строка 469](symbols-0919.md#sym-918932)

<a id="sym-925466"></a>

## Write

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 3466 · prototype

```
Pixel. Write()
```

Реализация для этой записи пока не установлена.

<a id="sym-925467"></a>

## FSegmentOpTileCount::operator ()

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 3480 · function

```
void FSegmentOpTileCount::operator ()(FRaster Raster,FCurveSegment Seg)
```

AST · строки 3480–3490

```
3482 Вызывает SegmentScreenToTile(Seg, TILE_WIDTH)
3483 Обновляет Seg.WidthA операцией *= с WIDTH_SCALE
3484 Обновляет Seg.WidthB операцией *= с WIDTH_SCALE
3486 Объявляет — FRasterOpTileCount RasterOp;
3487 Записывает в RasterOp.Raster значение Raster
3488 Записывает в RasterOp.Seg значение Seg
3489 Вызывает RasterizeSegment<true>(Seg, RasterOp)
```

<a id="sym-925468"></a>

## RasterizeClusterCurves

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 3500 · prototype

```
RasterizeClusterCurves(GroupID,GroupThreadIndex,GROUP_SIZE,SegmentOp,TILE_PRIM_ENCODE_REL_DEPTH)
```

Вхождение вызова · строки 3500–3500

```
3500 В теле другой функции вызывается RasterizeClusterCurves(GroupID, GroupThreadIndex, GROUP_SIZE, SegmentOp, TILE_PRIM_ENCODE_REL_DEPTH /*RasterizeClusterCurves*/). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925469"></a>

## FSegmentOpTileWrite::operator ()

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 3509 · function

```
void FSegmentOpTileWrite::operator ()(FRaster Raster,FCurveSegment Seg)
```

AST · строки 3509–3519

```
3511 Вызывает SegmentScreenToTile(Seg, TILE_WIDTH)
3512 Обновляет Seg.WidthA операцией *= с WIDTH_SCALE
3513 Обновляет Seg.WidthB операцией *= с WIDTH_SCALE
3515 Объявляет — FRasterOpTileWrite RasterOp;
3516 Записывает в RasterOp.Raster значение Raster
3517 Записывает в RasterOp.Seg значение Seg
3518 Вызывает RasterizeSegment<true>(Seg, RasterOp)
```

<a id="sym-925470"></a>

## RasterizeClusterCurves

Shaders/Private/Nanite/NaniteRasterizer.usf, строка 3529 · prototype

```
RasterizeClusterCurves(GroupID,GroupThreadIndex,GROUP_SIZE,SegmentOp,false)
```

Вхождение вызова · строки 3529–3529

```
3529 В теле другой функции вызывается RasterizeClusterCurves(GroupID, GroupThreadIndex, GROUP_SIZE, SegmentOp, false /*RasterizeClusterCurves*/). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925471"></a>

## SetupTriangle

Shaders/Private/Nanite/NaniteRasterizer.ush, строка 29 · function

```
FRasterTri SetupTriangle(int4 ScissorRect,float4 Verts[3])
```

AST с фрагментами · строки 29–130

```
31 Объявляет — FRasterTri Tri;
32 Записывает в Tri.bIsValid значение true
33 Записывает в Tri.InvW значение float3( Verts[0].w, Verts[1].w, Verts[2].w )
36 Объявляет — float2 Vert0 = Verts[0].xy;
37 Объявляет — float2 Vert1 = Verts[1].xy;
38 Объявляет — float2 Vert2 = Verts[2].xy;
41 Записывает в Tri.Edge01 значение Vert0 - Vert1
42 Записывает в Tri.Edge12 значение Vert1 - Vert2
43 Записывает в Tri.Edge20 значение Vert2 - Vert0
45 Объявляет — float DetXY = Tri.Edge01.y * Tri.Edge20.x - Tri.Edge01.x * Tri.Edge20.y;
46 Записывает в Tri.bBackFace значение (DetXY >= 0.0f)
48 Если ( bBackFaceCull )
49   Записывает в Tri.bIsValid значение !Tri.bBackFace
51 Объявляет — BRANCH if( !bBackFaceCull && Tri.bBackFace )
55 Обновляет Tri.Edge01 операцией *= с -1.0f
56 Обновляет Tri.Edge12 операцией *= с -1.0f
57 Обновляет Tri.Edge20 операцией *= с -1.0f
61 Объявляет — const float2 MinSubpixel = min3( Vert0, Vert1, Vert2 );
62 Объявляет — const float2 MaxSubpixel = max3( Vert0, Vert1, Vert2 );
65 Записывает в Tri.MinPixel значение (int2)floor( ( MinSubpixel + (SubpixelSamples / 2) - 1 ) * (1.0 / SubpixelSamples) )
66 Записывает в Tri.MaxPixel значение (int2)floor( ( MaxSubpixel - (SubpixelSamples / 2) - 1 ) * (1.0 / SubpixelSamples) )
69 Записывает в Tri.MinPixel значение max( Tri.MinPixel, ScissorRect.xy )
70 Записывает в Tri.MaxPixel значение min( Tri.MaxPixel, ScissorRect.zw - 1 )
73 Записывает в Tri.MaxPixel значение min( Tri.MaxPixel, Tri.MinPixel + 63 )
76 Если ( any( Tri.MinPixel > Tri.MaxPixel ) )
77   Записывает в Tri.bIsValid значение false
82 Объявляет — const float2 BaseSubpixel = (float2)Tri.MinPixel * SubpixelSamples + (SubpixelSamples / 2);
83 Обновляет Vert0 операцией -= с BaseSubpixel
84 Обновляет Vert1 операцией -= с BaseSubpixel
85 Обновляет Vert2 операцией -= с BaseSubpixel
89 Записывает в Tri.C0 значение Tri.Edge12.y * Vert1.x - Tri.Edge12.x * Vert1.y
90 Записывает в Tri.C1 значение Tri.Edge20.y * Vert2.x - Tri.Edge20.x * Vert2.y
91 Записывает в Tri.C2 значение Tri.Edge01.y * Vert0.x - Tri.Edge01.x * Vert0.y
94 Объявляет — const float ScaleToUnit = SubpixelSamples / ( Tri.C0 + Tri.C1 + Tri.C2 );
98 Ветка препроцессора — #if 1
99   Обновляет Tri.C0 операцией -= с saturate( Tri.Edge12.y + saturate( 1.0f - Tri.Edge12.x ) )
100   Обновляет Tri.C1 операцией -= с saturate( Tri.Edge20.y + saturate( 1.0f - Tri.Edge20.x ) )
101   Обновляет Tri.C2 операцией -= с saturate( Tri.Edge01.y + saturate( 1.0f - Tri.Edge01.x ) )
102   Ветка препроцессора — #else
103     Обновляет Tri.C0 операцией -= с ( Tri.Edge12.y < 0 || ( Tri.Edge12.y == 0 && Tri.Edge12.x > 0 ) ) ? 0 : 1
104     Обновляет Tri.C1 операцией -= с ( Tri.Edge20.y < 0 || ( Tri.Edge20.y == 0 && Tri.Edge20.x > 0 ) ) ? 0 : 1
105     Обновляет Tri.C2 операцией -= с ( Tri.Edge01.y < 0 || ( Tri.Edge01.y == 0 && Tri.Edge01.x > 0 ) ) ? 0 : 1
108 Ветка препроцессора — #if 0
111   Обновляет Tri.Edge01 операцией *= с SubpixelSamples
112   Обновляет Tri.Edge12 операцией *= с SubpixelSamples
113   Обновляет Tri.Edge20 операцией *= с SubpixelSamples
114   Ветка препроцессора — #else
116     Обновляет Tri.C0 операцией *= с (1.0f / SubpixelSamples)
117     Обновляет Tri.C1 операцией *= с (1.0f / SubpixelSamples)
118     Обновляет Tri.C2 операцией *= с (1.0f / SubpixelSamples)
121 Записывает в Tri.Barycentrics_dx значение float3( -Tri.Edge12.y, -Tri.Edge20.y, -Tri.Edge01.y ) * ScaleToUnit
122 Записывает в Tri.Barycentrics_dy значение float3( Tri.Edge12.x, Tri.Edge20.x, Tri.Edge01.x ) * ScaleToUnit
124 Записывает в Tri.DepthPlane.x значение Verts[0].z
125 Записывает в Tri.DepthPlane.y значение Verts[1].z - Verts[0].z
126 Записывает в Tri.DepthPlane.z значение Verts[2].z - Verts[0].z
127 Обновляет Tri.DepthPlane.yz операцией *= с ScaleToUnit
129 Возвращает Tri
```

<a id="sym-925472"></a>

## RasterizeTri_Rect

Shaders/Private/Nanite/NaniteRasterizer.ush, строка 133 · function

```
void RasterizeTri_Rect(FRasterTri Tri,FWritePixel WritePixel)
```

AST · строки 133–180

```
135 Объявляет — float CY0 = Tri.C0;
136 Объявляет — float CY1 = Tri.C1;
137 Объявляет — float CY2 = Tri.C2;
139 Объявляет — int y = Tri.MinPixel.y;
140 Цикл с условием — while (true)
142   Объявляет — int x = Tri.MinPixel.x;
143   Если (min3(CY0, CY1, CY2) >= 0)
145     Вызывает WritePixel( uint2(x,y), float3(CY0, CY1, CY2), Tri )
148   Если (x < Tri.MaxPixel.x)
150     Объявляет — float CX0 = CY0 - Tri.Edge12.y;
151     Объявляет — float CX1 = CY1 - Tri.Edge20.y;
152     Объявляет — float CX2 = CY2 - Tri.Edge01.y;
153     Операция — x++
155     Цикл с условием — while (true)
157       Если (min3(CX0, CX1, CX2) >= 0)
159         Вызывает WritePixel( int2(x,y), float3(CX0, CX1, CX2), Tri )
162       Если (x >= Tri.MaxPixel.x)
163         Выходит из ближайшего цикла или switch — break;
165       Обновляет CX0 операцией -= с Tri.Edge12.y
166       Обновляет CX1 операцией -= с Tri.Edge20.y
167       Обновляет CX2 операцией -= с Tri.Edge01.y
168       Операция — x++
172   Если (y >= Tri.MaxPixel.y)
173     Выходит из ближайшего цикла или switch — break;
175   Обновляет CY0 операцией += с Tri.Edge12.x
176   Обновляет CY1 операцией += с Tri.Edge20.x
177   Обновляет CY2 операцией += с Tri.Edge01.x
178   Операция — y++
```

<a id="sym-925473"></a>

## RasterizeTri_RectSingle

Shaders/Private/Nanite/NaniteRasterizer.ush, строка 183 · function

```
void RasterizeTri_RectSingle(FRasterTri Tri,FWritePixel WritePixel)
```

AST · строки 183–227

```
185 Объявляет — float CY0 = Tri.C0;
186 Объявляет — float CY1 = Tri.C1;
187 Объявляет — float CY2 = Tri.C2;
189 Объявляет — float CX0 = CY0;
190 Объявляет — float CX1 = CY1;
191 Объявляет — float CX2 = CY2;
193 Объявляет — int x = Tri.MinPixel.x;
194 Объявляет — int y = Tri.MinPixel.y;
196 Цикл с условием — while( true )
198   Если ( min3( CX0, CX1, CX2 ) >= 0 )
200     Вызывает WritePixel( uint2(x,y), float3(CX0, CX1, CX2), Tri )
203   Если ( x < Tri.MaxPixel.x )
205     Обновляет CX0 операцией -= с Tri.Edge12.y
206     Обновляет CX1 операцией -= с Tri.Edge20.y
207     Обновляет CX2 операцией -= с Tri.Edge01.y
208     Операция — x++
210   Иначе
210     Если ( y < Tri.MaxPixel.y )
212       Обновляет CY0 операцией += с Tri.Edge12.x
213       Обновляет CY1 операцией += с Tri.Edge20.x
214       Обновляет CY2 операцией += с Tri.Edge01.x
215       Операция — y++
217       Записывает в CX0 значение CY0
218       Записывает в CX1 значение CY1
219       Записывает в CX2 значение CY2
220       Записывает в x значение Tri.MinPixel.x
222     Иначе
224       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-925474"></a>

## RasterizeTri_Scanline

Shaders/Private/Nanite/NaniteRasterizer.ush, строка 230 · function

```
void RasterizeTri_Scanline(FRasterTri Tri,FWritePixel WritePixel)
```

AST · строки 230–289

```
232 Объявляет — float CY0 = Tri.C0;
233 Объявляет — float CY1 = Tri.C1;
234 Объявляет — float CY2 = Tri.C2;
236 Объявляет — float3 Edge012 = { Tri.Edge12.y, Tri.Edge20.y, Tri.Edge01.y };
237 Объявляет — bool3 bOpenEdge = Edge012 < 0;
238 Объявляет — float3 InvEdge012 = select( Edge012 == 0, 1e8, rcp( Edge012 ) );
240 Объявляет — int y = Tri.MinPixel.y;
241 Цикл с условием — while( true )
254   Объявляет — float3 CrossX = float3( CY0, CY1, CY2 ) * InvEdge012;
256   Объявляет — float3 MinX = select( bOpenEdge, CrossX, 0.0 );
257   Объявляет — float3 MaxX = select( bOpenEdge, Tri.MaxPixel.x - Tri.MinPixel.x, CrossX );
259   Объявляет — float x0 = ceil( max3( MinX.x, MinX.y, MinX.z ) );
260   Объявляет — float x1 = min3( MaxX.x, MaxX.y, MaxX.z );
262   Объявляет — float CX0 = CY0 - x0 * Tri.Edge12.y;
263   Объявляет — float CX1 = CY1 - x0 * Tri.Edge20.y;
264   Объявляет — float CX2 = CY2 - x0 * Tri.Edge01.y;
266   Обновляет x0 операцией += с Tri.MinPixel.x
267   Обновляет x1 операцией += с Tri.MinPixel.x
271   Цикл — for (float x = x0; x <= x1; x++)
273     Если (min3(CX0, CX1, CX2) >= 0)
274       Вызывает WritePixel(uint2(x, y), float3(CX0, CX1, CX2), Tri)
276     Обновляет CX0 операцией -= с Tri.Edge12.y
277     Обновляет CX1 операцией -= с Tri.Edge20.y
278     Обновляет CX2 операцией -= с Tri.Edge01.y
281   Если ( y >= Tri.MaxPixel.y )
282     Выходит из ближайшего цикла или switch — break;
284   Обновляет CY0 операцией += с Tri.Edge12.x
285   Обновляет CY1 операцией += с Tri.Edge20.x
286   Обновляет CY2 операцией += с Tri.Edge01.x
287   Операция — y++
```

<a id="sym-925475"></a>

## RasterizeTri_Adaptive

Shaders/Private/Nanite/NaniteRasterizer.ush, строка 292 · function

```
void RasterizeTri_Adaptive(FRasterTri Tri,FWritePixel WritePixel)
```

AST · строки 292–300

```
294 Объявляет — bool bScanline = NANITE_PIXEL_PROGRAMMABLE || WaveActiveAnyTrue( Tri.MaxPixel.x - Tri.MinPixel.x > 4 );
296 Если ( bScanline )
297   Вызывает RasterizeTri_Scanline( Tri, WritePixel )
298 Иначе
299   Вызывает RasterizeTri_Rect( Tri, WritePixel )
```

<a id="sym-925476"></a>

## GetNaniteTriangleEdges

Shaders/Private/Nanite/NaniteRayTrace.ush, строка 13 · function

```
void GetNaniteTriangleEdges(uint PageIndex,uint ClusterIndex,uint TriIndex,uint AssemblyTransformIndex,uint NaniteAssemblyTransformOffset,out float3 LocalEdge0,out float3 LocalEdge1)
```

AST · строки 13–46

```
22 Объявляет — const FCluster Cluster = GetCluster(PageIndex, ClusterIndex);
24 Объявляет — const uint3 TriIndices = DecodeTriangleIndices(Cluster, TriIndex);
27 Объявляет — float3 PointLocalNoWPO[3] = { DecodePosition(TriIndices.x, Cluster), DecodePosition(TriIndices.y, Cluster), DecodePosition(TriIndices.z, Cluster) };
34 Если (IsValidAssemblyTransformIndex(AssemblyTransformIndex))
36   Объявляет — const float4x4 AssemblyTransform = LoadNaniteHierarchyAssemblyTransform(NaniteAssemblyTransformOffset, AssemblyTransformIndex);
38   Цикл — for (uint i = 0; i < 3; ++i)
40     Записывает в PointLocalNoWPO[i] значение mul(float4(PointLocalNoWPO[i], 1.0f), AssemblyTransform).xyz
44 Записывает в LocalEdge0 значение PointLocalNoWPO[1] - PointLocalNoWPO[0]
45 Записывает в LocalEdge1 значение PointLocalNoWPO[2] - PointLocalNoWPO[0]
```

<a id="sym-925477"></a>

## GetNaniteTriangleEdges

Shaders/Private/Nanite/NaniteRayTrace.ush, строка 48 · function

```
void GetNaniteTriangleEdges(uint TriangleDataOffset,uint NaniteAssemblyTransformOffset,out float3 LocalEdge0,out float3 LocalEdge1)
```

AST · строки 48–64

```
50 Ветка препроцессора — #if NANITE_ASSEMBLY_DATA
51   Объявляет — const uint2 PackedNaniteData = RayTracingDataBuffer.Load2(TriangleDataOffset * 8u);
52   Объявляет — const uint PackedTriangleData = PackedNaniteData.x;
53   Объявляет — const uint AssemblyTransformIndex = PackedNaniteData.y;
54   Ветка препроцессора — #else
55     Объявляет — const uint PackedTriangleData = RayTracingDataBuffer.Load(TriangleDataOffset * 4u);
56     Объявляет — const uint AssemblyTransformIndex = NANITE_MAX_ASSEMBLY_TRANSFORMS;
59 Объявляет — const uint PageIndex = PackedTriangleData & NANITE_MAX_GPU_PAGES_MASK;
60 Объявляет — const uint ClusterIndex = (PackedTriangleData >> NANITE_MAX_GPU_PAGES_BITS) & NANITE_MAX_CLUSTERS_PER_PAGE_MASK;
61 Объявляет — const uint TriIndex = (PackedTriangleData >> (NANITE_MAX_GPU_PAGES_BITS + NANITE_MAX_CLUSTERS_PER_PAGE_BITS)) & NANITE_MAX_CLUSTER_TRIANGLES_MASK;
63 Вызывает GetNaniteTriangleEdges(PageIndex, ClusterIndex, TriIndex, AssemblyTransformIndex, NaniteAssemblyTransformOffset, LocalEdge0, LocalEdge1)
```

<a id="sym-925478"></a>

## FSimpleStack::Init

Shaders/Private/Nanite/NaniteRayTrace.ush, строка 105 · function

```
void FSimpleStack::Init()
```

Выполняет присваивание DataOffset из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–108

```
107 Записывает в DataOffset значение 0
```

<a id="sym-925479"></a>

## FSimpleStack::Push

Shaders/Private/Nanite/NaniteRayTrace.ush, строка 110 · function

```
void FSimpleStack::Push(uint Value)
```

AST · строки 110–113

```
112 Записывает в Data[DataOffset++] значение Value
```

<a id="sym-925480"></a>

## FSimpleStack::Pop

Shaders/Private/Nanite/NaniteRayTrace.ush, строка 115 · function

```
uint FSimpleStack::Pop()
```

AST · строки 115–118

```
117 Возвращает Data[--DataOffset]
```

<a id="sym-925481"></a>

## FSimpleStack::Empty

Shaders/Private/Nanite/NaniteRayTrace.ush, строка 120 · function

```
bool FSimpleStack::Empty()
```

Результат определяет оператор == для левого операнда DataOffset и правого операнда 0.

AST · строки 120–123

```
122 Возвращает DataOffset == 0
```

<a id="sym-925482"></a>

## RayTriangleIntersection

Shaders/Private/Nanite/NaniteRayTrace.ush, строка 129 · function

```
bool RayTriangleIntersection(float3 RayOrigin,float3 RayDirection,float3 Vertex0,float3 Vertex1,float3 Vertex2,out float IntersectionT,out float2 Barycentrics)
```

AST · строки 129–138

```
131 Ветка препроцессора — #if INTERSECT_TRIANGLE_TYPE == INTERSECT_TRIANGLE_TYPE_WATERTIGHT
132   Возвращает RayTriangleIntersectionWatertight(RayOrigin, RayDirection, Vertex0, Vertex1, Vertex2, IntersectionT, Barycentrics)
133   Ветка препроцессора — #elif INTERSECT_TRIANGLE_TYPE == INTERSECT_TRIANGLE_TYPE_MOLLER_TRUMBORE
134     Возвращает RayTriangleIntersectionMollerTrumbore(RayOrigin, RayDirection, Vertex0, Vertex1, Vertex2, IntersectionT, Barycentrics)
135     Ветка препроцессора — #else
136       Операция — #error Unknown INTERSECTION_TRIANGLE_TYPE
```

<a id="sym-925483"></a>

## RayAABBIntersection

Shaders/Private/Nanite/NaniteRayTrace.ush, строка 140 · function

```
bool RayAABBIntersection(float3 RayOrigin,float3 RayDirection,float3 BoxCenter,float3 BoxExtent,float TMin,float RayTCurrent)
```

AST · строки 140–158

```
142 Объявляет — const float3 BoxMin = BoxCenter - BoxExtent;
143 Объявляет — const float3 BoxMax = BoxCenter + BoxExtent;
144 Объявляет — const float3 InvRayDirection = rcp(RayDirection);
146 Объявляет — const float3 FirstPlaneIntersections = (BoxMin - RayOrigin) * InvRayDirection;
147 Объявляет — const float3 SecondPlaneIntersections = (BoxMax - RayOrigin) * InvRayDirection;
148 Объявляет — const float3 ClosestPlaneIntersections = min(FirstPlaneIntersections, SecondPlaneIntersections);
149 Объявляет — const float3 FurthestPlaneIntersections = max(FirstPlaneIntersections, SecondPlaneIntersections);
150 Объявляет — const float ClosestDistance = max3(ClosestPlaneIntersections.x, ClosestPlaneIntersections.y, ClosestPlaneIntersections.z);
151 Объявляет — const float FurthestDistance = min3(FurthestPlaneIntersections.x, FurthestPlaneIntersections.y, FurthestPlaneIntersections.z);
152 Если (ClosestDistance > FurthestDistance || TMin > FurthestDistance || RayTCurrent < ClosestDistance)
154   Возвращает false
157 Возвращает true
```

<a id="sym-925484"></a>

## NaniteClustersIntersection

Shaders/Private/Nanite/NaniteRayTrace.ush, строка 160 · function

```
bool NaniteClustersIntersection(FInstanceSceneData InstanceData,uint PageIndex,uint BaseClusterIndex,uint NumClusters,uint AssemblyTransformIndex,float CutError,float3 Origin,float3 Direction,float4x4 LocalToTranslatedWorld,float3 InvScale,float3 BoundsCenter,float MaxWPOExtent,float TMin,inout float RayTCurrent,inout FNaniteIntersectionResult NaniteIntersectionResult)
```

AST · строки 160–230

```
165 Объявляет — bool bIntersection = false;
166 Цикл — for (int ClusterIndex = 0; ClusterIndex < NumClusters; ++ClusterIndex)
168   Объявляет — FCluster Cluster = GetCluster(PageIndex, BaseClusterIndex + ClusterIndex);
170   Объявляет — bool bSmallEnoughToDraw = CutError > Cluster.LODError;
172   Ветка препроцессора — #if TEST_BBOX
174     Объявляет — float3 BoxBoundsCenter = (Cluster.BoxBoundsCenter - BoundsCenter) * InvScale;
175     Объявляет — float3 BoxBoundsExtent = (Cluster.BoxBoundsExtent + MaxWPOExtent) * InvScale;
177     Объявляет — const bool bBoxIntersection = RayAABBIntersection(Origin, Direction, BoxBoundsCenter, BoxBoundsExtent, TMin, RayTCurrent);
178     Ветка препроцессора — #else
179       Объявляет — const bool bBoxIntersection = true;
182   Операция — ++NaniteIntersectionResult.ClusterIntersectionCount
184   Если ((!bSmallEnoughToDraw && !(Cluster.Flags & NANITE_CLUSTER_FLAG_STREAMING_LEAF)) || !bBoxIntersection)
185     Переходит к следующей итерации — continue;
187   Обновляет NaniteIntersectionResult.TriangleIntersectionCount операцией += с Cluster.NumTris
189   Цикл — for (int TriIndex = 0; TriIndex < Cluster.NumTris; ++TriIndex)
191     Объявляет — const uint3 TriIndices = DecodeTriangleIndices(Cluster, TriIndex);
193     Объявляет — float3 PointLocal[3];
194     Вызывает FetchLocalNaniteVertexPositions(InstanceData, Cluster, AssemblyTransformIndex, TriIndices, PointLocal)
196     Объявляет — float IntersectionT = RayTCurrent;
197     Объявляет — float2 Barycentrics = 0.0;
198     Ветка препроцессора — #if INTERSECTION_LOCAL_SPACE
199       Обновляет PointLocal[0] операцией -= с BoundsCenter
200       Обновляет PointLocal[1] операцией -= с BoundsCenter
201       Обновляет PointLocal[2] операцией -= с BoundsCenter
203       Обновляет PointLocal[0] операцией *= с InvScale
204       Обновляет PointLocal[1] операцией *= с InvScale
205       Обновляет PointLocal[2] операцией *= с InvScale
207       Объявляет — bool bHit = RayTriangleIntersection(Origin, Direction, PointLocal[0], PointLocal[1], PointLocal[2], IntersectionT, Barycentrics);
208       Ветка препроцессора — #else
209         Объявляет — const float3 PointWorld0 = mul(float4(PointLocal[0], 1), LocalToTranslatedWorld).xyz;
210         Объявляет — const float3 PointWorld1 = mul(float4(PointLocal[1], 1), LocalToTranslatedWorld).xyz;
211         Объявляет — const float3 PointWorld2 = mul(float4(PointLocal[2], 1), LocalToTranslatedWorld).xyz;
213         Объявляет — bool bHit = RayTriangleIntersection(Origin, Direction, PointWorld0, PointWorld1, PointWorld2, IntersectionT, Barycentrics);
216     Если (bHit && IntersectionT >= TMin && IntersectionT <= RayTCurrent)
218       Записывает в NaniteIntersectionResult.Barycentrics значение Barycentrics
219       Записывает в NaniteIntersectionResult.TriIndex значение TriIndex
220       Записывает в NaniteIntersectionResult.PageIndex значение PageIndex
221       Записывает в NaniteIntersectionResult.ClusterIndex значение BaseClusterIndex + ClusterIndex
223       Записывает в bIntersection значение true
224       Записывает в RayTCurrent значение IntersectionT
229 Возвращает bIntersection
```

<a id="sym-925485"></a>

## NaniteIntersection

Shaders/Private/Nanite/NaniteRayTrace.ush, строка 232 · function

```
bool NaniteIntersection(float3 Origin,float3 Direction,FInstanceSceneData InstanceData,FPrimitiveSceneData PrimitiveData,float CutError,float TMin,inout float RayTCurrent,out FNaniteIntersectionResult NaniteIntersectionResult)
```

AST · строки 232–313

```
234 Объявляет — float4x4 LocalToTranslatedWorld = DFHackToFloat(InstanceData.LocalToWorld);
235 Объявляет — float4x4 TranslatedWorldToLocal = DFHackToFloat(InstanceData.WorldToLocal);
237 Ветка препроцессора — #if LOCAL_SPACE_WITHOUT_MATRIX_MUL
238   Объявляет — const float3 InvScale = 0.5f / PrimitiveData.InstanceLocalBoundsExtent;
239   Объявляет — const float3 BoundsCenter = PrimitiveData.InstanceLocalBoundsCenter;
240   Ветка препроцессора — #else
241     Объявляет — const float3 InvScale = 1.0f;
242     Объявляет — const float3 BoundsCenter = 0.0f;
245 Ветка препроцессора — #if INTERSECTION_LOCAL_SPACE && !LOCAL_SPACE_WITHOUT_MATRIX_MUL
246   Записывает в Origin значение mul(float4(Origin, 1), TranslatedWorldToLocal).xyz
247   Записывает в Direction значение mul(float4(Direction, 0), TranslatedWorldToLocal).xyz
250 Объявляет — const int HierarchyOffset = InstanceData.NaniteHierarchyOffset;
251 Объявляет — const uint RuntimeResourceID = InstanceData.NaniteRuntimeResourceID;
253 Объявляет — bool bIntersection = false;
255 Записывает в NaniteIntersectionResult.NodeIntersectionCount значение 0
256 Записывает в NaniteIntersectionResult.ClusterIntersectionCount значение 0
257 Записывает в NaniteIntersectionResult.TriangleIntersectionCount значение 0
259 Объявляет — FSimpleStack Stack;
260 Вызывает Stack.Init()
261 Вызывает Stack.Push(0)
263 Цикл с условием — while (!Stack.Empty())
265   Объявляет — const uint NodeIndex = Stack.Pop();
267   Цикл — for (uint ChildIndex = 0; ChildIndex < NANITE_MAX_BVH_NODE_FANOUT; ++ChildIndex)
269     Объявляет — const FHierarchyNodeSlice HierarchyNodeSlice = GetHierarchyNodeSlice(GetHierarchyNodeOffset(HierarchyOffset, NodeIndex), ChildIndex);
271     Ветка препроцессора — #if TEST_BBOX
273       Объявляет — float3 BoxBoundsCenter = (HierarchyNodeSlice.BoxBoundsCenter - BoundsCenter) * InvScale;
274       Объявляет — float3 BoxBoundsExtent = (HierarchyNodeSlice.BoxBoundsExtent + PrimitiveData.MaxWPOExtent) * InvScale;
276       Объявляет — bool bBoxIntersection = RayAABBIntersection(Origin, Direction, BoxBoundsCenter, BoxBoundsExtent, TMin, RayTCurrent);
277       Ветка препроцессора — #else
278         Объявляет — const bool bBoxIntersection = true;
281     Операция — ++NaniteIntersectionResult.NodeIntersectionCount
283     Объявляет — bool bVisible = HierarchyNodeSlice.bEnabled;
284     Объявляет — bool bLoaded = HierarchyNodeSlice.bLoaded;
285     Объявляет — bool bShouldVisitChild = CutError < HierarchyNodeSlice.MaxParentLODError;
287     Если (!bVisible || !bLoaded || !bShouldVisitChild || !bBoxIntersection)
288       Переходит к следующей итерации — continue;
290     Если (HierarchyNodeSlice.bLeaf)
292       Объявляет — const uint NumClusters = HierarchyNodeSlice.NumChildren;
293       Объявляет — const uint PageIndex = HierarchyNodeSlice.ChildStartReference >> NANITE_MAX_CLUSTERS_PER_PAGE_BITS;
294       Объявляет — const uint BaseClusterIndex = HierarchyNodeSlice.ChildStartReference & NANITE_MAX_CLUSTERS_PER_PAGE_MASK;
295       Объявляет — const uint AssemblyTransformIndex = HierarchyNodeSlice.AssemblyTransformIndex;
298       Если (NaniteClustersIntersection( InstanceData, PageIndex, BaseClusterIndex, NumClusters, AssemblyTransformIndex, CutError, Origin, Direction, LocalToTranslatedWorld, InvScale, BoundsCenter, PrimitiveData.MaxWPOExtent, TMin, RayTCurrent, NaniteIntersectionResult))
303         Записывает в bIntersection значение true
306     Иначе
308       Вызывает Stack.Push(HierarchyNodeSlice.ChildStartReference)
312 Возвращает bIntersection
```

<a id="sym-925486"></a>

## PackCandidateNodeRT

Shaders/Private/Nanite/NaniteRayTracing.usf, строка 55 · function

```
uint4 PackCandidateNodeRT(FCandidateNodeRT Node)
```

AST · строки 55–71

```
58 Объявляет — uint4 RawData;
59 Записывает в RawData.x значение Node.NodeIndex
60 Ветка препроцессора — #if USE_REFERENCE_INSTANCES
61   Записывает в RawData.y значение Node.RequestIndex
62   Ветка препроцессора — #else
63     Записывает в RawData.y значение Node.InstanceId
65 Записывает в RawData.z значение 0
66 Записывает в RawData.w значение 0
68 Вызывает checkSlow(RawData.x != 0xFFFFFFFFu && RawData.y != 0xFFFFFFFFu)
70 Возвращает RawData
```

<a id="sym-925487"></a>

## UnpackCandidateNodeRT

Shaders/Private/Nanite/NaniteRayTracing.usf, строка 73 · function

```
FCandidateNodeRT UnpackCandidateNodeRT(uint4 RawData)
```

AST · строки 73–83

```
75 Объявляет — FCandidateNodeRT Node;
76 Записывает в Node.NodeIndex значение RawData.x
77 Ветка препроцессора — #if USE_REFERENCE_INSTANCES
78   Записывает в Node.RequestIndex значение RawData.y
79   Ветка препроцессора — #else
80     Записывает в Node.InstanceId значение RawData.y
82 Возвращает Node
```

<a id="sym-925488"></a>

## GetCandidateNodeSizeRT

Shaders/Private/Nanite/NaniteRayTracing.usf, строка 85 · function

```
uint GetCandidateNodeSizeRT()
```

AST · строки 85–85

```
85 Возвращает 8u
```

<a id="sym-925489"></a>

## LoadCandidateNodeDataRT

Shaders/Private/Nanite/NaniteRayTracing.usf, строка 87 · function

```
uint4 LoadCandidateNodeDataRT(RWByteAddressBuffer InNodes,uint NodeIndex)
```

AST · строки 87–91

```
89 Вызывает checkSlow(NodeIndex < MaxNodes)
90 Возвращает uint4(InNodes.Load2(NodeIndex * GetCandidateNodeSizeRT()), 0, 0)
```

<a id="sym-925490"></a>

## StoreCandidateNodeDataRT

Shaders/Private/Nanite/NaniteRayTracing.usf, строка 93 · function

```
void StoreCandidateNodeDataRT(RWByteAddressBuffer InNodes,uint NodeIndex,uint4 RawData)
```

AST · строки 93–97

```
95 Вызывает checkSlow(NodeIndex < MaxNodes)
96 Вызывает InNodes.Store2(NodeIndex * GetCandidateNodeSizeRT(), RawData.xy)
```

<a id="sym-925491"></a>

## StoreCandidateNodeRT

Shaders/Private/Nanite/NaniteRayTracing.usf, строка 99 · function

```
void StoreCandidateNodeRT(RWByteAddressBuffer InNodes,uint NodeIndex,FCandidateNodeRT Node)
```

AST · строки 99–103

```
101 Вызывает checkSlow(NodeIndex < MaxNodes)
102 Вызывает StoreCandidateNodeDataRT(InNodes, NodeIndex, PackCandidateNodeRT(Node))
```

<a id="sym-925492"></a>

## ClearCandidateNodeRT

Shaders/Private/Nanite/NaniteRayTracing.usf, строка 105 · function

```
void ClearCandidateNodeRT(RWByteAddressBuffer InNodes,uint NodeIndex)
```

AST · строки 105–109

```
107 Вызывает checkSlow(NodeIndex < MaxNodes)
108 Вызывает StoreCandidateNodeDataRT(InNodes, NodeIndex, 0xFFFFFFFFu)
```

<a id="sym-925493"></a>

## ShouldVisitChildInternal

Shaders/Private/Nanite/NaniteRayTracing.usf, строка 115 · function

```
bool ShouldVisitChildInternal(FNaniteView NaniteView,FInstanceSceneData InstanceData,FInstanceDynamicData DynamicData,FNodeCullingBounds Bounds,FHierarchyNodeSlice HierarchyNodeSlice,bool bOffscreen,inout float Priority)
```

AST · строки 115–152

```
125 Объявляет — float2 ProjectedEdgeScales;
126 Если (bOffscreen)
128   Записывает в ProjectedEdgeScales значение GetProjectedEdgeScales_Offscreen(NaniteView, InstanceData, DynamicData, Bounds.Sphere)
130 Иначе
132   Записывает в ProjectedEdgeScales значение GetProjectedEdgeScales(NaniteView, InstanceData, DynamicData, Bounds.Sphere)
134 Объявляет — float UniformScale = Bounds.MeshMinDeformScale * min3( InstanceData.NonUniformScale.x, InstanceData.NonUniformScale.y, InstanceData.NonUniformScale.z );
135 Объявляет — float Threshold = NaniteView.LODScale * UniformScale * HierarchyNodeSlice.MaxParentLODError;
136 Если ( ProjectedEdgeScales.x <= Threshold )
138   Записывает в Priority значение Threshold / ProjectedEdgeScales.x
146   Возвращает true
148 Иначе
150   Возвращает false
```

<a id="sym-925494"></a>

## FNaniteTraversalRayTracingStreamingCallback::Init

Shaders/Private/Nanite/NaniteRayTracing.usf, строка 172 · function

```
void FNaniteTraversalRayTracingStreamingCallback::Init(uint InChildIndex,uint InLocalNodeIndex,uint GroupNodeFetchIndex)
```

AST · строки 172–186

```
174 Объявляет — const uint4 NodeData = GetGroupNodeData(GroupNodeFetchIndex);
176 Записывает в CandidateNode значение UnpackCandidateNodeRT(NodeData)
178 Записывает в NaniteView значение UnpackNaniteView(PackedNaniteViews[0])
179 Записывает в OffscreenNaniteView значение UnpackNaniteView(PackedNaniteViews[1])
181 Ветка препроцессора — #if USE_REFERENCE_INSTANCES
182   Записывает в RequestData значение StreamingTraversalRequests[CandidateNode.RequestIndex]
183   Ветка препроцессора — #else
184     Записывает в InstanceData значение GetInstanceSceneDataUnchecked(CandidateNode.InstanceId)
```

<a id="sym-925495"></a>

## FNaniteTraversalRayTracingStreamingCallback::GetHierarchyNodeOffset

Shaders/Private/Nanite/NaniteRayTracing.usf, строка 188 · function

```
uint FNaniteTraversalRayTracingStreamingCallback::GetHierarchyNodeOffset()
```

AST · строки 188–195

```
190 Ветка препроцессора — #if USE_REFERENCE_INSTANCES
191   Возвращает ::GetHierarchyNodeOffset(RequestData.HierarchyOffset, CandidateNode.NodeIndex)
192   Ветка препроцессора — #else
193     Возвращает ::GetHierarchyNodeOffset(InstanceData.NaniteHierarchyOffset, CandidateNode.NodeIndex)
```

<a id="sym-925496"></a>

## FNaniteTraversalRayTracingStreamingCallback::ShouldVisitChild

Shaders/Private/Nanite/NaniteRayTracing.usf, строка 197 · function

```
bool FNaniteTraversalRayTracingStreamingCallback::ShouldVisitChild(FHierarchyNodeSlice HierarchyNodeSlice,bool bInVisible)
```

AST · строки 197–244

```
199 Записывает в bVisible значение bInVisible
201 Записывает в StreamingPriority значение 0.0f
202 Записывает в StreamingPriorityCategory значение 0
204 Вложенное определение — BRANCH
243 Возвращает bVisible
```

<a id="sym-925497"></a>

## FNaniteTraversalRayTracingStreamingCallback::OnPreProcessNodeBatch

Shaders/Private/Nanite/NaniteRayTracing.usf, строка 246 · function

```
void FNaniteTraversalRayTracingStreamingCallback::OnPreProcessNodeBatch(uint GroupIndex)
```

AST · строки 246–249

```
247 Пустое тело функции.
```

<a id="sym-925498"></a>

## FNaniteTraversalRayTracingStreamingCallback::OnPostNodeVisit

Shaders/Private/Nanite/NaniteRayTracing.usf, строка 251 · function

```
void FNaniteTraversalRayTracingStreamingCallback::OnPostNodeVisit(FHierarchyNodeSlice HierarchyNodeSlice)
```

AST · строки 251–261

```
253 Если (bVisible && HierarchyNodeSlice.bLeaf)
255   Ветка препроцессора — #if USE_REFERENCE_INSTANCES
256     Вызывает RequestPageRange(OutStreamingRequests, RequestData.RuntimeResourceID, HierarchyNodeSlice.ResourcePageRangeKey, StreamingPriorityCategory, StreamingPriority)
257     Ветка препроцессора — #else
258       Вызывает RequestPageRange(OutStreamingRequests, InstanceData.NaniteRuntimeResourceID, HierarchyNodeSlice.ResourcePageRangeKey, StreamingPriorityCategory, StreamingPriority)
```

<a id="sym-925499"></a>

## FNaniteTraversalRayTracingStreamingCallback::StoreChildNode

Shaders/Private/Nanite/NaniteRayTracing.usf, строка 263 · function

```
void FNaniteTraversalRayTracingStreamingCallback::StoreChildNode(uint StoreIndex,FHierarchyNodeSlice HierarchyNodeSlice)
```

AST · строки 263–274

```
265 Объявляет — FCandidateNodeRT Node;
266 Записывает в Node.NodeIndex значение HierarchyNodeSlice.ChildStartReference
267 Ветка препроцессора — #if USE_REFERENCE_INSTANCES
268   Записывает в Node.RequestIndex значение CandidateNode.RequestIndex
269   Ветка препроцессора — #else
270     Записывает в Node.InstanceId значение CandidateNode.InstanceId
273 Вызывает StoreCandidateNodeRT(Nodes, StoreIndex, Node)
```

<a id="sym-925500"></a>

## FNaniteTraversalRayTracingStreamingCallback::StoreCluster

Shaders/Private/Nanite/NaniteRayTracing.usf, строка 276 · function

```
void FNaniteTraversalRayTracingStreamingCallback::StoreCluster(uint StoreIndex,FHierarchyNodeSlice HierarchyNodeSlice,uint ClusterIndex)
```

AST · строки 276–279

```
277 Пустое тело функции.
```

<a id="sym-925501"></a>

## FNaniteTraversalRayTracingStreamingCallback::LoadPackedCluster

Shaders/Private/Nanite/NaniteRayTracing.usf, строка 281 · function

```
uint4 FNaniteTraversalRayTracingStreamingCallback::LoadPackedCluster(uint CandidateIndex)
```

AST · строки 281–285

```
283 Вызывает check(false)
284 Возвращает 0
```

<a id="sym-925502"></a>

## FNaniteTraversalRayTracingStreamingCallback::IsNodeDataReady

Shaders/Private/Nanite/NaniteRayTracing.usf, строка 287 · function

```
bool FNaniteTraversalRayTracingStreamingCallback::IsNodeDataReady(uint4 RawData)
```

AST · строки 287–290

```
289 Возвращает RawData.x != 0xFFFFFFFFu && RawData.y != 0xFFFFFFFFu && RawData.z != 0xFFFFFFFFu
```

<a id="sym-925503"></a>

## FNaniteTraversalRayTracingStreamingCallback::LoadCandidateNodeDataToGroup

Shaders/Private/Nanite/NaniteRayTracing.usf, строка 292 · function

```
bool FNaniteTraversalRayTracingStreamingCallback::LoadCandidateNodeDataToGroup(uint NodeIndex,uint GroupIndex,bool bCheckIfReady=true)
```

AST · строки 292–303

```
294 Объявляет — uint4 NodeData = LoadCandidateNodeDataRT(Nodes, NodeIndex);
296 Объявляет — bool bNodeReady = IsNodeDataReady(NodeData);
297 Если (!bCheckIfReady || bNodeReady)
299   Вызывает SetGroupNodeData(GroupIndex, NodeData)
302 Возвращает bNodeReady
```

<a id="sym-925504"></a>

## FNaniteTraversalRayTracingStreamingCallback::ClearCandidateNodeData

Shaders/Private/Nanite/NaniteRayTracing.usf, строка 305 · function

```
void FNaniteTraversalRayTracingStreamingCallback::ClearCandidateNodeData(uint NodeIndex)
```

Передаёт управление ClearCandidateNodeRT с аргументами Nodes, NodeIndex. Сам вызов записан как отдельная инструкция.

AST · строки 305–308

```
307 Вызывает ClearCandidateNodeRT(Nodes, NodeIndex)
```

<a id="sym-925505"></a>

## FNaniteTraversalRayTracingStreamingCallback::AddToClusterBatch

Shaders/Private/Nanite/NaniteRayTracing.usf, строка 310 · function

```
void FNaniteTraversalRayTracingStreamingCallback::AddToClusterBatch(uint BatchIndex,uint Num)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 310–313

```
312 Вызывает check(false)
```

<a id="sym-925506"></a>

## FNaniteTraversalRayTracingStreamingCallback::ClearClusterBatch

Shaders/Private/Nanite/NaniteRayTracing.usf, строка 315 · function

```
void FNaniteTraversalRayTracingStreamingCallback::ClearClusterBatch(uint BatchIndex)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 315–318

```
317 Вызывает check(false)
```

<a id="sym-925507"></a>

## FNaniteTraversalRayTracingStreamingCallback::LoadClusterBatch

Shaders/Private/Nanite/NaniteRayTracing.usf, строка 320 · function

```
uint FNaniteTraversalRayTracingStreamingCallback::LoadClusterBatch(uint BatchIndex)
```

AST · строки 320–324

```
322 Вызывает check(false)
323 Возвращает 0
```

<a id="sym-925508"></a>

## FNaniteTraversalRayTracingStreamingCallback::ProcessCluster

Shaders/Private/Nanite/NaniteRayTracing.usf, строка 326 · function

```
void FNaniteTraversalRayTracingStreamingCallback::ProcessCluster(uint4 PackedCluster)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 326–329

```
328 Вызывает check(false)
```

<a id="sym-925509"></a>

## StoreCandidateNodeRT

Shaders/Private/Nanite/NaniteRayTracing.usf, строка 372 · prototype

```
StoreCandidateNodeRT(Nodes,NodeOffset,Node)
```

Вхождение вызова · строки 372–372

```
372 В теле другой функции вызывается StoreCandidateNodeRT(Nodes, NodeOffset, Node). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925510"></a>

## Frustum

Shaders/Private/Nanite/NaniteRayTracing.usf, строка 433 · prototype

```
Cull. Frustum()
```

Реализация для этой записи пока не установлена.

<a id="sym-925511"></a>

## InterlockedMin

Shaders/Private/Nanite/NaniteRayTracing.usf, строка 458 · prototype

```
InterlockedMin(RWReferenceErrors[PrimitiveData.NaniteResourceID],ErrorUint)
```

Употребления имени в той же области · [строка 221](symbols-0919.md#sym-918530) · [строка 187](symbols-0920.md#sym-919401) · [строка 305](symbols-0920.md#sym-919405) · [строка 464](symbols-0920.md#sym-919423)

Комментарий исходника

```
TODO: Reduce using wave ops first when all threads are processing the same primitive
```

<a id="sym-925512"></a>

## TraceSVO

Shaders/Private/Nanite/NaniteSVO.ush, строка 18 · function

```
int TraceSVO(uint GroupThreadIndex,inout FRay Ray,ByteAddressBuffer NodeBuffer,uint NodesOffset,uint NodesNum,inout FRayCastCounters Counters)
```

AST с фрагментами · строки 18–218

```
20 Объявляет — const uint StackOffset = GroupThreadIndex * (MAX_LEVEL - 1) - 1;
21 Объявляет — const uint SVOWidth = 1u << ( MAX_LEVEL + 1 );
23 Ветка препроцессора — #if NODE_CACHE_SIZE
24   Объявляет — UNROLL for( uint i = 0;
25   Операция — i < NODE_CACHE_SIZE
25   Фрагмент с неоднозначным синтаксисом — i += THREADGROUP_SIZE )
27   Объявляет — const uint NodeIndex = GroupThreadIndex + i;
29   Объявляет — BRANCH if( NodeIndex >= NodesNum ) break;
33   Записывает в GroupNodes[ NodeIndex ] значение NodeBuffer.Load( NodesOffset + NodeIndex * 4 )
35   Ветка препроцессора — #if 0
38     Если ( !IsLeaf( Node ) )
40       Объявляет — uint ChildrenStart = Node >> 8;
41       Цикл с условием — while( Node & 7 )
43         Объявляет — uint ChildIndex = firstbithigh( Node & 7 );
44         Обновляет Node операцией ^= с 1 << ChildIndex
46         Записывает в GroupParents[ ChildrenStart + ChildIndex ] значение NodeIndex
51   Вызывает GroupMemoryBarrierWithGroupSync()
54 Объявляет — float3 Position = Ray.Origin + Ray.Direction * Ray.Time[0];
56 Объявляет — int FlipDirXOR = 0;
57 Если ( Ray.Direction.x < 0 )
57   Обновляет FlipDirXOR операцией |= с 1
57   Записывает в Position.x значение SVOWidth - Position.x
57   Записывает в Ray.Direction.x значение -Ray.Direction.x
58 Если ( Ray.Direction.y < 0 )
58   Обновляет FlipDirXOR операцией |= с 2
58   Записывает в Position.y значение SVOWidth - Position.y
58   Записывает в Ray.Direction.y значение -Ray.Direction.y
59 Если ( Ray.Direction.z < 0 )
59   Обновляет FlipDirXOR операцией |= с 4
59   Записывает в Position.z значение SVOWidth - Position.z
59   Записывает в Ray.Direction.z значение -Ray.Direction.z
61 Объявляет — float3 InvDir = rcp( Ray.Direction );
63 Объявляет — int3 VoxelPos = int3( Position );
65 Записывает в VoxelPos значение clamp( VoxelPos, 0, int( SVOWidth - 1 ) )
67 Объявляет — int LeafIndex = -1;
68 Объявляет — int Level = MAX_LEVEL;
70 Объявляет — uint RootIndex = NodesNum - 1;
71 Ветка препроцессора — #if NODE_CACHE_SIZE
72   Объявляет — uint Root = GroupNodes[ RootIndex ];
73   Ветка препроцессора — #else
74     Объявляет — uint Root = NodeBuffer.Load( NodesOffset + RootIndex * 4 );
77 Объявляет — uint Node = Root;
78 Цикл с условием — while(1)
80   Операция — Counters.Tests++
82   Объявляет — int3 NodePos = VoxelPos >> Level;
83   Объявляет — int3 ChildPos = NodePos & 1;
84   Объявляет — uint ChildIndex = ( ChildPos.x | (ChildPos.y << 1) | (ChildPos.z << 2) ) ^ FlipDirXOR;
85   Объявляет — uint ChildMask = Node & ( 1u << ChildIndex );
87   Если ( ChildMask )
89     Операция — Counters.StepIn++
92     Объявляет — uint ChildOffset = ( Node >> 8 ) + countbits( Node & ( ChildMask - 1 ) );
95     Если ( Level == 0 )
97       Записывает в LeafIndex значение ChildOffset
98       Выходит из ближайшего цикла или switch — break;
101     Ветка препроцессора — #if NODE_CACHE_SIZE
102       Записывает в Node значение GroupNodes[ ChildOffset ]
103       Ветка препроцессора — #else
104         Записывает в Node значение NodeBuffer.Load( NodesOffset + ChildOffset * 4 )
107     Операция — Level--
109     Записывает в GroupStack[ StackOffset + Level ] значение Node
110     Переходит к следующей итерации — continue;
113   Операция — Counters.Steps++
115   Объявляет — int3 PrevVoxelPos = VoxelPos;
117   Объявляет — int3 FarCorner = ( NodePos + 1 ) << Level;
118   Ветка препроцессора — #if 0
119     Объявляет — float3 ToFar = FarCorner - Position;
120     Объявляет — float3 StepTime = ToFar * InvDir;
121     Объявляет — float3 Step = float3( ToFar.x, Ray.Direction.yz * StepTime.x );
122     Если (StepTime.y < StepTime.x)
124       Записывает в StepTime.x значение StepTime.y
125       Записывает в Step.x значение Ray.Direction.x * StepTime.x
126       Записывает в Step.y значение ToFar.y
127       Записывает в Step.z значение Ray.Direction.z * StepTime.x
129     Если (StepTime.z < StepTime.x)
131       Записывает в StepTime.x значение StepTime.z
132       Записывает в Step.x значение Ray.Direction.x * StepTime.x
133       Записывает в Step.y значение Ray.Direction.y * StepTime.x
134       Записывает в Step.z значение ToFar.z
137     Обновляет Position операцией += с Step
138     Обновляет Ray.Time[0] операцией += с StepTime.x
140     Записывает в VoxelPos значение int3( Position )
141     Ветка препроцессора — #elif 0
142       Объявляет — float3 Step4 = FarCorner - Position - 1;
143       Объявляет — float3 Next = InvDir * Step4;
144       Объявляет — float3 Step = floor( 1.0 + min3( Next.x, Next.y, Next.z ) * Ray.Direction );
154       Записывает в Next значение Step * InvDir
155       Объявляет — float StepTime = min3( Next.x, Next.y, Next.z );
158       Обновляет VoxelPos операцией += с Step
159       Обновляет Position операцией += с StepTime * Ray.Direction
160       Обновляет Ray.Time[0] операцией += с StepTime
161       Ветка препроцессора — #elif 0
162         Объявляет — float3 NextTime = Ray.Time[0] + ( FarCorner - Position ) * InvDir;
163         Записывает в Ray.Time[0] значение min3( NextTime.x, NextTime.y, NextTime.z )
165         Записывает в Position значение Ray.Origin + Ray.Time[0] * Ray.Direction
168         Записывает в VoxelPos значение int3( Position )
169         Записывает в VoxelPos значение select( Ray.Time[0] == NextTime, FarCorner, VoxelPos )
170         Ветка препроцессора — #else
171           Объявляет — float3 ToFar = FarCorner - Position;
172           Объявляет — float3 Next = ToFar * InvDir;
173           Объявляет — float StepTime = min3( Next.x, Next.y, Next.z );
174           Обновляет Ray.Time[0] операцией += с StepTime
176           Ветка препроцессора — #if 0
177             Объявляет — float3 Step = StepTime * Ray.Direction;
178             Обновляет Position операцией += с select( Next == StepTime, ToFar, Step )
180             Записывает в VoxelPos значение int3( Position )
181             Ветка препроцессора — #else
182               Обновляет Position операцией += с StepTime * Ray.Direction
184               Записывает в VoxelPos значение int3( Position )
185               Записывает в VoxelPos значение select( Next == StepTime, FarCorner, VoxelPos )
189   Если ( Ray.Time[0] >= Ray.Time[1] )
190     Выходит из ближайшего цикла или switch — break;
192   Объявляет — int3 Diff = PrevVoxelPos ^ VoxelPos;
195   Объявляет — int NextLevel = firstbithigh( Diff.x | Diff.y | Diff.z );
196   Если ( NextLevel == Level )
197     Переходит к следующей итерации — continue;
198   Если ( NextLevel == MAX_LEVEL )
200     Записывает в Node значение Root
201     Выходит из ближайшего цикла или switch — break;
203   Иначе
203     Если ( NextLevel > MAX_LEVEL )
204       Выходит из ближайшего цикла или switch — break;
205   Записывает в Level значение NextLevel
207   Операция — Counters.StepOut++
209   Записывает в Node значение GroupStack[ StackOffset + Level ]
213 Если ( FlipDirXOR & 1 )
213   Записывает в Position.x значение SVOWidth - Position.x
213   Записывает в Ray.Direction.x значение -Ray.Direction.x
213 Операция — ;
214 Если ( FlipDirXOR & 2 )
214   Записывает в Position.y значение SVOWidth - Position.y
214   Записывает в Ray.Direction.y значение -Ray.Direction.y
214 Операция — ;
215 Если ( FlipDirXOR & 4 )
215   Записывает в Position.z значение SVOWidth - Position.z
215   Записывает в Ray.Direction.z значение -Ray.Direction.z
215 Операция — ;
217 Возвращает LeafIndex
```

<a id="sym-925513"></a>

## Store

Shaders/Private/Nanite/NaniteScatterUpdates.usf, строка 30 · prototype

```
DstBuffer. Store(Offset,Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-925514"></a>

## InterlockedOr

Shaders/Private/Nanite/NaniteScatterUpdates.usf, строка 34 · prototype

```
DstBuffer. InterlockedOr(Offset,Value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 216](symbols-0920.md#sym-919249) · [строка 1088](symbols-0921.md#sym-920887) · [строка 756](symbols-0923.md#sym-922883) · [строка 153](symbols-0924.md#sym-923487)

<a id="sym-925515"></a>

## InterlockedAnd

Shaders/Private/Nanite/NaniteScatterUpdates.usf, строка 38 · prototype

```
DstBuffer. InterlockedAnd(Offset,Value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 148](symbols-0924.md#sym-923487) · [строка 60](symbols-0924.md#sym-923522) · [строка 74](symbols-0925.md#sym-924455)

<a id="sym-925516"></a>

## GetInstanceSceneDataUnchecked

Shaders/Private/Nanite/NaniteSceneCommon.ush, строка 15 · function

```
FInstanceSceneData GetInstanceSceneDataUnchecked(inout FVisibleCluster VisibleCluster)
```

AST · строки 15–20

```
17 Объявляет — FInstanceSceneData InstanceData = GetInstanceSceneDataUnchecked( VisibleCluster.InstanceId );
19 Возвращает InstanceData
```

<a id="sym-925517"></a>

## CalculateInstanceDynamicData

Shaders/Private/Nanite/NaniteSceneCommon.ush, строка 22 · function

```
FInstanceDynamicData CalculateInstanceDynamicData(FNaniteView NaniteView,FInstanceSceneData InstanceData,bool bSetUpForCulling=false)
```

AST · строки 22–38

```
24 Объявляет — FInstanceDynamicData DynamicData;
25 Записывает в DynamicData.LocalToTranslatedWorld значение DFFastToTranslatedWorld(InstanceData.LocalToWorld, NaniteView.PreViewTranslation)
26 Если (bSetUpForCulling)
28   Записывает в DynamicData.PrevLocalToTranslatedWorld значение DFFastToTranslatedWorld(InstanceData.PrevLocalToWorld, NaniteView.PrevPreViewTranslationHZB)
30 Иначе
32   Записывает в DynamicData.PrevLocalToTranslatedWorld значение DFFastToTranslatedWorld(InstanceData.PrevLocalToWorld, NaniteView.PrevPreViewTranslation)
35 Записывает в DynamicData.bHasMoved значение GetSceneData().FrameNumber == InstanceData.LastUpdateSceneFrameNumber
37 Возвращает DynamicData
```

<a id="sym-925518"></a>

## GetAbsMaxMaterialDisplacement

Shaders/Private/Nanite/NaniteSceneCommon.ush, строка 40 · function

```
float GetAbsMaxMaterialDisplacement(FPrimitiveSceneData PrimitiveData)
```

AST · строки 40–47

```
42 Ветка препроцессора — #if DISABLE_DISPLACEMENT_BOUNDS
43   Возвращает 0.0f
44   Ветка препроцессора — #else
45     Возвращает max(-PrimitiveData.MinMaterialDisplacement, PrimitiveData.MaxMaterialDisplacement)
```

<a id="sym-925519"></a>

## GetMaxMaterialDisplacementExtent

Shaders/Private/Nanite/NaniteSceneCommon.ush, строка 49 · function

```
float GetMaxMaterialDisplacementExtent(FPrimitiveSceneData PrimitiveData,bool bFallbackRaster,bool bIsShadowPass)
```

AST · строки 49–54

```
51 Объявляет — const bool bDisplacementEnabled = !bFallbackRaster || bIsShadowPass || (PrimitiveData.PixelProgrammableDistanceSquared <= 0.0f && PrimitiveData.MaterialDisplacementFadeOutSize <= 0.0f);
53 Возвращает bDisplacementEnabled ? GetAbsMaxMaterialDisplacement(PrimitiveData) : 0.0f
```

<a id="sym-925520"></a>

## GetLocalMaxWPOExtent

Shaders/Private/Nanite/NaniteSceneCommon.ush, строка 56 · function

```
float3 GetLocalMaxWPOExtent(FPrimitiveSceneData PrimitiveData,FInstanceSceneData InstanceData,bool bEnableWPO=true)
```

AST · строки 56–60

```
58 Объявляет — const bool bHasAlwaysEvalWPOMaterial = (PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_HAS_ALWAYS_EVALUATE_WPO_MATERIALS) != 0;
59 Возвращает (bEnableWPO || bHasAlwaysEvalWPOMaterial) ? abs(PrimitiveData.MaxWPOExtent * InstanceData.InvNonUniformScale) : (float3)0
```

<a id="sym-925521"></a>

## IsValidBin

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 50 · function

```
bool IsValidBin(int BinIndex)
```

Результат определяет оператор >= для левого операнда BinIndex и правого операнда 0.

AST · строки 50–53

```
52 Возвращает BinIndex >= 0
```

<a id="sym-925522"></a>

## GetShadingBinMetaOffset

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 133 · function

```
uint GetShadingBinMetaOffset()
```

AST · строки 133–136

```
135 Возвращает ShadingGroupCount * 16
```

<a id="sym-925523"></a>

## GetShadingBinDataOffset

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 138 · function

```
uint GetShadingBinDataOffset()
```

AST · строки 138–141

```
140 Возвращает GetShadingBinMetaOffset() + ShadingBinCount * NANITE_SHADING_BIN_META_BYTES
```

<a id="sym-925524"></a>

## GetShadingBinMeta

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 143 · function

```
FNaniteShadingBinMeta GetShadingBinMeta(uint ShadingBin)
```

AST · строки 143–146

```
145 Возвращает OutShadingBinData.Load<FNaniteShadingBinMeta>(GetShadingBinMetaOffset() + ShadingBin * NANITE_SHADING_BIN_META_BYTES)
```

<a id="sym-925525"></a>

## PackShadingPixel

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 184 · function

```
uint PackShadingPixel(uint2 TopLeft,uint2 VRSShift,uint WriteMask)
```

AST · строки 184–202

```
194 Вызывает checkSlow(VRSShift.x == 0u || (TopLeft.x & 1u) == 0u)
195 Вызывает checkSlow(VRSShift.y == 0u || (TopLeft.y & 1u) == 0u)
196 Вызывает checkSlow(WriteMask < (1u << (2 + VRSShift.x + VRSShift.y)))
198 Объявляет — uint PackedElement = WriteMask;
199 Записывает в PackedElement значение ((PackedElement << 14) | TopLeft.y) >> VRSShift.y
200 Записывает в PackedElement значение ((PackedElement << 14) | TopLeft.x) >> VRSShift.x
201 Возвращает (VRSShift.y << 31) | (VRSShift.x << 30) | PackedElement
```

<a id="sym-925526"></a>

## PackShadingQuad

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 204 · function

```
uint2 PackShadingQuad(uint2 TopLeft,uint2 VRSShift,uint WriteMask)
```

AST · строки 204–210

```
206 Объявляет — uint2 Packed;
207 Записывает в Packed.x значение (VRSShift.y << 29) | (VRSShift.x << 28) | (TopLeft.y << 14) | TopLeft.x
208 Записывает в Packed.y значение WriteMask
209 Возвращает Packed
```

<a id="sym-925527"></a>

## ConvertQuadCoverageMaskToWriteMask

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 212 · function

```
uint ConvertQuadCoverageMaskToWriteMask(uint Coverage)
```

AST · строки 212–218

```
214 Объявляет — uint WriteMask = Coverage;
215 Записывает в WriteMask значение WriteMask | (WriteMask << 3)
216 Записывает в WriteMask значение WriteMask | (WriteMask << 6)
217 Возвращает WriteMask & 0x1111u
```

<a id="sym-925528"></a>

## UpdateVRSActiveAndWriteMasks

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 220 · function

```
void UpdateVRSActiveAndWriteMasks(uint ActiveMask,uint2 VRSShift,inout int4 ShadingBins,inout uint WriteMasks)
```

AST · строки 220–239

```
225 Объявляет — const bool bHalfX = (VRSShift.x != 0u);
226 Объявляет — const bool bHalfY = (VRSShift.y != 0u);
227 Объявляет — const bool bHalfXY = bHalfX && bHalfY;
229 Записывает в WriteMasks значение (ActiveMask * 0x1111u) & 0x8421
231 Если (bHalfX && ShadingBins.x == ShadingBins.y)
231   Записывает в ShadingBins.y значение INVALID_BIN1
231   Обновляет WriteMasks операцией |= с 0x0002
232 Если (bHalfY && ShadingBins.x == ShadingBins.z)
232   Записывает в ShadingBins.z значение INVALID_BIN2
232   Обновляет WriteMasks операцией |= с 0x0004
233 Если (bHalfXY && ShadingBins.x == ShadingBins.w)
233   Записывает в ShadingBins.w значение INVALID_BIN3
233   Обновляет WriteMasks операцией |= с 0x0008
235 Если (bHalfXY && ShadingBins.y == ShadingBins.z)
235   Записывает в ShadingBins.z значение INVALID_BIN2
235   Обновляет WriteMasks операцией |= с 0x0040
236 Если (bHalfY && ShadingBins.y == ShadingBins.w)
236   Записывает в ShadingBins.w значение INVALID_BIN3
236   Обновляет WriteMasks операцией |= с 0x0080
238 Если (bHalfX && ShadingBins.z == ShadingBins.w)
238   Записывает в ShadingBins.w значение INVALID_BIN3
238   Обновляет WriteMasks операцией |= с 0x0800
```

<a id="sym-925529"></a>

## IsFullTile

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 241 · function

```
bool IsFullTile(bool bFullQuad)
```

AST с фрагментами · строки 241–255

```
243 Объявляет — BRANCH if (WaveGetLaneCount() >= BINNING_THREADS_PER_SHADING_TILE)
246 Объявляет — const uint WaveLaneIndex = WaveGetLaneIndex();
247 Объявляет — const uint ShadingTileFirstThread = WaveLaneIndex & ~(BINNING_THREADS_PER_SHADING_TILE - 1u) & 31u;
249 Объявляет — const uint2 Ballot = WaveBallot(bFullQuad);
250 Объявляет — const uint Mask = BitFieldMaskU32(BINNING_THREADS_PER_SHADING_TILE, ShadingTileFirstThread);
252 Возвращает ((WaveLaneIndex >= 32 ? Ballot.y : Ballot.x) & Mask) == Mask
254 Возвращает false
```

<a id="sym-925530"></a>

## AllocateElements

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 258 · function

```
void AllocateElements(uint Bin,uint ThreadIndex,uint QuadFullTileCount,uint QuadLooseCount,inout uint FullTileDataOffset,inout uint LooseDataOffset)
```

AST с фрагментами · строки 258–334

```
260 Объявляет — uint WaveFullTileCount;
261 Объявляет — uint WaveLooseCount;
262 Объявляет — uint WaveFullTileCount_LooseCount;
263 Объявляет — uint PrefixFullTileCount_LooseCount;
265 Если (bQuadMode)
267   Записывает в WaveFullTileCount значение WaveActiveCountBits(QuadFullTileCount != 0)
268   Записывает в WaveLooseCount значение WaveActiveCountBits(QuadLooseCount != 0)
270   Записывает в FullTileDataOffset значение WavePrefixCountBits(QuadFullTileCount != 0)
271   Записывает в LooseDataOffset значение WavePrefixCountBits(QuadLooseCount != 0)
273   Записывает в WaveFullTileCount_LooseCount значение (WaveLooseCount << 16) | WaveFullTileCount
274   Записывает в PrefixFullTileCount_LooseCount значение (LooseDataOffset << 16) | FullTileDataOffset
276 Иначе
278   Объявляет — const uint FullTileCount_LooseCount = (QuadLooseCount << 16) | QuadFullTileCount;
280   Записывает в PrefixFullTileCount_LooseCount значение WavePrefixSum(FullTileCount_LooseCount)
281   Записывает в WaveFullTileCount_LooseCount значение WaveReadLaneAt(PrefixFullTileCount_LooseCount + FullTileCount_LooseCount, WaveGetLaneCount() - 1u)
284   Записывает в WaveFullTileCount значение (WaveFullTileCount_LooseCount & 0xFFFFu)
285   Записывает в WaveLooseCount значение (WaveFullTileCount_LooseCount >> 16)
287   Записывает в FullTileDataOffset значение (PrefixFullTileCount_LooseCount & 0xFFFFu)
288   Записывает в LooseDataOffset значение (PrefixFullTileCount_LooseCount >> 16)
291 Объявляет — uint TotalElements;
292 Если (bSingleWave)
294   Объявляет — uint WaveFullTileOffset = 0;
295   Объявляет — uint WaveLooseOffset = 0;
296   Вложенное определение — BRANCH
302   Обновляет FullTileDataOffset операцией += с WaveReadLaneFirst(WaveFullTileOffset)
303   Обновляет LooseDataOffset операцией += с WaveReadLaneFirst(WaveLooseOffset)
305   Записывает в TotalElements значение WaveFullTileCount + WaveLooseCount
307 Иначе
309   Объявляет — uint WaveFullTileOffset_LooseOffset = 0;
311   Вложенное определение — BRANCH
316   Вызывает GroupMemoryBarrierWithGroupSync()
318   Объявляет — const uint TotalFullTileCount = GroupFullTileCount_LooseCount & 0xFFFF;
319   Объявляет — const uint TotalLooseCount = GroupFullTileCount_LooseCount >> 16;
320   Записывает в TotalElements значение TotalFullTileCount + TotalLooseCount
322   Объявляет — BRANCH if (ThreadIndex == 0)
325   Вызывает InterlockedAdd(OutShadingBinScatterCounters[Bin].FullTileElementCount, TotalFullTileCount, GroupFullTileOffset)
326   Вызывает InterlockedAdd(OutShadingBinScatterCounters[Bin].LooseElementCount, TotalLooseCount, GroupLooseOffset)
328   Вызывает GroupMemoryBarrierWithGroupSync()
330   Обновляет FullTileDataOffset операцией += с GroupFullTileOffset + (WaveReadLaneFirst(WaveFullTileOffset_LooseOffset) & 0xFFFFu)
331   Обновляет LooseDataOffset операцией += с GroupLooseOffset + (WaveReadLaneFirst(WaveFullTileOffset_LooseOffset) >> 16)
332   Вызывает GroupMemoryBarrierWithGroupSync()
```

<a id="sym-925531"></a>

## BinScalarization

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 337 · function

```
void BinScalarization(FTask Task,int4 ShadingBins,uint ThreadIndex)
```

AST · строки 337–395

```
339 Если (bGroupUniform)
341   Цикл с условием — while (true)
343     Объявляет — const int MaxBin = max(max3(ShadingBins.x, ShadingBins.y, ShadingBins.z), ShadingBins.w);
345     Вызывает GroupMemoryBarrierWithGroupSync()
346     Если (ThreadIndex == 0)
348       Записывает в GroupVotedBin значение INVALID_BIN0
349       Записывает в GroupFullTileCount_LooseCount значение 0u
351     Вызывает GroupMemoryBarrierWithGroupSync()
352     Если (IsValidBin(MaxBin))
354       Если (WaveIsFirstLane())
356         Вызывает InterlockedMax(GroupVotedBin, MaxBin)
359     Вызывает GroupMemoryBarrierWithGroupSync()
360     Объявляет — const int VotedBin = GroupVotedBin;
361     Если (!IsValidBin(VotedBin))
362       Выходит из ближайшего цикла или switch — break;
364     Если (!bAllowInactiveLanes || IsValidBin(MaxBin))
366       Вызывает Task.ProcessBin(ShadingBins, VotedBin, MaxBin, ThreadIndex)
370 Иначе
372   Объявляет — int MaxBin = max(max3(ShadingBins.x, ShadingBins.y, ShadingBins.z), ShadingBins.w);
373   Цикл с условием — while (WaveActiveAnyTrue(IsValidBin(MaxBin)))
375     Если (bAllowInactiveLanes)
377       Если (IsValidBin(MaxBin))
379         Объявляет — const int VotedBin = WaveReadLaneFirst(MaxBin);
380         Вызывает Task.ProcessBin(ShadingBins, VotedBin, MaxBin, ThreadIndex)
383     Иначе
385       Объявляет — uint2 Mask = WaveBallot(IsValidBin(MaxBin));
386       Объявляет — const uint BitIndex = Mask.x ? firstbitlow(Mask.x) : (firstbitlow(Mask.y) + 32u);
387       Объявляет — const int VotedBin = WaveReadLaneAt(MaxBin, BitIndex);
388       Вызывает Task.ProcessBin(ShadingBins, VotedBin, MaxBin, ThreadIndex)
390     Записывает в MaxBin значение max(max3(ShadingBins.x, ShadingBins.y, ShadingBins.z), ShadingBins.w)
394 Вызывает Task.Finish(ShadingBins)
```

<a id="sym-925532"></a>

## FCountPixelsTask::ProcessBin

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 399 · function

```
void FCountPixelsTask::ProcessBin(inout int4 ShadingBins,int VotedBin,uint LaneBin,uint ThreadIndex)
```

AST с фрагментами · строки 399–415

```
401 Объявляет — uint WavePixelCount = 0;
402 Объявляет — UNROLL for (uint i = 0u;
403 Операция — i < 4u
403 Фрагмент с неоднозначным синтаксисом — ++i)
405 Объявляет — const bool bMatch = (ShadingBins[i] == VotedBin);
406 Записывает в ShadingBins[i] значение bMatch ? (INVALID_BIN0 - i) : ShadingBins[i]
407 Обновляет WavePixelCount операцией += с WaveActiveCountBits(bMatch)
410 Если (WaveIsFirstLane())
413   Вызывает InterlockedAdd(OutShadingBinScatterCounters[VotedBin].LooseElementCount, WavePixelCount)
```

<a id="sym-925533"></a>

## FCountPixelsTask::Finish

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 417 · function

```
void FCountPixelsTask::Finish(int4 ShadingBins)
```

Границы Ctags · строки 417–417

```
417 Пустое тело функции.
```

<a id="sym-925534"></a>

## FScatterPixelsTask::Init

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 430 · function

```
void FScatterPixelsTask::Init(uint2 InQuadTLCoord,uint2 InVRSShift,uint InWriteMasks)
```

AST · строки 430–435

```
432 Записывает в QuadTLCoord значение InQuadTLCoord
433 Записывает в VRSShift значение InVRSShift
434 Записывает в WriteMasks значение InWriteMasks
```

<a id="sym-925535"></a>

## FScatterPixelsTask::ProcessBin

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 437 · function

```
void FScatterPixelsTask::ProcessBin(inout int4 ShadingBins,int VotedBin,int LaneBin,uint ThreadIndex)
```

AST с фрагментами · строки 437–505

```
439 Объявляет — const uint WaveLaneIndex = WaveGetLaneIndex();
441 Объявляет — uint PixelCount = 0;
443 Объявляет — bool4 bBinMatch;
444 Объявляет — UNROLL for (uint i = 0u;
445 Операция — i < 4u
445 Фрагмент с неоднозначным синтаксисом — ++i)
447 Записывает в bBinMatch[i] значение (ShadingBins[i] == VotedBin)
448 Обновляет PixelCount операцией += с bBinMatch[i] ? 1 : 0
451 Объявляет — const bool bFullTile = IsFullTile(PixelCount == 4);
453 Объявляет — const bool bWriteFullTile = ( bFullTile && (PixelCount != 0u));
454 Объявляет — const bool bWriteLoose = (!bFullTile && (PixelCount != 0u));
456 Объявляет — const uint FullTileCount = bWriteFullTile ? 4u : 0u;
457 Объявляет — const uint LooseCount = bWriteLoose ? PixelCount : 0u;
459 Объявляет — uint FullTileDataOffset;
460 Объявляет — uint LooseDataOffset;
461 Вызывает AllocateElements<bSingleWave, false>(VotedBin, ThreadIndex, FullTileCount, LooseCount, FullTileDataOffset, LooseDataOffset)
463 Объявляет — uint PixelOffset;
464 Если (bFullTile)
466   Записывает в PixelOffset значение FullTileDataOffset
468 Иначе
470   Записывает в PixelOffset значение ShadingBinScatterRanges[VotedBin].RangeNum - LooseDataOffset - PixelCount
473 Объявляет — const uint DataWriteOffset = GetShadingBinDataOffset() + (ShadingBinScatterRanges[VotedBin].RangeStart + PixelOffset) * 4u;
476 Объявляет — uint WriteOffsetEncodedAsBinIndex = (INVALID_BIN3 - 1) - DataWriteOffset;
478 Объявляет — UNROLL for (uint i = 0;
479 Операция — i < 4
479 Фрагмент с неоднозначным синтаксисом — i++)
481 Если (bBinMatch[i])
483   Записывает в ShadingBins[i] значение WriteOffsetEncodedAsBinIndex
484   Обновляет WriteOffsetEncodedAsBinIndex операцией -= с 4
488 Ветка препроцессора — #if BINDLESS
491   Объявляет — const uint PixelOffsetRoundedUp = (PixelOffset + COMPUTE_MATERIAL_GROUP_SIZE - 1u) & ~(COMPUTE_MATERIAL_GROUP_SIZE - 1u);
493   Если (PixelOffsetRoundedUp - PixelOffset < PixelCount)
496     Объявляет — const uint GroupIndex = OutShadingBinData.Load(GetShadingBinMetaOffset() + (VotedBin * NANITE_SHADING_BIN_META_BYTES) + NANITE_SHADING_BIN_META_SHADING_GROUP_OFFSET);
497     Объявляет — uint BinFirstThreadGroup = OutShadingBinData.Load(GetShadingBinMetaOffset() + (VotedBin * NANITE_SHADING_BIN_META_BYTES) + NANITE_SHADING_BIN_META_FIRST_THREAD_GROUP);
498     Обновляет BinFirstThreadGroup операцией += с OutShadingBinData.Load(GroupIndex * 16)
500     Объявляет — const uint LocalGroupIndex = PixelOffsetRoundedUp >> COMPUTE_MATERIAL_GROUP_SIZE_BITS;
501     Записывает в OutThreadGroupData[BinFirstThreadGroup + LocalGroupIndex] значение VotedBin
```

<a id="sym-925536"></a>

## FScatterPixelsTask::Finish

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 507 · function

```
void FScatterPixelsTask::Finish(int4 ShadingBins)
```

AST с фрагментами · строки 507–524

```
509 Объявляет — const uint2 VRSMask = 0xFFFFFFFFu << VRSShift;
511 Объявляет — UNROLL for (uint PixelIndex = 0;
512 Операция — PixelIndex < 4
512 Фрагмент с неоднозначным синтаксисом — PixelIndex++)
514 Объявляет — const uint BinIndex = ShadingBins[PixelIndex];
515 Если (BinIndex < INVALID_BIN3)
517   Объявляет — const uint DataWriteOffset = (INVALID_BIN3 - 1) - BinIndex;
518   Объявляет — const uint2 PixelCoord = QuadTLCoord + uint2(PixelIndex & 1u, PixelIndex >> 1);
519   Объявляет — const uint2 CoarsePixelTL = PixelCoord & VRSMask;
520   Объявляет — const uint WriteMask = BitFieldExtractU32(WriteMasks, 4, PixelIndex * 4);
521   Вызывает OutShadingBinData.Store(DataWriteOffset, PackShadingPixel(CoarsePixelTL, VRSShift, WriteMask))
```

<a id="sym-925537"></a>

## FCountQuadsTask::Init

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 534 · function

```
void FCountQuadsTask::Init(bool bInWaveQuadVRS,uint InShadingRate)
```

AST · строки 534–538

```
536 Записывает в bWaveQuadVRS значение bInWaveQuadVRS
537 Записывает в ShadingRate значение InShadingRate
```

<a id="sym-925538"></a>

## FCountQuadsTask::ProcessBin

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 540 · function

```
void FCountQuadsTask::ProcessBin(inout int4 ShadingBins,int VotedBin,int LaneBin,uint ThreadIndex)
```

AST с фрагментами · строки 540–578

```
542 Объявляет — bool bWriteQuad = false;
543 Объявляет — UNROLL for (uint i = 0u;
544 Операция — i < 4u
544 Фрагмент с неоднозначным синтаксисом — ++i)
546 Объявляет — const bool bMatch = (ShadingBins[i] == VotedBin);
547 Записывает в ShadingBins[i] значение bMatch ? (INVALID_BIN0 - i) : ShadingBins[i]
548 Обновляет bWriteQuad операцией |= с bMatch
551 Вложенное определение — BRANCH
569 Если (bWriteQuad)
571   Объявляет — const uint AddCount = WaveActiveCountBits(true);
572   Если (WaveIsFirstLane())
575     Вызывает InterlockedAdd(OutShadingBinScatterCounters[VotedBin].LooseElementCount, AddCount)
```

<a id="sym-925539"></a>

## FCountQuadsTask::Finish

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 580 · function

```
void FCountQuadsTask::Finish(int4 ShadingBins)
```

Границы Ctags · строки 580–580

```
580 Пустое тело функции.
```

<a id="sym-925540"></a>

## FScatterQuadsTask::Init

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 594 · function

```
void FScatterQuadsTask::Init(bool bInWaveQuadVRS,uint2 InQuadTLCoord,uint2 InVRSShift,uint InShadingRate,uint InWriteMasks)
```

AST · строки 594–601

```
596 Записывает в bWaveQuadVRS значение bInWaveQuadVRS
597 Записывает в QuadTLCoord значение InQuadTLCoord
598 Записывает в VRSShift значение InVRSShift
599 Записывает в ShadingRate значение InShadingRate
600 Записывает в WriteMasks значение InWriteMasks
```

<a id="sym-925541"></a>

## FScatterQuadsTask::ProcessBin

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 603 · function

```
void FScatterQuadsTask::ProcessBin(inout int4 ShadingBins,int VotedBin,int LaneBin,uint ThreadIndex)
```

AST с фрагментами · строки 603–708

```
605 Объявляет — uint OutputWriteMask = 0u;
606 Объявляет — UNROLL for (uint i = 0u;
607 Операция — i < 4u
607 Фрагмент с неоднозначным синтаксисом — ++i)
609 Объявляет — const bool bMatch = (ShadingBins[i] == VotedBin);
610 Записывает в ShadingBins[i] значение bMatch ? (INVALID_BIN0 - i) : ShadingBins[i]
611 Обновляет OutputWriteMask операцией |= с (bMatch ? (1u << (i * 4)) : 0u)
614 Объявляет — const bool bFullTile = IsFullTile(OutputWriteMask == 0x1111u);
616 Объявляет — const uint WaveLaneIndex = WaveGetLaneIndex();
617 Объявляет — const uint BlockThreadIndex = WaveLaneIndex & 3u;
618 Объявляет — const uint BlockFirstThread = WaveLaneIndex & 28u;
620 Объявляет — BRANCH if(bWaveQuadVRS && WaveActiveAnyTrue(ShadingRate != D3D12_SHADING_RATE_1X1))
624 Объявляет — uint QuadMask = WriteMasks & (OutputWriteMask * 0xFu);
627 Обновляет QuadMask операцией |= с QuadMask >> 8
628 Обновляет QuadMask операцией |= с QuadMask >> 4
629 Обновляет QuadMask операцией &= с 0xF
632 Объявляет — const uint BlockShift = (BlockThreadIndex * 4);
633 Объявляет — uint BlockMask = QuadMask << BlockShift;
635 Обновляет BlockMask операцией |= с QuadReadAcrossX(BlockMask)
636 Обновляет BlockMask операцией |= с QuadReadAcrossY(BlockMask)
638 Объявляет — const uint ShiftedBlockMask = BlockMask >> BlockShift;
641 Если (ShadingRate == D3D12_SHADING_RATE_2X2)
643   Записывает в OutputWriteMask значение BlockThreadIndex ? 0 : BlockMask
645 Иначе
645   Если (ShadingRate == D3D12_SHADING_RATE_2X1)
647     Записывает в OutputWriteMask значение (BlockThreadIndex & 1) ? 0u : ShiftedBlockMask
648     Записывает в OutputWriteMask значение (OutputWriteMask & 0x0033u) | ((OutputWriteMask << 6) & 0x3300u)
650   Иначе
650     Если (ShadingRate == D3D12_SHADING_RATE_1X2)
652       Записывает в OutputWriteMask значение (BlockThreadIndex & 2) ? 0u : ShiftedBlockMask
653       Записывает в OutputWriteMask значение (OutputWriteMask & 0x0505u) | ((OutputWriteMask << 3) & 0x5050u)
657 Объявляет — const bool bWriteQuad = (OutputWriteMask != 0u);
658 Объявляет — const bool bWriteFullTile = (bFullTile && bWriteQuad);
659 Объявляет — const bool bWriteLoose = (!bFullTile && bWriteQuad);
661 Объявляет — uint FullTileDataOffset;
662 Объявляет — uint LooseDataOffset;
664 Вызывает AllocateElements<bSingleWave, true>(VotedBin, ThreadIndex, bWriteFullTile ? 1 : 0, bWriteLoose ? 1 : 0, FullTileDataOffset, LooseDataOffset)
666 Если (bWriteQuad)
668   Объявляет — const uint RangeStart = ShadingBinScatterRanges[VotedBin].RangeStart;
669   Объявляет — const uint RangeNum = ShadingBinScatterRanges[VotedBin].RangeNum;
671   Объявляет — const uint2 PackedShadingQuad = PackShadingQuad(QuadTLCoord, VRSShift, OutputWriteMask);
673   Вложенное определение — BRANCH
678   Операция — else { OutShadingBinData.Store2(GetShadingBinDataOffset() + ((RangeStart + RangeNum) * 4u - LooseDataOffset * 8u - 8u), PackedShadingQuad)
683 Ветка препроцессора — #if BINDLESS
686   Объявляет — const uint QuadOffset = bWriteFullTile ? FullTileDataOffset : (RangeNum/2 - LooseDataOffset - 1u);
687   Если ((QuadOffset & (COMPUTE_MATERIAL_GROUP_SIZE/4 - 1u)) == 0)
690     Объявляет — const uint GroupIndex = OutShadingBinData.Load(GetShadingBinMetaOffset() + (VotedBin * NANITE_SHADING_BIN_META_BYTES) + NANITE_SHADING_BIN_META_SHADING_GROUP_OFFSET);
691     Объявляет — uint BinFirstThreadGroup = OutShadingBinData.Load(GetShadingBinMetaOffset() + (VotedBin * NANITE_SHADING_BIN_META_BYTES) + NANITE_SHADING_BIN_META_FIRST_THREAD_GROUP);
692     Обновляет BinFirstThreadGroup операцией += с OutShadingBinData.Load(GroupIndex * 16)
694     Объявляет — const uint LocalGroupIndex = QuadOffset >> (COMPUTE_MATERIAL_GROUP_SIZE_BITS - 2);
695     Записывает в OutThreadGroupData[BinFirstThreadGroup + LocalGroupIndex] значение VotedBin
700 Ветка препроцессора — #if GATHER_STATS
701   Объявляет — const uint NumHelpers = 4 - ((OutputWriteMask & 0x000Fu) != 0u) - ((OutputWriteMask & 0x00F0u) != 0u) - ((OutputWriteMask & 0x0F00u) != 0u) - ((OutputWriteMask & 0xF000u) != 0u);
705   Вызывает WaveInterlockedAdd(OutShadingBinStats[0].TotalHelperCount, NumHelpers)
```

<a id="sym-925542"></a>

## FScatterQuadsTask::Finish

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 710 · function

```
void FScatterQuadsTask::Finish(int4 ShadingBins)
```

AST · строки 710–710

```
710 Пустое тело функции.
```

<a id="sym-925543"></a>

## BinShadingQuad

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 716 · function

```
void BinShadingQuad(uint2 Coord,uint ThreadIndex)
```

AST с фрагментами · строки 716–939

```
718 Объявляет — const uint2 QuadTLCoord = uint2(Coord << 1u) + DispatchOffsetTL;
720 Объявляет — const bool4 ValidMask = bool4( QuadTLCoord.x >= ViewRect.x && QuadTLCoord.x < ViewRect.z, QuadTLCoord.y >= ViewRect.y && QuadTLCoord.y < ViewRect.w, QuadTLCoord.x + 1u >= ViewRect.x && QuadTLCoord.x + 1u < ViewRect.z, QuadTLCoord.y + 1u >= ViewRect.y && QuadTLCoord.y + 1u < ViewRect.w );
727 Объявляет — const uint4 QuadShadingMask = uint4( all(ValidMask.xy) ? ShadingMask[QuadTLCoord + uint2(0, 0)] : 0u, all(ValidMask.zy) ? ShadingMask[QuadTLCoord + uint2(1, 0)] : 0u, all(ValidMask.xw) ? ShadingMask[QuadTLCoord + uint2(0, 1)] : 0u, all(ValidMask.zw) ? ShadingMask[QuadTLCoord + uint2(1, 1)] : 0u);
732 Объявляет — const FShadingMask ShadingMask[4] = { UnpackShadingMask(QuadShadingMask.x), UnpackShadingMask(QuadShadingMask.y), UnpackShadingMask(QuadShadingMask.z), UnpackShadingMask(QuadShadingMask.w) };
737 Объявляет — const bool4 ValidPixels = bool4( ShadingMask[0].bIsNanitePixel, ShadingMask[1].bIsNanitePixel, ShadingMask[2].bIsNanitePixel, ShadingMask[3].bIsNanitePixel);
742 Объявляет — const uint ActiveMask = PackQuadMask(ValidPixels);
744 Объявляет — BRANCH if (SHADING_BIN_SCATTER && !bSingleWave)
747 Если (ThreadIndex == 0)
747   Записывает в GroupEarlyOut значение 1
748 Вызывает GroupMemoryBarrierWithGroupSync()
750 Если (ActiveMask != 0)
752   Если (WaveIsFirstLane())
754     Записывает в GroupEarlyOut значение 0
758 Вызывает GroupMemoryBarrierWithGroupSync()
760 Если (GroupEarlyOut != 0)
763   Завершает вызов без значения
766 Операция — else { if (!WaveActiveAnyTrue((ActiveMask | DummyZero) != 0)) { // Quad is entirely non-Nanite or out of bounds. return; } }
775 Объявляет — const uint WaveLaneIndex = WaveGetLaneIndex();
776 Объявляет — const uint BlockThreadIndex = WaveLaneIndex & 3u;
777 Объявляет — const uint BlockFirstThread = WaveLaneIndex & 28u;
779 Объявляет — const uint4 MaterialFlagValues = uint4( ValidPixels.x ? GetShadingBinMeta(ShadingMask[0].ShadingBin).MaterialFlags : 0u, ValidPixels.y ? GetShadingBinMeta(ShadingMask[1].ShadingBin).MaterialFlags : 0u, ValidPixels.z ? GetShadingBinMeta(ShadingMask[2].ShadingBin).MaterialFlags : 0u, ValidPixels.w ? GetShadingBinMeta(ShadingMask[3].ShadingBin).MaterialFlags : 0u);
784 Объявляет — const FNaniteMaterialFlags MaterialFlags[4] = { UnpackNaniteMaterialFlags(MaterialFlagValues.x), UnpackNaniteMaterialFlags(MaterialFlagValues.y), UnpackNaniteMaterialFlags(MaterialFlagValues.z), UnpackNaniteMaterialFlags(MaterialFlagValues.w) };
789 Ветка препроцессора — #if VARIABLE_SHADING_RATE
790   Объявляет — uint PixelShadingRate = clamp(ShadingRateImage[QuadTLCoord.xy >> ShadingRateTileSizeBits] & 0xFu, D3D12_SHADING_RATE_1X1, D3D12_SHADING_RATE_2X2);
792   Если ((ValidPixels.x && !MaterialFlags[0].bAllowVRS) || (ValidPixels.y && !MaterialFlags[1].bAllowVRS) || (ValidPixels.z && !MaterialFlags[2].bAllowVRS) || (ValidPixels.w && !MaterialFlags[3].bAllowVRS))
796     Записывает в PixelShadingRate значение D3D12_SHADING_RATE_1X1
798   Объявляет — const bool bWavePixelVRS = WaveActiveAnyTrue(PixelShadingRate != D3D12_SHADING_RATE_1X1);
800   Объявляет — bool bWaveQuadVRS = false;
801   Объявляет — uint QuadShadingRate = PixelShadingRate;
802   Вложенное определение — BRANCH
814   Ветка препроцессора — #else
815     Объявляет — const uint PixelShadingRate = D3D12_SHADING_RATE_1X1;
816     Объявляет — const uint QuadShadingRate = D3D12_SHADING_RATE_1X1;
817     Объявляет — const bool bWavePixelVRS = false;
818     Объявляет — const bool bWaveQuadVRS = false;
821 Объявляет — const uint2 PixelVRSShift = uint2( PixelShadingRate == D3D12_SHADING_RATE_2X1 || PixelShadingRate == D3D12_SHADING_RATE_2X2, PixelShadingRate == D3D12_SHADING_RATE_1X2 || PixelShadingRate == D3D12_SHADING_RATE_2X2);
823 Объявляет — const uint2 QuadVRSShift = uint2( QuadShadingRate == D3D12_SHADING_RATE_2X1 || QuadShadingRate == D3D12_SHADING_RATE_2X2, QuadShadingRate == D3D12_SHADING_RATE_1X2 || QuadShadingRate == D3D12_SHADING_RATE_2X2);
827 Объявляет — int4 PixelShadingBins = int4( (ValidPixels.x && MaterialFlags[0].bNoDerivativeOps) ? ShadingMask[0].ShadingBin : INVALID_BIN0, (ValidPixels.y && MaterialFlags[1].bNoDerivativeOps) ? ShadingMask[1].ShadingBin : INVALID_BIN1, (ValidPixels.z && MaterialFlags[2].bNoDerivativeOps) ? ShadingMask[2].ShadingBin : INVALID_BIN2, (ValidPixels.w && MaterialFlags[3].bNoDerivativeOps) ? ShadingMask[3].ShadingBin : INVALID_BIN3 );
834 Объявляет — int4 QuadShadingBins = int4( (ValidPixels.x && !MaterialFlags[0].bNoDerivativeOps) ? ShadingMask[0].ShadingBin : INVALID_BIN0, (ValidPixels.y && !MaterialFlags[1].bNoDerivativeOps) ? ShadingMask[1].ShadingBin : INVALID_BIN1, (ValidPixels.z && !MaterialFlags[2].bNoDerivativeOps) ? ShadingMask[2].ShadingBin : INVALID_BIN2, (ValidPixels.w && !MaterialFlags[3].bNoDerivativeOps) ? ShadingMask[3].ShadingBin : INVALID_BIN3 );
841 Объявляет — uint QuadWriteMasks;
842 Объявляет — uint CoarsePixelWriteMasks;
843 Записывает в QuadWriteMasks значение CoarsePixelWriteMasks = ConvertQuadCoverageMaskToWriteMask(ActiveMask)
845 Вложенное определение — BRANCH
855 Вложенное определение — BRANCH
861 Ветка препроцессора — #if SHADING_BIN_COUNT
864   Объявляет — FCountPixelsTask CountPixelsTask;
865   Вызывает BinScalarization<FCountPixelsTask, false, true>(CountPixelsTask, PixelShadingBins, ThreadIndex)
868   Объявляет — FCountQuadsTask CountQuadsTask;
869   Вызывает CountQuadsTask.Init(bWaveQuadVRS, QuadShadingRate)
870   Вызывает BinScalarization<FCountQuadsTask, false, true>(CountQuadsTask, QuadShadingBins, ThreadIndex)
872   Ветка препроцессора — #elif SHADING_BIN_SCATTER
874     Ветка препроцессора — #if GATHER_STATS
875       Вызывает WaveInterlockedAdd(OutShadingBinStats[0].TotalNanitePixels, countbits(ActiveMask))
879     Объявляет — FScatterPixelsTask<bSingleWave> ScatterPixelsTask;
880     Вызывает ScatterPixelsTask.Init(QuadTLCoord, PixelVRSShift, CoarsePixelWriteMasks)
881     Вызывает BinScalarization<FScatterPixelsTask<bSingleWave>, !bSingleWave, false>(ScatterPixelsTask, PixelShadingBins, ThreadIndex)
884     Объявляет — FScatterQuadsTask<bSingleWave> ScatterQuadsTask;
885     Вызывает ScatterQuadsTask.Init(bWaveQuadVRS, QuadTLCoord, QuadVRSShift, QuadShadingRate, QuadWriteMasks)
886     Вызывает BinScalarization<FScatterQuadsTask<bSingleWave>, !bSingleWave, false>(ScatterQuadsTask, QuadShadingBins, ThreadIndex)
889 Ветка препроцессора — #if OPTIMIZE_WRITE_MASK
891   Объявляет — uint CMaskIndex;
892   Объявляет — uint CMaskShift;
893   Вызывает ComputeCMaskIndexAndShift(QuadTLCoord / 8u, CMaskIndex, CMaskShift)
895   Объявляет — uint CMaskTileBitIndex = (ThreadIndex >> 2) & 3u;
897   Объявляет — const bool bSubTileMatch = (SubTileMatch == 1u);
898   Если (bSubTileMatch)
901     Записывает в CMaskTileBitIndex значение BitFieldExtractU32(GetSubTileOrder(), 4, CMaskTileBitIndex * 4)
903   Объявляет — const uint CMaskBitOffset = (CMaskIndex & 0x3) * 8u + CMaskShift;
904   Объявляет — const uint CMaskValue4x4 = (1u << (CMaskBitOffset + CMaskTileBitIndex));
907   Объявляет — const uint WriteMaskQuad = BitFieldExtractU32(MaterialFlagValues[0] & MaterialFlagValues[1] & MaterialFlagValues[2] & MaterialFlagValues[3], 8u, 24u);
908   Объявляет — uint WriteMask4x4 = WriteMaskQuad;
909   Обновляет WriteMask4x4 операцией &= с QuadReadAcrossX(WriteMask4x4)
910   Обновляет WriteMask4x4 операцией &= с QuadReadAcrossY(WriteMask4x4)
912   Объявляет — uint Mask = ValidWriteMask;
914   Объявляет — UNROLL for (uint Export = 0;
915   Операция — Export < NUM_EXPORTS
915   Фрагмент с неоднозначным синтаксисом — ++Export)
920   Объявляет — uint MaskIndex = firstbitlow(Mask);
921   Обновляет Mask операцией &= с Mask - 1u
923   Объявляет — const bool bWriteCMask4x4 = BitFieldExtractU32(WriteMask4x4, 1, MaskIndex) != 0;
925   Объявляет — uint CMaskValue = bWriteCMask4x4 ? CMaskValue4x4 : 0u;
928   Обновляет CMaskValue операцией |= с WaveLaneSwizzleGCN(CMaskValue, 0x1F, 0x00, 0x04)
929   Обновляет CMaskValue операцией |= с WaveLaneSwizzleGCN(CMaskValue, 0x1F, 0x00, 0x08)
932   Объявляет — const bool bLaneWrite = ((ThreadIndex & 15) == 0) && select(bSubTileMatch, CMaskValue != 0, countbits(CMaskValue) == 4);
933   Если (bLaneWrite)
935     Вызывает CMaskExports[Export].InterlockedOr(CMaskIndex, CMaskValue)
```

<a id="sym-925544"></a>

## InterlockedAdd

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 979 · prototype

```
InterlockedAdd(OutShadingBinAllocator[0],BinPixelCount,RangeStart)
```

Вхождение вызова · строки 979–979

```
979 В теле другой функции вызывается InterlockedAdd(OutShadingBinAllocator[0], BinPixelCount, RangeStart). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925545"></a>

## GetShadingBinMetaOffset

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 982 · prototype

```
OutShadingBinData.Store (+(ShadingBin * NANITE_SHADING_BIN_META_BYTES)+NANITE_SHADING_BIN_META_RANGE_START_OFFSET,RangeStart) GetShadingBinMetaOffset()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 41](symbols-0919.md#sym-918873) · [строка 140](symbols-0926.md#sym-925523)

<a id="sym-925546"></a>

## GetShadingBinMetaOffset

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 983 · prototype

```
OutShadingBinData.Store (+(ShadingBin * NANITE_SHADING_BIN_META_BYTES)+NANITE_SHADING_BIN_META_ELEMENT_COUNT_OFFSET,BinPixelCount) GetShadingBinMetaOffset()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 41](symbols-0919.md#sym-918873) · [строка 140](symbols-0926.md#sym-925523)

<a id="sym-925547"></a>

## GetShadingBinMetaOffset

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 1013 · prototype

```
OutShadingBinData.Store (+(ShadingBin * NANITE_SHADING_BIN_META_BYTES)+NANITE_SHADING_BIN_META_RANGE_START_OFFSET,RangeStart) GetShadingBinMetaOffset()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 41](symbols-0919.md#sym-918873) · [строка 140](symbols-0926.md#sym-925523)

<a id="sym-925548"></a>

## GetShadingBinMetaOffset

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 1014 · prototype

```
OutShadingBinData.Store (+(ShadingBin * NANITE_SHADING_BIN_META_BYTES)+NANITE_SHADING_BIN_META_ELEMENT_COUNT_OFFSET,BinQuadCount) GetShadingBinMetaOffset()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 41](symbols-0919.md#sym-918873) · [строка 140](symbols-0926.md#sym-925523)

<a id="sym-925549"></a>

## PLATFORM_BREAK

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 1058 · prototype

```
PLATFORM_BREAK()
```

[Одноимённые определения макроса](macros.md#macro-1641)

<a id="sym-925550"></a>

## ComputeCMaskIndexAndShift

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 1076 · prototype

```
ComputeCMaskIndexAndShift(TileCoord,CMaskByteAddress,CMaskShift)
```

Вхождение вызова · строки 1076–1076

```
1076 В теле другой функции вызывается ComputeCMaskIndexAndShift(TileCoord, CMaskByteAddress, CMaskShift). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925551"></a>

## InterlockedOr

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 1115 · prototype

```
CMaskExports[Export]. InterlockedOr(WriteAddress,WriteValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 216](symbols-0920.md#sym-919249) · [строка 1088](symbols-0921.md#sym-920887) · [строка 756](symbols-0923.md#sym-922883) · [строка 153](symbols-0924.md#sym-923487)

<a id="sym-925552"></a>

## GetShadingBinMetaOffset

Shaders/Private/Nanite/NaniteShadeBinning.usf, строка 1145 · prototype

```
OutShadingBinData.Store (+(ShadingBin * NANITE_SHADING_BIN_META_BYTES)+NANITE_SHADING_BIN_META_FIRST_THREAD_GROUP,FirstThreadGroup) GetShadingBinMetaOffset()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 41](symbols-0919.md#sym-918873) · [строка 140](symbols-0926.md#sym-925523)

<a id="sym-925553"></a>

## PackQuadMask

Shaders/Private/Nanite/NaniteShadeCommon.ush, строка 20 · function

```
uint PackQuadMask(bool4 Quad)
```

AST · строки 20–31

```
25 Объявляет — uint Mask = 0u;
26 Обновляет Mask операцией |= с select(Quad.x, 1u << 0u, 0u)
27 Обновляет Mask операцией |= с select(Quad.y, 1u << 1u, 0u)
28 Обновляет Mask операцией |= с select(Quad.z, 1u << 2u, 0u)
29 Обновляет Mask операцией |= с select(Quad.w, 1u << 3u, 0u)
30 Возвращает Mask
```

<a id="sym-925554"></a>

## EmitChunk

Shaders/Private/Nanite/NaniteSkinningUpdateViewData.usf, строка 20 · function

```
void EmitChunk(uint ChunkId,uint ViewMask)
```

AST · строки 20–25

```
22 Объявляет — uint ChunkOutOffset = 0;
23 Вызывает WaveInterlockedAddScalar_(OutInstanceWorkArgs[0u], 1u, ChunkOutOffset)
24 Записывает в OutInstanceWorkGroups[ChunkOutOffset] значение uint2(ChunkId, ViewMask)
```

<a id="sym-925555"></a>

## GetScreenMultipleSquared

Shaders/Private/Nanite/NaniteSkinningUpdateViewData.usf, строка 31 · function

```
float GetScreenMultipleSquared(FNaniteView NaniteView)
```

AST · строки 31–34

```
33 Возвращает Square(max(NaniteView.ViewToClip[0][0], NaniteView.ViewToClip[1][1]))
```

<a id="sym-925556"></a>

## EmitChunk

Shaders/Private/Nanite/NaniteSkinningUpdateViewData.usf, строка 101 · prototype

```
EmitChunk(ChunkId,ViewMask)
```

Вхождение вызова · строки 101–101

```
101 В теле другой функции вызывается EmitChunk(ChunkId, ViewMask). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925557"></a>

## MarkInstanceAsDeformingWithViewMask

Shaders/Private/Nanite/NaniteSkinningUpdateViewData.usf, строка 176 · prototype

```
MarkInstanceAsDeformingWithViewMask(InstanceId,ViewMask)
```

Вхождение вызова · строки 176–176

```
176 В теле другой функции вызывается MarkInstanceAsDeformingWithViewMask(InstanceId, ViewMask). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925558"></a>

## DisplaceBounds

Shaders/Private/Nanite/NaniteSplit.usf, строка 22 · function

```
void DisplaceBounds(float3 ConeCenter,float ConeCos,float DisplacementMin,float DisplacementMax,inout float3 BoundsMin,inout float3 BoundsMax)
```

AST · строки 22–38

```
25 Объявляет — float3 A = ConeCos * abs( ConeCenter );
26 Объявляет — float3 B = sqrt( saturate( 1 - Pow2( ConeCos ) ) * saturate( 1 - Pow2( ConeCenter ) ) );
28 Объявляет — float3 CapMin = A - B;
29 Объявляет — float3 CapMax = A + B;
31 Записывает в CapMax значение select( abs( ConeCenter ) >= ConeCos, 1.0, CapMax )
33 Объявляет — float3 DisplaceMin3 = ( DisplacementMin > 0 ? CapMin : CapMax ) * DisplacementMin;
34 Объявляет — float3 DisplaceMax3 = ( DisplacementMax > 0 ? CapMax : CapMin ) * DisplacementMax;
36 Обновляет BoundsMin операцией += с select( ConeCenter >= 0, DisplaceMin3, -DisplaceMax3 )
37 Обновляет BoundsMax операцией += с select( ConeCenter >= 0, DisplaceMax3, -DisplaceMin3 )
```

<a id="sym-925559"></a>

## FSplitTask::Init

Shaders/Private/Nanite/NaniteSplit.usf, строка 59 · prototype

```
void FSplitTask::Init(uint VisibleClusterIndex,uint TriIndex)
```

[Разбор связанной реализации](symbols-0926.md#sym-925566)

<a id="sym-925560"></a>

## FSplitTask::Load

Shaders/Private/Nanite/NaniteSplit.usf, строка 62 · prototype

```
bool FSplitTask::Load(QueueType WorkQueue,uint Offset)
```

[Разбор связанной реализации](symbols-0926.md#sym-925567)

<a id="sym-925561"></a>

## FSplitTask::Store

Shaders/Private/Nanite/NaniteSplit.usf, строка 64 · prototype

```
void FSplitTask::Store(QueueType WorkQueue,uint Offset)
```

[Разбор связанной реализации](symbols-0926.md#sym-925568)

<a id="sym-925562"></a>

## FSplitTask::Clear

Shaders/Private/Nanite/NaniteSplit.usf, строка 66 · prototype

```
void FSplitTask::Clear(QueueType WorkQueue,uint Offset)
```

[Разбор связанной реализации](symbols-0926.md#sym-925569)

<a id="sym-925563"></a>

## FSplitTask::Run

Shaders/Private/Nanite/NaniteSplit.usf, строка 68 · prototype

```
uint FSplitTask::Run()
```

[Разбор связанной реализации](symbols-0926.md#sym-925570)

<a id="sym-925564"></a>

## FSplitTask::CreateChild

Shaders/Private/Nanite/NaniteSplit.usf, строка 70 · prototype

```
FSplitTask FSplitTask::CreateChild(uint ParentLaneIndex)
```

[Разбор связанной реализации](symbols-0926.md#sym-925571)

<a id="sym-925565"></a>

## FSplitTask::RunChild

Shaders/Private/Nanite/NaniteSplit.usf, строка 71 · prototype

```
void FSplitTask::RunChild(inout FSplitTask ParentTask,bool bActive,uint LocalItemIndex)
```

[Разбор связанной реализации](symbols-0926.md#sym-925572)

<a id="sym-925566"></a>

## FSplitTask::Init

Shaders/Private/Nanite/NaniteSplit.usf, строка 74 · function

```
void FSplitTask::Init(uint VisibleClusterIndex,uint TriIndex)
```

AST · строки 74–80

```
76 Записывает в Encoded.x значение PackClusterIndexAndTriIndex(VisibleClusterIndex, TriIndex)
77 Записывает в Encoded.y значение BarycentricMax
78 Записывает в Encoded.z значение BarycentricMax << 16
79 Записывает в Encoded.w значение 0
```

<a id="sym-925567"></a>

## FSplitTask::Load

Shaders/Private/Nanite/NaniteSplit.usf, строка 83 · function

```
bool FSplitTask::Load(QueueType WorkQueue,uint Offset)
```

AST · строки 83–94

```
85 Вызывает checkSlow( Offset < WorkQueue.Size )
86 Записывает в QueueOffset значение Offset
87 Записывает в Encoded значение WorkQueue.DataBuffer_Load4( Offset * 16 )
89 Возвращает Encoded.x != ~0u && Encoded.y != ~0u && Encoded.z != ~0u && Encoded.w != ~0u
```

<a id="sym-925568"></a>

## FSplitTask::Store

Shaders/Private/Nanite/NaniteSplit.usf, строка 97 · function

```
void FSplitTask::Store(QueueType WorkQueue,uint Offset)
```

AST · строки 97–106

```
99 Вызывает checkSlow( Encoded.x != ~0u && Encoded.y != ~0u && Encoded.z != ~0u && Encoded.w != ~0u )
105 Вызывает WorkQueue.DataBuffer_Store4( Offset * 16, Encoded )
```

<a id="sym-925569"></a>

## FSplitTask::Clear

Shaders/Private/Nanite/NaniteSplit.usf, строка 109 · function

```
void FSplitTask::Clear(QueueType WorkQueue,uint Offset)
```

AST · строки 109–115

```
112 Вызывает WorkQueue.ReleaseTask()
113 Если ( QueueOffset != ~0u )
114   Вызывает WorkQueue.DataBuffer_Store4( Offset * 16, ~0u )
```

<a id="sym-925570"></a>

## FSplitTask::Run

Shaders/Private/Nanite/NaniteSplit.usf, строка 117 · function

```
uint FSplitTask::Run()
```

AST с фрагментами · строки 117–288

```
119 Ветка препроцессора — #if WRITE_STATS
120   Вызывает WaveInterlockedAddScalar(OutStatsBuffer[0].NumCandidateSplitPatches, 1u)
123 Объявляет — FSplitPatch Patch;
124 Вызывает Patch.Decode( Encoded )
126 Объявляет — FVisibleCluster VisibleCluster = GetVisibleCluster( Patch.VisibleClusterIndex, VIRTUAL_TEXTURE_TARGET );
127 Объявляет — FInstanceSceneData InstanceData = GetInstanceSceneDataUnchecked( VisibleCluster.InstanceId );
128 Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveData( InstanceData.PrimitiveId );
129 Объявляет — FNaniteView NaniteView = GetNaniteView( VisibleCluster.ViewId );
131 Объявляет — FInstanceDynamicData InstanceDynamicData = CalculateInstanceDynamicData( NaniteView, InstanceData, true );
133 Объявляет — FCluster Cluster = GetCluster( VisibleCluster.PageIndex, VisibleCluster.ClusterIndex, NANITE_CLUSTER_TYPE_TRIANGLES );
135 Объявляет — const bool bWPOEnabled = (VisibleCluster.Flags & NANITE_CULLING_FLAG_ENABLE_WPO) != 0;
137 Объявляет — uint3 VertIndexes = DecodeTriangleIndices( Cluster, Patch.TriIndex );
139 Объявляет — const uint MaxTexCoords = 0;
140 Объявляет — FNanitePostDeformVertex Verts[3];
141 Вызывает FetchAndDeformLocalNaniteVerts<3>( PrimitiveData, InstanceData, GetInstanceViewData(VisibleCluster.InstanceId, NaniteView.SceneRendererPrimaryViewId), Cluster, VisibleCluster, VertIndexes, MaxTexCoords, Verts )
144 Ветка препроцессора — #if DISABLE_DISPLACEMENT_BOUNDS
145   Объявляет — const float DisplacementMin = 0.0f;
146   Объявляет — const float DisplacementMax = 0.0f;
147   Ветка препроцессора — #else
148     Объявляет — const float DisplacementMin = PrimitiveData.MinMaterialDisplacement;
149     Объявляет — const float DisplacementMax = PrimitiveData.MaxMaterialDisplacement;
152 Объявляет — float3 BoundsMin = +INFINITE_FLOAT;
153 Объявляет — float3 BoundsMax = -INFINITE_FLOAT;
155 Объявляет — float3 AvgNormal = 0;
156 Объявляет — float3 PointView[3];
157 Объявляет — float3 NormalLocal[3];
159 Объявляет — UNROLL for( int i = 0;
160 Операция — i < 3
160 Фрагмент с неоднозначным синтаксисом — i++ )
162 Объявляет — float3 PointPostDeform = Verts[0].Position * Patch.Barycentrics[i].x + Verts[1].Position * Patch.Barycentrics[i].y + Verts[2].Position * Patch.Barycentrics[i].z;
167 Записывает в BoundsMin значение min( BoundsMin, PointPostDeform )
168 Записывает в BoundsMax значение max( BoundsMax, PointPostDeform )
170 Объявляет — float3 PointTranslatedWorld = mul( float4( PointPostDeform, 1 ), InstanceDynamicData.LocalToTranslatedWorld ).xyz;
171 Записывает в PointView[i] значение mul( float4( PointTranslatedWorld, 1 ), NaniteView.TranslatedWorldToView ).xyz
173 Записывает в NormalLocal[i] значение Verts[0].TangentBasis.TangentZ * Patch.Barycentrics[i].x + Verts[1].TangentBasis.TangentZ * Patch.Barycentrics[i].y + Verts[2].TangentBasis.TangentZ * Patch.Barycentrics[i].z
177 Записывает в NormalLocal[i] значение normalize( NormalLocal[i] )
179 Обновляет AvgNormal операцией += с NormalLocal[i]
181 Записывает в AvgNormal значение normalize( AvgNormal )
183 Объявляет — float ConeCos = min3( dot( AvgNormal, NormalLocal[0] ), dot( AvgNormal, NormalLocal[1] ), dot( AvgNormal, NormalLocal[2] ) );
188 Вызывает DisplaceBounds( AvgNormal, ConeCos, DisplacementMin, DisplacementMax, BoundsMin, BoundsMax )
190 Ветка препроцессора — #if 0
192   Объявляет — float3x3 M = { PointView[0], PointView[1], PointView[2] };
193   Объявляет — bool bVisible = determinant( M ) > 0;
194   Если ( !bVisible )
195     Возвращает 0
198 Объявляет — float3 BoundsCenter = 0.5 * ( BoundsMax + BoundsMin );
199 Объявляет — float3 BoundsExtent = 0.5 * ( BoundsMax - BoundsMin );
203 Обновляет BoundsExtent операцией += с GetLocalMaxWPOExtent( PrimitiveData, InstanceData, bWPOEnabled )
205 Ветка препроцессора — #if SUPPORT_FIRST_PERSON_RENDERING
206   Если ((PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_IS_FIRST_PERSON) != 0)
208     Вызывает ApplyFirstPersonTransformToBounds(NaniteView, InstanceData, BoundsCenter, BoundsExtent)
212 Объявляет — FBoxCull Cull;
213 Вызывает Cull.Init( NaniteView, BoundsCenter, BoundsExtent, InstanceData.NonUniformScale, InstanceDynamicData.LocalToTranslatedWorld, InstanceDynamicData.PrevLocalToTranslatedWorld )
214 Вызывает Cull.Distance()
215 Вызывает Cull.GlobalClipPlane()
217 Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET
218   Объявляет — const bool bCacheAsStatic = (VisibleCluster.Flags & NANITE_CULLING_FLAG_CACHE_AS_STATIC) != 0u;
219   Вызывает Cull.SetupCacheDependentState(bCacheAsStatic, InstanceData.InstanceId, NaniteView.SceneRendererPrimaryViewId)
222 Вызывает Cull.FrustumHZB( true )
224 Если ( !Cull.bIsVisible )
225   Возвращает 0
227 Объявляет — const float LowTessDistance = CalcDisplacementLowTessDistance( PrimitiveData, InstanceData, NaniteView );
228 Объявляет — float3 TessFactors = GetTessFactors( NaniteView, PointView, LowTessDistance );
230 Ветка препроцессора — #if 0 // Avoid infinite recursion
231   Цикл — for( int i = 0; i < 3; i++ )
233     Объявляет — float3 Delta = Patch.Barycentrics[i] - Patch.Barycentrics[ (i + 1) % 3 ];
234     Объявляет — bool bEdgeTooShort = min3( Delta.x, Delta.y, Delta.z ) < (2.0 / BarycentricMax);
235     Записывает в TessFactors[i] значение bEdgeTooShort ? 1.0 : TessFactors[i]
239 Объявляет — bool bNeedsSplitting = max3( TessFactors.x, TessFactors.y, TessFactors.z ) > NANITE_TESSELLATION_TABLE_SIZE;
241 Если ( Cull.bWasOccluded )
243   Ветка препроцессора — #if CULLING_PASS == CULLING_PASS_OCCLUSION_MAIN
244     Объявляет — uint WriteOffset = OccludedPatches.Add();
245     Если ( WriteOffset < OccludedPatches.Size )
247       Вызывает Store( OccludedPatches, WriteOffset )
251 Иначе
253   Ветка препроцессора — #if WRITE_STATS
254     Вызывает WaveInterlockedAddScalar(OutStatsBuffer[0].NumVisibleSplitPatches, 1u)
257   Если ( bNeedsSplitting )
258     Записывает в TessFactors значение min( GetSplitFactors( TessFactors ), 8 )
260   Вызывает TessellatedPatch.Init( TessFactors, Encoded.yzw, false )
262   Если ( !bNeedsSplitting )
264     Объявляет — uint WriteOffset;
265     Вызывает WaveInterlockedAddScalar_( RWVisiblePatchesArgs[3], 1, WriteOffset )
266     Если ( WriteOffset < VisiblePatchesSize )
268       Ветка препроцессора — #if NANITE_TESSELLATION_PATCH_REFS
269         Вызывает RWVisiblePatches.Store2( WriteOffset * 8, uint2( QueueOffset, TessellatedPatch.GetPattern() ) )
270         Вызывает SplitWorkQueue.DataBuffer_Store4( QueueOffset * 16, Encoded )
271         Записывает в QueueOffset значение ~0u
272         Ветка препроцессора — #else
273           Вызывает RWVisiblePatches.Store4( WriteOffset * 16, Encoded )
276       Ветка препроцессора — #if WRITE_STATS
277         Вызывает WaveInterlockedAddScalar(OutStatsBuffer[0].NumDicedTrianglesPatches, TessellatedPatch.GetNumTris())
281   Иначе
283     Возвращает TessellatedPatch.GetNumTris()
287 Возвращает 0
```

<a id="sym-925571"></a>

## FSplitTask::CreateChild

Shaders/Private/Nanite/NaniteSplit.usf, строка 290 · function

```
FSplitTask FSplitTask::CreateChild(uint ParentLaneIndex)
```

AST · строки 290–296

```
292 Объявляет — FSplitTask ChildTask;
293 Записывает в ChildTask.TessellatedPatch значение WaveReadLaneAt( TessellatedPatch, ParentLaneIndex )
294 Записывает в ChildTask.Encoded значение WaveReadLaneAt( Encoded, ParentLaneIndex )
295 Возвращает ChildTask
```

<a id="sym-925572"></a>

## FSplitTask::RunChild

Shaders/Private/Nanite/NaniteSplit.usf, строка 298 · function

```
void FSplitTask::RunChild(inout FSplitTask ParentTask,bool bActive,uint LocalItemIndex)
```

AST · строки 298–341

```
300 Если ( !bActive )
301   Завершает вызов без значения
303 Объявляет — const uint4 EncodedPatch = Encoded;
305 Объявляет — FSplitPatch Patch;
306 Вызывает Patch.Decode( Encoded )
308 Объявляет — uint3 VertIndexes = TessellatedPatch.GetIndexes( LocalItemIndex );
310 Цикл — for( int i = 0; i < 3; i++ )
312   Объявляет — float3 Barycentrics = TessellatedPatch.GetVert( VertIndexes[i] );
313   Записывает в Barycentrics значение Patch.TransformBarycentrics( Barycentrics )
315   Записывает в Encoded[ i + 1 ] значение EncodeBarycentrics( Barycentrics )
319 Если ( Encoded[1] == Encoded[2] || Encoded[2] == Encoded[3] || Encoded[3] == Encoded[1] || ( Encoded[1] == EncodedPatch[1] && Encoded[2] == EncodedPatch[2] && Encoded[3] == EncodedPatch[3] ) )
323   Завершает вызов без значения
325 Объявляет — uint WriteOffset = SplitWorkQueue.Add();
327 Объявляет — const uint WaveNumPatches = WaveActiveCountBits( true );
328 Если ( WaveIsFirstLane() )
330   Объявляет — uint TotalPatches;
331   Вызывает InterlockedAdd( NextIndirectArgs[ ( Level + 1 ) * NANITE_PATCH_SPLIT_ARG_COUNT + 3 ], WaveNumPatches, TotalPatches )
332   Обновляет TotalPatches операцией += с WaveNumPatches
333   Объявляет — const uint NumGroups = ( TotalPatches + THREADGROUP_SIZE - 1 ) / THREADGROUP_SIZE;
334   Вызывает InterlockedMax( NextIndirectArgs[ ( Level + 1 ) * NANITE_PATCH_SPLIT_ARG_COUNT + 0 ], NumGroups )
337 Если ( WriteOffset < SplitWorkQueue.Size )
339   Вызывает Store( SplitWorkQueue, WriteOffset )
```

<a id="sym-925573"></a>

## DistributeWork

Shaders/Private/Nanite/NaniteSplit.usf, строка 375 · prototype

```
DistributeWork(Task,GroupIndex,NumChildren)
```

Вхождение вызова · строки 375–375

```
375 В теле другой функции вызывается DistributeWork( Task, GroupIndex, NumChildren ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925574"></a>

## InitClearQueueArgs

Shaders/Private/Nanite/NaniteSplit.usf, строка 383 · function

```
[numthreads (1,1,1)]void InitClearQueueArgs()
```

AST · строки 383–389

```
385 Объявляет — const uint NumElements = min(SplitWorkQueue.GetState(0).WriteOffset, SplitWorkQueue.Size);
386 Записывает в OutClearQueueArgs[0] значение (NumElements + 63) / 64
387 Записывает в OutClearQueueArgs[1] значение 1
388 Записывает в OutClearQueueArgs[2] значение 1
```

<a id="sym-925575"></a>

## GetMeshClusterCountIndex

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 72 · function

```
uint GetMeshClusterCountIndex(uint MeshDataOffset)
```

AST · строки 72–75

```
74 Возвращает MeshDataOffset + 0
```

<a id="sym-925576"></a>

## GetMeshVertexBufferOffsetIndex

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 77 · function

```
uint GetMeshVertexBufferOffsetIndex(uint MeshDataOffset)
```

AST · строки 77–80

```
79 Возвращает MeshDataOffset + 1
```

<a id="sym-925577"></a>

## GetMeshIndexBufferOffsetIndex

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 82 · function

```
uint GetMeshIndexBufferOffsetIndex(uint MeshDataOffset)
```

AST · строки 82–85

```
84 Возвращает MeshDataOffset + 2
```

<a id="sym-925578"></a>

## GetMeshVertexCountIndex

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 87 · function

```
uint GetMeshVertexCountIndex(uint MeshDataOffset)
```

AST · строки 87–90

```
89 Возвращает MeshDataOffset + 3
```

<a id="sym-925579"></a>

## GetMeshIndexCountIndex

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 92 · function

```
uint GetMeshIndexCountIndex(uint MeshDataOffset)
```

AST · строки 92–95

```
94 Возвращает MeshDataOffset + 4
```

<a id="sym-925580"></a>

## GetMeshSegmentIndexCountIndex

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 97 · function

```
uint GetMeshSegmentIndexCountIndex(uint MeshDataOffset,uint SegmentIndex)
```

AST · строки 97–100

```
99 Возвращает MeshDataOffset + 5 + SegmentIndex * 2 + 0
```

<a id="sym-925581"></a>

## GetMeshSegmentIndexBufferOffsetIndex

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 102 · function

```
uint GetMeshSegmentIndexBufferOffsetIndex(uint MeshDataOffset,uint SegmentIndex)
```

AST · строки 102–105

```
104 Возвращает MeshDataOffset + 5 + SegmentIndex * 2 + 1
```

<a id="sym-925582"></a>

## Allocate

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 120 · function

```
bool Allocate(uint Size,uint BufferSize,uint AllocatorEntry,out uint OutOffset)
```

AST · строки 120–130

```
122 Вызывает InterlockedAdd(VertexAndIndexAllocator[AllocatorEntry], Size, OutOffset)
124 Если (OutOffset + Size > BufferSize)
126   Возвращает false
129 Возвращает true
```

<a id="sym-925583"></a>

## Align16

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 132 · function

```
uint Align16(uint Value)
```

AST · строки 132–135

```
134 Возвращает (Value + 15) & ~15
```

<a id="sym-925584"></a>

## AllocateVertexAndIndexRanges

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 137 · function

```
bool AllocateVertexAndIndexRanges(uint VertexSize,uint IndexSize,out uint OutVertexOffset,out uint OutIndexOffset)
```

AST · строки 137–153

```
140 Если (!Allocate(Align16(VertexSize), VertexBufferSize, 0, OutVertexOffset))
142   Записывает в OutIndexOffset значение 0
143   Возвращает false
147 Если (!Allocate(Align16(IndexSize), IndexBufferSize, 1, OutIndexOffset))
149   Возвращает false
152 Возвращает true
```

<a id="sym-925585"></a>

## PackCandidateClusterRT

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 164 · function

```
uint4 PackCandidateClusterRT(uint ClusterIdx,FCandidateCluster CandidateCluster)
```

AST · строки 164–174

```
166 Объявляет — uint4 RawData = 0;
167 Объявляет — uint BitPos = 0;
168 Вызывает WriteBits(RawData, BitPos, CandidateCluster.PageIndex, NANITE_MAX_GPU_PAGES_BITS)
169 Вызывает WriteBits(RawData, BitPos, CandidateCluster.ClusterIndex, NANITE_MAX_CLUSTERS_PER_PAGE_BITS)
170 Вызывает WriteBits(RawData, BitPos, CandidateCluster.PrimitiveId, NANITE_MAX_INSTANCES_BITS)
171 Вызывает WriteBits(RawData, BitPos, CandidateCluster.RequestIndex, 20)
172 Вызывает WriteBits(RawData, BitPos, CandidateCluster.AssemblyTransformIndex, NANITE_ASSEMBLY_TRANSFORM_INDEX_BITS)
173 Возвращает RawData
```

<a id="sym-925586"></a>

## UnpackCandidateClusterRT

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 176 · function

```
FCandidateCluster UnpackCandidateClusterRT(uint4 RawData)
```

AST · строки 176–188

```
178 Объявляет — uint BitPos = 0;
180 Объявляет — FCandidateCluster CandidateCluster;
181 Записывает в CandidateCluster.PageIndex значение ReadBits(RawData, BitPos, NANITE_MAX_GPU_PAGES_BITS)
182 Записывает в CandidateCluster.ClusterIndex значение ReadBits(RawData, BitPos, NANITE_MAX_CLUSTERS_PER_PAGE_BITS)
183 Записывает в CandidateCluster.PrimitiveId значение ReadBits(RawData, BitPos, NANITE_MAX_INSTANCES_BITS)
184 Записывает в CandidateCluster.RequestIndex значение ReadBits(RawData, BitPos, 20)
185 Записывает в CandidateCluster.AssemblyTransformIndex значение ReadBits(RawData, BitPos, NANITE_ASSEMBLY_TRANSFORM_INDEX_BITS)
187 Возвращает CandidateCluster
```

<a id="sym-925587"></a>

## PackCandidateNodeRT

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 198 · function

```
uint4 PackCandidateNodeRT(FCandidateNodeRT Node)
```

AST · строки 198–212

```
202 Объявляет — uint4 RawData = 0;
203 Объявляет — uint BitPos = 0;
204 Вызывает WriteBits(RawData, BitPos, Node.NodeIndex, NANITE_MAX_NODES_PER_PRIMITIVE_BITS)
205 Вызывает WriteBits(RawData, BitPos, Node.PrimitiveId, NANITE_MAX_INSTANCES_BITS)
206 Вызывает WriteBits(RawData, BitPos, Node.RequestIndex, 20)
207 Вызывает WriteBits(RawData, BitPos, Node.AssemblyTransformIndex, NANITE_ASSEMBLY_TRANSFORM_INDEX_BITS)
209 Вызывает checkSlow(RawData.x != 0xFFFFFFFFu && RawData.y != 0xFFFFFFFFu && RawData.z != 0xFFFFFFFFu)
211 Возвращает RawData
```

<a id="sym-925588"></a>

## UnpackCandidateNodeRT

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 214 · function

```
FCandidateNodeRT UnpackCandidateNodeRT(uint4 RawData)
```

AST · строки 214–225

```
216 Объявляет — uint BitPos = 0;
218 Объявляет — FCandidateNodeRT Node;
219 Записывает в Node.NodeIndex значение ReadBits(RawData, BitPos, NANITE_MAX_NODES_PER_PRIMITIVE_BITS)
220 Записывает в Node.PrimitiveId значение ReadBits(RawData, BitPos, NANITE_MAX_INSTANCES_BITS)
221 Записывает в Node.RequestIndex значение ReadBits(RawData, BitPos, 20)
222 Записывает в Node.AssemblyTransformIndex значение ReadBits(RawData, BitPos, NANITE_ASSEMBLY_TRANSFORM_INDEX_BITS)
224 Возвращает Node
```

<a id="sym-925589"></a>

## GetCandidateNodeSizeRT

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 227 · function

```
uint GetCandidateNodeSizeRT()
```

AST · строки 227–227

```
227 Возвращает 12u
```

<a id="sym-925590"></a>

## GetCandidateClusterSizeRT

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 228 · function

```
uint GetCandidateClusterSizeRT()
```

AST · строки 228–228

```
228 Возвращает 12u
```

<a id="sym-925591"></a>

## LoadCandidateClusterRT

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 230 · function

```
FCandidateCluster LoadCandidateClusterRT(ByteAddressBuffer CandidateClusters,uint ClusterIndex)
```

AST · строки 230–234

```
232 Объявляет — uint4 RawData = uint4(CandidateClusters.Load3(ClusterIndex * GetCandidateClusterSizeRT()), 0u);
233 Возвращает UnpackCandidateClusterRT(RawData)
```

<a id="sym-925592"></a>

## StorePackedCandidateClusterRT

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 236 · function

```
void StorePackedCandidateClusterRT(RWByteAddressBuffer CandidateClusters,uint ClusterIndex,uint4 PackedCluster)
```

AST · строки 236–239

```
238 Вызывает CandidateClusters.Store3(ClusterIndex * GetCandidateClusterSizeRT(), PackedCluster.xyz)
```

<a id="sym-925593"></a>

## StoreCandidateClusterNoCheckRT

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 241 · function

```
void StoreCandidateClusterNoCheckRT(RWByteAddressBuffer CandidateClusters,uint ClusterIndex,FCandidateCluster CandidateCluster)
```

AST · строки 241–245

```
243 Объявляет — uint4 RawData = PackCandidateClusterRT(ClusterIndex, CandidateCluster);
244 Вызывает CandidateClusters.Store3(ClusterIndex * GetCandidateClusterSizeRT(), RawData.xyz)
```

<a id="sym-925594"></a>

## StoreCandidateClusterRT

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 247 · function

```
void StoreCandidateClusterRT(RWByteAddressBuffer CandidateClusters,uint ClusterIndex,FCandidateCluster CandidateCluster)
```

AST · строки 247–251

```
249 Вызывает checkSlow(ClusterIndex < MaxCandidateClusters)
250 Вызывает StoreCandidateClusterNoCheckRT(CandidateClusters, ClusterIndex, CandidateCluster)
```

<a id="sym-925595"></a>

## LoadCandidateNodeDataRT

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 253 · function

```
uint4 LoadCandidateNodeDataRT(RWByteAddressBuffer InNodes,uint NodeIndex)
```

AST · строки 253–257

```
255 Вызывает checkSlow(NodeIndex < MaxNodes)
256 Возвращает uint4(InNodes.Load3(NodeIndex * GetCandidateNodeSizeRT()), 0)
```

<a id="sym-925596"></a>

## StoreCandidateNodeDataRT

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 259 · function

```
void StoreCandidateNodeDataRT(RWByteAddressBuffer InNodes,uint NodeIndex,uint4 RawData)
```

AST · строки 259–263

```
261 Вызывает checkSlow(NodeIndex < MaxNodes)
262 Вызывает InNodes.Store3(NodeIndex * GetCandidateNodeSizeRT(), RawData.xyz)
```

<a id="sym-925597"></a>

## StoreCandidateNodeRT

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 265 · function

```
void StoreCandidateNodeRT(RWByteAddressBuffer InNodes,uint NodeIndex,FCandidateNodeRT Node)
```

AST · строки 265–269

```
267 Вызывает checkSlow(NodeIndex < MaxNodes)
268 Вызывает StoreCandidateNodeDataRT(InNodes, NodeIndex, PackCandidateNodeRT(Node))
```

<a id="sym-925598"></a>

## ClearCandidateNodeRT

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 271 · function

```
void ClearCandidateNodeRT(RWByteAddressBuffer InNodes,uint NodeIndex)
```

AST · строки 271–275

```
273 Вызывает checkSlow(NodeIndex < MaxNodes)
274 Вызывает StoreCandidateNodeDataRT(InNodes, NodeIndex, 0xFFFFFFFFu)
```

<a id="sym-925599"></a>

## IsAssemblyPartCluster

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 277 · function

```
bool IsAssemblyPartCluster(FCandidateCluster CandidateCluster)
```

Возвращает результат IsValidAssemblyTransformIndex с аргументами CandidateCluster.AssemblyTransformIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–280

```
279 Возвращает IsValidAssemblyTransformIndex(CandidateCluster.AssemblyTransformIndex)
```

<a id="sym-925600"></a>

## WriteAuxiliaryData

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 282 · function

```
void WriteAuxiliaryData(FCandidateCluster CandidateCluster,uint TriangleIndex,uint AuxiliaryDataBufferOffset)
```

AST · строки 282–294

```
284 Объявляет — uint AuxiliaryData = 0;
285 Обновляет AuxiliaryData операцией |= с CandidateCluster.PageIndex
286 Обновляет AuxiliaryData операцией |= с CandidateCluster.ClusterIndex << NANITE_MAX_GPU_PAGES_BITS
287 Обновляет AuxiliaryData операцией |= с TriangleIndex << (NANITE_MAX_GPU_PAGES_BITS + NANITE_MAX_CLUSTERS_PER_PAGE_BITS)
289 Ветка препроцессора — #if NANITE_ASSEMBLY_DATA
290   Вызывает AuxiliaryDataBufferRW.Store2(AuxiliaryDataBufferOffset * 8u, uint2(AuxiliaryData, CandidateCluster.AssemblyTransformIndex))
291   Ветка препроцессора — #else
292     Вызывает AuxiliaryDataBufferRW.Store(AuxiliaryDataBufferOffset * 4u, AuxiliaryData)
```

<a id="sym-925601"></a>

## WriteTriangles

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 296 · function

```
void WriteTriangles(FCluster Cluster,FCandidateCluster CandidateCluster,uint StartTriangle,uint NumTriangles,uint BaseIndex,uint IndexBufferOffset,uint AuxiliaryDataBufferOffset)
```

AST · строки 296–307

```
298 Цикл — for (uint TriIndex = 0; TriIndex < NumTriangles; ++TriIndex)
300   Объявляет — const uint3 TriIndices = DecodeTriangleIndices(Cluster, StartTriangle + TriIndex);
301   Записывает в IndexBuffer[IndexBufferOffset + TriIndex * 3 + 0] значение BaseIndex + TriIndices.x
302   Записывает в IndexBuffer[IndexBufferOffset + TriIndex * 3 + 1] значение BaseIndex + TriIndices.y
303   Записывает в IndexBuffer[IndexBufferOffset + TriIndex * 3 + 2] значение BaseIndex + TriIndices.z
305   Вызывает WriteAuxiliaryData(CandidateCluster, StartTriangle + TriIndex, AuxiliaryDataBufferOffset + TriIndex)
```

<a id="sym-925602"></a>

## WriteSegment

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 309 · function

```
void WriteSegment(uint MaterialIndex,uint TriStart,uint TriLength,uint ClusterVertexOffset,uint MeshDataOffset,uint IndexBufferOffset,uint AuxiliaryDataOffset,FCluster Cluster,FCandidateCluster CandidateCluster,FNaniteStreamOutRequest RequestData)
```

AST · строки 309–328

```
311 Вызывает checkSlow(MaterialIndex < RequestData.NumMaterials)
312 Объявляет — const uint SegmentIndex = SegmentMappingBuffer.Load<uint>((RequestData.SegmentMappingOffset + MaterialIndex) * uint(sizeof(uint)));
314 Объявляет — const uint MeshSegmentIndexCountIndex = GetMeshSegmentIndexCountIndex(MeshDataOffset, SegmentIndex);
315 Объявляет — const uint MeshSegmentIndexBufferOffsetIndex = GetMeshSegmentIndexBufferOffsetIndex(MeshDataOffset, SegmentIndex);
317 Объявляет — const uint SegmentBaseIndexBufferOffset = MeshDataBuffer[MeshSegmentIndexBufferOffsetIndex];
319 Объявляет — uint ClusterIndexBufferOffset;
320 Вызывает InterlockedAdd(MeshDataBuffer[MeshSegmentIndexCountIndex], TriLength * 3, ClusterIndexBufferOffset)
322 Объявляет — const uint SegmentStartTriangle = TriStart;
323 Объявляет — const uint SegmentNumTriangles = TriLength;
324 Объявляет — const uint SegmentBaseIndex = ClusterVertexOffset;
325 Объявляет — const uint SegmentIndexBufferOffset = IndexBufferOffset + SegmentBaseIndexBufferOffset + ClusterIndexBufferOffset;
326 Объявляет — const uint SegmentAuxiliaryDataBufferOffset = AuxiliaryDataOffset + (SegmentBaseIndexBufferOffset + ClusterIndexBufferOffset) / 3;
327 Вызывает WriteTriangles(Cluster, CandidateCluster, SegmentStartTriangle, SegmentNumTriangles, SegmentBaseIndex, SegmentIndexBufferOffset, SegmentAuxiliaryDataBufferOffset)
```

<a id="sym-925603"></a>

## FStreamOutClusterSegmentProcessor::Process

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 340 · function

```
void FStreamOutClusterSegmentProcessor::Process(uint TriStart,uint TriLength,uint MaterialIndex)
```

Передаёт управление WriteSegment с аргументами MaterialIndex, TriStart, TriLength, ClusterVertexOffset, MeshDataOffset, IndexBufferOffset, AuxiliaryDataOffset, Cluster, CandidateCluster, RequestData. Сам вызов записан как отдельная инструкция.

AST · строки 340–343

```
342 Вызывает WriteSegment(MaterialIndex, TriStart, TriLength, ClusterVertexOffset, MeshDataOffset, IndexBufferOffset, AuxiliaryDataOffset, Cluster, CandidateCluster, RequestData)
```

<a id="sym-925604"></a>

## StreamOutClusterCommon

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 346 · function

```
void StreamOutClusterCommon(FCluster Cluster,FCandidateCluster CandidateCluster,FNaniteStreamOutRequest RequestData)
```

AST · строки 346–404

```
351 Объявляет — const uint MeshDataOffset = RequestData.MeshDataOffset;
353 Объявляет — const uint MeshVertexBufferOffsetIndex = GetMeshVertexBufferOffsetIndex(MeshDataOffset);
354 Объявляет — const uint MeshIndexBufferOffsetIndex = GetMeshIndexBufferOffsetIndex(MeshDataOffset);
355 Объявляет — const uint MeshVertexCountIndex = GetMeshVertexCountIndex(MeshDataOffset);
357 Объявляет — const uint VertexBufferOffset = MeshDataBuffer[MeshVertexBufferOffsetIndex];
358 Объявляет — const uint IndexBufferOffset = MeshDataBuffer[MeshIndexBufferOffsetIndex];
360 Если (VertexBufferOffset == 0xFFFFFFFFu || IndexBufferOffset == 0xFFFFFFFFu)
362   Завершает вызов без значения
365 Объявляет — const bool bIsAssemblyPartCluster = IsAssemblyPartCluster(CandidateCluster);
367 Объявляет — float4x4 AssemblyTransform = float4x4(float4(1, 0, 0, 0), float4(0, 1, 0, 0), float4(0, 0, 1, 0), float4(0, 0, 0, 1));
369 Если (bIsAssemblyPartCluster)
372   Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveData(CandidateCluster.PrimitiveId);
373   Записывает в AssemblyTransform значение LoadNaniteHierarchyAssemblyTransform(PrimitiveData.NaniteAssemblyTransformOffset, CandidateCluster.AssemblyTransformIndex)
376 Объявляет — uint ClusterVertexOffset;
377 Вызывает InterlockedAdd(MeshDataBuffer[MeshVertexCountIndex], Cluster.NumVerts, ClusterVertexOffset)
379 Цикл — for (uint VertexIndex = 0; VertexIndex < Cluster.NumVerts; ++VertexIndex)
381   Объявляет — float3 Pos = DecodePosition(VertexIndex, Cluster);
383   Если (bIsAssemblyPartCluster)
385     Записывает в Pos значение mul(float4(Pos, 1.0f), AssemblyTransform).xyz
388   Объявляет — const uint IndexInVertexBuffer = (VertexBufferOffset + ClusterVertexOffset + VertexIndex) * 3;
389   Записывает в VertexBuffer[IndexInVertexBuffer + 0] значение Pos.x
390   Записывает в VertexBuffer[IndexInVertexBuffer + 1] значение Pos.y
391   Записывает в VertexBuffer[IndexInVertexBuffer + 2] значение Pos.z
394 Объявляет — FStreamOutClusterSegmentProcessor Processor;
395 Записывает в Processor.ClusterVertexOffset значение ClusterVertexOffset
396 Записывает в Processor.MeshDataOffset значение MeshDataOffset
397 Записывает в Processor.IndexBufferOffset значение IndexBufferOffset
398 Записывает в Processor.AuxiliaryDataOffset значение RequestData.AuxiliaryDataOffset
399 Записывает в Processor.Cluster значение Cluster
400 Записывает в Processor.CandidateCluster значение CandidateCluster
401 Записывает в Processor.RequestData значение RequestData
403 Вызывает IterateClusterSegments(Cluster, ClusterPageData, Processor)
```

<a id="sym-925605"></a>

## FCountTrianglesClusterSegmentProcessor::Process

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 416 · function

```
void FCountTrianglesClusterSegmentProcessor::Process(uint TriStart,uint TriLength,uint MaterialIndex)
```

AST · строки 416–422

```
418 Вызывает checkSlow(MaterialIndex < RequestData.NumMaterials)
419 Объявляет — const uint SegmentIndex = SegmentMappingBuffer.Load<uint>((RequestData.SegmentMappingOffset + MaterialIndex) * uint(sizeof(uint)));
420 Объявляет — const uint MeshSegmentIndexCountIndex = GetMeshSegmentIndexCountIndex(MeshDataOffset, SegmentIndex);
421 Вызывает InterlockedAdd(MeshDataBuffer[MeshSegmentIndexCountIndex], TriLength * 3)
```

<a id="sym-925606"></a>

## FNaniteTraversalStreamOutCallback::Init

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 433 · function

```
void FNaniteTraversalStreamOutCallback::Init(uint InChildIndex,uint InLocalNodeIndex,uint GroupNodeFetchIndex)
```

AST · строки 433–442

```
435 Объявляет — const uint4 NodeData = GetGroupNodeData(GroupNodeFetchIndex);
437 Записывает в CandidateNode значение UnpackCandidateNodeRT(NodeData)
439 Записывает в PrimitiveData значение GetPrimitiveData(CandidateNode.PrimitiveId)
441 Записывает в AssemblyTransformIndex значение CandidateNode.AssemblyTransformIndex
```

<a id="sym-925607"></a>

## FNaniteTraversalStreamOutCallback::GetHierarchyNodeOffset

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 444 · function

```
uint FNaniteTraversalStreamOutCallback::GetHierarchyNodeOffset()
```

AST · строки 444–447

```
446 Возвращает ::GetHierarchyNodeOffset(PrimitiveData.NaniteHierarchyOffset, CandidateNode.NodeIndex)
```

<a id="sym-925608"></a>

## FNaniteTraversalStreamOutCallback::ShouldVisitChild

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 449 · function

```
bool FNaniteTraversalStreamOutCallback::ShouldVisitChild(FHierarchyNodeSlice HierarchyNodeSlice,bool bInVisible)
```

AST с фрагментами · строки 449–473

```
451 Объявляет — bool bShouldVisitChild = bInVisible;
453 Вложенное определение — BRANCH
459 Вложенное определение — BRANCH
472 Возвращает bShouldVisitChild
```

<a id="sym-925609"></a>

## FNaniteTraversalStreamOutCallback::OnPreProcessNodeBatch

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 475 · function

```
void FNaniteTraversalStreamOutCallback::OnPreProcessNodeBatch(uint GroupIndex)
```

AST · строки 475–478

```
476 Пустое тело функции.
```

<a id="sym-925610"></a>

## FNaniteTraversalStreamOutCallback::OnPostNodeVisit

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 480 · function

```
void FNaniteTraversalStreamOutCallback::OnPostNodeVisit(FHierarchyNodeSlice HierarchyNodeSlice)
```

AST · строки 480–483

```
481 Пустое тело функции.
```

<a id="sym-925611"></a>

## FNaniteTraversalStreamOutCallback::StoreChildNode

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 485 · function

```
void FNaniteTraversalStreamOutCallback::StoreChildNode(uint StoreIndex,FHierarchyNodeSlice HierarchyNodeSlice)
```

AST · строки 485–494

```
487 Объявляет — FCandidateNodeRT Node;
488 Записывает в Node.NodeIndex значение HierarchyNodeSlice.ChildStartReference
489 Записывает в Node.PrimitiveId значение CandidateNode.PrimitiveId
490 Записывает в Node.RequestIndex значение CandidateNode.RequestIndex
491 Записывает в Node.AssemblyTransformIndex значение AssemblyTransformIndex
493 Вызывает StoreCandidateNodeRT(Nodes, StoreIndex, Node)
```

<a id="sym-925612"></a>

## FNaniteTraversalStreamOutCallback::StoreCluster

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 496 · function

```
void FNaniteTraversalStreamOutCallback::StoreCluster(uint StoreIndex,FHierarchyNodeSlice HierarchyNodeSlice,uint ClusterIndex)
```

AST · строки 496–506

```
498 Объявляет — FCandidateCluster CandidateCluster;
499 Записывает в CandidateCluster.PrimitiveId значение CandidateNode.PrimitiveId
500 Записывает в CandidateCluster.RequestIndex значение CandidateNode.RequestIndex
501 Записывает в CandidateCluster.PageIndex значение HierarchyNodeSlice.ChildStartReference >> NANITE_MAX_CLUSTERS_PER_PAGE_BITS
502 Записывает в CandidateCluster.ClusterIndex значение ClusterIndex
503 Записывает в CandidateCluster.AssemblyTransformIndex значение AssemblyTransformIndex
505 Вызывает StoreCandidateClusterNoCheckRT(CandidateClusters, StoreIndex, CandidateCluster)
```

<a id="sym-925613"></a>

## FNaniteTraversalStreamOutCallback::LoadPackedCluster

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 508 · function

```
uint4 FNaniteTraversalStreamOutCallback::LoadPackedCluster(uint CandidateIndex)
```

AST · строки 508–512

```
510 Вызывает checkSlow(CandidateIndex < MaxCandidateClusters)
511 Возвращает uint4(CandidateClusters.Load3(CandidateIndex * GetCandidateClusterSizeRT()), 0u)
```

<a id="sym-925614"></a>

## FNaniteTraversalStreamOutCallback::IsNodeDataReady

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 514 · function

```
bool FNaniteTraversalStreamOutCallback::IsNodeDataReady(uint4 RawData)
```

AST · строки 514–517

```
516 Возвращает RawData.x != 0xFFFFFFFFu && RawData.y != 0xFFFFFFFFu && RawData.z != 0xFFFFFFFFu
```

<a id="sym-925615"></a>

## FNaniteTraversalStreamOutCallback::LoadCandidateNodeDataToGroup

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 519 · function

```
bool FNaniteTraversalStreamOutCallback::LoadCandidateNodeDataToGroup(uint NodeIndex,uint GroupIndex,bool bCheckIfReady=true)
```

AST · строки 519–530

```
521 Объявляет — uint4 NodeData = LoadCandidateNodeDataRT(Nodes, NodeIndex);
523 Объявляет — bool bNodeReady = IsNodeDataReady(NodeData);
524 Если (!bCheckIfReady || bNodeReady)
526   Вызывает SetGroupNodeData(GroupIndex, NodeData)
529 Возвращает bNodeReady
```

<a id="sym-925616"></a>

## FNaniteTraversalStreamOutCallback::ClearCandidateNodeData

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 532 · function

```
void FNaniteTraversalStreamOutCallback::ClearCandidateNodeData(uint NodeIndex)
```

Передаёт управление ClearCandidateNodeRT с аргументами Nodes, NodeIndex. Сам вызов записан как отдельная инструкция.

AST · строки 532–535

```
534 Вызывает ClearCandidateNodeRT(Nodes, NodeIndex)
```

<a id="sym-925617"></a>

## FNaniteTraversalStreamOutCallback::AddToClusterBatch

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 537 · function

```
void FNaniteTraversalStreamOutCallback::AddToClusterBatch(uint BatchIndex,uint Num)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 537–540

```
539 Вызывает check(false)
```

<a id="sym-925618"></a>

## FNaniteTraversalStreamOutCallback::ClearClusterBatch

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 542 · function

```
void FNaniteTraversalStreamOutCallback::ClearClusterBatch(uint BatchIndex)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 542–545

```
544 Вызывает check(false)
```

<a id="sym-925619"></a>

## FNaniteTraversalStreamOutCallback::LoadClusterBatch

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 547 · function

```
uint FNaniteTraversalStreamOutCallback::LoadClusterBatch(uint BatchIndex)
```

AST · строки 547–551

```
549 Вызывает check(false)
550 Возвращает 0
```

<a id="sym-925620"></a>

## FNaniteTraversalStreamOutCallback::ProcessCluster

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 553 · function

```
void FNaniteTraversalStreamOutCallback::ProcessCluster(uint4 PackedCluster)
```

AST · строки 553–595

```
555 Объявляет — FCandidateCluster CandidateCluster = UnpackCandidateClusterRT(PackedCluster);
557 Объявляет — FCluster Cluster = GetCluster(CandidateCluster.PageIndex, CandidateCluster.ClusterIndex);
559 Объявляет — bool bSmallEnoughToDraw = StreamOutCutError > Cluster.LODError;
560 Объявляет — bool bVisible = bSmallEnoughToDraw || (Cluster.Flags & NANITE_CLUSTER_FLAG_STREAMING_LEAF);
562 Вложенное определение — BRANCH
```

<a id="sym-925621"></a>

## AllocateRangesCommon

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 612 · function

```
bool AllocateRangesCommon(FNaniteStreamOutRequest RequestData)
```

AST · строки 612–655

```
614 Объявляет — const uint MeshDataOffset = RequestData.MeshDataOffset;
616 Объявляет — const uint MeshVertexBufferOffsetIndex = GetMeshVertexBufferOffsetIndex(MeshDataOffset);
617 Объявляет — const uint MeshIndexBufferOffsetIndex = GetMeshIndexBufferOffsetIndex(MeshDataOffset);
618 Объявляет — const uint MeshVertexCountIndex = GetMeshVertexCountIndex(MeshDataOffset);
619 Объявляет — const uint MeshIndexCountIndex = GetMeshIndexCountIndex(MeshDataOffset);
621 Объявляет — uint NumVertices = MeshDataBuffer[MeshVertexCountIndex];
622 Объявляет — uint NumIndices = 0;
623 Цикл — for (uint SegmentIndex = 0; SegmentIndex < RequestData.NumSegments; ++SegmentIndex)
625   Объявляет — const uint MeshSegmentIndexCountIndex = GetMeshSegmentIndexCountIndex(MeshDataOffset, SegmentIndex);
626   Объявляет — const uint MeshSegmentIndexBufferOffsetIndex = GetMeshSegmentIndexBufferOffsetIndex(MeshDataOffset, SegmentIndex);
628   Объявляет — const uint SegmentNumIndices = MeshDataBuffer[MeshSegmentIndexCountIndex];
630   Записывает в MeshDataBuffer[MeshSegmentIndexCountIndex] значение 0
631   Записывает в MeshDataBuffer[MeshSegmentIndexBufferOffsetIndex] значение NumIndices
633   Обновляет NumIndices операцией += с SegmentNumIndices
636 Записывает в MeshDataBuffer[MeshIndexCountIndex] значение NumIndices
638 Объявляет — uint BaseVertexOffset = 0u;
639 Объявляет — uint BaseIndexOffset = 0u;
640 Если (AllocateVertexAndIndexRanges(NumVertices, NumIndices, BaseVertexOffset, BaseIndexOffset))
642   Записывает в MeshDataBuffer[MeshVertexBufferOffsetIndex] значение BaseVertexOffset
643   Записывает в MeshDataBuffer[MeshIndexBufferOffsetIndex] значение BaseIndexOffset
645   Записывает в MeshDataBuffer[MeshVertexCountIndex] значение 0
647   Возвращает true
649 Иначе
651   Записывает в MeshDataBuffer[MeshVertexBufferOffsetIndex] значение 0xFFFFFFFFu
652   Записывает в MeshDataBuffer[MeshIndexBufferOffsetIndex] значение 0xFFFFFFFFu
653   Возвращает false
```

<a id="sym-925622"></a>

## StoreCandidateNodeRT

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 687 · prototype

```
StoreCandidateNodeRT(Nodes,NodeOffset,Node)
```

Вхождение вызова · строки 687–687

```
687 В теле другой функции вызывается StoreCandidateNodeRT(Nodes, NodeOffset, Node). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925623"></a>

## AllocateRangesCommon

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 714 · prototype

```
AllocateRangesCommon(RequestData)
```

Вхождение вызова · строки 714–714

```
714 В теле другой функции вызывается AllocateRangesCommon(RequestData). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925624"></a>

## StreamOutClusterCommon

Shaders/Private/Nanite/NaniteStreamOut.usf, строка 740 · prototype

```
StreamOutClusterCommon(Cluster,CandidateCluster,RequestData)
```

Вхождение вызова · строки 740–740

```
740 В теле другой функции вызывается StreamOutClusterCommon(Cluster, CandidateCluster, RequestData). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925625"></a>

## ClearStreamingRequestCount

Shaders/Private/Nanite/NaniteStreaming.usf, строка 12 · function

```
[numthreads (1,1,1)]void ClearStreamingRequestCount()
```

AST · строки 12–15

```
14 Записывает в OutStreamingRequests[0].RuntimeResourceID_Magic значение 0
```

<a id="sym-925626"></a>

## RequestPageRange

Shaders/Private/Nanite/NaniteStreaming.ush, строка 19 · function

```
void RequestPageRange(RWStructuredBuffer<FStreamingRequest> RequestsBuffer,uint RuntimeResourceID,uint ResourcePageRangeKey,uint PriorityCategory,float Priority)
```

AST · строки 19–49

```
21 Объявляет — const uint NumPagesOrPageRanges = ResourcePageRangeKey & NANITE_PAGE_RANGE_KEY_COUNT_MASK;
22 Объявляет — const bool bHasStreamingPages = (ResourcePageRangeKey & NANITE_PAGE_RANGE_KEY_FLAG_HAS_STREAMING_PAGES) != 0;
23 Если ((RenderFlags & NANITE_RENDER_FLAG_OUTPUT_STREAMING_REQUESTS) && NumPagesOrPageRanges > 0 && bHasStreamingPages)
25   Объявляет — uint Index;
26   Вызывает WaveInterlockedAddScalar_(RequestsBuffer[0].RuntimeResourceID_Magic, 1, Index)
28   Если (Index < StreamingRequestsBufferSize - 1)
30     Объявляет — const uint MinPriority = NANITE_SANITY_CHECK_STREAMING_REQUESTS ? (1u << NANITE_STREAMING_REQUEST_MAGIC_BITS) : 1u;
31     Объявляет — const uint UIntPriority = clamp((PriorityCategory << 30) | (asuint(Priority) >> 2), MinPriority, NANITE_MAX_PRIORITY_BEFORE_PARENTS);
33     Объявляет — FStreamingRequest Request;
34     Ветка препроцессора — #if NANITE_SANITY_CHECK_STREAMING_REQUESTS
35       Записывает в Request.RuntimeResourceID_Magic значение (RuntimeResourceID << NANITE_STREAMING_REQUEST_MAGIC_BITS)
36       Записывает в Request.ResourcePageRangeKey значение ResourcePageRangeKey
37       Записывает в Request.Priority_Magic значение UIntPriority & ~NANITE_STREAMING_REQUEST_MAGIC_MASK
38       Объявляет — const uint FrameNibble = StreamingRequestsBufferVersion & 0xF;
39       Обновляет Request.RuntimeResourceID_Magic операцией |= с 0x10 | FrameNibble
40       Обновляет Request.Priority_Magic операцией |= с 0x20 | FrameNibble
41       Ветка препроцессора — #else
42         Записывает в Request.RuntimeResourceID_Magic значение RuntimeResourceID
43         Записывает в Request.ResourcePageRangeKey значение ResourcePageRangeKey
44         Записывает в Request.Priority_Magic значение UIntPriority
46     Записывает в RequestsBuffer[Index + 1] значение Request
```

<a id="sym-925627"></a>

## EncodeBarycentrics

Shaders/Private/Nanite/NaniteTessellation.ush, строка 15 · function

```
uint EncodeBarycentrics(float3 Barycentrics)
```

AST с фрагментами · строки 15–32

```
17 Записывает в Barycentrics значение round( Barycentrics * BarycentricMax )
20 Объявляет — FLATTEN if( Barycentrics.x > max( Barycentrics.y, Barycentrics.z ) )
22 Записывает в Barycentrics.x значение BarycentricMax - Barycentrics.y - Barycentrics.z
23 Объявляет — else if( Barycentrics.y > Barycentrics.z )
24 Записывает в Barycentrics.y значение BarycentricMax - Barycentrics.x - Barycentrics.z
25 Объявляет — else Barycentrics.z = BarycentricMax - Barycentrics.x - Barycentrics.y;
28 Объявляет — uint Encoded;
29 Записывает в Encoded значение uint( Barycentrics.x )
30 Обновляет Encoded операцией |= с uint( Barycentrics.y ) << 16
31 Возвращает Encoded
```

<a id="sym-925628"></a>

## DecodeBarycentrics

Shaders/Private/Nanite/NaniteTessellation.ush, строка 34 · function

```
float3 DecodeBarycentrics(uint Encoded)
```

AST · строки 34–43

```
36 Объявляет — float3 Barycentrics;
38 Записывает в Barycentrics.x значение float(Encoded & 0xffff) / BarycentricMax
39 Записывает в Barycentrics.y значение float(Encoded >> 16) / BarycentricMax
40 Записывает в Barycentrics.z значение 1.0f - Barycentrics.x - Barycentrics.y
42 Возвращает Barycentrics
```

<a id="sym-925629"></a>

## CalcDisplacementLowTessDistance

Shaders/Private/Nanite/NaniteTessellation.ush, строка 49 · function

```
float CalcDisplacementLowTessDistance(FPrimitiveSceneData PrimitiveData,FInstanceSceneData InstanceData,FNaniteView NaniteView)
```

AST · строки 49–60

```
51 Объявляет — const float LowTessSize = PrimitiveData.MaterialDisplacementFadeOutSize;
52 Если (LowTessSize == 0.0f)
54   Возвращает 0.0f
58 Объявляет — const float MaxDisplacement = GetAbsMaxMaterialDisplacement(PrimitiveData);
59 Возвращает (MaxDisplacement * InstanceData.NonUniformScale.w * NaniteView.LODScale) / LowTessSize
```

<a id="sym-925630"></a>

## GetTessFactors

Shaders/Private/Nanite/NaniteTessellation.ush, строка 62 · function

```
float3 GetTessFactors(FNaniteView NaniteView,float3 PointView[3],float LowTessDistance)
```

AST · строки 62–101

```
64 Ветка препроцессора — #if 0
65   Объявляет — float2 PointPixels[3];
66   Цикл — for( uint i = 0; i < 3; i++ )
68     Объявляет — float4 PointClip = mul( float4( PointView[i], 1 ), NaniteView.ViewToClip );
69     Записывает в PointPixels[i] значение PointClip.xy / PointClip.w * float2(0.5, -0.5) * NaniteView.ViewSizeAndInvSize.xy
72   Объявляет — float3 TessFactors = { length( PointPixels[0] - PointPixels[1] ), length( PointPixels[1] - PointPixels[2] ), length( PointPixels[2] - PointPixels[0] ) };
78   Обновляет TessFactors операцией *= с InvDiceRate
79   Ветка препроцессора — #else
80     Объявляет — const bool bOrtho = NaniteView.ViewToClip[3][3] >= 1;
82     Объявляет — bool3 bDistant = false;
83     Объявляет — float3 TessFactors;
84     Цикл — for( uint i = 0; i < 3; i++ )
86       Объявляет — uint i0 = i;
87       Объявляет — uint i1 = (i + 1) % 3;
89       Объявляет — float EdgeScale = min( PointView[ i0 ].z, PointView[ i1 ].z );
90       Объявляет — float EdgeLength = length( PointView[ i0 ] - PointView[ i1 ] );
91       Записывает в EdgeScale значение bOrtho ? 1.0f : max( EdgeScale, NaniteView.NearPlane )
92       Записывает в TessFactors[i] значение EdgeLength / EdgeScale
93       Записывает в bDistant[i] значение !bOrtho && LowTessDistance > 0.0f && EdgeScale > LowTessDistance
96     Объявляет — const float LowTessMultiple = 0.25f;
97     Обновляет TessFactors операцией *= с NaniteView.LODScale * InvDiceRate * select(bDistant, LowTessMultiple, 1.0f)
100 Возвращает TessFactors
```

<a id="sym-925631"></a>

## GetSplitFactors

Shaders/Private/Nanite/NaniteTessellation.ush, строка 103 · function

```
float3 GetSplitFactors(float3 TessFactors)
```

AST · строки 103–123

```
105 Ветка препроцессора — #if 1
106   Возвращает TessFactors / NANITE_TESSELLATION_TABLE_SIZE
108   Ветка препроцессора — #elif 1
109     Объявляет — const float SizeLog2 = log2( TessellationTable_Size );
111     Объявляет — float MaxTessFactor = max3( TessFactors.x, TessFactors.y, TessFactors.z );
112     Объявляет — float ChildLevels = ceil( log2( MaxTessFactor ) / SizeLog2 ) - 1;
113     Объявляет — float Scale = saturate( exp2( -ChildLevels * SizeLog2 ) );
114     Возвращает TessFactors * Scale
115     Ветка препроцессора — #else
116       Обновляет TessFactors операцией /= с TessellationTable_Size
118       Объявляет — float MaxTessFactor = max3( TessFactors.x, TessFactors.y, TessFactors.z );
119       Если ( MaxTessFactor > TessellationTable_Size )
120         Обновляет TessFactors операцией *= с TessellationTable_Size / MaxTessFactor
121       Возвращает TessFactors
```

<a id="sym-925632"></a>

## CalculateUVDerivativeForDomainPoint

Shaders/Private/Nanite/NaniteTessellation.ush, строка 125 · function

```
float2 CalculateUVDerivativeForDomainPoint(FNaniteView NaniteView,float ViewZ,float UniformScale,float UVDensity)
```

AST · строки 125–133

```
131 Объявляет — const float dUV_dTri = rcp(GetProjectedEdgeLengthAtDepth(UVDensity * UniformScale, ViewZ, NaniteView) * InvDiceRate);
132 Возвращает dUV_dTri.xx
```

<a id="sym-925633"></a>

## FTessellatedPatch::Init

Shaders/Private/Nanite/NaniteTessellation.ush, строка 141 · function

```
void FTessellatedPatch::Init(float3 TessFactors,inout uint3 VertData,bool bImmediateTable)
```

AST · строки 141–185

```
143 Записывает в TessFactors значение ceil( TessFactors )
144 Записывает в TessFactors значение clamp( TessFactors, 1, NANITE_TESSELLATION_TABLE_SIZE )
146 Объявляет — float MaxTessFactor = max3( TessFactors.x, TessFactors.y, TessFactors.z );
152 Если ( TessFactors.y == MaxTessFactor )
154   Записывает в VertData значение VertData.yzx
155   Записывает в TessFactors значение TessFactors.yzx
158 Иначе
158   Если ( TessFactors.z == MaxTessFactor )
160     Записывает в VertData значение VertData.zxy
161     Записывает в TessFactors значение TessFactors.zxy
166 Объявляет — bool bFlipWinding = false;
167 Если ( TessFactors.y < TessFactors.z )
169   Записывает в VertData.xy значение VertData.yx
170   Записывает в TessFactors.yz значение TessFactors.zy
171   Записывает в bFlipWinding значение true
175 Объявляет — uint Pattern = uint( TessFactors.x + TessFactors.y * NANITE_TESSELLATION_TABLE_PO2_SIZE + TessFactors.z * NANITE_TESSELLATION_TABLE_PO2_SIZE * NANITE_TESSELLATION_TABLE_PO2_SIZE - (1 + NANITE_TESSELLATION_TABLE_PO2_SIZE + NANITE_TESSELLATION_TABLE_PO2_SIZE * NANITE_TESSELLATION_TABLE_PO2_SIZE) );
182 Обновляет Pattern операцией |= с bFlipWinding ? 0x1000 : 0
184 Вызывает Init( Pattern, bImmediateTable )
```

<a id="sym-925634"></a>

## FTessellatedPatch::Init

Shaders/Private/Nanite/NaniteTessellation.ush, строка 187 · function

```
void FTessellatedPatch::Init(uint InPattern,bool bImmediateTable)
```

AST · строки 187–193

```
189 Объявляет — const uint Offset = bImmediateTable ? (NANITE_TESSELLATION_TABLE_PO2_SIZE * NANITE_TESSELLATION_TABLE_PO2_SIZE * NANITE_TESSELLATION_TABLE_PO2_SIZE) : 0u;
190 Объявляет — const uint2 Tmp = TessellationTable_Offsets.Load2( 4 * 2 * ( Offset + ( InPattern & 0xfff ) ) );
191 Записывает в TableOffset значение Tmp.x
192 Записывает в Pattern_NumVerts_NumTris значение InPattern | Tmp.y
```

<a id="sym-925635"></a>

## FTessellatedPatch::GetPattern

Shaders/Private/Nanite/NaniteTessellation.ush, строка 195 · function

```
uint FTessellatedPatch::GetPattern()
```

AST · строки 195–195

```
195 Возвращает Pattern_NumVerts_NumTris & 0x1FFFu
```

<a id="sym-925636"></a>

## FTessellatedPatch::GetNumVerts

Shaders/Private/Nanite/NaniteTessellation.ush, строка 196 · function

```
uint FTessellatedPatch::GetNumVerts()
```

AST · строки 196–196

```
196 Возвращает ( Pattern_NumVerts_NumTris >> 13 ) & 0x1FFu
```

<a id="sym-925637"></a>

## FTessellatedPatch::GetNumTris

Shaders/Private/Nanite/NaniteTessellation.ush, строка 197 · function

```
uint FTessellatedPatch::GetNumTris()
```

AST · строки 197–197

```
197 Возвращает Pattern_NumVerts_NumTris >> 22
```

<a id="sym-925638"></a>

## FTessellatedPatch::GetVert

Shaders/Private/Nanite/NaniteTessellation.ush, строка 199 · function

```
float3 FTessellatedPatch::GetVert(uint VertIndex)
```

AST · строки 199–204

```
201 Объявляет — uint BarycentricsEncoded = TessellationTable_VertsAndIndexes.Load( 4 * ( TableOffset + VertIndex ) );
203 Возвращает DecodeBarycentrics( BarycentricsEncoded )
```

<a id="sym-925639"></a>

## FTessellatedPatch::GetIndexes

Shaders/Private/Nanite/NaniteTessellation.ush, строка 206 · function

```
uint3 FTessellatedPatch::GetIndexes(uint TriIndex)
```

AST · строки 206–222

```
208 Объявляет — uint PackedIndexes = TessellationTable_VertsAndIndexes.Load( 4 * ( TableOffset + GetNumVerts() + TriIndex ) );
210 Объявляет — uint3 VertIndexes;
211 Записывает в VertIndexes[0] значение ( PackedIndexes >> 0 ) & 1023
212 Записывает в VertIndexes[1] значение ( PackedIndexes >> 10 ) & 1023
213 Записывает в VertIndexes[2] значение ( PackedIndexes >> 20 ) & 1023
217 Объявляет — bool bFlipWinding = Pattern_NumVerts_NumTris & 0x1000;
218 Если ( bFlipWinding )
219   Записывает в VertIndexes.yz значение VertIndexes.zy
221 Возвращает VertIndexes
```

<a id="sym-925640"></a>

## FTessellatedPatch::GetTriangleEncoded

Shaders/Private/Nanite/NaniteTessellation.ush, строка 224 · function

```
uint3 FTessellatedPatch::GetTriangleEncoded(uint TriIndex)
```

AST · строки 224–251

```
226 Объявляет — uint3 VertIndexes = GetIndexes( TriIndex );
228 Объявляет — uint Pattern = GetPattern();
229 Объявляет — uint3 Shift, Mask;
230 Цикл — for( int i = 0; i < 3; i++ )
232   Записывает в Shift[i] значение BitFieldExtractU32( Pattern, 1, i + 25 ) << 4
233   Записывает в Mask[i] значение BitFieldExtractU32( Pattern, 1, i + 28 ) << 4
234   Записывает в Mask[i] значение BitFieldMaskU32( Mask[i], 0 )
237 Объявляет — uint3 Encoded;
238 Цикл — for( int i = 0; i < 3; i++ )
240   Объявляет — uint BarycentricsEncoded = TessellationTable_VertsAndIndexes.Load( 4 * ( TableOffset + VertIndexes[i] ) );
242   Объявляет — uint3 Barycentrics;
243   Записывает в Barycentrics.x значение BarycentricsEncoded & 0xffff
244   Записывает в Barycentrics.y значение BarycentricsEncoded >> 16
245   Записывает в Barycentrics.z значение BarycentricMax - Barycentrics.x - Barycentrics.y
247   Записывает в Barycentrics значение ( Barycentrics & Mask ) << Shift
248   Записывает в Encoded[i] значение Barycentrics.x | Barycentrics.y | Barycentrics.z
250 Возвращает Encoded
```

<a id="sym-925641"></a>

## FTessellatedPatch::GetTessFactors

Shaders/Private/Nanite/NaniteTessellation.ush, строка 253 · function

```
uint3 FTessellatedPatch::GetTessFactors()
```

AST · строки 253–265

```
255 Объявляет — uint Packed = GetPattern() & 0xfff;
256 Обновляет Packed операцией -= с (1 + NANITE_TESSELLATION_TABLE_PO2_SIZE + NANITE_TESSELLATION_TABLE_PO2_SIZE * NANITE_TESSELLATION_TABLE_PO2_SIZE)
258 Объявляет — uint3 TessFactors;
259 Цикл — for( int i = 0; i < 3; i++ )
261   Записывает в TessFactors[i] значение Packed % NANITE_TESSELLATION_TABLE_PO2_SIZE
262   Обновляет Packed операцией /= с NANITE_TESSELLATION_TABLE_PO2_SIZE
264 Возвращает TessFactors
```

<a id="sym-925642"></a>

## WaveReadLaneAt

Shaders/Private/Nanite/NaniteTessellation.ush, строка 269 · function

```
FTessellatedPatch WaveReadLaneAt(FTessellatedPatch In,uint SrcIndex)
```

AST · строки 269–275

```
271 Объявляет — FTessellatedPatch Out;
272 Записывает в Out.TableOffset значение WaveReadLaneAt( In.TableOffset, SrcIndex )
273 Записывает в Out.Pattern_NumVerts_NumTris значение WaveReadLaneAt( In.Pattern_NumVerts_NumTris, SrcIndex )
274 Возвращает Out
```

<a id="sym-925643"></a>

## FSplitPatch::Decode

Shaders/Private/Nanite/NaniteTessellation.ush, строка 284 · function

```
void FSplitPatch::Decode(uint4 Encoded)
```

AST · строки 284–289

```
286 Вызывает UnpackClusterIndexAndTriIndex(Encoded.x, VisibleClusterIndex, TriIndex)
287 Цикл — for( int i = 0; i < 3; i++ )
288   Записывает в Barycentrics[i] значение DecodeBarycentrics( Encoded[ i + 1 ] )
```

<a id="sym-925644"></a>

## FSplitPatch::TransformBarycentrics

Shaders/Private/Nanite/NaniteTessellation.ush, строка 291 · function

```
float3 FSplitPatch::TransformBarycentrics(float3 Local)
```

Возвращает результат INVARIANT с аргументами  Barycentrics[0] * Local.x + Barycentrics[1] * Local.y + Barycentrics[2] * Local.z . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–297

```
293 Возвращает INVARIANT( Barycentrics[0] * Local.x + Barycentrics[1] * Local.y + Barycentrics[2] * Local.z )
```

<a id="sym-925645"></a>

## FSplitPatch::TransformBarycentrics

Shaders/Private/Nanite/NaniteTessellation.ush, строка 299 · function

```
FBarycentrics FSplitPatch::TransformBarycentrics(FBarycentrics Local)
```

AST · строки 299–306

```
301 Объявляет — FBarycentrics Global;
302 Записывает в Global.Value значение TransformBarycentrics( Local.Value )
303 Записывает в Global.Value_dx значение TransformBarycentrics( Local.Value_dx )
304 Записывает в Global.Value_dy значение TransformBarycentrics( Local.Value_dy )
305 Возвращает Global
```

<a id="sym-925646"></a>

## WaveReadLaneAt

Shaders/Private/Nanite/NaniteTessellation.ush, строка 310 · function

```
FSplitPatch WaveReadLaneAt(FSplitPatch In,uint SrcIndex)
```

AST · строки 310–321

```
312 Объявляет — FSplitPatch Result;
314 Записывает в Result.VisibleClusterIndex значение WaveReadLaneAt(In.VisibleClusterIndex, SrcIndex)
315 Записывает в Result.TriIndex значение WaveReadLaneAt(In.TriIndex, SrcIndex)
316 Записывает в Result.Barycentrics[0] значение WaveReadLaneAt(In.Barycentrics[0], SrcIndex)
317 Записывает в Result.Barycentrics[1] значение WaveReadLaneAt(In.Barycentrics[1], SrcIndex)
318 Записывает в Result.Barycentrics[2] значение WaveReadLaneAt(In.Barycentrics[2], SrcIndex)
320 Возвращает Result
```

<a id="sym-925647"></a>

## GetSplitWorkQueue_DataBuffer

Shaders/Private/Nanite/NaniteTessellation.ush, строка 332 · function

```
RWByteAddressBuffer GetSplitWorkQueue_DataBuffer()
```

AST · строки 332–332

```
332 Возвращает SplitWorkQueue_DataBuffer
```

<a id="sym-925648"></a>

## GetSplitWorkQueue_StateBuffer

Shaders/Private/Nanite/NaniteTessellation.ush, строка 333 · function

```
RWStructuredBuffer<FWorkQueueState> GetSplitWorkQueue_StateBuffer()
```

AST · строки 333–333

```
333 Возвращает SplitWorkQueue_StateBuffer
```

<a id="sym-925649"></a>

## GetOccludedPatches_DataBuffer

Shaders/Private/Nanite/NaniteTessellation.ush, строка 344 · function

```
RWByteAddressBuffer GetOccludedPatches_DataBuffer()
```

AST · строки 344–344

```
344 Возвращает OccludedPatches_DataBuffer
```

<a id="sym-925650"></a>

## GetOccludedPatches_StateBuffer

Shaders/Private/Nanite/NaniteTessellation.ush, строка 345 · function

```
RWStructuredBuffer<FWorkQueueState> GetOccludedPatches_StateBuffer()
```

AST · строки 345–345

```
345 Возвращает OccludedPatches_StateBuffer
```

<a id="sym-925651"></a>

## GetPageDiskHeader

Shaders/Private/Nanite/NaniteTranscode.usf, строка 62 · function

```
FPageDiskHeader GetPageDiskHeader(uint PageBaseOffset)
```

AST · строки 62–74

```
64 Объявляет — const uint4 Data0 = SrcPageBuffer.Load4(PageBaseOffset + 0);
65 Объявляет — const uint Data1 = SrcPageBuffer.Load(PageBaseOffset + 16);
67 Объявляет — FPageDiskHeader DiskHeader;
68 Записывает в DiskHeader.NumClusters значение Data0.x
69 Записывает в DiskHeader.NumRawFloat4s значение Data0.y
70 Записывает в DiskHeader.NumVertexRefs значение Data0.z
71 Записывает в DiskHeader.StripBitmaskOffset значение Data0.w
72 Записывает в DiskHeader.VertexRefBitmaskOffset значение Data1
73 Возвращает DiskHeader
```

<a id="sym-925652"></a>

## GetClusterDiskHeader

Shaders/Private/Nanite/NaniteTranscode.usf, строка 76 · function

```
FClusterDiskHeader GetClusterDiskHeader(uint PageBaseOffset,uint ClusterIndex)
```

AST · строки 76–96

```
78 Объявляет — const uint ByteOffset = PageBaseOffset + SIZEOF_PAGE_DISK_HEADER + ClusterIndex * SIZEOF_CLUSTER_DISK_HEADER;
80 Объявляет — const uint4 Data0 = SrcPageBuffer.Load4(ByteOffset);
81 Объявляет — const uint4 Data1 = SrcPageBuffer.Load4(ByteOffset + 16);
82 Объявляет — const uint2 Data2 = SrcPageBuffer.Load2(ByteOffset + 32);
84 Объявляет — FClusterDiskHeader Header;
85 Записывает в Header.DecodeInfoOffset значение Data0.x
86 Записывает в Header.IndexDataOffset значение Data0.y
87 Записывает в Header.PageClusterMapOffset значение Data0.z
88 Записывает в Header.VertexRefDataOffset значение Data0.w
89 Записывает в Header.LowBytesDataOffset значение Data1.x
90 Записывает в Header.MidBytesDataOffset значение Data1.y
91 Записывает в Header.HighBytesDataOffset значение Data1.z
92 Записывает в Header.NumVertexRefs значение Data1.w
93 Записывает в Header.NumPrevRefVerticesBeforeDwords значение Data2.x
94 Записывает в Header.NumPrevNewVerticesBeforeDwords значение Data2.y
95 Возвращает Header
```

<a id="sym-925653"></a>

## GetClusterInstallInfo

Shaders/Private/Nanite/NaniteTranscode.usf, строка 98 · function

```
FClusterInstallInfo GetClusterInstallInfo(uint Index)
```

AST · строки 98–111

```
100 Объявляет — const FPackedClusterInstallInfo PackedData = ClusterInstallInfoBuffer[Index];
102 Объявляет — FClusterInstallInfo Info;
103 Записывает в Info.LocalPageIndex значение PackedData.LocalPageIndex_LocalClusterIndex >> NANITE_MAX_CLUSTERS_PER_PAGE_BITS
105 Записывает в Info.LocalClusterIndex значение BitFieldExtractU32(PackedData.LocalPageIndex_LocalClusterIndex, NANITE_MAX_CLUSTERS_PER_PAGE_BITS, 0)
106 Обновляет Info.LocalClusterIndex операцией += с ZeroUniform
107 Записывает в Info.SrcPageOffset значение PackedData.SrcPageOffset
108 Записывает в Info.DstPageOffset значение PackedData.DstPageOffset
109 Записывает в Info.PageDependenciesOffset значение PackedData.PageDependenciesOffset
110 Возвращает Info
```

<a id="sym-925654"></a>

## ReadUnalignedDword

Shaders/Private/Nanite/NaniteTranscode.usf, строка 113 · function

```
uint ReadUnalignedDword(ByteAddressBuffer InputBuffer,uint BaseAddressInBytes,int BitOffset)
```

AST · строки 113–121

```
115 Объявляет — const uint ByteAddress = BaseAddressInBytes + (BitOffset >> 3);
116 Объявляет — const uint AlignedByteAddress = ByteAddress & ~3u;
117 Записывает в BitOffset значение ((ByteAddress & 3u) << 3) | (BitOffset & 7u)
119 Объявляет — const uint2 Data = InputBuffer.Load2(AlignedByteAddress);
120 Возвращает BitAlignU32(Data.y, Data.x, BitOffset)
```

<a id="sym-925655"></a>

## ReadBytes

Shaders/Private/Nanite/NaniteTranscode.usf, строка 124 · function

```
uint4 ReadBytes(ByteAddressBuffer InputBuffer,uint BaseAddress,uint Index)
```

AST · строки 124–145

```
126 Объявляет — const uint Address = BaseAddress + Index * NumComponents;
128 Объявляет — uint4 Result = 0;
129 Если (NumComponents == 1)
131   Объявляет — const uint Data = InputBuffer.Load(Address & ~3u);
132   Записывает в Result.x значение ByteAlignU32(0, Data, Address) & 0xFF
134 Иначе
136   Объявляет — const uint2 Data = InputBuffer.Load2(Address & ~3u);
137   Объявляет — const uint AlignedData = ByteAlignU32(Data.y, Data.x, Address);
139   Записывает в Result.x значение AlignedData & 0xFFu
140   Записывает в Result.y значение NumComponents >= 2 ? BitFieldExtractU32(AlignedData, 8, 8) : 0u
141   Записывает в Result.z значение NumComponents >= 3 ? BitFieldExtractU32(AlignedData, 8, 16) : 0u
142   Записывает в Result.w значение NumComponents >= 4 ? (AlignedData >> 24) : 0u
144 Возвращает Result
```

<a id="sym-925656"></a>

## DecodeZigZag

Shaders/Private/Nanite/NaniteTranscode.usf, строка 147 · function

```
int DecodeZigZag(uint Data)
```

AST · строки 147–151

```
150 Возвращает int(Data >> 1) ^ BitFieldExtractI32(Data, 1, 0)
```

<a id="sym-925657"></a>

## LowMidHighIncrement

Shaders/Private/Nanite/NaniteTranscode.usf, строка 153 · function

```
uint3 LowMidHighIncrement(uint NumBytesPerValue,uint Num)
```

Возвращает результат uint3 с аргументами  NumBytesPerValue >= 1 ? Num : 0u, NumBytesPerValue >= 2 ? Num : 0u, NumBytesPerValue >= 3 ? Num : 0u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–158

```
155 Возвращает uint3( NumBytesPerValue >= 1 ? Num : 0u, NumBytesPerValue >= 2 ? Num : 0u, NumBytesPerValue >= 3 ? Num : 0u)
```

<a id="sym-925658"></a>

## UnpackZigZagDeltas

Shaders/Private/Nanite/NaniteTranscode.usf, строка 161 · function

```
int4 UnpackZigZagDeltas(ByteAddressBuffer InputBuffer,uint3 LowMidHighOffsets,uint BytesPerDelta,uint Index,inout int4 PrevLastValue)
```

AST · строки 161–189

```
163 Объявляет — uint4 PackedValues = 0;
164 Если (MaxBytesPerDelta >= 3 && BytesPerDelta >= 3)
166   Обновляет PackedValues операцией |= с ReadBytes<NumComponents>(InputBuffer, LowMidHighOffsets.z, Index) << 16
169 Если (MaxBytesPerDelta >= 2 && BytesPerDelta >= 2)
171   Обновляет PackedValues операцией |= с ReadBytes<NumComponents>(InputBuffer, LowMidHighOffsets.y, Index) << 8
174 Если (MaxBytesPerDelta >= 1 && BytesPerDelta >= 1)
176   Обновляет PackedValues операцией |= с ReadBytes<NumComponents>(InputBuffer, LowMidHighOffsets.x, Index)
179 Объявляет — int4 Value = 0;
180 Записывает в Value.x значение WaveInclusivePrefixSum(DecodeZigZag(PackedValues.x))
181 Если (NumComponents >= 2)
181   Записывает в Value.y значение WaveInclusivePrefixSum(DecodeZigZag(PackedValues.y))
182 Если (NumComponents >= 3)
182   Записывает в Value.z значение WaveInclusivePrefixSum(DecodeZigZag(PackedValues.z))
183 Если (NumComponents >= 4)
183   Записывает в Value.w значение WaveInclusivePrefixSum(DecodeZigZag(PackedValues.w))
185 Обновляет Value операцией += с PrevLastValue
186 Записывает в PrevLastValue значение WaveReadLaneLast(Value)
188 Возвращает Value
```

<a id="sym-925659"></a>

## CopyDwords

Shaders/Private/Nanite/NaniteTranscode.usf, строка 192 · function

```
void CopyDwords(RWByteAddressBuffer DstBuffer,uint DstAddress,ByteAddressBuffer SrcBuffer,uint SrcAddress,uint NumDwords)
```

AST · строки 192–198

```
194 Цикл — for(uint i = 0; i < NumDwords; i++)
196   Вызывает DstBuffer.Store(DstAddress + i * 4, SrcBuffer.Load(SrcAddress + i * 4))
```

<a id="sym-925660"></a>

## UnpackStripIndices

Shaders/Private/Nanite/NaniteTranscode.usf, строка 200 · function

```
uint3 UnpackStripIndices(uint SrcPageBaseOffset,FPageDiskHeader PageDiskHeader,FClusterDiskHeader ClusterDiskHeader,uint LocalClusterIndex,uint TriIndex)
```

AST · строки 200–298

```
202 Объявляет — const uint DwordIndex = TriIndex >> 5;
203 Объявляет — const uint BitIndex = TriIndex & 31u;
206 Объявляет — const uint3 StripBitmasks = SrcPageBuffer.Load3(SrcPageBaseOffset + PageDiskHeader.StripBitmaskOffset + (LocalClusterIndex * (NANITE_MAX_CLUSTER_TRIANGLES / 32) + DwordIndex) * 12);
208 Объявляет — const uint SMask = StripBitmasks.x;
209 Объявляет — const uint LMask = StripBitmasks.y;
210 Объявляет — const uint WMask = StripBitmasks.z;
211 Объявляет — const uint SLMask = SMask & LMask;
214 Объявляет — const uint HeadRefVertexMask = (SLMask | ~SMask) & WMask;
216 Объявляет — const uint PrevBitsMask = (1u << BitIndex) - 1u;
218 Объявляет — const uint NumPrevRefVerticesBeforeDword = DwordIndex ? BitFieldExtractU32(ClusterDiskHeader.NumPrevRefVerticesBeforeDwords, 10u, DwordIndex * 10u - 10u) : 0u;
219 Объявляет — const uint NumPrevNewVerticesBeforeDword = DwordIndex ? BitFieldExtractU32(ClusterDiskHeader.NumPrevNewVerticesBeforeDwords, 10u, DwordIndex * 10u - 10u) : 0u;
221 Объявляет — int CurrentDwordNumPrevRefVertices = (countbits(SLMask & PrevBitsMask) << 1) + countbits(WMask & PrevBitsMask);
222 Объявляет — int CurrentDwordNumPrevNewVertices = (countbits(SMask & PrevBitsMask) << 1) + BitIndex - CurrentDwordNumPrevRefVertices;
224 Объявляет — int NumPrevRefVertices = NumPrevRefVerticesBeforeDword + CurrentDwordNumPrevRefVertices;
225 Объявляет — int NumPrevNewVertices = NumPrevNewVerticesBeforeDword + CurrentDwordNumPrevNewVertices;
227 Объявляет — const int IsStart = BitFieldExtractI32(SMask, 1, BitIndex);
228 Объявляет — const int IsLeft = BitFieldExtractI32(LMask, 1, BitIndex);
229 Объявляет — const int IsRef = BitFieldExtractI32(WMask, 1, BitIndex);
231 Объявляет — const uint BaseVertex = NumPrevNewVertices - 1u;
233 Объявляет — uint3 OutIndices;
234 Объявляет — uint ReadBaseAddress = SrcPageBaseOffset + ClusterDiskHeader.IndexDataOffset;
235 Объявляет — uint IndexData = ReadUnalignedDword(SrcPageBuffer, ReadBaseAddress, (NumPrevRefVertices + ~IsStart) * 5);
237 Если (IsStart)
239   Объявляет — const int MinusNumRefVertices = (IsLeft << 1) + IsRef;
240   Объявляет — uint NextVertex = NumPrevNewVertices;
242   Если (MinusNumRefVertices <= -1)
242     Записывает в OutIndices.x значение BaseVertex - (IndexData & 31u)
242     Обновляет IndexData операцией >>= с 5
243   Иначе
243     Записывает в OutIndices[0] значение NextVertex++
244   Если (MinusNumRefVertices <= -2)
244     Записывает в OutIndices.y значение BaseVertex - (IndexData & 31u)
244     Обновляет IndexData операцией >>= с 5
245   Иначе
245     Записывает в OutIndices[1] значение NextVertex++
246   Если (MinusNumRefVertices <= -3)
246     Записывает в OutIndices.z значение BaseVertex - (IndexData & 31u)
247   Иначе
247     Записывает в OutIndices[2] значение NextVertex++
249 Иначе
252   Объявляет — const uint PrevBitIndex = BitIndex - 1u;
253   Объявляет — const int IsPrevStart = BitFieldExtractI32(SMask, 1, PrevBitIndex);
254   Объявляет — const int IsPrevHeadRef = BitFieldExtractI32(HeadRefVertexMask, 1, PrevBitIndex);
256   Объявляет — const int NumPrevNewVerticesInTriangle = IsPrevStart & (3u - ((BitFieldExtractU32( /*SLMask*/ LMask, 1, PrevBitIndex) << 1) | BitFieldExtractU32( /*SMask &*/ WMask, 1, PrevBitIndex)));
259   Записывает в OutIndices.y значение BaseVertex + (IsPrevHeadRef & (NumPrevNewVerticesInTriangle - (IndexData & 31u)))
261   Записывает в OutIndices.z значение NumPrevNewVertices + (IsRef & (-1 - BitFieldExtractU32(IndexData, 5, 5)))
265   Объявляет — const uint SearchMask = SMask | (LMask ^ IsLeft);
266   Объявляет — const uint FoundBitIndex = firstbithigh(SearchMask & PrevBitsMask);
267   Объявляет — const int IsFoundCaseS = BitFieldExtractI32(SMask, 1, FoundBitIndex);
269   Объявляет — const uint FoundPrevBitsMask = (1u << FoundBitIndex) - 1u;
270   Объявляет — int FoundCurrentDwordNumPrevRefVertices = (countbits(SLMask & FoundPrevBitsMask) << 1) + countbits(WMask & FoundPrevBitsMask);
271   Объявляет — int FoundCurrentDwordNumPrevNewVertices = (countbits(SMask & FoundPrevBitsMask) << 1) + FoundBitIndex - FoundCurrentDwordNumPrevRefVertices;
273   Объявляет — int FoundNumPrevNewVertices = NumPrevNewVerticesBeforeDword + FoundCurrentDwordNumPrevNewVertices;
274   Объявляет — int FoundNumPrevRefVertices = NumPrevRefVerticesBeforeDword + FoundCurrentDwordNumPrevRefVertices;
276   Объявляет — const uint FoundNumRefVertices = (BitFieldExtractU32(LMask, 1, FoundBitIndex) << 1) + BitFieldExtractU32(WMask, 1, FoundBitIndex);
277   Объявляет — const uint IsBeforeFoundRefVertex = BitFieldExtractU32(HeadRefVertexMask, 1, FoundBitIndex - 1);
280   Объявляет — const int ReadOffset = IsFoundCaseS ? IsLeft : 1;
281   Объявляет — const uint FoundIndexData = ReadUnalignedDword(SrcPageBuffer, ReadBaseAddress, (FoundNumPrevRefVertices - ReadOffset) * 5);
282   Объявляет — const uint FoundIndex = (FoundNumPrevNewVertices - 1u) - BitFieldExtractU32(FoundIndexData, 5, 0);
284   Объявляет — bool bCondition = IsFoundCaseS ? ((int)FoundNumRefVertices >= 1 - IsLeft) : IsBeforeFoundRefVertex;
285   Объявляет — int FoundNewVertex = FoundNumPrevNewVertices + (IsFoundCaseS ? (IsLeft & (FoundNumRefVertices == 0)) : -1);
286   Записывает в OutIndices.x значение bCondition ? FoundIndex : FoundNewVertex
291   Если (IsLeft)
293     Записывает в OutIndices.yz значение OutIndices.zy
297 Возвращает OutIndices
```

<a id="sym-925661"></a>

## TranscodeVertexAttributes

Shaders/Private/Nanite/NaniteTranscode.usf, строка 301 · function

```
void TranscodeVertexAttributes(FPageDiskHeader PageDiskHeader,FClusterDiskHeader ClusterDiskHeader,FCluster Cluster,uint DstPageBaseOffset,uint LocalClusterIndex,uint VertexIndex,FCluster RefCluster,uint RefPageBaseOffset,uint RefVertexIndex,uint SrcPageBaseOffset)
```

AST с фрагментами · строки 301–363

```
304 Объявляет — const uint CompileTimeMaxAttributeBits = CalculateMaxAttributeBits(NumTexCoords, Cluster.CompileTimeCouldBeCurve);
306 Объявляет — FBitStreamWriterState OutputStream = BitStreamWriter_Create_Aligned(DstPageBaseOffset + Cluster.AttributeOffset, VertexIndex * Cluster.BitsPerAttribute);
308 Объявляет — FBitStreamReaderState InputStream = BitStreamReader_Create_Aligned(RefPageBaseOffset + RefCluster.AttributeOffset, RefVertexIndex * RefCluster.BitsPerAttribute, CompileTimeMaxAttributeBits);
311 Объявляет — const uint PackedNormal = BitStreamReader_Read_RW(DstPageBuffer, InputStream, 2 * Cluster.NormalPrecision, 2 * NANITE_MAX_NORMAL_QUANTIZATION_BITS);
312 Вызывает BitStreamWriter_Writer(DstPageBuffer, OutputStream, PackedNormal, 2 * Cluster.NormalPrecision, 2 * NANITE_MAX_NORMAL_QUANTIZATION_BITS)
315 Объявляет — const int NumTangentBits = (Cluster.bHasTangents ? (1 + Cluster.TangentPrecision) : 0);
316 Объявляет — const uint PackedTangent = BitStreamReader_Read_RW(DstPageBuffer, InputStream, NumTangentBits, 1 + NANITE_MAX_TANGENT_QUANTIZATION_BITS);
317 Вызывает BitStreamWriter_Writer(DstPageBuffer, OutputStream, PackedTangent, NumTangentBits, 1 + NANITE_MAX_TANGENT_QUANTIZATION_BITS)
320 Объявляет — const int NumCurveRadiusBits = Cluster.bHasCurveRadius ? Cluster.CurveRadiusBits : 0;
321 Объявляет — const uint PackedCurveRadius = BitStreamReader_Read_RW(DstPageBuffer, InputStream, NumCurveRadiusBits, NANITE_MAX_CURVE_RADIUS_QUANTIZATION_BITS);
322 Вызывает BitStreamWriter_Writer(DstPageBuffer, OutputStream, PackedCurveRadius, NumCurveRadiusBits, NANITE_MAX_CURVE_RADIUS_QUANTIZATION_BITS)
326 Объявляет — const uint4 SrcComponentBits = UnpackToUint4(RefCluster.ColorBits, 4);
327 Объявляет — const uint4 SrcColorDelta = BitStreamReader_Read4_RW(DstPageBuffer, InputStream, SrcComponentBits, 8);
329 Если (Cluster.ColorMode == NANITE_VERTEX_COLOR_MODE_VARIABLE)
331   Объявляет — const uint SrcPackedColorDelta = SrcColorDelta.x | (SrcColorDelta.y << 8) | (SrcColorDelta.z << 16) | (SrcColorDelta.w << 24);
332   Объявляет — const uint PackedColor = RefCluster.ColorMin + SrcPackedColorDelta;
334   Объявляет — const uint4 DstComponentBits = UnpackToUint4(Cluster.ColorBits, 4);
335   Объявляет — const uint DstPackedColorDelta = PackedColor - Cluster.ColorMin;
337   Объявляет — const uint PackedDeltaColor = BitFieldExtractU32(DstPackedColorDelta, 8, 0) | (BitFieldExtractU32(DstPackedColorDelta, 8, 8) << (DstComponentBits.x)) | (BitFieldExtractU32(DstPackedColorDelta, 8, 16) << (DstComponentBits.x + DstComponentBits.y)) | (BitFieldExtractU32(DstPackedColorDelta, 8, 24) << (DstComponentBits.x + DstComponentBits.y + DstComponentBits.z));
342   Вызывает BitStreamWriter_Writer(DstPageBuffer, OutputStream, PackedDeltaColor, DstComponentBits.x + DstComponentBits.y + DstComponentBits.z + DstComponentBits.w, 4 * NANITE_MAX_COLOR_QUANTIZATION_BITS)
347 Вызывает UNROLL_N(NANITE_MAX_UVS)
348 Цикл — for (uint TexCoordIndex = 0; TexCoordIndex < NumTexCoords ; TexCoordIndex++)
351   Объявляет — const FUVHeader SrcUVHeader = GetUVHeader(DstPageBuffer, RefPageBaseOffset + RefCluster.DecodeInfoOffset, TexCoordIndex);
353   Объявляет — const FUVHeader DstUVHeader = GetUVHeader(SrcPageBuffer, SrcPageBaseOffset + ClusterDiskHeader.DecodeInfoOffset, TexCoordIndex);
355   Объявляет — const uint2 SrcLocalUV = BitStreamReader_Read2_RW(DstPageBuffer, InputStream, SrcUVHeader.NumBits, NANITE_MAX_TEXCOORD_COMPONENT_BITS);
356   Объявляет — const uint2 DstLocalUV = SrcLocalUV + SrcUVHeader.Min - DstUVHeader.Min;
358   Вызывает BitStreamWriter_Writer(DstPageBuffer, OutputStream, DstLocalUV.x, DstUVHeader.NumBits.x, NANITE_MAX_TEXCOORD_COMPONENT_BITS)
359   Вызывает BitStreamWriter_Writer(DstPageBuffer, OutputStream, DstLocalUV.y, DstUVHeader.NumBits.y, NANITE_MAX_TEXCOORD_COMPONENT_BITS)
362 Вызывает BitStreamWriter_Flush(DstPageBuffer, OutputStream)
```

<a id="sym-925662"></a>

## BuildRefTable

Shaders/Private/Nanite/NaniteTranscode.usf, строка 369 · function

```
void BuildRefTable(uint AlignedBitmaskOffset,uint NumVerts,uint WaveNumActiveLanes,uint GroupIndex)
```

AST · строки 369–396

```
371 Записывает в NumVerts значение min( NumVerts, NANITE_MAX_CLUSTER_VERTICES )
373 Объявляет — uint NumPrevPassRefs = 0u;
374 Объявляет — uint ReadOffset = AlignedBitmaskOffset;
375 Цикл — for (uint VertexIndex = GroupIndex; VertexIndex < NumVerts; VertexIndex += WaveNumActiveLanes)
377   Объявляет — const uint RefMask = SrcPageBuffer.Load(AlignedBitmaskOffset + (VertexIndex >> 5) * 4);
378   Объявляет — const bool bRef = BitFieldExtractU32(RefMask, 1, VertexIndex & 31u) != 0;
380   Объявляет — const uint NumMaskedRefs = WavePrefixCountBits(bRef);
382   Объявляет — const uint RefIndex = NumPrevPassRefs + NumMaskedRefs;
383   Объявляет — const uint NonRefIndex = VertexIndex - RefIndex;
385   Если (bRefToVertex && bRef)
387     Записывает в GroupRefToVertex[RefIndex] значение VertexIndex
389   Если (bNonRefToVertex && !bRef)
391     Записывает в GroupNonRefToVertex[NonRefIndex] значение VertexIndex
394   Обновляет NumPrevPassRefs операцией += с WaveActiveCountBits(bRef)
```

<a id="sym-925663"></a>

## PageHeaderFromPageDiskHeader

Shaders/Private/Nanite/NaniteTranscode.usf, строка 398 · function

```
FPageHeader PageHeaderFromPageDiskHeader(FPageDiskHeader PageDiskHeader)
```

AST · строки 398–404

```
400 Объявляет — FPageHeader PageHeader;
401 Записывает в PageHeader.NumClusters значение PageDiskHeader.NumClusters
403 Возвращает PageHeader
```

<a id="sym-925664"></a>

## TranscodePageIndependent

Shaders/Private/Nanite/NaniteTranscode.usf, строка 406 · function

```
void TranscodePageIndependent(uint ClusterInstallIndex,uint WaveNumActiveLanes,uint GroupIndex)
```

AST с фрагментами · строки 406–594

```
408 Объявляет — const FClusterInstallInfo ClusterInstallInfo = GetClusterInstallInfo(ClusterInstallIndex);
410 Объявляет — const uint SrcPageBaseOffset = ClusterInstallInfo.SrcPageOffset;
411 Объявляет — const uint DstPageBaseOffset = ClusterInstallInfo.DstPageOffset;
413 Объявляет — const FPageDiskHeader PageDiskHeader = GetPageDiskHeader(SrcPageBaseOffset);
415 Объявляет — const uint SrcPackedClusterOffset = SrcPageBaseOffset + SIZEOF_PAGE_DISK_HEADER + PageDiskHeader.NumClusters * SIZEOF_CLUSTER_DISK_HEADER;
416 Объявляет — const uint DstPackedClusterOffset = DstPageBaseOffset;
419 Если (ClusterInstallInfo.LocalClusterIndex == 0)
421   Объявляет — const uint NumRawFloat4s = PageDiskHeader.NumRawFloat4s;
422   Цикл — for (uint i = GroupIndex; i < NumRawFloat4s; i += WaveNumActiveLanes)
424     Объявляет — uint4 Data = SrcPageBuffer.Load4(SrcPackedClusterOffset + i * 16);
425     Вызывает DstPageBuffer.Store4(DstPackedClusterOffset + i * 16, Data)
429 Объявляет — const uint LocalClusterIndex = ClusterInstallInfo.LocalClusterIndex;
430 Объявляет — const FClusterDiskHeader ClusterDiskHeader = GetClusterDiskHeader(SrcPageBaseOffset, LocalClusterIndex);
432 Объявляет — const FPageHeader PageHeader = PageHeaderFromPageDiskHeader(PageDiskHeader);
434 Объявляет — const FCluster Cluster = GetCluster(SrcPageBuffer, PageHeader, SrcPackedClusterOffset, LocalClusterIndex);
435 Объявляет — const uint BitsPerTriangle = Cluster.BitsPerIndex + 2 * 5;
437 Объявляет — const uint AlignedBitmaskOffset = SrcPageBaseOffset + PageDiskHeader.VertexRefBitmaskOffset + LocalClusterIndex * (NANITE_MAX_CLUSTER_VERTICES / 8);
438 Вызывает BuildRefTable<false, true>(AlignedBitmaskOffset, Cluster.NumVerts, WaveNumActiveLanes, GroupIndex)
439 Вызывает GroupMemoryBarrierWithGroupSync()
442 Цикл — for(uint TriangleIndex = GroupIndex; TriangleIndex < Cluster.NumTris; TriangleIndex += WaveNumActiveLanes)
444   Ветка препроцессора — #if NANITE_USE_STRIP_INDICES
445     Объявляет — uint3 Indices = UnpackStripIndices(SrcPageBaseOffset, PageDiskHeader, ClusterDiskHeader, LocalClusterIndex, TriangleIndex);
446     Ветка препроцессора — #else
447       Объявляет — FBitStreamReaderState InputStream = BitStreamReader_Create_Aligned(SrcPageBaseOffset + ClusterDiskHeader.IndexDataOffset, TriangleIndex * 24, 24);
448       Объявляет — uint Indices24 = BitStreamReader_Read_RO(SrcPageBuffer, InputStream, 24, 24);
449       Объявляет — uint3 Indices = uint3(Indices24 & 0xFF, (Indices24 >> 8) & 0xFF, (Indices24 >> 16) & 0xFF);
452   Если (Indices.y < min(Indices.x, Indices.z))
452     Записывает в Indices значение Indices.yzx
453   Иначе
453     Если (Indices.z < min(Indices.x, Indices.y))
453       Записывает в Indices значение Indices.zxy
456   Объявляет — uint BaseIndex = Indices.x;
457   Объявляет — uint Delta0 = Indices.y - BaseIndex;
458   Объявляет — uint Delta1 = Indices.z - BaseIndex;
460   Объявляет — uint PackedIndices = BaseIndex | (Delta0 << Cluster.BitsPerIndex) | (Delta1 << (Cluster.BitsPerIndex + 5));
462   Вызывает PutBits(DstPageBuffer, DstPageBaseOffset + Cluster.IndexOffset, TriangleIndex * BitsPerTriangle, PackedIndices, BitsPerTriangle)
466 Объявляет — const uint NumNonRefVertices = Cluster.NumVerts - ClusterDiskHeader.NumVertexRefs;
468 Ветка препроцессора — #if NANITE_USE_UNCOMPRESSED_VERTEX_DATA
469   Цикл — for(uint VertexIndex = 0; VertexIndex < NumNonRefVertices; VertexIndex++)
472     Объявляет — uint3 PositionData = SrcPageBuffer.Load3(SrcPageBaseOffset + ClusterDiskHeader.LowBytesDataOffset + VertexIndex * 12);
473     Вызывает DstPageBuffer.Store3(DstPageBaseOffset + Cluster.PositionOffset + VertexIndex * 12, PositionData)
476     Вызывает CopyDwords( DstPageBuffer, DstPageBaseOffset + Cluster.AttributeOffset + VertexIndex * Cluster.BitsPerAttribute / 8, SrcPageBuffer, SrcPageBaseOffset + ClusterDiskHeader.MidBytesDataOffset + VertexIndex * Cluster.BitsPerAttribute / 8, Cluster.BitsPerAttribute / 32)
480   Ветка препроцессора — #else
482     Объявляет — const uint PositionBitsPerVertex = Cluster.PosBits.x + Cluster.PosBits.y + Cluster.PosBits.z;
483     Объявляет — const uint PositionBytesPerValue = (max3(Cluster.PosBits.x, Cluster.PosBits.y, Cluster.PosBits.z) + 7) / 8;
485     Объявляет — uint3 NextLowMidHighOffsets = SrcPageBaseOffset + uint3(ClusterDiskHeader.LowBytesDataOffset, ClusterDiskHeader.MidBytesDataOffset, ClusterDiskHeader.HighBytesDataOffset);
487     Объявляет — const uint3 PositionLowMidHighOffsets = NextLowMidHighOffsets;
488     Обновляет NextLowMidHighOffsets операцией += с LowMidHighIncrement(PositionBytesPerValue, 3 * NumNonRefVertices)
490     Объявляет — const uint NormalBytesPerValue = (Cluster.NormalPrecision + 7) / 8;
491     Объявляет — const uint TangentBytesPerValue = (Cluster.TangentPrecision + 1 + 7) / 8;
492     Объявляет — const uint CurveRadiusBytesPerValue = (Cluster.CurveRadiusBits + 7) / 8;
493     Объявляет — const uint3 NormalLowMidHighOffsets = NextLowMidHighOffsets;
494     Обновляет NextLowMidHighOffsets операцией += с LowMidHighIncrement(NormalBytesPerValue, 2 * NumNonRefVertices)
496     Объявляет — const uint3 TangentLowMidHighOffsets = NextLowMidHighOffsets;
497     Если (Cluster.bHasTangents)
499       Обновляет NextLowMidHighOffsets операцией += с LowMidHighIncrement(TangentBytesPerValue, NumNonRefVertices)
502     Объявляет — const uint3 CurveRadiusLowMidHighOffsets = NextLowMidHighOffsets;
503     Если (Cluster.bHasCurveRadius)
505       Обновляет NextLowMidHighOffsets операцией += с LowMidHighIncrement(CurveRadiusBytesPerValue, NumNonRefVertices)
508     Объявляет — const uint3 VertexColorLowMidHighOffsets = NextLowMidHighOffsets;
509     Если (Cluster.ColorMode == NANITE_VERTEX_COLOR_MODE_VARIABLE)
511       Обновляет NextLowMidHighOffsets операцией += с LowMidHighIncrement(1, 4 * NumNonRefVertices)
514     Объявляет — const uint3 TexCoordLowMidHighBaseOffsets = NextLowMidHighOffsets;
516     Объявляет — int4 PrevPassPosition = int4(int3(int(1) << Cluster.PosBits) >> 1, 0);
517     Объявляет — int4 PrevPassNormal = 0;
518     Объявляет — int4 PrevPassTangent = 0;
519     Объявляет — int4 PrevPassCurveRadius = 0;
520     Объявляет — int4 PrevPassVertexColor = 0;
521     Объявляет — int4 PrevPassUVs[NANITE_MAX_UVS] = {int4(0,0,0,0), int4(0,0,0,0), int4(0,0,0,0), int4(0,0,0,0)};
523     Цикл — for(uint NonRefVertexIndex = GroupIndex; NonRefVertexIndex < NumNonRefVertices; NonRefVertexIndex += WaveNumActiveLanes)
525       Объявляет — uint VertexIndex = NonRefVertexIndex;
528       Объявляет — BRANCH if(!Cluster.bVoxel)
531       Записывает в VertexIndex значение GroupNonRefToVertex[NonRefVertexIndex]
533       Объявляет — FBitStreamWriterState PositionStream = BitStreamWriter_Create_Aligned(DstPageBaseOffset + Cluster.PositionOffset, VertexIndex * PositionBitsPerVertex);
534       Объявляет — const int3 DstPosition = UnpackZigZagDeltas<3, NANITE_MAX_POSITION_QUANTIZATION_BYTES>(SrcPageBuffer, PositionLowMidHighOffsets, PositionBytesPerValue, NonRefVertexIndex, PrevPassPosition).xyz & ((int(1) << Cluster.PosBits) - 1);
535       Вызывает BitStreamWriter_Writer(DstPageBuffer, PositionStream, DstPosition.x, Cluster.PosBits.x, NANITE_MAX_POSITION_QUANTIZATION_BITS)
536       Вызывает BitStreamWriter_Writer(DstPageBuffer, PositionStream, DstPosition.y, Cluster.PosBits.y, NANITE_MAX_POSITION_QUANTIZATION_BITS)
537       Вызывает BitStreamWriter_Writer(DstPageBuffer, PositionStream, DstPosition.z, Cluster.PosBits.z, NANITE_MAX_POSITION_QUANTIZATION_BITS)
538       Вызывает BitStreamWriter_Flush(DstPageBuffer, PositionStream)
542       Объявляет — FBitStreamWriterState AttribStream = BitStreamWriter_Create_Aligned(DstPageBaseOffset + Cluster.AttributeOffset, VertexIndex * Cluster.BitsPerAttribute);
544       Объявляет — const int2 DstNormal = UnpackZigZagDeltas<2, NANITE_MAX_NORMAL_QUANTIZATION_BYTES>(SrcPageBuffer, NormalLowMidHighOffsets, NormalBytesPerValue, NonRefVertexIndex, PrevPassNormal).xy & ((int(1) << Cluster.NormalPrecision) - 1);
545       Объявляет — const uint PackedNormal = (DstNormal.y << Cluster.NormalPrecision) | DstNormal.x;
546       Вызывает BitStreamWriter_Writer(DstPageBuffer, AttribStream, PackedNormal, 2 * Cluster.NormalPrecision, 2 * NANITE_MAX_NORMAL_QUANTIZATION_BITS)
548       Если (Cluster.bHasTangents)
550         Объявляет — const uint NumTangentBits = Cluster.TangentPrecision + 1;
551         Объявляет — const int4 PackedTangent = UnpackZigZagDeltas<1, NANITE_MAX_TANGENT_AND_SIGN_QUANTIZATION_BYTES>(SrcPageBuffer, TangentLowMidHighOffsets, TangentBytesPerValue, NonRefVertexIndex, PrevPassTangent) & ((1u << NumTangentBits) - 1u);
552         Вызывает BitStreamWriter_Writer(DstPageBuffer, AttribStream, PackedTangent.x, NumTangentBits, NANITE_MAX_TANGENT_QUANTIZATION_BITS + 1)
555       Если (Cluster.bHasCurveRadius)
557         Объявляет — const uint NumCurveRadiusBits = Cluster.CurveRadiusBits;
558         Объявляет — const uint PackedCurveRadius = UnpackZigZagDeltas<1, NANITE_MAX_CURVE_RADIUS_QUANTIZATION_BYTES>(SrcPageBuffer, CurveRadiusLowMidHighOffsets, CurveRadiusBytesPerValue, NonRefVertexIndex, PrevPassCurveRadius).x & ((1u << NumCurveRadiusBits) - 1u);
559         Вызывает BitStreamWriter_Writer(DstPageBuffer, AttribStream, PackedCurveRadius, NumCurveRadiusBits, NANITE_MAX_CURVE_RADIUS_QUANTIZATION_BITS)
562       Если (Cluster.ColorMode == NANITE_VERTEX_COLOR_MODE_VARIABLE)
564         Объявляет — const uint4 DstComponentBits = UnpackToUint4(Cluster.ColorBits, 4);
565         Объявляет — const int4 VertexColor = UnpackZigZagDeltas<4, NANITE_MAX_COLOR_QUANTIZATION_BYTES>(SrcPageBuffer, VertexColorLowMidHighOffsets, 1, NonRefVertexIndex, PrevPassVertexColor) & ((1u << DstComponentBits) - 1u);
567         Объявляет — const uint PackedDeltaColor = VertexColor.r | (VertexColor.g << (DstComponentBits.x)) | (VertexColor.b << (DstComponentBits.x + DstComponentBits.y)) | (VertexColor.a << (DstComponentBits.x + DstComponentBits.y + DstComponentBits.z));
572         Вызывает BitStreamWriter_Writer(DstPageBuffer, AttribStream, PackedDeltaColor, DstComponentBits.x + DstComponentBits.y + DstComponentBits.z + DstComponentBits.w, 4 * NANITE_MAX_COLOR_QUANTIZATION_BITS)
576       Объявляет — uint3 TexCoordLowMidHighOffsets = TexCoordLowMidHighBaseOffsets;
577       Вызывает UNROLL_N(NANITE_MAX_UVS)
578       Цикл — for (uint TexCoordIndex = 0; TexCoordIndex < Cluster.NumUVs; TexCoordIndex++)
580         Объявляет — const FUVHeader UVHeader = GetUVHeader(SrcPageBuffer, SrcPageBaseOffset + ClusterDiskHeader.DecodeInfoOffset, TexCoordIndex);
582         Объявляет — const uint TexCoordBytesPerValue = (max(UVHeader.NumBits.x, UVHeader.NumBits.y) + 7) / 8;
583         Объявляет — const int2 UV = UnpackZigZagDeltas<2, NANITE_MAX_TEXCOORD_COMPONENT_BYTES>(SrcPageBuffer, TexCoordLowMidHighOffsets, TexCoordBytesPerValue, NonRefVertexIndex, PrevPassUVs[TexCoordIndex]).xy & ((int(1) << int2(UVHeader.NumBits)) - 1);
585         Вызывает BitStreamWriter_Writer(DstPageBuffer, AttribStream, UV.x, UVHeader.NumBits.x, NANITE_MAX_TEXCOORD_COMPONENT_BITS)
586         Вызывает BitStreamWriter_Writer(DstPageBuffer, AttribStream, UV.y, UVHeader.NumBits.y, NANITE_MAX_TEXCOORD_COMPONENT_BITS)
588         Обновляет TexCoordLowMidHighOffsets операцией += с LowMidHighIncrement(TexCoordBytesPerValue, 2 * NumNonRefVertices)
591       Вызывает BitStreamWriter_Flush(DstPageBuffer, AttribStream)
```

<a id="sym-925665"></a>

## TranscodePageParentDependent

Shaders/Private/Nanite/NaniteTranscode.usf, строка 596 · function

```
void TranscodePageParentDependent(uint ClusterInstallIndex,uint WaveNumActiveLanes,uint GroupIndex)
```

AST с фрагментами · строки 596–692

```
598 Объявляет — const FClusterInstallInfo ClusterInstallInfo = GetClusterInstallInfo(ClusterInstallIndex);
599 Объявляет — const uint SrcPageBaseOffset = ClusterInstallInfo.SrcPageOffset;
600 Объявляет — const uint DstPageBaseOffset = ClusterInstallInfo.DstPageOffset;
602 Объявляет — const FPageDiskHeader PageDiskHeader = GetPageDiskHeader(SrcPageBaseOffset);
603 Объявляет — const FPageHeader PageHeader = PageHeaderFromPageDiskHeader(PageDiskHeader);
605 Объявляет — const uint SrcPackedClusterOffset = SrcPageBaseOffset + SIZEOF_PAGE_DISK_HEADER + PageDiskHeader.NumClusters * SIZEOF_CLUSTER_DISK_HEADER;
607 Объявляет — const uint LocalClusterIndex = ClusterInstallInfo.LocalClusterIndex;
609 Объявляет — const FClusterDiskHeader ClusterDiskHeader = GetClusterDiskHeader(SrcPageBaseOffset, LocalClusterIndex);
610 Объявляет — const FCluster Cluster = GetCluster(SrcPageBuffer, PageHeader, SrcPackedClusterOffset, LocalClusterIndex);
612 Объявляет — BRANCH if (ClusterDiskHeader.NumVertexRefs == 0)
615 Завершает вызов без значения
618 Объявляет — const uint AlignedBitmaskOffset = SrcPageBaseOffset + PageDiskHeader.VertexRefBitmaskOffset + LocalClusterIndex * (NANITE_MAX_CLUSTER_VERTICES / 8);
619 Вызывает BuildRefTable<true, false>(AlignedBitmaskOffset, Cluster.NumVerts, WaveNumActiveLanes, GroupIndex)
620 Вызывает GroupMemoryBarrierWithGroupSync()
623 Объявляет — int4 PrevRefVertexIndex = 0;
624 Цикл — for (uint RefIndex = GroupIndex; RefIndex < ClusterDiskHeader.NumVertexRefs; RefIndex += WaveNumActiveLanes)
626   Объявляет — const uint VertexIndex = GroupRefToVertex[RefIndex];
627   Объявляет — const uint PageClusterIndex = ReadBytes<1>(SrcPageBuffer, SrcPageBaseOffset + ClusterDiskHeader.VertexRefDataOffset, RefIndex).x;
628   Объявляет — const uint PageClusterData = SrcPageBuffer.Load(SrcPageBaseOffset + ClusterDiskHeader.PageClusterMapOffset + PageClusterIndex * 4);
630   Объявляет — const uint RefPageIndex = PageClusterData >> NANITE_MAX_CLUSTERS_PER_PAGE_BITS;
631   Объявляет — const uint RefLocalClusterIndex = BitFieldExtractU32(PageClusterData, NANITE_MAX_CLUSTERS_PER_PAGE_BITS, 0);
632   Объявляет — const uint RefVertexIndex = UnpackZigZagDeltas<1, 1>(SrcPageBuffer, uint3(SrcPageBaseOffset + ClusterDiskHeader.VertexRefDataOffset + PageDiskHeader.NumVertexRefs, 0, 0), 1, RefIndex, PrevRefVertexIndex).x & 0xFF;
634   Объявляет — uint RefPageBaseOffset = 0;
635   Если (RefPageIndex != 0)
638     Записывает в RefPageBaseOffset значение GPUPageIndexToGPUOffset(PageDependenciesBuffer[ClusterInstallInfo.PageDependenciesOffset + (RefPageIndex - 1)])
640   Иначе
643     Записывает в RefPageBaseOffset значение DstPageBaseOffset
646   Объявляет — const FPageHeader RefPageHeader = GetPageHeader(DstPageBuffer, RefPageBaseOffset);
647   Объявляет — const FCluster RefCluster = GetCluster(DstPageBuffer, RefPageHeader, RefPageBaseOffset, RefLocalClusterIndex);
651   Объявляет — const uint RefPositionBitsPerVertex = RefCluster.PosBits.x + RefCluster.PosBits.y + RefCluster.PosBits.z;
652   Объявляет — FBitStreamReaderState InputStream = BitStreamReader_Create_Aligned(RefPageBaseOffset + RefCluster.PositionOffset, RefVertexIndex * RefPositionBitsPerVertex, 3 * NANITE_MAX_POSITION_QUANTIZATION_BITS);
653   Объявляет — const int3 RefPosition = BitStreamReader_Read3_RW(DstPageBuffer, InputStream, RefCluster.PosBits, NANITE_MAX_POSITION_QUANTIZATION_BITS);
654   Объявляет — const int3 DstPosition = RefPosition + RefCluster.PosStart - Cluster.PosStart;
655   Объявляет — const uint PositionBitsPerVertex = Cluster.PosBits.x + Cluster.PosBits.y + Cluster.PosBits.z;
657   Объявляет — FBitStreamWriterState OutputStream = BitStreamWriter_Create_Aligned(DstPageBaseOffset + Cluster.PositionOffset, VertexIndex * PositionBitsPerVertex);
658   Вызывает BitStreamWriter_Writer(DstPageBuffer, OutputStream, DstPosition.x, Cluster.PosBits.x, NANITE_MAX_POSITION_QUANTIZATION_BITS)
659   Вызывает BitStreamWriter_Writer(DstPageBuffer, OutputStream, DstPosition.y, Cluster.PosBits.y, NANITE_MAX_POSITION_QUANTIZATION_BITS)
660   Вызывает BitStreamWriter_Writer(DstPageBuffer, OutputStream, DstPosition.z, Cluster.PosBits.z, NANITE_MAX_POSITION_QUANTIZATION_BITS)
661   Вызывает BitStreamWriter_Flush(DstPageBuffer, OutputStream)
665   Объявляет — const uint NumTexCoords = Cluster.NumUVs;
666   Если (NumTexCoords == 0)
668     Вызывает TranscodeVertexAttributes<0>(PageDiskHeader, ClusterDiskHeader, Cluster, DstPageBaseOffset, LocalClusterIndex, VertexIndex, RefCluster, RefPageBaseOffset, RefVertexIndex, SrcPageBaseOffset)
671   Иначе
671     Если (NumTexCoords == 1)
673       Вызывает TranscodeVertexAttributes<1>(PageDiskHeader, ClusterDiskHeader, Cluster, DstPageBaseOffset, LocalClusterIndex, VertexIndex, RefCluster, RefPageBaseOffset, RefVertexIndex, SrcPageBaseOffset)
676     Иначе
676       Если (NumTexCoords == 2)
678         Вызывает TranscodeVertexAttributes<2>(PageDiskHeader, ClusterDiskHeader, Cluster, DstPageBaseOffset, LocalClusterIndex, VertexIndex, RefCluster, RefPageBaseOffset, RefVertexIndex, SrcPageBaseOffset)
681       Иначе
681         Если (NumTexCoords == 3)
683           Вызывает TranscodeVertexAttributes<3>(PageDiskHeader, ClusterDiskHeader, Cluster, DstPageBaseOffset, LocalClusterIndex, VertexIndex, RefCluster, RefPageBaseOffset, RefVertexIndex, SrcPageBaseOffset)
686         Иначе
686           Если (NumTexCoords == 4)
688             Вызывает TranscodeVertexAttributes<4>(PageDiskHeader, ClusterDiskHeader, Cluster, DstPageBaseOffset, LocalClusterIndex, VertexIndex, RefCluster, RefPageBaseOffset, RefVertexIndex, SrcPageBaseOffset)
```

<a id="sym-925666"></a>

## WAVESIZE

Shaders/Private/Nanite/NaniteTranscode.usf, строка 695 · function

```
WAVESIZE(GROUP_SIZE)
```

Границы Ctags · строки 695–721

```
701 Объявляет — const uint FlatGroupID = GetUnWrappedDispatchGroupId(GroupID);
702 Если (FlatGroupID >= NumClusters)
704   Завершает вызов без значения
707 Объявляет — const uint ClusterInstallIndex = StartClusterIndex + FlatGroupID;
708 Если (GroupIndex >= WaveGetLaneCount())
711   Завершает вызов без значения
714 Объявляет — const uint WaveNumActiveLanes = min(WaveGetLaneCount(), GROUP_SIZE);
716 Ветка препроцессора — #if NANITE_TRANSCODE_PASS == NANITE_TRANSCODE_PASS_INDEPENDENT
717   Вызывает TranscodePageIndependent(ClusterInstallIndex, WaveNumActiveLanes, GroupIndex)
718   Ветка препроцессора — #elif NANITE_TRANSCODE_PASS == NANITE_TRANSCODE_PASS_PARENT_DEPENDENT
719     Вызывает TranscodePageParentDependent(ClusterInstallIndex, WaveNumActiveLanes, GroupIndex)
```

<a id="sym-925667"></a>

## GetRasterGroup

Shaders/Private/Nanite/NaniteTranslucencyFactory.ush, строка 49 · function

```
uint GetRasterGroup()
```

Возвращает результат GetRootConstant0 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает GetRootConstant0()
```

<a id="sym-925668"></a>

## SetBindlessMaterial

Shaders/Private/Nanite/NaniteTranslucencyFactory.ush, строка 52 · function

```
void SetBindlessMaterial(uint Index)
```

AST · строки 52–63

```
54 Ветка препроцессора — #if USE_MATERIAL_VS_UB
55   Ветка препроцессора — #if UB_HAS_DECL_MaterialVS
56     Записывает в MaterialVS значение GetMaterialVSConstants(Index)
58   Ветка препроцессора — #else
59     Ветка препроцессора — #if UB_HAS_DECL_Material
60       Записывает в Material значение GetMaterialConstants(Index)
```

<a id="sym-925669"></a>

## FetchClusterRef

Shaders/Private/Nanite/NaniteTranslucencyFactory.ush, строка 81 · function

```
FClusterRef FetchClusterRef(const uint ClusterIndex)
```

AST · строки 81–106

```
83 Объявляет — const FNaniteRasterGroupMeta GroupMeta = RasterGroupMeta[GetRasterGroup()];
84 Объявляет — const uint RasterBinOffset = GroupMeta.ClusterOffset;
86 Объявляет — uint Offset;
87 Если (bHardware)
89   Объявляет — const uint RasterBinCapacity = GroupMeta.SWCount + GroupMeta.HWCount;
90   Записывает в Offset значение RasterBinOffset + ((RasterBinCapacity - 1) - ClusterIndex)
92 Иначе
94   Записывает в Offset значение RasterBinOffset + ClusterIndex
97 Объявляет — const uint2 PackedData = RasterBinData[Offset].xy;
99 Объявляет — FClusterRef ClusterRef;
100 Записывает в ClusterRef.TriRange.Start значение BitFieldExtractU32(PackedData.y, 8, 8)
101 Записывает в ClusterRef.TriRange.Num значение PackedData.y & 0xFFu
102 Записывает в ClusterRef.VisibleIndex значение PackedData.x
103 Записывает в ClusterRef.MaterialFlags значение GroupMeta.MaterialFlags_DepthBlock & 0xFFFFu
104 Записывает в ClusterRef.RasterBin значение PackedData.y >> 16
105 Возвращает ClusterRef
```

<a id="sym-925670"></a>

## ReverseWindingOrder

Shaders/Private/Nanite/NaniteTranslucencyFactory.ush, строка 109 · function

```
bool ReverseWindingOrder(FNaniteView NaniteView,FPrimitiveSceneData PrimitiveData,FInstanceSceneData InstanceData)
```

AST · строки 109–128

```
113 Объявляет — float DeterminantSign = InstanceData.DeterminantSign;
114 Объявляет — bool bReverseInstanceCull = (DeterminantSign < 0.0f);
116 Ветка препроцессора — #if SUPPORT_REVERSE_CULLING_IN_NANITE
117   Если (PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_REVERSE_CULLING)
120     Записывает в bReverseInstanceCull значение !bReverseInstanceCull
124 Объявляет — bool bViewReverseCull = (NaniteView.Flags & NANITE_VIEW_FLAG_REVERSE_CULLING);
127 Возвращает (bReverseInstanceCull != bViewReverseCull)
```

<a id="sym-925671"></a>

## GetUV

Shaders/Private/Nanite/NaniteTranslucencyFactory.ush, строка 198 · function

```
float2 GetUV(FVertexFactoryInterpolantsVSToPS Interpolants,int UVIndex)
```

AST · строки 198–202

```
200 Объявляет — float4 UVVector = Interpolants.TexCoords[UVIndex / 2];
201 Возвращает UVIndex % 2 ? UVVector.zw : UVVector.xy
```

<a id="sym-925672"></a>

## SetUV

Shaders/Private/Nanite/NaniteTranslucencyFactory.ush, строка 204 · function

```
void SetUV(inout FVertexFactoryInterpolantsVSToPS Interpolants,int UVIndex,float2 InValue)
```

AST с фрагментами · строки 204–215

```
206 Объявляет — FLATTEN if (UVIndex % 2)
209 Записывает в Interpolants.TexCoords[UVIndex / 2].zw значение InValue
211 Операция — else { Interpolants.TexCoords[UVIndex / 2].xy = InValue; }
```

<a id="sym-925673"></a>

## CalcVertexTangentToLocal

Shaders/Private/Nanite/NaniteTranslucencyFactory.ush, строка 219 · function

```
half3x3 CalcVertexTangentToLocal(FPrimitiveSceneData PrimitiveData,FInstanceSceneData InstanceData,FNanitePostDeformVertex Vert)
```

AST с фрагментами · строки 219–234

```
221 Объявляет — half3x3 TangentToLocal;
223 Объявляет — BRANCH if(Vert.TangentBasis.TangentXAndSign.w != 0.0f)
226 Записывает в TangentToLocal значение NaniteTangentToLocal(Vert.TangentBasis.TangentXAndSign, Vert.TangentBasis.TangentZ)
228 Операция — else { TangentToLocal = GetTangentBasis(Vert.TangentBasis.TangentZ)
```

<a id="sym-925674"></a>

## GetVertexFactoryIntermediates

Shaders/Private/Nanite/NaniteTranslucencyFactory.ush, строка 236 · function

```
FVertexFactoryIntermediates GetVertexFactoryIntermediates(FVertexFactoryInput Input)
```

AST с фрагментами · строки 236–339

```
238 Объявляет — FVertexFactoryIntermediates Intermediates;
239 Записывает в Intermediates значение (FVertexFactoryIntermediates)0
241 Ветка препроцессора — #if MESHSHADER
242   Объявляет — const FClusterRef ClusterRef = Input.MSIntermediates.ClusterRef;
243   Объявляет — const FTriRange TriRange = Input.MSIntermediates.TriRange;
244   Ветка препроцессора — #else
245     Объявляет — const FClusterRef ClusterRef = FetchClusterRef<true>(Input.VisibleIndex);
246     Объявляет — const FTriRange TriRange = ClusterRef.TriRange;
263 Ветка препроцессора — #if MESHSHADER
264   Записывает в Intermediates.VertexID значение Input.VertexID
266   Записывает в Intermediates.VisibleCluster значение Input.MSIntermediates.VisibleCluster
267   Записывает в Intermediates.InstanceData значение Input.MSIntermediates.InstanceData
268   Записывает в Intermediates.PrimitiveData значение Input.MSIntermediates.PrimitiveData
269   Записывает в Intermediates.InstanceDynamicData значение Input.MSIntermediates.InstanceDynamicData
270   Записывает в Intermediates.Transforms значение Input.MSIntermediates.Transforms
272   Записывает в Intermediates.Vertex значение FetchAndDeformLocalNaniteVertex( Intermediates.PrimitiveData, Intermediates.InstanceData, GetInstanceViewData(Intermediates.InstanceData.InstanceId, Input.MSIntermediates.NaniteView.SceneRendererPrimaryViewId), Input.MSIntermediates.Cluster, Intermediates.VisibleCluster, Intermediates.VertexID, NANITE_NUM_TEXCOORDS_TO_DECODE )
282   Объявляет — float3 PointTranslatedWorld = DFTransformLocalToTranslatedWorld(Intermediates.Vertex.Position, Intermediates.InstanceData.LocalToWorld, Input.MSIntermediates.NaniteView.PreViewTranslation).xyz;
283   Записывает в Intermediates.Position значение float4(PointTranslatedWorld, 1.0f)
285   Записывает в Intermediates.TangentToLocal значение CalcVertexTangentToLocal(Intermediates.PrimitiveData, Intermediates.InstanceData, Intermediates.Vertex)
286   Записывает в Intermediates.TangentToWorld значение mul(Intermediates.TangentToLocal, Intermediates.Transforms.LocalToWorldNoScale)
288   Объявляет — float TangentSign = 1.0;
289   Записывает в Intermediates.TangentToWorldSign значение Intermediates.InstanceData.DeterminantSign
290   Ветка препроцессора — #else
291     Объявляет — const uint LocalTriIndex = Input.VertexID / 3;
292     Записывает в Intermediates.VertexID значение Input.VertexID - LocalTriIndex * 3
294     Записывает в Intermediates.VisibleCluster значение GetVisibleCluster(ClusterRef.VisibleIndex, VIRTUAL_TEXTURE_TARGET)
295     Записывает в Intermediates.InstanceData значение GetInstanceSceneDataUnchecked(Intermediates.VisibleCluster)
296     Записывает в Intermediates.PrimitiveData значение GetPrimitiveData(Intermediates.InstanceData.PrimitiveId)
298     Объявляет — FNaniteView NaniteView = GetNaniteView(Intermediates.VisibleCluster.ViewId);
300     Записывает в Intermediates.InstanceDynamicData значение CalculateInstanceDynamicData(NaniteView, Intermediates.InstanceData)
301     Записывает в Intermediates.Transforms значение CalculateNaniteVertexTransforms(Intermediates.InstanceData, Intermediates.InstanceDynamicData, NaniteView)
303     Объявляет — const bool bReverseWindingOrder = ReverseWindingOrder(NaniteView, Intermediates.PrimitiveData, Intermediates.InstanceData);
305     Записывает в ResolvedView значение ResolveView()
307     Объявляет — FCluster Cluster = GetCluster(Intermediates.VisibleCluster.PageIndex, Intermediates.VisibleCluster.ClusterIndex, NANITE_CLUSTER_TYPE_TRIANGLES);
309     Объявляет — BRANCH if (LocalTriIndex < TriRange.Num)
312     Объявляет — const uint TriIndex = TriRange.Start + LocalTriIndex;
313     Объявляет — uint3 VertIndexes = DecodeTriangleIndices(Cluster, TriIndex);
314     Если (bReverseWindingOrder)
315       Записывает в VertIndexes.yz значение VertIndexes.zy
317     Записывает в Intermediates.Vertex значение FetchAndDeformLocalNaniteVertex( Intermediates.PrimitiveData, Intermediates.InstanceData, GetInstanceViewData(Intermediates.InstanceData.InstanceId, NaniteView.SceneRendererPrimaryViewId), Cluster, Intermediates.VisibleCluster, VertIndexes[Intermediates.VertexID], NANITE_NUM_TEXCOORDS_TO_DECODE )
327     Объявляет — float3 PointTranslatedWorld = DFTransformLocalToTranslatedWorld(Intermediates.Vertex.Position, Intermediates.InstanceData.LocalToWorld, NaniteView.PreViewTranslation).xyz;
328     Записывает в Intermediates.Position значение float4(PointTranslatedWorld, 1.0f)
330     Записывает в Intermediates.TangentToLocal значение CalcVertexTangentToLocal(Intermediates.PrimitiveData, Intermediates.InstanceData, Intermediates.Vertex)
331     Записывает в Intermediates.TangentToWorld значение mul(Intermediates.TangentToLocal, Intermediates.Transforms.LocalToWorldNoScale)
333     Объявляет — float TangentSign = 1.0;
334     Записывает в Intermediates.TangentToWorldSign значение Intermediates.InstanceData.DeterminantSign
338 Возвращает Intermediates
```

<a id="sym-925675"></a>

## VertexFactoryGetWorldPosition

Shaders/Private/Nanite/NaniteTranslucencyFactory.ush, строка 341 · function

```
float4 VertexFactoryGetWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 341–344

```
343 Возвращает Intermediates.Position
```

<a id="sym-925676"></a>

## VertexFactoryGetRasterizedWorldPosition

Shaders/Private/Nanite/NaniteTranslucencyFactory.ush, строка 346 · function

```
float4 VertexFactoryGetRasterizedWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float4 InWorldPosition)
```

AST · строки 346–349

```
348 Возвращает InWorldPosition
```

<a id="sym-925677"></a>

## VertexFactoryGetTangentToLocal

Shaders/Private/Nanite/NaniteTranslucencyFactory.ush, строка 351 · function

```
half3x3 VertexFactoryGetTangentToLocal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 351–354

```
353 Возвращает Intermediates.TangentToLocal
```

<a id="sym-925678"></a>

## GetMaterialVertexParameters

Shaders/Private/Nanite/NaniteTranslucencyFactory.ush, строка 356 · function

```
FMaterialVertexParameters GetMaterialVertexParameters(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 WorldPosition,half3x3 TangentToLocal,bool bIsPreviousFrame=false)
```

AST с фрагментами · строки 356–398

```
358 Объявляет — FMaterialVertexParameters Result = MakeInitializedMaterialVertexParameters();
360 Записывает в Result.PrimitiveId значение Intermediates.InstanceData.PrimitiveId
361 Записывает в Result.InstanceLocalToWorld значение Intermediates.InstanceData.LocalToWorld
362 Записывает в Result.InstanceWorldToLocal значение Intermediates.InstanceData.WorldToLocal
363 Записывает в Result.PrevFrameLocalToWorld значение Intermediates.InstanceData.PrevLocalToWorld
364 Ветка препроцессора — #if USES_PER_INSTANCE_CUSTOM_DATA
365   Записывает в Result.CustomDataOffset значение Intermediates.InstanceData.CustomDataOffset
366   Записывает в Result.CustomDataCount значение Intermediates.InstanceData.CustomDataCount
368 Записывает в Result.PerInstanceRandom значение Intermediates.InstanceData.RandomID
370 Записывает в Result.SceneData.PrimitiveId значение Intermediates.InstanceData.PrimitiveId
371 Записывает в Result.SceneData.InstanceId значение Intermediates.InstanceData.RelativeId
372 Записывает в Result.SceneData.InstanceData значение Intermediates.InstanceData
373 Записывает в Result.SceneData.Primitive значение Intermediates.PrimitiveData
375 Объявляет — float4x4 TranslatedWorldToPrimitive = DFFastToTranslatedWorld(Result.SceneData.Primitive.WorldToLocal, ResolvedView.PreViewTranslation);
377 Записывает в Result.PositionInstanceSpace значение bIsPreviousFrame ? Intermediates.Vertex.PrevPosition : Intermediates.Vertex.Position
378 Записывает в Result.WorldPosition значение mul(float4(Result.PositionInstanceSpace, 1), Intermediates.InstanceDynamicData.LocalToTranslatedWorld).xyz
379 Записывает в Result.PositionPrimitiveSpace значение mul(float4(Result.WorldPosition, 1), TranslatedWorldToPrimitive).xyz
380 Записывает в Result.TangentToWorld значение Intermediates.TangentToWorld
382 Записывает в Result.VertexColor значение Intermediates.Vertex.Color
383 Записывает в Result.PreSkinnedPosition значение Intermediates.Vertex.PointLocal
384 Записывает в Result.PreSkinnedNormal значение Intermediates.Vertex.PreSkinnedNormal
386 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX
387   Объявляет — UNROLL for (uint TexCoordIndex = 0;
388   Операция — TexCoordIndex < NUM_MATERIAL_TEXCOORDS_VERTEX
388   Фрагмент с неоднозначным синтаксисом — ++TexCoordIndex)
391   Записывает в Result.TexCoords[TexCoordIndex] значение Intermediates.Vertex.TexCoords[min(TexCoordIndex, NANITE_MAX_UVS - 1)]
395 Записывает в Result.LWCData значение MakeMaterialLWCData(Result)
397 Возвращает Result
```

<a id="sym-925679"></a>

## GetMaterialPixelParameters

Shaders/Private/Nanite/NaniteTranslucencyFactory.ush, строка 401 · function

```
FMaterialPixelParameters GetMaterialPixelParameters(FVertexFactoryInterpolantsVSToPS Interpolants,float4 SvPosition)
```

AST с фрагментами · строки 401–438

```
404 Объявляет — FMaterialPixelParameters Result = MakeInitializedMaterialPixelParameters();
406 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
407   Объявляет — UNROLL for (int CoordinateIndex = 0;
408   Операция — CoordinateIndex < NUM_TEX_COORD_INTERPOLATORS
408   Фрагмент с неоднозначным синтаксисом — CoordinateIndex++)
410   Записывает в Result.TexCoords[CoordinateIndex] значение GetUV(Interpolants, CoordinateIndex)
414 Объявляет — half3 TangentToWorld0 = Interpolants.TangentToWorld0.xyz;
415 Объявляет — half4 TangentToWorld2 = Interpolants.TangentToWorld2;
416 Записывает в Result.UnMirrored значение TangentToWorld2.w
418 Записывает в Result.TangentToWorld значение AssembleTangentToWorld(TangentToWorld0, TangentToWorld2)
423 Объявляет — float4 ScreenPosition = SvPositionToScreenPosition(SvPosition);
424 Объявляет — float3 TranslatedWorldPosition = SvPositionToTranslatedWorld(SvPosition);
426 Записывает в Result.WorldPosition_CamRelative значение TranslatedWorldPosition.xyz
429 Записывает в Result.WorldPosition_NoOffsets значение DFFastSubtract(TranslatedWorldPosition.xyz, ResolvedView.PreViewTranslation)
430 Записывает в Result.AbsoluteWorldPosition значение Result.WorldPosition_NoOffsets
432 Записывает в Result.SvPosition значение SvPosition
433 Записывает в Result.ScreenPosition значение ScreenPosition
435 Записывает в Result.CameraVector значение normalize(-Result.WorldPosition_CamRelative.xyz)
437 Возвращает Result
```

<a id="sym-925680"></a>

## VertexFactoryGetInterpolantsVSToPS

Shaders/Private/Nanite/NaniteTranslucencyFactory.ush, строка 440 · function

```
FVertexFactoryInterpolantsVSToPS VertexFactoryGetInterpolantsVSToPS(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FMaterialVertexParameters VertexParameters)
```

AST с фрагментами · строки 440–468

```
442 Объявляет — FVertexFactoryInterpolantsVSToPS Interpolants;
445 Записывает в Interpolants значение (FVertexFactoryInterpolantsVSToPS)0
447 Записывает в Interpolants.TangentToWorld0 значение float4(Intermediates.TangentToWorld[0], 0)
448 Записывает в Interpolants.TangentToWorld2 значение float4(Intermediates.TangentToWorld[2], Intermediates.TangentToWorldSign)
449 Ветка препроцессора — #if USE_WORLDVERTEXNORMAL_CENTER_INTERPOLATION
450   Записывает в Interpolants.TangentToWorld2_Center значение Interpolants.TangentToWorld2
453 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
454   Объявляет — float2 CustomizedUVs[NUM_TEX_COORD_INTERPOLATORS];
455   Вызывает GetMaterialCustomizedUVs(VertexParameters, CustomizedUVs)
456   Вызывает GetCustomInterpolators(VertexParameters, CustomizedUVs)
458   Объявляет — UNROLL for (int CoordinateIndex = 0;
459   Операция — CoordinateIndex < NUM_TEX_COORD_INTERPOLATORS
459   Фрагмент с неоднозначным синтаксисом — CoordinateIndex++)
461   Вызывает SetUV(Interpolants, CoordinateIndex, CustomizedUVs[CoordinateIndex])
465 Записывает в Interpolants.PrimitiveId значение VertexParameters.PrimitiveId
467 Возвращает Interpolants
```

<a id="sym-925681"></a>

## VertexFactoryGetInstanceHitProxyId

Shaders/Private/Nanite/NaniteTranslucencyFactory.ush, строка 470 · function

```
float4 VertexFactoryGetInstanceHitProxyId(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 470–477

```
472 Ветка препроцессора — #if USE_EDITOR_SHADERS
473   Возвращает float4(Intermediates.InstanceData.EditorData.HitProxyId, 0.0f)
474   Ветка препроцессора — #else
475     Возвращает float4(0.0f, 0.0f, 0.0f, 0.0f)
```

<a id="sym-925682"></a>

## VertexFactoryMeshShaderGetIntermediates

Shaders/Private/Nanite/NaniteTranslucencyFactory.ush, строка 479 · function

```
FVertexFactoryMeshShaderIntermediates VertexFactoryMeshShaderGetIntermediates(uint GroupThreadID,uint3 GroupID)
```

AST с фрагментами · строки 479–534

```
481 Объявляет — FVertexFactoryMeshShaderIntermediates Intermediates = (FVertexFactoryMeshShaderIntermediates)0;
483 Записывает в Intermediates.bValidIndex значение true
485 Ветка препроцессора — #if PLATFORM_REQUIRES_UNWRAPPED_MESH_SHADER_ARGS
486   Записывает в Intermediates.DrawClusterIndex значение GroupID.x
487   Ветка препроцессора — #else
489     Записывает в Intermediates.DrawClusterIndex значение GetUnWrappedDispatchGroupId(GroupID)
490     Объявляет — BRANCH if (GroupID.y > 0 || GroupID.z > 0)
494     Записывает в Intermediates.bValidIndex значение (Intermediates.DrawClusterIndex < RasterGroupMeta[GetRasterGroup()].HWCount)
498 Записывает в Intermediates.ClusterRef значение FetchClusterRef<true>(Intermediates.DrawClusterIndex)
500 Объявляет — BRANCH if (Intermediates.bValidIndex)
503 Записывает в Intermediates.TriRange значение Intermediates.ClusterRef.TriRange
504 Записывает в Intermediates.VisibleCluster значение GetVisibleCluster(Intermediates.ClusterRef.VisibleIndex, VIRTUAL_TEXTURE_TARGET)
505 Записывает в Intermediates.TriIndex значение Intermediates.TriRange.Start + GroupThreadID
507 Записывает в Intermediates.InstanceData значение GetInstanceSceneDataUnchecked(Intermediates.VisibleCluster)
508 Записывает в Intermediates.PrimitiveData значение GetPrimitiveData(Intermediates.InstanceData.PrimitiveId)
510 Записывает в Intermediates.NaniteView значение GetNaniteView(Intermediates.VisibleCluster.ViewId)
511 Объявляет — const bool bReverseWindingOrder = ReverseWindingOrder(Intermediates.NaniteView, Intermediates.PrimitiveData, Intermediates.InstanceData);
513 Записывает в Intermediates.InstanceDynamicData значение CalculateInstanceDynamicData(Intermediates.NaniteView, Intermediates.InstanceData)
514 Записывает в Intermediates.Transforms значение CalculateNaniteVertexTransforms(Intermediates.InstanceData, Intermediates.InstanceDynamicData, Intermediates.NaniteView)
516 Записывает в Intermediates.Cluster значение GetCluster(Intermediates.VisibleCluster.PageIndex, Intermediates.VisibleCluster.ClusterIndex, NANITE_CLUSTER_TYPE_TRIANGLES)
518 Записывает в Intermediates.bTriValid значение GroupThreadID < Intermediates.TriRange.Num
520 Если (Intermediates.bTriValid)
522   Записывает в Intermediates.VertIndexes значение DecodeTriangleIndices(Intermediates.Cluster, Intermediates.TriIndex)
524   Если (bReverseWindingOrder)
526     Записывает в Intermediates.VertIndexes.yz значение Intermediates.VertIndexes.zy
530 Записывает в Intermediates.NumUniqueVerts значение Intermediates.Cluster.NumVerts
533 Возвращает Intermediates
```

<a id="sym-925683"></a>

## VertexFactoryMeshShaderIsValidIndex

Shaders/Private/Nanite/NaniteTranslucencyFactory.ush, строка 536 · function

```
bool VertexFactoryMeshShaderIsValidIndex(FVertexFactoryMeshShaderIntermediates Intermediates)
```

AST · строки 536–539

```
538 Возвращает Intermediates.bValidIndex
```

<a id="sym-925684"></a>

## VertexFactoryMeshShaderIsPrimitiveValid

Shaders/Private/Nanite/NaniteTranslucencyFactory.ush, строка 541 · function

```
bool VertexFactoryMeshShaderIsPrimitiveValid(FVertexFactoryMeshShaderIntermediates Intermediates,uint ExportIndex)
```

Результат определяет оператор < для левого операнда ExportIndex и правого операнда Intermediates.TriRange.Num.

AST · строки 541–544

```
543 Возвращает ExportIndex < Intermediates.TriRange.Num
```

<a id="sym-925685"></a>

## VertexFactoryMeshShaderIsVertexValid

Shaders/Private/Nanite/NaniteTranslucencyFactory.ush, строка 546 · function

```
bool VertexFactoryMeshShaderIsVertexValid(FVertexFactoryMeshShaderIntermediates Intermediates,uint ExportIndex)
```

Результат определяет оператор < для левого операнда ExportIndex и правого операнда Intermediates.Cluster.NumVerts.

AST · строки 546–549

```
548 Возвращает ExportIndex < Intermediates.Cluster.NumVerts
```

<a id="sym-925686"></a>

## VertexFactoryGetMeshShaderOutputCount

Shaders/Private/Nanite/NaniteTranslucencyFactory.ush, строка 551 · function

```
void VertexFactoryGetMeshShaderOutputCount(FVertexFactoryMeshShaderIntermediates Intermediates,out uint UniqueVertexCount,out uint TriangleCount)
```

AST · строки 551–555

```
553 Записывает в UniqueVertexCount значение Intermediates.NumUniqueVerts
554 Записывает в TriangleCount значение Intermediates.TriRange.Num
```

<a id="sym-925687"></a>

## VertexFactoryDedupMeshShaderVertIndexes

Shaders/Private/Nanite/NaniteTranslucencyFactory.ush, строка 557 · function

```
void VertexFactoryDedupMeshShaderVertIndexes(inout FVertexFactoryMeshShaderIntermediates Intermediates,uint GroupThreadIndex,out uint OutLaneVertIndex)
```

Передаёт управление DeduplicateVertIndexes с аргументами Intermediates.VertIndexes, GroupThreadIndex, Intermediates.bTriValid, Intermediates.NumUniqueVerts, OutLaneVertIndex, Intermediates.VertIndexes. Сам вызов записан как отдельная инструкция.

AST · строки 557–560

```
559 Вызывает DeduplicateVertIndexes(Intermediates.VertIndexes, GroupThreadIndex, Intermediates.bTriValid, Intermediates.NumUniqueVerts, OutLaneVertIndex, Intermediates.VertIndexes)
```

<a id="sym-925688"></a>

## VertexFactoryMeshShaderGetInput

Shaders/Private/Nanite/NaniteTranslucencyFactory.ush, строка 562 · function

```
FVertexFactoryInput VertexFactoryMeshShaderGetInput(FVertexFactoryMeshShaderIntermediates Intermediates,uint VertExportIndex)
```

AST · строки 562–568

```
564 Объявляет — FVertexFactoryInput Input = (FVertexFactoryInput)0;
565 Записывает в Input.VertexID значение VertExportIndex
566 Записывает в Input.MSIntermediates значение Intermediates
567 Возвращает Input
```

<a id="sym-925689"></a>

## VoxelInverse

Shaders/Private/Nanite/NaniteVertexDeformation.ush, строка 16 · function

```
float3x3 VoxelInverse(float3x3 M)
```

AST · строки 16–23

```
18 Ветка препроцессора — #if NANITE_VOXEL_FAST_INVERSE
19   Возвращает transpose(M)
20   Ветка препроцессора — #else
21     Возвращает Inverse(M)
```

<a id="sym-925690"></a>

## DeformLocalNaniteVoxelVertex

Shaders/Private/Nanite/NaniteVertexDeformation.ush, строка 67 · function

```
FNanitePostDeformVertex DeformLocalNaniteVoxelVertex(FReconstructedVoxelData VoxelData,FNaniteLocalVertex Input)
```

AST с фрагментами · строки 67–89

```
69 Объявляет — FNanitePostDeformVertex Output;
70 Записывает в Output.VertIndex значение Input.VertIndex
71 Записывает в Output.TangentBasis значение MakeTangentBasis(Input.RawAttributeData)
72 Записывает в Output.PointLocal значение VoxelData.LocalPosition
73 Записывает в Output.Position значение VoxelData.PostDeformPosition
74 Записывает в Output.PrevPosition значение VoxelData.PrevPostDeformPosition
75 Записывает в Output.PreSkinnedNormal значение Output.TangentBasis.TangentZ
76 Записывает в Output.Color значение Input.RawAttributeData.Color
77 Записывает в Output.TexCoords значение Input.RawAttributeData.TexCoords
79 Ветка препроцессора — #if USE_SKINNING
80   Объявляет — BRANCH if(VoxelData.bActiveSkinning)
83   Записывает в Output.TangentBasis.TangentZ значение mul(Output.TangentBasis.TangentZ, (float3x3)VoxelData.SkinningTransform)
84   Записывает в Output.TangentBasis.TangentXAndSign.xyz значение mul(Output.TangentBasis.TangentXAndSign.xyz, (float3x3)VoxelData.SkinningTransform)
88 Возвращает Output
```

<a id="sym-925691"></a>

## DeformLocalNaniteVertex

Shaders/Private/Nanite/NaniteVertexDeformation.ush, строка 91 · function

```
FNanitePostDeformVertex DeformLocalNaniteVertex(FPrimitiveSceneData PrimitiveData,FInstanceSceneData InstanceData,FInstanceViewData InstanceViewData,FCluster Cluster,FNaniteLocalVertex Input)
```

AST с фрагментами · строки 91–171

```
93 Объявляет — FNanitePostDeformVertex Output;
94 Записывает в Output.VertIndex значение Input.VertIndex
95 Записывает в Output.TangentBasis значение MakeTangentBasis(Input.RawAttributeData)
96 Записывает в Output.PointLocal значение Input.Position
97 Записывает в Output.Position значение Input.Position
98 Записывает в Output.PrevPosition значение Input.PrevPosition
99 Записывает в Output.PreSkinnedNormal значение Output.TangentBasis.TangentZ
100 Записывает в Output.CurveRadius значение Input.RawAttributeData.CurveRadius
101 Записывает в Output.Color значение Input.RawAttributeData.Color
102 Записывает в Output.TexCoords значение Input.RawAttributeData.TexCoords
104 Ветка препроцессора — #if USE_SKINNING
105   Объявляет — bool bActiveSkinning = Cluster.bSkinning && InstanceViewData.bIsDeforming && Input.bEnableSkinning;
107   Объявляет — BRANCH if ((PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_SKINNED_MESH) != 0 && bActiveSkinning)
110   Объявляет — FSkinningHeader SkinningHeader = LoadSkinningHeader(InstanceData.PrimitiveId);
111   Объявляет — FBoneInfluenceHeader BoneInfluenceHeader = GetBoneInfluenceHeader(Cluster);
113   Объявляет — float3 SkinnedPosition = float3(0.0f, 0.0f, 0.0f);
114   Объявляет — float3 PrevSkinnedPosition = float3(0.0f, 0.0f, 0.0f);
115   Объявляет — float3 SkinnedNormal = float3(0.0f, 0.0f, 0.0f);
116   Объявляет — float3 SkinnedTangent = float3(0.0f, 0.0f, 0.0f);
118   Объявляет — const int CurrBoneTransformOffset = GetSkinningBoneTransformOffset(SkinningHeader, InstanceData.SkinningData, false);
119   Объявляет — const int PrevBoneTransformOffset = GetSkinningBoneTransformOffset(SkinningHeader, InstanceData.SkinningData, true);
121   Объявляет — LOOP for (uint InfluenceIndex = 0;
122   Операция — InfluenceIndex < BoneInfluenceHeader.NumVertexBoneInfluences
122   Фрагмент с неоднозначным синтаксисом — ++InfluenceIndex)
124   Объявляет — uint BoneIndex = 0;
125   Объявляет — float BoneWeight = 0.0f;
126   Вызывает DecodeVertexBoneInfluence(BoneInfluenceHeader, Input.VertIndex, InfluenceIndex, BoneIndex, BoneWeight)
128   Объявляет — const float4x3 BoneTransform = LoadSkinningBoneTransform(CurrBoneTransformOffset + BoneIndex);
129   Обновляет SkinnedPosition операцией += с mul(float4(Input.Position, 1.0f), BoneTransform) * BoneWeight
130   Обновляет SkinnedNormal операцией += с mul(Output.TangentBasis.TangentZ, (float3x3)BoneTransform) * BoneWeight
131   Обновляет SkinnedTangent операцией += с mul(Output.TangentBasis.TangentXAndSign.xyz, (float3x3)BoneTransform) * BoneWeight
134   Объявляет — const float4x3 PrevBoneTransform = LoadSkinningBoneTransform(PrevBoneTransformOffset + BoneIndex);
135   Обновляет PrevSkinnedPosition операцией += с mul(float4(Input.PrevPosition, 1.0f), PrevBoneTransform) * BoneWeight
138   Записывает в Output.TangentBasis.TangentZ значение SkinnedNormal
139   Записывает в Output.TangentBasis.TangentXAndSign.xyz значение SkinnedTangent
141   Ветка препроцессора — #if 0
142     Вызывает Output.TangentBasis.RecalculateTangentX()
145   Записывает в Output.Position значение SkinnedPosition
146   Записывает в Output.PrevPosition значение PrevSkinnedPosition
150 Ветка препроцессора — #if USE_SPLINEDEFORM
151   Объявляет — BRANCH if ((PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_SPLINE_MESH) != 0 && (InstanceData.Flags & INSTANCE_SCENE_DATA_FLAG_HAS_PAYLOAD_EXTENSION) != 0)
157   Объявляет — FSplineMeshShaderParams SplineMeshParams = SplineMeshLoadParamsFromInstancePayload(InstanceData);
158   Вызывает SplineMeshDeformLocalPosNormalTangent( SplineMeshParams, Output.Position, Output.TangentBasis.TangentZ, Output.TangentBasis.TangentXAndSign.xyz )
166   Записывает в Output.PrevPosition значение Output.Position
170 Возвращает Output
```

<a id="sym-925692"></a>

## FetchAndDeformLocalNaniteVertex

Shaders/Private/Nanite/NaniteVertexDeformation.ush, строка 173 · function

```
FNanitePostDeformVertex FetchAndDeformLocalNaniteVertex(FPrimitiveSceneData PrimitiveData,FInstanceSceneData InstanceData,FInstanceViewData InstanceViewData,FCluster Cluster,FVisibleCluster VisibleCluster,uint VertIndex,uint CompileTimeMaxTexCoords)
```

AST · строки 173–181

```
175 Возвращает DeformLocalNaniteVertex( PrimitiveData, InstanceData, InstanceViewData, Cluster, FetchLocalNaniteVertex(PrimitiveData, InstanceData, InstanceViewData, Cluster, VisibleCluster, VertIndex, CompileTimeMaxTexCoords))
```

<a id="sym-925693"></a>

## FetchAndDeformLocalNaniteVerts

Shaders/Private/Nanite/NaniteVertexDeformation.ush, строка 184 · function

```
void FetchAndDeformLocalNaniteVerts(FPrimitiveSceneData PrimitiveData,FInstanceSceneData InstanceData,FInstanceViewData InstanceViewData,FCluster Cluster,FVisibleCluster VisibleCluster,uint3 VertIndexes,uint CompileTimeMaxTexCoords,inout FNanitePostDeformVertex OutVerts[N])
```

AST с фрагментами · строки 184–202

```
194 Объявляет — FNaniteLocalVertex InVerts[N];
195 Вызывает FetchLocalNaniteVerts<N>(PrimitiveData, InstanceData, InstanceViewData, Cluster, VisibleCluster, VertIndexes, CompileTimeMaxTexCoords, InVerts)
197 Объявляет — UNROLL for(uint i = 0;
198 Операция — i < N
198 Фрагмент с неоднозначным синтаксисом — ++i)
200 Записывает в OutVerts[i] значение DeformLocalNaniteVertex(PrimitiveData, InstanceData, InstanceViewData, Cluster, InVerts[i])
```

<a id="sym-925694"></a>

## SampleVoxelPerBrickSkinningTransforms

Shaders/Private/Nanite/NaniteVertexDeformation.ush, строка 204 · function

```
void SampleVoxelPerBrickSkinningTransforms(FInstanceSceneData InstanceData,FSkinningHeader SkinningHeader,FBrick Brick,inout float4x3 OutSkinningTransform,inout float4x3 OutPrevSkinningTransform)
```

AST · строки 204–210

```
208 Записывает в OutSkinningTransform значение LoadSkinningBoneTransform(GetSkinningBoneTransformOffset(SkinningHeader, InstanceData.SkinningData, false) + Brick.BoneIndex)
209 Записывает в OutPrevSkinningTransform значение LoadSkinningBoneTransform(GetSkinningBoneTransformOffset(SkinningHeader, InstanceData.SkinningData, true) + Brick.BoneIndex)
```

<a id="sym-925695"></a>

## SampleVoxelPerBrickSkinningTransform

Shaders/Private/Nanite/NaniteVertexDeformation.ush, строка 213 · function

```
float4x3 SampleVoxelPerBrickSkinningTransform(FInstanceSceneData InstanceData,FSkinningHeader SkinningHeader,FBrick Brick)
```

AST · строки 213–218

```
215 Объявляет — float4x3 SkinningTransform, PrevSkinningTransform;
216 Вызывает SampleVoxelPerBrickSkinningTransforms(InstanceData, SkinningHeader, Brick, SkinningTransform, PrevSkinningTransform)
217 Возвращает SkinningTransform
```

<a id="sym-925696"></a>

## SampleVoxelPerClusterSkinningTransforms

Shaders/Private/Nanite/NaniteVertexDeformation.ush, строка 220 · function

```
void SampleVoxelPerClusterSkinningTransforms(FInstanceSceneData InstanceData,FCluster Cluster,FSkinningHeader SkinningHeader,inout float4x3 OutSkinningTransform,inout float4x3 OutPrevSkinningTransform)
```

AST с фрагментами · строки 220–246

```
223 Объявляет — uint CurrBoneTransformOffset = GetSkinningBoneTransformOffset(SkinningHeader, InstanceData.SkinningData, false);
224 Объявляет — uint PrevBoneTransformOffset = GetSkinningBoneTransformOffset(SkinningHeader, InstanceData.SkinningData, true);
226 Ветка препроцессора — #if NANITE_MAX_VOXEL_ANIMATION_BONE_INFLUENCES > 1
227   Записывает в OutSkinningTransform значение (float4x3)0
228   Записывает в OutPrevSkinningTransform значение (float4x3)0
230   Объявляет — LOOP for (uint InfluenceIndex = 0;
231   Операция — InfluenceIndex < Cluster.NumClusterBoneInfluences
231   Фрагмент с неоднозначным синтаксисом — ++InfluenceIndex)
233   Объявляет — FBoneInfluence Influence = DecodeVoxelBoneInfluence(Cluster, InfluenceIndex);
235   Объявляет — const float4x3 BoneTransform = LoadSkinningBoneTransform(CurrBoneTransformOffset + Influence.BoneIndex);
236   Обновляет OutSkinningTransform операцией += с BoneTransform * Influence.Weight
238   Объявляет — const float4x3 PrevBoneTransform = LoadSkinningBoneTransform(PrevBoneTransformOffset + Influence.BoneIndex);
239   Обновляет OutPrevSkinningTransform операцией += с PrevBoneTransform * Influence.Weight
241   Ветка препроцессора — #else
242     Объявляет — FBoneInfluence Influence = DecodeVoxelBoneInfluence(Cluster, 0);
243     Записывает в OutSkinningTransform значение LoadSkinningBoneTransform(CurrBoneTransformOffset + Influence.BoneIndex)
244     Записывает в OutPrevSkinningTransform значение LoadSkinningBoneTransform(PrevBoneTransformOffset + Influence.BoneIndex)
```

<a id="sym-925697"></a>

## SampleVoxelPerClusterSkinningTransform

Shaders/Private/Nanite/NaniteVertexDeformation.ush, строка 248 · function

```
float4x3 SampleVoxelPerClusterSkinningTransform(FInstanceSceneData InstanceData,FCluster Cluster,FSkinningHeader SkinningHeader)
```

AST · строки 248–253

```
250 Объявляет — float4x3 SkinningTransform, PrevSkinningTransform;
251 Вызывает SampleVoxelPerClusterSkinningTransforms(InstanceData, Cluster, SkinningHeader, SkinningTransform, PrevSkinningTransform)
252 Возвращает SkinningTransform
```

<a id="sym-925698"></a>

## SkinClusterBounds

Shaders/Private/Nanite/NaniteVertexDeformation.ush, строка 255 · function

```
void SkinClusterBounds(FCluster Cluster,FInstanceSceneData InstanceData,FSkinningHeader SkinningHeader,inout float3 BoxCenter,inout float3 BoxExtent)
```

AST с фрагментами · строки 255–278

```
257 Объявляет — float3 BoundsMin = 1e20f;
258 Объявляет — float3 BoundsMax = -1e20f;
260 Объявляет — uint BoneTransformOffset = GetSkinningBoneTransformOffset(SkinningHeader, InstanceData.SkinningData, false);
262 Объявляет — LOOP for (uint i = 0;
263 Операция — i < Cluster.NumClusterBoneInfluences
263 Фрагмент с неоднозначным синтаксисом — ++i)
265 Объявляет — const FClusterBoneInfluence BoneInfluence = DecodeClusterBoneInfluence(Cluster, i);
267 Объявляет — const float4x3 BoneTransform = LoadSkinningBoneTransform(BoneTransformOffset + BoneInfluence.BoneIndex);
269 Объявляет — const float3 Center = mul(float4(BoxCenter, 1.0f), BoneTransform);
270 Объявляет — const float3 Delta = mul(BoxExtent, abs((float3x3)BoneTransform));
272 Записывает в BoundsMin значение min(BoundsMin, Center - Delta)
273 Записывает в BoundsMax значение max(BoundsMax, Center + Delta)
276 Записывает в BoxCenter значение (BoundsMax + BoundsMin) * 0.5f
277 Записывает в BoxExtent значение (BoundsMax - BoundsMin) * 0.5f
```

<a id="sym-925699"></a>

## Orthogonalize

Shaders/Private/Nanite/NaniteVertexDeformation.ush, строка 280 · function

```
float4x4 Orthogonalize(float4x4 Input)
```

AST · строки 280–292

```
282 Объявляет — float4 X = Input[0];
283 Объявляет — float4 Y = Input[1];
284 Объявляет — float4 Z = Input[2];
287 Обновляет Y.xyz операцией -= с dot(Y.xyz, X.xyz) / dot(X.xyz, X.xyz) * X.xyz
288 Обновляет Z.xyz операцией -= с dot(Z.xyz, X.xyz) / dot(X.xyz, X.xyz) * X.xyz
289 Обновляет Z.xyz операцией -= с dot(Z.xyz, Y.xyz) / dot(Y.xyz, Y.xyz) * Y.xyz
291 Возвращает float4x4(X, Y, Z, Input[3])
```

<a id="sym-925700"></a>

## SkinNaniteHierarchyAssemblyTransform

Shaders/Private/Nanite/NaniteVertexDeformation.ush, строка 294 · function

```
float4x4 SkinNaniteHierarchyAssemblyTransform(FPrimitiveSceneData PrimitiveData,FInstanceSceneData InstanceData,uint AssemblyTransformIndex,float4x4 AssemblyTransform,bool bPrevTransform)
```

AST с фрагментами · строки 294–332

```
296 Ветка препроцессора — #if NANITE_ASSEMBLY_DATA
297   Объявляет — const uint AssemblyTransformOffset = PrimitiveData.NaniteAssemblyTransformOffset;
298   Объявляет — const uint NumTransforms = PrimitiveData.NaniteAssemblyTransformCount;
299   Объявляет — const FNaniteAssemblyBoneInfluenceHeader Header = DecodeHierarchyAssemblyTransformBoneInfluenceHeader(AssemblyTransformOffset, NumTransforms, AssemblyTransformIndex);
300   Если (Header.NumInfluences > 0)
302     Объявляет — const uint SkinningBufferOffset = GetSkinningBoneTransformOffset(InstanceData.PrimitiveId, InstanceData.SkinningData, bPrevTransform);
304     Объявляет — float4x3 SkinningTransform;
305     Если (Header.NumInfluences == 1)
308       Записывает в SkinningTransform значение LoadSkinningBoneTransform(SkinningBufferOffset + Header.SingleBoneIndex)
310     Иначе
313       Записывает в SkinningTransform значение (float4x3)0
314       Объявляет — LOOP for (uint InfluenceIndex = 0;
315       Операция — InfluenceIndex < Header.NumInfluences
315       Фрагмент с неоднозначным синтаксисом — ++InfluenceIndex)
317       Объявляет — const FBoneInfluence Influence = DecodeHierarchyAssemblyTransformBoneInfluence(Header.InfluenceBufferOffset, InfluenceIndex);
318       Обновляет SkinningTransform операцией += с LoadSkinningBoneTransform(SkinningBufferOffset + Influence.BoneIndex) * Influence.Weight
323     Записывает в AssemblyTransform значение Orthogonalize(mul(AssemblyTransform, float4x4( float4(SkinningTransform[0], 0.f), float4(SkinningTransform[1], 0.f), float4(SkinningTransform[2], 0.f), float4(SkinningTransform[3], 1.f) )))
331 Возвращает AssemblyTransform
```

<a id="sym-925701"></a>

## CalculateNaniteVelocity

Shaders/Private/Nanite/NaniteVertexDeformation.ush, строка 334 · function

```
ENCODED_VELOCITY_TYPE CalculateNaniteVelocity(FNaniteView NaniteView,FInstanceSceneData InstanceData,FCluster Cluster,FVisibleCluster VisibleCluster,float4 SvPosition,uint TriIndex,uint PrimitiveFlags,bool bWPOEnabled)
```

AST с фрагментами · строки 334–504

```
336 Ветка препроцессора — #if VELOCITY_EXPORT
337   Объявляет — const bool bOutputVelocity = !bWPOEnabled && (PrimitiveFlags & PRIMITIVE_SCENE_DATA_FLAG_OUTPUT_VELOCITY) != 0;
338   Если (!bOutputVelocity)
340     Возвращает (ENCODED_VELOCITY_TYPE)0
343   Объявляет — FInstanceDynamicData InstanceDynamicData = CalculateInstanceDynamicData(NaniteView, InstanceData);
346   Объявляет — const bool bActiveSkinning = Cluster.bSkinning && GetInstanceViewData(InstanceData.InstanceId, NaniteView.SceneRendererPrimaryViewId).bIsDeforming;
348   Объявляет — const float4 HomTranslatedWorldPos = mul(float4(SvPosition.xyz, 1.0f), NaniteView.SVPositionToTranslatedWorld);
349   Объявляет — float3 TranslatedWorldPos = HomTranslatedWorldPos.xyz / HomTranslatedWorldPos.w;
353   Если ((PrimitiveFlags & PRIMITIVE_SCENE_DATA_FLAG_IS_FIRST_PERSON) != 0)
355     Записывает в TranslatedWorldPos значение mul(TranslatedWorldPos, NaniteView.InvFirstPersonTransform)
359   Объявляет — const FDFVector3 WorldPos = DFFastSubtract(TranslatedWorldPos, NaniteView.PreViewTranslation);
360   Объявляет — const float3 PostDeformPos = DFMultiplyAffineDemote(WorldPos, InstanceData.WorldToLocal);
361   Объявляет — float3 PrevPostDeformPos = PostDeformPos;
363   Ветка препроцессора — #if USE_SKINNING
364     Объявляет — BRANCH if ((PrimitiveFlags & PRIMITIVE_SCENE_DATA_FLAG_SKINNED_MESH) != 0 && bActiveSkinning)
367     Объявляет — const bool bIsAssemblyPart = IsAssemblyPartCluster(VisibleCluster);
369     Вложенное определение — BRANCH
378     Операция — else { const FSkinningHeader SkinningHeader = LoadSkinningHeader(InstanceData.PrimitiveId)
381     Объявляет — const FBoneInfluenceHeader BoneInfluenceHeader = GetBoneInfluenceHeader(Cluster);
383     Объявляет — BRANCH if (Cluster.bVoxel)
386     Объявляет — const FBrick Brick = DecodeBrick(Cluster, TriIndex);
388     Объявляет — float4x3 LocalToSkinned, PrevLocalToSkinned;
389     Вызывает SampleVoxelPerBrickSkinningTransforms(InstanceData, SkinningHeader, Brick, LocalToSkinned, PrevLocalToSkinned)
391     Объявляет — const float3x3 SkinnedToLocal3x3 = VoxelInverse(float3x3(LocalToSkinned[0], LocalToSkinned[1], LocalToSkinned[2]));
393     Объявляет — const float3 LocalPos = mul(PostDeformPos - LocalToSkinned[3], SkinnedToLocal3x3);
394     Записывает в PrevPostDeformPos значение mul(float4(LocalPos, 1.0f), PrevLocalToSkinned).xyz
396     Операция — else { const uint3 TriIndices = DecodeTriangleIndices(Cluster, TriIndex)
400     Объявляет — float3 PointLocal[3];
401     Записывает в PointLocal[0] значение DecodePosition(TriIndices[0], Cluster)
402     Записывает в PointLocal[1] значение DecodePosition(TriIndices[1], Cluster)
403     Записывает в PointLocal[2] значение DecodePosition(TriIndices[2], Cluster)
405     Объявляет — float3 CurrentPosition[3];
406     Записывает в CurrentPosition[0] значение float3(0.0f, 0.0f, 0.0f)
407     Записывает в CurrentPosition[1] значение float3(0.0f, 0.0f, 0.0f)
408     Записывает в CurrentPosition[2] значение float3(0.0f, 0.0f, 0.0f)
410     Объявляет — const uint CurrBoneTransformOffset = GetSkinningBoneTransformOffset(SkinningHeader, InstanceData.SkinningData, false);
411     Объявляет — const uint PrevBoneTransformOffset = GetSkinningBoneTransformOffset(SkinningHeader, InstanceData.SkinningData, true);
413     Объявляет — LOOP for (uint InfluenceIndex = 0;
414     Операция — InfluenceIndex < BoneInfluenceHeader.NumVertexBoneInfluences
414     Фрагмент с неоднозначным синтаксисом — ++InfluenceIndex)
416     Объявляет — uint BoneIndex0 = 0;
417     Объявляет — float BoneWeight0 = 0.0f;
418     Вызывает DecodeVertexBoneInfluence(BoneInfluenceHeader, TriIndices.x, InfluenceIndex, BoneIndex0, BoneWeight0)
420     Объявляет — uint BoneIndex1 = 0;
421     Объявляет — float BoneWeight1 = 0.0f;
422     Вызывает DecodeVertexBoneInfluence(BoneInfluenceHeader, TriIndices.y, InfluenceIndex, BoneIndex1, BoneWeight1)
424     Объявляет — uint BoneIndex2 = 0;
425     Объявляет — float BoneWeight2 = 0.0f;
426     Вызывает DecodeVertexBoneInfluence(BoneInfluenceHeader, TriIndices.z, InfluenceIndex, BoneIndex2, BoneWeight2)
428     Объявляет — float4x3 CurrentBoneTransform[3];
429     Записывает в CurrentBoneTransform[0] значение LoadSkinningBoneTransform(CurrBoneTransformOffset + BoneIndex0)
430     Записывает в CurrentBoneTransform[1] значение LoadSkinningBoneTransform(CurrBoneTransformOffset + BoneIndex1)
431     Записывает в CurrentBoneTransform[2] значение LoadSkinningBoneTransform(CurrBoneTransformOffset + BoneIndex2)
433     Обновляет CurrentPosition[0] операцией += с mul(float4(PointLocal[0], 1.0f), CurrentBoneTransform[0]) * BoneWeight0
434     Обновляет CurrentPosition[1] операцией += с mul(float4(PointLocal[1], 1.0f), CurrentBoneTransform[1]) * BoneWeight1
435     Обновляет CurrentPosition[2] операцией += с mul(float4(PointLocal[2], 1.0f), CurrentBoneTransform[2]) * BoneWeight2
438     Объявляет — float3 PointWorld0 = mul(float4(CurrentPosition[0], 1), InstanceDynamicData.LocalToTranslatedWorld).xyz;
439     Объявляет — float3 PointWorld1 = mul(float4(CurrentPosition[1], 1), InstanceDynamicData.LocalToTranslatedWorld).xyz;
440     Объявляет — float3 PointWorld2 = mul(float4(CurrentPosition[2], 1), InstanceDynamicData.LocalToTranslatedWorld).xyz;
441     Если ((PrimitiveFlags & PRIMITIVE_SCENE_DATA_FLAG_IS_FIRST_PERSON) != 0)
443       Записывает в PointWorld0 значение mul(PointWorld0, NaniteView.FirstPersonTransform)
444       Записывает в PointWorld1 значение mul(PointWorld1, NaniteView.FirstPersonTransform)
445       Записывает в PointWorld2 значение mul(PointWorld2, NaniteView.FirstPersonTransform)
448     Объявляет — const float4 PointClip0 = mul(float4(PointWorld0, 1), NaniteView.TranslatedWorldToClip);
449     Объявляет — const float4 PointClip1 = mul(float4(PointWorld1, 1), NaniteView.TranslatedWorldToClip);
450     Объявляет — const float4 PointClip2 = mul(float4(PointWorld2, 1), NaniteView.TranslatedWorldToClip);
453     Объявляет — const float2 PixelClip = (SvPosition.xy - NaniteView.ViewRect.xy) * NaniteView.ViewSizeAndInvSize.zw * float2(2, -2) + float2(-1, 1);
454     Объявляет — const FBarycentrics Barycentrics = CalculateTriangleBarycentrics(PixelClip, PointClip0, PointClip1, PointClip2, NaniteView.ViewSizeAndInvSize.zw);
456     Записывает в PrevPostDeformPos значение 0.0f
462     Объявляет — LOOP for (uint InfluenceIndex = 0;
463     Операция — InfluenceIndex < BoneInfluenceHeader.NumVertexBoneInfluences
463     Фрагмент с неоднозначным синтаксисом — ++InfluenceIndex)
465     Объявляет — uint BoneIndex0 = 0;
466     Объявляет — float BoneWeight0 = 0.0f;
467     Вызывает DecodeVertexBoneInfluence(BoneInfluenceHeader, TriIndices.x, InfluenceIndex, BoneIndex0, BoneWeight0)
469     Объявляет — uint BoneIndex1 = 0;
470     Объявляет — float BoneWeight1 = 0.0f;
471     Вызывает DecodeVertexBoneInfluence(BoneInfluenceHeader, TriIndices.y, InfluenceIndex, BoneIndex1, BoneWeight1)
473     Объявляет — uint BoneIndex2 = 0;
474     Объявляет — float BoneWeight2 = 0.0f;
475     Вызывает DecodeVertexBoneInfluence(BoneInfluenceHeader, TriIndices.z, InfluenceIndex, BoneIndex2, BoneWeight2)
477     Объявляет — float4x3 PreviousBoneTransform[3];
478     Записывает в PreviousBoneTransform[0] значение LoadSkinningBoneTransform(PrevBoneTransformOffset + BoneIndex0)
479     Записывает в PreviousBoneTransform[1] значение LoadSkinningBoneTransform(PrevBoneTransformOffset + BoneIndex1)
480     Записывает в PreviousBoneTransform[2] значение LoadSkinningBoneTransform(PrevBoneTransformOffset + BoneIndex2)
482     Обновляет PrevPostDeformPos операцией += с mul(float4(PointLocal[0], 1.0f), PreviousBoneTransform[0]) * (BoneWeight0 * Barycentrics.Value.x)
483     Обновляет PrevPostDeformPos операцией += с mul(float4(PointLocal[1], 1.0f), PreviousBoneTransform[1]) * (BoneWeight1 * Barycentrics.Value.y)
484     Обновляет PrevPostDeformPos операцией += с mul(float4(PointLocal[2], 1.0f), PreviousBoneTransform[2]) * (BoneWeight2 * Barycentrics.Value.z)
487     Фрагмент с неоднозначным синтаксисом — } }
491   Объявляет — float3 WorldPosPrev = mul(float4(PrevPostDeformPos, 1), InstanceDynamicData.PrevLocalToTranslatedWorld).xyz;
492   Если ((PrimitiveFlags & PRIMITIVE_SCENE_DATA_FLAG_IS_FIRST_PERSON) != 0)
494     Записывает в WorldPosPrev значение mul(WorldPosPrev, NaniteView.PrevFirstPersonTransform)
496   Объявляет — const float4 ScreenPosPrev = mul(float4(WorldPosPrev, 1), NaniteView.PrevTranslatedWorldToClip);
498   Объявляет — const float4 ScreenPos = SvPositionToScreenPosition(SvPosition);
499   Объявляет — const float3 Velocity = Calculate3DVelocity(ScreenPos, ScreenPosPrev);
500   Возвращает EncodeVelocityToTexture(Velocity, (PrimitiveFlags & PRIMITIVE_SCENE_DATA_FLAG_HAS_PIXEL_ANIMATION) != 0)
501   Ветка препроцессора — #else
502     Возвращает (ENCODED_VELOCITY_TYPE)0
```

<a id="sym-925702"></a>

## ReconstructVoxel

Shaders/Private/Nanite/NaniteVertexDeformation.ush, строка 507 · function

```
FReconstructedVoxelData ReconstructVoxel(FNaniteView NaniteView,FPrimitiveSceneData PrimitiveData,FInstanceSceneData InstanceData,FInstanceViewData InstanceViewData,FVisibleCluster VisibleCluster,FCluster Cluster,float4 SvPosition,uint BrickIndex)
```

AST с фрагментами · строки 507–589

```
510 Объявляет — float4x4 TranslatedWorldToLocal = DFFastToTranslatedWorld( InstanceData.WorldToLocal, NaniteView.PreViewTranslation );
512 Объявляет — float4 PixelTranslatedWorld = mul( float4( SvPosition.xyz, 1.0f ), NaniteView.SVPositionToTranslatedWorld );
513 Объявляет — float4 PixelLocal = mul( PixelTranslatedWorld, TranslatedWorldToLocal );
514 Объявляет — float3 LocalPos = PixelLocal.xyz / PixelLocal.w;
515 Объявляет — FBrick Brick = DecodeBrick(Cluster, BrickIndex);
516 Объявляет — const bool bActiveSkinning = Cluster.bSkinning && InstanceViewData.bIsDeforming && ((PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_SKINNED_MESH)) != 0;
517 Объявляет — const bool bIsAssemblyPart = IsAssemblyPartCluster(VisibleCluster);
519 Объявляет — FReconstructedVoxelData VoxelData;
520 Записывает в VoxelData.PostDeformPosition значение LocalPos
521 Записывает в VoxelData.PrevPostDeformPosition значение LocalPos
523 Ветка препроцессора — #if USE_SKINNING
524   Записывает в VoxelData.bActiveSkinning значение bActiveSkinning && !bIsAssemblyPart
526   Объявляет — float4x3 PrevSkinningTransform;
527   Объявляет — BRANCH if (VoxelData.bActiveSkinning)
530   Объявляет — const FSkinningHeader SkinningHeader = LoadSkinningHeader(InstanceData.PrimitiveId);
531   Вызывает SampleVoxelPerBrickSkinningTransforms(InstanceData, SkinningHeader, Brick, VoxelData.SkinningTransform, PrevSkinningTransform)
533   Объявляет — const float3x3 InvSkinningTransform3x3 = VoxelInverse(float3x3(VoxelData.SkinningTransform[0], VoxelData.SkinningTransform[1], VoxelData.SkinningTransform[2]));
534   Записывает в LocalPos значение mul(LocalPos - VoxelData.SkinningTransform[3], InvSkinningTransform3x3)
536   Записывает в VoxelData.PrevPostDeformPosition значение mul(float4(LocalPos, 1), PrevSkinningTransform)
539   Вложенное определение — BRANCH
551   Ветка препроцессора — #else
552     Записывает в VoxelData.bActiveSkinning значение false
555 Объявляет — const float3 LocalVoxelPos = LocalPos.xyz / ( Cluster.LODError );
556 Объявляет — const int3 FlooredVoxelPos = floor( LocalVoxelPos );
558 Объявляет — const uint3 Voxel = uint3( FlooredVoxelPos - Brick.StartPos );
560 Объявляет — const uint VoxelIndex = Voxel.x + Voxel.y * 4 + Voxel.z * 16;
561 Объявляет — const uint Mask = (1u << ( VoxelIndex & 31 )) - 1u;
563 Объявляет — const uint2 BrickBits = reversebits( Brick.ReverseBrickBits.yx );
565 Объявляет — uint VertIndex = Brick.VertOffset;
566 Обновляет VertIndex операцией += с countbits( BrickBits.x & ( VoxelIndex < 32 ? Mask : ~0u ) )
567 Обновляет VertIndex операцией += с countbits( BrickBits.y & ( VoxelIndex < 32 ? 0 : Mask ) )
569 Записывает в VoxelData.VertIndex значение VertIndex
571 Ветка препроцессора — #if 1
573   Записывает в VoxelData.LocalPosition значение LocalPos
574   Ветка препроцессора — #else
576     Записывает в VoxelData.LocalPosition значение (FlooredVoxelPos + 0.5f) * Cluster.LODError
577     Если (VoxelData.bActiveSkinning)
579       Записывает в VoxelData.PostDeformPosition значение mul(float4(VoxelData.LocalPosition, 1.0f), VoxelData.SkinningTransform)
580       Записывает в VoxelData.PrevPostDeformPosition значение mul(float4(VoxelData.LocalPosition, 1.0f), PrevSkinningTransform)
582     Иначе
584       Записывает в VoxelData.PostDeformPosition значение VoxelData.PrevPostDeformPosition = VoxelData.LocalPosition
588 Возвращает VoxelData
```

<a id="sym-925703"></a>

## CalculateNaniteVertexTransforms

Shaders/Private/Nanite/NaniteVertexDeformation.ush, строка 605 · function

```
FNaniteVertTransforms CalculateNaniteVertexTransforms(FInstanceSceneData InstanceData,FInstanceDynamicData InstanceDynamicData,FNaniteView NaniteView)
```

AST · строки 605–644

```
607 Объявляет — const float4x4 LocalToTranslatedWorld = InstanceDynamicData.LocalToTranslatedWorld;
608 Объявляет — const float4x4 PrevLocalToTranslatedWorld = InstanceDynamicData.PrevLocalToTranslatedWorld;
609 Объявляет — const float3 InvNonUniformScale = InstanceData.InvNonUniformScale;
612 Объявляет — float3x3 LocalToWorldNoScale = (float3x3)LocalToTranslatedWorld;
613 Обновляет LocalToWorldNoScale[0] операцией *= с InvNonUniformScale.x
614 Обновляет LocalToWorldNoScale[1] операцией *= с InvNonUniformScale.y
615 Обновляет LocalToWorldNoScale[2] операцией *= с InvNonUniformScale.z
617 Объявляет — float3x3 PrevLocalToWorldNoScale = (float3x3)PrevLocalToTranslatedWorld;
618 Обновляет PrevLocalToWorldNoScale[0] операцией *= с InvNonUniformScale.x
619 Обновляет PrevLocalToWorldNoScale[1] операцией *= с InvNonUniformScale.y
620 Обновляет PrevLocalToWorldNoScale[2] операцией *= с InvNonUniformScale.z
622 Объявляет — float3x3 WorldToLocalVector = DFToFloat3x3(InstanceData.WorldToLocal);
625 Объявляет — const float3 SqInvNonUniformScale = Pow2(InvNonUniformScale);
626 Объявляет — float3x3 PrevWorldToLocalVector = DFToFloat3x3(InstanceData.PrevLocalToWorld);
627 Обновляет PrevWorldToLocalVector[0] операцией *= с SqInvNonUniformScale.x
628 Обновляет PrevWorldToLocalVector[1] операцией *= с SqInvNonUniformScale.y
629 Обновляет PrevWorldToLocalVector[2] операцией *= с SqInvNonUniformScale.z
630 Записывает в PrevWorldToLocalVector значение transpose(PrevWorldToLocalVector)
632 Объявляет — FNaniteVertTransforms Transforms;
633 Записывает в Transforms.LocalToTranslatedWorld значение LocalToTranslatedWorld
634 Записывает в Transforms.PrevLocalToTranslatedWorld значение PrevLocalToTranslatedWorld
635 Записывает в Transforms.TranslatedWorldToClip значение NaniteView.TranslatedWorldToClip
636 Записывает в Transforms.LocalToWorldNoScale значение LocalToWorldNoScale
637 Записывает в Transforms.PrevLocalToWorldNoScale значение PrevLocalToWorldNoScale
638 Записывает в Transforms.WorldToLocalVector значение WorldToLocalVector
639 Записывает в Transforms.PrevWorldToLocalVector значение PrevWorldToLocalVector
640 Записывает в Transforms.TranslatedWorldToFirstPerson значение NaniteView.FirstPersonTransform
641 Записывает в Transforms.PrevTranslatedWorldToFirstPerson значение NaniteView.PrevFirstPersonTransform
643 Возвращает Transforms
```

<a id="sym-925704"></a>

## GetNaniteMaterialSceneData

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 67 · function

```
void GetNaniteMaterialSceneData(FVisibleCluster VisibleCluster,inout FPrimitiveSceneData PrimitiveData,inout FInstanceSceneData InstanceData)
```

AST с фрагментами · строки 67–85

```
69 Записывает в InstanceData значение GetInstanceSceneDataUnchecked(VisibleCluster)
70 Записывает в PrimitiveData значение GetPrimitiveData(InstanceData.PrimitiveId)
72 Ветка препроцессора — #if USE_SPLINEDEFORM
73   Объявляет — BRANCH if ((PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_SPLINE_MESH) != 0 && (InstanceData.Flags & INSTANCE_SCENE_DATA_FLAG_HAS_PAYLOAD_EXTENSION) != 0)
78   Объявляет — FSplineMeshShaderParams SplineMeshParams = SplineMeshLoadParamsFromInstancePayload(InstanceData);
79   Если (SplineMeshParams.StartScale.x < 0.0f != SplineMeshParams.StartScale.y < 0.0f)
81     Записывает в InstanceData.DeterminantSign значение -InstanceData.DeterminantSign
```

<a id="sym-925705"></a>

## GetVertexFactoryIntermediates

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 100 · function

```
FVertexFactoryIntermediates GetVertexFactoryIntermediates(FVertexFactoryInput Input)
```

AST · строки 100–104

```
102 Объявляет — FVertexFactoryIntermediates Intermediates = (FVertexFactoryIntermediates)0;
103 Возвращает Intermediates
```

<a id="sym-925706"></a>

## VertexFactoryGetTangentToLocal

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 106 · function

```
float3x3 VertexFactoryGetTangentToLocal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 106–109

```
108 Возвращает Intermediates.TangentToLocal
```

<a id="sym-925707"></a>

## GetMaterialVertexParameters

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 111 · function

```
FMaterialVertexParameters GetMaterialVertexParameters(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 WorldPosition,float3x3 TangentToLocal,bool bIsPreviousFrame=false)
```

AST · строки 111–116

```
113 Объявляет — FMaterialVertexParameters Result = MakeInitializedMaterialVertexParameters();
115 Возвращает Result
```

<a id="sym-925708"></a>

## GetLightMapCoordinates

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 122 · function

```
void GetLightMapCoordinates(FVertexFactoryInterpolantsVSToPS Interpolants,out float2 LightmapUV0,out float2 LightmapUV1,out uint LightmapDataIndex)
```

AST · строки 122–132

```
124 Записывает в LightmapUV0 значение Interpolants.LightMapCoordinate.xy * float2(1.0, 0.5)
125 Записывает в LightmapUV1 значение LightmapUV0 + float2(0.0, 0.5)
127 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
128   Записывает в LightmapDataIndex значение Interpolants.LightmapDataIndex
129   Ветка препроцессора — #else
130     Записывает в LightmapDataIndex значение 0
```

<a id="sym-925709"></a>

## GetLightMapCoordinates

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 134 · function

```
void GetLightMapCoordinates(FVertexFactoryInterpolantsVSToPS Interpolants,out FloatDeriv2 LightmapUV0,out FloatDeriv2 LightmapUV1,out uint LightmapDataIndex)
```

AST · строки 134–148

```
136 Записывает в LightmapUV0 значение ConstructFloatDeriv2( Interpolants.LightMapCoordinate.xy * float2(1.0, 0.5), Interpolants.LightMapCoordinateDDX.xy * float2(1.0, 0.5), Interpolants.LightMapCoordinateDDY.xy * float2(1.0, 0.5))
140 Записывает в LightmapUV1 значение LightmapUV0
141 Обновляет LightmapUV1.Value операцией += с float2(0.0, 0.5)
143 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
144   Записывает в LightmapDataIndex значение Interpolants.LightmapDataIndex
145   Ветка препроцессора — #else
146     Записывает в LightmapDataIndex значение 0
```

<a id="sym-925710"></a>

## GetShadowMapCoordinate

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 150 · function

```
void GetShadowMapCoordinate(FVertexFactoryInterpolantsVSToPS Interpolants,out float2 ShadowMapCoordinate,out uint LightmapDataIndex)
```

AST · строки 150–158

```
152 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
153   Записывает в LightmapDataIndex значение Interpolants.LightmapDataIndex
154   Ветка препроцессора — #else
155     Записывает в LightmapDataIndex значение 0
157 Записывает в ShadowMapCoordinate значение Interpolants.LightMapCoordinate.zw
```

<a id="sym-925711"></a>

## GetShadowMapCoordinate

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 160 · function

```
void GetShadowMapCoordinate(FVertexFactoryInterpolantsVSToPS Interpolants,out FloatDeriv2 ShadowMapCoordinate,out uint LightmapDataIndex)
```

AST · строки 160–170

```
162 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
163   Записывает в LightmapDataIndex значение Interpolants.LightmapDataIndex
164   Ветка препроцессора — #else
165     Записывает в LightmapDataIndex значение 0
167 Записывает в ShadowMapCoordinate значение ConstructFloatDeriv2( Interpolants.LightMapCoordinate.zw, Interpolants.LightMapCoordinateDDX.zw, Interpolants.LightMapCoordinateDDY.zw)
```

<a id="sym-925712"></a>

## SetLightMapCoordinate

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 172 · function

```
void SetLightMapCoordinate(inout FVertexFactoryInterpolantsVSToPS Interpolants,float2 InLightMapCoordinate,float2 InShadowMapCoordinate)
```

AST · строки 172–178

```
174 Записывает в Interpolants.LightMapCoordinate.xy значение InLightMapCoordinate
175 Записывает в Interpolants.LightMapCoordinate.zw значение InShadowMapCoordinate
176 Записывает в Interpolants.LightMapCoordinateDDX значение 0
177 Записывает в Interpolants.LightMapCoordinateDDY значение 0
```

<a id="sym-925713"></a>

## SetLightMapCoordinate

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 180 · function

```
void SetLightMapCoordinate(inout FVertexFactoryInterpolantsVSToPS Interpolants,TDual<float2> InLightMapCoordinate,TDual<float2> InShadowMapCoordinate)
```

AST · строки 180–185

```
182 Записывает в Interpolants.LightMapCoordinate значение float4(InLightMapCoordinate.Value, InShadowMapCoordinate.Value)
183 Записывает в Interpolants.LightMapCoordinateDDX значение float4(InLightMapCoordinate.Value_dx, InShadowMapCoordinate.Value_dy)
184 Записывает в Interpolants.LightMapCoordinateDDY значение float4(InLightMapCoordinate.Value_dy, InShadowMapCoordinate.Value_dy)
```

<a id="sym-925714"></a>

## SetLightMapDataIndex

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 187 · function

```
void SetLightMapDataIndex(inout FVertexFactoryInterpolantsVSToPS Interpolants,uint LightmapDataIndex)
```

AST · строки 187–192

```
189 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
190   Записывает в Interpolants.LightmapDataIndex значение LightmapDataIndex
```

<a id="sym-925715"></a>

## CalcVertexTangentToLocal

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 197 · function

```
half3x3 CalcVertexTangentToLocal(FPrimitiveSceneData PrimitiveData,FInstanceSceneData InstanceData,FNanitePostDeformVertex Vert)
```

AST с фрагментами · строки 197–212

```
199 Объявляет — half3x3 TangentToLocal;
201 Объявляет — BRANCH if(Vert.TangentBasis.TangentXAndSign.w != 0.0f)
204 Записывает в TangentToLocal значение NaniteTangentToLocal(Vert.TangentBasis.TangentXAndSign, Vert.TangentBasis.TangentZ)
206 Операция — else { TangentToLocal = GetTangentBasis(Vert.TangentBasis.TangentZ)
```

<a id="sym-925716"></a>

## SetVertexParameterInstanceData

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 214 · function

```
void SetVertexParameterInstanceData(inout FMaterialVertexParameters VertexParameters,FInstanceSceneData InstanceData,FPrimitiveSceneData PrimitiveData,bool bEvaluateWorldPositionOffset)
```

AST · строки 214–232

```
216 Записывает в VertexParameters.PrimitiveId значение InstanceData.PrimitiveId
217 Записывает в VertexParameters.InstanceLocalToWorld значение InstanceData.LocalToWorld
218 Записывает в VertexParameters.InstanceWorldToLocal значение InstanceData.WorldToLocal
219 Записывает в VertexParameters.PrevFrameLocalToWorld значение InstanceData.PrevLocalToWorld
220 Ветка препроцессора — #if USES_PER_INSTANCE_CUSTOM_DATA
221   Записывает в VertexParameters.CustomDataOffset значение InstanceData.CustomDataOffset
222   Записывает в VertexParameters.CustomDataCount значение InstanceData.CustomDataCount
224 Записывает в VertexParameters.PerInstanceRandom значение InstanceData.RandomID
226 Записывает в VertexParameters.SceneData.PrimitiveId значение InstanceData.PrimitiveId
227 Записывает в VertexParameters.SceneData.InstanceId значение InstanceData.RelativeId
228 Записывает в VertexParameters.SceneData.InstanceData значение InstanceData
229 Записывает в VertexParameters.SceneData.Primitive значение PrimitiveData
231 Записывает в VertexParameters.bEvaluateWorldPositionOffset значение bEvaluateWorldPositionOffset
```

<a id="sym-925717"></a>

## SetVertexParameterAttributeData

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 234 · function

```
void SetVertexParameterAttributeData(inout FMaterialVertexParameters VertexParameters,FNanitePostDeformVertex Vert,float4x4 LocalToTranslatedWorld,float3x3 LocalToWorldNoScale,bool bUsePrevPosition)
```

AST с фрагментами · строки 234–257

```
236 Объявляет — half3x3 TangentToLocal = CalcVertexTangentToLocal(VertexParameters.SceneData.Primitive, VertexParameters.SceneData.InstanceData, Vert);
237 Объявляет — float4x4 TranslatedWorldToPrimitive = DFFastToTranslatedWorld(VertexParameters.SceneData.Primitive.WorldToLocal, ResolvedView.PreViewTranslation);
239 Записывает в VertexParameters.PositionInstanceSpace значение bUsePrevPosition ? Vert.PrevPosition : Vert.Position
240 Записывает в VertexParameters.WorldPosition значение mul(float4(VertexParameters.PositionInstanceSpace, 1), LocalToTranslatedWorld).xyz
241 Записывает в VertexParameters.PositionPrimitiveSpace значение mul(float4(VertexParameters.WorldPosition, 1), TranslatedWorldToPrimitive).xyz
242 Записывает в VertexParameters.TangentToWorld значение mul(TangentToLocal, LocalToWorldNoScale)
243 Записывает в VertexParameters.VertexColor значение Vert.Color
244 Записывает в VertexParameters.PreSkinnedPosition значение Vert.PointLocal
245 Записывает в VertexParameters.PreSkinnedNormal значение Vert.PreSkinnedNormal
247 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX
248   Объявляет — UNROLL for (uint TexCoordIndex = 0;
249   Операция — TexCoordIndex < NUM_MATERIAL_TEXCOORDS_VERTEX
249   Фрагмент с неоднозначным синтаксисом — ++TexCoordIndex)
252   Записывает в VertexParameters.TexCoords[TexCoordIndex] значение Vert.TexCoords[min(TexCoordIndex, NANITE_MAX_UVS - 1)]
256 Записывает в VertexParameters.LWCData значение MakeMaterialLWCData(VertexParameters)
```

<a id="sym-925718"></a>

## WaveReadLaneAt

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 279 · function

```
FNaniteVertTransforms WaveReadLaneAt(FNaniteVertTransforms In,uint SrcIndex)
```

AST · строки 279–294

```
281 Объявляет — FNaniteVertTransforms Result;
283 Записывает в Result.LocalToTranslatedWorld значение WaveReadLaneAtMatrix(In.LocalToTranslatedWorld, SrcIndex)
284 Записывает в Result.PrevLocalToTranslatedWorld значение WaveReadLaneAtMatrix(In.PrevLocalToTranslatedWorld, SrcIndex)
285 Записывает в Result.TranslatedWorldToClip значение WaveReadLaneAtMatrix(In.TranslatedWorldToClip, SrcIndex)
286 Записывает в Result.LocalToWorldNoScale значение WaveReadLaneAtMatrix(In.LocalToWorldNoScale, SrcIndex)
287 Записывает в Result.PrevLocalToWorldNoScale значение WaveReadLaneAtMatrix(In.PrevLocalToWorldNoScale, SrcIndex)
288 Записывает в Result.WorldToLocalVector значение WaveReadLaneAtMatrix(In.WorldToLocalVector, SrcIndex)
289 Записывает в Result.PrevWorldToLocalVector значение WaveReadLaneAtMatrix(In.PrevWorldToLocalVector, SrcIndex)
290 Записывает в Result.TranslatedWorldToFirstPerson значение WaveReadLaneAtMatrix(In.TranslatedWorldToFirstPerson, SrcIndex)
291 Записывает в Result.PrevTranslatedWorldToFirstPerson значение WaveReadLaneAtMatrix(In.PrevTranslatedWorldToFirstPerson, SrcIndex)
293 Возвращает Result
```

<a id="sym-925719"></a>

## GetNaniteClipPosition

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 296 · function

```
float4 GetNaniteClipPosition(in FNaniteView NaniteView,in FMaterialVertexParameters MaterialParameters,FPrimitiveSceneData PrimitiveData,FNaniteVertTransforms Transforms,FNanitePostDeformVertex Vertex,float3 PointWorld)
```

AST · строки 296–310

```
298 Ветка препроцессора — #if MATERIAL_CACHE
299   Объявляет — const uint TexCoordIndex = min(NANITE_MAX_UVS - 1, GetMaterialCacheUVCoordinateIndex(PrimitiveData));
300   Объявляет — const float2 MaterialCacheUV = Vertex.TexCoords[TexCoordIndex].xy;
302   Возвращает GetMaterialCacheUnwrapClipPosition( GetMaterialCacheTextureDescriptor(PrimitiveData), MaterialCacheUV, NaniteView.MaterialCacheUnwrapMinAndInvSize )
307   Ветка препроцессора — #else // MATERIAL_CACHE
308     Возвращает mul(float4(PointWorld, 1), Transforms.TranslatedWorldToClip)
```

<a id="sym-925720"></a>

## GetNaniteFirstPersonOffsets

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 320 · function

```
FNaniteFirstPersonOffsets GetNaniteFirstPersonOffsets(FNaniteVertTransforms Transforms,FMaterialVertexParameters VertexParameters,float3 WorldPositionOffset,FMaterialVertexParameters PrevVertexParameters,float3 PrevWorldPositionOffset)
```

AST · строки 320–337

```
322 Объявляет — FNaniteFirstPersonOffsets Result = (FNaniteFirstPersonOffsets)0;
324 Объявляет — const float3 TranslatedWorldPosition = VertexParameters.WorldPosition + WorldPositionOffset;
325 Объявляет — const float3 PrevTranslatedWorldPosition = PrevVertexParameters.WorldPosition + PrevWorldPositionOffset;
326 Объявляет — const float InterpolationAlpha = GetMaterialFirstPersonInterpolationAlpha(VertexParameters);
327 Объявляет — const float PrevInterpolationAlpha = GetMaterialPreviousFirstPersonInterpolationAlpha(PrevVertexParameters);
329 Записывает в Result.WorldOffset значение mul(TranslatedWorldPosition, Transforms.TranslatedWorldToFirstPerson) - TranslatedWorldPosition
330 Записывает в Result.PrevWorldOffset значение mul(PrevTranslatedWorldPosition, Transforms.PrevTranslatedWorldToFirstPerson) - PrevTranslatedWorldPosition
331 Обновляет Result.WorldOffset операцией *= с InterpolationAlpha
332 Обновляет Result.PrevWorldOffset операцией *= с PrevInterpolationAlpha
333 Записывает в Result.LocalOffset значение mul(Result.WorldOffset, Transforms.WorldToLocalVector)
334 Записывает в Result.PrevLocalOffset значение mul(Result.PrevWorldOffset, Transforms.PrevWorldToLocalVector)
336 Возвращает Result
```

<a id="sym-925721"></a>

## TransformNaniteVerts

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 340 · function

```
void TransformNaniteVerts(in FNaniteView NaniteView,FPrimitiveSceneData PrimitiveData,FInstanceSceneData InstanceData,FNaniteVertTransforms Transforms,bool bEvaluateWPO,FNanitePostDeformVertex InVerts[N],inout FNaniteTransformedVert OutVerts[N])
```

AST с фрагментами · строки 340–457

```
342 Объявляет — const bool bIsFirstPerson = IsFirstPerson_FromFlags(PrimitiveData.Flags);
344 Ветка препроцессора — #if USES_WORLD_POSITION_OFFSET
345   Ветка препроцессора — #if ALWAYS_EVALUATE_WORLD_POSITION_OFFSET
346     Записывает в bEvaluateWPO значение true
347     Ветка препроцессора — #else
348       Обновляет bEvaluateWPO операцией &= с (PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_EVALUATE_WORLD_POSITION_OFFSET) != 0u
350   Вложенное определение — BRANCH
404   Операция — else
407 Объявляет — UNROLL for (int i = 0;
408 Операция — i < N
408 Фрагмент с неоднозначным синтаксисом — ++i)
410 Объявляет — const float3 NormalWorld = mul(float4(InVerts[i].TangentBasis.TangentZ, 0), Transforms.LocalToTranslatedWorld).xyz;
412 Объявляет — FMaterialVertexParameters VertexParameters = MakeInitializedMaterialVertexParameters();
413 Вызывает SetVertexParameterInstanceData(VertexParameters, InstanceData, PrimitiveData, false /* WPO */)
414 Вызывает SetVertexParameterAttributeData(VertexParameters, InVerts[i], Transforms.LocalToTranslatedWorld, Transforms.LocalToWorldNoScale, false /*bUsePrevPosition*/)
415 Ветка препроцессора — #if ENABLE_NEW_HLSL_GENERATOR && ((NANITE_VERTEX_PROGRAMMABLE && SUPPORT_FIRST_PERSON_RENDERING) || NUM_TEX_COORD_INTERPOLATORS)
417   Вызывает EvaluateVertexMaterialAttributes(VertexParameters)
420 Записывает в OutVerts[i].VertIndex значение InVerts[i].VertIndex
421 Записывает в OutVerts[i].Color значение InVerts[i].Color
422 Записывает в OutVerts[i].NormalClip значение mul(float4(NormalWorld, 0), Transforms.TranslatedWorldToClip)
423 Записывает в OutVerts[i].TangentBasis значение InVerts[i].TangentBasis
424 Записывает в OutVerts[i].PointLocal значение InVerts[i].PointLocal
425 Записывает в OutVerts[i].PointPostDeform значение InVerts[i].Position
426 Записывает в OutVerts[i].PrevPointPostDeform значение InVerts[i].PrevPosition
427 Записывает в OutVerts[i].PointWorld значение VertexParameters.WorldPosition
428 Записывает в OutVerts[i].PointWorld_NoOffset значение VertexParameters.WorldPosition
430 Ветка препроцессора — #if SUPPORT_FIRST_PERSON_RENDERING
431   Вложенное определение — BRANCH
449 Записывает в OutVerts[i].PointClip значение GetNaniteClipPosition(NaniteView, VertexParameters, PrimitiveData, Transforms, InVerts[i], OutVerts[i].PointWorld)
451 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
452   Вызывает GetMaterialCustomizedUVs(VertexParameters, OutVerts[i].CustomizedUVs)
453   Вызывает GetCustomInterpolators(VertexParameters, OutVerts[i].CustomizedUVs)
```

<a id="sym-925722"></a>

## FetchTransformedNaniteVerts

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 460 · function

```
void FetchTransformedNaniteVerts(FNaniteView NaniteView,FPrimitiveSceneData PrimitiveData,FInstanceSceneData InstanceData,FInstanceViewData InstanceViewData,FNaniteVertTransforms Transforms,FCluster Cluster,FVisibleCluster VisibleCluster,uint3 VertIndexes,FReconstructedVoxelData VoxelData,bool bEvaluateWPO,inout FNaniteTransformedVert OutVerts[N])
```

AST с фрагментами · строки 460–500

```
474 Объявляет — FNaniteLocalVertex LocalVerts[N];
475 Вызывает FetchLocalNaniteVerts<N>(PrimitiveData, InstanceData, InstanceViewData, Cluster, VisibleCluster, VertIndexes, NANITE_NUM_TEXCOORDS_TO_DECODE, LocalVerts)
477 Объявляет — FNanitePostDeformVertex DeformedVerts[N];
479 Объявляет — BRANCH if (Cluster.bVoxel)
482 Объявляет — UNROLL for(uint i = 0;
483 Операция — i < N
483 Фрагмент с неоднозначным синтаксисом — i++)
485 Записывает в DeformedVerts[i] значение DeformLocalNaniteVoxelVertex(VoxelData, LocalVerts[i])
488 Фрагмент с неоднозначным синтаксисом — else { // * Triangles: N == 3 // * Curves : N == 2 UNROLL for(uint i = 0; i < N; i++) { DeformedVerts[i] = DeformLocalNaniteVertex(PrimitiveData, InstanceData, InstanceViewData, Cluster, LocalVerts[i]); } } TransformNaniteVerts<N>(NaniteView, PrimitiveData, InstanceData, Transforms, bEvaluateWPO, DeformedVerts, OutVerts)
499 Операция — ;
```

<a id="sym-925723"></a>

## TransformNaniteVertex

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 502 · function

```
FNaniteTransformedVert TransformNaniteVertex(FPrimitiveSceneData PrimitiveData,FInstanceSceneData InstanceData,FNaniteVertTransforms Transforms,FNanitePostDeformVertex InVert,bool bEvaluateWPO)
```

AST с фрагментами · строки 502–610

```
504 Объявляет — FNaniteTransformedVert Vert = (FNaniteTransformedVert)0;
506 Записывает в Vert.VertIndex значение InVert.VertIndex
507 Записывает в Vert.CurveRadius значение InVert.CurveRadius
508 Записывает в Vert.Color значение InVert.Color
509 Записывает в Vert.TangentBasis значение InVert.TangentBasis
510 Записывает в Vert.PointLocal значение InVert.PointLocal
512 Объявляет — const float3 NormalWorld = mul(float4(InVert.TangentBasis.TangentZ, 0), Transforms.LocalToTranslatedWorld).xyz;
513 Записывает в Vert.NormalClip значение mul(float4(NormalWorld, 0), Transforms.TranslatedWorldToClip)
515 Объявляет — const bool bIsFirstPerson = IsFirstPerson_FromFlags(PrimitiveData.Flags);
517 Ветка препроцессора — #if USES_WORLD_POSITION_OFFSET
518   Ветка препроцессора — #if ALWAYS_EVALUATE_WORLD_POSITION_OFFSET
519     Записывает в bEvaluateWPO значение true
520     Ветка препроцессора — #else
521       Обновляет bEvaluateWPO операцией &= с (PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_EVALUATE_WORLD_POSITION_OFFSET) != 0u
523   Вложенное определение — BRANCH
566   Операция — else
569 Объявляет — FMaterialVertexParameters VertexParameters = MakeInitializedMaterialVertexParameters();
570 Вызывает SetVertexParameterInstanceData(VertexParameters, InstanceData, PrimitiveData, false /* WPO */)
571 Вызывает SetVertexParameterAttributeData(VertexParameters, InVert, Transforms.LocalToTranslatedWorld, Transforms.LocalToWorldNoScale, false /*bUsePrevPosition*/)
573 Ветка препроцессора — #if ENABLE_NEW_HLSL_GENERATOR && ((NANITE_VERTEX_PROGRAMMABLE && SUPPORT_FIRST_PERSON_RENDERING) || NUM_TEX_COORD_INTERPOLATORS)
574   Вызывает EvaluateVertexMaterialAttributes(VertexParameters)
577 Записывает в Vert.PointPostDeform значение InVert.Position
578 Записывает в Vert.PrevPointPostDeform значение InVert.PrevPosition
579 Записывает в Vert.PointWorld значение VertexParameters.WorldPosition
580 Записывает в Vert.PointWorld_NoOffset значение VertexParameters.WorldPosition
582 Ветка препроцессора — #if SUPPORT_FIRST_PERSON_RENDERING
583   Вложенное определение — BRANCH
601 Записывает в Vert.PointClip значение mul(float4(Vert.PointWorld, 1), Transforms.TranslatedWorldToClip)
603 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
604   Вызывает GetMaterialCustomizedUVs(VertexParameters, Vert.CustomizedUVs)
605   Вызывает GetCustomInterpolators(VertexParameters, Vert.CustomizedUVs)
609 Возвращает Vert
```

<a id="sym-925724"></a>

## FetchTransformedNaniteVertex

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 612 · function

```
FNaniteTransformedVert FetchTransformedNaniteVertex(FPrimitiveSceneData PrimitiveData,FInstanceSceneData InstanceData,FInstanceViewData InstanceViewData,FNaniteVertTransforms Transforms,FCluster Cluster,FVisibleCluster VisibleCluster,uint VertIndex,bool bEvaluateWPO)
```

AST · строки 612–624

```
622 Объявляет — FNanitePostDeformVertex Vert = FetchAndDeformLocalNaniteVertex(PrimitiveData, InstanceData, InstanceViewData, Cluster, VisibleCluster, VertIndex, NANITE_NUM_TEXCOORDS_TO_DECODE);
623 Возвращает TransformNaniteVertex(PrimitiveData, InstanceData, Transforms, Vert, bEvaluateWPO)
```

<a id="sym-925725"></a>

## WaveReadLaneAt

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 627 · function

```
FNaniteTransformedVert WaveReadLaneAt(FNaniteTransformedVert Vert,uint SrcIndex)
```

AST с фрагментами · строки 627–650

```
629 Объявляет — FNaniteTransformedVert Result;
631 Записывает в Result.VertIndex значение WaveReadLaneAt( Vert.VertIndex, SrcIndex )
632 Записывает в Result.PointLocal значение WaveReadLaneAt( Vert.PointLocal, SrcIndex )
633 Записывает в Result.PointPostDeform значение WaveReadLaneAt( Vert.PointPostDeform, SrcIndex )
634 Записывает в Result.PrevPointPostDeform значение WaveReadLaneAt( Vert.PrevPointPostDeform, SrcIndex )
635 Записывает в Result.PointWorld значение WaveReadLaneAt( Vert.PointWorld, SrcIndex )
636 Записывает в Result.PointWorld_NoOffset значение WaveReadLaneAt( Vert.PointWorld_NoOffset, SrcIndex )
637 Записывает в Result.PointClip значение WaveReadLaneAt( Vert.PointClip, SrcIndex )
638 Записывает в Result.TangentBasis значение WaveReadLaneAt( Vert.TangentBasis, SrcIndex )
639 Записывает в Result.NormalClip значение WaveReadLaneAt( Vert.NormalClip, SrcIndex )
640 Записывает в Result.Color значение WaveReadLaneAt( Vert.Color, SrcIndex )
641 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
642   Объявляет — UNROLL for (uint i = 0;
643   Операция — i < NUM_TEX_COORD_INTERPOLATORS
643   Фрагмент с неоднозначным синтаксисом — ++i)
645   Записывает в Result.CustomizedUVs[i] значение WaveReadLaneAt(Vert.CustomizedUVs[i], SrcIndex)
649 Возвращает Result
```

<a id="sym-925726"></a>

## GetPixelAttributes

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 674 · function

```
FNanitePixelAttributes GetPixelAttributes(FInstanceSceneData InstanceData,FCluster Cluster,FNaniteVertTransforms Transforms,FNaniteTransformedVert Verts[1],FBarycentrics Barycentrics)
```

AST с фрагментами · строки 674–709

```
682 Объявляет — FNanitePixelAttributes PixelAttributes = (FNanitePixelAttributes)0;
685 Записывает в PixelAttributes.Color.Value значение Verts[0].Color
687 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS > 0
688   Объявляет — UNROLL for (uint TexCoordIndex = 0;
689   Операция — TexCoordIndex < NUM_TEX_COORD_INTERPOLATORS
689   Фрагмент с неоднозначным синтаксисом — ++TexCoordIndex)
691   Записывает в PixelAttributes.TexCoords[TexCoordIndex].Value значение Verts[0].CustomizedUVs[TexCoordIndex]
694 Записывает в PixelAttributes.PointWorld.Value значение Verts[0].PointWorld
695 Записывает в PixelAttributes.PointWorld_NoOffset.Value значение Verts[0].PointWorld_NoOffset
696 Записывает в PixelAttributes.PrevPointPostDeform.Value значение Verts[0].PrevPointPostDeform
697 Записывает в PixelAttributes.PointClip.Value значение Verts[0].PointClip
699 Записывает в PixelAttributes.TangentZ.Value значение Verts[0].TangentBasis.TangentZ
701 Объявляет — const float4 TangentXAndSign = Verts[0].TangentBasis.TangentXAndSign;
703 Объявляет — float3x3 TangentToLocal = NaniteTangentToLocal( TangentXAndSign, PixelAttributes.TangentZ.Value );
704 Записывает в PixelAttributes.UnMirrored значение TangentXAndSign.w
706 Записывает в PixelAttributes.TangentToWorld значение mul( TangentToLocal, Transforms.LocalToWorldNoScale )
708 Возвращает PixelAttributes
```

<a id="sym-925727"></a>

## GetPixelAttributes

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 712 · function

```
FNanitePixelAttributes GetPixelAttributes(FInstanceSceneData InstanceData,FCluster Cluster,FNaniteVertTransforms Transforms,FNaniteTransformedVert Verts[3],FBarycentrics Barycentrics)
```

AST с фрагментами · строки 712–753

```
720 Объявляет — FNanitePixelAttributes PixelAttributes = (FNanitePixelAttributes)0;
723 Если (Cluster.ColorMode == NANITE_VERTEX_COLOR_MODE_VARIABLE)
725   Записывает в PixelAttributes.Color значение Lerp( Verts[0].Color, Verts[1].Color, Verts[2].Color, Barycentrics )
727 Иначе
729   Записывает в PixelAttributes.Color.Value значение Verts[0].Color
732 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS > 0
733   Объявляет — UNROLL for (uint TexCoordIndex = 0;
734   Операция — TexCoordIndex < NUM_TEX_COORD_INTERPOLATORS
734   Фрагмент с неоднозначным синтаксисом — ++TexCoordIndex)
736   Записывает в PixelAttributes.TexCoords[TexCoordIndex] значение Lerp( Verts[0].CustomizedUVs[TexCoordIndex], Verts[1].CustomizedUVs[TexCoordIndex], Verts[2].CustomizedUVs[TexCoordIndex], Barycentrics )
739 Записывает в PixelAttributes.PointWorld значение Lerp( Verts[0].PointWorld, Verts[1].PointWorld, Verts[2].PointWorld, Barycentrics )
740 Записывает в PixelAttributes.PointWorld_NoOffset значение Lerp( Verts[0].PointWorld_NoOffset, Verts[1].PointWorld_NoOffset, Verts[2].PointWorld_NoOffset, Barycentrics )
741 Записывает в PixelAttributes.PrevPointPostDeform значение Lerp( Verts[0].PrevPointPostDeform, Verts[1].PrevPointPostDeform, Verts[2].PrevPointPostDeform, Barycentrics )
742 Записывает в PixelAttributes.PointClip значение Lerp( Verts[0].PointClip, Verts[1].PointClip, Verts[2].PointClip, Barycentrics )
743 Записывает в PixelAttributes.TangentZ значение Lerp( Verts[0].TangentBasis.TangentZ, Verts[1].TangentBasis.TangentZ, Verts[2].TangentBasis.TangentZ, Barycentrics )
745 Объявляет — const float4 TangentXAndSign = Lerp( Verts[0].TangentBasis.TangentXAndSign, Verts[1].TangentBasis.TangentXAndSign, Verts[2].TangentBasis.TangentXAndSign, Barycentrics ).Value;
747 Объявляет — float3x3 TangentToLocal = NaniteTangentToLocal( TangentXAndSign, PixelAttributes.TangentZ.Value );
748 Записывает в PixelAttributes.UnMirrored значение TangentXAndSign.w
750 Записывает в PixelAttributes.TangentToWorld значение mul( TangentToLocal, Transforms.LocalToWorldNoScale )
752 Возвращает PixelAttributes
```

<a id="sym-925728"></a>

## GetPixelAttributes

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 757 · function

```
FNanitePixelAttributes GetPixelAttributes(FInstanceSceneData InstanceData,FCluster Cluster,FNaniteVertTransforms Transforms,FNaniteTransformedVert Verts[2],FBarycentrics Barycentrics)
```

AST · строки 757–769

```
764 Объявляет — FNaniteTransformedVert Verts01Dummy2[3];
765 Записывает в Verts01Dummy2[0] значение Verts[0]
766 Записывает в Verts01Dummy2[1] значение Verts[1]
767 Записывает в Verts01Dummy2[2] значение (FNaniteTransformedVert)0
768 Возвращает GetPixelAttributes(InstanceData, Cluster, Transforms, Verts01Dummy2, Barycentrics)
```

<a id="sym-925729"></a>

## GetNaniteVoxelTwoSidedSign

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 771 · function

```
float GetNaniteVoxelTwoSidedSign(FInstanceSceneData InstanceData,FNaniteView NaniteView,FNaniteTransformedVert Vert)
```

AST · строки 771–780

```
775 Объявляет — const float3 WorldNormal = mul(Vert.TangentBasis.TangentZ, DFToFloat3x3(InstanceData.LocalToWorld));
776 Объявляет — float Dot = dot(WorldNormal, NaniteView.ViewForward);
779 Возвращает 1.0f
```

<a id="sym-925730"></a>

## GetNaniteCurveTwoSidedSign

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 782 · function

```
float GetNaniteCurveTwoSidedSign(FInstanceSceneData InstanceData,FNaniteView NaniteView,FNaniteTransformedVert Vert0,FNaniteTransformedVert Vert1)
```

AST · строки 782–785

```
784 Возвращает 1.0f
```

<a id="sym-925731"></a>

## GetNaniteTwoSidedSign

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 787 · function

```
float GetNaniteTwoSidedSign(FInstanceSceneData InstanceData,FNaniteView NaniteView,FCluster Cluster,FBarycentrics Barycentrics,FNaniteTransformedVert Verts[1])
```

Возвращает результат GetNaniteVoxelTwoSidedSign с аргументами InstanceData, NaniteView, Verts[0]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 787–791

```
790 Возвращает GetNaniteVoxelTwoSidedSign(InstanceData, NaniteView, Verts[0])
```

<a id="sym-925732"></a>

## GetNaniteTwoSidedSign

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 793 · function

```
float GetNaniteTwoSidedSign(FInstanceSceneData InstanceData,FNaniteView NaniteView,FCluster Cluster,FBarycentrics Barycentrics,FNaniteTransformedVert Verts[2])
```

Возвращает результат GetNaniteCurveTwoSidedSign с аргументами InstanceData, NaniteView, Verts[0], Verts[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 793–797

```
796 Возвращает GetNaniteCurveTwoSidedSign(InstanceData, NaniteView, Verts[0], Verts[1])
```

<a id="sym-925733"></a>

## GetNaniteTwoSidedSign

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 799 · function

```
float GetNaniteTwoSidedSign(FInstanceSceneData InstanceData,FNaniteView NaniteView,FCluster Cluster,FBarycentrics Barycentrics,FNaniteTransformedVert Verts[3])
```

AST · строки 799–819

```
801 Если (Cluster.bCurve)
803   Возвращает GetNaniteCurveTwoSidedSign(InstanceData, NaniteView, Verts[0], Verts[1])
805 Иначе
805   Если (Cluster.bVoxel)
807     Возвращает GetNaniteVoxelTwoSidedSign(InstanceData, NaniteView, Verts[0])
809   Иначе
812     Ветка препроцессора — #if USES_DISPLACEMENT
813       Объявляет — const float SignTest = dot(cross(Verts[1].PointClip.xyw - Verts[0].PointClip.xyw, Verts[2].PointClip.xyw - Verts[0].PointClip.xyw), Verts[0].PointClip.xyw);
814       Ветка препроцессора — #else
815         Объявляет — const float SignTest = Barycentrics.Value_dx.y * Barycentrics.Value_dy.x - Barycentrics.Value_dx.x * Barycentrics.Value_dy.y;
817     Возвращает SignTest < 0.0f ? -1.0f : 1.0f
```

<a id="sym-925734"></a>

## FetchNaniteMaterialPixelParameters

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 822 · function

```
FMaterialPixelParameters FetchNaniteMaterialPixelParameters(FPrimitiveSceneData PrimitiveData,FInstanceSceneData InstanceData,FInstanceDynamicData InstanceDynamicData,FNaniteVertTransforms Transforms,FNaniteView NaniteView,FNaniteTransformedVert Verts[N],FCluster Cluster,FBarycentrics Barycentrics,inout FVertexFactoryInterpolantsVSToPS Interpolants,inout float4 SvPosition)
```

AST с фрагментами · строки 822–1015

```
834 Объявляет — FMaterialPixelParameters Result = MakeInitializedMaterialPixelParameters();
836 Записывает в Result.TwoSidedSign значение GetNaniteTwoSidedSign(InstanceData, NaniteView, Cluster, Barycentrics, Verts)
838 Объявляет — FNanitePixelAttributes PixelAttributes = GetPixelAttributes(InstanceData, Cluster, Transforms, Verts, Barycentrics);
840 Ветка препроцессора — #if INTERPOLATE_VERTEX_COLOR
841   Записывает в Result.VertexColor значение PixelAttributes.Color.Value
842   Записывает в Result.VertexColor_DDX значение PixelAttributes.Color.Value_dx
843   Записывает в Result.VertexColor_DDY значение PixelAttributes.Color.Value_dy
844   Ветка препроцессора — #else
846     Записывает в Result.VertexColor значение float4(1, 1, 1, 1)
847     Записывает в Result.VertexColor_DDX значение 0.0f
848     Записывает в Result.VertexColor_DDY значение 0.0f
851 Записывает в Result.TangentToWorld значение PixelAttributes.TangentToWorld
852 Записывает в Result.UnMirrored значение PixelAttributes.UnMirrored
854 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS > 0
855   Объявляет — UNROLL for (uint TexCoordIndex = 0;
856   Операция — TexCoordIndex < NUM_TEX_COORD_INTERPOLATORS
856   Фрагмент с неоднозначным синтаксисом — TexCoordIndex++)
858   Объявляет — TDual< float2 > TexCoord = PixelAttributes.TexCoords[TexCoordIndex];
860   Записывает в Result.TexCoords[TexCoordIndex] значение TexCoord.Value
861   Записывает в Result.TexCoords_DDX[TexCoordIndex] значение TexCoord.Value_dx
862   Записывает в Result.TexCoords_DDY[TexCoordIndex] значение TexCoord.Value_dy
866 Объявляет — TDual<float3> PointWorld = PixelAttributes.PointWorld;
868 Записывает в Result.WorldPosition_CamRelative значение PointWorld.Value
869 Записывает в Result.WorldPosition_DDX значение PointWorld.Value_dx
870 Записывает в Result.WorldPosition_DDY значение PointWorld.Value_dy
872 Ветка препроцессора — #if !MATERIAL_CACHE
875   Объявляет — const float4 PixelTranslatedWorld = mul( float4( SvPosition.xyz, 1.0f ), NaniteView.SVPositionToTranslatedWorld );
876   Записывает в Result.WorldPosition_CamRelative значение PixelTranslatedWorld.xyz / PixelTranslatedWorld.w
879 Записывает в Result.WorldGeoNormal_DDX значение mul(PixelAttributes.TangentZ.Value_dx, Transforms.LocalToWorldNoScale)
880 Записывает в Result.WorldGeoNormal_DDY значение mul(PixelAttributes.TangentZ.Value_dy, Transforms.LocalToWorldNoScale)
882 Записывает в Result.WorldPosition_NoOffsets_CamRelative значение PixelAttributes.PointWorld_NoOffset.Value
884 Объявляет — float3 PrevPointPostDeform = PixelAttributes.PrevPointPostDeform.Value;
886 Объявляет — float3 PrevPointWorld = mul(float4(PrevPointPostDeform.xyz, 1), InstanceDynamicData.PrevLocalToTranslatedWorld).xyz;
887 Ветка препроцессора — #if USES_DISPLACEMENT && !MATERIAL_CACHE
890   Объявляет — const float3 Displacement = PixelTranslatedWorld.xyz / PixelTranslatedWorld.w - PointWorld.Value;
891   Обновляет PrevPointWorld операцией += с Displacement
895 Записывает в Result.PrevScreenPosition значение mul(float4(PrevPointWorld, 1), NaniteView.PrevTranslatedWorldToClip)
896 Записывает в Result.NormalDistribution значение PixelAttributes.TangentToWorld[2]
898 Если ( Cluster.bVoxel )
900   Объявляет — const float3 V = -normalize( Result.WorldPosition_CamRelative );
902   Если ( NANITE_USE_ANALYTIC_SGGX )
904     Объявляет — half NoV = dot( Result.NormalDistribution, V );
905     Обновляет Result.NormalDistribution операцией *= с ( NoV >= 0 ? 1 : -1 ) * ( 1 - 2 * PixelAttributes.Color.Value.a )
908   Объявляет — float3 Alpha = 1;
909   Если ( PixelAttributes.Color.Value.a > 0.5 )
910     Записывает в Alpha.z значение 2 - 2 * PixelAttributes.Color.Value.a
911   Иначе
912     Записывает в Alpha.xy значение 2 * PixelAttributes.Color.Value.a
914   Объявляет — const float2 Noise = Rand3DPCG16( int3( SvPosition.xy, View.StateFrameIndex ) ).xy / 65535.0;
916   Объявляет — float3 TangentV = mul( PixelAttributes.TangentToWorld, V );
917   Объявляет — float3 TangentN = SGGX_DvisSample( Noise, Alpha, TangentV ).xyz;
918   Объявляет — float3 WorldNormal = mul( TangentN, PixelAttributes.TangentToWorld );
920   Записывает в Result.TangentToWorld значение GetTangentBasis( WorldNormal )
925 Объявляет — TDual< float4 > PointClip = PixelAttributes.PointClip;
926 Записывает в SvPosition.w значение PointClip.Value.w
928 Объявляет — float2 Z_DDX_DDY = float2( PointClip.Value_dx.z, PointClip.Value_dy.z );
929 Объявляет — float2 W_DDX_DDY = float2( PointClip.Value_dx.w, PointClip.Value_dy.w );
933 Объявляет — float2 PPZ_DDX_DDY = (Z_DDX_DDY * PointClip.Value.w - PointClip.Value.z * W_DDX_DDY) / (PointClip.Value.w * PointClip.Value.w);
934 Вызывает SvPositionToResolvedScreenPositionDeriv(SvPosition, PPZ_DDX_DDY, W_DDX_DDY, Result.ScreenPosition, Result.ScreenPosition_DDX, Result.ScreenPosition_DDY)
937 Ветка препроцессора — #if USE_PARTICLE_SUBUVS && NUM_TEX_COORD_INTERPOLATORS > 0
939   Записывает в Result.Particle.SubUVCoords[0] значение Result.TexCoords[0]
940   Записывает в Result.Particle.SubUVCoords[1] значение Result.TexCoords[0]
943 Записывает в Result.PerInstanceRandom значение InstanceData.RandomID
945 Ветка препроцессора — #if NEEDS_LIGHTMAP_COORDINATE
946   Объявляет — const uint LightMapDataIndex = PrimitiveData.LightmapDataIndex;
947   Объявляет — const uint LightMapUVIndex = PrimitiveData.LightmapUVIndex;
949   Объявляет — TDual< float2 > LightMapCoordinateInput;
950   Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS > 0
951     Если (LightMapUVIndex < NUM_TEX_COORD_INTERPOLATORS)
953       Записывает в LightMapCoordinateInput значение PixelAttributes.TexCoords[LightMapUVIndex]
955     Фрагмент с неоднозначным синтаксисом — else
959   Записывает в LightMapCoordinateInput значение GetTexCoord(Cluster, uint3(Verts[0].VertIndex, Verts[1].VertIndex, Verts[2].VertIndex), Barycentrics, LightMapUVIndex)
962   Объявляет — const bool bHasPerInstanceCoordinateScaleBias = (InstanceData.Flags & INSTANCE_SCENE_DATA_FLAG_HAS_LIGHTSHADOW_UV_BIAS);
964   Объявляет — const float4 LightMapCoordinateScaleBias = GetLightmapData(LightMapDataIndex).LightMapCoordinateScaleBias;
965   Объявляет — const float2 InstanceLightMapScaleBias = CondMask(bHasPerInstanceCoordinateScaleBias, InstanceData.LightMapAndShadowMapUVBias.xy, LightMapCoordinateScaleBias.zw);
968   Объявляет — TDual< float2 > LightMapCoordinate = LightMapCoordinateInput;
969   Обновляет LightMapCoordinate.Value операцией *= с LightMapCoordinateScaleBias.xy
970   Обновляет LightMapCoordinate.Value_dx операцией *= с LightMapCoordinateScaleBias.xy
971   Обновляет LightMapCoordinate.Value_dy операцией *= с LightMapCoordinateScaleBias.xy
972   Обновляет LightMapCoordinate.Value операцией += с InstanceLightMapScaleBias
974   Объявляет — TDual< float2 > ShadowMapCoordinate = (TDual< float2 >)0;
975   Ветка препроцессора — #if STATICLIGHTING_TEXTUREMASK
976     Объявляет — const float4 ShadowMapCoordinateScaleBias = GetLightmapData(LightMapDataIndex).ShadowMapCoordinateScaleBias;
977     Объявляет — const float2 InstanceShadowMapScaleBias = CondMask(bHasPerInstanceCoordinateScaleBias, InstanceData.LightMapAndShadowMapUVBias.zw, ShadowMapCoordinateScaleBias.zw);
980     Записывает в ShadowMapCoordinate значение LightMapCoordinateInput
981     Обновляет ShadowMapCoordinate.Value операцией *= с ShadowMapCoordinateScaleBias.xy
982     Обновляет ShadowMapCoordinate.Value_dx операцией *= с ShadowMapCoordinateScaleBias.xy
983     Обновляет ShadowMapCoordinate.Value_dy операцией *= с ShadowMapCoordinateScaleBias.xy
984     Обновляет ShadowMapCoordinate.Value операцией += с InstanceShadowMapScaleBias
987   Ветка препроцессора — #if LIGHTMAP_UV_ACCESS
989     Записывает в Result.LightmapUVs значение LightMapCoordinateInput.Value
990     Записывает в Result.LightmapUVs_DDX значение LightMapCoordinateInput.Value_dx
991     Записывает в Result.LightmapUVs_DDY значение LightMapCoordinateInput.Value_dy
994   Вызывает SetLightMapCoordinate(Interpolants, LightMapCoordinate, ShadowMapCoordinate)
995   Вызывает SetLightMapDataIndex(Interpolants, LightMapDataIndex)
999 Ветка препроцессора — #if USES_PER_INSTANCE_CUSTOM_DATA
1000   Записывает в Result.CustomDataOffset значение InstanceData.CustomDataOffset
1001   Записывает в Result.CustomDataCount значение InstanceData.CustomDataCount
1004 Ветка препроцессора — #if HAS_INSTANCE_LOCAL_TO_WORLD_PS
1005   Записывает в Result.InstanceLocalToWorld значение InstanceData.LocalToWorld
1007 Ветка препроцессора — #if HAS_INSTANCE_WORLD_TO_LOCAL_PS
1008   Записывает в Result.InstanceWorldToLocal значение InstanceData.WorldToLocal
1011 Записывает в Result.PrimitiveId значение InstanceData.PrimitiveId
1012 Записывает в Result.InstanceId значение InstanceData.RelativeId
1014 Возвращает Result
```

<a id="sym-925735"></a>

## CalculateBarycentrics

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 1017 · function

```
FBarycentrics CalculateBarycentrics(FNaniteView NaniteView,FInstanceSceneData InstanceData,FCluster Cluster,FNaniteTransformedVert Verts[1],float4 SvPosition)
```

AST · строки 1017–1029

```
1024 Объявляет — FBarycentrics Barycentrics;
1025 Записывает в Barycentrics.Value значение float3(1, 0, 0)
1026 Записывает в Barycentrics.Value_dx значение 0.0f
1027 Записывает в Barycentrics.Value_dy значение 0.0f
1028 Возвращает Barycentrics
```

<a id="sym-925736"></a>

## CalculateBarycentrics

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 1031 · function

```
FBarycentrics CalculateBarycentrics(FNaniteView NaniteView,FInstanceSceneData InstanceData,FCluster Cluster,FNaniteTransformedVert Verts[2],float4 SvPosition)
```

AST · строки 1031–1041

```
1039 Объявляет — const float2 PixelClip = (SvPosition.xy - NaniteView.ViewRect.xy) * NaniteView.ViewSizeAndInvSize.zw * float2(2, -2) + float2(-1, 1);
1040 Возвращает CalculateSegmentBarycentrics(PixelClip, Verts[0].PointClip, Verts[1].PointClip, NaniteView.ViewSizeAndInvSize.zw)
```

<a id="sym-925737"></a>

## CalculateBarycentrics

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 1043 · function

```
FBarycentrics CalculateBarycentrics(FNaniteView NaniteView,FInstanceSceneData InstanceData,FCluster Cluster,FNaniteTransformedVert Verts[3],float4 SvPosition)
```

AST · строки 1043–1098

```
1050 Объявляет — FBarycentrics Barycentrics;
1052 Если (Cluster.bCurve)
1055   Объявляет — const float2 PixelClip = (SvPosition.xy - NaniteView.ViewRect.xy) * NaniteView.ViewSizeAndInvSize.zw * float2(2, -2) + float2(-1, 1);
1056   Возвращает CalculateSegmentBarycentrics(PixelClip, Verts[0].PointClip, Verts[1].PointClip, NaniteView.ViewSizeAndInvSize.zw)
1058 Иначе
1058   Если (!Cluster.bVoxel)
1061     Объявляет — const float2 PixelClip = (SvPosition.xy - NaniteView.ViewRect.xy) * NaniteView.ViewSizeAndInvSize.zw * float2(2, -2) + float2(-1, 1);
1063     Ветка препроцессора — #if USES_DISPLACEMENT && !MATERIAL_CACHE
1064       Объявляет — float4x4 TranslatedWorldToLocal = DFFastToTranslatedWorld(InstanceData.WorldToLocal, NaniteView.PreViewTranslation);
1065       Объявляет — float3 CameraLocal = TranslatedWorldToLocal[3].xyz;
1067       Объявляет — float4 PixelTranslatedWorld = mul(float4(SvPosition.xyz, 1.0f), NaniteView.SVPositionToTranslatedWorld);
1068       Объявляет — float4 PixelTranslatedWorld_dx = mul(float4(1, 0, 0, 0), NaniteView.SVPositionToTranslatedWorld);
1069       Объявляет — float4 PixelTranslatedWorld_dy = mul(float4(0, 1, 0, 0), NaniteView.SVPositionToTranslatedWorld);
1071       Объявляет — float4 PixelLocal = mul(PixelTranslatedWorld, TranslatedWorldToLocal);
1072       Объявляет — float4 PixelLocal_dx = mul(PixelTranslatedWorld_dx, TranslatedWorldToLocal);
1073       Объявляет — float4 PixelLocal_dy = mul(PixelTranslatedWorld_dy, TranslatedWorldToLocal);
1075       Записывает в Barycentrics значение CalculateTriangleBarycentrics( CameraLocal, PixelLocal.xyz / PixelLocal.w, (PixelLocal.xyz + PixelLocal_dx.xyz) / PixelLocal.w, (PixelLocal.xyz + PixelLocal_dy.xyz) / PixelLocal.w, Verts[0].PointPostDeform, Verts[1].PointPostDeform, Verts[2].PointPostDeform, Verts[0].TangentBasis.TangentZ, Verts[1].TangentBasis.TangentZ, Verts[2].TangentBasis.TangentZ)
1086       Ветка препроцессора — #else
1087         Записывает в Barycentrics значение CalculateTriangleBarycentrics(PixelClip, Verts[0].PointClip, Verts[1].PointClip, Verts[2].PointClip, NaniteView.ViewSizeAndInvSize.zw)
1089     Возвращает Barycentrics
1091   Иначе
1093     Записывает в Barycentrics.Value значение float3(1,0,0)
1094     Записывает в Barycentrics.Value_dx значение 0.0f
1095     Записывает в Barycentrics.Value_dy значение 0.0f
1096     Возвращает Barycentrics
```

<a id="sym-925738"></a>

## FetchNaniteMaterialPixelParameters_Inner

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 1102 · function

```
FMaterialPixelParameters FetchNaniteMaterialPixelParameters_Inner(FNaniteView NaniteView,FCluster Cluster,FVisibleCluster VisibleCluster,FBarycentrics Barycentrics,uint TriIndex,bool bCalcBarycentrics,uint3 TriIndices,bool bCalcTriIndices,inout FVertexFactoryInterpolantsVSToPS Interpolants,float4 SvPosition)
```

AST с фрагментами · строки 1102–1184

```
1114 Объявляет — FPrimitiveSceneData PrimitiveData;
1115 Объявляет — FInstanceSceneData InstanceData;
1116 Вызывает GetNaniteMaterialSceneData(VisibleCluster, PrimitiveData, InstanceData)
1118 Объявляет — const FInstanceViewData InstanceViewData = GetInstanceViewData(InstanceData.InstanceId, NaniteView.SceneRendererPrimaryViewId);
1119 Объявляет — const FInstanceDynamicData InstanceDynamicData = CalculateInstanceDynamicData(NaniteView, InstanceData);
1121 Объявляет — FMaterialPixelParameters Result;
1123 Объявляет — FReconstructedVoxelData VoxelData = (FReconstructedVoxelData)0;
1125 Объявляет — BRANCH if( Cluster.bVoxel )
1128 Записывает в VoxelData значение ReconstructVoxel(NaniteView, PrimitiveData, InstanceData, InstanceViewData, VisibleCluster, Cluster, SvPosition, TriIndex)
1129 Записывает в TriIndices значение VoxelData.VertIndex
1131 Объявляет — else if (Cluster.bCurve)
1133 Записывает в TriIndices значение DecodeSegmentIndices(Cluster, TriIndex)
1135 Вложенное определение — else if( bCalcTriIndices )
1140 Объявляет — bool bEvaluateWPO = true;
1141 Ветка препроцессора — #if !ALWAYS_EVALUATE_WORLD_POSITION_OFFSET
1142   Обновляет bEvaluateWPO операцией &= с (VisibleCluster.Flags & NANITE_CULLING_FLAG_ENABLE_WPO) != 0
1145 Объявляет — const FNaniteVertTransforms Transforms = CalculateNaniteVertexTransforms(InstanceData, InstanceDynamicData, NaniteView);
1147 Объявляет — FNaniteTransformedVert Verts[N];
1148 Вызывает FetchTransformedNaniteVerts<N>(NaniteView, PrimitiveData, InstanceData, InstanceViewData, Transforms, Cluster, VisibleCluster, TriIndices, VoxelData, bEvaluateWPO, Verts)
1150 Если (bCalcBarycentrics)
1152   Записывает в Barycentrics значение CalculateBarycentrics(NaniteView, InstanceData, Cluster, Verts, SvPosition)
1155 Записывает в Result значение FetchNaniteMaterialPixelParameters<N>(PrimitiveData, InstanceData, InstanceDynamicData, Transforms, NaniteView, Verts, Cluster, Barycentrics, Interpolants, SvPosition)
1157 Если ( Cluster.bVoxel )
1160   Объявляет — const float dViewPos_dXY = GetdViewPosdXY(NaniteView, SvPosition.z);
1164   Записывает в Result.WorldPosition_DDX значение float3(0.766585, -0.240119, -0.595559) * dViewPos_dXY
1165   Записывает в Result.WorldPosition_DDY значение float3(0.230514, -0.762736, 0.604233) * dViewPos_dXY
1167   Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS > 0
1168     Объявляет — const float4 UVDensities = GetMaterialUVDensities(Cluster, InstanceData.PrimitiveId, TriIndex);
1170     Объявляет — UNROLL for (uint TexCoordIndex = 0;
1171     Операция — TexCoordIndex < NUM_TEX_COORD_INTERPOLATORS
1171     Фрагмент с неоднозначным синтаксисом — TexCoordIndex++)
1173     Объявляет — const float UVDensity = UVDensities[TexCoordIndex] != 0.0f ? UVDensities[TexCoordIndex] : 20.0f;
1174     Объявляет — float dUV_dXY = dViewPos_dXY / ( UVDensity * InstanceData.NonUniformScale.w ) * ( 1.0f / sqrt( 2.0f ) );
1176     Записывает в dUV_dXY значение min( dUV_dXY, 0.125f )
1178     Записывает в Result.TexCoords_DDX[TexCoordIndex] значение float2( dUV_dXY, dUV_dXY )
1179     Записывает в Result.TexCoords_DDY[TexCoordIndex] значение float2(-dUV_dXY, dUV_dXY )
1183 Возвращает Result
```

<a id="sym-925739"></a>

## FetchNaniteMaterialPixelParameters

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 1187 · function

```
FMaterialPixelParameters FetchNaniteMaterialPixelParameters(FNaniteView NaniteView,UlongType PackedPixel,bool bHasPageData,FBarycentrics Barycentrics,bool bCalcBarycentrics,uint3 TriIndices,bool bCalcTriIndices,inout FVertexFactoryInterpolantsVSToPS Interpolants,inout float4 SvPosition)
```

AST · строки 1187–1231

```
1189 Объявляет — FMaterialPixelParameters Result = MakeInitializedMaterialPixelParameters();
1191 Объявляет — uint DepthInt = 0;
1192 Объявляет — uint VisibleClusterIndex = 0;
1193 Объявляет — uint TriIndex = 0;
1194 Вызывает UnpackVisPixel(PackedPixel, DepthInt, VisibleClusterIndex, TriIndex)
1197 Записывает в SvPosition.z значение asfloat(DepthInt)
1199 Если (VisibleClusterIndex != 0xFFFFFFFFu)
1201   Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET
1202     Объявляет — FVisibleCluster VisibleCluster = GetVisibleCluster( VisibleClusterIndex, VIRTUAL_TEXTURE_TARGET );
1203     Ветка препроцессора — #else
1204       Объявляет — FVisibleCluster VisibleCluster = GetVisibleCluster( VisibleClusterIndex );
1206   Объявляет — FCluster Cluster = GetCluster( VisibleCluster.PageIndex, VisibleCluster.ClusterIndex );
1208   Ветка препроцессора — #if NANITE_SHADING_PASS_FORCE_CURVES
1209     Записывает в Cluster.bVoxel значение false
1210     Записывает в Cluster.bCurve значение true
1211     Записывает в Cluster.CompileTimeCouldBeCurve значение true
1212     Записывает в Result значение FetchNaniteMaterialPixelParameters_Inner<2>(NaniteView, Cluster, VisibleCluster, Barycentrics, TriIndex, bCalcBarycentrics, TriIndices, bCalcTriIndices, Interpolants, SvPosition)
1213     Ветка препроцессора — #elif NANITE_SHADING_PASS_FORCE_VOXELS
1214       Записывает в Cluster.bVoxel значение true
1215       Записывает в Cluster.bCurve значение false
1216       Записывает в Cluster.CompileTimeCouldBeCurve значение false
1217       Записывает в Result значение FetchNaniteMaterialPixelParameters_Inner<1>(NaniteView, Cluster, VisibleCluster, Barycentrics, TriIndex, bCalcBarycentrics, TriIndices, bCalcTriIndices, Interpolants, SvPosition)
1218       Ветка препроцессора — #elif NANITE_SHADING_PASS_FORCE_TRIANGLES
1219         Записывает в Cluster.bVoxel значение false
1220         Записывает в Cluster.bCurve значение false
1221         Записывает в Cluster.CompileTimeCouldBeCurve значение false
1222         Записывает в Result значение FetchNaniteMaterialPixelParameters_Inner<3>(NaniteView, Cluster, VisibleCluster, Barycentrics, TriIndex, bCalcBarycentrics, TriIndices, bCalcTriIndices, Interpolants, SvPosition)
1223         Ветка препроцессора — #else
1225           Записывает в Result значение FetchNaniteMaterialPixelParameters_Inner<3>(NaniteView, Cluster, VisibleCluster, Barycentrics, TriIndex, bCalcBarycentrics, TriIndices, bCalcTriIndices, Interpolants, SvPosition)
1230 Возвращает Result
```

<a id="sym-925740"></a>

## GetMaterialPixelParameters

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 1240 · function

```
FMaterialPixelParameters GetMaterialPixelParameters(FNaniteView NaniteView,inout FVertexFactoryInterpolantsVSToPS Interpolants,inout float4 SvPosition)
```

AST · строки 1240–1251

```
1242 Объявляет — UlongType PackedPixel = (UlongType)0;
1244 Если (all(Interpolants.PixelPos >= NaniteView.ViewRect.xy) && all(Interpolants.PixelPos < NaniteView.ViewRect.zw))
1246   Записывает в PackedPixel значение NaniteShading.VisBuffer64[Interpolants.PixelPos]
1249 Объявляет — const FBarycentrics Barycentrics = (FBarycentrics)0;
1250 Возвращает FetchNaniteMaterialPixelParameters(NaniteView, PackedPixel, VIRTUAL_TEXTURE_TARGET, Barycentrics, true, uint3(0,0,0), true, Interpolants, SvPosition)
```

<a id="sym-925741"></a>

## GetMaterialPixelParameters

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 1253 · function

```
FMaterialPixelParameters GetMaterialPixelParameters(inout FVertexFactoryInterpolantsVSToPS Interpolants,inout float4 SvPosition)
```

AST · строки 1253–1261

```
1255 Ветка препроцессора — #if INSTANCED_STEREO
1256   Объявляет — const FNaniteView NaniteView = GetNaniteView(Interpolants.EyeIndex);
1257   Ветка препроцессора — #else
1258     Объявляет — const FNaniteView NaniteView = GetNaniteView(0);
1260 Возвращает GetMaterialPixelParameters(NaniteView, Interpolants, SvPosition)
```

<a id="sym-925742"></a>

## GetMaterialPixelParameters

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 1279 · function

```
FMaterialPixelParameters GetMaterialPixelParameters(float3 RayOrigin,float3 RayDirection,float HitT,uint HitPrimitiveIndex,uint HitClusterID,FRayTracingIntersectionAttributes HitAttributes,uint HitKind,float4 SvPosition,out float3 WorldGeoNormal)
```

AST · строки 1279–1363

```
1281 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
1282   Объявляет — const uint GPUSceneInstanceId = GetInstanceUserData();
1283   Объявляет — const FInstanceSceneData InstanceSceneData = GetInstanceSceneData(GPUSceneInstanceId);
1285   Объявляет — FVertexFactoryInput Input = (FVertexFactoryInput)0;
1286   Вызывает VF_GPUSCENE_SET_INPUT_FOR_RT(Input, GPUSceneInstanceId, InstanceSceneData.RelativeId)
1287   Ветка препроцессора — #else
1288     Операция — #error "HGS requires GPU Scene support"
1291 Объявляет — FSceneDataIntermediates SceneData = VF_GPUSCENE_GET_INTERMEDIATES(Input);
1292 Объявляет — FInstanceSceneData InstanceData = SceneData.InstanceData;
1293 Объявляет — FPrimitiveSceneData PrimitiveData = SceneData.Primitive;
1295 Объявляет — const uint InstanceId = SceneData.InstanceId;
1297 Объявляет — uint AssemblyTransformIndex;
1298 Объявляет — uint PageIndex;
1299 Объявляет — uint ClusterIndex;
1300 Объявляет — uint TriIndex;
1302 Если (UsingCLAS)
1304   Записывает в AssemblyTransformIndex значение NANITE_MAX_ASSEMBLY_TRANSFORMS
1306   Записывает в PageIndex значение HitClusterID & NANITE_MAX_GPU_PAGES_MASK
1307   Записывает в ClusterIndex значение (HitClusterID >> NANITE_MAX_GPU_PAGES_BITS) & NANITE_MAX_CLUSTERS_PER_PAGE_MASK
1308   Записывает в TriIndex значение HitPrimitiveIndex
1310 Иначе
1312   Объявляет — const uint FirstTriangle = HitGroupSystemRootConstants.FirstPrimitive;
1313   Ветка препроцессора — #if NANITE_ASSEMBLY_DATA
1314     Объявляет — const uint2 PackedNaniteData = RayTracingDataBuffer.Load2(8u * (PrimitiveData.NaniteRayTracingDataOffset + FirstTriangle + HitPrimitiveIndex));
1315     Объявляет — const uint PackedTriangleData = PackedNaniteData.x;
1316     Записывает в AssemblyTransformIndex значение PackedNaniteData.y
1317     Ветка препроцессора — #else
1318       Объявляет — const uint PackedTriangleData = RayTracingDataBuffer.Load(4u * (PrimitiveData.NaniteRayTracingDataOffset + FirstTriangle + HitPrimitiveIndex));
1319       Записывает в AssemblyTransformIndex значение NANITE_MAX_ASSEMBLY_TRANSFORMS
1322   Записывает в PageIndex значение PackedTriangleData & NANITE_MAX_GPU_PAGES_MASK
1323   Записывает в ClusterIndex значение (PackedTriangleData >> NANITE_MAX_GPU_PAGES_BITS) & NANITE_MAX_CLUSTERS_PER_PAGE_MASK
1324   Записывает в TriIndex значение (PackedTriangleData >> (NANITE_MAX_GPU_PAGES_BITS + NANITE_MAX_CLUSTERS_PER_PAGE_BITS)) & NANITE_MAX_CLUSTER_TRIANGLES_MASK
1327 Объявляет — const FNaniteView NaniteView = GetNaniteView(0);
1329 Объявляет — FInstanceDynamicData InstanceDynamicData = CalculateInstanceDynamicData(NaniteView, InstanceData);
1330 Объявляет — FCluster Cluster = GetCluster(PageIndex, ClusterIndex);
1333 Объявляет — FVisibleCluster VisibleCluster = (FVisibleCluster)0;
1334 Записывает в VisibleCluster.AssemblyTransformIndex значение AssemblyTransformIndex
1336 Объявляет — const uint3 TriIndices = DecodeTriangleIndices(Cluster, TriIndex);
1337 Объявляет — const FNaniteVertTransforms Transforms = CalculateNaniteVertexTransforms(InstanceData, InstanceDynamicData, NaniteView);
1338 Объявляет — const bool bEvaluateWPO = false;
1341 Объявляет — FNaniteTransformedVert Verts[3];
1342 Вызывает FetchTransformedNaniteVerts<3>(NaniteView, PrimitiveData, InstanceData, GetInstanceViewData(InstanceData.InstanceId, NaniteView.SceneRendererPrimaryViewId), Transforms, Cluster, VisibleCluster, TriIndices, (FReconstructedVoxelData)0, bEvaluateWPO, Verts)
1344 Объявляет — const float2 HitBarycentrics = HitAttributes.GetBarycentrics();
1346 Ветка препроцессора — #if USE_ANALYTIC_DERIVATIVES
1347   Объявляет — const float2 PixelClip = (SvPosition.xy - View.ViewRectMin.xy) * View.ViewSizeAndInvSize.zw * float2(2, -2) + float2(-1, 1);
1348   Объявляет — FBarycentrics Barycentrics = CalculateTriangleBarycentrics(PixelClip, Verts[0].PointClip, Verts[1].PointClip, Verts[2].PointClip, View.ViewSizeAndInvSize.zw);
1349   Ветка препроцессора — #else
1350     Объявляет — FBarycentrics Barycentrics = (FBarycentrics)0;
1353 Записывает в Barycentrics.Value значение float3(1 - HitBarycentrics.x - HitBarycentrics.y, HitBarycentrics.x, HitBarycentrics.y)
1355 Объявляет — FVertexFactoryInterpolantsVSToPS Interpolants;
1356 Объявляет — FMaterialPixelParameters Result = FetchNaniteMaterialPixelParameters(PrimitiveData, InstanceData, InstanceDynamicData, Transforms, NaniteView, Verts, Cluster, Barycentrics, Interpolants, SvPosition);
1358 Записывает в WorldGeoNormal значение normalize(cross(Verts[2].PointWorld - Verts[0].PointWorld, Verts[1].PointWorld - Verts[0].PointWorld))
1360 Записывает в Result.TwoSidedSign значение (HitKind == HIT_KIND_TRIANGLE_FRONT_FACE) ? 1.0f : -1.0f
1362 Возвращает Result
```

<a id="sym-925743"></a>

## VertexFactoryGetRayTracingTextureCoordinate

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 1372 · function

```
float2 VertexFactoryGetRayTracingTextureCoordinate(FVertexFactoryRayTracingInterpolants Interpolants)
```

Возвращает результат float2 с аргументами 0,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1372–1375

```
1374 Возвращает float2(0,0)
```

<a id="sym-925744"></a>

## VertexFactoryAssignInterpolants

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 1377 · function

```
FVertexFactoryInterpolantsVSToPS VertexFactoryAssignInterpolants(FVertexFactoryRayTracingInterpolants Input)
```

AST · строки 1377–1380

```
1379 Возвращает Input.InterpolantsVSToPS
```

<a id="sym-925745"></a>

## VertexFactoryInterpolate

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 1382 · function

```
FVertexFactoryRayTracingInterpolants VertexFactoryInterpolate(FVertexFactoryRayTracingInterpolants a,float aInterp,FVertexFactoryRayTracingInterpolants b,float bInterp)
```

AST · строки 1382–1385

```
1384 Возвращает a
```

<a id="sym-925746"></a>

## LoadVertexFactoryInputForHGS

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 1396 · function

```
FVertexFactoryInput LoadVertexFactoryInputForHGS(uint TriangleIndex,int VertexIndex)
```

AST · строки 1396–1400

```
1398 Объявляет — FVertexFactoryInput Input = (FVertexFactoryInput)0;
1399 Возвращает Input
```

<a id="sym-925747"></a>

## GetVertexFactoryIntermediates

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 1402 · function

```
FVertexFactoryIntermediates GetVertexFactoryIntermediates(FVertexFactoryInput Input)
```

AST · строки 1402–1406

```
1404 Объявляет — FVertexFactoryIntermediates Intermediates = (FVertexFactoryIntermediates)0;
1405 Возвращает Intermediates
```

<a id="sym-925748"></a>

## VertexFactoryGetTangentToLocal

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 1408 · function

```
half3x3 VertexFactoryGetTangentToLocal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 1408–1411

```
1410 Возвращает Intermediates.TangentToLocal
```

<a id="sym-925749"></a>

## VertexFactoryGetWorldPosition

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 1413 · function

```
float4 VertexFactoryGetWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 1413–1416

```
1415 Возвращает 0.0f
```

<a id="sym-925750"></a>

## VertexFactoryGetWorldNormal

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 1418 · function

```
float3 VertexFactoryGetWorldNormal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 1418–1421

```
1420 Возвращает 0.0f
```

<a id="sym-925751"></a>

## VertexFactoryGetInstanceSpacePosition

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 1423 · function

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 1423–1426

```
1425 Возвращает 0.0f
```

<a id="sym-925752"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 1428 · function

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 1428–1431

```
1430 Возвращает 0.0f
```

<a id="sym-925753"></a>

## GetMaterialVertexParameters

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 1433 · function

```
FMaterialVertexParameters GetMaterialVertexParameters(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 WorldPosition,half3x3 TangentToLocal,bool bIsPreviousFrame=false)
```

AST · строки 1433–1437

```
1435 Объявляет — FMaterialVertexParameters Result = MakeInitializedMaterialVertexParameters();
1436 Возвращает Result
```

<a id="sym-925754"></a>

## VertexFactoryGetRayTracingInterpolants

Shaders/Private/Nanite/NaniteVertexFactory.ush, строка 1439 · function

```
FVertexFactoryRayTracingInterpolants VertexFactoryGetRayTracingInterpolants(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FMaterialVertexParameters VertexParameters)
```

AST · строки 1439–1443

```
1441 Объявляет — FVertexFactoryRayTracingInterpolants Interpolants = (FVertexFactoryRayTracingInterpolants)0;
1442 Возвращает Interpolants
```

<a id="sym-925755"></a>

## TransformNaniteAssemblyVertex

Shaders/Private/Nanite/NaniteVertexFetch.ush, строка 25 · function

```
void TransformNaniteAssemblyVertex(float4x4 AssemblyTransform,float4x4 PrevAssemblyTransform,inout FNaniteLocalVertex Vert)
```

AST · строки 25–38

```
27 Объявляет — const float3x3 NormalTransform = float3x3( normalize(AssemblyTransform[0].xyz), normalize(AssemblyTransform[1].xyz), normalize(AssemblyTransform[2].xyz) );
34 Записывает в Vert.Position значение mul(float4(Vert.Position, 1.0f), AssemblyTransform).xyz
35 Записывает в Vert.PrevPosition значение mul(float4(Vert.PrevPosition, 1.0f), PrevAssemblyTransform).xyz
36 Записывает в Vert.RawAttributeData.TangentZ значение mul(Vert.RawAttributeData.TangentZ, NormalTransform)
37 Записывает в Vert.RawAttributeData.TangentXAndSign.xyz значение mul(Vert.RawAttributeData.TangentXAndSign.xyz, NormalTransform)
```

<a id="sym-925756"></a>

## FetchLocalNaniteVerts

Shaders/Private/Nanite/NaniteVertexFetch.ush, строка 41 · function

```
void FetchLocalNaniteVerts(FPrimitiveSceneData PrimitiveData,FInstanceSceneData InstanceData,FInstanceViewData InstanceViewData,FCluster Cluster,FVisibleCluster VisibleCluster,uint3 VertIndexes,uint CompileTimeMaxTexCoords,inout FNaniteLocalVertex OutVerts[N])
```

AST с фрагментами · строки 41–94

```
51 Объявляет — float3 Positions[N];
52 Объявляет — UNROLL for (uint i = 0;
53 Операция — i < N
53 Фрагмент с неоднозначным синтаксисом — i++)
55 Записывает в Positions[i] значение DecodePosition(VertIndexes[i], Cluster)
58 Объявляет — FNaniteRawAttributeData RawAttributeData[N];
59 Вызывает GetRawAttributeData<N>(RawAttributeData, Cluster, Positions, VertIndexes, CompileTimeMaxTexCoords)
61 Объявляет — UNROLL for (uint i = 0;
62 Операция — i < N
62 Фрагмент с неоднозначным синтаксисом — ++i)
64 Записывает в OutVerts[i].VertIndex значение VertIndexes[i]
65 Записывает в OutVerts[i].Position значение Positions[i]
66 Записывает в OutVerts[i].PrevPosition значение Positions[i]
67 Записывает в OutVerts[i].RawAttributeData значение RawAttributeData[i]
71 Записывает в OutVerts[i].bEnableSkinning значение !IsAssemblyPartCluster(VisibleCluster)
74 Если (IsAssemblyPartCluster(VisibleCluster))
76   Ветка препроцессора — #if NANITE_USE_RAYTRACING_UNIFORM_BUFFER
77     Объявляет — const float4x4 AssemblyTransform = LoadNaniteHierarchyAssemblyTransform(PrimitiveData.NaniteAssemblyTransformOffset, VisibleCluster.AssemblyTransformIndex);
78     Объявляет — float4x4 PrevAssemblyTransform = AssemblyTransform;
79     Ветка препроцессора — #else
80       Объявляет — const float4x4 AssemblyTransform = LoadNaniteAssemblyTransform(VisibleCluster.AssemblyTransformIndex);
81       Объявляет — float4x4 PrevAssemblyTransform = AssemblyTransform;
82       Объявляет — BRANCH if (Cluster.bSkinning && InstanceViewData.bIsDeforming)
85       Записывает в PrevAssemblyTransform значение LoadNaniteAssemblyTransform(VisibleCluster.AssemblyTransformIndex + 1)
89   Цикл — for (uint i = 0; i < N; ++i)
91     Вызывает TransformNaniteAssemblyVertex(AssemblyTransform, PrevAssemblyTransform, OutVerts[i])
```

<a id="sym-925757"></a>

## FetchLocalNaniteVertex

Shaders/Private/Nanite/NaniteVertexFetch.ush, строка 96 · function

```
FNaniteLocalVertex FetchLocalNaniteVertex(FPrimitiveSceneData PrimitiveData,FInstanceSceneData InstanceData,FInstanceViewData InstanceViewData,FCluster Cluster,FVisibleCluster VisibleCluster,uint VertIndex,uint CompileTimeMaxTexCoords)
```

AST · строки 96–109

```
105 Объявляет — FNaniteLocalVertex Verts[1];
106 Вызывает FetchLocalNaniteVerts(PrimitiveData, InstanceData, InstanceViewData, Cluster, VisibleCluster, VertIndex, CompileTimeMaxTexCoords, Verts)
108 Возвращает Verts[0]
```

<a id="sym-925758"></a>

## FetchLocalNaniteVertexPositions

Shaders/Private/Nanite/NaniteVertexFetch.ush, строка 113 · function

```
void FetchLocalNaniteVertexPositions(FInstanceSceneData InstanceData,FCluster Cluster,FVisibleCluster VisibleCluster,uint3 VertIndexes,inout float3 OutPositions[N])
```

AST с фрагментами · строки 113–136

```
120 Объявляет — UNROLL for (uint i = 0;
121 Операция — i < N
121 Фрагмент с неоднозначным синтаксисом — i++)
123 Записывает в OutPositions[i] значение DecodePosition(VertIndexes[i], Cluster)
126 Если (IsAssemblyPartCluster(VisibleCluster))
128   Объявляет — const float4x4 AssemblyTransform = LoadNaniteAssemblyTransform(VisibleCluster.AssemblyTransformIndex);
130   Объявляет — UNROLL for (uint i = 0;
131   Операция — i < N
131   Фрагмент с неоднозначным синтаксисом — ++i)
133   Записывает в OutPositions[i] значение mul(float4(OutPositions[i], 1), AssemblyTransform).xyz
```

<a id="sym-925759"></a>

## FetchLocalNaniteVertexPosition

Shaders/Private/Nanite/NaniteVertexFetch.ush, строка 138 · function

```
float3 FetchLocalNaniteVertexPosition(FInstanceSceneData InstanceData,FCluster Cluster,FVisibleCluster VisibleCluster,uint VertIndex)
```

AST · строки 138–148

```
144 Объявляет — float3 Positions[1];
145 Вызывает FetchLocalNaniteVertexPositions(InstanceData, Cluster, VisibleCluster, VertIndex, Positions)
147 Возвращает Positions[0]
```

<a id="sym-925760"></a>

## GetVisualizeMode

Shaders/Private/Nanite/NaniteVisualize.usf, строка 53 · function

```
uint GetVisualizeMode()
```

AST · строки 53–56

```
55 Возвращает VisualizeConfig.x
```

<a id="sym-925761"></a>

## GetPickingDomain

Shaders/Private/Nanite/NaniteVisualize.usf, строка 58 · function

```
uint GetPickingDomain()
```

AST · строки 58–65

```
60 Возвращает select( GetVisualizeMode() == NANITE_VISUALIZE_PICKING, VisualizeConfig.y, NANITE_PICKING_DOMAIN_TRIANGLE )
```

<a id="sym-925762"></a>

## GetPixelProgrammableVisMode

Shaders/Private/Nanite/NaniteVisualize.usf, строка 67 · function

```
uint GetPixelProgrammableVisMode()
```

AST · строки 67–74

```
69 Возвращает select( GetVisualizeMode() == NANITE_VISUALIZE_PIXEL_PROGRAMMABLE_RASTER, VisualizeConfig.y, NANITE_PIXEL_PROG_VIS_MODE_DEFAULT )
```

<a id="sym-925763"></a>

## GetMeshPaintingShowMode

Shaders/Private/Nanite/NaniteVisualize.usf, строка 76 · function

```
uint GetMeshPaintingShowMode()
```

AST · строки 76–83

```
78 Возвращает select( GetVisualizeMode() == NANITE_VISUALIZE_VERTEX_COLOR || GetVisualizeMode() == NANITE_VISUALIZE_MESH_PAINT_TEXTURE, VisualizeConfig.y & 0x1, NANITE_MESH_PAINTING_SHOW_ALL )
```

<a id="sym-925764"></a>

## GetMeshPaintingChannelMode

Shaders/Private/Nanite/NaniteVisualize.usf, строка 85 · function

```
uint GetMeshPaintingChannelMode()
```

AST · строки 85–92

```
87 Возвращает select( GetVisualizeMode() == NANITE_VISUALIZE_VERTEX_COLOR || GetVisualizeMode() == NANITE_VISUALIZE_MESH_PAINT_TEXTURE, (VisualizeConfig.y >> 1) & 0x7, NANITE_MESH_PAINTING_CHANNELS_RGB )
```

<a id="sym-925765"></a>

## GetMeshPaintingTextureMode

Shaders/Private/Nanite/NaniteVisualize.usf, строка 94 · function

```
uint GetMeshPaintingTextureMode()
```

AST · строки 94–101

```
96 Возвращает select( GetVisualizeMode() == NANITE_VISUALIZE_MESH_PAINT_TEXTURE, (VisualizeConfig.y >> 4) & 0x1, NANITE_MESH_PAINTING_TEXTURE_DEFAULT )
```

<a id="sym-925766"></a>

## ApplyMeshPaintingChannelMode

Shaders/Private/Nanite/NaniteVisualize.usf, строка 103 · function

```
float3 ApplyMeshPaintingChannelMode(uint Mode,float4 Color)
```

AST · строки 103–114

```
105 Выбор ветви — switch (Mode)
107   Ветка NANITE_MESH_PAINTING_CHANNELS_R
107     Возвращает float3(Color.r, 0, 0)
108   Ветка NANITE_MESH_PAINTING_CHANNELS_G
108     Возвращает float3(0, Color.g, 0)
109   Ветка NANITE_MESH_PAINTING_CHANNELS_B
109     Возвращает float3(0, 0, Color.b)
110   Ветка NANITE_MESH_PAINTING_CHANNELS_A
110     Возвращает Color.aaa
111   Ветка NANITE_MESH_PAINTING_CHANNELS_RGB
112   Ветка default
112     Возвращает Color.rgb
```

<a id="sym-925767"></a>

## LinearToPostTonemapSpace

Shaders/Private/Nanite/NaniteVisualize.usf, строка 118 · function

```
float3 LinearToPostTonemapSpace(float3 Color)
```

Возвращает результат LinearToSrgbBranchless с аргументами Color. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает LinearToSrgbBranchless(Color)
```

<a id="sym-925768"></a>

## GetOverdrawScale

Shaders/Private/Nanite/NaniteVisualize.usf, строка 123 · function

```
float GetOverdrawScale()
```

AST · строки 123–126

```
125 Возвращает clamp(float(VisualizeScales.x), 0.0f, 100.0f) / 100.0f
```

<a id="sym-925769"></a>

## GetComplexityScale

Shaders/Private/Nanite/NaniteVisualize.usf, строка 128 · function

```
float GetComplexityScale()
```

AST · строки 128–131

```
130 Возвращает clamp(float(VisualizeScales.y), 0.0f, 100.0f) / 100.0f
```

<a id="sym-925770"></a>

## GetShadingExportCount

Shaders/Private/Nanite/NaniteVisualize.usf, строка 133 · function

```
uint GetShadingExportCount()
```

Возвращает результат uint с аргументами VisualizeScales.z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает uint(VisualizeScales.z)
```

<a id="sym-925771"></a>

## GetCompositeWithSceneDepth

Shaders/Private/Nanite/NaniteVisualize.usf, строка 138 · function

```
bool GetCompositeWithSceneDepth()
```

Результат определяет оператор != для левого операнда VisualizeConfig.z и правого операнда 0.

AST · строки 138–141

```
140 Возвращает VisualizeConfig.z != 0
```

<a id="sym-925772"></a>

## ShouldApplySobelFilter

Shaders/Private/Nanite/NaniteVisualize.usf, строка 143 · function

```
bool ShouldApplySobelFilter()
```

AST · строки 143–146

```
145 Возвращает (VisualizeConfig.w & NANITE_VISUALIZE_FLAG_ENABLE_OUTLINE) != 0
```

<a id="sym-925773"></a>

## ShouldApplyDebugShading

Shaders/Private/Nanite/NaniteVisualize.usf, строка 148 · function

```
bool ShouldApplyDebugShading()
```

AST · строки 148–151

```
150 Возвращает (VisualizeConfig.w & NANITE_VISUALIZE_FLAG_ENABLE_DEBUG_SHADING) != 0
```

<a id="sym-925774"></a>

## GetVisualizeModeEffects

Shaders/Private/Nanite/NaniteVisualize.usf, строка 161 · function

```
FVisualizeEffects GetVisualizeModeEffects(uint VisualizeMode)
```

AST · строки 161–200

```
163 Объявляет — FVisualizeEffects Output;
164 Записывает в Output.OutlineColor значение 1
165 Записывает в Output.bApplySobel значение true
166 Записывает в Output.bDarkOutline значение false
167 Записывает в Output.bApplyDebugShading значение true
169 Выбор ветви — switch (VisualizeMode)
171   Ветка NANITE_VISUALIZE_TRIANGLES
172   Ветка NANITE_VISUALIZE_PATCHES
173   Ветка NANITE_VISUALIZE_CLUSTERS
174   Ветка NANITE_VISUALIZE_ASSEMBLIES
175     Записывает в Output.bDarkOutline значение true
176     Выходит из ближайшего цикла или switch — break;
178   Ветка NANITE_VISUALIZE_SCENE_Z_MIN
179   Ветка NANITE_VISUALIZE_SCENE_Z_MAX
180   Ветка NANITE_VISUALIZE_SCENE_Z_DELTA
181   Ветка NANITE_VISUALIZE_SCENE_Z_DECODED
182     Записывает в Output.bApplySobel значение false
183     Записывает в Output.bApplyDebugShading значение false
184     Выходит из ближайшего цикла или switch — break;
186   Ветка NANITE_VISUALIZE_PICKING
187     Записывает в Output.bApplySobel значение false
188     Выходит из ближайшего цикла или switch — break;
190   Ветка NANITE_VISUALIZE_SHADOW_CASTERS
191     Записывает в Output.bApplySobel значение false
192     Выходит из ближайшего цикла или switch — break;
196 Обновляет Output.bApplySobel операцией &= с ShouldApplySobelFilter()
197 Обновляет Output.bApplyDebugShading операцией &= с ShouldApplyDebugShading()
199 Возвращает Output
```

<a id="sym-925775"></a>

## ApplySobelFilter

Shaders/Private/Nanite/NaniteVisualize.usf, строка 202 · function

```
float3 ApplySobelFilter(uint2 PixelPosXY,uint DepthInt,float3 Color,FVisualizeEffects Effects)
```

AST · строки 202–266

```
205 Объявляет — static const int SobelX[] = { 1, 0, -1, 2, -2, 1, 0, -1 };
212 Объявляет — static const int SobelY[] = { 1, 2, 1, 0, 0, -1, -2, -1 };
219 Объявляет — static const uint2 UVSample[] = { {-1, 1}, {0, 1}, {1, 1}, {-1, 0}, {1, 0}, {-1, -1}, {0, -1}, {1, -1} };
226 Объявляет — float3 DepthGradX = float3(0.0f, 0.0f, 0.0f);
227 Объявляет — float3 DepthGradY = float3(0.0f, 0.0f, 0.0f);
229 Объявляет — uint DepthIntCurrent;
230 Объявляет — uint VisibleClusterIndexCurrent;
231 Объявляет — uint TriIndexCurrent;
234 Объявляет — UlongType VisPixelCurrent = VisBuffer64[PixelPosXY];
235 Вызывает UnpackVisPixel(VisPixelCurrent, DepthIntCurrent, VisibleClusterIndexCurrent, TriIndexCurrent)
236 Объявляет — const float CenterDepth = asfloat(DepthIntCurrent);
237 Объявляет — const bool bInnerBorder = GetCompositeWithSceneDepth() && !Effects.bDarkOutline;
239 Цикл — for (uint Tap = 0; Tap < 8; ++Tap)
241   Записывает в VisPixelCurrent значение VisBuffer64[PixelPosXY + UVSample[Tap]]
242   Вызывает UnpackVisPixel(VisPixelCurrent, DepthIntCurrent, VisibleClusterIndexCurrent, TriIndexCurrent)
244   Объявляет — float TapDepth = asfloat(DepthIntCurrent);
248   Записывает в TapDepth значение (TapDepth == 0.0f && bInnerBorder) ? 0.0f : max(TapDepth, CenterDepth)
250   Объявляет — float SampleDensityDepth = log2( ConvertFromDeviceZ(TapDepth) + 1.0 ) * 10.0;
252   Обновляет DepthGradX операцией += с SobelX[Tap] * SampleDensityDepth
253   Обновляет DepthGradY операцией += с SobelY[Tap] * SampleDensityDepth
257 Объявляет — float3 DepthOutline = max(abs(DepthGradX), abs(DepthGradY));
259 Объявляет — float3 CombineColor;
260 Если ( Effects.bDarkOutline )
261   Записывает в CombineColor значение Color * ( 1.0 - DepthOutline * 0.25 )
262 Иначе
263   Записывает в CombineColor значение Color + DepthOutline * 0.25 * Effects.OutlineColor
265 Возвращает saturate(CombineColor)
```

<a id="sym-925776"></a>

## UnpackVisPixel

Shaders/Private/Nanite/NaniteVisualize.usf, строка 288 · prototype

```
UnpackVisPixel(VisPixel,DepthInt,VisibleClusterIndex,TriIndex)
```

Вхождение вызова · строки 288–288

```
288 В теле другой функции вызывается UnpackVisPixel(VisPixel, DepthInt, VisibleClusterIndex, TriIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925777"></a>

## UnpackDbgPixel

Shaders/Private/Nanite/NaniteVisualize.usf, строка 314 · prototype

```
UnpackDbgPixel(DbgPixel,DebugDepthInt,DebugValueMax)
```

Вхождение вызова · строки 314–314

```
314 В теле другой функции вызывается UnpackDbgPixel(DbgPixel, DebugDepthInt, DebugValueMax). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925778"></a>

## InitializeVirtualTextureFeedback

Shaders/Private/Nanite/NaniteVisualize.usf, строка 712 · prototype

```
InitializeVirtualTextureFeedback(VirtualTextureFeedback)
```

Вхождение вызова · строки 712–712

```
712 В теле другой функции вызывается InitializeVirtualTextureFeedback(VirtualTextureFeedback). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925779"></a>

## UnpackVisPixel

Shaders/Private/Nanite/NaniteVisualize.usf, строка 734 · prototype

```
UnpackVisPixel(PickedVisPixel,PickedDepthInt,PickedVisibleClusterIndex,PickedTriIndex)
```

Вхождение вызова · строки 734–734

```
734 В теле другой функции вызывается UnpackVisPixel(PickedVisPixel, PickedDepthInt, PickedVisibleClusterIndex, PickedTriIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925780"></a>

## UnpackVisPixel

Shaders/Private/Nanite/NaniteVisualize.usf, строка 835 · prototype

```
UnpackVisPixel(PickedPixel,DepthInt,VisibleClusterIndex,TriIndex)
```

Вхождение вызова · строки 835–835

```
835 В теле другой функции вызывается UnpackVisPixel(PickedPixel, DepthInt, VisibleClusterIndex, TriIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925781"></a>

## UnpackDbgPixel

Shaders/Private/Nanite/NaniteVisualize.usf, строка 846 · prototype

```
UnpackDbgPixel(DbgPixel,DebugDepthInt,DebugValueMax)
```

Вхождение вызова · строки 846–846

```
846 В теле другой функции вызывается UnpackDbgPixel(DbgPixel, DebugDepthInt, DebugValueMax). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925782"></a>

## Newline

Shaders/Private/Nanite/NaniteVisualize.usf, строка 894 · prototype

```
Newline(ShaderPrint)
```

Вхождение вызова · строки 894–894

```
894 В теле другой функции вызывается Newline( ShaderPrint ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925783"></a>

## Newline

Shaders/Private/Nanite/NaniteVisualize.usf, строка 898 · prototype

```
Newline(ShaderPrint)
```

Вхождение вызова · строки 898–898

```
898 В теле другой функции вызывается Newline( ShaderPrint ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925784"></a>

## DecodeVertexBoneInfluence

Shaders/Private/Nanite/NaniteVisualize.usf, строка 942 · prototype

```
DecodeVertexBoneInfluence(BoneInfluenceHeader,VertexID,InfluenceIndex,BoneIndex,BoneWeight)
```

Вхождение вызова · строки 942–942

```
942 В теле другой функции вызывается DecodeVertexBoneInfluence(BoneInfluenceHeader, VertexID, InfluenceIndex, BoneIndex, BoneWeight). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925785"></a>

## WritePixel

Shaders/Private/Nanite/NaniteWritePixel.ush, строка 20 · function

```
void WritePixel(RWTexture2D<UlongType> OutBuffer,uint PixelValue,uint2 PixelPos,uint DepthInt)
```

AST · строки 20–35

```
27 Ветка препроцессора — #if DEPTH_ONLY
28   Вызывает InterlockedMax( OutDepthBuffer[ PixelPos ], DepthInt )
29   Ветка препроцессора — #elif COMPILER_SUPPORTS_UINT64_IMAGE_ATOMICS
30     Объявляет — const UlongType Pixel = PackUlongType(uint2(PixelValue, DepthInt));
31     Вызывает ImageInterlockedMaxUInt64(OutBuffer, PixelPos, Pixel)
32     Ветка препроцессора — #else
33       Операция — #error UNKNOWN_ATOMIC_PLATFORM
```

<a id="sym-925786"></a>

## FVisBufferPixel::EarlyDepthTest

Shaders/Private/Nanite/NaniteWritePixel.ush, строка 48 · function

```
bool FVisBufferPixel::EarlyDepthTest()
```

AST · строки 48–65

```
51 Записывает в Depth значение saturate( Depth )
53 Объявляет — const uint DepthInt = asuint( Depth );
55 Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET
56   Возвращает OutDepthBufferArray[ PhysicalPosition ] < DepthInt
57   Ветка препроцессора — #elif DEPTH_ONLY
58     Возвращает OutDepthBuffer[ Position ] < DepthInt
59     Ветка препроцессора — #elif COMPILER_SUPPORTS_UINT64_IMAGE_ATOMICS
60       Возвращает UnpackUlongType( OutVisBuffer64[ Position ] ).y < DepthInt
61       Ветка препроцессора — #else
62         Операция — #error UNKNOWN_ATOMIC_PLATFORM
63         Возвращает false
```

<a id="sym-925787"></a>

## FVisBufferPixel::WriteOverdraw

Shaders/Private/Nanite/NaniteWritePixel.ush, строка 67 · function

```
void FVisBufferPixel::WriteOverdraw()
```

AST · строки 67–77

```
69 Ветка препроцессора — #if VISUALIZE
70   Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET
72     Вызывает InterlockedAdd(OutDepthBufferArray[uint3(PhysicalPosition.xy, 2)], VisualizeValues.y)
73     Ветка препроцессора — #else
74       Вызывает InterlockedAdd(OutDbgBuffer32[Position], VisualizeValues.y)
```

<a id="sym-925788"></a>

## FVisBufferPixel::Write

Shaders/Private/Nanite/NaniteWritePixel.ush, строка 79 · function

```
void FVisBufferPixel::Write()
```

AST · строки 79–95

```
82 Записывает в Depth значение saturate( Depth )
84 Объявляет — const uint DepthInt = asuint( Depth );
86 Ветка препроцессора — #if VIRTUAL_TEXTURE_TARGET
87   Вызывает InterlockedMax( OutDepthBufferArray[ PhysicalPosition ], DepthInt )
88   Ветка препроцессора — #else
89     Вызывает WritePixel( OutVisBuffer64, Value, Position, DepthInt )
91     Ветка препроцессора — #if VISUALIZE
92       Вызывает WritePixel( OutDbgBuffer64, VisualizeValues.x, Position, DepthInt )
```

<a id="sym-925789"></a>

## CreateVisBufferPixel

Shaders/Private/Nanite/NaniteWritePixel.ush, строка 98 · function

```
FVisBufferPixel CreateVisBufferPixel(uint2 Position,uint Value,float Depth)
```

AST · строки 98–110

```
104 Объявляет — FVisBufferPixel Pixel = (FVisBufferPixel)0;
105 Записывает в Pixel.Position значение Position
106 Записывает в Pixel.Value значение Value
107 Записывает в Pixel.Depth значение Depth
109 Возвращает Pixel
```

<a id="sym-925790"></a>

## DepthToVoxel

Shaders/Private/Nanite/Voxel/AutoVoxel.usf, строка 16 · function

```
int4 DepthToVoxel(uint2 PixelPos,float Depth)
```

AST · строки 16–34

```
19 Объявляет — float3 TranslatedWorldPosition = SvPositionToTranslatedWorld( float4( PixelPos + 0.5, Depth, 1 ) );
21 Объявляет — float3 VoxelPos = TranslatedWorldPosition / VoxelSize;
22 Объявляет — float Distance = length( TranslatedWorldPosition - View.TranslatedWorldCameraOrigin );
26 Объявляет — float PixelsPerVoxel = 0.5;
27 Объявляет — float DistanceFactor = 2.0 * PixelsPerVoxel / ( VoxelSize * View.ViewToClip[1][1] * View.ViewSizeAndInvSize.y );
28 Объявляет — float Level = log2( Distance * DistanceFactor );
29 Записывает в Level значение floor( max( Level, 0 ) )
31 Записывает в VoxelPos значение floor( VoxelPos * exp2( -Level ) )
33 Возвращает int4( VoxelPos, Level )
```

<a id="sym-925791"></a>

## AddVoxelToBlock

Shaders/Private/Nanite/Voxel/AutoVoxel.usf, строка 36 · function

```
void AddVoxelToBlock(uint BlockOffset,uint3 Voxel)
```

AST · строки 36–42

```
38 Объявляет — uint VoxelIndex = Voxel.x + Voxel.y * 4 + Voxel.z * 16;
39 Объявляет — uint HighInt = VoxelIndex >= 32;
40 Объявляет — uint VoxelMask = 1u << ( VoxelIndex - HighInt * 32 );
41 Вызывает RWBlockBuffer.InterlockedOr( 8 * BlockOffset + 4 * HighInt, VoxelMask )
```

<a id="sym-925792"></a>

## Newline

Shaders/Private/Nanite/Voxel/AutoVoxel.usf, строка 109 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 109–109

```
109 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925793"></a>

## Print

Shaders/Private/Nanite/Voxel/AutoVoxel.usf, строка 112 · prototype

```
Print(Context,NumBricks)
```

Вхождение вызова · строки 112–112

```
112 В теле другой функции вызывается Print(Context, NumBricks). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925794"></a>

## SetDrawIndirectArgs

Shaders/Private/Nanite/Voxel/AutoVoxel.usf, строка 127 · prototype

```
SetDrawIndirectArgs(NumBricks)
```

Вхождение вызова · строки 127–127

```
127 В теле другой функции вызывается SetDrawIndirectArgs( NumBricks ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925795"></a>

## WaveInterlockedAdd_

Shaders/Private/Nanite/Voxel/AutoVoxel.usf, строка 153 · prototype

```
WaveInterlockedAdd_(RWDrawIndirectArgs[5],NumBlocks,BlockOffset)
```

[Одноимённые определения макроса](macros.md#macro-2040)

Комментарий исходника

```
Alloc space for all blocks
```

<a id="sym-925796"></a>

## SetDrawIndirectArgs

Shaders/Private/Nanite/Voxel/AutoVoxel.usf, строка 161 · prototype

```
SetDrawIndirectArgs(NumBricks)
```

Вхождение вызова · строки 161–161

```
161 В теле другой функции вызывается SetDrawIndirectArgs( NumBricks ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925797"></a>

## HashTableFind

Shaders/Private/Nanite/Voxel/AutoVoxel.usf, строка 185 · prototype

```
HashTableFind(HashKey,HashIndex)
```

Вхождение вызова · строки 185–185

```
185 В теле другой функции вызывается HashTableFind( HashKey, HashIndex ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925798"></a>

## EncodeBrickKey

Shaders/Private/Nanite/Voxel/Brick.ush, строка 51 · function

```
uint3 EncodeBrickKey(float3 BrickPos,float Level)
```

AST · строки 51–63

```
53 Объявляет — int3 Signed = int3( BrickPos ) + 0x1000000;
54 Объявляет — uint3 Brick = uint3( Signed ) & 0xfffffff;
55 Объявляет — uint uLevel = uint( Level ) & 15;
57 Объявляет — uint3 Key;
58 Записывает в Key.x значение Brick.x
59 Записывает в Key.y значение Brick.y
60 Записывает в Key.z значение Brick.z
61 Обновляет Key.z операцией |= с uLevel << 28
62 Возвращает Key
```

<a id="sym-925799"></a>

## DecodeBrickKey

Shaders/Private/Nanite/Voxel/Brick.ush, строка 65 · function

```
void DecodeBrickKey(uint3 BrickKey,out float3 BrickPos,out float CubeSize)
```

AST · строки 65–77

```
67 Объявляет — int3 Signed;
68 Записывает в Signed.x значение BrickKey.x
69 Записывает в Signed.y значение BrickKey.y
70 Записывает в Signed.z значение BrickKey.z & 0xfffffff
71 Обновляет Signed операцией -= с 0x1000000
72 Записывает в BrickPos значение float3( Signed )
74 Объявляет — float Level = float( ( BrickKey.z >> 28 ) & 0xf );
76 Записывает в CubeSize значение (VoxelSize * BrickSize) * exp2( Level )
```

<a id="sym-925800"></a>

## GetViewRay

Shaders/Private/Nanite/Voxel/Brick.ush, строка 80 · function

```
FRay GetViewRay(float2 SvPosition)
```

AST · строки 80–95

```
82 Объявляет — FRay Ray;
83 Записывает в Ray.Origin значение View.TranslatedWorldCameraOrigin
84 Записывает в Ray.Time[0] значение 0
85 Записывает в Ray.Time[1] значение 1e24
87 Записывает в Ray.Direction значение mul( float4( SvPosition, 0, 1 ), View.SVPositionToTranslatedWorld ).xyz
90 Объявляет — const float Epsilon = 1e-4;
91 Объявляет — float3 Replacement = select( Ray.Direction > 0, Epsilon, -Epsilon );
92 Записывает в Ray.Direction значение select( abs( Ray.Direction ) < Epsilon, Replacement, Ray.Direction )
94 Возвращает Ray
```

<a id="sym-925801"></a>

## VisualizeCount

Shaders/Private/Nanite/Voxel/Brick.ush, строка 97 · function

```
float3 VisualizeCount(uint Count)
```

AST · строки 97–110

```
99 Выбор ветви — switch( Count )
101   Ветка 0
101     Возвращает float3(0.1, 0.1, 0.1)
102   Ветка 1
102     Возвращает float3(1, 0, 0)
103   Ветка 2
103     Возвращает float3(0, 1, 0)
104   Ветка 3
104     Возвращает float3(0, 0, 1)
105   Ветка 4
105     Возвращает float3(1, 1, 0)
106   Ветка 5
106     Возвращает float3(0, 1, 1)
107   Ветка 6
107     Возвращает float3(1, 0, 1)
108   Ветка default
108     Возвращает float3(1, 1, 1)
```

<a id="sym-925802"></a>

## GetNumBricks

Shaders/Private/Nanite/Voxel/Brick.ush, строка 135 · function

```
uint GetNumBricks()
```

Возвращает результат индексирования DispatchIndirectArgs значением 3. Проверка допустимости индекса внутри оператора [] зависит от типа DispatchIndirectArgs.

AST · строки 135–138

```
137 Возвращает DispatchIndirectArgs[3]
```

<a id="sym-925803"></a>

## GetNumBlocks

Shaders/Private/Nanite/Voxel/Brick.ush, строка 140 · function

```
uint GetNumBlocks()
```

Возвращает результат индексирования DrawIndirectArgs значением 5. Проверка допустимости индекса внутри оператора [] зависит от типа DrawIndirectArgs.

AST · строки 140–143

```
142 Возвращает DrawIndirectArgs[5]
```

<a id="sym-925804"></a>

## SetDrawIndirectArgs

Shaders/Private/Nanite/Voxel/Brick.ush, строка 145 · function

```
void SetDrawIndirectArgs(uint NumBricks)
```

AST · строки 145–157

```
147 Ветка препроцессора — #if VOXEL_SCATTER // Scatter
148   Записывает в RWDrawIndirectArgs[0] значение 3 * 64
149   Записывает в RWDrawIndirectArgs[1] значение NumBricks
150   Ветка препроцессора — #else
151     Записывает в RWDrawIndirectArgs[0] значение IndexesPerBrick * BricksPerInstance
152     Записывает в RWDrawIndirectArgs[1] значение ( NumBricks + BricksPerInstance - 1 ) / BricksPerInstance
153     Записывает в RWDrawIndirectArgs[2] значение 0
154     Записывает в RWDrawIndirectArgs[3] значение 0
155     Записывает в RWDrawIndirectArgs[4] значение 0
```

<a id="sym-925805"></a>

## BlockBounds

Shaders/Private/Nanite/Voxel/RasterizeBricks.usf, строка 67 · prototype

```
BlockBounds(RootBlock,BrickMin,BrickMax)
```

Вхождение вызова · строки 67–67

```
67 В теле другой функции вызывается BlockBounds( RootBlock, BrickMin, BrickMax ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925806"></a>

## WritePixel

Shaders/Private/Nanite/Voxel/ScatterBricks.usf, строка 10 · function

```
void WritePixel(uint TriIndex,uint2 PixelPos,float DeviceZ)
```

AST · строки 10–23

```
12 Объявляет — uint DepthInt = asuint( DeviceZ );
15 Обновляет DepthInt операцией <<= с 2
18 Объявляет — uint Pixel = ( DepthInt & 0xffffff00 ) | ( TriIndex & 0xff );
22 Вызывает InterlockedMax( RWTileCount[ PixelPos ], Pixel )
```

<a id="sym-925807"></a>

## WritePixel

Shaders/Private/Nanite/Voxel/ScatterBricks.usf, строка 73 · prototype

```
WritePixel(VoxelIndex,PointPixels,DeviceZ)
```

Вхождение вызова · строки 73–73

```
73 В теле другой функции вызывается WritePixel( VoxelIndex, PointPixels, DeviceZ ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925808"></a>

## WritePixel

Shaders/Private/Nanite/Voxel/ScatterBricks.usf, строка 133 · prototype

```
WritePixel(VoxelIndex,uint2 (x,y),DeviceZ)
```

Вхождение вызова · строки 133–133

```
133 В теле другой функции вызывается WritePixel( VoxelIndex, uint2(x,y), DeviceZ ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925809"></a>

## BlockBounds

Shaders/Private/Nanite/Voxel/TileBricks.usf, строка 60 · prototype

```
BlockBounds(RootBlock,BrickMin,BrickMax)
```

Вхождение вызова · строки 60–60

```
60 В теле другой функции вызывается BlockBounds( RootBlock, BrickMin, BrickMax ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925810"></a>

## WaveInterlockedAdd_

Shaders/Private/Nanite/Voxel/TileBricks.usf, строка 148 · prototype

```
WaveInterlockedAdd_(RWDispatchIndirectArgs[3],ArrayNum,ArrayOffset)
```

[Одноимённые определения макроса](macros.md#macro-2040)

Комментарий исходника

```
Alloc space
```

<a id="sym-925811"></a>

## BlockBounds

Shaders/Private/Nanite/Voxel/TileBricks.usf, строка 245 · prototype

```
BlockBounds(RootBlock,Min,Max)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 694](symbols-0926.md#sym-925828)

<a id="sym-925812"></a>

## BlockBounds

Shaders/Private/Nanite/Voxel/Voxel.ush, строка 10 · function

```
void BlockBounds(uint2 Block,out uint3 Min,out uint3 Max)
```

AST · строки 10–31

```
17 Объявляет — const uint Low = Block.x ? Block.x : Block.y;
18 Объявляет — const uint High = Block.y ? Block.y : Block.x;
19 Записывает в Min.z значение ( firstbitlow( Low ) >> 4 ) + ( Block.x ? 0 : 2 )
20 Записывает в Max.z значение ( firstbithigh( High ) >> 4 ) + ( Block.y ? 3 : 1 )
22 Объявляет — uint Bits = Block.x | Block.y;
23 Записывает в Bits значение ( Bits | ( Bits << 16 ) )
24 Записывает в Min.y значение firstbitlow( Bits >> 16 ) >> 2
25 Записывает в Max.y значение (firstbithigh( Bits ) >> 2 ) - 4 + 1
27 Записывает в Bits значение ( Bits | ( Bits << 8 ) )
28 Записывает в Bits значение ( Bits | ( Bits << 4 ) )
29 Записывает в Min.x значение firstbitlow( Bits >> 28 )
30 Записывает в Max.x значение firstbithigh( Bits ) - 28 + 1
```

<a id="sym-925813"></a>

## InitDDA

Shaders/Private/Nanite/Voxel/Voxel.ush, строка 53 · function

```
FDDA InitDDA(FRay Ray)
```

AST · строки 53–62

```
55 Объявляет — FDDA DDA;
56 Записывает в DDA.Time значение Ray.Time
57 Записывает в DDA.IsPositive значение Ray.Direction >= 0
58 Записывает в DDA.Step значение select( DDA.IsPositive, int3( 1, 4, 16 ), -int3( 1, 4, 16 ) )
59 Записывает в DDA.VoxelIndex значение 0
60 Записывает в DDA.InvDir значение rcp( Ray.Direction )
61 Возвращает DDA
```

<a id="sym-925814"></a>

## StartDDA

Shaders/Private/Nanite/Voxel/Voxel.ush, строка 64 · function

```
void StartDDA(inout FDDA DDA,const uint Dimension,const FRay Ray)
```

AST · строки 64–75

```
66 Объявляет — float3 Position = Ray.Origin + Ray.Direction * DDA.Time[0];
67 Объявляет — int3 Voxel = floor( Position );
69 Записывает в DDA.VoxelIndex значение uint( ( Voxel.x + Voxel.y * 4 ) + Voxel.z * 16 )
70 Записывает в DDA.InvDir значение rcp( Ray.Direction )
72 Объявляет — float3 Frac = select_internal( DDA.IsPositive, Dimension, 0.0f ) - frac( Position );
74 Записывает в DDA.Next значение DDA.Time[0] + Frac * DDA.InvDir
```

<a id="sym-925815"></a>

## NextTime

Shaders/Private/Nanite/Voxel/Voxel.ush, строка 77 · function

```
float NextTime(FDDA DDA)
```

Возвращает результат min3 с аргументами  DDA.Next.x, DDA.Next.y, DDA.Next.z . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает min3( DDA.Next.x, DDA.Next.y, DDA.Next.z )
```

<a id="sym-925816"></a>

## StepDDA

Shaders/Private/Nanite/Voxel/Voxel.ush, строка 82 · function

```
void StepDDA(inout FDDA DDA,const uint Dimension)
```

AST с фрагментами · строки 82–132

```
84 Записывает в DDA.Time[0] значение NextTime( DDA )
86 Ветка препроцессора — #if 0
87   Ветка препроцессора — #if 0
88     Объявляет — bool3 bLeast = DDA.Next.xyz <= min( DDA.Next.yzx, DDA.Next.zxy );
95     Объявляет — float3 Mask = bLeast ? Dimension : 0;
96     Ветка препроцессора — #else
97       Объявляет — float3 Mask = 0;
98       Объявляет — FLATTEN if( DDA.Next.x < min( DDA.Next.y, DDA.Next.z ) )
100       Записывает в Mask.x значение Dimension
101       Объявляет — else if( DDA.Next.y < DDA.Next.z )
102       Записывает в Mask.y значение Dimension
103       Объявляет — else Mask.z = Dimension;
107   Обновляет DDA.Next операцией += с Mask * abs( DDA.InvDir )
108   Обновляет DDA.VoxelIndex операцией += с dot( Mask, DDA.Step )
109   Ветка препроцессора — #else
111     Объявляет — BRANCH if( DDA.Next.x == DDA.Time[0] )
114     Обновляет DDA.Next.x операцией += с abs( DDA.InvDir.x )
115     Обновляет DDA.VoxelIndex операцией += с DDA.Step.x
117     Операция — else { BRANCH if( DDA.Next.y == DDA.Time[0] ) { DDA.Next.y += abs( DDA.InvDir.y ); DDA.VoxelIndex += DDA.Step.y; } else { DDA.Next.z += abs( DDA.InvDir.z ); DDA.VoxelIndex += DDA.Step.z; } }
```

<a id="sym-925817"></a>

## PrefixSum64

Shaders/Private/Nanite/Voxel/Voxel.ush, строка 134 · function

```
uint PrefixSum64(uint2 Occupency,uint Index,uint Mask)
```

AST · строки 134–141

```
136 Объявляет — uint Offset;
137 Обновляет Mask операцией -= с 1
138 Записывает в Offset значение countbits( Occupency.x & ( Index < 32 ? Mask : ~0u ) )
139 Обновляет Offset операцией += с countbits( Occupency.y & ( Index < 32 ? 0 : Mask ) )
140 Возвращает Offset
```

<a id="sym-925818"></a>

## PrefixSum64

Shaders/Private/Nanite/Voxel/Voxel.ush, строка 143 · function

```
uint PrefixSum64(uint2 Occupency,uint Index)
```

AST · строки 143–147

```
145 Объявляет — uint Mask = 1u << ( Index & 31 );
146 Возвращает PrefixSum64( Occupency, Index, Mask )
```

<a id="sym-925819"></a>

## RayUnitBox

Shaders/Private/Nanite/Voxel/Voxel.ush, строка 149 · function

```
float2 RayUnitBox(FRay Ray)
```

AST · строки 149–166

```
151 Ветка препроцессора — #if 0
152   Объявляет — float3 Origin = Ray.Direction >= 0 ? -Ray.Origin : Ray.Origin;
153   Объявляет — float3 InvDir = rcp( abs( Ray.Direction ) );
154   Объявляет — float3 MinIntersection = ( Origin - 1 ) * InvDir;
155   Объявляет — float3 MaxIntersection = ( Origin + 1 ) * InvDir;
156   Ветка препроцессора — #else
157     Объявляет — float3 InvDir = rcp( Ray.Direction );
158     Объявляет — float3 Center = -Ray.Origin * InvDir;
159     Объявляет — float3 Extent = abs( InvDir );
160     Объявляет — float3 MinIntersection = Center - Extent;
161     Объявляет — float3 MaxIntersection = Center + Extent;
163 Записывает в Ray.Time[0] значение max( Ray.Time[0], max3( MinIntersection.x, MinIntersection.y, MinIntersection.z ) )
164 Записывает в Ray.Time[1] значение min( Ray.Time[1], min3( MaxIntersection.x, MaxIntersection.y, MaxIntersection.z ) )
165 Возвращает Ray.Time
```

<a id="sym-925820"></a>

## Intersect

Shaders/Private/Nanite/Voxel/Voxel.ush, строка 168 · function

```
float2 Intersect(FRay Ray,float3 BoundsCenter,float3 BoundsExtent)
```

AST · строки 168–181

```
170 Обновляет Ray.Origin операцией -= с BoundsCenter
172 Объявляет — float3 InvDir = rcp( Ray.Direction );
173 Объявляет — float3 Center = -Ray.Origin * InvDir;
174 Объявляет — float3 Extent = abs( InvDir ) * BoundsExtent;
175 Объявляет — float3 MinIntersection = Center - Extent;
176 Объявляет — float3 MaxIntersection = Center + Extent;
178 Возвращает float2( max3( MinIntersection.x, MinIntersection.y, MinIntersection.z ), min3( MaxIntersection.x, MaxIntersection.y, MaxIntersection.z ) )
```

<a id="sym-925821"></a>

## Intersect

Shaders/Private/Nanite/Voxel/Voxel.ush, строка 183 · function

```
float2 Intersect(FRay Ray,float3 Bounds[2])
```

AST · строки 183–195

```
185 Объявляет — float3 InvDir = rcp( Ray.Direction );
186 Объявляет — float3 PlaneIntersect0 = ( Bounds[0] - Ray.Origin ) * InvDir;
187 Объявляет — float3 PlaneIntersect1 = ( Bounds[1] - Ray.Origin ) * InvDir;
188 Объявляет — float3 MinIntersection = min( PlaneIntersect0, PlaneIntersect1 );
189 Объявляет — float3 MaxIntersection = max( PlaneIntersect0, PlaneIntersect1 );
191 Записывает в Ray.Time[0] значение max( Ray.Time[0], max3( MinIntersection.x, MinIntersection.y, MinIntersection.z ) )
192 Записывает в Ray.Time[1] значение min( Ray.Time[1], min3( MaxIntersection.x, MaxIntersection.y, MaxIntersection.z ) )
194 Возвращает Ray.Time
```

<a id="sym-925822"></a>

## RayCastBrick_L1

Shaders/Private/Nanite/Voxel/Voxel.ush, строка 207 · function

```
float RayCastBrick_L1(FRay Ray,uint BrickOffset,inout FRayCastCounters Counters)
```

AST с фрагментами · строки 207–298

```
209 Объявляет — const float Epsilon = 1e-4;
211 Объявляет — uint2 NodeBlock = BlockBuffer.Load2( 8 * BrickOffset );
213 Обновляет Ray.Time операцией += с float2( Epsilon, -Epsilon )
215 Обновляет Ray.Origin операцией *= с 4
216 Обновляет Ray.Direction операцией *= с 4
218 Объявляет — FDDA DDA = InitDDA( Ray );
219 Вызывает StartDDA( DDA, 1, Ray )
221 Цикл с условием — while( DDA.Time[0] < DDA.Time[1] && Counters.Tests <= 4*3 )
223   Операция — Counters.Tests++
225   Объявляет — uint VoxelMask = 1u << ( DDA.VoxelIndex & 31 );
226   Объявляет — bool bVoxelExists = ( DDA.VoxelIndex < 32 ? NodeBlock.x : NodeBlock.y ) & VoxelMask;
228   Если ( bVoxelExists )
230     Возвращает DDA.Time[0]
231     Ветка препроцессора — #if 0
232       Ветка препроцессора — #if 0
233         Объявляет — uint ValuesOffset = 2;
234         Записывает в ValuesOffset значение countbits( RootBlock.x )
235         Обновляет ValuesOffset операцией += с countbits( RootBlock.y )
237         Объявляет — uint BlockOffset = PrefixSum64( NodeBlock, VoxelIndex, VoxelMask );
240       Объявляет — float2 Time = { DDA.Time[0], NextTime( DDA ) };
245       Объявляет — float Value[2];
246       Записывает в Value[0] значение DistValues.SampleLevel( View.SharedBilinearClampedSampler, Ray.Origin + Ray.Direction * Time[0], 0 ) - 0.5
247       Записывает в Value[1] значение DistValues.SampleLevel( View.SharedBilinearClampedSampler, Ray.Origin + Ray.Direction * Time[1], 0 ) - 0.5
251       Если ( Value[1] < 0 )
253         Записывает в Ray.Time[0] значение Time[0] + ( Time[1] - Time[0] ) * Value[0] / ( Value[0] - Value[1] )
254         Возвращает true
259   Операция — Counters.Steps++
260   Ветка препроцессора — #if 1
261     Вызывает StepDDA( DDA, 1 )
262     Ветка препроцессора — #elif 1
263       Записывает в DDA.Time[0] значение NextTime( DDA )
265       Если ( DDA.Time[0] >= DDA.Time[1] )
266         Выходит из ближайшего цикла или switch — break;
268       Объявляет — bool3 bLeast = DDA.Next.xyz <= min( DDA.Next.yzx, DDA.Next.zxy );
269       Объявляет — float3 Mask = bLeast;
271       Обновляет DDA.Next операцией += с Mask * abs( DDA.InvDir )
272       Обновляет DDA.VoxelIndex операцией += с dot( Mask, DDA.Step )
273       Ветка препроцессора — #else
275         Записывает в DDA.Time[0] значение NextTime( DDA )
277         Объявляет — FLATTEN if( DDA.Next.x < DDA.Next.y && DDA.Next.x < DDA.Next.z )
280         Обновляет DDA.Next.x операцией += с abs( DDA.InvDir.x )
281         Обновляет DDA.VoxelIndex операцией += с DDA.Step.x
283         Объявляет — else if( DDA.Next.y < DDA.Next.z )
285         Обновляет DDA.Next.y операцией += с abs( DDA.InvDir.y )
286         Обновляет DDA.VoxelIndex операцией += с DDA.Step.y
288         Операция — else { DDA.Next.z += abs( DDA.InvDir.z )
291         Обновляет DDA.VoxelIndex операцией += с DDA.Step.z
293     Фрагмент с неоднозначным синтаксисом — }
297 Возвращает Ray.Time[1] + 1.0
```

<a id="sym-925823"></a>

## RayCastBrick_L1_YZ

Shaders/Private/Nanite/Voxel/Voxel.ush, строка 301 · function

```
float RayCastBrick_L1_YZ(FRay Ray,uint BrickOffset,inout FRayCastCounters Counters)
```

AST с фрагментами · строки 301–369

```
303 Объявляет — const float Epsilon = 1e-4;
305 Объявляет — uint2 NodeBlock = BlockBuffer.Load2( 8 * BrickOffset );
307 Обновляет Ray.Time операцией += с float2( Epsilon, -Epsilon )
309 Обновляет Ray.Origin операцией *= с 4
310 Обновляет Ray.Direction операцией *= с 4
312 Объявляет — FDDA DDA = InitDDA( Ray );
315 Объявляет — float3 Position = Ray.Origin + Ray.Direction * DDA.Time[0];
316 Объявляет — float3 Voxel = floor( Position );
318 Записывает в DDA.VoxelIndex значение uint( Voxel.y + Voxel.z * 4 ) << 2
319 Записывает в DDA.Next значение DDA.Time[0] + ( ( Voxel + DDA.IsPositive ) - Position ) * DDA.InvDir
321 Цикл с условием — while( DDA.Time[0] < DDA.Time[1] && Counters.Tests <= 4*3 )
323   Операция — Counters.Tests++
325   Объявляет — float ColumnTime0 = DDA.Time[0];
326   Объявляет — float ColumnTime1 = min( DDA.Next.y, DDA.Next.z );
328   Объявляет — float ColumnX0 = Ray.Origin.x + Ray.Direction.x * ColumnTime0;
329   Объявляет — float ColumnX1 = Ray.Origin.x + Ray.Direction.x * ColumnTime1;
331   Объявляет — uint x0 = uint( clamp( floor( ColumnX0 ), 0, 4 ) );
332   Объявляет — uint x1 = uint( clamp( ceil( ColumnX1 ), 0, 4 ) );
333   Объявляет — uint Mask0 = ( 0b1111u << x0 ) & 0b1111u;
334   Объявляет — uint Mask1 = ( 0b1111u << x1 ) & 0b1111u;
335   Объявляет — uint LineMask = Mask0 & ~Mask1;
337   Объявляет — uint RayMask = LineMask << ( DDA.VoxelIndex & 31 );
338   Объявляет — uint HitMask = ( DDA.VoxelIndex < 32 ? NodeBlock.x : NodeBlock.y ) & RayMask;
339   Если ( HitMask )
341     Если ( DDA.IsPositive.x )
342       Обновляет HitMask операцией ^= с HitMask - 1
343     Объявляет — uint HitIndex = firstbithigh( HitMask );
345     Возвращает DDA.Time[0]
348   Операция — Counters.Steps++
352   Записывает в DDA.Time[0] значение min( DDA.Next.y, DDA.Next.z )
354   Объявляет — FLATTEN if( DDA.Next.y < DDA.Next.z )
357   Обновляет DDA.Next.y операцией += с abs( DDA.InvDir.y )
358   Обновляет DDA.VoxelIndex операцией += с DDA.Step.y
360   Операция — else { DDA.Next.z += abs( DDA.InvDir.z )
363   Обновляет DDA.VoxelIndex операцией += с DDA.Step.z
```

<a id="sym-925824"></a>

## RayCastBrick_L2_Flat

Shaders/Private/Nanite/Voxel/Voxel.ush, строка 372 · function

```
float RayCastBrick_L2_Flat(FRay Ray,uint BrickOffset,inout FRayCastCounters Counters)
```

AST · строки 372–497

```
374 Объявляет — const float Epsilon = 1e-4;
376 Объявляет — uint2 RootBlock = BlockBuffer.Load2( 8 * BrickOffset );
378 Обновляет Ray.Time операцией += с float2( Epsilon, -Epsilon )
380 Обновляет Ray.Origin операцией *= с 16
381 Обновляет Ray.Direction операцией *= с 16
383 Ветка препроцессора — #if 0
384   Объявляет — FDDA DDA = InitDDA( Ray );
385   Вызывает StartDDA( DDA, 1, Ray )
386   Ветка препроцессора — #else
387     Объявляет — FDDA DDA;
388     Записывает в DDA.Time значение Ray.Time
389     Записывает в DDA.IsPositive значение Ray.Direction >= 0
390     Записывает в DDA.Step значение select( DDA.IsPositive, int3( 1, 4, 16 ), -int3( 1, 4, 16 ) )
391     Записывает в DDA.InvDir значение rcp( Ray.Direction )
393     Объявляет — float3 Position = Ray.Origin + Ray.Direction * DDA.Time[0];
395     Объявляет — uint3 Voxel = Position;
397     Объявляет — float3 DDA_Sign = select( DDA.IsPositive, 1.0, -1.0 );
404     Записывает в DDA.Next значение DDA.Time[0] + ( ( Voxel - Position + 0.5 ) * DDA_Sign + 0.5 ) * abs( DDA.InvDir )
407 Объявляет — const uint MaxTests = 3*16 + 3*4;
408 Цикл с условием — while( DDA.Time[0] < DDA.Time[1] && Counters.Tests <= 4*3 )
410   Объявляет — uint BlockIndex;
411   Объявляет — uint BlockMask;
412   Объявляет — bool bBlockExists;
414   Тело цикла — do
416     Операция — Counters.Tests++
418     Объявляет — uint3 BlockPos = Voxel >> 2;
419     Записывает в BlockIndex значение BlockPos.x + BlockPos.y * 4 + BlockPos.z * 16
420     Записывает в BlockMask значение 1u << ( BlockIndex & 31 )
422     Записывает в bBlockExists значение ( BlockIndex < 32 ? RootBlock.x : RootBlock.y ) & BlockMask
424     Если ( bBlockExists )
425       Выходит из ближайшего цикла или switch — break;
427     Записывает в DDA.Time[0] значение NextTime( DDA )
429     Если ( DDA.Time[0] >= DDA.Time[1] )
430       Выходит из ближайшего цикла или switch — break;
432     Операция — Counters.Steps++
434     Объявляет — float3 VoxelPos = Voxel & 3;
435     Объявляет — float3 Step4 = select( DDA.IsPositive, 3.0 - VoxelPos, VoxelPos );
436     Объявляет — float3 Next = DDA.Next + abs( DDA.InvDir ) * Step4;
438     Объявляет — float3 Step = floor( 1.0 + ( min3( Next.x, Next.y, Next.z ) - DDA.Next ) * abs( Ray.Direction ) );
440     Обновляет DDA.Next операцией += с Step * abs( DDA.InvDir )
441     Обновляет Voxel операцией += с Step * DDA_Sign
414   Условие продолжения — ( DDA.Time[0] < DDA.Time[1] && Counters.Tests <= MaxTests )
445   Если ( !bBlockExists )
446     Выходит из ближайшего цикла или switch — break;
448   Ветка препроцессора — #if 1
449     Возвращает DDA.Time[0]
450     Ветка препроцессора — #else
451       Объявляет — float3 VoxelPos = Voxel & 3;
452       Объявляет — float3 Next = DDA.Next + abs( DDA.InvDir ) * select( DDA.IsPositive, 3.0 - VoxelPos, VoxelPos );
454       Объявляет — float LeafEnd = min3( Next.x, Next.y, Next.z );
455       Записывает в LeafEnd значение min( LeafEnd, DDA.Time[1] )
457       Объявляет — uint BlockOffset = PrefixSum64( RootBlock, BlockIndex, BlockMask );
458       Объявляет — uint2 NodeBlock = BlockBuffer.Load2( 8 * ( BrickOffset + 1 + BlockOffset ) );
461       Операция — Counters.StepIn++
463       Тело цикла — do
465         Операция — Counters.Tests++
467         Объявляет — uint3 VoxelPos = Voxel & 3;
468         Объявляет — uint VoxelIndex = uint( VoxelPos.x + VoxelPos.y * 4 + VoxelPos.z * 16 );
469         Объявляет — uint VoxelMask = 1u << ( VoxelIndex & 31 );
471         Объявляет — bool bVoxelExists = ( VoxelIndex < 32 ? NodeBlock.x : NodeBlock.y ) & VoxelMask;
472         Если ( bVoxelExists )
474           Записывает в Counters.Tests значение -Counters.Tests
475           Возвращает DDA.Time[0]
479         Операция — Counters.Steps++
481         Записывает в DDA.Time[0] значение NextTime( DDA )
486         Объявляет — bool3 bLeast = DDA.Next.xyz <= min( DDA.Next.yzx, DDA.Next.zxy );
487         Объявляет — float3 Step = bLeast;
489         Обновляет DDA.Next операцией += с Step * abs( DDA.InvDir )
490         Обновляет Voxel операцией += с Step * DDA_Sign
463       Условие продолжения — ( DDA.Time[0] < LeafEnd && Counters.Tests <= MaxTests )
496 Возвращает Ray.Time[1] + 1.0
```

<a id="sym-925825"></a>

## RayCastBrick_L2

Shaders/Private/Nanite/Voxel/Voxel.ush, строка 500 · function

```
float RayCastBrick_L2(FRay Ray,uint BrickOffset,inout FRayCastCounters Counters)
```

AST · строки 500–588

```
502 Объявляет — const float Epsilon = 1e-4;
504 Объявляет — bool bRoot = true;
506 Объявляет — uint2 RootBlock = BlockBuffer.Load2( 8 * BrickOffset );
507 Объявляет — uint2 NodeBlock = RootBlock;
509 Обновляет Ray.Time операцией += с float2( Epsilon, -Epsilon )
511 Объявляет — const uint RootShift = 0;
513 Обновляет Ray.Origin операцией *= с 4u << RootShift
514 Обновляет Ray.Direction операцией *= с 4u << RootShift
516 Объявляет — FDDA RootDDA;
518 Объявляет — FDDA DDA = InitDDA( Ray );
519 Вызывает StartDDA( DDA, 1u << RootShift, Ray )
521 Объявляет — const uint MaxTests = 3*16 + 3*4;
522 Цикл с условием — while( DDA.Time[0] < DDA.Time[1] && Counters.Tests <= MaxTests )
524   Операция — Counters.Tests++
526   Объявляет — uint VoxelMask = 1u << ( DDA.VoxelIndex & 31 );
527   Объявляет — bool bVoxelExists = ( DDA.VoxelIndex < 32 ? NodeBlock.x : NodeBlock.y ) & VoxelMask;
529   Если ( bVoxelExists )
531     Если ( bRoot )
534       Операция — Counters.StepIn++
536       Записывает в RootDDA значение DDA
538       Записывает в bRoot значение false
540       Объявляет — uint BlockOffset = PrefixSum64( RootBlock, DDA.VoxelIndex, VoxelMask );
541       Записывает в NodeBlock значение BlockBuffer.Load2( 8 * ( BrickOffset + 1 + BlockOffset ) )
543       Записывает в DDA.Time[1] значение NextTime( DDA )
544       Обновляет DDA.Time операцией += с float2( Epsilon, -Epsilon )
546       Объявляет — FRay LocalRay = Ray;
548       Обновляет LocalRay.Origin.x операцией -= с ( DDA.VoxelIndex >> 0 ) & 3
549       Обновляет LocalRay.Origin.y операцией -= с ( DDA.VoxelIndex >> 2 ) & 3
550       Обновляет LocalRay.Origin.z операцией -= с ( DDA.VoxelIndex >> 4 ) & 3
551       Обновляет LocalRay.Origin операцией *= с 4
552       Обновляет LocalRay.Direction операцией *= с 4
554       Вызывает StartDDA( DDA, 1, LocalRay )
556     Иначе
558       Возвращает DDA.Time[0]
561   Иначе
563     Операция — Counters.Steps++
564     Вызывает StepDDA( DDA, bRoot ? (1u << RootShift) : 1u )
567   Если ( DDA.Time[0] >= DDA.Time[1] && !bRoot )
570     Операция — Counters.StepOut++
572     Записывает в bRoot значение true
573     Записывает в NodeBlock значение RootBlock
574     Записывает в DDA.Time[1] значение Ray.Time[1]
575     Ветка препроцессора — #if 0
576       Вызывает StartDDA( DDA, (1u << RootShift), Ray )
577       Ветка препроцессора — #else
578         Записывает в DDA.InvDir значение rcp( Ray.Direction )
579         Записывает в DDA.VoxelIndex значение RootDDA.VoxelIndex
580         Записывает в DDA.Next значение RootDDA.Next
582         Вызывает StepDDA( DDA, 1u << RootShift )
587 Возвращает Ray.Time[1] + 1.0
```

<a id="sym-925826"></a>

## StartDDA2

Shaders/Private/Nanite/Voxel/Voxel.ush, строка 591 · function

```
void StartDDA2(inout FDDA DDA,const float Scale,const FRay Ray)
```

AST · строки 591–598

```
593 Объявляет — float3 Position = Ray.Origin + Ray.Direction * DDA.Time[0];
594 Объявляет — float3 Voxel = floor( Position / Scale );
596 Записывает в DDA.VoxelIndex значение uint( ( Voxel.x + Voxel.y * 4 ) + Voxel.z * 16 )
597 Записывает в DDA.Next значение DDA.Time[0] + ( ( Voxel + DDA.IsPositive ) * Scale - Position ) * DDA.InvDir
```

<a id="sym-925827"></a>

## StepDDA2

Shaders/Private/Nanite/Voxel/Voxel.ush, строка 600 · function

```
void StepDDA2(inout FDDA DDA,const float Scale)
```

AST с фрагментами · строки 600–618

```
602 Объявляет — FLATTEN if( DDA.Next.x < min( DDA.Next.y, DDA.Next.z ) )
605 Обновляет DDA.Next.x операцией += с abs( DDA.InvDir.x ) * Scale
606 Обновляет DDA.VoxelIndex операцией += с DDA.Step.x
608 Объявляет — else if( DDA.Next.y < DDA.Next.z )
610 Обновляет DDA.Next.y операцией += с abs( DDA.InvDir.y ) * Scale
611 Обновляет DDA.VoxelIndex операцией += с DDA.Step.y
613 Операция — else { DDA.Next.z += abs( DDA.InvDir.z ) * Scale
616 Обновляет DDA.VoxelIndex операцией += с DDA.Step.z
```

<a id="sym-925828"></a>

## RayCastBrick_L2_WhileWhile

Shaders/Private/Nanite/Voxel/Voxel.ush, строка 621 · function

```
float RayCastBrick_L2_WhileWhile(FRay Ray,uint BrickOffset,inout FRayCastCounters Counters)
```

AST · строки 621–744

```
623 Объявляет — const float Epsilon = 1e-4;
625 Объявляет — uint2 RootBlock = BlockBuffer.Load2( 8 * BrickOffset );
627 Обновляет Ray.Time операцией += с float2( Epsilon, -Epsilon )
629 Обновляет Ray.Origin операцией *= с 16
630 Обновляет Ray.Direction операцией *= с 16
632 Ветка препроцессора — #if 0
633   Объявляет — FDDA DDA = InitDDA( Ray );
634   Вызывает StartDDA( DDA, 1, Ray )
635   Ветка препроцессора — #else
636     Объявляет — FDDA DDA;
637     Записывает в DDA.Time значение Ray.Time
638     Записывает в DDA.IsPositive значение Ray.Direction >= 0
639     Записывает в DDA.Step значение select( DDA.IsPositive, int3( 1, 4, 16 ), -int3( 1, 4, 16 ) )
640     Записывает в DDA.InvDir значение rcp( Ray.Direction )
643 Вызывает StartDDA2( DDA, 4, Ray )
645 Объявляет — const uint MaxTests = 3*16 + 3*4;
646 Цикл с условием — while( DDA.Time[0] < DDA.Time[1] && Counters.Tests <= MaxTests )
648   Объявляет — uint BlockMask;
649   Объявляет — bool bBlockExists;
653   Тело цикла — do
655     Операция — Counters.Tests++
657     Записывает в BlockMask значение 1u << ( DDA.VoxelIndex & 31 )
658     Записывает в bBlockExists значение ( DDA.VoxelIndex < 32 ? RootBlock.x : RootBlock.y ) & BlockMask
660     Если ( bBlockExists )
661       Выходит из ближайшего цикла или switch — break;
663     Записывает в DDA.Time[0] значение NextTime( DDA )
665     Если ( DDA.Time[0] >= DDA.Time[1] )
666       Выходит из ближайшего цикла или switch — break;
668     Вызывает StepDDA2( DDA, 4 )
669     Операция — Counters.Steps++
653   Условие продолжения — ( DDA.Time[0] < DDA.Time[1] && Counters.Tests <= MaxTests )
673   Если ( !bBlockExists )
674     Выходит из ближайшего цикла или switch — break;
678   Объявляет — uint BlockOffset = PrefixSum64( RootBlock, DDA.VoxelIndex, BlockMask );
679   Объявляет — uint2 NodeBlock = BlockBuffer.Load2( 8 * ( BrickOffset + 1 + BlockOffset ) );
681   Обновляет DDA.Time[0] операцией += с Epsilon
682   Записывает в DDA.Time[1] значение NextTime( DDA ) - Epsilon * 2
684   Объявляет — uint RootIndex = DDA.VoxelIndex;
685   Объявляет — float3 RootNext = DDA.Next;
687   Ветка препроцессора — #if 0
688     Объявляет — FRay LocalRay = Ray;
689     Обновляет LocalRay.Origin.x операцией -= с ( DDA.VoxelIndex << 2 ) & 12
690     Обновляет LocalRay.Origin.y операцией -= с ( DDA.VoxelIndex >> 0 ) & 12
691     Обновляет LocalRay.Origin.z операцией -= с ( DDA.VoxelIndex >> 2 ) & 12
693     Объявляет — uint3 Min, Max;
694     Вызывает BlockBounds( NodeBlock, Min, Max )
695     Объявляет — float3 Bounds[2] = { Min, Max };
697     Записывает в DDA.Time значение Intersect( LocalRay, Bounds )
698     Обновляет DDA.Time операцией += с float2( Epsilon, -Epsilon )
700     Вызывает StartDDA2( DDA, 1, LocalRay )
701     Ветка препроцессора — #else
702       Объявляет — float3 Position = Ray.Origin + Ray.Direction * DDA.Time[0];
703       Объявляет — uint3 Voxel = int3( Position ) & 3;
705       Записывает в DDA.VoxelIndex значение uint( ( Voxel.x + Voxel.y * 4 ) + Voxel.z * 16 )
706       Записывает в DDA.Next значение DDA.Time[0] + ( DDA.IsPositive - frac( Position ) ) * DDA.InvDir
710   Операция — Counters.StepIn++
712   Тело цикла — do
714     Операция — Counters.Tests++
716     Объявляет — uint VoxelMask = 1u << ( DDA.VoxelIndex & 31 );
717     Объявляет — bool bVoxelExists = ( DDA.VoxelIndex < 32 ? NodeBlock.x : NodeBlock.y ) & VoxelMask;
719     Если ( bVoxelExists )
720       Возвращает DDA.Time[0]
722     Записывает в DDA.Time[0] значение NextTime( DDA )
724     Если ( DDA.Time[0] >= DDA.Time[1] )
725       Выходит из ближайшего цикла или switch — break;
727     Вызывает StepDDA2( DDA, 1 )
728     Операция — Counters.Steps++
712   Условие продолжения — ( DDA.Time[0] < DDA.Time[1] && Counters.Tests <= MaxTests )
733   Операция — Counters.StepOut++
735   Записывает в DDA.Time[1] значение Ray.Time[1]
736   Записывает в DDA.VoxelIndex значение RootIndex
737   Записывает в DDA.Next значение RootNext
739   Вызывает StepDDA2( DDA, 4 )
740   Операция — Counters.Steps++
743 Возвращает Ray.Time[1] + 1.0
```

<a id="sym-925829"></a>

## RayCastBrick_L2_WhileIf

Shaders/Private/Nanite/Voxel/Voxel.ush, строка 748 · function

```
float RayCastBrick_L2_WhileIf(FRay Ray,uint BrickOffset,inout FRayCastCounters Counters)
```

AST · строки 748–836

```
750 Объявляет — const float Epsilon = 1e-4;
752 Объявляет — bool bRoot = true;
754 Объявляет — uint2 RootBlock = BlockBuffer.Load2( 8 * BrickOffset );
755 Объявляет — uint2 NodeBlock = RootBlock;
757 Обновляет Ray.Time операцией += с float2( Epsilon, -Epsilon )
759 Обновляет Ray.Origin операцией *= с 4
760 Обновляет Ray.Direction операцией *= с 4
762 Объявляет — FDDA DDA = InitDDA( Ray );
763 Вызывает StartDDA( DDA, 4, Ray )
765 Объявляет — const uint MaxTests = 3*16 + 3*4;
766 Цикл с условием — while( DDA.Time[0] < DDA.Time[1] && Counters.Tests <= MaxTests )
768   Объявляет — uint VoxelIndex;
769   Объявляет — uint VoxelMask;
770   Объявляет — bool bVoxelExists;
772   Тело цикла — do
774     Операция — Counters.Tests++
776     Записывает в VoxelIndex значение DDA.VoxelIndex
778     Записывает в VoxelMask значение 1u << ( DDA.VoxelIndex & 31u )
780     Записывает в bVoxelExists значение ( VoxelIndex < 32 ? NodeBlock.x : NodeBlock.y ) & VoxelMask
782     Если ( bVoxelExists )
783       Выходит из ближайшего цикла или switch — break;
785     Операция — Counters.Steps++
786     Вызывает StepDDA( DDA, bRoot ? 4 : 1 )
772   Условие продолжения — ( DDA.Time[0] < DDA.Time[1] && Counters.Tests <= MaxTests )
790   Если ( bVoxelExists )
792     Если ( bRoot )
795       Операция — Counters.StepIn++
797       Записывает в bRoot значение false
799       Объявляет — uint BlockOffset = PrefixSum64( RootBlock, VoxelIndex, VoxelMask );
800       Записывает в NodeBlock значение BlockBuffer.Load2( 8 * ( BrickOffset + 1 + BlockOffset ) )
802       Записывает в DDA.Time[1] значение NextTime( DDA )
803       Обновляет DDA.Time операцией += с float2( Epsilon, -Epsilon )
805       Объявляет — FRay LocalRay = Ray;
807       Обновляет LocalRay.Origin.x операцией -= с ( VoxelIndex >> 0 ) & 3
808       Обновляет LocalRay.Origin.y операцией -= с ( VoxelIndex >> 2 ) & 3
809       Обновляет LocalRay.Origin.z операцией -= с ( VoxelIndex >> 4 ) & 3
810       Обновляет LocalRay.Origin операцией *= с 4
811       Обновляет LocalRay.Direction операцией *= с 4
813       Вызывает StartDDA( DDA, 1, LocalRay )
815     Иначе
817       Записывает в Counters.Tests значение -Counters.Tests
818       Выходит из ближайшего цикла или switch — break;
822   Если ( DDA.Time[0] >= DDA.Time[1] && !bRoot )
825     Операция — Counters.StepOut++
827     Записывает в bRoot значение true
828     Записывает в NodeBlock значение RootBlock
829     Записывает в DDA.Time[1] значение Ray.Time[1]
831     Вызывает StartDDA( DDA, 4, Ray )
835 Возвращает DDA.Time[0]
```

<a id="sym-925830"></a>

## UpdateNeuralProfileSourceType

Shaders/Private/NeuralPostProcessCommon.usf, строка 33 · function

```
void UpdateNeuralProfileSourceType(int InputSourceType)
```

AST · строки 33–38

```
35 Ветка препроцессора — #if MATERIAL_NEURAL_POST_PROCESS && NEURAL_POSTPROCESS_PREPASS
36   Записывает в NeuralSourceType[0] значение InputSourceType
```

<a id="sym-925831"></a>

## SaveToNeuralBuffer

Shaders/Private/NeuralPostProcessCommon.usf, строка 42 · function

```
void SaveToNeuralBuffer(int Batch,int StartChannel,float2 BufferWH,float3 Value)
```

AST · строки 42–69

```
44 Ветка препроцессора — #if MATERIAL_NEURAL_POST_PROCESS && NEURAL_POSTPROCESS_PREPASS
45   Объявляет — float2 HWIndex = BufferWH.yx * InputNeuralBufferDimension.zw - 0.5f;
48   Объявляет — const int IX = (int)clamp(HWIndex.y, 0, InputNeuralBufferDimension.w - 1);
49   Объявляет — const int IY = (int)clamp(HWIndex.x, 0, InputNeuralBufferDimension.z - 1);
51   Объявляет — int BufferHeight = InputNeuralBufferDimension.z;
52   Объявляет — int BufferWidth = InputNeuralBufferDimension.w;
53   Объявляет — int BufferGridSize = BufferHeight * BufferWidth;
54   Объявляет — int NumChannels = InputNeuralBufferDimension.y;
55   Объявляет — int BatchSize = NumChannels * BufferGridSize;
57   Объявляет — int Idx = (Batch * BatchSize + StartChannel * BufferGridSize + IY * BufferWidth + IX);
58   Объявляет — int Offset = BufferGridSize;
61   Записывает в InputNeuralBuffer[Idx] значение Value[0]
62   Объявляет — const int MaxOffset = min(3, InputNeuralBufferDimension.y - StartChannel) - 1;
63   Цикл — for (int i = 1; i <= MaxOffset; ++i)
65     Записывает в InputNeuralBuffer[Idx + i * Offset] значение Value[i]
```

<a id="sym-925832"></a>

## ReadFromNeuralBuffer

Shaders/Private/NeuralPostProcessCommon.usf, строка 71 · function

```
void ReadFromNeuralBuffer(int Batch,int StartChannel,float2 BufferWH,inout float3 Value)
```

AST · строки 71–98

```
73 Ветка препроцессора — #if MATERIAL_NEURAL_POST_PROCESS && MATERIAL_NEURAL_POST_PROCESS
74   Объявляет — float2 HWIndex = BufferWH.yx * OutputNeuralBufferDimension.zw - 0.5f;
77   Объявляет — const int IX = (int)clamp(HWIndex.y, 0, OutputNeuralBufferDimension.w - 1);
78   Объявляет — const int IY = (int)clamp(HWIndex.x, 0, OutputNeuralBufferDimension.z - 1);
80   Объявляет — int BufferHeight = OutputNeuralBufferDimension.z;
81   Объявляет — int BufferWidth = OutputNeuralBufferDimension.w;
82   Объявляет — int BufferGridSize = BufferHeight * BufferWidth;
83   Объявляет — int NumChannels = OutputNeuralBufferDimension.y;
84   Объявляет — int BatchSize = NumChannels * BufferGridSize;
86   Объявляет — int Idx = (Batch * BatchSize + StartChannel * BufferGridSize + IY * BufferWidth + IX);
87   Объявляет — int Offset = BufferGridSize;
90   Объявляет — const int MaxOffset = min(3, OutputNeuralBufferDimension.y- StartChannel) - 1;
91   Цикл — for (int i = 0; i <= MaxOffset; ++i)
93     Записывает в Value[i] значение OutputNeuralBuffer[Idx + i * Offset]
95   Ветка препроцессора — #else
96     Записывает в Value значение 0
```

<a id="sym-925833"></a>

## GetTriangleIndices

Shaders/Private/OIT/OITSorting.usf, строка 43 · function

```
FTriIndex GetTriangleIndices(uint InPrimitiveId,uint InFirstIndex,uint InPrimitiveType)
```

AST · строки 43–60

```
45 Объявляет — FTriIndex Out = (FTriIndex)0;
46 Если (InPrimitiveType == PRIMITIVE_TRILIST)
48   Записывает в Out.I0 значение InFirstIndex + InPrimitiveId * 3
49   Записывает в Out.I1 значение Out.I0 + 1
50   Записывает в Out.I2 значение Out.I0 + 2
52 Иначе
52   Если (InPrimitiveType == PRIMITIVE_TRISTRIP)
54     Записывает в Out.I0 значение (InFirstIndex < 3 || InPrimitiveId < 1) ? InPrimitiveId : InPrimitiveId + 2
55     Записывает в Out.I1 значение Out.I0 + 1
56     Записывает в Out.I2 значение Out.I0 + 2
59 Возвращает Out
```

<a id="sym-925834"></a>

## IsValid

Shaders/Private/OIT/OITSorting.usf, строка 62 · function

```
bool IsValid(FTriIndex InTri,uint InNumIndices)
```

AST · строки 62–65

```
64 Возвращает InTri.I0 < InNumIndices && InTri.I1 < InNumIndices && InTri.I2 < InNumIndices
```

<a id="sym-925835"></a>

## PackSliceAndOffset

Shaders/Private/OIT/OITSorting.usf, строка 71 · function

```
FPackedSliceAndOffset PackSliceAndOffset(uint InSliceIndex,uint InLocalOffset)
```

AST · строки 71–78

```
73 Ветка препроцессора — #if ENCODING_TYPE
74   Возвращает (InLocalOffset & 0xFFFFFF) | ((InSliceIndex&0xFF) << 24)
75   Ветка препроцессора — #else
76     Возвращает uint2(InSliceIndex, InLocalOffset)
```

<a id="sym-925836"></a>

## UnpackSliceAndOffset

Shaders/Private/OIT/OITSorting.usf, строка 80 · function

```
void UnpackSliceAndOffset(FPackedSliceAndOffset In,inout uint OutSliceIndex,inout uint OutLocalOffset)
```

AST · строки 80–89

```
82 Ветка препроцессора — #if ENCODING_TYPE
83   Записывает в OutSliceIndex значение (In>>24) & 0xFF
84   Записывает в OutLocalOffset значение In & 0xFFFFFF
85   Ветка препроцессора — #else
86     Записывает в OutSliceIndex значение In.x
87     Записывает в OutLocalOffset значение In.y
```

<a id="sym-925837"></a>

## AddDebugInfo

Shaders/Private/OIT/OITSorting.usf, строка 107 · function

```
void AddDebugInfo(RWBuffer<uint> InDebugData,FOITDebugData In)
```

AST · строки 107–121

```
109 Объявляет — uint Index = 0;
110 Вызывает InterlockedAdd(InDebugData[0], 1, Index)
112 Объявляет — const uint Index3 = 1 + Index * 7u;
113 Записывает в InDebugData[Index3 + 0] значение In.PrimitiveCount
114 Записывает в InDebugData[Index3 + 1] значение In.Type
115 Записывает в InDebugData[Index3 + 2] значение In.SizeInBytes
117 Записывает в InDebugData[Index3 + 3] значение In.FirstIndex
118 Записывает в InDebugData[Index3 + 4] значение In.BaseVertexIndex
119 Записывает в InDebugData[Index3 + 5] значение In.MinVertexIndex
120 Записывает в InDebugData[Index3 + 6] значение In.MaxVertexIndex
```

<a id="sym-925838"></a>

## GetDebugInfoCount

Shaders/Private/OIT/OITSorting.usf, строка 123 · function

```
uint GetDebugInfoCount(Buffer<uint> InDebugData)
```

Возвращает результат индексирования InDebugData значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа InDebugData.

AST · строки 123–126

```
125 Возвращает InDebugData[0]
```

<a id="sym-925839"></a>

## GetDebugInfo

Shaders/Private/OIT/OITSorting.usf, строка 128 · function

```
FOITDebugData GetDebugInfo(Buffer<uint> InDebugData,uint Index)
```

AST · строки 128–146

```
130 Объявляет — FOITDebugData Out = (FOITDebugData)0;
131 Если (Index < InDebugData[0])
133   Объявляет — const uint Index3 = 1 + Index * 7u;
134   Записывает в Out.Index значение Index
135   Записывает в Out.PrimitiveCount значение InDebugData[Index3 + 0]
136   Записывает в Out.Type значение InDebugData[Index3 + 1]
137   Записывает в Out.SizeInBytes значение InDebugData[Index3 + 2]
139   Записывает в Out.FirstIndex значение InDebugData[Index3 + 3]
140   Записывает в Out.BaseVertexIndex значение InDebugData[Index3 + 4]
141   Записывает в Out.MinVertexIndex значение InDebugData[Index3 + 5]
142   Записывает в Out.MaxVertexIndex значение InDebugData[Index3 + 6]
145 Возвращает Out
```

<a id="sym-925840"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/OIT/OITSorting.usf, строка 201 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-925841"></a>

## AddLineTriangleWS

Shaders/Private/OIT/OITSorting.usf, строка 233 · prototype

```
AddLineTriangleWS(Ctx,WP0,WP1,WP2,TriColor)
```

Вхождение вызова · строки 233–233

```
233 В теле другой функции вызывается AddLineTriangleWS(Ctx, WP0, WP1, WP2, TriColor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925842"></a>

## AddAABBWS

Shaders/Private/OIT/OITSorting.usf, строка 243 · prototype

```
AddAABBWS(WorldBound_Min,WorldBound_Max,ColorYellow)
```

Вхождение вызова · строки 243–243

```
243 В теле другой функции вызывается AddAABBWS(WorldBound_Min, WorldBound_Max, ColorYellow). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925843"></a>

## AddOBBWS

Shaders/Private/OIT/OITSorting.usf, строка 244 · prototype

```
AddOBBWS(ViewBound_Min,ViewBound_Max,ColorCyan,ViewToWorld)
```

Вхождение вызова · строки 244–244

```
244 В теле другой функции вызывается AddOBBWS(ViewBound_Min, ViewBound_Max, ColorCyan, ViewToWorld). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925844"></a>

## AddDebugInfo

Shaders/Private/OIT/OITSorting.usf, строка 256 · prototype

```
AddDebugInfo(OutDebugData,DebugData)
```

Вхождение вызова · строки 256–256

```
256 В теле другой функции вызывается AddDebugInfo(OutDebugData, DebugData). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925845"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/OIT/OITSorting.usf, строка 260 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-925846"></a>

## InterlockedAdd

Shaders/Private/OIT/OITSorting.usf, строка 267 · prototype

```
InterlockedAdd(OutSliceCounterBuffer[GroupThreadId],s_SliceIndices[GroupThreadId],s_SliceOffsets[GroupThreadId])
```

Вхождение вызова · строки 267–267

```
267 В теле другой функции вызывается InterlockedAdd(OutSliceCounterBuffer[GroupThreadId], s_SliceIndices[GroupThreadId], s_SliceOffsets[GroupThreadId]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925847"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/OIT/OITSorting.usf, строка 271 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-925848"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/OIT/OITSorting.usf, строка 303 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-925849"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/OIT/OITSorting.usf, строка 316 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-925850"></a>

## UnpackSliceAndOffset

Shaders/Private/OIT/OITSorting.usf, строка 353 · prototype

```
UnpackSliceAndOffset(PrimitiveSliceBuffer[SrcPrimitiveId],SliceIndex,PrimitiveOffset)
```

Вхождение вызова · строки 353–353

```
353 В теле другой функции вызывается UnpackSliceAndOffset(PrimitiveSliceBuffer[SrcPrimitiveId], SliceIndex, PrimitiveOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925851"></a>

## PrintSize

Shaders/Private/OIT/OITSorting.usf, строка 394 · function

```
void PrintSize(inout FShaderPrintContext Context,uint SizeInBytes,FFontColor Color)
```

AST · строки 394–411

```
396 Если (SizeInBytes < 1000)
398   Вызывает Print(Context, SizeInBytes, Color, 5, 2)
399   Вызывает Print(Context, TEXT("   bytes "), Color)
401 Иначе
401   Если (SizeInBytes < 1000000)
403     Вызывает Print(Context, SizeInBytes / 1000.f, Color, 5, 2)
404     Вызывает Print(Context, TEXT("  Kbytes "), Color)
406   Иначе
408     Вызывает Print(Context, SizeInBytes / 1000000.f, Color, 5, 2)
409     Вызывает Print(Context, TEXT("  Mbytes "), Color)
```

<a id="sym-925852"></a>

## Newline

Shaders/Private/OIT/OITSorting.usf, строка 422 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 422–422

```
422 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925853"></a>

## Print

Shaders/Private/OIT/OITSorting.usf, строка 423 · prototype

```
Print(Context,uint (SORTING_SLICE_COUNT),FontSilver)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-925854"></a>

## Newline

Shaders/Private/OIT/OITSorting.usf, строка 423 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 423–423

```
423 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925855"></a>

## Print

Shaders/Private/OIT/OITSorting.usf, строка 424 · prototype

```
Print(Context,VisibleInstances,FontSilver)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-925856"></a>

## Newline

Shaders/Private/OIT/OITSorting.usf, строка 424 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 424–424

```
424 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925857"></a>

## Print

Shaders/Private/OIT/OITSorting.usf, строка 425 · prototype

```
Print(Context,VisiblePrimitives,FontSilver)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-925858"></a>

## Newline

Shaders/Private/OIT/OITSorting.usf, строка 425 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 425–425

```
425 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925859"></a>

## PrintSize

Shaders/Private/OIT/OITSorting.usf, строка 426 · prototype

```
PrintSize(Context,VisibleIndexSizeInBytes,FontYellow)
```

Вхождение вызова · строки 426–426

```
426 В теле другой функции вызывается PrintSize(Context, VisibleIndexSizeInBytes, FontYellow). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925860"></a>

## Newline

Shaders/Private/OIT/OITSorting.usf, строка 426 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 426–426

```
426 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925861"></a>

## Newline

Shaders/Private/OIT/OITSorting.usf, строка 428 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 428–428

```
428 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925862"></a>

## Newline

Shaders/Private/OIT/OITSorting.usf, строка 432 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 432–432

```
432 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925863"></a>

## Newline

Shaders/Private/OIT/OITSorting.usf, строка 433 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 433–433

```
433 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925864"></a>

## PrintSize

Shaders/Private/OIT/OITSorting.usf, строка 434 · prototype

```
PrintSize(Context,AllocatedIndexSizeInBytes,FontSilver)
```

Вхождение вызова · строки 434–434

```
434 В теле другой функции вызывается PrintSize(Context, AllocatedIndexSizeInBytes, FontSilver). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925865"></a>

## Newline

Shaders/Private/OIT/OITSorting.usf, строка 434 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 434–434

```
434 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925866"></a>

## Print

Shaders/Private/OIT/OITSorting.usf, строка 435 · prototype

```
Print(Context,UnusedBuffers,FontSilver)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-925867"></a>

## Newline

Shaders/Private/OIT/OITSorting.usf, строка 435 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 435–435

```
435 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925868"></a>

## PrintSize

Shaders/Private/OIT/OITSorting.usf, строка 436 · prototype

```
PrintSize(Context,UnusedIndexSizeInBytes,FontSilver)
```

Вхождение вызова · строки 436–436

```
436 В теле другой функции вызывается PrintSize(Context, UnusedIndexSizeInBytes, FontSilver). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925869"></a>

## Newline

Shaders/Private/OIT/OITSorting.usf, строка 436 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 436–436

```
436 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925870"></a>

## Newline

Shaders/Private/OIT/OITSorting.usf, строка 437 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 437–437

```
437 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925871"></a>

## Newline

Shaders/Private/OIT/OITSorting.usf, строка 439 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 439–439

```
439 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925872"></a>

## Newline

Shaders/Private/OIT/OITSorting.usf, строка 444 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 444–444

```
444 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925873"></a>

## Newline

Shaders/Private/OIT/OITSorting.usf, строка 456 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 456–456

```
456 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925874"></a>

## Newline

Shaders/Private/OIT/OITSorting.usf, строка 477 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 477–477

```
477 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925875"></a>

## OITSwap

Shaders/Private/OITCombine.usf, строка 67 · prototype

```
OITSwap(Samples[j],Current)
```

Вхождение вызова · строки 67–67

```
67 В теле другой функции вызывается OITSwap(Samples[j], Current). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925876"></a>

## WriteEnable

Shaders/Private/OITCombine.usf, строка 119 · function

```
void WriteEnable(inout FShaderPrintContext Context,bool bEnable)
```

AST · строки 119–129

```
121 Если (bEnable)
123   Вызывает Print(Context, TEXT("On"), FontGreen)
125 Иначе
127   Вызывает Print(Context, TEXT("Off"), FontRed)
```

<a id="sym-925877"></a>

## Newline

Shaders/Private/OITCombine.usf, строка 152 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 152–152

```
152 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925878"></a>

## Print

Shaders/Private/OITCombine.usf, строка 155 · prototype

```
Print(Context,MaxSampleCount,FontYellow)
```

Вхождение вызова · строки 155–155

```
155 В теле другой функции вызывается Print(Context, MaxSampleCount, FontYellow). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925879"></a>

## Newline

Shaders/Private/OITCombine.usf, строка 156 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 156–156

```
156 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925880"></a>

## Newline

Shaders/Private/OITCombine.usf, строка 167 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 167–167

```
167 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925881"></a>

## Newline

Shaders/Private/OITCombine.usf, строка 170 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 170–170

```
170 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925882"></a>

## Newline

Shaders/Private/OITCombine.usf, строка 173 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 173–173

```
173 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925883"></a>

## Print

Shaders/Private/OITCombine.usf, строка 180 · prototype

```
Print(Context,PixelCoord,FontYellow)
```

Вхождение вызова · строки 180–180

```
180 В теле другой функции вызывается Print(Context, PixelCoord, FontYellow). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925884"></a>

## Newline

Shaders/Private/OITCombine.usf, строка 181 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 181–181

```
181 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925885"></a>

## Print

Shaders/Private/OITCombine.usf, строка 189 · prototype

```
Print(Context,SampleCount,SampleCountColor)
```

Вхождение вызова · строки 189–189

```
189 В теле другой функции вызывается Print(Context, SampleCount, SampleCountColor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925886"></a>

## Print

Shaders/Private/OITCombine.usf, строка 190 · prototype

```
Print(Context,MaxSampleCount,SampleCountColor)
```

Вхождение вызова · строки 190–190

```
190 В теле другой функции вызывается Print(Context, MaxSampleCount, SampleCountColor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925887"></a>

## Newline

Shaders/Private/OITCombine.usf, строка 191 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 191–191

```
191 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925888"></a>

## Newline

Shaders/Private/OITCombine.usf, строка 201 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 201–201

```
201 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925889"></a>

## Newline

Shaders/Private/OITCombine.usf, строка 216 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 216–216

```
216 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925890"></a>

## Newline

Shaders/Private/OITCombine.usf, строка 220 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 220–220

```
220 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925891"></a>

## Newline

Shaders/Private/OITCombine.usf, строка 224 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 224–224

```
224 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-925892"></a>

## OITPack10F

Shaders/Private/OITCommon.ush, строка 35 · function

```
uint OITPack10F(float Value)
```

AST · строки 35–38

```
37 Возвращает (f32tof16(Value) >> 5) & 0x000003FF
```

<a id="sym-925893"></a>

## OITUnpack10F

Shaders/Private/OITCommon.ush, строка 40 · function

```
float OITUnpack10F(uint Value)
```

AST · строки 40–43

```
42 Возвращает f16tof32((Value << 5) & 0x7FE0)
```

<a id="sym-925894"></a>

## OITPack6F

Shaders/Private/OITCommon.ush, строка 45 · function

```
uint OITPack6F(float Value)
```

AST · строки 45–48

```
47 Возвращает (f32tof16(Value) >> 5) & 0x000003FF
```

<a id="sym-925895"></a>

## OITUnpack6F

Shaders/Private/OITCommon.ush, строка 50 · function

```
float OITUnpack6F(uint Value)
```

AST · строки 50–53

```
52 Возвращает f16tof32((Value << 5) & 0x7FE0)
```

<a id="sym-925896"></a>

## OITSwap

Shaders/Private/OITCommon.ush, строка 56 · function

```
void OITSwap(inout FOITSample A,inout FOITSample B)
```

AST · строки 56–61

```
58 Объявляет — FOITSample T = A;
59 Записывает в A значение B
60 Записывает в B значение T
```

<a id="sym-925897"></a>

## OITPackR11G11B10F

Shaders/Private/OITCommon.ush, строка 63 · function

```
uint OITPackR11G11B10F(float3 rgb)
```

AST · строки 63–69

```
65 Объявляет — uint r = (f32tof16(rgb.r) << 17) & 0xFFE00000;
66 Объявляет — uint g = (f32tof16(rgb.g) << 6) & 0x001FFC00;
67 Объявляет — uint b = (f32tof16(rgb.b) >> 5) & 0x000003FF;
68 Возвращает r | g | b
```

<a id="sym-925898"></a>

## OITUnpackR11G11B10F

Shaders/Private/OITCommon.ush, строка 71 · function

```
float3 OITUnpackR11G11B10F(uint rgb)
```

AST · строки 71–77

```
73 Объявляет — float r = f16tof32((rgb >> 17) & 0x7FF0);
74 Объявляет — float g = f16tof32((rgb >> 6) & 0x7FF0);
75 Объявляет — float b = f16tof32((rgb << 5) & 0x7FE0);
76 Возвращает float3(r, g, b)
```

<a id="sym-925899"></a>

## PackOITSample

Shaders/Private/OITCommon.ush, строка 87 · function

```
FOITPackedSample PackOITSample(FOITSample In)
```

AST · строки 87–94

```
89 Объявляет — FOITPackedSample Out = (FOITPackedSample)0;
90 Записывает в Out.x значение asuint(In.Depth)
91 Записывает в Out.y значение OITPackR11G11B10F(In.Color)
92 Записывает в Out.z значение OITPackR11G11B10F(saturate(In.Trans))
93 Возвращает Out
```

<a id="sym-925900"></a>

## UnpackOITSample

Shaders/Private/OITCommon.ush, строка 96 · function

```
FOITSample UnpackOITSample(FOITPackedSample In)
```

AST · строки 96–103

```
98 Объявляет — FOITSample Out = (FOITSample)0;
99 Записывает в Out.Depth значение asfloat(In.x)
100 Записывает в Out.Color значение OITUnpackR11G11B10F(In.y)
101 Записывает в Out.Trans значение saturate(OITUnpackR11G11B10F(In.z))
102 Возвращает Out
```

<a id="sym-925901"></a>

## PackOITSample

Shaders/Private/OITCommon.ush, строка 114 · function

```
FOITPackedSample PackOITSample(float3 InColor,float3 InTrans,float InDepth)
```

AST · строки 114–122

```
116 Объявляет — uint4 Out = 0;
117 Записывает в Out.x значение f32tof16(InColor.r) | (f32tof16(InColor.g) << 16)
118 Записывает в Out.y значение f32tof16(InColor.b) | (f32tof16(InTrans.r) << 16)
119 Записывает в Out.z значение f32tof16(InTrans.g) | (f32tof16(InTrans.b) << 16)
120 Записывает в Out.w значение InDepth
121 Возвращает Out
```

<a id="sym-925902"></a>

## UnpackOITSample

Shaders/Private/OITCommon.ush, строка 124 · function

```
void UnpackOITSample(FOITPackedSample In,inout float3 OutColor,inout float3 OutTrans,inout float OutDepth)
```

AST · строки 124–135

```
126 Записывает в OutColor.r значение f16tof32(0xFFFF & (In.x))
127 Записывает в OutColor.g значение f16tof32(0xFFFF & (In.x >> 16))
128 Записывает в OutColor.b значение f16tof32(0xFFFF & (In.y))
130 Записывает в OutTrans.r значение f16tof32(0xFFFF & (In.y >> 16))
131 Записывает в OutTrans.g значение f16tof32(0xFFFF & (In.z))
132 Записывает в OutTrans.b значение f16tof32(0xFFFF & (In.z >> 16))
134 Записывает в OutDepth значение In.w
```

<a id="sym-925903"></a>

## PackOITSample

Shaders/Private/OITCommon.ush, строка 146 · function

```
FOITPackedSample PackOITSample(float3 InColor,float3 InTrans,float InDepth)
```

AST с фрагментами · строки 146–162

```
148 Объявляет — uint ColorR10 = OITPack10F(InColor.r);
149 Объявляет — uint ColorG10 = OITPack10F(InColor.g);
150 Объявляет — uint ColorB10 = OITPack10F(InColor.b);
152 Объявляет — uint TransR6 = OITPack6F(InTrans.r);
153 Объявляет — uint TransG6 = OITPack6F(InTrans.g);
154 Объявляет — uint TransB6 = OITPack6F(InTrans.b);
156 Объявляет — uint Depth16 = f32tof16(InDepth);
158 Объявляет — FOITPackedSample Out = 0;
159 Записывает в Out.x значение ColorR10 | (ColorG10 << 10) | (ColorB10 << 20) | (((TransB6 >> 4) & 0x3) << 30)
160 Записывает в Out.y значение Depth16 | (TransR6 << 16) | (TransG6 << 22) | (TransB6 & 0xF) << 28
161 Возвращает Out
```

<a id="sym-925904"></a>

## UnpackOITSample

Shaders/Private/OITCommon.ush, строка 164 · function

```
void UnpackOITSample(FOITPackedSample In,inout float3 OutColor,inout float3 OutTrans,inout float OutDepth)
```

AST · строки 164–175

```
166 Записывает в OutColor.r значение OITUnpack10F((In.x) & 3FF)
167 Записывает в OutColor.g значение OITUnpack10F((In.x>>10) & 3FF)
168 Записывает в OutColor.b значение OITUnpack10F((In.x>>20) & 3FF)
170 Записывает в OutTrans.r значение OITPack6F( (In.y>>16) & 0x3F)
171 Записывает в OutTrans.g значение OITPack6F( (In.y>>22) & 0x3F)
172 Записывает в OutTrans.b значение OITPack6F(((In.y>>28) & 0xF) | ((In.x>>30) & 0x3))
174 Записывает в OutDepth значение f16tof32(In.y & 0xFFFF)
```

<a id="sym-925905"></a>

## OITLoadSample

Shaders/Private/OITCommon.ush, строка 180 · function

```
FOITSample OITLoadSample(Texture2DArray<uint> InTexture,uint2 InPixelCoord)
```

AST · строки 180–194

```
182 Объявляет — FOITPackedSample Packed = (FOITPackedSample)0;
183 Записывает в Packed.x значение InTexture[uint3(InPixelCoord, 0)]
184 Ветка препроцессора — #if OIT_DATA_COUNT > 1
185   Записывает в Packed.y значение InTexture[uint3(InPixelCoord, 1)]
187 Ветка препроцессора — #if OIT_DATA_COUNT > 2
188   Записывает в Packed.z значение InTexture[uint3(InPixelCoord, 2)]
190 Ветка препроцессора — #if OIT_DATA_COUNT > 3
191   Записывает в Packed.w значение InTexture[uint3(InPixelCoord, 3)]
193 Возвращает UnpackOITSample(Packed)
```

<a id="sym-925906"></a>

## OITLoadSample

Shaders/Private/OITCommon.ush, строка 201 · function

```
FOITSample OITLoadSample(uint2 InPixelCoord)
```

AST · строки 201–215

```
203 Объявляет — FOITPackedSample Packed = (FOITPackedSample)0;
204 Записывает в Packed.x значение TranslucentBasePass.OIT.OutOITSampleData[uint3(InPixelCoord, 0)]
205 Ветка препроцессора — #if OIT_DATA_COUNT > 1
206   Записывает в Packed.y значение TranslucentBasePass.OIT.OutOITSampleData[uint3(InPixelCoord, 1)]
208 Ветка препроцессора — #if OIT_DATA_COUNT > 2
209   Записывает в Packed.z значение TranslucentBasePass.OIT.OutOITSampleData[uint3(InPixelCoord, 2)]
211 Ветка препроцессора — #if OIT_DATA_COUNT > 3
212   Записывает в Packed.w значение TranslucentBasePass.OIT.OutOITSampleData[uint3(InPixelCoord, 3)]
214 Возвращает UnpackOITSample(Packed)
```

<a id="sym-925907"></a>

## OITStoreSample

Shaders/Private/OITCommon.ush, строка 217 · function

```
void OITStoreSample(uint2 InPixelCoord,FOITSample In)
```

AST · строки 217–230

```
219 Объявляет — FOITPackedSample Packed = PackOITSample(In);
220 Записывает в TranslucentBasePass.OIT.OutOITSampleData[uint3(InPixelCoord, 0)] значение Packed.x
221 Ветка препроцессора — #if OIT_DATA_COUNT > 1
222   Записывает в TranslucentBasePass.OIT.OutOITSampleData[uint3(InPixelCoord, 1)] значение Packed.y
224 Ветка препроцессора — #if OIT_DATA_COUNT > 2
225   Записывает в TranslucentBasePass.OIT.OutOITSampleData[uint3(InPixelCoord, 2)] значение Packed.z
227 Ветка препроцессора — #if OIT_DATA_COUNT > 3
228   Записывает в TranslucentBasePass.OIT.OutOITSampleData[uint3(InPixelCoord, 4)] значение Packed.w
```

<a id="sym-925908"></a>

## AddOITSample_KB

Shaders/Private/OITCommon.ush, строка 233 · function

```
void AddOITSample_KB(uint2 InPixelCoord,float3 InColor,float3 InTrans,float InDepth)
```

AST · строки 233–250

```
235 Объявляет — uint SampleOffset = 0;
236 Вызывает InterlockedAdd(TranslucentBasePass.OIT.OutOITSampleCount[InPixelCoord], 1u, SampleOffset)
238 Если (SampleOffset < TranslucentBasePass.OIT.MaxSamplePerPixel)
240   Объявляет — const uint2 SampleLocalCoord = uint2(SampleOffset % TranslucentBasePass.OIT.MaxSideSamplePerPixel, SampleOffset / TranslucentBasePass.OIT.MaxSideSamplePerPixel);
241   Объявляет — const uint2 SampleCoord = InPixelCoord * TranslucentBasePass.OIT.MaxSideSamplePerPixel + SampleLocalCoord;
243   Объявляет — FOITSample Sample = (FOITSample)0;
244   Записывает в Sample.Color значение InColor
245   Записывает в Sample.Trans значение InTrans
246   Записывает в Sample.Depth значение InDepth
248   Вызывает OITStoreSample(SampleCoord, Sample)
```

<a id="sym-925909"></a>

## GetStoringBaseCoord

Shaders/Private/OITCommon.ush, строка 252 · function

```
uint2 GetStoringBaseCoord(uint2 InPixelCoord)
```

AST · строки 252–255

```
254 Возвращает InPixelCoord * TranslucentBasePass.OIT.MaxSideSamplePerPixel
```

<a id="sym-925910"></a>

## GetStoringCoord

Shaders/Private/OITCommon.ush, строка 257 · function

```
uint2 GetStoringCoord(uint2 InBaseCoord,uint InSampleIt)
```

AST · строки 257–261

```
259 Объявляет — const uint2 SampleOffset = uint2(InSampleIt % TranslucentBasePass.OIT.MaxSideSamplePerPixel, InSampleIt / TranslucentBasePass.OIT.MaxSideSamplePerPixel);
260 Возвращает InBaseCoord + SampleOffset
```

<a id="sym-925911"></a>

## AddOITSample_MLAB

Shaders/Private/OITCommon.ush, строка 264 · function

```
void AddOITSample_MLAB(uint2 InPixelCoord,float3 InColor,float3 InTrans,float InDepth)
```

AST · строки 264–335

```
266 Вызывает RASTER_ORDERED_VIEW_LOCK()
269 Объявляет — uint SampleCount = min(TranslucentBasePass.OIT.OutOITSampleCount[InPixelCoord], TranslucentBasePass.OIT.MaxSamplePerPixel);
271 Объявляет — FOITSample Current = (FOITSample)0;
272 Записывает в Current.Depth значение InDepth
273 Записывает в Current.Color значение InColor
274 Записывает в Current.Trans значение InTrans
276 Объявляет — const uint2 SampleBaseCoord = GetStoringBaseCoord(InPixelCoord);
279 Объявляет — bool bNeedInsertSort = true;
280 Если (SampleCount > 0)
282   Объявляет — const uint2 LastSampleCoord = GetStoringCoord(SampleBaseCoord, SampleCount-1);
283   Объявляет — const FOITSample LastSample = OITLoadSample(LastSampleCoord);
284   Если (Current.Depth > LastSample.Depth)
286     Если (all(LastSample.Trans < TranslucentBasePass.OIT.TransmittanceThreshold))
289       Операция — discard
290       Завершает вызов без значения
296 Если (bNeedInsertSort)
298   Цикл — for (uint SampleIt = 0; SampleIt < SampleCount; ++SampleIt)
300     Объявляет — const uint2 SampleCoord = GetStoringCoord(SampleBaseCoord, SampleIt);
301     Объявляет — const FOITSample Sample = OITLoadSample(SampleCoord);
303     Если (Current.Depth < Sample.Depth)
305       Вызывает OITStoreSample(SampleCoord, Current)
306       Записывает в Current значение Sample
312 Если (SampleCount >= TranslucentBasePass.OIT.MaxSamplePerPixel)
314   Объявляет — const uint2 SampleCoord = GetStoringCoord(SampleBaseCoord, TranslucentBasePass.OIT.MaxSamplePerPixel - 1);
316   Объявляет — FOITSample Last = OITLoadSample(SampleCoord);
317   Записывает в Last.Color значение Last.Color + Last.Trans * Current.Color
318   Записывает в Last.Trans значение saturate(Last.Trans * Current.Trans)
319   Записывает в Last.Depth значение min(Last.Depth, Current.Depth)
321   Вызывает OITStoreSample(SampleCoord, Last)
323 Иначе
326   Объявляет — const uint2 SampleCoord = GetStoringCoord(SampleBaseCoord, SampleCount);
327   Вызывает OITStoreSample(SampleCoord, Current)
331 Записывает в SampleCount значение min(SampleCount + 1, TranslucentBasePass.OIT.MaxSamplePerPixel)
332 Записывает в TranslucentBasePass.OIT.OutOITSampleCount[InPixelCoord] значение SampleCount
334 Вызывает RASTER_ORDERED_VIEW_UNLOCK()
```

<a id="sym-925912"></a>

## AddOITSample

Shaders/Private/OITCommon.ush, строка 341 · function

```
void AddOITSample(uint2 InPixelCoord,float3 InColor,float3 InTrans,float InDepth)
```

Передаёт управление AddOITSample_MLAB с аргументами InPixelCoord, InColor, InTrans, InDepth. Сам вызов записан как отдельная инструкция.

AST · строки 341–344

```
343 Вызывает AddOITSample_MLAB(InPixelCoord, InColor, InTrans, InDepth)
```

<a id="sym-925913"></a>

## UnitVectorToOctahedron

Shaders/Private/OctahedralCommon.ush, строка 18 · function

```
float2 UnitVectorToOctahedron(float3 N)
```

AST · строки 18–26

```
20 Обновляет N.xy операцией /= с dot( 1, abs(N) )
21 Если ( N.z <= 0 )
23   Записывает в N.xy значение ( 1 - abs(N.yx) ) * select( N.xy >= 0, float2(1,1), float2(-1,-1) )
25 Возвращает N.xy
```

<a id="sym-925914"></a>

## OctahedronToUnitVector

Shaders/Private/OctahedralCommon.ush, строка 28 · function

```
float3 OctahedronToUnitVector(float2 Oct)
```

AST · строки 28–34

```
30 Объявляет — float3 N = float3( Oct, 1 - dot( 1, abs(Oct) ) );
31 Объявляет — float t = max( -N.z, 0 );
32 Обновляет N.xy операцией += с select(N.xy >= 0, float2(-t, -t), float2(t, t))
33 Возвращает normalize(N)
```

<a id="sym-925915"></a>

## UnitVectorToHemiOctahedron

Shaders/Private/OctahedralCommon.ush, строка 36 · function

```
float2 UnitVectorToHemiOctahedron(float3 N)
```

AST · строки 36–40

```
38 Обновляет N.xy операцией /= с dot( 1, abs(N) )
39 Возвращает float2( N.x + N.y, N.x - N.y )
```

<a id="sym-925916"></a>

## HemiOctahedronToUnitVector

Shaders/Private/OctahedralCommon.ush, строка 42 · function

```
float3 HemiOctahedronToUnitVector(float2 Oct)
```

AST · строки 42–47

```
44 Записывает в Oct значение float2( Oct.x + Oct.y, Oct.x - Oct.y )
45 Объявляет — float3 N = float3( Oct, 2.0 - dot( 1, abs(Oct) ) );
46 Возвращает normalize(N)
```

<a id="sym-925917"></a>

## OctahedralMapWrapBorder

Shaders/Private/OctahedralCommon.ush, строка 50 · function

```
uint2 OctahedralMapWrapBorder(uint2 TexelCoord,uint Resolution,uint BorderSize)
```

AST · строки 50–74

```
52 Если (TexelCoord.x < BorderSize)
54   Записывает в TexelCoord.x значение BorderSize - 1 + BorderSize - TexelCoord.x
55   Записывает в TexelCoord.y значение Resolution - 1 - TexelCoord.y
57 Если (TexelCoord.x >= Resolution - BorderSize)
59   Записывает в TexelCoord.x значение (Resolution - BorderSize) - (TexelCoord.x - (Resolution - BorderSize - 1))
60   Записывает в TexelCoord.y значение Resolution - 1 - TexelCoord.y
62 Если (TexelCoord.y < BorderSize)
64   Записывает в TexelCoord.y значение BorderSize - 1 + BorderSize - TexelCoord.y
65   Записывает в TexelCoord.x значение Resolution - 1 - TexelCoord.x
67 Если (TexelCoord.y >= Resolution - BorderSize)
69   Записывает в TexelCoord.y значение (Resolution - BorderSize) - (TexelCoord.y - (Resolution - BorderSize - 1))
70   Записывает в TexelCoord.x значение Resolution - 1 - TexelCoord.x
73 Возвращает TexelCoord - BorderSize
```

<a id="sym-925918"></a>

## ComputeSphericalExcess

Shaders/Private/OctahedralCommon.ush, строка 78 · function

```
float ComputeSphericalExcess(float3 A,float3 B,float3 C)
```

AST · строки 78–88

```
79 Объявляет — float CosAB = dot(A, B);
80 Объявляет — float SinAB = 1.0f - CosAB * CosAB;
81 Объявляет — float CosBC = dot(B, C);
82 Объявляет — float SinBC = 1.0f - CosBC * CosBC;
83 Объявляет — float CosCA = dot(C, A);
84 Объявляет — float CosC = CosCA - CosAB * CosBC;
85 Объявляет — float SinC = sqrt(SinAB * SinBC - CosC * CosC);
86 Объявляет — float Inv = (1.0f - CosAB) * (1.0f - CosBC);
87 Возвращает 2.0f * atan2(SinC, sqrt((SinAB * SinBC * (1.0f + CosBC) * (1.0f + CosAB)) / Inv) + CosC)
```

<a id="sym-925919"></a>

## OctahedralSolidAngle

Shaders/Private/OctahedralCommon.ush, строка 91 · function

```
float OctahedralSolidAngle(float2 TexelCoord,float InvResolution)
```

AST · строки 91–107

```
93 Объявляет — float3 Direction10 = OctahedronToUnitVector((TexelCoord + float2(.5f, -.5f) * InvResolution) * 2.0f - 1.0f);
94 Объявляет — float3 Direction01 = OctahedronToUnitVector((TexelCoord + float2(-.5f, .5f) * InvResolution) * 2.0f - 1.0f);
96 Объявляет — float SolidAngle0 = ComputeSphericalExcess( OctahedronToUnitVector((TexelCoord + float2(-.5f, -.5f) * InvResolution) * 2.0f - 1.0f), Direction10, Direction01);
101 Объявляет — float SolidAngle1 = ComputeSphericalExcess( OctahedronToUnitVector((TexelCoord + float2(.5f, .5f) * InvResolution) * 2.0f - 1.0f), Direction01, Direction10);
106 Возвращает SolidAngle0 + SolidAngle1
```

<a id="sym-925920"></a>

## PackUnorm2x16

Shaders/Private/PackUnpack.ush, строка 16 · function

```
uint PackUnorm2x16(float2 v)
```

AST · строки 16–20

```
18 Объявляет — uint2 sv = uint2(round(clamp(v, 0.0, 1.0) * 65535.0));
19 Возвращает (sv.x | (sv.y << 16u))
```

<a id="sym-925921"></a>

## UnpackUnorm2x16

Shaders/Private/PackUnpack.ush, строка 22 · function

```
float2 UnpackUnorm2x16(uint p)
```

AST · строки 22–28

```
24 Объявляет — float2 Ret;
25 Записывает в Ret.x значение (p & 0xffff) * rcp(65535.0f)
26 Записывает в Ret.y значение (p >> 16u) * rcp(65535.0f)
27 Возвращает Ret
```

<a id="sym-925922"></a>

## PackSnorm2x16

Shaders/Private/PackUnpack.ush, строка 34 · function

```
uint PackSnorm2x16(float2 v)
```

AST · строки 34–38

```
36 Объявляет — uint2 sv = uint2(round(clamp(v, -1.0, 1.0) * 32767.0) + 32767.0);
37 Возвращает (sv.x | (sv.y << 16u))
```

<a id="sym-925923"></a>

## UnpackSnorm2x16

Shaders/Private/PackUnpack.ush, строка 40 · function

```
float2 UnpackSnorm2x16(uint p)
```

AST · строки 40–46

```
42 Объявляет — float2 Ret;
43 Записывает в Ret.x значение clamp((float(p & 0xffff) - 32767.0f) * rcp(32767.0f), -1.0, 1.0)
44 Записывает в Ret.y значение clamp((float(p >> 16u) - 32767.0f) * rcp(32767.0f), -1.0, 1.0)
45 Возвращает Ret
```

<a id="sym-925924"></a>

## PackUInt2ToUInt

Shaders/Private/PackUnpack.ush, строка 55 · function

```
uint PackUInt2ToUInt(uint X,uint Y)
```

AST · строки 55–58

```
57 Возвращает X | (Y << 16u)
```

<a id="sym-925925"></a>

## PackUInt2ToUInt

Shaders/Private/PackUnpack.ush, строка 62 · function

```
uint PackUInt2ToUInt(uint2 XY)
```

Возвращает результат PackUInt2ToUInt с аргументами XY.x, XY.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает PackUInt2ToUInt(XY.x, XY.y)
```

<a id="sym-925926"></a>

## UnpackUInt2FromUInt

Shaders/Private/PackUnpack.ush, строка 67 · function

```
uint2 UnpackUInt2FromUInt(uint Packed)
```

Возвращает результат uint2 с аргументами Packed & 0xffff, Packed >> 16. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает uint2(Packed & 0xffff, Packed >> 16)
```

<a id="sym-925927"></a>

## PackFloat2ToUInt

Shaders/Private/PackUnpack.ush, строка 77 · function

```
uint PackFloat2ToUInt(float X,float Y)
```

AST · строки 77–80

```
79 Возвращает PackUInt2ToUInt(f32tof16(X), f32tof16(Y))
```

<a id="sym-925928"></a>

## PackFloat2ToUInt

Shaders/Private/PackUnpack.ush, строка 83 · function

```
uint PackFloat2ToUInt(float2 XY)
```

Возвращает результат PackFloat2ToUInt с аргументами XY.x, XY.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает PackFloat2ToUInt(XY.x, XY.y)
```

<a id="sym-925929"></a>

## UnpackFloat2FromUInt

Shaders/Private/PackUnpack.ush, строка 88 · function

```
float2 UnpackFloat2FromUInt(uint In)
```

AST · строки 88–91

```
90 Возвращает float2(f16tof32(In), f16tof32(In >> 16))
```

<a id="sym-925930"></a>

## PackR8

Shaders/Private/PackUnpack.ush, строка 97 · function

```
uint PackR8(float Value)
```

AST · строки 97–100

```
99 Возвращает uint(saturate(Value) * 255.0f)
```

<a id="sym-925931"></a>

## UnpackR8

Shaders/Private/PackUnpack.ush, строка 102 · function

```
float UnpackR8(uint In)
```

AST · строки 102–109

```
104 Ветка препроцессора — #if COMPILER_SUPPORTS_UNPACKBYTEN
105   Возвращает UnpackByte0(In) * (1.0f / 255.0f)
106   Ветка препроцессора — #else
107     Возвращает float(BitFieldExtractU32(In, 8, 0)) * (1.0f / 255.0f)
```

<a id="sym-925932"></a>

## UnpackG8

Shaders/Private/PackUnpack.ush, строка 111 · function

```
float UnpackG8(uint In)
```

AST · строки 111–118

```
113 Ветка препроцессора — #if COMPILER_SUPPORTS_UNPACKBYTEN
114   Возвращает float(UnpackByte1(In)) * (1.0f / 255.0f)
115   Ветка препроцессора — #else
116     Возвращает float(BitFieldExtractU32(In, 8, 8)) * (1.0f / 255.0f)
```

<a id="sym-925933"></a>

## UnpackB8

Shaders/Private/PackUnpack.ush, строка 120 · function

```
float UnpackB8(uint In)
```

AST · строки 120–127

```
122 Ветка препроцессора — #if COMPILER_SUPPORTS_UNPACKBYTEN
123   Возвращает float(UnpackByte2(In)) * (1.0f / 255.0f)
124   Ветка препроцессора — #else
125     Возвращает float(BitFieldExtractU32(In, 8, 16)) * (1.0f / 255.0f)
```

<a id="sym-925934"></a>

## UnpackA8

Shaders/Private/PackUnpack.ush, строка 129 · function

```
float UnpackA8(uint In)
```

AST · строки 129–136

```
131 Ветка препроцессора — #if COMPILER_SUPPORTS_UNPACKBYTEN
132   Возвращает float(UnpackByte3(In)) * (1.0f / 255.0f)
133   Ветка препроцессора — #else
134     Возвращает float(BitFieldExtractU32(In, 8, 24)) * (1.0f / 255.0f)
```

<a id="sym-925935"></a>

## PackR6

Shaders/Private/PackUnpack.ush, строка 142 · function

```
uint PackR6(float Value)
```

AST · строки 142–145

```
144 Возвращает uint(saturate(Value) * 63.0f)
```

<a id="sym-925936"></a>

## UnpackR6

Shaders/Private/PackUnpack.ush, строка 147 · function

```
float UnpackR6(uint In)
```

AST · строки 147–150

```
149 Возвращает float(In & 0x3F) * (1.0f / 63.0f)
```

<a id="sym-925937"></a>

## PackR5

Shaders/Private/PackUnpack.ush, строка 156 · function

```
uint PackR5(float Value)
```

AST · строки 156–159

```
158 Возвращает uint(saturate(Value) * 31.0f)
```

<a id="sym-925938"></a>

## UnpackR5

Shaders/Private/PackUnpack.ush, строка 161 · function

```
float UnpackR5(uint In)
```

AST · строки 161–164

```
163 Возвращает float(In & 0x1F) * (1.0f / 31.0f)
```

<a id="sym-925939"></a>

## PackRGBA8

Shaders/Private/PackUnpack.ush, строка 170 · function

```
uint PackRGBA8(float4 In)
```

AST · строки 170–181

```
172 Ветка препроцессора — #if COMPILER_SUPPORTS_PACK_INTRINSICS
173   Возвращает PackFloat4ToUInt(saturate(In) * 255.0f)
174   Ветка препроцессора — #else
175     Объявляет — uint r = (uint(saturate(In.r) * 255.0f) << 0);
176     Объявляет — uint g = (uint(saturate(In.g) * 255.0f) << 8);
177     Объявляет — uint b = (uint(saturate(In.b) * 255.0f) << 16);
178     Объявляет — uint a = (uint(saturate(In.a) * 255.0f) << 24);
179     Возвращает r | g | b | a
```

<a id="sym-925940"></a>

## UnpackRGBA8

Shaders/Private/PackUnpack.ush, строка 183 · function

```
float4 UnpackRGBA8(uint In)
```

AST · строки 183–199

```
185 Ветка препроцессора — #if COMPILER_SUPPORTS_UNPACKBYTEN
186   Возвращает float4( UnpackByte0(In), UnpackByte1(In), UnpackByte2(In), UnpackByte3(In)) * (1.0f / 255.0f)
191   Ветка препроцессора — #else
192     Объявляет — float4 Out;
193     Записывает в Out.r значение float((In >> 0) & 0xFF) * (1.0f / 255.0f)
194     Записывает в Out.g значение float((In >> 8) & 0xFF) * (1.0f / 255.0f)
195     Записывает в Out.b значение float((In >> 16) & 0xFF) * (1.0f / 255.0f)
196     Записывает в Out.a значение float((In >> 24) & 0xFF) * (1.0f / 255.0f)
197     Возвращает Out
```

<a id="sym-925941"></a>

## PackUint4ToUint

Shaders/Private/PackUnpack.ush, строка 201 · function

```
uint PackUint4ToUint(uint4 In)
```

AST · строки 201–209

```
204 Объявляет — uint r = (In.r & 0xFFu);
205 Объявляет — uint g = (In.g & 0xFFu) << 8u;
206 Объявляет — uint b = (In.b & 0xFFu) << 16u;
207 Объявляет — uint a = (In.a & 0xFFu) << 24u;
208 Возвращает r | g | b | a
```

<a id="sym-925942"></a>

## UnpackUintToUint4

Shaders/Private/PackUnpack.ush, строка 211 · function

```
uint4 UnpackUintToUint4(uint In)
```

AST · строки 211–220

```
214 Объявляет — uint4 Out;
215 Записывает в Out.r значение (In >> 0u) & 0xFFu
216 Записывает в Out.g значение (In >> 8u) & 0xFFu
217 Записывает в Out.b значение (In >> 16u) & 0xFFu
218 Записывает в Out.a значение (In >> 24u) & 0xFFu
219 Возвращает Out
```

<a id="sym-925943"></a>

## PackUnorm10

Shaders/Private/PackUnpack.ush, строка 226 · function

```
uint PackUnorm10(float Value)
```

AST · строки 226–229

```
228 Возвращает uint(saturate(Value) * 1023.0f)
```

<a id="sym-925944"></a>

## UnpackUnorm10

Shaders/Private/PackUnpack.ush, строка 231 · function

```
float UnpackUnorm10(uint In)
```

AST · строки 231–234

```
233 Возвращает float(In & 0x3FF) * (1.0f / 1023.0f)
```

<a id="sym-925945"></a>

## Pack10F

Shaders/Private/PackUnpack.ush, строка 240 · function

```
uint Pack10F(float Value)
```

AST · строки 240–243

```
242 Возвращает (f32tof16(Value) >> 5) & 0x000003FF
```

<a id="sym-925946"></a>

## Unpack10F

Shaders/Private/PackUnpack.ush, строка 245 · function

```
float Unpack10F(uint Value)
```

AST · строки 245–248

```
247 Возвращает f16tof32((Value << 5) & 0x7FE0)
```

<a id="sym-925947"></a>

## PackR11G11B10F

Shaders/Private/PackUnpack.ush, строка 254 · function

```
uint PackR11G11B10F(float3 rgb)
```

AST · строки 254–260

```
256 Объявляет — uint r = (f32tof16(rgb.r) << 17) & 0xFFE00000;
257 Объявляет — uint g = (f32tof16(rgb.g) << 6) & 0x001FFC00;
258 Объявляет — uint b = (f32tof16(rgb.b) >> 5) & 0x000003FF;
259 Возвращает r | g | b
```

<a id="sym-925948"></a>

## UnpackR11G11B10F

Shaders/Private/PackUnpack.ush, строка 262 · function

```
float3 UnpackR11G11B10F(uint rgb)
```

AST · строки 262–268

```
264 Объявляет — float r = f16tof32((rgb >> 17) & 0x7FF0);
265 Объявляет — float g = f16tof32((rgb >> 6) & 0x7FF0);
266 Объявляет — float b = f16tof32((rgb << 5) & 0x7FE0);
267 Возвращает float3(r, g, b)
```

<a id="sym-925949"></a>

## PackR10G10B10F

Shaders/Private/PackUnpack.ush, строка 274 · function

```
uint PackR10G10B10F(float3 rgb)
```

AST · строки 274–280

```
276 Объявляет — uint r = (f32tof16(rgb.r) << 15) & 0x3FF00000;
277 Объявляет — uint g = (f32tof16(rgb.g) << 5) & 0x000FFC00;
278 Объявляет — uint b = (f32tof16(rgb.b) >> 5) & 0x000003FF;
279 Возвращает r | g | b
```

<a id="sym-925950"></a>

## UnpackR10G10B10F

Shaders/Private/PackUnpack.ush, строка 282 · function

```
float3 UnpackR10G10B10F(uint rgb)
```

AST · строки 282–288

```
284 Объявляет — float r = f16tof32((rgb >> 15) & 0x7FE0);
285 Объявляет — float g = f16tof32((rgb >> 5) & 0x7FE0);
286 Объявляет — float b = f16tof32((rgb << 5) & 0x7FE0);
287 Возвращает float3(r, g, b)
```

<a id="sym-925951"></a>

## PackRGB998E6

Shaders/Private/PackUnpack.ush, строка 304 · function

```
uint PackRGB998E6(float3 rgb)
```

AST · строки 304–334

```
306 Объявляет — const float MAX_C = float((1 << 8) - 1) * asfloat((63 - 32 + 127) << 23);
307 Объявляет — uint3 cbits = asuint(min(rgb, MAX_C));
308 Объявляет — int3 exp = int3(cbits >> 23) - 127;
309 Объявляет — uint3 man = (cbits & ((1 << 23) - 1)) | (1 << 23);
311 Объявляет — int max_exp = max3(exp.x, exp.y, exp.z);
314 Операция — max_exp++
315 Записывает в max_exp значение max(max_exp, -32)
317 Объявляет — int3 shift = min(max_exp - exp - int3(9, 9, 8) + 23, 31);
319 Обновляет man операцией += с 1u << (shift - 1)
320 Обновляет man операцией >>= с shift
321 Если ((man.x >= (1 << 9)) || (man.y >= (1 << 9)) || (man.z >= (1 << 8)))
326   Операция — max_exp++
327   Обновляет man операцией >>= с 1
329 Возвращает (uint(max_exp + 32) << (9 + 9 + 8)) | (uint(man.x ) << (9 + 8 )) | (uint(man.y ) << (8 )) | (uint(man.z ))
```

<a id="sym-925952"></a>

## UnpackRGB998E6

Shaders/Private/PackUnpack.ush, строка 336 · function

```
float3 UnpackRGB998E6(uint bits)
```

AST · строки 336–349

```
338 Объявляет — int e = ((bits >> (9 + 9 + 8)) & ((1 << 6) - 1)) - 32;
339 Объявляет — int r = ((bits >> (9 + 8 )) & ((1 << 9) - 1));
340 Объявляет — int g = ((bits >> (8 )) & ((1 << 9) - 1));
341 Объявляет — int b = ((bits ) & ((1 << 8) - 1));
342 Объявляет — float3 f = { asfloat(uint(e + 127 - 9) << 23), asfloat(uint(e + 127 - 9) << 23), asfloat(uint(e + 127 - 8) << 23) };
347 Объявляет — float3 result = { float(r), float(g), float(b) };
348 Возвращает result * f
```

<a id="sym-925953"></a>

## PackRGB111110

Shaders/Private/PackUnpack.ush, строка 351 · function

```
uint PackRGB111110(float3 rgb)
```

AST · строки 351–359

```
355 Объявляет — uint r = uint(floor(saturate(rgb.r) * 2047.0 + 0.5));
356 Объявляет — uint g = uint(floor(saturate(rgb.g) * 2047.0 + 0.5));
357 Объявляет — uint b = uint(floor(saturate(rgb.b) * 1023.0 + 0.5));
358 Возвращает (r << 21) | (g << 10) | b
```

<a id="sym-925954"></a>

## UnpackRGB111110

Shaders/Private/PackUnpack.ush, строка 361 · function

```
float3 UnpackRGB111110(uint rgb)
```

AST · строки 361–367

```
363 Объявляет — float r = float((rgb >> 21) ) * (1.0 / 2047.0);
364 Объявляет — float g = float((rgb >> 10) & 2047) * (1.0 / 2047.0);
365 Объявляет — float b = float((rgb ) & 1023) * (1.0 / 1023.0);
366 Возвращает float3(r, g, b)
```

<a id="sym-925955"></a>

## PackR16G16B16A16F

Shaders/Private/PackUnpack.ush, строка 374 · function

```
uint2 PackR16G16B16A16F(float4 In)
```

AST · строки 374–377

```
376 Возвращает uint2(PackFloat2ToUInt(In.xy), PackFloat2ToUInt(In.zw))
```

<a id="sym-925956"></a>

## UnpackR16G16B16A16F

Shaders/Private/PackUnpack.ush, строка 379 · function

```
float4 UnpackR16G16B16A16F(uint2 In)
```

AST · строки 379–382

```
381 Возвращает float4(UnpackFloat2FromUInt(In.x), UnpackFloat2FromUInt(In.y))
```

<a id="sym-925957"></a>

## PackR24F

Shaders/Private/PackUnpack.ush, строка 388 · function

```
uint PackR24F(float In)
```

AST · строки 388–391

```
390 Возвращает asuint(In) >> 8
```

<a id="sym-925958"></a>

## UnpackR24F

Shaders/Private/PackUnpack.ush, строка 393 · function

```
float UnpackR24F(uint In)
```

Возвращает результат asfloat с аргументами In<<8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–396

```
395 Возвращает asfloat(In<<8)
```

<a id="sym-925959"></a>

## PackTileCoord8bits

Shaders/Private/PackUnpack.ush, строка 405 · function

```
uint PackTileCoord8bits(uint2 In)
```

AST · строки 405–405

```
405 Возвращает PackTileCoordXXbits (In, 0xFF, 8u)
```

<a id="sym-925960"></a>

## UnpackTileCoord8bits

Shaders/Private/PackUnpack.ush, строка 406 · function

```
uint2 UnpackTileCoord8bits(uint In)
```

Возвращает результат UnpackTileCoordXXbits с аргументами In, 0xFF, 8u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–406

```
406 Возвращает UnpackTileCoordXXbits(In, 0xFF, 8u)
```

<a id="sym-925961"></a>

## PackTileCoord10bits

Shaders/Private/PackUnpack.ush, строка 407 · function

```
uint PackTileCoord10bits(uint2 In)
```

AST · строки 407–407

```
407 Возвращает PackTileCoordXXbits (In, 0x3FF, 10u)
```

<a id="sym-925962"></a>

## UnpackTileCoord10bits

Shaders/Private/PackUnpack.ush, строка 408 · function

```
uint2 UnpackTileCoord10bits(uint In)
```

Возвращает результат UnpackTileCoordXXbits с аргументами In, 0x3FF, 10u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–408

```
408 Возвращает UnpackTileCoordXXbits(In, 0x3FF, 10u)
```

<a id="sym-925963"></a>

## PackTileCoord12bits

Shaders/Private/PackUnpack.ush, строка 409 · function

```
uint PackTileCoord12bits(uint2 In)
```

AST · строки 409–409

```
409 Возвращает PackTileCoordXXbits (In, 0xFFF, 12u)
```

<a id="sym-925964"></a>

## UnpackTileCoord12bits

Shaders/Private/PackUnpack.ush, строка 410 · function

```
uint2 UnpackTileCoord12bits(uint In)
```

Возвращает результат UnpackTileCoordXXbits с аргументами In, 0xFFF, 12u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–410

```
410 Возвращает UnpackTileCoordXXbits(In, 0xFFF, 12u)
```

<a id="sym-925965"></a>

## PackTileCoord14bits

Shaders/Private/PackUnpack.ush, строка 411 · function

```
uint PackTileCoord14bits(uint2 In)
```

AST · строки 411–411

```
411 Возвращает PackTileCoordXXbits (In, 0x3FFF, 14u)
```

<a id="sym-925966"></a>

## UnpackTileCoord14bits

Shaders/Private/PackUnpack.ush, строка 412 · function

```
uint2 UnpackTileCoord14bits(uint In)
```

Возвращает результат UnpackTileCoordXXbits с аргументами In, 0x3FFF, 14u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–412

```
412 Возвращает UnpackTileCoordXXbits(In, 0x3FFF, 14u)
```

<a id="sym-925967"></a>

## PackTileCoord16bits

Shaders/Private/PackUnpack.ush, строка 413 · function

```
uint PackTileCoord16bits(uint2 In)
```

AST · строки 413–413

```
413 Возвращает PackTileCoordXXbits (In, 0xFFFF,16u)
```

<a id="sym-925968"></a>

## UnpackTileCoord16bits

Shaders/Private/PackUnpack.ush, строка 414 · function

```
uint2 UnpackTileCoord16bits(uint In)
```

Возвращает результат UnpackTileCoordXXbits с аргументами In, 0xFFFF,16u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–414

```
414 Возвращает UnpackTileCoordXXbits(In, 0xFFFF,16u)
```

<a id="sym-925969"></a>

## IsNonZeroFast

Shaders/Private/PackUnpack.ush, строка 422 · function

```
float IsNonZeroFast(float v)
```

AST · строки 422–425

```
424 Возвращает float(min(asuint(v) & 0x7FFFFFFF, 1u))
```

<a id="sym-925970"></a>

## IsNonZeroFast

Shaders/Private/PackUnpack.ush, строка 427 · function

```
float3 IsNonZeroFast(float3 v)
```

AST · строки 427–430

```
429 Возвращает float3(min(asuint(v) & 0x7FFFFFFF, 1u.xxx))
```

<a id="sym-925971"></a>

## DitherIfNonBlack

Shaders/Private/PackUnpack.ush, строка 432 · function

```
float DitherIfNonBlack(float Input,float Dither)
```

AST · строки 432–437

```
435 Объявляет — float NewInput = Input + Dither * IsNonZeroFast(Input);
436 Возвращает saturate(NewInput)
```

<a id="sym-925972"></a>

## DitherIfNonBlack

Shaders/Private/PackUnpack.ush, строка 439 · function

```
float3 DitherIfNonBlack(float3 Input,float3 Dither)
```

AST · строки 439–444

```
442 Объявляет — float3 NewInput = Input + Dither * IsNonZeroFast(Input);
443 Возвращает saturate(NewInput)
```

<a id="sym-925973"></a>

## DitherXbits

Shaders/Private/PackUnpack.ush, строка 446 · function

```
float DitherXbits(float Value,float Dither,float QuantizationScale)
```

AST · строки 446–451

```
448 Объявляет — const float CenteredDither = Dither - 0.5f;
449 Объявляет — const float DitheredXbits = CenteredDither * QuantizationScale;
450 Возвращает DitherIfNonBlack(saturate(Value), DitheredXbits)
```

<a id="sym-925974"></a>

## ReverseMortonCode2

Shaders/Private/PageTableUpdate.usf, строка 11 · function

```
uint ReverseMortonCode2(uint x)
```

AST · строки 11–19

```
13 Обновляет x операцией &= с 0x55555555
14 Записывает в x значение (x ^ (x >> 1)) & 0x33333333
15 Записывает в x значение (x ^ (x >> 2)) & 0x0f0f0f0f
16 Записывает в x значение (x ^ (x >> 4)) & 0x00ff00ff
17 Записывает в x значение (x ^ (x >> 8)) & 0x0000ffff
18 Возвращает x
```

<a id="sym-925975"></a>

## PaniniInverseProjection

Shaders/Private/PaniniProjection.usf, строка 28 · function

```
float2 PaniniInverseProjection(float2 ON,float d,float s)
```

AST · строки 28–56

```
31 Объявляет — float A = 1.0 + d;
32 Объявляет — float B = - ON.x;
33 Объявляет — float C = ON.x * d;
38 Объявляет — float a = 1.0 + (B * B) / (A * A);
39 Объявляет — float b = 2.0 * (B * C) / (A * A);
40 Объявляет — float c = (C * C) / (A * A) - 1.0;
42 Объявляет — float z = (-b - sqrt(b * b - 4.0 * a * c)) / (2.0 * a);
44 Объявляет — float CosPhi = -z;
45 Объявляет — float SinPhi = sqrt(1.0 - CosPhi * CosPhi) * sign(ON.x);
47 Объявляет — float S = (d + 1.0) / (d + CosPhi);
49 Объявляет — float OMx = SinPhi / CosPhi;
50 Объявляет — float PaniniDirectionXZInvLength = rsqrt(1.0 + OMx * OMx);
52 Объявляет — float TanTheta = ON.y / (S * lerp(1.0, 1.0 / CosPhi, s));
53 Объявляет — float OMy = TanTheta / PaniniDirectionXZInvLength;
55 Возвращает float2(OMx, OMy)
```

<a id="sym-925976"></a>

## PaniniProjectionScreenPos

Shaders/Private/PaniniProjection.usf, строка 61 · function

```
float2 PaniniProjectionScreenPos(float2 InScreenPos)
```

AST · строки 61–68

```
63 Объявляет — const float2 PaniniDirection = InScreenPos * ScreenSpaceToPaniniFactor;
64 Объявляет — const float2 PaniniPosition = PaniniProjection(PaniniDirection, PaniniD, PaniniS);
67 Возвращает PaniniPosition * PaniniToScreenSpaceFactor * ScreenPosScale
```

<a id="sym-925977"></a>

## PaniniInverseProjectionScreenPos

Shaders/Private/PaniniProjection.usf, строка 70 · function

```
float2 PaniniInverseProjectionScreenPos(float2 InScreenPos)
```

AST с фрагментами · строки 70–86

```
72 Объявляет — float2 PaniniPosition = InScreenPos * ScreenSpaceToPaniniFactor * rcp(ScreenPosScale);
73 Объявляет — float2 PaniniDirection = PaniniInverseProjection(PaniniPosition, PaniniD, PaniniS);
76 Объявляет — const float PrecisionThreshold = 0.003;
77 Объявляет — BRANCH if (abs(PaniniPosition.x) < PrecisionThreshold)
80 Объявляет — float Lerp = saturate(abs(PaniniPosition.x) / PrecisionThreshold);
81 Записывает в PaniniDirection.x значение Lerp * PaniniInverseProjection(float2(PrecisionThreshold * sign(PaniniPosition.x), PaniniPosition.y), PaniniD, PaniniS).x
85 Возвращает PaniniDirection * PaniniToScreenSpaceFactor
```

<a id="sym-925978"></a>

## PaniniProjection

Shaders/Private/PaniniProjection.ush, строка 43 · function

```
float2 PaniniProjection(float2 OM,float d,float s)
```

AST · строки 43–52

```
45 Объявляет — float PaniniDirectionXZInvLength = rsqrt(1.0f + OM.x * OM.x);
46 Объявляет — float SinPhi = OM.x * PaniniDirectionXZInvLength;
47 Объявляет — float TanTheta = OM.y * PaniniDirectionXZInvLength;
48 Объявляет — float CosPhi = sqrt(1.0f - SinPhi * SinPhi);
49 Объявляет — float S = (d + 1.0f) / (d + CosPhi);
51 Возвращает S * float2(SinPhi, lerp(TanTheta, TanTheta / CosPhi, s))
```

<a id="sym-925979"></a>

## GetBaseColorFromAlbedo

Shaders/Private/ParticipatingMediaCommon.ush, строка 40 · function

```
float3 GetBaseColorFromAlbedo(const float3 Albedo,const float g=0.0f)
```

AST · строки 40–45

```
42 Объявляет — const float3 s = sqrt((1 - Albedo) / (1.0f - Albedo * g));
43 Объявляет — const float3 BaseColor = ((1.0f - s) * (1 - 0.139 * s)) / (1.0f + 1.17 * s);
44 Возвращает BaseColor
```

<a id="sym-925980"></a>

## GetAlbedoFromBaseColor

Shaders/Private/ParticipatingMediaCommon.ush, строка 46 · function

```
float3 GetAlbedoFromBaseColor(const float3 BaseColor,const float g=0.0f)
```

AST · строки 46–51

```
48 Объявляет — const float3 s = 4.09712 + 4.20863 * BaseColor - sqrt(9.59217 + 41.6808 * BaseColor + 17.7126 * BaseColor * BaseColor);
49 Объявляет — const float3 Albedo = (1.0f - s * s) / (1.0f - g * s * s);
50 Возвращает Albedo
```

<a id="sym-925981"></a>

## CreateMediumFromAlbedoMFP

Shaders/Private/ParticipatingMediaCommon.ush, строка 54 · function

```
FParticipatingMedia CreateMediumFromAlbedoMFP(float3 Albedo,float3 MeanFreePathMeters)
```

AST · строки 54–64

```
56 Объявляет — FParticipatingMedia PM = (FParticipatingMedia)0;
57 Записывает в PM.Albedo значение Albedo
58 Записывает в PM.BaseColor значение GetBaseColorFromAlbedo(Albedo)
59 Записывает в PM.MeanFreePath значение MeanFreePathMeters
60 Записывает в PM.ExtinctionCoef значение 1.0f / max(PARTICIPATING_MEDIA_MIN_MFP_METER, PM.MeanFreePath)
61 Записывает в PM.ScatteringCoef значение PM.Albedo * PM.ExtinctionCoef
62 Записывает в PM.AbsorptionCoef значение max(0.0f, PM.ExtinctionCoef - PM.ScatteringCoef)
63 Возвращает PM
```

<a id="sym-925982"></a>

## CreateMediumFromBaseColorMFP

Shaders/Private/ParticipatingMediaCommon.ush, строка 67 · function

```
FParticipatingMedia CreateMediumFromBaseColorMFP(float3 BaseColor,float3 MeanFreePathMeters)
```

AST · строки 67–77

```
69 Объявляет — FParticipatingMedia PM = (FParticipatingMedia)0;
70 Записывает в PM.Albedo значение GetAlbedoFromBaseColor(BaseColor)
71 Записывает в PM.BaseColor значение BaseColor
72 Записывает в PM.MeanFreePath значение MeanFreePathMeters
73 Записывает в PM.ExtinctionCoef значение 1.0f / max(PARTICIPATING_MEDIA_MIN_MFP_METER, PM.MeanFreePath)
74 Записывает в PM.ScatteringCoef значение PM.Albedo * PM.ExtinctionCoef
75 Записывает в PM.AbsorptionCoef значение max(0.0f, PM.ExtinctionCoef - PM.ScatteringCoef)
76 Возвращает PM
```

<a id="sym-925983"></a>

## IsotropicPhase

Shaders/Private/ParticipatingMediaCommon.ush, строка 85 · function

```
float IsotropicPhase()
```

AST · строки 85–88

```
87 Возвращает 1.0f / (4.0f * PI)
```

<a id="sym-925984"></a>

## HenyeyGreensteinPhase

Shaders/Private/ParticipatingMediaCommon.ush, строка 91 · function

```
float HenyeyGreensteinPhase(float G,float CosTheta)
```

AST · строки 91–98

```
95 Объявляет — float Numer = 1.0f - G * G;
96 Объявляет — float Denom = 1.0f + G * G + 2.0f * G * CosTheta;
97 Возвращает Numer / (4.0f * PI * Denom * sqrt(Denom))
```

<a id="sym-925985"></a>

## RayleighPhase

Shaders/Private/ParticipatingMediaCommon.ush, строка 100 · function

```
float RayleighPhase(float CosTheta)
```

AST · строки 100–104

```
102 Объявляет — float Factor = 3.0f / (16.0f * PI);
103 Возвращает Factor * (1.0f + CosTheta * CosTheta)
```

<a id="sym-925986"></a>

## SchlickPhaseFromK

Shaders/Private/ParticipatingMediaCommon.ush, строка 107 · function

```
float SchlickPhaseFromK(float K,float CosTheta)
```

AST · строки 107–112

```
109 Объявляет — const float SchlickPhaseFactor = 1.0f + K * CosTheta;
110 Объявляет — const float PhaseValue = (1.0f - K * K) / (4.0f * PI * SchlickPhaseFactor * SchlickPhaseFactor);
111 Возвращает PhaseValue
```

<a id="sym-925987"></a>

## SchlickPhase

Shaders/Private/ParticipatingMediaCommon.ush, строка 113 · function

```
float SchlickPhase(float G,float CosTheta)
```

AST · строки 113–117

```
115 Объявляет — const float K = 1.55f * G - 0.55f * G * G * G;
116 Возвращает SchlickPhaseFromK(K, CosTheta)
```

<a id="sym-925988"></a>

## HenyeyGreensteinPhaseInvertCDF

Shaders/Private/ParticipatingMediaCommon.ush, строка 120 · function

```
float HenyeyGreensteinPhaseInvertCDF(float E,float G)
```

AST · строки 120–131

```
124 Объявляет — float t0 = (1.0 - G) + G * E;
125 Объявляет — float t1 = (1.0 - E) + E * E;
126 Объявляет — float t2 = t1 + (G * E) * t0;
127 Объявляет — float t3 = (2.0 * E - 1.0) - G * G;
128 Объявляет — float Num = t3 + (2.0 * G) * t2;
129 Объявляет — float Den = t0 + G * E;
130 Возвращает Num / (Den * Den)
```

<a id="sym-925989"></a>

## ImportanceSampleHenyeyGreensteinPhase

Shaders/Private/ParticipatingMediaCommon.ush, строка 134 · function

```
float4 ImportanceSampleHenyeyGreensteinPhase(float2 E,float G)
```

AST · строки 134–143

```
136 Объявляет — float Phi = 2.0f * PI * E.x;
137 Объявляет — float CosTheta = HenyeyGreensteinPhaseInvertCDF(E.y, G);
138 Объявляет — float SinTheta = sqrt(max(0.0f, 1.0f - CosTheta * CosTheta));
140 Объявляет — float3 H = float3(SinTheta * sin(Phi), SinTheta * cos(Phi), CosTheta);
142 Возвращает float4(H, HenyeyGreensteinPhase(G, CosTheta))
```

<a id="sym-925990"></a>

## RayleighPhaseInvertCdf

Shaders/Private/ParticipatingMediaCommon.ush, строка 146 · function

```
float RayleighPhaseInvertCdf(float E)
```

AST · строки 146–154

```
150 Объявляет — float Z = E * 4.0 - 2.0;
151 Объявляет — float InvZ = sqrt(Z * Z + 1.0);
152 Объявляет — float u = pow(Z + InvZ, 1.0 / 3.0);
153 Возвращает u - rcp(u)
```

<a id="sym-925991"></a>

## ImportanceSampleRayleigh

Shaders/Private/ParticipatingMediaCommon.ush, строка 156 · function

```
float4 ImportanceSampleRayleigh(float2 E)
```

AST · строки 156–163

```
158 Объявляет — float Phi = 2.0f * PI * E.x;
159 Объявляет — float CosTheta = RayleighPhaseInvertCdf(E.y);
160 Объявляет — float SinTheta = sqrt(max(0.0f, 1.0f - CosTheta * CosTheta));
161 Объявляет — float3 H = float3(SinTheta * sin(Phi), SinTheta * cos(Phi), CosTheta);
162 Возвращает float4(H, RayleighPhase(CosTheta))
```

<a id="sym-925992"></a>

## TransmittanceToExtinction

Shaders/Private/ParticipatingMediaCommon.ush, строка 170 · function

```
float3 TransmittanceToExtinction(in float3 TransmittanceColor,in float ThicknessMeters)
```

AST · строки 170–175

```
174 Возвращает -log(clamp(TransmittanceColor, PARTICIPATING_MEDIA_MIN_TRANSMITTANCE, 1.0f)) / max(PARTICIPATING_MEDIA_MIN_MFP_METER, ThicknessMeters)
```

<a id="sym-925993"></a>

## TransmittanceToMeanFreePath

Shaders/Private/ParticipatingMediaCommon.ush, строка 177 · function

```
float3 TransmittanceToMeanFreePath(in float3 TransmittanceColor,in float ThicknessMeters)
```

AST · строки 177–180

```
179 Возвращает 1.0f / max(PARTICIPATING_MEDIA_MIN_EXTINCTION, TransmittanceToExtinction(TransmittanceColor, ThicknessMeters))
```

<a id="sym-925994"></a>

## ExtinctionToTransmittance

Shaders/Private/ParticipatingMediaCommon.ush, строка 182 · function

```
float3 ExtinctionToTransmittance(in float3 Extinction,in float ThicknessMeters)
```

Возвращает результат exp с аргументами -Extinction * ThicknessMeters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает exp(-Extinction * ThicknessMeters)
```

<a id="sym-925995"></a>

## MeanFreePathToTransmittance

Shaders/Private/ParticipatingMediaCommon.ush, строка 187 · function

```
float3 MeanFreePathToTransmittance(in float3 MeanFreePath,in float ThicknessMeters)
```

AST · строки 187–190

```
189 Возвращает exp(-ThicknessMeters / max(MeanFreePath, PARTICIPATING_MEDIA_MIN_MFP_METER))
```

<a id="sym-925996"></a>

## IsotropicMediumSlabDirectionalAlbedoFade

Shaders/Private/ParticipatingMediaCommon.ush, строка 197 · function

```
float3 IsotropicMediumSlabDirectionalAlbedoFade(float3 BaseColor,float3 MFP)
```

AST · строки 197–209

```
199 Объявляет — float3 Fade;
201 Объявляет — const float BaseColorFadesOutBelowPercentage = 10.0f;
202 Записывает в Fade значение saturate(BaseColor * BaseColorFadesOutBelowPercentage)
204 Объявляет — const float FitLastMeasuredSampleMFP = 20.0f;
205 Объявляет — const float AlbedoIsZeroForMFP = 1000.0f;
206 Обновляет Fade операцией *= с saturate(1.0f - (MFP - FitLastMeasuredSampleMFP) / (AlbedoIsZeroForMFP - FitLastMeasuredSampleMFP))
208 Возвращает Fade
```

<a id="sym-925997"></a>

## IsotropicMediumSlabPunctualDirectionalAlbedoALU

Shaders/Private/ParticipatingMediaCommon.ush, строка 212 · function

```
float3 IsotropicMediumSlabPunctualDirectionalAlbedoALU(FParticipatingMedia PM)
```

AST · строки 212–224

```
216 Объявляет — const float3 MFP = max(0.01f, PM.MeanFreePath);
218 Объявляет — const float3 EvaluateForBaseColor1 = 0.0855674 / (0.237742 + (MFP + ((0.0310849 - MFP) / (1.95492 * MFP + 2.07238))));
219 Объявляет — const float3 EvaluateForBaseColor01 = 0.0167964 / (0.541037 * (pow(1.17902, (-4.33046) / MFP) * (-0.294969 + MFP)) + 0.797592);
222 Объявляет — float3 FinalEvaluate = lerp(EvaluateForBaseColor01, EvaluateForBaseColor1, (PM.BaseColor - 0.1f) / (1.0f - 0.1f));
223 Возвращает FinalEvaluate * IsotropicMediumSlabDirectionalAlbedoFade(PM.BaseColor, MFP)
```

<a id="sym-925998"></a>

## IsotropicMediumSlabDirectionalAlbedoFadeLUT

Shaders/Private/ParticipatingMediaCommon.ush, строка 231 · function

```
float IsotropicMediumSlabDirectionalAlbedoFadeLUT(float MFP)
```

AST · строки 231–238

```
234 Объявляет — const float FitLastMeasuredSampleMFP = 10.0f;
235 Объявляет — const float AlbedoIsZeroForMFP = 640.0f;
236 Объявляет — const float Fade = saturate(1.0f - (MFP - FitLastMeasuredSampleMFP) / (AlbedoIsZeroForMFP - FitLastMeasuredSampleMFP));
237 Возвращает Fade
```

<a id="sym-925999"></a>

## IsotropicMediumSlabPunctualDirectionalAlbedoLUT

Shaders/Private/ParticipatingMediaCommon.ush, строка 248 · function

```
float IsotropicMediumSlabPunctualDirectionalAlbedoLUT(float MFP,float BaseColor,float NoV,float NoL)
```

AST · строки 248–294

```
259 Объявляет — const float4 LUTDim = float4(11.0f, 11.0, 9.0f, 8.0f);
260 Объявляет — const float4 LUTDimInv = 1.0f / LUTDim;
261 Объявляет — const float4 LUTMin = 0.5f * LUTDimInv;
262 Объявляет — const float4 LUTMax = (LUTDim - 0.5f) * LUTDimInv;
263 Объявляет — const float4 LUTLen = (LUTDim - 1.0f) * LUTDimInv;
265 Объявляет — const float PIOver2 = PI / 2.0f;
266 Объявляет — const float LightAngleNorm = saturate(acosFast(saturate(NoL)) / PIOver2);
267 Объявляет — const float ViewAngleNorm = saturate(acosFast(saturate(NoV)) / PIOver2);
269 Объявляет — float4 UVs = float4(MFP / 10.0f, BaseColor, LightAngleNorm, ViewAngleNorm);
270 Записывает в UVs значение LUTMin + LUTLen * UVs
272 Объявляет — float FourthCoord = ViewAngleNorm * LUTDim.w;
273 Объявляет — float FourthCoord0 = floor(FourthCoord);
274 Записывает в FourthCoord0 значение min(FourthCoord0, LUTDim.w - 1.0)
275 Объявляет — float FourthCoord1 = FourthCoord0 + 1.0;
276 Записывает в FourthCoord1 значение min(FourthCoord1, LUTDim.w - 1.0)
277 Объявляет — float FourthCoordLerp = saturate(FourthCoord - FourthCoord0);
279 Объявляет — const float LUT3DDimZ = LUTDim.z * LUTDim.w;
280 Объявляет — const float LUT4DUvDimZ = (LUTDim.z - 1.0) / LUT3DDimZ;
281 Объявляет — const float LUT4DUvStepW = (LUTDim.z ) / LUT3DDimZ;
282 Объявляет — const float EdgeOffset = (0.5) / LUT3DDimZ;
284 Объявляет — float3 UVW0 = float3(UVs.x, UVs.y, EdgeOffset + FourthCoord0 * LUT4DUvStepW + LightAngleNorm * LUT4DUvDimZ);
285 Объявляет — float3 UVW1 = float3(UVs.x, UVs.y, EdgeOffset + FourthCoord1 * LUT4DUvStepW + LightAngleNorm * LUT4DUvDimZ);
287 Объявляет — float Value0 = View.SimpleVolumeTexture.SampleLevel(SharedSimpleVolumeTextureSampler, UVW0, 0);
288 Объявляет — float Value1 = View.SimpleVolumeTexture.SampleLevel(SharedSimpleVolumeTextureSampler, UVW1, 0);
290 Объявляет — float DirectionalAlbedo = lerp(Value0, Value1, FourthCoordLerp);
292 Объявляет — const float Fade = IsotropicMediumSlabDirectionalAlbedoFadeLUT(MFP);
293 Возвращает DirectionalAlbedo * Fade
```

<a id="sym-926000"></a>

## IsotropicMediumSlabPunctualDirectionalAlbedoLUT

Shaders/Private/ParticipatingMediaCommon.ush, строка 296 · function

```
float3 IsotropicMediumSlabPunctualDirectionalAlbedoLUT(FParticipatingMedia PM,float NoV,float NoL)
```

AST · строки 296–303

```
298 Возвращает float3( IsotropicMediumSlabPunctualDirectionalAlbedoLUT(PM.MeanFreePath.r, PM.BaseColor.r, NoV, NoL), IsotropicMediumSlabPunctualDirectionalAlbedoLUT(PM.MeanFreePath.g, PM.BaseColor.g, NoV, NoL), IsotropicMediumSlabPunctualDirectionalAlbedoLUT(PM.MeanFreePath.b, PM.BaseColor.b, NoV, NoL) )
```

