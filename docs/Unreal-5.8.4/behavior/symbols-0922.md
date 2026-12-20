# Записи 921001–922000

[По модулям](README.md) · [Предыдущий том](symbols-0921.md) · [Следующий том](symbols-0923.md)

<a id="sym-921001"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 489 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921002"></a>

## CopyPackedAttribute

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 567 · prototype

```
CopyPackedAttribute(PackedRestPosition,PackedDeformerPosition)
```

Вхождение вызова · строки 567–567

```
567 В теле другой функции вызывается CopyPackedAttribute(PackedRestPosition, PackedDeformerPosition). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921003"></a>

## CopyPackedAttribute

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 573 · prototype

```
CopyPackedAttribute(PackedRestPosition,PackedDeformerPosition)
```

Вхождение вызова · строки 573–573

```
573 В теле другой функции вызывается CopyPackedAttribute(PackedRestPosition, PackedDeformerPosition). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921004"></a>

## WritePackedHairControlPointPosition

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 589 · prototype

```
WritePackedHairControlPointPosition(OutRenDeformedPositionBuffer,VertexIndex,PackedRestPosition,OutPosition,RenPositionOffset)
```

Вхождение вызова · строки 589–589

```
589 В теле другой функции вызывается WritePackedHairControlPointPosition(OutRenDeformedPositionBuffer, VertexIndex, PackedRestPosition, OutPosition, RenPositionOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921005"></a>

## WaveReadLaneFirstTriangle

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 599 · function

```
FRootBasis WaveReadLaneFirstTriangle(FRootBasis In)
```

AST · строки 599–613

```
601 Объявляет — FRootBasis Out;
602 Записывает в Out.RestBasis.BaseO значение WaveReadLaneFirst(In.RestBasis.BaseO)
603 Записывает в Out.RestBasis.BaseT значение WaveReadLaneFirst(In.RestBasis.BaseT)
604 Записывает в Out.RestBasis.BaseB значение WaveReadLaneFirst(In.RestBasis.BaseB)
605 Записывает в Out.RestBasis.BaseN значение WaveReadLaneFirst(In.RestBasis.BaseN)
607 Записывает в Out.DeformedBasis.BaseO значение WaveReadLaneFirst(In.DeformedBasis.BaseO)
608 Записывает в Out.DeformedBasis.BaseT значение WaveReadLaneFirst(In.DeformedBasis.BaseT)
609 Записывает в Out.DeformedBasis.BaseB значение WaveReadLaneFirst(In.DeformedBasis.BaseB)
610 Записывает в Out.DeformedBasis.BaseN значение WaveReadLaneFirst(In.DeformedBasis.BaseN)
612 Возвращает Out
```

<a id="sym-921006"></a>

## WaveReadLaneFirstCurveData

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 615 · function

```
FGuideCurveData WaveReadLaneFirstCurveData(FGuideCurveData In)
```

AST · строки 615–622

```
617 Объявляет — FGuideCurveData Out;
618 Записывает в Out.CurveIndices значение WaveReadLaneFirst(In.CurveIndices)
619 Записывает в Out.CurveWeights значение WaveReadLaneFirst(In.CurveWeights)
620 Записывает в Out.RootPointIndices значение WaveReadLaneFirst(In.RootPointIndices)
621 Возвращает Out
```

<a id="sym-921007"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 727 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921008"></a>

## CopyPackedAttribute

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 791 · prototype

```
CopyPackedAttribute(PackedRestPosition,PackedDeformerPosition)
```

Реализация для этой записи пока не установлена.

<a id="sym-921009"></a>

## CopyPackedAttribute

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 797 · prototype

```
CopyPackedAttribute(PackedRestPosition,PackedDeformerPosition)
```

Реализация для этой записи пока не установлена.

<a id="sym-921010"></a>

## WritePackedHairControlPointPosition

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 812 · prototype

```
WritePackedHairControlPointPosition(OutRenDeformedPositionBuffer,VertexIndex,PackedRestPosition,OutPosition,RenPositionOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-921011"></a>

## ToSeedHash

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 844 · function

```
uint ToSeedHash(uint In)
```

AST · строки 844–856

```
846 Объявляет — const uint InLo8bits = In & 0xFF;
847 Объявляет — const uint InHi8btis = (In >> 8) & 0xFF;
850 Объявляет — uint Hash = 0;
851 Записывает в Hash значение Hash * 17
852 Записывает в Hash значение Hash ^ InLo8bits
853 Записывает в Hash значение Hash * 17
854 Записывает в Hash значение Hash ^ InHi8btis
855 Возвращает (Hash & 0xFF)
```

<a id="sym-921012"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 888 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921013"></a>

## CopyPackedHairControlPoint

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 928 · prototype

```
CopyPackedHairControlPoint(OutBuffer,InBuffer,PointIndex)
```

Вхождение вызова · строки 928–928

```
928 В теле другой функции вызывается CopyPackedHairControlPoint(OutBuffer, InBuffer, PointIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921014"></a>

## ReadCachePosition

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 959 · function

```
float3 ReadCachePosition(uint InCachePointIndex)
```

AST · строки 959–972

```
961 Объявляет — const uint Index3 = InCachePointIndex * 3;
962 Объявляет — const float3 InPosition0 = float3( InPosition0Buffer[Index3], InPosition0Buffer[Index3+1], InPosition0Buffer[Index3+2]);
967 Объявляет — const float3 InPosition1 = float3( InPosition1Buffer[Index3], InPosition1Buffer[Index3+1], InPosition1Buffer[Index3+2]);
971 Возвращает lerp(InPosition0, InPosition1, InterpolationFactor)
```

<a id="sym-921015"></a>

## ReadCacheRadius

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 974 · function

```
float ReadCacheRadius(uint InCachePointIndex)
```

Возвращает результат lerp с аргументами InRadius0Buffer[InCachePointIndex], InRadius1Buffer[InCachePointIndex], InterpolationFactor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 974–977

```
976 Возвращает lerp(InRadius0Buffer[InCachePointIndex], InRadius1Buffer[InCachePointIndex], InterpolationFactor)
```

<a id="sym-921016"></a>

## WriteHairControlPointPosition

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 1043 · prototype

```
WriteHairControlPointPosition(OutDeformedBuffer,RestPointIndex,CP,DeformedPositionOffset,MaxHairRadius)
```

Вхождение вызова · строки 1043–1043

```
1043 В теле другой функции вызывается WriteHairControlPointPosition(OutDeformedBuffer, RestPointIndex, CP, DeformedPositionOffset, MaxHairRadius). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921017"></a>

## radicalInverse_VdC

Shaders/Private/HairStrands/HairStrandsLUT.usf, строка 28 · function

```
float radicalInverse_VdC(uint bits)
```

AST · строки 28–35

```
29 Записывает в bits значение (bits << 16u) | (bits >> 16u)
30 Записывает в bits значение ((bits & 0x55555555u) << 1u) | ((bits & 0xAAAAAAAAu) >> 1u)
31 Записывает в bits значение ((bits & 0x33333333u) << 2u) | ((bits & 0xCCCCCCCCu) >> 2u)
32 Записывает в bits значение ((bits & 0x0F0F0F0Fu) << 4u) | ((bits & 0xF0F0F0F0u) >> 4u)
33 Записывает в bits значение ((bits & 0x00FF00FFu) << 8u) | ((bits & 0xFF00FF00u) >> 8u)
34 Возвращает float(bits) * 2.3283064365386963e-10
```

<a id="sym-921018"></a>

## hammersley2d

Shaders/Private/HairStrands/HairStrandsLUT.usf, строка 37 · function

```
float2 hammersley2d(uint i,uint N)
```

AST · строки 37–40

```
39 Возвращает float2(float(i)/float(N), radicalInverse_VdC(i))
```

<a id="sym-921019"></a>

## GetAtlasCoord2d

Shaders/Private/HairStrands/HairStrandsLUT.usf, строка 45 · function

```
uint2 GetAtlasCoord2d(uint3 PixelCoord)
```

AST · строки 45–50

```
47 Объявляет — const uint AbsorptionCountSqrt = uint(floor(sqrt(AbsorptionCount)));
48 Объявляет — const uint2 TileCoord = uint2(PixelCoord.z % AbsorptionCountSqrt, PixelCoord.z / AbsorptionCountSqrt);
49 Возвращает uint2(PixelCoord.x + TileCoord.x * ThetaCount, PixelCoord.y + TileCoord.y * RoughnessCount)
```

<a id="sym-921020"></a>

## DecodeVelocityFromTexture

Shaders/Private/HairStrands/HairStrandsMaterialCommon.ush, строка 4 · prototype

```
float3 DecodeVelocityFromTexture(float4 In)
```

Реализация для этой записи пока не установлена.

<a id="sym-921021"></a>

## GetInterpolants

Shaders/Private/HairStrands/HairStrandsMaterialCommon.ush, строка 60 · function

```
FVertexFactoryInterpolantsVSToPS GetInterpolants(uint PrimitiveId,uint HairControlPointId,inout FHairVertexData OutHairVertex)
```

AST · строки 60–82

```
62 Объявляет — FMaterialVertexParameters Empty = MakeInitializedMaterialVertexParameters();
64 Объявляет — FVertexFactoryInput Input;
66 Вызывает VF_GPUSCENE_SET_INPUT_FOR_HAIR(Input, PrimitiveId, 0U)
69 Записывает в Input.VertexId значение HairControlPointId * HAIR_POINT_TO_VERTEX
71 Объявляет — FVertexFactoryIntermediates Intermediates = GetVertexFactoryIntermediates(Input);
72 Объявляет — FVertexFactoryInterpolantsVSToPS Interpolants = VertexFactoryGetInterpolantsVSToPS(Input, Intermediates, Empty);
74 Записывает в OutHairVertex.World_P значение VertexFactoryGetWorldPositionRaw(Input, Intermediates, false).xyz
75 Записывает в OutHairVertex.World_P_Prev значение VertexFactoryGetPreviousWorldPosition(Input, Intermediates, false).xyz
77 Объявляет — const FHairControlPoint ControlPoint = GetVertexPosition(Input, false);
78 Записывает в OutHairVertex.Radius значение ControlPoint.WorldRadius
79 Записывает в OutHairVertex.bIsValid значение ControlPoint.Type != HAIR_CONTROLPOINT_END
81 Возвращает Interpolants
```

<a id="sym-921022"></a>

## Evaluate

Shaders/Private/HairStrands/HairStrandsMaterialCommon.ush, строка 84 · function

```
FEvaluateOutput Evaluate(in float2 SamplePixelCoord,in float SampleDepth,in uint SampleControlPointId,in uint SampleCoverage8bit,in uint PrimitiveId,in bool bUpdateSampleCoverage,in bool bInterpolationEnabled)
```

AST · строки 84–280

```
94 Объявляет — const float SceneDepth = ConvertFromDeviceZ(SampleDepth);
95 Объявляет — const float2 UV = SamplePixelCoord / float2(View.BufferSizeAndInvSize.xy);
96 Объявляет — const float2 ScreenPosition = (UV - View.ScreenPositionScaleBias.wz) / View.ScreenPositionScaleBias.xy;
97 Объявляет — const float3 World_P = mul(float4(GetScreenPositionForProjectionType(ScreenPosition, SceneDepth), SceneDepth, 1), View.ScreenToTranslatedWorld).xyz;
99 Объявляет — float3 Velocity_World_P;
100 Объявляет — float3 Velocity_World_P_Prev;
101 Объявляет — float WorldStrandRadius = 0;
102 Объявляет — FVertexFactoryInterpolantsVSToPS Interpolants;
104 Объявляет — const uint HairControlPointId0 = SampleControlPointId;
106 Объявляет — FHairVertexData Vertex0;
107 Объявляет — FVertexFactoryInterpolantsVSToPS Interpolants0 = GetInterpolants(PrimitiveId, HairControlPointId0, Vertex0);
108 Записывает в Interpolants значение Interpolants0
110 Объявляет — float SegmentU = 0.0f;
111 Объявляет — float SegmentV = 0.5f;
112 Если (bInterpolationEnabled)
114   Объявляет — const uint HairControlPointId1 = HairControlPointId0 + 1;
116   Объявляет — FHairVertexData Vertex1;
117   Объявляет — FVertexFactoryInterpolantsVSToPS Interpolants1 = GetInterpolants(PrimitiveId, HairControlPointId1, Vertex1);
121   Объявляет — const float3 A = (World_P - Vertex0.World_P);
122   Объявляет — const float3 B = (Vertex1.World_P - Vertex0.World_P);
124   Объявляет — const float CosA = dot(A, B);
125   Объявляет — const float LengthB2 = dot(B, B);
126   Записывает в SegmentU значение LengthB2 > 0 ? saturate(CosA / LengthB2) : 0
131   Объявляет — const float3 W = cross(A, B);
132   Объявляет — const bool bIsRight = dot(W, View.ViewForward) < 0;
133   Объявляет — const float WorldV = length(A - B * SegmentU);
134   Записывает в WorldStrandRadius значение lerp(Vertex0.Radius, Vertex1.Radius, SegmentU)
135   Записывает в SegmentV значение WorldV / WorldStrandRadius
136   Записывает в SegmentV значение bIsRight ? SegmentV * 0.5f + 0.5f : (1 - SegmentV) * 0.5f
139   Записывает в Velocity_World_P значение lerp(Vertex0.World_P, Vertex1.World_P, SegmentU)
140   Записывает в Velocity_World_P_Prev значение lerp(Vertex0.World_P_Prev, Vertex1.World_P_Prev, SegmentU)
142   Записывает в Interpolants.TangentToWorld0 значение lerp(Interpolants0.TangentToWorld0, Interpolants1.TangentToWorld0, SegmentU)
143   Записывает в Interpolants.TangentToWorld2 значение lerp(Interpolants0.TangentToWorld2, Interpolants1.TangentToWorld2, SegmentU)
145 Иначе
147   Записывает в WorldStrandRadius значение Vertex0.Radius
148   Записывает в Interpolants.TangentToWorld0 значение Interpolants0.TangentToWorld0
149   Записывает в Interpolants.TangentToWorld2 значение Interpolants0.TangentToWorld2
150   Записывает в Velocity_World_P значение Vertex0.World_P
151   Записывает в Velocity_World_P_Prev значение Vertex0.World_P_Prev
154 Записывает в Interpolants.TangentToWorld0 значение normalize(Interpolants.TangentToWorld0)
155 Записывает в Interpolants.TangentToWorld2 значение normalize(Interpolants.TangentToWorld2)
157 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
158   Записывает в Interpolants.InstanceId значение GetPrimitiveData(PrimitiveId).InstanceSceneDataOffset
160 Записывает в Interpolants.HairControlPointId значение HairControlPointId0
161 Записывает в Interpolants.HairPrimitiveUV значение float2(SegmentU, SegmentV)
164 Объявляет — float4 EncodedVelocity = 0;
166 Объявляет — const float4 ScreenPos = mul(float4(Velocity_World_P.xyz, 1), ResolvedView.TranslatedWorldToClip);
167 Объявляет — const float4 PrevScreenPos = mul(float4(Velocity_World_P_Prev.xyz, 1), ResolvedView.PrevTranslatedWorldToClip);
169 Объявляет — const float3 Velocity = Calculate3DVelocity(ScreenPos, PrevScreenPos);
170 Записывает в EncodedVelocity значение EncodeVelocityToTexture(Velocity)
175 Объявляет — const float4 SvPosition = float4(SamplePixelCoord, SampleDepth, 1);
179 Объявляет — float Coverage = 1;
180 Если (bUpdateSampleCoverage)
182   Объявляет — const bool bUseStableRasterization = UseStableRasterization();
184   Объявляет — FHairRenderInfo HairRenderInfo = GetHairRenderInfo(ResolvedView.HairRenderInfo, ResolvedView.HairRenderInfoBits, bUseStableRasterization);
185   Объявляет — const float LocalSceneDepth = ConvertFromDeviceZ(SvPosition.z);
186   Объявляет — const float PixelRadius = ConvertGivenDepthRadiusForProjectionType(HairRenderInfo.RadiusAtDepth1Primary, LocalSceneDepth);
187   Записывает в Coverage значение saturate(WorldStrandRadius / max(WorldStrandRadius, PixelRadius) * MaterialPass_HairCoverageScale)
189   Записывает в SampleCoverage8bit значение min(uint(Coverage * 0xFF), 0xFFu)
195 Объявляет — FHairSample OutSample = (FHairSample)0;
196 Записывает в OutSample.Depth значение SampleDepth
197 Записывает в OutSample.Coverage8bit значение SampleCoverage8bit
198 Записывает в OutSample.ControlPointId значение SampleControlPointId
199 Записывает в OutSample.MacroGroupId значение MaterialPass_MacroGroupId
200 Записывает в OutSample.LightChannelMask значение MaterialPass_LightChannelMask
201 Записывает в OutSample.Flags значение MaterialPass_Flags
205 Объявляет — const bool bIsFrontFace = true;
206 Объявляет — FMaterialPixelParameters MaterialParameters = GetMaterialPixelParameters(Interpolants, SvPosition);
207 Объявляет — FPixelMaterialInputs PixelMaterialInputs;
209 Объявляет — float4 LocalScreenPosition = SvPositionToResolvedScreenPosition(SvPosition);
210 Объявляет — float3 TranslatedWorldPosition = SvPositionToResolvedTranslatedWorld(SvPosition);
211 Вызывает CalcMaterialParametersEx(MaterialParameters, PixelMaterialInputs, SvPosition, LocalScreenPosition, bIsFrontFace, TranslatedWorldPosition, TranslatedWorldPosition)
213 Ветка препроцессора — #if MATERIAL_IS_SUBSTRATE && MATERIAL_SHADINGMODEL_HAIR
214   Объявляет — FSubstratePixelHeader SubstratePixelHeader = MaterialParameters.GetFrontSubstrateHeader();
215   Вызывает SubstratePixelHeader.SetCastContactShadow(GetPrimitiveData(MaterialParameters).Flags & PRIMITIVE_SCENE_DATA_FLAG_CAST_SHADOWS)
216   Вызывает SubstratePixelHeader.SetDynamicIndirectShadowCasterRepresentation(GetPrimitiveData(MaterialParameters).Flags & PRIMITIVE_SCENE_DATA_FLAG_HAS_CAPSULE_REPRESENTATION)
218   Объявляет — float3 Tangent = float3(0,1,0);
224   Объявляет — const float3 V = MaterialParameters.CameraVector;
225   Объявляет — const FSubstrateIntegrationSettings Settings = InitSubstrateIntegrationSettings(false /*bForceFullyRough*/, false /*bRoughDiffuse*/, -1 /*PeelLayersAboveDepth*/, false/*bRoughnessTracking*/);
226   Вызывает SubstratePixelHeader.SubstrateUpdateTree(V, Settings)
227   Объявляет — FSubstrateBSDF HairBSDF = SubstratePixelHeader.SubstrateTree.BSDFs[0];
229   Записывает в OutSample.BaseColor значение HAIR_BASECOLOR(HairBSDF)
230   Записывает в OutSample.Roughness значение HAIR_ROUGHNESS(HairBSDF)
231   Записывает в OutSample.Specular значение HAIR_SPECULAR(HairBSDF)
232   Записывает в OutSample.Backlit значение HAIR_BACKLIT(HairBSDF)
233   Записывает в OutSample.Emissive значение BSDF_GETEMISSIVE(HairBSDF)
234   Записывает в Tangent значение normalize(MaterialParameters.SharedLocalBases.Normals[BSDF_GETSHAREDLOCALBASISID(HairBSDF)])
237   Ветка препроцессора — #if HAIRSTRANDS_HAS_NORMAL_CONNECTED
238     Ветка препроцессора — #if MATERIAL_TANGENTSPACENORMAL
240       Объявляет — float3 LocalTangent = mul(Tangent, transpose(MaterialParameters.TangentToWorld));
241       Записывает в OutSample.Tangent значение normalize(mul(RotateLocalHairTangent(LocalTangent), MaterialParameters.TangentToWorld))
242       Ветка препроцессора — #else // Tangent in World space (likely provided by the HairAttributes node)
243         Записывает в OutSample.Tangent значение Tangent
245     Ветка препроцессора — #else
246       Записывает в OutSample.Tangent значение normalize(Interpolants.TangentToWorld2.xyz)
248   Ветка препроцессора — #else
250     Записывает в OutSample.BaseColor значение GetMaterialBaseColor(PixelMaterialInputs)
251     Записывает в OutSample.Roughness значение GetMaterialRoughness(PixelMaterialInputs)
252     Записывает в OutSample.Specular значение GetMaterialSpecular(PixelMaterialInputs)
253     Записывает в OutSample.Backlit значение saturate(GetMaterialCustomData0(PixelMaterialInputs))
254     Записывает в OutSample.Emissive значение GetMaterialEmissive(PixelMaterialInputs)
255     Объявляет — float3 Tangent = normalize(GetMaterialNormalRaw(PixelMaterialInputs));
257     Ветка препроцессора — #if HAIRSTRANDS_HAS_NORMAL_CONNECTED
258       Ветка препроцессора — #if MATERIAL_TANGENTSPACENORMAL
259         Записывает в OutSample.Tangent значение normalize(mul(RotateLocalHairTangent(Tangent), MaterialParameters.TangentToWorld))
260         Ветка препроцессора — #else // Tangent in World space (likely provided by the HairAttributes node)
261           Записывает в OutSample.Tangent значение Tangent
263       Ветка препроцессора — #else
264         Записывает в OutSample.Tangent значение normalize(Interpolants.TangentToWorld2.xyz)
269 Ветка препроцессора — #if USE_DEVELOPMENT_SHADERS
271   Записывает в OutSample.BaseColor значение OutSample.BaseColor * View.DiffuseOverrideParameter.w + View.DiffuseOverrideParameter.xyz
276 Объявляет — FEvaluateOutput Out;
277 Записывает в Out.NodeData значение OutSample
278 Записывает в Out.NodeVelocity значение EncodedVelocity
279 Возвращает Out
```

<a id="sym-921023"></a>

## DecodeVelocityFromTexture

Shaders/Private/HairStrands/HairStrandsMaterialVS.usf, строка 3 · prototype

```
float3 DecodeVelocityFromTexture(float4 In)
```

Реализация для этой записи пока не установлена.

<a id="sym-921024"></a>

## ReadMeshSectionData

Shaders/Private/HairStrands/HairStrandsMesh.usf, строка 186 · function

```
FMeshSectionData ReadMeshSectionData(uint InSectionIndex)
```

AST · строки 186–199

```
188 Объявляет — const uint4 Packed = MeshSectionBuffer[InSectionIndex];
190 Объявляет — FMeshSectionData Out;
191 Записывает в Out.MaxIndexCount значение Packed.x
192 Записывает в Out.MaxVertexCount значение Packed.y
193 Записывает в Out.IndexOffset значение Packed.z
194 Записывает в Out.UVsChannelOffset значение BitFieldExtractU32(Packed.w, 8, 0)
195 Записывает в Out.UVsChannelCount значение BitFieldExtractU32(Packed.w, 8, 8)
196 Записывает в Out.bIsSwapped значение BitFieldExtractU32(Packed.w, 1, 16)
197 Записывает в Out.bUseFaceNormal значение BitFieldExtractU32(Packed.w, 1, 17)
198 Возвращает Out
```

<a id="sym-921025"></a>

## GetHairMeshTriangle

Shaders/Private/HairStrands/HairStrandsMesh.usf, строка 201 · function

```
FHairMeshTriangle GetHairMeshTriangle(uint InTriangleIndex,FMeshSectionData MeshSectionData,bool bPrevious,bool bUseVertexTangent)
```

AST · строки 201–230

```
203 Объявляет — const bool bSamplePrev = (MeshSectionData.bIsSwapped > 0 && !bPrevious) || (MeshSectionData.bIsSwapped == 0 && bPrevious);
204 Если (bSamplePrev)
206   Возвращает GetHairMeshTriangle( InTriangleIndex, MeshPreviousPositionBuffer, MeshTangentBuffer, MeshIndexBuffer, MeshSectionData.IndexOffset, MeshSectionData.MaxIndexCount, MeshSectionData.MaxVertexCount, TangentFormat, bUseVertexTangent)
217 Иначе
219   Возвращает GetHairMeshTriangle( InTriangleIndex, MeshPositionBuffer, MeshTangentBuffer, MeshIndexBuffer, MeshSectionData.IndexOffset, MeshSectionData.MaxIndexCount, MeshSectionData.MaxVertexCount, TangentFormat, bUseVertexTangent)
```

<a id="sym-921026"></a>

## GetTriangleFaceNormal

Shaders/Private/HairStrands/HairStrandsMesh.usf, строка 232 · function

```
float3 GetTriangleFaceNormal(FHairMeshTriangle Tri)
```

AST · строки 232–237

```
234 Объявляет — const float3 E0 = Tri.P1 - Tri.P0;
235 Объявляет — const float3 E1 = Tri.P2 - Tri.P0;
236 Возвращает normalize(cross(E1, E0))
```

<a id="sym-921027"></a>

## GetOffsetCurrPosition

Shaders/Private/HairStrands/HairStrandsMesh.usf, строка 292 · function

```
float3 GetOffsetCurrPosition()
```

AST · строки 292–292

```
292 Возвращает RootTriangleCurrPositionBuffer[0].xyz
```

<a id="sym-921028"></a>

## GetOffsetPrevPosition

Shaders/Private/HairStrands/HairStrandsMesh.usf, строка 296 · function

```
float3 GetOffsetPrevPosition()
```

AST · строки 296–296

```
296 Возвращает RootTrianglePrevPositionBuffer[0].xyz
```

<a id="sym-921029"></a>

## GetOffsetCurrPosition

Shaders/Private/HairStrands/HairStrandsMesh.usf, строка 302 · function

```
float3 GetOffsetCurrPosition()
```

AST · строки 302–302

```
302 Возвращает CPUCurrPositionOffset
```

<a id="sym-921030"></a>

## GetOffsetPrevPosition

Shaders/Private/HairStrands/HairStrandsMesh.usf, строка 303 · function

```
float3 GetOffsetPrevPosition()
```

AST · строки 303–303

```
303 Возвращает CPUPrevPositionOffset
```

<a id="sym-921031"></a>

## WritePositionOffset

Shaders/Private/HairStrands/HairStrandsMesh.usf, строка 321 · prototype

```
WritePositionOffset(OutCurrOffsetBuffer,InstanceRegisteredIndex,UpdateType,HAIR_CURR,CardLODIndex,GetOffsetCurrPosition ())
```

Вхождение вызова · строки 321–321

```
321 В теле другой функции вызывается WritePositionOffset(OutCurrOffsetBuffer, InstanceRegisteredIndex, UpdateType, HAIR_CURR, CardLODIndex, GetOffsetCurrPosition()). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921032"></a>

## WritePositionOffset

Shaders/Private/HairStrands/HairStrandsMesh.usf, строка 323 · prototype

```
WritePositionOffset(OutPrevOffsetBuffer,InstanceRegisteredIndex,UpdateType,HAIR_PREV,CardLODIndex,GetOffsetPrevPosition ())
```

Вхождение вызова · строки 323–323

```
323 В теле другой функции вызывается WritePositionOffset(OutPrevOffsetBuffer, InstanceRegisteredIndex, UpdateType, HAIR_PREV, CardLODIndex, GetOffsetPrevPosition()). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921033"></a>

## ReadPackedHairPosition

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 12 · function

```
FPackedHairPosition ReadPackedHairPosition(ByteAddressBuffer InBuffer,uint InPointIndex)
```

Возвращает результат InBuffer.Load2 с аргументами InPointIndex * FPackedHairPositionStrideInBytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает InBuffer.Load2(InPointIndex * FPackedHairPositionStrideInBytes)
```

<a id="sym-921034"></a>

## WritePackedHairPosition

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 17 · function

```
void WritePackedHairPosition(RWByteAddressBuffer InBuffer,uint InPointIndex,FPackedHairPosition In)
```

Передаёт управление InBuffer.Store2 с аргументами InPointIndex * FPackedHairPositionStrideInBytes, In. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает InBuffer.Store2(InPointIndex * FPackedHairPositionStrideInBytes, In)
```

<a id="sym-921035"></a>

## CopyPackedAttribute

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 22 · function

```
void CopyPackedAttribute(inout FPackedHairPosition Out,in FPackedHairPosition In)
```

AST · строки 22–26

```
25 Записывает в Out.y значение (Out.y & 0x0000FFFF) | (In.y & 0xFFFF0000)
```

<a id="sym-921036"></a>

## CopyPackedHairControlPoint

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 28 · function

```
void CopyPackedHairControlPoint(RWByteAddressBuffer OutBuffer,ByteAddressBuffer InBuffer,uint Index)
```

AST · строки 28–32

```
30 Объявляет — const uint AddressInBytes = Index * FPackedHairPositionStrideInBytes;
31 Вызывает OutBuffer.Store2(AddressInBytes, InBuffer.Load2(AddressInBytes))
```

<a id="sym-921037"></a>

## PackHairControlPoint

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 42 · function

```
FPackedHairPosition PackHairControlPoint(FHairControlPoint CP,float3 InVF_PositionOffset,float InVF_Radius)
```

AST · строки 42–56

```
47 Объявляет — const uint UCoord8bits = PackR8(CP.UCoord);
48 Объявляет — const uint Radius6bits = PackR6(CP.WorldRadius / InVF_Radius);
49 Объявляет — const uint Type2bits = CP.Type & 0x3;
50 Обновляет CP.Position операцией -= с InVF_PositionOffset
52 Объявляет — FPackedHairPosition Out = 0;
53 Записывает в Out.x значение PackFloat2ToUInt(CP.Position.x, CP.Position.y)
54 Записывает в Out.y значение f32tof16(CP.Position.z) | (UCoord8bits << 16u) | (Radius6bits << 24u) | (Type2bits << 30u)
55 Возвращает Out
```

<a id="sym-921038"></a>

## UnpackHairControlPoint

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 58 · function

```
FHairControlPoint UnpackHairControlPoint(FPackedHairPosition In,float3 InVF_PositionOffset=0,float InVF_Radius=1,float InVF_RootScale=1,float InVF_TipScale=1)
```

AST · строки 58–73

```
65 Объявляет — FHairControlPoint Out = (FHairControlPoint)0;
66 Записывает в Out.Position значение float3(UnpackFloat2FromUInt(In.x), f16tof32(BitFieldExtractU32(In.y, 16, 0))) + InVF_PositionOffset
67 Записывает в Out.UCoord значение UnpackR8(BitFieldExtractU32(In.y, 8, 16))
68 Записывает в Out.WorldRadius значение UnpackR6(BitFieldExtractU32(In.y, 6, 24))
69 Записывает в Out.Type значение BitFieldExtractU32(In.y, 2, 30)
71 Обновляет Out.WorldRadius операцией *= с InVF_Radius * lerp(InVF_RootScale, InVF_TipScale, Out.UCoord)
72 Возвращает Out
```

<a id="sym-921039"></a>

## ReadHairControlPoint

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 75 · function

```
FHairControlPoint ReadHairControlPoint(ByteAddressBuffer InBuffer,uint InIndex,float3 InVF_PositionOffset=0,float InVF_Radius=1,float InVF_RootScale=1,float InVF_TipScale=1)
```

AST · строки 75–89

```
83 Возвращает UnpackHairControlPoint( InBuffer.Load2(InIndex * FPackedHairPositionStrideInBytes), InVF_PositionOffset, InVF_Radius, InVF_RootScale, InVF_TipScale)
```

<a id="sym-921040"></a>

## ReadHairControlPoint

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 91 · function

```
FHairControlPoint ReadHairControlPoint(RWByteAddressBuffer InBuffer,uint InIndex,float3 InVF_PositionOffset=0,float InVF_Radius=1,float InVF_RootScale=1,float InVF_TipScale=1)
```

AST · строки 91–105

```
99 Возвращает UnpackHairControlPoint( InBuffer.Load2(InIndex * FPackedHairPositionStrideInBytes), InVF_PositionOffset, InVF_Radius, InVF_RootScale, InVF_TipScale)
```

<a id="sym-921041"></a>

## WriteHairControlPointPosition

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 107 · function

```
void WriteHairControlPointPosition(RWByteAddressBuffer OutBuffer,uint InIndex,FHairControlPoint InCP,float3 InVF_PositionOffset=0,float InVF_Radius=1)
```

AST · строки 107–115

```
114 Вызывает OutBuffer.Store2(InIndex * FPackedHairPositionStrideInBytes, PackHairControlPoint(InCP, InVF_PositionOffset, InVF_Radius))
```

<a id="sym-921042"></a>

## UnpackHairControlPointCoordU

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 117 · function

```
float UnpackHairControlPointCoordU(FPackedHairPosition In)
```

AST · строки 117–120

```
119 Возвращает UnpackR8(BitFieldExtractU32(In.y, 8, 16))
```

<a id="sym-921043"></a>

## UnpackHairControlPointPosition

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 122 · function

```
float3 UnpackHairControlPointPosition(FPackedHairPosition In,float3 InVF_PositionOffset=0)
```

AST · строки 122–125

```
124 Возвращает float3(UnpackFloat2FromUInt(In.x), f16tof32(BitFieldExtractU32(In.y, 16, 0))) + InVF_PositionOffset
```

<a id="sym-921044"></a>

## ReadHairControlPointPosition

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 127 · function

```
float3 ReadHairControlPointPosition(ByteAddressBuffer InBuffer,uint InPointIndex,float3 InVF_PositionOffset=0)
```

AST · строки 127–130

```
129 Возвращает UnpackHairControlPointPosition(InBuffer.Load2(InPointIndex * FPackedHairPositionStrideInBytes), InVF_PositionOffset)
```

<a id="sym-921045"></a>

## ReadHairControlPointPosition

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 132 · function

```
float3 ReadHairControlPointPosition(RWByteAddressBuffer InBuffer,uint InPointIndex,float3 InVF_PositionOffset=0)
```

AST · строки 132–135

```
134 Возвращает UnpackHairControlPointPosition(InBuffer.Load2(InPointIndex * FPackedHairPositionStrideInBytes), InVF_PositionOffset)
```

<a id="sym-921046"></a>

## PackHairControlPointPosition

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 137 · function

```
FPackedHairPosition PackHairControlPointPosition(FPackedHairPosition InPackedData,float3 InNewPosition,float3 InPositionOffset=0)
```

AST · строки 137–145

```
139 Обновляет InNewPosition операцией -= с InPositionOffset
141 Объявляет — FPackedHairPosition Out = 0;
142 Записывает в Out.x значение PackFloat2ToUInt(InNewPosition.x, InNewPosition.y)
143 Записывает в Out.y значение f32tof16(InNewPosition.z) | (InPackedData.y & 0xFFFF0000)
144 Возвращает Out
```

<a id="sym-921047"></a>

## WritePackedHairControlPointPosition

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 147 · function

```
void WritePackedHairControlPointPosition(RWByteAddressBuffer OutBuffer,uint InIndex,FPackedHairPosition InPackedData,float3 InNewPosition,float3 InPositionOffset=0)
```

AST · строки 147–150

```
149 Вызывает OutBuffer.Store2(InIndex * FPackedHairPositionStrideInBytes, PackHairControlPointPosition(InPackedData, InNewPosition, InPositionOffset))
```

<a id="sym-921048"></a>

## PackHairControlPointRadius

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 152 · function

```
FPackedHairPosition PackHairControlPointRadius(FPackedHairPosition InPackedData,float InNewWorldRadius,float InVFRadius)
```

AST · строки 152–159

```
154 Объявляет — const uint Radius6bits = PackR6(InNewWorldRadius / InVFRadius);
156 Объявляет — FPackedHairPosition Out = InPackedData;
157 Записывает в Out.y значение (Out.y & 0xC0FFFFFF) | (Radius6bits << 24)
158 Возвращает Out
```

<a id="sym-921049"></a>

## IsValidHairStrandsSegment

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 161 · function

```
bool IsValidHairStrandsSegment(const FHairControlPoint CP0,const FHairControlPoint CP1)
```

AST · строки 161–164

```
163 Возвращает !(CP0.Type == HAIR_CONTROLPOINT_END && CP1.Type == HAIR_CONTROLPOINT_START)
```

<a id="sym-921050"></a>

## PackHairRootUV

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 169 · function

```
uint PackHairRootUV(float2 In)
```

AST · строки 169–175

```
171 Записывает в In.y значение 1.0f - In.y
173 Возвращает (min(uint(saturate(In.x) * 0x7FFu), 0x7FFu) )| (min(uint(saturate(In.y) * 0x7FFu), 0x7FFu) << 11)
```

<a id="sym-921051"></a>

## UnpackHairRootUV

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 177 · function

```
float2 UnpackHairRootUV(uint In)
```

AST · строки 177–189

```
179 Объявляет — float2 RootUV, RootIndex;
180 Записывает в RootUV.x значение ((In) & 0x7FF) / 2047.f
181 Записывает в RootUV.y значение ((In >> 11) & 0x7FF) / 2047.f
182 Записывает в RootIndex.x значение ((In >> 22) & 0x1F)
183 Записывает в RootIndex.y значение ((In >> 27) & 0x1F)
186 Записывает в RootUV.y значение 1.0f - RootUV.y
188 Возвращает RootUV + RootIndex
```

<a id="sym-921052"></a>

## UnpackHairLength

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 191 · function

```
float UnpackHairLength(uint In)
```

Возвращает результат f16tof32 с аргументами In & 0xFFFF. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает f16tof32(In & 0xFFFF)
```

<a id="sym-921053"></a>

## PackHairSeed

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 196 · function

```
uint PackHairSeed(float In)
```

Возвращает результат PackR8 с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает PackR8(In)
```

<a id="sym-921054"></a>

## UnpackHairSeed

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 201 · function

```
float UnpackHairSeed(uint In)
```

Возвращает результат UnpackR8 с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает UnpackR8(In)
```

<a id="sym-921055"></a>

## PackHairClumpID

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 206 · function

```
uint PackHairClumpID(uint In)
```

Возвращает результат min с аргументами In, 0xFFFFu. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает min(In, 0xFFFFu)
```

<a id="sym-921056"></a>

## UnpackHairClumpID

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 211 · function

```
uint3 UnpackHairClumpID(uint In)
```

AST · строки 211–214

```
213 Возвращает (In & 0xFFFF).xxx
```

<a id="sym-921057"></a>

## UnpackHairClumpID

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 216 · function

```
uint3 UnpackHairClumpID(uint2 In)
```

AST · строки 216–219

```
218 Возвращает uint3(In.x & 0xFFFF, (In.x>>16) & 0xFFFF, In.y & 0xFFFF)
```

<a id="sym-921058"></a>

## PackHairColor

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 221 · function

```
uint PackHairColor(float3 In)
```

AST · строки 221–226

```
223 Возвращает (min(uint(In.x * 0x7FFu), 0x7FFu) )| (min(uint(In.y * 0x7FFu), 0x7FFu)<<11)| (min(uint(In.z * 0x3FFu), 0x3FFu)<<22)
```

<a id="sym-921059"></a>

## UnpackHairColor

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 228 · function

```
float3 UnpackHairColor(uint In)
```

AST · строки 228–235

```
230 Объявляет — float3 Out;
231 Записывает в Out.x значение (In & 0x7FFu) / 2047.f
232 Записывает в Out.y значение ((In>>11) & 0x7FFu) / 2047.f
233 Записывает в Out.z значение ((In>>22) & 0x3FFu) / 1023.f
234 Возвращает Out
```

<a id="sym-921060"></a>

## PackHairRoughness

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 237 · function

```
uint PackHairRoughness(float In)
```

Возвращает результат PackR8 с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает PackR8(In)
```

<a id="sym-921061"></a>

## UnpackHairRoughness

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 242 · function

```
float UnpackHairRoughness(uint In)
```

Возвращает результат UnpackR8 с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает UnpackR8(In)
```

<a id="sym-921062"></a>

## PackHairAO

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 247 · function

```
uint PackHairAO(float In)
```

Возвращает результат PackR8 с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает PackR8(In)
```

<a id="sym-921063"></a>

## UnpackHairAO

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 252 · function

```
float UnpackHairAO(uint In)
```

Возвращает результат UnpackR8 с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает UnpackR8(In)
```

<a id="sym-921064"></a>

## UnpackGuideCurveData

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 267 · function

```
FGuideCurveData UnpackGuideCurveData(ByteAddressBuffer InBuffer,uint InCurveIndex,bool bUseSingleGuide)
```

AST · строки 267–297

```
273 Объявляет — FGuideCurveData Out = (FGuideCurveData)0;
274 Если (bUseSingleGuide)
276   Объявляет — const uint AddressInBytes = InCurveIndex * HAIR_INTERPOLATION_CURVE_STRIDE;
277   Объявляет — const uint2 Data = InBuffer.Load2(AddressInBytes);
279   Записывает в Out.CurveIndices значение Data.x & 0xFFFFFF
280   Записывает в Out.CurveWeights значение UnpackR8(Data.x>>24)
281   Записывает в Out.RootPointIndices значение Data.y & 0xFFFFFF
283 Иначе
285   Объявляет — const uint AddressInBytes = InCurveIndex * HAIR_INTERPOLATION_CURVE_STRIDE * HAIR_INTERPOLATION_MAX_GUIDE_COUNT;
286   Объявляет — const uint4 Data = InBuffer.Load4(AddressInBytes);
288   Записывает в Out.CurveIndices.x значение Data.x & 0xFFFFFF
289   Записывает в Out.CurveWeights.x значение UnpackR8(Data.x>>24)
290   Записывает в Out.RootPointIndices.x значение Data.y & 0xFFFFFF
292   Записывает в Out.CurveIndices.y значение Data.z & 0xFFFFFF
293   Записывает в Out.CurveWeights.y значение UnpackR8(Data.z>>24)
294   Записывает в Out.RootPointIndices.y значение Data.w & 0xFFFFFF
296 Возвращает Out
```

<a id="sym-921065"></a>

## UnpackGuidePointData

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 305 · function

```
FGuidePointData UnpackGuidePointData(ByteAddressBuffer InBuffer,uint InPointIndex,bool bUseSingleGuide)
```

AST · строки 305–338

```
311 Объявляет — FGuidePointData Out = (FGuidePointData)0;
312 Если (bUseSingleGuide)
318   Объявляет — const uint AddressInBytes = InPointIndex * HAIR_INTERPOLATION_POINT_STRIDE;
319   Объявляет — const uint AlignedAddressInBytes = AddressInBytes & 0xFFFFFFFE;
320   Объявляет — uint Data = InBuffer.Load(AlignedAddressInBytes);
321   Записывает в Data значение InPointIndex & 1 ? (Data>>16u) : Data
323   Записывает в Out.PointIndices значение Data & 0xFF
324   Записывает в Out.PointLerps значение UnpackR8(Data >> 8)
326 Иначе
328   Объявляет — const uint AddressInBytes = InPointIndex * HAIR_INTERPOLATION_POINT_STRIDE * HAIR_INTERPOLATION_MAX_GUIDE_COUNT;
329   Объявляет — const uint Data = InBuffer.Load(AddressInBytes);
331   Записывает в Out.PointIndices.x значение Data & 0xFF
332   Записывает в Out.PointLerps.x значение UnpackR8(Data >> 8)
334   Записывает в Out.PointIndices.y значение (Data>>16) & 0xFF
335   Записывает в Out.PointLerps.y значение UnpackR8(Data >> 24)
337 Возвращает Out
```

<a id="sym-921066"></a>

## ReadCardGuideData

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 350 · function

```
FCardsGuideData ReadCardGuideData(ByteAddressBuffer InBuffer,uint InVertexId)
```

AST · строки 350–358

```
352 Объявляет — const uint Data = InBuffer.Load(InVertexId * HAIR_INTERPOLATION_CARDS_GUIDE_STRIDE);
354 Объявляет — FCardsGuideData Out = (FCardsGuideData)0;
355 Записывает в Out.VertexIndex значение Data & 0xFFFFFF
356 Записывает в Out.VertexLerp значение UnpackR8(Data >> 24)
357 Возвращает Out
```

<a id="sym-921067"></a>

## PackHairCurve

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 369 · function

```
uint PackHairCurve(FHairCurve In)
```

AST · строки 369–376

```
371 Ветка препроцессора — #if HAIR_MAX_NUM_POINT_PER_CURVE != 0xFF || HAIR_MAX_NUM_POINT_PER_GROUP != 0xFFFFFF
372   Операция — #error Update hair curve ENCODING_TYPE
375 Возвращает (In.PointIndex & HAIR_MAX_NUM_POINT_PER_GROUP) | (In.PointCount << 24)
```

<a id="sym-921068"></a>

## UnpackHairCurve

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 378 · function

```
FHairCurve UnpackHairCurve(uint In)
```

AST · строки 378–388

```
380 Ветка препроцессора — #if HAIR_MAX_NUM_POINT_PER_CURVE != 0xFF || HAIR_MAX_NUM_POINT_PER_GROUP != 0xFFFFFF
381   Операция — #error Update hair curve ENCODING_TYPE
384 Объявляет — FHairCurve Out = (FHairCurve)0;
385 Записывает в Out.PointIndex значение In & HAIR_MAX_NUM_POINT_PER_GROUP
386 Записывает в Out.PointCount значение In >> 24
387 Возвращает Out
```

<a id="sym-921069"></a>

## ReadHairCurve

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 390 · function

```
FHairCurve ReadHairCurve(ByteAddressBuffer InBuffer,uint InIndex)
```

AST · строки 390–393

```
392 Возвращает UnpackHairCurve(InBuffer.Load(InIndex * 4u))
```

<a id="sym-921070"></a>

## WriteHairCurve

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 395 · function

```
void WriteHairCurve(RWByteAddressBuffer InBuffer,uint InIndex,FHairCurve In)
```

AST · строки 395–398

```
397 Вызывает InBuffer.Store(InIndex * 4u, PackHairCurve(In))
```

<a id="sym-921071"></a>

## ReadHairPointToCurveIndex

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 400 · function

```
uint ReadHairPointToCurveIndex(ByteAddressBuffer InBuffer,uint InPointIndex)
```

AST · строки 400–414

```
404 Объявляет — const uint PointIndex8 = InPointIndex >> 3u;
405 Объявляет — const uint LocalIndex8 = InPointIndex & 0x7;
406 Объявляет — const uint Data = InBuffer.Load(PointIndex8 * 4u);
409 Объявляет — const uint Mask = BitFieldMaskU32(LocalIndex8+1, 0);
410 Объявляет — const uint Bitfield = BitFieldExtractI32(Data, 8u, 24u);
411 Объявляет — const uint Deltas = countbits(Mask & Bitfield);
413 Возвращает (Data & 0xFFFFFF) + Deltas
```

<a id="sym-921072"></a>

## PackUVs

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 419 · function

```
uint PackUVs(float2 UV)
```

AST · строки 419–422

```
421 Возвращает (f32tof16(UV.x) & 0xFFFF) | ((f32tof16(UV.y) & 0xFFFF) << 16)
```

<a id="sym-921073"></a>

## PackUVsToFloat

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 424 · function

```
float PackUVsToFloat(float2 UV)
```

AST · строки 424–427

```
426 Возвращает asfloat(PackUVs(UV))
```

<a id="sym-921074"></a>

## UnPackUVs

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 429 · function

```
float2 UnPackUVs(uint InUV)
```

AST · строки 429–435

```
431 Объявляет — float2 Out;
432 Записывает в Out.x значение f16tof32(InUV & 0xFFFF)
433 Записывает в Out.y значение f16tof32((InUV >> 16) & 0xFFFF)
434 Возвращает Out
```

<a id="sym-921075"></a>

## UnPackUVs

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 437 · function

```
float2 UnPackUVs(float InUV)
```

AST · строки 437–440

```
439 Возвращает UnPackUVs(asuint(InUV))
```

<a id="sym-921076"></a>

## PackVertexNormal

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 445 · function

```
uint PackVertexNormal(float3 In)
```

AST · строки 445–451

```
447 Возвращает (PackUnorm10(In.x * 0.5f + 0.5f) )| (PackUnorm10(In.y * 0.5f + 0.5f)<<10)| (PackUnorm10(In.z * 0.5f + 0.5f)<<20)
```

<a id="sym-921077"></a>

## PackVertexNormalToFloat

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 453 · function

```
float PackVertexNormalToFloat(float3 In)
```

AST · строки 453–456

```
455 Возвращает asfloat(PackVertexNormal(In))
```

<a id="sym-921078"></a>

## UnpackVertexNormal

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 458 · function

```
float3 UnpackVertexNormal(uint In)
```

AST · строки 458–465

```
460 Объявляет — const float3 N = float3( UnpackUnorm10(In ) * 2.f - 1.f, UnpackUnorm10(In>>10) * 2.f - 1.f, UnpackUnorm10(In>>20) * 2.f - 1.f);
464 Возвращает normalize(N)
```

<a id="sym-921079"></a>

## UnpackVertexNormal

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 467 · function

```
float3 UnpackVertexNormal(float In)
```

AST · строки 467–470

```
469 Возвращает UnpackVertexNormal(asuint(In))
```

<a id="sym-921080"></a>

## PackBarycentrics

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 475 · function

```
uint PackBarycentrics(float2 B)
```

AST · строки 475–478

```
477 Возвращает f32tof16(B.x) | (f32tof16(B.y) << 16)
```

<a id="sym-921081"></a>

## UnpackBarycentrics

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 480 · function

```
float3 UnpackBarycentrics(uint E)
```

AST · строки 480–487

```
482 Объявляет — float3 Out;
483 Записывает в Out.x значение f16tof32(E & 0xFFFF)
484 Записывает в Out.y значение f16tof32((E >> 16) & 0xFFFF)
485 Записывает в Out.z значение 1 - Out.x - Out.y
486 Возвращает Out
```

<a id="sym-921082"></a>

## PackTriangleIndex

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 498 · function

```
uint PackTriangleIndex(uint TriangleIndex,uint SectionIndex)
```

AST · строки 498–501

```
500 Возвращает ((SectionIndex & 0xFF)<<24) | (TriangleIndex & 0xFFFFFF)
```

<a id="sym-921083"></a>

## UnpackTriangleIndex

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 503 · function

```
FHairTriangleIndex UnpackTriangleIndex(uint Encoded)
```

AST · строки 503–509

```
505 Объявляет — FHairTriangleIndex Out;
506 Записывает в Out.SectionIndex значение (Encoded>>24) & 0xFF
507 Записывает в Out.TriangleIndex значение Encoded & 0xFFFFFF
508 Возвращает Out
```

<a id="sym-921084"></a>

## ReadHairSourceCurveIndex

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 515 · function

```
uint ReadHairSourceCurveIndex(ByteAddressBuffer InBuffer,uint InIndex,bool bIsBufferValid)
```

AST · строки 515–523

```
517 Объявляет — uint Out = ~0;
518 Если (bIsBufferValid)
520   Записывает в Out значение InBuffer.Load(InIndex * 4u)
522 Возвращает Out
```

<a id="sym-921085"></a>

## ReadHairSourcePointIndex

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 525 · function

```
uint ReadHairSourcePointIndex(ByteAddressBuffer InBuffer,uint InIndex,bool bIsBufferValid)
```

AST · строки 525–533

```
527 Объявляет — uint Out = ~0;
528 Если (bIsBufferValid)
530   Записывает в Out значение InBuffer.Load(InIndex * 4u)
532 Возвращает Out
```

<a id="sym-921086"></a>

## ReadHairSourceAttributeIndex

Shaders/Private/HairStrands/HairStrandsPack.ush, строка 534 · function

```
uint ReadHairSourceAttributeIndex(ByteAddressBuffer InBuffer,uint InIndex,bool bIsBufferValid)
```

AST · строки 534–542

```
536 Объявляет — uint Out = ~0;
537 Если (bIsBufferValid)
539   Записывает в Out значение InBuffer.Load(InIndex * 4u)
541 Возвращает Out
```

<a id="sym-921087"></a>

## InternalTraverseHair

Shaders/Private/HairStrands/HairStrandsRaytracing.ush, строка 16 · function

```
float InternalTraverseHair(uint2 PixelCoord,float3 RayOrigin,float3 RayDirection,float InMinT,float InOcclusionThreshold,float3 VoxelRandom,float RayRandom)
```

AST · строки 16–77

```
18 Объявляет — float HitT = InMinT;
22 Объявляет — const float3 NormalizedDepthBias = (RayRandom * RayDirection + VoxelRandom);
24 Ветка препроцессора — #if VOXEL_TRAVERSAL_DEBUG
25   Объявляет — const bool bDebugEnabled = PixelCoord.x == GetCursorPos().x && PixelCoord.y == GetCursorPos().y;
26   Ветка препроцессора — #else
27     Объявляет — const bool bDebugEnabled = false;
30 Объявляет — FHairTraversalResult Result = InitHairTraversalResult();
32 Объявляет — const float DistanceThreshold = 1000.0f;
33 Объявляет — const float CoverageThreshold = 0.995f;
35 Объявляет — FVirtualVoxelCommonDesc CommonDesc;
36 Записывает в CommonDesc.PageCountResolution значение VirtualVoxel.PageCountResolution
37 Записывает в CommonDesc.PageTextureResolution значение VirtualVoxel.PageTextureResolution
38 Записывает в CommonDesc.PageResolution значение VirtualVoxel.PageResolution
39 Записывает в CommonDesc.PageResolutionLog2 значение VirtualVoxel.PageResolutionLog2
41 Объявляет — const float3 P0 = RayOrigin;
42 Объявляет — const float3 P1 = RayOrigin + RayDirection * (HitT>=0 ? min(HitT, DistanceThreshold) : DistanceThreshold);
44 Цикл — for (uint MacroGroupId = 0; MacroGroupId < VirtualVoxel.NodeDescCount; ++MacroGroupId)
46   Объявляет — const FPackedVirtualVoxelNodeDesc PackedNode = VirtualVoxel.NodeDescBuffer[MacroGroupId];
47   Объявляет — const FVirtualVoxelNodeDesc NodeDesc = UnpackVoxelNode(PackedNode, VirtualVoxel.PageResolution);
49   Объявляет — FHairTraversalSettings TraversalSettings = InitHairTraversalSettings();
50   Записывает в TraversalSettings.DensityScale значение VirtualVoxel.DensityScale_Raytracing
51   Записывает в TraversalSettings.CountThreshold значение InOcclusionThreshold
52   Записывает в TraversalSettings.DistanceThreshold значение DistanceThreshold
53   Записывает в TraversalSettings.bDebugEnabled значение bDebugEnabled
54   Записывает в TraversalSettings.SteppingScale значение VirtualVoxel.SteppingScale_Raytracing
55   Записывает в TraversalSettings.Random значение VoxelRandom
56   Записывает в TraversalSettings.bUseOpaqueVisibility значение false
57   Записывает в TraversalSettings.bCastShadow значение true
59   Объявляет — const float3 DepthBias = NormalizedDepthBias * NodeDesc.VoxelWorldSize;
60   Записывает в Result значение ComputeHairCountVirtualVoxel( P0 + DepthBias, P1 + DepthBias, CommonDesc, NodeDesc, VirtualVoxel.PageIndexBuffer, VirtualVoxel.PageTexture, TraversalSettings)
69   Если (Result.HitT >= 0)
71     Объявляет — const float WorldHitT = Result.HitT;
72     Записывает в HitT значение HitT >= 0 ? min(HitT, WorldHitT) : WorldHitT
76 Возвращает HitT
```

<a id="sym-921088"></a>

## TraverseHair

Shaders/Private/HairStrands/HairStrandsRaytracing.ush, строка 79 · function

```
float TraverseHair(uint2 PixelCoord,float3 RayOrigin,float3 RayDirection,float InMinT,float InOcclusionThreshold)
```

AST · строки 79–86

```
81 Объявляет — float HitT = InMinT;
83 Объявляет — const float3 VoxelRandom = 0.5f;
84 Объявляет — const float RayRandom = 1;
85 Возвращает InternalTraverseHair(PixelCoord, RayOrigin, RayDirection, InMinT, InOcclusionThreshold, VoxelRandom, RayRandom)
```

<a id="sym-921089"></a>

## TraverseHair

Shaders/Private/HairStrands/HairStrandsRaytracing.ush, строка 88 · function

```
float TraverseHair(uint2 PixelCoord,inout FRandomSequence RandSequence,float3 RayOrigin,float3 RayDirection,float InMinT,float InOcclusionThreshold)
```

AST · строки 88–111

```
90 Объявляет — float HitT = InMinT;
93 Объявляет — float3 VoxelRandom = 0.5f;
94 Объявляет — float RayRandom = 1.0f;
95 Если (VirtualVoxel.JitterMode == 1)
97   Объявляет — const float4 Rnd = RandSequence.Get4D();
98   Записывает в VoxelRandom значение Rnd.xyz
99   Записывает в RayRandom значение Rnd.w
101 Иначе
103   Объявляет — const uint2 Seed0 = Rand3DPCG16(int3(PixelCoord, 0)).xy;
104   Объявляет — const uint2 Seed1 = Rand3DPCG16(int3(PixelCoord + 17, 0)).xy;
105   Объявляет — const float4 Rnd = Rand16ToFloat(uint4(Seed0, Seed1));
106   Записывает в VoxelRandom значение Rnd.xyz
107   Записывает в RayRandom значение Rnd.w
110 Возвращает InternalTraverseHair(PixelCoord, RayOrigin, RayDirection, InMinT, InOcclusionThreshold, VoxelRandom, RayRandom)
```

<a id="sym-921090"></a>

## GetControlPoint

Shaders/Private/HairStrands/HairStrandsRaytracingGeometry.usf, строка 40 · function

```
FHairControlPoint GetControlPoint(uint ControlPointId)
```

AST · строки 40–56

```
42 Объявляет — FHairControlPoint Out = (FHairControlPoint)0;
44 Если (ControlPointId < PointCount)
46   Записывает в Out значение ReadHairControlPoint( PositionBuffer, ControlPointId, ReadRenPositionOffset(PositionOffsetBuffer, HairStrandsVF_RegisteredIndex), HairStrandsVF_HairRadius, HairStrandsVF_HairRootScale, HairStrandsVF_HairTipScale)
55 Возвращает Out
```

<a id="sym-921091"></a>

## GetTangentBasis

Shaders/Private/HairStrands/HairStrandsRaytracingGeometry.usf, строка 58 · function

```
float3x3 GetTangentBasis(uint ControlPointId)
```

AST · строки 58–64

```
60 Объявляет — float3 Tx = TangentBuffer[2 * ControlPointId ].xyz;
61 Объявляет — float3 Tz = TangentBuffer[2 * ControlPointId + 1].xyz;
62 Объявляет — float3 Ty = cross(Tz, Tx);
63 Возвращает float3x3(Tx, Ty, Tz)
```

<a id="sym-921092"></a>

## SetAABB

Shaders/Private/HairStrands/HairStrandsRaytracingGeometry.usf, строка 67 · function

```
void SetAABB(uint InVertexIndex,float3 Lo,float3 Hi)
```

AST · строки 67–71

```
69 Записывает в OutputPositionBuffer[2 * InVertexIndex + 0] значение float4(Lo.x, Lo.y, Lo.z, Hi.x)
70 Записывает в OutputPositionBuffer[2 * InVertexIndex + 1] значение float4(Hi.y, Hi.z, 0.0, 0.0)
```

<a id="sym-921093"></a>

## SetInvalidSegment

Shaders/Private/HairStrands/HairStrandsRaytracingGeometry.usf, строка 75 · function

```
void SetInvalidSegment(uint InVertexIndex)
```

AST с фрагментами · строки 75–96

```
77 Ветка препроцессора — #if PRIMITIVE_TYPE == PRIMITIVE_TYPE_PROCEDURAL
78   Объявляет — const float NaN = asfloat(0x7FC00000);
79   Цикл — for (uint i = 0; i < RaytracingProceduralSplits; i++)
80     Вызывает SetAABB(RaytracingProceduralSplits * InVertexIndex + i, NaN, NaN)
81   Ветка препроцессора — #elif PRIMITIVE_TYPE == PRIMITIVE_TYPE_LINEAR_SWEPT_SPHERE
82     Объявляет — const uint BasePoint = InVertexIndex * 2;
83     Записывает в OutputIndexBuffer[BasePoint ] значение 0
84     Записывает в OutputIndexBuffer[BasePoint + 1] значение 0
85     Ветка препроцессора — #else // PRIMITIVE_TYPE == PRIMITIVE_TYPE_TRIANGLE
86       Объявляет — const uint BasePoint = InVertexIndex * 4;
87       Объявляет — const uint TrisPerSegment = 8;
88       Объявляет — const uint IdxsPerSegment = TrisPerSegment * 3;
89       Объявляет — const uint BaseOutIndex = InVertexIndex * IdxsPerSegment;
90       Объявляет — UNROLL for (uint Index = 0;
91       Операция — Index < IdxsPerSegment
91       Фрагмент с неоднозначным синтаксисом — Index++)
93       Записывает в OutputIndexBuffer[BaseOutIndex + Index] значение BasePoint
```

<a id="sym-921094"></a>

## SetCapSegment

Shaders/Private/HairStrands/HairStrandsRaytracingGeometry.usf, строка 99 · function

```
void SetCapSegment(uint InVertexIndex)
```

AST с фрагментами · строки 99–123

```
101 Ветка препроцессора — #if 1
102   Вызывает SetInvalidSegment(InVertexIndex)
103   Ветка препроцессора — #else
104     Объявляет — const uint BasePoint = InVertexIndex * 4;
105     Объявляет — const uint TrisPerSegment = 8;
106     Объявляет — const uint IdxsPerSegment = TrisPerSegment * 3;
107     Объявляет — const uint BaseOutIndex = InVertexIndex * IdxsPerSegment;
108     Записывает в OutputIndexBuffer[BaseOutIndex + 0] значение BasePoint
109     Записывает в OutputIndexBuffer[BaseOutIndex + 1] значение BasePoint + 1
110     Записывает в OutputIndexBuffer[BaseOutIndex + 2] значение BasePoint + 2
112     Записывает в OutputIndexBuffer[BaseOutIndex + 3] значение BasePoint
113     Записывает в OutputIndexBuffer[BaseOutIndex + 4] значение BasePoint + 2
114     Записывает в OutputIndexBuffer[BaseOutIndex + 5] значение BasePoint + 3
117     Объявляет — UNROLL for (uint Index = 6;
118     Операция — Index < IdxsPerSegment
118     Фрагмент с неоднозначным синтаксисом — Index++)
120     Записывает в OutputIndexBuffer[BaseOutIndex + Index] значение BasePoint
```

<a id="sym-921095"></a>

## SetBodySegment

Shaders/Private/HairStrands/HairStrandsRaytracingGeometry.usf, строка 126 · function

```
void SetBodySegment(uint InVertexIndex)
```

AST с фрагментами · строки 126–149

```
128 Объявляет — const uint BotPoint = InVertexIndex * 4;
129 Объявляет — const uint TopPoint = BotPoint + 4;
131 Объявляет — const uint TrisPerSegment = 8;
132 Объявляет — const uint IdxsPerSegment = TrisPerSegment * 3;
133 Объявляет — const uint BaseOutIndex = InVertexIndex * IdxsPerSegment;
135 Объявляет — UNROLL for (uint PrevIdx = 3, Idx = 0, OutIndex = BaseOutIndex;
136 Операция — Idx < 4
136 Фрагмент с неоднозначным синтаксисом — PrevIdx = Idx, Idx++, OutIndex += 6)
141 Записывает в OutputIndexBuffer[OutIndex + 0] значение TopPoint + PrevIdx
142 Записывает в OutputIndexBuffer[OutIndex + 1] значение TopPoint + Idx
143 Записывает в OutputIndexBuffer[OutIndex + 2] значение BotPoint + PrevIdx
145 Записывает в OutputIndexBuffer[OutIndex + 3] значение TopPoint + Idx
146 Записывает в OutputIndexBuffer[OutIndex + 4] значение BotPoint + Idx
147 Записывает в OutputIndexBuffer[OutIndex + 5] значение BotPoint + PrevIdx
```

<a id="sym-921096"></a>

## GetAABBHalfAreaForSegment

Shaders/Private/HairStrands/HairStrandsRaytracingGeometry.usf, строка 153 · function

```
float GetAABBHalfAreaForSegment(float4 A,float4 B)
```

AST · строки 153–159

```
155 Объявляет — float3 BoxLo = min(A.xyz - A.w, B.xyz - B.w);
156 Объявляет — float3 BoxHi = max(A.xyz + A.w, B.xyz + B.w);
157 Объявляет — float3 BoxDiag = BoxHi - BoxLo;
158 Возвращает dot(BoxDiag.xyz, BoxDiag.yzx)
```

<a id="sym-921097"></a>

## IsValidPosition

Shaders/Private/HairStrands/HairStrandsRaytracingGeometry.usf, строка 161 · function

```
bool IsValidPosition(FHairControlPoint P)
```

AST · строки 161–164

```
163 Возвращает all(abs(P.Position) < INFINITE_FLOAT)
```

<a id="sym-921098"></a>

## SetInvalidSegment

Shaders/Private/HairStrands/HairStrandsRaytracingGeometry.usf, строка 198 · prototype

```
SetInvalidSegment(VertexIndex0)
```

Вхождение вызова · строки 198–198

```
198 В теле другой функции вызывается SetInvalidSegment(VertexIndex0). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921099"></a>

## SetInvalidSegment

Shaders/Private/HairStrands/HairStrandsRaytracingGeometry.usf, строка 209 · prototype

```
SetInvalidSegment(VertexIndex0)
```

Вхождение вызова · строки 209–209

```
209 В теле другой функции вызывается SetInvalidSegment(VertexIndex0). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921100"></a>

## SetInvalidSegment

Shaders/Private/HairStrands/HairStrandsRaytracingGeometry.usf, строка 223 · prototype

```
SetInvalidSegment(VertexIndex0)
```

Употребления имени в той же области · [строка 102](symbols-0922.md#sym-921094)

Комментарий исходника

```
this vertex doesn't map to a valid segment
```

<a id="sym-921101"></a>

## SetInvalidSegment

Shaders/Private/HairStrands/HairStrandsRaytracingGeometry.usf, строка 231 · prototype

```
SetInvalidSegment(VertexIndex0)
```

Вхождение вызова · строки 231–231

```
231 В теле другой функции вызывается SetInvalidSegment(VertexIndex0). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921102"></a>

## SetInvalidSegment

Shaders/Private/HairStrands/HairStrandsRaytracingGeometry.usf, строка 240 · prototype

```
SetInvalidSegment(VertexIndex0)
```

Употребления имени в той же области · [строка 102](symbols-0922.md#sym-921094)

Комментарий исходника

```
this segment is degenerate, don't bother adding it
```

<a id="sym-921103"></a>

## SetInvalidSegment

Shaders/Private/HairStrands/HairStrandsRaytracingGeometry.usf, строка 280 · prototype

```
SetInvalidSegment(VertexIndex0)
```

Употребления имени в той же области · [строка 102](symbols-0922.md#sym-921094)

Комментарий исходника

```
this vertex doesn't map to a valid segment
```

<a id="sym-921104"></a>

## SetInvalidSegment

Shaders/Private/HairStrands/HairStrandsRaytracingGeometry.usf, строка 288 · prototype

```
SetInvalidSegment(VertexIndex0)
```

Вхождение вызова · строки 288–288

```
288 В теле другой функции вызывается SetInvalidSegment(VertexIndex0). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921105"></a>

## SetInvalidSegment

Shaders/Private/HairStrands/HairStrandsRaytracingGeometry.usf, строка 297 · prototype

```
SetInvalidSegment(VertexIndex0)
```

Употребления имени в той же области · [строка 102](symbols-0922.md#sym-921094)

Комментарий исходника

```
this segment is degenerate, don't bother adding it
```

<a id="sym-921106"></a>

## SetInvalidSegment

Shaders/Private/HairStrands/HairStrandsRaytracingGeometry.usf, строка 329 · prototype

```
SetInvalidSegment(VertexIndex0)
```

Употребления имени в той же области · [строка 102](symbols-0922.md#sym-921094)

Комментарий исходника

```
last vertex of a curve, we could create a cap, but this would complicate the logic in the vertex factory
ignore this for now on the assumption that most hairs will have a small tip width
```

<a id="sym-921107"></a>

## SetInvalidSegment

Shaders/Private/HairStrands/HairStrandsRaytracingGeometry.usf, строка 339 · prototype

```
SetInvalidSegment(VertexIndex0)
```

Вхождение вызова · строки 339–339

```
339 В теле другой функции вызывается SetInvalidSegment(VertexIndex0). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921108"></a>

## SetBodySegment

Shaders/Private/HairStrands/HairStrandsRaytracingGeometry.usf, строка 344 · prototype

```
SetBodySegment(VertexIndex0)
```

Комментарий исходника

```
regular point, build the body of the cylinder
```

<a id="sym-921109"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsRaytracingGeometry.usf, строка 430 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921110"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsRaytracingGeometry.usf, строка 435 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921111"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsRaytracingGeometry.usf, строка 440 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921112"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsRaytracingGeometry.usf, строка 445 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921113"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsRaytracingGeometry.usf, строка 450 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921114"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsRaytracingGeometry.usf, строка 455 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921115"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsRaytracingGeometry.usf, строка 461 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921116"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsRaytracingGeometry.usf, строка 466 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921117"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsRaytracingGeometry.usf, строка 471 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921118"></a>

## GetRayVisibility

Shaders/Private/HairStrands/HairStrandsScreenTracing.ush, строка 10 · function

```
float GetRayVisibility(float3 TranslatedWorldPosition,float SceneDepth,float3 RayDirection,uint2 PixelCoord,uint PixelRayIndex,uint NumPixelSamples,bool bJitter)
```

AST · строки 10–58

```
12 Объявляет — const float SlopeCompareToleranceScale = 0.5f;
13 Объявляет — const float MaxScreenTraceFraction = ScreenTraceLength * 2.0f / (float)View.ViewSizeAndInvSize.x;
14 Объявляет — float TraceDistance = MaxScreenTraceFraction * 2.0 * GetScreenRayLengthMultiplierForProjectionType(SceneDepth).x;
15 Объявляет — float DepthThresholdScale = View.ProjectionDepthThicknessScale;
17 Объявляет — const float PositionBias = 0.1f;
18 Объявляет — const float3 TranslatedWorldStartPosition = TranslatedWorldPosition + RayDirection * PositionBias;
20 Объявляет — FSSRTCastingSettings CastSettings = CreateDefaultCastSettings();
21 Записывает в CastSettings.bStopWhenUncertain значение true
23 Объявляет — bool bHit = false;
24 Объявляет — float Level;
25 Объявляет — float3 HitUVz;
26 Объявляет — bool bRayWasClipped;
27 Объявляет — uint NumSteps = 4;
28 Объявляет — float StartMipLevel = 0;
29 Объявляет — float RayRoughness = .2f;
30 Объявляет — uint2 NoiseCoord = PixelCoord * uint2(NumPixelSamples, 1) + uint2(PixelRayIndex, 0);
31 Объявляет — float StepOffset = bJitter > 0 ? BlueNoiseScalar(PixelCoord, View.StateFrameIndex) : 0;
33 Объявляет — FSSRTRay Ray = InitScreenSpaceRayFromWorldSpace( TranslatedWorldStartPosition, RayDirection, /* WorldTMax = */ TraceDistance, /* SceneDepth = */ SceneDepth, /* SlopeCompareToleranceScale */ SlopeCompareToleranceScale * DepthThresholdScale * (float)NumSteps, /* bExtendRayToScreenBorder = */ false, /* out */ bRayWasClipped);
41 Объявляет — bool bUncertain;
42 Объявляет — float3 DebugOutput;
44 Вызывает CastScreenSpaceRay( ClosestHZBTexture, ClosestHZBTextureSampler, StartMipLevel, CastSettings, Ray, RayRoughness, NumSteps, StepOffset - .9f, HZBUvFactorAndInvFactor, false, /* out */ DebugOutput, /* out */ HitUVz, /* out */ Level, /* out */ bHit, /* out */ bUncertain)
56 Записывает в bHit значение bHit && !bUncertain
57 Возвращает bHit ? 0.0f : 1.0f
```

<a id="sym-921119"></a>

## ComputeScreenTraceHairCount

Shaders/Private/HairStrands/HairStrandsScreenTracing.ush, строка 60 · function

```
float ComputeScreenTraceHairCount(const uint2 PixelCoord,const float PixelRadius,const float SceneDepth,float3 TranslatedWorldPosition,float3 SampleDirection,uint SampleIt=0,uint SampleCount=1,bool bJitter=true)
```

AST · строки 60–73

```
70 Объявляет — const float HairCountPerScreenSpaceIntersection = 1.5f;
71 Объявляет — const float ScreenTraceVis = GetRayVisibility(TranslatedWorldPosition, SceneDepth, SampleDirection, PixelCoord, SampleIt, SampleCount, bJitter);
72 Возвращает saturate(1.f-ScreenTraceVis) * HairCountPerScreenSpaceIntersection
```

<a id="sym-921120"></a>

## MakeBoneInputs

Shaders/Private/HairStrands/HairStrandsSkinUpdate.usf, строка 41 · function

```
FComputeBoneMatrixInputs MakeBoneInputs(FCompressedBoneTransformBuffer InBoneMatrices,uint InBoneTransformOffset)
```

AST · строки 41–50

```
43 Объявляет — FComputeBoneMatrixInputs Inputs;
44 Записывает в Inputs.BoneMatrices значение InBoneMatrices
45 Записывает в Inputs.BoneTransformOffset значение InBoneTransformOffset
46 Записывает в Inputs.SectionBoneOffset значение 0
47 Записывает в Inputs.TransformStorageMode значение GPUSKIN_TRANSFORM_STORAGE_BONE_MAP
48 Записывает в Inputs.bIsRefPose значение false
49 Возвращает Inputs
```

<a id="sym-921121"></a>

## PackNormal

Shaders/Private/HairStrands/HairStrandsTangent.usf, строка 22 · function

```
float4 PackNormal(float3 V,uint A)
```

AST · строки 22–25

```
24 Возвращает float4(clamp(V,float(-1).xxx,float(1).xxx), 1.0f)
```

<a id="sym-921122"></a>

## AssignValue1

Shaders/Private/HairStrands/HairStrandsTexturesGeneration.usf, строка 21 · function

```
void AssignValue1(inout float4 OutTexture,uint ChannelIndex,float Value)
```

AST · строки 21–31

```
23 Выбор ветви — switch (ChannelIndex)
25   Ветка 0
25     Записывает в OutTexture.x значение Value
25     Выходит из ближайшего цикла или switch — break;
26   Ветка 1
26     Записывает в OutTexture.y значение Value
26     Выходит из ближайшего цикла или switch — break;
27   Ветка 2
27     Записывает в OutTexture.z значение Value
27     Выходит из ближайшего цикла или switch — break;
28   Ветка 3
28     Записывает в OutTexture.w значение Value
28     Выходит из ближайшего цикла или switch — break;
29   Ветка default
29     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-921123"></a>

## AssignValue2

Shaders/Private/HairStrands/HairStrandsTexturesGeneration.usf, строка 33 · function

```
void AssignValue2(inout float4 OutTexture,uint ChannelIndex,float2 Value)
```

AST · строки 33–41

```
35 Выбор ветви — switch (ChannelIndex)
37   Ветка 0
37     Записывает в OutTexture.xy значение Value
37     Выходит из ближайшего цикла или switch — break;
38   Ветка 1
38     Записывает в OutTexture.zw значение Value
38     Выходит из ближайшего цикла или switch — break;
39   Ветка default
39     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-921124"></a>

## HAIR_STRANDS_INSTANCE_PARAMETERS

Shaders/Private/HairStrands/HairStrandsTexturesGeneration.usf, строка 174 · function

```
HAIR_STRANDS_INSTANCE_PARAMETERS(InVF)
```

Границы Ctags · строки 174–188

```
185 Объявляет — const float3 T0 = normalize(CP1.Position - CP0.Position);
186 Объявляет — const float3 T1 = normalize(CP2.Position - CP1.Position);
187 Возвращает normalize(T0 + T1)
```

<a id="sym-921125"></a>

## ComputeTangent

Shaders/Private/HairStrands/HairStrandsTexturesGeneration.usf, строка 190 · function

```
float3 ComputeTangent(const FHairControlPoint CP0,const FHairControlPoint CP1)
```

Возвращает результат normalize с аргументами CP1.Position - CP0.Position. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–195

```
194 Возвращает normalize(CP1.Position - CP0.Position)
```

<a id="sym-921126"></a>

## PositionToCoord

Shaders/Private/HairStrands/HairStrandsTexturesGeneration.usf, строка 230 · function

```
uint3 PositionToCoord(float3 P,float3 InMinAABB,float3 InMaxAABB,uint3 InResolution)
```

AST · строки 230–236

```
232 Возвращает clamp( saturate((P - InMinAABB) / (InMaxAABB - InMinAABB)) * InResolution, uint3(0, 0, 0), InResolution - 1)
```

<a id="sym-921127"></a>

## CoordToIndex

Shaders/Private/HairStrands/HairStrandsTexturesGeneration.usf, строка 238 · function

```
uint CoordToIndex(uint3 InCoord,uint3 InResolution,uint LinearOffset)
```

AST · строки 238–245

```
240 Возвращает InCoord.x + InCoord.y * InResolution.x + InCoord.z * InResolution.x * InResolution.y + LinearOffset
```

<a id="sym-921128"></a>

## ClipRaySegment

Shaders/Private/HairStrands/HairStrandsTexturesGeneration.usf, строка 248 · function

```
bool ClipRaySegment(float3 AABBMin,float3 AABBMax,float4 P0,float4 P1,out float2 T,out bool3 bClipped)
```

AST · строки 248–286

```
250 Записывает в bClipped значение false
251 Записывает в T значение float2(0.0f, 1.0f)
252 Объявляет — const bool bP0Outside = any(P0.xyz < AABBMin) || any(P0.xyz > AABBMax);
253 Объявляет — const bool bP1Outside = any(P1.xyz < AABBMin) || any(P1.xyz > AABBMax);
254 Если (!bP0Outside && !bP1Outside)
256   Возвращает true
259 Объявляет — const float3 Origin = P0.xyz;
260 Объявляет — const float3 Dir = P1.xyz - P0.xyz;
261 Объявляет — const float3 RcpDir = 1.0f / Dir;
263 Объявляет — const float3 T0 = (AABBMin - Origin) * RcpDir;
264 Объявляет — const float3 T1 = (AABBMax - Origin) * RcpDir;
266 Записывает в T.x значение max3(min(T0.x, T1.x), min(T0.y, T1.y), min(T0.z, T1.z))
267 Записывает в T.y значение min3(max(T0.x, T1.x), max(T0.y, T1.y), max(T0.z, T1.z))
270 Если (T.y < 0.0f || T.x > T.y)
272   Записывает в bClipped значение true
273   Возвращает false
276 Если (bP0Outside && T.x > 0.0f && T.x < 1.0f)
278   Записывает в bClipped.x значение true
280 Если (bP1Outside && T.y > 0.0f && T.y < 1.0f)
282   Записывает в bClipped.y значение true
285 Возвращает true
```

<a id="sym-921129"></a>

## ClipRaySegment

Shaders/Private/HairStrands/HairStrandsTexturesGeneration.usf, строка 288 · function

```
bool ClipRaySegment(float3 AABBMin,float3 AABBMax,inout float4 P0,inout float4 P1,inout float Rad0,inout float Rad1,out bool3 bClipped)
```

AST · строки 288–322

```
290 Объявляет — float2 T;
291 Объявляет — bool bIsValid = ClipRaySegment(AABBMin, AABBMax, P0, P1, T, bClipped);
293 Если (bIsValid)
295   Объявляет — const bool bP0Outside = any(P0.xyz < AABBMin) || any(P0.xyz > AABBMax);
296   Объявляет — const bool bP1Outside = any(P1.xyz < AABBMin) || any(P1.xyz > AABBMax);
298   Объявляет — float4 P0New = P0;
299   Объявляет — float4 P1New = P1;
300   Объявляет — float Rad0New = Rad0;
301   Объявляет — float Rad1New = Rad1;
302   Если (bP0Outside && T.x > 0.0f && T.x < 1.0f)
304     Записывает в P0New значение lerp(P0, P1, T.x)
305     Записывает в Rad0New значение lerp(Rad0, Rad1, T.x)
306     Записывает в bClipped.x значение true
308   Если (bP1Outside && T.y > 0.0f && T.y < 1.0f)
310     Записывает в P1New значение lerp(P0, P1, T.y)
311     Записывает в Rad1New значение lerp(Rad0, Rad1, T.y)
312     Записывает в bClipped.y значение true
315   Записывает в P0 значение P0New
316   Записывает в P1 значение P1New
317   Записывает в Rad0 значение Rad0New
318   Записывает в Rad1 значение Rad1New
321 Возвращает bIsValid
```

<a id="sym-921130"></a>

## Trace

Shaders/Private/HairStrands/HairStrandsTexturesGeneration.usf, строка 324 · function

```
bool Trace(float3 InRayO,float3 InRayD,float InMaxDistance,float InPixelRadius,bool bDebugEnable,inout float OutDepth,inout float OutCoverage,inout float3 OutTangent,inout float2 OutRootUV,inout float OutU,inout float OutSeed,inout float4 OutMaterial)
```

AST · строки 324–555

```
338 Объявляет — bool bIsValid = false;
340 Объявляет — const float3 WP0 = InRayO;
341 Объявляет — const float3 WP1 = InRayO + InRayD * InMaxDistance;
343 Ветка препроцессора — #if DEBUG_ENABLE
344   Если (bDebugEnable)
346     Объявляет — const float4 Color0 = float4(0, 1, 0, 1);
347     Объявляет — const float4 Color1 = float4(1, 0, 0, 1);
348     Вызывает AddLineWS(WP0, WP1, Color0, Color1)
353 Объявляет — const float2 HitT = LineBoxIntersect(WP0, WP1, Voxel_MinBound, Voxel_MaxBound);
354 Если (HitT.x < HitT.y)
356   Ветка препроцессора — #if DEBUG_ENABLE
357     Если (bDebugEnable)
360       Вызывает AddAABBWS(Voxel_MinBound, Voxel_MaxBound, float4(1, 1, 1, 1))
367   Объявляет — const float3 O = WP0;
368   Объявляет — const float3 E = WP1;
369   Объявляет — const float OELength = min(length(E - O), InMaxDistance);
371   Объявляет — const int3 StartCoord = PositionToCoord(WP0, Voxel_MinBound, Voxel_MaxBound, Voxel_Resolution);
372   Объявляет — const int3 EndCoord = PositionToCoord(WP1, Voxel_MinBound, Voxel_MaxBound, Voxel_Resolution);
376   Объявляет — const float3 UNormD = WP1 - WP0;
377   Объявляет — const int3 Step = sign(UNormD);
380   Объявляет — const float3 D = normalize(UNormD) * Voxel_Size;
382   Объявляет — float t = HitT.x;
385   Объявляет — const float3 tDelta = Step * Voxel_Size / UNormD;
388   Объявляет — int3 PageIndexCoord = -1;
389   Объявляет — float3 tMax = 0;
391   Объявляет — const float3 HitP = O + HitT.x * UNormD;
393   Объявляет — const float Epsilon = 0.000001f;
394   Объявляет — const float3 Coords = clamp( saturate((HitP - Voxel_MinBound) / (Voxel_MaxBound - Voxel_MinBound)) * Voxel_Resolution, 0, Voxel_Resolution - Epsilon);
399   Объявляет — const float3 FractCoords = max(Step, 0) - Step * frac(Coords);
400   Записывает в tMax значение FractCoords * tDelta
402   Записывает в PageIndexCoord значение clamp(uint3(Coords), uint3(0, 0, 0), Voxel_Resolution - 1)
405   Объявляет — const uint LoopCount = 256u;
406   Цикл — for (uint LoopIt = 0; LoopIt < LoopCount; ++LoopIt)
408     Объявляет — const bool bIsInside = PageIndexCoord.x >= 0 && PageIndexCoord.y >= 0 && PageIndexCoord.z >= 0 && PageIndexCoord.x < int(Voxel_Resolution.x) && PageIndexCoord.y < int(Voxel_Resolution.y) && PageIndexCoord.z < int(Voxel_Resolution.z);
415     Если (!bIsInside)
417       Возвращает bIsValid
420     Объявляет — const float3 WPCurr = (PageIndexCoord + 0.5f) * Voxel_Size + Voxel_MinBound;
421     Объявляет — const bool bExit = dot((WPCurr - O), InRayD) > (InMaxDistance + Voxel_Size);
422     Если (bExit)
424       Возвращает bIsValid
427     Объявляет — const uint LinearPageIndexCoord = CoordToIndex(PageIndexCoord, Voxel_Resolution, 0);
429     Ветка препроцессора — #if DEBUG_ENABLE
430       Если (bDebugEnable)
432         Объявляет — const float3 MinVoxelAABB = Voxel_MinBound + PageIndexCoord * Voxel_Size;
433         Объявляет — const float3 MaxVoxelAABB = Voxel_MinBound + (PageIndexCoord + 1) * Voxel_Size;
434         Вызывает AddAABBWS(MinVoxelAABB, MaxVoxelAABB, float4(0, 1, 1, 1))
440     Объявляет — const int3 VolumeCoord = PageIndexCoord;
443     Объявляет — uint2 OffsetAndCount = 0;
445     Объявляет — const uint LinearIndexCoord = CoordToIndex(VolumeCoord, Voxel_Resolution, 0);
446     Записывает в OffsetAndCount значение Voxel_OffsetAndCount[clamp(LinearIndexCoord, 0, Voxel_OffsetAndCount_MaxCount-1)]
447     Записывает в OffsetAndCount.y значение min(OffsetAndCount.y, Voxel_MaxSegmentPerVoxel)
450     Если (OffsetAndCount.y > 0)
452       Цикл — for (uint PointIt = 0; PointIt < OffsetAndCount.y; ++PointIt)
454         Объявляет — const uint VoxelIndex = clamp(OffsetAndCount.x + PointIt, 0, Voxel_Data_MaxCount-1);
455         Объявляет — const uint2 P0_P1 = Voxel_Data[VoxelIndex].xx + uint2(0,1);
457         Объявляет — const uint P0 = P0_P1.x;
458         Объявляет — const uint P1 = P0_P1.y;
460         Объявляет — FHairControlPoint CP_Curr = ReadHairControlPoint(InVF_PositionBuffer, P0, InVF_PositionOffset, InVF_Radius, InVF_RootScale, InVF_TipScale);
461         Объявляет — FHairControlPoint CP_Next = ReadHairControlPoint(InVF_PositionBuffer, P1, InVF_PositionOffset, InVF_Radius, InVF_RootScale, InVF_TipScale);
466         Объявляет — const float3 MinVoxelAABB = Voxel_MinBound + PageIndexCoord * Voxel_Size;
467         Объявляет — const float3 MaxVoxelAABB = Voxel_MinBound + (PageIndexCoord + 1) * Voxel_Size;
469         Объявляет — float4 ClippedP0 = float4(CP_Curr.Position, 1);
470         Объявляет — float4 ClippedP1 = float4(CP_Next.Position, 1);
471         Объявляет — float ClippedRad0 = CP_Curr.WorldRadius;
472         Объявляет — float ClippedRad1 = CP_Next.WorldRadius;
473         Объявляет — bool3 bClipped = false;
475         Вызывает ClipRaySegment(MinVoxelAABB, MaxVoxelAABB, ClippedP0, ClippedP1, ClippedRad0, ClippedRad1, bClipped)
477         Если (any(bClipped))
479           Записывает в CP_Curr.Position значение ClippedP0.xyz
480           Записывает в CP_Next.Position значение ClippedP1.xyz
481           Записывает в CP_Curr.WorldRadius значение ClippedRad0
482           Записывает в CP_Next.WorldRadius значение ClippedRad1
486         Объявляет — const float3 Tangent = ComputeTangent(CP_Curr, CP_Next);
488         Объявляет — const float3 RayP0 = InRayO;
489         Объявляет — const float3 RayP1 = InRayO + InRayD * InMaxDistance;
491         Объявляет — float VertexU = 0;
492         Объявляет — const float WorldRadius = 2 * max(CP_Curr.WorldRadius, CP_Next.WorldRadius);
493         Объявляет — const float Distance = Intersection(CP_Curr.Position, CP_Next.Position, RayP0, RayP1, WorldRadius, VertexU) * InMaxDistance;
495         Объявляет — const bool bIntersect = Distance > 0;
496         Объявляет — const bool bClosest = Distance < OutDepth;
498         Объявляет — const bool bIntersectAndClosest = bIntersect && bClosest;
500         Если (bIntersect)
502           Объявляет — const float SegmentCoverage = saturate(WorldRadius / InPixelRadius);
504           Записывает в OutCoverage значение saturate(OutCoverage + SegmentCoverage)
508         Если (bIntersectAndClosest)
510           Записывает в OutTangent значение Tangent
511           Записывает в OutDepth значение Distance
512           Записывает в OutSeed значение GetHairStrandsSeed(P0)
513           Записывает в OutRootUV значение GetHairStrandsRootUV(P0)
514           Записывает в OutU значение GetHairStrandsUV(P0, VertexU).x
515           Записывает в OutMaterial значение 0
517           Если (HasHairStrandsColor())
519             Записывает в OutMaterial.xyz значение GetHairStrandsColor(P0, VertexU)
521           Если (HasHairStrandsRoughness())
523             Записывает в OutMaterial.w значение GetHairStrandsRoughness(P0, VertexU)
526           Записывает в bIsValid значение true
528           Ветка препроцессора — #if DEBUG_ENABLE
529             Если (bDebugEnable)
531               Объявляет — const float4 Color = float4(1, 0, 0, 1);
532               Вызывает AddLineWS(CP_Curr.Position, CP_Next.Position, Color, Color)
533               Вызывает AddCrossWS(CP_Curr.Position, 0.05f, Color)
534               Вызывает AddCrossWS(CP_Next.Position, 0.05f, Color)
543     Записывает в t значение min(tMax.x, min(tMax.y, tMax.z))
546     Объявляет — const float3 Mask = tMax.x < tMax.y ? (tMax.x < tMax.z ? float3(1, 0, 0) : float3(0, 0, 1)) : (tMax.y < tMax.z ? float3(0, 1, 0) : float3(0, 0, 1));
549     Обновляет PageIndexCoord операцией += с Step * Mask
550     Обновляет tMax операцией += с tDelta * Mask
554 Возвращает bIsValid
```

<a id="sym-921131"></a>

## WriteValue3

Shaders/Private/HairStrands/HairStrandsTexturesGeneration.usf, строка 699 · prototype

```
WriteValue3(LayoutIndex,EHairCardsVFAttribute_Color,OutColor)
```

[Одноимённые определения макроса](macros.md#macro-2046)

<a id="sym-921132"></a>

## WriteValue1

Shaders/Private/HairStrands/HairStrandsTexturesGeneration.usf, строка 700 · prototype

```
WriteValue1(LayoutIndex,EHairCardsVFAttribute_Depth,OutDepth)
```

[Одноимённые определения макроса](macros.md#macro-2044)

<a id="sym-921133"></a>

## WriteValue1

Shaders/Private/HairStrands/HairStrandsTexturesGeneration.usf, строка 701 · prototype

```
WriteValue1(LayoutIndex,EHairCardsVFAttribute_Seed,OutSeed)
```

[Одноимённые определения макроса](macros.md#macro-2044)

<a id="sym-921134"></a>

## WriteValue1

Shaders/Private/HairStrands/HairStrandsTexturesGeneration.usf, строка 702 · prototype

```
WriteValue1(LayoutIndex,EHairCardsVFAttribute_CoordU,OutCoordU)
```

[Одноимённые определения макроса](macros.md#macro-2044)

<a id="sym-921135"></a>

## WriteValue1

Shaders/Private/HairStrands/HairStrandsTexturesGeneration.usf, строка 703 · prototype

```
WriteValue1(LayoutIndex,EHairCardsVFAttribute_GroupIndex,OutGroupIndex)
```

[Одноимённые определения макроса](macros.md#macro-2044)

<a id="sym-921136"></a>

## WriteValue1

Shaders/Private/HairStrands/HairStrandsTexturesGeneration.usf, строка 704 · prototype

```
WriteValue1(LayoutIndex,EHairCardsVFAttribute_Roughness,OutRoughness)
```

[Одноимённые определения макроса](macros.md#macro-2044)

<a id="sym-921137"></a>

## WriteValue2

Shaders/Private/HairStrands/HairStrandsTexturesGeneration.usf, строка 705 · prototype

```
WriteValue2(LayoutIndex,EHairCardsVFAttribute_RootUV,OutRootUV)
```

[Одноимённые определения макроса](macros.md#macro-2045)

<a id="sym-921138"></a>

## WriteValue3

Shaders/Private/HairStrands/HairStrandsTexturesGeneration.usf, строка 706 · prototype

```
WriteValue3(LayoutIndex,EHairCardsVFAttribute_Tangent,OutTangent)
```

[Одноимённые определения макроса](macros.md#macro-2046)

<a id="sym-921139"></a>

## WriteValue1

Shaders/Private/HairStrands/HairStrandsTexturesGeneration.usf, строка 707 · prototype

```
WriteValue1(LayoutIndex,EHairCardsVFAttribute_Coverage,OutCoverage)
```

[Одноимённые определения макроса](macros.md#macro-2044)

<a id="sym-921140"></a>

## UnpackR7

Shaders/Private/HairStrands/HairStrandsTranscode.usf, строка 29 · function

```
float UnpackR7(uint In)
```

AST · строки 29–29

```
29 Возвращает In / 127.f
```

<a id="sym-921141"></a>

## UnpackR2

Shaders/Private/HairStrands/HairStrandsTranscode.usf, строка 30 · function

```
float UnpackR2(uint In)
```

AST · строки 30–30

```
30 Возвращает In / 3.f
```

<a id="sym-921142"></a>

## UnpackTranscoodedPosition

Shaders/Private/HairStrands/HairStrandsTranscode.usf, строка 32 · function

```
FHairControlPoint UnpackTranscoodedPosition(uint In)
```

AST · строки 32–42

```
34 Объявляет — FHairControlPoint Out;
35 Записывает в Out.Position.x значение UnpackUnorm10(BitFieldExtractU32(In, 10, 0))
36 Записывает в Out.Position.y значение UnpackUnorm10(BitFieldExtractU32(In, 10, 10))
37 Записывает в Out.Position.z значение UnpackUnorm10(BitFieldExtractU32(In, 10, 20))
38 Записывает в Out.Type значение BitFieldExtractU32(In, 2, 30)
40 Записывает в Out.Position значение Out.Position * PositionScale + PositionOffset
41 Возвращает Out
```

<a id="sym-921143"></a>

## UnpackUCoord

Shaders/Private/HairStrands/HairStrandsTranscode.usf, строка 44 · function

```
void UnpackUCoord(inout FHairControlPoint InCP,uint DataW0,uint DataW1,inout uint bFirst)
```

AST · строки 44–52

```
46 Выбор ветви — switch(InCP.Type)
48   Ветка HAIR_CONTROLPOINT_START
48     Записывает в InCP.UCoord значение 0u
48     Выходит из ближайшего цикла или switch — break;
49   Ветка HAIR_CONTROLPOINT_END
49     Записывает в InCP.UCoord значение 1u
49     Выходит из ближайшего цикла или switch — break;
50   Ветка HAIR_CONTROLPOINT_INSIDE
50     Записывает в InCP.UCoord значение bFirst ? DataW0 : DataW1
50     Записывает в bFirst значение false
50     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-921144"></a>

## UnpackUCoord

Shaders/Private/HairStrands/HairStrandsTranscode.usf, строка 103 · prototype

```
UnpackUCoord(CP0,DataW0,DataW1,bFirst)
```

Реализация для этой записи пока не установлена.

<a id="sym-921145"></a>

## UnpackUCoord

Shaders/Private/HairStrands/HairStrandsTranscode.usf, строка 104 · prototype

```
UnpackUCoord(CP1,DataW0,DataW1,bFirst)
```

Реализация для этой записи пока не установлена.

<a id="sym-921146"></a>

## UnpackUCoord

Shaders/Private/HairStrands/HairStrandsTranscode.usf, строка 105 · prototype

```
UnpackUCoord(CP2,DataW0,DataW1,bFirst)
```

Реализация для этой записи пока не установлена.

<a id="sym-921147"></a>

## ToOutput

Shaders/Private/HairStrands/HairStrandsVelocity.usf, строка 47 · function

```
float2 ToOutput(float4 In)
```

AST · строки 47–47

```
47 Возвращает In.xy
```

<a id="sym-921148"></a>

## ToOutput

Shaders/Private/HairStrands/HairStrandsVelocity.usf, строка 49 · function

```
float4 ToOutput(float4 In)
```

AST · строки 49–49

```
49 Возвращает In
```

<a id="sym-921149"></a>

## UseStableRasterization

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 77 · function

```
bool UseStableRasterization()
```

Возвращает результат HasHairFlags с аргументами HairStrandsVF.Flags, HAIR_FLAGS_STABLE_RASTER. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает HasHairFlags(HairStrandsVF.Flags, HAIR_FLAGS_STABLE_RASTER)
```

<a id="sym-921150"></a>

## UseScatterSceneLighting

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 82 · function

```
bool UseScatterSceneLighting()
```

Возвращает результат HasHairFlags с аргументами HairStrandsVF.Flags,HAIR_FLAGS_SCATTER_SCENE_LIGHT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает HasHairFlags(HairStrandsVF.Flags,HAIR_FLAGS_SCATTER_SCENE_LIGHT)
```

<a id="sym-921151"></a>

## FVertexFactoryInput::VF_INSTANCED_STEREO_DECLARE_INPUT_BLOCK

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 102 · prototype

```
FVertexFactoryInput::VF_INSTANCED_STEREO_DECLARE_INPUT_BLOCK()
```

[Одноимённые определения макроса](macros.md#macro-2016)

Комментарий исходника

```
Stereo rendering related params
```

<a id="sym-921152"></a>

## GetVertexInfo

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 118 · function

```
FVertexInfo GetVertexInfo(FVertexFactoryInput Input)
```

AST · строки 118–168

```
120 Объявляет — uint VertexId = Input.VertexId;
122 Объявляет — FVertexInfo VertexInfo;
123 Ветка препроцессора — #if RAYHITGROUPSHADER
125   Ветка препроцессора — #if ENABLE_HAIRSTRANDS_LINEAR_SWEPT_SPHERE_INTERSECTOR
126     Записывает в VertexInfo.IsTip значение 0
127     Объявляет — uint BaseIndex = VertexId;
128     Ветка препроцессора — #elif ENABLE_HAIRSTRANDS_PROCEDURAL_INTERSECTOR
129       Записывает в VertexInfo.IsTip значение 0
130       Объявляет — uint BaseIndex = VertexId;
131       Ветка препроцессора — #else
133         Объявляет — uint BaseIndex = VertexId / 4;
135         Записывает в VertexInfo.IsTip значение (Input.PrimitiveId % 2) == 0 ? Input.PrimitiveVertexId != 2 : Input.PrimitiveVertexId == 0
138   Ветка препроцессора — #else
140     Ветка препроцессора — #if USE_HAIR_TRIANGLE_STRIP
141       Объявляет — uint QuadIndex = VertexId % 2;
142       Объявляет — uint BaseIndex = VertexId / 2;
143       Записывает в VertexInfo.IsTip значение 0
144       Записывает в VertexInfo.IsLeft значение QuadIndex == 0 ? 1 : 0
145       Ветка препроцессора — #else
146         Объявляет — uint QuadIndex = VertexId % 6;
147         Объявляет — uint BaseIndex = VertexId / 6;
148         Записывает в VertexInfo.IsTip значение QuadIndex == 0 || QuadIndex == 2 || QuadIndex == 4 ? 0 : 1
149         Записывает в VertexInfo.IsLeft значение QuadIndex == 0 || QuadIndex == 1 || QuadIndex == 5 ? 1 : 0
153 Записывает в VertexInfo.HairControlPointId значение BaseIndex
154 Записывает в VertexInfo.VertexIndex значение BaseIndex + VertexInfo.IsTip
155 Ветка препроцессора — #if !RAYHITGROUPSHADER
156   Записывает в VertexInfo.bForceInvalidQuad значение false
159 Ветка препроцессора — #if USE_CULLED_CLUSTER == 1
160   Если (HairStrandsVF.bCullingEnable)
162     Записывает в VertexInfo.VertexIndex значение HairStrandsVF.CullingIndexBuffer[BaseIndex + VertexInfo.IsTip]
163     Записывает в VertexInfo.HairControlPointId значение VertexInfo.VertexIndex - VertexInfo.IsTip
167 Возвращает VertexInfo
```

<a id="sym-921153"></a>

## RotateLocalHairTangent

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 170 · function

```
float3 RotateLocalHairTangent(float3 In)
```

Возвращает результат float3 с аргументами -In.x, In.z, In.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–176

```
175 Возвращает float3(-In.x, In.z, In.y)
```

<a id="sym-921154"></a>

## AssembleTangentToWorldForHairStrand

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 180 · function

```
half3x3 AssembleTangentToWorldForHairStrand(half3 TangentToWorld0,half4 TangentToWorld2)
```

AST · строки 180–191

```
184 Объявляет — const half3 TangentToWorld1 = normalize(cross(TangentToWorld2.xyz,TangentToWorld0) * TangentToWorld2.w);
187 Объявляет — const half3 CorrectedTangentToWorld0 = normalize(cross(TangentToWorld1, TangentToWorld2.xyz));
190 Возвращает half3x3(CorrectedTangentToWorld0, TangentToWorld1, TangentToWorld2.xyz)
```

<a id="sym-921155"></a>

## GetVertexPosition

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 194 · prototype

```
FHairControlPoint GetVertexPosition(const FVertexInfo VertexInfo,bool bInvalidJointVertex)
```

[Разбор связанной реализации](symbols-0922.md#sym-921160)

<a id="sym-921156"></a>

## LoadVertexFactoryInputForHGS

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 196 · function

```
FVertexFactoryInput LoadVertexFactoryInputForHGS(uint PrimitiveIndex,int VertexIndex)
```

AST · строки 196–234

```
198 Объявляет — FVertexFactoryInput Input = (FVertexFactoryInput)0;
200 Ветка препроцессора — #if ENABLE_HAIRSTRANDS_LINEAR_SWEPT_SPHERE_INTERSECTOR
201   Если (VertexIndex == 0 || VertexIndex == 1)
203     Записывает в Input.VertexId значение PrimitiveIndex + VertexIndex
204     Записывает в Input.PrimitiveId значение PrimitiveIndex
206   Ветка препроцессора — #elif ENABLE_HAIRSTRANDS_PROCEDURAL_INTERSECTOR
207     Если (VertexIndex == 0 || VertexIndex == 1)
209       Объявляет — const uint BasePrimitiveIndex = PrimitiveIndex / HairStrandsVF.RaytracingProceduralSplits;
211       Записывает в Input.VertexId значение BasePrimitiveIndex + VertexIndex
212       Записывает в Input.PrimitiveId значение PrimitiveIndex
214     Ветка препроцессора — #else
216       Объявляет — FTriangleBaseAttributes TriangleBase = LoadTriangleBaseAttributes(PrimitiveIndex);
221       Записывает в Input.VertexId значение TriangleBase.Indices[VertexIndex]
222       Записывает в Input.PrimitiveId значение PrimitiveIndex
223       Записывает в Input.PrimitiveVertexId значение VertexIndex
227 Объявляет — const FVertexInfo VertexInfo = GetVertexInfo(Input);
228 Записывает в Input.Position значение float4(GetVertexPosition(VertexInfo, true).Position, 1.f)
231 Вызывает VF_GPUSCENE_SET_INPUT_FOR_RT(Input, GetInstanceUserData(), 0U)
233 Возвращает Input
```

<a id="sym-921157"></a>

## GetPositionOffset

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 253 · function

```
float3 GetPositionOffset()
```

Возвращает результат ReadRenPositionOffset с аргументами HairStrandsVF.PositionOffsetBuffer, HairStrandsVF.RegisteredIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает ReadRenPositionOffset(HairStrandsVF.PositionOffsetBuffer, HairStrandsVF.RegisteredIndex)
```

<a id="sym-921158"></a>

## GetPrevPositionOffset

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 258 · function

```
float3 GetPrevPositionOffset()
```

Возвращает результат ReadRenPrevPositionOffset с аргументами HairStrandsVF.PreviousPositionOffsetBuffer, HairStrandsVF.RegisteredIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает ReadRenPrevPositionOffset(HairStrandsVF.PreviousPositionOffsetBuffer, HairStrandsVF.RegisteredIndex)
```

<a id="sym-921159"></a>

## GetHairControlPointId

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 263 · function

```
uint GetHairControlPointId(FVertexFactoryInput Input)
```

AST · строки 263–266

```
265 Возвращает GetVertexInfo(Input).HairControlPointId
```

<a id="sym-921160"></a>

## GetVertexPosition

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 268 · function

```
FHairControlPoint GetVertexPosition(const FVertexInfo VertexInfo,bool bInvalidJointVertex=true)
```

AST · строки 268–292

```
270 Объявляет — const float3 PositionOffset = GetPositionOffset();
272 Объявляет — FHairControlPoint Out = ReadHairControlPoint( HairStrandsVF.PositionBuffer, VertexInfo.VertexIndex, PositionOffset, HairStrandsVF.Radius, HairStrandsVF.RootScale, HairStrandsVF.TipScale);
282 Ветка препроцессора — #if RAYHITGROUPSHADER
283   Объявляет — const bool bIsInvalidQuad = false;
284   Ветка препроцессора — #elif USE_HAIR_TRIANGLE_STRIP
285     Объявляет — const bool bIsInvalidQuad = (bInvalidJointVertex && Out.Type == HAIR_CONTROLPOINT_END) || VertexInfo.bForceInvalidQuad;
286     Ветка препроцессора — #else
287       Объявляет — const bool bIsInvalidQuad = (bInvalidJointVertex && Out.Type == HAIR_CONTROLPOINT_START && VertexInfo.IsTip == 1) || (bInvalidJointVertex && Out.Type == HAIR_CONTROLPOINT_END && VertexInfo.IsTip == 0) || VertexInfo.bForceInvalidQuad;
289 Записывает в Out.Position значение bIsInvalidQuad ? float3(INFINITE_FLOAT, INFINITE_FLOAT, INFINITE_FLOAT) : Out.Position
291 Возвращает Out
```

<a id="sym-921161"></a>

## GetVertexPosition

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 294 · function

```
FHairControlPoint GetVertexPosition(FVertexFactoryInput Input,bool bInvalidJointVertex=true)
```

AST · строки 294–298

```
296 Объявляет — const FVertexInfo VertexInfo = GetVertexInfo(Input);
297 Возвращает GetVertexPosition(VertexInfo, bInvalidJointVertex)
```

<a id="sym-921162"></a>

## GetWorldStrandRadius

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 300 · function

```
float GetWorldStrandRadius(FVertexFactoryInput Input)
```

AST · строки 300–303

```
302 Возвращает GetVertexPosition(Input).WorldRadius
```

<a id="sym-921163"></a>

## GetVertexPreviousPosition

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 305 · function

```
float3 GetVertexPreviousPosition(FVertexFactoryInput Input,bool bInvalidJointVertex=true)
```

AST · строки 305–330

```
307 Объявляет — const float3 PreviousPositionOffset = GetPrevPositionOffset();
309 Объявляет — FVertexInfo VertexInfo = GetVertexInfo(Input);
310 Объявляет — FHairControlPoint Out = ReadHairControlPoint( HairStrandsVF.PreviousPositionBuffer, VertexInfo.VertexIndex, PreviousPositionOffset, HairStrandsVF.Radius, HairStrandsVF.RootScale, HairStrandsVF.TipScale);
320 Ветка препроцессора — #if RAYHITGROUPSHADER
321   Объявляет — const bool bIsInvalidQuad = false;
322   Ветка препроцессора — #elif USE_HAIR_TRIANGLE_STRIP
323     Объявляет — const bool bIsInvalidQuad = (bInvalidJointVertex && Out.Type == HAIR_CONTROLPOINT_END) || VertexInfo.bForceInvalidQuad;
324     Ветка препроцессора — #else
325       Объявляет — const bool bIsInvalidQuad = (bInvalidJointVertex && Out.Type == HAIR_CONTROLPOINT_START && VertexInfo.IsTip == 1) || (bInvalidJointVertex && Out.Type == HAIR_CONTROLPOINT_END && VertexInfo.IsTip == 0) || VertexInfo.bForceInvalidQuad;
327 Записывает в Out.Position значение bIsInvalidQuad ? float3(INFINITE_FLOAT, INFINITE_FLOAT, INFINITE_FLOAT) : Out.Position
329 Возвращает Out.Position
```

<a id="sym-921164"></a>

## GetSegmentUVCoord

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 333 · function

```
float2 GetSegmentUVCoord(FVertexFactoryInput Input)
```

AST · строки 333–343

```
335 Объявляет — FVertexInfo VertexInfo = GetVertexInfo(Input);
336 Ветка препроцессора — #if RAYHITGROUPSHADER
337   Объявляет — const float VCoord = 0.5;
338   Ветка препроцессора — #else
339     Объявляет — const float VCoord = VertexInfo.IsLeft ? 0.0f : 1.0f;
341 Объявляет — const float UCoord = VertexInfo.IsTip ? 1.0f : 0.0f;
342 Возвращает float2(UCoord, VCoord)
```

<a id="sym-921165"></a>

## GetMaterialPixelParameters

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 346 · function

```
FMaterialPixelParameters GetMaterialPixelParameters(FVertexFactoryInterpolantsVSToPS Interpolants,float4 SvPosition)
```

AST · строки 346–366

```
349 Объявляет — FMaterialPixelParameters Result = MakeInitializedMaterialPixelParameters();
351 Объявляет — half3 TangentToWorld0 = GetTangentToWorld0(Interpolants).xyz;
352 Объявляет — half4 TangentToWorld2 = GetTangentToWorld2(Interpolants);
353 Записывает в Result.UnMirrored значение TangentToWorld2.w
355 Записывает в Result.TangentToWorld значение AssembleTangentToWorldForHairStrand( TangentToWorld0, TangentToWorld2 )
356 Ветка препроцессора — #if USE_WORLDVERTEXNORMAL_CENTER_INTERPOLATION
357   Записывает в Result.WorldVertexNormal_Center значение Interpolants.TangentToWorld2_Center.xyz
360 Записывает в Result.TwoSidedSign значение 1
361 Записывает в Result.PrimitiveId значение ToScalarMemory(GetPrimitiveId(Interpolants))
362 Записывает в Result.HairControlPointId значение Interpolants.HairControlPointId
363 Записывает в Result.HairPrimitiveUV значение float2(Interpolants.HairPrimitiveUV)
365 Возвращает Result
```

<a id="sym-921166"></a>

## CalcTangentToWorldNoScale

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 368 · function

```
half3x3 CalcTangentToWorldNoScale(FPrimitiveSceneData SceneData,half3x3 TangentToLocal)
```

AST · строки 368–376

```
370 Объявляет — half3x3 LocalToWorld = DFToFloat3x3(SceneData.LocalToWorld);
371 Объявляет — half3 InvScale = SceneData.InvNonUniformScale;
372 Обновляет LocalToWorld[0] операцией *= с InvScale.x
373 Обновляет LocalToWorld[1] операцией *= с InvScale.y
374 Обновляет LocalToWorld[2] операцией *= с InvScale.z
375 Возвращает mul(TangentToLocal, LocalToWorld)
```

<a id="sym-921167"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 378 · prototype

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,bool bInvalidJointVertex)
```

[Разбор связанной реализации](symbols-0922.md#sym-921200)

<a id="sym-921168"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 379 · function

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Возвращает результат VertexFactoryGetPreviousInstanceSpacePosition с аргументами Input, Intermediates, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–382

```
381 Возвращает VertexFactoryGetPreviousInstanceSpacePosition(Input, Intermediates, true)
```

<a id="sym-921169"></a>

## VertexFactoryGetInstanceSpacePosition

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 383 · prototype

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Реализация для этой записи пока не установлена.

<a id="sym-921170"></a>

## VertexFactoryGetInstanceSpacePosition

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 384 · prototype

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FHairViewInfo HairInfo)
```

[Разбор связанной реализации](symbols-0922.md#sym-921189)

<a id="sym-921171"></a>

## GetMaterialVertexParameters

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 387 · function

```
FMaterialVertexParameters GetMaterialVertexParameters(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 WorldPosition,float3 PositionInstanceSpace,half3x3 TangentToLocal,bool bIsPreviousFrame=false)
```

AST · строки 387–412

```
395 Объявляет — FMaterialVertexParameters Result = MakeInitializedMaterialVertexParameters();
396 Записывает в Result.SceneData значение Intermediates.SceneData
398 Записывает в Result.WorldPosition значение WorldPosition
399 Записывает в Result.PositionInstanceSpace значение PositionInstanceSpace
400 Записывает в Result.PositionPrimitiveSpace значение Result.PositionInstanceSpace
403 Записывает в Result.TangentToWorld значение Intermediates.TangentToWorld
405 Записывает в Result.PrevFrameLocalToWorld значение Intermediates.SceneData.Primitive.PreviousLocalToWorld
406 Записывает в Result.PreSkinnedPosition значение GetVertexPreviousPosition(Input)
407 Записывает в Result.PreSkinnedNormal значение TangentToLocal[2]
409 Записывает в Result.LWCData значение MakeMaterialLWCData(Result)
411 Возвращает Result
```

<a id="sym-921172"></a>

## GetMaterialVertexParameters

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 414 · function

```
FMaterialVertexParameters GetMaterialVertexParameters(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 WorldPosition,half3x3 TangentToLocal,FHairViewInfo HairInfo,bool bIsPreviousFrame=false)
```

AST · строки 414–432

```
422 Объявляет — float3 PositionInstanceSpace;
423 Если (bIsPreviousFrame)
425   Записывает в PositionInstanceSpace значение VertexFactoryGetPreviousInstanceSpacePosition(Input, Intermediates)
427 Иначе
429   Записывает в PositionInstanceSpace значение VertexFactoryGetInstanceSpacePosition(Input, Intermediates, HairInfo)
431 Возвращает GetMaterialVertexParameters(Input, Intermediates, WorldPosition, PositionInstanceSpace, TangentToLocal, bIsPreviousFrame)
```

<a id="sym-921173"></a>

## GetMaterialVertexParameters

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 434 · function

```
FMaterialVertexParameters GetMaterialVertexParameters(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 WorldPosition,half3x3 TangentToLocal,bool bIsPreviousFrame=false)
```

AST · строки 434–451

```
441 Объявляет — float3 PositionInstanceSpace;
442 Если (bIsPreviousFrame)
444   Записывает в PositionInstanceSpace значение VertexFactoryGetPreviousInstanceSpacePosition(Input, Intermediates)
446 Иначе
448   Записывает в PositionInstanceSpace значение VertexFactoryGetInstanceSpacePosition(Input, Intermediates)
450 Возвращает GetMaterialVertexParameters(Input, Intermediates, WorldPosition, PositionInstanceSpace, TangentToLocal, bIsPreviousFrame)
```

<a id="sym-921174"></a>

## CalcWorldPosition

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 453 · function

```
float4 CalcWorldPosition(float3 Position,FDFMatrix LocalToWorld)
```

Возвращает результат DFTransformLocalToTranslatedWorld с аргументами Position, LocalToWorld, ResolvedView.PreViewTranslation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 453–456

```
455 Возвращает DFTransformLocalToTranslatedWorld(Position, LocalToWorld, ResolvedView.PreViewTranslation)
```

<a id="sym-921175"></a>

## CalcTangentToLocal

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 458 · function

```
half3x3 CalcTangentToLocal(uint VertexIndex,inout float TangentSign)
```

AST · строки 458–479

```
460 Объявляет — const half3 TangentInputX = HairStrandsVF.TangentBuffer[VertexIndex * 2 + 0].xyz;
461 Объявляет — const half4 TangentInputZ = HairStrandsVF.TangentBuffer[VertexIndex * 2 + 1];
463 Объявляет — half3 TangentX = TangentBias(TangentInputX);
464 Объявляет — half4 TangentZ = TangentBias(TangentInputZ);
465 Записывает в TangentSign значение TangentZ.w
468 Объявляет — half3 TangentY = cross(TangentZ.xyz, TangentX) * TangentZ.w;
473 Объявляет — half3x3 Result;
474 Записывает в Result[0] значение cross(TangentY, TangentZ.xyz) * TangentZ.w
475 Записывает в Result[1] значение TangentY
476 Записывает в Result[2] значение TangentZ.xyz
478 Возвращает Result
```

<a id="sym-921176"></a>

## CalcTangentToLocal

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 481 · function

```
half3x3 CalcTangentToLocal(FVertexFactoryInput Input,inout float TangentSign)
```

AST · строки 481–485

```
483 Объявляет — FVertexInfo VertexInfo = GetVertexInfo(Input);
484 Возвращает CalcTangentToLocal(VertexInfo.VertexIndex, TangentSign)
```

<a id="sym-921177"></a>

## CalcTangentToWorld

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 487 · function

```
half3x3 CalcTangentToWorld(FPrimitiveSceneData SceneData,half3x3 TangentToLocal)
```

Возвращает результат CalcTangentToWorldNoScale с аргументами SceneData, TangentToLocal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 487–490

```
489 Возвращает CalcTangentToWorldNoScale(SceneData, TangentToLocal)
```

<a id="sym-921178"></a>

## GetTangent

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 492 · function

```
float3 GetTangent(FVertexFactoryIntermediates Intermediates)
```

AST · строки 492–499

```
498 Возвращает Intermediates.TangentToWorld[2].xyz
```

<a id="sym-921179"></a>

## RAY_TRACING_ENTRY_INTERSECTION

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 509 · function

```
RAY_TRACING_ENTRY_INTERSECTION(MaterialIS)
```

AST · строки 509–575

```
512 Объявляет — float3 RayOrg = ObjectRayOrigin();
513 Объявляет — float3 RayDir = ObjectRayDirection();
514 Объявляет — float TMin = RayTMin();
515 Объявляет — float TMax = RayTCurrent();
517 Объявляет — uint VertexIndex0 = PrimitiveIndex() / HairStrandsVF.RaytracingProceduralSplits;
518 Объявляет — uint VertexIndex1 = VertexIndex0 + 1;
519 Если (HairStrandsVF.bCullingEnable)
521   Записывает в VertexIndex0 значение HairStrandsVF.CullingIndexBuffer[VertexIndex0]
522   Записывает в VertexIndex1 значение HairStrandsVF.CullingIndexBuffer[VertexIndex1]
525 Объявляет — const float EffectiveRadius = HairStrandsVF.Radius * HairStrandsVF.RaytracingRadiusScale;
526 Объявляет — const float3 PositionOffset = GetPositionOffset();
527 Объявляет — FHairControlPoint P0 = ReadHairControlPoint( HairStrandsVF.PositionBuffer, VertexIndex0, PositionOffset, EffectiveRadius, HairStrandsVF.RootScale, HairStrandsVF.TipScale);
534 Объявляет — FHairControlPoint P1 = ReadHairControlPoint( HairStrandsVF.PositionBuffer, VertexIndex1, PositionOffset, EffectiveRadius, HairStrandsVF.RootScale, HairStrandsVF.TipScale);
543 Объявляет — float3 pa = P0.Position;
544 Объявляет — float3 pb = P1.Position;
545 Объявляет — float ra = P0.WorldRadius;
546 Объявляет — float rb = P1.WorldRadius;
547 Объявляет — float3 ro = RayOrg;
548 Объявляет — float3 rd = RayDir;
549 Объявляет — float3 u = pb - pa;
550 Объявляет — float3 w0 = pa - ro;
551 Объявляет — float3 w1 = pb - ro;
552 Объявляет — float3 n = cross(rd, u);
553 Объявляет — float3 n1 = cross(rd, n);
554 Объявляет — float sc = saturate(-dot(w0, n1) / dot(u, n1));
555 Объявляет — float3 cp = lerp(w0, w1, sc);
556 Объявляет — float rc = lerp(ra, rb, sc);
557 Объявляет — float t = dot(cp, rd) / dot(rd, rd);
558 Объявляет — float3 dp = t * rd - cp;
559 Объявляет — float d2 = length2(dp);
560 Объявляет — float r2 = rc * rc;
561 Если (d2 < r2 && t > 4. * rc)
564   Объявляет — float3 ta = P0.Type == HAIR_CONTROLPOINT_START ? u : HairStrandsVF.TangentBuffer[VertexIndex0 * 2 + 1].xyz;
565   Объявляет — float3 tb = P1.Type == HAIR_CONTROLPOINT_END ? u : HairStrandsVF.TangentBuffer[VertexIndex1 * 2 + 1].xyz;
567   Если ((dot(t * rd - w0, ta) * dot(ta, u) < 0))
567     Завершает вызов без значения
568   Если ((dot(t * rd - w1, tb) * dot(tb, u) > 0))
568     Завершает вызов без значения
570   Объявляет — float h = sign(dot(dp, n)) * sqrt(saturate(d2 / r2));
571   Объявляет — FRayTracingIntersectionAttributes Attributes = (FRayTracingIntersectionAttributes)0;
572   Вызывает Attributes.SetBarycentrics(float2(sc, 0.5 * h + 0.5))
573   Вызывает ReportHit(t, HIT_KIND_TRIANGLE_FRONT_FACE, Attributes)
```

<a id="sym-921180"></a>

## GetMaterialPixelParameters

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 585 · function

```
FMaterialPixelParameters GetMaterialPixelParameters(float3 RayOrigin,float3 RayDirection,float HitT,uint HitPrimitiveIndex,uint HitClusterID,FRayTracingIntersectionAttributes HitAttributes,uint HitKind,float4 SvPosition,out float3 WorldGeoNormal)
```

AST · строки 585–692

```
587 Объявляет — FMaterialPixelParameters Result = MakeInitializedMaterialPixelParameters();
589 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
590   Объявляет — FVertexFactoryInput Input;
592   Вызывает VF_GPUSCENE_SET_INPUT_FOR_RT(Input, GetInstanceUserData(), 0U)
595 Объявляет — FSceneDataIntermediates SceneData = VF_GPUSCENE_GET_INTERMEDIATES(Input);
597 Объявляет — const float EffectiveRadius = HairStrandsVF.Radius * HairStrandsVF.RaytracingRadiusScale;
599 Объявляет — const float2 Barycentrics = HitAttributes.GetBarycentrics();
601 Объявляет — float UCoord = Barycentrics.x;
602 Объявляет — float VCoord = Barycentrics.y;
604 Ветка препроцессора — #if ENABLE_HAIRSTRANDS_LINEAR_SWEPT_SPHERE_INTERSECTOR
605   Объявляет — uint VertexIndex0 = HitPrimitiveIndex;
606   Ветка препроцессора — #elif ENABLE_HAIRSTRANDS_PROCEDURAL_INTERSECTOR
607     Объявляет — uint VertexIndex0 = HitPrimitiveIndex / HairStrandsVF.RaytracingProceduralSplits;
608     Ветка препроцессора — #else
610       Объявляет — const FTriangleBaseAttributes Tri = LoadTriangleBaseAttributes(HitPrimitiveIndex);
614       Объявляет — uint VertexIndex0 = Tri.Indices.z / 4;
616       Объявляет — const float3 Weights = float3(1 - Barycentrics.x - Barycentrics.y, Barycentrics.x, Barycentrics.y);
617       Записывает в UCoord значение dot(float3(1, float((HitPrimitiveIndex % 2) == 0), 0), Weights)
620 Объявляет — uint VertexIndex1 = VertexIndex0 + 1;
621 Если (HairStrandsVF.bCullingEnable)
623   Записывает в VertexIndex0 значение HairStrandsVF.CullingIndexBuffer[VertexIndex0]
624   Записывает в VertexIndex1 значение HairStrandsVF.CullingIndexBuffer[VertexIndex1]
627 Ветка препроцессора — #if !ENABLE_HAIRSTRANDS_PROCEDURAL_INTERSECTOR
631   Объявляет — const float3 PositionOffset = GetPositionOffset();
632   Объявляет — const FHairControlPoint P0 = ReadHairControlPoint( HairStrandsVF.PositionBuffer, VertexIndex0, PositionOffset, EffectiveRadius, HairStrandsVF.RootScale, HairStrandsVF.TipScale);
639   Объявляет — const FHairControlPoint P1 = ReadHairControlPoint( HairStrandsVF.PositionBuffer, VertexIndex1, PositionOffset, EffectiveRadius, HairStrandsVF.RootScale, HairStrandsVF.TipScale);
647   Объявляет — float3 A = DFDemote(CalcWorldPosition(P0.Position, SceneData.Primitive.LocalToWorld).xyz);
648   Объявляет — float3 B = DFDemote(CalcWorldPosition(P1.Position, SceneData.Primitive.LocalToWorld).xyz);
653   Объявляет — const float3 AxisIntersection = lerp(A, B, UCoord.x);
654   Объявляет — const float3 IntersectedPoint = RayOrigin + RayDirection * HitT;
655   Объявляет — const float3 ShadingNormal = normalize(IntersectedPoint - AxisIntersection);
656   Объявляет — const float3 HairStrandDirection = normalize(B - A);
658   Объявляет — const float3 Proj = normalize(RayDirection - dot(RayDirection, HairStrandDirection) * HairStrandDirection);
659   Объявляет — const float3 ProjPerpendicular = cross(Proj, HairStrandDirection);
660   Объявляет — const float h = dot(ShadingNormal, ProjPerpendicular);
661   Записывает в VCoord значение 0.5f * h + 0.5f
665 Записывает в Result.HairControlPointId значение VertexIndex0
666 Записывает в Result.HairPrimitiveUV значение float2(UCoord, VCoord)
669 Объявляет — float TangentSign_V0 = 0;
669 Объявляет — half3x3 TangentToWorld_V0 = CalcTangentToWorld(SceneData.Primitive, CalcTangentToLocal(VertexIndex0, TangentSign_V0));
670 Объявляет — float TangentSign_V1 = 0;
670 Объявляет — half3x3 TangentToWorld_V1 = CalcTangentToWorld(SceneData.Primitive, CalcTangentToLocal(VertexIndex1, TangentSign_V1));
672 Объявляет — float3 TangentToWorld0 = normalize(lerp(TangentToWorld_V0[0], TangentToWorld_V1[0], UCoord));
673 Объявляет — float3 TangentToWorld2 = normalize(lerp(TangentToWorld_V0[2], TangentToWorld_V1[2], UCoord));
674 Объявляет — float TangentSign = lerp(TangentSign_V0, TangentSign_V1, UCoord) * GetPrimitive_DeterminantSign_FromFlags(SceneData.Primitive.Flags);
676 Записывает в Result.TangentToWorld значение AssembleTangentToWorldForHairStrand(TangentToWorld0, float4(TangentToWorld2, TangentSign))
679 Объявляет — float3 T = Result.TangentToWorld[2];
680 Объявляет — float3 D = RayDirection;
681 Записывает в WorldGeoNormal значение normalize(cross(T, normalize(cross(D, T))))
683 Ветка препроцессора — #if ENABLE_HAIRSTRANDS_LINEAR_SWEPT_SPHERE_INTERSECTOR
684   Записывает в Result.TwoSidedSign значение 1.f
685   Ветка препроцессора — #else
686     Записывает в Result.TwoSidedSign значение sign(dot(RayDirection, WorldGeoNormal))
689 Записывает в Result.PrimitiveId значение SceneData.PrimitiveId
691 Возвращает Result
```

<a id="sym-921181"></a>

## GetVertexFactoryIntermediates

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 699 · function

```
FVertexFactoryIntermediates GetVertexFactoryIntermediates(FVertexFactoryInput Input)
```

AST · строки 699–713

```
701 Объявляет — FVertexFactoryIntermediates Intermediates;
702 Записывает в Intermediates.SceneData значение VF_GPUSCENE_GET_INTERMEDIATES(Input)
703 Записывает в Intermediates.HairControlPointId значение GetHairControlPointId(Input)
704 Записывает в Intermediates.HairPrimitiveUV значение GetSegmentUVCoord(Input)
705 Записывает в Intermediates.HairDensity значение HairStrandsVF.Density
706 Записывает в Intermediates.HairDimensions значение float2(0.f, GetWorldStrandRadius(Input))
708 Объявляет — float TangentSign;
709 Записывает в Intermediates.TangentToLocal значение CalcTangentToLocal(Input, TangentSign)
710 Записывает в Intermediates.TangentToWorld значение CalcTangentToWorld(Intermediates.SceneData.Primitive, Intermediates.TangentToLocal)
711 Записывает в Intermediates.TangentToWorldSign значение TangentSign * GetPrimitive_DeterminantSign_FromFlags(Intermediates.SceneData.Primitive.Flags)
712 Возвращает Intermediates
```

<a id="sym-921182"></a>

## VertexFactoryGetTangentToLocal

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 722 · function

```
half3x3 VertexFactoryGetTangentToLocal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 722–725

```
724 Возвращает Intermediates.TangentToLocal
```

<a id="sym-921183"></a>

## VertexFactoryGetWorldPosition

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 729 · function

```
float4 VertexFactoryGetWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Возвращает результат CalcWorldPosition с аргументами Input.Position.xyz, Intermediates.SceneData.Primitive.LocalToWorld. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 729–732

```
731 Возвращает CalcWorldPosition(Input.Position.xyz, Intermediates.SceneData.Primitive.LocalToWorld)
```

<a id="sym-921184"></a>

## VertexFactoryGetInstanceSpacePosition

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 734 · function

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 734–737

```
736 Возвращает Input.Position.xyz
```

<a id="sym-921185"></a>

## ComputeViewAlignedWorldPosition

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 741 · function

```
float4 ComputeViewAlignedWorldPosition(FVertexFactoryInput Input,float3 WorldTangent,float4 WorldPosition,float WorldStrandRadius,FHairViewInfo HairViewInfo)
```

AST · строки 741–754

```
743 Объявляет — FVertexInfo VertexInfo = GetVertexInfo(Input);
746 Объявляет — const float DistanceToCamera = length(HairViewInfo.TranslatedWorldCameraOrigin - WorldPosition.xyz);
747 Объявляет — const float MinStrandHairRadius = ConvertGivenDepthRadiusForProjectionType(HairViewInfo.RadiusAtDepth1, DistanceToCamera, HairViewInfo.bIsOrthoView);
749 Объявляет — const float3 ViewDir = -HairViewInfo.ViewForward;
750 Объявляет — const float3 Right = normalize(cross(WorldTangent, ViewDir));
751 Объявляет — const float3 OutWorldPosition = WorldPosition.xyz + (VertexInfo.IsLeft ? -Right : Right) * max(WorldStrandRadius, MinStrandHairRadius);
753 Возвращает float4(OutWorldPosition, 1)
```

<a id="sym-921186"></a>

## VertexFactoryGetWorldPosition_Visibility

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 758 · function

```
float4 VertexFactoryGetWorldPosition_Visibility(FVertexFactoryInput Input,FHairViewInfo HairViewInfo,inout uint OutHairControlPointId)
```

AST · строки 758–777

```
760 Объявляет — const FVertexInfo VertexInfo = GetVertexInfo(Input);
761 Записывает в OutHairControlPointId значение VertexInfo.HairControlPointId
763 Объявляет — FHairControlPoint ControlPoint = GetVertexPosition(VertexInfo);
765 Объявляет — FVertexFactoryIntermediates Intermediates = GetVertexFactoryIntermediates(Input);
766 Объявляет — const float4 WorldPosition = CalcWorldPosition(ControlPoint.Position, Intermediates.SceneData.Primitive.LocalToWorld);
767 Объявляет — const float3 WorldTangent = GetTangent(Intermediates);
770 Объявляет — const float DistanceToCamera = length(HairViewInfo.TranslatedWorldCameraOrigin - WorldPosition.xyz);
771 Объявляет — const float MinStrandHairRadius = ConvertGivenDepthRadiusForProjectionType(HairViewInfo.RadiusAtDepth1, DistanceToCamera);
772 Объявляет — const float3 ViewDir = -HairViewInfo.ViewForward;
773 Объявляет — const float3 Right = normalize(cross(WorldTangent, ViewDir));
774 Объявляет — const float3 OutWorldPosition = WorldPosition.xyz + (VertexInfo.IsLeft ? -Right : Right) * max(ControlPoint.WorldRadius, MinStrandHairRadius);
776 Возвращает float4(OutWorldPosition, 1)
```

<a id="sym-921187"></a>

## VertexFactoryGetWorldPosition_Voxelization

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 781 · function

```
float4 VertexFactoryGetWorldPosition_Voxelization(FVertexFactoryInput Input,FHairViewInfo HairViewInfo,inout float OutHairWorldRadius,inout float OutHairDensity)
```

AST · строки 781–799

```
783 Объявляет — const FVertexInfo VertexInfo = GetVertexInfo(Input);
785 Объявляет — FHairControlPoint ControlPoint = GetVertexPosition(VertexInfo);
786 Записывает в OutHairWorldRadius значение ControlPoint.WorldRadius
787 Записывает в OutHairDensity значение HairStrandsVF.Density
789 Объявляет — FVertexFactoryIntermediates Intermediates = GetVertexFactoryIntermediates(Input);
790 Объявляет — const float4 WorldPosition = CalcWorldPosition(ControlPoint.Position, Intermediates.SceneData.Primitive.LocalToWorld);
791 Объявляет — const float3 WorldTangent = GetTangent(Intermediates);
794 Объявляет — const float3 ViewDir = -HairViewInfo.ViewForward;
795 Объявляет — const float3 Right = normalize(cross(WorldTangent, ViewDir));
796 Объявляет — const float3 OutWorldPosition = WorldPosition.xyz + (VertexInfo.IsLeft ? -Right : Right) * max(ControlPoint.WorldRadius, HairViewInfo.RadiusAtDepth1);
798 Возвращает float4(OutWorldPosition, 1)
```

<a id="sym-921188"></a>

## VertexFactoryGetWorldPosition

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 802 · function

```
float4 VertexFactoryGetWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FHairViewInfo HairViewInfo)
```

AST · строки 802–811

```
804 Объявляет — FHairControlPoint ControlPoint = GetVertexPosition(Input);
805 Объявляет — const float3 VertexPosition = ControlPoint.Position;
806 Объявляет — const float4 WorldPosition = CalcWorldPosition(VertexPosition, Intermediates.SceneData.Primitive.LocalToWorld);
809 Объявляет — const float3 WorldTangent = GetTangent(Intermediates);
810 Возвращает ComputeViewAlignedWorldPosition(Input, WorldTangent, WorldPosition, ControlPoint.WorldRadius, HairViewInfo)
```

<a id="sym-921189"></a>

## VertexFactoryGetInstanceSpacePosition

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 813 · function

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FHairViewInfo HairViewInfo)
```

AST · строки 813–819

```
815 Объявляет — float4 TranslatedWorldPosition = VertexFactoryGetWorldPosition(Input, Intermediates, HairViewInfo);
816 Объявляет — float4x4 TranslatedWorldToLocal = DFFastToTranslatedWorld(Intermediates.SceneData.Primitive.WorldToLocal, ResolvedView.PreViewTranslation);
817 Объявляет — float4 LocalPosition = mul(TranslatedWorldPosition, TranslatedWorldToLocal);
818 Возвращает LocalPosition.xyz
```

<a id="sym-921190"></a>

## VertexFactoryGetWorldPosition

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 822 · function

```
float4 VertexFactoryGetWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 822–833

```
824 Объявляет — const FHairRenderInfo HairRenderInfo = GetHairRenderInfo(ResolvedView.HairRenderInfo, ResolvedView.HairRenderInfoBits, UseStableRasterization());
826 Объявляет — FHairViewInfo HairViewInfo;
827 Записывает в HairViewInfo.TranslatedWorldCameraOrigin значение ResolvedView.TranslatedWorldCameraOrigin
828 Записывает в HairViewInfo.ViewForward значение ResolvedView.ViewForward
829 Записывает в HairViewInfo.RadiusAtDepth1 значение HairRenderInfo.RadiusAtDepth1Primary
830 Записывает в HairViewInfo.bIsOrthoView значение HairRenderInfo.bIsOrthoView
832 Возвращает VertexFactoryGetWorldPosition(Input, Intermediates, HairViewInfo)
```

<a id="sym-921191"></a>

## VertexFactoryGetInstanceSpacePosition

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 835 · function

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 835–841

```
837 Объявляет — float4 TranslatedWorldPosition = VertexFactoryGetWorldPosition(Input, Intermediates);
838 Объявляет — float4x4 TranslatedWorldToLocal = DFFastToTranslatedWorld(Intermediates.SceneData.Primitive.WorldToLocal, ResolvedView.PreViewTranslation);
839 Объявляет — float4 LocalPosition = mul(TranslatedWorldPosition, TranslatedWorldToLocal);
840 Возвращает LocalPosition.xyz
```

<a id="sym-921192"></a>

## VertexFactoryGetRasterizedWorldPosition

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 844 · function

```
float4 VertexFactoryGetRasterizedWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float4 InWorldPosition)
```

AST · строки 844–847

```
846 Возвращает InWorldPosition
```

<a id="sym-921193"></a>

## VertexFactoryGetPositionForVertexLighting

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 849 · function

```
float3 VertexFactoryGetPositionForVertexLighting(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 TranslatedWorldPosition)
```

AST · строки 849–852

```
851 Возвращает TranslatedWorldPosition
```

<a id="sym-921194"></a>

## VertexFactoryGetInterpolantsVSToPS

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 854 · function

```
FVertexFactoryInterpolantsVSToPS VertexFactoryGetInterpolantsVSToPS(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FMaterialVertexParameters VertexParameters)
```

AST · строки 854–869

```
856 Объявляет — FVertexFactoryInterpolantsVSToPS Interpolants;
860 Записывает в Interpolants значение (FVertexFactoryInterpolantsVSToPS)0
862 Вызывает SetTangents(Interpolants, Intermediates.TangentToWorld[0], Intermediates.TangentToWorld[2], Intermediates.TangentToWorldSign)
864 Записывает в Interpolants.HairControlPointId значение Intermediates.HairControlPointId
865 Записывает в Interpolants.HairPrimitiveUV значение Intermediates.HairPrimitiveUV
866 Вызывает SetSceneData(Interpolants, Intermediates.SceneData)
868 Возвращает Interpolants
```

<a id="sym-921195"></a>

## VertexFactoryGetWorldPosition

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 872 · function

```
float4 VertexFactoryGetWorldPosition(FVertexFactoryInput Input)
```

AST · строки 872–875

```
874 Возвращает 0
```

<a id="sym-921196"></a>

## VertexFactoryGetWorldPositionRaw

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 878 · function

```
float4 VertexFactoryGetWorldPositionRaw(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,bool bInvalidJointVertex)
```

AST · строки 878–881

```
880 Возвращает CalcWorldPosition(GetVertexPosition(Input, bInvalidJointVertex).Position, Intermediates.SceneData.Primitive.LocalToWorld)
```

<a id="sym-921197"></a>

## VertexFactoryGetWorldPositionRaw

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 882 · function

```
float4 VertexFactoryGetWorldPositionRaw(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Возвращает результат VertexFactoryGetWorldPositionRaw с аргументами Input, Intermediates, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 882–885

```
884 Возвращает VertexFactoryGetWorldPositionRaw(Input, Intermediates, true)
```

<a id="sym-921198"></a>

## VertexFactoryGetPreviousWorldPosition

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 888 · function

```
float4 VertexFactoryGetPreviousWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,bool bInvalidJointVertex)
```

AST · строки 888–892

```
890 Объявляет — const float3 VertexPosition = GetVertexPreviousPosition(Input, bInvalidJointVertex);
891 Возвращает DFTransformLocalToTranslatedWorld(VertexPosition, Intermediates.SceneData.Primitive.PreviousLocalToWorld, ResolvedView.PrevPreViewTranslation)
```

<a id="sym-921199"></a>

## VertexFactoryGetPreviousWorldPosition

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 893 · function

```
float4 VertexFactoryGetPreviousWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Возвращает результат VertexFactoryGetPreviousWorldPosition с аргументами Input, Intermediates, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 893–896

```
895 Возвращает VertexFactoryGetPreviousWorldPosition(Input, Intermediates, true)
```

<a id="sym-921200"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 898 · function

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,bool bInvalidJointVertex)
```

Возвращает результат GetVertexPreviousPosition с аргументами Input, bInvalidJointVertex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 898–901

```
900 Возвращает GetVertexPreviousPosition(Input, bInvalidJointVertex)
```

<a id="sym-921201"></a>

## VertexFactoryGetTranslatedPrimitiveVolumeBounds

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 903 · function

```
float4 VertexFactoryGetTranslatedPrimitiveVolumeBounds(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 903–907

```
905 Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveData(GetPrimitiveId(Interpolants));
906 Возвращает float4(DFFastToTranslatedWorld(PrimitiveData.ObjectWorldPosition, ResolvedView.PreViewTranslation), PrimitiveData.ObjectRadius)
```

<a id="sym-921202"></a>

## VertexFactoryGetPrimitiveId

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 909 · function

```
uint VertexFactoryGetPrimitiveId(FVertexFactoryInterpolantsVSToPS Interpolants)
```

Возвращает результат GetPrimitiveId с аргументами Interpolants. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 909–912

```
911 Возвращает GetPrimitiveId(Interpolants)
```

<a id="sym-921203"></a>

## VertexFactoryGetWorldNormal

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 914 · function

```
float3 VertexFactoryGetWorldNormal(FVertexFactoryInput Input)
```

Возвращает результат float3 с аргументами 0, 0, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 914–917

```
916 Возвращает float3(0, 0, 1)
```

<a id="sym-921204"></a>

## VertexFactoryGetWorldNormal

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 919 · function

```
float3 VertexFactoryGetWorldNormal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Возвращает результат float3 с аргументами 0,0,1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 919–922

```
921 Возвращает float3(0,0,1)
```

<a id="sym-921205"></a>

## LoadVertexFactoryInputForDynamicUpdate

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 928 · function

```
FVertexFactoryInput LoadVertexFactoryInputForDynamicUpdate(uint PrimitiveIndex,int VertexIndex,uint PrimitiveId,uint DrawInstanceId)
```

AST · строки 928–935

```
930 Объявляет — FVertexFactoryInput Input;
932 Записывает в Input.VertexId значение PrimitiveIndex * 3 + VertexIndex
934 Возвращает Input
```

<a id="sym-921206"></a>

## GetNumRayTracingDynamicMeshVerticesIndirect

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 937 · function

```
uint GetNumRayTracingDynamicMeshVerticesIndirect()
```

AST · строки 937–940

```
939 Возвращает 0
```

<a id="sym-921207"></a>

## VertexFactoryGetRayTracingTextureCoordinate

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 950 · function

```
float2 VertexFactoryGetRayTracingTextureCoordinate(FVertexFactoryRayTracingInterpolants Interpolants)
```

AST · строки 950–957

```
952 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS
953   Возвращает Interpolants.InterpolantsVSToPS.TexCoords[0].xy
954   Ветка препроцессора — #else // #if NUM_MATERIAL_TEXCOORDS
955     Возвращает float2(0, 0)
```

<a id="sym-921208"></a>

## VertexFactoryAssignInterpolants

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 959 · function

```
FVertexFactoryInterpolantsVSToPS VertexFactoryAssignInterpolants(FVertexFactoryRayTracingInterpolants Input)
```

AST · строки 959–962

```
961 Возвращает Input.InterpolantsVSToPS
```

<a id="sym-921209"></a>

## VertexFactoryGetRayTracingInterpolants

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 964 · function

```
FVertexFactoryRayTracingInterpolants VertexFactoryGetRayTracingInterpolants(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FMaterialVertexParameters VertexParameters)
```

AST · строки 964–969

```
966 Объявляет — FVertexFactoryRayTracingInterpolants Interpolants;
967 Записывает в Interpolants.InterpolantsVSToPS значение VertexFactoryGetInterpolantsVSToPS(Input, Intermediates, VertexParameters)
968 Возвращает Interpolants
```

<a id="sym-921210"></a>

## VertexFactoryInterpolate

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 971 · function

```
FVertexFactoryRayTracingInterpolants VertexFactoryInterpolate(FVertexFactoryRayTracingInterpolants a,float aInterp,FVertexFactoryRayTracingInterpolants b,float bInterp)
```

AST с фрагментами · строки 971–1013

```
976 Объявляет — FVertexFactoryRayTracingInterpolants O = (FVertexFactoryRayTracingInterpolants)0;
978 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
979   Записывает в O.InterpolantsVSToPS.InstanceId значение a.InterpolantsVSToPS.InstanceId
980   Ветка препроцессора — #if NEEDS_LIGHTMAP_COORDINATE
981     Записывает в O.InterpolantsVSToPS.LightmapDataIndex значение a.InterpolantsVSToPS.LightmapDataIndex
987 Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TangentToWorld0.xyz)
988 Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TangentToWorld2)
989 Ветка препроцессора — #if INTERPOLATE_VERTEX_COLOR
990   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.Color)
992 Ветка препроцессора — #if NEEDS_PER_INSTANCE_PARAMS
993   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.PerInstanceParams)
996 Ветка препроцессора — #if NEEDS_LIGHTMAP_COORDINATE
997   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.LightMapCoordinate)
1000 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
1001   Объявляет — UNROLL for (int tc = 0;
1002   Операция — tc < (NUM_TEX_COORD_INTERPOLATORS + 1) / 2
1002   Фрагмент с неоднозначным синтаксисом — ++tc)
1004   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TexCoords[tc])
1006   Ветка препроцессора — #elif USE_PARTICLE_SUBUVS
1007     Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TexCoords[0])
1010 Записывает в O.InterpolantsVSToPS.HairControlPointId значение a.InterpolantsVSToPS.HairControlPointId
1011 Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.HairPrimitiveUV)
1012 Возвращает O
```

<a id="sym-921211"></a>

## IsFrontFaceHit

Shaders/Private/HairStrands/HairStrandsVertexFactory.ush, строка 1017 · function

```
bool IsFrontFaceHit()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1017–1021

```
1020 Возвращает true
```

<a id="sym-921212"></a>

## ReadPositionOffset

Shaders/Private/HairStrands/HairStrandsVertexFactoryCommon.ush, строка 20 · function

```
float3 ReadPositionOffset(StructuredBuffer<float4> In,uint InIndex,uint InType,uint InTime,uint InLOD)
```

AST · строки 20–23

```
22 Возвращает In[0].xyz
```

<a id="sym-921213"></a>

## WritePositionOffset

Shaders/Private/HairStrands/HairStrandsVertexFactoryCommon.ush, строка 25 · function

```
void WritePositionOffset(RWStructuredBuffer<float4> Out,uint InIndex,uint InType,uint InTime,uint InLOD,float3 InPositionOffset)
```

AST · строки 25–28

```
27 Записывает в Out[0] значение float4(InPositionOffset, 1)
```

<a id="sym-921214"></a>

## ReadRenPositionOffset

Shaders/Private/HairStrands/HairStrandsVertexFactoryCommon.ush, строка 30 · function

```
float3 ReadRenPositionOffset(StructuredBuffer<float4> In,uint InIndex)
```

Возвращает результат ReadPositionOffset с аргументами In, InIndex, HAIR_REN, HAIR_CURR, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает ReadPositionOffset(In, InIndex, HAIR_REN, HAIR_CURR, 0)
```

<a id="sym-921215"></a>

## ReadRenPrevPositionOffset

Shaders/Private/HairStrands/HairStrandsVertexFactoryCommon.ush, строка 35 · function

```
float3 ReadRenPrevPositionOffset(StructuredBuffer<float4> In,uint InIndex)
```

Возвращает результат ReadPositionOffset с аргументами In, InIndex, HAIR_REN, HAIR_PREV, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает ReadPositionOffset(In, InIndex, HAIR_REN, HAIR_PREV, 0)
```

<a id="sym-921216"></a>

## ReadSimPositionOffset

Shaders/Private/HairStrands/HairStrandsVertexFactoryCommon.ush, строка 40 · function

```
float3 ReadSimPositionOffset(StructuredBuffer<float4> In,uint InIndex)
```

Возвращает результат ReadPositionOffset с аргументами In, InIndex, HAIR_SIM, HAIR_CURR, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает ReadPositionOffset(In, InIndex, HAIR_SIM, HAIR_CURR, 0)
```

<a id="sym-921217"></a>

## ReadCardPositionOffset

Shaders/Private/HairStrands/HairStrandsVertexFactoryCommon.ush, строка 45 · function

```
float3 ReadCardPositionOffset(StructuredBuffer<float4> In,uint InIndex,uint InLOD)
```

Возвращает результат ReadPositionOffset с аргументами In, InIndex, HAIR_CAR, HAIR_CURR, InLOD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает ReadPositionOffset(In, InIndex, HAIR_CAR, HAIR_CURR, InLOD)
```

<a id="sym-921218"></a>

## EncodeTangent

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 23 · function

```
float3 EncodeTangent(float3 N)
```

AST · строки 23–26

```
25 Возвращает N * 0.5 + 0.5
```

<a id="sym-921219"></a>

## DecodeTangent

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 28 · function

```
float3 DecodeTangent(float3 N)
```

AST · строки 28–31

```
30 Возвращает N * 2 - 1
```

<a id="sym-921220"></a>

## float4ToUint

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 33 · function

```
uint float4ToUint(float4 v)
```

AST · строки 33–37

```
35 Объявляет — uint4 i = uint4(v.x * 255, v.y * 255, v.z * 255, v.w * 255);
36 Возвращает (0xFF & i.w) << 24 | (0xFF & i.z) << 16 | (0xFF & i.y) << 8 | (0xFF & i.x)
```

<a id="sym-921221"></a>

## UintToFloat4

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 39 · function

```
float4 UintToFloat4(uint In)
```

AST · строки 39–47

```
41 Объявляет — uint4 Out;
42 Записывает в Out.x значение (0xFF & In)
43 Записывает в Out.y значение (0xFF & (In >> 8))
44 Записывает в Out.z значение (0xFF & (In >> 16))
45 Записывает в Out.w значение (0xFF & (In >> 24))
46 Возвращает Out / 255.f
```

<a id="sym-921222"></a>

## Uint16ToUint32

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 49 · function

```
uint Uint16ToUint32(uint2 In)
```

AST · строки 49–52

```
51 Возвращает (In.x & 0xFFFF) | ((In.y & 0xFFFF) << 16)
```

<a id="sym-921223"></a>

## Uint32ToUint16

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 54 · function

```
uint2 Uint32ToUint16(uint In)
```

AST · строки 54–60

```
56 Объявляет — uint2 A;
57 Записывает в A.x значение In & 0xFFFF
58 Записывает в A.y значение (In >> 16) & 0xFFFF
59 Возвращает A
```

<a id="sym-921224"></a>

## Float16ToUint32

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 62 · function

```
uint Float16ToUint32(float2 In)
```

AST · строки 62–65

```
64 Возвращает Uint16ToUint32(f32tof16(In))
```

<a id="sym-921225"></a>

## Uint32ToFloat16

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 67 · function

```
float2 Uint32ToFloat16(uint In)
```

AST · строки 67–70

```
69 Возвращает f16tof32(Uint32ToUint16(In))
```

<a id="sym-921226"></a>

## To8bitCoverage

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 72 · function

```
uint To8bitCoverage(float Coverage)
```

AST · строки 72–75

```
74 Возвращает min(uint(Coverage * 0x100), 0xFFu)
```

<a id="sym-921227"></a>

## From8bitCoverage

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 77 · function

```
float From8bitCoverage(uint Coverage8bit)
```

AST · строки 77–80

```
79 Возвращает float(Coverage8bit) / 255.f
```

<a id="sym-921228"></a>

## To16bitCoverage

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 82 · function

```
uint To16bitCoverage(float Coverage)
```

AST · строки 82–85

```
84 Возвращает min(uint(Coverage * 0x10000u), 0xFFFFu)
```

<a id="sym-921229"></a>

## From16bitCoverage

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 87 · function

```
float From16bitCoverage(uint Coverage16bit)
```

AST · строки 87–90

```
89 Возвращает float(Coverage16bit) / float(0xFFFF)
```

<a id="sym-921230"></a>

## QuantizeTo8Bits

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 92 · function

```
uint3 QuantizeTo8Bits(float3 T)
```

AST · строки 92–96

```
94 Объявляет — const float3 Quanta = saturate((T + float(1).xxx) * 0.5f) * 0xFF;
95 Возвращает uint3(Quanta.x, Quanta.y, Quanta.z)
```

<a id="sym-921231"></a>

## From8bits

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 98 · function

```
float3 From8bits(float3 In8bits)
```

AST · строки 98–101

```
100 Возвращает (normalize(In8bits / 255.f) * 2) - float(1).xxx
```

<a id="sym-921232"></a>

## PackVelocity

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 103 · function

```
uint PackVelocity(float2 EncodedVelocity)
```

AST · строки 103–106

```
105 Возвращает f32tof16(EncodedVelocity.x) << 16 | f32tof16(EncodedVelocity.y)
```

<a id="sym-921233"></a>

## UnpackVelocity

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 108 · function

```
float2 UnpackVelocity(uint PackedVelocity)
```

AST · строки 108–111

```
110 Возвращает float2(f16tof32(PackedVelocity >> 16), f16tof32(PackedVelocity))
```

<a id="sym-921234"></a>

## EncodeNodeDesc

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 126 · function

```
uint EncodeNodeDesc(const FNodeDesc Desc)
```

AST · строки 126–129

```
128 Возвращает (Desc.Offset & 0x03FFFFFF) | ((Desc.Count & 0x3F) << 26)
```

<a id="sym-921235"></a>

## DecodeNodeDesc

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 131 · function

```
FNodeDesc DecodeNodeDesc(uint In)
```

AST · строки 131–137

```
133 Объявляет — FNodeDesc Out;
134 Записывает в Out.Offset значение In & 0x03FFFFFF
135 Записывает в Out.Count значение (In >> 26) & 0x3F
136 Возвращает Out
```

<a id="sym-921236"></a>

## PackHairVisDepthCoverage

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 142 · function

```
uint PackHairVisDepthCoverage(float InDepth,float InCoverage)
```

AST · строки 142–145

```
144 Возвращает (uint(InDepth * 0x00FFFFFF) << 8) | uint(0xFFu * saturate(InCoverage))
```

<a id="sym-921237"></a>

## PackHairVisDepthCoverage

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 147 · function

```
uint PackHairVisDepthCoverage(float InDepth,uint InCoverage8bits)
```

AST · строки 147–150

```
149 Возвращает (uint(InDepth * 0x00FFFFFF) << 8) | min(0xFFu, InCoverage8bits)
```

<a id="sym-921238"></a>

## PackHairVisControlPointMaterialId

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 152 · function

```
uint PackHairVisControlPointMaterialId(uint ControlPointId,uint MaterialId)
```

AST · строки 152–155

```
154 Возвращает (ControlPointId & 0x00FFFFFF) | ((MaterialId & 0xFF) << 24)
```

<a id="sym-921239"></a>

## UnpackHairVisControlPointId

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 157 · function

```
uint UnpackHairVisControlPointId(uint RawVis)
```

AST · строки 157–160

```
159 Возвращает RawVis & 0x00FFFFFF
```

<a id="sym-921240"></a>

## UnpackHairVisMaterialId

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 162 · function

```
uint UnpackHairVisMaterialId(uint RawVis)
```

AST · строки 162–165

```
164 Возвращает (RawVis >> 24) & 0xFF
```

<a id="sym-921241"></a>

## UnpackHairVisDepth

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 167 · function

```
float UnpackHairVisDepth(uint InPacked)
```

AST · строки 167–170

```
169 Возвращает float(InPacked >> 8) / float(0x00FFFFFF)
```

<a id="sym-921242"></a>

## UnpackHairVisCoverage

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 172 · function

```
float UnpackHairVisCoverage(uint InPacked)
```

AST · строки 172–175

```
174 Возвращает float(InPacked & 0xFF) / float(0xFF)
```

<a id="sym-921243"></a>

## UnpackHairVisCoverage8bits

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 177 · function

```
uint UnpackHairVisCoverage8bits(uint InPacked)
```

AST · строки 177–180

```
179 Возвращает InPacked & 0xFF
```

<a id="sym-921244"></a>

## GetInvalidHairControlPointId

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 182 · function

```
uint GetInvalidHairControlPointId()
```

AST · строки 182–185

```
184 Возвращает 0xFFFFFFFF
```

<a id="sym-921245"></a>

## PatchPackedHairVisCoverage

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 187 · function

```
void PatchPackedHairVisCoverage(inout FPackedHairVis Out,uint Coverage8bit)
```

AST · строки 187–190

```
189 Записывает в Out.Depth_Coverage8bit значение (Out.Depth_Coverage8bit & (0x00FFFFFFu << 8)) | (Coverage8bit & 0xFFu)
```

<a id="sym-921246"></a>

## PackHairVis

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 201 · function

```
FPackedHairVis PackHairVis(const FHairVis In)
```

AST · строки 201–207

```
203 Объявляет — FPackedHairVis Out;
204 Записывает в Out.Depth_Coverage8bit значение PackHairVisDepthCoverage(In.Depth, In.Coverage8bit)
205 Записывает в Out.ControlPointID_MaterialID значение PackHairVisControlPointMaterialId(In.ControlPointId, In.MaterialId)
206 Возвращает Out
```

<a id="sym-921247"></a>

## UnpackHairVis

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 209 · function

```
FHairVis UnpackHairVis(const FPackedHairVis In)
```

AST · строки 209–219

```
211 Объявляет — FHairVis Out;
212 Записывает в Out.Depth значение UnpackHairVisDepth(In.Depth_Coverage8bit)
213 Записывает в Out.Coverage8bit значение UnpackHairVisCoverage8bits(In.Depth_Coverage8bit)
214 Записывает в Out.Coverage значение float(Out.Coverage8bit) / float(0xFF)
215 Записывает в Out.ControlPointId значение UnpackHairVisControlPointId(In.ControlPointID_MaterialID)
216 Записывает в Out.MaterialId значение UnpackHairVisMaterialId(In.ControlPointID_MaterialID)
218 Возвращает Out
```

<a id="sym-921248"></a>

## PackHairSample

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 244 · function

```
FPackedHairSample PackHairSample(const FHairSample In)
```

AST · строки 244–273

```
246 Объявляет — FPackedHairSample Out;
251 Объявляет — const float3 T = saturate(EncodeTangent(In.Tangent));
252 Записывает в Out.Tangent_Coverage8bit значение PackRGBA8(float4(T,0)) | (min(uint(0xFF), In.Coverage8bit) << 24)
259 Записывает в Out.ControlPointID_MacroGroupID значение ((In.ControlPointId & 0x0FFFFFFF)) | ((In.MacroGroupId & 0xF) << 28)
263 Записывает в Out.Depth значение In.Depth
264 Записывает в Out.BaseColor_Roughness значение float4ToUint(float4(sqrt(In.BaseColor), In.Roughness))
265 Записывает в Out.Data значение (PackR8(In.Specular) )| (PackR8(In.Backlit) << 8)| ((In.Flags & 0xFF) << 16)| ((In.LightChannelMask & 0x7) << 24)
272 Возвращает Out
```

<a id="sym-921249"></a>

## UnpackHairSample

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 275 · function

```
FHairSample UnpackHairSample(const FPackedHairSample In)
```

AST · строки 275–296

```
277 Объявляет — FHairSample Out;
278 Записывает в Out.Depth значение In.Depth
280 Записывает в Out.Tangent значение DecodeTangent(UnpackRGBA8(In.Tangent_Coverage8bit).xyz)
281 Записывает в Out.Coverage8bit значение (In.Tangent_Coverage8bit >> 24) & 0xFF
283 Записывает в Out.ControlPointId значение In.ControlPointID_MacroGroupID & 0x0FFFFFFF
284 Записывает в Out.MacroGroupId значение (In.ControlPointID_MacroGroupID>>28) & 0xF
286 Объявляет — const float4 BaseColorAndRoughness = UintToFloat4(In.BaseColor_Roughness);
287 Записывает в Out.BaseColor значение BaseColorAndRoughness.xyz * BaseColorAndRoughness.xyz
288 Записывает в Out.Roughness значение BaseColorAndRoughness.w
289 Записывает в Out.Specular значение UnpackR8(In.Data & 0xFF)
290 Записывает в Out.Backlit значение UnpackR8((In.Data>>8) & 0xFF)
291 Записывает в Out.Flags значение (In.Data>>16) & 0xFF
292 Записывает в Out.LightChannelMask значение (In.Data>>24) & 0x7
295 Возвращает Out
```

<a id="sym-921250"></a>

## PatchPackedHairSampleCoverage

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 298 · function

```
void PatchPackedHairSampleCoverage(inout FPackedHairSample Out,uint Coverage8bit)
```

AST · строки 298–301

```
300 Записывает в Out.Tangent_Coverage8bit значение (Out.Tangent_Coverage8bit & 0x00FFFFFF) | (min(uint(0xFF), Coverage8bit) << 24)
```

<a id="sym-921251"></a>

## GetPackedHairSampleCoverage8bit

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 303 · function

```
uint GetPackedHairSampleCoverage8bit(in FPackedHairSample In)
```

AST · строки 303–306

```
305 Возвращает 0xFF & (In.Tangent_Coverage8bit>>24)
```

<a id="sym-921252"></a>

## GetHairSampleResolution

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 308 · function

```
uint2 GetHairSampleResolution(uint InNodeCount)
```

AST · строки 308–312

```
310 Объявляет — uint Resolution = ceil(sqrt(InNodeCount));
311 Возвращает uint2(Resolution, Resolution)
```

<a id="sym-921253"></a>

## GetHairSampleCoord

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 314 · function

```
uint2 GetHairSampleCoord(uint InLinearCoord,uint2 InResolution)
```

Возвращает результат uint2 с аргументами InLinearCoord % InResolution.x, InLinearCoord / InResolution.x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–317

```
316 Возвращает uint2(InLinearCoord % InResolution.x, InLinearCoord / InResolution.x)
```

<a id="sym-921254"></a>

## NeedFastResolve

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 324 · function

```
bool NeedFastResolve(float2 InEncodedVelocity,float2 InVelocity,float InVelocityThreshold)
```

AST · строки 324–328

```
326 Объявляет — const float VelocityMagnitude = sqrt(dot(InVelocity, InVelocity));
327 Возвращает InEncodedVelocity.x > 0 && VelocityMagnitude > InVelocityThreshold
```

<a id="sym-921255"></a>

## NeedFastResolve

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 330 · function

```
bool NeedFastResolve(float2 InEncodedVelocity,float InVelocityThreshold)
```

AST · строки 330–335

```
332 Объявляет — const float2 Velocity = DecodeVelocityFromTexture(float4(InEncodedVelocity, 0.0, 0.0)).xy;
333 Объявляет — const float VelocityMagnitude = sqrt(dot(Velocity, Velocity));
334 Возвращает InEncodedVelocity.x > 0 && VelocityMagnitude > InVelocityThreshold
```

<a id="sym-921256"></a>

## GetHairRenderInfo

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 353 · function

```
FHairRenderInfo GetHairRenderInfo(float4 ViewHairRenderInfo,uint ViewHairRenderInfoBits,bool bUseScableRasterization=false)
```

AST · строки 353–365

```
355 Объявляет — FHairRenderInfo Info;
356 Записывает в Info.RadiusAtDepth1Primary значение bUseScableRasterization ? ViewHairRenderInfo.y : ViewHairRenderInfo.x
357 Записывает в Info.RadiusAtDepth1Velocity значение ViewHairRenderInfo.z
358 Записывает в Info.VelocityMagnitudeScale значение ViewHairRenderInfo.w
360 Объявляет — const uint BitField = ViewHairRenderInfoBits;
361 Записывает в Info.bIsOrthoView значение (BitField & 0x1) != 0
362 Записывает в Info.bIsGPUDriven значение (BitField & 0x2) != 0
364 Возвращает Info
```

<a id="sym-921257"></a>

## TransmittanceToCoverage

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 378 · function

```
float TransmittanceToCoverage(float InTransmittance,float InCoverageThreashold)
```

AST · строки 378–381

```
380 Возвращает saturate(min(1 - InTransmittance, 1) / InCoverageThreashold)
```

<a id="sym-921258"></a>

## PackHairVisPPLL

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 386 · function

```
FPackedHairVisPPLL PackHairVisPPLL(float Depth,float Coverage,uint ControlPointId,uint MaterialId,uint NextNodeIndex)
```

AST · строки 386–405

```
393 Объявляет — FHairVis S;
394 Записывает в S.Depth значение Depth
395 Записывает в S.Coverage8bit значение To8bitCoverage(Coverage)
396 Записывает в S.ControlPointId значение ControlPointId
397 Записывает в S.MaterialId значение MaterialId
398 Объявляет — const FPackedHairVis PackedS = PackHairVis(S);
400 Объявляет — FPackedHairVisPPLL Out;
401 Записывает в Out.Depth_Coverage8bit значение PackedS.Depth_Coverage8bit
402 Записывает в Out.ControlPointID_MaterialID значение PackedS.ControlPointID_MaterialID
403 Записывает в Out.NextNodeIndex значение NextNodeIndex
404 Возвращает Out
```

<a id="sym-921259"></a>

## UnpackHairVisPPLL

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 407 · function

```
FHairVis UnpackHairVisPPLL(FPackedHairVisPPLL In)
```

AST · строки 407–413

```
409 Объявляет — FPackedHairVis Temp;
410 Записывает в Temp.Depth_Coverage8bit значение In.Depth_Coverage8bit
411 Записывает в Temp.ControlPointID_MaterialID значение In.ControlPointID_MaterialID
412 Возвращает UnpackHairVis(Temp)
```

<a id="sym-921260"></a>

## ConvertToPackedHairVis

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 415 · function

```
FPackedHairVis ConvertToPackedHairVis(FPackedHairVisPPLL In)
```

AST · строки 415–421

```
417 Объявляет — FPackedHairVis Out;
418 Записывает в Out.Depth_Coverage8bit значение In.Depth_Coverage8bit
419 Записывает в Out.ControlPointID_MaterialID значение In.ControlPointID_MaterialID
420 Возвращает Out
```

<a id="sym-921261"></a>

## PackCoverageAndHairCount

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 426 · function

```
uint PackCoverageAndHairCount(float InCoverage)
```

AST · строки 426–432

```
431 Возвращает uint(saturate(InCoverage) * 1000.f)
```

<a id="sym-921262"></a>

## UnpackCoverageAndHairCount

Shaders/Private/HairStrands/HairStrandsVisibilityCommon.ush, строка 434 · function

```
float UnpackCoverageAndHairCount(uint InPacked)
```

AST · строки 434–437

```
436 Возвращает float(InPacked) / 1000.f
```

<a id="sym-921263"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityCompaction.usf, строка 147 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921264"></a>

## InterlockedAdd

Shaders/Private/HairStrands/HairStrandsVisibilityCompaction.usf, строка 151 · prototype

```
InterlockedAdd(AllocationNodeCount,PixelRenderNodecount,PixelDataSubOffsetInStorage)
```

Вхождение вызова · строки 151–151

```
151 В теле другой функции вызывается InterlockedAdd(AllocationNodeCount, PixelRenderNodecount, PixelDataSubOffsetInStorage). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921265"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityCompaction.usf, строка 152 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921266"></a>

## InterlockedAdd

Shaders/Private/HairStrands/HairStrandsVisibilityCompaction.usf, строка 156 · prototype

```
InterlockedAdd(OutCompactNodeCounter[0],AllocationNodeCount,AllocationNodeOffset)
```

Вхождение вызова · строки 156–156

```
156 В теле другой функции вызывается InterlockedAdd(OutCompactNodeCounter[0], AllocationNodeCount, AllocationNodeOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921267"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityCompaction.usf, строка 158 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921268"></a>

## PatchPackedHairVisCoverage

Shaders/Private/HairStrands/HairStrandsVisibilityCompaction.usf, строка 196 · prototype

```
PatchPackedHairVisCoverage(PackedHairVis,PatchedCoverage8bit)
```

Вхождение вызова · строки 196–196

```
196 В теле другой функции вызывается PatchPackedHairVisCoverage(PackedHairVis, PatchedCoverage8bit). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921269"></a>

## ComputeUniqueSamplesWithoutDepthTest

Shaders/Private/HairStrands/HairStrandsVisibilityCompaction.usf, строка 230 · function

```
void ComputeUniqueSamplesWithoutDepthTest(inout uint4 OutSamples[PERMUTATION_MSAACOUNT],inout FSampleSetDesc OutSet,const uint2 PixelCoord,const float OpaqueDepth,Texture2DMS<uint,PERMUTATION_MSAACOUNT> InMSAA_IDTexture,Texture2DMS<float,PERMUTATION_MSAACOUNT> InMSAA_DepthTexture)
```

AST · строки 230–322

```
238 Записывает в OutSet.UniqueSampleCount значение 0
239 Записывает в OutSet.ValidSampleCount значение 0
240 Записывает в OutSet.HairSampleCount значение PERMUTATION_MSAACOUNT
242 Цикл — for (uint SampleIt = 0; SampleIt < OutSet.HairSampleCount; ++SampleIt)
247   Объявляет — const uint HairControlPointId = InMSAA_IDTexture.Load(PixelCoord, SampleIt);
248   Объявляет — const bool bIsValid = HairControlPointId != GetInvalidHairControlPointId();
249   Если (!bIsValid)
250     Переходит к следующей итерации — continue;
252   Объявляет — const float SampleDepth = InMSAA_DepthTexture.Load(PixelCoord, SampleIt);
253   Если (OpaqueDepth > SampleDepth)
254     Переходит к следующей итерации — continue;
256   Операция — ++OutSet.ValidSampleCount
257   Ветка препроцессора — #if MERGE_SAMPLE
258     Объявляет — const float SceneDepth = ConvertFromDeviceZ(SampleDepth);
260   Объявляет — bool bAlreadyExist = false;
261   Цикл — for (uint UniqueIt = 0; UniqueIt < OutSet.UniqueSampleCount; ++UniqueIt)
264     Ветка препроцессора — #if MERGE_SAMPLE
265       Объявляет — const float UniqueDepth = asfloat(OutSamples[UniqueIt].w);
266       Объявляет — const float UniqueSceneDepth = ConvertFromDeviceZ(UniqueDepth);
267       Объявляет — const bool bIsSimilar = HairControlPointId == OutSamples[UniqueIt].x || abs(UniqueSceneDepth - SceneDepth) < DepthTheshold;
270       Ветка препроцессора — #else
271         Объявляет — const bool bIsSimilar = HairControlPointId == OutSamples[UniqueIt].x;
273     Если (bIsSimilar)
275       Обновляет OutSamples[UniqueIt].y операцией += с 1
278       Объявляет — const uint IntDepth = asuint(SampleDepth);
279       Если (IntDepth > OutSamples[UniqueIt].w)
281         Ветка препроцессора — #if MERGE_SAMPLE
282           Записывает в OutSamples[UniqueIt].x значение HairControlPointId
284         Записывает в OutSamples[UniqueIt].z значение SampleIt
285         Записывает в OutSamples[UniqueIt].w значение asuint(SampleDepth)
288       Записывает в bAlreadyExist значение true
289       Выходит из ближайшего цикла или switch — break;
293   Если (!bAlreadyExist)
295     Записывает в OutSamples[OutSet.UniqueSampleCount].x значение HairControlPointId
296     Записывает в OutSamples[OutSet.UniqueSampleCount].y значение 1
297     Записывает в OutSamples[OutSet.UniqueSampleCount].z значение SampleIt
298     Записывает в OutSamples[OutSet.UniqueSampleCount].w значение asuint(SampleDepth)
299     Операция — ++OutSet.UniqueSampleCount
305 Если (bSortSampleByDepth > 0)
307   Цикл — for (uint i = 0; i < OutSet.UniqueSampleCount; ++i)
309     Объявляет — const uint DepthI = OutSamples[i].w;
310     Цикл — for (uint j = i+1; j < OutSet.UniqueSampleCount; ++j)
312       Объявляет — const uint DepthJ = OutSamples[j].w;
313       Если (DepthJ > DepthI)
315         Объявляет — uint4 Temp = OutSamples[i];
316         Записывает в OutSamples[i] значение OutSamples[j]
317         Записывает в OutSamples[j] значение Temp
```

<a id="sym-921270"></a>

## ComputeUniqueSamplesWithoutDepthTest

Shaders/Private/HairStrands/HairStrandsVisibilityCompaction.usf, строка 328 · function

```
void ComputeUniqueSamplesWithoutDepthTest(inout uint4 OutSamples[PERMUTATION_MSAACOUNT],inout FSampleSetDesc OutSet,const uint2 PixelCoord,const float OpaqueDepth,Texture2D<uint> InMSAA_IDTexture,Texture2D<float> InMSAA_DepthTexture)
```

AST · строки 328–355

```
336 Записывает в OutSet.UniqueSampleCount значение 0
337 Записывает в OutSet.ValidSampleCount значение 0
338 Записывает в OutSet.HairSampleCount значение PERMUTATION_MSAACOUNT
340 Объявляет — const uint HairControlPointId = InMSAA_IDTexture.Load(uint3(PixelCoord, 0));
341 Объявляет — const bool bIsValid = HairControlPointId != GetInvalidHairControlPointId();
342 Если (!bIsValid)
343   Завершает вызов без значения
345 Объявляет — const float SampleDepth = InMSAA_DepthTexture.Load(uint3(PixelCoord, 0));
346 Если (OpaqueDepth > SampleDepth)
347   Завершает вызов без значения
349 Операция — ++OutSet.ValidSampleCount
350 Записывает в OutSamples[0].x значение HairControlPointId
351 Записывает в OutSamples[0].y значение 1
352 Записывает в OutSamples[0].z значение 0
353 Записывает в OutSamples[0].w значение asuint(SampleDepth)
354 Операция — ++OutSet.UniqueSampleCount
```

<a id="sym-921271"></a>

## GetIDTexture

Shaders/Private/HairStrands/HairStrandsVisibilityCompaction.usf, строка 360 · function

```
uint2 GetIDTexture(uint2 PixelCoord,uint SampleIt)
```

AST · строки 360–360

```
360 Возвращает MSAA_IDTexture.Load(uint3(PixelCoord, 0))
```

<a id="sym-921272"></a>

## GetDepthTexture

Shaders/Private/HairStrands/HairStrandsVisibilityCompaction.usf, строка 361 · function

```
float GetDepthTexture(uint2 PixelCoord,uint SampleIt)
```

AST · строки 361–361

```
361 Возвращает MSAA_DepthTexture.Load(uint3(PixelCoord, 0))
```

<a id="sym-921273"></a>

## ComputeUniqueSamplesWithoutDepthTest

Shaders/Private/HairStrands/HairStrandsVisibilityCompaction.usf, строка 404 · prototype

```
ComputeUniqueSamplesWithoutDepthTest(Samples,SampleDesc,PixelCoord,OpaqueDepth,MSAA_IDTexture,MSAA_DepthTexture)
```

Вхождение вызова · строки 404–410

```
404 В теле другой функции вызывается ComputeUniqueSamplesWithoutDepthTest( Samples, SampleDesc, PixelCoord, OpaqueDepth, MSAA_IDTexture, MSAA_DepthTexture). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921274"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityCompaction.usf, строка 420 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921275"></a>

## InterlockedAdd

Shaders/Private/HairStrands/HairStrandsVisibilityCompaction.usf, строка 423 · prototype

```
InterlockedAdd(OutCompactNodeCounter[0],AllocationNodeCount,AllocationNodeOffset)
```

Вхождение вызова · строки 423–423

```
423 В теле другой функции вызывается InterlockedAdd(OutCompactNodeCounter[0], AllocationNodeCount, AllocationNodeOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921276"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityCompaction.usf, строка 425 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921277"></a>

## ComputeUniqueSamples

Shaders/Private/HairStrands/HairStrandsVisibilityCompactionComputeRaster.usf, строка 80 · function

```
void ComputeUniqueSamples(const uint2 PixelCoord,out uint4 OutSamples[PERMUTATION_MULTI_SAMPLE_COUNT],out FSampleSetDesc OutSet)
```

AST · строки 80–166

```
82 Записывает в OutSet.UniqueSampleCount значение 0
83 Записывает в OutSet.ValidSampleCount значение 0
84 Записывает в OutSet.HairSampleCount значение PERMUTATION_MULTI_SAMPLE_COUNT
86 Цикл — for (uint SampleIt = 0; SampleIt < OutSet.HairSampleCount; ++SampleIt)
91   Объявляет — const uint HairControlPointId = PrimMatTexture.Load(uint4(PixelCoord, SampleIt, 0));
92   Объявляет — const bool bIsValid = HairControlPointId != GetInvalidHairControlPointId();
93   Если (!bIsValid)
95     Переходит к следующей итерации — continue;
98   Объявляет — const float SampleDepth = UnpackHairVisDepth(DepthCovTexture.Load(uint4(PixelCoord, SampleIt, 0)));
100   Операция — ++OutSet.ValidSampleCount
101   Ветка препроцессора — #if MERGE_SAMPLE
102     Объявляет — const float SceneDepth = ConvertFromDeviceZ(SampleDepth);
104   Объявляет — bool bAlreadyExist = false;
105   Цикл — for (uint UniqueIt = 0; UniqueIt < OutSet.UniqueSampleCount; ++UniqueIt)
108     Ветка препроцессора — #if MERGE_SAMPLE
109       Объявляет — const float UniqueDepth = asfloat(OutSamples[UniqueIt].w);
110       Объявляет — const float UniqueSceneDepth = ConvertFromDeviceZ(UniqueDepth);
111       Объявляет — const bool bIsSimilar = HairControlPointId == OutSamples[UniqueIt].x || abs(UniqueSceneDepth - SceneDepth) < DepthTheshold;
114       Ветка препроцессора — #else
115         Объявляет — const bool bIsSimilar = HairControlPointId == OutSamples[UniqueIt].x;
117     Если (bIsSimilar)
119       Обновляет OutSamples[UniqueIt].y операцией += с 1
122       Объявляет — const uint IntDepth = asuint(SampleDepth);
123       Если (IntDepth > OutSamples[UniqueIt].w)
125         Ветка препроцессора — #if MERGE_SAMPLE
126           Записывает в OutSamples[UniqueIt].x значение HairControlPointId
128         Записывает в OutSamples[UniqueIt].z значение SampleIt
129         Записывает в OutSamples[UniqueIt].w значение asuint(SampleDepth)
132       Записывает в bAlreadyExist значение true
133       Выходит из ближайшего цикла или switch — break;
137   Если (!bAlreadyExist)
139     Записывает в OutSamples[OutSet.UniqueSampleCount].x значение HairControlPointId
140     Записывает в OutSamples[OutSet.UniqueSampleCount].y значение 1
141     Записывает в OutSamples[OutSet.UniqueSampleCount].z значение SampleIt
142     Записывает в OutSamples[OutSet.UniqueSampleCount].w значение asuint(SampleDepth)
143     Операция — ++OutSet.UniqueSampleCount
149 Если (bSortSampleByDepth > 0)
151   Цикл — for (uint i = 0; i < OutSet.UniqueSampleCount; ++i)
153     Объявляет — const uint DepthI = OutSamples[i].w;
154     Цикл — for (uint j = i + 1; j < OutSet.UniqueSampleCount; ++j)
156       Объявляет — const uint DepthJ = OutSamples[j].w;
157       Если (DepthJ > DepthI)
159         Объявляет — uint4 Temp = OutSamples[i];
160         Записывает в OutSamples[i] значение OutSamples[j]
161         Записывает в OutSamples[j] значение Temp
```

<a id="sym-921278"></a>

## ComputeUniqueSamples

Shaders/Private/HairStrands/HairStrandsVisibilityCompactionComputeRaster.usf, строка 194 · prototype

```
ComputeUniqueSamples(PixelCoord,Samples,SampleDesc)
```

Вхождение вызова · строки 194–194

```
194 В теле другой функции вызывается ComputeUniqueSamples(PixelCoord, Samples, SampleDesc). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921279"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityCompactionComputeRaster.usf, строка 204 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921280"></a>

## InterlockedAdd

Shaders/Private/HairStrands/HairStrandsVisibilityCompactionComputeRaster.usf, строка 207 · prototype

```
InterlockedAdd(OutCompactNodeCounter[0],AllocationNodeCount,AllocationNodeOffset)
```

Вхождение вызова · строки 207–207

```
207 В теле другой функции вызывается InterlockedAdd(OutCompactNodeCounter[0], AllocationNodeCount, AllocationNodeOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921281"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityCompactionComputeRaster.usf, строка 209 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921282"></a>

## PatchPackedHairSampleCoverage

Shaders/Private/HairStrands/HairStrandsVisibilityComputeSampleCoverage.usf, строка 52 · prototype

```
PatchPackedHairSampleCoverage(PackedNodeData,PatchedCoverage8bit)
```

Вхождение вызова · строки 52–52

```
52 В теле другой функции вызывается PatchPackedHairSampleCoverage(PackedNodeData, PatchedCoverage8bit). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921283"></a>

## ExtractSampleData

Shaders/Private/HairStrands/HairStrandsVisibilityDepthPS.usf, строка 33 · function

```
FHairSampleData ExtractSampleData(uint3 PixelCoord)
```

AST с фрагментами · строки 33–49

```
35 Объявляет — FHairSampleData Out = (FHairSampleData)0;
37 Объявляет — const FNodeDesc NodeDesc = DecodeNodeDesc(HairSampleOffset.Load(PixelCoord));
38 Объявляет — LOOP for (uint SampleIt = 0;
39 Операция — SampleIt < NodeDesc.Count
39 Фрагмент с неоднозначным синтаксисом — SampleIt++)
41 Объявляет — const uint SampleIndex = NodeDesc.Offset + SampleIt;
42 Объявляет — const FHairSample Sample = UnpackHairSample(HairSampleData[SampleIndex]);
43 Записывает в Out.DeviceZ значение max(Out.DeviceZ, Sample.Depth)
44 Обновляет Out.LightChannelMask операцией |= с Sample.LightChannelMask
45 Записывает в Out.bCastContactShadow значение Out.bCastContactShadow || HasHairFlags(Sample.Flags, HAIR_FLAGS_CAST_CONTACT_SHADOW)
46 Записывает в Out.bScatterSceneLight значение Out.bScatterSceneLight || HasHairFlags(Sample.Flags, HAIR_FLAGS_SCATTER_SCENE_LIGHT)
48 Возвращает Out
```

<a id="sym-921284"></a>

## SetMaterialMode

Shaders/Private/HairStrands/HairStrandsVisibilityDepthPS.usf, строка 91 · prototype

```
DummyHeader. SetMaterialMode(HEADER_MATERIALMODE_HAIR)
```

Комментарий исходника

```
Set the material mode to hair for GBuffer/Material inspection
```

<a id="sym-921285"></a>

## MainPS

Shaders/Private/HairStrands/HairStrandsVisibilityDepthPS.usf, строка 124 · function

```
void MainPS(in FScreenVertexOutput Input)
```

AST · строки 124–129

```
127 Объявляет — const uint3 PixelCoord = uint3(Input.Position.xy, 0);
128 Записывает в OutLightChannelMaskTexture[PixelCoord.xy] значение ExtractSampleData(PixelCoord).LightChannelMask
```

<a id="sym-921286"></a>

## CalcMaterialParameters

Shaders/Private/HairStrands/HairStrandsVisibilityPS.usf, строка 68 · prototype

```
CalcMaterialParameters(MaterialParameters,PixelMaterialInputs,SvPosition,bIsFrontFace)
```

Вхождение вызова · строки 68–68

```
68 В теле другой функции вызывается CalcMaterialParameters(MaterialParameters, PixelMaterialInputs, SvPosition, bIsFrontFace). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921287"></a>

## clip

Shaders/Private/HairStrands/HairStrandsVisibilityPS.usf, строка 69 · prototype

```
clip(GetMaterialMask (PixelMaterialInputs))
```

Вхождение вызова · строки 69–69

```
69 В теле другой функции вызывается clip(GetMaterialMask(PixelMaterialInputs)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921288"></a>

## ShouldSoftwareRasterize

Shaders/Private/HairStrands/HairStrandsVisibilityRasterClassification.usf, строка 20 · function

```
bool ShouldSoftwareRasterize(float3 PositionOffset,uint PrimID,out bool bSegValid)
```

AST · строки 20–52

```
22 Объявляет — FHairControlPoint CP0 = ReadHairControlPoint( HairStrandsVF_PositionBuffer, PrimID, PositionOffset, HairStrandsVF_Radius, HairStrandsVF_RootScale, HairStrandsVF_TipScale);
30 Записывает в bSegValid значение CP0.Type != HAIR_CONTROLPOINT_END
32 Если (!bSegValid)
34   Возвращает false
37 Объявляет — FHairControlPoint CP1 = ReadHairControlPoint( HairStrandsVF_PositionBuffer, PrimID + 1, PositionOffset, HairStrandsVF_Radius, HairStrandsVF_RootScale, HairStrandsVF_TipScale);
46 Объявляет — const float3 CP0WP = mul(float4(CP0.Position, 1.0f), HairStrandsVF_LocalToWorldPrimitiveTransform).xyz;
47 Объявляет — const float3 CP1WP = mul(float4(CP1.Position, 1.0f), HairStrandsVF_LocalToWorldPrimitiveTransform).xyz;
48 Объявляет — float4 SP0 = mul(float4(CP0WP, 1.0f), DFHackToFloat(PrimaryView.WorldToClip));
49 Объявляет — float4 SP1 = mul(float4(CP1WP, 1.0f), DFHackToFloat(PrimaryView.WorldToClip));
51 Возвращает (PrimID & 1) == 0
```

<a id="sym-921289"></a>

## PackVisTileCoord

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 57 · function

```
uint PackVisTileCoord(uint2 Coord)
```

AST · строки 57–60

```
59 Возвращает uint(((Coord.x & 0xff) << 0) | (((Coord.y) & 0xff) << 8))
```

<a id="sym-921290"></a>

## UnpackVisTileCoord

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 62 · function

```
uint2 UnpackVisTileCoord(uint Packed)
```

AST · строки 62–65

```
64 Возвращает uint2(((Packed >> 0) & 0xff), ((Packed >> 8) & 0xff))
```

<a id="sym-921291"></a>

## NDCToPixelCoord

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 78 · function

```
float3 NDCToPixelCoord(float4 InDC)
```

AST · строки 78–83

```
80 Объявляет — const float3 NDC = InDC.xyz / InDC.w;
81 Объявляет — float2 UV = NDC.xy * ResolvedView.ScreenPositionScaleBias.xy + ResolvedView.ScreenPositionScaleBias.wz;
82 Возвращает float3(UV * OutputResolution, NDC.z)
```

<a id="sym-921292"></a>

## CalcHomogenousPos

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 85 · function

```
void CalcHomogenousPos(in uint InPointIndex,in float3 PBO,out float4 HP,out uint Type)
```

AST · строки 85–98

```
87 Объявляет — const FHairControlPoint CP = ReadHairControlPoint( HairStrandsVF_PositionBuffer, InPointIndex, PBO, HairStrandsVF_Radius, HairStrandsVF_RootScale, HairStrandsVF_TipScale);
95 Объявляет — const float3 WP = mul(float4(CP.Position, 1.0f), HairStrandsVF_LocalToWorldPrimitiveTransform).xyz;
96 Записывает в HP значение mul(float4(WP, 1.0f), DFHackToFloat(PrimaryView.WorldToClip))
97 Записывает в Type значение CP.Type
```

<a id="sym-921293"></a>

## CalcHomogenousPosAndRad

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 100 · function

```
void CalcHomogenousPosAndRad(in uint InPointIndex,in float3 PBO,out float4 HP,out float Rad,out uint Type)
```

AST · строки 100–114

```
102 Объявляет — const FHairControlPoint CP = ReadHairControlPoint( HairStrandsVF_PositionBuffer, InPointIndex, PBO, HairStrandsVF_Radius, HairStrandsVF_RootScale, HairStrandsVF_TipScale);
110 Объявляет — const float3 WP = mul(float4(CP.Position, 1.0f), HairStrandsVF_LocalToWorldPrimitiveTransform).xyz;
111 Записывает в HP значение mul(float4(WP, 1.0f), DFHackToFloat(PrimaryView.WorldToClip))
112 Записывает в Rad значение CP.WorldRadius * 2000.0
113 Записывает в Type значение CP.Type
```

<a id="sym-921294"></a>

## ComputeLerpAlpha

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 116 · function

```
float ComputeLerpAlpha(int2 Coord,float2 P0,float2 P1,float SegmentLenSqRcp)
```

AST · строки 116–126

```
123 Объявляет — const float2 P = Coord + 0.5f;
124 Объявляет — const float Alpha = saturate(dot(P - P0, P1 - P0) * SegmentLenSqRcp);
125 Возвращает Alpha
```

<a id="sym-921295"></a>

## ComputePerspectiveCorrectRadius

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 128 · function

```
float ComputePerspectiveCorrectRadius(float Rad0,float Rad1,float Alpha,float RcpW0,float RcpW1)
```

AST · строки 128–138

```
133 Объявляет — const float LerpedRcpW = lerp(RcpW0, RcpW1, Alpha);
134 Объявляет — const float PerspectiveAlpha = (Alpha * RcpW1) / LerpedRcpW;
136 Объявляет — const float Rad = lerp(Rad0, Rad1, PerspectiveAlpha) * LerpedRcpW;
137 Возвращает Rad
```

<a id="sym-921296"></a>

## BlinnLineClipping

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 141 · function

```
bool BlinnLineClipping(inout float4 P0,inout float4 P1)
```

AST с фрагментами · строки 141–185

```
143 Объявляет — float2 T = float2(0.0f, 1.0f);
144 Объявляет — bool bIsRemoved = P0.w < 0.0f && P1.w < 0.0f;
146 Объявляет — bool bSign = false;
148 Объявляет — UNROLL for (uint PlaneIdx = 0;
149 Операция — PlaneIdx < 6
149 Фрагмент с неоднозначным синтаксисом — ++PlaneIdx)
152 Записывает в bSign значение !bSign
153 Объявляет — const uint CompIdx = PlaneIdx / 2;
154 Объявляет — const float Sign = bSign ? 1.0f : -1.0f;
155 Объявляет — const float WFactor = PlaneIdx != 4 ? 1.0f : 0.0f;
156 Объявляет — const float2 BC = WFactor * float2(P0.w, P1.w) + Sign * float2(P0[CompIdx], P1[CompIdx]);
158 Объявляет — float Num = BC.x;
159 Объявляет — float Denom = BC.x - BC.y;
160 Записывает в bIsRemoved значение bIsRemoved || (BC.x < 0.0f && BC.y < 0.0f)
161 Объявляет — float Alpha = Num / Denom;
166 Если (Denom < 0.0f)
168   Записывает в T.x значение max(T.x, Alpha)
170 Иначе
172   Записывает в T.y значение min(T.y, Alpha)
176 Если (!bIsRemoved)
178   Объявляет — const float4 P0Clipped = lerp(P0, P1, T.x);
179   Объявляет — const float4 P1Clipped = lerp(P0, P1, T.y);
180   Записывает в P0 значение P0Clipped
181   Записывает в P1 значение P1Clipped
184 Возвращает !bIsRemoved
```

<a id="sym-921297"></a>

## ClipRaySegment

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 187 · function

```
bool ClipRaySegment(float2 AABBMin,float2 AABBMax,float4 P0,float4 P1,out float2 T,out bool2 bClipped)
```

AST · строки 187–225

```
189 Записывает в bClipped значение false
190 Записывает в T значение float2(0.0f, 1.0f)
191 Объявляет — const bool bP0Outside = any(P0.xy < AABBMin) || any(P0.xy > AABBMax);
192 Объявляет — const bool bP1Outside = any(P1.xy < AABBMin) || any(P1.xy > AABBMax);
193 Если (!bP0Outside && !bP1Outside)
195   Возвращает true
198 Объявляет — const float2 Origin = P0.xy;
199 Объявляет — const float2 Dir = P1.xy - P0.xy;
200 Объявляет — const float2 RcpDir = 1.0f / Dir;
202 Объявляет — const float2 T0 = (AABBMin - Origin) * RcpDir;
203 Объявляет — const float2 T1 = (AABBMax - Origin) * RcpDir;
205 Записывает в T.x значение max(min(T0.x, T1.x), min(T0.y, T1.y))
206 Записывает в T.y значение min(max(T0.x, T1.x), max(T0.y, T1.y))
209 Если (T.y < 0.0f || T.x > T.y)
211   Записывает в bClipped значение true
212   Возвращает false
215 Если (bP0Outside && T.x > 0.0f && T.x < 1.0f)
217   Записывает в bClipped.x значение true
219 Если (bP1Outside && T.y > 0.0f && T.y < 1.0f)
221   Записывает в bClipped.y значение true
224 Возвращает true
```

<a id="sym-921298"></a>

## ClipRaySegment

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 227 · function

```
bool ClipRaySegment(float2 AABBMin,float2 AABBMax,inout float4 P0,inout float4 P1,inout float Rad0,inout float Rad1,out bool2 bClipped)
```

AST · строки 227–260

```
229 Объявляет — float2 T;
230 Объявляет — bool bIsValid = ClipRaySegment(AABBMin, AABBMax, P0, P1, T, bClipped);
232 Если (bIsValid)
234   Объявляет — const bool bP0Outside = any(P0.xy < AABBMin) || any(P0.xy > AABBMax);
235   Объявляет — const bool bP1Outside = any(P1.xy < AABBMin) || any(P1.xy > AABBMax);
237   Объявляет — float4 P0New = P0;
238   Объявляет — float4 P1New = P1;
239   Объявляет — float Rad0New = Rad0;
240   Объявляет — float Rad1New = Rad1;
241   Если (bP0Outside && T.x > 0.0f && T.x < 1.0f)
243     Записывает в P0New значение lerp(P0, P1, T.x)
244     Записывает в Rad0New значение lerp(Rad0, Rad1, T.x)
245     Записывает в bClipped.x значение true
247   Если (bP1Outside && T.y > 0.0f && T.y < 1.0f)
249     Записывает в P1New значение lerp(P0, P1, T.y)
250     Записывает в Rad1New значение lerp(Rad0, Rad1, T.y)
251     Записывает в bClipped.y значение true
253   Записывает в P0 значение P0New
254   Записывает в P1 значение P1New
255   Записывает в Rad0 значение Rad0New
256   Записывает в Rad1 значение Rad1New
259 Возвращает bIsValid
```

<a id="sym-921299"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 282 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921300"></a>

## WaveInterlockedMin

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 300 · prototype

```
WaveInterlockedMin(group_FurthestDepth,PackedDepth)
```

[Одноимённые определения макроса](macros.md#macro-2042)

Комментарий исходника

```
Compute furthest depth inside this tile
```

<a id="sym-921301"></a>

## InterlockedMax

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 305 · prototype

```
InterlockedMax(OutDepthCovTexture[uint3 (Coord,SampleIdx)],PackedDepth)
```

Вхождение вызова · строки 305–305

```
305 В теле другой функции вызывается InterlockedMax(OutDepthCovTexture[uint3(Coord, SampleIdx)], PackedDepth). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921302"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 310 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921303"></a>

## DDACreateContext

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 347 · function

```
FDDAContext DDACreateContext(float2 RayStart,float2 RayDir)
```

AST · строки 347–358

```
349 Объявляет — const float2 RayDirRcp = 1.0f / RayDir;
351 Объявляет — FDDAContext Context;
352 Записывает в Context.Coord значение floor(RayStart)
353 Записывает в Context.DeltaDist значение abs(RayDirRcp)
354 Записывает в Context.Step значение sign(RayDir)
355 Записывает в Context.SideDist значение (Context.Coord - RayStart + max(Context.Step, 0.0f)) * RayDirRcp
357 Возвращает Context
```

<a id="sym-921304"></a>

## DDAAdvance

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 360 · function

```
void DDAAdvance(inout FDDAContext Context)
```

AST · строки 360–372

```
362 Если (Context.SideDist.x < Context.SideDist.y)
364   Обновляет Context.SideDist.x операцией += с Context.DeltaDist.x
365   Обновляет Context.Coord.x операцией += с Context.Step.x
367 Иначе
369   Обновляет Context.SideDist.y операцией += с Context.DeltaDist.y
370   Обновляет Context.Coord.y операцией += с Context.Step.y
```

<a id="sym-921305"></a>

## LoadOutVisTileData

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 374 · function

```
uint LoadOutVisTileData(uint index,uint offset)
```

AST · строки 374–377

```
376 Возвращает OutVisTileData.Load((((index)) * VT_SIZE * 4) + ((offset) * 4))
```

<a id="sym-921306"></a>

## StoreOutVisTileData

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 379 · function

```
void StoreOutVisTileData(uint index,uint offset,uint value)
```

AST · строки 379–382

```
381 Вызывает OutVisTileData.Store((((index)) * VT_SIZE * 4) + ((offset) * 4), (value))
```

<a id="sym-921307"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 415 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921308"></a>

## CalcHomogenousPos

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 474 · prototype

```
CalcHomogenousPos(PrimID,InstancePositionOffset,H0,Type)
```

Вхождение вызова · строки 474–474

```
474 В теле другой функции вызывается CalcHomogenousPos(PrimID, InstancePositionOffset, H0, Type). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921309"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 509 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921310"></a>

## DDAAdvance

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 544 · prototype

```
DDAAdvance(DDAContext)
```

Вхождение вызова · строки 544–544

```
544 В теле другой функции вызывается DDAAdvance(DDAContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921311"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 548 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921312"></a>

## StoreOutVisTileData

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 563 · prototype

```
StoreOutVisTileData(NewTile,VT_Coord,PackedTileCoord)
```

Вхождение вызова · строки 563–563

```
563 В теле другой функции вызывается StoreOutVisTileData(NewTile, VT_Coord, PackedTileCoord). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921313"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 577 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921314"></a>

## DDAAdvance

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 621 · prototype

```
DDAAdvance(DDAContext)
```

Вхождение вызова · строки 621–621

```
621 В теле другой функции вызывается DDAAdvance(DDAContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921315"></a>

## LoadVisTileData

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 639 · function

```
uint LoadVisTileData(uint index,uint offset)
```

AST · строки 639–642

```
641 Возвращает VisTileData.Load((((index)) * VT_SIZE * 4) + ((offset) * 4))
```

<a id="sym-921316"></a>

## StoreCompactedVisTileData

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 644 · function

```
void StoreCompactedVisTileData(uint index,uint offset,uint value)
```

AST · строки 644–647

```
646 Вызывает OutCompactedVisTileData.Store((((index)) * VT_SIZE * 4) + ((offset) * 4), (value))
```

<a id="sym-921317"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 665 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921318"></a>

## WaveInterlockedMax

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 685 · prototype

```
WaveInterlockedMax(group_MaxLDSTileIdx,TileIdx)
```

[Одноимённые определения макроса](macros.md#macro-2041)

<a id="sym-921319"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 691 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921320"></a>

## WaveInterlockedAdd

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 695 · prototype

```
WaveInterlockedAdd(group_TotalPrimCount,LocalPrimCount)
```

[Одноимённые определения макроса](macros.md#macro-2038)

Употребления имени в той же области · [строка 331](symbols-0926.md#sym-925377) · [строка 555](symbols-0926.md#sym-925425) · [строка 875](symbols-0926.md#sym-925543)

<a id="sym-921321"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 698 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921322"></a>

## InterlockedAdd

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 713 · prototype

```
InterlockedAdd(OutCompactedVisTileArgs[0],NumTilesToAllocate,FirstCompactedTile)
```

Вхождение вызова · строки 713–713

```
713 В теле другой функции вызывается InterlockedAdd(OutCompactedVisTileArgs[0], NumTilesToAllocate, FirstCompactedTile). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921323"></a>

## StoreCompactedVisTileData

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 723 · prototype

```
StoreCompactedVisTileData(CompactedTile,VT_PrimCount,PrimCount)
```

Вхождение вызова · строки 723–723

```
723 В теле другой функции вызывается StoreCompactedVisTileData(CompactedTile, VT_PrimCount, PrimCount). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921324"></a>

## StoreCompactedVisTileData

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 724 · prototype

```
StoreCompactedVisTileData(CompactedTile,VT_Coord,PackedCoord)
```

Вхождение вызова · строки 724–724

```
724 В теле другой функции вызывается StoreCompactedVisTileData(CompactedTile, VT_Coord, PackedCoord). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921325"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 728 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921326"></a>

## LoadVisTileData

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 807 · function

```
uint LoadVisTileData(uint index,uint offset)
```

AST · строки 807–810

```
809 Возвращает VisTileData.Load((((index)) * VT_SIZE * 4) + ((offset) * 4))
```

<a id="sym-921327"></a>

## PlotInternal

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 832 · function

```
void PlotInternal(int2 Coords,float AntiAliasingFactor,float4 P0,float4 P1,float Rad0,float Rad1,float SegmentLenSqRcp,uint PackedTileMin,uint PrimMatID)
```

AST · строки 832–858

```
834 Объявляет — const int2 IntraTileCoord = Coords - int2(((PackedTileMin >> 0) & 0xffff), ((PackedTileMin >> 16) & 0xffff));
836 Если (all(IntraTileCoord >= 0) && all(IntraTileCoord < int2(TileSize,TileSize)))
838   Объявляет — const float Alpha = ComputeLerpAlpha(Coords, P0.xy, P1.xy, SegmentLenSqRcp);
839   Объявляет — const float Depth = lerp(P0.z, P1.z, Alpha);
840   Объявляет — const uint PackedDepthCov = PackHairVisDepthCoverage(Depth, 1.0f);
841   Объявляет — const uint LinearIndex = IntraTileCoord.x + IntraTileCoord.y * TileSize;
844   Объявляет — uint OldValue;
845   Вызывает InterlockedMax(group_SubTile[LinearIndex].x, PackedDepthCov, OldValue)
846   Если (PackedDepthCov > OldValue)
848     Записывает в group_SubTile[LinearIndex].y значение PrimMatID
852   Если (PackedDepthCov > group_SubTile[LinearIndex].w)
854     Объявляет — const float Rad = ComputePerspectiveCorrectRadius(Rad0, Rad1, Alpha, P0.w, P1.w);
855     Вызывает InterlockedAdd(group_SubTile[LinearIndex].z, min(Rad, 0.5f) * 2.0f * 1000.0f * CoverageScale * AntiAliasingFactor)
```

<a id="sym-921328"></a>

## Plot

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 860 · function

```
void Plot(int2 Coord,float FracY,float AntiAliasingFactor,bool bIsSteep,float4 P0,float4 P1,float Rad0,float Rad1,float SegmentLenSqRcp,uint PackedTileMin,uint PrimMatID)
```

AST · строки 860–876

```
864 Объявляет — float AAFactor = AntiAliasingFactor * (1.0f - FracY);
866 Вызывает PlotInternal(bIsSteep ? Coord.yx : Coord.xy, AAFactor, P0, P1, Rad0, Rad1, SegmentLenSqRcp, PackedTileMin, PrimMatID)
871 Объявляет — float AAFactor = AntiAliasingFactor * FracY;
872 Обновляет Coord.y операцией += с 1
874 Вызывает PlotInternal(bIsSteep ? Coord.yx : Coord.xy, AAFactor, P0, P1, Rad0, Rad1, SegmentLenSqRcp, PackedTileMin, PrimMatID)
```

<a id="sym-921329"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 896 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921330"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 906 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921331"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 942 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921332"></a>

## CalcHomogenousPosAndRad

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 963 · prototype

```
CalcHomogenousPosAndRad(PrimID,group_PositionOffset,group_SP0[Prim],group_Rad0[Prim],TypeDummy)
```

Вхождение вызова · строки 963–963

```
963 В теле другой функции вызывается CalcHomogenousPosAndRad(PrimID, group_PositionOffset, group_SP0[Prim], group_Rad0[Prim], TypeDummy). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921333"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 985 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921334"></a>

## CalcHomogenousPosAndRad

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1012 · prototype

```
CalcHomogenousPosAndRad(PrimID,group_PositionOffset,SP0,Rad0,TypeDummy)
```

Вхождение вызова · строки 1012–1012

```
1012 В теле другой функции вызывается CalcHomogenousPosAndRad(PrimID, group_PositionOffset, SP0, Rad0, TypeDummy). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921335"></a>

## Plot

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1050 · prototype

```
Plot(Coord,FracY,AntiAliasingFactor,bIsSteep,SP0,SP1,Rad0,Rad1,SegmentLenSqRcp,PackedTileMin,PrimMatID)
```

Вхождение вызова · строки 1050–1050

```
1050 В теле другой функции вызывается Plot(Coord, FracY, AntiAliasingFactor, bIsSteep, SP0, SP1, Rad0, Rad1, SegmentLenSqRcp, PackedTileMin, PrimMatID). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921336"></a>

## Plot

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1091 · prototype

```
Plot(Px0,FracY,GapX,bIsSteep,SP0,SP1,Rad0,Rad1,SegmentLenSqRcp,PackedTileMin,PrimMatID)
```

Вхождение вызова · строки 1091–1091

```
1091 В теле другой функции вызывается Plot(Px0, FracY, GapX, bIsSteep, SP0, SP1, Rad0, Rad1, SegmentLenSqRcp, PackedTileMin, PrimMatID). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921337"></a>

## Plot

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1111 · prototype

```
Plot(Px1,FracY,GapX,bIsSteep,SP0,SP1,Rad0,Rad1,SegmentLenSqRcp,PackedTileMin,PrimMatID)
```

Вхождение вызова · строки 1111–1111

```
1111 В теле другой функции вызывается Plot(Px1, FracY, GapX, bIsSteep, SP0, SP1, Rad0, Rad1, SegmentLenSqRcp, PackedTileMin, PrimMatID). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921338"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1130 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921339"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1156 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921340"></a>

## LoadVisTileData

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1186 · function

```
uint LoadVisTileData(uint index,uint offset)
```

AST · строки 1186–1189

```
1188 Возвращает VisTileData.Load((((index)) * VT_SIZE * 4) + ((offset) * 4))
```

<a id="sym-921341"></a>

## GetDistanceToLine

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1201 · function

```
float GetDistanceToLine(float2 P1,float2 P2,float2 P3,float RcpLineSegLength)
```

AST · строки 1201–1210

```
1208 Объявляет — float A = abs(P1.x * (P2.y - P3.y) + P2.x * (P3.y - P1.y) + P3.x * (P1.y - P2.y));
1209 Возвращает A * RcpLineSegLength
```

<a id="sym-921342"></a>

## GetCoverageMask

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1212 · function

```
uint GetCoverageMask(int2 PixelCoord,float2 P0,float2 P1)
```

AST · строки 1212–1247

```
1214 Объявляет — const float LineThickness = 1.0f / PERMUTATION_MULTI_SAMPLE_COUNT;
1215 Объявляет — uint Mask = 0;
1218 Обновляет P0 операцией -= с PixelCoord
1219 Обновляет P1 операцией -= с PixelCoord
1221 Объявляет — const float RcpLineSegLength = 1.0f / distance(P0, P1);
1223 Ветка препроцессора — #if PERMUTATION_MULTI_SAMPLE_COUNT == 1
1224   Обновляет Mask операцией |= с (GetDistanceToLine(float2(0.5f, 0.5f), P0, P1, RcpLineSegLength) <= LineThickness) ? (1u << 0u) : 0
1225   Ветка препроцессора — #elif PERMUTATION_MULTI_SAMPLE_COUNT == 2
1226     Обновляет Mask операцией |= с (GetDistanceToLine(float2(0.75f, 0.75f), P0, P1, RcpLineSegLength) <= LineThickness) ? (1u << 0u) : 0
1227     Обновляет Mask операцией |= с (GetDistanceToLine(float2(0.25f, 0.25f), P0, P1, RcpLineSegLength) <= LineThickness) ? (1u << 1u) : 0
1228     Ветка препроцессора — #elif PERMUTATION_MULTI_SAMPLE_COUNT == 4
1229       Обновляет Mask операцией |= с (GetDistanceToLine(float2(0.375f, 0.125f), P0, P1, RcpLineSegLength) <= LineThickness) ? (1u << 0u) : 0
1230       Обновляет Mask операцией |= с (GetDistanceToLine(float2(0.875f, 0.375f), P0, P1, RcpLineSegLength) <= LineThickness) ? (1u << 1u) : 0
1231       Обновляет Mask операцией |= с (GetDistanceToLine(float2(0.125f, 0.625f), P0, P1, RcpLineSegLength) <= LineThickness) ? (1u << 2u) : 0
1232       Обновляет Mask операцией |= с (GetDistanceToLine(float2(0.625f, 0.875f), P0, P1, RcpLineSegLength) <= LineThickness) ? (1u << 3u) : 0
1233       Ветка препроцессора — #elif PERMUTATION_MULTI_SAMPLE_COUNT == 8
1234         Обновляет Mask операцией |= с (GetDistanceToLine(float2(0.5625f, 0.3125f), P0, P1, RcpLineSegLength) <= LineThickness) ? (1u << 0u) : 0
1235         Обновляет Mask операцией |= с (GetDistanceToLine(float2(0.4375f, 0.6875f), P0, P1, RcpLineSegLength) <= LineThickness) ? (1u << 1u) : 0
1236         Обновляет Mask операцией |= с (GetDistanceToLine(float2(0.8125f, 0.5625f), P0, P1, RcpLineSegLength) <= LineThickness) ? (1u << 2u) : 0
1237         Обновляет Mask операцией |= с (GetDistanceToLine(float2(0.3125f, 0.1875f), P0, P1, RcpLineSegLength) <= LineThickness) ? (1u << 3u) : 0
1238         Обновляет Mask операцией |= с (GetDistanceToLine(float2(0.1875f, 0.8125f), P0, P1, RcpLineSegLength) <= LineThickness) ? (1u << 4u) : 0
1239         Обновляет Mask операцией |= с (GetDistanceToLine(float2(0.0625f, 0.4375f), P0, P1, RcpLineSegLength) <= LineThickness) ? (1u << 5u) : 0
1240         Обновляет Mask операцией |= с (GetDistanceToLine(float2(0.6875f, 0.9375f), P0, P1, RcpLineSegLength) <= LineThickness) ? (1u << 6u) : 0
1241         Обновляет Mask операцией |= с (GetDistanceToLine(float2(0.9375f, 0.0625f), P0, P1, RcpLineSegLength) <= LineThickness) ? (1u << 7u) : 0
1242         Ветка препроцессора — #else
1243           Операция — #error Unsupported PERMUTATION_MULTI_SAMPLE_COUNT! Must be 1, 2, 4 or 8!
1246 Возвращает Mask
```

<a id="sym-921343"></a>

## Plot

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1249 · function

```
void Plot(int2 Coord,float4 P0,float4 P1,float Rad0,float Rad1,float SegmentLenSqRcp,uint PackedHalfTileMin,uint PrimMatID)
```

AST с фрагментами · строки 1249–1289

```
1251 Объявляет — const int2 IntraTileCoord = Coord - int2(((PackedHalfTileMin >> 0) & 0xffff), ((PackedHalfTileMin >> 16) & 0xffff));
1253 Если (all(IntraTileCoord >= 0) && all(IntraTileCoord < int2(HalfTileSize,HalfTileSize)))
1255   Объявляет — const float Alpha = ComputeLerpAlpha(Coord, P0.xy, P1.xy, SegmentLenSqRcp);
1256   Объявляет — const float Depth = lerp(P0.z, P1.z, Alpha);
1257   Объявляет — const uint PackedDepthCov = PackHairVisDepthCoverage(Depth, 1.0f);
1258   Объявляет — const uint LinearIndex = IntraTileCoord.x + IntraTileCoord.y * HalfTileSize;
1261   Если (PackedDepthCov > group_SubTileSceneDepth[LinearIndex])
1263     Объявляет — const float Rad = ComputePerspectiveCorrectRadius(Rad0, Rad1, Alpha, P0.w, P1.w);
1264     Объявляет — const uint HairCount = min(Rad, 0.5f) * 2.0f * 1000.0f * CoverageScale;
1266     Объявляет — const uint CoverageMask = GetCoverageMask(Coord, P0.xy, P1.xy);
1269     Если (CoverageMask)
1271       Вызывает InterlockedAdd(group_SubTileHairCount[LinearIndex], HairCount)
1274     Объявляет — UNROLL for (uint SampleIdx = 0;
1274     Операция — SampleIdx < PERMUTATION_MULTI_SAMPLE_COUNT
1274     Фрагмент с неоднозначным синтаксисом — ++SampleIdx)
1276     Если (CoverageMask & (1u << SampleIdx))
1279       Объявляет — uint OldValue;
1280       Вызывает InterlockedMax(group_SubTileHairDepth[SampleIdx][LinearIndex], PackedDepthCov, OldValue)
1281       Если (PackedDepthCov > OldValue)
1283         Записывает в group_SubTilePrimMatID[SampleIdx][LinearIndex] значение PrimMatID
```

<a id="sym-921344"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1304 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921345"></a>

## CalcHomogenousPosAndRad

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1361 · prototype

```
CalcHomogenousPosAndRad(PrimID,group_PositionOffset,SP0,Rad0,Type)
```

Вхождение вызова · строки 1361–1361

```
1361 В теле другой функции вызывается CalcHomogenousPosAndRad(PrimID, group_PositionOffset, SP0, Rad0, Type). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921346"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1396 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921347"></a>

## Plot

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1425 · prototype

```
Plot(SP,SP0,SP1,Rad0,Rad1,SegmentLenSqRcp,PackedSubTileMin,PrimMatID)
```

Вхождение вызова · строки 1425–1425

```
1425 В теле другой функции вызывается Plot(SP, SP0, SP1, Rad0, Rad1, SegmentLenSqRcp, PackedSubTileMin, PrimMatID). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921348"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1430 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921349"></a>

## InterlockedAdd

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1443 · prototype

```
InterlockedAdd(OutHairCountTexture[Coord],HairCount)
```

Вхождение вызова · строки 1443–1443

```
1443 В теле другой функции вызывается InterlockedAdd(OutHairCountTexture[Coord], HairCount). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921350"></a>

## InterlockedMax

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1456 · prototype

```
InterlockedMax(OutDepthCovTexture[SampleCoord],HairDepth,OldValue)
```

Вхождение вызова · строки 1456–1456

```
1456 В теле другой функции вызывается InterlockedMax(OutDepthCovTexture[SampleCoord], HairDepth, OldValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921351"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1465 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921352"></a>

## Transparent

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1487 · function

```
float4 Transparent(float4 Color)
```

Возвращает результат float4 с аргументами Color.xyz, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1487–1487

```
1487 Возвращает float4(Color.xyz, 0.5f)
```

<a id="sym-921353"></a>

## GetTileTotalSegment

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1489 · function

```
uint GetTileTotalSegment(uint2 TileCoord,bool bPrintDetails)
```

AST · строки 1489–1520

```
1491 Объявляет — const float TileDisplayScale = 1.5f;
1492 Объявляет — const uint DisplayTileSize = TileSize * TileDisplayScale;
1493 Объявляет — uint2 InlinedTileCoord = uint2(0, 0);
1495 Объявляет — uint TotalSegments = 0;
1496 Объявляет — const uint BinCount = NumBinners;
1497 Цикл — for (uint BinIt = 0; BinIt < BinCount; ++BinIt)
1499   Объявляет — const uint CurrTileSegments = VisTileBinningGrid.Load(uint4(TileCoord, BinIt, 0));
1500   Обновляет TotalSegments операцией += с CurrTileSegments
1502   Если (bPrintDetails)
1504     Вызывает AddFilledQuadSS(InlinedTileCoord * DisplayTileSize, (InlinedTileCoord + 1) * DisplayTileSize, CurrTileSegments > 0 ? Transparent(ColorLightGreen) : Transparent(ColorLightRed))
1505     Вызывает AddQuadSS(InlinedTileCoord * DisplayTileSize, (InlinedTileCoord + 1) * DisplayTileSize, ColorYellow)
1507     Объявляет — FShaderPrintContext Context = InitShaderPrintContext(true, InlinedTileCoord * DisplayTileSize + TilePrintOffset);
1508     Вызывает Print(Context, CurrTileSegments, FontWhite)
1509     Операция — ++InlinedTileCoord.x
1512     Если (BinIt == NumBinners-1)
1514       Записывает в InlinedTileCoord.x значение 0
1515       Операция — ++InlinedTileCoord.y
1519 Возвращает TotalSegments
```

<a id="sym-921354"></a>

## PrintTile

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1522 · function

```
void PrintTile(uint2 TileCoord,uint TotalSegments,bool bPrintText)
```

AST · строки 1522–1532

```
1524 Вызывает AddFilledQuadSS(TileCoord * TileSize, (TileCoord + 1) * TileSize, TotalSegments > 0 ? Transparent(ColorLightGreen) : Transparent(ColorLightRed))
1525 Если (bPrintText)
1527   Объявляет — FShaderPrintContext Context = InitShaderPrintContext(true, TileCoord * TileSize + uint2(0, TileSize * 1.5f));
1528   Вызывает Print(Context, TotalSegments, FontWhite)
1530   Вызывает AddQuadSS(TileCoord * TileSize, (TileCoord + 1) * TileSize, ColorYellow)
```

<a id="sym-921355"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1541 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1541–1541

```
1541 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921356"></a>

## Print

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1542 · prototype

```
Print(Context,MacroGroupId,FontWhite)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-921357"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1542 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1542–1542

```
1542 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921358"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1543 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1543–1543

```
1543 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921359"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1544 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1544–1544

```
1544 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921360"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1546 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1546–1546

```
1546 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921361"></a>

## Print

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1547 · prototype

```
Print(Context,OutputResolution,FontWhite)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-921362"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1547 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1547–1547

```
1547 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921363"></a>

## Print

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1548 · prototype

```
Print(Context,ResolutionMultiplier,FontWhite)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-921364"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1548 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1548–1548

```
1548 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921365"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1549 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1549–1549

```
1549 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921366"></a>

## Print

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1551 · prototype

```
Print(Context,TileSize,FontWhite)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-921367"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1551 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1551–1551

```
1551 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921368"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1552 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1552–1552

```
1552 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921369"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1553 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1553–1553

```
1553 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921370"></a>

## Print

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1555 · prototype

```
Print(Context,NumBinners,FontWhite)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-921371"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1555 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1555–1555

```
1555 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921372"></a>

## Print

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1556 · prototype

```
Print(Context,NumRasterizers,FontWhite)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-921373"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1556 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1556–1556

```
1556 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921374"></a>

## Print

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1557 · prototype

```
Print(Context,MaxRasterCount,FontWhite)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-921375"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1557 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1557–1557

```
1557 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921376"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1558 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1558–1558

```
1558 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921377"></a>

## Print

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1560 · prototype

```
Print(Context,VisTileArgs[0],FontWhite)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-921378"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1560 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1560–1560

```
1560 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921379"></a>

## PrintTile

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1572 · prototype

```
PrintTile(TileCoord,TotalSegments,true)
```

Вхождение вызова · строки 1572–1572

```
1572 В теле другой функции вызывается PrintTile(TileCoord, TotalSegments, true). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921380"></a>

## PrintTile

Shaders/Private/HairStrands/HairStrandsVisibilityRasterCompute.usf, строка 1581 · prototype

```
PrintTile(TileCoord,TotalSegments,false)
```

Вхождение вызова · строки 1581–1581

```
1581 В теле другой функции вызывается PrintTile(TileCoord, TotalSegments, false). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921381"></a>

## BlinnLineClipping

Shaders/Private/HairStrands/HairStrandsVisibilityRasterComputeNaive.usf, строка 30 · function

```
bool BlinnLineClipping(inout float4 P0,inout float4 P1)
```

AST с фрагментами · строки 30–73

```
32 Объявляет — float2 T = float2(0.0f, 1.0f);
33 Объявляет — bool bIsRemoved = P0.w < 0.0f && P1.w < 0.0f;
35 Объявляет — bool bSign = false;
37 Объявляет — UNROLL for (uint PlaneIdx = 0;
37 Операция — PlaneIdx < 6
37 Фрагмент с неоднозначным синтаксисом — ++PlaneIdx)
40 Записывает в bSign значение !bSign
41 Объявляет — const uint CompIdx = PlaneIdx / 2;
42 Объявляет — const float Sign = bSign ? 1.0f : -1.0f;
43 Объявляет — const float WFactor = PlaneIdx != 4 ? 1.0f : 0.0f;
44 Объявляет — const float2 BC = WFactor * float2(P0.w, P1.w) + Sign * float2(P0[CompIdx], P1[CompIdx]);
46 Объявляет — float Num = BC.x;
47 Объявляет — float Denom = BC.x - BC.y;
48 Записывает в bIsRemoved значение bIsRemoved || (BC.x < 0.0f && BC.y < 0.0f)
49 Объявляет — float Alpha = Num / Denom;
54 Если (Denom < 0.0f)
56   Записывает в T.x значение max(T.x, Alpha)
58 Иначе
60   Записывает в T.y значение min(T.y, Alpha)
64 Если (!bIsRemoved)
66   Объявляет — const float4 P0Clipped = lerp(P0, P1, T.x);
67   Объявляет — const float4 P1Clipped = lerp(P0, P1, T.y);
68   Записывает в P0 значение P0Clipped
69   Записывает в P1 значение P1Clipped
72 Возвращает !bIsRemoved
```

<a id="sym-921382"></a>

## NDCToPixelCoord

Shaders/Private/HairStrands/HairStrandsVisibilityRasterComputeNaive.usf, строка 75 · function

```
float3 NDCToPixelCoord(float4 InDC)
```

AST · строки 75–80

```
77 Объявляет — const float3 NDC = InDC.xyz / InDC.w;
78 Объявляет — float2 UV = NDC.xy * ResolvedView.ScreenPositionScaleBias.xy + ResolvedView.ScreenPositionScaleBias.wz;
79 Возвращает float3(UV * OutputResolution, NDC.z)
```

<a id="sym-921383"></a>

## Plot

Shaders/Private/HairStrands/HairStrandsVisibilityRasterComputeNaive.usf, строка 82 · function

```
void Plot(int2 Coord,float AntiAliasingFactor,float4 P0,float4 P1,float Rad0,float Rad1,float SegmentLenSqRcp,uint PrimMatID)
```

AST · строки 82–115

```
89 Объявляет — const float2 P = Coord + 0.5f;
90 Объявляет — const float Alpha = saturate(dot(P - P0.xy, P1.xy - P0.xy) * SegmentLenSqRcp);
91 Объявляет — const float Depth = lerp(P0.z, P1.z, Alpha);
92 Объявляет — const uint PackedDepthCov = PackHairVisDepthCoverage(Depth, 1.0f);
95 Объявляет — uint OldValue;
96 Вызывает InterlockedMax(OutDepthCovTexture[Coord], PackedDepthCov, OldValue)
97 Если (PackedDepthCov > OldValue)
99   Записывает в OutPrimMatTexture[Coord] значение PrimMatID
103 Если (PackedDepthCov > PackHairVisDepthCoverage(SceneDepthTexture.Load(uint3(Coord, 0)), 1.0f))
108   Объявляет — const float LerpedRcpW = lerp(P0.w, P1.w, Alpha);
109   Объявляет — const float PerspectiveAlpha = (Alpha * P1.w) / LerpedRcpW;
111   Объявляет — const float Rad = lerp(Rad0, Rad1, PerspectiveAlpha) * LerpedRcpW;
113   Вызывает InterlockedAdd(OutHairCountTexture[Coord], min(Rad, 0.5f) * 2.0f * 1000.0f * CoverageScale * AntiAliasingFactor)
```

<a id="sym-921384"></a>

## GetNullOutput

Shaders/Private/HairStrands/HairStrandsVisibilityRasterHW.usf, строка 40 · function

```
VSOutput GetNullOutput()
```

AST · строки 40–45

```
42 Объявляет — VSOutput Output = (VSOutput)0;
43 Записывает в Output.Position значение INFINITE_FLOAT
44 Возвращает Output
```

<a id="sym-921385"></a>

## VSMain

Shaders/Private/HairStrands/HairStrandsVisibilityRasterHW.usf, строка 47 · function

```
VSOutput VSMain(VSInput Input)
```

AST · строки 47–132

```
49 Ветка препроцессора — #if PERMUTATION_DRAW_INDIRECT
50   Объявляет — const uint PrimID = RasterPrimIDs[PrimIDsBufferSize - 1 - Input.InstanceID];
51   Ветка препроцессора — #else // PERMUTATION_DRAW_INDIRECT
52     Ветка препроцессора — #if PERMUTATION_CULLING
53       Объявляет — uint PrimID = Input.InstanceID;
55       Если (HairStrandsVF_bCullingEnable)
57         Объявляет — const uint NumVerticesAfterCulling = HairStrandsVF_CullingIndirectBuffer[3];
58         Если (PrimID >= NumVerticesAfterCulling)
60           Возвращает GetNullOutput()
62         Объявляет — const uint FetchIndex0 = PrimID;
63         Объявляет — const uint FetchIndex1 = min(FetchIndex0 + 1, NumVerticesAfterCulling - 1);
65         Объявляет — const uint VertexIndex0 = HairStrandsVF_CullingIndexBuffer[FetchIndex0];
66         Объявляет — const uint VertexIndex1 = HairStrandsVF_CullingIndexBuffer[FetchIndex1];
68         Если (VertexIndex1 != VertexIndex0 + 1)
70           Возвращает GetNullOutput()
72         Иначе
74           Записывает в PrimID значение VertexIndex0
77       Ветка препроцессора — #else
78         Объявляет — const uint PrimID = Input.InstanceID;
82 Объявляет — const float3 PositionOffset = HairStrandsVF_GetHairInstancePositionOffset();
85 Объявляет — const FHairControlPoint CP0 = ReadHairControlPoint( HairStrandsVF_PositionBuffer, PrimID, PositionOffset, HairStrandsVF_Radius, HairStrandsVF_RootScale, HairStrandsVF_TipScale);
94 Если (CP0.Type == HAIR_CONTROLPOINT_END)
96   Возвращает GetNullOutput()
99 Объявляет — const FHairControlPoint CP1 = ReadHairControlPoint( HairStrandsVF_PositionBuffer, PrimID + 1, PositionOffset, HairStrandsVF_Radius, HairStrandsVF_RootScale, HairStrandsVF_TipScale);
108 Объявляет — const float3 CP0WP = mul(float4(CP0.Position, 1.0f), HairStrandsVF_LocalToWorldPrimitiveTransform).xyz;
109 Объявляет — const float3 CP1WP = mul(float4(CP1.Position, 1.0f), HairStrandsVF_LocalToWorldPrimitiveTransform).xyz;
111 Объявляет — const float3 CPWP = Input.VertexID < 2 ? CP0WP : CP1WP;
112 Объявляет — const float CPWorldRadius = Input.VertexID < 2 ? CP0.WorldRadius : CP1.WorldRadius;
115 Объявляет — const float DistanceToCamera = GetDistanceToCameraFromViewVector(CameraOrigin - CPWP);
116 Объявляет — const float MinStrandHairRadius = ConvertGivenDepthRadiusForProjectionType(RadiusAtDepth1, DistanceToCamera);
118 Объявляет — const float3 Tangent = normalize(CP1WP - CP0WP);
119 Объявляет — const float3 Right = normalize(cross(Tangent, ViewDir));
121 Объявляет — const float3 WP = CPWP + (Input.VertexID == 1 || Input.VertexID == 3 ? Right : -Right) * max(CPWorldRadius, MinStrandHairRadius);
125 Объявляет — VSOutput Output = (VSOutput)0;
127 Записывает в Output.Position значение mul(float4(WP, 1.0f), DFHackToFloat(PrimaryView.WorldToClip))
128 Записывает в Output.Radius значение CPWorldRadius * 2000.0f
129 Записывает в Output.PrimMatID значение PackHairVisControlPointMaterialId(PrimID, HairMaterialId)
131 Возвращает Output
```

<a id="sym-921386"></a>

## InterlockedMax

Shaders/Private/HairStrands/HairStrandsVisibilityRasterHW.usf, строка 157 · prototype

```
InterlockedMax(OutDepthCovTexture[Coord],PackedDepthCov,OldValue)
```

Вхождение вызова · строки 157–157

```
157 В теле другой функции вызывается InterlockedMax(OutDepthCovTexture[Coord], PackedDepthCov, OldValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921387"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityTile.usf, строка 107 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921388"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityTile.usf, строка 113 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921389"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityTile.usf, строка 119 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921390"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityTile.usf, строка 126 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921391"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityTile.usf, строка 132 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921392"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVisibilityTile.usf, строка 138 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921393"></a>

## FillIndirectBuffers

Shaders/Private/HairStrands/HairStrandsVisibilityTile.usf, строка 190 · function

```
void FillIndirectBuffers(uint TileType)
```

AST · строки 190–220

```
192 Объявляет — const uint TileCount = TileCountBuffer[TileType];
195 Записывает в TileIndirectDrawBuffer[TileType * 4 + 0] значение bRectPrimitive > 0 ? 4 : 6
196 Записывает в TileIndirectDrawBuffer[TileType * 4 + 1] значение TileCount
197 Записывает в TileIndirectDrawBuffer[TileType * 4 + 2] значение 0
198 Записывает в TileIndirectDrawBuffer[TileType * 4 + 3] значение 0
201 Вызывает WriteDispatchIndirectArgs(TileIndirectDispatchBuffer, TileType, TileCount >= TileCountXY.x ? TileCountXY.x : TileCount, DivideAndRoundUp(TileCount, TileCountXY.x), 1)
209 Вызывает WriteDispatchIndirectArgs(TilePerThreadIndirectDispatchBuffer, TileType, DivideAndRoundUp(TileCount, TilePerThread_GroupSize), 1, 1)
216 Вызывает WriteDispatchIndirectArgs(TileIndirectRayDispatchBuffer, TileType, TileCount * TileSize, TileSize, 1)
```

<a id="sym-921394"></a>

## FillIndirectBuffers

Shaders/Private/HairStrands/HairStrandsVisibilityTile.usf, строка 228 · prototype

```
FillIndirectBuffers(HairTileType)
```

Вхождение вызова · строки 228–228

```
228 В теле другой функции вызывается FillIndirectBuffers(HairTileType). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921395"></a>

## AddTileCountLine

Shaders/Private/HairStrands/HairStrandsVisibilityTile.usf, строка 266 · function

```
void AddTileCountLine(inout FShaderPrintContext Context,uint TileType)
```

AST · строки 266–296

```
268 Объявляет — const uint ActiveTileCount = HairStrands.HairTileCount[TileType];
269 Вызывает Print(Context, TEXT("Count "), FontWhite)
270 Если (TileType == HAIRTILE_HAIR_ALL)
272   Вызывает Print(Context, TEXT("Hair(All)    "), FontEmerald)
274 Иначе
274   Если (TileType == HAIRTILE_HAIR_FULL)
276     Вызывает Print(Context, TEXT("Hair(Full)   "), FontEmerald)
278   Иначе
278     Если (TileType == HAIRTILE_HAIR_PARTIAL)
280       Вызывает Print(Context, TEXT("Hair(Partial)"), FontEmerald)
282     Иначе
282       Если (TileType == HAIRTILE_OTHER)
284         Вызывает Print(Context, TEXT("Clear        "), FontEmerald)
286       Иначе
288         Вызывает Print(Context, TEXT("Unknown      "), FontEmerald)
290 Вызывает Print(Context, TEXT(": "), FontWhite)
292 Вызывает Print(Context, ActiveTileCount, FontYellow)
293 Вызывает Print(Context, 100.f * float(ActiveTileCount) / float(TileCount), FontOrange)
294 Вызывает Print(Context, TEXT("%"), FontOrange)
295 Вызывает Newline(Context)
```

<a id="sym-921396"></a>

## Print

Shaders/Private/HairStrands/HairStrandsVisibilityTile.usf, строка 307 · prototype

```
Print(Context,TileCountXY,FontEmerald)
```

Вхождение вызова · строки 307–307

```
307 В теле другой функции вызывается Print(Context, TileCountXY, FontEmerald). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921397"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVisibilityTile.usf, строка 308 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 308–308

```
308 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921398"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVisibilityTile.usf, строка 339 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 339–339

```
339 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921399"></a>

## Print

Shaders/Private/HairStrands/HairStrandsVisibilityTile.usf, строка 341 · prototype

```
Print(Context,TileSize,FontYellow)
```

Вхождение вызова · строки 341–341

```
341 В теле другой функции вызывается Print(Context, TileSize, FontYellow). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921400"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVisibilityTile.usf, строка 342 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 342–342

```
342 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921401"></a>

## Print

Shaders/Private/HairStrands/HairStrandsVisibilityTile.usf, строка 345 · prototype

```
Print(Context,TileGroupSize,FontYellow)
```

Вхождение вызова · строки 345–345

```
345 В теле другой функции вызывается Print(Context, TileGroupSize, FontYellow). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921402"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVisibilityTile.usf, строка 346 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 346–346

```
346 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921403"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVisibilityTile.usf, строка 353 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 353–353

```
353 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921404"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVisibilityTile.usf, строка 355 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 355–355

```
355 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921405"></a>

## AddTileCountLine

Shaders/Private/HairStrands/HairStrandsVisibilityTile.usf, строка 356 · prototype

```
AddTileCountLine(Context,HAIRTILE_HAIR_ALL)
```

Вхождение вызова · строки 356–356

```
356 В теле другой функции вызывается AddTileCountLine(Context, HAIRTILE_HAIR_ALL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921406"></a>

## AddTileCountLine

Shaders/Private/HairStrands/HairStrandsVisibilityTile.usf, строка 357 · prototype

```
AddTileCountLine(Context,HAIRTILE_HAIR_FULL)
```

Вхождение вызова · строки 357–357

```
357 В теле другой функции вызывается AddTileCountLine(Context, HAIRTILE_HAIR_FULL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921407"></a>

## AddTileCountLine

Shaders/Private/HairStrands/HairStrandsVisibilityTile.usf, строка 358 · prototype

```
AddTileCountLine(Context,HAIRTILE_HAIR_PARTIAL)
```

Вхождение вызова · строки 358–358

```
358 В теле другой функции вызывается AddTileCountLine(Context, HAIRTILE_HAIR_PARTIAL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921408"></a>

## AddTileCountLine

Shaders/Private/HairStrands/HairStrandsVisibilityTile.usf, строка 359 · prototype

```
AddTileCountLine(Context,HAIRTILE_OTHER)
```

Вхождение вызова · строки 359–359

```
359 В теле другой функции вызывается AddTileCountLine(Context, HAIRTILE_OTHER). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921409"></a>

## HairSampleToGBufferData

Shaders/Private/HairStrands/HairStrandsVisibilityUtils.ush, строка 6 · function

```
FGBufferData HairSampleToGBufferData(in FHairSample In,in float InDualScatteringRoughnessOverride=0)
```

AST · строки 6–24

```
8 Объявляет — FGBufferData Out = (FGBufferData)0;
9 Записывает в Out.ShadingModelID значение SHADINGMODELID_HAIR
10 Записывает в Out.WorldNormal значение In.Tangent
11 Записывает в Out.BaseColor значение In.BaseColor
12 Записывает в Out.Roughness значение In.Roughness
13 Записывает в Out.Specular значение In.Specular
14 Записывает в Out.Metallic значение 0
15 Записывает в Out.Depth значение ConvertFromDeviceZ(In.Depth)
16 Записывает в Out.GBufferAO значение 1
17 Записывает в Out.CustomData значение float4(InDualScatteringRoughnessOverride, 0, In.Backlit, 0)
18 Записывает в Out.IndirectIrradiance значение 1000000
19 Записывает в Out.DiffuseColor значение In.BaseColor
20 Записывает в Out.SpecularColor значение DielectricSpecularToF0(In.Specular)
21 Записывает в Out.PrecomputedShadowFactors значение 1
22 Записывает в Out.PerObjectGBufferData значение HasHairFlags(In.Flags, HAIR_FLAGS_CAST_CONTACT_SHADOW) ? 1u : 0u
23 Возвращает Out
```

<a id="sym-921410"></a>

## Main

Shaders/Private/HairStrands/HairStrandsVisibilityVS.usf, строка 30 · function

```
void Main(FVertexFactoryInput Input,out VS_OUTPUT_TYPE Output)
```

Границы Ctags · строки 30–52

```
36 Записывает в ResolvedView значение ResolveView()
38 Объявляет — const bool bUseStableRasterization = UseStableRasterization();
39 Объявляет — const FHairRenderInfo HairRenderInfo = GetHairRenderInfo(ResolvedView.HairRenderInfo, ResolvedView.HairRenderInfoBits, bUseStableRasterization);
40 Объявляет — const float VelocityScale = 0;
42 Объявляет — FHairViewInfo HairViewInfo;
43 Записывает в HairViewInfo.TranslatedWorldCameraOrigin значение ResolvedView.TranslatedWorldCameraOrigin
44 Записывает в HairViewInfo.ViewForward значение ResolvedView.ViewForward
45 Записывает в HairViewInfo.RadiusAtDepth1 значение lerp(HairRenderInfo.RadiusAtDepth1Primary, HairRenderInfo.RadiusAtDepth1Velocity, VelocityScale)
46 Записывает в HairViewInfo.bIsOrthoView значение HairRenderInfo.bIsOrthoView
48 Объявляет — uint HairControlPointId = 0;
49 Объявляет — const float4 WorldPosition = VertexFactoryGetWorldPosition_Visibility(Input, HairViewInfo, HairControlPointId);
50 Записывает в Output.Position значение mul(WorldPosition, View.TranslatedWorldToClip)
51 Записывает в Output.HairControlPointId значение HairControlPointId
```

<a id="sym-921411"></a>

## GetVoxelPageIndex

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 36 · function

```
uint GetVoxelPageIndex(uint3 InPageIndexCoord,uint3 InPageIndexResolution,uint InLinearPageIndexOffset)
```

AST · строки 36–40

```
38 Объявляет — const uint LinearPageIndexCoord = CoordToIndex(InPageIndexCoord, InPageIndexResolution, InLinearPageIndexOffset);
39 Возвращает VirtualVoxel.PageIndexBuffer.Load(LinearPageIndexCoord)
```

<a id="sym-921412"></a>

## GetOccupancyColor

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 42 · function

```
FFontColor GetOccupancyColor(float In)
```

AST · строки 42–46

```
44 Объявляет — float3 Color = lerp(float3(0, 1, 0), float3(1, 0, 0), saturate(In));
45 Возвращает InitFontColor(Color)
```

<a id="sym-921413"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 103 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 103–103

```
103 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921414"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 108 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 108–108

```
108 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921415"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 112 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 112–112

```
112 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921416"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 116 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 116–116

```
116 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921417"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 120 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 120–120

```
120 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921418"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 126 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 126–126

```
126 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921419"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 132 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 132–132

```
132 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921420"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 135 · prototype

```
Newline(Context)
```

Употребления имени в той же области · [строка 1957](symbols-0921.md#sym-920633) · [строка 241](symbols-0921.md#sym-920777) · [строка 1096](symbols-0921.md#sym-920888) · [строка 1144](symbols-0921.md#sym-920890)

Комментарий исходника

```
Total page indices stats
```

<a id="sym-921421"></a>

## Print

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 138 · prototype

```
Print(Context,TotalAllocatedPageCount)
```

Вхождение вызова · строки 138–138

```
138 В теле другой функции вызывается Print(Context, TotalAllocatedPageCount). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921422"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 139 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 139–139

```
139 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921423"></a>

## Print

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 142 · prototype

```
Print(Context,TotalPageIndexCount)
```

Вхождение вызова · строки 142–142

```
142 В теле другой функции вызывается Print(Context, TotalPageIndexCount). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921424"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 143 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 143–143

```
143 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921425"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 148 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 148–148

```
148 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921426"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 151 · prototype

```
Newline(Context)
```

Употребления имени в той же области · [строка 1957](symbols-0921.md#sym-920633) · [строка 241](symbols-0921.md#sym-920777) · [строка 1096](symbols-0921.md#sym-920888) · [строка 1144](symbols-0921.md#sym-920890)

Комментарий исходника

```
Total pages stats
```

<a id="sym-921427"></a>

## Print

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 154 · prototype

```
Print(Context,TotalAllocatedValidPageCount)
```

Вхождение вызова · строки 154–154

```
154 В теле другой функции вызывается Print(Context, TotalAllocatedValidPageCount). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921428"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 155 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 155–155

```
155 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921429"></a>

## Print

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 158 · prototype

```
Print(Context,TotalPageCount)
```

Вхождение вызова · строки 158–158

```
158 В теле другой функции вызывается Print(Context, TotalPageCount). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921430"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 159 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 159–159

```
159 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921431"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 164 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 164–164

```
164 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921432"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 168 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 168–168

```
168 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921433"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 180 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 180–180

```
180 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921434"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 183 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 183–183

```
183 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921435"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 185 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 185–185

```
185 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921436"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 187 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 187–187

```
187 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921437"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 189 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 189–189

```
189 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921438"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 192 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 192–192

```
192 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921439"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 194 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 194–194

```
194 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921440"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 196 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 196–196

```
196 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921441"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 198 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 198–198

```
198 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921442"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 201 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 201–201

```
201 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921443"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 203 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 203–203

```
203 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921444"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 206 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 206–206

```
206 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921445"></a>

## Print

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 212 · prototype

```
Print(Context,MacroGroupId,FontOrange)
```

Вхождение вызова · строки 212–212

```
212 В теле другой функции вызывается Print(Context, MacroGroupId, FontOrange). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921446"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 213 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 213–213

```
213 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921447"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 216 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 216–216

```
216 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921448"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 218 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 218–218

```
218 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921449"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 220 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 220–220

```
220 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921450"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 222 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 222–222

```
222 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921451"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 225 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 225–225

```
225 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921452"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 227 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 227–227

```
227 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921453"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 229 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 229–229

```
229 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921454"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 231 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 231–231

```
231 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921455"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 236 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 236–236

```
236 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921456"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 239 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 239–239

```
239 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921457"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 241 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 241–241

```
241 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921458"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 244 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 244–244

```
244 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921459"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 255 · prototype

```
Newline(WidgetContext)
```

Вхождение вызова · строки 255–255

```
255 В теле другой функции вызывается Newline(WidgetContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921460"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 256 · prototype

```
Newline(WidgetContext)
```

Вхождение вызова · строки 256–256

```
256 В теле другой функции вызывается Newline(WidgetContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921461"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 257 · prototype

```
Newline(WidgetContext)
```

Вхождение вызова · строки 257–257

```
257 В теле другой функции вызывается Newline(WidgetContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921462"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 265 · prototype

```
Newline(WidgetContext)
```

Вхождение вызова · строки 265–265

```
265 В теле другой функции вызывается Newline(WidgetContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921463"></a>

## Print

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 371 · prototype

```
Print(Context,GetCursorPos ())
```

Вхождение вызова · строки 371–371

```
371 В теле другой функции вызывается Print(Context, GetCursorPos()). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921464"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 372 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 372–372

```
372 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921465"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 376 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 376–376

```
376 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921466"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelDebug.usf, строка 380 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 380–380

```
380 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921467"></a>

## PositionToCoord

Shaders/Private/HairStrands/HairStrandsVoxelPageCommon.ush, строка 17 · function

```
uint3 PositionToCoord(float3 P,float3 InMinAABB,float3 InMaxAABB,uint3 InResolution)
```

AST · строки 17–23

```
19 Возвращает clamp( uint3(saturate((P - InMinAABB) / (InMaxAABB - InMinAABB)) * InResolution), uint3(0,0,0), InResolution -1)
```

<a id="sym-921468"></a>

## PositionToCoordUnclampled

Shaders/Private/HairStrands/HairStrandsVoxelPageCommon.ush, строка 25 · function

```
uint3 PositionToCoordUnclampled(float3 P,float3 InMinAABB,float3 InMaxAABB,uint3 InResolution)
```

AST · строки 25–28

```
27 Возвращает uint3(saturate((P - InMinAABB) / (InMaxAABB - InMinAABB)) * float3(InResolution))
```

<a id="sym-921469"></a>

## CoordToIndex

Shaders/Private/HairStrands/HairStrandsVoxelPageCommon.ush, строка 30 · function

```
uint CoordToIndex(uint3 InCoord,uint3 InResolution,uint LinearOffset)
```

AST · строки 30–37

```
32 Возвращает InCoord.x + InCoord.y * InResolution.x + InCoord.z * InResolution.x * InResolution.y + LinearOffset
```

<a id="sym-921470"></a>

## IndexToCoord

Shaders/Private/HairStrands/HairStrandsVoxelPageCommon.ush, строка 39 · function

```
uint3 IndexToCoord(uint InIndex,uint3 InResolution)
```

AST · строки 39–50

```
41 Объявляет — const uint SliceSize = (InResolution.x * InResolution.y);
42 Объявляет — const uint SliceIndex = InIndex % SliceSize;
44 Объявляет — uint3 OutCoord = 0;
45 Записывает в OutCoord.x значение SliceIndex % InResolution.x
46 Записывает в OutCoord.y значение SliceIndex / InResolution.x
47 Записывает в OutCoord.z значение InIndex / SliceSize
49 Возвращает OutCoord
```

<a id="sym-921471"></a>

## IsInVoxelBounds

Shaders/Private/HairStrands/HairStrandsVoxelPageCommon.ush, строка 52 · function

```
bool IsInVoxelBounds(float3 P,float3 MinP,float3 MaxP)
```

AST · строки 52–57

```
54 Возвращает P.x >= MinP.x && P.y >= MinP.y && P.z >= MinP.z && P.x <= MaxP.x && P.y <= MaxP.y && P.z <= MaxP.z
```

<a id="sym-921472"></a>

## PackUnorm11

Shaders/Private/HairStrands/HairStrandsVoxelPageCommon.ush, строка 89 · function

```
uint PackUnorm11(float Value)
```

AST · строки 89–92

```
91 Возвращает uint(saturate(Value) * 2047.0f)
```

<a id="sym-921473"></a>

## UnpackUnorm11

Shaders/Private/HairStrands/HairStrandsVoxelPageCommon.ush, строка 94 · function

```
float UnpackUnorm11(uint In)
```

AST · строки 94–97

```
96 Возвращает float(In & 0x7FF) * (1.0f / 2047.0f)
```

<a id="sym-921474"></a>

## PackVoxelWorldSize

Shaders/Private/HairStrands/HairStrandsVoxelPageCommon.ush, строка 99 · function

```
uint PackVoxelWorldSize(float In)
```

AST · строки 99–104

```
102 Объявляет — const float NormalizedVoxelWorldSize = min(In, HAIR_MAX_VOXEL_SIZE) * (1.f/HAIR_MAX_VOXEL_SIZE);
103 Возвращает PackUnorm11(NormalizedVoxelWorldSize)
```

<a id="sym-921475"></a>

## UnpackVoxelWorldSize

Shaders/Private/HairStrands/HairStrandsVoxelPageCommon.ush, строка 105 · function

```
float UnpackVoxelWorldSize(uint In)
```

AST · строки 105–108

```
107 Возвращает UnpackUnorm11(In) * HAIR_MAX_VOXEL_SIZE
```

<a id="sym-921476"></a>

## QuantizeVoxelWorldSize

Shaders/Private/HairStrands/HairStrandsVoxelPageCommon.ush, строка 110 · function

```
float QuantizeVoxelWorldSize(float In)
```

AST · строки 110–113

```
112 Возвращает UnpackVoxelWorldSize(PackVoxelWorldSize(In))
```

<a id="sym-921477"></a>

## UnpackVoxelNode

Shaders/Private/HairStrands/HairStrandsVoxelPageCommon.ush, строка 115 · function

```
FVirtualVoxelNodeDesc UnpackVoxelNode(FPackedVirtualVoxelNodeDesc In,uint InPageResolution)
```

AST · строки 115–126

```
117 Объявляет — FVirtualVoxelNodeDesc Out;
118 Записывает в Out.TranslatedWorldMaxAABB значение In.TranslatedWorldMaxAABB
119 Записывает в Out.TranslatedWorldMinAABB значение In.TranslatedWorldMinAABB
120 Записывает в Out.PageIndexResolution значение uint3(In.PackedPageIndexResolution & 0xFF, (In.PackedPageIndexResolution >> 8) & 0xFF, (In.PackedPageIndexResolution >> 16) & 0xFF)
121 Записывает в Out.VirtualResolution значение Out.PageIndexResolution * InPageResolution
122 Записывает в Out.PageIndexOffset значение (In.PageIndexOffset_VoxelWorldSize & 0x1FFFFFu)
123 Записывает в Out.VoxelWorldSize значение UnpackVoxelWorldSize(In.PageIndexOffset_VoxelWorldSize >> 21u)
124 Записывает в Out.bIsValid значение all(Out.PageIndexResolution != 0)
125 Возвращает Out
```

<a id="sym-921478"></a>

## PackVoxelNode

Shaders/Private/HairStrands/HairStrandsVoxelPageCommon.ush, строка 128 · function

```
FPackedVirtualVoxelNodeDesc PackVoxelNode(FVirtualVoxelNodeDesc In)
```

AST · строки 128–141

```
130 Объявляет — FPackedVirtualVoxelNodeDesc Out;
131 Записывает в Out.TranslatedWorldMinAABB значение In.TranslatedWorldMinAABB
132 Записывает в Out.TranslatedWorldMaxAABB значение In.TranslatedWorldMaxAABB
133 Записывает в Out.PackedPageIndexResolution значение (In.PageIndexResolution.x & 0xFF) | ((In.PageIndexResolution.y & 0xFF)<<8) | ((In.PageIndexResolution.z & 0xFF)<<16)
137 Записывает в Out.PageIndexOffset_VoxelWorldSize значение (In.PageIndexOffset & 0x1FFFFFu) | (PackVoxelWorldSize(In.VoxelWorldSize) << 21u)
140 Возвращает Out
```

<a id="sym-921479"></a>

## InitHairTraversalResult

Shaders/Private/HairStrands/HairStrandsVoxelPageCommon.ush, строка 152 · function

```
FHairTraversalResult InitHairTraversalResult()
```

AST · строки 152–159

```
154 Объявляет — FHairTraversalResult Out;
155 Записывает в Out.HairCount значение 0
156 Записывает в Out.Visibility значение 1
157 Записывает в Out.HitT значение -1
158 Возвращает Out
```

<a id="sym-921480"></a>

## Acc

Shaders/Private/HairStrands/HairStrandsVoxelPageCommon.ush, строка 161 · function

```
void Acc(inout FHairTraversalResult Out,const FHairTraversalResult In)
```

AST · строки 161–166

```
163 Обновляет Out.HairCount операцией += с In.HairCount
164 Записывает в Out.Visibility значение min(Out.Visibility, In.Visibility)
165 Записывает в Out.HitT значение In.HitT >= 0 && Out.HitT >= 0 ? min(In.HitT, Out.HitT) : (In.HitT >= 0 ? In.HitT : Out.HitT)
```

<a id="sym-921481"></a>

## GetVoxelDensityFixPointScale

Shaders/Private/HairStrands/HairStrandsVoxelPageCommon.ush, строка 170 · function

```
float GetVoxelDensityFixPointScale()
```

AST · строки 170–175

```
174 Возвращает 1000.f
```

<a id="sym-921482"></a>

## GetOpaqueVoxelValue

Shaders/Private/HairStrands/HairStrandsVoxelPageCommon.ush, строка 177 · function

```
float GetOpaqueVoxelValue()
```

AST · строки 177–182

```
181 Возвращает VOXEL_OPAQUE_MASK / GetVoxelDensityFixPointScale() - 1
```

<a id="sym-921483"></a>

## GetInternalVoxelOpaqueVisibility

Shaders/Private/HairStrands/HairStrandsVoxelPageCommon.ush, строка 185 · function

```
float GetInternalVoxelOpaqueVisibility(uint RawDensity)
```

AST · строки 185–189

```
187 Объявляет — const uint Raw = (RawDensity & VOXEL_OPAQUE_MASK) >> VOXEL_OPAQUE_SHIFT;
188 Возвращает 1.f - saturate(Raw / 255.f)
```

<a id="sym-921484"></a>

## GetInternalVoxelHairCount

Shaders/Private/HairStrands/HairStrandsVoxelPageCommon.ush, строка 191 · function

```
float GetInternalVoxelHairCount(uint RawDensity)
```

AST · строки 191–196

```
193 Объявляет — const float VoxelFixPointScale = GetVoxelDensityFixPointScale();
194 Объявляет — const uint Raw = (RawDensity & VOXEL_HAIR_MASK);
195 Возвращает Raw / VoxelFixPointScale
```

<a id="sym-921485"></a>

## GetHairVirtualVoxelDensity

Shaders/Private/HairStrands/HairStrandsVoxelPageCommon.ush, строка 198 · function

```
FHairTraversalResult GetHairVirtualVoxelDensity(uint3 InVoxelPageCoord,Texture3D<uint> InPageTexture,uint MipIndex,float DensityScale,bool bCastShadow)
```

AST · строки 198–210

```
200 Объявляет — FHairTraversalResult Out = InitHairTraversalResult();
201 Объявляет — const uint RawDensity = InPageTexture.Load(uint4(InVoxelPageCoord >> MipIndex, MipIndex));
203 Объявляет — const bool bValid = !bCastShadow || (bCastShadow && (RawDensity & VOXEL_CAST_NO_SHADOW_MASK) == 0);
204 Если (bValid)
206   Записывает в Out.HairCount значение GetInternalVoxelHairCount(RawDensity) * DensityScale
207   Записывает в Out.Visibility значение GetInternalVoxelOpaqueVisibility(RawDensity)
209 Возвращает Out
```

<a id="sym-921486"></a>

## EncodeBaseColorAndRoughness

Shaders/Private/HairStrands/HairStrandsVoxelPageCommon.ush, строка 214 · function

```
uint EncodeBaseColorAndRoughness(float3 BaseColor,float Roughness)
```

AST · строки 214–221

```
216 Возвращает (uint(BaseColor.x * 0xFF) & 0xFF) | (uint(BaseColor.y * 0xFF) & 0xFF) << 8 | (uint(BaseColor.z * 0xFF) & 0xFF) << 16 | (uint(Roughness * 0xFF) & 0xFF) << 24
```

<a id="sym-921487"></a>

## DecodeBaseColorAndRoughness

Shaders/Private/HairStrands/HairStrandsVoxelPageCommon.ush, строка 223 · function

```
void DecodeBaseColorAndRoughness(uint Encoded,inout float3 BaseColor,out float Roughness)
```

AST · строки 223–229

```
225 Записывает в BaseColor.x значение (float((Encoded) & 0xFF) / 255.f)
226 Записывает в BaseColor.y значение (float((Encoded >> 8) & 0xFF) / 255.f)
227 Записывает в BaseColor.z значение (float((Encoded >> 16) & 0xFF) / 255.f)
228 Записывает в Roughness значение (float((Encoded >> 24) & 0xFF) / 255.f)
```

<a id="sym-921488"></a>

## AddLine

Shaders/Private/HairStrands/HairStrandsVoxelPageTraversal.ush, строка 26 · function

```
void AddLine(bool bEnabled,float3 P0,float3 P1)
```

AST · строки 26–32

```
28 Если (!bEnabled)
29   Завершает вызов без значения
30 Объявляет — const float4 DebugColor = float4(1, 1, 0, 1);
31 Вызывает AddLineTWS(P0, P1, DebugColor, DebugColor)
```

<a id="sym-921489"></a>

## AddMacroGroupAABB

Shaders/Private/HairStrands/HairStrandsVoxelPageTraversal.ush, строка 34 · function

```
void AddMacroGroupAABB(bool bEnabled,float3 P0,float3 P1)
```

AST · строки 34–39

```
36 Если (!bEnabled)
37   Завершает вызов без значения
38 Вызывает AddAABBTWS(P0, P1, float4(1, 0, 1, 1))
```

<a id="sym-921490"></a>

## AddPageAABB

Shaders/Private/HairStrands/HairStrandsVoxelPageTraversal.ush, строка 41 · function

```
void AddPageAABB(bool bEnabled,float3 P0,float3 P1,bool bIsPageValid)
```

AST · строки 41–47

```
43 Если (!bEnabled)
44   Завершает вызов без значения
45 Объявляет — const float4 DebugColor = bIsPageValid ? float4(0, 1, 1, 1) : float4(1, 0, 0, 1);
46 Вызывает AddAABBTWS(P0, P1, DebugColor)
```

<a id="sym-921491"></a>

## AddStepAABB

Shaders/Private/HairStrands/HairStrandsVoxelPageTraversal.ush, строка 49 · function

```
void AddStepAABB(bool bEnabled,float3 P0,float3 P1,float3 Color)
```

AST · строки 49–55

```
51 Если (!bEnabled)
52   Завершает вызов без значения
53 Объявляет — const float4 DebugColor = float4(Color, 1);
54 Вызывает AddAABBTWS(P0, P1, DebugColor)
```

<a id="sym-921492"></a>

## AddAABBVolume

Shaders/Private/HairStrands/HairStrandsVoxelPageTraversal.ush, строка 57 · function

```
void AddAABBVolume(bool bEnabled,float3 P0,float3 P1)
```

AST · строки 57–63

```
59 Если (!bEnabled)
60   Завершает вызов без значения
61 Объявляет — const float4 DebugColor = float4(1,1,0, 1);
62 Вызывает AddAABBTWS(P0, P1, DebugColor)
```

<a id="sym-921493"></a>

## GetHairVoxelJitter

Shaders/Private/HairStrands/HairStrandsVoxelPageTraversal.ush, строка 70 · function

```
float3 GetHairVoxelJitter(uint2 PixelCoord,uint Seed,uint JitterMode)
```

AST · строки 70–77

```
72 Записывает в Seed значение JitterMode > 1 ? 0 : Seed
73 Возвращает JitterMode > 0 ? float3( InterleavedGradientNoise(float2(PixelCoord.xy), float(Seed)), InterleavedGradientNoise(float2(PixelCoord.xy), float(Seed * 117.f)), InterleavedGradientNoise(float2(PixelCoord.xy), float(Seed * 7901.f))) : float3(0, 0, 0)
```

<a id="sym-921494"></a>

## GetHairVoxelJitter2

Shaders/Private/HairStrands/HairStrandsVoxelPageTraversal.ush, строка 79 · function

```
float4 GetHairVoxelJitter2(uint2 PixelCoord,uint Seed,uint JitterMode)
```

AST · строки 79–85

```
81 Записывает в Seed значение JitterMode > 1 ? 0 : Seed
82 Объявляет — const uint2 Seed0 = Rand3DPCG16(int3(PixelCoord, Seed)).xy;
83 Объявляет — const uint2 Seed1 = Rand3DPCG16(int3(PixelCoord + 17, Seed)).xy;
84 Возвращает JitterMode > 0 ? float4(Hammersley16(Seed, 8, Seed0), Hammersley16(Seed, 8, Seed1)) : float4(0, 0, 0, 0)
```

<a id="sym-921495"></a>

## ShouldStopTraversal

Shaders/Private/HairStrands/HairStrandsVoxelPageTraversal.ush, строка 100 · function

```
bool ShouldStopTraversal(const FHairTraversalResult InResult,float InHairCountThreshold,bool InUseOpaqueVisibility=true)
```

AST · строки 100–104

```
103 Возвращает (InUseOpaqueVisibility && InResult.Visibility == 0) || (InHairCountThreshold != 0 && InResult.HairCount > InHairCountThreshold)
```

<a id="sym-921496"></a>

## GetHairTraversalMaxT

Shaders/Private/HairStrands/HairStrandsVoxelPageTraversal.ush, строка 125 · function

```
float GetHairTraversalMaxT()
```

AST · строки 125–128

```
127 Возвращает 999999
```

<a id="sym-921497"></a>

## InitHairTraversalSettings

Shaders/Private/HairStrands/HairStrandsVoxelPageTraversal.ush, строка 130 · function

```
FHairTraversalSettings InitHairTraversalSettings()
```

AST · строки 130–147

```
132 Объявляет — FHairTraversalSettings Out;
133 Записывает в Out.DensityScale значение 1
134 Записывает в Out.CountThreshold значение 0
135 Записывает в Out.DistanceThreshold значение GetHairTraversalMaxT()
136 Записывает в Out.SteppingScale значение 1
137 Записывает в Out.Random значение 0.5f
138 Записывает в Out.TanConeAngle значение 0
139 Записывает в Out.PixelRadius значение 0
140 Записывает в Out.JitterScale значение 1
141 Записывает в Out.bUseOpaqueVisibility значение true
142 Записывает в Out.bDebugEnabled значение false
143 Записывает в Out.bIsPrimaryRay значение false
144 Записывает в Out.ForcedMip значение -1
145 Записывает в Out.bCastShadow значение false
146 Возвращает Out
```

<a id="sym-921498"></a>

## ComputeHairCountVirtualVoxel

Shaders/Private/HairStrands/HairStrandsVoxelPageTraversal.ush, строка 151 · function

```
FHairTraversalResult ComputeHairCountVirtualVoxel(float3 TranslatedWorldPosition0,float3 TranslatedWorldPosition1,FVirtualVoxelCommonDesc InCommonDesc,FVirtualVoxelNodeDesc InNodeDesc,Buffer<uint> InPageIndexBuffer,Texture3D<uint> InPageTexture,FHairTraversalSettings InSettings)
```

Текст тела в диапазоне Ctags · строки 151–163

```
162 Строка реализации — Error: VOXEL TRAVERSAL TYPE is undefined
```

<a id="sym-921499"></a>

## AddLine

Shaders/Private/HairStrands/HairStrandsVoxelPageTraversal.ush, строка 197 · prototype

```
AddLine(true,O,E)
```

Реализация для этой записи пока не установлена.

<a id="sym-921500"></a>

## AddAABBTWS

Shaders/Private/HairStrands/HairStrandsVoxelPageTraversal.ush, строка 244 · prototype

```
AddAABBTWS(Ctx,PageAABBMin,PageAABBMax,ColorRed)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 38](symbols-0922.md#sym-921489) · [строка 46](symbols-0922.md#sym-921490) · [строка 54](symbols-0922.md#sym-921491) · [строка 62](symbols-0922.md#sym-921492)

<a id="sym-921501"></a>

## Acc

Shaders/Private/HairStrands/HairStrandsVoxelPageTraversal.ush, строка 266 · prototype

```
Acc(Out,StepResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-921502"></a>

## Acc

Shaders/Private/HairStrands/HairStrandsVoxelPageTraversal.ush, строка 458 · prototype

```
Acc(Out,StepResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-921503"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 116 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921504"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 131 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921505"></a>

## WriteHairAABB

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 138 · prototype

```
WriteHairAABB(MacroGroupId,Bound,MacroGroupVoxelAlignedAABBBuffer)
```

Вхождение вызова · строки 138–138

```
138 В теле другой функции вызывается WriteHairAABB(MacroGroupId, Bound, MacroGroupVoxelAlignedAABBBuffer). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921506"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 338 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921507"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 363 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921508"></a>

## InterlockedAdd

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 369 · prototype

```
InterlockedAdd(RWPageIndexGlobalCounter[GLOBAL_PAGE_COUNTER_INDEX],LocalCounter,GroupBase[0])
```

Употребления имени в той же области · [строка 464](symbols-0919.md#sym-918531) · [строка 754](symbols-0919.md#sym-918536) · [строка 269](symbols-0920.md#sym-919421) · [строка 20](symbols-0921.md#sym-920023)

Комментарий исходника

```
* Add page count to global counter for global tacking
* Add page count to the group for per group work
```

<a id="sym-921509"></a>

## InterlockedAdd

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 370 · prototype

```
InterlockedAdd(RWPageIndexGlobalCounter[GROUPS_PAGE_COUNTER_INDEX+MacroGroupId],LocalCounter,GroupBase[1])
```

Вхождение вызова · строки 370–370

```
370 В теле другой функции вызывается InterlockedAdd(RWPageIndexGlobalCounter[GROUPS_PAGE_COUNTER_INDEX + MacroGroupId], LocalCounter, GroupBase[1]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921510"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 372 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921511"></a>

## WriteArgs

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 459 · function

```
void WriteArgs(uint WriteIndex,uint AllocatedPageCount)
```

AST · строки 459–465

```
461 Объявляет — const uint VoxelCountPerPage = PageResolution * PageResolution * PageResolution;
462 Объявляет — const uint DispatchCountX = DivideAndRoundUp(VoxelCountPerPage, IndirectGroupSize.x);
463 Объявляет — const uint DispatchCountZ = DivideAndRoundUp(AllocatedPageCount, IndirectGroupSize.z);
464 Вызывает WriteDispatchIndirectArgs(OutIndirectArgsBuffer, WriteIndex, DispatchCountX, 1, DispatchCountZ)
```

<a id="sym-921512"></a>

## WriteArgs

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 473 · prototype

```
WriteArgs(GLOBAL_PAGE_COUNTER_INDEX,PageIndexGlobalCounter[GLOBAL_PAGE_COUNTER_INDEX])
```

Вхождение вызова · строки 473–473

```
473 В теле другой функции вызывается WriteArgs(GLOBAL_PAGE_COUNTER_INDEX, PageIndexGlobalCounter[GLOBAL_PAGE_COUNTER_INDEX]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921513"></a>

## RoundHairVoxelSize

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 541 · function

```
float RoundHairVoxelSize(float In)
```

AST · строки 541–545

```
544 Возвращает floor(In * 1000.f + 0.5f) * 0.001f
```

<a id="sym-921514"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 604 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 604–604

```
604 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921515"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 605 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 605–605

```
605 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921516"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 606 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 606–606

```
606 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921517"></a>

## Print

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 609 · prototype

```
Print(Context,GPUAllocatedPageCount,GPUColor)
```

Вхождение вызова · строки 609–609

```
609 В теле другой функции вызывается Print(Context, GPUAllocatedPageCount, GPUColor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921518"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 610 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 610–610

```
610 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921519"></a>

## Print

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 613 · prototype

```
Print(Context,CPUAllocatedPageCount,CPUColor)
```

Вхождение вызова · строки 613–613

```
613 В теле другой функции вызывается Print(Context, CPUAllocatedPageCount, CPUColor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921520"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 614 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 614–614

```
614 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921521"></a>

## Print

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 617 · prototype

```
Print(Context,CurrVoxelWorldSize,GPUColor)
```

Вхождение вызова · строки 617–617

```
617 В теле другой функции вызывается Print(Context, CurrVoxelWorldSize, GPUColor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921522"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 618 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 618–618

```
618 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921523"></a>

## Print

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 621 · prototype

```
Print(Context,NextVoxelWorldSize,GPUColor)
```

Вхождение вызова · строки 621–621

```
621 В теле другой функции вызывается Print(Context, NextVoxelWorldSize, GPUColor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921524"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 622 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 622–622

```
622 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921525"></a>

## Print

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 625 · prototype

```
Print(Context,CPUMinVoxelWorldSize,CPUColor)
```

Вхождение вызова · строки 625–625

```
625 В теле другой функции вызывается Print(Context, CPUMinVoxelWorldSize, CPUColor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921526"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 626 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 626–626

```
626 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921527"></a>

## Print

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 629 · prototype

```
Print(Context,AdaptiveCorrectionThreshold,CstColor)
```

Вхождение вызова · строки 629–629

```
629 В теле другой функции вызывается Print(Context, AdaptiveCorrectionThreshold, CstColor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921528"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 630 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 630–630

```
630 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921529"></a>

## Print

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 633 · prototype

```
Print(Context,AdaptiveCorrectionSpeed,CstColor)
```

Вхождение вызова · строки 633–633

```
633 В теле другой функции вызывается Print(Context, AdaptiveCorrectionSpeed, CstColor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921530"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 634 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 634–634

```
634 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921531"></a>

## GetHairVoxelJitter

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 667 · function

```
float3 GetHairVoxelJitter(uint2 PixelCoord,uint Seed)
```

AST · строки 667–673

```
669 Возвращает float3( InterleavedGradientNoise(PixelCoord.xy, Seed), InterleavedGradientNoise(PixelCoord.xy, Seed * 117), InterleavedGradientNoise(PixelCoord.xy, Seed * 7901))
```

<a id="sym-921532"></a>

## InterlockedAdd

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 808 · prototype

```
InterlockedAdd(OutPageTexture[VoxelPageCoord],RawData)
```

Вхождение вызова · строки 808–808

```
808 В теле другой функции вызывается InterlockedAdd(OutPageTexture[VoxelPageCoord], RawData). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921533"></a>

## InterlockedOr

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 815 · prototype

```
InterlockedOr(OutPageTexture[VoxelPageCoord],VOXEL_CAST_NO_SHADOW_MASK)
```

Вхождение вызова · строки 815–815

```
815 В теле другой функции вызывается InterlockedOr(OutPageTexture[VoxelPageCoord], VOXEL_CAST_NO_SHADOW_MASK). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921534"></a>

## InterlockedOr

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 909 · prototype

```
InterlockedOr(OutPageTexture[VoxelPageCoord],VOXEL_OPAQUE_ADD)
```

Вхождение вызова · строки 909–909

```
909 В теле другой функции вызывается InterlockedOr(OutPageTexture[VoxelPageCoord], VOXEL_OPAQUE_ADD). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921535"></a>

## ComputeMipDensity

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 1078 · function

```
uint ComputeMipDensity(const uint RawDensity0,const uint RawDensity1,const uint RawDensity2,const uint RawDensity3,const uint RawDensity4,const uint RawDensity5,const uint RawDensity6,const uint RawDensity7)
```

AST · строки 1078–1126

```
1088 Объявляет — const float TotalOpaque = ((RawDensity0 & VOXEL_OPAQUE_MASK) >> VOXEL_OPAQUE_SHIFT) + ((RawDensity1 & VOXEL_OPAQUE_MASK) >> VOXEL_OPAQUE_SHIFT) + ((RawDensity2 & VOXEL_OPAQUE_MASK) >> VOXEL_OPAQUE_SHIFT) + ((RawDensity3 & VOXEL_OPAQUE_MASK) >> VOXEL_OPAQUE_SHIFT) + ((RawDensity4 & VOXEL_OPAQUE_MASK) >> VOXEL_OPAQUE_SHIFT) + ((RawDensity5 & VOXEL_OPAQUE_MASK) >> VOXEL_OPAQUE_SHIFT) + ((RawDensity6 & VOXEL_OPAQUE_MASK) >> VOXEL_OPAQUE_SHIFT) + ((RawDensity7 & VOXEL_OPAQUE_MASK) >> VOXEL_OPAQUE_SHIFT);
1097 Объявляет — const uint OutTotalOpaque = uint(clamp(TotalOpaque / 8.f, TotalOpaque > 0 ? 1 : 0, 0x7F)) << VOXEL_OPAQUE_SHIFT;
1100 Объявляет — const bool bHasShadowCaster = ((RawDensity0 & VOXEL_HAIR_MASK) > 0 && (RawDensity0 & VOXEL_CAST_NO_SHADOW_MASK) == 0) || ((RawDensity1 & VOXEL_HAIR_MASK) > 0 && (RawDensity1 & VOXEL_CAST_NO_SHADOW_MASK) == 0) || ((RawDensity2 & VOXEL_HAIR_MASK) > 0 && (RawDensity2 & VOXEL_CAST_NO_SHADOW_MASK) == 0) || ((RawDensity3 & VOXEL_HAIR_MASK) > 0 && (RawDensity3 & VOXEL_CAST_NO_SHADOW_MASK) == 0) || ((RawDensity4 & VOXEL_HAIR_MASK) > 0 && (RawDensity4 & VOXEL_CAST_NO_SHADOW_MASK) == 0) || ((RawDensity5 & VOXEL_HAIR_MASK) > 0 && (RawDensity5 & VOXEL_CAST_NO_SHADOW_MASK) == 0) || ((RawDensity6 & VOXEL_HAIR_MASK) > 0 && (RawDensity6 & VOXEL_CAST_NO_SHADOW_MASK) == 0) || ((RawDensity7 & VOXEL_HAIR_MASK) > 0 && (RawDensity7 & VOXEL_CAST_NO_SHADOW_MASK) == 0);
1110 Объявляет — uint TotalHair = (RawDensity0 & VOXEL_HAIR_MASK) + (RawDensity1 & VOXEL_HAIR_MASK) + (RawDensity2 & VOXEL_HAIR_MASK) + (RawDensity3 & VOXEL_HAIR_MASK) + (RawDensity4 & VOXEL_HAIR_MASK) + (RawDensity5 & VOXEL_HAIR_MASK) + (RawDensity6 & VOXEL_HAIR_MASK) + (RawDensity7 & VOXEL_HAIR_MASK);
1119 Объявляет — const bool bHasData = TotalHair > 0;
1120 Обновляет TotalHair операцией /= с 8
1125 Возвращает min(uint(VOXEL_HAIR_MASK), bHasData ? max(TotalHair, 1u) : 0u) | OutTotalOpaque | (bHasShadowCaster ? 0u : VOXEL_CAST_NO_SHADOW_MASK)
```

<a id="sym-921536"></a>

## MortonEncode3

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 1144 · function

```
uint MortonEncode3(uint3 Voxel)
```

AST · строки 1144–1147

```
1146 Возвращает MortonCode3(Voxel.x) | MortonCode3(Voxel.y) << 1 | MortonCode3(Voxel.z) << 2
```

<a id="sym-921537"></a>

## MortonDecode3

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 1149 · function

```
uint3 MortonDecode3(uint Morton)
```

AST · строки 1149–1153

```
1151 Объявляет — uint3 Voxel = uint3(ReverseMortonCode3(Morton), ReverseMortonCode3(Morton >> 1), ReverseMortonCode3(Morton >> 2));
1152 Возвращает Voxel
```

<a id="sym-921538"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 1240 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921539"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsVoxelRasterCompute.usf, строка 1264 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921540"></a>

## InitShaderPrintContextUnique

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 38 · function

```
FShaderPrintContext InitShaderPrintContextUnique(bool bActive,uint2 InBaseCoord,uint2 InOffset)
```

AST · строки 38–47

```
40 Объявляет — FShaderPrintContext TmpCtx = InitShaderPrintContext(bActive, uint2(0, 0));
41 Объявляет — uint UniqueOffset;
42 Если (bActive)
44   Вызывает SHADER_PRINT_INTERLOCKEDADD(SHADER_PRINT_RWENTRYBUFFER(TmpCtx, 3) /* Free counter */, 1, UniqueOffset)
46 Возвращает InitShaderPrintContext(bActive, InBaseCoord + InOffset * UniqueOffset)
```

<a id="sym-921541"></a>

## InitShaderPrintContextAtCursorUnique

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 50 · function

```
FShaderPrintContext InitShaderPrintContextAtCursorUnique(uint2 ActiveCoord,uint2 InBaseCoord,uint2 InOffset)
```

AST · строки 50–59

```
52 Объявляет — FShaderPrintContext TmpCtx = InitShaderPrintContextAtCursor(ActiveCoord, uint2(0, 0));
53 Объявляет — uint UniqueOffset;
54 Если (TmpCtx.bIsActive)
56   Вызывает SHADER_PRINT_INTERLOCKEDADD(SHADER_PRINT_RWENTRYBUFFER(TmpCtx, 3) /* Free counter */, 1, UniqueOffset)
58 Возвращает InitShaderPrintContextAtCursor(ActiveCoord, InBaseCoord + InOffset * UniqueOffset)
```

<a id="sym-921542"></a>

## PlotCondition

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 61 · function

```
void PlotCondition(inout FShaderPrintContext Ctx,bool bCondition)
```

AST · строки 61–71

```
63 Если (bCondition)
65   Вызывает Print(Ctx, TEXT("x "), FontGreen)
67 Иначе
69   Вызывает Print(Ctx, TEXT(". "), FontRed)
```

<a id="sym-921543"></a>

## PackR7

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 78 · function

```
uint PackR7(float In)
```

AST · строки 78–78

```
78 Возвращает uint(saturate(In) * 127.f) & 0x7F
```

<a id="sym-921544"></a>

## UnpackR7

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 79 · function

```
float UnpackR7(uint In)
```

AST · строки 79–79

```
79 Возвращает (In&0x7F) / 127.f
```

<a id="sym-921545"></a>

## PackR18

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 80 · function

```
uint PackR18(float In)
```

AST · строки 80–80

```
80 Возвращает uint(saturate(In) * 262143.f) & 0x3FFFF
```

<a id="sym-921546"></a>

## UnpackR18

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 81 · function

```
float UnpackR18(uint In)
```

AST · строки 81–81

```
81 Возвращает (In&0x3FFFF) / 262143.f
```

<a id="sym-921547"></a>

## GetRenderCurveInstanceData

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 99 · function

```
FRenderCurveInstanceData GetRenderCurveInstanceData(uint InPrimitiveIndex)
```

AST · строки 99–120

```
101 Объявляет — FRenderCurveInstanceData Out = (FRenderCurveInstanceData)0;
102 Если (InPrimitiveIndex < Scene.RenderCurve.InstanceCount)
104   Объявляет — const uint4 Packed = Scene.RenderCurve.RenderCurveInstanceData.Load4(InPrimitiveIndex * RENDERCURVE_PRIMITIVE_DATA_STRIDE_IN_BYTES);
105   Записывает в Out.bIsValid значение true
106   Записывает в Out.PersistentPrimitiveIndex значение Packed.x
107   Записывает в Out.InstanceSceneDataOffset значение Packed.y
108   Записывает в Out.ClusterOffset значение Packed.z
109   Записывает в Out.ClusterCount значение Packed.w
111   Объявляет — const FPrimitiveSceneData PrimitiveData = GetPrimitiveData(Out.PersistentPrimitiveIndex);
112   Объявляет — const FInstanceSceneData InstanceData = GetInstanceSceneDataUnchecked(Out.InstanceSceneDataOffset);
114   Записывает в Out.LocalToTranslatedWorld значение DFFastToTranslatedWorld(InstanceData.LocalToWorld, ResolvedView.PreViewTranslation)
115   Записывает в Out.TranslatedWorldBoundCenterAndRadius значение float4(DFFastToTranslatedWorld(PrimitiveData.ObjectWorldPosition, ResolvedView.PreViewTranslation), PrimitiveData.ObjectRadius)
116   Записывает в Out.LocalBoundsCenter значение InstanceData.LocalBoundsCenter
117   Записывает в Out.LocalBoundsExtent значение InstanceData.LocalBoundsExtent
119 Возвращает Out
```

<a id="sym-921548"></a>

## GetClusterHeader

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 136 · function

```
FClusterHeader GetClusterHeader(uint InClusterIndex)
```

AST · строки 136–162

```
138 Объявляет — FClusterHeader Out = (FClusterHeader)0;
139 Если (InClusterIndex < Scene.RenderCurve.ClusterCount)
141   Объявляет — const uint4 Packed0 = Scene.RenderCurve.ClusterData.Load4(InClusterIndex * Scene.RenderCurve.MaxClusterStrideInBytes);
142   Объявляет — const uint4 Packed1 = Scene.RenderCurve.ClusterData.Load4(InClusterIndex * Scene.RenderCurve.MaxClusterStrideInBytes + 16u);
144   Записывает в Out.Center значение asfloat(Packed0.xyz)
145   Записывает в Out.CurvePerCluster значение BitFieldExtractU32(Packed0.w, 8, 0)
146   Записывает в Out.PointPerCurve значение BitFieldExtractU32(Packed0.w, 8, 8)
147   Записывает в Out.CurveCount значение BitFieldExtractU32(Packed0.w, 8, 16)
149   Записывает в Out.MaxLength значение f16tof32(BitFieldExtractU32(Packed1.x, 16, 0))
150   Записывает в Out.MaxRadius значение f16tof32(BitFieldExtractU32(Packed1.x, 16, 16))
152   Записывает в Out.LocalBoundCenter.x значение f16tof32(BitFieldExtractU32(Packed1.y, 16, 0))
153   Записывает в Out.LocalBoundCenter.y значение f16tof32(BitFieldExtractU32(Packed1.y, 16, 16))
154   Записывает в Out.LocalBoundCenter.z значение f16tof32(BitFieldExtractU32(Packed1.z, 16, 0))
155   Записывает в Out.LocalBoundExtent.x значение f16tof32(BitFieldExtractU32(Packed1.z, 16, 16))
156   Записывает в Out.LocalBoundExtent.y значение f16tof32(BitFieldExtractU32(Packed1.w, 16, 0))
157   Записывает в Out.LocalBoundExtent.z значение f16tof32(BitFieldExtractU32(Packed1.w, 16, 16))
159   Обновляет Out.LocalBoundCenter операцией += с Out.Center
161 Возвращает Out
```

<a id="sym-921549"></a>

## UnpackMinMaxZ

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 177 · function

```
FMinMaxZ UnpackMinMaxZ(uint In0,uint In1,float SceneDepthMinZ=0.f)
```

AST · строки 177–189

```
179 Объявляет — const float2 In = float2(asfloat(In0), asfloat(In1));
181 Объявляет — FMinMaxZ Out;
182 Записывает в Out.MinZ значение max(In.x, SceneDepthMinZ)
183 Записывает в Out.MaxZ значение In.y
184 Записывает в Out.Range значение Out.MaxZ - Out.MinZ
185 Записывает в Out.InvRange значение 1.f / max(Out.Range, 1e-5f)
186 Записывает в Out.Offset значение -Out.MinZ * Out.InvRange
187 Записывает в Out.Scale значение Out.InvRange
188 Возвращает Out
```

<a id="sym-921550"></a>

## UnpackCurvePoint

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 202 · function

```
FCurvePoint UnpackCurvePoint(uint2 In,float3 InPositionOffset,float InMaxRadius)
```

AST · строки 202–211

```
204 Объявляет — FCurvePoint Out = (FCurvePoint)0;
205 Записывает в Out.Position значение float3(UnpackFloat2FromUInt(In.x), f16tof32(BitFieldExtractU32(In.y, 16, 0))) + InPositionOffset
206 Записывает в Out.UCoord значение UnpackR8(BitFieldExtractU32(In.y, 8, 16))
207 Записывает в Out.Radius значение UnpackR6(BitFieldExtractU32(In.y, 6, 24)) * InMaxRadius
208 Записывает в Out.bValid значение BitFieldExtractU32(In.y, 1, 30)
210 Возвращает Out
```

<a id="sym-921551"></a>

## GetClusterPoint

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 213 · function

```
FCurvePoint GetClusterPoint(FClusterHeader Header,uint ClusterIndex,uint CurveIndex,uint PointIndex)
```

AST · строки 213–220

```
215 Объявляет — const uint HeaderStride = 32u;
216 Объявляет — const uint PointStride = 8u;
217 Объявляет — const uint PointOffsetInBytes = (Header.CurvePerCluster * PointIndex + CurveIndex) * PointStride;
218 Объявляет — const uint2 Packed = Scene.RenderCurve.ClusterData.Load2(ClusterIndex * Scene.RenderCurve.MaxClusterStrideInBytes + HeaderStride + PointOffsetInBytes);
219 Возвращает UnpackCurvePoint(Packed, Header.Center, Header.MaxRadius)
```

<a id="sym-921552"></a>

## ClipSegment

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 236 · prototype

```
bool ClipSegment(float2 AABBMin,float2 AABBMax,inout float3 P0,inout float3 P1)
```

[Разбор связанной реализации](symbols-0922.md#sym-921564)

<a id="sym-921553"></a>

## PackSegment

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 238 · function

```
FPackedSegmentType PackSegment(uint2 TileCoord,FMinMaxZ MinMaxZ,FSegment In)
```

AST · строки 238–265

```
240 Объявляет — const float2 TileP0 = TileCoord * BIN_TILE_SIZE;
241 Объявляет — const float2 TileP1 = (TileCoord+1) * BIN_TILE_SIZE;
244 Вызывает ClipSegment(TileP0, TileP1, In.P0, In.P1)
247 Записывает в In.P0.xy значение (In.P0.xy - TileP0)
248 Записывает в In.P1.xy значение (In.P1.xy - TileP0)
251 Объявляет — const float2 nP0 = In.P0.xy / BIN_TILE_SIZE;
252 Объявляет — const float2 nP1 = In.P1.xy / BIN_TILE_SIZE;
253 Объявляет — const float nP0z = (In.P0.z - MinMaxZ.MinZ) * MinMaxZ.InvRange;
254 Объявляет — const float nP1z = (In.P1.z - MinMaxZ.MinZ) * MinMaxZ.InvRange;
257 Объявляет — const uint3 QP0 = uint3(PackR7(nP0.x), PackR7(nP0.y), PackR18(nP0z));
258 Объявляет — const uint3 QP1 = uint3(PackR7(nP1.x), PackR7(nP1.y), PackR18(nP1z));
260 Возвращает FPackedSegmentType( QP0.x | (QP0.y<<7) | (QP0.z << 14), QP1.x | (QP1.y<<7) | (QP1.z << 14), PackR10G10B10F(In.Color), 0)
```

<a id="sym-921554"></a>

## UnpackSegment

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 267 · function

```
FSegment UnpackSegment(uint2 TileCoord,FMinMaxZ MinMaxZ,FPackedSegmentType In)
```

AST · строки 267–282

```
269 Объявляет — const float2 TileBase = TileCoord * BIN_TILE_SIZE;
271 Объявляет — FSegment Out;
272 Записывает в Out.P0 значение float3( UnpackR7 (BitFieldExtractU32(In.x, 7, 0)) * BIN_TILE_SIZE + TileBase.x, UnpackR7 (BitFieldExtractU32(In.x, 7, 7)) * BIN_TILE_SIZE + TileBase.y, UnpackR18(BitFieldExtractU32(In.x, 18, 14)) * MinMaxZ.Range + MinMaxZ.MinZ)
276 Записывает в Out.P1 значение float3( UnpackR7 (BitFieldExtractU32(In.y, 7, 0)) * BIN_TILE_SIZE + TileBase.x, UnpackR7 (BitFieldExtractU32(In.y, 7, 7)) * BIN_TILE_SIZE + TileBase.y, UnpackR18(BitFieldExtractU32(In.y, 18, 14)) * MinMaxZ.Range + MinMaxZ.MinZ)
280 Записывает в Out.Color значение UnpackR10G10B10F(In.z)
281 Возвращает Out
```

<a id="sym-921555"></a>

## DDACreateContext

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 298 · function

```
FDDAContext DDACreateContext(float2 RayStart,float2 RayDir)
```

AST · строки 298–309

```
300 Объявляет — const float2 RayDirRcp = 1.0f / RayDir;
302 Объявляет — FDDAContext Context;
303 Записывает в Context.Coord значение floor(RayStart)
304 Записывает в Context.DeltaDist значение abs(RayDirRcp)
305 Записывает в Context.Step значение sign(RayDir)
306 Записывает в Context.SideDist значение (Context.Coord - RayStart + max(Context.Step, 0.0f)) * RayDirRcp
308 Возвращает Context
```

<a id="sym-921556"></a>

## DDAAdvance

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 311 · function

```
void DDAAdvance(inout FDDAContext Context)
```

AST · строки 311–323

```
313 Если (Context.SideDist.x < Context.SideDist.y)
315   Обновляет Context.SideDist.x операцией += с Context.DeltaDist.x
316   Обновляет Context.Coord.x операцией += с Context.Step.x
318 Иначе
320   Обновляет Context.SideDist.y операцией += с Context.DeltaDist.y
321   Обновляет Context.Coord.y операцией += с Context.Step.y
```

<a id="sym-921557"></a>

## GetSegmentBits

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 333 · function

```
uint2 GetSegmentBits(Texture2D<float> InSceneDepthTexture,uint2 InCoordOffset,float2 Pos0,float2 Pos1,float PosZ0,float PosZ1,bool bDepthTestEnable)
```

AST · строки 333–394

```
335 Ветка препроцессора — #if USE_SEGMENT_LUT
336   Обновляет Pos0 операцией *= с BIN_RASTER_INV_SIZE
337   Обновляет Pos1 операцией *= с BIN_RASTER_INV_SIZE
348   Объявляет — const uint2 iPos0 = min(uint2(Pos0 * 16u) * 16u, 0xFF);
349   Объявляет — const uint2 iPos1 = min(uint2(Pos1 * 16u), 0xF);
350   Объявляет — const uint2 Coord = iPos0 + iPos1;
351   Возвращает SegmentLUT[Coord]
352   Ветка препроцессора — #else
353     Объявляет — uint2 Out = 0;
354     Объявляет — FDDAContext DDAContext = DDACreateContext(Pos0.xy, normalize(Pos1.xy - Pos0.xy));
355     Объявляет — const int2 StartCoord = (int2)floor(Pos0.xy);
356     Объявляет — const int2 EndCoord = (int2)floor(Pos1.xy);
357     Цикл — for (int DDAIt = 0; DDAIt < 16u; ++DDAIt)
359       Объявляет — int2 TileCoord = (int2)floor(DDAContext.Coord);
361       Записывает в TileCoord значение clamp(TileCoord, 0, 7)
365       Ветка препроцессора — #if 1
366         Объявляет — const float s = clamp(length(TileCoord - StartCoord) / length(EndCoord - StartCoord), 0, 1);
367         Объявляет — const float SceneDepth = InSceneDepthTexture.Load(uint3(InCoordOffset + TileCoord, 0));
368         Объявляет — const float SegmentDepth = lerp(PosZ0, PosZ1, s);
369         Объявляет — const bool bVisible = bDepthTestEnable ? SegmentDepth > SceneDepth : true;
370         Ветка препроцессора — #else
371           Объявляет — const bool bVisible = true;
373       Если (bVisible)
375         Объявляет — const uint l = TileCoord.x + TileCoord.y * 8u;
376         Если (l < 32u)
378           Обновляет Out.x операцией |= с 1u << l
380         Иначе
382           Обновляет Out.y операцией |= с 1u << (l - 32)
386       Если (all(TileCoord == EndCoord))
388         Выходит из ближайшего цикла или switch — break;
390       Вызывает DDAAdvance(DDAContext)
392     Возвращает Out
```

<a id="sym-921558"></a>

## HZB

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 398 · function

```
bool HZB(FFrustumCullData FrustumCull)
```

AST с фрагментами · строки 398–409

```
400 Объявляет — int4 HZBRect = ResolvedView.ViewRectMinAndSize;
401 Объявляет — FScreenRect Rect = GetScreenRect( HZBRect, FrustumCull, 4 );
402 Объявляет — bool bVisible = true;
403 Объявляет — BRANCH if(!FrustumCull.bCrossesNearPlane)
406 Записывает в bVisible значение IsVisibleHZB(Rect, true)
408 Возвращает bVisible
```

<a id="sym-921559"></a>

## PackDepth

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 413 · function

```
uint2 PackDepth(float2 In)
```

Возвращает результат asuint с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–416

```
415 Возвращает asuint(In)
```

<a id="sym-921560"></a>

## UnpackDepth

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 418 · function

```
float2 UnpackDepth(uint2 In)
```

Возвращает результат asfloat с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–421

```
420 Возвращает asfloat(In)
```

<a id="sym-921561"></a>

## NDCToPixelCoord

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 426 · function

```
float3 NDCToPixelCoord(float4 InDC,uint2 InResolution)
```

AST · строки 426–431

```
428 Объявляет — const float3 NDC = InDC.xyz / InDC.w;
429 Объявляет — float2 UV = NDC.xy * ResolvedView.ScreenPositionScaleBias.xy + ResolvedView.ScreenPositionScaleBias.wz;
430 Возвращает float3(UV * InResolution, NDC.z)
```

<a id="sym-921562"></a>

## BlinnLineClipping

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 434 · function

```
bool BlinnLineClipping(inout float4 P0,inout float4 P1)
```

AST с фрагментами · строки 434–478

```
436 Объявляет — float2 T = float2(0.0f, 1.0f);
437 Объявляет — bool bIsRemoved = P0.w < 0.0f && P1.w < 0.0f;
439 Объявляет — bool bSign = false;
441 Объявляет — UNROLL for (uint PlaneIdx = 0;
442 Операция — PlaneIdx < 6
442 Фрагмент с неоднозначным синтаксисом — ++PlaneIdx)
445 Записывает в bSign значение !bSign
446 Объявляет — const uint CompIdx = PlaneIdx / 2;
447 Объявляет — const float Sign = bSign ? 1.0f : -1.0f;
448 Объявляет — const float WFactor = PlaneIdx != 4 ? 1.0f : 0.0f;
449 Объявляет — const float2 BC = WFactor * float2(P0.w, P1.w) + Sign * float2(P0[CompIdx], P1[CompIdx]);
451 Объявляет — float Num = BC.x;
452 Объявляет — float Denom = BC.x - BC.y;
453 Записывает в bIsRemoved значение bIsRemoved || (BC.x < 0.0f && BC.y < 0.0f)
454 Объявляет — float Alpha = Num / Denom;
459 Если (Denom < 0.0f)
461   Записывает в T.x значение max(T.x, Alpha)
463 Иначе
465   Записывает в T.y значение min(T.y, Alpha)
469 Если (!bIsRemoved)
471   Объявляет — const float4 P0Clipped = lerp(P0, P1, T.x);
472   Объявляет — const float4 P1Clipped = lerp(P0, P1, T.y);
473   Записывает в P0 значение P0Clipped
474   Записывает в P1 значение P1Clipped
477 Возвращает !bIsRemoved
```

<a id="sym-921563"></a>

## InternalClipSegment

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 480 · function

```
bool InternalClipSegment(float2 AABBMin,float2 AABBMax,float2 P0,float2 P1,out float2 T,out bool2 bClipped)
```

AST · строки 480–518

```
482 Записывает в bClipped значение false
483 Записывает в T значение float2(0.0f, 1.0f)
484 Объявляет — const bool bP0Outside = any(P0 < AABBMin) || any(P0 > AABBMax);
485 Объявляет — const bool bP1Outside = any(P1 < AABBMin) || any(P1 > AABBMax);
486 Если (!bP0Outside && !bP1Outside)
488   Возвращает true
491 Объявляет — const float2 Origin = P0;
492 Объявляет — const float2 Dir = P1 - P0;
493 Объявляет — const float2 RcpDir = 1.0f / Dir;
495 Объявляет — const float2 T0 = (AABBMin - Origin) * RcpDir;
496 Объявляет — const float2 T1 = (AABBMax - Origin) * RcpDir;
498 Записывает в T.x значение max(min(T0.x, T1.x), min(T0.y, T1.y))
499 Записывает в T.y значение min(max(T0.x, T1.x), max(T0.y, T1.y))
502 Если (T.y < 0.0f || T.x > T.y || T.x > 1.f)
504   Записывает в bClipped значение true
505   Возвращает false
508 Если (bP0Outside && T.x > 0.0f && T.x < 1.0f)
510   Записывает в bClipped.x значение true
512 Если (bP1Outside && T.y > 0.0f && T.y < 1.0f)
514   Записывает в bClipped.y значение true
517 Возвращает true
```

<a id="sym-921564"></a>

## ClipSegment

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 520 · function

```
bool ClipSegment(float2 AABBMin,float2 AABBMax,inout float3 P0,inout float3 P1)
```

AST · строки 520–548

```
522 Объявляет — float2 T = 0;
523 Объявляет — bool2 bClipped = false;
524 Объявляет — bool bIsValid = InternalClipSegment(AABBMin, AABBMax, P0.xy, P1.xy, T, bClipped);
526 Если (bIsValid)
528   Объявляет — const bool bP0Outside = any(P0.xy < AABBMin) || any(P0.xy > AABBMax);
529   Объявляет — const bool bP1Outside = any(P1.xy < AABBMin) || any(P1.xy > AABBMax);
531   Объявляет — float3 P0New = P0;
532   Объявляет — float3 P1New = P1;
533   Если (bP0Outside && T.x > 0.0f && T.x < 1.0f)
535     Записывает в P0New значение lerp(P0, P1, T.x)
536     Записывает в bClipped.x значение true
538   Если (bP1Outside && T.y > 0.0f && T.y < 1.0f)
540     Записывает в P1New значение lerp(P0, P1, T.y)
541     Записывает в bClipped.y значение true
543   Записывает в P0 значение P0New
544   Записывает в P1 значение P1New
547 Возвращает bIsValid
```

<a id="sym-921565"></a>

## GetCurveColor

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 551 · function

```
float3 GetCurveColor(uint ClusterIndex,uint CurveIndex)
```

AST · строки 551–554

```
553 Возвращает ColorMapViridis(float(ClusterIndex * 64 + CurveIndex) / 2048)
```

<a id="sym-921566"></a>

## LinearTo2D_Bin

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 760 · function

```
uint2 LinearTo2D_Bin(uint In)
```

AST · строки 760–766

```
762 Объявляет — uint2 Out;
763 Записывает в Out.y значение In >> BIN_TILE_SIZE_DIV_AS_SHIFT
764 Записывает в Out.x значение In - Out.y * BIN_TILE_SIZE
765 Возвращает Out
```

<a id="sym-921567"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 777 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921568"></a>

## WaveInterlockedMin

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 788 · prototype

```
WaveInterlockedMin(group_MinDepth,asuint (Depth))
```

[Одноимённые определения макроса](macros.md#macro-2042)

Комментарий исходника

```
Compute furthest depth inside this tile
```

<a id="sym-921569"></a>

## WaveInterlockedMax

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 789 · prototype

```
WaveInterlockedMax(group_MaxDepth,asuint (Depth))
```

[Одноимённые определения макроса](macros.md#macro-2041)

<a id="sym-921570"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 793 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921571"></a>

## StoreTileData

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 818 · function

```
void StoreTileData(RWStructuredBuffer<uint> OutBuffer,uint Index,uint VTEntry,uint Value)
```

AST · строки 818–822

```
820 Объявляет — const uint WriteIndex = Index * VT_SIZE + VTEntry;
821 Записывает в OutBuffer[WriteIndex] значение Value
```

<a id="sym-921572"></a>

## LoadTileData

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 823 · function

```
uint LoadTileData(RWStructuredBuffer<uint> OutBuffer,uint Index,uint VTEntry)
```

AST · строки 823–827

```
825 Объявляет — const uint ReadIndex = Index * VT_SIZE + VTEntry;
826 Возвращает OutBuffer[ReadIndex]
```

<a id="sym-921573"></a>

## LoadTileData

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 828 · function

```
uint LoadTileData(StructuredBuffer<uint> OutBuffer,uint Index,uint VTEntry)
```

AST · строки 828–832

```
830 Объявляет — const uint ReadIndex = Index * VT_SIZE + VTEntry;
831 Возвращает OutBuffer[ReadIndex]
```

<a id="sym-921574"></a>

## BinCluster

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 880 · function

```
void BinCluster(FClusterHeader ClusterHeader,uint BinnerIndex,uint ClusterIndex,uint CurveIt,uint PointIt0,uint PointIt1,float4x4 LocalToClip,uint GroupThreadID,inout FDebug Debug)
```

AST с фрагментами · строки 880–1115

```
896 Ветка препроцессора — #if PERMUTATION_DEBUG
897   Объявляет — FShaderPrintContext CtxU = InitShaderPrintContext(true, uint2(500 + CurveIt * 10, 200 + PointIt0 * 10));
900 Объявляет — bool bValid = false;
901 Объявляет — float3 SP0 = 0;
902 Объявляет — float3 SP1 = 0;
903 Если (PointIt1 < ClusterHeader.PointPerCurve)
905   Объявляет — const FCurvePoint Point0 = GetClusterPoint(ClusterHeader, ClusterIndex, CurveIt, PointIt0);
906   Объявляет — const FCurvePoint Point1 = GetClusterPoint(ClusterHeader, ClusterIndex, CurveIt, PointIt1);
907   Если (Point0.bValid && Point1.bValid)
909     Объявляет — float4 ClipPosition0 = mul(float4(Point0.Position, 1), LocalToClip);
910     Объявляет — float4 ClipPosition1 = mul(float4(Point1.Position, 1), LocalToClip);
913     Записывает в bValid значение true
914     Ветка препроцессора — #if 1
915       Записывает в bValid значение BlinnLineClipping(ClipPosition0, ClipPosition1)
917     Записывает в SP0 значение NDCToPixelCoord(ClipPosition0, Resolution)
918     Записывает в SP1 значение NDCToPixelCoord(ClipPosition1, Resolution)
920     Ветка препроцессора — #if PERMUTATION_DEBUG
921       Если (0)
923         Объявляет — FShaderPrintContext Ctx = InitShaderPrintContext(Debug.GroupID == 0, uint2(0, 0));
924         Вызывает AddLineSS(Ctx, SP0.xy, SP1.xy, ColorGreen, ColorBlue)
929 Ветка препроцессора — #if PERMUTATION_DEBUG
934 Если (GroupThreadID == 0)
936   Записывает в group_TilesToAllocateCount значение 0
938 Вызывает GroupMemoryBarrierWithGroupSync()
941 Объявляет — const float MinZ = min(SP0.z, SP1.z);
942 Объявляет — const float2 TileCoord0 = SP0.xy / BIN_TILE_SIZE;
943 Объявляет — const float2 TileCoord1 = SP1.xy / BIN_TILE_SIZE;
944 Если (bValid)
946   Объявляет — FDDAContext DDAContext = DDACreateContext(TileCoord0.xy, normalize(TileCoord1.xy - TileCoord0.xy));
947   Объявляет — const int2 EndCoord = (int2)floor(TileCoord1.xy);
949   Цикл — for (int DDAIt = 0; DDAIt < DDA_MAX_ITERATIONS; ++DDAIt)
951     Объявляет — uint DebugInsertMode = 0;
952     Объявляет — const int2 TileCoord = (int2)floor(DDAContext.Coord);
953     Объявляет — BRANCH if (MinZ >= UnpackDepth(SceneTileDepthTexture[TileCoord]).x) // Inverse-Z
957     Объявляет — uint OldTileSegmentCount;
958     Вызывает InterlockedAdd(RWTileSegmentCount[uint3(TileCoord, BinnerIndex)], 1, OldTileSegmentCount)
959     Записывает в DebugInsertMode значение 1
962     Объявляет — BRANCH if ((OldTileSegmentCount % 1024) == 0)
965     Объявляет — uint WritePos;
966     Вызывает InterlockedAdd(group_TilesToAllocateCount, 1, WritePos)
967     Если (WritePos < MAX_TILES_TO_ALLOCATE)
969       Записывает в group_TilesToAllocate[WritePos] значение PackTileCoord8bits(TileCoord)
970       Записывает в DebugInsertMode значение 2
975     Ветка препроцессора — #if PERMUTATION_DEBUG
976       Если (0)
978         Объявляет — float4 DebugColor;
979         Объявляет — FShaderPrintContext Ctx = InitShaderPrintContext(Debug.GroupID == 0/* && GroupThreadID == 0*/, uint2(0, 0));
980         Если (DebugInsertMode == 0)
980           Записывает в DebugColor значение ColorRed
981         Если (DebugInsertMode == 1)
981           Записывает в DebugColor значение ColorGreen
982         Если (DebugInsertMode == 2)
982           Записывает в DebugColor значение ColorYellow
983         Вызывает AddFilledQuadSS(Ctx, TileCoord * BIN_TILE_SIZE, (TileCoord + 1) * BIN_TILE_SIZE, float4(DebugColor.xyz, 0.01f))
984         Вызывает AddQuadSS(Ctx, TileCoord * BIN_TILE_SIZE, (TileCoord + 1) * BIN_TILE_SIZE, DebugColor)
988     Если (all(TileCoord == EndCoord))
990       Выходит из ближайшего цикла или switch — break;
993     Вызывает DDAAdvance(DDAContext)
997 Вызывает GroupMemoryBarrierWithGroupSync()
1004 Объявляет — const uint SegmentCountLayerIdx = BinnerIndex;
1005 Объявляет — const uint TmpSegmentCountLayerIdx = BinnerIndex + NumBinners * 1;
1006 Объявляет — const uint TileAllocInfoLayerIdx = BinnerIndex + NumBinners * 2;
1008 Объявляет — const uint TilesToAllocateCount = min(MAX_TILES_TO_ALLOCATE, group_TilesToAllocateCount);
1014 Цикл — for (uint TileIdx = GroupThreadID; TileIdx < TilesToAllocateCount; TileIdx += THREADGROUP_SIZE) //for (uint TileIdx = 0; TileIdx < TilesToAllocateCount; TileIdx++)
1019   Объявляет — const uint PackedTileCoord = group_TilesToAllocate[TileIdx];
1020   Объявляет — const uint2 TileCoord = UnpackTileCoord8bits(PackedTileCoord);
1022   Объявляет — const uint TotalNewWriteCount = RWTileSegmentCount[uint3(TileCoord, SegmentCountLayerIdx)];
1023   Объявляет — const uint TotalOldWriteCount = RWTileSegmentCount[uint3(TileCoord, TmpSegmentCountLayerIdx)];
1025   Объявляет — uint NewTileIndex;
1026   Вызывает WaveInterlockedAddScalar_(RWTileDataAllocatedCount[0], 1, NewTileIndex)
1027   Если (NewTileIndex < MaxTileDataCount)
1029     Вызывает StoreTileData(RWTileData, NewTileIndex, VT_Coord, PackedTileCoord)
1031     Вызывает StoreTileData(RWTileData, NewTileIndex, VT_MinWriteIndex, TotalNewWriteCount & ~1023u)
1033     Объявляет — const uint PrevTileIndex = (RWTileSegmentCount[uint3(TileCoord, TileAllocInfoLayerIdx)] & 0xffff);
1034     Если (TotalOldWriteCount > 0)
1036       Вызывает StoreTileData(RWTileData, PrevTileIndex, VT_PrimCount, 1024)
1039     Записывает в RWTileSegmentCount[uint3(TileCoord, TileAllocInfoLayerIdx)] значение (PrevTileIndex << 16) | (NewTileIndex & 0xffff)
1045 Ветка препроцессора — #if PERMUTATION_DEBUG
1046   Если (0)
1049     Вызывает PrintLineN(Debug.Ctx, Debug.GroupID)
1050     Вызывает PrintLineN(Debug.Ctx, TilesToAllocateCount)
1051     Цикл — for (uint TileIdx = 0; TileIdx < TilesToAllocateCount; TileIdx++)
1053       Объявляет — const uint PackedTileCoord = group_TilesToAllocate[TileIdx];
1054       Объявляет — const uint2 TileCoord = UnpackTileCoord8bits(PackedTileCoord);
1055       Вызывает PrintLineN(Debug.Ctx, TileCoord)
1056       Вызывает AddQuadSS(Debug.Ctx, TileCoord * BIN_TILE_SIZE, (TileCoord + 1) * BIN_TILE_SIZE, ColorGreen)
1061 Вызывает GroupMemoryBarrierWithGroupSync()
1064 Объявляет — const FMinMaxZ MinMaxZ = UnpackMinMaxZ(ViewMinMaxZ[0], ViewMinMaxZ[1]);
1065 Если (bValid)
1067   Объявляет — FDDAContext DDAContext = DDACreateContext(TileCoord0, normalize(TileCoord1 - TileCoord0));
1068   Объявляет — const int2 EndCoord = (int2)floor(TileCoord1);
1070   Цикл — for (int DDAIt = 0; DDAIt < DDA_MAX_ITERATIONS; ++DDAIt)
1072     Объявляет — const int2 TileCoord = (int2)floor(DDAContext.Coord);
1074     Объявляет — BRANCH if (MinZ >= UnpackDepth(SceneTileDepthTexture[TileCoord]).x) // Inverse-Z
1077     Объявляет — const uint PackedTiles = RWTileSegmentCount[uint3(TileCoord, TileAllocInfoLayerIdx)];
1078     Объявляет — const uint CurTile = BitFieldExtractU32(PackedTiles, 16, 0);
1079     Объявляет — const uint PrevTile = BitFieldExtractU32(PackedTiles, 16, 16);
1082     Объявляет — uint OldTileSegmentCount;
1083     Вызывает InterlockedAdd(RWTileSegmentCount[uint3(TileCoord, TmpSegmentCountLayerIdx)], 1, OldTileSegmentCount)
1085     Объявляет — const bool bWriteToCurTile = OldTileSegmentCount >= LoadTileData(RWTileData, CurTile, VT_MinWriteIndex);
1086     Объявляет — const uint LocalWritePos = OldTileSegmentCount % 1024;
1087     Объявляет — const uint WritePos = (bWriteToCurTile ? CurTile : PrevTile) * 1024 + LocalWritePos;
1089     Если (WritePos < MaxSegmentDataCount)
1091       Объявляет — FSegment Segment;
1092       Записывает в Segment.P0 значение SP0
1093       Записывает в Segment.P1 значение SP1
1094       Записывает в Segment.Color значение GetCurveColor(ClusterIndex, CurveIt)
1095       Записывает в RWSegmentData[WritePos] значение PackSegment(TileCoord, MinMaxZ, Segment)
1097     Вложенное определение — BRANCH
1107     Если (all(TileCoord == EndCoord))
1109       Выходит из ближайшего цикла или switch — break;
1112     Вызывает DDAAdvance(DDAContext)
```

<a id="sym-921575"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1155 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921576"></a>

## BinCluster

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1162 · prototype

```
BinCluster(group_ClusterHeader,BinnerIndex,group_ClusterIndex,CurveIt,PointIt0,PointIt1,group_LocalToClip,GroupThread1D,Debug)
```

Вхождение вызова · строки 1162–1162

```
1162 В теле другой функции вызывается BinCluster(group_ClusterHeader, BinnerIndex, group_ClusterIndex, CurveIt, PointIt0, PointIt1, group_LocalToClip, GroupThread1D, Debug). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921577"></a>

## PackRasterWork

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1183 · function

```
uint2 PackRasterWork(FRasterWork In)
```

AST · строки 1183–1186

```
1185 Возвращает uint2(In.ZBinOffset, (PackTileCoord8bits(In.TileCoord)<<16u) | (In.ZBinCount & 0xFFFF))
```

<a id="sym-921578"></a>

## UnpackRasterWork

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1188 · function

```
FRasterWork UnpackRasterWork(uint2 In)
```

AST · строки 1188–1195

```
1190 Объявляет — FRasterWork Out;
1191 Записывает в Out.ZBinOffset значение In.x
1192 Записывает в Out.ZBinCount значение In.y & 0xFFFF
1193 Записывает в Out.TileCoord значение UnpackTileCoord8bits(In.y >> 16u)
1194 Возвращает Out
```

<a id="sym-921579"></a>

## PackZBin

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1206 · function

```
uint2 PackZBin(FZBin In)
```

AST · строки 1206–1209

```
1208 Возвращает uint2(In.PrimOffset, (In.BinZIndex & 0x3FF) | (In.PrimCount<<10))
```

<a id="sym-921580"></a>

## UnpackZBin

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1211 · function

```
FZBin UnpackZBin(uint2 In)
```

AST · строки 1211–1218

```
1213 Объявляет — FZBin Out;
1214 Записывает в Out.PrimOffset значение In.x
1215 Записывает в Out.PrimCount значение In.y >> 10
1216 Записывает в Out.BinZIndex значение In.y & 0x3FF
1217 Возвращает Out
```

<a id="sym-921581"></a>

## GetZBinIndex

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1268 · function

```
uint GetZBinIndex(float InDepth,FMinMaxZ InMinMaxZ)
```

AST · строки 1268–1273

```
1271 Объявляет — const uint DepthIt = clamp(saturate(InDepth * InMinMaxZ.Scale + InMinMaxZ.Offset) * COMPACTION_DEPTH_BUCKET, 0, COMPACTION_DEPTH_BUCKET - 1);
1272 Возвращает (COMPACTION_DEPTH_BUCKET - 1) - DepthIt
```

<a id="sym-921582"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1301 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921583"></a>

## WaveInterlockedAdd

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1330 · prototype

```
WaveInterlockedAdd(group_TilePrimCount,LocalPrimCount)
```

[Одноимённые определения макроса](macros.md#macro-2038)

Употребления имени в той же области · [строка 331](symbols-0926.md#sym-925377) · [строка 555](symbols-0926.md#sym-925425) · [строка 875](symbols-0926.md#sym-925543)

<a id="sym-921584"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1333 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921585"></a>

## InterlockedAdd

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1344 · prototype

```
InterlockedAdd(RWZBinSegmentAllocatedCount[0],group_TilePrimCount,group_TilePrimOffset)
```

Вхождение вызова · строки 1344–1344

```
1344 В теле другой функции вызывается InterlockedAdd(RWZBinSegmentAllocatedCount[0], group_TilePrimCount, group_TilePrimOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921586"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1346 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921587"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1350 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 1350–1350

```
1350 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921588"></a>

## PrintLineN

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1351 · prototype

```
PrintLineN(Ctx,TotalPrimCount)
```

[Одноимённые определения макроса](macros.md#macro-1683)

Употребления имени в той же области · [строка 1049](symbols-0922.md#sym-921574) · [строка 1664](symbols-0922.md#sym-921601) · [строка 1762](symbols-0927.md#sym-926488) · [строка 248](symbols-0930.md#sym-929427)

<a id="sym-921589"></a>

## PrintLineN

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1352 · prototype

```
PrintLineN(Ctx,SceneMinZ)
```

[Одноимённые определения макроса](macros.md#macro-1683)

Употребления имени в той же области · [строка 1049](symbols-0922.md#sym-921574) · [строка 1664](symbols-0922.md#sym-921601) · [строка 1762](symbols-0927.md#sym-926488) · [строка 248](symbols-0930.md#sym-929427)

<a id="sym-921590"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1355 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 1355–1355

```
1355 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921591"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1379 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921592"></a>

## InterlockedAdd

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1434 · prototype

```
InterlockedAdd(RWZBinDataAllocatedCount[0],ZBinAllocatedCount,ZBinOffset_Global)
```

Вхождение вызова · строки 1434–1434

```
1434 В теле другой функции вызывается InterlockedAdd(RWZBinDataAllocatedCount[0], ZBinAllocatedCount, ZBinOffset_Global). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921593"></a>

## PrintLineN

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1445 · prototype

```
PrintLineN(Ctx,It)
```

[Одноимённые определения макроса](macros.md#macro-1683)

Употребления имени в той же области · [строка 1049](symbols-0922.md#sym-921574) · [строка 1664](symbols-0922.md#sym-921601) · [строка 1762](symbols-0927.md#sym-926488) · [строка 248](symbols-0930.md#sym-929427)

<a id="sym-921594"></a>

## PrintLineN

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1446 · prototype

```
PrintLineN(Ctx,SegmentOffset)
```

[Одноимённые определения макроса](macros.md#macro-1683)

Употребления имени в той же области · [строка 1049](symbols-0922.md#sym-921574) · [строка 1664](symbols-0922.md#sym-921601) · [строка 1762](symbols-0927.md#sym-926488) · [строка 248](symbols-0930.md#sym-929427)

<a id="sym-921595"></a>

## PrintLineN

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1447 · prototype

```
PrintLineN(Ctx,SegmentCount)
```

[Одноимённые определения макроса](macros.md#macro-1683)

Употребления имени в той же области · [строка 1049](symbols-0922.md#sym-921574) · [строка 1664](symbols-0922.md#sym-921601) · [строка 1762](symbols-0927.md#sym-926488) · [строка 248](symbols-0930.md#sym-929427)

<a id="sym-921596"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1448 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 1448–1448

```
1448 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921597"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1473 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921598"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1481 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921599"></a>

## DrawBitLine

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1627 · function

```
void DrawBitLine(RWTexture2D<float4> Out,uint2 OutResolution,uint2 OutBaseCoord,uint2 In)
```

AST · строки 1627–1641

```
1629 Цикл — for (uint y=0;y<8; ++y)
1630   Цикл — for (uint x=0;x<8; ++x)
1632     Объявляет — const uint l = x + y * 8;
1633     Объявляет — const uint b = l<32u ? ((In.x>>l)&0x1) : ((In.y>>(l-32u))&0x1);
1634     Если (b > 0)
1636       Объявляет — const uint2 OutCoord = OutBaseCoord + uint2(x, y);
1637       Если (all(OutCoord < OutResolution))
1638         Записывает в Out[OutCoord] значение float4(0,1,0,1)
```

<a id="sym-921600"></a>

## PlotRasterTileCoverage

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1643 · function

```
void PlotRasterTileCoverage(inout FShaderPrintContext Ctx,uint RasterTile1d)
```

AST · строки 1643–1660

```
1644 Пустое тело функции.
```

<a id="sym-921601"></a>

## PlotWorkInfo

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1662 · function

```
void PlotWorkInfo(inout FShaderPrintContext Ctx,FCoord InCoord)
```

AST · строки 1662–1676

```
1664 Вызывает PrintLineN(Ctx, group_Work.TileCoord)
1665 Вызывает PrintLineN(Ctx, group_Work.ZBinOffset)
1667 Вызывает Print(Ctx, TEXT("ZBinCount :"), FontRed)
1667 Вызывает Print(Ctx, group_Work.ZBinCount, FontRed)
1667 Вызывает Newline(Ctx)
1668 Вызывает Newline(Ctx)
1670 Вызывает PrintLineN(Ctx, InCoord.Bin.Tile)
1671 Вызывает PrintLineN(Ctx, InCoord.Bin.Thread)
1672 Вызывает PrintLineN(Ctx, InCoord.Raster.Tile)
1673 Вызывает PrintLineN(Ctx, InCoord.Raster.Thread)
1674 Вызывает PrintLineN(Ctx, InCoord.Out.PixelCoord)
1675 Вызывает Newline(Ctx)
```

<a id="sym-921602"></a>

## PlotRasterTileAABB

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1678 · function

```
void PlotRasterTileAABB(inout FShaderPrintContext Ctx,FCoord InCoord)
```

AST · строки 1678–1683

```
1680 Объявляет — const float2 AABBMin = InCoord.Bin.Tile * BIN_TILE_SIZE + InCoord.Raster.Tile * RASTER_TILE_SIZE;
1681 Объявляет — const float2 AABBMax = InCoord.Bin.Tile * BIN_TILE_SIZE + (InCoord.Raster.Tile+1) * RASTER_TILE_SIZE;
1682 Вызывает AddQuadSS(Ctx, AABBMin, AABBMax, ColorRed)
```

<a id="sym-921603"></a>

## PlotUnclippedSegment

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1685 · function

```
void PlotUnclippedSegment(FCoord InCoord,uint SegIt,FMinMaxZ MinMaxZ)
```

AST · строки 1685–1690

```
1687 Объявляет — const FSegment Segment = UnpackSegment(InCoord.Bin.Tile, MinMaxZ, group_PackedSegments[SegIt]);
1688 Объявляет — FShaderPrintContext CtxD = InitShaderPrintContext(true, 0);
1689 Вызывает AddLineSS(CtxD, Segment.P0.xy, Segment.P1.xy, ColorPurple)
```

<a id="sym-921604"></a>

## GetShaderPrintContextPerRasterThread

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1692 · function

```
FShaderPrintContext GetShaderPrintContextPerRasterThread(FCoord Coord)
```

AST · строки 1692–1698

```
1694 Объявляет — const float2 AABBMin = Coord.Bin.Tile * BIN_TILE_SIZE + Coord.Raster.Tile * RASTER_TILE_SIZE;
1695 Объявляет — const float2 AABBMax = Coord.Bin.Tile * BIN_TILE_SIZE + (Coord.Raster.Tile+1) * RASTER_TILE_SIZE;
1696 Объявляет — const uint2 CursorCoord = GetCursorPos();
1697 Возвращает InitShaderPrintContext(all(CursorCoord >= AABBMin) && all(CursorCoord < AABBMax), uint2(450, 450) + Coord.Raster.Thread * 20)
```

<a id="sym-921605"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1745 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921606"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1766 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921607"></a>

## WaveInterlockedMax

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1812 · prototype

```
WaveInterlockedMax(group_SceneMaxZ[Coord.Raster.Tile1d],asuint (SceneDepth))
```

[Одноимённые определения макроса](macros.md#macro-2041)

<a id="sym-921608"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1815 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921609"></a>

## PlotWorkInfo

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1822 · prototype

```
PlotWorkInfo(Ctx,Coord)
```

Реализация для этой записи пока не установлена.

<a id="sym-921610"></a>

## PrintLineN

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1823 · prototype

```
PrintLineN(Ctx,group_WorkFetchIndex)
```

[Одноимённые определения макроса](macros.md#macro-1683)

Употребления имени в той же области · [строка 1049](symbols-0922.md#sym-921574) · [строка 1664](symbols-0922.md#sym-921601) · [строка 1762](symbols-0927.md#sym-926488) · [строка 248](symbols-0930.md#sym-929427)

<a id="sym-921611"></a>

## PrintLineN

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1824 · prototype

```
PrintLineN(Ctx,IterationIt)
```

[Одноимённые определения макроса](macros.md#macro-1683)

Употребления имени в той же области · [строка 1049](symbols-0922.md#sym-921574) · [строка 1664](symbols-0922.md#sym-921601) · [строка 1762](symbols-0927.md#sym-926488) · [строка 248](symbols-0930.md#sym-929427)

<a id="sym-921612"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1826 · prototype

```
Newline(Ctx)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1957](symbols-0921.md#sym-920633) · [строка 241](symbols-0921.md#sym-920777) · [строка 1096](symbols-0921.md#sym-920888) · [строка 1144](symbols-0921.md#sym-920890)

<a id="sym-921613"></a>

## PrintLineN

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1827 · prototype

```
PrintLineN(Ctx,DispatchThreadID)
```

[Одноимённые определения макроса](macros.md#macro-1683)

Употребления имени в той же области · [строка 1049](symbols-0922.md#sym-921574) · [строка 1664](symbols-0922.md#sym-921601) · [строка 1762](symbols-0927.md#sym-926488) · [строка 248](symbols-0930.md#sym-929427)

<a id="sym-921614"></a>

## PrintLineN

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1828 · prototype

```
PrintLineN(Ctx,GroupThread1D)
```

[Одноимённые определения макроса](macros.md#macro-1683)

Употребления имени в той же области · [строка 1049](symbols-0922.md#sym-921574) · [строка 1664](symbols-0922.md#sym-921601) · [строка 1762](symbols-0927.md#sym-926488) · [строка 248](symbols-0930.md#sym-929427)

<a id="sym-921615"></a>

## PrintLineN

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1829 · prototype

```
PrintLineN(Ctx,GroupID)
```

[Одноимённые определения макроса](macros.md#macro-1683)

Употребления имени в той же области · [строка 1049](symbols-0922.md#sym-921574) · [строка 1664](symbols-0922.md#sym-921601) · [строка 1762](symbols-0927.md#sym-926488) · [строка 248](symbols-0930.md#sym-929427)

<a id="sym-921616"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1830 · prototype

```
Newline(Ctx)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1957](symbols-0921.md#sym-920633) · [строка 241](symbols-0921.md#sym-920777) · [строка 1096](symbols-0921.md#sym-920888) · [строка 1144](symbols-0921.md#sym-920890)

<a id="sym-921617"></a>

## Print

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1851 · prototype

```
Print(Ctx,ZBinIt,FontOrange)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-921618"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1851 · prototype

```
Newline(Ctx)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1957](symbols-0921.md#sym-920633) · [строка 241](symbols-0921.md#sym-920777) · [строка 1096](symbols-0921.md#sym-920888) · [строка 1144](symbols-0921.md#sym-920890)

<a id="sym-921619"></a>

## PrintLineN

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1852 · prototype

```
PrintLineN(Ctx,group_WorkFetchIndex)
```

[Одноимённые определения макроса](macros.md#macro-1683)

Употребления имени в той же области · [строка 1049](symbols-0922.md#sym-921574) · [строка 1664](symbols-0922.md#sym-921601) · [строка 1762](symbols-0927.md#sym-926488) · [строка 248](symbols-0930.md#sym-929427)

<a id="sym-921620"></a>

## PrintLineN

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1853 · prototype

```
PrintLineN(Ctx,IterationIt)
```

[Одноимённые определения макроса](macros.md#macro-1683)

Употребления имени в той же области · [строка 1049](symbols-0922.md#sym-921574) · [строка 1664](symbols-0922.md#sym-921601) · [строка 1762](symbols-0927.md#sym-926488) · [строка 248](symbols-0930.md#sym-929427)

<a id="sym-921621"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1854 · prototype

```
Newline(Ctx)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1957](symbols-0921.md#sym-920633) · [строка 241](symbols-0921.md#sym-920777) · [строка 1096](symbols-0921.md#sym-920888) · [строка 1144](symbols-0921.md#sym-920890)

<a id="sym-921622"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1872 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921623"></a>

## PrintLineN

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1875 · prototype

```
PrintLineN(Ctx,SegmentOffset)
```

[Одноимённые определения макроса](macros.md#macro-1683)

Употребления имени в той же области · [строка 1049](symbols-0922.md#sym-921574) · [строка 1664](symbols-0922.md#sym-921601) · [строка 1762](symbols-0927.md#sym-926488) · [строка 248](symbols-0930.md#sym-929427)

<a id="sym-921624"></a>

## PrintLineN

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1876 · prototype

```
PrintLineN(Ctx,SegmentCount)
```

[Одноимённые определения макроса](macros.md#macro-1683)

Употребления имени в той же области · [строка 1049](symbols-0922.md#sym-921574) · [строка 1664](symbols-0922.md#sym-921601) · [строка 1762](symbols-0927.md#sym-926488) · [строка 248](symbols-0930.md#sym-929427)

<a id="sym-921625"></a>

## PrintLineN

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1878 · prototype

```
PrintLineN(Ctx,ActualNumSegmentToLoad)
```

[Одноимённые определения макроса](macros.md#macro-1683)

Употребления имени в той же области · [строка 1049](symbols-0922.md#sym-921574) · [строка 1664](symbols-0922.md#sym-921601) · [строка 1762](symbols-0927.md#sym-926488) · [строка 248](symbols-0930.md#sym-929427)

<a id="sym-921626"></a>

## AddQuadSS

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1908 · prototype

```
AddQuadSS(Ctx,GlobalRasterTileAABBMin,GlobalRasterTileAABBMax,ColorYellow)
```

Употребления имени в той же области · [строка 1989](symbols-0921.md#sym-920945) · [строка 2010](symbols-0921.md#sym-920946) · [строка 1505](symbols-0922.md#sym-921353) · [строка 1530](symbols-0922.md#sym-921354)

Комментарий исходника

```
PrintLineN(Ctx, GlobalRasterTileAABBMin);
PrintLineN(Ctx, GlobalRasterTileAABBMax);
```

<a id="sym-921627"></a>

## AddQuadSS

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 1946 · prototype

```
AddQuadSS(CtxD,GlobalRasterTileAABBMin,GlobalRasterTileAABBMax,ColorOrange)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1989](symbols-0921.md#sym-920945) · [строка 2010](symbols-0921.md#sym-920946) · [строка 1505](symbols-0922.md#sym-921353) · [строка 1530](symbols-0922.md#sym-921354)

<a id="sym-921628"></a>

## PrintLineN

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2025 · prototype

```
PrintLineN(Ctx,OutTransmittance)
```

[Одноимённые определения макроса](macros.md#macro-1683)

Употребления имени в той же области · [строка 1049](symbols-0922.md#sym-921574) · [строка 1664](symbols-0922.md#sym-921601) · [строка 1762](symbols-0927.md#sym-926488) · [строка 248](symbols-0930.md#sym-929427)

Комментарий исходника

```
AddQuadSS(CtxD, GlobalRasterTileAABBMin, GlobalRasterTileAABBMax, float4(TileColor,1));
```

<a id="sym-921629"></a>

## PrintLine

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2026 · prototype

```
PrintLine(Ctx,SegOffset)
```

[Одноимённые определения макроса](macros.md#macro-1682)

<a id="sym-921630"></a>

## PrintLineN

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2026 · prototype

```
PrintLineN(Ctx,SegmentCount)
```

[Одноимённые определения макроса](macros.md#macro-1683)

Употребления имени в той же области · [строка 1049](symbols-0922.md#sym-921574) · [строка 1664](symbols-0922.md#sym-921601) · [строка 1762](symbols-0927.md#sym-926488) · [строка 248](symbols-0930.md#sym-929427)

<a id="sym-921631"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2035 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921632"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2039 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-921633"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2042 · prototype

```
Newline(Ctx)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1957](symbols-0921.md#sym-920633) · [строка 241](symbols-0921.md#sym-920777) · [строка 1096](symbols-0921.md#sym-920888) · [строка 1144](symbols-0921.md#sym-920890)

<a id="sym-921634"></a>

## PrintLineN

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2043 · prototype

```
PrintLineN(Ctx,OutColor)
```

[Одноимённые определения макроса](macros.md#macro-1683)

Употребления имени в той же области · [строка 1049](symbols-0922.md#sym-921574) · [строка 1664](symbols-0922.md#sym-921601) · [строка 1762](symbols-0927.md#sym-926488) · [строка 248](symbols-0930.md#sym-929427)

<a id="sym-921635"></a>

## PrintLineN

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2044 · prototype

```
PrintLineN(Ctx,OutTransmittance)
```

[Одноимённые определения макроса](macros.md#macro-1683)

Употребления имени в той же области · [строка 1049](symbols-0922.md#sym-921574) · [строка 1664](symbols-0922.md#sym-921601) · [строка 1762](symbols-0927.md#sym-926488) · [строка 248](symbols-0930.md#sym-929427)

<a id="sym-921636"></a>

## PrintRatio

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2091 · function

```
void PrintRatio(inout FShaderPrintContext Ctx,uint In,uint InMax,uint InDigit)
```

AST · строки 2091–2094

```
2093 Вызывает Print(Ctx, In, Select(In <= InMax, FontYellow, FontRed), InDigit,0)
2093 Вызывает Print(Ctx, TEXT("/"), FontWhite)
2093 Вызывает Print(Ctx, InMax, FontYellow, InDigit,0)
```

<a id="sym-921637"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2117 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2117–2117

```
2117 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921638"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2118 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2118–2118

```
2118 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921639"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2120 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2120–2120

```
2120 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921640"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2121 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2121–2121

```
2121 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921641"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2122 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2122–2122

```
2122 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921642"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2123 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2123–2123

```
2123 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921643"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2124 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2124–2124

```
2124 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921644"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2126 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2126–2126

```
2126 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921645"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2127 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2127–2127

```
2127 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921646"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2128 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2128–2128

```
2128 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921647"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2129 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2129–2129

```
2129 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921648"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2132 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2132–2132

```
2132 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921649"></a>

## Print

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2133 · prototype

```
Print(Ctx,MaxSegmentDataCount,FontYellow)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-921650"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2133 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2133–2133

```
2133 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921651"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2134 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2134–2134

```
2134 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921652"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2135 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2135–2135

```
2135 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921653"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2136 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2136–2136

```
2136 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921654"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2138 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2138–2138

```
2138 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921655"></a>

## Print

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2139 · prototype

```
Print(Ctx,NumBinners,FontYellow)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-921656"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2139 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2139–2139

```
2139 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921657"></a>

## Print

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2140 · prototype

```
Print(Ctx,uint (BIN_TILE_SIZE),FontYellow)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-921658"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2140 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2140–2140

```
2140 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921659"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2141 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2141–2141

```
2141 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921660"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2142 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2142–2142

```
2142 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921661"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2143 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2143–2143

```
2143 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921662"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2145 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2145–2145

```
2145 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921663"></a>

## Print

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2146 · prototype

```
Print(Ctx,NumRasterizers,FontYellow)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-921664"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2146 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2146–2146

```
2146 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921665"></a>

## Print

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2147 · prototype

```
Print(Ctx,uint (RASTER_TILE_SIZE),FontYellow)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-921666"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2147 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2147–2147

```
2147 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921667"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2148 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2148–2148

```
2148 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921668"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2149 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2149–2149

```
2149 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921669"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2150 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2150–2150

```
2150 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921670"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2151 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2151–2151

```
2151 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921671"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2154 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2154–2154

```
2154 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921672"></a>

## Print

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2155 · prototype

```
Print(Ctx,TotalBufferMemoryInMBytes,FontYellow)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-921673"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2155 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2155–2155

```
2155 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921674"></a>

## Print

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2156 · prototype

```
Print(Ctx,TotalTextureMemoryInMBytes,FontYellow)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-921675"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2156 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2156–2156

```
2156 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921676"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2157 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2157–2157

```
2157 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921677"></a>

## Print

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2170 · prototype

```
Print(Ctx,SegmentCount,FontYellow)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-921678"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2170 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2170–2170

```
2170 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921679"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2240 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2240–2240

```
2240 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921680"></a>

## DrawBitLine

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2319 · function

```
void DrawBitLine(RWTexture2D<float4> Out,uint2 OutResolution,uint2 OutBaseCoord,uint2 In)
```

AST · строки 2319–2333

```
2321 Цикл — for (uint y=0;y<8; ++y)
2322   Цикл — for (uint x=0;x<8; ++x)
2324     Объявляет — const uint l = x + y * 8;
2325     Объявляет — const uint b = l<32u ? ((In.x>>l)&0x1) : ((In.y>>(l-32u))&0x1);
2326     Если (b > 0)
2328       Объявляет — const uint2 OutCoord = OutBaseCoord + uint2(x, y);
2329       Если (all(OutCoord < OutResolution))
2330         Записывает в Out[OutCoord] значение float4(0,1,0,1)
```

<a id="sym-921681"></a>

## DDAAdvance

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2376 · prototype

```
DDAAdvance(DDAContext)
```

Вхождение вызова · строки 2376–2376

```
2376 В теле другой функции вызывается DDAAdvance(DDAContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921682"></a>

## Newline

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2422 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2422–2422

```
2422 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921683"></a>

## PrintLineN

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2423 · prototype

```
PrintLineN(Ctx,P0)
```

[Одноимённые определения макроса](macros.md#macro-1683)

Употребления имени в той же области · [строка 1049](symbols-0922.md#sym-921574) · [строка 1664](symbols-0922.md#sym-921601) · [строка 1762](symbols-0927.md#sym-926488) · [строка 248](symbols-0930.md#sym-929427)

<a id="sym-921684"></a>

## PrintLineN

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2424 · prototype

```
PrintLineN(Ctx,P1)
```

[Одноимённые определения макроса](macros.md#macro-1683)

Употребления имени в той же области · [строка 1049](symbols-0922.md#sym-921574) · [строка 1664](symbols-0922.md#sym-921601) · [строка 1762](symbols-0927.md#sym-926488) · [строка 248](symbols-0930.md#sym-929427)

<a id="sym-921685"></a>

## DrawBitLine

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2431 · prototype

```
DrawBitLine(RWDebugOutput,DebugOutputResolution,BaseCoord,BitOutput)
```

Вхождение вызова · строки 2431–2431

```
2431 В теле другой функции вызывается DrawBitLine(RWDebugOutput, DebugOutputResolution, BaseCoord, BitOutput). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921686"></a>

## PackCurveSegment

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2483 · function

```
uint PackCurveSegment(FVisibleCurve In)
```

AST · строки 2483–2486

```
2485 Возвращает (In.VisibleClusterIndex << 16u) | (In.CurveIndex << 8) | (In.PointIndex)
```

<a id="sym-921687"></a>

## UnpackCurveSegment

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2488 · function

```
FVisibleCurve UnpackCurveSegment(uint In)
```

AST · строки 2488–2495

```
2490 Объявляет — FVisibleCurve Out;
2491 Записывает в Out.VisibleClusterIndex значение BitFieldExtractU32(In, 16, 16)
2492 Записывает в Out.CurveIndex значение BitFieldExtractU32(In, 8, 8)
2493 Записывает в Out.PointIndex значение BitFieldExtractU32(In, 8, 0)
2494 Возвращает Out
```

<a id="sym-921688"></a>

## SetMeshOutputCounts

Shaders/Private/HairStrands/RenderCurveRaster.usf, строка 2577 · prototype

```
SetMeshOutputCounts(VertexCount,TriangleCount)
```

Вхождение вызова · строки 2577–2577

```
2577 В теле другой функции вызывается SetMeshOutputCounts(VertexCount, TriangleCount). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921689"></a>

## Halton_Sample2

Shaders/Private/HaltonUtilities.ush, строка 35 · function

```
float Halton_Sample2(unsigned int Index)
```

AST · строки 35–45

```
38 Записывает в Index значение (Index << 16) | (Index >> 16)
39 Записывает в Index значение ((Index & 0x00ff00ff) << 8) | ((Index & 0xff00ff00) >> 8)
40 Записывает в Index значение ((Index & 0x0f0f0f0f) << 4) | ((Index & 0xf0f0f0f0) >> 4)
41 Записывает в Index значение ((Index & 0x33333333) << 2) | ((Index & 0xcccccccc) >> 2)
42 Записывает в Index значение ((Index & 0x55555555) << 1) | ((Index & 0xaaaaaaaa) >> 1)
43 Записывает в Index значение 0x3f800000u | (Index >> 9)
44 Возвращает asfloat(Index) - 1.f
```

<a id="sym-921690"></a>

## Halton_Sample3

Shaders/Private/HaltonUtilities.ush, строка 47 · function

```
float Halton_Sample3(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 47–55

```
49 Объявляет — int Dimension = 1;
50 Объявляет — int Offset = PermutationOffset[Dimension - 1];
51 Возвращает (Permutation[Offset + (Index % 243u)] * 14348907u + Permutation[Offset + ((Index / 243u) % 243u)] * 59049u + Permutation[Offset + ((Index / 59049u) % 243u)] * 243u + Permutation[Offset + ((Index / 14348907u) % 243u)]) * float(0x1.fffffcp-1 / 3486784401u)
```

<a id="sym-921691"></a>

## Halton_Sample5

Shaders/Private/HaltonUtilities.ush, строка 57 · function

```
float Halton_Sample5(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 57–65

```
59 Объявляет — int Dimension = 2;
60 Объявляет — int Offset = PermutationOffset[Dimension - 1];
61 Возвращает (Permutation[Offset + (Index % 125u)] * 1953125u + Permutation[Offset + ((Index / 125u) % 125u)] * 15625u + Permutation[Offset + ((Index / 15625u) % 125u)] * 125u + Permutation[Offset + ((Index / 1953125u) % 125u)]) * float(0x1.fffffcp-1 / 244140625u)
```

<a id="sym-921692"></a>

## Halton_Sample7

Shaders/Private/HaltonUtilities.ush, строка 67 · function

```
float Halton_Sample7(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 67–74

```
69 Объявляет — int Dimension = 3;
70 Объявляет — int Offset = PermutationOffset[Dimension - 1];
71 Возвращает (Permutation[Offset + Index % 343u] * 117649u + Permutation[Offset + (Index / 343u) % 343u] * 343u + Permutation[Offset + (Index / 117649u) % 343u]) * float(0x1.fffffcp-1 / 40353607u)
```

<a id="sym-921693"></a>

## Halton_Sample11

Shaders/Private/HaltonUtilities.ush, строка 76 · function

```
float Halton_Sample11(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 76–84

```
78 Объявляет — int Dimension = 4;
79 Объявляет — int Offset = PermutationOffset[Dimension - 1];
80 Возвращает (Permutation[Offset + Index % 121u] * 1771561u + Permutation[Offset + (Index / 121u) % 121u] * 14641u + Permutation[Offset + (Index / 14641u) % 121u] * 121u + Permutation[Offset + (Index / 1771561u) % 121u]) * float(0x1.fffffcp-1 / 214358881u)
```

<a id="sym-921694"></a>

## Halton_Sample13

Shaders/Private/HaltonUtilities.ush, строка 86 · function

```
float Halton_Sample13(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 86–94

```
88 Объявляет — int Dimension = 5;
89 Объявляет — int Offset = PermutationOffset[Dimension - 1];
90 Возвращает (Permutation[Offset + Index % 169u] * 4826809u + Permutation[Offset + (Index / 169u) % 169u] * 28561u + Permutation[Offset + (Index / 28561u) % 169u] * 169u + Permutation[Offset + (Index / 4826809u) % 169u]) * float(0x1.fffffcp-1 / 815730721u)
```

<a id="sym-921695"></a>

## Halton_Sample17

Shaders/Private/HaltonUtilities.ush, строка 96 · function

```
float Halton_Sample17(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 96–103

```
98 Объявляет — int Dimension = 6;
99 Объявляет — int Offset = PermutationOffset[Dimension - 1];
100 Возвращает (Permutation[Offset + Index % 289u] * 83521u + Permutation[Offset + (Index / 289u) % 289u] * 289u + Permutation[Offset + (Index / 83521u) % 289u]) * float(0x1.fffffcp-1 / 24137569u)
```

<a id="sym-921696"></a>

## Halton_Sample19

Shaders/Private/HaltonUtilities.ush, строка 105 · function

```
float Halton_Sample19(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 105–112

```
107 Объявляет — int Dimension = 7;
108 Объявляет — int Offset = PermutationOffset[Dimension - 1];
109 Возвращает (Permutation[Offset + Index % 361u] * 130321u + Permutation[Offset + (Index / 361u) % 361u] * 361u + Permutation[Offset + (Index / 130321u) % 361u]) * float(0x1.fffffcp-1 / 47045881u)
```

<a id="sym-921697"></a>

## Halton_Sample23

Shaders/Private/HaltonUtilities.ush, строка 114 · function

```
float Halton_Sample23(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 114–125

```
116 Объявляет — int Dimension = 8;
117 Объявляет — int Offset = PermutationOffset[Dimension - 1];
118 Возвращает (Permutation[Offset + Index % 23u] * 148035889u + Permutation[Offset + (Index / 23u) % 23u] * 6436343u + Permutation[Offset + (Index / 529u) % 23u] * 279841u + Permutation[Offset + (Index / 12167u) % 23u] * 12167u + Permutation[Offset + (Index / 279841u) % 23u] * 529u + Permutation[Offset + (Index / 6436343u) % 23u] * 23u + Permutation[Offset + (Index / 148035889u) % 23u]) * float(0x1.fffffcp-1 / 3404825447u)
```

<a id="sym-921698"></a>

## Halton_Sample29

Shaders/Private/HaltonUtilities.ush, строка 127 · function

```
float Halton_Sample29(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 127–137

```
129 Объявляет — int Dimension = 9;
130 Объявляет — int Offset = PermutationOffset[Dimension - 1];
131 Возвращает (Permutation[Offset + Index % 29u] * 20511149u + Permutation[Offset + (Index / 29u) % 29u] * 707281u + Permutation[Offset + (Index / 841u) % 29u] * 24389u + Permutation[Offset + (Index / 24389u) % 29u] * 841u + Permutation[Offset + (Index / 707281u) % 29u] * 29u + Permutation[Offset + (Index / 20511149u) % 29u]) * float(0x1.fffffcp-1 / 594823321u)
```

<a id="sym-921699"></a>

## Halton_Sample31

Shaders/Private/HaltonUtilities.ush, строка 139 · function

```
float Halton_Sample31(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 139–149

```
141 Объявляет — int Dimension = 10;
142 Объявляет — int Offset = PermutationOffset[Dimension - 1];
143 Возвращает (Permutation[Offset + Index % 31u] * 28629151u + Permutation[Offset + (Index / 31u) % 31u] * 923521u + Permutation[Offset + (Index / 961u) % 31u] * 29791u + Permutation[Offset + (Index / 29791u) % 31u] * 961u + Permutation[Offset + (Index / 923521u) % 31u] * 31u + Permutation[Offset + (Index / 28629151u) % 31u]) * float(0x1.fffffcp-1 / 887503681u)
```

<a id="sym-921700"></a>

## Halton_Sample37

Shaders/Private/HaltonUtilities.ush, строка 151 · function

```
float Halton_Sample37(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 151–161

```
153 Объявляет — int Dimension = 11;
154 Объявляет — int Offset = PermutationOffset[Dimension - 1];
155 Возвращает (Permutation[Offset + Index % 37u] * 69343957u + Permutation[Offset + (Index / 37u) % 37u] * 1874161u + Permutation[Offset + (Index / 1369u) % 37u] * 50653u + Permutation[Offset + (Index / 50653u) % 37u] * 1369u + Permutation[Offset + (Index / 1874161u) % 37u] * 37u + Permutation[Offset + (Index / 69343957u) % 37u]) * float(0x1.fffffcp-1 / 2565726409u)
```

<a id="sym-921701"></a>

## Halton_Sample41

Shaders/Private/HaltonUtilities.ush, строка 163 · function

```
float Halton_Sample41(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 163–172

```
165 Объявляет — int Dimension = 12;
166 Объявляет — int Offset = PermutationOffset[Dimension - 1];
167 Возвращает (Permutation[Offset + Index % 41u] * 2825761u + Permutation[Offset + (Index / 41u) % 41u] * 68921u + Permutation[Offset + (Index / 1681u) % 41u] * 1681u + Permutation[Offset + (Index / 68921u) % 41u] * 41u + Permutation[Offset + (Index / 2825761u) % 41u]) * float(0x1.fffffcp-1 / 115856201u)
```

<a id="sym-921702"></a>

## Halton_Sample43

Shaders/Private/HaltonUtilities.ush, строка 174 · function

```
float Halton_Sample43(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 174–183

```
176 Объявляет — int Dimension = 13;
177 Объявляет — int Offset = PermutationOffset[Dimension - 1];
178 Возвращает (Permutation[Offset + Index % 43u] * 3418801u + Permutation[Offset + (Index / 43u) % 43u] * 79507u + Permutation[Offset + (Index / 1849u) % 43u] * 1849u + Permutation[Offset + (Index / 79507u) % 43u] * 43u + Permutation[Offset + (Index / 3418801u) % 43u]) * float(0x1.fffffcp-1 / 147008443u)
```

<a id="sym-921703"></a>

## Halton_Sample47

Shaders/Private/HaltonUtilities.ush, строка 185 · function

```
float Halton_Sample47(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 185–194

```
187 Объявляет — int Dimension = 14;
188 Объявляет — int Offset = PermutationOffset[Dimension - 1];
189 Возвращает (Permutation[Offset + Index % 47u] * 4879681u + Permutation[Offset + (Index / 47u) % 47u] * 103823u + Permutation[Offset + (Index / 2209u) % 47u] * 2209u + Permutation[Offset + (Index / 103823u) % 47u] * 47u + Permutation[Offset + (Index / 4879681u) % 47u]) * float(0x1.fffffcp-1 / 229345007u)
```

<a id="sym-921704"></a>

## Halton_Sample53

Shaders/Private/HaltonUtilities.ush, строка 196 · function

```
float Halton_Sample53(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 196–205

```
198 Объявляет — int Dimension = 15;
199 Объявляет — int Offset = PermutationOffset[Dimension - 1];
200 Возвращает (Permutation[Offset + Index % 53u] * 7890481u + Permutation[Offset + (Index / 53u) % 53u] * 148877u + Permutation[Offset + (Index / 2809u) % 53u] * 2809u + Permutation[Offset + (Index / 148877u) % 53u] * 53u + Permutation[Offset + (Index / 7890481u) % 53u]) * float(0x1.fffffcp-1 / 418195493u)
```

<a id="sym-921705"></a>

## Halton_Sample59

Shaders/Private/HaltonUtilities.ush, строка 207 · function

```
float Halton_Sample59(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 207–216

```
209 Объявляет — int Dimension = 16;
210 Объявляет — int Offset = PermutationOffset[Dimension - 1];
211 Возвращает (Permutation[Offset + Index % 59u] * 12117361u + Permutation[Offset + (Index / 59u) % 59u] * 205379u + Permutation[Offset + (Index / 3481u) % 59u] * 3481u + Permutation[Offset + (Index / 205379u) % 59u] * 59u + Permutation[Offset + (Index / 12117361u) % 59u]) * float(0x1.fffffcp-1 / 714924299u)
```

<a id="sym-921706"></a>

## Halton_Sample61

Shaders/Private/HaltonUtilities.ush, строка 218 · function

```
float Halton_Sample61(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 218–227

```
220 Объявляет — int Dimension = 17;
221 Объявляет — int Offset = PermutationOffset[Dimension - 1];
222 Возвращает (Permutation[Offset + Index % 61u] * 13845841u + Permutation[Offset + (Index / 61u) % 61u] * 226981u + Permutation[Offset + (Index / 3721u) % 61u] * 3721u + Permutation[Offset + (Index / 226981u) % 61u] * 61u + Permutation[Offset + (Index / 13845841u) % 61u]) * float(0x1.fffffcp-1 / 844596301u)
```

<a id="sym-921707"></a>

## Halton_Sample67

Shaders/Private/HaltonUtilities.ush, строка 229 · function

```
float Halton_Sample67(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 229–238

```
231 Объявляет — int Dimension = 18;
232 Объявляет — int Offset = PermutationOffset[Dimension - 1];
233 Возвращает (Permutation[Offset + Index % 67u] * 20151121u + Permutation[Offset + (Index / 67u) % 67u] * 300763u + Permutation[Offset + (Index / 4489u) % 67u] * 4489u + Permutation[Offset + (Index / 300763u) % 67u] * 67u + Permutation[Offset + (Index / 20151121u) % 67u]) * float(0x1.fffffcp-1 / 1350125107u)
```

<a id="sym-921708"></a>

## Halton_Sample71

Shaders/Private/HaltonUtilities.ush, строка 240 · function

```
float Halton_Sample71(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 240–249

```
242 Объявляет — int Dimension = 19;
243 Объявляет — int Offset = PermutationOffset[Dimension - 1];
244 Возвращает (Permutation[Offset + Index % 71u] * 25411681u + Permutation[Offset + (Index / 71u) % 71u] * 357911u + Permutation[Offset + (Index / 5041u) % 71u] * 5041u + Permutation[Offset + (Index / 357911u) % 71u] * 71u + Permutation[Offset + (Index / 25411681u) % 71u]) * float(0x1.fffffcp-1 / 1804229351u)
```

<a id="sym-921709"></a>

## Halton_Sample73

Shaders/Private/HaltonUtilities.ush, строка 251 · function

```
float Halton_Sample73(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 251–260

```
253 Объявляет — int Dimension = 20;
254 Объявляет — int Offset = PermutationOffset[Dimension - 1];
255 Возвращает (Permutation[Offset + Index % 73u] * 28398241u + Permutation[Offset + (Index / 73u) % 73u] * 389017u + Permutation[Offset + (Index / 5329u) % 73u] * 5329u + Permutation[Offset + (Index / 389017u) % 73u] * 73u + Permutation[Offset + (Index / 28398241u) % 73u]) * float(0x1.fffffcp-1 / 2073071593u)
```

<a id="sym-921710"></a>

## Halton_Sample79

Shaders/Private/HaltonUtilities.ush, строка 262 · function

```
float Halton_Sample79(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 262–271

```
264 Объявляет — int Dimension = 21;
265 Объявляет — int Offset = PermutationOffset[Dimension - 1];
266 Возвращает (Permutation[Offset + Index % 79u] * 38950081u + Permutation[Offset + (Index / 79u) % 79u] * 493039u + Permutation[Offset + (Index / 6241u) % 79u] * 6241u + Permutation[Offset + (Index / 493039u) % 79u] * 79u + Permutation[Offset + (Index / 38950081u) % 79u]) * float(0x1.fffffcp-1 / 3077056399u)
```

<a id="sym-921711"></a>

## Halton_Sample83

Shaders/Private/HaltonUtilities.ush, строка 273 · function

```
float Halton_Sample83(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 273–282

```
275 Объявляет — int Dimension = 22;
276 Объявляет — int Offset = PermutationOffset[Dimension - 1];
277 Возвращает (Permutation[Offset + Index % 83u] * 47458321u + Permutation[Offset + (Index / 83u) % 83u] * 571787u + Permutation[Offset + (Index / 6889u) % 83u] * 6889u + Permutation[Offset + (Index / 571787u) % 83u] * 83u + Permutation[Offset + (Index / 47458321u) % 83u]) * float(0x1.fffffcp-1 / 3939040643u)
```

<a id="sym-921712"></a>

## Halton_Sample89

Shaders/Private/HaltonUtilities.ush, строка 284 · function

```
float Halton_Sample89(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 284–292

```
286 Объявляет — int Dimension = 23;
287 Объявляет — int Offset = PermutationOffset[Dimension - 1];
288 Возвращает (Permutation[Offset + Index % 89u] * 704969u + Permutation[Offset + (Index / 89u) % 89u] * 7921u + Permutation[Offset + (Index / 7921u) % 89u] * 89u + Permutation[Offset + (Index / 704969u) % 89u]) * float(0x1.fffffcp-1 / 62742241u)
```

<a id="sym-921713"></a>

## Halton_Sample97

Shaders/Private/HaltonUtilities.ush, строка 294 · function

```
float Halton_Sample97(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 294–302

```
296 Объявляет — int Dimension = 24;
297 Объявляет — int Offset = PermutationOffset[Dimension - 1];
298 Возвращает (Permutation[Offset + Index % 97u] * 912673u + Permutation[Offset + (Index / 97u) % 97u] * 9409u + Permutation[Offset + (Index / 9409u) % 97u] * 97u + Permutation[Offset + (Index / 912673u) % 97u]) * float(0x1.fffffcp-1 / 88529281u)
```

<a id="sym-921714"></a>

## Halton_Sample101

Shaders/Private/HaltonUtilities.ush, строка 304 · function

```
float Halton_Sample101(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 304–312

```
306 Объявляет — int Dimension = 25;
307 Объявляет — int Offset = PermutationOffset[Dimension - 1];
308 Возвращает (Permutation[Offset + Index % 101u] * 1030301u + Permutation[Offset + (Index / 101u) % 101u] * 10201u + Permutation[Offset + (Index / 10201u) % 101u] * 101u + Permutation[Offset + (Index / 1030301u) % 101u]) * float(0x1.fffffcp-1 / 104060401u)
```

<a id="sym-921715"></a>

## Halton_Sample103

Shaders/Private/HaltonUtilities.ush, строка 314 · function

```
float Halton_Sample103(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 314–322

```
316 Объявляет — int Dimension = 26;
317 Объявляет — int Offset = PermutationOffset[Dimension - 1];
318 Возвращает (Permutation[Offset + Index % 103u] * 1092727u + Permutation[Offset + (Index / 103u) % 103u] * 10609u + Permutation[Offset + (Index / 10609u) % 103u] * 103u + Permutation[Offset + (Index / 1092727u) % 103u]) * float(0x1.fffffcp-1 / 112550881u)
```

<a id="sym-921716"></a>

## Halton_Sample107

Shaders/Private/HaltonUtilities.ush, строка 324 · function

```
float Halton_Sample107(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 324–332

```
326 Объявляет — int Dimension = 27;
327 Объявляет — int Offset = PermutationOffset[Dimension - 1];
328 Возвращает (Permutation[Offset + Index % 107u] * 1225043u + Permutation[Offset + (Index / 107u) % 107u] * 11449u + Permutation[Offset + (Index / 11449u) % 107u] * 107u + Permutation[Offset + (Index / 1225043u) % 107u]) * float(0x1.fffffcp-1 / 131079601u)
```

<a id="sym-921717"></a>

## Halton_Sample109

Shaders/Private/HaltonUtilities.ush, строка 334 · function

```
float Halton_Sample109(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 334–342

```
336 Объявляет — int Dimension = 28;
337 Объявляет — int Offset = PermutationOffset[Dimension - 1];
338 Возвращает (Permutation[Offset + Index % 109u] * 1295029u + Permutation[Offset + (Index / 109u) % 109u] * 11881u + Permutation[Offset + (Index / 11881u) % 109u] * 109u + Permutation[Offset + (Index / 1295029u) % 109u]) * float(0x1.fffffcp-1 / 141158161u)
```

<a id="sym-921718"></a>

## Halton_Sample113

Shaders/Private/HaltonUtilities.ush, строка 344 · function

```
float Halton_Sample113(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 344–352

```
346 Объявляет — int Dimension = 29;
347 Объявляет — int Offset = PermutationOffset[Dimension - 1];
348 Возвращает (Permutation[Offset + Index % 113u] * 1442897u + Permutation[Offset + (Index / 113u) % 113u] * 12769u + Permutation[Offset + (Index / 12769u) % 113u] * 113u + Permutation[Offset + (Index / 1442897u) % 113u]) * float(0x1.fffffcp-1 / 163047361u)
```

<a id="sym-921719"></a>

## Halton_Sample127

Shaders/Private/HaltonUtilities.ush, строка 354 · function

```
float Halton_Sample127(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 354–362

```
356 Объявляет — int Dimension = 30;
357 Объявляет — int Offset = PermutationOffset[Dimension - 1];
358 Возвращает (Permutation[Offset + Index % 127u] * 2048383u + Permutation[Offset + (Index / 127u) % 127u] * 16129u + Permutation[Offset + (Index / 16129u) % 127u] * 127u + Permutation[Offset + (Index / 2048383u) % 127u]) * float(0x1.fffffcp-1 / 260144641u)
```

<a id="sym-921720"></a>

## Halton_Sample131

Shaders/Private/HaltonUtilities.ush, строка 364 · function

```
float Halton_Sample131(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 364–372

```
366 Объявляет — int Dimension = 31;
367 Объявляет — int Offset = PermutationOffset[Dimension - 1];
368 Возвращает (Permutation[Offset + Index % 131u] * 2248091u + Permutation[Offset + (Index / 131u) % 131u] * 17161u + Permutation[Offset + (Index / 17161u) % 131u] * 131u + Permutation[Offset + (Index / 2248091u) % 131u]) * float(0x1.fffffcp-1 / 294499921u)
```

<a id="sym-921721"></a>

## Halton_Sample137

Shaders/Private/HaltonUtilities.ush, строка 374 · function

```
float Halton_Sample137(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 374–382

```
376 Объявляет — int Dimension = 32;
377 Объявляет — int Offset = PermutationOffset[Dimension - 1];
378 Возвращает (Permutation[Offset + Index % 137u] * 2571353u + Permutation[Offset + (Index / 137u) % 137u] * 18769u + Permutation[Offset + (Index / 18769u) % 137u] * 137u + Permutation[Offset + (Index / 2571353u) % 137u]) * float(0x1.fffffcp-1 / 352275361u)
```

<a id="sym-921722"></a>

## Halton_Sample139

Shaders/Private/HaltonUtilities.ush, строка 385 · function

```
float Halton_Sample139(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 385–393

```
387 Объявляет — int Dimension = 33;
388 Объявляет — int Offset = PermutationOffset[Dimension - 1];
389 Возвращает (Permutation[Offset + Index % 139u] * 2685619u + Permutation[Offset + (Index / 139u) % 139u] * 19321u + Permutation[Offset + (Index / 19321u) % 139u] * 139u + Permutation[Offset + (Index / 2685619u) % 139u]) * float(0x1.fffffcp-1 / 373301041u)
```

<a id="sym-921723"></a>

## Halton_Sample149

Shaders/Private/HaltonUtilities.ush, строка 395 · function

```
float Halton_Sample149(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 395–403

```
397 Объявляет — int Dimension = 34;
398 Объявляет — int Offset = PermutationOffset[Dimension - 1];
399 Возвращает (Permutation[Offset + Index % 149u] * 3307949u + Permutation[Offset + (Index / 149u) % 149u] * 22201u + Permutation[Offset + (Index / 22201u) % 149u] * 149u + Permutation[Offset + (Index / 3307949u) % 149u]) * float(0x1.fffffcp-1 / 492884401u)
```

<a id="sym-921724"></a>

## Halton_Sample151

Shaders/Private/HaltonUtilities.ush, строка 405 · function

```
float Halton_Sample151(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 405–413

```
407 Объявляет — int Dimension = 35;
408 Объявляет — int Offset = PermutationOffset[Dimension - 1];
409 Возвращает (Permutation[Offset + Index % 151u] * 3442951u + Permutation[Offset + (Index / 151u) % 151u] * 22801u + Permutation[Offset + (Index / 22801u) % 151u] * 151u + Permutation[Offset + (Index / 3442951u) % 151u]) * float(0x1.fffffcp-1 / 519885601u)
```

<a id="sym-921725"></a>

## Halton_Sample157

Shaders/Private/HaltonUtilities.ush, строка 415 · function

```
float Halton_Sample157(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 415–423

```
417 Объявляет — int Dimension = 36;
418 Объявляет — int Offset = PermutationOffset[Dimension - 1];
419 Возвращает (Permutation[Offset + Index % 157u] * 3869893u + Permutation[Offset + (Index / 157u) % 157u] * 24649u + Permutation[Offset + (Index / 24649u) % 157u] * 157u + Permutation[Offset + (Index / 3869893u) % 157u]) * float(0x1.fffffcp-1 / 607573201u)
```

<a id="sym-921726"></a>

## Halton_Sample163

Shaders/Private/HaltonUtilities.ush, строка 425 · function

```
float Halton_Sample163(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 425–433

```
427 Объявляет — int Dimension = 37;
428 Объявляет — int Offset = PermutationOffset[Dimension - 1];
429 Возвращает (Permutation[Offset + Index % 163u] * 4330747u + Permutation[Offset + (Index / 163u) % 163u] * 26569u + Permutation[Offset + (Index / 26569u) % 163u] * 163u + Permutation[Offset + (Index / 4330747u) % 163u]) * float(0x1.fffffcp-1 / 705911761u)
```

<a id="sym-921727"></a>

## Halton_Sample167

Shaders/Private/HaltonUtilities.ush, строка 435 · function

```
float Halton_Sample167(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 435–443

```
437 Объявляет — int Dimension = 38;
438 Объявляет — int Offset = PermutationOffset[Dimension - 1];
439 Возвращает (Permutation[Offset + Index % 167u] * 4657463u + Permutation[Offset + (Index / 167u) % 167u] * 27889u + Permutation[Offset + (Index / 27889u) % 167u] * 167u + Permutation[Offset + (Index / 4657463u) % 167u]) * float(0x1.fffffcp-1 / 777796321u)
```

<a id="sym-921728"></a>

## Halton_Sample173

Shaders/Private/HaltonUtilities.ush, строка 445 · function

```
float Halton_Sample173(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 445–453

```
447 Объявляет — int Dimension = 39;
448 Объявляет — int Offset = PermutationOffset[Dimension - 1];
449 Возвращает (Permutation[Offset + Index % 173u] * 5177717u + Permutation[Offset + (Index / 173u) % 173u] * 29929u + Permutation[Offset + (Index / 29929u) % 173u] * 173u + Permutation[Offset + (Index / 5177717u) % 173u]) * float(0x1.fffffcp-1 / 895745041u)
```

<a id="sym-921729"></a>

## Halton_Sample179

Shaders/Private/HaltonUtilities.ush, строка 455 · function

```
float Halton_Sample179(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 455–463

```
457 Объявляет — int Dimension = 40;
458 Объявляет — int Offset = PermutationOffset[Dimension - 1];
459 Возвращает (Permutation[Offset + Index % 179u] * 5735339u + Permutation[Offset + (Index / 179u) % 179u] * 32041u + Permutation[Offset + (Index / 32041u) % 179u] * 179u + Permutation[Offset + (Index / 5735339u) % 179u]) * float(0x1.fffffcp-1 / 1026625681u)
```

<a id="sym-921730"></a>

## Halton_Sample181

Shaders/Private/HaltonUtilities.ush, строка 465 · function

```
float Halton_Sample181(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 465–473

```
467 Объявляет — int Dimension = 41;
468 Объявляет — int Offset = PermutationOffset[Dimension - 1];
469 Возвращает (Permutation[Offset + Index % 181u] * 5929741u + Permutation[Offset + (Index / 181u) % 181u] * 32761u + Permutation[Offset + (Index / 32761u) % 181u] * 181u + Permutation[Offset + (Index / 5929741u) % 181u]) * float(0x1.fffffcp-1 / 1073283121u)
```

<a id="sym-921731"></a>

## Halton_Sample191

Shaders/Private/HaltonUtilities.ush, строка 475 · function

```
float Halton_Sample191(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 475–483

```
477 Объявляет — int Dimension = 42;
478 Объявляет — int Offset = PermutationOffset[Dimension - 1];
479 Возвращает (Permutation[Offset + Index % 191u] * 6967871u + Permutation[Offset + (Index / 191u) % 191u] * 36481u + Permutation[Offset + (Index / 36481u) % 191u] * 191u + Permutation[Offset + (Index / 6967871u) % 191u]) * float(0x1.fffffcp-1 / 1330863361u)
```

<a id="sym-921732"></a>

## Halton_Sample193

Shaders/Private/HaltonUtilities.ush, строка 485 · function

```
float Halton_Sample193(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 485–493

```
487 Объявляет — int Dimension = 43;
488 Объявляет — int Offset = PermutationOffset[Dimension - 1];
489 Возвращает (Permutation[Offset + Index % 193u] * 7189057u + Permutation[Offset + (Index / 193u) % 193u] * 37249u + Permutation[Offset + (Index / 37249u) % 193u] * 193u + Permutation[Offset + (Index / 7189057u) % 193u]) * float(0x1.fffffcp-1 / 1387488001u)
```

<a id="sym-921733"></a>

## Halton_Sample197

Shaders/Private/HaltonUtilities.ush, строка 495 · function

```
float Halton_Sample197(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 495–503

```
497 Объявляет — int Dimension = 44;
498 Объявляет — int Offset = PermutationOffset[Dimension - 1];
499 Возвращает (Permutation[Offset + Index % 197u] * 7645373u + Permutation[Offset + (Index / 197u) % 197u] * 38809u + Permutation[Offset + (Index / 38809u) % 197u] * 197u + Permutation[Offset + (Index / 7645373u) % 197u]) * float(0x1.fffffcp-1 / 1506138481u)
```

<a id="sym-921734"></a>

## Halton_Sample199

Shaders/Private/HaltonUtilities.ush, строка 505 · function

```
float Halton_Sample199(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 505–513

```
507 Объявляет — int Dimension = 45;
508 Объявляет — int Offset = PermutationOffset[Dimension - 1];
509 Возвращает (Permutation[Offset + Index % 199u] * 7880599u + Permutation[Offset + (Index / 199u) % 199u] * 39601u + Permutation[Offset + (Index / 39601u) % 199u] * 199u + Permutation[Offset + (Index / 7880599u) % 199u]) * float(0x1.fffffcp-1 / 1568239201u)
```

<a id="sym-921735"></a>

## Halton_Sample211

Shaders/Private/HaltonUtilities.ush, строка 515 · function

```
float Halton_Sample211(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 515–523

```
517 Объявляет — int Dimension = 46;
518 Объявляет — int Offset = PermutationOffset[Dimension - 1];
519 Возвращает (Permutation[Offset + Index % 211u] * 9393931u + Permutation[Offset + (Index / 211u) % 211u] * 44521u + Permutation[Offset + (Index / 44521u) % 211u] * 211u + Permutation[Offset + (Index / 9393931u) % 211u]) * float(0x1.fffffcp-1 / 1982119441u)
```

<a id="sym-921736"></a>

## Halton_Sample223

Shaders/Private/HaltonUtilities.ush, строка 525 · function

```
float Halton_Sample223(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 525–533

```
527 Объявляет — int Dimension = 47;
528 Объявляет — int Offset = PermutationOffset[Dimension - 1];
529 Возвращает (Permutation[Offset + Index % 223u] * 11089567u + Permutation[Offset + (Index / 223u) % 223u] * 49729u + Permutation[Offset + (Index / 49729u) % 223u] * 223u + Permutation[Offset + (Index / 11089567u) % 223u]) * float(0x1.fffffcp-1 / 2472973441u)
```

<a id="sym-921737"></a>

## Halton_Sample227

Shaders/Private/HaltonUtilities.ush, строка 535 · function

```
float Halton_Sample227(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 535–543

```
537 Объявляет — int Dimension = 48;
538 Объявляет — int Offset = PermutationOffset[Dimension - 1];
539 Возвращает (Permutation[Offset + Index % 227u] * 11697083u + Permutation[Offset + (Index / 227u) % 227u] * 51529u + Permutation[Offset + (Index / 51529u) % 227u] * 227u + Permutation[Offset + (Index / 11697083u) % 227u]) * float(0x1.fffffcp-1 / 2655237841u)
```

<a id="sym-921738"></a>

## Halton_Sample229

Shaders/Private/HaltonUtilities.ush, строка 545 · function

```
float Halton_Sample229(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 545–553

```
547 Объявляет — int Dimension = 49;
548 Объявляет — int Offset = PermutationOffset[Dimension - 1];
549 Возвращает (Permutation[Offset + Index % 229u] * 12008989u + Permutation[Offset + (Index / 229u) % 229u] * 52441u + Permutation[Offset + (Index / 52441u) % 229u] * 229u + Permutation[Offset + (Index / 12008989u) % 229u]) * float(0x1.fffffcp-1 / 2750058481u)
```

<a id="sym-921739"></a>

## Halton_Sample233

Shaders/Private/HaltonUtilities.ush, строка 555 · function

```
float Halton_Sample233(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 555–563

```
557 Объявляет — int Dimension = 50;
558 Объявляет — int Offset = PermutationOffset[Dimension - 1];
559 Возвращает (Permutation[Offset + Index % 233u] * 12649337u + Permutation[Offset + (Index / 233u) % 233u] * 54289u + Permutation[Offset + (Index / 54289u) % 233u] * 233u + Permutation[Offset + (Index / 12649337u) % 233u]) * float(0x1.fffffcp-1 / 2947295521u)
```

<a id="sym-921740"></a>

## Halton_Sample239

Shaders/Private/HaltonUtilities.ush, строка 565 · function

```
float Halton_Sample239(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 565–573

```
567 Объявляет — int Dimension = 51;
568 Объявляет — int Offset = PermutationOffset[Dimension - 1];
569 Возвращает (Permutation[Offset + Index % 239u] * 13651919u + Permutation[Offset + (Index / 239u) % 239u] * 57121u + Permutation[Offset + (Index / 57121u) % 239u] * 239u + Permutation[Offset + (Index / 13651919u) % 239u]) * float(0x1.fffffcp-1 / 3262808641u)
```

<a id="sym-921741"></a>

## Halton_Sample241

Shaders/Private/HaltonUtilities.ush, строка 575 · function

```
float Halton_Sample241(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 575–583

```
577 Объявляет — int Dimension = 52;
578 Объявляет — int Offset = PermutationOffset[Dimension - 1];
579 Возвращает (Permutation[Offset + Index % 241u] * 13997521u + Permutation[Offset + (Index / 241u) % 241u] * 58081u + Permutation[Offset + (Index / 58081u) % 241u] * 241u + Permutation[Offset + (Index / 13997521u) % 241u]) * float(0x1.fffffcp-1 / 3373402561u)
```

<a id="sym-921742"></a>

## Halton_Sample251

Shaders/Private/HaltonUtilities.ush, строка 585 · function

```
float Halton_Sample251(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 585–593

```
587 Объявляет — int Dimension = 53;
588 Объявляет — int Offset = PermutationOffset[Dimension - 1];
589 Возвращает (Permutation[Offset + Index % 251u] * 15813251u + Permutation[Offset + (Index / 251u) % 251u] * 63001u + Permutation[Offset + (Index / 63001u) % 251u] * 251u + Permutation[Offset + (Index / 15813251u) % 251u]) * float(0x1.fffffcp-1 / 3969126001u)
```

<a id="sym-921743"></a>

## Halton_Sample257

Shaders/Private/HaltonUtilities.ush, строка 595 · function

```
float Halton_Sample257(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 595–602

```
597 Объявляет — int Dimension = 54;
598 Объявляет — int Offset = PermutationOffset[Dimension - 1];
599 Возвращает (Permutation[Offset + Index % 257u] * 66049u + Permutation[Offset + (Index / 257u) % 257u] * 257u + Permutation[Offset + (Index / 66049u) % 257u]) * float(0x1.fffffcp-1 / 16974593u)
```

<a id="sym-921744"></a>

## Halton_Sample263

Shaders/Private/HaltonUtilities.ush, строка 604 · function

```
float Halton_Sample263(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 604–611

```
606 Объявляет — int Dimension = 55;
607 Объявляет — int Offset = PermutationOffset[Dimension - 1];
608 Возвращает (Permutation[Offset + Index % 263u] * 69169u + Permutation[Offset + (Index / 263u) % 263u] * 263u + Permutation[Offset + (Index / 69169u) % 263u]) * float(0x1.fffffcp-1 / 18191447u)
```

<a id="sym-921745"></a>

## Halton_Sample269

Shaders/Private/HaltonUtilities.ush, строка 613 · function

```
float Halton_Sample269(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 613–620

```
615 Объявляет — int Dimension = 56;
616 Объявляет — int Offset = PermutationOffset[Dimension - 1];
617 Возвращает (Permutation[Offset + Index % 269u] * 72361u + Permutation[Offset + (Index / 269u) % 269u] * 269u + Permutation[Offset + (Index / 72361u) % 269u]) * float(0x1.fffffcp-1 / 19465109u)
```

<a id="sym-921746"></a>

## Halton_Sample271

Shaders/Private/HaltonUtilities.ush, строка 622 · function

```
float Halton_Sample271(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 622–629

```
624 Объявляет — int Dimension = 57;
625 Объявляет — int Offset = PermutationOffset[Dimension - 1];
626 Возвращает (Permutation[Offset + Index % 271u] * 73441u + Permutation[Offset + (Index / 271u) % 271u] * 271u + Permutation[Offset + (Index / 73441u) % 271u]) * float(0x1.fffffcp-1 / 19902511u)
```

<a id="sym-921747"></a>

## Halton_Sample277

Shaders/Private/HaltonUtilities.ush, строка 631 · function

```
float Halton_Sample277(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 631–638

```
633 Объявляет — int Dimension = 58;
634 Объявляет — int Offset = PermutationOffset[Dimension - 1];
635 Возвращает (Permutation[Offset + Index % 277u] * 76729u + Permutation[Offset + (Index / 277u) % 277u] * 277u + Permutation[Offset + (Index / 76729u) % 277u]) * float(0x1.fffffcp-1 / 21253933u)
```

<a id="sym-921748"></a>

## Halton_Sample281

Shaders/Private/HaltonUtilities.ush, строка 640 · function

```
float Halton_Sample281(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 640–647

```
642 Объявляет — int Dimension = 59;
643 Объявляет — int Offset = PermutationOffset[Dimension - 1];
644 Возвращает (Permutation[Offset + Index % 281u] * 78961u + Permutation[Offset + (Index / 281u) % 281u] * 281u + Permutation[Offset + (Index / 78961u) % 281u]) * float(0x1.fffffcp-1 / 22188041u)
```

<a id="sym-921749"></a>

## Halton_Sample283

Shaders/Private/HaltonUtilities.ush, строка 649 · function

```
float Halton_Sample283(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 649–656

```
651 Объявляет — int Dimension = 60;
652 Объявляет — int Offset = PermutationOffset[Dimension - 1];
653 Возвращает (Permutation[Offset + Index % 283u] * 80089u + Permutation[Offset + (Index / 283u) % 283u] * 283u + Permutation[Offset + (Index / 80089u) % 283u]) * float(0x1.fffffcp-1 / 22665187u)
```

<a id="sym-921750"></a>

## Halton_Sample293

Shaders/Private/HaltonUtilities.ush, строка 658 · function

```
float Halton_Sample293(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 658–665

```
660 Объявляет — int Dimension = 61;
661 Объявляет — int Offset = PermutationOffset[Dimension - 1];
662 Возвращает (Permutation[Offset + Index % 293u] * 85849u + Permutation[Offset + (Index / 293u) % 293u] * 293u + Permutation[Offset + (Index / 85849u) % 293u]) * float(0x1.fffffcp-1 / 25153757u)
```

<a id="sym-921751"></a>

## Halton_Sample307

Shaders/Private/HaltonUtilities.ush, строка 667 · function

```
float Halton_Sample307(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 667–674

```
669 Объявляет — int Dimension = 62;
670 Объявляет — int Offset = PermutationOffset[Dimension - 1];
671 Возвращает (Permutation[Offset + Index % 307u] * 94249u + Permutation[Offset + (Index / 307u) % 307u] * 307u + Permutation[Offset + (Index / 94249u) % 307u]) * float(0x1.fffffcp-1 / 28934443u)
```

<a id="sym-921752"></a>

## Halton_Sample311

Shaders/Private/HaltonUtilities.ush, строка 676 · function

```
float Halton_Sample311(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 676–683

```
678 Объявляет — int Dimension = 63;
679 Объявляет — int Offset = PermutationOffset[Dimension - 1];
680 Возвращает (Permutation[Offset + Index % 311u] * 96721u + Permutation[Offset + (Index / 311u) % 311u] * 311u + Permutation[Offset + (Index / 96721u) % 311u]) * float(0x1.fffffcp-1 / 30080231u)
```

<a id="sym-921753"></a>

## Halton_Sample313

Shaders/Private/HaltonUtilities.ush, строка 685 · function

```
float Halton_Sample313(unsigned int Index,PERMUTATION_BUFFER<int> Permutation,PERMUTATION_BUFFER<int> PermutationOffset)
```

AST · строки 685–692

```
687 Объявляет — int Dimension = 64;
688 Объявляет — int Offset = PermutationOffset[Dimension - 1];
689 Возвращает (Permutation[Offset + Index % 313u] * 97969u + Permutation[Offset + (Index / 313u) % 313u] * 313u + Permutation[Offset + (Index / 97969u) % 313u]) * float(0x1.fffffcp-1 / 30664297u)
```

<a id="sym-921754"></a>

## MurmurAdd

Shaders/Private/Hash.ush, строка 5 · function

```
uint MurmurAdd(uint Hash,uint Element)
```

AST · строки 5–15

```
7 Обновляет Element операцией *= с 0xcc9e2d51
8 Записывает в Element значение (Element << 15) | (Element >> (32 - 15))
9 Обновляет Element операцией *= с 0x1b873593
11 Обновляет Hash операцией ^= с Element
12 Записывает в Hash значение (Hash << 13) | (Hash >> (32 - 13))
13 Записывает в Hash значение Hash * 5 + 0xe6546b64
14 Возвращает Hash
```

<a id="sym-921755"></a>

## MurmurMix

Shaders/Private/Hash.ush, строка 17 · function

```
uint MurmurMix(uint Hash)
```

AST · строки 17–25

```
19 Обновляет Hash операцией ^= с Hash >> 16
20 Обновляет Hash операцией *= с 0x85ebca6b
21 Обновляет Hash операцией ^= с Hash >> 13
22 Обновляет Hash операцией *= с 0xc2b2ae35
23 Обновляет Hash операцией ^= с Hash >> 16
24 Возвращает Hash
```

<a id="sym-921756"></a>

## PCGHash

Shaders/Private/Hash.ush, строка 28 · function

```
uint PCGHash(uint Input)
```

AST · строки 28–33

```
30 Объявляет — uint State = Input * 747796405u + 2891336453u;
31 Объявляет — uint Word = ((State >> ((State >> 28u) + 4u)) ^ State) * 277803737u;
32 Возвращает (Word >> 22u) ^ Word
```

<a id="sym-921757"></a>

## XXHash32

Shaders/Private/Hash.ush, строка 37 · function

```
uint XXHash32(uint Input)
```

AST · строки 37–49

```
39 Объявляет — const uint PRIME32_2 = 2246822519U;
40 Объявляет — const uint PRIME32_3 = 3266489917U;
41 Объявляет — const uint PRIME32_4 = 668265263U;
42 Объявляет — const uint PRIME32_5 = 374761393U;
44 Объявляет — uint Hash = Input + PRIME32_5;
45 Записывает в Hash значение PRIME32_4 * ((Hash << 17) | (Hash >> (32 - 17)))
46 Записывает в Hash значение PRIME32_2 * (Hash ^ (Hash >> 15))
47 Записывает в Hash значение PRIME32_3 * (Hash ^ (Hash >> 13))
48 Возвращает Hash ^ (Hash >> 16)
```

<a id="sym-921758"></a>

## HashTableAdd

Shaders/Private/HashTable.ush, строка 26 · function

```
bool HashTableAdd(uint Key,inout uint Index)
```

AST с фрагментами · строки 26–67

```
29 Операция — Key++
34 Записывает в Index значение Index % HashTableSize
36 Объявляет — LOOP ALLOW_UAV_CONDITION for( uint i = 0;
38 Операция — i < HashTableSize
38 Фрагмент с неоднозначным синтаксисом — i++ )
40 Объявляет — uint StoredKey = RWHashTable[ Index ];
41 Если ( StoredKey != Key )
43   Если ( StoredKey != 0 )
45     Операция — Index++
46     Записывает в Index значение Index >= HashTableSize ? 0 : Index
47     Переходит к следующей итерации — continue;
50   Объявляет — uint PrevKey;
51   Вызывает InterlockedCompareExchange( RWHashTable[ Index ], 0, Key, PrevKey )
53   Если ( PrevKey == 0 )
54     Возвращает true
55   Иначе
55     Если ( PrevKey != Key )
57       Операция — Index++
58       Записывает в Index значение Index >= HashTableSize ? 0 : Index
59       Переходит к следующей итерации — continue;
63 Выходит из ближайшего цикла или switch — break;
66 Возвращает false
```

<a id="sym-921759"></a>

## HashTableFind

Shaders/Private/HashTable.ush, строка 72 · function

```
bool HashTableFind(uint Key,inout uint Index)
```

AST с фрагментами · строки 72–100

```
75 Операция — Key++
77 Записывает в Index значение Index % HashTableSize
79 Объявляет — LOOP ALLOW_UAV_CONDITION for( uint i = 0;
81 Операция — i < HashTableSize
81 Фрагмент с неоднозначным синтаксисом — i++ )
83 Объявляет — uint StoredKey = HashTable[ Index ];
84 Если ( StoredKey != Key )
86   Если ( StoredKey != 0 )
88     Операция — Index++
89     Записывает в Index значение Index >= HashTableSize ? 0 : Index
90     Переходит к следующей итерации — continue;
93   Возвращает false
96 Выходит из ближайшего цикла или switch — break;
99 Возвращает true
```

<a id="sym-921760"></a>

## Encode

Shaders/Private/HdrCustomResolveShaders.usf, строка 46 · function

```
float4 Encode(float4 Color)
```

AST · строки 46–49

```
48 Возвращает float4(Color.rgb * rcp(Color.r*0.299 + Color.g*0.587 + Color.b*0.114 + 1.0), Color.a)
```

<a id="sym-921761"></a>

## Decode

Shaders/Private/HdrCustomResolveShaders.usf, строка 51 · function

```
float4 Decode(float4 Color)
```

AST · строки 51–54

```
53 Возвращает float4(Color.rgb * rcp(Color.r*(-0.299) + Color.g*(-0.587) + Color.b*(-0.114) + 1.0), Color.a)
```

<a id="sym-921762"></a>

## LoadTexSample

Shaders/Private/HdrCustomResolveShaders.usf, строка 63 · function

```
void LoadTexSample(MSTextureType (float4,HDR_RESOLVE_NUM_SAMPLES)TargetTex,int2 P,int sampleIndex,inout float4 sampleSum,inout float weightSum)
```

AST · строки 63–67

```
65 Обновляет sampleSum операцией += с Encode(TargetTex.Load(P, sampleIndex))
66 Обновляет weightSum операцией += с 1
```

<a id="sym-921763"></a>

## MSTextureType

Shaders/Private/HdrCustomResolveShaders.usf, строка 69 · prototype

```
MSTextureType(float4,HDR_RESOLVE_NUM_SAMPLES)
```

[Одноимённые определения макроса](macros.md#macro-1566)

<a id="sym-921764"></a>

## GetFogStructData

Shaders/Private/HeightFogCommon.ush, строка 95 · function

```
FogStructData GetFogStructData(uint EyeIndex)
```

AST с фрагментами · строки 95–152

```
97 Объявляет — FogStructData Out;
98 Ветка препроцессора — #if MOBILE_MULTI_VIEW && SHADING_PATH_MOBILE && PIXELSHADER
99   Объявляет — BRANCH if (EyeIndex == 0)
102   Операция — #endif
103   Записывает в Out.ExponentialFogParameters значение FogStruct.ExponentialFogParameters
104   Записывает в Out.ExponentialFogParameters2 значение FogStruct.ExponentialFogParameters2
105   Записывает в Out.ExponentialFogColorParameter значение FogStruct.ExponentialFogColorParameter
106   Записывает в Out.ExponentialFogParameters3 значение FogStruct.ExponentialFogParameters3
107   Записывает в Out.SkyAtmosphereAmbientContributionColorScale значение FogStruct.SkyAtmosphereAmbientContributionColorScale
108   Записывает в Out.InscatteringLightDirection значение FogStruct.InscatteringLightDirection
109   Записывает в Out.DirectionalInscatteringColor значение FogStruct.DirectionalInscatteringColor
110   Записывает в Out.SinCosInscatteringColorCubemapRotation значение FogStruct.SinCosInscatteringColorCubemapRotation
111   Записывает в Out.FogInscatteringTextureParameters значение FogStruct.FogInscatteringTextureParameters
112   Записывает в Out.EndDistance значение FogStruct.EndDistance
113   Записывает в Out.ApplyVolumetricFog значение FogStruct.ApplyVolumetricFog
114   Записывает в Out.VolumetricFogStartDistance значение FogStruct.VolumetricFogStartDistance
115   Записывает в Out.VolumetricFogNearFadeInDistanceInv значение FogStruct.VolumetricFogNearFadeInDistanceInv
116   Записывает в Out.VolumetricFogAlbedo значение FogStruct.VolumetricFogAlbedo
117   Записывает в Out.VolumetricFogPhaseG значение FogStruct.VolumetricFogPhaseG
118   Записывает в Out.SkyLightCaptureAffectsHeightFogStrength значение FogStruct.SkyLightCaptureAffectsHeightFogStrength
119   Записывает в Out.SkyLightCaptureAffectsHeightFogRoughness значение FogStruct.SkyLightCaptureAffectsHeightFogRoughness
120   Записывает в Out.SkyLightCaptureAffectsHeightFogMipCount значение FogStruct.SkyLightCaptureAffectsHeightFogMipCount
124   Ветка препроцессора — #if MOBILE_MULTI_VIEW && SHADING_PATH_MOBILE && PIXELSHADER
126   Операция — else { Out.ExponentialFogParameters = FogStructISR.ExponentialFogParameters
129   Записывает в Out.ExponentialFogParameters2 значение FogStructISR.ExponentialFogParameters2
130   Записывает в Out.ExponentialFogColorParameter значение FogStructISR.ExponentialFogColorParameter
131   Записывает в Out.ExponentialFogParameters3 значение FogStructISR.ExponentialFogParameters3
132   Записывает в Out.SkyAtmosphereAmbientContributionColorScale значение FogStructISR.SkyAtmosphereAmbientContributionColorScale
133   Записывает в Out.InscatteringLightDirection значение FogStructISR.InscatteringLightDirection
134   Записывает в Out.DirectionalInscatteringColor значение FogStructISR.DirectionalInscatteringColor
135   Записывает в Out.SinCosInscatteringColorCubemapRotation значение FogStructISR.SinCosInscatteringColorCubemapRotation
136   Записывает в Out.FogInscatteringTextureParameters значение FogStructISR.FogInscatteringTextureParameters
137   Записывает в Out.EndDistance значение FogStructISR.EndDistance
138   Записывает в Out.ApplyVolumetricFog значение FogStructISR.ApplyVolumetricFog
139   Записывает в Out.VolumetricFogStartDistance значение FogStructISR.VolumetricFogStartDistance
140   Записывает в Out.VolumetricFogNearFadeInDistanceInv значение FogStructISR.VolumetricFogNearFadeInDistanceInv
141   Записывает в Out.VolumetricFogAlbedo значение FogStructISR.VolumetricFogAlbedo
142   Записывает в Out.VolumetricFogPhaseG значение FogStructISR.VolumetricFogPhaseG
143   Записывает в Out.SkyLightCaptureAffectsHeightFogStrength значение FogStruct.SkyLightCaptureAffectsHeightFogStrength
144   Записывает в Out.SkyLightCaptureAffectsHeightFogRoughness значение FogStruct.SkyLightCaptureAffectsHeightFogRoughness
145   Записывает в Out.SkyLightCaptureAffectsHeightFogMipCount значение FogStruct.SkyLightCaptureAffectsHeightFogMipCount
149   Фрагмент с неоднозначным синтаксисом — }
151 Возвращает Out
```

<a id="sym-921765"></a>

## ComputeInscatteringColor

Shaders/Private/HeightFogCommon.ush, строка 154 · function

```
float3 ComputeInscatteringColor(float3 CameraToReceiver,float CameraToReceiverLength,FogStructData FogData,uint EyeIndex)
```

AST с фрагментами · строки 154–198

```
156 Объявляет — half3 Inscattering = FogData.ExponentialFogColorParameter.xyz;
158 Ветка препроцессора — #if PERMUTATION_SUPPORT_FOG_INSCATTERING_TEXTURE
159   Объявляет — BRANCH if (FogData.ExponentialFogParameters3.z > 0)
162   Объявляет — float FadeAlpha = saturate(CameraToReceiverLength * FogData.FogInscatteringTextureParameters.x + FogData.FogInscatteringTextureParameters.y);
163   Объявляет — float3 CubemapLookupVector = CameraToReceiver;
165   Записывает в CubemapLookupVector.xy значение float2(dot(CubemapLookupVector.xy, float2(FogData.SinCosInscatteringColorCubemapRotation.y, -FogData.SinCosInscatteringColorCubemapRotation.x)), dot(CubemapLookupVector.xy, FogData.SinCosInscatteringColorCubemapRotation.xy))
166   Объявляет — float3 DirectionalColor;
167   Объявляет — float3 NonDirectionalColor;
170   Ветка препроцессора — #if MOBILE_MULTI_VIEW && SHADING_PATH_MOBILE && PIXELSHADER
171     Если (EyeIndex == 0)
173       Операция — #endif
174       Записывает в DirectionalColor значение TextureCubeSampleLevel(FogStruct.FogInscatteringColorCubemap, SharedFogInColorScatteringSampler, CubemapLookupVector, 0).xyz
175       Записывает в NonDirectionalColor значение TextureCubeSampleLevel(FogStruct.FogInscatteringColorCubemap, SharedFogInColorScatteringSampler, CubemapLookupVector, FogData.FogInscatteringTextureParameters.z).xyz
176       Ветка препроцессора — #if MOBILE_MULTI_VIEW && SHADING_PATH_MOBILE && PIXELSHADER
178     Иначе
180       Записывает в DirectionalColor значение TextureCubeSampleLevel(FogStructISR.FogInscatteringColorCubemap, SharedFogInColorScatteringSampler, CubemapLookupVector, 0).xyz
181       Записывает в NonDirectionalColor значение TextureCubeSampleLevel(FogStructISR.FogInscatteringColorCubemap, SharedFogInColorScatteringSampler, CubemapLookupVector, FogData.FogInscatteringTextureParameters.z).xyz
184   Обновляет Inscattering операцией *= с lerp(NonDirectionalColor, DirectionalColor, FadeAlpha)
189 Ветка препроцессора — #if PROJECT_SUPPORT_SKY_ATMOSPHERE_AFFECTS_HEIGHFOG
190   Объявляет — float3 SkyAmbient = FogData.SkyAtmosphereAmbientContributionColorScale.rgb * View.SkyAtmosphereHeightFogContribution.xxx * GetViewDistanceSkyLightColor();
191   Ветка препроцессора — #if PROJECT_EXPFOG_MATCHES_VFOG
192     Обновляет SkyAmbient операцией *= с FogData.VolumetricFogAlbedo
194   Обновляет Inscattering операцией += с SkyAmbient
197 Возвращает Inscattering
```

<a id="sym-921766"></a>

## ComputeInscatteringColor

Shaders/Private/HeightFogCommon.ush, строка 200 · function

```
float3 ComputeInscatteringColor(float3 CameraToReceiver,float CameraToReceiverLength)
```

AST · строки 200–203

```
202 Возвращает ComputeInscatteringColor(CameraToReceiver, CameraToReceiverLength, GetFogStructData(0), 0)
```

<a id="sym-921767"></a>

## CalculateLineIntegralShared

Shaders/Private/HeightFogCommon.ush, строка 207 · function

```
float CalculateLineIntegralShared(float FogHeightFalloff,float RayDirectionZ,float RayOriginTerms)
```

AST · строки 207–214

```
209 Объявляет — float Falloff = max(-127.0f, FogHeightFalloff * RayDirectionZ);
210 Объявляет — float LineIntegral = ( 1.0f - exp2(-Falloff) ) / Falloff;
211 Объявляет — float LineIntegralTaylor = log(2.0) - ( 0.5 * Pow2( log(2.0) ) ) * Falloff;
213 Возвращает RayOriginTerms * ( abs(Falloff) > FLT_EPSILON2 ? LineIntegral : LineIntegralTaylor )
```

<a id="sym-921768"></a>

## PreComputeFogOriginFactor

Shaders/Private/HeightFogCommon.ush, строка 216 · function

```
float PreComputeFogOriginFactor(float OriginHeight,float FogHeight,float FogFalloff,float FogDensity)
```

AST · строки 216–225

```
219 Объявляет — const float CollapsedFogParameterPower = clamp( -FogFalloff * (OriginHeight - FogHeight), -126.f + 1.f, // min and max exponent values for IEEE floating points (http://en.wikipedia.org/wiki/IEEE_floating_point) +127.f - 1.f );
224 Возвращает FogDensity * pow(2.0f, CollapsedFogParameterPower)
```

<a id="sym-921769"></a>

## GetExponentialHeightFog

Shaders/Private/HeightFogCommon.ush, строка 228 · function

```
half4 GetExponentialHeightFog(float3 WorldPositionRelativeToCamera,float ExcludeDistance,uint EyeIndex,ViewState InView,bool bOverrideOrigin=false,float3 OverrideRayStartRelativeToCamera=0.0f.xxx,float3 OverrideRayDir=0.0f.xxx,float OverrideRayLength=0.0f)
```

AST с фрагментами · строки 228–418

```
230 Объявляет — FogStructData FogData = GetFogStructData(EyeIndex);
232 Объявляет — float3 WorldCameraOrigin = DFHackToFloat(InView.WorldCameraOrigin);
233 Объявляет — float3 CameraToReceiver = WorldPositionRelativeToCamera;
236 Если (bOverrideOrigin)
239   Обновляет WorldCameraOrigin операцией += с OverrideRayStartRelativeToCamera
240   Записывает в CameraToReceiver значение OverrideRayDir * OverrideRayLength
241   Записывает в FogData.ExponentialFogParameters.x значение PreComputeFogOriginFactor(WorldCameraOrigin.z, FogData.ExponentialFogParameters3.y, FogData.ExponentialFogParameters.y, FogData.ExponentialFogParameters3.x)
242   Записывает в FogData.ExponentialFogParameters2.x значение PreComputeFogOriginFactor(WorldCameraOrigin.z, FogData.ExponentialFogParameters2.w, FogData.ExponentialFogParameters2.y, FogData.ExponentialFogParameters2.z)
245 Объявляет — const half MinFogOpacity = FogData.ExponentialFogColorParameter.w;
246 Объявляет — const float MaxWorldObserverHeight = FogData.ExponentialFogParameters.z;
248 Объявляет — const float3 WorldObserverOrigin = float3(WorldCameraOrigin.xy, min(WorldCameraOrigin.z, MaxWorldObserverHeight));
251 Объявляет — const float CameraToReceiverLenXYSqr = dot(CameraToReceiver.xy, CameraToReceiver.xy);
252 Если (FogData.EndDistance > 0.0f && CameraToReceiverLenXYSqr > (FogData.EndDistance * FogData.EndDistance))
254   Обновляет CameraToReceiver операцией *= с FogData.EndDistance / sqrt(max(1.0, CameraToReceiverLenXYSqr))
257 Обновляет CameraToReceiver.z операцией += с WorldCameraOrigin.z - WorldObserverOrigin.z
258 Объявляет — float CameraToReceiverLengthSqr = dot(CameraToReceiver, CameraToReceiver);
259 Объявляет — float CameraToReceiverLengthInv = rsqrt(max(CameraToReceiverLengthSqr, 0.00000001f));
260 Объявляет — float CameraToReceiverLength = CameraToReceiverLengthSqr * CameraToReceiverLengthInv;
261 Объявляет — half3 CameraToReceiverNormalized = CameraToReceiver * CameraToReceiverLengthInv;
263 Объявляет — float RayOriginTerms = FogData.ExponentialFogParameters.x;
264 Объявляет — float RayOriginTermsSecond = FogData.ExponentialFogParameters2.x;
265 Объявляет — float RayLength = CameraToReceiverLength;
266 Объявляет — float RayDirectionZ = CameraToReceiver.z;
268 Ветка препроцессора — #if USE_GLOBAL_CLIP_PLANE
270   Объявляет — BRANCH // While rendering a planar reflection with a clip plane, we must compute analytical fog using a camera path starting from the plane, rather than the virtual camera origin if (dot(InView.GlobalClippingPlane.xyz, 1) > 0.0f)
274   Объявляет — float CameraOriginPlaneDistance = dot(InView.GlobalClippingPlane, float4(WorldObserverOrigin + DFHackToFloat(InView.PreViewTranslation), 1));
275   Объявляет — float PlaneIntersectionTime = -CameraOriginPlaneDistance / dot(CameraToReceiver, InView.GlobalClippingPlane.xyz);
278   Если (PlaneIntersectionTime > 0 && PlaneIntersectionTime < 1)
280     Записывает в ExcludeDistance значение max(ExcludeDistance, PlaneIntersectionTime * CameraToReceiverLength)
287 Ветка препроцессора — #if PERMUTATION_SUPPORT_FOG_START_DISTANCE
288   Записывает в ExcludeDistance значение max(ExcludeDistance, FogData.ExponentialFogParameters.w)
289   Если (ExcludeDistance > 0)
291     Объявляет — float ExcludeIntersectionTime = ExcludeDistance * CameraToReceiverLengthInv;
292     Объявляет — float CameraToExclusionIntersectionZ = ExcludeIntersectionTime * CameraToReceiver.z;
293     Объявляет — float ExclusionIntersectionZ = WorldObserverOrigin.z + CameraToExclusionIntersectionZ;
294     Объявляет — float ExclusionIntersectionToReceiverZ = CameraToReceiver.z - CameraToExclusionIntersectionZ;
297     Записывает в RayLength значение (1.0f - ExcludeIntersectionTime) * CameraToReceiverLength
298     Записывает в RayDirectionZ значение ExclusionIntersectionToReceiverZ
300     Объявляет — float Exponent = max(-127.0f, FogData.ExponentialFogParameters.y * (ExclusionIntersectionZ - FogData.ExponentialFogParameters3.y));
301     Записывает в RayOriginTerms значение FogData.ExponentialFogParameters3.x * exp2(-Exponent)
303     Объявляет — float ExponentSecond = max(-127.0f, FogData.ExponentialFogParameters2.y * (ExclusionIntersectionZ - FogData.ExponentialFogParameters2.w));
304     Записывает в RayOriginTermsSecond значение FogData.ExponentialFogParameters2.z * exp2(-ExponentSecond)
309 Объявляет — float ExponentialHeightLineIntegralShared = CalculateLineIntegralShared(FogData.ExponentialFogParameters.y, RayDirectionZ, RayOriginTerms);
310 Ветка препроцессора — #if PERMUTATION_SUPPORT_FOG_SECOND_TERM
311   Обновляет ExponentialHeightLineIntegralShared операцией += с CalculateLineIntegralShared(FogData.ExponentialFogParameters2.y, RayDirectionZ, RayOriginTermsSecond)
314 Объявляет — float ExponentialHeightLineIntegral = ExponentialHeightLineIntegralShared * RayLength;
316 Объявляет — half3 InscatteringColor = ComputeInscatteringColor(CameraToReceiver, CameraToReceiverLength, FogData, EyeIndex);
317 Объявляет — half3 DirectionalInscattering = 0;
319 Ветка препроцессора — #if PERMUTATION_SUPPORT_FOG_DIRECTIONAL_LIGHT_INSCATTERING
321   Объявляет — BRANCH if (FogData.InscatteringLightDirection.w >= 0 #if PERMUTATION_SUPPORT_FOG_INSCATTERING_TEXTURE && FogData.ExponentialFogParameters3.z == 0 #endif )
328   Ветка препроцессора — #if PROJECT_SUPPORT_SKY_ATMOSPHERE_AFFECTS_HEIGHFOG
329     Объявляет — const float UniformPhaseFunction = 1.0f / (4.0f * PI);
330     Объявляет — half3 DirectionalInscatteringColor;
331     Объявляет — half3 DirectionalLightInscattering;
334     Записывает в DirectionalInscatteringColor значение FogData.DirectionalInscatteringColor.xyz + InView.SkyAtmosphereHeightFogContribution * InView.AtmosphereLightIlluminanceOnGroundPostTransmittance[0].rgb
335     Записывает в DirectionalLightInscattering значение DirectionalInscatteringColor
336     Ветка препроцессора — #if PROJECT_EXPFOG_MATCHES_VFOG
337       Операция — * HenyeyGreensteinPhase(FogData.VolumetricFogPhaseG, dot(-CameraToReceiverNormalized, InView.AtmosphereLightDirection[0].xyz))
338       Ветка препроцессора — #else
339         Операция — * pow(saturate(dot(CameraToReceiverNormalized, InView.AtmosphereLightDirection[0].xyz)), FogData.DirectionalInscatteringColor.w) * UniformPhaseFunction
342     Если (InView.AtmosphereLightIlluminanceOnGroundPostTransmittance[1].a > 0.0f)
344       Записывает в DirectionalInscatteringColor значение FogData.DirectionalInscatteringColor.xyz + InView.SkyAtmosphereHeightFogContribution * InView.AtmosphereLightIlluminanceOnGroundPostTransmittance[1].rgb
345       Обновляет DirectionalLightInscattering операцией += с DirectionalInscatteringColor
346       Ветка препроцессора — #if PROJECT_EXPFOG_MATCHES_VFOG
347         Операция — * HenyeyGreensteinPhase(FogData.VolumetricFogPhaseG, dot(-CameraToReceiverNormalized, InView.AtmosphereLightDirection[1].xyz))
348         Ветка препроцессора — #else
349           Операция — * pow(saturate(dot(CameraToReceiverNormalized, InView.AtmosphereLightDirection[1].xyz)), FogData.DirectionalInscatteringColor.w) * UniformPhaseFunction
352     Ветка препроцессора — #else
354       Объявляет — half3 DirectionalLightInscattering = FogData.DirectionalInscatteringColor.xyz
355       Ветка препроцессора — #if PROJECT_EXPFOG_MATCHES_VFOG
356         Операция — * HenyeyGreensteinPhase(FogData.VolumetricFogPhaseG, dot(-CameraToReceiverNormalized, InView.AtmosphereLightDirection[0].xyz))
357         Ветка препроцессора — #else
358           Операция — * pow(saturate(dot(CameraToReceiverNormalized, FogData.InscatteringLightDirection.xyz)), FogData.DirectionalInscatteringColor.w)
363   Объявляет — float DirectionalInscatteringStartDistance = PROJECT_EXPFOG_MATCHES_VFOG ? 0.0 : FogData.InscatteringLightDirection.w;
364   Объявляет — float DirExponentialHeightLineIntegral = ExponentialHeightLineIntegralShared * max(RayLength - DirectionalInscatteringStartDistance, 0.0f);
366   Объявляет — half DirectionalInscatteringFogFactor = saturate(exp2(-DirExponentialHeightLineIntegral));
368   Записывает в DirectionalInscattering значение DirectionalLightInscattering * (1 - DirectionalInscatteringFogFactor)
372 Ветка препроцессора — #if SUPPORTS_SKYLIGHTCAPTURE_AFFECTS_HEIGHTFOGINSCATTERING
373   Если (FogData.SkyLightCaptureAffectsHeightFogStrength > 0.0f && View.RenderingReflectionCaptureMask == 0)
375     Объявляет — float3 CubemapLookupVector = CameraToReceiver;
376     Объявляет — float AbsoluteSpecularMip = ComputeReflectionCaptureMipFromRoughness(FogData.SkyLightCaptureAffectsHeightFogRoughness, FogData.SkyLightCaptureAffectsHeightFogMipCount);
377     Объявляет — float3 SkyLightInscatteringColor = View.SkyLightColor.rgb * TextureCubeSampleLevel(FogStruct.FogInscatteringColorCubemap, SharedFogInColorScatteringSampler, CubemapLookupVector, AbsoluteSpecularMip).xyz;
384     Записывает в DirectionalInscattering значение lerp(DirectionalInscattering, 0.0f, FogData.SkyLightCaptureAffectsHeightFogStrength)
385     Записывает в InscatteringColor значение lerp(InscatteringColor, SkyLightInscatteringColor, FogData.SkyLightCaptureAffectsHeightFogStrength)
389 Ветка препроцессора — #if PROJECT_EXPFOG_MATCHES_VFOG
390   Обновляет DirectionalInscattering операцией *= с FogData.VolumetricFogAlbedo
394 Объявляет — half ExpFogFactor = max(saturate(exp2(-ExponentialHeightLineIntegral)), MinFogOpacity);
396 Объявляет — FLATTEN if (FogData.ExponentialFogParameters3.w > 0 && CameraToReceiverLength > FogData.ExponentialFogParameters3.w)
399 Записывает в ExpFogFactor значение 1
400 Записывает в DirectionalInscattering значение 0
404 Ветка препроцессора — #if (MATERIALBLENDING_ADDITIVE || MATERIALBLENDING_MODULATE) && !FOG_MATERIALBLENDING_OVERRIDE
405   Объявляет — half3 FogColor = 0.0;
406   Ветка препроцессора — #else
407     Объявляет — half3 FogColor = (InscatteringColor) * (1 - ExpFogFactor) + DirectionalInscattering;
410 Ветка препроцессора — #if SUPPORT_PRIMITIVE_ALPHA_HOLDOUT
411   Если (IsExponentialFogHoldout(View.EnvironmentComponentsFlags) && View.bPrimitiveAlphaHoldoutEnabled)
413     Обновляет FogColor.rgb операцией *= с 0
417 Возвращает half4(FogColor, ExpFogFactor)
```

<a id="sym-921770"></a>

## GetExponentialHeightFog

Shaders/Private/HeightFogCommon.ush, строка 421 · function

```
half4 GetExponentialHeightFog(float3 WorldPositionRelativeToCamera,float ExcludeDistance)
```

AST · строки 421–424

```
423 Возвращает GetExponentialHeightFog(WorldPositionRelativeToCamera, ExcludeDistance, 0, GetPrimaryView())
```

<a id="sym-921771"></a>

## CalculateHeightFog

Shaders/Private/HeightFogCommon.ush, строка 427 · function

```
half4 CalculateHeightFog(float3 WorldPositionRelativeToCamera,uint EyeIndex,ViewState InView)
```

AST · строки 427–455

```
429 Если (InView.RenderingReflectionCaptureMask == 0.0f && !IsExponentialFogRenderedInMain(InView.EnvironmentComponentsFlags))
431   Возвращает float4(0.0f, 0.0f, 0.0f, 1.0f)
434 Объявляет — float ExcludeDistance = 0;
435 Ветка препроцессора — #if PERMUTATION_SUPPORT_VOLUMETRIC_FOG
436   Объявляет — float CosAngle = dot(normalize(WorldPositionRelativeToCamera), InView.ViewForward);
438   Ветка препроцессора — #if NEEDS_BASEPASS_VERTEX_FOGGING
442     Записывает в ExcludeDistance значение InView.VolumetricFogMaxDistance
443     Ветка препроцессора — #else
448       Объявляет — float InvCosAngle = (CosAngle > FLT_EPSILON) ? rcp(CosAngle) : 0;
449       Записывает в ExcludeDistance значение InView.VolumetricFogMaxDistance * InvCosAngle
453 Объявляет — half4 FogInscatteringAndOpacity = GetExponentialHeightFog(WorldPositionRelativeToCamera, ExcludeDistance, EyeIndex, InView);
454 Возвращает FogInscatteringAndOpacity
```

<a id="sym-921772"></a>

## CalculateHeightFog

Shaders/Private/HeightFogCommon.ush, строка 458 · function

```
half4 CalculateHeightFog(float3 WorldPositionRelativeToCamera)
```

AST · строки 458–461

```
460 Возвращает CalculateHeightFog(WorldPositionRelativeToCamera, 0, GetPrimaryView())
```

<a id="sym-921773"></a>

## SampleVolumetricFog

Shaders/Private/HeightFogCommon.ush, строка 463 · function

```
float4 SampleVolumetricFog(float3 VolumeUV)
```

Возвращает результат Texture3DSampleLevel с аргументами FogStruct.IntegratedLightScattering, SharedIntegratedLightScatteringSampler, VolumeUV, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 463–466

```
465 Возвращает Texture3DSampleLevel(FogStruct.IntegratedLightScattering, SharedIntegratedLightScatteringSampler, VolumeUV, 0)
```

<a id="sym-921774"></a>

## SampleVolumetricFogFiltered

Shaders/Private/HeightFogCommon.ush, строка 473 · function

```
float4 SampleVolumetricFogFiltered(float3 VolumeUV)
```

AST · строки 473–533

```
475 Ветка препроцессора — #if PERMUTATION_VOLUMETRIC_FOG_FILTERING_QUALITY > 0
477   Объявляет — float3 PixelPos = VolumeUV * View.VolumetricFogGridSize + 0.5f;
478   Объявляет — uint3 PixelPosFloor = floor(PixelPos);
479   Объявляет — float3 Gradient = frac(PixelPos);
480   Объявляет — float3 OneMinusGradient = 1.0f - Gradient;
482   Объявляет — float3 w0 = 1.0 / 6.0 * OneMinusGradient * OneMinusGradient * OneMinusGradient;
483   Объявляет — float3 w1 = 2.0 / 3.0 - 0.5 * Gradient * Gradient * (2.0 - Gradient);
484   Объявляет — float3 w2 = 2.0 / 3.0 - 0.5 * OneMinusGradient * OneMinusGradient * (2.0 - OneMinusGradient);
485   Объявляет — float3 w3 = 1.0 / 6.0 * Gradient * Gradient * Gradient;
487   Объявляет — float3 g0 = w0 + w1;
488   Объявляет — float3 g1 = w2 + w3;
489   Объявляет — float3 h0 = View.VolumetricFogInvGridSize * ((w1 / g0) - 1.5 + PixelPosFloor);
490   Объявляет — float3 h1 = View.VolumetricFogInvGridSize * ((w3 / g1) + 0.5 + PixelPosFloor);
491   Записывает в h1.xy значение min(h1.xy, View.VolumetricFogUVMax)
492   Записывает в h0.z значение VolumeUV.z
495 Ветка препроцессора — #if PERMUTATION_VOLUMETRIC_FOG_FILTERING_QUALITY == 2
497   Объявляет — float4 tex000 = SampleVolumetricFog(h0);
498   Объявляет — float4 tex100 = SampleVolumetricFog(float3(h1.x, h0.y, h0.z));
499   Записывает в tex000 значение lerp(tex100, tex000, g0.x)
501   Объявляет — float4 tex010 = SampleVolumetricFog(float3(h0.x, h1.y, h0.z));
502   Объявляет — float4 tex110 = SampleVolumetricFog(float3(h1.x, h1.y, h0.z));
503   Записывает в tex010 значение lerp(tex110, tex010, g0.x)
504   Записывает в tex000 значение lerp(tex010, tex000, g0.y)
506   Объявляет — float4 tex001 = SampleVolumetricFog(float3(h0.x, h0.y, h1.z));
507   Объявляет — float4 tex101 = SampleVolumetricFog(float3(h1.x, h0.y, h1.z));
508   Записывает в tex001 значение lerp(tex101, tex001, g0.x)
510   Объявляет — float4 tex011 = SampleVolumetricFog(float3(h0.x, h1.y, h1.z));
511   Объявляет — float4 tex111 = SampleVolumetricFog(h1);
512   Записывает в tex011 значение lerp(tex111, tex011, g0.x)
513   Записывает в tex001 значение lerp(tex011, tex001, g0.y)
515   Возвращает lerp(tex001, tex000, g0.z)
516   Ветка препроцессора — #elif PERMUTATION_VOLUMETRIC_FOG_FILTERING_QUALITY == 1
518     Объявляет — float4 tex000 = SampleVolumetricFog(h0);
519     Объявляет — float4 tex100 = SampleVolumetricFog(float3(h1.x, h0.y, h0.z));
520     Записывает в tex000 значение lerp(tex100, tex000, g0.x)
522     Объявляет — float4 tex010 = SampleVolumetricFog(float3(h0.x, h1.y, h0.z));
523     Объявляет — float4 tex110 = SampleVolumetricFog(float3(h1.x, h1.y, h0.z));
524     Записывает в tex010 значение lerp(tex110, tex010, g0.x)
526     Возвращает lerp(tex010, tex000, g0.y)
527     Ветка препроцессора — #else
529       Возвращает SampleVolumetricFog(VolumeUV)
```

<a id="sym-921775"></a>

## CombineVolumetricFog

Shaders/Private/HeightFogCommon.ush, строка 535 · function

```
float4 CombineVolumetricFog(float4 GlobalFog,float3 VolumeUV,uint EyeIndex,float SceneDepth,ViewState InView)
```

AST · строки 535–585

```
537 Объявляет — float4 VolumetricFogLookup = float4(0, 0, 0, 1);
539 Если (InView.RenderingReflectionCaptureMask == 0.0f && !IsExponentialFogRenderedInMain(InView.EnvironmentComponentsFlags))
541   Возвращает VolumetricFogLookup
544 Ветка препроцессора — #if PERMUTATION_SUPPORT_VOLUMETRIC_FOG
545   Объявляет — float VolFogStartDistance = 0.0f;
546   Если (FogStruct.ApplyVolumetricFog > 0)
548     Ветка препроцессора — #if INSTANCED_STEREO || (MOBILE_MULTI_VIEW && SHADING_PATH_MOBILE && PIXELSHADER)
549       Если (EyeIndex == 0)
551         Записывает в VolFogStartDistance значение FogStruct.VolumetricFogStartDistance
552         Записывает в VolumetricFogLookup значение Texture3DSampleLevel(FogStruct.IntegratedLightScattering, SharedIntegratedLightScatteringSampler, VolumeUV, 0)
554       Иначе
556         Записывает в VolFogStartDistance значение FogStructISR.VolumetricFogStartDistance
557         Записывает в VolumetricFogLookup значение Texture3DSampleLevel(FogStructISR.IntegratedLightScattering, SharedIntegratedLightScatteringSampler, VolumeUV, 0)
559       Ветка препроцессора — #else
560         Записывает в VolFogStartDistance значение FogStruct.VolumetricFogStartDistance
561         Записывает в VolumetricFogLookup значение SampleVolumetricFogFiltered(VolumeUV)
565     Обновляет VolumetricFogLookup.rgb операцией *= с InView.OneOverPreExposure
570   Записывает в VolumetricFogLookup значение lerp(float4(0, 0, 0, 1), VolumetricFogLookup, saturate((SceneDepth - VolFogStartDistance) * 100000000.0f))
576 Ветка препроцессора — #if SUPPORT_PRIMITIVE_ALPHA_HOLDOUT
577   Если (IsExponentialFogHoldout(InView.EnvironmentComponentsFlags) && InView.bPrimitiveAlphaHoldoutEnabled)
579     Обновляет VolumetricFogLookup.rgb операцией *= с 0
580     Обновляет GlobalFog.rgb операцией *= с 0
584 Возвращает float4(VolumetricFogLookup.rgb + GlobalFog.rgb * VolumetricFogLookup.a, VolumetricFogLookup.a * GlobalFog.a)
```

<a id="sym-921776"></a>

## CombineVolumetricFog

Shaders/Private/HeightFogCommon.ush, строка 587 · function

```
float4 CombineVolumetricFog(float4 GlobalFog,float3 VolumeUV,uint EyeIndex,float SceneDepth)
```

AST · строки 587–590

```
589 Возвращает CombineVolumetricFog(GlobalFog, VolumeUV, EyeIndex, SceneDepth, GetPrimaryView())
```

<a id="sym-921777"></a>

## ComputeNormalizedZSliceFromDepth

Shaders/Private/HeightFogCommon.ush, строка 592 · function

```
float ComputeNormalizedZSliceFromDepth(float SceneDepth,ViewState InView)
```

AST · строки 592–595

```
594 Возвращает log2(SceneDepth * InView.VolumetricFogGridZParams.x + InView.VolumetricFogGridZParams.y) * InView.VolumetricFogGridZParams.z * InView.VolumetricFogInvGridSize.z
```

<a id="sym-921778"></a>

## ComputeNormalizedZSliceFromDepth

Shaders/Private/HeightFogCommon.ush, строка 597 · function

```
float ComputeNormalizedZSliceFromDepth(float SceneDepth)
```

AST · строки 597–600

```
599 Возвращает ComputeNormalizedZSliceFromDepth(SceneDepth, GetPrimaryView())
```

<a id="sym-921779"></a>

## ComputeVolumeUVFromNDC

Shaders/Private/HeightFogCommon.ush, строка 602 · function

```
float3 ComputeVolumeUVFromNDC(float4 NDCPosition,ViewState InView)
```

AST · строки 602–607

```
604 Обновляет NDCPosition.xy операцией /= с NDCPosition.w
605 Объявляет — float3 VolumeUV = float3(NDCPosition.xy * float2(.5f, -.5f) + .5f, ComputeNormalizedZSliceFromDepth(NDCPosition.w, InView));
606 Возвращает min(VolumeUV * float3(InView.VolumetricFogScreenToResourceUV.xy, 1.0), float3(InView.VolumetricFogUVMax, 1.0))
```

<a id="sym-921780"></a>

## ComputeVolumeUVFromNDC

Shaders/Private/HeightFogCommon.ush, строка 609 · function

```
float3 ComputeVolumeUVFromNDC(float4 NDCPosition)
```

AST · строки 609–612

```
611 Возвращает ComputeVolumeUVFromNDC(NDCPosition, GetPrimaryView())
```

<a id="sym-921781"></a>

## ComputeVolumeUVFromTranslatedPos

Shaders/Private/HeightFogCommon.ush, строка 614 · function

```
float3 ComputeVolumeUVFromTranslatedPos(float3 TranslatedWorldPosition,float4x4 TranslatedWorldToClip,ViewState InView)
```

AST · строки 614–618

```
616 Объявляет — float4 NDCPosition = mul(float4(TranslatedWorldPosition, 1), TranslatedWorldToClip);
617 Возвращает ComputeVolumeUVFromNDC(NDCPosition, InView)
```

<a id="sym-921782"></a>

## ComputeVolumeUVFromTranslatedPos

Shaders/Private/HeightFogCommon.ush, строка 619 · function

```
float3 ComputeVolumeUVFromTranslatedPos(float3 TranslatedWorldPosition,float4x4 TranslatedWorldToClip)
```

AST · строки 619–622

```
621 Возвращает ComputeVolumeUVFromTranslatedPos(TranslatedWorldPosition, TranslatedWorldToClip, GetPrimaryView())
```

<a id="sym-921783"></a>

## ComputeVolumeUV_DEPRECATED

Shaders/Private/HeightFogCommon.ush, строка 623 · function

```
float3 ComputeVolumeUV_DEPRECATED(float3 WorldPosition,float4x4 WorldToClip)
```

AST · строки 623–627

```
625 Объявляет — float4 NDCPosition = mul(float4(WorldPosition, 1), WorldToClip);
626 Возвращает ComputeVolumeUVFromNDC(NDCPosition)
```

<a id="sym-921784"></a>

## ComputeVolumeUV

Shaders/Private/HeightFogCommon.ush, строка 628 · function

```
float3 ComputeVolumeUV(FDFVector3 WorldPosition,FDFInverseMatrix WorldToClip,ViewState InView)
```

AST · строки 628–632

```
630 Объявляет — float4 NDCPosition = DFMultiplyDemote(MakeDFVector(WorldPosition, 1.0f), WorldToClip);
631 Возвращает ComputeVolumeUVFromNDC(NDCPosition, InView)
```

<a id="sym-921785"></a>

## ComputeVolumeUV

Shaders/Private/HeightFogCommon.ush, строка 633 · function

```
float3 ComputeVolumeUV(FDFVector3 WorldPosition,FDFInverseMatrix WorldToClip)
```

AST · строки 633–636

```
635 Возвращает ComputeVolumeUV(WorldPosition, WorldToClip, GetPrimaryView())
```

<a id="sym-921786"></a>

## ComputeHistoryVolumeUVFromNDC

Shaders/Private/HeightFogCommon.ush, строка 638 · function

```
float3 ComputeHistoryVolumeUVFromNDC(float4 NDCPosition)
```

AST · строки 638–643

```
640 Обновляет NDCPosition.xy операцией /= с NDCPosition.w
641 Объявляет — float3 VolumeUV = float3(NDCPosition.xy * float2(.5f, -.5f) + .5f, ComputeNormalizedZSliceFromDepth(NDCPosition.w));
642 Возвращает min(VolumeUV * float3(View.VolumetricFogViewGridUVToPrevViewRectUV.xy * View.VolumetricFogPrevViewGridRectUVToResourceUV.xy, 1.0), float3(View.VolumetricFogPrevUVMaxForTemporalBlend, 1.0))
```

<a id="sym-921787"></a>

## ComputeHistoryVolumeUVFromTranslatedPos

Shaders/Private/HeightFogCommon.ush, строка 644 · function

```
float3 ComputeHistoryVolumeUVFromTranslatedPos(float3 TranslatedWorldPosition,float4x4 TranslatedWorldToClip)
```

AST · строки 644–648

```
646 Объявляет — float4 NDCPosition = mul(float4(TranslatedWorldPosition, 1), TranslatedWorldToClip);
647 Возвращает ComputeHistoryVolumeUVFromNDC(NDCPosition)
```

<a id="sym-921788"></a>

## ComputeHistoryVolumeUV

Shaders/Private/HeightFogCommon.ush, строка 649 · function

```
float3 ComputeHistoryVolumeUV(FDFVector3 WorldPosition,FDFInverseMatrix WorldToClip)
```

AST · строки 649–653

```
651 Объявляет — float4 NDCPosition = DFMultiplyDemote(MakeDFVector(WorldPosition, 1.0f), WorldToClip);
652 Возвращает ComputeHistoryVolumeUVFromNDC(NDCPosition)
```

<a id="sym-921789"></a>

## GetHeightfieldScaleBias

Shaders/Private/HeightfieldLightingShared.ush, строка 19 · function

```
float4 GetHeightfieldScaleBias(uint Index,out bool bHasSubsections)
```

AST · строки 19–26

```
21 Объявляет — float4 HeightfieldVector = HeightfieldDescriptions[Index * HEIGHTFIELD_DATA_STRIDE + 0];
23 Записывает в bHasSubsections значение HeightfieldVector.x < 0
24 Записывает в HeightfieldVector.x значение abs(HeightfieldVector.x)
25 Возвращает HeightfieldVector
```

<a id="sym-921790"></a>

## GetHeightfieldMinMaxUV

Shaders/Private/HeightfieldLightingShared.ush, строка 28 · function

```
float4 GetHeightfieldMinMaxUV(uint Index)
```

AST · строки 28–31

```
30 Возвращает HeightfieldDescriptions[Index * HEIGHTFIELD_DATA_STRIDE + 1]
```

<a id="sym-921791"></a>

## GetHeightfieldSize

Shaders/Private/HeightfieldLightingShared.ush, строка 33 · function

```
float2 GetHeightfieldSize(uint Index)
```

AST · строки 33–36

```
35 Возвращает HeightfieldDescriptions[Index * HEIGHTFIELD_DATA_STRIDE + 2].xy
```

<a id="sym-921792"></a>

## GetHeightfieldSizeInv

Shaders/Private/HeightfieldLightingShared.ush, строка 38 · function

```
float2 GetHeightfieldSizeInv(uint Index)
```

AST · строки 38–41

```
40 Возвращает HeightfieldDescriptions[Index * HEIGHTFIELD_DATA_STRIDE + 2].zw
```

<a id="sym-921793"></a>

## GetWorldToLocalRotT

Shaders/Private/HeightfieldLightingShared.ush, строка 43 · function

```
float3x3 GetWorldToLocalRotT(uint Index)
```

AST · строки 43–51

```
45 Объявляет — float4 M0 = HeightfieldDescriptions[Index * HEIGHTFIELD_DATA_STRIDE + 4];
46 Объявляет — float4 M1 = HeightfieldDescriptions[Index * HEIGHTFIELD_DATA_STRIDE + 5];
47 Объявляет — float4 M2 = HeightfieldDescriptions[Index * HEIGHTFIELD_DATA_STRIDE + 6];
49 Объявляет — float3x3 RelativeWorldToLocal = float3x3(M0.xyz, M1.xyz, M2.xyz);
50 Возвращает RelativeWorldToLocal
```

<a id="sym-921794"></a>

## GetWorldToLocal

Shaders/Private/HeightfieldLightingShared.ush, строка 53 · function

```
FDFInverseMatrix GetWorldToLocal(uint Index)
```

AST · строки 53–64

```
55 Объявляет — float3 PositionHigh = HeightfieldDescriptions[Index * HEIGHTFIELD_DATA_STRIDE + 3].xyz;
57 Объявляет — float4 M0 = HeightfieldDescriptions[Index * HEIGHTFIELD_DATA_STRIDE + 4];
58 Объявляет — float4 M1 = HeightfieldDescriptions[Index * HEIGHTFIELD_DATA_STRIDE + 5];
59 Объявляет — float4 M2 = HeightfieldDescriptions[Index * HEIGHTFIELD_DATA_STRIDE + 6];
61 Объявляет — float4x4 RelativeWorldToLocal = transpose(float4x4(M0, M1, M2, float4(0.0f, 0.0f, 0.0f, 1.0f)));
63 Возвращает MakeDFInverseMatrix4x3(PositionHigh, RelativeWorldToLocal)
```

<a id="sym-921795"></a>

## GetLocalToWorld

Shaders/Private/HeightfieldLightingShared.ush, строка 66 · function

```
FDFMatrix GetLocalToWorld(uint Index)
```

AST · строки 66–77

```
68 Объявляет — float3 PositionHigh = HeightfieldDescriptions[Index * HEIGHTFIELD_DATA_STRIDE + 3].xyz;
70 Объявляет — float4 M0 = HeightfieldDescriptions[Index * HEIGHTFIELD_DATA_STRIDE + 7];
71 Объявляет — float4 M1 = HeightfieldDescriptions[Index * HEIGHTFIELD_DATA_STRIDE + 8];
72 Объявляет — float4 M2 = HeightfieldDescriptions[Index * HEIGHTFIELD_DATA_STRIDE + 9];
74 Объявляет — float4x4 LocalToRelativeWorld = transpose(float4x4(M0, M1, M2, float4(0.0f, 0.0f, 0.0f, 1.0f)));
76 Возвращает MakeDFMatrix(PositionHigh, LocalToRelativeWorld)
```

<a id="sym-921796"></a>

## GetVisibilityMask

Shaders/Private/HeightfieldLightingShared.ush, строка 79 · function

```
float4 GetVisibilityMask(uint Index)
```

AST · строки 79–82

```
81 Возвращает HeightfieldDescriptions[Index * HEIGHTFIELD_DATA_STRIDE + 10]
```

<a id="sym-921797"></a>

## GetHeightfieldGPUSceneInstanceIndex

Shaders/Private/HeightfieldLightingShared.ush, строка 84 · function

```
uint GetHeightfieldGPUSceneInstanceIndex(uint HeightfieldIndex)
```

AST · строки 84–88

```
86 Объявляет — float4 V0 = HeightfieldDescriptions[HeightfieldIndex * HEIGHTFIELD_DATA_STRIDE + 11];
87 Возвращает asuint(V0.x)
```

<a id="sym-921798"></a>

## GetHeightfieldInvMaxScale

Shaders/Private/HeightfieldLightingShared.ush, строка 90 · function

```
float GetHeightfieldInvMaxScale(uint HeightfieldIndex)
```

AST · строки 90–94

```
92 Объявляет — float4 V0 = HeightfieldDescriptions[HeightfieldIndex * HEIGHTFIELD_DATA_STRIDE + 11];
93 Возвращает V0.y
```

<a id="sym-921799"></a>

## GetHeightfieldUV

Shaders/Private/HeightfieldLightingShared.ush, строка 96 · function

```
float2 GetHeightfieldUV(uint HeightfieldIndex,float2 LocalPosition,out float4 MinMaxHeightfieldUV)
```

AST · строки 96–113

```
98 Объявляет — bool bHasSubsections;
99 Объявляет — float4 HeightfieldScaleBias = GetHeightfieldScaleBias(HeightfieldIndex, bHasSubsections);
100 Объявляет — float2 HeightfieldUV = LocalPosition * HeightfieldScaleBias.xy + HeightfieldScaleBias.zw;
101 Записывает в MinMaxHeightfieldUV значение GetHeightfieldMinMaxUV(HeightfieldIndex)
103 Если (bHasSubsections)
105   Объявляет — float2 CenterUV = .5f * (MinMaxHeightfieldUV.xy + MinMaxHeightfieldUV.zw);
109   Обновляет HeightfieldUV операцией += с select((HeightfieldUV + .5f * HeightfieldScaleBias.xy) > CenterUV, HeightfieldScaleBias.xy, 0.0)
112 Возвращает HeightfieldUV
```

<a id="sym-921800"></a>

## GetHeightfieldUV

Shaders/Private/HeightfieldLightingShared.ush, строка 115 · function

```
float2 GetHeightfieldUV(uint HeightfieldIndex,float2 LocalPosition)
```

AST · строки 115–119

```
117 Объявляет — float4 MinMaxHeightfieldUV;
118 Возвращает GetHeightfieldUV(HeightfieldIndex, LocalPosition, MinMaxHeightfieldUV)
```

<a id="sym-921801"></a>

## GetVisibilityUV

Shaders/Private/HeightfieldLightingShared.ush, строка 121 · function

```
float2 GetVisibilityUV(uint HeightfieldIndex,float2 LocalPosition)
```

AST · строки 121–124

```
123 Возвращает LocalPosition * GetHeightfieldSizeInv(HeightfieldIndex)
```

<a id="sym-921802"></a>

## SampleHeightfield

Shaders/Private/HeightfieldLightingShared.ush, строка 126 · function

```
float SampleHeightfield(uint HeightfieldIndex,float4 HeightfieldScaleBias,float2 LocalPosition)
```

AST · строки 126–132

```
128 Объявляет — float4 MinMaxHeightfieldUV;
129 Объявляет — float2 HeightfieldUV = GetHeightfieldUV(HeightfieldIndex, LocalPosition, MinMaxHeightfieldUV);
130 Записывает в HeightfieldUV значение clamp(HeightfieldUV, MinMaxHeightfieldUV.xy, MinMaxHeightfieldUV.zw)
131 Возвращает DecodePackedHeight(Texture2DSampleLevel(HeightfieldTexture, HeightfieldSampler, HeightfieldUV + 0.5f * HeightfieldScaleBias.xy, 0).xy)
```

<a id="sym-921803"></a>

## GetHeightfieldWorldPositionAndNormal

Shaders/Private/HeightfieldLightingShared.ush, строка 134 · function

```
FDFVector3 GetHeightfieldWorldPositionAndNormal(uint HeightfieldIndex,float2 LocalPosition,float2 HeightfieldUV,float CentralDiffOffset,out float3 WorldNormal,out float Visibility)
```

AST · строки 134–171

```
137 Объявляет — bool bHasSubsections;
138 Объявляет — float4 HeightfieldScaleBias = GetHeightfieldScaleBias(HeightfieldIndex, bHasSubsections);
140 Объявляет — float4 SampleValue = Texture2DSampleLevel(HeightfieldTexture, HeightfieldSampler, HeightfieldUV + .5f * HeightfieldScaleBias.xy, 0);
141 Объявляет — float HeightfieldHeight = DecodePackedHeight(SampleValue.xy);
143 Объявляет — float2 SampleNormal = float2(SampleValue.b, SampleValue.a) * float2(2.0,2.0) - float2(1.0,1.0);
144 Объявляет — float3 HeightfieldNormal = float3(SampleNormal, sqrt(max(1.0 - dot(SampleNormal, SampleNormal), 0.0)));
149 Объявляет — float2 TexelOffset = CentralDiffOffset * GetHeightfieldInvMaxScale(HeightfieldIndex);
151 Объявляет — float R = SampleHeightfield(HeightfieldIndex, HeightfieldScaleBias, LocalPosition.xy + float2(+TexelOffset.x, 0.0f));
152 Объявляет — float L = SampleHeightfield(HeightfieldIndex, HeightfieldScaleBias, LocalPosition.xy + float2(-TexelOffset.x, 0.0f));
153 Объявляет — float T = SampleHeightfield(HeightfieldIndex, HeightfieldScaleBias, LocalPosition.xy + float2(0.0f, +TexelOffset.y));
154 Объявляет — float B = SampleHeightfield(HeightfieldIndex, HeightfieldScaleBias, LocalPosition.xy + float2(0.0f, -TexelOffset.y));
156 Объявляет — float3 HeightfieldGradient = float3((R - L) / (2.0f * TexelOffset.x), (T - B) / (2.0f * TexelOffset.y), 1.0f);
157 Объявляет — float HeightfieldGradientLength = length(HeightfieldGradient);
158 Записывает в HeightfieldNormal значение HeightfieldGradientLength > 0.001f ? HeightfieldGradient / HeightfieldGradientLength : HeightfieldNormal
161 Записывает в WorldNormal значение normalize(mul(HeightfieldNormal, GetWorldToLocalRotT(HeightfieldIndex)))
163 Объявляет — float2 VisibilityUV = GetVisibilityUV(HeightfieldIndex, LocalPosition);
164 Объявляет — float4 SampleVisibility = Texture2DSampleLevel(VisibilityTexture, VisibilitySampler, VisibilityUV, 0);
165 Записывает в Visibility значение 1.f - dot(SampleVisibility, GetVisibilityMask(HeightfieldIndex))
167 Объявляет — float3 HeightfieldLocalPosition = float3(LocalPosition, HeightfieldHeight);
168 Объявляет — FDFVector3 HeightfieldWorldPosition = DFMultiplyAffine(HeightfieldLocalPosition, GetLocalToWorld(HeightfieldIndex));
170 Возвращает HeightfieldWorldPosition
```

<a id="sym-921804"></a>

## AVSM_Sampler4_GetSampleIndex

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampler.ush, строка 151 · function

```
uint AVSM_Sampler4_GetSampleIndex(inout FAVSM_Sampler4 Sampler4,uint Index)
```

AST · строки 151–155

```
153 Объявляет — uint SampleIndex = (Sampler4.SampleIndex4 >> (Index * 8u)) & INVALID_SAMPLE_INDEX;
154 Возвращает SampleIndex
```

<a id="sym-921805"></a>

## AVSM_Sampler4_SetSampleIndex

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampler.ush, строка 157 · function

```
void AVSM_Sampler4_SetSampleIndex(inout FAVSM_Sampler4 Sampler4,int4 SampleIndex4)
```

AST · строки 157–165

```
159 Объявляет — int SampleIndexPacked = 0;
160 Цикл — for (uint Index = 0; Index < 4; ++Index)
162   Обновляет SampleIndexPacked операцией |= с ((SampleIndex4[Index] & INVALID_SAMPLE_INDEX) << (Index * 8u))
164 Записывает в Sampler4.SampleIndex4 значение SampleIndexPacked
```

<a id="sym-921806"></a>

## AVSM_Sampler4_SetSampleIndex

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampler.ush, строка 167 · function

```
void AVSM_Sampler4_SetSampleIndex(inout FAVSM_Sampler4 Sampler4,uint Index,uint SampleIndex)
```

AST · строки 167–172

```
169 Объявляет — uint WriteMask = INVALID_SAMPLE_INDEX << (Index * 8u);
170 Обновляет Sampler4.SampleIndex4 операцией &= с ~WriteMask
171 Обновляет Sampler4.SampleIndex4 операцией |= с (SampleIndex & INVALID_SAMPLE_INDEX) << (Index * 8u)
```

<a id="sym-921807"></a>

## AVSM_Sampler4_GetSampleCount

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampler.ush, строка 174 · function

```
uint AVSM_Sampler4_GetSampleCount(inout FAVSM_Sampler4 Sampler4,uint Index)
```

AST · строки 174–178

```
176 Объявляет — uint SampleCount = (Sampler4.SampleCount4 >> (Index * 8u)) & INVALID_SAMPLE_INDEX;
177 Возвращает SampleCount
```

<a id="sym-921808"></a>

## AVSM_Sampler4_GetBeginX

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampler.ush, строка 180 · function

```
float AVSM_Sampler4_GetBeginX(inout FAVSM_Sampler4 Sampler4,uint Index)
```

AST · строки 180–184

```
182 Объявляет — float BeginX = Sampler4.BeginX4[Index];
183 Возвращает BeginX
```

<a id="sym-921809"></a>

## AVSM_Sampler4_GetEndX

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampler.ush, строка 186 · function

```
float AVSM_Sampler4_GetEndX(inout FAVSM_Sampler4 Sampler4,uint Index)
```

AST · строки 186–190

```
188 Объявляет — float EndX = Sampler4.EndX4[Index];
189 Возвращает EndX
```

<a id="sym-921810"></a>

## AVSM_Sampler4_IsValid

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampler.ush, строка 192 · function

```
bool AVSM_Sampler4_IsValid(inout FAVSM_Sampler4 Sampler4,uint Index)
```

AST · строки 192–195

```
194 Возвращает AVSM_Sampler4_GetSampleIndex(Sampler4, Index) != INVALID_SAMPLE_INDEX
```

<a id="sym-921811"></a>

## AVSM_Sampler4_SetSampleCount

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampler.ush, строка 197 · function

```
void AVSM_Sampler4_SetSampleCount(inout FAVSM_Sampler4 Sampler4,int4 SampleCount4)
```

AST · строки 197–205

```
199 Объявляет — uint SampleCountPacked = 0;
200 Цикл — for (uint Index = 0; Index < 4; ++Index)
202   Обновляет SampleCountPacked операцией |= с ((SampleCount4[Index] & INVALID_SAMPLE_INDEX) << (Index * 8u))
204 Записывает в Sampler4.SampleCount4 значение SampleCountPacked
```

<a id="sym-921812"></a>

## AVSM_Sampler4_GetPixelOffset

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampler.ush, строка 207 · function

```
uint AVSM_Sampler4_GetPixelOffset(inout FAVSM_Sampler4 Sampler4,uint Index)
```

AST · строки 207–211

```
209 Объявляет — uint PixelOffset = Sampler4.PixelOffset4[Index];
210 Возвращает PixelOffset
```

<a id="sym-921813"></a>

## AVSM_Sampler4_SetPixelOffset

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampler.ush, строка 213 · function

```
void AVSM_Sampler4_SetPixelOffset(inout FAVSM_Sampler4 Sampler4,uint4 PixelOffset)
```

Выполняет присваивание Sampler4.PixelOffset4 из PixelOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 213–216

```
215 Записывает в Sampler4.PixelOffset4 значение PixelOffset
```

<a id="sym-921814"></a>

## AVSM_Sampler4_SetBeginX

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampler.ush, строка 218 · function

```
void AVSM_Sampler4_SetBeginX(inout FAVSM_Sampler4 Sampler4,float4 BeginX4)
```

Выполняет присваивание Sampler4.BeginX4 из BeginX4. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 218–221

```
220 Записывает в Sampler4.BeginX4 значение BeginX4
```

<a id="sym-921815"></a>

## AVSM_Sampler4_SetEndX

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampler.ush, строка 223 · function

```
void AVSM_Sampler4_SetEndX(inout FAVSM_Sampler4 Sampler4,float4 EndX4)
```

Выполняет присваивание Sampler4.EndX4 из EndX4. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 223–226

```
225 Записывает в Sampler4.EndX4 значение EndX4
```

<a id="sym-921816"></a>

## AVSM_Sampler4_GetSampleData0

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampler.ush, строка 228 · function

```
FAVSMSampleData AVSM_Sampler4_GetSampleData0(inout FAVSM_Sampler4 Sampler4,uint Index)
```

AST · строки 228–240

```
230 Объявляет — FAVSMIndirectionData IndirectionData = AVSM_CreateIndirectionData( AVSM_Sampler4_GetPixelOffset(Sampler4, Index), AVSM_Sampler4_GetSampleIndex(Sampler4, Index), AVSM_Sampler4_GetBeginX(Sampler4, Index), AVSM_Sampler4_GetEndX(Sampler4, Index) );
237 Объявляет — FAVSMSampleData SampleData0 = AVSM_UnpackSampleData(Sampler4.SampleData0Packed4[Index], IndirectionData);
238 Обновляет SampleData0.X операцией += с Sampler4.DepthOffset
239 Возвращает SampleData0
```

<a id="sym-921817"></a>

## AVSM_Sampler4_SetSampleData0

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampler.ush, строка 242 · function

```
void AVSM_Sampler4_SetSampleData0(inout FAVSM_Sampler4 Sampler4,uint4 SampleDataPacked4)
```

Выполняет присваивание Sampler4.SampleData0Packed4 из SampleDataPacked4. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 242–245

```
244 Записывает в Sampler4.SampleData0Packed4 значение SampleDataPacked4
```

<a id="sym-921818"></a>

## AVSM_Sampler4_SetSampleData0

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampler.ush, строка 247 · function

```
void AVSM_Sampler4_SetSampleData0(inout FAVSM_Sampler4 Sampler4,uint Index,uint SampleDataPacked)
```

AST · строки 247–250

```
249 Записывает в Sampler4.SampleData0Packed4[Index] значение SampleDataPacked
```

<a id="sym-921819"></a>

## AVSM_Sampler4_GetSampleData1

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampler.ush, строка 252 · function

```
FAVSMSampleData AVSM_Sampler4_GetSampleData1(inout FAVSM_Sampler4 Sampler4,uint Index)
```

AST · строки 252–264

```
254 Объявляет — FAVSMIndirectionData IndirectionData = AVSM_CreateIndirectionData( AVSM_Sampler4_GetPixelOffset(Sampler4, Index), AVSM_Sampler4_GetSampleIndex(Sampler4, Index), AVSM_Sampler4_GetBeginX(Sampler4, Index), AVSM_Sampler4_GetEndX(Sampler4, Index) );
261 Объявляет — FAVSMSampleData SampleData1 = AVSM_UnpackSampleData(Sampler4.SampleData1Packed4[Index], IndirectionData);
262 Обновляет SampleData1.X операцией += с Sampler4.DepthOffset
263 Возвращает SampleData1
```

<a id="sym-921820"></a>

## AVSM_Sampler4_SetSampleData1

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampler.ush, строка 266 · function

```
void AVSM_Sampler4_SetSampleData1(inout FAVSM_Sampler4 Sampler4,uint4 SampleDataPacked4)
```

Выполняет присваивание Sampler4.SampleData1Packed4 из SampleDataPacked4. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 266–269

```
268 Записывает в Sampler4.SampleData1Packed4 значение SampleDataPacked4
```

<a id="sym-921821"></a>

## AVSM_Sampler4_SetSampleData1

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampler.ush, строка 271 · function

```
void AVSM_Sampler4_SetSampleData1(inout FAVSM_Sampler4 Sampler4,uint Index,uint SampleDataPacked)
```

AST · строки 271–274

```
273 Записывает в Sampler4.SampleData1Packed4[Index] значение SampleDataPacked
```

<a id="sym-921822"></a>

## AVSM_Sampler4_Create

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampler.ush, строка 276 · function

```
FAVSM_Sampler4 AVSM_Sampler4_Create(inout FAdaptiveVolumetricShadowMap ShadowMap,int Face,float2 Pixel,float DepthOffset)
```

AST · строки 276–340

```
283 Объявляет — FAVSM_Sampler4 Sampler4;
284 Записывает в Sampler4.ShadowMap значение ShadowMap
286 Объявляет — uint2 Pixel4[4] = { clamp(Pixel, 0, ShadowMap.Resolution - 1), clamp(Pixel + int2(1, 0), 0, ShadowMap.Resolution - 1), clamp(Pixel + int2(0, 1), 0, ShadowMap.Resolution - 1), clamp(Pixel + int2(1, 1), 0, ShadowMap.Resolution - 1) };
292 Объявляет — uint4 LinearIndex4 = uint4( AVSM_LinearIndex(Sampler4.ShadowMap, Face, Pixel4[0]), AVSM_LinearIndex(Sampler4.ShadowMap, Face, Pixel4[1]), AVSM_LinearIndex(Sampler4.ShadowMap, Face, Pixel4[2]), AVSM_LinearIndex(Sampler4.ShadowMap, Face, Pixel4[3]) );
299 Объявляет — uint4 SampleCount4 = INVALID_SAMPLE_INDEX4;
300 Объявляет — uint4 SampleIndex4 = INVALID_SAMPLE_INDEX4;
301 Объявляет — uint4 SampleData0Packed4 = 0;
302 Объявляет — uint4 SampleData1Packed4 = 0;
303 Объявляет — uint4 PixelOffset4 = 0;
304 Объявляет — float4 BeginX4 = 0;
305 Объявляет — float4 EndX4 = 0;
306 Цикл — for (int Index = 0; Index < 4; ++Index)
308   Объявляет — FAVSMIndirectionData IndirectionData = AVSM_UnpackIndirectionData(ShadowMap.IndirectionBuffer[LinearIndex4[Index]]);
309   Записывает в PixelOffset4[Index] значение IndirectionData.PixelOffset
310   Записывает в SampleCount4[Index] значение IndirectionData.SampleCount
311   Записывает в BeginX4[Index] значение IndirectionData.BeginX
312   Записывает в EndX4[Index] значение IndirectionData.EndX
314   Если (SampleCount4[Index] > 0)
316     Объявляет — int TopLevelSampleCount = CalcTopLevelSampleCount(SampleCount4[Index]);
317     Записывает в SampleIndex4[Index] значение 0
318     Записывает в SampleData0Packed4[Index] значение ShadowMap.SampleBuffer[PixelOffset4[Index] + Align4(TopLevelSampleCount) + SampleIndex4[Index]]
319     Записывает в SampleData1Packed4[Index] значение ShadowMap.SampleBuffer[PixelOffset4[Index] + Align4(TopLevelSampleCount) + SampleIndex4[Index] + 1]
321   Иначе
323     Записывает в SampleIndex4[Index] значение INVALID_SAMPLE_INDEX
324     Записывает в SampleData0Packed4[Index] значение AVSM_PackSampleData(0.0, 1.0, IndirectionData)
325     Записывает в SampleData1Packed4[Index] значение AVSM_PackSampleData(0.0, 1.0, IndirectionData)
328 Вызывает AVSM_Sampler4_SetSampleCount(Sampler4, SampleCount4)
329 Вызывает AVSM_Sampler4_SetSampleIndex(Sampler4, SampleIndex4)
330 Вызывает AVSM_Sampler4_SetSampleData0(Sampler4, SampleData0Packed4)
331 Вызывает AVSM_Sampler4_SetSampleData1(Sampler4, SampleData1Packed4)
332 Вызывает AVSM_Sampler4_SetPixelOffset(Sampler4, PixelOffset4)
333 Вызывает AVSM_Sampler4_SetBeginX(Sampler4, BeginX4)
334 Вызывает AVSM_Sampler4_SetEndX(Sampler4, EndX4)
336 Записывает в Sampler4.Face значение Face
337 Записывает в Sampler4.Pixel значение Pixel
338 Записывает в Sampler4.DepthOffset значение DepthOffset
339 Возвращает Sampler4
```

<a id="sym-921823"></a>

## AVSM_Sampler4_Eval_Internal

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampler.ush, строка 342 · function

```
float AVSM_Sampler4_Eval_Internal(inout FAVSM_Sampler4 Sampler4,int Index,float X)
```

AST · строки 342–379

```
344 Обновляет X операцией -= с Sampler4.DepthOffset
346 Объявляет — FAVSMSampleData SampleData[] = { AVSM_Sampler4_GetSampleData0(Sampler4, Index), AVSM_Sampler4_GetSampleData1(Sampler4, Index) };
351 Если (AVSM_Sampler4_IsValid(Sampler4, Index))
353   Объявляет — int SampleIndex = AVSM_Sampler4_GetSampleIndex(Sampler4, Index);
354   Объявляет — int SampleCount = AVSM_Sampler4_GetSampleCount(Sampler4, Index);
355   Объявляет — int TopLevelSampleCount = CalcTopLevelSampleCount(SampleCount);
357   Цикл с условием — while ((X > SampleData[1].X) && (SampleIndex < SampleCount - 1))
359     Операция — SampleIndex++
360     Записывает в SampleData[0] значение SampleData[1]
361     Объявляет — uint PixelOffset = AVSM_Sampler4_GetPixelOffset(Sampler4, Index);
362     Объявляет — FAVSMIndirectionData IndirectionData = AVSM_CreateIndirectionData( AVSM_Sampler4_GetPixelOffset(Sampler4, Index), AVSM_Sampler4_GetSampleIndex(Sampler4, Index), AVSM_Sampler4_GetBeginX(Sampler4, Index), AVSM_Sampler4_GetEndX(Sampler4, Index) );
368     Записывает в SampleData[1] значение AVSM_UnpackSampleData(Sampler4.ShadowMap.SampleBuffer[PixelOffset + Align4(TopLevelSampleCount) + SampleIndex], IndirectionData)
370     Вызывает AVSM_Sampler4_SetSampleIndex(Sampler4, Index, SampleIndex)
371     Вызывает AVSM_Sampler4_SetSampleData0(Sampler4, Index, AVSM_PackSampleData(SampleData[0], IndirectionData))
372     Вызывает AVSM_Sampler4_SetSampleData1(Sampler4, Index, AVSM_PackSampleData(SampleData[1], IndirectionData))
376 Объявляет — float BlendWeight = saturate((X - SampleData[0].X) * SafeRcp(SampleData[1].X - SampleData[0].X));
377 Объявляет — float Tau = lerp(SampleData[0].Tau, SampleData[1].Tau, BlendWeight);
378 Возвращает Tau
```

<a id="sym-921824"></a>

## AVSM_Bilinear_Interpolate

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampler.ush, строка 381 · function

```
float AVSM_Bilinear_Interpolate(float Value[4],float2 Weight)
```

AST · строки 381–388

```
383 Объявляет — float ValueX[] = { lerp(Value[0], Value[1], Weight.x), lerp(Value[2], Value[3], Weight.x) };
387 Возвращает lerp(ValueX[0], ValueX[1], Weight.y)
```

<a id="sym-921825"></a>

## AVSM_Sampler4_Eval

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampler.ush, строка 390 · function

```
float AVSM_Sampler4_Eval(inout FAVSM_Sampler4 Sampler4,float X)
```

AST · строки 390–403

```
392 Объявляет — float Tau = AVSM_Sampler4_Eval_Internal(Sampler4, 0, X);
393 Ветка препроцессора — #if AVSM_BILINEAR_INTERPOLATION != 0
394   Объявляет — float Tau4[] = { Tau, AVSM_Sampler4_Eval_Internal(Sampler4, 1, X), AVSM_Sampler4_Eval_Internal(Sampler4, 2, X), AVSM_Sampler4_Eval_Internal(Sampler4, 3, X) };
400   Записывает в Tau значение AVSM_Bilinear_Interpolate(Tau4, frac(Sampler4.Pixel))
402 Возвращает Tau
```

<a id="sym-921826"></a>

## AVSM_Sampler4_Eval_NoInterpolation

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampler.ush, строка 405 · function

```
float AVSM_Sampler4_Eval_NoInterpolation(inout FAVSM_Sampler4 Sampler4,float X)
```

AST · строки 405–409

```
407 Объявляет — float Tau = AVSM_Sampler4_Eval_Internal(Sampler4, 0, X);
408 Возвращает Tau
```

<a id="sym-921827"></a>

## AVSM_Sampler4_EvalInverse_Internal

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampler.ush, строка 411 · function

```
FAVSMSampleData AVSM_Sampler4_EvalInverse_Internal(inout FAVSM_Sampler4 Sampler4,int Index,float Tau)
```

AST · строки 411–446

```
413 Объявляет — FAVSMSampleData SampleData[] = { AVSM_Sampler4_GetSampleData0(Sampler4, Index), AVSM_Sampler4_GetSampleData1(Sampler4, Index) };
418 Если (AVSM_Sampler4_IsValid(Sampler4, Index))
420   Объявляет — int SampleCount = AVSM_Sampler4_GetSampleCount(Sampler4, Index);
421   Объявляет — int TopLevelSampleCount = CalcTopLevelSampleCount(SampleCount);
423   Объявляет — int SampleIndex = AVSM_Sampler4_GetSampleIndex(Sampler4, Index);
424   Объявляет — uint PixelOffset = AVSM_Sampler4_GetPixelOffset(Sampler4, Index);
425   Цикл с условием — while ((Tau < SampleData[1].Tau) && (SampleIndex < SampleCount - 1))
427     Операция — SampleIndex++
428     Записывает в SampleData[0] значение SampleData[1]
429     Объявляет — FAVSMIndirectionData IndirectionData = AVSM_CreateIndirectionData( AVSM_Sampler4_GetPixelOffset(Sampler4, Index), AVSM_Sampler4_GetSampleIndex(Sampler4, Index), AVSM_Sampler4_GetBeginX(Sampler4, Index), AVSM_Sampler4_GetEndX(Sampler4, Index) );
435     Записывает в SampleData[1] значение AVSM_UnpackSampleData(Sampler4.ShadowMap.SampleBuffer[PixelOffset + Align4(TopLevelSampleCount) + SampleIndex], IndirectionData)
437     Вызывает AVSM_Sampler4_SetSampleData0(Sampler4, Index, AVSM_PackSampleData(SampleData[0], IndirectionData))
438     Вызывает AVSM_Sampler4_SetSampleData1(Sampler4, Index, AVSM_PackSampleData(SampleData[1], IndirectionData))
442 Объявляет — float BlendWeight = saturate((Tau - SampleData[0].Tau) * SafeRcp(SampleData[1].Tau - SampleData[0].Tau));
443 Объявляет — float X = lerp(SampleData[0].X, SampleData[1].X, BlendWeight);
444 Обновляет X операцией += с Sampler4.DepthOffset
445 Возвращает AVSM_CreateSampleData(X, Tau)
```

<a id="sym-921828"></a>

## AVSM_Sampler4_EvalInverse

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampler.ush, строка 448 · function

```
FAVSMSampleData AVSM_Sampler4_EvalInverse(inout FAVSM_Sampler4 Sampler4,float Tau)
```

AST · строки 448–461

```
450 Объявляет — FAVSMSampleData SampleData = AVSM_Sampler4_EvalInverse_Internal(Sampler4, 0, Tau);
451 Ветка препроцессора — #if AVSM_BILINEAR_INTERPOLATION != 0
452   Объявляет — float X4[] = { SampleData.X, AVSM_Sampler4_EvalInverse_Internal(Sampler4, 1, Tau).X, AVSM_Sampler4_EvalInverse_Internal(Sampler4, 2, Tau).X, AVSM_Sampler4_EvalInverse_Internal(Sampler4, 3, Tau).X };
458   Записывает в SampleData.X значение AVSM_Bilinear_Interpolate(X4, frac(Sampler4.Pixel))
460 Возвращает SampleData
```

<a id="sym-921829"></a>

## AVSM_Sampler4_Last_Internal

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampler.ush, строка 463 · function

```
FAVSMSampleData AVSM_Sampler4_Last_Internal(inout FAVSM_Sampler4 Sampler4,int Index)
```

AST · строки 463–487

```
465 Объявляет — FAVSMSampleData SampleData = AVSM_CreateSampleData(0.0, 1.0);
467 Если (AVSM_Sampler4_IsValid(Sampler4, Index))
469   Объявляет — int SampleCount = AVSM_Sampler4_GetSampleCount(Sampler4, Index);
470   Объявляет — int TopLevelSampleCount = CalcTopLevelSampleCount(SampleCount);
471   Если (TopLevelSampleCount > 0)
473     Объявляет — uint SampleIndex = max(SampleCount - 2, 0);
474     Объявляет — uint PixelOffset = AVSM_Sampler4_GetPixelOffset(Sampler4, Index);
475     Объявляет — FAVSMIndirectionData IndirectionData = AVSM_CreateIndirectionData( AVSM_Sampler4_GetPixelOffset(Sampler4, Index), AVSM_Sampler4_GetSampleIndex(Sampler4, Index), AVSM_Sampler4_GetBeginX(Sampler4, Index), AVSM_Sampler4_GetEndX(Sampler4, Index) );
481     Записывает в SampleData значение AVSM_UnpackSampleData(Sampler4.ShadowMap.SampleBuffer[PixelOffset + Align4(TopLevelSampleCount) + SampleIndex], IndirectionData)
482     Обновляет SampleData.X операцией += с Sampler4.DepthOffset
486 Возвращает SampleData
```

<a id="sym-921830"></a>

## AVSM_Sampler4_Last

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampler.ush, строка 489 · function

```
FAVSMSampleData AVSM_Sampler4_Last(inout FAVSM_Sampler4 Sampler4)
```

AST · строки 489–511

```
491 Объявляет — FAVSMSampleData SampleData = AVSM_Sampler4_Last_Internal(Sampler4, 0);
492 Ветка препроцессора — #if AVSM_BILINEAR_INTERPOLATION != 0
502   Объявляет — float Tau4[] = { SampleData.Tau, AVSM_Sampler4_Last_Internal(Sampler4, 1).Tau, AVSM_Sampler4_Last_Internal(Sampler4, 2).Tau, AVSM_Sampler4_Last_Internal(Sampler4, 3).Tau };
508   Записывает в SampleData.Tau значение AVSM_Bilinear_Interpolate(Tau4, frac(Sampler4.Pixel))
510 Возвращает SampleData
```

<a id="sym-921831"></a>

## AVSM_PixelAndDepth

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampling.ush, строка 41 · function

```
bool AVSM_PixelAndDepth(inout FAdaptiveVolumetricShadowMap ShadowMap,int Face,float3 TranslatedWorldPosition,inout float2 Pixel,inout float Depth)
```

AST · строки 41–67

```
49 Записывает в Depth значение 0.0
50 Записывает в Pixel значение -1
51 Объявляет — float4 ShadowPositionAsFloat4 = mul(float4(TranslatedWorldPosition, 1), ShadowMap.TranslatedWorldToShadow[Face]);
52 Если (ShadowPositionAsFloat4.w > 0)
54   Объявляет — float3 ShadowPosition = ShadowPositionAsFloat4.xyz / ShadowPositionAsFloat4.w;
55   Если (all(ShadowPosition.xyz > 0) || all(ShadowPosition.xy < 1))
57     Записывает в Pixel значение clamp(ShadowPosition.xy * ShadowMap.Resolution - 0.5, 0, ShadowMap.Resolution - 1)
58     Если (ShadowMap.bIsDirectionalLight)
60       Записывает в Depth значение dot(ShadowMap.TranslatedWorldPlane[Face].xyz, TranslatedWorldPosition) + ShadowMap.TranslatedWorldPlane[Face].w
62     Возвращает true
66 Возвращает false
```

<a id="sym-921832"></a>

## AVSM_LinearIndex

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampling.ush, строка 69 · function

```
uint AVSM_LinearIndex(inout FAdaptiveVolumetricShadowMap ShadowMap,uint Face,uint2 PixelCoord)
```

AST · строки 69–77

```
75 Объявляет — uint LinearIndex = Face * ShadowMap.Resolution.x * ShadowMap.Resolution.y + PixelCoord.y * ShadowMap.Resolution.x + PixelCoord.x;
76 Возвращает LinearIndex
```

<a id="sym-921833"></a>

## SafeRcp

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampling.ush, строка 79 · function

```
float SafeRcp(float Value)
```

AST · строки 79–82

```
81 Возвращает Value > 0 ? rcp(Value) : 0.0
```

<a id="sym-921834"></a>

## SafeLog

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampling.ush, строка 84 · function

```
float SafeLog(float Value)
```

AST · строки 84–87

```
86 Возвращает Value > 0 ? log(Value) : 0.0
```

<a id="sym-921835"></a>

## Interpolate

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampling.ush, строка 94 · function

```
float Interpolate(FAVSMSampleData ShadowData[2],float WorldHitT)
```

AST · строки 94–129

```
99 Объявляет — float Transmittance = ShadowData[0].Tau;
101 Если (INTERPOLANT_TYPE == INTERPOLANT_TYPE_LINEAR)
104   Объявляет — float DeltaX = max(ShadowData[1].X - ShadowData[0].X, 0.0);
105   Объявляет — float X = clamp(WorldHitT - ShadowData[0].X, 0.0, DeltaX);
106   Объявляет — float BlendWeight = saturate(X * SafeRcp(DeltaX));
107   Записывает в Transmittance значение lerp(ShadowData[0].Tau, ShadowData[1].Tau, BlendWeight)
109 Иначе
109   Если (INTERPOLANT_TYPE == INTERPOLANT_TYPE_EXPONENTIAL)
112     Объявляет — float DeltaX = max(ShadowData[1].X - ShadowData[0].X, 0.0);
113     Объявляет — float X = clamp(WorldHitT - ShadowData[0].X, 0.0, DeltaX);
114     Объявляет — float BlendWeight = saturate(X * SafeRcp(DeltaX));
116     Объявляет — float SigmaT = 1.0;
117     Записывает в Transmittance значение lerp(ShadowData[1].Tau, ShadowData[0].Tau, exp(-BlendWeight * SigmaT))
119   Иначе
122     Объявляет — float DeltaX = max(ShadowData[1].X - ShadowData[0].X, 0.0);
123     Объявляет — float SigmaT = -log(ShadowData[1].Tau * SafeRcp(ShadowData[0].Tau)) * SafeRcp(DeltaX);
124     Объявляет — float X = clamp(WorldHitT - ShadowData[0].X, 0.0, DeltaX);
125     Записывает в Transmittance значение saturate(ShadowData[0].Tau * exp(-X * SigmaT))
128 Возвращает Transmittance
```

<a id="sym-921836"></a>

## AVSM_Sample_Reference

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampling.ush, строка 131 · function

```
float AVSM_Sample_Reference(inout FAdaptiveVolumetricShadowMap ShadowMap,int Face,int2 Pixel,float WorldHitT)
```

AST · строки 131–178

```
138 Объявляет — uint LinearIndex = AVSM_LinearIndex(ShadowMap, Face, Pixel);
139 Объявляет — FAVSMIndirectionData IndirectionData = AVSM_UnpackIndirectionData(ShadowMap.IndirectionBuffer[LinearIndex]);
140 Если (WorldHitT < IndirectionData.BeginX)
142   Возвращает 1.0
145 Объявляет — FAVSMSampleData ShadowData[2] = { AVSM_CreateSampleData(0.0, 1.0), AVSM_CreateSampleData(0.0, 1.0) };
150 Объявляет — int TopLevelSampleCount = CalcTopLevelSampleCount(IndirectionData.SampleCount);
151 Если (TopLevelSampleCount > 0)
154   Если (WorldHitT >= IndirectionData.EndX)
156     Объявляет — int LastSampleIndex = IndirectionData.PixelOffset + Align4(TopLevelSampleCount) + IndirectionData.SampleCount - 1;
157     Возвращает AVSM_UnpackSampleData(ShadowMap.SampleBuffer[LastSampleIndex], IndirectionData).Tau
161   Записывает в ShadowData[0] значение AVSM_UnpackSampleData(ShadowMap.SampleBuffer[IndirectionData.PixelOffset], IndirectionData)
164   Цикл — for (int ElementIndex = 0; ElementIndex < IndirectionData.SampleCount - 1; ++ElementIndex)
166     Записывает в ShadowData[1] значение AVSM_UnpackSampleData(ShadowMap.SampleBuffer[IndirectionData.PixelOffset + Align4(TopLevelSampleCount) + ElementIndex], IndirectionData)
167     Если (WorldHitT < ShadowData[1].X)
169       Выходит из ближайшего цикла или switch — break;
172     Записывает в ShadowData[0] значение ShadowData[1]
176 Объявляет — float Transmittance = Interpolate(ShadowData, WorldHitT);
177 Возвращает Transmittance
```

<a id="sym-921837"></a>

## AVSM_Sample_BinarySearch

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampling.ush, строка 180 · function

```
float AVSM_Sample_BinarySearch(inout FAdaptiveVolumetricShadowMap ShadowMap,int Face,int2 Pixel,float WorldHitT)
```

AST · строки 180–235

```
187 Объявляет — uint LinearIndex = AVSM_LinearIndex(ShadowMap, Face, Pixel);
188 Объявляет — FAVSMIndirectionData IndirectionData = AVSM_UnpackIndirectionData(ShadowMap.IndirectionBuffer[LinearIndex]);
189 Если (WorldHitT < IndirectionData.BeginX)
191   Возвращает 1.0
194 Объявляет — FAVSMSampleData ShadowData[2] = { AVSM_CreateSampleData(0.0, 1.0), AVSM_CreateSampleData(0.0, 1.0) };
199 Объявляет — int TopLevelSampleCount = CalcTopLevelSampleCount(IndirectionData.SampleCount);
200 Если (TopLevelSampleCount > 0)
203   Если (WorldHitT >= IndirectionData.EndX)
205     Объявляет — int LastSampleIndex = IndirectionData.PixelOffset + Align4(TopLevelSampleCount) + IndirectionData.SampleCount - 1;
206     Возвращает AVSM_UnpackSampleData(ShadowMap.SampleBuffer[LastSampleIndex], IndirectionData).Tau
210   Записывает в ShadowData[0] значение AVSM_UnpackSampleData(ShadowMap.SampleBuffer[IndirectionData.PixelOffset], IndirectionData)
213   Объявляет — int ElementIndexMin = -1;
214   Объявляет — int ElementIndexMax = IndirectionData.SampleCount - 1;
215   Цикл с условием — while (ElementIndexMax - ElementIndexMin > 1)
217     Объявляет — int ElementIndex = (ElementIndexMin + ElementIndexMax + 1) / 2;
218     Объявляет — FAVSMSampleData SampleData = AVSM_UnpackSampleData(ShadowMap.SampleBuffer[IndirectionData.PixelOffset + Align4(TopLevelSampleCount) + ElementIndex], IndirectionData);
220     Если (WorldHitT < SampleData.X)
222       Записывает в ElementIndexMax значение ElementIndex
223       Записывает в ShadowData[1] значение SampleData
225     Иначе
227       Записывает в ElementIndexMin значение ElementIndex
228       Записывает в ShadowData[0] значение SampleData
233 Объявляет — float Transmittance = Interpolate(ShadowData, WorldHitT);
234 Возвращает Transmittance
```

<a id="sym-921838"></a>

## AVSM_Sample_TwoLevel_Vectorized

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampling.ush, строка 305 · function

```
float AVSM_Sample_TwoLevel_Vectorized(inout FAdaptiveVolumetricShadowMap ShadowMap,int Face,int2 Pixel,float WorldHitT)
```

AST с фрагментами · строки 305–404

```
312 Объявляет — uint LinearIndex = AVSM_LinearIndex(ShadowMap, Face, Pixel);
313 Объявляет — FAVSMIndirectionData IndirectionData = AVSM_UnpackIndirectionData(ShadowMap.IndirectionBuffer[LinearIndex]);
314 Если (WorldHitT < IndirectionData.BeginX)
316   Возвращает 1.0
319 Объявляет — FAVSMSampleData ShadowData[2] = { AVSM_CreateSampleData(0.0, 1.0), AVSM_CreateSampleData(0.0, 1.0) };
324 Объявляет — int TopLevelSampleIndex = 0;
327 Объявляет — int TopLevelSampleCount = CalcTopLevelSampleCount(IndirectionData.SampleCount);
328 Если (TopLevelSampleCount > 0)
330   Если (WorldHitT >= IndirectionData.EndX)
332     Объявляет — int LastIndex = IndirectionData.PixelOffset + Align4(TopLevelSampleCount) + IndirectionData.SampleCount - 1;
333     Возвращает AVSM_UnpackSampleData(ShadowMap.SampleBuffer[LastIndex], IndirectionData).Tau
336   Объявляет — int TopLevelSampleOffset = 0;
337   Ветка препроцессора — #if AVSM_SAMPLE_MODE == AVSM_SAMPLE_MODE_TWO_LEVEL_VECTORIZED_LOOP
338     Цикл — for (; TopLevelSampleOffset < TopLevelSampleCount; TopLevelSampleOffset += 4)
338       Операция — 
341   Объявляет — int4 IndexOffset = TopLevelSampleOffset + int4(0, 1, 2, 3);
343   Объявляет — int4 PackedShadowData4 = int4( ShadowMap.SampleBuffer[IndirectionData.PixelOffset + IndexOffset[0]], ShadowMap.SampleBuffer[IndirectionData.PixelOffset + IndexOffset[1]], ShadowMap.SampleBuffer[IndirectionData.PixelOffset + IndexOffset[2]], ShadowMap.SampleBuffer[IndirectionData.PixelOffset + IndexOffset[3]] );
350   Объявляет — float4 Depths = float4( AVSM_UnpackSampleData(PackedShadowData4[0], IndirectionData).X, AVSM_UnpackSampleData(PackedShadowData4[1], IndirectionData).X, AVSM_UnpackSampleData(PackedShadowData4[2], IndirectionData).X, AVSM_UnpackSampleData(PackedShadowData4[3], IndirectionData).X );
357   Объявляет — int4 Result = float4(WorldHitT, WorldHitT, WorldHitT, WorldHitT) > Depths;
358   Объявляет — int LocalSampleIndex = Result[0] + Result[1] + Result[2] + Result[3];
360   Записывает в ShadowData[0] значение AVSM_UnpackSampleData(PackedShadowData4[max(LocalSampleIndex - 1, 0)], IndirectionData)
361   Записывает в ShadowData[1] значение AVSM_UnpackSampleData(PackedShadowData4[min(LocalSampleIndex, 3)], IndirectionData)
362   Записывает в TopLevelSampleIndex значение min(TopLevelSampleOffset + LocalSampleIndex, TopLevelSampleCount)
363   Ветка препроцессора — #if AVSM_SAMPLE_MODE == AVSM_SAMPLE_MODE_TWO_LEVEL_VECTORIZED_LOOP
364     Если (LocalSampleIndex < 4)
366       Выходит из ближайшего цикла или switch — break;
373 Если (TopLevelSampleCount > 0)
375   Объявляет — int4 IndexOffset = max((TopLevelSampleIndex - 1) * 4, 0);
376   Обновляет IndexOffset операцией += с int4(0, 1, 2, 3)
378   Объявляет — int4 PackedShadowData4 = int4( ShadowMap.SampleBuffer[IndirectionData.PixelOffset + Align4(TopLevelSampleCount) + IndexOffset.x], ShadowMap.SampleBuffer[IndirectionData.PixelOffset + Align4(TopLevelSampleCount) + IndexOffset.y], ShadowMap.SampleBuffer[IndirectionData.PixelOffset + Align4(TopLevelSampleCount) + IndexOffset.z], ShadowMap.SampleBuffer[IndirectionData.PixelOffset + Align4(TopLevelSampleCount) + IndexOffset.w] );
385   Объявляет — float4 Depths = float4( AVSM_UnpackSampleData(PackedShadowData4.x, IndirectionData).X, AVSM_UnpackSampleData(PackedShadowData4.y, IndirectionData).X, AVSM_UnpackSampleData(PackedShadowData4.z, IndirectionData).X, AVSM_UnpackSampleData(PackedShadowData4.w, IndirectionData).X );
392   Объявляет — int4 Result = float4(WorldHitT, WorldHitT, WorldHitT, WorldHitT) > Depths;
393   Объявляет — int Index = Result.x + Result.y + Result.z + Result.w;
395   Если (Index > 0)
397     Записывает в ShadowData[0] значение AVSM_UnpackSampleData(PackedShadowData4[max(Index - 1, 0)], IndirectionData)
399   Записывает в ShadowData[1] значение AVSM_UnpackSampleData(PackedShadowData4[min(Index, 3)], IndirectionData)
402 Объявляет — float Transmittance = Interpolate(ShadowData, WorldHitT);
403 Возвращает Transmittance
```

<a id="sym-921839"></a>

## AVSM_Sample

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampling.ush, строка 406 · function

```
float AVSM_Sample(inout FAdaptiveVolumetricShadowMap ShadowMap,int Face,int2 Pixel,float WorldHitT)
```

AST с фрагментами · строки 406–425

```
413 Фрагмент с неоднозначным синтаксисом — return
415 Ветка препроцессора — #if AVSM_SAMPLE_MODE == AVSM_SAMPLE_MODE_TWO_LEVEL_VECTORIZED_LOOP
416   Фрагмент с неоднозначным синтаксисом — AVSM_Sample_BinarySearch(
417   Ветка препроцессора — #else
418     Вызывает AVSM_Sample_TwoLevel_Vectorized( #endif ShadowMap, Face, Pixel, WorldHitT )
```

<a id="sym-921840"></a>

## AVSM_SampleTransmittance

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampling.ush, строка 427 · function

```
float AVSM_SampleTransmittance(inout FAdaptiveVolumetricShadowMap ShadowMap,float3 TranslatedWorldPosition,float3 LightTranslatedWorldPosition)
```

AST · строки 427–538

```
433 Если (any(ShadowMap.Resolution == 0))
435   Возвращает 1.0
438 Объявляет — float Transmittance[] = { 1.0, 1.0 };
439 Объявляет — float Alpha = 1.0;
441 Объявляет — float Depth = length(TranslatedWorldPosition - View.TranslatedWorldCameraOrigin);
443 Объявляет — int Face[] = { ShadowMap.NumShadowMatrices - 1, ShadowMap.NumShadowMatrices - 1 };
448 Если (AVSM.bIsDirectionalLight)
451   Цикл — for (; Face[1] > 0; --Face[1])
453     Объявляет — float Far = ShadowMap.SplitDepths[Face[1]].y;
454     Если (Depth <= Far)
456       Выходит из ближайшего цикла или switch — break;
459   Записывает в Face[0] значение max(Face[1] - 1, 0)
462   Объявляет — float Near = ShadowMap.SplitDepths[Face[1]].x;
463   Объявляет — float NearFadeDist = ShadowMap.SplitDepths[Face[1]].z;
464   Если (Depth - Near < NearFadeDist)
466     Записывает в Alpha значение saturate((Depth - Near) / NearFadeDist)
467     Записывает в Face[0] значение min(Face[1] + 1, ShadowMap.NumShadowMatrices - 1)
470   Объявляет — float Far = ShadowMap.SplitDepths[Face[1]].y;
471   Объявляет — float FarFadeDist = ShadowMap.SplitDepths[Face[1]].w;
472   Если (Far - Depth < FarFadeDist)
474     Записывает в Alpha значение saturate((Far - Depth) / FarFadeDist)
475     Записывает в Face[0] значение max(Face[1] - 1, 0)
478 Иначе
478   Если (AVSM.NumShadowMatrices > 1)
480     Объявляет — float3 LightDir = TranslatedWorldPosition - ShadowMap.TranslatedWorldOrigin[0];
481     Объявляет — float3 LightDirAbs = abs(LightDir);
483     Записывает в Face[0] значение LightDirAbs[1] > LightDirAbs[0] ? 1 : 0
484     Записывает в Face[0] значение LightDirAbs[2] > LightDirAbs[Face[0]] ? 2 : Face[0]
486     Объявляет — int FaceOffset = (sign(LightDir[Face[0]]) > 0) ? 1 : 0;
487     Записывает в Face[0] значение Face[1] = Face[0] * 2 + FaceOffset
490 Объявляет — float4 ShadowPositionAsFloat4 = 0;
491 Объявляет — float3 ShadowPosition = 0;
492 Цикл — for (int Index = 0; Index < 2; ++Index)
494   Записывает в ShadowPositionAsFloat4 значение mul(float4(TranslatedWorldPosition, 1), ShadowMap.TranslatedWorldToShadow[Face[Index]])
495   Если (ShadowPositionAsFloat4.w > 0)
497     Записывает в ShadowPosition значение ShadowPositionAsFloat4.xyz / ShadowPositionAsFloat4.w
498     Если (all(ShadowPosition.xyz > 0) || all(ShadowPosition.xy < 1))
500       Объявляет — float2 ShadowMapCoord = clamp(ShadowPosition.xy * ShadowMap.Resolution - 0.5, 0, ShadowMap.Resolution - 1);
501       Объявляет — float ShadowZ = length(TranslatedWorldPosition - ShadowMap.TranslatedWorldOrigin[Face[Index]]);
502       Если (ShadowMap.bIsDirectionalLight)
504         Записывает в ShadowZ значение dot(ShadowMap.TranslatedWorldPlane[Face[Index]].xyz, TranslatedWorldPosition) + ShadowMap.TranslatedWorldPlane[Face[Index]].w
507       Операция — #define BILINEAR_INTERPOLATION 1
508       Ветка препроцессора — #if BILINEAR_INTERPOLATION
510         Объявляет — int2 ShadowMapCoordX[4] = { clamp(ShadowMapCoord, 0, ShadowMap.Resolution - 1), clamp(ShadowMapCoord + int2(1, 0), 0, ShadowMap.Resolution - 1), clamp(ShadowMapCoord + int2(0, 1), 0, ShadowMap.Resolution - 1), clamp(ShadowMapCoord + int2(1, 1), 0, ShadowMap.Resolution - 1) };
518         Объявляет — float TransmittanceX[4] = { AVSM_Sample(ShadowMap, Face[Index], ShadowMapCoordX[0], ShadowZ), AVSM_Sample(ShadowMap, Face[Index], ShadowMapCoordX[1], ShadowZ), AVSM_Sample(ShadowMap, Face[Index], ShadowMapCoordX[2], ShadowZ), AVSM_Sample(ShadowMap, Face[Index], ShadowMapCoordX[3], ShadowZ) };
526         Объявляет — float2 Weight = frac(ShadowMapCoord);
527         Объявляет — float TransmittanceY0 = lerp(TransmittanceX[0], TransmittanceX[1], Weight.x);
528         Объявляет — float TransmittanceY1 = lerp(TransmittanceX[2], TransmittanceX[3], Weight.x);
529         Записывает в Transmittance[Index] значение lerp(TransmittanceY0, TransmittanceY1, Weight.y)
530         Ветка препроцессора — #else
531           Записывает в Transmittance[Index] значение AVSM_Sample(ShadowMap, Face[Index], ShadowMapCoord, ShadowZ)
537 Возвращает ((1.0 - Alpha) * Transmittance[0]) + (Alpha * Transmittance[1])
```

<a id="sym-921841"></a>

## GetAdaptiveVolumetricShadowMap

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampling.ush, строка 540 · function

```
FAdaptiveVolumetricShadowMap GetAdaptiveVolumetricShadowMap()
```

AST · строки 540–564

```
542 Объявляет — FAdaptiveVolumetricShadowMap ShadowMap;
543 Цикл — for (int i = 0; i < 6; ++i)
545   Записывает в ShadowMap.TranslatedWorldToShadow[i] значение AVSM.TranslatedWorldToShadow[i]
546   Записывает в ShadowMap.TranslatedWorldOrigin[i] значение AVSM.TranslatedWorldOrigin[i].xyz
547   Записывает в ShadowMap.TranslatedWorldPlane[i] значение AVSM.TranslatedWorldPlane[i]
548   Записывает в ShadowMap.SplitDepths[i] значение AVSM.SplitDepths[i]
551 Записывает в ShadowMap.Resolution значение AVSM.Resolution
552 Записывает в ShadowMap.DownsampleFactor значение AVSM.DownsampleFactor
553 Записывает в ShadowMap.NumShadowMatrices значение AVSM.NumShadowMatrices
554 Записывает в ShadowMap.MaxSampleCount значение AVSM.MaxSampleCount
555 Записывает в ShadowMap.bIsEmpty значение AVSM.bIsEmpty
556 Записывает в ShadowMap.bIsDirectionalLight значение AVSM.bIsDirectionalLight
558 Записывает в ShadowMap.IndirectionBuffer значение AVSM.IndirectionBuffer
559 Записывает в ShadowMap.SampleBuffer значение AVSM.SampleBuffer
561 Записывает в ShadowMap.RadianceTexture значение AVSM.RadianceTexture
562 Записывает в ShadowMap.TextureSampler значение AVSM.TextureSampler
563 Возвращает ShadowMap
```

<a id="sym-921842"></a>

## GetAdaptiveVolumetricShadowMapForCamera

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampling.ush, строка 566 · function

```
FAdaptiveVolumetricShadowMap GetAdaptiveVolumetricShadowMapForCamera()
```

AST · строки 566–592

```
568 Объявляет — FAdaptiveVolumetricShadowMap ShadowMap;
569 Ветка препроцессора — #if USE_CAMERA_AVSM
570   Цикл — for (int i = 0; i < 6; ++i)
572     Записывает в ShadowMap.TranslatedWorldToShadow[i] значение CameraAVSM.TranslatedWorldToShadow[i]
573     Записывает в ShadowMap.TranslatedWorldOrigin[i] значение CameraAVSM.TranslatedWorldOrigin[i].xyz
574     Записывает в ShadowMap.TranslatedWorldPlane[i] значение CameraAVSM.TranslatedWorldPlane[i]
575     Записывает в ShadowMap.SplitDepths[i] значение CameraAVSM.SplitDepths[i]
578   Записывает в ShadowMap.Resolution значение CameraAVSM.Resolution
579   Записывает в ShadowMap.DownsampleFactor значение CameraAVSM.DownsampleFactor
580   Записывает в ShadowMap.NumShadowMatrices значение CameraAVSM.NumShadowMatrices
581   Записывает в ShadowMap.MaxSampleCount значение CameraAVSM.MaxSampleCount
582   Записывает в ShadowMap.bIsEmpty значение CameraAVSM.bIsEmpty
583   Записывает в ShadowMap.bIsDirectionalLight значение CameraAVSM.bIsDirectionalLight
585   Записывает в ShadowMap.IndirectionBuffer значение CameraAVSM.IndirectionBuffer
586   Записывает в ShadowMap.SampleBuffer значение CameraAVSM.SampleBuffer
588   Записывает в ShadowMap.RadianceTexture значение CameraAVSM.RadianceTexture
589   Записывает в ShadowMap.TextureSampler значение CameraAVSM.TextureSampler
591 Возвращает ShadowMap
```

<a id="sym-921843"></a>

## AVSM_SampleTransmittance

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampling.ush, строка 594 · function

```
float AVSM_SampleTransmittance(float3 TranslatedWorldPosition,float3 LightTranslatedWorldPosition)
```

AST · строки 594–601

```
599 Объявляет — FAdaptiveVolumetricShadowMap AdaptiveVolumetricShadowMap = GetAdaptiveVolumetricShadowMap();
600 Возвращает AVSM_SampleTransmittance(AdaptiveVolumetricShadowMap, TranslatedWorldPosition, LightTranslatedWorldPosition)
```

<a id="sym-921844"></a>

## AVSM_SampleCameraRadianceAndTransmittance4

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampling.ush, строка 603 · function

```
float4 AVSM_SampleCameraRadianceAndTransmittance4(float2 ScreenUV,float3 TranslatedWorldPosition,float3 LightTranslatedWorldPosition)
```

AST · строки 603–618

```
609 Объявляет — FAdaptiveVolumetricShadowMap AdaptiveVolumetricShadowMap = GetAdaptiveVolumetricShadowMap();
610 Объявляет — float Transmittance = AVSM_SampleTransmittance(AdaptiveVolumetricShadowMap, TranslatedWorldPosition, LightTranslatedWorldPosition);
613 Объявляет — float4 Result = Texture2DSample(AdaptiveVolumetricShadowMap.RadianceTexture, AdaptiveVolumetricShadowMap.TextureSampler, ScreenUV);
614 Объявляет — float3 Radiance = Result.rgb * View.OneOverPreExposure;
615 Объявляет — float Weight = saturate((1.0 - Transmittance) * SafeRcp(1.0 - Result.a));
617 Возвращает float4(Radiance * Weight, Transmittance)
```

<a id="sym-921845"></a>

## GetBeerShadowMap

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampling.ush, строка 641 · function

```
FBeerShadowMap GetBeerShadowMap()
```

AST · строки 641–663

```
643 Объявляет — FBeerShadowMap ShadowMap;
644 Цикл — for (int i = 0; i < 6; ++i)
646   Записывает в ShadowMap.TranslatedWorldToShadow[i] значение BeerShadowMap.TranslatedWorldToShadow[i]
647   Записывает в ShadowMap.TranslatedWorldOrigin[i] значение BeerShadowMap.TranslatedWorldOrigin[i].xyz
648   Записывает в ShadowMap.TranslatedWorldPlane[i] значение BeerShadowMap.TranslatedWorldPlane[i]
649   Записывает в ShadowMap.SplitDepths[i] значение BeerShadowMap.SplitDepths[i]
652 Записывает в ShadowMap.Resolution значение BeerShadowMap.Resolution
653 Записывает в ShadowMap.DownsampleFactor значение BeerShadowMap.DownsampleFactor
654 Записывает в ShadowMap.NumShadowMatrices значение BeerShadowMap.NumShadowMatrices
655 Записывает в ShadowMap.MaxSampleCount значение BeerShadowMap.MaxSampleCount
656 Записывает в ShadowMap.bIsEmpty значение BeerShadowMap.bIsEmpty
657 Записывает в ShadowMap.bIsDirectionalLight значение BeerShadowMap.bIsDirectionalLight
659 Записывает в ShadowMap.BeerShadowMapTexture значение BeerShadowMap.BeerShadowMapTexture
660 Записывает в ShadowMap.RadianceTexture значение BeerShadowMap.RadianceTexture
661 Записывает в ShadowMap.TextureSampler значение BeerShadowMap.TextureSampler
662 Возвращает ShadowMap
```

<a id="sym-921846"></a>

## BeerShadowMap_Sample

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampling.ush, строка 665 · function

```
float BeerShadowMap_Sample(inout FBeerShadowMap ShadowMap,float2 UV,float ShadowZ)
```

AST · строки 665–686

```
671 Объявляет — float Transmittance = 1.0;
674 Объявляет — float4 PackedData = Texture2DSample(ShadowMap.BeerShadowMapTexture, ShadowMap.TextureSampler, UV);
675 Объявляет — FBeerShadowMapData ShadowMapData = UnpackBeerShadowMapData(PackedData);
676 Если (ShadowZ > ShadowMapData.T[0])
678   Объявляет — FAVSMSampleData SampleData[] = { AVSM_CreateSampleData(ShadowMapData.T[0], ShadowMapData.Tau[0]), AVSM_CreateSampleData(ShadowMapData.T[1], ShadowMapData.Tau[1]) };
682   Записывает в Transmittance значение Interpolate(SampleData, ShadowZ)
685 Возвращает Transmittance
```

<a id="sym-921847"></a>

## BeerShadowMap_SampleTransmittanceSimple

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampling.ush, строка 688 · function

```
float BeerShadowMap_SampleTransmittanceSimple(inout FBeerShadowMap ShadowMap,float3 TranslatedWorldPosition,float3 LightTranslatedWorldPosition)
```

AST · строки 688–765

```
694 Если (any(ShadowMap.Resolution == 0))
696   Возвращает 1.0
699 Объявляет — float Transmittance[] = { 1.0, 1.0 };
700 Объявляет — float Alpha = 0.0;
702 Объявляет — float Depth = length(TranslatedWorldPosition - View.TranslatedWorldCameraOrigin);
704 Объявляет — int Face[] = { ShadowMap.NumShadowMatrices - 1, ShadowMap.NumShadowMatrices - 1 };
709 Объявляет — float4 ShadowPositionAsFloat4 = 0;
710 Объявляет — float3 ShadowPosition = 0;
711 Цикл — for (int Index = 0; Index < 1; ++Index)
713   Записывает в ShadowPositionAsFloat4 значение mul(float4(TranslatedWorldPosition, 1), ShadowMap.TranslatedWorldToShadow[Face[Index]])
714   Если (ShadowPositionAsFloat4.w > 0)
716     Записывает в ShadowPosition значение ShadowPositionAsFloat4.xyz / ShadowPositionAsFloat4.w
719     Записывает в ShadowPosition.x значение (Face[Index] + ShadowPosition.x) / BeerShadowMap.NumShadowMatrices
720     Объявляет — float3 ClipUV[] = { float3(float(Face[Index]) / BeerShadowMap.NumShadowMatrices, 0, -1), float3(float(Face[Index] + 1) / BeerShadowMap.NumShadowMatrices, 1, 1) };
725     Если (all(ShadowPosition > ClipUV[0]) && all(ShadowPosition < ClipUV[1]))
727       Объявляет — float ShadowZ = length(TranslatedWorldPosition - ShadowMap.TranslatedWorldOrigin[Face[Index]]);
728       Если (ShadowMap.bIsDirectionalLight)
730         Записывает в ShadowZ значение dot(ShadowMap.TranslatedWorldPlane[Face[Index]].xyz, TranslatedWorldPosition) + ShadowMap.TranslatedWorldPlane[Face[Index]].w
733       Операция — #define BILINEAR_INTERPOLATION 1
734       Ветка препроцессора — #if BILINEAR_INTERPOLATION
736         Объявляет — float2 ShadowMapCoord = ShadowPosition.xy * ShadowMap.Resolution;
737         Объявляет — int2 ShadowMapCoordX[4] = { clamp(ShadowMapCoord, 0, ShadowMap.Resolution), clamp(ShadowMapCoord + int2(1, 0), 0, ShadowMap.Resolution), clamp(ShadowMapCoord + int2(0, 1), 0, ShadowMap.Resolution), clamp(ShadowMapCoord + int2(1, 1), 0, ShadowMap.Resolution) };
745         Объявляет — float TransmittanceX[4] = { BeerShadowMap_Sample(ShadowMap, float2(ShadowMapCoordX[0]) / ShadowMap.Resolution, ShadowZ), BeerShadowMap_Sample(ShadowMap, float2(ShadowMapCoordX[1]) / ShadowMap.Resolution, ShadowZ), BeerShadowMap_Sample(ShadowMap, float2(ShadowMapCoordX[2]) / ShadowMap.Resolution, ShadowZ), BeerShadowMap_Sample(ShadowMap, float2(ShadowMapCoordX[3]) / ShadowMap.Resolution, ShadowZ) };
753         Объявляет — float2 Weight = frac(ShadowMapCoord);
754         Объявляет — float TransmittanceY0 = lerp(TransmittanceX[0], TransmittanceX[1], Weight.x);
755         Объявляет — float TransmittanceY1 = lerp(TransmittanceX[2], TransmittanceX[3], Weight.x);
756         Записывает в Transmittance[Index] значение lerp(TransmittanceY0, TransmittanceY1, Weight.y)
757         Ветка препроцессора — #else
758           Записывает в Transmittance[Index] значение BeerShadowMap_Sample(ShadowMap, ShadowPosition.xy, ShadowZ)
764 Возвращает ((1.0 - Alpha) * Transmittance[0]) + (Alpha * Transmittance[1])
```

<a id="sym-921848"></a>

## BeerShadowMap_SampleTransmittance

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampling.ush, строка 767 · function

```
float BeerShadowMap_SampleTransmittance(inout FBeerShadowMap ShadowMap,float3 TranslatedWorldPosition,float3 LightTranslatedWorldPosition)
```

AST · строки 767–888

```
773 Если (any(ShadowMap.Resolution == 0))
775   Возвращает 1.0
778 Объявляет — float Transmittance[] = { 1.0, 1.0 };
779 Объявляет — float Alpha = 1.0;
781 Объявляет — float Depth = length(TranslatedWorldPosition - View.TranslatedWorldCameraOrigin);
783 Объявляет — int Face[] = { ShadowMap.NumShadowMatrices - 1, ShadowMap.NumShadowMatrices - 1 };
788 Если (BeerShadowMap.bIsDirectionalLight)
791   Цикл — for (; Face[1] > 0; --Face[1])
793     Объявляет — float Far = ShadowMap.SplitDepths[Face[1]].y;
794     Если (Depth <= Far)
796       Выходит из ближайшего цикла или switch — break;
799   Записывает в Face[0] значение max(Face[1] - 1, 0)
802   Объявляет — float Near = ShadowMap.SplitDepths[Face[1]].x;
803   Объявляет — float NearFadeDist = ShadowMap.SplitDepths[Face[1]].z;
804   Если (Depth - Near < NearFadeDist)
806     Записывает в Alpha значение saturate((Depth - Near) / NearFadeDist)
807     Записывает в Face[0] значение min(Face[1] + 1, ShadowMap.NumShadowMatrices - 1)
810   Объявляет — float Far = ShadowMap.SplitDepths[Face[1]].y;
811   Объявляет — float FarFadeDist = ShadowMap.SplitDepths[Face[1]].w;
812   Если (Far - Depth < FarFadeDist)
814     Записывает в Alpha значение saturate((Far - Depth) / FarFadeDist)
815     Записывает в Face[0] значение max(Face[1] - 1, 0)
818 Иначе
818   Если (BeerShadowMap.NumShadowMatrices > 1)
820     Объявляет — float3 LightDir = TranslatedWorldPosition - ShadowMap.TranslatedWorldOrigin[0];
821     Объявляет — float3 LightDirAbs = abs(LightDir);
823     Записывает в Face[0] значение LightDirAbs[1] > LightDirAbs[0] ? 1 : 0
824     Записывает в Face[0] значение LightDirAbs[2] > LightDirAbs[Face[0]] ? 2 : Face[0]
826     Объявляет — int FaceOffset = (sign(LightDir[Face[0]]) > 0) ? 1 : 0;
827     Записывает в Face[0] значение Face[1] = Face[0] * 2 + FaceOffset
830 Объявляет — float4 ShadowPositionAsFloat4 = 0;
831 Объявляет — float3 ShadowPosition = 0;
832 Цикл — for (int Index = 0; Index < 2; ++Index)
834   Записывает в ShadowPositionAsFloat4 значение mul(float4(TranslatedWorldPosition, 1), ShadowMap.TranslatedWorldToShadow[Face[Index]])
835   Если (ShadowPositionAsFloat4.w > 0)
837     Записывает в ShadowPosition значение ShadowPositionAsFloat4.xyz / ShadowPositionAsFloat4.w
840     Записывает в ShadowPosition.x значение (Face[Index] + ShadowPosition.x) / BeerShadowMap.NumShadowMatrices
841     Объявляет — float3 ClipUV[] = { float3(float(Face[Index]) / BeerShadowMap.NumShadowMatrices, 0, -1), float3(float(Face[Index] + 1) / BeerShadowMap.NumShadowMatrices, 1, 1) };
846     Если (all(ShadowPosition > ClipUV[0]) && all(ShadowPosition < ClipUV[1]))
848       Объявляет — float ShadowZ = length(TranslatedWorldPosition - ShadowMap.TranslatedWorldOrigin[Face[Index]]);
849       Если (ShadowMap.bIsDirectionalLight)
851         Записывает в ShadowZ значение dot(ShadowMap.TranslatedWorldPlane[Face[Index]].xyz, TranslatedWorldPosition) + ShadowMap.TranslatedWorldPlane[Face[Index]].w
854       Операция — #define BILINEAR_INTERPOLATION 1
855       Ветка препроцессора — #if BILINEAR_INTERPOLATION
856         Объявляет — int2 AtlasResolution = ShadowMap.Resolution * int2(BeerShadowMap.NumShadowMatrices, 1);
859         Объявляет — float2 ShadowMapCoord = ShadowPosition.xy * AtlasResolution;
860         Объявляет — int2 ShadowMapCoordX[4] = { clamp(ShadowMapCoord, 0, AtlasResolution), clamp(ShadowMapCoord + int2(1, 0), 0, AtlasResolution), clamp(ShadowMapCoord + int2(0, 1), 0, AtlasResolution), clamp(ShadowMapCoord + int2(1, 1), 0, AtlasResolution) };
868         Объявляет — float TransmittanceX[4] = { BeerShadowMap_Sample(ShadowMap, float2(ShadowMapCoordX[0]) / AtlasResolution, ShadowZ), BeerShadowMap_Sample(ShadowMap, float2(ShadowMapCoordX[1]) / AtlasResolution, ShadowZ), BeerShadowMap_Sample(ShadowMap, float2(ShadowMapCoordX[2]) / AtlasResolution, ShadowZ), BeerShadowMap_Sample(ShadowMap, float2(ShadowMapCoordX[3]) / AtlasResolution, ShadowZ) };
876         Объявляет — float2 Weight = frac(ShadowMapCoord);
877         Объявляет — float TransmittanceY0 = lerp(TransmittanceX[0], TransmittanceX[1], Weight.x);
878         Объявляет — float TransmittanceY1 = lerp(TransmittanceX[2], TransmittanceX[3], Weight.x);
879         Записывает в Transmittance[Index] значение lerp(TransmittanceY0, TransmittanceY1, Weight.y)
880         Ветка препроцессора — #else
881           Записывает в Transmittance[Index] значение BeerShadowMap_Sample(ShadowMap, ShadowPosition.xy, ShadowZ)
887 Возвращает ((1.0 - Alpha) * Transmittance[0]) + (Alpha * Transmittance[1])
```

<a id="sym-921849"></a>

## BeerShadowMap_SampleTransmittance

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampling.ush, строка 890 · function

```
float BeerShadowMap_SampleTransmittance(float3 TranslatedWorldPosition,float3 LightTranslatedWorldPosition)
```

AST · строки 890–897

```
895 Объявляет — FBeerShadowMap BeerShadowMap = GetBeerShadowMap();
896 Возвращает BeerShadowMap_SampleTransmittance(BeerShadowMap, TranslatedWorldPosition, LightTranslatedWorldPosition)
```

<a id="sym-921850"></a>

## BeerShadowMap_SampleCameraRadianceAndTransmittance4

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapSampling.ush, строка 899 · function

```
float4 BeerShadowMap_SampleCameraRadianceAndTransmittance4(float2 ScreenUV,float3 TranslatedWorldPosition,float3 LightTranslatedWorldPosition)
```

AST · строки 899–914

```
905 Объявляет — FBeerShadowMap BeerShadowMap = GetBeerShadowMap();
906 Объявляет — float Transmittance = BeerShadowMap_SampleTransmittanceSimple(BeerShadowMap, TranslatedWorldPosition, LightTranslatedWorldPosition);
909 Объявляет — float4 Result = Texture2DSample(BeerShadowMap.RadianceTexture, BeerShadowMap.TextureSampler, ScreenUV);
910 Объявляет — float3 Radiance = Result.rgb * View.OneOverPreExposure;
911 Объявляет — float Weight = saturate((1.0 - Transmittance) * SafeRcp(1.0 - Result.a));
913 Возвращает float4(Radiance * Weight, Transmittance)
```

<a id="sym-921851"></a>

## AVSM_CreateSampleData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapUtils.ush, строка 25 · function

```
FAVSMSampleData AVSM_CreateSampleData(float X,float Tau)
```

AST · строки 25–31

```
27 Объявляет — FAVSMSampleData SampleData;
28 Записывает в SampleData.X значение X
29 Записывает в SampleData.Tau значение Tau
30 Возвращает SampleData
```

<a id="sym-921852"></a>

## AVSM_CreateSampleData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapUtils.ush, строка 33 · function

```
FAVSMSampleData AVSM_CreateSampleData(float X,float3 Transmittance)
```

AST · строки 33–36

```
35 Возвращает AVSM_CreateSampleData(X, Luminance(Transmittance))
```

<a id="sym-921853"></a>

## AVSM_PackSampleDataX

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapUtils.ush, строка 38 · function

```
uint AVSM_PackSampleDataX(float X,FAVSMIndirectionData IndirectionData)
```

AST · строки 38–44

```
40 Объявляет — float Extent = IndirectionData.EndX - IndirectionData.BeginX;
41 Объявляет — float NormalizedX = (X - IndirectionData.BeginX) / Extent;
42 Объявляет — uint FixedX = saturate(NormalizedX) * MaxHalfFloat;
43 Возвращает FixedX
```

<a id="sym-921854"></a>

## AVSM_UnpackSampleDataX

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapUtils.ush, строка 46 · function

```
float AVSM_UnpackSampleDataX(uint FixedX,FAVSMIndirectionData IndirectionData)
```

AST · строки 46–52

```
48 Объявляет — float Extent = IndirectionData.EndX - IndirectionData.BeginX;
49 Объявляет — float NormalizedX = FixedX / MaxHalfFloat;
50 Объявляет — float X = saturate(NormalizedX) * Extent + IndirectionData.BeginX;
51 Возвращает X
```

<a id="sym-921855"></a>

## AVSM_PackSampleData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapUtils.ush, строка 54 · function

```
int AVSM_PackSampleData(FAVSMSampleData SampleData,FAVSMIndirectionData IndirectionData)
```

AST · строки 54–60

```
56 Объявляет — int PackedData = 0;
57 Обновляет PackedData операцией |= с AVSM_PackSampleDataX(SampleData.X, IndirectionData)
58 Обновляет PackedData операцией |= с f32tof16(SampleData.Tau) << 16
59 Возвращает PackedData
```

<a id="sym-921856"></a>

## AVSM_UnpackSampleData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapUtils.ush, строка 62 · function

```
FAVSMSampleData AVSM_UnpackSampleData(int PackedData,FAVSMIndirectionData IndirectionData)
```

AST · строки 62–68

```
64 Объявляет — FAVSMSampleData SampleData;
65 Записывает в SampleData.X значение AVSM_UnpackSampleDataX(PackedData & 0xFFFF, IndirectionData)
66 Записывает в SampleData.Tau значение f16tof32(PackedData >> 16)
67 Возвращает SampleData
```

<a id="sym-921857"></a>

## AVSM_PackSampleData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapUtils.ush, строка 70 · function

```
int AVSM_PackSampleData(float X,float Tau,FAVSMIndirectionData IndirectionData)
```

AST · строки 70–73

```
72 Возвращает AVSM_PackSampleData(AVSM_CreateSampleData(X, Tau), IndirectionData)
```

<a id="sym-921858"></a>

## AVSM_GetLinkedListSampleData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapUtils.ush, строка 77 · function

```
FAVSMSampleData AVSM_GetLinkedListSampleData(uint2 PackedData)
```

AST · строки 77–83

```
79 Объявляет — FAVSMSampleData SampleData;
80 Записывает в SampleData.X значение asfloat(PackedData.x)
81 Записывает в SampleData.Tau значение f16tof32(PackedData.y >> 16)
82 Возвращает SampleData
```

<a id="sym-921859"></a>

## AVSM_SetLinkedListSampleData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapUtils.ush, строка 85 · function

```
void AVSM_SetLinkedListSampleData(inout uint2 PackedData,FAVSMSampleData SampleData)
```

AST · строки 85–90

```
87 Записывает в PackedData.x значение asuint(SampleData.X)
88 Записывает в PackedData.y значение (PackedData.y & 0xFFFF) | (f32tof16(SampleData.Tau) << 16)
```

<a id="sym-921860"></a>

## AVSM_GetLinkedListPrevPtr

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapUtils.ush, строка 92 · function

```
uint AVSM_GetLinkedListPrevPtr(uint2 PackedData)
```

AST · строки 92–95

```
94 Возвращает (PackedData.y >> 8) & AVSM_NULL_PTR
```

<a id="sym-921861"></a>

## AVSM_GetLinkedListNextPtr

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapUtils.ush, строка 97 · function

```
uint AVSM_GetLinkedListNextPtr(uint2 PackedData)
```

AST · строки 97–100

```
99 Возвращает PackedData.y & AVSM_NULL_PTR
```

<a id="sym-921862"></a>

## AVSM_SetLinkedListPrevPtr

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapUtils.ush, строка 102 · function

```
void AVSM_SetLinkedListPrevPtr(inout uint2 PackedData,uint PrevPtr)
```

AST · строки 102–106

```
104 Записывает в PackedData.y значение (PackedData.y & 0xFFFF00FF) | ((PrevPtr & AVSM_NULL_PTR) << 8)
```

<a id="sym-921863"></a>

## AVSM_SetLinkedListNextPtr

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapUtils.ush, строка 108 · function

```
void AVSM_SetLinkedListNextPtr(inout uint2 PackedData,uint NextPtr)
```

AST · строки 108–112

```
110 Записывает в PackedData.y значение (PackedData.y & 0xFFFFFF00) | (NextPtr & AVSM_NULL_PTR)
```

<a id="sym-921864"></a>

## AVSM_CreateIndirectionData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapUtils.ush, строка 116 · function

```
FAVSMIndirectionData AVSM_CreateIndirectionData(uint PixelOffset,int SampleCount,float BeginX,float EndX)
```

AST · строки 116–124

```
118 Объявляет — FAVSMIndirectionData IndirectionData;
119 Записывает в IndirectionData.PixelOffset значение PixelOffset
120 Записывает в IndirectionData.SampleCount значение SampleCount
121 Записывает в IndirectionData.BeginX значение BeginX
122 Записывает в IndirectionData.EndX значение EndX
123 Возвращает IndirectionData
```

<a id="sym-921865"></a>

## AVSM_PackIndirectionData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapUtils.ush, строка 126 · function

```
uint4 AVSM_PackIndirectionData(FAVSMIndirectionData IndirectionData)
```

AST · строки 126–133

```
128 Объявляет — uint4 PackedData = 0;
129 Записывает в PackedData.x значение ((IndirectionData.PixelOffset & AVSM_INVALID_PIXEL_OFFSET) << 6) | (IndirectionData.SampleCount & 0x3f)
130 Записывает в PackedData.y значение asuint(IndirectionData.BeginX)
131 Записывает в PackedData.z значение asuint(IndirectionData.EndX)
132 Возвращает PackedData
```

<a id="sym-921866"></a>

## AVSM_UnpackIndirectionData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapUtils.ush, строка 135 · function

```
FAVSMIndirectionData AVSM_UnpackIndirectionData(uint4 PackedData)
```

AST · строки 135–143

```
137 Объявляет — FAVSMIndirectionData IndirectionData;
138 Записывает в IndirectionData.PixelOffset значение (PackedData.x >> 6) & AVSM_INVALID_PIXEL_OFFSET
139 Записывает в IndirectionData.SampleCount значение PackedData.x & 0x3f
140 Записывает в IndirectionData.BeginX значение asfloat(PackedData.y)
141 Записывает в IndirectionData.EndX значение asfloat(PackedData.z)
142 Возвращает IndirectionData
```

<a id="sym-921867"></a>

## Align4

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapUtils.ush, строка 145 · function

```
int Align4(int Value)
```

AST · строки 145–148

```
147 Возвращает (Value + 3) & ~3
```

<a id="sym-921868"></a>

## CalcTopLevelSampleCount

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAdaptiveVolumetricShadowMapUtils.ush, строка 150 · function

```
int CalcTopLevelSampleCount(int SampleCount)
```

AST · строки 150–154

```
152 Объявляет — int TopLevelSampleCount = Align4(SampleCount) >> 2;
153 Возвращает TopLevelSampleCount
```

<a id="sym-921869"></a>

## GetPrimitiveData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAmbientOcclusionPipeline.usf, строка 63 · function

```
FPrimitiveSceneData GetPrimitiveData(FMaterialVertexParameters Parameters)
```

Возвращает результат GetPrimitiveData с аргументами Parameters, LocalToWorld, WorldToLocal, LocalBoundsOrigin, LocalBoundsExtent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает GetPrimitiveData(Parameters, LocalToWorld, WorldToLocal, LocalBoundsOrigin, LocalBoundsExtent)
```

<a id="sym-921870"></a>

## GetPrimitiveData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAmbientOcclusionPipeline.usf, строка 68 · function

```
FPrimitiveSceneData GetPrimitiveData(FMaterialPixelParameters Parameters)
```

Возвращает результат GetPrimitiveData с аргументами Parameters, LocalToWorld, WorldToLocal, LocalBoundsOrigin, LocalBoundsExtent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает GetPrimitiveData(Parameters, LocalToWorld, WorldToLocal, LocalBoundsOrigin, LocalBoundsExtent)
```

<a id="sym-921871"></a>

## GetLocalToWorld

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAmbientOcclusionPipeline.usf, строка 73 · function

```
float4x4 GetLocalToWorld()
```

AST · строки 73–76

```
75 Возвращает LocalToWorld
```

<a id="sym-921872"></a>

## GetWorldToLocal

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAmbientOcclusionPipeline.usf, строка 78 · function

```
float4x4 GetWorldToLocal()
```

AST · строки 78–81

```
80 Возвращает WorldToLocal
```

<a id="sym-921873"></a>

## GetLocalBoundsOrigin

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAmbientOcclusionPipeline.usf, строка 83 · function

```
float3 GetLocalBoundsOrigin()
```

AST · строки 83–86

```
85 Возвращает LocalBoundsOrigin
```

<a id="sym-921874"></a>

## GetLocalBoundsExtent

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAmbientOcclusionPipeline.usf, строка 88 · function

```
float3 GetLocalBoundsExtent()
```

AST · строки 88–91

```
90 Возвращает LocalBoundsExtent
```

<a id="sym-921875"></a>

## GetVolumeResolution

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAmbientOcclusionPipeline.usf, строка 93 · function

```
int3 GetVolumeResolution()
```

AST · строки 93–96

```
95 Возвращает VoxelResolution
```

<a id="sym-921876"></a>

## GetStepSize

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAmbientOcclusionPipeline.usf, строка 98 · function

```
float GetStepSize()
```

AST · строки 98–101

```
100 Возвращает StepSize
```

<a id="sym-921877"></a>

## GetShadowStepSize

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAmbientOcclusionPipeline.usf, строка 103 · function

```
float GetShadowStepSize()
```

AST · строки 103–106

```
105 Возвращает ShadowStepSize
```

<a id="sym-921878"></a>

## GetStepFactor

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAmbientOcclusionPipeline.usf, строка 108 · function

```
float GetStepFactor()
```

AST · строки 108–111

```
110 Возвращает StepFactor
```

<a id="sym-921879"></a>

## GetShadowStepFactor

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAmbientOcclusionPipeline.usf, строка 113 · function

```
float GetShadowStepFactor()
```

AST · строки 113–116

```
115 Возвращает ShadowStepFactor
```

<a id="sym-921880"></a>

## GetMaxTraceDistance

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAmbientOcclusionPipeline.usf, строка 118 · function

```
float GetMaxTraceDistance()
```

AST · строки 118–121

```
120 Возвращает MaxTraceDistance
```

<a id="sym-921881"></a>

## GetMaxShadowTraceDistance

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAmbientOcclusionPipeline.usf, строка 123 · function

```
float GetMaxShadowTraceDistance()
```

AST · строки 123–126

```
125 Возвращает MaxShadowTraceDistance
```

<a id="sym-921882"></a>

## GetStochasticFilteringMode

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAmbientOcclusionPipeline.usf, строка 128 · function

```
int GetStochasticFilteringMode()
```

AST · строки 128–131

```
130 Возвращает StochasticFilteringMode
```

<a id="sym-921883"></a>

## EvalAmbientOcclusion

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAmbientOcclusionPipeline.usf, строка 133 · function

```
float EvalAmbientOcclusion(float3 WorldPosition)
```

AST · строки 133–136

```
135 Возвращает 0.0
```

<a id="sym-921884"></a>

## GetIndirectInscatteringFactor

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAmbientOcclusionPipeline.usf, строка 138 · function

```
float GetIndirectInscatteringFactor()
```

AST · строки 138–141

```
140 Возвращает 0.0
```

<a id="sym-921885"></a>

## CreateVolumeSampleContext

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAmbientOcclusionPipeline.usf, строка 150 · function

```
FVolumeSampleContext CreateVolumeSampleContext(float3 LocalPosition,float3 WorldPosition,float3 WorldPosition_DDX,float3 WorldPosition_DDY,float MipLevel)
```

AST · строки 150–170

```
152 Объявляет — FVolumeSampleContext VolumeSampleContext;
153 Записывает в VolumeSampleContext.MaterialParameters значение MakeInitializedMaterialPixelParameters()
155 Записывает в VolumeSampleContext.MaterialParameters.AbsoluteWorldPosition значение DFPromote(WorldPosition)
156 Записывает в VolumeSampleContext.MaterialParameters.LWCData.AbsoluteWorldPosition значение WSPromote(WorldPosition)
158 Записывает в VolumeSampleContext.MaterialParameters.LWCData.LocalToWorld значение WSPromote(GetLocalToWorld())
159 Записывает в VolumeSampleContext.MaterialParameters.LWCData.WorldToLocal значение WSPromoteInverse(GetWorldToLocal())
161 Ветка препроцессора — #if USE_ANALYTIC_DERIVATIVES
162   Записывает в VolumeSampleContext.MaterialParameters.WorldPosition_DDX значение WorldPosition_DDX
163   Записывает в VolumeSampleContext.MaterialParameters.WorldPosition_DDY значение WorldPosition_DDY
164   Вызывает CalcPixelMaterialInputsAnalyticDerivatives(VolumeSampleContext.MaterialParameters, VolumeSampleContext.PixelMaterialInputs)
165   Ветка препроцессора — #else
166     Вызывает CalcPixelMaterialInputs(VolumeSampleContext.MaterialParameters, VolumeSampleContext.PixelMaterialInputs)
169 Возвращает VolumeSampleContext
```

<a id="sym-921886"></a>

## CreateVolumeSampleContext

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAmbientOcclusionPipeline.usf, строка 172 · function

```
FVolumeSampleContext CreateVolumeSampleContext(float3 LocalPosition,float3 WorldPosition,float MipLevel)
```

AST · строки 172–183

```
174 Объявляет — float3 WorldPosition_DDX = 0.0;
175 Объявляет — float3 WorldPosition_DDY = 0.0;
176 Возвращает CreateVolumeSampleContext( LocalPosition, WorldPosition, WorldPosition_DDX, WorldPosition_DDY, MipLevel )
```

<a id="sym-921887"></a>

## CreateVolumeSampleContext

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAmbientOcclusionPipeline.usf, строка 185 · function

```
FVolumeSampleContext CreateVolumeSampleContext(float3 LocalPosition,float3 WorldPosition,float3 FilterWidth,float MipLevel,float Rand,int StochasticFilteringMode)
```

AST · строки 185–207

```
192 Если (StochasticFilteringMode == STOCHASTIC_FILTERING_CONSTANT)
194   Записывает в LocalPosition значение StochasticFilteringConstant(LocalPosition, Rand)
196 Иначе
196   Если (StochasticFilteringMode == STOCHASTIC_FILTERING_TRILINEAR)
198     Записывает в LocalPosition значение StochasticFilteringTrilinear(LocalPosition, Rand)
200   Иначе
200     Если (StochasticFilteringMode == STOCHASTIC_FILTERING_TRICUBIC)
202       Записывает в LocalPosition значение StochasticFilteringTricubic(LocalPosition, Rand)
205 Записывает в WorldPosition значение mul(float4(LocalPosition, 1.0), GetLocalToWorld()).xyz
206 Возвращает CreateVolumeSampleContext(LocalPosition, WorldPosition, MipLevel)
```

<a id="sym-921888"></a>

## SampleExtinction

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAmbientOcclusionPipeline.usf, строка 209 · function

```
float3 SampleExtinction(inout FVolumeSampleContext Context)
```

AST · строки 209–213

```
211 Объявляет — float3 Extinction = SampleExtinctionCoefficients(Context.PixelMaterialInputs);
212 Возвращает Extinction
```

<a id="sym-921889"></a>

## SampleEmission

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAmbientOcclusionPipeline.usf, строка 215 · function

```
float3 SampleEmission(inout FVolumeSampleContext Context)
```

AST · строки 215–219

```
217 Объявляет — float3 Emission = SampleEmissive(Context.PixelMaterialInputs);
218 Возвращает Emission
```

<a id="sym-921890"></a>

## SampleAlbedo

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAmbientOcclusionPipeline.usf, строка 221 · function

```
float3 SampleAlbedo(inout FVolumeSampleContext Context)
```

AST · строки 221–225

```
223 Объявляет — float3 Albedo = SampleAlbedo(Context.PixelMaterialInputs);
224 Возвращает Albedo
```

<a id="sym-921891"></a>

## GetIndirectLightingMode

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAmbientOcclusionPipeline.usf, строка 233 · function

```
int GetIndirectLightingMode()
```

AST · строки 233–236

```
235 Возвращает INDIRECT_LIGHTING_MODE_OFF
```

<a id="sym-921892"></a>

## IsOfflineRender

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAmbientOcclusionPipeline.usf, строка 238 · function

```
bool IsOfflineRender()
```

AST · строки 238–245

```
240 Ветка препроцессора — #if HV_SCALABILITY_MODE == HV_SCALABILITY_MODE_CINEMATIC
241   Возвращает bIsOfflineRender
242   Ветка препроцессора — #else
243     Возвращает false
```

<a id="sym-921893"></a>

## ShouldApplyHeightFog

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAmbientOcclusionPipeline.usf, строка 247 · function

```
int ShouldApplyHeightFog()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 247–250

```
249 Возвращает false
```

<a id="sym-921894"></a>

## ShouldApplyVolumetricFog

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAmbientOcclusionPipeline.usf, строка 252 · function

```
int ShouldApplyVolumetricFog()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 252–255

```
254 Возвращает false
```

<a id="sym-921895"></a>

## GetFogInscatteringMode

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAmbientOcclusionPipeline.usf, строка 261 · function

```
int GetFogInscatteringMode()
```

AST · строки 261–264

```
263 Возвращает FOG_INSCATTERING_MODE_OFF
```

<a id="sym-921896"></a>

## CreateShadowRayMarchingContext

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAmbientOcclusionPipeline.usf, строка 271 · function

```
FRayMarchingContext CreateShadowRayMarchingContext(float3 WorldRayOrigin,float3 WorldToLight,uint MaxStepCount)
```

AST · строки 271–310

```
277 Объявляет — float3 WorldRayEnd = WorldRayOrigin + WorldToLight;
278 Объявляет — float3 WorldRayDirection = normalize(WorldToLight);
280 Объявляет — float3 LocalRayOrigin = mul(float4(WorldRayOrigin, 1.0), GetWorldToLocal()).xyz;
281 Объявляет — float3 LocalRayEnd = mul(float4(WorldRayEnd, 1.0), GetWorldToLocal()).xyz;
282 Объявляет — float3 LocalRayDirection = LocalRayEnd - LocalRayOrigin;
283 Объявляет — float LocalRayTMin = 0.0;
284 Объявляет — float LocalRayTMax = length(LocalRayDirection);
285 Обновляет LocalRayDirection операцией /= с LocalRayTMax
287 Объявляет — float ShadowBias = 0.5;
288 Объявляет — float ShadowStepSize = CalcShadowStepSize(LocalRayDirection);
289 Объявляет — int bApplyEmissionAndTransmittance = 0;
290 Объявляет — int bApplyDirectLighting = 0;
291 Объявляет — int bApplyShadowTransmittance = 0;
293 Объявляет — FRayMarchingContext ShadowRayMarchingContext = CreateRayMarchingContext( LocalRayOrigin, LocalRayDirection, LocalRayTMin, LocalRayTMax, WorldRayOrigin, WorldRayDirection, ShadowBias, ShadowStepSize, MaxStepCount, bApplyEmissionAndTransmittance, bApplyDirectLighting, bApplyShadowTransmittance //RayMarchingContext.MaxShadowTraceDistance );
309 Возвращает ShadowRayMarchingContext
```

<a id="sym-921897"></a>

## InterlockedAdd

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesAmbientOcclusionPipeline.usf, строка 364 · prototype

```
InterlockedAdd(RWAmbientOcclusionUIntTexture[VoxelIndex],AmbientOcclusionFixedPoint)
```

Вхождение вызова · строки 364–364

```
364 В теле другой функции вызывается InterlockedAdd(RWAmbientOcclusionUIntTexture[VoxelIndex], AmbientOcclusionFixedPoint). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921898"></a>

## InitializeBeerShadowMapData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesBeerShadowMapUtils.ush, строка 12 · function

```
FBeerShadowMapData InitializeBeerShadowMapData(float Transmittance,float MaxTraceDistance)
```

AST · строки 12–20

```
14 Объявляет — FBeerShadowMapData Data;
15 Записывает в Data.T[0] значение MaxTraceDistance
16 Записывает в Data.T[1] значение 0.0
17 Записывает в Data.Tau[0] значение Transmittance
18 Записывает в Data.Tau[1] значение Transmittance
19 Возвращает Data
```

<a id="sym-921899"></a>

## UnpackBeerShadowMapData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesBeerShadowMapUtils.ush, строка 22 · function

```
FBeerShadowMapData UnpackBeerShadowMapData(float4 PackedData)
```

AST · строки 22–30

```
24 Объявляет — FBeerShadowMapData Data;
25 Записывает в Data.T[0] значение PackedData.r
26 Записывает в Data.T[1] значение PackedData.g
27 Записывает в Data.Tau[0] значение PackedData.b
28 Записывает в Data.Tau[1] значение PackedData.a
29 Возвращает Data
```

<a id="sym-921900"></a>

## PackBeerShadowMapData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesBeerShadowMapUtils.ush, строка 32 · function

```
float4 PackBeerShadowMapData(FBeerShadowMapData Data)
```

AST · строки 32–40

```
34 Объявляет — float4 PackedData;
35 Записывает в PackedData.r значение Data.T[0]
36 Записывает в PackedData.g значение Data.T[1]
37 Записывает в PackedData.b значение Data.Tau[0]
38 Записывает в PackedData.a значение Data.Tau[1]
39 Возвращает PackedData
```

<a id="sym-921901"></a>

## ExpandBeerShadowMapData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesBeerShadowMapUtils.ush, строка 45 · function

```
FBeerShadowMapData ExpandBeerShadowMapData(FBeerShadowMapData Data0,FBeerShadowMapData Data1)
```

AST · строки 45–53

```
47 Объявляет — FBeerShadowMapData Result;
48 Записывает в Result.T[0] значение min(Data0.T[0], Data1.T[0])
49 Записывает в Result.T[1] значение max(Data0.T[1], Data1.T[1])
50 Записывает в Result.Tau[0] значение max(Data0.Tau[0], Data0.Tau[0])
51 Записывает в Result.Tau[1] значение min(Data0.Tau[1], Data1.Tau[1])
52 Возвращает Result
```

<a id="sym-921902"></a>

## IsValid

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesBeerShadowMapUtils.ush, строка 55 · function

```
bool IsValid(FBeerShadowMapData Data)
```

AST · строки 55–58

```
57 Возвращает Data.T[1] > Data.T[0]
```

<a id="sym-921903"></a>

## FirstBeerShadowMapData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesBeerShadowMapUtils.ush, строка 60 · function

```
FBeerShadowMapData FirstBeerShadowMapData(FBeerShadowMapData Data0,FBeerShadowMapData Data1)
```

AST · строки 60–82

```
62 Объявляет — bool bIsValid0 = IsValid(Data0);
63 Объявляет — bool bIsValid1 = IsValid(Data1);
65 Если (bIsValid0 && bIsValid1)
67   Если (Data0.T[0] < Data1.T[0])
69     Возвращает Data0
71   Иначе
73     Возвращает Data1
76 Иначе
76   Если (bIsValid0)
78     Возвращает Data0
81 Возвращает Data1
```

<a id="sym-921904"></a>

## CombineBeerShadowMapData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesBeerShadowMapUtils.ush, строка 84 · function

```
FBeerShadowMapData CombineBeerShadowMapData(FBeerShadowMapData Data0,FBeerShadowMapData Data1,int CombineMethod)
```

AST · строки 84–107

```
86 Объявляет — FBeerShadowMapData Result;
88 Если (!IsValid(Data0))
90   Возвращает Data1
93 Если (!IsValid(Data1))
95   Возвращает Data0
98 Если (CombineMethod == BEER_SHADOW_MAP_COMBINE_METHOD_FIRST)
100   Записывает в Result значение FirstBeerShadowMapData(Data0, Data1)
102 Иначе
104   Записывает в Result значение ExpandBeerShadowMapData(Data0, Data1)
106 Возвращает Result
```

<a id="sym-921905"></a>

## SampleTransmittance

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesComposite.usf, строка 28 · function

```
float SampleTransmittance(uint2 ViewPixelCoord)
```

AST · строки 28–35

```
30 Объявляет — float DeviceZ = SceneDepthTexture.Load(int3(ViewPixelCoord, 0)).r;
31 Записывает в DeviceZ значение max(0.000000000001, DeviceZ)
33 Объявляет — float3 TranslatedWorldPosition = SvPositionToResolvedTranslatedWorld(float4(ViewPixelCoord + View.TemporalAAJitter.xy, DeviceZ, 1));
34 Возвращает AVSM_SampleTransmittance(TranslatedWorldPosition, ResolvedView.TranslatedWorldCameraOrigin)
```

<a id="sym-921906"></a>

## GetDownsampledResolution

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesComposite.usf, строка 183 · function

```
int2 GetDownsampledResolution(int2 Resolution,int Factor)
```

AST · строки 183–186

```
185 Возвращает (Resolution + Factor - 1) / Factor
```

<a id="sym-921907"></a>

## GetScaledViewRect

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesComposite.usf, строка 188 · function

```
int2 GetScaledViewRect()
```

Возвращает результат GetDownsampledResolution с аргументами View.ViewSizeAndInvSize.xy, DownsampleFactor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает GetDownsampledResolution(View.ViewSizeAndInvSize.xy, DownsampleFactor)
```

<a id="sym-921908"></a>

## BoxIntersectsVoxel

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesFrustumVoxelGrid.usf, строка 30 · function

```
bool BoxIntersectsVoxel(float3 WorldBoxCenter,float WorldBoxRadius,uint3 VoxelIndex)
```

AST · строки 30–47

```
32 Объявляет — float3 VoxelPosMin = VoxelIndex;
33 Объявляет — float3 VoxelPosMax = (VoxelIndex + 1);
35 Объявляет — float3 ViewPosMin = VoxelToView(VoxelPosMin, VoxelDimensions, NearPlaneDepth, FarPlaneDepth, TanHalfFOV);
36 Объявляет — float3 ViewPosMax = VoxelToView(VoxelPosMax, VoxelDimensions, NearPlaneDepth, FarPlaneDepth, TanHalfFOV);
38 Объявляет — float3 WorldPosMin = mul(float4(ViewPosMin, 1), ViewToWorld).xyz;
39 Объявляет — float3 WorldPosMax = mul(float4(ViewPosMax, 1), ViewToWorld).xyz;
41 Объявляет — float3 WorldPosCenter = (WorldPosMin + WorldPosMax) * 0.5;
42 Объявляет — float WorldRadius = length((WorldPosMax - WorldPosMin) * 0.5);
44 Объявляет — float DistanceToCenters = length(WorldBoxCenter - WorldPosCenter);
45 Объявляет — float SumOfRadii = WorldBoxRadius + WorldRadius;
46 Возвращает DistanceToCenters < SumOfRadii
```

<a id="sym-921909"></a>

## SetBottomLevelIndex

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesFrustumVoxelGrid.usf, строка 74 · prototype

```
SetBottomLevelIndex(TopLevelGridData,EMPTY_VOXEL_INDEX)
```

Вхождение вызова · строки 74–74

```
74 В теле другой функции вызывается SetBottomLevelIndex(TopLevelGridData, EMPTY_VOXEL_INDEX). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921910"></a>

## SetBottomLevelVoxelResolution

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesFrustumVoxelGrid.usf, строка 75 · prototype

```
SetBottomLevelVoxelResolution(TopLevelGridData,VoxelResolution)
```

Вхождение вызова · строки 75–75

```
75 В теле другой функции вызывается SetBottomLevelVoxelResolution(TopLevelGridData, VoxelResolution). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921911"></a>

## Exponential

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesFrustumVoxelGridUtils.ush, строка 5 · function

```
float Exponential(float sigma,float x)
```

AST · строки 5–9

```
8 Возвращает 1 - exp(-sigma * x)
```

<a id="sym-921912"></a>

## InverseExponential

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesFrustumVoxelGridUtils.ush, строка 11 · function

```
float InverseExponential(float sigma,float X)
```

AST · строки 11–16

```
15 Возвращает log(1 - X) / -sigma
```

<a id="sym-921913"></a>

## FindSigma

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesFrustumVoxelGridUtils.ush, строка 18 · function

```
float FindSigma(float x,float X)
```

AST · строки 18–25

```
24 Возвращает -log(1 - X) / x
```

<a id="sym-921914"></a>

## ExponentialRemap

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesFrustumVoxelGridUtils.ush, строка 27 · function

```
float ExponentialRemap(float ViewDepth,float NearPlaneDepth,float FarPlaneDepth)
```

AST · строки 27–32

```
29 Объявляет — float Sigma = FindSigma(FarPlaneDepth, 0.9999);
30 Объявляет — float NormalizedDepth = Exponential(Sigma, ViewDepth);
31 Возвращает NormalizedDepth
```

<a id="sym-921915"></a>

## InverseExponentialRemap

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesFrustumVoxelGridUtils.ush, строка 34 · function

```
float InverseExponentialRemap(float NormalizedDepth,float NearPlaneDepth,float FarPlaneDepth)
```

AST · строки 34–39

```
36 Объявляет — float Sigma = FindSigma(FarPlaneDepth, 0.9999);
37 Объявляет — float ViewDepth = InverseExponential(Sigma, NormalizedDepth);
38 Возвращает ViewDepth
```

<a id="sym-921916"></a>

## LinearRemap

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesFrustumVoxelGridUtils.ush, строка 41 · function

```
float LinearRemap(float ViewDepth,float NearPlaneDepth,float FarPlaneDepth)
```

AST · строки 41–45

```
43 Объявляет — float NormalizedDepth = (ViewDepth - NearPlaneDepth) / (FarPlaneDepth - NearPlaneDepth);
44 Возвращает NormalizedDepth
```

<a id="sym-921917"></a>

## InverseLinearRemap

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesFrustumVoxelGridUtils.ush, строка 47 · function

```
float InverseLinearRemap(float NormalizedDepth,float NearPlaneDepth,float FarPlaneDepth)
```

AST · строки 47–51

```
49 Объявляет — float ViewDepth = NormalizedDepth * (FarPlaneDepth - NearPlaneDepth) + NearPlaneDepth;
50 Возвращает ViewDepth
```

<a id="sym-921918"></a>

## SquareDistanceRemap

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesFrustumVoxelGridUtils.ush, строка 53 · function

```
float SquareDistanceRemap(float ViewDepth,float NearPlaneDepth,float FarPlaneDepth)
```

AST · строки 53–64

```
55 Объявляет — float NormalizedDepth = ViewDepth / 20.0;
56 Если (ViewDepth > 2.0)
58   Объявляет — float LogDepth = log2(ViewDepth);
59   Объявляет — float LogFarPlaneDepth = log2(FarPlaneDepth);
60   Записывает в NormalizedDepth значение LogDepth / LogFarPlaneDepth + 0.1
63 Возвращает NormalizedDepth
```

<a id="sym-921919"></a>

## InverseSquareDistanceRemap

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesFrustumVoxelGridUtils.ush, строка 66 · function

```
float InverseSquareDistanceRemap(float NormalizedDepth,float NearPlaneDepth,float FarPlaneDepth)
```

AST · строки 66–77

```
68 Объявляет — float ViewDepth = NormalizedDepth * 20.0;
69 Если (ViewDepth > 2.0)
71   Объявляет — float LogFarPlaneDepth = log2(FarPlaneDepth);
72   Объявляет — float LogDepth = (NormalizedDepth - 0.1) * LogFarPlaneDepth;
73   Записывает в ViewDepth значение pow(2, LogDepth)
76 Возвращает ViewDepth
```

<a id="sym-921920"></a>

## ScreenToVoxel

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesFrustumVoxelGridUtils.ush, строка 79 · function

```
float3 ScreenToVoxel(float3 ScreenPos,int3 VoxelDimensions)
```

AST · строки 79–84

```
81 Объявляет — float3 NDC = float3(ScreenPos.xy * 0.5 + 0.5, ScreenPos.z);
82 Объявляет — float3 VoxelPos = NDC * VoxelDimensions;
83 Возвращает VoxelPos
```

<a id="sym-921921"></a>

## VoxelToScreen

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesFrustumVoxelGridUtils.ush, строка 86 · function

```
float3 VoxelToScreen(float3 VoxelPos,int3 VoxelDimensions)
```

AST · строки 86–91

```
88 Объявляет — float3 NDC = VoxelPos / VoxelDimensions;
89 Объявляет — float3 ScreenPos = float3(NDC.xy * 2.0 - 1.0, NDC.z);
90 Возвращает ScreenPos
```

<a id="sym-921922"></a>

## PerspectiveRemap

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesFrustumVoxelGridUtils.ush, строка 93 · function

```
float PerspectiveRemap(float ViewDepth,int3 VoxelDimensions)
```

AST · строки 93–98

```
95 Объявляет — float3 VoxelPos = ScreenToVoxel(float3(0, 0, ViewDepth), VoxelDimensions);
96 Объявляет — float NormalizedDepth = VoxelPos.z / VoxelDimensions.z;
97 Возвращает NormalizedDepth
```

<a id="sym-921923"></a>

## InversePerspectiveRemap

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesFrustumVoxelGridUtils.ush, строка 100 · function

```
float InversePerspectiveRemap(float NormalizedDepth,int3 VoxelDimensions)
```

AST · строки 100–105

```
102 Объявляет — float3 VoxelPos = ScreenToVoxel(float3(0, 0, NormalizedDepth), VoxelDimensions);
103 Объявляет — float ViewDepth = VoxelPos.z;
104 Возвращает ViewDepth
```

<a id="sym-921924"></a>

## ViewToVoxel

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesFrustumVoxelGridUtils.ush, строка 107 · function

```
float3 ViewToVoxel(float3 ViewPos,int3 VoxelDimensions,float NearPlaneDepth,float FarPlaneDepth,float TanHalfFOV)
```

AST · строки 107–127

```
111 Объявляет — float2 AspectRatio = VoxelDimensions.xy / float(VoxelDimensions.x);
112 Объявляет — float2 ScreenPos = ViewPos.xy / (TanHalfFOV * AspectRatio * ViewPos.z);
114 Ветка препроцессора — #if 0
115   Объявляет — float NormalizedDepth = SquareDistanceRemap(ViewPos.z, NearPlaneDepth, FarPlaneDepth);
116   Ветка препроцессора — #elif 0
117     Объявляет — float NormalizedDepth = ExponentialRemap(ViewPos.z, NearPlaneDepth, FarPlaneDepth);
118     Ветка препроцессора — #elif 1
119       Объявляет — float NormalizedDepth = LinearRemap(ViewPos.z, NearPlaneDepth, FarPlaneDepth);
120       Ветка препроцессора — #else
121         Объявляет — float NormalizedDepth = PerspectiveRemap(ViewPos.z, VoxelDimensions);
124 Объявляет — float3 NDC = float3(ScreenPos.xy * 0.5 + 0.5, NormalizedDepth);
125 Объявляет — float3 VoxelPos = NDC * VoxelDimensions;
126 Возвращает VoxelPos
```

<a id="sym-921925"></a>

## VoxelToView

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesFrustumVoxelGridUtils.ush, строка 129 · function

```
float3 VoxelToView(float3 VoxelPos,int3 VoxelDimensions,float NearPlaneDepth,float FarPlaneDepth,float TanHalfFOV)
```

AST · строки 129–147

```
131 Объявляет — float3 NDC = VoxelPos / VoxelDimensions;
132 Объявляет — float2 ScreenPos = NDC.xy * 2.0 - 1.0;
133 Ветка препроцессора — #if 0
134   Объявляет — float ViewDepth = InverseSquareDistanceRemap(NDC.z, NearPlaneDepth, FarPlaneDepth);
135   Ветка препроцессора — #elif 0
136     Объявляет — float ViewDepth = InverseExponentialRemap(NDC.z, NearPlaneDepth, FarPlaneDepth);
137     Ветка препроцессора — #elif 1
138       Объявляет — float ViewDepth = InverseLinearRemap(NDC.z, NearPlaneDepth, FarPlaneDepth);
139       Ветка препроцессора — #else
140         Объявляет — float ViewDepth = InversePerspectiveRemap(NDC.z, VoxelDimensions);
144 Объявляет — float2 AspectRatio = VoxelDimensions.xy / float(VoxelDimensions.x);
145 Объявляет — float3 ViewPos = float3(ScreenPos * TanHalfFOV * AspectRatio * ViewDepth, ViewDepth);
146 Возвращает ViewPos
```

<a id="sym-921926"></a>

## ClipRay

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesFrustumVoxelGridUtils.ush, строка 149 · function

```
float2 ClipRay(float3 Origin,float3 Direction,float TMin,float TMax,float4 Plane)
```

AST · строки 149–163

```
151 Объявляет — float3 Normal = Plane.xyz;
152 Объявляет — float d = Plane.w;
153 Объявляет — float HitT = -(d + dot(Normal, Origin)) * rcp(dot(Normal, Direction));
155 Объявляет — float2 RayT = float2(TMin, TMax);
156 Если ((HitT > RayT.x) && (HitT < RayT.y))
158   Объявляет — float SignedDistance = dot(Origin, Normal) + d;
159   Записывает в RayT значение SignedDistance < 0 ? float2(HitT, RayT.y) : float2(RayT.x, HitT)
162 Возвращает RayT
```

<a id="sym-921927"></a>

## FSparseVoxelPayload::SetMiss

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 38 · function

```
void FSparseVoxelPayload::SetMiss()
```

AST · строки 38–38

```
38 Записывает в HitT[0] значение -1
```

<a id="sym-921928"></a>

## FSparseVoxelPayload::IsMiss

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 39 · function

```
bool FSparseVoxelPayload::IsMiss()
```

AST · строки 39–39

```
39 Возвращает HitT[0] < 0
```

<a id="sym-921929"></a>

## FSparseVoxelPayload::IsHit

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 40 · function

```
bool FSparseVoxelPayload::IsHit()
```

AST · строки 40–40

```
40 Возвращает !IsMiss()
```

<a id="sym-921930"></a>

## FSparseVoxelPayload::SetShadowRay

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 42 · function

```
void FSparseVoxelPayload::SetShadowRay()
```

AST · строки 42–45

```
44 Записывает в Data значение (Data & ~SHADOW_BIT) | SHADOW_BIT
```

<a id="sym-921931"></a>

## FSparseVoxelPayload::IsShadowRay

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 46 · function

```
bool FSparseVoxelPayload::IsShadowRay()
```

AST · строки 46–49

```
48 Возвращает (Data & SHADOW_BIT) != 0
```

<a id="sym-921932"></a>

## FSparseVoxelPayload::SetTransmittance

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 51 · function

```
void FSparseVoxelPayload::SetTransmittance(float3 Transm)
```

Выполняет присваивание Transmittance из Transm. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–54

```
53 Записывает в Transmittance значение Transm
```

<a id="sym-921933"></a>

## FSparseVoxelPayload::GetTransmittance

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 56 · function

```
float3 FSparseVoxelPayload::GetTransmittance()
```

AST · строки 56–59

```
58 Возвращает Transmittance
```

<a id="sym-921934"></a>

## CHECK_RT_PAYLOAD_SIZE

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 61 · function

```
CHECK_RT_PAYLOAD_SIZE(FSparseVoxelPayload)
```

Границы Ctags · строки 61–70

```
65 Объявляет — FSparseVoxelPayload Payload = (FSparseVoxelPayload)0;
66 Вызывает Payload.SetMiss()
67 Вызывает Payload.SetTransmittance(1.0)
69 Возвращает Payload
```

<a id="sym-921935"></a>

## GetVolumeResolutionAtMip

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 72 · function

```
uint3 GetVolumeResolutionAtMip(uint MipLevel)
```

AST · строки 72–80

```
74 Объявляет — uint3 VolumeResolution = GetVolumeResolution();
75 Возвращает uint3( VolumeResolution.x >> MipLevel, VolumeResolution.y >> MipLevel, VolumeResolution.z >> MipLevel )
```

<a id="sym-921936"></a>

## GetVoxelData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 82 · function

```
FVoxelData GetVoxelData(uint PrimitiveIndex,uint InstanceID)
```

AST · строки 82–86

```
84 Объявляет — FVoxelDataPacked VoxelDataPacked = GetVoxelDataPacked(PrimitiveIndex);
85 Возвращает DecodeVoxelData(VoxelDataPacked, GetVolumeResolution())
```

<a id="sym-921937"></a>

## GetObjectBoundsMin

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 88 · function

```
float3 GetObjectBoundsMin()
```

AST · строки 88–92

```
90 Объявляет — float3 ObjectBoundsMin = GetLocalBoundsOrigin() - GetLocalBoundsExtent();
91 Возвращает ObjectBoundsMin
```

<a id="sym-921938"></a>

## GetObjectBoundsMax

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 94 · function

```
float3 GetObjectBoundsMax()
```

AST · строки 94–98

```
96 Объявляет — float3 ObjectBoundsMax = GetLocalBoundsOrigin() + GetLocalBoundsExtent();
97 Возвращает ObjectBoundsMax
```

<a id="sym-921939"></a>

## CreateVolumeIntersectionAttributes

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 105 · function

```
FSparseVoxelIntersectionAttributes CreateVolumeIntersectionAttributes(float2 HitT)
```

AST · строки 105–110

```
107 Объявляет — FSparseVoxelIntersectionAttributes Attr = (FSparseVoxelIntersectionAttributes)0;
108 Записывает в Attr.HitT значение HitT
109 Возвращает Attr
```

<a id="sym-921940"></a>

## RAY_TRACING_ENTRY_CLOSEST_HIT

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 112 · function

```
RAY_TRACING_ENTRY_CLOSEST_HIT(SparseVoxelsClosestHitShader,FSparseVoxelPayload,Payload,FSparseVoxelIntersectionAttributes,Attributes)
```

AST · строки 112–121

```
116 Объявляет — FVoxelData VoxelData = GetVoxelData(PrimitiveIndex(), InstanceID());
118 Записывает в Payload.HitT[0] значение Attributes.HitT.x
119 Записывает в Payload.HitT[1] значение Attributes.HitT.y
120 Записывает в Payload.VoxelID значение PrimitiveIndex()
```

<a id="sym-921941"></a>

## RAY_TRACING_ENTRY_ANY_HIT

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 123 · function

```
RAY_TRACING_ENTRY_ANY_HIT(SparseVoxelsAnyHitShader,FSparseVoxelPayload,Payload,FSparseVoxelIntersectionAttributes,Attributes)
```

AST · строки 123–173

```
127 Объявляет — FVoxelData VoxelData = GetVoxelData(PrimitiveIndex(), InstanceID());
130 Записывает в Payload.HitT[0] значение Attributes.HitT.x
131 Записывает в Payload.HitT[1] значение Attributes.HitT.y
132 Записывает в Payload.VoxelID значение PrimitiveIndex()
134 Если (Payload.IsShadowRay())
136   Объявляет — float3 Transmittance = Payload.GetTransmittance();
138   Объявляет — float StepSize = GetShadowStepSize();
139   Объявляет — float HitSpan = Payload.HitT[1] - Payload.HitT[0];
140   Объявляет — int StepCount = max(HitSpan / StepSize, 1);
141   Записывает в StepSize значение HitSpan / StepCount
142   Объявляет — float MipLevel = 0.0;
144   Цикл — for (int StepIndex = 0; StepIndex < StepCount; ++StepIndex)
146     Объявляет — float MarchT = StepIndex * StepSize;
147     Объявляет — float3 ObjectPosition = ObjectRayOrigin() + ObjectRayDirection() * (Payload.HitT[0] + MarchT);
148     Ветка препроцессора — #if 1
149       Объявляет — float3 UVW = (ObjectPosition - GetObjectBoundsMin()) / (GetObjectBoundsMax() - GetObjectBoundsMin());
150       Объявляет — float3 Extinction = Texture3DSampleLevel(SparseVoxelUniformBuffer.ExtinctionTexture, SparseVoxelUniformBuffer.TextureSampler, UVW, MipLevel).rgb;
151       Ветка препроцессора — #else
152         Объявляет — float3 WorldPosition = mul(float4(ObjectPosition, 1.0), GetLocalToWorld()).xyz;
154         Объявляет — FVolumeSampleContext SampleContext = CreateVolumeSampleContext(ObjectPosition, WorldPosition, MipLevel);
155         Объявляет — float3 Extinction = SampleExtinction(SampleContext);
157     Обновляет Transmittance операцией *= с exp(-Extinction * StepSize)
160   Вызывает Payload.SetTransmittance(Transmittance)
163   Объявляет — float Epsilon = 1.0e-3;
164   Если (all(Transmittance < Epsilon))
166     Вызывает AcceptHitAndEndSearch()
168   Иначе
170     Вызывает IgnoreHit()
```

<a id="sym-921942"></a>

## RAY_TRACING_ENTRY_INTERSECTION

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 175 · function

```
RAY_TRACING_ENTRY_INTERSECTION(SparseVoxelsIntersectionShader)
```

AST · строки 175–188

```
177 Объявляет — FVoxelData VoxelData = GetVoxelData(PrimitiveIndex(), InstanceID());
178 Объявляет — FBox Box = GetVoxelBoundingBox(VoxelData, GetVolumeResolution(), GetObjectBoundsMin(), GetObjectBoundsMax());
181 Объявляет — float2 HitT = IntersectAABB(ObjectRayOrigin(), ObjectRayDirection(), RayTMin(), RayTCurrent(), Box.Min, Box.Max);
182 Если (HitT.y > HitT.x)
184   Объявляет — uint HitKind = 0;
185   Объявляет — FSparseVoxelIntersectionAttributes IntersectionAttributes = CreateVolumeIntersectionAttributes(HitT);
186   Вызывает ReportHit(HitT.x, HitKind, IntersectionAttributes)
```

<a id="sym-921943"></a>

## RAY_TRACING_ENTRY_MISS

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 190 · function

```
RAY_TRACING_ENTRY_MISS(SparseVoxelsMissShader,FSparseVoxelPayload,Payload)
```

Передаёт управление Payload.SetMiss без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 190–194

```
193 Вызывает Payload.SetMiss()
```

<a id="sym-921944"></a>

## CreateVolumeRay

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 213 · function

```
FRayDesc CreateVolumeRay(float3 Origin,float3 Direction,float TMin,float TMax)
```

AST · строки 213–227

```
220 Объявляет — FRayDesc Ray;
221 Записывает в Ray.Origin значение Origin
222 Записывает в Ray.Direction значение Direction
223 Записывает в Ray.TMin значение TMin
224 Записывает в Ray.TMax значение TMax
226 Возвращает Ray
```

<a id="sym-921945"></a>

## TraceVolumeRay

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 229 · function

```
void TraceVolumeRay(FRayDesc Ray,inout FSparseVoxelPayload Payload)
```

AST · строки 229–250

```
234 Объявляет — uint RayFlags = 0;
235 Объявляет — uint InstanceInclusionMask = 0xFF;
236 Объявляет — uint RayContributionToHitGroupIndex = 0;
237 Объявляет — uint MultiplierForGeometryContributionToHitGroupIndex = 0;
238 Объявляет — uint MissShaderIndex = 0;
240 Вызывает TraceRay( TLAS, RayFlags, InstanceInclusionMask, RayContributionToHitGroupIndex, MultiplierForGeometryContributionToHitGroupIndex, MissShaderIndex, Ray.GetNativeDesc(), Payload )
```

<a id="sym-921946"></a>

## TraceVolumeShadowRay

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 252 · function

```
void TraceVolumeShadowRay(FRayDesc Ray,inout FSparseVoxelPayload Payload)
```

AST · строки 252–259

```
257 Вызывает Payload.SetShadowRay()
258 Вызывает TraceVolumeRay(Ray, Payload)
```

<a id="sym-921947"></a>

## hsv2rgb

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 265 · function

```
float3 hsv2rgb(float h,float s,float v)
```

AST · строки 265–307

```
267 Записывает в h значение 360.0 * h
269 Объявляет — float C = v * s;
270 Объявляет — float X = C * (1 - abs((h / 60) % 2 - 1));
271 Объявляет — float m = v - C;
273 Объявляет — float3 RGB = 0;
274 Если (h >= 0 && h < 60)
276   Записывает в RGB.r значение C
277   Записывает в RGB.g значение X
279 Иначе
279   Если (h >= 60 && h < 120)
281     Записывает в RGB.r значение X
282     Записывает в RGB.g значение C
284   Иначе
284     Если (h >= 120 && h < 180)
286       Записывает в RGB.g значение C
287       Записывает в RGB.b значение X
289     Иначе
289       Если (h >= 180 && h < 240)
291         Записывает в RGB.g значение X
292         Записывает в RGB.b значение C
294       Иначе
294         Если (h >= 240 && h < 300)
296           Записывает в RGB.r значение X
297           Записывает в RGB.b значение C
299         Иначе
299           Если (h >= 300 && h < 360)
301             Записывает в RGB.r значение C
302             Записывает в RGB.b значение X
305 Обновляет RGB операцией += с m
306 Возвращает RGB
```

<a id="sym-921948"></a>

## GetVoxelDebugColor

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 309 · function

```
float3 GetVoxelDebugColor(uint VoxelID)
```

AST · строки 309–313

```
311 Объявляет — float Hue = (VoxelID % GetVolumeResolutionAtMip(MipLevel).x) / float(GetVolumeResolutionAtMip(MipLevel).x);
312 Возвращает hsv2rgb(Hue, 1.0, 1.0)
```

<a id="sym-921949"></a>

## GetVoxelDebugColor

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 315 · function

```
float3 GetVoxelDebugColor(uint3 VoxelIndex)
```

AST · строки 315–320

```
318 Объявляет — float Hue = float(Rand3DPCG32(VoxelIndex).x) / 0xFFFFFFFF;
319 Возвращает hsv2rgb(Hue, 1.0, 1.0)
```

<a id="sym-921950"></a>

## RAY_TRACING_ENTRY_RAYGEN

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 322 · function

```
RAY_TRACING_ENTRY_RAYGEN(SparseVoxelsRayGenerationShader1)
```

AST · строки 322–381

```
324 Объявляет — uint2 PixelCoord = DispatchRaysIndex().xy;
325 Если (any(PixelCoord.xy >= View.ViewSizeAndInvSize.xy))
327   Завершает вызов без значения
329 Обновляет PixelCoord операцией += с View.ViewRectMin.xy
332 Объявляет — float DeviceZ = SceneDepthTexture.Load(int3(PixelCoord, 0)).r;
333 Записывает в DeviceZ значение max(0.000000000001, DeviceZ)
336 Объявляет — float SceneDepth = min(ConvertFromDeviceZ(DeviceZ), GetMaxTraceDistance());
337 Записывает в DeviceZ значение ConvertToDeviceZ(SceneDepth)
339 Объявляет — float Jitter = bJitter ? InterleavedGradientNoise(PixelCoord, View.StateFrameIndexMod8) : 0.0;
343 Объявляет — float3 WorldRayOrigin = DFHackToFloat(DFFastSubtract(GetTranslatedWorldCameraPosFromView(PixelCoord + 0.5), PrimaryView.PreViewTranslation));
344 Объявляет — float3 WorldRayEnd = DFHackToFloat(SvPositionToWorld(float4(PixelCoord + 0.5, DeviceZ, 1)));
345 Объявляет — float3 WorldRayDirection = WorldRayEnd - WorldRayOrigin;
346 Объявляет — float WorldRayLength = length(WorldRayDirection);
348 Объявляет — float3 LocalRayOrigin = mul(float4(WorldRayOrigin, 1.0), GetWorldToLocal()).xyz;
349 Объявляет — float3 LocalRayEnd = mul(float4(WorldRayEnd, 1.0), GetWorldToLocal()).xyz;
350 Объявляет — float3 LocalRayDirection = LocalRayEnd - LocalRayOrigin;
351 Объявляет — float LocalRayLength = length(LocalRayDirection);
353 Объявляет — float3 LocalBoundsMin = GetLocalBoundsOrigin() - GetLocalBoundsExtent();
354 Объявляет — float3 LocalBoundsMax = GetLocalBoundsOrigin() + GetLocalBoundsExtent();
355 Объявляет — float2 HitT = LineBoxIntersect(LocalRayOrigin, LocalRayEnd, LocalBoundsMin, LocalBoundsMax);
357 Объявляет — float HitSpan = HitT.y - HitT.x;
358 Если (HitSpan > 0.0)
360   Объявляет — float3 WorldRayStart = WorldRayOrigin + WorldRayDirection * HitT.x;
361   Объявляет — float3 LocalRayStart = LocalRayOrigin + LocalRayDirection * HitT.x;
364   Обновляет WorldRayDirection операцией *= с rcp(WorldRayLength)
365   Обновляет LocalRayDirection операцией *= с rcp(LocalRayLength)
366   Обновляет LocalRayLength операцией *= с HitSpan
369   Обновляет LocalRayStart операцией += с LocalRayDirection * Jitter
372   Объявляет — FRayDesc Ray = CreateVolumeRay(WorldRayOrigin + WorldRayDirection * Jitter, WorldRayDirection, WorldRayLength * HitT.x, WorldRayLength * HitT.y);
373   Объявляет — FSparseVoxelPayload Payload = CreateSparseVoxelPayload();
374   Вызывает TraceVolumeShadowRay(Ray, Payload)
377   Объявляет — float3 Transmittance = Payload.GetTransmittance();
378   Объявляет — float3 Opacity = 1.0 - Transmittance;
379   Записывает в RWLightingTexture[PixelCoord] значение float4(Transmittance, Luminance(Opacity))
```

<a id="sym-921951"></a>

## GetVirtualShadowMapId

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 392 · function

```
uint GetVirtualShadowMapId()
```

AST · строки 392–395

```
394 Возвращает VirtualShadowMapId
```

<a id="sym-921952"></a>

## ComputeTransmittanceHardwareRayTracing

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 397 · function

```
float3 ComputeTransmittanceHardwareRayTracing(float3 Origin,float3 Direction,float TMin,float TMax)
```

AST · строки 397–409

```
405 Объявляет — FRayDesc ShadowRay = CreateVolumeRay(Origin, Direction, TMin, TMax);
406 Объявляет — FSparseVoxelPayload Payload = CreateSparseVoxelPayload();
407 Вызывает TraceVolumeShadowRay(ShadowRay, Payload)
408 Возвращает Payload.GetTransmittance()
```

<a id="sym-921953"></a>

## EvalAmbientOcclusion

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 411 · function

```
float EvalAmbientOcclusion(float3 WorldPosition)
```

AST · строки 411–414

```
413 Возвращает 1.0
```

<a id="sym-921954"></a>

## UseInscatteringVolume

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 417 · function

```
bool UseInscatteringVolume()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 417–420

```
419 Возвращает true
```

<a id="sym-921955"></a>

## GetIndirectLightingMode

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 426 · function

```
int GetIndirectLightingMode()
```

AST · строки 426–429

```
428 Возвращает INDIRECT_LIGHTING_MODE_OFF
```

<a id="sym-921956"></a>

## IsOfflineRender

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 431 · function

```
bool IsOfflineRender()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 431–434

```
433 Возвращает false
```

<a id="sym-921957"></a>

## GetFogInscatteringMode

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 440 · function

```
int GetFogInscatteringMode()
```

AST · строки 440–443

```
442 Возвращает FOG_INSCATTERING_MODE_LINEAR_APPROX
```

<a id="sym-921958"></a>

## DispatchRaysToVoxelIndex

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 448 · function

```
uint3 DispatchRaysToVoxelIndex(uint2 DispatchRaysIndex)
```

AST · строки 448–455

```
450 Объявляет — uint3 VolumeResolution = GetLightingCacheResolution();
451 Объявляет — uint3 VoxelIndex = uint3(DispatchRaysIndex.x, DispatchRaysIndex.y % LightingCacheResolution.y, DispatchRaysIndex.y / LightingCacheResolution.y);
454 Возвращает VoxelIndex
```

<a id="sym-921959"></a>

## RAY_TRACING_ENTRY_RAYGEN

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 459 · function

```
RAY_TRACING_ENTRY_RAYGEN(RenderLightingCacheWithPreshadingRGS)
```

AST · строки 459–517

```
461 Объявляет — uint3 VoxelIndex = DispatchRaysToVoxelIndex(DispatchRaysIndex().xy);
462 Если (any(VoxelIndex >= LightingCacheResolution))
464   Завершает вызов без значения
467 Объявляет — float3 UVW = (VoxelIndex + 0.5) / float3(LightingCacheResolution);
469 Объявляет — float3 LocalBoundsMin = GetLocalBoundsOrigin() - GetLocalBoundsExtent();
470 Объявляет — float3 LocalBoundsMax = GetLocalBoundsOrigin() + GetLocalBoundsExtent();
471 Объявляет — float3 LocalRayOrigin = UVW * GetLocalBoundsExtent() * 2.0 + LocalBoundsMin;
472 Объявляет — float3 WorldRayOrigin = mul(float4(LocalRayOrigin, 1.0), GetLocalToWorld()).xyz;
475 Объявляет — float MipLevel = 0.0f;
476 Объявляет — FVolumeSampleContext SampleContext = CreateVolumeSampleContext(LocalRayOrigin, WorldRayOrigin, MipLevel);
477 Объявляет — float3 Extinction = SampleExtinction(SampleContext);
478 Объявляет — float Epsilon = 1.0e-7;
479 Если (all(Extinction < Epsilon))
481   Ветка препроцессора — #if DIM_LIGHTING_CACHE_MODE == LIGHTING_CACHE_TRANSMITTANCE
482     Записывает в RWLightingCacheTexture[VoxelIndex] значение 1.0f
484     Ветка препроцессора — #elif DIM_LIGHTING_CACHE_MODE == LIGHTING_CACHE_INSCATTERING
485       Записывает в RWLightingCacheTexture[VoxelIndex] значение 0.0f
487   Завершает вызов без значения
490 Объявляет — const FDeferredLightData LightData = InitDeferredLightFromUniforms(LightType, VolumetricScatteringIntensity);
491 Ветка препроцессора — #if DIM_LIGHTING_CACHE_MODE == LIGHTING_CACHE_TRANSMITTANCE
492   Объявляет — float3 L = LightData.Direction;
493   Объявляет — float3 ToLight = L * GetMaxShadowTraceDistance();
494   Если (LightType != LIGHT_TYPE_DIRECTIONAL)
497     Объявляет — float3 TranslatedWorldPosition = DFFastToTranslatedWorld(WorldRayOrigin, PrimaryView.PreViewTranslation);
498     Вызывает GetLocalLightAttenuation(TranslatedWorldPosition, LightData, ToLight, L)
500     Если (LightData.bRectLight)
502       Объявляет — FRect Rect = GetRect(ToLight, LightData);
504     Иначе
506       Объявляет — FCapsuleLight Capsule = GetCapsule(ToLight, LightData);
510   Объявляет — float3 Transmittance = ComputeTransmittance(WorldRayOrigin, ToLight, MaxStepCount);
511   Записывает в RWLightingCacheTexture[VoxelIndex] значение Transmittance
513   Ветка препроцессора — #elif DIM_LIGHTING_CACHE_MODE == LIGHTING_CACHE_INSCATTERING
514     Объявляет — float3 Inscattering = ComputeInscattering(WorldRayOrigin, LightData, LightType, MaxStepCount, CalcShadowBias(), bApplyShadowTransmittance);
515     Обновляет RWLightingCacheTexture[VoxelIndex] операцией += с Inscattering * View.PreExposure
```

<a id="sym-921960"></a>

## RAY_TRACING_ENTRY_RAYGEN

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesHardwareRayTracing.usf, строка 519 · function

```
RAY_TRACING_ENTRY_RAYGEN(RenderSingleScatteringWithPreshadingRGS)
```

AST · строки 519–634

```
521 Объявляет — float3 Radiance = 0.0;
522 Объявляет — float3 Transmittance = 1.0;
526 Объявляет — uint2 PixelCoord = DispatchRaysIndex().xy;
527 Если (any(PixelCoord.xy >= View.ViewSizeAndInvSize.xy))
529   Завершает вызов без значения
531 Обновляет PixelCoord операцией += с View.ViewRectMin.xy
534 Объявляет — float DeviceZ = SceneDepthTexture.Load(int3(PixelCoord, 0)).r;
535 Записывает в DeviceZ значение max(0.000000000001, DeviceZ)
538 Объявляет — float SceneDepth = min(ConvertFromDeviceZ(DeviceZ), GetMaxTraceDistance());
539 Записывает в DeviceZ значение ConvertToDeviceZ(SceneDepth)
541 Объявляет — float Jitter = bJitter ? InterleavedGradientNoise(PixelCoord, View.StateFrameIndexMod8) : 0.0;
545 Объявляет — float3 WorldRayOrigin = DFHackToFloat(DFFastSubtract(GetTranslatedWorldCameraPosFromView(PixelCoord + 0.5), PrimaryView.PreViewTranslation));
546 Объявляет — float3 WorldRayEnd = DFHackToFloat(SvPositionToWorld(float4(PixelCoord + 0.5, DeviceZ, 1)));
547 Объявляет — float3 WorldRayDirection = WorldRayEnd - WorldRayOrigin;
548 Объявляет — float WorldRayLength = length(WorldRayDirection);
549 Обновляет WorldRayDirection операцией /= с WorldRayLength
551 Объявляет — float3 LocalRayOrigin = mul(float4(WorldRayOrigin, 1.0), GetWorldToLocal()).xyz;
552 Объявляет — float3 LocalRayEnd = mul(float4(WorldRayEnd, 1.0), GetWorldToLocal()).xyz;
553 Объявляет — float3 LocalRayDirection = LocalRayEnd - LocalRayOrigin;
554 Объявляет — float LocalRayLength = length(LocalRayDirection);
555 Обновляет LocalRayDirection операцией /= с LocalRayLength
557 Объявляет — float3 LocalBoundsMin = GetLocalBoundsOrigin() - GetLocalBoundsExtent();
558 Объявляет — float3 LocalBoundsMax = GetLocalBoundsOrigin() + GetLocalBoundsExtent();
561 Объявляет — float2 BoundingHitT = IntersectAABB(LocalRayOrigin, LocalRayDirection, 0.0, LocalRayLength, LocalBoundsMin, LocalBoundsMax);
562 Объявляет — bool bIntersectsVolume = (BoundingHitT.y - BoundingHitT.x > 0.0);
563 Если (!bIntersectsVolume)
565   Завершает вызов без значения
569 Объявляет — FRayDesc Ray = CreateVolumeRay(WorldRayOrigin, WorldRayDirection, BoundingHitT.x, BoundingHitT.y);
571 Объявляет — FSparseVoxelPayload Payload = CreateSparseVoxelPayload();
572 Вызывает TraceVolumeRay(Ray, Payload)
574 Объявляет — float HitSpan = Payload.HitT[1] - Payload.HitT[0];
575 Цикл с условием — while (Payload.IsHit() && Luminance(Transmittance) > 0.001)
577   Объявляет — FRayMarchingContext RayMarchingContext = CreateRayMarchingContext( // Local-space LocalRayOrigin, LocalRayDirection, Payload.HitT[0], Payload.HitT[1], // World-space WorldRayOrigin, WorldRayDirection, // Ray-step attributes Jitter, GetStepSize(), MaxStepCount, bApplyEmissionAndTransmittance, bApplyDirectLighting, DIM_APPLY_SHADOW_TRANSMITTANCE );
595   Объявляет — const FDeferredLightData LightData = InitDeferredLightFromUniforms(LightType, VolumetricScatteringIntensity);
596   Объявляет — uint StepCount = CalcStepCount(RayMarchingContext);
598   Объявляет — float ScatterHitT = Payload.HitT[1];
599   Вызывает RayMarchSingleScattering( RayMarchingContext, LightData, LightType, StepCount, ScatterHitT, Radiance, Transmittance )
610   Ветка препроцессора — #if DEBUG_VISUALIZATION
611     Объявляет — FVoxelData VoxelData = GetVoxelData(Payload.VoxelID, 0);
612     Если (View.GeneralPurposeTweak == 0)
615       Объявляет — float3 Extinction = 0.02 * (1.0 - GetVoxelDebugColor(VoxelData.VoxelIndex));
616       Обновляет Transmittance операцией *= с exp(-Extinction * HitSpan)
617       Если (!bApplyDirectLighting)
619         Объявляет — float3 Emission = 0.002 * GetVoxelDebugColor(VoxelData.VoxelIndex);
620         Обновляет Radiance операцией += с Emission * HitSpan * Transmittance
626   Записывает в Ray значение CreateVolumeRay(WorldRayOrigin, WorldRayDirection, Payload.HitT[1] + 0.001, BoundingHitT.y)
627   Записывает в Payload значение CreateSparseVoxelPayload()
628   Вызывает TraceVolumeRay(Ray, Payload)
629   Записывает в HitSpan значение Payload.HitT[1] - Payload.HitT[0]
633 Обновляет RWLightingTexture[PixelCoord] операцией += с float4(Radiance * View.PreExposure, Luminance(Transmittance))
```

<a id="sym-921961"></a>

## InitDeferredLightFromUniforms

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLightingUtils.ush, строка 8 · function

```
FDeferredLightData InitDeferredLightFromUniforms(uint LightType,float VolumetricScatteringIntensity)
```

AST · строки 8–14

```
10 Объявляет — FDeferredLightData DeferredLightData = InitDeferredLightFromUniforms(LightType);
11 Обновляет DeferredLightData.Color операцией *= с VolumetricScatteringIntensity
13 Возвращает DeferredLightData
```

<a id="sym-921962"></a>

## GetDispatchSize

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingGlobalPipeline.usf, строка 44 · function

```
int2 GetDispatchSize()
```

AST · строки 44–47

```
46 Возвращает ceil(View.ViewSizeAndInvSize.xy / float(DownsampleFactor))
```

<a id="sym-921963"></a>

## GetVirtualShadowMapId

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 92 · function

```
uint GetVirtualShadowMapId()
```

AST · строки 92–95

```
94 Возвращает VirtualShadowMapId
```

<a id="sym-921964"></a>

## GetPrimitiveData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 167 · function

```
FPrimitiveSceneData GetPrimitiveData(FMaterialVertexParameters Parameters)
```

Возвращает результат GetPrimitiveData с аргументами Parameters, LocalToWorld, WorldToLocal, LocalBoundsOrigin, LocalBoundsExtent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает GetPrimitiveData(Parameters, LocalToWorld, WorldToLocal, LocalBoundsOrigin, LocalBoundsExtent)
```

<a id="sym-921965"></a>

## GetPrimitiveData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 172 · function

```
FPrimitiveSceneData GetPrimitiveData(FMaterialPixelParameters Parameters)
```

Возвращает результат GetPrimitiveData с аргументами Parameters, LocalToWorld, WorldToLocal, LocalBoundsOrigin, LocalBoundsExtent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает GetPrimitiveData(Parameters, LocalToWorld, WorldToLocal, LocalBoundsOrigin, LocalBoundsExtent)
```

<a id="sym-921966"></a>

## GetLocalToWorld

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 177 · function

```
float4x4 GetLocalToWorld()
```

AST · строки 177–180

```
179 Возвращает LocalToWorld
```

<a id="sym-921967"></a>

## GetWorldToLocal

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 182 · function

```
float4x4 GetWorldToLocal()
```

AST · строки 182–185

```
184 Возвращает WorldToLocal
```

<a id="sym-921968"></a>

## GetLocalBoundsOrigin

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 187 · function

```
float3 GetLocalBoundsOrigin()
```

AST · строки 187–190

```
189 Возвращает LocalBoundsOrigin
```

<a id="sym-921969"></a>

## GetLocalBoundsExtent

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 192 · function

```
float3 GetLocalBoundsExtent()
```

AST · строки 192–195

```
194 Возвращает LocalBoundsExtent
```

<a id="sym-921970"></a>

## GetVolumeResolution

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 197 · function

```
int3 GetVolumeResolution()
```

AST · строки 197–200

```
199 Возвращает VoxelResolution
```

<a id="sym-921971"></a>

## GetStepSize

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 202 · function

```
float GetStepSize()
```

AST · строки 202–205

```
204 Возвращает StepSize
```

<a id="sym-921972"></a>

## GetShadowStepSize

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 207 · function

```
float GetShadowStepSize()
```

AST · строки 207–210

```
209 Возвращает ShadowStepSize
```

<a id="sym-921973"></a>

## GetStepFactor

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 212 · function

```
float GetStepFactor()
```

AST · строки 212–215

```
214 Возвращает StepFactor
```

<a id="sym-921974"></a>

## GetShadowStepFactor

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 217 · function

```
float GetShadowStepFactor()
```

AST · строки 217–220

```
219 Возвращает ShadowStepFactor
```

<a id="sym-921975"></a>

## GetMaxTraceDistance

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 222 · function

```
float GetMaxTraceDistance()
```

AST · строки 222–225

```
224 Возвращает MaxTraceDistance
```

<a id="sym-921976"></a>

## GetMaxShadowTraceDistance

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 227 · function

```
float GetMaxShadowTraceDistance()
```

AST · строки 227–230

```
229 Возвращает MaxShadowTraceDistance
```

<a id="sym-921977"></a>

## GetStochasticFilteringMode

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 232 · function

```
int GetStochasticFilteringMode()
```

AST · строки 232–235

```
234 Возвращает StochasticFilteringMode
```

<a id="sym-921978"></a>

## ShouldApplyHeightFog

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 237 · function

```
int ShouldApplyHeightFog()
```

AST · строки 237–240

```
239 Возвращает bApplyHeightFog
```

<a id="sym-921979"></a>

## ShouldApplyVolumetricFog

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 242 · function

```
int ShouldApplyVolumetricFog()
```

AST · строки 242–245

```
244 Возвращает bApplyVolumetricFog
```

<a id="sym-921980"></a>

## GetIndirectInscatteringFactor

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 247 · function

```
float GetIndirectInscatteringFactor()
```

AST · строки 247–250

```
249 Возвращает IndirectInscatteringFactor
```

<a id="sym-921981"></a>

## CreateVolumeSampleContext

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 258 · function

```
FVolumeSampleContext CreateVolumeSampleContext(float3 LocalPosition,float3 WorldPosition,float3 WorldPosition_DDX,float3 WorldPosition_DDY,float MipLevel)
```

AST · строки 258–287

```
266 Записывает в ResolvedView значение ResolveView()
268 Объявляет — FVolumeSampleContext VolumeSampleContext;
269 Записывает в VolumeSampleContext.MaterialParameters значение MakeInitializedMaterialPixelParameters()
270 Записывает в VolumeSampleContext.MaterialParameters.LWCData значение MakeMaterialLWCData(VolumeSampleContext.MaterialParameters)
272 Записывает в VolumeSampleContext.MaterialParameters.AbsoluteWorldPosition значение DFPromote(WorldPosition)
273 Записывает в VolumeSampleContext.MaterialParameters.LWCData.AbsoluteWorldPosition значение WSPromote(WorldPosition)
275 Записывает в VolumeSampleContext.MaterialParameters.LWCData.LocalToWorld значение WSPromote(GetLocalToWorld())
276 Записывает в VolumeSampleContext.MaterialParameters.LWCData.WorldToLocal значение WSPromoteInverse(GetWorldToLocal())
278 Ветка препроцессора — #if USE_ANALYTIC_DERIVATIVES
279   Записывает в VolumeSampleContext.MaterialParameters.WorldPosition_DDX значение WorldPosition_DDX
280   Записывает в VolumeSampleContext.MaterialParameters.WorldPosition_DDY значение WorldPosition_DDY
281   Вызывает CalcPixelMaterialInputsAnalyticDerivatives(VolumeSampleContext.MaterialParameters, VolumeSampleContext.PixelMaterialInputs)
282   Ветка препроцессора — #else
283     Вызывает CalcPixelMaterialInputs(VolumeSampleContext.MaterialParameters, VolumeSampleContext.PixelMaterialInputs)
286 Возвращает VolumeSampleContext
```

<a id="sym-921982"></a>

## CreateVolumeSampleContext

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 289 · function

```
FVolumeSampleContext CreateVolumeSampleContext(float3 LocalPosition,float3 WorldPosition,float MipLevel)
```

AST · строки 289–301

```
291 Объявляет — float3 WorldPosition_DDX = 0.0;
292 Объявляет — float3 WorldPosition_DDY = 0.0;
294 Возвращает CreateVolumeSampleContext( LocalPosition, WorldPosition, WorldPosition_DDX, WorldPosition_DDY, MipLevel )
```

<a id="sym-921983"></a>

## CreateVolumeSampleContext

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 303 · function

```
FVolumeSampleContext CreateVolumeSampleContext(float3 LocalPosition,float3 WorldPosition,float3 FilterWidth,float MipLevel,float Rand,int StochasticFilteringMode)
```

AST · строки 303–325

```
310 Если (StochasticFilteringMode == STOCHASTIC_FILTERING_CONSTANT)
312   Записывает в LocalPosition значение StochasticFilteringConstant(LocalPosition, Rand)
314 Иначе
314   Если (StochasticFilteringMode == STOCHASTIC_FILTERING_TRILINEAR)
316     Записывает в LocalPosition значение StochasticFilteringTrilinear(LocalPosition, Rand)
318   Иначе
318     Если (StochasticFilteringMode == STOCHASTIC_FILTERING_TRICUBIC)
320       Записывает в LocalPosition значение StochasticFilteringTricubic(LocalPosition, Rand)
323 Записывает в WorldPosition значение mul(float4(LocalPosition, 1.0), GetLocalToWorld()).xyz
324 Возвращает CreateVolumeSampleContext(LocalPosition, WorldPosition, MipLevel)
```

<a id="sym-921984"></a>

## SampleExtinction

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 327 · function

```
float3 SampleExtinction(inout FVolumeSampleContext Context)
```

AST · строки 327–331

```
329 Объявляет — float3 Extinction = SampleExtinctionCoefficients(Context.PixelMaterialInputs);
330 Возвращает Extinction
```

<a id="sym-921985"></a>

## SampleEmission

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 333 · function

```
float3 SampleEmission(inout FVolumeSampleContext Context)
```

AST · строки 333–337

```
335 Объявляет — float3 Emission = SampleEmissive(Context.PixelMaterialInputs);
336 Возвращает Emission
```

<a id="sym-921986"></a>

## SampleAlbedo

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 339 · function

```
float3 SampleAlbedo(inout FVolumeSampleContext Context)
```

AST · строки 339–343

```
341 Объявляет — float3 Albedo = SampleAlbedo(Context.PixelMaterialInputs);
342 Возвращает Albedo
```

<a id="sym-921987"></a>

## EvalAmbientOcclusion

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 348 · function

```
float EvalAmbientOcclusion(float3 WorldPosition)
```

AST · строки 348–360

```
350 Объявляет — float3 LocalPosition = mul(float4(WorldPosition, 1.0), GetWorldToLocal()).xyz;
351 Объявляет — float3 LocalBoundsMin = GetLocalBoundsOrigin() - GetLocalBoundsExtent();
352 Объявляет — float3 UVW = saturate((LocalPosition - LocalBoundsMin) / (2.0 * GetLocalBoundsExtent()));
353 Объявляет — float MipLevel = 0;
355 Возвращает Texture3DSampleLevel( AmbientOcclusionTexture, View.SharedTrilinearClampedSampler, UVW, MipLevel).r
```

<a id="sym-921988"></a>

## UseInscatteringVolume

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 372 · function

```
bool UseInscatteringVolume()
```

AST · строки 372–379

```
374 Ветка препроцессора — #if HV_SCALABILITY_MODE == HV_SCALABILITY_MODE_CINEMATIC
375   Возвращает bUseLightingCacheForInscattering
376   Ветка препроцессора — #else
377     Возвращает true
```

<a id="sym-921989"></a>

## GetIndirectLightingMode

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 385 · function

```
int GetIndirectLightingMode()
```

AST · строки 385–394

```
387 Ветка препроцессора — #if HV_SCALABILITY_MODE == HV_SCALABILITY_MODE_CINEMATIC
388   Возвращает IndirectLightingMode
389   Ветка препроцессора — #elif HV_SCALABILITY_MODE == HV_SCALABILITY_MODE_EPIC
390     Возвращает INDIRECT_LIGHTING_MODE_LIGHTING_CACHE
391     Ветка препроцессора — #else
392       Возвращает INDIRECT_LIGHTING_MODE_OFF
```

<a id="sym-921990"></a>

## ShouldWriteVelocity

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 396 · function

```
bool ShouldWriteVelocity()
```

AST · строки 396–403

```
398 Ветка препроцессора — #if HV_SCALABILITY_MODE == HV_SCALABILITY_MODE_CINEMATIC
399   Возвращает DIM_WRITE_VELOCITY == 1
400   Ветка препроцессора — #else
401     Возвращает false
```

<a id="sym-921991"></a>

## IsOfflineRender

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 405 · function

```
bool IsOfflineRender()
```

AST · строки 405–412

```
407 Ветка препроцессора — #if HV_SCALABILITY_MODE == HV_SCALABILITY_MODE_CINEMATIC
408   Возвращает bIsOfflineRender
409   Ветка препроцессора — #else
410     Возвращает false
```

<a id="sym-921992"></a>

## GetFogInscatteringMode

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 418 · function

```
int GetFogInscatteringMode()
```

AST · строки 418–425

```
420 Ветка препроцессора — #if HV_SCALABILITY_MODE == HV_SCALABILITY_MODE_CINEMATIC
421   Возвращает FogInscatteringMode
422   Ветка препроцессора — #else
423     Возвращает FOG_INSCATTERING_MODE_LINEAR_APPROX
```

<a id="sym-921993"></a>

## UseExistenceMask

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 433 · function

```
bool UseExistenceMask()
```

AST · строки 433–440

```
435 Ветка препроцессора — #if HV_SCALABILITY_MODE == HV_SCALABILITY_MODE_CINEMATIC
436   Возвращает bUseExistenceMask
437   Ветка препроцессора — #else
438     Возвращает false
```

<a id="sym-921994"></a>

## GetLocalLightAttenuation

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 512 · prototype

```
GetLocalLightAttenuation(TranslatedWorldPosition,LightData,ToLight,L)
```

Вхождение вызова · строки 512–512

```
512 В теле другой функции вызывается GetLocalLightAttenuation(TranslatedWorldPosition, LightData, ToLight, L). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-921995"></a>

## GetDownsampledResolution

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 533 · function

```
int2 GetDownsampledResolution(int2 Resolution,int Factor)
```

AST · строки 533–536

```
535 Возвращает (Resolution + Factor - 1) / Factor
```

<a id="sym-921996"></a>

## GetScaledViewRect

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 538 · function

```
int2 GetScaledViewRect()
```

Возвращает результат GetDownsampledResolution с аргументами View.ViewSizeAndInvSize.xy, DownsampleFactor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 538–541

```
540 Возвращает GetDownsampledResolution(View.ViewSizeAndInvSize.xy, DownsampleFactor)
```

<a id="sym-921997"></a>

## RayMarchSingleScatteringAdaptive

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 545 · function

```
void RayMarchSingleScatteringAdaptive(inout FRayMarchingContext RayMarchingContext,inout FAVSM_Sampler4 TransmittanceSampler,uint StepCount,inout float3 Radiance,inout float3 Transmittance)
```

AST · строки 545–637

```
553 Объявляет — FAVSMSampleData SampleData = AVSM_Sampler4_GetSampleData0(TransmittanceSampler, 0);
555 Объявляет — float WorldRayTMin = max(RayMarchingContext.LocalRayTMin * RayMarchingContext.LocalToWorldScale, SampleData.X);
556 Записывает в SampleData значение AVSM_CreateSampleData(WorldRayTMin, AVSM_Sampler4_Eval(TransmittanceSampler, WorldRayTMin))
558 Объявляет — float WorldShadowBias = CalcShadowBias();
559 Объявляет — FAVSMSampleData PrevSampleData = AVSM_CreateSampleData(SampleData.X - WorldShadowBias, SampleData.Tau);
561 Объявляет — FAVSMSampleData LastSampleData = AVSM_Sampler4_Last(TransmittanceSampler);
567 Обновляет StepCount операцией *= с (SampleData.Tau - LastSampleData.Tau)
568 Цикл — for (uint StepIndex = 0; StepIndex < StepCount; ++StepIndex)
570   Объявляет — float StepSize = (SampleData.X - PrevSampleData.X) / RayMarchingContext.LocalToWorldScale;
571   Объявляет — float WorldHitT = SampleData.X;
572   Объявляет — float LocalHitT = WorldHitT / RayMarchingContext.LocalToWorldScale;
574   Объявляет — float3 LocalPosition = RayMarchingContext.LocalRayOrigin + RayMarchingContext.LocalRayDirection * LocalHitT;
575   Объявляет — float3 WorldPosition = RayMarchingContext.WorldRayOrigin + RayMarchingContext.WorldRayDirection * WorldHitT;
576   Объявляет — FVolumeSampleContext SampleContext = CreateVolumeSampleContext(LocalPosition, WorldPosition, RayMarchingContext.MipLevel);
579   Записывает в Transmittance значение PrevSampleData.Tau
582   Если (RayMarchingContext.bApplyEmissionAndTransmittance)
584     Объявляет — float3 Emission = SampleEmission(SampleContext);
585     Обновляет Radiance операцией += с Emission * StepSize * Transmittance
589   Объявляет — float3 Extinction = SampleExtinction(SampleContext);
590   Если (RayMarchingContext.bApplyDirectLighting && (any(Extinction > 0)))
592     Объявляет — float3 RadianceSample = 0;
595     Объявляет — float3 Albedo = SampleAlbedo(SampleContext);
596     Если (any(Albedo > 0.0))
599       Объявляет — float3 LocalBoundsMin = GetLocalBoundsOrigin() - GetLocalBoundsExtent();
600       Объявляет — float3 UVW = saturate((LocalPosition - LocalBoundsMin) / (2.0 * GetLocalBoundsExtent()));
601       Объявляет — float3 Inscattering = SampleLightingCache(UVW, 0) * View.OneOverPreExposure;
604       Объявляет — float3 ScatteringCoefficient = Albedo * Extinction;
605       Объявляет — float IsotropicPhase = 1.0 / (4.0 * PI);
606       Записывает в RadianceSample значение Inscattering * ScatteringCoefficient * IsotropicPhase * Transmittance * StepSize
609     Обновляет Radiance операцией += с RadianceSample
612   Объявляет — float Epsilon = 1.0e-7;
613   Если (all(Transmittance < Epsilon))
615     Записывает в Transmittance значение 0.0
616     Выходит из ближайшего цикла или switch — break;
619   Записывает в PrevSampleData значение SampleData
620   Объявляет — float DeltaTau = rcp(StepCount);
621   Записывает в SampleData значение AVSM_Sampler4_EvalInverse(TransmittanceSampler, SampleData.Tau - DeltaTau)
624   Если (SampleData.X - PrevSampleData.X < WorldShadowBias)
626     Записывает в SampleData.X значение PrevSampleData.X + WorldShadowBias
627     Записывает в SampleData.Tau значение AVSM_Sampler4_Eval(TransmittanceSampler, SampleData.X)
631   Объявляет — float WorldRayTMax = RayMarchingContext.LocalRayTMax * RayMarchingContext.LocalToWorldScale;
632   Если (SampleData.X > WorldRayTMax)
634     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-921998"></a>

## RenderSingleScatteringWithLiveShading

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 641 · function

```
void RenderSingleScatteringWithLiveShading(uint2 DispatchThreadId)
```

AST · строки 641–881

```
645 Объявляет — FDebugOutput DebugOutput = (FDebugOutput)0;
648 Если (any(DispatchThreadId.xy >= GetScaledViewRect()))
650   Завершает вызов без значения
653 Объявляет — uint LinearIndex = DispatchThreadId.y * GroupCount.x * THREADGROUP_SIZE_2D + DispatchThreadId.x;
654 Объявляет — uint2 ViewPixelCoord = DispatchThreadId.xy * DownsampleFactor + View.ViewRectMin.xy;
655 Объявляет — uint2 PixelCoord = DispatchThreadId.xy + View.ViewRectMin.xy / DownsampleFactor;
663 Объявляет — float3 Radiance = 0.0;
664 Объявляет — float PrevTransmittance = RWLightingTexture[PixelCoord].a;
665 Объявляет — float PrevOpacity = Luminance(1.0 - PrevTransmittance);
667 Объявляет — FBeerShadowMapData BeerShadowMapData = InitializeBeerShadowMapData(PrevTransmittance, GetMaxTraceDistance());
670 Объявляет — float DeviceZ = SceneDepthTexture.Load(int3(ViewPixelCoord, 0)).r;
671 Записывает в DeviceZ значение max(0.000000000001, DeviceZ)
674 Объявляет — float SceneDepth = min(ConvertFromDeviceZ(DeviceZ), GetMaxTraceDistance());
675 Записывает в DeviceZ значение ConvertToDeviceZ(SceneDepth)
677 Объявляет — float Jitter = bJitter ? BlueNoiseScalar(ViewPixelCoord, View.StateFrameIndexMod8) : 0.0;
678 Объявляет — float2 ScreenJitter = IsOfflineRender() ? BlueNoiseVec2(ViewPixelCoord, View.StateFrameIndex) : View.TemporalAAJitter.xy;
682 Объявляет — float3 WorldRayOrigin = DFHackToFloat(DFFastSubtract(GetTranslatedWorldCameraPosFromView(ViewPixelCoord + ScreenJitter), PrimaryView.PreViewTranslation));
683 Объявляет — float3 WorldRayEnd = DFHackToFloat(SvPositionToWorld(float4(ViewPixelCoord + ScreenJitter, DeviceZ, 1)));
684 Объявляет — float3 WorldRayDirection = WorldRayEnd - WorldRayOrigin;
685 Объявляет — float WorldRayLength = length(WorldRayDirection);
686 Обновляет WorldRayDirection операцией /= с WorldRayLength
689 Объявляет — float3 WorldRayEnd_DDX = DFHackToFloat(SvPositionToWorld(float4(ViewPixelCoord + ScreenJitter + float2(1.0, 0.0), DeviceZ, 1)));
690 Объявляет — float3 WorldRayDirection_DDX = normalize(WorldRayEnd_DDX - WorldRayOrigin);
691 Объявляет — float3 WorldRayEnd_DDY = DFHackToFloat(SvPositionToWorld(float4(ViewPixelCoord + ScreenJitter + float2(0.0, 1.0), DeviceZ, 1)));
692 Объявляет — float3 WorldRayDirection_DDY = normalize(WorldRayEnd_DDY - WorldRayOrigin);
694 Объявляет — float3 LocalRayOrigin = mul(float4(WorldRayOrigin, 1.0), WorldToLocal).xyz;
695 Объявляет — float3 LocalRayEnd = mul(float4(WorldRayEnd, 1.0), WorldToLocal).xyz;
696 Объявляет — float3 LocalRayDirection = LocalRayEnd - LocalRayOrigin;
697 Объявляет — float LocalRayLength = length(LocalRayDirection);
698 Обновляет LocalRayDirection операцией /= с LocalRayLength
700 Объявляет — float3 LocalRayEnd_DDX = mul(float4(WorldRayEnd_DDX, 1.0), WorldToLocal).xyz;
701 Объявляет — float3 LocalRayDirection_DDX = normalize(LocalRayEnd_DDX - LocalRayOrigin);
702 Объявляет — float3 LocalRayEnd_DDY = mul(float4(WorldRayEnd_DDY, 1.0), WorldToLocal).xyz;
703 Объявляет — float3 LocalRayDirection_DDY = normalize(LocalRayEnd_DDY - LocalRayOrigin);
705 Объявляет — float3 LocalBoundsMin = LocalBoundsOrigin - LocalBoundsExtent;
706 Объявляет — float3 LocalBoundsMax = LocalBoundsOrigin + LocalBoundsExtent;
709 Объявляет — float2 HitT = IntersectAABB(LocalRayOrigin, LocalRayDirection, 0.0, LocalRayLength, LocalBoundsMin, LocalBoundsMax);
710 Объявляет — float HitSpan = HitT.y - HitT.x;
711 Если (HitSpan > 0.0)
714   Объявляет — FRayMarchingContext RayMarchingContext = CreateRayMarchingContext( // Local-space LocalRayOrigin, LocalRayDirection, LocalRayDirection_DDX, LocalRayDirection_DDY, HitT.x, HitT.y, // World-space WorldRayOrigin, WorldRayDirection, WorldRayDirection_DDX, WorldRayDirection_DDY, // Ray-step attributes Jitter, CalcStepSize(LocalRayDirection), MaxStepCount, bApplyEmissionAndTransmittance, bApplyDirectLighting, bApplyShadowTransmittance );
736   Записывает в RayMarchingContext.RandSequence значение RandomSequenceCreate(LinearIndex, View.StateFrameIndex)
738   Объявляет — const FDeferredLightData LightData = InitDeferredLightFromUniforms(LightType, VolumetricScatteringIntensity);
739   Объявляет — uint StepCount = CalcStepCount(RayMarchingContext);
741   Объявляет — float ScatterHitT = HitT.y;
743   Объявляет — float3 Transmittance = float3(PrevTransmittance, PrevTransmittance, PrevTransmittance);
745   Ветка препроцессора — #if USE_CAMERA_AVSM
746     Объявляет — FAdaptiveVolumetricShadowMap GlobalTransmittanceMap = GetAdaptiveVolumetricShadowMapForCamera();
747     Если (GlobalTransmittanceMap.bIsEmpty)
749       Завершает вызов без значения
753     Объявляет — float MidpointT = (HitT.x + HitT.y) * 0.5;
754     Объявляет — float3 WorldPosition = RayMarchingContext.WorldRayOrigin + RayMarchingContext.WorldRayDirection * MidpointT;
755     Объявляет — float3 TranslatedWorldPosition = DFHackToFloat(DFFastAdd(WorldPosition, PrimaryView.PreViewTranslation));
757     Объявляет — int Face = 0;
758     Объявляет — float2 Pixel = 0;
759     Объявляет — float DepthOffset = 0;
760     Если (!AVSM_PixelAndDepth(GlobalTransmittanceMap, Face, TranslatedWorldPosition, Pixel, DepthOffset))
762       Завершает вызов без значения
765     Объявляет — FAVSM_Sampler4 TransmittanceSampler = AVSM_Sampler4_Create(GlobalTransmittanceMap, Face, Pixel, DepthOffset);
767     Ветка препроцессора — #if ADAPTIVE_MARCH
768       Записывает в StepCount значение View.GeneralPurposeTweak2
769       Вызывает RayMarchSingleScatteringAdaptive( RayMarchingContext, TransmittanceSampler, StepCount, Radiance, Transmittance )
776       Ветка препроцессора — #elif REFERENCE_FAST_PATH
777         Вызывает RayMarchSingleScatteringReferenceFastPath( RayMarchingContext, TransmittanceSampler, StepCount, Radiance, Transmittance )
784         Ветка препроцессора — #else
785           Вызывает RayMarchSingleScattering( RayMarchingContext, TransmittanceSampler, LightData, LightType, StepCount, ScatterHitT, Radiance, Transmittance )
798     Записывает в Transmittance значение AVSM_Sampler4_Eval(TransmittanceSampler, WorldRayLength)
800     Ветка препроцессора — #else
809       Вызывает RayMarchSingleScattering( RayMarchingContext, LightData, LightType, StepCount, ScatterHitT, Radiance, Transmittance )
822   Ветка препроцессора — #if SUPPORT_PRIMITIVE_ALPHA_HOLDOUT
823     Если (bHoldout && View.bPrimitiveAlphaHoldoutEnabled)
825       Обновляет Radiance операцией *= с 0
828   Обновляет RWLightingTexture[PixelCoord].rgb операцией += с Radiance * View.PreExposure
830   Если (bApplyEmissionAndTransmittance)
832     Объявляет — float Opacity = Luminance(1.0 - Transmittance);
833     Записывает в RWLightingTexture[PixelCoord].a значение Luminance(Transmittance)
835     Ветка препроцессора — #if SUPPORT_PRIMITIVE_ALPHA_HOLDOUT
836       Если (bHoldout && View.bPrimitiveAlphaHoldoutEnabled)
838         Обновляет RWHoldoutTexture[PixelCoord] операцией += с Luminance(PrevTransmittance) - Luminance(Transmittance)
842     Если (ShouldWriteVelocity())
844       Объявляет — bool bWriteVelocityLocal = (ScatterHitT < HitT.y) && (PrevOpacity < 0.5) && (Opacity > 0.5);
849       Если (bWriteVelocityLocal)
851         Объявляет — float WorldScatterHitT = ScatterHitT * RayMarchingContext.LocalToWorldScale;
852         Объявляет — float3 Velocity = Calculate3DVelocityAtWorldPos(WorldRayOrigin, WorldRayDirection, WorldScatterHitT);
853         Записывает в RWVelocityTexture[PixelCoord] значение EncodeVelocityToTexture(Velocity)
859   Если (bCreateBeerShadowMap)
861     Записывает в BeerShadowMapData.T[0] значение RayMarchingContext.LocalScatterT0 * RayMarchingContext.LocalToWorldScale
862     Записывает в BeerShadowMapData.T[1] значение RayMarchingContext.LocalScatterT1 * RayMarchingContext.LocalToWorldScale
863     Записывает в BeerShadowMapData.Tau[0] значение Luminance(RayMarchingContext.Transmittance0)
864     Записывает в BeerShadowMapData.Tau[1] значение Luminance(Transmittance)
871 Если (bCreateBeerShadowMap)
873   Записывает в RWBeerShadowMapTexture[PixelCoord] значение PackBeerShadowMapData( CombineBeerShadowMapData( UnpackBeerShadowMapData(RWBeerShadowMapTexture[PixelCoord]), BeerShadowMapData, BEER_SHADOW_MAP_COMBINE_METHOD_EXPAND) // BEER_SHADOW_MAP_COMBINE_METHOD_FIRST) )
```

<a id="sym-921999"></a>

## RenderSingleScatteringWithLiveShading

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 891 · prototype

```
RenderSingleScatteringWithLiveShading(DispatchThreadId)
```

Вхождение вызова · строки 891–891

```
891 В теле другой функции вызывается RenderSingleScatteringWithLiveShading(DispatchThreadId). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922000"></a>

## RenderSingleScatteringWithLiveShading

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingPipeline.usf, строка 913 · prototype

```
RenderSingleScatteringWithLiveShading(DispatchThreadId)
```

Вхождение вызова · строки 913–913

```
913 В теле другой функции вызывается RenderSingleScatteringWithLiveShading(DispatchThreadId). Эта запись индексатора указывает на место использования имени.
```

