# Записи 923001–924000

[По модулям](README.md) · [Предыдущий том](symbols-0923.md) · [Следующий том](symbols-0925.md)

<a id="sym-923001"></a>

## DecodeLumenDiffuseLighting

Shaders/Private/Lumen/LumenBufferEncoding.ush, строка 39 · function

```
void DecodeLumenDiffuseLighting(float4 Vector0,float4 Vector1,out FTwoBandSHVectorRGB SH)
```

AST · строки 39–58

```
41 Записывает в SH.R.V.x значение Vector0.r
42 Записывает в SH.G.V.x значение Vector0.g
43 Записывает в SH.B.V.x значение Vector0.b
45 Объявляет — float3 NormalizedAmbientColor = Vector0.rgb / ( Luminance( Vector0.rgb ) + 0.00001f );
46 Объявляет — float MaxAmbient = max(Vector0.x, max(Vector0.y, Vector0.z));
48 Объявляет — float4 DenormalizationScale0 = float4( 0.488603f / 0.282095f, 0.488603f / 0.282095f, 0.488603f / 0.282095f, 1.092548f / 0.282095f);
54 Объявляет — float3 Rescaled = (Vector1.rgb * 2 - 1) * MaxAmbient * DenormalizationScale0.xyz;
55 Записывает в SH.R.V.yzw значение Rescaled * NormalizedAmbientColor.r
56 Записывает в SH.G.V.yzw значение Rescaled * NormalizedAmbientColor.g
57 Записывает в SH.B.V.yzw значение Rescaled * NormalizedAmbientColor.b
```

<a id="sym-923002"></a>

## LumenCardBasePass

Shaders/Private/Lumen/LumenCardBasePass.ush, строка 12 · function

```
FLumenCardBasePassOutput LumenCardBasePass(FPixelMaterialInputs PixelMaterialInputs,FMaterialPixelParameters MaterialParameters,float4 SvPosition)
```

AST с фрагментами · строки 12–149

```
14 Ветка препроцессора — #if TEMPLATE_USES_SUBSTRATE
15   Объявляет — const float3 V = MaterialParameters.WorldNormal;
16   Объявляет — const float3 L = MaterialParameters.WorldNormal;
18   Объявляет — float3 DiffuseColor = 0;
19   Объявляет — float3 SpecularColor = 0;
20   Объявляет — float3 WorldNormal = 0;
21   Объявляет — float3 Emissive = 0;
22   Объявляет — float TotalCoverage = 1.f;
25   Объявляет — FSubstrateData SubstrateData = PixelMaterialInputs.GetFrontSubstrateData();
26   Объявляет — FSubstratePixelHeader SubstratePixelHeader = MaterialParameters.GetFrontSubstrateHeader();
28   Ветка препроцессора — #if SUBSTRATE_OPTIMIZED_UNLIT
31     Объявляет — float3 UnlitSurfaceTransmittancePreCoverage = 0.0f;
32     Объявляет — float3 UnlitSurfaceNormal = 0.0f;
33     Вызывает SubstratePixelHeader.SubstrateUpdateTreeUnlit( uint2(SvPosition.xy), MaterialParameters.CameraVector, SubstrateData, Emissive, TotalCoverage, UnlitSurfaceTransmittancePreCoverage, UnlitSurfaceNormal)
42     Ветка препроцессора — #else // SUBSTRATE_OPTIMIZED_UNLIT
43       Записывает в SubstratePixelHeader.IrradianceAO.MaterialAO значение GetMaterialAmbientOcclusion(PixelMaterialInputs)
45       Если (SubstratePixelHeader.SubstrateTree.BSDFCount > 0)
50         Объявляет — FSubstrateIntegrationSettings Settings = InitSubstrateIntegrationSettings(true /*bForceFullyRough*/, true /*bRoughDiffuseEnabled*/, 0 /*PeelLayersAboveDepth*/, false/*bRoughnessTracking*/);
51         Записывает в Settings.bForceFullyRoughAccurate значение true
53         Объявляет — float3 TotalTransmittancePreCoverage = 0;
54         Вызывает SubstratePixelHeader.SubstrateUpdateTree(SubstrateData, V, Settings, TotalCoverage, TotalTransmittancePreCoverage)
58         Вложенное определение — Substrate_for_unroll(int BSDFIdx = 0, BSDFIdx < SubstratePixelHeader.SubstrateTree.BSDFCount, ++BSDFIdx)
87         Записывает в DiffuseColor значение SpecularColor + DiffuseColor
91   Объявляет — float Opacity = 1.0f;
92   Ветка препроцессора — #if MATERIALBLENDING_ANY_TRANSLUCENT
93     Записывает в Opacity значение TotalCoverage > 0.5f ? 1.0f : 0.0f
94     Ветка препроцессора — #elif MATERIALBLENDING_MASKED
95       Записывает в Opacity значение GetMaterialMask(PixelMaterialInputs) >= 0.0f ? 1.0f : 0.0f
98   Ветка препроцессора — #else // TEMPLATE_USES_SUBSTRATE
100     Объявляет — float3 BaseColor = GetMaterialBaseColor(PixelMaterialInputs);
101     Объявляет — float Metallic = GetMaterialMetallic(PixelMaterialInputs);
102     Объявляет — float Specular = GetMaterialSpecular(PixelMaterialInputs);
103     Объявляет — float Roughness = GetMaterialRoughness(PixelMaterialInputs);
104     Объявляет — float3 Emissive = GetMaterialEmissive(PixelMaterialInputs);
105     Объявляет — float3 WorldNormal = MaterialParameters.WorldNormal;
107     Объявляет — float Opacity = 1.0f;
108     Ветка препроцессора — #if MATERIALBLENDING_ANY_TRANSLUCENT
109       Записывает в Opacity значение GetMaterialOpacity(PixelMaterialInputs) > 0.5f ? 1.0f : 0.0f
110       Ветка препроцессора — #elif MATERIALBLENDING_MASKED
111         Записывает в Opacity значение GetMaterialMask(PixelMaterialInputs) >= 0.0f ? 1.0f : 0.0f
114     Объявляет — float3 DiffuseColor = BaseColor - BaseColor * Metallic;
115     Объявляет — float3 SpecularColor = lerp(0.08f * Specular.xxx, BaseColor, Metallic.xxx);
117     Вызывает EnvBRDFApproxFullyRough(DiffuseColor, SpecularColor)
119     Объявляет — uint ShadingModel = GetMaterialShadingModel(PixelMaterialInputs);
121     Объявляет — float3 SubsurfaceColor = 0.0f;
124     Ветка препроцессора — #if MATERIAL_SHADINGMODEL_SUBSURFACE || MATERIAL_SHADINGMODEL_PREINTEGRATED_SKIN || MATERIAL_SHADINGMODEL_TWOSIDED_FOLIAGE || MATERIAL_SHADINGMODEL_CLOTH
125       Если (ShadingModel == SHADINGMODELID_SUBSURFACE || ShadingModel == SHADINGMODELID_PREINTEGRATED_SKIN || ShadingModel == SHADINGMODELID_TWOSIDED_FOLIAGE || ShadingModel == SHADINGMODELID_CLOTH)
127         Объявляет — float4 SubsurfaceData = GetMaterialSubsurfaceData(PixelMaterialInputs);
128         Обновляет DiffuseColor операцией += с SubsurfaceData.rgb
135 Объявляет — float3 CardSpaceNormal = float3(0, 0, 1);
138 Если (all(IsFinite(WorldNormal)))
140   Записывает в WorldNormal значение normalize(WorldNormal)
141   Записывает в CardSpaceNormal значение mul(float4(WorldNormal, 0.0f), ResolvedView.TranslatedWorldToView).xyz
144 Объявляет — FLumenCardBasePassOutput ShadedPixel;
145 Записывает в ShadedPixel.Target0 значение float4(sqrt(DiffuseColor), Opacity)
146 Записывает в ShadedPixel.Target1 значение float4(CardSpaceNormal.xy * 0.5f + 0.5f, 0.0f, /* bValid */ 1.0f)
147 Записывает в ShadedPixel.Target2 значение float4(Emissive * LumenCardPass.CachedLightingPreExposure, 0.0f)
148 Возвращает ShadedPixel
```

<a id="sym-923003"></a>

## ShuffleAxesNoFlip

Shaders/Private/Lumen/LumenCardCommon.ush, строка 40 · function

```
float3 ShuffleAxesNoFlip(float3 In,uint PackedAxes)
```

AST · строки 40–60

```
42 Объявляет — uint OpCode = PackedAxes & ((3u << 7u) | (3u << 4u) | (3u << 1u));
43 Выбор ветви — switch (OpCode)
45   Ветка ((2u << 7u) | (1u << 4u) | (0u << 1u))
46     Возвращает In.xyz
47   Ветка ((1u << 7u) | (2u << 4u) | (0u << 1u))
48     Возвращает In.xzy
49   Ветка ((2u << 7u) | (0u << 4u) | (1u << 1u))
50     Возвращает In.yxz
51   Ветка ((0u << 7u) | (2u << 4u) | (1u << 1u))
52     Возвращает In.zxy
53   Ветка ((1u << 7u) | (0u << 4u) | (2u << 1u))
54     Возвращает In.yzx
55   Ветка ((0u << 7u) | (1u << 4u) | (2u << 1u))
56     Возвращает In.zyx
57   Ветка default
58     Возвращает 0
```

<a id="sym-923004"></a>

## ShuffleAxes

Shaders/Private/Lumen/LumenCardCommon.ush, строка 62 · function

```
float3 ShuffleAxes(float3 In,uint PackedAxes)
```

AST · строки 62–66

```
64 Объявляет — float3 Tmp = select(bool3(PackedAxes & (1u << 0u), PackedAxes & (1u << 3u), PackedAxes & (1u << 6u)), In, -In);
65 Возвращает ShuffleAxesNoFlip(Tmp, PackedAxes)
```

<a id="sym-923005"></a>

## GetLumenCardData

Shaders/Private/Lumen/LumenCardCommon.ush, строка 83 · function

```
FLumenCardData GetLumenCardData(uint CardId)
```

AST · строки 83–130

```
85 Объявляет — FLumenCardData CardData = (FLumenCardData)0;
87 Объявляет — uint BaseOffset = CardId * LUMEN_CARD_DATA_STRIDE;
88 Объявляет — float4 Vector0 = LumenCardDataBuffer[BaseOffset + 0];
89 Объявляет — float4 Vector1 = LumenCardDataBuffer[BaseOffset + 1];
90 Объявляет — float4 Vector2 = LumenCardDataBuffer[BaseOffset + 2];
91 Объявляет — float4 Vector3 = LumenCardDataBuffer[BaseOffset + 3];
92 Объявляет — float4 Vector4 = LumenCardDataBuffer[BaseOffset + 4];
93 Объявляет — float4 Vector5 = LumenCardDataBuffer[BaseOffset + 5];
94 Объявляет — float4 Vector6 = LumenCardDataBuffer[BaseOffset + 6];
96 Объявляет — float3 PositionHigh = Vector0.xyz;
97 Объявляет — float3 PositionLow = float3(Vector1.w, Vector2.w, Vector3.w);
99 Записывает в CardData.WorldToLocalRotation[0] значение Vector1.xyz
100 Записывает в CardData.WorldToLocalRotation[1] значение Vector2.xyz
101 Записывает в CardData.WorldToLocalRotation[2] значение Vector3.xyz
102 Записывает в CardData.Origin значение DFHackToFloat(MakeDFVector3(PositionHigh, PositionLow))
104 Объявляет — uint Packed0W = asuint(Vector0.w);
105 Записывает в CardData.ResLevelToResLevelXYBias.x значение (Packed0W >> 0) & 0xFF
106 Записывает в CardData.ResLevelToResLevelXYBias.y значение (Packed0W >> 8) & 0xFF
107 Записывает в CardData.AxisAlignedDirection значение (Packed0W >> 16) & 0xF
108 Записывает в CardData.LightingChannelMask значение (Packed0W >> 20) & 0xF
109 Записывает в CardData.bVisible значение (Packed0W >> 24) & 1
110 Записывает в CardData.bHeightfield значение (Packed0W >> 25) & 1
111 Записывает в CardData.bFarField значение (Packed0W >> 26) & 1
113 Записывает в CardData.SizeInPages.x значение (asuint(Vector4.x) >> 0) & 0xFFFF
114 Записывает в CardData.SizeInPages.y значение (asuint(Vector4.x) >> 16) & 0xFFFF
115 Записывает в CardData.PageTableOffset значение asuint(Vector4.y)
116 Записывает в CardData.HiResSizeInPages.x значение (asuint(Vector4.z) >> 0) & 0xFFFF
117 Записывает в CardData.HiResSizeInPages.y значение (asuint(Vector4.z) >> 16) & 0xFFFF
118 Записывает в CardData.HiResPageTableOffset значение asuint(Vector4.w)
120 Записывает в CardData.PackedMeshCardsAxes значение asuint(Vector5.w)
121 Записывает в CardData.MeshCardsOrigin значение Vector5.xyz
122 Записывает в CardData.MeshCardsExtent значение Vector6.xyz
123 Записывает в CardData.TexelSize значение Vector6.w
126 Записывает в CardData.LocalExtent значение ShuffleAxesNoFlip(CardData.MeshCardsExtent, CardData.PackedMeshCardsAxes)
127 Записывает в CardData.LocalExtent.z значение max(CardData.LocalExtent.z, 1.0)
129 Возвращает CardData
```

<a id="sym-923006"></a>

## RotateMeshCardsToCard

Shaders/Private/Lumen/LumenCardCommon.ush, строка 132 · function

```
float3 RotateMeshCardsToCard(float3 MeshCardsVector,FLumenCardData CardData)
```

Возвращает результат ShuffleAxes с аргументами MeshCardsVector, CardData.PackedMeshCardsAxes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает ShuffleAxes(MeshCardsVector, CardData.PackedMeshCardsAxes)
```

<a id="sym-923007"></a>

## GetLumenCardPageData

Shaders/Private/Lumen/LumenCardCommon.ush, строка 170 · function

```
FLumenCardPageData GetLumenCardPageData(uint CardPageId)
```

AST · строки 170–200

```
172 Объявляет — FLumenCardPageData CardPageData = (FLumenCardPageData) 0;
174 Объявляет — uint BaseOffset = CardPageId * LUMEN_CARD_PAGE_DATA_STRIDE;
175 Объявляет — float4 Vector0 = LumenCardPageDataBuffer[BaseOffset + 0];
176 Объявляет — float4 Vector1 = LumenCardPageDataBuffer[BaseOffset + 1];
177 Объявляет — float4 Vector2 = LumenCardPageDataBuffer[BaseOffset + 2];
178 Объявляет — float4 Vector3 = LumenCardPageDataBuffer[BaseOffset + 3];
179 Объявляет — float4 Vector4 = LumenCardPageDataBuffer[BaseOffset + 4];
181 Записывает в CardPageData.CardIndex значение asuint(Vector0.x)
182 Записывает в CardPageData.ResLevelPageTableOffset значение asuint(Vector0.y)
183 Записывает в CardPageData.SizeInTexels значение Vector0.zw
184 Записывает в CardPageData.CardUVRect значение Vector1
185 Записывает в CardPageData.PhysicalAtlasUVRect значение Vector2
186 Записывает в CardPageData.CardUVTexelScale значение Vector3.xy
187 Записывает в CardPageData.ResLevelSizeInTiles значение asuint(Vector3.zw)
189 Записывает в CardPageData.LastDirectLightingUpdateFrameIndex значение asuint(Vector4.x)
190 Записывает в CardPageData.LastIndirectLightingUpdateFrameIndex значение asuint(Vector4.y)
191 Записывает в CardPageData.IndirectLightingTemporalIndex значение asuint(Vector4.z)
192 Записывает в CardPageData.DirectLightingTemporalIndex значение asuint(Vector4.w)
195 Записывает в CardPageData.bMapped значение CardPageData.SizeInTexels.x > 0
196 Записывает в CardPageData.PhysicalAtlasCoord значение uint2(CardPageData.PhysicalAtlasUVRect.xy * LumenCardScene.PhysicalAtlasSize + 0.5)
197 Записывает в CardPageData.PhysicalAtlasUVTexelScale значение LumenCardScene.InvPhysicalAtlasSize
199 Возвращает CardPageData
```

<a id="sym-923008"></a>

## SetCardPageUpdateData

Shaders/Private/Lumen/LumenCardCommon.ush, строка 203 · function

```
void SetCardPageUpdateData(uint CardPageId,FLumenCardPageData CardPageData)
```

AST · строки 203–215

```
207 Объявляет — uint4 Vector4;
208 Записывает в Vector4.x значение CardPageData.LastDirectLightingUpdateFrameIndex
209 Записывает в Vector4.y значение CardPageData.LastIndirectLightingUpdateFrameIndex
210 Записывает в Vector4.z значение CardPageData.IndirectLightingTemporalIndex
211 Записывает в Vector4.w значение CardPageData.DirectLightingTemporalIndex
213 Объявляет — uint BaseOffset = CardPageId * LUMEN_CARD_PAGE_DATA_STRIDE;
214 Записывает в RWLumenCardPageDataBuffer[BaseOffset + 4] значение asfloat(Vector4)
```

<a id="sym-923009"></a>

## GetLumenMeshCardsData

Shaders/Private/Lumen/LumenCardCommon.ush, строка 248 · function

```
FLumenMeshCardsData GetLumenMeshCardsData(uint MeshCardsId)
```

AST · строки 248–282

```
250 Объявляет — uint BaseOffset = MeshCardsId * LUMEN_MESH_CARDS_DATA_STRIDE;
252 Объявляет — FLumenMeshCardsData MeshCardsData;
254 Объявляет — float4 V0 = LumenCardScene.MeshCardsData[BaseOffset + 0];
255 Объявляет — float4 V1 = LumenCardScene.MeshCardsData[BaseOffset + 1];
256 Объявляет — float4 V2 = LumenCardScene.MeshCardsData[BaseOffset + 2];
257 Объявляет — float4 V3 = LumenCardScene.MeshCardsData[BaseOffset + 3];
259 Объявляет — float3 PositionHigh = V0.xyz;
260 Объявляет — float3 PositionLow = float3(V1.w, V2.w, V3.w);
262 Записывает в MeshCardsData.WorldToLocalRotation[0] значение V1.xyz
263 Записывает в MeshCardsData.WorldToLocalRotation[1] значение V2.xyz
264 Записывает в MeshCardsData.WorldToLocalRotation[2] значение V3.xyz
265 Записывает в MeshCardsData.WorldOrigin значение DFHackToFloat(MakeDFVector3(PositionHigh, PositionLow))
267 Объявляет — uint4 V4 = asuint(LumenCardScene.MeshCardsData[BaseOffset + 4]);
268 Объявляет — uint4 V5 = asuint(LumenCardScene.MeshCardsData[BaseOffset + 5]);
270 Записывает в MeshCardsData.CardOffset значение V4.x
271 Записывает в MeshCardsData.NumCards значение V4.y & 0xFFFF
272 Записывает в MeshCardsData.bHeightfield значение V4.y & 0x10000 ? true : false
273 Записывает в MeshCardsData.bMostlyTwoSided значение V4.y & 0x20000 ? true : false
274 Записывает в MeshCardsData.CardLookup[0] значение V4.z
275 Записывает в MeshCardsData.CardLookup[1] значение V4.w
276 Записывает в MeshCardsData.CardLookup[2] значение V5.x
277 Записывает в MeshCardsData.CardLookup[3] значение V5.y
278 Записывает в MeshCardsData.CardLookup[4] значение V5.z
279 Записывает в MeshCardsData.CardLookup[5] значение V5.w
281 Возвращает MeshCardsData
```

<a id="sym-923010"></a>

## GetLumenHeightfieldData

Shaders/Private/Lumen/LumenCardCommon.ush, строка 296 · function

```
FLumenHeightfieldData GetLumenHeightfieldData(uint HeightfieldId)
```

AST · строки 296–313

```
298 Объявляет — uint BaseOffset = HeightfieldId * LUMEN_HEIGHTFIELD_DATA_STRIDE;
300 Объявляет — FLumenHeightfieldData LumenHeightfield;
302 Объявляет — float4 V0 = LumenCardScene.HeightfieldData[BaseOffset + 0];
303 Объявляет — float4 V1 = LumenCardScene.HeightfieldData[BaseOffset + 1];
304 Объявляет — float4 V2 = LumenCardScene.HeightfieldData[BaseOffset + 2];
306 Записывает в LumenHeightfield.BoundsCenter значение MakeDFVector3(V0.xyz, V1.xyz)
307 Записывает в LumenHeightfield.BoundsExtent значение V2.xyz
309 Записывает в LumenHeightfield.MeshCardsIndex значение asuint(V0.w)
310 Записывает в LumenHeightfield.bValid значение LumenHeightfield.MeshCardsIndex < LumenCardScene.NumMeshCards
312 Возвращает LumenHeightfield
```

<a id="sym-923011"></a>

## GetCardLocalPosition

Shaders/Private/Lumen/LumenCardCommon.ush, строка 315 · function

```
float3 GetCardLocalPosition(float3 CardLocalExtent,float2 CardUV,float Depth)
```

AST · строки 315–324

```
317 Записывает в CardUV.x значение 1.0f - CardUV.x
319 Объявляет — float3 LocalPosition;
320 Записывает в LocalPosition.xy значение CardLocalExtent.xy * (1.0f - 2.0f * CardUV)
321 Записывает в LocalPosition.z значение -(2.0f * Depth - 1.0f) * CardLocalExtent.z
323 Возвращает LocalPosition
```

<a id="sym-923012"></a>

## GetCardLocalBBox

Shaders/Private/Lumen/LumenCardCommon.ush, строка 326 · function

```
void GetCardLocalBBox(FLumenCardPageData CardPage,FLumenCardData Card,float2 UVMin,float2 UVMax,float2 CardTileDepthRange,out float3 CardPageLocalCenter,out float3 CardPageLocalExtent)
```

AST · строки 326–335

```
328 Объявляет — float2 CardUVMin = lerp(CardPage.CardUVRect.xw, CardPage.CardUVRect.zy, UVMin);
329 Объявляет — float2 CardUVMax = lerp(CardPage.CardUVRect.xw, CardPage.CardUVRect.zy, UVMax);
330 Объявляет — float3 CardPageLocalBoxMin = GetCardLocalPosition(Card.LocalExtent, CardUVMin, CardTileDepthRange.y);
331 Объявляет — float3 CardPageLocalBoxMax = GetCardLocalPosition(Card.LocalExtent, CardUVMax, CardTileDepthRange.x);
333 Записывает в CardPageLocalCenter значение 0.5f * (CardPageLocalBoxMax + CardPageLocalBoxMin)
334 Записывает в CardPageLocalExtent значение 0.5f * (CardPageLocalBoxMax - CardPageLocalBoxMin)
```

<a id="sym-923013"></a>

## GetCardLocalBBox

Shaders/Private/Lumen/LumenCardCommon.ush, строка 337 · function

```
void GetCardLocalBBox(FLumenCardPageData CardPage,FLumenCardData Card,float2 UVMin,float2 UVMax,out float3 CardPageLocalCenter,out float3 CardPageLocalExtent)
```

AST · строки 337–340

```
339 Вызывает GetCardLocalBBox(CardPage, Card, UVMin, UVMax, float2(0, 1), CardPageLocalCenter, CardPageLocalExtent)
```

<a id="sym-923014"></a>

## GetCardPageLocalBBox

Shaders/Private/Lumen/LumenCardCommon.ush, строка 342 · function

```
void GetCardPageLocalBBox(FLumenCardPageData CardPage,FLumenCardData Card,out float3 CardPageLocalCenter,out float3 CardPageLocalExtent)
```

AST · строки 342–345

```
344 Вызывает GetCardLocalBBox(CardPage, Card, 0, 1, float2(0, 1), CardPageLocalCenter, CardPageLocalExtent)
```

<a id="sym-923015"></a>

## GetCardWorldPosition

Shaders/Private/Lumen/LumenCardCommon.ush, строка 347 · function

```
float3 GetCardWorldPosition(FLumenCardData Card,float2 CardUV,float Depth)
```

AST · строки 347–352

```
349 Объявляет — float3 LocalPosition = GetCardLocalPosition(Card.LocalExtent, CardUV, Depth);
350 Объявляет — float3 WorldPosition = mul(Card.WorldToLocalRotation, LocalPosition) + Card.Origin;
351 Возвращает WorldPosition
```

<a id="sym-923016"></a>

## GetCardPageSizeInTexels

Shaders/Private/Lumen/LumenCardCommon.ush, строка 354 · function

```
uint2 GetCardPageSizeInTexels(FLumenCardPageData CardPage,uint2 AtlasSize)
```

AST · строки 354–358

```
356 Объявляет — float2 AtlasSizeInUV = CardPage.PhysicalAtlasUVRect.zw - CardPage.PhysicalAtlasUVRect.xy;
357 Возвращает uint2(AtlasSizeInUV * AtlasSize)
```

<a id="sym-923017"></a>

## CardPageUVToCardUV

Shaders/Private/Lumen/LumenCardCommon.ush, строка 360 · function

```
float2 CardPageUVToCardUV(FLumenCardPageData CardPage,float2 CardPageUV)
```

AST · строки 360–364

```
362 Объявляет — float2 CardUV = lerp(CardPage.CardUVRect.xy, CardPage.CardUVRect.zw, CardPageUV);
363 Возвращает CardUV
```

<a id="sym-923018"></a>

## CardPageUVToAtlasUV

Shaders/Private/Lumen/LumenCardCommon.ush, строка 366 · function

```
float2 CardPageUVToAtlasUV(FLumenCardPageData CardPage,float2 CardPageUV)
```

AST · строки 366–370

```
368 Объявляет — float2 AtlasUV = lerp(CardPage.PhysicalAtlasUVRect.xy, CardPage.PhysicalAtlasUVRect.zw, CardPageUV);
369 Возвращает AtlasUV
```

<a id="sym-923019"></a>

## SamplePositonToCardUV

Shaders/Private/Lumen/LumenCardCommon.ush, строка 372 · function

```
float2 SamplePositonToCardUV(FLumenCardData Card,float2 LocalSamplePosition)
```

AST · строки 372–376

```
374 Объявляет — float2 CardUV = saturate(float2(+0.5f, -0.5f) * (LocalSamplePosition / Card.LocalExtent.xy) + 0.5f);
375 Возвращает CardUV
```

<a id="sym-923020"></a>

## GetMeshCardsIndexFromSceneInstanceIndex

Shaders/Private/Lumen/LumenCardCommon.ush, строка 378 · function

```
uint GetMeshCardsIndexFromSceneInstanceIndex(uint SceneInstanceIndex)
```

AST · строки 378–382

```
380 Объявляет — const uint MeshCardsIndex = LumenCardScene.SceneInstanceIndexToMeshCardsIndexBuffer.Load(4 * SceneInstanceIndex);
381 Возвращает MeshCardsIndex
```

<a id="sym-923021"></a>

## InitLumenSceneDebugData

Shaders/Private/Lumen/LumenCardCommon.ush, строка 393 · function

```
FLumenSceneDebugData InitLumenSceneDebugData()
```

AST · строки 393–401

```
395 Объявляет — FLumenSceneDebugData Out = (FLumenSceneDebugData)0;
396 Записывает в Out.MeshIndex значение LUMEN_INVALID_MESH_CARDS_INDEX
397 Записывает в Out.CardIndex значение LUMEN_INVALID_CARD_INDEX
398 Записывает в Out.CardPageIndex значение LUMEN_INVALID_CARD_INDEX
399 Записывает в Out.bValid значение false
400 Возвращает Out
```

<a id="sym-923022"></a>

## WriteDebugData

Shaders/Private/Lumen/LumenCardCommon.ush, строка 403 · function

```
void WriteDebugData(FLumenSceneDebugData In,RWStructuredBuffer<uint> OutBuffer)
```

AST · строки 403–410

```
405 Записывает в OutBuffer[0] значение In.CardIndex
406 Записывает в OutBuffer[1] значение In.CardPageIndex
407 Записывает в OutBuffer[2] значение asuint(In.PhysicalAtlasUV.x)
408 Записывает в OutBuffer[3] значение asuint(In.PhysicalAtlasUV.y)
409 Записывает в OutBuffer[4] значение In.MeshIndex
```

<a id="sym-923023"></a>

## ReadDebugData

Shaders/Private/Lumen/LumenCardCommon.ush, строка 412 · function

```
FLumenSceneDebugData ReadDebugData(StructuredBuffer<uint> InBuffer)
```

AST · строки 412–422

```
414 Объявляет — FLumenSceneDebugData Out;
415 Записывает в Out.CardIndex значение InBuffer[0]
416 Записывает в Out.CardPageIndex значение InBuffer[1]
417 Записывает в Out.PhysicalAtlasUV значение float2(asfloat(InBuffer[2]), asfloat(InBuffer[3]))
418 Записывает в Out.MeshIndex значение InBuffer[4]
420 Записывает в Out.bValid значение Out.CardIndex != LUMEN_INVALID_CARD_INDEX
421 Возвращает Out
```

<a id="sym-923024"></a>

## GetShadingBin

Shaders/Private/Lumen/LumenCardComputeShader.usf, строка 31 · function

```
COMPILER_ALLOW_CS_DERIVATIVES uint GetShadingBin()
```

Возвращает результат GetRootConstant0 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает GetRootConstant0()
```

<a id="sym-923025"></a>

## GetQuadBinning

Shaders/Private/Lumen/LumenCardComputeShader.usf, строка 32 · function

```
uint GetQuadBinning()
```

Возвращает результат GetRootConstant1 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает GetRootConstant1()
```

<a id="sym-923026"></a>

## GetMeshPassIndex

Shaders/Private/Lumen/LumenCardComputeShader.usf, строка 33 · function

```
uint GetMeshPassIndex()
```

Возвращает результат GetRootConstant2 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает GetRootConstant2()
```

<a id="sym-923027"></a>

## ExportPixel

Shaders/Private/Lumen/LumenCardComputeShader.usf, строка 35 · function

```
void ExportPixel(const uint2 PixelPos,FLumenCardBasePassOutput ShadedPixel)
```

AST · строки 35–40

```
37 Записывает в LumenCardOutputs.OutTarget0[PixelPos] значение ShadedPixel.Target0
38 Записывает в LumenCardOutputs.OutTarget1[PixelPos] значение ShadedPixel.Target1
39 Записывает в LumenCardOutputs.OutTarget2[PixelPos] значение ShadedPixel.Target2
```

<a id="sym-923028"></a>

## ProcessPixel

Shaders/Private/Lumen/LumenCardComputeShader.usf, строка 46 · function

```
void ProcessPixel(const FPackedNaniteView PackedView,uint ShadingBin,const uint2 PixelPos,const float2 SVPositionXY,const uint ViewIndex)
```

AST · строки 46–91

```
48 Записывает в ResolvedView значение ResolveView()
53 Записывает в ResolvedView.CullingSign значение 1.0f
55 Объявляет — FMaterialPixelParameters MaterialParameters;
57 Объявляет — FNaniteFullscreenVSToPS NaniteInterpolants = (FNaniteFullscreenVSToPS)0;
58 Записывает в NaniteInterpolants.TileIndex значение 0
60 Объявляет — FVertexFactoryInterpolantsVSToPS Interpolants = (FVertexFactoryInterpolantsVSToPS)0;
61 Записывает в Interpolants.PixelPos значение PixelPos
62 Записывает в Interpolants.ViewIndex значение ViewIndex
64 Объявляет — FNaniteView NaniteView = UnpackNaniteView(PackedView);
65 Вызывает PatchViewState(NaniteView, ResolvedView)
67 Объявляет — float4 SvPosition = float4(SVPositionXY, 0.0f, 1.0f);
68 Записывает в MaterialParameters значение GetMaterialPixelParameters(NaniteView, Interpolants, SvPosition)
70 Объявляет — FPixelMaterialInputs PixelMaterialInputs;
73 Объявляет — const bool bIsFrontFace = false;
76 Объявляет — float4 ScreenPosition = SvPositionToResolvedScreenPosition(SvPosition);
77 Объявляет — float3 TranslatedWorldPosition = SvPositionToResolvedTranslatedWorld(SvPosition);
78 Вызывает CalcMaterialParametersEx(MaterialParameters, PixelMaterialInputs, SvPosition, ScreenPosition, bIsFrontFace, TranslatedWorldPosition, TranslatedWorldPosition)
81 Объявляет — FLumenCardBasePassOutput ShadedPixel = LumenCardBasePass(PixelMaterialInputs, MaterialParameters, SvPosition);
83 Вызывает ExportPixel(PixelPos, ShadedPixel)
85 Ветка препроцессора — #if MATERIAL_VIRTUALTEXTURE_FEEDBACK
86   Вызывает FinalizeVirtualTextureFeedback( MaterialParameters.VirtualTextureFeedback, SvPosition, View.VTFeedbackBuffer)
```

<a id="sym-923029"></a>

## UnpackVisPixel

Shaders/Private/Lumen/LumenCardComputeShader.usf, строка 121 · prototype

```
UnpackVisPixel(VisPixel,DepthInt,VisibleClusterIndex,TriIndex)
```

Вхождение вызова · строки 121–121

```
121 В теле другой функции вызывается UnpackVisPixel(VisPixel, DepthInt, VisibleClusterIndex, TriIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923030"></a>

## ProcessPixel

Shaders/Private/Lumen/LumenCardComputeShader.usf, строка 132 · prototype

```
ProcessPixel(PackedView,ShadingBin,PixelPos,SVPositionXY,CardIndex)
```

Вхождение вызова · строки 132–132

```
132 В теле другой функции вызывается ProcessPixel(PackedView, ShadingBin, PixelPos, SVPositionXY, CardIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923031"></a>

## CalcMaterialParametersEx

Shaders/Private/Lumen/LumenCardPixelShader.usf, строка 46 · prototype

```
CalcMaterialParametersEx(MaterialParameters,PixelMaterialInputs,SvPosition,ScreenPosition,bIsFrontFace,TranslatedWorldPosition,TranslatedWorldPosition)
```

Вхождение вызова · строки 46–46

```
46 В теле другой функции вызывается CalcMaterialParametersEx(MaterialParameters, PixelMaterialInputs, SvPosition, ScreenPosition, bIsFrontFace, TranslatedWorldPosition, TranslatedWorldPosition). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923032"></a>

## UnpackCardTileData

Shaders/Private/Lumen/LumenCardTile.ush, строка 19 · function

```
FCardTileData UnpackCardTileData(uint PackedTile)
```

AST · строки 19–26

```
21 Объявляет — FCardTileData TileData;
22 Записывает в TileData.CardPageIndex значение PackedTile & 0xFFFFFF
23 Записывает в TileData.TileCoord.x значение (PackedTile >> 24) & 0xF
24 Записывает в TileData.TileCoord.y значение (PackedTile >> 28) & 0xF
25 Возвращает TileData
```

<a id="sym-923033"></a>

## PackCardTileData

Shaders/Private/Lumen/LumenCardTile.ush, строка 28 · function

```
uint PackCardTileData(FCardTileData CardTile)
```

AST · строки 28–34

```
30 Объявляет — uint PackedTile = CardTile.CardPageIndex;
31 Обновляет PackedTile операцией |= с (CardTile.TileCoord.x << 24)
32 Обновляет PackedTile операцией |= с (CardTile.TileCoord.y << 28)
33 Возвращает PackedTile
```

<a id="sym-923034"></a>

## UnpackLightTileForCompactionPass

Shaders/Private/Lumen/LumenCardTile.ush, строка 61 · function

```
FLightTileForCompactionPass UnpackLightTileForCompactionPass(uint2 PackedTile)
```

AST · строки 61–71

```
63 Объявляет — FLightTileForCompactionPass Tile;
64 Записывает в Tile.LightIndex значение BitFieldExtractU32(PackedTile.x, 28, 0)
65 Записывает в Tile.ViewIndex значение BitFieldExtractU32(PackedTile.x, 3, 28)
66 Записывает в Tile.bHasShadowMask значение BitFieldExtractU32(PackedTile.x, 1, 31)
67 Записывает в Tile.CardTileIndex значение BitFieldExtractU32(PackedTile.y, 24, 0)
68 Записывает в Tile.CulledLightIndex значение BitFieldExtractU32(PackedTile.y, 6, 24)
69 Записывает в Tile.LightType значение BitFieldExtractU32(PackedTile.y, 2, 30)
70 Возвращает Tile
```

<a id="sym-923035"></a>

## UnpackLightTileForShadowMaskPass

Shaders/Private/Lumen/LumenCardTile.ush, строка 73 · function

```
FLightTileForShadowMaskPass UnpackLightTileForShadowMaskPass(uint2 PackedTile)
```

AST · строки 73–82

```
75 Объявляет — FLightTileForShadowMaskPass Tile;
76 Записывает в Tile.LightIndex значение BitFieldExtractU32(PackedTile.x, 28, 0)
77 Записывает в Tile.ViewIndex значение BitFieldExtractU32(PackedTile.x, 4, 28)
78 Записывает в Tile.CardPageIndex значение BitFieldExtractU32(PackedTile.y, 24, 0)
79 Записывает в Tile.TileCoord.x значение BitFieldExtractU32(PackedTile.y, 4, 24)
80 Записывает в Tile.TileCoord.y значение BitFieldExtractU32(PackedTile.y, 4, 28)
81 Возвращает Tile
```

<a id="sym-923036"></a>

## UnpackLightTileForLightPass

Shaders/Private/Lumen/LumenCardTile.ush, строка 84 · function

```
FLightTileForLightPass UnpackLightTileForLightPass(uint2 PackedTile)
```

AST · строки 84–91

```
86 Объявляет — FLightTileForLightPass Tile;
87 Записывает в Tile.LightIndex значение BitFieldExtractU32(PackedTile.x, 28, 0)
88 Записывает в Tile.ViewIndex значение BitFieldExtractU32(PackedTile.x, 4, 28)
89 Записывает в Tile.ShadowMaskIndex значение PackedTile.y
90 Возвращает Tile
```

<a id="sym-923037"></a>

## PackLightTileForCompactionPass

Shaders/Private/Lumen/LumenCardTile.ush, строка 93 · function

```
uint2 PackLightTileForCompactionPass(FLightTileForCompactionPass Tile)
```

AST · строки 93–99

```
95 Объявляет — uint2 PackedTile;
96 Записывает в PackedTile.x значение Tile.LightIndex | (Tile.ViewIndex << 28) | (Tile.bHasShadowMask << 31)
97 Записывает в PackedTile.y значение Tile.CardTileIndex | (Tile.CulledLightIndex << 24) | (Tile.LightType << 30)
98 Возвращает PackedTile
```

<a id="sym-923038"></a>

## PackLightTileForShadowMaskPass

Shaders/Private/Lumen/LumenCardTile.ush, строка 101 · function

```
uint2 PackLightTileForShadowMaskPass(FLightTileForShadowMaskPass Tile)
```

AST · строки 101–109

```
103 Объявляет — uint2 PackedTile;
104 Записывает в PackedTile.x значение Tile.LightIndex | (Tile.ViewIndex << 28)
105 Записывает в PackedTile.y значение Tile.CardPageIndex
106 Обновляет PackedTile.y операцией |= с (Tile.TileCoord.x << 24)
107 Обновляет PackedTile.y операцией |= с (Tile.TileCoord.y << 28)
108 Возвращает PackedTile
```

<a id="sym-923039"></a>

## PackLightTileForLightPass

Shaders/Private/Lumen/LumenCardTile.ush, строка 111 · function

```
uint2 PackLightTileForLightPass(FLightTileForLightPass Tile)
```

AST · строки 111–117

```
113 Объявляет — uint2 PackedTile;
114 Записывает в PackedTile.x значение Tile.LightIndex | (Tile.ViewIndex << 28)
115 Записывает в PackedTile.y значение Tile.ShadowMaskIndex
116 Возвращает PackedTile
```

<a id="sym-923040"></a>

## DECLARE_SCALAR_ARRAY

Shaders/Private/Lumen/LumenCardTile.ush, строка 122 · prototype

```
DECLARE_SCALAR_ARRAY(float,ViewExposure,LUMEN_MAX_VIEWS)
```

[Одноимённые определения макроса](macros.md#macro-360)

<a id="sym-923041"></a>

## GetPreViewTranslation

Shaders/Private/Lumen/LumenCardTile.ush, строка 124 · function

```
FDFVector3 GetPreViewTranslation(uint ViewIndex)
```

Возвращает результат MakeDFVector3 с аргументами PreViewTranslationHigh[ViewIndex].xyz, PreViewTranslationLow[ViewIndex].xyz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает MakeDFVector3(PreViewTranslationHigh[ViewIndex].xyz, PreViewTranslationLow[ViewIndex].xyz)
```

<a id="sym-923042"></a>

## GetViewExposure

Shaders/Private/Lumen/LumenCardTile.ush, строка 129 · function

```
float GetViewExposure(uint ViewIndex)
```

Возвращает результат GET_SCALAR_ARRAY_ELEMENT с аргументами ViewExposure, ViewIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает GET_SCALAR_ARRAY_ELEMENT(ViewExposure, ViewIndex)
```

<a id="sym-923043"></a>

## GetCardViewIndex

Shaders/Private/Lumen/LumenCardTile.ush, строка 134 · function

```
uint GetCardViewIndex(FLumenCardPageData CardPage,FLumenCardData Card,float2 UVMin,float2 UVMax,float2 CardTileDepthRange,uint NumViews,bool bPrioritizeWhenInFrustum)
```

AST · строки 134–178

```
136 Объявляет — uint ViewIndex = 0;
138 Если (NumViews > 1)
140   Объявляет — float3 CardPageLocalCenter;
141   Объявляет — float3 CardPageLocalExtent;
142   Вызывает GetCardLocalBBox(CardPage, Card, UVMin, UVMax, CardTileDepthRange, CardPageLocalCenter, CardPageLocalExtent)
144   Объявляет — FDFVector3 PreViewTranslation0 = GetPreViewTranslation(0);
145   Объявляет — FDFVector3 PreViewTranslation1 = GetPreViewTranslation(1);
146   Объявляет — float3 CardTranslatedWorldOrigin0 = DFFastToTranslatedWorld(Card.Origin, PreViewTranslation0);
147   Объявляет — float3 CardTranslatedWorldOrigin1 = DFFastToTranslatedWorld(Card.Origin, PreViewTranslation1);
148   Объявляет — float View0Distance = length(CardTranslatedWorldOrigin0);
149   Объявляет — float View1Distance = length(CardTranslatedWorldOrigin1);
151   Операция — #define IN_FRUSTUM_DISTANCE 1
152   Ветка препроцессора — #if IN_FRUSTUM_DISTANCE
153     Объявляет — float3 CardPageRotated = mul(Card.WorldToLocalRotation, CardPageLocalCenter);
154     Объявляет — float3 CardPageTranslatedWorldCenter0 = CardPageRotated + CardTranslatedWorldOrigin0;
155     Объявляет — float3 CardPageTranslatedWorldCenter1 = CardPageRotated + CardTranslatedWorldOrigin1;
157     Если (bPrioritizeWhenInFrustum)
159       Объявляет — float4 CardOriginClipSpace0 = mul(float4(CardPageTranslatedWorldCenter0, 1.0f), FrustumTranslatedWorldToClip[0]);
161       Если (all(CardOriginClipSpace0.xy >= CardOriginClipSpace0.w) && all(CardOriginClipSpace0.xy <= CardOriginClipSpace0.w) && CardOriginClipSpace0.z < 1.0f)
163         Записывает в View0Distance значение .5f * CardOriginClipSpace0.w
166       Объявляет — float4 CardOriginClipSpace1 = mul(float4(CardPageTranslatedWorldCenter1, 1.0f), FrustumTranslatedWorldToClip[1]);
168       Если (all(CardOriginClipSpace1.xy >= CardOriginClipSpace1.w) && all(CardOriginClipSpace1.xy <= CardOriginClipSpace1.w) && CardOriginClipSpace1.z < 1.0f)
170         Записывает в View1Distance значение .5f * CardOriginClipSpace1.w
174   Записывает в ViewIndex значение View0Distance < View1Distance ? 0 : 1
177 Возвращает ViewIndex
```

<a id="sym-923044"></a>

## LumenCardTileHasUniformVisibilityToLight

Shaders/Private/Lumen/LumenCardTileShadowDownsampleFactor.ush, строка 16 · function

```
bool LumenCardTileHasUniformVisibilityToLight(uint TileIndexInPhysicalAtlas,uint LightIndex)
```

AST · строки 16–23

```
18 Объявляет — uint BitIndex = LightIndex & LUMEN_CARD_TILE_SHADOW_DOWNSAMPLE_FACTOR_DWORDS_MASK;
19 Объявляет — uint DwordIndex = LUMEN_CARD_TILE_SHADOW_DOWNSAMPLE_FACTOR_DWORDS * TileIndexInPhysicalAtlas + BitIndex / 32;
21 Объявляет — uint MaskPart = TileShadowDownsampleFactorAtlas[DwordIndex];
22 Возвращает BitFieldExtractU32(MaskPart, 1, BitIndex % 32) != 0
```

<a id="sym-923045"></a>

## LumenCardTileHasUniformVisibilityToLight

Shaders/Private/Lumen/LumenCardTileShadowDownsampleFactor.ush, строка 25 · function

```
bool LumenCardTileHasUniformVisibilityToLight(uint2 TilePhysicalAtlasCoord,uint PhysicalAtlasWidthInTiles,uint LightIndex)
```

AST · строки 25–29

```
27 Объявляет — uint TileIndex = TilePhysicalAtlasCoord.y * PhysicalAtlasWidthInTiles + TilePhysicalAtlasCoord.x;
28 Возвращает LumenCardTileHasUniformVisibilityToLight(TileIndex, LightIndex)
```

<a id="sym-923046"></a>

## LoadLumenCardTileShadowDownsampleFactor

Shaders/Private/Lumen/LumenCardTileShadowDownsampleFactor.ush, строка 38 · function

```
FTileShadowDownsampleFactor LoadLumenCardTileShadowDownsampleFactor(uint TileIndexInPhysicalAtlas)
```

AST · строки 38–45

```
40 Объявляет — uint ReadOffset = LUMEN_CARD_TILE_SHADOW_DOWNSAMPLE_FACTOR_DWORDS / 4 * TileIndexInPhysicalAtlas;
41 Объявляет — FTileShadowDownsampleFactor Factor;
42 Записывает в Factor.Data[0] значение TileShadowDownsampleFactorAtlasForResampling[ReadOffset]
43 Записывает в Factor.Data[1] значение TileShadowDownsampleFactorAtlasForResampling[ReadOffset + 1]
44 Возвращает Factor
```

<a id="sym-923047"></a>

## LoadLumenCardTileShadowDownsampleFactor

Shaders/Private/Lumen/LumenCardTileShadowDownsampleFactor.ush, строка 47 · function

```
FTileShadowDownsampleFactor LoadLumenCardTileShadowDownsampleFactor(uint2 TilePhysicalAtlasCoord,uint PhysicalAtlasWidthInTiles)
```

AST · строки 47–51

```
49 Объявляет — uint TileIndex = TilePhysicalAtlasCoord.y * PhysicalAtlasWidthInTiles + TilePhysicalAtlasCoord.x;
50 Возвращает LoadLumenCardTileShadowDownsampleFactor(TileIndex)
```

<a id="sym-923048"></a>

## GetLumenCardTileShadowDownsampleFactorVisualizationColor

Shaders/Private/Lumen/LumenCardTileShadowDownsampleFactor.ush, строка 53 · function

```
float3 GetLumenCardTileShadowDownsampleFactorVisualizationColor(uint2 TilePhysicalAtlasCoord,uint PhysicalAtlasWidthInTiles)
```

AST · строки 53–76

```
55 Объявляет — FTileShadowDownsampleFactor Factor = LoadLumenCardTileShadowDownsampleFactor(TilePhysicalAtlasCoord, PhysicalAtlasWidthInTiles);
57 Объявляет — uint NumTrackedLights = 0;
58 Цикл — for (uint Index = 0; Index < 4; ++Index)
60   Обновляет NumTrackedLights операцией += с countbits(Factor.Data[0][Index])
61   Обновляет NumTrackedLights операцией += с countbits(Factor.Data[1][Index])
64 Объявляет — float3 Color;
65 Выбор ветви — switch (NumTrackedLights)
67   Ветка 0
68     Записывает в Color значение float3(0.5, 0.5, 0.5)
69     Выходит из ближайшего цикла или switch — break;
70   Ветка default
71     Записывает в Color значение IntToColor(NumTrackedLights)
72     Выходит из ближайшего цикла или switch — break;
75 Возвращает Color
```

<a id="sym-923049"></a>

## WriteLumenCardTileShadowDownsampleFactor

Shaders/Private/Lumen/LumenCardTileShadowDownsampleFactor.ush, строка 80 · function

```
void WriteLumenCardTileShadowDownsampleFactor(FTileShadowDownsampleFactor Factor,uint TileIndexInPhysicalAtlas)
```

AST · строки 80–85

```
82 Объявляет — uint WriteOffset = LUMEN_CARD_TILE_SHADOW_DOWNSAMPLE_FACTOR_DWORDS / 4 * TileIndexInPhysicalAtlas;
83 Записывает в RWTileShadowDownsampleFactorAtlas[WriteOffset] значение Factor.Data[0]
84 Записывает в RWTileShadowDownsampleFactorAtlas[WriteOffset + 1] значение Factor.Data[1]
```

<a id="sym-923050"></a>

## WriteLumenCardTileShadowDownsampleFactor

Shaders/Private/Lumen/LumenCardTileShadowDownsampleFactor.ush, строка 87 · function

```
void WriteLumenCardTileShadowDownsampleFactor(FTileShadowDownsampleFactor Factor,uint2 TilePhysicalAtlasCoord,uint PhysicalAtlasWidthInTiles)
```

AST · строки 87–91

```
89 Объявляет — uint TileIndex = TilePhysicalAtlasCoord.y * PhysicalAtlasWidthInTiles + TilePhysicalAtlasCoord.x;
90 Вызывает WriteLumenCardTileShadowDownsampleFactor(Factor, TileIndex)
```

<a id="sym-923051"></a>

## SetLumenCardTileShadowDownsampleFactorForLight

Shaders/Private/Lumen/LumenCardTileShadowDownsampleFactor.ush, строка 93 · function

```
void SetLumenCardTileShadowDownsampleFactorForLight(inout FTileShadowDownsampleFactor Factor,uint LightIndex)
```

AST · строки 93–107

```
95 Объявляет — uint BitIndex = LightIndex & LUMEN_CARD_TILE_SHADOW_DOWNSAMPLE_FACTOR_DWORDS_MASK;
96 Объявляет — uint DwordIndex = BitIndex / 32;
97 Объявляет — uint Mask = 1u << BitIndex % 32;
99 Если (DwordIndex < 4)
101   Обновляет Factor.Data[0][DwordIndex] операцией |= с Mask
103 Иначе
105   Обновляет Factor.Data[1][DwordIndex - 4] операцией |= с Mask
```

<a id="sym-923052"></a>

## Main

Shaders/Private/Lumen/LumenCardVertexShader.usf, строка 25 · function

```
void Main(FVertexFactoryInput Input,out FLumenCardVSToPS Output)
```

AST с фрагментами · строки 25–50

```
30 Записывает в ResolvedView значение ResolveView()
32 Объявляет — FVertexFactoryIntermediates VFIntermediates = GetVertexFactoryIntermediates(Input);
33 Объявляет — float4 WorldPositionExcludingWPO = VertexFactoryGetWorldPosition(Input, VFIntermediates);
34 Объявляет — float4 WorldPosition = WorldPositionExcludingWPO;
35 Объявляет — float4 ClipSpacePosition;
37 Объявляет — float3x3 TangentToLocal = VertexFactoryGetTangentToLocal(Input, VFIntermediates);
38 Объявляет — FMaterialVertexParameters VertexParameters = GetMaterialVertexParameters(Input, VFIntermediates, WorldPosition.xyz, TangentToLocal);
40 Операция — ISOLATE { // Don't use WPO as Lumen cards and mesh SDF are computed without them //WorldPosition.xyz += GetMaterialWorldPositionOffset(VertexParameters); float4 RasterizedWorldPosition = VertexFactoryGetRasterizedWorldPosition(Input, VFIntermediates, WorldPosition); ClipSpacePosition = mul(RasterizedWorldPosition, ResolvedView.TranslatedWorldToClip); Output.Position = ClipSpacePosition
```

<a id="sym-923053"></a>

## ApplyDiffuseColorBoost

Shaders/Private/Lumen/LumenDiffuseColorBoost.ush, строка 6 · function

```
float3 ApplyDiffuseColorBoost(float3 DiffuseColor,float DiffuseColorBoost)
```

AST · строки 6–18

```
8 Если (DiffuseColorBoost < 1.0f)
10   Объявляет — float DiffuseLum = Luminance(DiffuseColor);
11   Объявляет — float DiffuseLumBoost = pow(DiffuseLum, DiffuseColorBoost);
12   Записывает в DiffuseColor значение min(saturate(DiffuseColor * (DiffuseLumBoost / max(DiffuseLum, 1e-8f))), 0.99f)
15 Записывает в DiffuseColor значение DiffuseColor.rgb * View.DiffuseOverrideParameter.w + View.DiffuseOverrideParameter.xyz
17 Возвращает DiffuseColor
```

<a id="sym-923054"></a>

## QuantizeForFloatRenderTarget

Shaders/Private/Lumen/LumenFloatQuantization.ush, строка 14 · function

```
float3 QuantizeForFloatRenderTarget(float3 Color,float E,const float3 QuantizationError)
```

Возвращает результат QuantizeFloatColor с аргументами Color, QuantizationError, E. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает QuantizeFloatColor(Color, QuantizationError, E)
```

<a id="sym-923055"></a>

## QuantizeForFloatRenderTarget

Shaders/Private/Lumen/LumenFloatQuantization.ush, строка 19 · function

```
float3 QuantizeForFloatRenderTarget(float3 Color,float E)
```

Возвращает результат QuantizeForFloatRenderTarget с аргументами Color, E, TargetFormatQuantizationError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает QuantizeForFloatRenderTarget(Color, E, TargetFormatQuantizationError)
```

<a id="sym-923056"></a>

## QuantizeForFloatRenderTarget

Shaders/Private/Lumen/LumenFloatQuantization.ush, строка 24 · function

```
float3 QuantizeForFloatRenderTarget(float3 Color,int3 P)
```

AST · строки 24–29

```
26 Объявляет — uint Random = Rand3DPCG16(P).x;
27 Объявляет — float E = Rand16ToFloat(Random);
28 Возвращает QuantizeForFloatRenderTarget(Color, E)
```

<a id="sym-923057"></a>

## TraceHairScreen

Shaders/Private/Lumen/LumenHairTracing.ush, строка 19 · function

```
void TraceHairScreen(float3 RayTranslatedWorldOrigin,float3 RayWorldDirection,float MaxWorldTraceDistance,float4 InHZBUvFactorAndInvFactor,float MaxIterations,float UncertainTraceRelativeDepthThreshold,float NumThicknessStepsToDetermineCertainty,inout bool bHit,inout bool bUncertain,inout float3 OutScreenUV,inout float3 OutLastVisibleScreenUV,inout float OutHitTileZ)
```

Передаёт управление TraceHZB с аргументами  HairStrands.HairOnlyDepthTexture, HairStrands.HairOnlyDepthClosestHZBTexture, HZBBaseTexelSize, HZBUVToScreenUVScaleBias, RayTranslatedWorldOrigin, RayWorldDirection, MaxWorldTraceDistance, InHZBUvFactorAndInvFactor, MaxIterations, UncertainTraceRelativeDepthThreshold, NumThicknessStepsToDetermineCertainty, 0, bHit, bUncertain, OutScreenUV, OutLastVisibleScreenUV, OutHitTileZ. Сам вызов записан как отдельная инструкция.

AST · строки 19–51

```
33 Вызывает TraceHZB( HairStrands.HairOnlyDepthTexture, HairStrands.HairOnlyDepthClosestHZBTexture, HZBBaseTexelSize, HZBUVToScreenUVScaleBias, RayTranslatedWorldOrigin, RayWorldDirection, MaxWorldTraceDistance, InHZBUvFactorAndInvFactor, MaxIterations, UncertainTraceRelativeDepthThreshold, NumThicknessStepsToDetermineCertainty, 0, bHit, bUncertain, OutScreenUV, OutLastVisibleScreenUV, OutHitTileZ)
```

<a id="sym-923058"></a>

## TraceHairVoxels

Shaders/Private/Lumen/LumenHairTracing.ush, строка 68 · function

```
void TraceHairVoxels(const uint2 PixelCoord,const float SceneDepth,const float3 SampleTranslatedWorldPosition,const float3 SampleDirection,const float TraceDistance,const bool bIsReflectionTracing,out bool bHit,out float OutTransparency,out float OutHitT)
```

AST · строки 68–136

```
80 Объявляет — float3 RayStart = SampleTranslatedWorldPosition;
81 Объявляет — float3 RayEnd = SampleTranslatedWorldPosition + SampleDirection * TraceDistance;
82 Объявляет — float4 Random = GetHairVoxelJitter2(PixelCoord.xy, View.StateFrameIndexMod8, VirtualVoxel.JitterMode);
85 Объявляет — float3 NormalizedDepthBias = 0;
87 Объявляет — const float PositionBiasScale = 0.5f;
88 Записывает в NormalizedDepthBias значение (VirtualVoxel.DepthBiasScale_Shadow * SampleDirection + PositionBiasScale * (Random.xyz * 2 - 1))
91 Объявляет — FVirtualVoxelCommonDesc CommonDesc;
92 Записывает в CommonDesc.PageCountResolution значение VirtualVoxel.PageCountResolution
93 Записывает в CommonDesc.PageTextureResolution значение VirtualVoxel.PageTextureResolution
94 Записывает в CommonDesc.PageResolution значение VirtualVoxel.PageResolution
95 Записывает в CommonDesc.PageResolutionLog2 значение VirtualVoxel.PageResolutionLog2
97 Объявляет — FHairTraversalSettings TraversalSettings = InitHairTraversalSettings();
98 Записывает в TraversalSettings.DensityScale значение bIsReflectionTracing ? VirtualVoxel.DensityScale_Shadow : VirtualVoxel.DensityScale_Environment
99 Записывает в TraversalSettings.CountThreshold значение 1
100 Записывает в TraversalSettings.DistanceThreshold значение TraceDistance
101 Записывает в TraversalSettings.bDebugEnabled значение false
102 Записывает в TraversalSettings.SteppingScale значение bIsReflectionTracing ? VirtualVoxel.SteppingScale_Shadow : VirtualVoxel.SteppingScale_Environment
103 Записывает в TraversalSettings.Random значение Random.xyz
104 Записывает в TraversalSettings.PixelRadius значение ConvertGivenDepthRadiusForProjectionType(VirtualVoxel.HairCoveragePixelRadiusAtDepth1, SceneDepth)
105 Записывает в TraversalSettings.bUseOpaqueVisibility значение false
107 Объявляет — float Transparency = 1;
108 Объявляет — float HitT = TraceDistance;
109 Объявляет — bool bHasValidHitT = false;
110 Объявляет — const uint VoxelDescCount = VirtualVoxel.NodeDescCount;
111 Цикл — for (uint VoxelDescIt = 0; Transparency > 0.01f && VoxelDescIt < VoxelDescCount; ++VoxelDescIt)
113   Объявляет — const FVirtualVoxelNodeDesc NodeDesc = UnpackVoxelNode(VirtualVoxel.NodeDescBuffer[VoxelDescIt], VirtualVoxel.PageResolution);
115   Объявляет — FHairTraversalResult Result = InitHairTraversalResult();
116   Записывает в Result значение ComputeHairCountVirtualVoxel( RayStart + NormalizedDepthBias * NodeDesc.VoxelWorldSize, RayEnd, CommonDesc, NodeDesc, VirtualVoxel.PageIndexBuffer, VirtualVoxel.PageTexture, TraversalSettings)
125   Если (Result.HitT >= 0)
127     Записывает в Transparency значение min(Transparency, saturate(1 - Result.HairCount))
128     Записывает в HitT значение min(HitT, Result.HitT)
129     Записывает в bHasValidHitT значение true
133 Записывает в bHit значение bHasValidHitT
134 Записывает в OutTransparency значение Transparency
135 Записывает в OutHitT значение HitT
```

<a id="sym-923059"></a>

## CalcPrevTranslatedWorldPositionFromGPUSceneInstanceIndex

Shaders/Private/Lumen/LumenHardwareRayTracingCommon.ush, строка 49 · function

```
float3 CalcPrevTranslatedWorldPositionFromGPUSceneInstanceIndex(float3 TranslatedWorldPosition,uint GPUSceneInstanceIndex)
```

AST · строки 49–59

```
51 Объявляет — FInstanceSceneData InstanceSceneData = GetInstanceSceneData(GPUSceneInstanceIndex);
53 Объявляет — float4x4 TranslatedWorldToLocal = DFFastToTranslatedWorld(InstanceSceneData.WorldToLocal, PrimaryView.PreViewTranslation);
54 Объявляет — float4x4 PrevLocalToTranslatedWorld = DFFastToTranslatedWorld(InstanceSceneData.PrevLocalToWorld, PrimaryView.PreViewTranslation);
56 Объявляет — float3 LocalPosition = mul(float4(TranslatedWorldPosition, 1.0), TranslatedWorldToLocal).xyz;
57 Объявляет — float3 PrevTranslatedWorldPosition = mul(float4(LocalPosition, 1.0), PrevLocalToTranslatedWorld).xyz;
58 Возвращает PrevTranslatedWorldPosition
```

<a id="sym-923060"></a>

## ClipAndDitherNearFieldMaxTraceDistance

Shaders/Private/Lumen/LumenHardwareRayTracingCommon.ush, строка 111 · function

```
float ClipAndDitherNearFieldMaxTraceDistance(float3 TranslatedWorldRayOrigin,float3 RayDirection,uint2 NoiseCoord,float NearFieldSceneRadius,float NearFieldMaxTraceDistance,float NearFieldMaxTraceDistanceDitherScale)
```

AST · строки 111–128

```
119 Объявляет — float ClippedNearFieldMaxTraceDistance = 0.0f;
121 Объявляет — float2 RaySphereHit = RayIntersectSphere(TranslatedWorldRayOrigin, RayDirection, float4(PrimaryView.TranslatedWorldCameraOrigin, NearFieldSceneRadius));
122 Если (RaySphereHit.x < 0.0f && RaySphereHit.y > 0.0f)
124   Записывает в ClippedNearFieldMaxTraceDistance значение min(RaySphereHit.y, NearFieldMaxTraceDistance) - InterleavedGradientNoise(NoiseCoord, View.StateFrameIndexMod8) * NearFieldMaxTraceDistanceDitherScale
127 Возвращает ClippedNearFieldMaxTraceDistance
```

<a id="sym-923061"></a>

## CreateRayTracedLightingContext

Shaders/Private/Lumen/LumenHardwareRayTracingCommon.ush, строка 178 · function

```
FRayTracedLightingContext CreateRayTracedLightingContext(in FRayCone RayCone,in uint2 TraceCoord,in uint LinearCoord,in uint CullingMode,uint MaxTraversalIterations,bool bMeshSectionVisibilityTest)
```

AST · строки 178–220

```
186 Объявляет — FRayTracedLightingContext Context;
187 Записывает в Context.RayCone значение RayCone
188 Записывает в Context.TraceCoord значение TraceCoord
189 Записывает в Context.LinearCoord значение LinearCoord
190 Записывает в Context.InstanceMask значение RAY_TRACING_MASK_OPAQUE
192 Записывает в Context.MaxTraversalIterations значение MaxTraversalIterations
194 Записывает в Context.MinTraceDistanceToSampleSurfaceCache значение 0.0f
196 Записывает в Context.MaxReflectionBounces значение 1
197 Записывает в Context.MaxRefractionBounces значение 0
199 Записывает в Context.CullingMode значение CullingMode
201 Записывает в Context.bHiResSurface значение false
202 Записывает в Context.bAcceptFirstHitAndEndSearch значение false
203 Записывает в Context.bIsShadowRay значение false
204 Записывает в Context.bIsFarFieldRay значение false
205 Записывает в Context.bUseBookmark значение false
206 Записывает в Context.bForceOpaque значение false
207 Записывает в Context.bMeshSectionVisibilityTest значение bMeshSectionVisibilityTest
208 Записывает в Context.bForceClosestHitShader значение false
210 Записывает в Context.HitLightingShadowMode значение 1
211 Записывает в Context.HitLightingShadowTranslucencyMode значение 1
212 Записывает в Context.bHitLightingDirectLighting значение true
213 Записывает в Context.bHitLightingSkylight значение false
214 Записывает в Context.bUseReflectionCaptures значение false
215 Записывает в Context.HitLightingShadowMaxTraceDistance значение 0.0f
217 Записывает в Context.LightingChannelMask значение 0xFF
219 Возвращает Context
```

<a id="sym-923062"></a>

## InitLumenMinimalRayResult

Shaders/Private/Lumen/LumenHardwareRayTracingCommon.ush, строка 241 · function

```
FLumenMinimalRayResult InitLumenMinimalRayResult()
```

AST · строки 241–247

```
243 Объявляет — FLumenMinimalRayResult MinimalRayResult = (FLumenMinimalRayResult)0;
244 Записывает в MinimalRayResult.bHit значение false
245 Записывает в MinimalRayResult.bCompleted значение true
246 Возвращает MinimalRayResult
```

<a id="sym-923063"></a>

## CreateRayTracedLightingResult

Shaders/Private/Lumen/LumenHardwareRayTracingCommon.ush, строка 272 · function

```
FRayTracedLightingResult CreateRayTracedLightingResult(FRayDesc Ray)
```

AST · строки 272–293

```
274 Объявляет — FRayTracedLightingResult Result;
275 Записывает в Result.bIsHit значение false
276 Записывает в Result.bIsCompleted значение true
277 Записывает в Result.bIsFarField значение false
278 Записывает в Result.bHitTwoSided значение false
279 Записывает в Result.bFrontface значение true
280 Записывает в Result.TraceHitDistance значение Ray.TMax
281 Записывает в Result.PathThroughput значение 1.0f
282 Записывает в Result.BackgroundVisibility значение float2(0, 1)
283 Записывает в Result.bIsRadianceCompleted значение true
284 Записывает в Result.Radiance значение 0
285 Записывает в Result.GeometryWorldNormal значение 0.0f
286 Записывает в Result.SceneInstanceIndex значение LUMEN_INVALID_SCENE_INSTANCE_INDEX
287 Записывает в Result.bValidSurfaceCache значение false
288 Записывает в Result.MaterialShaderIndex значение RAY_TRACING_DEFERRED_MATERIAL_KEY_INVALID
289 Записывает в Result.Bookmark.PackedData[0] значение 0xFFFFFFFF
290 Записывает в Result.Bookmark.PackedData[1] значение 0xFFFFFFFF
292 Возвращает Result
```

<a id="sym-923064"></a>

## CreateRayTracedLightingResult

Shaders/Private/Lumen/LumenHardwareRayTracingCommon.ush, строка 295 · function

```
FRayTracedLightingResult CreateRayTracedLightingResult(FRayDesc Ray,FRayTracedLightingContext Context,FLumenMinimalRayResult MinimalRayResult,FSurfaceCacheSample SurfaceCacheSample)
```

AST · строки 295–330

```
301 Объявляет — FRayTracedLightingResult Result = CreateRayTracedLightingResult(Ray);
302 Записывает в Result.TraceHitDistance значение Ray.TMax
303 Записывает в Result.bIsHit значение MinimalRayResult.bHit
304 Записывает в Result.bIsCompleted значение MinimalRayResult.bCompleted
305 Записывает в Result.bIsFarField значение Context.bIsFarFieldRay
306 Записывает в Result.bHitTwoSided значение MinimalRayResult.bTwoSided
307 Записывает в Result.bFrontface значение MinimalRayResult.bFrontFace
309 Если (MinimalRayResult.bHit)
311   Записывает в Result.TraceHitDistance значение MinimalRayResult.HitT
312   Записывает в Result.MaterialShaderIndex значение MinimalRayResult.MaterialShaderIndex
313   Записывает в Result.Bookmark значение MinimalRayResult.Bookmark
314   Записывает в Result.bIsRadianceCompleted значение SurfaceCacheSample.bValid
315   Записывает в Result.Radiance значение SurfaceCacheSample.Radiance
316   Записывает в Result.GeometryWorldNormal значение MinimalRayResult.HitNormal
317   Записывает в Result.SceneInstanceIndex значение MinimalRayResult.SceneInstanceIndex
321 Если (!Result.bIsHit && !Result.bIsCompleted)
323   Записывает в Result.bIsHit значение true
324   Записывает в Result.TraceHitDistance значение Ray.TMax
325   Записывает в Result.bIsRadianceCompleted значение true
326   Записывает в Result.Radiance значение float3(0.0f, 0.0f, 0.0f)
329 Возвращает Result
```

<a id="sym-923065"></a>

## TraceLumenHitLightingRay

Shaders/Private/Lumen/LumenHardwareRayTracingCommon.ush, строка 333 · function

```
bool TraceLumenHitLightingRay(in RaytracingAccelerationStructure TLAS,in FRayDesc Ray,inout FRayTracedLightingContext Context,inout FLumenRayHitBookmark Bookmark,inout FPackedMaterialClosestHitPayload Payload)
```

AST · строки 333–358

```
340 Объявляет — uint RayFlags = Context.bForceOpaque ? RAY_FLAG_FORCE_OPAQUE : 0;
343 Ветка препроцессора — #if AVOID_SELF_INTERSECTIONS_MODE == AVOID_SELF_INTERSECTIONS_MODE_DISABLED
345   Обновляет RayFlags операцией |= с Context.CullingMode
349 Если (Context.bUseBookmark)
351   Вызывает TraceLumenShadingRay(TLAS, RayFlags, Context.InstanceMask, RAY_TRACING_SHADER_SLOT_MATERIAL, RAY_TRACING_NUM_SHADER_SLOTS, 0, Ray.GetNativeDesc(), Bookmark, Payload)
353 Иначе
355   Вызывает TraceLumenShadingRay(TLAS, RayFlags, Context.InstanceMask, RAY_TRACING_SHADER_SLOT_MATERIAL, RAY_TRACING_NUM_SHADER_SLOTS, 0, Ray.GetNativeDesc(), Payload)
357 Возвращает Payload.IsHit()
```

<a id="sym-923066"></a>

## LumenMinimalRayAnyHitShader

Shaders/Private/Lumen/LumenHardwareRayTracingCommon.ush, строка 365 · function

```
bool LumenMinimalRayAnyHitShader(uint UserData,float HitT,bool bHitBackFace,bool bShadowRay)
```

AST · строки 365–405

```
367 Объявляет — const bool bIsAlphaMasked = (UserData >> 28) & 0x1;
368 Объявляет — const bool bCastRayTracedShadows = (UserData >> 29) & 0x1;
369 Объявляет — const bool bIsTwoSided = (UserData >> 30) & 0x1;
370 Объявляет — const bool bIsTranslucent = (UserData >> 31) & 0x1;
372 Если (!bCastRayTracedShadows && bShadowRay)
374   Возвращает false
378 Если (bIsTranslucent && LumenHardwareRayTracingUniformBuffer.SkipTranslucent > 0.0f)
380   Возвращает false
383 Ветка препроцессора — #if AVOID_SELF_INTERSECTIONS_MODE == AVOID_SELF_INTERSECTIONS_MODE_AHS
385   Если (bIsTwoSided)
388     Если (HitT < LumenHardwareRayTracingUniformBuffer.SkipTwoSidedHitDistance)
390       Возвращает false
393   Иначе
393     Если (bHitBackFace)
396       Если (HitT < LumenHardwareRayTracingUniformBuffer.SkipBackFaceHitDistance)
398         Возвращает false
404 Возвращает true
```

<a id="sym-923067"></a>

## FLumenTraceRayInlineCallback::OnAnyHit

Shaders/Private/Lumen/LumenHardwareRayTracingCommon.ush, строка 414 · function

```
bool FLumenTraceRayInlineCallback::OnAnyHit(float3 ObjectRayOrigin,float3 ObjectRayDirection,FTraceRayInlineResult Hit)
```

AST · строки 414–433

```
418 Объявляет — uint InstanceContributionIndex = Hit.InstanceContributionToHitGroupIndex / RAY_TRACING_NUM_SHADER_SLOTS;
419 Объявляет — uint HitGroupIndex = Hit.GeometryIndex + InstanceContributionIndex;
420 Объявляет — FHitGroupRootConstants HitData = HitGroupData[HitGroupIndex];
422 Ветка препроцессора — #if MEGA_LIGHTS_LIGHTING_CHANNELS
423   Объявляет — FInstanceSceneData InstanceData = GetInstanceSceneData(Hit.InstanceID);
424   Объявляет — uint PrimLightingChannelMask = GetPrimitive_LightingChannelMask(InstanceData.PrimitiveId);
426   Если ((LightingChannelMask & PrimLightingChannelMask) == 0)
428     Возвращает false
432 Возвращает LumenMinimalRayAnyHitShader(HitData.UserData, Hit.HitT, /*bHitBackFace*/ !Hit.bIsFrontFace, bShadowRay)
```

<a id="sym-923068"></a>

## TraceLumenMinimalRay

Shaders/Private/Lumen/LumenHardwareRayTracingCommon.ush, строка 439 · function

```
FLumenMinimalRayResult TraceLumenMinimalRay(in RaytracingAccelerationStructure TLAS,FRayDesc Ray,inout FRayTracedLightingContext Context)
```

AST с фрагментами · строки 439–643

```
444 Объявляет — FLumenMinimalPayload Payload = (FLumenMinimalPayload)0;
445 Объявляет — FLumenMinimalRayResult MinimalRayResult = InitLumenMinimalRayResult();
447 Вызывает Payload.SetIsShadowRay(Context.bIsShadowRay)
449 Объявляет — uint RayFlags = 0;
450 Обновляет RayFlags операцией |= с Context.bAcceptFirstHitAndEndSearch ? RAY_FLAG_ACCEPT_FIRST_HIT_AND_END_SEARCH : 0
451 Обновляет RayFlags операцией |= с Context.bMeshSectionVisibilityTest ? 0 : RAY_FLAG_FORCE_OPAQUE
454 Если (Context.bIsShadowRay && !Context.bForceClosestHitShader)
456   Обновляет RayFlags операцией |= с RAY_FLAG_SKIP_CLOSEST_HIT_SHADER
460 Ветка препроцессора — #if AVOID_SELF_INTERSECTIONS_MODE == AVOID_SELF_INTERSECTIONS_MODE_DISABLED
462   Обновляет RayFlags операцией |= с Context.CullingMode
466 Ветка препроцессора — #if AVOID_SELF_INTERSECTIONS_MODE == AVOID_SELF_INTERSECTIONS_MODE_AHS
469   Объявляет — const float AvoidSelfIntersectionsDistance = max(LumenHardwareRayTracingUniformBuffer.SkipTwoSidedHitDistance, LumenHardwareRayTracingUniformBuffer.SkipBackFaceHitDistance);
470   Если (Ray.TMin < AvoidSelfIntersectionsDistance)
472     Обновляет RayFlags операцией &= с ~RAY_FLAG_FORCE_OPAQUE
473     Обновляет RayFlags операцией |= с RAY_FLAG_FORCE_NON_OPAQUE
478 Ветка препроцессора — #if MEGA_LIGHTS_LIGHTING_CHANNELS
479   Объявляет — const uint DefaultLightingChannelMask = 1;
481   Если ((Context.LightingChannelMask & RayTracingSceneLightingChannelAndMask) != 0)
485   Иначе
485     Если (Context.LightingChannelMask & DefaultLightingChannelMask)
488       Обновляет RayFlags операцией &= с ~RAY_FLAG_FORCE_OPAQUE
490     Иначе
493       Обновляет RayFlags операцией &= с ~RAY_FLAG_FORCE_OPAQUE
494       Обновляет RayFlags операцией |= с RAY_FLAG_FORCE_NON_OPAQUE
498 Ветка препроцессора — #if LUMEN_HARDWARE_INLINE_RAYTRACING
500   Объявляет — FTraceRayInlineContext TraceRayInlineContext = CreateTraceRayInlineContext();
501   Записывает в TraceRayInlineContext.MaxIterations значение Context.MaxTraversalIterations
502   Ветка препроцессора — #if PLATFORM_SUPPORTS_RAYTRACING_CLUSTER_OPS && NANITE_RAY_TRACING
503     Записывает в TraceRayInlineContext.bOutputClusterID значение UsingCLAS
506   Объявляет — FLumenTraceRayInlineCallback LumenCallback;
507   Записывает в LumenCallback.HitGroupData значение Context.HitGroupData
508   Записывает в LumenCallback.bShadowRay значение Context.bIsShadowRay
509   Записывает в LumenCallback.LightingChannelMask значение Context.LightingChannelMask
510   Объявляет — FTraceRayInlineResult TraceResult = TraceRayInlineWithCallback(TLAS, RayFlags, Context.InstanceMask, Ray.GetNativeDesc(), TraceRayInlineContext, LumenCallback);
512   Если (TraceResult.IsHit())
514     Записывает в Payload.HitT значение TraceResult.HitT
518     Объявляет — uint InstanceContributionIndex = TraceResult.InstanceContributionToHitGroupIndex / RAY_TRACING_NUM_SHADER_SLOTS;
519     Объявляет — uint HitGroupIndex = TraceResult.GeometryIndex + InstanceContributionIndex;
521     Объявляет — FHitGroupRootConstants HitData = Context.HitGroupData[HitGroupIndex];
523     Вызывает Payload.SetGPUSceneInstanceIndex(TraceResult.InstanceID)
525     Объявляет — uint MaterialShaderIndex = HitData.UserData & LUMEN_MATERIAL_SHADER_INDEX_MASK;
526     Вызывает Payload.SetMaterialShaderIndex(MaterialShaderIndex)
528     Объявляет — uint bIsTranslucent = (HitData.UserData >> 31) & 0x1;
529     Вызывает Payload.SetIsTranslucent(bIsTranslucent)
531     Объявляет — uint bIsTwoSided = (HitData.UserData >> 30) & 0x1;
532     Вызывает Payload.SetIsTwoSided(bIsTwoSided)
534     Объявляет — uint bIsAlphaMasked = (HitData.UserData >> 28) & 0x1;
535     Вызывает Payload.SetIsAlphaMasked(bIsAlphaMasked)
537     Объявляет — uint bIsDynamicGeometry = (HitData.UserData >> 27) & 0x1;
538     Вызывает Payload.SetIsDynamicGeometry(bIsDynamicGeometry)
540     Вызывает Payload.SetFrontFace(TraceResult.bIsFrontFace)
542     Объявляет — float3 WorldNormal;
544     Ветка препроцессора — #if PLATFORM_SUPPORTS_INLINE_RAY_TRACING_TRIANGLE_NORMALS
545       Записывает в WorldNormal значение TraceResult.WorldGeometryNormal
546       Ветка препроцессора — #elif PLATFORM_SUPPORTS_INLINE_RAY_TRACING_TRIANGLE_ATTRIBUTES
547         Объявляет — float3 LocalEdges[2];
548         Ветка препроцессора — # if NANITE_RAY_TRACING
549           Объявляет — FInstanceSceneData InstanceData = GetInstanceSceneData(TraceResult.InstanceID);
550           Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveData(InstanceData.PrimitiveId);
552           Ветка препроцессора — # if PLATFORM_SUPPORTS_RAYTRACING_CLUSTER_OPS
553             Если (UsingCLAS && PrimitiveData.NaniteResourceID != uint(-1))
555               Объявляет — const uint AssemblyTransformIndex = NANITE_MAX_ASSEMBLY_TRANSFORMS;
557               Объявляет — const uint PageIndex = TraceResult.ClusterID & NANITE_MAX_GPU_PAGES_MASK;
558               Объявляет — const uint ClusterIndex = (TraceResult.ClusterID >> NANITE_MAX_GPU_PAGES_BITS) & NANITE_MAX_CLUSTERS_PER_PAGE_MASK;
560               Вызывает GetNaniteTriangleEdges( PageIndex, ClusterIndex, TraceResult.PrimitiveIndex, AssemblyTransformIndex, PrimitiveData.NaniteAssemblyTransformOffset, LocalEdges[0], LocalEdges[1])
569             Фрагмент с неоднозначным синтаксисом — else
571           Если (PrimitiveData.NaniteRayTracingDataOffset != uint(-1))
573             Объявляет — const uint HitGroupFirstPrimitive = GetInlineRayTracingHitGroupFirstPrimitive( Context.RayTracingSceneMetadata, TraceResult.InstanceContributionToHitGroupIndex, RAY_TRACING_NUM_SHADER_SLOTS, TraceResult.GeometryIndex );
580             Вызывает GetNaniteTriangleEdges(PrimitiveData.NaniteRayTracingDataOffset + HitGroupFirstPrimitive + TraceResult.PrimitiveIndex, PrimitiveData.NaniteAssemblyTransformOffset, LocalEdges[0], LocalEdges[1])
582           Фрагмент с неоднозначным синтаксисом — else
585         Объявляет — FTriangleBaseAttributes Attributes = LoadInlineRayTracingTriangleAttributes( Context.RayTracingSceneMetadata, TraceResult.InstanceContributionToHitGroupIndex, RAY_TRACING_NUM_SHADER_SLOTS, TraceResult.GeometryIndex, TraceResult.PrimitiveIndex );
593         Записывает в LocalEdges[0] значение Attributes.LocalPositions[1] - Attributes.LocalPositions[0]
594         Записывает в LocalEdges[1] значение Attributes.LocalPositions[2] - Attributes.LocalPositions[0]
597         Объявляет — const float3 LocalNormal = cross(LocalEdges[1], LocalEdges[0]);
598         Записывает в WorldNormal значение normalize(mul(LocalNormal, (float3x3)TraceResult.WorldToObject3x4))
599         Ветка препроцессора — #else // !PLATFORM_SUPPORTS_INLINE_RAY_TRACING_TRIANGLE_ATTRIBUTES
600           Записывает в WorldNormal значение 0.0f
603     Вызывает Payload.SetWorldNormal(WorldNormal)
605     Ветка препроцессора — #if ENABLE_TRACING_FEEDBACK
606       Если (Payload.IsDynamicGeometry())
608         Записывает в Context.RWInstanceHitCountBuffer[TraceResult.InstanceIndex] значение 1
612     Записывает в MinimalRayResult.Bookmark.PackedData значение TraceResult.Bookmark
614   Иначе
616     Вызывает Payload.SetMiss()
619   Записывает в MinimalRayResult.bCompleted значение TraceResult.bIsCompleted
620   Записывает в MinimalRayResult.NumIterations значение TraceResult.TraversalStatistics.TriangleIntersectionCount + TraceResult.TraversalStatistics.NodeIntersectionCount + TraceResult.TraversalStatistics.ClusterIntersectionCount
622   Ветка препроцессора — #else
625     Объявляет — const uint ShaderSlotIndex = AVOID_SELF_INTERSECTIONS_MODE == AVOID_SELF_INTERSECTIONS_MODE_AHS ? RAY_TRACING_SHADER_SLOT_SHADOW : RAY_TRACING_SHADER_SLOT_MATERIAL;
626     Вызывает TraceLumenRay(TLAS, RayFlags, Context.InstanceMask, ShaderSlotIndex, RAY_TRACING_NUM_SHADER_SLOTS, 0, Ray.GetNativeDesc(), Payload, MinimalRayResult.Bookmark)
630 Записывает в MinimalRayResult.bHit значение Payload.IsHit()
631 Если (MinimalRayResult.bHit)
633   Записывает в MinimalRayResult.bTranslucent значение Payload.IsTranslucent()
634   Записывает в MinimalRayResult.bTwoSided значение Payload.IsTwoSided()
635   Записывает в MinimalRayResult.bFrontFace значение Payload.IsFrontFace()
636   Записывает в MinimalRayResult.bAlphaMasked значение Payload.IsAlphaMasked()
637   Записывает в MinimalRayResult.HitNormal значение Payload.IsFrontFace() ? Payload.GetWorldNormal() : -Payload.GetWorldNormal()
638   Записывает в MinimalRayResult.HitT значение Payload.HitT
639   Записывает в MinimalRayResult.SceneInstanceIndex значение Payload.GetGPUSceneInstanceIndex()
640   Записывает в MinimalRayResult.MaterialShaderIndex значение Payload.GetMaterialShaderIndex()
642 Возвращает MinimalRayResult
```

<a id="sym-923069"></a>

## CalculateSurfaceCacheLighting

Shaders/Private/Lumen/LumenHardwareRayTracingCommon.ush, строка 647 · function

```
FSurfaceCacheSample CalculateSurfaceCacheLighting(FRayDesc Ray,FRayTracedLightingContext Context,float3 RayHitTranslatedWorldPosition,float3 RayHitWorldNormal,float HitDistance,uint SceneInstanceIndex)
```

AST · строки 647–679

```
656 Объявляет — float InterpolateRadius = tan(Context.RayCone.SpreadAngle) * HitDistance;
657 Объявляет — float SurfaceCacheDepthBias = Context.bIsFarFieldRay ? 1000.0f : SurfaceCacheSamplingDepthBias;
658 Объявляет — const uint MeshCardsIndex = GetMeshCardsIndexFromSceneInstanceIndex(SceneInstanceIndex);
660 Объявляет — FSurfaceCacheSample SurfaceCacheSample = EvaluateRayHitFromSurfaceCache( Context.TraceCoord, MeshCardsIndex, RayHitTranslatedWorldPosition - DFHackToFloat(PrimaryView.PreViewTranslation), // LUMEN_LWC_TODO RayHitWorldNormal, InterpolateRadius, SurfaceCacheDepthBias, Context.bHiResSurface );
671 Если (HitDistance < Context.MinTraceDistanceToSampleSurfaceCache)
673   Записывает в SurfaceCacheSample.Radiance значение float3(0, 0, 0)
674   Записывает в SurfaceCacheSample.DirectLighting значение float3(0, 0, 0)
675   Записывает в SurfaceCacheSample.IndirectLighting значение float3(0, 0, 0)
678 Возвращает SurfaceCacheSample
```

<a id="sym-923070"></a>

## SampleLumenMinimalRayHit

Shaders/Private/Lumen/LumenHardwareRayTracingCommon.ush, строка 681 · function

```
FSurfaceCacheSample SampleLumenMinimalRayHit(FRayDesc Ray,FRayTracedLightingContext Context,FLumenMinimalRayResult MinimalRayResult)
```

AST · строки 681–713

```
686 Объявляет — float3 RayHitWorldNormal = MinimalRayResult.HitNormal;
687 Объявляет — float3 RayHitTranslatedWorldPosition = Ray.Origin + Ray.Direction * MinimalRayResult.HitT;
689 Объявляет — FSurfaceCacheSample SurfaceCacheSample = CalculateSurfaceCacheLighting( Ray, Context, RayHitTranslatedWorldPosition, RayHitWorldNormal, MinimalRayResult.HitT, MinimalRayResult.SceneInstanceIndex);
698 Если (!(MinimalRayResult.bFrontFace || MinimalRayResult.bTwoSided))
700   Если (SurfaceCacheSample.bHeightfield)
703     Записывает в SurfaceCacheSample.Radiance значение 0.0f
705   Иначе
707     Записывает в SurfaceCacheSample.Radiance значение 0.0f
708     Записывает в SurfaceCacheSample.bValid значение false
712 Возвращает SurfaceCacheSample
```

<a id="sym-923071"></a>

## TraceDeferredMaterialRay

Shaders/Private/Lumen/LumenHardwareRayTracingCommon.ush, строка 716 · function

```
bool TraceDeferredMaterialRay(in RaytracingAccelerationStructure TLAS,in FRayDesc Ray,inout FRayTracedLightingContext Context,inout FDeferredMaterialPayload DeferredMaterialPayload)
```

AST · строки 716–734

```
723 Записывает в DeferredMaterialPayload значение (FDeferredMaterialPayload)0
724 Записывает в DeferredMaterialPayload.SortKey значение RAY_TRACING_DEFERRED_MATERIAL_KEY_RAY_MISS
725 Записывает в DeferredMaterialPayload.PixelCoordinates значение (Context.TraceCoord.y << 16) | Context.TraceCoord.x
727 Объявляет — uint RayFlags = RAY_FLAG_FORCE_OPAQUE;
728 Обновляет RayFlags операцией |= с Context.CullingMode
730 Объявляет — FRayIntersectionBookmark Bookmark = (FRayIntersectionBookmark)0;
731 Вызывает TraceDeferredMaterialGatherRay(TLAS, RayFlags, Context.InstanceMask, Ray.GetNativeDesc(), Bookmark, DeferredMaterialPayload)
733 Возвращает DeferredMaterialPayload.IsHit()
```

<a id="sym-923072"></a>

## CalculateDirectLighting

Shaders/Private/Lumen/LumenHardwareRayTracingCommon.ush, строка 736 · function

```
float3 CalculateDirectLighting(in RaytracingAccelerationStructure TLAS,in RaytracingAccelerationStructure FarFieldTLAS,in FRayDesc Ray,in FRayTracedLightingContext Context,inout FPackedMaterialClosestHitPayload Payload,FRandomSequence RandSequence,float3 RayHitTranslatedWorldPosition,float3 RayHitWorldNormal)
```

AST · строки 736–768

```
746 Вызывает Payload.SetIndirectLightingRay()
748 Объявляет — float3 DirectLighting = 0.0f;
749 Вызывает AccumulateResults( Payload, RayHitTranslatedWorldPosition, Ray.Direction, TLAS, FarFieldTLAS, RandSequence, Context.TraceCoord, /*MaxNormalBias*/ 0.05f, Context.HitLightingShadowMaxTraceDistance, Context.HitLightingShadowMode, Context.HitLightingShadowTranslucencyMode, Context.bHitLightingDirectLighting, /*bShouldDoEmissiveAndIndirectLighting*/ false, /*bTopLayerRayTraceSkyLightContribution*/ false, /*bDecoupleSampleGeneration*/ false, Context.RayCone, DirectLighting)
767 Возвращает DirectLighting
```

<a id="sym-923073"></a>

## GetLumenHitLightingMaterial

Shaders/Private/Lumen/LumenHardwareRayTracingCommon.ush, строка 786 · function

```
FLumenHitLightingMaterial GetLumenHitLightingMaterial(FRayTracedLightingContext Context,FPackedMaterialClosestHitPayload PackedPayload,FRayDesc Ray)
```

AST · строки 786–870

```
788 Объявляет — FLumenHitLightingMaterial LumenMaterial;
789 Записывает в LumenMaterial.TopLayerSpecularColor значение 0.0f
790 Записывает в LumenMaterial.TopLayerRoughness значение 1.0f
791 Записывает в LumenMaterial.ApproxFullyRoughDiffuseColor значение 0.0f
792 Записывает в LumenMaterial.DiffuseColor значение 0.0f
793 Записывает в LumenMaterial.ApproxFullyRoughSpecularColor значение 0.0f
794 Записывает в LumenMaterial.RefractedThroughputPreCoverage значение 1.f
796 Объявляет — float3 DiffuseAndSubsurfaceColor = 0.0f;
797 Объявляет — float3 SpecularColor = 0.0f;
799 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1
801   Ветка препроцессора — #if SUBSTRATE_MATERIALCONTAINER_IS_VIEWRESOURCE == 0
802     Объявляет — const float3 V = -Ray.Direction;
804     Объявляет — const FSubstrateIntegrationSettings Settings = InitSubstrateIntegrationSettings(false /*bForceFullyRough*/, true /*bRoughDiffuseEnabled*/, 0 /*PeelLayersAboveDepth*/, false/*bRoughnessTracking*/);
805     Объявляет — FSubstrateAddressing SubstrateAddressing = GetSubstratePixelDataByteOffset(0, 0, 0);
806     Объявляет — FSubstratePixelHeader SubstratePixelHeader = UnpackSubstrateHeaderIn(PackedPayload.SubstrateData, SubstrateAddressing, PackedPayload.SubstrateData);
809     Если (SubstratePixelHeader.ClosureCount > 0)
811       Объявляет — FSubstrateBSDF BSDF = UnpackSubstrateBSDF(PackedPayload.SubstrateData, SubstrateAddressing, SubstratePixelHeader);
812       Если (SubstrateIsBSDFVisible(BSDF))
815         Объявляет — FSubstrateBSDFContext SubstrateBSDFContext = SubstrateCreateBSDFContext(SubstratePixelHeader, BSDF, SubstrateAddressing, V);
816         Записывает в SubstrateBSDFContext.PixelCoord значение Context.TraceCoord
817         Объявляет — const float3 BSDFThroughput = LuminanceWeight(SubstrateBSDFContext, BSDF);
820         Объявляет — FSubstrateEnvLightResult SubstrateEnvLight = SubstrateEvaluateForEnvLight(SubstrateBSDFContext, true /*bEnableSpecular*/, Settings);
822         Обновляет DiffuseAndSubsurfaceColor операцией += с BSDFThroughput * (SubstrateEnvLight.DiffuseWeight + SubstrateEnvLight.DiffuseBackFaceWeight)
823         Обновляет SpecularColor операцией += с BSDFThroughput * SubstrateEnvLight.SpecularWeight
828     Объявляет — FSubstrateTopLayerData SubstrateTopLayerData = SubstrateUnpackTopLayerData(PackedPayload.SubstrateData.PackedTopLayerData);
829     Записывает в LumenMaterial.TopLayerRoughness значение SubstrateTopLayerData.Roughness
830     Записывает в LumenMaterial.TopLayerSpecularColor значение SpecularColor
831     Записывает в LumenMaterial.RefractedThroughputPreCoverage значение PackedPayload.GetTransmittancePreCoverage()
834   Ветка препроцессора — #else
836     Записывает в DiffuseAndSubsurfaceColor значение PackedPayload.GetDiffuseColor()
837     Записывает в SpecularColor значение PackedPayload.GetSpecularColor()
839     Записывает в LumenMaterial.TopLayerRoughness значение PackedPayload.GetRoughness()
842     Объявляет — float NoV = saturate(dot(-Ray.Direction, PackedPayload.GetWorldNormal()));
843     Записывает в LumenMaterial.TopLayerSpecularColor значение EnvBRDF(SpecularColor, LumenMaterial.TopLayerRoughness, NoV)
845     Объявляет — const uint ShadingModelID = PackedPayload.GetShadingModelID();
846     Если (ShadingModelID == SHADINGMODELID_TWOSIDED_FOLIAGE || ShadingModelID == SHADINGMODELID_SUBSURFACE)
849       Обновляет DiffuseAndSubsurfaceColor операцией += с Pow2(PackedPayload.GetCustomData().xyz)
854 Записывает в LumenMaterial.DiffuseColor значение ApplyDiffuseColorBoost(DiffuseAndSubsurfaceColor, DiffuseColorBoost)
855 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1
856   Записывает в LumenMaterial.ApproxFullyRoughSpecularColor значение SpecularColor
858   Записывает в LumenMaterial.Ior значение PackedPayload.GetRayCone().Width
859   Если (LumenMaterial.Ior < 0.0f)
861     Записывает в LumenMaterial.Ior значение DielectricF0RGBToIor(SpecularColor)
863   Ветка препроцессора — #else
864     Вызывает EnvBRDFApproxFullyRough(LumenMaterial.ApproxFullyRoughSpecularColor, SpecularColor)
865     Записывает в LumenMaterial.Ior значение PackedPayload.GetIor()
867 Записывает в LumenMaterial.ApproxFullyRoughDiffuseColor значение LumenMaterial.DiffuseColor + LumenMaterial.ApproxFullyRoughSpecularColor
869 Возвращает LumenMaterial
```

<a id="sym-923074"></a>

## CalculateLightingAtHit

Shaders/Private/Lumen/LumenHardwareRayTracingCommon.ush, строка 872 · function

```
float3 CalculateLightingAtHit(RaytracingAccelerationStructure TLAS,RaytracingAccelerationStructure FarFieldTLAS,FRayDesc Ray,FRayTracedLightingContext Context,FRandomSequence RandSequence,FLumenHitLightingMaterial LumenMaterial,float NextReflectionRayAlpha,inout FPackedMaterialClosestHitPayload Payload)
```

AST · строки 872–958

```
882 Объявляет — float3 Radiance = 0;
883 Объявляет — float3 RayHitTranslatedWorldPosition = Ray.Origin + Ray.Direction * Payload.HitT;
885 Если (Context.bHitLightingDirectLighting)
887   Обновляет Radiance операцией += с CalculateDirectLighting(TLAS, FarFieldTLAS, Ray, Context, Payload, RandSequence, RayHitTranslatedWorldPosition, Payload.GetWorldNormal())
890 Если (Context.bHitLightingSkylight)
893   Обновляет Radiance операцией += с LumenMaterial.DiffuseColor * Payload.GetIndirectIrradiance()
896   Если (Context.bUseReflectionCaptures)
898     Если (1.0f - NextReflectionRayAlpha > 0.0f)
900       Объявляет — const bool bSkyLightAffectReflection = ShouldSkyLightAffectReflection();
901       Объявляет — float3 R = reflect(Ray.Direction, Payload.GetWorldNormal());
902       Объявляет — const float NoV = saturate(dot(-Ray.Direction, Payload.GetWorldNormal()));
903       Объявляет — const float RoughnessSq = LumenMaterial.TopLayerRoughness * LumenMaterial.TopLayerRoughness;
904       Объявляет — const float SpecularOcclusion = GetSpecularOcclusion(NoV, RoughnessSq, 1.0);
905       Обновляет Radiance операцией += с LumenMaterial.TopLayerSpecularColor * SpecularOcclusion * (1.0f - NextReflectionRayAlpha) * CompositeReflectionCapturesAndSkylightTWS( 1.0, // CompositeAlpha RayHitTranslatedWorldPosition, R, LumenMaterial.TopLayerRoughness, 0.0, // IndirectIrradiance, 1.0, // IndirectSpecularOcclusion 0.0, // ExtraIndirectSpecular ForwardLightStruct.NumReflectionCaptures, 0, // ReflectionCapturesStartIndex 0, bSkyLightAffectReflection)
920   Иначе
922     Обновляет Radiance операцией += с LumenMaterial.ApproxFullyRoughSpecularColor * (1.0f - NextReflectionRayAlpha) * Payload.GetIndirectIrradiance()
925 Иначе
927   Объявляет — float3 RayHitGeometryWorldNormal = Payload.GetGeometryNormal();
930   Если (Payload.IsTwoSided() && !Payload.IsFrontFace())
932     Записывает в RayHitGeometryWorldNormal значение -RayHitGeometryWorldNormal
935   Объявляет — FSurfaceCacheSample SurfaceCacheSample = CalculateSurfaceCacheLighting( Ray, Context, RayHitTranslatedWorldPosition, RayHitGeometryWorldNormal, Payload.HitT, Payload.GetSceneInstanceIndex());
943   Если (!Context.bHitLightingDirectLighting && !Context.bHitLightingSkylight)
945     Обновляет Radiance операцией += с Diffuse_Lambert(LumenMaterial.ApproxFullyRoughDiffuseColor) * (SurfaceCacheSample.DirectLighting + SurfaceCacheSample.IndirectLighting)
947   Иначе
950     Обновляет Radiance операцией += с Diffuse_Lambert(LumenMaterial.DiffuseColor) * SurfaceCacheSample.IndirectLighting
953     Обновляет Radiance операцией += с Diffuse_Lambert(LumenMaterial.ApproxFullyRoughSpecularColor) * (1.0f - NextReflectionRayAlpha) * SurfaceCacheSample.IndirectLighting
957 Возвращает Radiance
```

<a id="sym-923075"></a>

## TraceAndCalculateRayTracedLighting

Shaders/Private/Lumen/LumenHardwareRayTracingCommon.ush, строка 963 · function

```
FRayTracedLightingResult TraceAndCalculateRayTracedLighting(in RaytracingAccelerationStructure TLAS,in RaytracingAccelerationStructure FarFieldTLAS,in FRayDesc Ray,in FRayTracedLightingContext Context,inout FLumenRayHitBookmark Bookmark)
```

AST с фрагментами · строки 963–1177

```
971 Объявляет — FRandomSequence RandSequence = RandomSequenceCreate(Context.LinearCoord, View.StateFrameIndex);
973 Объявляет — FRayTracedLightingResult Result = CreateRayTracedLightingResult(Ray);
974 Записывает в Result.bIsHit значение false
975 Записывает в Result.TraceHitDistance значение Ray.TMax
977 Ветка препроцессора — #if !RECURSIVE_REFLECTION_TRACES
979   Записывает в Context.MaxReflectionBounces значение 1
983 Объявляет — float3 RefractionPathThroughput = 1.0f;
984 Объявляет — uint RefractionIndex = 0;
985 Ветка препроцессора — #if RECURSIVE_REFRACTION_TRACES
990   Объявляет — const float RefractionPassThroughputThreshold = 0.01f;
991   Объявляет — const float3 RefractionDir = Ray.Direction;
992   Объявляет — float3 RefractionPos = 0;
993   Объявляет — bool bStopRefraction = false;
994   Цикл — for (RefractionIndex = 0; (any(RefractionPathThroughput >= RefractionPassThroughputThreshold) && RefractionIndex < Context.MaxRefractionBounces); ++RefractionIndex) #endif
997     Объявляет — float ReflectionPathRoughness = 0.0f;
998     Объявляет — float3 ReflectionPathThroughput = 1.0f;
999     Объявляет — float3 NextRefractionPathVertexThroughput = 1.0f;
1000     Цикл — for (uint ReflectionBounceIndex = 0; ReflectionBounceIndex < Context.MaxReflectionBounces; ++ReflectionBounceIndex)
1002       Объявляет — float NextReflectionRayAlpha = 0.0f;
1004       Объявляет — FPackedMaterialClosestHitPayload Payload = (FPackedMaterialClosestHitPayload)0;
1005       Вызывает Payload.SetLumenPayload()
1006       Вызывает Payload.SetIndirectLightingRay()
1007       Вызывает Payload.SetRandom(0.5f)
1009       Ветка препроцессора — #if RECURSIVE_REFRACTION_TRACES
1010         Обновляет Context.InstanceMask операцией |= с RAY_TRACING_MASK_TRANSLUCENT
1011         Ветка препроцессора — #else
1012           Вызывает Payload.SetIgnoreTranslucentMaterials()
1015       Если (Context.bHitLightingSkylight)
1017         Вызывает Payload.SetEnableSkyLightContribution()
1020       Если (Context.bIsFarFieldRay)
1022         Вызывает TraceLumenHitLightingRay(FarFieldTLAS, Ray, Context, Bookmark, Payload)
1024       Иначе
1026         Вызывает TraceLumenHitLightingRay(TLAS, Ray, Context, Bookmark, Payload)
1029       Ветка препроцессора — #if AVOID_SELF_INTERSECTIONS_MODE == AVOID_SELF_INTERSECTIONS_MODE_RETRACE
1030         Если (ReflectionBounceIndex == 0 && RefractionIndex == 0 && !Context.bIsFarFieldRay && Payload.IsHit())
1035           Объявляет — float SkipDistance = -1;
1037           Если (Payload.IsTwoSided() && Payload.HitT < LumenHardwareRayTracingUniformBuffer.SkipTwoSidedHitDistance)
1039             Записывает в SkipDistance значение Payload.HitT + 0.01f
1041           Иначе
1041             Если (!Payload.IsTwoSided() && !Payload.IsFrontFace() && Payload.HitT < LumenHardwareRayTracingUniformBuffer.SkipBackFaceHitDistance)
1043               Записывает в SkipDistance значение LumenHardwareRayTracingUniformBuffer.SkipBackFaceHitDistance
1046           Если (SkipDistance > 0.0f)
1048             Объявляет — float PrevTMin = Ray.TMin;
1049             Записывает в Ray.TMin значение SkipDistance
1050             Вызывает TraceLumenHitLightingRay(TLAS, Ray, Context, Bookmark, Payload)
1051             Записывает в Ray.TMin значение PrevTMin
1056       Если (Payload.IsHit() && !(Payload.IsFrontFace() || Payload.IsTwoSided()))
1059         Записывает в Result.bIsHit значение true
1060         Записывает в Result.TraceHitDistance значение Payload.HitT
1061         Записывает в Result.GeometryWorldNormal значение Payload.GetGeometryNormal()
1062         Записывает в Result.bFrontface значение Payload.IsFrontFace()
1064       Иначе
1064         Если (Payload.IsHit())
1066           Объявляет — float3 RayHitTranslatedWorldPosition = Ray.Origin + Ray.Direction * Payload.HitT;
1068           Объявляет — const float SurfaceCoverage = Payload.GetBlendingMode() == RAY_TRACING_BLEND_MODE_OPAQUE ? 1.f : Payload.GetOpacity();
1071           Объявляет — float3 Radiance = Payload.GetRadiance();
1073           Объявляет — FLumenHitLightingMaterial LumenMaterial = GetLumenHitLightingMaterial(Context, Payload, Ray);
1076           Записывает в ReflectionPathRoughness значение 1.0f - (1.0f - ReflectionPathRoughness) * (1.0f - LumenMaterial.TopLayerRoughness)
1078           Ветка препроцессора — #if RECURSIVE_REFLECTION_TRACES
1080             Если ((Context.bHitLightingDirectLighting || Context.bHitLightingSkylight) && ReflectionBounceIndex + 1 < Context.MaxReflectionBounces)
1082               Записывает в NextReflectionRayAlpha значение LumenCombineReflectionsAlpha(ReflectionPathRoughness, /*bHasBackfaceDiffuse*/ false)
1086           Обновляет Radiance операцией += с CalculateLightingAtHit(TLAS, FarFieldTLAS, Ray, Context, RandSequence, LumenMaterial, NextReflectionRayAlpha, Payload)
1088           Обновляет Result.Radiance операцией += с SurfaceCoverage * RefractionPathThroughput * ReflectionPathThroughput * Radiance
1091           Если (ReflectionBounceIndex == 0)
1093             Записывает в Result.bIsHit значение true
1094             Записывает в Result.TraceHitDistance значение Payload.HitT
1095             Записывает в Result.GeometryWorldNormal значение Payload.GetGeometryNormal()
1096             Записывает в Result.bFrontface значение Payload.IsFrontFace()
1098             Ветка препроцессора — #if RECURSIVE_REFRACTION_TRACES
1100               Записывает в RefractionPos значение RayHitTranslatedWorldPosition + RefractionDir * 0.05f
1101               Если (Payload.IsFrontFace() || Payload.IsTwoSided())
1106                 Записывает в NextRefractionPathVertexThroughput значение 1.0f - SurfaceCoverage
1107                 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1
1108                   Обновляет NextRefractionPathVertexThroughput операцией += с LumenMaterial.RefractedThroughputPreCoverage * SurfaceCoverage
1114           Если (NextReflectionRayAlpha > 0.0f)
1117             Обновляет ReflectionPathThroughput операцией *= с SurfaceCoverage * LumenMaterial.TopLayerSpecularColor
1119             Объявляет — float3 ReflectedRayOrigin = Ray.Origin + Ray.Direction * Payload.HitT + 0.05f * Payload.GetGeometryNormal();
1121             Объявляет — float GGXSamplingBias = 0.1f;
1122             Объявляет — float2 E = RandSequence.Get2D();
1123             Обновляет E.y операцией *= с 1.0f - GGXSamplingBias
1125             Объявляет — float3x3 TangentBasis = GetTangentBasis(Payload.GetWorldNormal());
1126             Объявляет — float3 TangentV = mul(TangentBasis, -Ray.Direction);
1128             Объявляет — float4 GGXSample = ImportanceSampleVisibleGGX(E, Pow2(LumenMaterial.TopLayerRoughness), TangentV);
1129             Объявляет — float3 WorldH = mul(GGXSample.xyz, TangentBasis);
1130             Объявляет — float3 ReflectedRayDirection = reflect(Ray.Direction, WorldH);
1133             Записывает в Ray.Origin значение ReflectedRayOrigin
1134             Записывает в Ray.Direction значение ReflectedRayDirection
1135             Записывает в Ray.TMin значение 0.0f
1136             Записывает в Ray.TMax значение Ray.TMax
1138           Иначе
1140             Выходит из ближайшего цикла или switch — break;
1143         Иначе
1145           Если ( ReflectionBounceIndex > 0 #if RECURSIVE_REFRACTION_TRACES || RefractionIndex > 0 #endif )
1152             Обновляет Result.Radiance операцией += с RefractionPathThroughput * ReflectionPathThroughput * EvaluateSkyRadiance(Ray.Direction)
1154           Ветка препроцессора — #if RECURSIVE_REFRACTION_TRACES
1155             Записывает в bStopRefraction значение ReflectionBounceIndex==0 && RefractionIndex > 0
1157           Выходит из ближайшего цикла или switch — break;
1161     Ветка препроцессора — #if RECURSIVE_REFRACTION_TRACES
1162       Если (bStopRefraction)
1164         Выходит из ближайшего цикла или switch — break;
1166       Обновляет RefractionPathThroughput операцией *= с NextRefractionPathVertexThroughput
1168       Записывает в Ray.Origin значение RefractionPos
1169       Записывает в Ray.Direction значение RefractionDir
1170       Записывает в Ray.TMin значение 0.0f
1171       Записывает в Ray.TMax значение Ray.TMax
1176   Возвращает Result
```

<a id="sym-923076"></a>

## TraceAndCalculateRayTracedLighting

Shaders/Private/Lumen/LumenHardwareRayTracingCommon.ush, строка 1179 · function

```
FRayTracedLightingResult TraceAndCalculateRayTracedLighting(in RaytracingAccelerationStructure TLAS,in RaytracingAccelerationStructure FarFieldTLAS,in FRayDesc Ray,inout FRayTracedLightingContext Context)
```

AST · строки 1179–1188

```
1185 Записывает в Context.bUseBookmark значение false
1186 Объявляет — FLumenRayHitBookmark Bookmark;
1187 Возвращает TraceAndCalculateRayTracedLighting(TLAS, FarFieldTLAS, Ray, Context, Bookmark)
```

<a id="sym-923077"></a>

## TraceSurfaceCacheRay

Shaders/Private/Lumen/LumenHardwareRayTracingCommon.ush, строка 1196 · function

```
FRayTracedLightingResult TraceSurfaceCacheRay(in RaytracingAccelerationStructure TLAS,FRayDesc Ray,FRayTracedLightingContext Context)
```

AST · строки 1196–1242

```
1201 Объявляет — FLumenMinimalRayResult MinimalRayResult = TraceLumenMinimalRay(TLAS, Ray, Context);
1203 Ветка препроцессора — #if AVOID_SELF_INTERSECTIONS_MODE == AVOID_SELF_INTERSECTIONS_MODE_RETRACE
1204   Если (MinimalRayResult.bHit)
1206     Объявляет — float SkipDistance = -1;
1208     Если (MinimalRayResult.bTwoSided)
1211       Если (MinimalRayResult.HitT < LumenHardwareRayTracingUniformBuffer.SkipTwoSidedHitDistance)
1213         Записывает в SkipDistance значение MinimalRayResult.HitT + 0.01f
1216     Иначе
1216       Если (!MinimalRayResult.bFrontFace)
1219         Если (MinimalRayResult.HitT < LumenHardwareRayTracingUniformBuffer.SkipBackFaceHitDistance)
1221           Записывает в SkipDistance значение LumenHardwareRayTracingUniformBuffer.SkipBackFaceHitDistance
1225     Если (SkipDistance > 0.0f)
1227       Объявляет — float PrevTMin = Ray.TMin;
1228       Записывает в Ray.TMin значение SkipDistance
1229       Записывает в MinimalRayResult значение TraceLumenMinimalRay(TLAS, Ray, Context)
1230       Записывает в Ray.TMin значение PrevTMin
1235 Объявляет — FSurfaceCacheSample SurfaceCacheSample = InitSurfaceCacheSample();
1236 Если (MinimalRayResult.bHit && MinimalRayResult.bCompleted && !Context.bIsShadowRay)
1238   Записывает в SurfaceCacheSample значение SampleLumenMinimalRayHit(Ray, Context, MinimalRayResult)
1241 Возвращает CreateRayTracedLightingResult(Ray, Context, MinimalRayResult, SurfaceCacheSample)
```

<a id="sym-923078"></a>

## TraceSurfaceCacheFarFieldRay

Shaders/Private/Lumen/LumenHardwareRayTracingCommon.ush, строка 1247 · function

```
FRayTracedLightingResult TraceSurfaceCacheFarFieldRay(in RaytracingAccelerationStructure TLAS,FRayDesc Ray,FRayTracedLightingContext Context)
```

AST · строки 1247–1268

```
1252 Записывает в Context.bIsFarFieldRay значение true
1253 Ветка препроцессора — #if FAR_FIELD_OCCLUSION_ONLY
1255   Записывает в Context.bAcceptFirstHitAndEndSearch значение true
1259 Объявляет — FLumenMinimalRayResult MinimalRayResult = TraceLumenMinimalRay(TLAS, Ray, Context);
1261 Объявляет — FSurfaceCacheSample SurfaceCacheSample = InitSurfaceCacheSample();
1262 Если (!FAR_FIELD_OCCLUSION_ONLY && MinimalRayResult.bHit)
1264   Записывает в SurfaceCacheSample значение SampleLumenMinimalRayHit(Ray, Context, MinimalRayResult)
1267 Возвращает CreateRayTracedLightingResult(Ray, Context, MinimalRayResult, SurfaceCacheSample)
```

<a id="sym-923079"></a>

## RAY_TRACING_ENTRY_CLOSEST_HIT

Shaders/Private/Lumen/LumenHardwareRayTracingMaterials.usf, строка 11 · function

```
RAY_TRACING_ENTRY_CLOSEST_HIT(LumenHardwareRayTracingMaterialCHS,FLumenMinimalPayload,Payload,FRayTracingIntersectionAttributes,Attributes)
```

AST · строки 11–39

```
15 Записывает в Payload.HitT значение RayTCurrent()
17 Объявляет — uint GPUSceneInstanceIndex = GetInstanceUserData();
18 Вызывает Payload.SetGPUSceneInstanceIndex(GPUSceneInstanceIndex)
20 Объявляет — uint MaterialShaderIndex = GetHitGroupUserData() & LUMEN_MATERIAL_SHADER_INDEX_MASK;
21 Вызывает Payload.SetMaterialShaderIndex(MaterialShaderIndex)
23 Объявляет — uint bIsTranslucent = (GetHitGroupUserData() >> 31) & 0x1;
24 Вызывает Payload.SetIsTranslucent(bIsTranslucent)
26 Объявляет — uint bIsTwoSided = (GetHitGroupUserData() >> 30) & 0x1;
27 Вызывает Payload.SetIsTwoSided(bIsTwoSided)
29 Объявляет — uint bIsAlphaMasked = (GetHitGroupUserData() >> 28) & 0x1;
30 Вызывает Payload.SetIsAlphaMasked(bIsAlphaMasked)
32 Объявляет — uint bIsDynamicGeometry = (GetHitGroupUserData() >> 27) & 0x1;
33 Вызывает Payload.SetIsDynamicGeometry(bIsDynamicGeometry)
35 Вызывает Payload.SetFrontFace(HitKind() == HIT_KIND_TRIANGLE_FRONT_FACE)
37 Объявляет — float3 WorldNormal = ComputeWorldNormal(PrimitiveIndex(), GetClusterID());
38 Вызывает Payload.SetWorldNormal(WorldNormal)
```

<a id="sym-923080"></a>

## RAY_TRACING_ENTRY_MISS

Shaders/Private/Lumen/LumenHardwareRayTracingMaterials.usf, строка 41 · function

```
RAY_TRACING_ENTRY_MISS(LumenHardwareRayTracingMaterialMS,FLumenMinimalPayload,Payload)
```

Передаёт управление Payload.SetMiss без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–45

```
44 Вызывает Payload.SetMiss()
```

<a id="sym-923081"></a>

## RAY_TRACING_ENTRY_ANY_HIT

Shaders/Private/Lumen/LumenHardwareRayTracingMaterials.usf, строка 47 · function

```
RAY_TRACING_ENTRY_ANY_HIT(LumenHardwareRayTracingMaterialAHS,FLumenMinimalPayload,Payload,FRayTracingIntersectionAttributes,Attributes)
```

AST · строки 47–64

```
54 Объявляет — const bool bAcceptHit = LumenMinimalRayAnyHitShader( GetHitGroupUserData(), RayTCurrent(), HitKind() == HIT_KIND_TRIANGLE_BACK_FACE, Payload.IsShadowRay());
60 Если (!bAcceptHit)
62   Вызывает IgnoreHit()
```

<a id="sym-923082"></a>

## FLumenMinimalPayload::SetIsTranslucent

Shaders/Private/Lumen/LumenHardwareRayTracingPayloadCommon.ush, строка 24 · function

```
void FLumenMinimalPayload::SetIsTranslucent(uint bIsTranslucent)
```

AST · строки 24–27

```
26 Записывает в PackedData[MATERIAL_INDEX] значение (PackedData[MATERIAL_INDEX] & 0x7FFFFFFF) | ((bIsTranslucent & 0x01) << 31)
```

<a id="sym-923083"></a>

## FLumenMinimalPayload::IsTranslucent

Shaders/Private/Lumen/LumenHardwareRayTracingPayloadCommon.ush, строка 29 · function

```
uint FLumenMinimalPayload::IsTranslucent()
```

AST · строки 29–33

```
31 Объявляет — uint bIsTranslucent = (PackedData[MATERIAL_INDEX] >> 31) & 0x1;
32 Возвращает bIsTranslucent
```

<a id="sym-923084"></a>

## FLumenMinimalPayload::SetIsTwoSided

Shaders/Private/Lumen/LumenHardwareRayTracingPayloadCommon.ush, строка 35 · function

```
void FLumenMinimalPayload::SetIsTwoSided(uint bIsTwoSided)
```

AST · строки 35–38

```
37 Записывает в PackedData[MATERIAL_INDEX] значение (PackedData[MATERIAL_INDEX] & 0xBFFFFFFF) | ((bIsTwoSided & 0x01) << 30)
```

<a id="sym-923085"></a>

## FLumenMinimalPayload::IsTwoSided

Shaders/Private/Lumen/LumenHardwareRayTracingPayloadCommon.ush, строка 40 · function

```
uint FLumenMinimalPayload::IsTwoSided()
```

AST · строки 40–44

```
42 Объявляет — uint bIsTwoSided = (PackedData[MATERIAL_INDEX] >> 30) & 0x1;
43 Возвращает bIsTwoSided
```

<a id="sym-923086"></a>

## FLumenMinimalPayload::SetIsShadowRay

Shaders/Private/Lumen/LumenHardwareRayTracingPayloadCommon.ush, строка 46 · function

```
void FLumenMinimalPayload::SetIsShadowRay(uint bIsShadowRay)
```

AST · строки 46–49

```
48 Записывает в PackedData[MATERIAL_INDEX] значение (PackedData[MATERIAL_INDEX] & 0xDFFFFFFF) | ((bIsShadowRay & 0x01) << 29)
```

<a id="sym-923087"></a>

## FLumenMinimalPayload::IsShadowRay

Shaders/Private/Lumen/LumenHardwareRayTracingPayloadCommon.ush, строка 51 · function

```
uint FLumenMinimalPayload::IsShadowRay()
```

AST · строки 51–55

```
53 Объявляет — uint bIsShadowRay = (PackedData[MATERIAL_INDEX] >> 29) & 0x1;
54 Возвращает bIsShadowRay
```

<a id="sym-923088"></a>

## FLumenMinimalPayload::SetIsAlphaMasked

Shaders/Private/Lumen/LumenHardwareRayTracingPayloadCommon.ush, строка 57 · function

```
void FLumenMinimalPayload::SetIsAlphaMasked(uint bIsAlphaMasked)
```

AST · строки 57–60

```
59 Записывает в PackedData[MATERIAL_INDEX] значение (PackedData[MATERIAL_INDEX] & 0xEFFFFFFF) | ((bIsAlphaMasked & 0x01) << 28)
```

<a id="sym-923089"></a>

## FLumenMinimalPayload::IsAlphaMasked

Shaders/Private/Lumen/LumenHardwareRayTracingPayloadCommon.ush, строка 62 · function

```
uint FLumenMinimalPayload::IsAlphaMasked()
```

AST · строки 62–66

```
64 Объявляет — uint bIsAlphaMasked = (PackedData[MATERIAL_INDEX] >> 28) & 0x1;
65 Возвращает bIsAlphaMasked
```

<a id="sym-923090"></a>

## FLumenMinimalPayload::SetFrontFace

Shaders/Private/Lumen/LumenHardwareRayTracingPayloadCommon.ush, строка 68 · function

```
void FLumenMinimalPayload::SetFrontFace(bool bFrontFace)
```

AST · строки 68–71

```
70 Записывает в PackedData[MATERIAL_INDEX] значение (PackedData[MATERIAL_INDEX] & 0xF7FFFFFF) | ((bFrontFace ? 1u : 0u) << 27)
```

<a id="sym-923091"></a>

## FLumenMinimalPayload::IsFrontFace

Shaders/Private/Lumen/LumenHardwareRayTracingPayloadCommon.ush, строка 73 · function

```
uint FLumenMinimalPayload::IsFrontFace()
```

AST · строки 73–77

```
75 Объявляет — uint bIsTwoSided = (PackedData[MATERIAL_INDEX] >> 27) & 0x1;
76 Возвращает bIsTwoSided
```

<a id="sym-923092"></a>

## FLumenMinimalPayload::SetIsDynamicGeometry

Shaders/Private/Lumen/LumenHardwareRayTracingPayloadCommon.ush, строка 79 · function

```
void FLumenMinimalPayload::SetIsDynamicGeometry(uint bIsDynamicGoeometry)
```

AST · строки 79–82

```
81 Записывает в PackedData[MATERIAL_INDEX] значение (PackedData[MATERIAL_INDEX] & 0xFBFFFFFF) | ((bIsDynamicGoeometry ? 1u : 0u) << 26)
```

<a id="sym-923093"></a>

## FLumenMinimalPayload::IsDynamicGeometry

Shaders/Private/Lumen/LumenHardwareRayTracingPayloadCommon.ush, строка 84 · function

```
uint FLumenMinimalPayload::IsDynamicGeometry()
```

AST · строки 84–88

```
86 Объявляет — uint bIsDynamicGeometry = (PackedData[MATERIAL_INDEX] >> 26) & 0x1;
87 Возвращает bIsDynamicGeometry
```

<a id="sym-923094"></a>

## FLumenMinimalPayload::SetMaterialShaderIndex

Shaders/Private/Lumen/LumenHardwareRayTracingPayloadCommon.ush, строка 90 · function

```
void FLumenMinimalPayload::SetMaterialShaderIndex(uint MaterialShaderIndex)
```

AST · строки 90–93

```
92 Записывает в PackedData[MATERIAL_INDEX] значение (PackedData[MATERIAL_INDEX] & 0xFF800000) | (MaterialShaderIndex & LUMEN_MATERIAL_SHADER_INDEX_MASK)
```

<a id="sym-923095"></a>

## FLumenMinimalPayload::GetMaterialShaderIndex

Shaders/Private/Lumen/LumenHardwareRayTracingPayloadCommon.ush, строка 95 · function

```
uint FLumenMinimalPayload::GetMaterialShaderIndex()
```

AST · строки 95–99

```
97 Объявляет — uint MaterialShaderIndex = PackedData[MATERIAL_INDEX] & LUMEN_MATERIAL_SHADER_INDEX_MASK;
98 Возвращает MaterialShaderIndex
```

<a id="sym-923096"></a>

## FLumenMinimalPayload::SetWorldNormal

Shaders/Private/Lumen/LumenHardwareRayTracingPayloadCommon.ush, строка 101 · function

```
void FLumenMinimalPayload::SetWorldNormal(float3 WorldNormal)
```

AST · строки 101–104

```
103 Записывает в PackedData[NORMAL_INDEX] значение PackNormalToUInt32(WorldNormal)
```

<a id="sym-923097"></a>

## FLumenMinimalPayload::GetWorldNormal

Shaders/Private/Lumen/LumenHardwareRayTracingPayloadCommon.ush, строка 106 · function

```
float3 FLumenMinimalPayload::GetWorldNormal()
```

Возвращает результат UnpackNormalFromUInt32 с аргументами PackedData[NORMAL_INDEX]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает UnpackNormalFromUInt32(PackedData[NORMAL_INDEX])
```

<a id="sym-923098"></a>

## FLumenMinimalPayload::SetGPUSceneInstanceIndex

Shaders/Private/Lumen/LumenHardwareRayTracingPayloadCommon.ush, строка 111 · function

```
void FLumenMinimalPayload::SetGPUSceneInstanceIndex(uint GPUSceneInstanceIndex)
```

AST · строки 111–114

```
113 Записывает в PackedData[GPU_SCENE_INSTANCE_INDEX] значение GPUSceneInstanceIndex
```

<a id="sym-923099"></a>

## FLumenMinimalPayload::GetGPUSceneInstanceIndex

Shaders/Private/Lumen/LumenHardwareRayTracingPayloadCommon.ush, строка 116 · function

```
uint FLumenMinimalPayload::GetGPUSceneInstanceIndex()
```

Возвращает результат asint с аргументами PackedData[GPU_SCENE_INSTANCE_INDEX]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает asint(PackedData[GPU_SCENE_INSTANCE_INDEX])
```

<a id="sym-923100"></a>

## TraceLumenShadingRay

Shaders/Private/Lumen/LumenHardwareRayTracingPlatformCommon.ush, строка 18 · function

```
void TraceLumenShadingRay(RaytracingAccelerationStructure AccelerationStructure,uint RayFlags,uint InstanceInclusionMask,uint RayContributionToHitGroupIndex,uint MultiplierForGeometryContributionToHitGroupIndex,uint MissShaderIndex,RayDesc Ray,inout FPackedMaterialClosestHitPayload Payload)
```

AST · строки 18–36

```
28 Ветка препроцессора — #if RAY_TRACING_USE_SER
29   Объявляет — NvHitObject Hit;
30   Вызывает NvTraceRayHitObject(AccelerationStructure, RayFlags, InstanceInclusionMask, RayContributionToHitGroupIndex, MultiplierForGeometryContributionToHitGroupIndex, MissShaderIndex, Ray, Payload, Hit)
31   Вызывает NvReorderThread(Hit)
32   Вызывает NvInvokeHitObject(AccelerationStructure, Hit, Payload)
33   Ветка препроцессора — #else
34     Вызывает TraceRay(AccelerationStructure, RayFlags, InstanceInclusionMask, RayContributionToHitGroupIndex, MultiplierForGeometryContributionToHitGroupIndex, MissShaderIndex, Ray, Payload)
```

<a id="sym-923101"></a>

## TraceLumenShadingRay

Shaders/Private/Lumen/LumenHardwareRayTracingPlatformCommon.ush, строка 38 · function

```
void TraceLumenShadingRay(RaytracingAccelerationStructure AccelerationStructure,uint RayFlags,uint InstanceInclusionMask,uint RayContributionToHitGroupIndex,uint MultiplierForGeometryContributionToHitGroupIndex,uint MissShaderIndex,RayDesc Ray,inout FLumenRayHitBookmark Bookmark,inout FPackedMaterialClosestHitPayload Payload)
```

AST · строки 38–57

```
49 Ветка препроцессора — #if RAY_TRACING_USE_SER
50   Объявляет — NvHitObject Hit;
51   Вызывает NvTraceRayHitObject(AccelerationStructure, RayFlags, InstanceInclusionMask, RayContributionToHitGroupIndex, MultiplierForGeometryContributionToHitGroupIndex, MissShaderIndex, Ray, Payload, Hit)
52   Вызывает NvReorderThread(Hit)
53   Вызывает NvInvokeHitObject(AccelerationStructure, Hit, Payload)
54   Ветка препроцессора — #else
55     Вызывает TraceRay(AccelerationStructure, RayFlags, InstanceInclusionMask, RayContributionToHitGroupIndex, MultiplierForGeometryContributionToHitGroupIndex, MissShaderIndex, Ray, Payload)
```

<a id="sym-923102"></a>

## ComputeWorldNormal

Shaders/Private/Lumen/LumenHardwareRayTracingPlatformCommon.ush, строка 60 · function

```
float3 ComputeWorldNormal(uint PrimitiveIndex,uint ClusterId)
```

Возвращает результат GetGeometryNormalFromTriangleBaseAttributes с аргументами PrimitiveIndex, ClusterId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает GetGeometryNormalFromTriangleBaseAttributes(PrimitiveIndex, ClusterId)
```

<a id="sym-923103"></a>

## MarkPositionUsedInIndirectionTexture

Shaders/Private/Lumen/LumenIrradianceFieldGather.usf, строка 82 · prototype

```
MarkPositionUsedInIndirectionTexture(TranslatedWorldPosition,ClipmapIndex)
```

Вхождение вызова · строки 82–82

```
82 В теле другой функции вызывается MarkPositionUsedInIndirectionTexture(TranslatedWorldPosition, ClipmapIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923104"></a>

## SampleIrradianceCacheProbe

Shaders/Private/Lumen/LumenIrradianceFieldInterpolation.ush, строка 22 · function

```
float3 SampleIrradianceCacheProbe(uint ProbeIndex,float2 ProbeUV)
```

AST · строки 22–31

```
24 Объявляет — uint2 ProbeAtlasCoord = FinalIrradianceProbeResolution * uint2(ProbeIndex & ProbeAtlasResolutionModuloMask, ProbeIndex >> ProbeAtlasResolutionDivideShift);
25 Объявляет — float2 ProbeTexelCoord = ProbeUV * IrradianceProbeResolution + 1;
26 Объявляет — float2 ProbeAtlasUV = (ProbeAtlasCoord + ProbeTexelCoord) * FinalIrradianceAtlasTexelSize;
27 Объявляет — float3 UnmappedDebugColor = 0.0f;
29 Записывает в UnmappedDebugColor значение float3(0.0f, 10.0f, 0.0f)
30 Возвращает ProbeIndex == INVALID_PROBE_INDEX ? UnmappedDebugColor : RadianceCacheFinalIrradianceAtlas.SampleLevel(GlobalBilinearClampedSampler, ProbeAtlasUV, 0.0f) * RadianceCacheOneOverCachedLightingPreExposure
```

<a id="sym-923105"></a>

## SampleProbeOcclusion

Shaders/Private/Lumen/LumenIrradianceFieldInterpolation.ush, строка 33 · function

```
float2 SampleProbeOcclusion(uint ProbeIndex,float3 WorldSpaceDirection)
```

AST · строки 33–42

```
35 Объявляет — float2 ProbeUV = InverseEquiAreaSphericalMapping(WorldSpaceDirection);
37 Объявляет — uint2 ProbeAtlasCoord = FinalOcclusionProbeResolution * uint2(ProbeIndex & ProbeAtlasResolutionModuloMask, ProbeIndex >> ProbeAtlasResolutionDivideShift);
38 Объявляет — float2 ProbeTexelCoord = ProbeUV * OcclusionProbeResolution + 1;
39 Объявляет — float2 ProbeAtlasUV = (ProbeAtlasCoord + ProbeTexelCoord) * FinalOcclusionAtlasTexelSize;
41 Возвращает RadianceCacheProbeOcclusionAtlas.SampleLevel(GlobalBilinearClampedSampler, ProbeAtlasUV, 0.0f)
```

<a id="sym-923106"></a>

## SampleProbeValid

Shaders/Private/Lumen/LumenIrradianceFieldInterpolation.ush, строка 44 · function

```
float SampleProbeValid(uint ProbeIndex)
```

AST · строки 44–47

```
46 Возвращает ProbeValid[ProbeIndex] != 0 ? 1.0f : 0.0f
```

<a id="sym-923107"></a>

## SampleIrradianceCacheProbeCoord

Shaders/Private/Lumen/LumenIrradianceFieldInterpolation.ush, строка 49 · function

```
float3 SampleIrradianceCacheProbeCoord(uint3 ProbeCoord,uint ProbeClipmapIndex,float2 ProbeUV)
```

AST · строки 49–53

```
51 Объявляет — FProbeIndirectionDesc ProbeIndirection = GetProbeIndirection(ProbeCoord, ProbeClipmapIndex);
52 Возвращает any(ProbeCoord >= RadianceProbeClipmapResolution) ? float3(1, 0, 0) : SampleIrradianceCacheProbe(ProbeIndirection.ProbeIndex, ProbeUV)
```

<a id="sym-923108"></a>

## GetAdaptiveProbeIndex

Shaders/Private/Lumen/LumenIrradianceFieldInterpolation.ush, строка 55 · function

```
uint GetAdaptiveProbeIndex(uint UniformProbeIndex,uint ArrayIndex)
```

AST · строки 55–58

```
57 Возвращает ProbeAdaptiveIndices[UniformProbeIndex * MAX_ADAPTIVE_PROBES + ArrayIndex]
```

<a id="sym-923109"></a>

## InterpolateIrradianceFromProbe

Shaders/Private/Lumen/LumenIrradianceFieldInterpolation.ush, строка 60 · function

```
void InterpolateIrradianceFromProbe(float3 TranslatedPixelPosition,float3 TranslatedSamplePosition,float3 ProbeTranslatedWorldPosition,float3 WorldSpaceNormal,float2 IrradianceProbeUV,float3 ReflectionWorldSpaceDirection,float ReflectionMipLevel,bool bPixelShouldProcessFeedback,uint ProbeIndex,float TrilinearWeight,bool bAdaptiveProbe,bool bSampleReflection,float MinWeight,inout float3 OutIrradiance,inout float3 OutReflectionRadiance,inout float OutTotalWeight)
```

AST · строки 60–133

```
78 Объявляет — float3 SamplePositionToProbe = ProbeTranslatedWorldPosition - TranslatedSamplePosition;
79 Объявляет — float DistanceToProbe = length(SamplePositionToProbe);
81 Объявляет — float Weight = 1.0f;
83 Объявляет — float WrapShading = (dot(normalize(ProbeTranslatedWorldPosition - TranslatedPixelPosition), WorldSpaceNormal) + 1.0f) * .5f;
84 Обновляет Weight операцией *= с WrapShading * WrapShading + .2f
86 Операция — #define CHEBYSHEV_PROBE_OCCLUSION 1
87 Ветка препроцессора — #if CHEBYSHEV_PROBE_OCCLUSION
88   Объявляет — float2 MeanAndMeanSq = SampleProbeOcclusion(ProbeIndex, -SamplePositionToProbe);
89   Объявляет — float ChebyshevWeight = 1.0f;
91   Если (DistanceToProbe > MeanAndMeanSq.x)
93     Объявляет — float Variance = abs(Square(MeanAndMeanSq.x) - MeanAndMeanSq.y);
94     Объявляет — float VisibilityWeight = Variance / (Variance + Square(DistanceToProbe - MeanAndMeanSq.x));
95     Записывает в ChebyshevWeight значение max(VisibilityWeight * VisibilityWeight * VisibilityWeight, 0.0f)
98   Обновляет Weight операцией *= с max(ChebyshevWeight, 0.05f)
99   Записывает в Weight значение max(Weight, MinWeight)
101   Объявляет — float WeightCrushThreshold = .2f;
103   Если (Weight < WeightCrushThreshold)
105     Обновляет Weight операцией *= с Square(Weight) / Square(WeightCrushThreshold)
107   Ветка препроцессора — #elif 0
108     Объявляет — float ProbeDepth = SampleProbeOcclusion(ProbeIndex, -SamplePositionToProbe).x;
109     Обновляет Weight операцией *= с DistanceToProbe < ProbeDepth ? 1 : 0
112 Операция — #define DISCARD_INVALID_PROBES 1
113 Ветка препроцессора — #if DISCARD_INVALID_PROBES
114   Объявляет — float ProbeValid = max(SampleProbeValid(ProbeIndex), .001f);
115   Записывает в Weight значение max(Weight * ProbeValid, MinWeight)
118 Обновляет Weight операцией *= с TrilinearWeight
120 Ветка препроцессора — #if ADAPTIVE_PROBES
121   Если (Weight > MinWeight && bAdaptiveProbe && bPixelShouldProcessFeedback)
123     Записывает в RWProbeLastUsedFrame[ProbeIndex] значение View.StateFrameIndex
127 Объявляет — float3 SampleIrradiance = SampleIrradianceCacheProbe(ProbeIndex, IrradianceProbeUV);
128 Объявляет — float3 SampleReflectionRadiance = bSampleReflection ? SampleRadianceCacheProbe(ProbeIndex, ReflectionWorldSpaceDirection, ReflectionMipLevel).Radiance : 0;
130 Обновляет OutIrradiance операцией += с sqrt(SampleIrradiance) * Weight
131 Обновляет OutReflectionRadiance операцией += с sqrt(SampleReflectionRadiance) * Weight
132 Обновляет OutTotalWeight операцией += с Weight
```

<a id="sym-923110"></a>

## SampleIrradianceCacheInterpolated

Shaders/Private/Lumen/LumenIrradianceFieldInterpolation.ush, строка 141 · function

```
float3 SampleIrradianceCacheInterpolated(float3 TranslatedPixelPosition,float3 TranslatedSamplePosition,float3 WorldSpaceNormal,float3 ReflectionWorldSpaceDirection,float ReflectionConeHalfAngle,uint ClipmapIndex,bool bPixelShouldProcessFeedback,bool bSampleReflection,out float3 OutReflectionRadiance,out FIrradianceCacheInterpolation OutInterpolation)
```

AST · строки 141–271

```
153 Объявляет — float2 IrradianceProbeUV = InverseEquiAreaSphericalMapping(WorldSpaceNormal);
154 Объявляет — float MinWeight = .0001f;
156 Объявляет — float3 Irradiance = 0;
157 Записывает в OutReflectionRadiance значение 0
158 Записывает в OutInterpolation значение (FIrradianceCacheInterpolation)0
159 Записывает в OutInterpolation.bSuccess значение true
161 Операция — #define PROBE_OCCLUSION_INTERPOLATION 1
162 Ветка препроцессора — #if PROBE_OCCLUSION_INTERPOLATION
164   Объявляет — float3 ProbeCoordFloat = GetRadianceProbeCoordFloat(TranslatedSamplePosition, ClipmapIndex);
165   Объявляет — float3 CornerProbeCoordFloat = ProbeCoordFloat - .5f;
166   Объявляет — uint3 CornerProbeCoord = clamp((int3)floor(CornerProbeCoordFloat), (int3)0, (int3)(RadianceProbeClipmapResolution - 2));
167   Объявляет — float3 LerpAlphas = frac(CornerProbeCoordFloat);
168   Объявляет — float ReflectionConeNumTexels = sqrt(1.0f - cos(ReflectionConeHalfAngle)) * RadianceProbeResolution;
169   Объявляет — float ReflectionMipLevel = clamp(log2(ReflectionConeNumTexels), 0, (float)FinalRadianceAtlasMaxMip);
171   Объявляет — float TotalWeight = 0;
173   Цикл — for (uint NeighborIndex = 0; NeighborIndex < 8; NeighborIndex++)
175     Объявляет — uint3 ProbeOffset = uint3((NeighborIndex & 4) >> 2, (NeighborIndex & 2) >> 1, NeighborIndex & 1);
177     Объявляет — uint3 ProbeCoord = CornerProbeCoord + ProbeOffset;
178     Объявляет — FProbeIndirectionDesc ProbeIndirection = GetProbeIndirection(ProbeCoord, ClipmapIndex);
180     Если (ProbeIndirection.bValid)
182       Объявляет — float3 ProbeTranslatedWorldPosition = GetProbeTranslatedWorldPosition(ProbeCoord, ClipmapIndex, ProbeIndirection.ProbeIndex);
183       Объявляет — float3 TrilinearWeights = max(select(ProbeOffset > 0, LerpAlphas, 1 - LerpAlphas), .001f);
184       Объявляет — float TrilinearWeight = TrilinearWeights.x * TrilinearWeights.y * TrilinearWeights.z;
186       Вызывает InterpolateIrradianceFromProbe( TranslatedPixelPosition, TranslatedSamplePosition, ProbeTranslatedWorldPosition, WorldSpaceNormal, IrradianceProbeUV, ReflectionWorldSpaceDirection, ReflectionMipLevel, bPixelShouldProcessFeedback, ProbeIndirection.ProbeIndex, TrilinearWeight, false, bSampleReflection, MinWeight, Irradiance, OutReflectionRadiance, TotalWeight)
204       Ветка препроцессора — #if ADAPTIVE_PROBES
205         Цикл — for (uint i = 0; i < ProbeIndirection.NumAdaptiveProbes; i++)
207           Объявляет — uint AdaptiveProbeIndex = GetAdaptiveProbeIndex(ProbeIndirection.ProbeIndex, i);
209           Объявляет — float3 AdaptiveProbeTranslatedWorldPosition = GetProbeTranslatedWorldPosition(ProbeCoord, ClipmapIndex, AdaptiveProbeIndex);
211           Вызывает InterpolateIrradianceFromProbe( TranslatedPixelPosition, TranslatedSamplePosition, AdaptiveProbeTranslatedWorldPosition, WorldSpaceNormal, IrradianceProbeUV, ReflectionWorldSpaceDirection, ReflectionMipLevel, bPixelShouldProcessFeedback, AdaptiveProbeIndex, TrilinearWeight, true, bSampleReflection, MinWeight, Irradiance, OutReflectionRadiance, TotalWeight)
233   Объявляет — float InvTotalWeight = 1.0f / max(TotalWeight, MinWeight);
234   Записывает в Irradiance значение Square(Irradiance * InvTotalWeight)
235   Записывает в OutReflectionRadiance значение Square(OutReflectionRadiance * InvTotalWeight)
237   Если (TotalWeight < MinWeight * 8 * 1.5f)
239     Записывает в OutInterpolation.bSuccess значение false
240     Записывает в OutInterpolation.ProbeCoord значение clamp((int3)floor(ProbeCoordFloat), (int3)0, (int3)(RadianceProbeClipmapResolution - 1))
243   Ветка препроцессора — #else
245     Объявляет — float3 ProbeCoordFloat = GetRadianceProbeCoordFloat(TranslatedPixelPosition, ClipmapIndex);
246     Объявляет — float3 CornerProbeCoordFloat = ProbeCoordFloat - .5f;
247     Объявляет — uint3 CornerProbeCoord = clamp((int3)floor(CornerProbeCoordFloat), (int3)0, (int3)(RadianceProbeClipmapResolution - 2));
248     Объявляет — float3 LerpAlphas = frac(CornerProbeCoordFloat);
250     Объявляет — float3 Lighting000 = SampleIrradianceCacheProbeCoord(CornerProbeCoord + int3(0, 0, 0), ClipmapIndex, IrradianceProbeUV);
251     Объявляет — float3 Lighting001 = SampleIrradianceCacheProbeCoord(CornerProbeCoord + int3(0, 0, 1), ClipmapIndex, IrradianceProbeUV);
252     Объявляет — float3 Lighting010 = SampleIrradianceCacheProbeCoord(CornerProbeCoord + int3(0, 1, 0), ClipmapIndex, IrradianceProbeUV);
253     Объявляет — float3 Lighting011 = SampleIrradianceCacheProbeCoord(CornerProbeCoord + int3(0, 1, 1), ClipmapIndex, IrradianceProbeUV);
254     Объявляет — float3 Lighting100 = SampleIrradianceCacheProbeCoord(CornerProbeCoord + int3(1, 0, 0), ClipmapIndex, IrradianceProbeUV);
255     Объявляет — float3 Lighting101 = SampleIrradianceCacheProbeCoord(CornerProbeCoord + int3(1, 0, 1), ClipmapIndex, IrradianceProbeUV);
256     Объявляет — float3 Lighting110 = SampleIrradianceCacheProbeCoord(CornerProbeCoord + int3(1, 1, 0), ClipmapIndex, IrradianceProbeUV);
257     Объявляет — float3 Lighting111 = SampleIrradianceCacheProbeCoord(CornerProbeCoord + int3(1, 1, 1), ClipmapIndex, IrradianceProbeUV);
259     Объявляет — float3 ZLerp00 = lerp(Lighting000, Lighting001, LerpAlphas.z);
260     Объявляет — float3 ZLerp01 = lerp(Lighting010, Lighting011, LerpAlphas.z);
261     Объявляет — float3 ZLerp10 = lerp(Lighting100, Lighting101, LerpAlphas.z);
262     Объявляет — float3 ZLerp11 = lerp(Lighting110, Lighting111, LerpAlphas.z);
264     Объявляет — float3 YLerp0 = lerp(ZLerp00, ZLerp01, LerpAlphas.y);
265     Объявляет — float3 YLerp1 = lerp(ZLerp10, ZLerp11, LerpAlphas.y);
267     Записывает в Irradiance значение lerp(YLerp0, YLerp1, LerpAlphas.x)
270 Возвращает Irradiance
```

<a id="sym-923111"></a>

## HandleInterpolationMisses

Shaders/Private/Lumen/LumenIrradianceFieldInterpolation.ush, строка 278 · function

```
void HandleInterpolationMisses(FIrradianceCacheInterpolation Interpolation,uint ClipmapIndex,float3 TranslatedSamplePosition)
```

AST · строки 278–294

```
280 Если (!Interpolation.bSuccess)
282   Объявляет — uint ProbeIndex = GetProbeIndexFromIndirectionTexture(Interpolation.ProbeCoord, ClipmapIndex);
283   Объявляет — float3 ProbeTranslatedWorldPosition = GetProbeTranslatedWorldPositionNoOffset(Interpolation.ProbeCoord, ClipmapIndex);
284   Объявляет — float3 IdealProbeOffset = TranslatedSamplePosition - ProbeTranslatedWorldPosition;
285   Вызывает InterlockedAdd(RWProbeInterpolationMisses[ProbeIndex], 1)
287   Объявляет — float CellPrecision = 128.0f;
288   Объявляет — float2 QuantizeScaleAndBias = CellPrecision * float2(.5f / GetRadianceProbeClipmapCellSize(ClipmapIndex), .5f);
289   Объявляет — uint3 QuantizedIdealProbeOffset = clamp(round(IdealProbeOffset * QuantizeScaleAndBias.x + QuantizeScaleAndBias.y), 0.0f, CellPrecision);
290   Вызывает InterlockedAdd(RWProbeInterpolationMisses[1 * MaxNumProbes + ProbeIndex], QuantizedIdealProbeOffset.x)
291   Вызывает InterlockedAdd(RWProbeInterpolationMisses[2 * MaxNumProbes + ProbeIndex], QuantizedIdealProbeOffset.y)
292   Вызывает InterlockedAdd(RWProbeInterpolationMisses[3 * MaxNumProbes + ProbeIndex], QuantizedIdealProbeOffset.z)
```

<a id="sym-923112"></a>

## GetIrradianceFieldInterpolatedLighting

Shaders/Private/Lumen/LumenIrradianceFieldInterpolation.ush, строка 300 · function

```
void GetIrradianceFieldInterpolatedLighting(float2 PixelPos,float3 TranslatedWorldPosition,float3 MaterialWorldNormal,float MaterialRoughness,float3 WorldNormalForReflection,bool bHasBackfaceDiffuse,bool bPixelShouldProcessFeedback,inout float3 OutDiffuseLighting,inout float3 OutSpecularLighting)
```

AST · строки 300–368

```
311 Объявляет — float3 V = -GetCameraVectorFromTranslatedWorldPosition(TranslatedWorldPosition);
312 Объявляет — float ClipmapDither = InterleavedGradientNoise(PixelPos, View.StateFrameIndexMod8);
313 Объявляет — uint ClipmapIndex = GetRadianceProbeClipmap(TranslatedWorldPosition, ClipmapDither);
314 Объявляет — float3 ReflectionVector = reflect(-V, WorldNormalForReflection);
315 Объявляет — float ConeHalfAngle = saturate(MaterialRoughness * .8f);
316 Объявляет — float DiffuseLerp = RoughReflectionsDiffuseLerp(MaterialRoughness, bHasBackfaceDiffuse, 0.1f /*FadeLength*/, MaxRoughnessToEvaluateRoughSpecular, 0.0f /*MaxRoughnessToEvaluateRoughSpecularForFoliage*/);
318 Записывает в OutDiffuseLighting значение 0
319 Записывает в OutSpecularLighting значение 0
321 Если (ClipmapIndex < NumRadianceProbeClipmaps)
323   Объявляет — float CellSize = GetRadianceProbeClipmapCellSize(ClipmapIndex);
324   Объявляет — float CameraDistance = GetDistanceToCameraFromViewVector(PrimaryView.TranslatedWorldCameraOrigin - TranslatedWorldPosition);
326   Объявляет — float ViewBias = lerp(0.0f, .8f, saturate(CameraDistance / CellSize));
328   Объявляет — float3 BiasOffset = (MaterialWorldNormal * .2f + V * ViewBias) * (.75f * CellSize * ProbeOcclusionBias);
329   Объявляет — float3 TranslatedSamplePosition = TranslatedWorldPosition + BiasOffset;
331   Объявляет — bool bSampleReflection = DiffuseLerp < 1.0f;
333   Объявляет — FIrradianceCacheInterpolation Interpolation;
334   Записывает в OutDiffuseLighting значение SampleIrradianceCacheInterpolated( TranslatedWorldPosition, TranslatedSamplePosition, MaterialWorldNormal, ReflectionVector, ConeHalfAngle, ClipmapIndex, bPixelShouldProcessFeedback, bSampleReflection, OutSpecularLighting, Interpolation)
346   Ветка препроцессора — #if ADAPTIVE_PROBES
347     Если (bPixelShouldProcessFeedback)
349       Вызывает HandleInterpolationMisses(Interpolation, ClipmapIndex, TranslatedSamplePosition)
353   Операция — #define DEBUG_VISUALIZE_INTERPOLATION_MISS 0
354   Ветка препроцессора — #if DEBUG_VISUALIZE_INTERPOLATION_MISS
355     Если (!Interpolation.bSuccess)
357       Записывает в OutDiffuseLighting значение float3(1, 0, 0)
361 Иначе
363   Записывает в OutDiffuseLighting значение GetSkySHDiffuse(MaterialWorldNormal) * View.SkyLightColor.rgb
364   Записывает в OutSpecularLighting значение EvaluateSkyRadiance(ReflectionVector)
367 Записывает в OutSpecularLighting значение lerp(OutSpecularLighting, OutDiffuseLighting, DiffuseLerp)
```

<a id="sym-923113"></a>

## GetLumenMaterialCoord

Shaders/Private/Lumen/LumenMaterial.ush, строка 53 · function

```
FLumenMaterialCoord GetLumenMaterialCoord(in uint2 SvPosition,uint InClosureIndex)
```

AST · строки 53–64

```
55 Объявляет — FLumenMaterialCoord Out = (FLumenMaterialCoord)0;
56 Записывает в Out.SvPosition значение SvPosition
57 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1 && SUBSTRATE_MATERIAL_CLOSURE_COUNT > 1
58   Записывает в Out.ClosureIndex значение InClosureIndex
59   Ветка препроцессора — #else
60     Записывает в Out.ClosureIndex значение 0
62 Записывает в Out.SvPositionFlatten значение uint3(Out.SvPosition, Out.ClosureIndex)
63 Возвращает Out
```

<a id="sym-923114"></a>

## GetLumenMaterialLinearIndex

Shaders/Private/Lumen/LumenMaterial.ush, строка 76 · function

```
uint GetLumenMaterialLinearIndex(uint2 GroupId)
```

AST · строки 76–80

```
78 Объявляет — const uint2 ZPackedIndex = GroupId;
79 Возвращает ZPackedIndex.x + ZPackedIndex.y * Substrate.TileCount.x
```

<a id="sym-923115"></a>

## GetDownsampledCoordJitter

Shaders/Private/Lumen/LumenMaterial.ush, строка 87 · function

```
uint2 GetDownsampledCoordJitter(uint2 DownsampledScreenCoord,uint DownsampleFactor)
```

AST · строки 87–102

```
89 Объявляет — uint2 Jitter = 0;
91 Если (DownsampleFactor > 1)
93   Объявляет — uint2 CellIndex = DownsampledScreenCoord % 2;
94   Объявляет — uint LinearIndex = CellIndex.x + CellIndex.y * 2;
95   Записывает в LinearIndex значение (LinearIndex + ScreenProbeGatherStateFrameIndex) % 4
97   Записывает в Jitter.x значение LinearIndex & 0x02 ? 1 : 0
98   Записывает в Jitter.y значение LinearIndex & 0x01 ? 0 : 1
101 Возвращает Jitter
```

<a id="sym-923116"></a>

## GetLumenMaterialCoordDownsampled

Shaders/Private/Lumen/LumenMaterial.ush, строка 104 · function

```
FLumenMaterialCoord GetLumenMaterialCoordDownsampled(uint2 DispatchThreadId,uint2 GroupId,uint2 GroupThreadId,uint DownsampleFactor,uint2 DownsampledViewMin,uint2 DownsampledViewSize)
```

AST · строки 104–206

```
135 Объявляет — uint ClosureIndex = 0;
136 Объявляет — bool bIsValid = false;
137 Объявляет — bool bIsAnyValid = false;
138 Объявляет — uint2 Coord = 0;
139 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT == 1 && PERMUTATION_OVERFLOW_TILE
140   Ветка препроцессора — #if DOWNSAMPLE_FACTOR == 2
142     Объявляет — const uint SubTileSize = 4;
143     Объявляет — const uint SubtileCountPerTile = 4;
144     Объявляет — const uint2 SubTileCoord2d = GroupThreadId >> 2;
145     Объявляет — const uint SubTileCoord1d = SubTileCoord2d.x + 2 * SubTileCoord2d.y;
147     Объявляет — const uint DownsampleLinearIndex = GetLumenMaterialLinearIndex(GroupId);
148     Объявляет — const uint LinearIndex = DownsampleLinearIndex * SubtileCountPerTile + SubTileCoord1d;
150     Если (LinearIndex < Substrate.ClosureTileCountBuffer[0])
152       Объявляет — const FSubstrateClosureTile Tile = UnpackClosureTile(Substrate.ClosureTileBuffer[LinearIndex]);
154       Объявляет — const uint2 LocalTileCoord = GroupThreadId - SubTileCoord2d * SubTileSize;
155       Объявляет — const uint2 DownsampleBaseCoord = (Tile.TileCoord * SUBSTRATE_TILE_SIZE) >> 1;
156       Объявляет — const uint2 DownsampleCoord = DownsampleBaseCoord + LocalTileCoord;
158       Записывает в Coord значение DownsampleCoord
159       Записывает в ClosureIndex значение Tile.ClosureIndex
160       Записывает в bIsValid значение all(Coord < View.ViewRectMinAndSize.zw)
161       Записывает в bIsAnyValid значение true
164     Ветка препроцессора — #elif DOWNSAMPLE_FACTOR == 1
166       Объявляет — const uint LinearIndex = GetLumenMaterialLinearIndex(GroupId);
167       Если (LinearIndex < Substrate.ClosureTileCountBuffer[0])
169         Объявляет — const FSubstrateClosureTile Tile = UnpackClosureTile(Substrate.ClosureTileBuffer[LinearIndex]);
171         Объявляет — const uint2 DownsampleCoord = Tile.TileCoord * SUBSTRATE_TILE_SIZE + GroupThreadId /*Local (tile) coord*/;
173         Записывает в Coord значение DownsampleCoord
174         Записывает в ClosureIndex значение Tile.ClosureIndex
175         Записывает в bIsValid значение all(Coord < View.ViewRectMinAndSize.zw)
176         Записывает в bIsAnyValid значение true
179       Ветка препроцессора — #else
181         Операция — #error Not implemented
184   Ветка препроцессора — #else
186     Записывает в ClosureIndex значение 0
187     Записывает в bIsAnyValid значение true
188     Записывает в bIsValid значение true
189     Записывает в Coord значение DispatchThreadId.xy
193 Объявляет — FLumenMaterialCoord Out = (FLumenMaterialCoord)0;
194 Записывает в Out.ClosureIndex значение ClosureIndex
195 Записывает в Out.DownsampledCoord значение uint3(DownsampledViewMin + Coord, Out.ClosureIndex)
196 Записывает в Out.SvPosition значение Out.DownsampledCoord.xy * DownsampleFactor + GetDownsampledCoordJitter(Out.DownsampledCoord.xy, DownsampleFactor)
199 Записывает в Out.SvPosition.xy значение min(Out.SvPosition.xy, View.ViewRectMinAndSize.xy + View.ViewRectMinAndSize.zw - 1)
200 Записывает в Out.SvPositionFlatten значение uint3(Out.SvPosition.xy, Out.ClosureIndex)
202 Записывает в Out.bIsValid значение bIsValid && all(Out.DownsampledCoord.xy >= DownsampledViewMin) && all(Out.DownsampledCoord.xy < DownsampledViewMin + DownsampledViewSize)
203 Записывает в Out.bIsAnyValid значение bIsAnyValid
205 Возвращает Out
```

<a id="sym-923117"></a>

## GetLumenMaterialCoord

Shaders/Private/Lumen/LumenMaterial.ush, строка 208 · function

```
FLumenMaterialCoord GetLumenMaterialCoord(uint2 DispatchThreadId,uint2 GroupId,uint2 GroupThreadId,inout bool bIsValid,inout bool bIsAnyValid,bool bAddMinRect=true)
```

AST · строки 208–233

```
210 Объявляет — FLumenMaterialCoord Out = (FLumenMaterialCoord)0;
211 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1 && PERMUTATION_OVERFLOW_TILE
212   Объявляет — const uint LinearIndex = GetLumenMaterialLinearIndex(GroupId);
213   Записывает в bIsValid значение false
214   Записывает в bIsAnyValid значение false
215   Если (LinearIndex < Substrate.ClosureTileCountBuffer[0])
217     Объявляет — const FSubstrateClosureTile Tile = UnpackClosureTile(Substrate.ClosureTileBuffer[LinearIndex]);
218     Записывает в Out.SvPosition значение Tile.TileCoord * SUBSTRATE_TILE_SIZE + GroupThreadId
219     Записывает в Out.ClosureIndex значение Tile.ClosureIndex
220     Записывает в bIsValid значение all(Out.SvPosition < View.ViewRectMinAndSize.zw)
221     Записывает в bIsAnyValid значение true
223   Обновляет Out.SvPosition операцией += с bAddMinRect ? View.ViewRectMinAndSize.xy /*ViewMin*/ : 0
224   Ветка препроцессора — #else
225     Записывает в bIsAnyValid значение true
226     Записывает в Out.ClosureIndex значение 0
227     Записывает в Out.SvPosition значение DispatchThreadId + (bAddMinRect ? View.ViewRectMinAndSize.xy : 0)
228     Записывает в bIsValid значение all(Out.SvPosition >= View.ViewRectMinAndSize.xy) && all(Out.SvPosition < View.ViewRectMinAndSize.xy + View.ViewRectMinAndSize.zw)
231 Записывает в Out.SvPositionFlatten значение uint3(Out.SvPosition, Out.ClosureIndex)
232 Возвращает Out
```

<a id="sym-923118"></a>

## GetLumenMaterialCoord

Shaders/Private/Lumen/LumenMaterial.ush, строка 235 · function

```
FLumenMaterialCoord GetLumenMaterialCoord(uint2 DispatchThreadId,uint2 GroupId,uint2 GroupThreadId)
```

AST · строки 235–240

```
237 Объявляет — bool bIsValid = false;
238 Объявляет — bool bIsAnyValid = false;
239 Возвращает GetLumenMaterialCoord(DispatchThreadId, GroupId, GroupThreadId, bIsValid, bIsAnyValid)
```

<a id="sym-923119"></a>

## FLumenMaterialData::IsValid

Shaders/Private/Lumen/LumenMaterial.ush, строка 284 · function

```
bool FLumenMaterialData::IsValid()
```

AST · строки 284–287

```
286 Возвращает bIsValid
```

<a id="sym-923120"></a>

## FLumenMaterialData::IsMegaLightsValid

Shaders/Private/Lumen/LumenMaterial.ush, строка 289 · function

```
bool FLumenMaterialData::IsMegaLightsValid()
```

AST · строки 289–292

```
291 Возвращает bIsMegaLightsValid
```

<a id="sym-923121"></a>

## FLumenMaterialData::IsSimple

Shaders/Private/Lumen/LumenMaterial.ush, строка 294 · function

```
bool FLumenMaterialData::IsSimple()
```

AST · строки 294–297

```
296 Возвращает bIsSimple
```

<a id="sym-923122"></a>

## FLumenMaterialData::IsSingle

Shaders/Private/Lumen/LumenMaterial.ush, строка 299 · function

```
bool FLumenMaterialData::IsSingle()
```

AST · строки 299–302

```
301 Возвращает bIsSingle
```

<a id="sym-923123"></a>

## FLumenMaterialData::IsComplexSpecial

Shaders/Private/Lumen/LumenMaterial.ush, строка 304 · function

```
bool FLumenMaterialData::IsComplexSpecial()
```

AST · строки 304–307

```
306 Возвращает bIsComplexSpecial
```

<a id="sym-923124"></a>

## FLumenMaterialData::GetClosureCount

Shaders/Private/Lumen/LumenMaterial.ush, строка 309 · function

```
uint FLumenMaterialData::GetClosureCount()
```

AST · строки 309–316

```
311 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1
312   Возвращает ClosureCount
313   Ветка препроцессора — #else
314     Возвращает bIsValid ? 1 : 0
```

<a id="sym-923125"></a>

## RequiresBxDFImportanceSampling

Shaders/Private/Lumen/LumenMaterial.ush, строка 320 · function

```
bool RequiresBxDFImportanceSampling(uint ShadingModelID)
```

AST · строки 320–329

```
322 Выбор ветви — switch (ShadingModelID)
324   Ветка SHADINGMODELID_HAIR
325     Возвращает true
326   Ветка default
327     Возвращает false
```

<a id="sym-923126"></a>

## InternalReadMaterialData_Substrate_Stochastic

Shaders/Private/Lumen/LumenMaterial.ush, строка 332 · function

```
FLumenMaterialData InternalReadMaterialData_Substrate_Stochastic(uint2 InCoord,uint InClosureIndex,float MaxRoughnessToTraceSmoothReflection)
```

AST · строки 332–385

```
334 Объявляет — FLumenMaterialData Out = (FLumenMaterialData)0;
335 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1 && SUBSTRATE_MATERIALCONTAINER_IS_VIEWRESOURCE
336   Если (Substrate.bStochasticLighting)
338     Объявляет — const FSubstrateSampledMaterial SampledMaterial = UnpackSampledMaterial(Substrate.SampledMaterialTexture[InCoord]);
339     Если (SampledMaterial.bIsValid)
341       Объявляет — const FSubstrateIrradianceAndOcclusion IrradianceAO = SubstrateUnpackIrradianceAndOcclusion(SampledMaterial.IrradianceAO);
342       Объявляет — const float DeviceZ = LookupDeviceZ(InCoord);
344       Записывает в Out.DiffuseAlbedo значение SampledMaterial.DiffuseAlbedo
345       Записывает в Out.DeviceZ значение DeviceZ
346       Записывает в Out.SceneDepth значение ConvertFromDeviceZ(DeviceZ)
347       Записывает в Out.WorldNormal значение SampledMaterial.WorldNormal
348       Записывает в Out.WorldNormalForPositionBias значение SampledMaterial.WorldNormal
349       Записывает в Out.MaterialAO значение IrradianceAO.MaterialAO
350       Записывает в Out.ShadingID значение SHADINGMODELID_SUBSTRATE
351       Записывает в Out.DiffuseIndirectSampleOcclusion значение IrradianceAO.DiffuseIndirectSampleOcclusion
352       Записывает в Out.bNeedsSeparateLightAccumulation значение SampledMaterial.bNeedsSeparateSubsurfaceLightAccumulation
353       Записывает в Out.bIsSLW значение SampledMaterial.bIsSLW
354       Записывает в Out.bIsValid значение SampledMaterial.bIsValid
355       Записывает в Out.bIsSimple значение SampledMaterial.bIsSimple
356       Записывает в Out.bIsSingle значение SampledMaterial.bIsSingle
357       Записывает в Out.bIsComplex значение SampledMaterial.bIsValid && !SampledMaterial.bIsSimple && !SampledMaterial.bIsSingle
358       Записывает в Out.bIsComplexSpecial значение false
359       Записывает в Out.bIsHair значение SampledMaterial.bIsHair
360       Записывает в Out.bHasBackfaceDiffuse значение SampledMaterial.bHasBackScattering
360       Операция — ;
361       Записывает в Out.bRequiresBxDFImportanceSampling значение Out.bIsHair
362       Записывает в Out.bIsFrontLayerTranslucency значение false
363       Записывает в Out.Anisotropy значение SampledMaterial.Anisotropy
364       Записывает в Out.bIsValid значение true
365       Записывает в Out.Roughness значение SampledMaterial.Roughness
366       Записывает в Out.TopLayerRoughness значение SampledMaterial.Roughness
367       Записывает в Out.bHasSecondSpecularLobe значение SampledMaterial.bHasSecondSpecularLobe
368       Записывает в Out.bHasBottomNormal значение false
369       Записывает в Out.BottomNormalOct значение 0.0f
370       Записывает в Out.ClosureIndex значение SampledMaterial.ClosureIndex
371       Записывает в Out.ClosureCount значение 1
372       Записывает в Out.bIsFirstPerson значение SampledMaterial.bIsFirstPerson
373       Записывает в Out.bIsMegaLightsValid значение Out.bIsValid
375       Если (Out.Anisotropy != 0)
377         Записывает в Out.TangentBasis[0] значение SampledMaterial.WorldTangent
378         Записывает в Out.TangentBasis[1] значение cross(SampledMaterial.WorldNormal, SampledMaterial.WorldTangent)
379         Записывает в Out.TangentBasis[2] значение SampledMaterial.WorldNormal
384 Возвращает Out
```

<a id="sym-923127"></a>

## InternalReadMaterialData_Substrate_Stochastic

Shaders/Private/Lumen/LumenMaterial.ush, строка 387 · function

```
FLumenMaterialData InternalReadMaterialData_Substrate_Stochastic(uint2 InPixelPos)
```

Возвращает результат InternalReadMaterialData_Substrate_Stochastic с аргументами InPixelPos, 0/*InClosureIndex*/, 0 /*MaxRoughnessToTraceSmoothReflection*/. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–390

```
389 Возвращает InternalReadMaterialData_Substrate_Stochastic(InPixelPos, 0/*InClosureIndex*/, 0 /*MaxRoughnessToTraceSmoothReflection*/)
```

<a id="sym-923128"></a>

## InternalReadMaterialData_Substrate_Regular

Shaders/Private/Lumen/LumenMaterial.ush, строка 397 · function

```
FLumenMaterialData InternalReadMaterialData_Substrate_Regular(uint2 InPixelPos)
```

AST с фрагментами · строки 397–462

```
399 Объявляет — FLumenMaterialData Out = (FLumenMaterialData)0;
401 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1
403   Объявляет — const FSubstrateTopLayerData TopLayerData = SubstrateUnpackTopLayerData(Substrate.TopLayerTexture.Load(uint3(InPixelPos, 0)));
404   Объявляет — const float DeviceZ = LookupDeviceZ(InPixelPos);
406   Записывает в Out.WorldNormal значение TopLayerData.WorldNormal
407   Записывает в Out.WorldNormalForPositionBias значение TopLayerData.WorldNormal
408   Записывает в Out.Roughness значение TopLayerData.Roughness
409   Записывает в Out.TopLayerRoughness значение TopLayerData.Roughness
411   Записывает в Out.bIsFrontLayerTranslucency значение false
412   Записывает в Out.bIsFirstPerson значение false
413   Записывает в Out.bHasSecondSpecularLobe значение false
414   Записывает в Out.Anisotropy значение 0
415   Записывает в Out.TangentBasis значение float3x3(1, 0, 0, 0, 1, 0, 0, 0, 1)
415   Операция — ;
417   Записывает в Out.DeviceZ значение DeviceZ
418   Записывает в Out.SceneDepth значение ConvertFromDeviceZ(DeviceZ)
420   Ветка препроцессора — #if SUBSTRATE_MATERIALCONTAINER_IS_VIEWRESOURCE
422     Объявляет — FSubstrateAddressing SubstrateAddressing = GetSubstratePixelDataByteOffset(InPixelPos, uint2(View.BufferSizeAndInvSize.xy), Substrate.MaxBytesPerPixel);
423     Объявляет — FSubstratePixelHeader SubstratePixelHeader= UnpackSubstrateHeaderIn(Substrate.MaterialTextureArray, SubstrateAddressing, Substrate.TopLayerTexture);
424     Объявляет — FSubstrateSubsurfaceHeader SSSHeader = SubstrateLoadSubsurfaceHeader(Substrate.MaterialTextureArray, Substrate.FirstSliceStoringSubstrateSSSData, InPixelPos);
427     Объявляет — const uint BSDFType = SubstratePixelHeader.SubstrateGetBSDFType();
429     Записывает в Out.MaterialAO значение SubstrateGetIrradianceAndAO(SubstratePixelHeader).MaterialAO
430     Записывает в Out.ShadingID значение SubstratePixelHeader.IsSubstrateMaterial() ? SHADINGMODELID_SUBSTRATE : SHADINGMODELID_UNLIT
431     Записывает в Out.DiffuseIndirectSampleOcclusion значение SubstrateGetIrradianceAndAO(SubstratePixelHeader).DiffuseIndirectSampleOcclusion
432     Записывает в Out.bNeedsSeparateLightAccumulation значение SubstrateSubSurfaceHeaderGetUseDiffusion(SSSHeader)
433     Записывает в Out.bIsSLW значение BSDFType == SUBSTRATE_BSDF_TYPE_SINGLELAYERWATER
434     Записывает в Out.bIsValid значение SubstratePixelHeader.IsSubstrateMaterial()
435     Записывает в Out.bIsSimple значение SubstratePixelHeader.IsSimpleMaterial()
436     Записывает в Out.bIsSingle значение SubstratePixelHeader.IsSingleMaterial()
437     Записывает в Out.bIsComplexSpecial значение SubstratePixelHeader.IsComplexSpecialMaterial()
438     Записывает в Out.bIsComplex значение Out.bIsValid && !Out.bIsSimple && !Out.bIsSingle && !Out.bIsComplexSpecial
439     Записывает в Out.bIsHair значение BSDFType == SUBSTRATE_BSDF_TYPE_HAIR
440     Записывает в Out.bHasBackfaceDiffuse значение BSDFType == SUBSTRATE_BSDF_TYPE_SLAB && SubstratePixelHeader.HasSubsurface()
441     Записывает в Out.bRequiresBxDFImportanceSampling значение Out.bIsHair
442     Записывает в Out.bIsValid значение SubstratePixelHeader.ClosureCount > 0
443     Записывает в Out.bIsFirstPerson значение SubstratePixelHeader.IsFirstPerson()
444     Записывает в Out.ClosureCount значение SubstratePixelHeader.ClosureCount
445     Записывает в Out.bIsMegaLightsValid значение Out.bIsValid
448     Вложенное определение — Substrate_for(uint ClosureIndex = 0, ClosureIndex < SubstratePixelHeader.ClosureCount, ++ClosureIndex)
461 Возвращает Out
```

<a id="sym-923129"></a>

## InternalReadMaterialData_Substrate_Regular

Shaders/Private/Lumen/LumenMaterial.ush, строка 465 · function

```
FLumenMaterialData InternalReadMaterialData_Substrate_Regular(uint2 InCoord,uint InClosureIndex,float MaxRoughnessToTraceSmoothReflection)
```

AST · строки 465–540

```
467 Объявляет — FLumenMaterialData Out = (FLumenMaterialData)0;
468 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1 && SUBSTRATE_MATERIALCONTAINER_IS_VIEWRESOURCE
470   Объявляет — FSubstrateAddressing SubstrateAddressing = GetSubstratePixelDataByteOffset(InCoord, uint2(View.BufferSizeAndInvSize.xy), Substrate.MaxBytesPerPixel);
471   Объявляет — const FSubstratePixelHeader SubstratePixelHeader = UnpackSubstrateHeaderIn(Substrate.MaterialTextureArray, SubstrateAddressing, Substrate.TopLayerTexture);
475   Ветка препроцессора — #if SUBSTRATE_MATERIAL_CLOSURE_COUNT > 1
476     Если (InClosureIndex > 0)
478       Объявляет — const uint AddressOffset = UnpackClosureOffsetAtIndex(Substrate.ClosureOffsetTexture[InCoord], InClosureIndex, SubstratePixelHeader.ClosureCount);
479       Вызывает SubstrateSeekClosure(SubstrateAddressing, AddressOffset)
483   Объявляет — FSubstrateBSDF BSDF = UnpackSubstrateBSDFIn(Substrate.MaterialTextureArray, SubstrateAddressing, SubstratePixelHeader);
484   Объявляет — const FSubstrateIrradianceAndOcclusion IrradianceAO = SubstrateGetIrradianceAndAO(SubstratePixelHeader);
485   Объявляет — const float DeviceZ = LookupDeviceZ(InCoord);
487   Объявляет — const bool bIsValid = InClosureIndex < SubstratePixelHeader.ClosureCount && SubstratePixelHeader.IsSubstrateMaterial();
488   Объявляет — const uint BSDFType = bIsValid ? SubstrateGetBSDFType(BSDF) : SUBSTRATE_BSDF_TYPE_UNLIT;
490   Записывает в Out.DiffuseAlbedo значение SubstrateGetBSDFDiffuseColor(BSDF)
491   Записывает в Out.DeviceZ значение DeviceZ
492   Записывает в Out.SceneDepth значение ConvertFromDeviceZ(DeviceZ)
493   Записывает в Out.TangentBasis значение SubstrateGetBSDFSharedBasis(SubstratePixelHeader, BSDF, SubstrateAddressing)
494   Записывает в Out.WorldNormal значение Out.TangentBasis[2]
495   Записывает в Out.WorldNormalForPositionBias значение Out.TangentBasis[2]
496   Записывает в Out.MaterialAO значение IrradianceAO.MaterialAO
497   Записывает в Out.bIsValid значение bIsValid
498   Записывает в Out.ShadingID значение bIsValid ? SHADINGMODELID_SUBSTRATE : SHADINGMODELID_UNLIT
499   Записывает в Out.DiffuseIndirectSampleOcclusion значение IrradianceAO.DiffuseIndirectSampleOcclusion
500   Записывает в Out.bNeedsSeparateLightAccumulation значение BSDFType == SUBSTRATE_BSDF_TYPE_SLAB ? BSDF.HasSSSDiffusion() : false
501   Записывает в Out.bIsSLW значение BSDFType == SUBSTRATE_BSDF_TYPE_SINGLELAYERWATER
502   Записывает в Out.bIsSimple значение bIsValid && SubstratePixelHeader.IsSimpleMaterial()
503   Записывает в Out.bIsSingle значение bIsValid && SubstratePixelHeader.IsSingleMaterial()
504   Записывает в Out.bIsComplexSpecial значение bIsValid && SubstratePixelHeader.IsComplexSpecialMaterial()
505   Записывает в Out.bIsComplex значение Out.bIsValid && !Out.bIsSimple && !Out.bIsSingle && !Out.bIsComplexSpecial
506   Записывает в Out.bIsHair значение BSDFType == SUBSTRATE_BSDF_TYPE_HAIR
507   Записывает в Out.bHasBackfaceDiffuse значение BSDFType == SUBSTRATE_BSDF_TYPE_SLAB ? BSDF.HasBackScattering() : false
508   Записывает в Out.bRequiresBxDFImportanceSampling значение Out.bIsHair
509   Записывает в Out.bIsFrontLayerTranslucency значение false
510   Записывает в Out.Anisotropy значение SubstrateGetBSDFAnisotropy(BSDF)
511   Записывает в Out.ClosureIndex значение InClosureIndex
512   Записывает в Out.ClosureCount значение SubstratePixelHeader.ClosureCount
513   Записывает в Out.bIsMegaLightsValid значение Out.bIsValid
515   Записывает в Out.Roughness значение SubstrateGetBSDFRoughness(BSDF)
516   Записывает в Out.TopLayerRoughness значение Out.Roughness
517   Записывает в Out.bHasSecondSpecularLobe значение false
518   Объявляет — const bool bHasHaziness = BSDF_GETHASHAZINESS(BSDF);
519   Если (bHasHaziness)
521     Объявляет — FHaziness Haziness = UnpackHaziness(SLAB_HAZINESS(BSDF));
522     Если (Haziness.Weight > 0.0 || Haziness.HasBottomNormal())
528       Записывает в Out.TopLayerRoughness значение min(min(Out.Roughness, Haziness.Roughness), MaxRoughnessToTraceSmoothReflection)
529       Записывает в Out.Roughness значение max(max(Out.Roughness, Haziness.Roughness), MaxRoughnessToTraceSmoothReflection)
530       Записывает в Out.bHasBottomNormal значение Haziness.HasBottomNormal()
531       Записывает в Out.BottomNormalOct значение Haziness.BottomNormalOct
532       Записывает в Out.bHasSecondSpecularLobe значение true
539 Возвращает Out
```

<a id="sym-923130"></a>

## InternalReadMaterialData_Substrate

Shaders/Private/Lumen/LumenMaterial.ush, строка 543 · function

```
FLumenMaterialData InternalReadMaterialData_Substrate(uint2 InCoord,uint InClosureIndex,float MaxRoughnessToTraceSmoothReflection,bool bAllowStochaticMaterial)
```

AST с фрагментами · строки 543–555

```
545 Ветка препроцессора — #if SUBSTRATE_STOCHASTIC_LIGHTING_ALLOWED
546   Если (Substrate.bStochasticLighting && bAllowStochaticMaterial)
548     Возвращает InternalReadMaterialData_Substrate_Stochastic(InCoord, InClosureIndex, MaxRoughnessToTraceSmoothReflection)
550   Фрагмент с неоднозначным синтаксисом — else
553 Возвращает InternalReadMaterialData_Substrate_Regular(InCoord, InClosureIndex, MaxRoughnessToTraceSmoothReflection)
```

<a id="sym-923131"></a>

## InternalReadMaterialData_Substrate

Shaders/Private/Lumen/LumenMaterial.ush, строка 557 · function

```
FLumenMaterialData InternalReadMaterialData_Substrate(uint2 InPixelPos,bool bAllowStochaticMaterial)
```

AST с фрагментами · строки 557–569

```
559 Ветка препроцессора — #if SUBSTRATE_STOCHASTIC_LIGHTING_ALLOWED
560   Если (Substrate.bStochasticLighting && bAllowStochaticMaterial)
562     Возвращает InternalReadMaterialData_Substrate_Stochastic(InPixelPos)
564   Фрагмент с неоднозначным синтаксисом — else
567 Возвращает InternalReadMaterialData_Substrate_Regular(InPixelPos)
```

<a id="sym-923132"></a>

## InternalReadMaterialData_HairStrands

Shaders/Private/Lumen/LumenMaterial.ush, строка 572 · function

```
FLumenMaterialData InternalReadMaterialData_HairStrands(uint2 ScreenCoord)
```

AST · строки 572–619

```
574 Объявляет — FLumenMaterialData Out = (FLumenMaterialData)0;
575 Ветка препроцессора — #if MATERIAL_SOURCE == MATERIAL_SOURCE_HAIR_STRANDS
576   Объявляет — const uint3 PixelCoord = uint3(ScreenCoord, 0);
577   Объявляет — const float HairDeviceZ = HairStrands.HairOnlyDepthTexture.Load(PixelCoord).x;
578   Объявляет — const FNodeDesc NodeDesc = DecodeNodeDesc(HairStrands.HairSampleOffset.Load(PixelCoord));
579   Объявляет — const float PixelCoverage = min(HairStrands.HairCoverageTexture.Load(PixelCoord), 1);
581   Записывает в Out.DeviceZ значение HairDeviceZ
582   Записывает в Out.SceneDepth значение ConvertFromDeviceZ(HairDeviceZ)
583   Записывает в Out.bIsValid значение HairDeviceZ > 0 && NodeDesc.Count > 0 && PixelCoverage > 0
585   Если (Out.bIsValid)
590     Объявляет — uint SampleIt = 0;
592     Объявляет — const FHairSample Sample = UnpackHairSample(HairStrands.HairSampleData[NodeDesc.Offset + SampleIt]);
593     Объявляет — FGBufferData GBuffer = HairSampleToGBufferData(Sample);
594     Объявляет — const bool bIsLit = GBuffer.ShadingModelID != SHADINGMODELID_UNLIT;
595     Записывает в GBuffer.Roughness значение max(GBuffer.Roughness, View.MinRoughness)
597     Записывает в Out.bIsValid значение bIsLit
598     Записывает в Out.bIsSimple значение false
599     Записывает в Out.bIsSingle значение false
600     Записывает в Out.bIsComplex значение true
601     Записывает в Out.bIsComplexSpecial значение false
602     Записывает в Out.bIsHair значение true
603     Записывает в Out.bHasBackfaceDiffuse значение false
605     Записывает в Out.DeviceZ значение Sample.Depth
606     Записывает в Out.SceneDepth значение GBuffer.Depth
607     Записывает в Out.WorldNormal значение GBuffer.WorldNormal
609     Объявляет — float2 ScreenUV = (ScreenCoord + 0.5f) * View.BufferSizeAndInvSize.zw;
610     Записывает в Out.WorldNormalForPositionBias значение ComputeHairNormalForPositionBias(ScreenUV, Out.SceneDepth, Out.WorldNormal)
612     Записывает в Out.Roughness значение GBuffer.Roughness
616   Записывает в Out.bIsMegaLightsValid значение Out.bIsValid
618 Возвращает Out
```

<a id="sym-923133"></a>

## InternalReadMaterialData_FrontLayerTranslucency

Shaders/Private/Lumen/LumenMaterial.ush, строка 625 · function

```
FLumenMaterialData InternalReadMaterialData_FrontLayerTranslucency(uint2 InPixelPos)
```

AST · строки 625–657

```
627 Объявляет — FLumenMaterialData Out = (FLumenMaterialData)0;
628 Ветка препроцессора — #if FRONT_LAYER_TRANSLUCENCY
629   Объявляет — float4 NormalRoughnessEncoded = FrontLayerTranslucencyGBufferA[InPixelPos];
630   Объявляет — float OpacityEncoded = FrontLayerTranslucencyGBufferB[InPixelPos].w;
632   Записывает в Out.DeviceZ значение FrontLayerTranslucencySceneDepth[InPixelPos].x
633   Записывает в Out.SceneDepth значение ConvertFromDeviceZ(Out.DeviceZ)
634   Записывает в Out.WorldNormal значение DecodeNormal(NormalRoughnessEncoded.xyz)
635   Записывает в Out.WorldNormalForPositionBias значение Out.WorldNormal
636   Записывает в Out.Roughness значение saturate((NormalRoughnessEncoded.w * 65535.0f - 1.0f) / 65534.0f)
637   Записывает в Out.Anisotropy значение 0
638   Записывает в Out.TopLayerRoughness значение Out.Roughness
639   Записывает в Out.MaterialAO значение 1.0f
640   Записывает в Out.ShadingID значение NormalRoughnessEncoded.w > 0.0f ? SHADINGMODELID_DEFAULT_LIT : SHADINGMODELID_UNLIT
641   Записывает в Out.DiffuseIndirectSampleOcclusion значение 0
642   Записывает в Out.bNeedsSeparateLightAccumulation значение false
643   Записывает в Out.bIsSLW значение false
644   Записывает в Out.bIsValid значение Out.ShadingID != SHADINGMODELID_UNLIT
645   Записывает в Out.bIsMegaLightsValid значение OpacityEncoded > 0.0f
646   Записывает в Out.bIsSimple значение Out.ShadingID == SHADINGMODELID_DEFAULT_LIT
647   Записывает в Out.bIsSingle значение false
648   Записывает в Out.bIsComplex значение false
649   Записывает в Out.bIsComplexSpecial значение false
650   Записывает в Out.bIsHair значение false
651   Записывает в Out.bHasBackfaceDiffuse значение false
652   Записывает в Out.bRequiresBxDFImportanceSampling значение false
653   Записывает в Out.bIsFrontLayerTranslucency значение NormalRoughnessEncoded.w > 0.0f
654   Записывает в Out.bIsFirstPerson значение false
656 Возвращает Out
```

<a id="sym-923134"></a>

## InternalReadMaterialData_GBuffer

Shaders/Private/Lumen/LumenMaterial.ush, строка 660 · function

```
FLumenMaterialData InternalReadMaterialData_GBuffer(const FGBufferData GBufferData,const float DeviceZ,float2 ScreenUV)
```

AST · строки 660–704

```
662 Объявляет — FLumenMaterialData Out = (FLumenMaterialData)0;
663 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==0 && !FRONT_LAYER_TRANSLUCENCY
664   Записывает в Out.DeviceZ значение DeviceZ
665   Записывает в Out.SceneDepth значение ConvertFromDeviceZ(DeviceZ)
667   Записывает в Out.WorldNormal значение GBufferData.WorldNormal
668   Записывает в Out.WorldNormalForPositionBias значение GBufferData.WorldNormal
669   Если (GBufferData.ShadingModelID == SHADINGMODELID_HAIR)
671     Записывает в Out.WorldNormalForPositionBias значение ComputeHairNormalForPositionBias(ScreenUV, Out.SceneDepth, Out.WorldNormal)
673   Записывает в Out.DiffuseAlbedo значение GBufferData.BaseColor
674   Записывает в Out.Roughness значение GBufferData.Roughness
675   Записывает в Out.Anisotropy значение HasAnisotropy(GBufferData.SelectiveOutputMask) ? GBufferData.Anisotropy : 0.0f
676   Объявляет — const bool bHasAnisotropy = abs(Out.Anisotropy) > 0;
677   Записывает в Out.TopLayerRoughness значение GetClearCoatRoughness(GBufferData)
678   Записывает в Out.MaterialAO значение GBufferData.GBufferAO
679   Записывает в Out.ShadingID значение GBufferData.ShadingModelID
680   Записывает в Out.DiffuseIndirectSampleOcclusion значение GBufferData.DiffuseIndirectSampleOcclusion
681   Записывает в Out.bNeedsSeparateLightAccumulation значение UseSubsurfaceProfile(GBufferData.ShadingModelID)
682   Записывает в Out.bIsSLW значение GBufferData.ShadingModelID == SHADINGMODELID_SINGLELAYERWATER
683   Записывает в Out.bIsValid значение GBufferData.ShadingModelID != SHADINGMODELID_UNLIT
684   Записывает в Out.bIsMegaLightsValid значение Out.bIsValid
685   Записывает в Out.bIsSimple значение GBufferData.ShadingModelID == SHADINGMODELID_DEFAULT_LIT
686   Ветка препроцессора — #if SUBSTRATE_ENABLED
687     Записывает в Out.bIsSimple значение Out.bIsSimple && !bHasAnisotropy
688     Записывает в Out.bIsComplex значение SubstrateIsComplexMaterial(GBufferData.ShadingModelID, bHasAnisotropy)
689     Записывает в Out.bIsSingle значение !Out.bIsSimple && !Out.bIsComplex
690     Ветка препроцессора — #else
691       Записывает в Out.bIsComplex значение !Out.bIsSimple
692       Записывает в Out.bIsSingle значение false
694   Записывает в Out.bIsComplexSpecial значение false
695   Записывает в Out.bIsHair значение GBufferData.ShadingModelID == SHADINGMODELID_HAIR
696   Записывает в Out.bHasBackfaceDiffuse значение GBufferData.ShadingModelID == SHADINGMODELID_TWOSIDED_FOLIAGE || GBufferData.ShadingModelID == SHADINGMODELID_SUBSURFACE
697   Записывает в Out.bRequiresBxDFImportanceSampling значение RequiresBxDFImportanceSampling(GBufferData.ShadingModelID)
698   Записывает в Out.bIsFrontLayerTranslucency значение false
699   Записывает в Out.bIsFirstPerson значение IsFirstPerson(GBufferData)
701   Записывает в Out.GBufferData значение GBufferData
703 Возвращает Out
```

<a id="sym-923135"></a>

## InternalReadMaterialData_GBuffer

Shaders/Private/Lumen/LumenMaterial.ush, строка 706 · function

```
FLumenMaterialData InternalReadMaterialData_GBuffer(uint2 InPixelPos)
```

AST · строки 706–711

```
708 Объявляет — float2 ScreenUV = (InPixelPos + 0.5f) * View.BufferSizeAndInvSize.zw;
709 Объявляет — float DeviceZ = LookupDeviceZ(InPixelPos);
710 Возвращает InternalReadMaterialData_GBuffer(GetGBufferDataUint(InPixelPos), DeviceZ, ScreenUV)
```

<a id="sym-923136"></a>

## InternalReadMaterialData_GBuffer

Shaders/Private/Lumen/LumenMaterial.ush, строка 713 · function

```
FLumenMaterialData InternalReadMaterialData_GBuffer(float2 InUV)
```

AST · строки 713–717

```
715 Объявляет — float DeviceZ = LookupDeviceZ(InUV);
716 Возвращает InternalReadMaterialData_GBuffer(GetScreenSpaceData(InUV).GBuffer, DeviceZ, InUV)
```

<a id="sym-923137"></a>

## ReadMaterialData

Shaders/Private/Lumen/LumenMaterial.ush, строка 720 · function

```
FLumenMaterialData ReadMaterialData(uint2 InPixelPos,bool bAllowStochaticMaterial=true)
```

AST · строки 720–731

```
722 Ветка препроцессора — #if MATERIAL_SOURCE == MATERIAL_SOURCE_HAIR_STRANDS
723   Возвращает InternalReadMaterialData_HairStrands(InPixelPos)
724   Ветка препроцессора — #elif FRONT_LAYER_TRANSLUCENCY
725     Возвращает InternalReadMaterialData_FrontLayerTranslucency(InPixelPos)
726     Ветка препроцессора — #elif SUBSTRATE_GBUFFER_FORMAT==1
727       Возвращает InternalReadMaterialData_Substrate(InPixelPos, bAllowStochaticMaterial)
728       Ветка препроцессора — #else
729         Возвращает InternalReadMaterialData_GBuffer(InPixelPos)
```

<a id="sym-923138"></a>

## ReadMaterialDataFromSceneTextures

Shaders/Private/Lumen/LumenMaterial.ush, строка 733 · function

```
FLumenMaterialData ReadMaterialDataFromSceneTextures(uint2 InPixelPos,float2 InBufferUV)
```

AST · строки 733–741

```
735 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1
736   Возвращает InternalReadMaterialData_Substrate(InPixelPos, false)
737   Ветка препроцессора — #else
738     Объявляет — float DeviceZ = LookupDeviceZ(InPixelPos);
739     Возвращает InternalReadMaterialData_GBuffer(GetGBufferDataFromSceneTextures(InBufferUV), DeviceZ, InBufferUV)
```

<a id="sym-923139"></a>

## ReadMaterialData

Shaders/Private/Lumen/LumenMaterial.ush, строка 743 · function

```
FLumenMaterialData ReadMaterialData(uint2 InPixelPos,float2 InBufferUV,bool bAllowStochaticMaterial=true)
```

AST · строки 743–754

```
745 Ветка препроцессора — #if MATERIAL_SOURCE == MATERIAL_SOURCE_HAIR_STRANDS
746   Возвращает InternalReadMaterialData_HairStrands(InPixelPos)
747   Ветка препроцессора — #elif FRONT_LAYER_TRANSLUCENCY
748     Возвращает InternalReadMaterialData_FrontLayerTranslucency(InPixelPos)
749     Ветка препроцессора — #elif SUBSTRATE_GBUFFER_FORMAT==1
750       Возвращает InternalReadMaterialData_Substrate(InPixelPos, bAllowStochaticMaterial)
751       Ветка препроцессора — #else
752         Возвращает InternalReadMaterialData_GBuffer(InBufferUV)
```

<a id="sym-923140"></a>

## ReadMaterialData

Shaders/Private/Lumen/LumenMaterial.ush, строка 756 · function

```
FLumenMaterialData ReadMaterialData(FLumenMaterialCoord InCoord,float MaxRoughnessToTraceSmoothReflection,bool bAllowStochaticMaterial=true)
```

AST · строки 756–767

```
758 Ветка препроцессора — #if MATERIAL_SOURCE == MATERIAL_SOURCE_HAIR_STRANDS
759   Возвращает InternalReadMaterialData_HairStrands(InCoord.SvPosition)
760   Ветка препроцессора — #elif FRONT_LAYER_TRANSLUCENCY
761     Возвращает InternalReadMaterialData_FrontLayerTranslucency(InCoord.SvPosition)
762     Ветка препроцессора — #elif SUBSTRATE_GBUFFER_FORMAT==1
763       Возвращает InternalReadMaterialData_Substrate(InCoord.SvPosition, InCoord.ClosureIndex, MaxRoughnessToTraceSmoothReflection, bAllowStochaticMaterial)
764       Ветка препроцессора — #else
765         Возвращает InternalReadMaterialData_GBuffer(InCoord.SvPosition)
```

<a id="sym-923141"></a>

## IsValid

Shaders/Private/Lumen/LumenMaterial.ush, строка 771 · function

```
bool IsValid(FLumenMaterialData In)
```

Результат определяет оператор != для левого операнда In.ShadingID и правого операнда SHADINGMODELID_UNLIT.

AST · строки 771–774

```
773 Возвращает In.ShadingID != SHADINGMODELID_UNLIT
```

<a id="sym-923142"></a>

## IsHair

Shaders/Private/Lumen/LumenMaterial.ush, строка 776 · function

```
bool IsHair(FLumenMaterialData In)
```

AST · строки 776–779

```
778 Возвращает In.bIsHair || In.ShadingID == SHADINGMODELID_HAIR
```

<a id="sym-923143"></a>

## HasBackfaceDiffuse

Shaders/Private/Lumen/LumenMaterial.ush, строка 781 · function

```
bool HasBackfaceDiffuse(FLumenMaterialData In)
```

AST · строки 781–784

```
783 Возвращает In.bHasBackfaceDiffuse || In.ShadingID == SHADINGMODELID_TWOSIDED_FOLIAGE || In.ShadingID == SHADINGMODELID_SUBSURFACE
```

<a id="sym-923144"></a>

## IsClearCoat

Shaders/Private/Lumen/LumenMaterial.ush, строка 786 · function

```
bool IsClearCoat(FLumenMaterialData In)
```

AST · строки 786–793

```
788 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1
789   Возвращает In.bHasSecondSpecularLobe
790   Ветка препроцессора — #else
791     Возвращает In.ShadingID == SHADINGMODELID_CLEAR_COAT
```

<a id="sym-923145"></a>

## IsSingleLayerWater

Shaders/Private/Lumen/LumenMaterial.ush, строка 795 · function

```
bool IsSingleLayerWater(FLumenMaterialData In)
```

AST · строки 795–798

```
797 Возвращает In.bIsSLW || In.ShadingID == SHADINGMODELID_SINGLELAYERWATER
```

<a id="sym-923146"></a>

## IsFrontLayerTranslucency

Shaders/Private/Lumen/LumenMaterial.ush, строка 800 · function

```
bool IsFrontLayerTranslucency(FLumenMaterialData In)
```

AST · строки 800–803

```
802 Возвращает In.bIsFrontLayerTranslucency
```

<a id="sym-923147"></a>

## bIsUnlit

Shaders/Private/Lumen/LumenMaterial.ush, строка 805 · function

```
bool bIsUnlit(FLumenMaterialData In)
```

Результат определяет оператор == для левого операнда In.ShadingID и правого операнда SHADINGMODELID_UNLIT.

AST · строки 805–808

```
807 Возвращает In.ShadingID == SHADINGMODELID_UNLIT
```

<a id="sym-923148"></a>

## HasAnisotropy

Shaders/Private/Lumen/LumenMaterial.ush, строка 810 · function

```
bool HasAnisotropy(FLumenMaterialData In)
```

Результат определяет оператор != для левого операнда In.Anisotropy и правого операнда 0.

AST · строки 810–813

```
812 Возвращает In.Anisotropy != 0
```

<a id="sym-923149"></a>

## ComputeIndirectLighting

Shaders/Private/Lumen/LumenMaterial.ush, строка 815 · function

```
bool ComputeIndirectLighting(FLumenMaterialData In)
```

Возвращает результат IsValid с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 815–818

```
817 Возвращает IsValid(In)
```

<a id="sym-923150"></a>

## HasHemisphericalVisibility

Shaders/Private/Lumen/LumenMaterial.ush, строка 821 · function

```
bool HasHemisphericalVisibility(FLumenMaterialData In)
```

AST · строки 821–824

```
823 Возвращает !HasBackfaceDiffuse(In) && !IsHair(In)
```

<a id="sym-923151"></a>

## HasSphericalVisibility

Shaders/Private/Lumen/LumenMaterial.ush, строка 827 · function

```
bool HasSphericalVisibility(FLumenMaterialData In)
```

AST · строки 827–830

```
829 Возвращает HasBackfaceDiffuse(In) || IsHair(In)
```

<a id="sym-923152"></a>

## HasBentNormal

Shaders/Private/Lumen/LumenMaterial.ush, строка 832 · function

```
bool HasBentNormal(FLumenMaterialData In)
```

AST · строки 832–839

```
834 Ветка препроцессора — #if GBUFFER_HAS_DIFFUSE_SAMPLE_OCCLUSION
835   Возвращает In.DiffuseIndirectSampleOcclusion != 0
836   Ветка препроцессора — #else
837     Возвращает false
```

<a id="sym-923153"></a>

## HasDefaultShading

Shaders/Private/Lumen/LumenMaterial.ush, строка 841 · function

```
bool HasDefaultShading(FLumenMaterialData In)
```

AST · строки 841–844

```
843 Возвращает In.ShadingID == SHADINGMODELID_DEFAULT_LIT || (In.ShadingID == SHADINGMODELID_SUBSTRATE && !In.bIsHair)
```

<a id="sym-923154"></a>

## HasComplexShading

Shaders/Private/Lumen/LumenMaterial.ush, строка 846 · function

```
bool HasComplexShading(FLumenMaterialData In)
```

AST · строки 846–849

```
848 Возвращает In.bIsHair || In.ShadingID == SHADINGMODELID_HAIR || In.ShadingID == SHADINGMODELID_SUBSTRATE_TOON
```

<a id="sym-923155"></a>

## ShouldComputeIndirectLighting

Shaders/Private/Lumen/LumenMaterial.ush, строка 851 · function

```
bool ShouldComputeIndirectLighting(FLumenMaterialData In)
```

Результат определяет оператор != для левого операнда In.ShadingID и правого операнда SHADINGMODELID_UNLIT.

AST · строки 851–854

```
853 Возвращает In.ShadingID != SHADINGMODELID_UNLIT
```

<a id="sym-923156"></a>

## GetTangentBasis

Shaders/Private/Lumen/LumenMaterial.ush, строка 856 · function

```
float3x3 GetTangentBasis(FLumenMaterialData In)
```

AST с фрагментами · строки 856–883

```
858 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1
859   Если (HasAnisotropy(In))
861     Возвращает In.TangentBasis
863   Иначе
865     Возвращает GetTangentBasis(In.WorldNormal)
867   Ветка препроцессора — #else
868     Ветка препроцессора — #if !FRONT_LAYER_TRANSLUCENCY
869       Если (HasAnisotropy(In))
871         Объявляет — float3x3 TangentBasis;
872         Записывает в TangentBasis[0] значение In.GBufferData.WorldTangent
873         Записывает в TangentBasis[1] значение cross(In.WorldNormal, In.GBufferData.WorldTangent)
874         Записывает в TangentBasis[2] значение In.WorldNormal
875         Возвращает TangentBasis
877       Фрагмент с неоднозначным синтаксисом — else
880     Возвращает GetTangentBasis(In.WorldNormal)
```

<a id="sym-923157"></a>

## GetClearCoatBottomNormal

Shaders/Private/Lumen/LumenMaterial.ush, строка 885 · function

```
float3 GetClearCoatBottomNormal(FLumenMaterialData In)
```

AST · строки 885–903

```
887 Ветка препроцессора — #if CLEAR_COAT_BOTTOM_NORMAL && !FRONT_LAYER_TRANSLUCENCY
888   Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT == 1
889     Если (In.bHasBottomNormal)
891       Возвращает SubstrateGetSimpleCoatBottomNormal(In.BottomNormalOct, In.WorldNormal)
893     Иначе
895       Возвращает In.WorldNormal
897     Ветка препроцессора — #else
898       Возвращает GetClearCoatBottomNormal(In.GBufferData, In.WorldNormal)
900   Ветка препроцессора — #else
901     Возвращает In.WorldNormal
```

<a id="sym-923158"></a>

## SampleSubstrateBxDF

Shaders/Private/Lumen/LumenMaterial.ush, строка 909 · function

```
FBxDFSample SampleSubstrateBxDF(const uint TermMask,FLumenMaterialData InMaterial,float3 V,float4 E)
```

AST · строки 909–927

```
911 Если (InMaterial.bIsHair)
914   Объявляет — float4 L = UniformSampleSphere(E.xy);
915   Объявляет — FBxDFSample BxDFSample;
916   Записывает в BxDFSample.L значение L.xyz
917   Записывает в BxDFSample.PDF значение L.w
918   Записывает в BxDFSample.Weight значение 1
919   Записывает в BxDFSample.Term значение TermMask
920   Возвращает BxDFSample
922 Иначе
925   Возвращает SampleDefaultLitBxDF(TermMask, InMaterial.WorldNormal, GetTangentBasis(InMaterial), InMaterial.Anisotropy, InMaterial.Roughness, V, E)
```

<a id="sym-923159"></a>

## SampleSimpleBxDF

Shaders/Private/Lumen/LumenMaterial.ush, строка 930 · function

```
FBxDFSample SampleSimpleBxDF(const uint TermMask,FLumenMaterialData InMaterial,float3 V,float4 E)
```

AST · строки 930–936

```
935 Возвращает SampleDefaultLitBxDF(TermMask, InMaterial.WorldNormal, GetTangentBasis(InMaterial), InMaterial.Anisotropy, InMaterial.Roughness, V, E)
```

<a id="sym-923160"></a>

## SampleBxDF

Shaders/Private/Lumen/LumenMaterial.ush, строка 938 · function

```
FBxDFSample SampleBxDF(const uint TermMask,FLumenMaterialData InMaterial,float3 V,float4 E)
```

AST · строки 938–952

```
940 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1
941   Возвращает SampleSubstrateBxDF(TermMask, InMaterial, V, E)
942   Ветка препроцессора — #elif FRONT_LAYER_TRANSLUCENCY
943     Объявляет — FBxDFSample Unused = (FBxDFSample)0;
944     Возвращает Unused
945     Ветка препроцессора — #else
946       Объявляет — FGBufferData InGBufferData = InMaterial.GBufferData;
947       Записывает в InGBufferData.Roughness значение InMaterial.Roughness
948       Записывает в InGBufferData.WorldNormal значение InMaterial.WorldNormal
949       Записывает в InGBufferData.ShadingModelID значение InMaterial.ShadingID
950       Возвращает SampleBxDF(TermMask, InGBufferData, V, E)
```

<a id="sym-923161"></a>

## CreateObjectData

Shaders/Private/Lumen/LumenMeshSDFCulling.usf, строка 33 · function

```
FObjectData CreateObjectData(uint ObjectIndex,uint ObjectType)
```

AST · строки 33–39

```
35 Объявляет — FObjectData ObjectData;
36 Записывает в ObjectData.Index значение ObjectIndex
37 Записывает в ObjectData.Type значение ObjectType
38 Возвращает ObjectData
```

<a id="sym-923162"></a>

## PackObjectData

Shaders/Private/Lumen/LumenMeshSDFCulling.usf, строка 41 · function

```
uint PackObjectData(FObjectData ObjectData)
```

AST · строки 41–47

```
43 Объявляет — uint PackedData;
44 Записывает в PackedData значение ObjectData.Index & 0x7FFFFFFF
45 Обновляет PackedData операцией |= с ObjectData.Type << 31
46 Возвращает PackedData
```

<a id="sym-923163"></a>

## UnpackObjectData

Shaders/Private/Lumen/LumenMeshSDFCulling.usf, строка 49 · function

```
FObjectData UnpackObjectData(uint PackedData)
```

AST · строки 49–55

```
51 Объявляет — FObjectData ObjectData;
52 Записывает в ObjectData.Index значение PackedData & 0x7FFFFFFF
53 Записывает в ObjectData.Type значение (PackedData >> 31) & 0x1
54 Возвращает ObjectData
```

<a id="sym-923164"></a>

## LengthSq

Shaders/Private/Lumen/LumenMeshSDFCulling.usf, строка 65 · function

```
float LengthSq(float3 X)
```

Возвращает результат dot с аргументами X, X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает dot(X, X)
```

<a id="sym-923165"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenMeshSDFCulling.usf, строка 131 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923166"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenMeshSDFCulling.usf, строка 163 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923167"></a>

## InterlockedAdd

Shaders/Private/Lumen/LumenMeshSDFCulling.usf, строка 168 · prototype

```
InterlockedAdd(RWNumCulledObjects[0],GSNumCulledObjects,GSGlobalWriteBaseIndex)
```

Вхождение вызова · строки 168–168

```
168 В теле другой функции вызывается InterlockedAdd(RWNumCulledObjects[0], GSNumCulledObjects, GSGlobalWriteBaseIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923168"></a>

## InterlockedAdd

Shaders/Private/Lumen/LumenMeshSDFCulling.usf, строка 169 · prototype

```
InterlockedAdd(RWObjectIndirectArguments[1],GSNumCulledObjects)
```

Вхождение вызова · строки 169–169

```
169 В теле другой функции вызывается InterlockedAdd(RWObjectIndirectArguments[1], GSNumCulledObjects). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923169"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenMeshSDFCulling.usf, строка 171 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923170"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenMeshSDFCulling.usf, строка 203 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923171"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenMeshSDFCulling.usf, строка 229 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923172"></a>

## InterlockedAdd

Shaders/Private/Lumen/LumenMeshSDFCulling.usf, строка 233 · prototype

```
InterlockedAdd(RWNumCulledObjects[0],NumGroupObjects,GroupBaseIndex)
```

Вхождение вызова · строки 233–233

```
233 В теле другой функции вызывается InterlockedAdd(RWNumCulledObjects[0], NumGroupObjects, GroupBaseIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923173"></a>

## InterlockedAdd

Shaders/Private/Lumen/LumenMeshSDFCulling.usf, строка 234 · prototype

```
InterlockedAdd(RWObjectIndirectArguments[1],NumGroupObjects)
```

Вхождение вызова · строки 234–234

```
234 В теле другой функции вызывается InterlockedAdd(RWObjectIndirectArguments[1], NumGroupObjects). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923174"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenMeshSDFCulling.usf, строка 237 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923175"></a>

## InterlockedAdd

Shaders/Private/Lumen/LumenMeshSDFCulling.usf, строка 254 · prototype

```
InterlockedAdd(RWObjectIndirectArguments[1],NumSceneObjects)
```

Вхождение вызова · строки 254–254

```
254 В теле другой функции вызывается InterlockedAdd(RWObjectIndirectArguments[1], NumSceneObjects). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923176"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenMeshSDFCulling.usf, строка 257 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923177"></a>

## ComputeFroxelGridZ

Shaders/Private/Lumen/LumenMeshSDFCulling.usf, строка 347 · function

```
uint ComputeFroxelGridZ(float SceneDepth)
```

AST · строки 347–352

```
349 Объявляет — uint ZSlice = (uint)(max(0, log2(SceneDepth * CardGridZParams.x + CardGridZParams.y) * CardGridZParams.z));
350 Записывает в ZSlice значение min(ZSlice, (uint)(CullGridSize.z - 1))
351 Возвращает ZSlice
```

<a id="sym-923178"></a>

## ComputeDepthFromZSlice

Shaders/Private/Lumen/LumenMeshSDFCulling.usf, строка 354 · function

```
float ComputeDepthFromZSlice(float ZSlice)
```

AST · строки 354–364

```
356 Ветка препроцессора — #if CULL_TO_FROXEL_GRID
357   Объявляет — float SliceDepth = (exp2(ZSlice / CardGridZParams.z) - CardGridZParams.y) / CardGridZParams.x;
358   Возвращает SliceDepth
359   Ветка препроцессора — #else
360     Объявляет — float MinTileZ = 0.0f;
361     Объявляет — float MaxTileZ = CardTraceEndDistanceFromCamera;
362     Возвращает lerp(MinTileZ, MaxTileZ, ZSlice)
```

<a id="sym-923179"></a>

## ComputeCellWorldPosition

Shaders/Private/Lumen/LumenMeshSDFCulling.usf, строка 366 · function

```
float3 ComputeCellWorldPosition(uint3 GridCoordinate,float3 CellOffset)
```

AST · строки 366–376

```
368 Объявляет — float2 VolumeUV = (GridCoordinate.xy + CellOffset.xy) / CullGridSize.xy;
369 Объявляет — float2 VolumeNDC = (VolumeUV * 2 - 1) * float2(1, -1);
371 Объявляет — float SceneDepth = ComputeDepthFromZSlice(GridCoordinate.z + CellOffset.z);
372 Объявляет — float TileDeviceZ = ConvertToDeviceZ(SceneDepth);
374 Объявляет — float4 CenterPosition = mul(float4(VolumeNDC, TileDeviceZ, 1), View.ClipToTranslatedWorld);
375 Возвращает CenterPosition.xyz / CenterPosition.w - DFHackToFloat(PrimaryView.PreViewTranslation)
```

<a id="sym-923180"></a>

## InterlockedAdd

Shaders/Private/Lumen/LumenMeshSDFCulling.usf, строка 617 · prototype

```
InterlockedAdd(RWCulledMeshSDFObjectAllocator[0],NumIntersectingObjects,StartOffset)
```

Вхождение вызова · строки 617–617

```
617 В теле другой функции вызывается InterlockedAdd(RWCulledMeshSDFObjectAllocator[0], NumIntersectingObjects, StartOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923181"></a>

## InterlockedAdd

Shaders/Private/Lumen/LumenMeshSDFCulling.usf, строка 626 · prototype

```
InterlockedAdd(RWCulledHeightfieldObjectAllocator[0],NumIntersectingObjects,StartOffset)
```

Вхождение вызова · строки 626–626

```
626 В теле другой функции вызывается InterlockedAdd(RWCulledHeightfieldObjectAllocator[0], NumIntersectingObjects, StartOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923182"></a>

## GetWorldPositionFromScreenUV

Shaders/Private/Lumen/LumenPosition.ush, строка 9 · function

```
float3 GetWorldPositionFromScreenUV(float2 ScreenUV,float SceneDepth)
```

AST · строки 9–14

```
11 Объявляет — float2 ScreenPosition = (ScreenUV - View.ScreenPositionScaleBias.wz) / View.ScreenPositionScaleBias.xy;
12 Объявляет — float3 WorldPosition = mul(float4(GetScreenPositionForProjectionType(ScreenPosition, SceneDepth), SceneDepth, 1), DFHackToFloat(PrimaryView.ScreenToWorld)).xyz;
13 Возвращает WorldPosition
```

<a id="sym-923183"></a>

## GetTranslatedWorldPositionFromScreenUV

Shaders/Private/Lumen/LumenPosition.ush, строка 16 · function

```
float3 GetTranslatedWorldPositionFromScreenUV(float2 ScreenUV,float SceneDepth)
```

AST · строки 16–20

```
18 Объявляет — float2 ScreenPosition = (ScreenUV - View.ScreenPositionScaleBias.wz) / View.ScreenPositionScaleBias.xy;
19 Возвращает mul(float4(GetScreenPositionForProjectionType(ScreenPosition, SceneDepth), SceneDepth, 1), PrimaryView.ScreenToTranslatedWorld).xyz
```

<a id="sym-923184"></a>

## GetPrevTranslatedWorldPosition

Shaders/Private/Lumen/LumenPosition.ush, строка 22 · function

```
float3 GetPrevTranslatedWorldPosition(float2 HistoryScreenPosition,float HistorySceneDepth)
```

AST · строки 22–28

```
24 Объявляет — float3 PrevPositionTranslatedWorld = mul(float4(GetScreenPositionForProjectionType(HistoryScreenPosition.xy, HistorySceneDepth), HistorySceneDepth, 1), View.PrevScreenToTranslatedWorld).xyz;
25 Объявляет — float3 PreViewTranslationOffset = DFFastLocalSubtractDemote(PrimaryView.PreViewTranslation, PrimaryView.PrevPreViewTranslation);
26 Объявляет — float3 PrevTranslatedWorldPosition = PrevPositionTranslatedWorld + PreViewTranslationOffset;
27 Возвращает PrevTranslatedWorldPosition
```

<a id="sym-923185"></a>

## GetPrevTranslatedWorldPosition

Shaders/Private/Lumen/LumenPosition.ush, строка 30 · function

```
float3 GetPrevTranslatedWorldPosition(float3 HistoryScreenPosition)
```

AST · строки 30–33

```
32 Возвращает GetPrevTranslatedWorldPosition(HistoryScreenPosition.xy, ConvertFromDeviceZ(HistoryScreenPosition.z))
```

<a id="sym-923186"></a>

## GetHistoryScreenPosition

Shaders/Private/Lumen/LumenPosition.ush, строка 36 · function

```
float3 GetHistoryScreenPosition(float2 ScreenPosition,float2 ScreenUV,float DeviceZ)
```

AST · строки 36–60

```
38 Объявляет — float3 HistoryScreenPosition = float3(ScreenPosition, DeviceZ);
39 Объявляет — bool bIsDynamicPixel = false;
42 Объявляет — float4 ThisClip = float4(HistoryScreenPosition, 1);
43 Объявляет — float4 PrevClip = mul(ThisClip, View.ClipToPrevClip);
45 Объявляет — float3 PrevScreen = PrevClip.xyz / PrevClip.w;
46 Объявляет — float3 Velocity = HistoryScreenPosition - PrevScreen;
47 Объявляет — float4 EncodedVelocity = GBufferVelocityTexture.SampleLevel(GlobalPointClampedSampler, ScreenUV, 0);
48 Записывает в bIsDynamicPixel значение EncodedVelocity.x > 0.0
50 Если (bIsDynamicPixel)
53   Записывает в Velocity значение DecodeVelocityFromTexture(EncodedVelocity)
56 Обновляет HistoryScreenPosition операцией -= с Velocity
59 Возвращает HistoryScreenPosition
```

<a id="sym-923187"></a>

## GetHistoryScreenPosition

Shaders/Private/Lumen/LumenPosition.ush, строка 62 · function

```
float3 GetHistoryScreenPosition(float2 ScreenPosition,float DeviceZ,float ReprojectDeviceZ,float4 EncodedVelocity)
```

AST · строки 62–85

```
64 Объявляет — float3 HistoryScreenPosition = float3(ScreenPosition, ReprojectDeviceZ);
65 Объявляет — bool bIsDynamicPixel = false;
68 Объявляет — float4 ThisClip = float4(HistoryScreenPosition, 1);
69 Объявляет — float4 PrevClip = mul(ThisClip, View.ClipToPrevClip);
71 Объявляет — float3 PrevScreen = PrevClip.xyz / PrevClip.w;
72 Объявляет — float3 Velocity = HistoryScreenPosition - PrevScreen;
73 Записывает в bIsDynamicPixel значение EncodedVelocity.x > 0.0
75 Если (bIsDynamicPixel)
77   Объявляет — float4 ReferencePrevClip = mul(float4(ScreenPosition, DeviceZ, 1), View.ClipToPrevClip);
78   Обновляет Velocity операцией += с DecodeVelocityFromTexture(EncodedVelocity) - (float3(ScreenPosition, DeviceZ) - ReferencePrevClip.xyz / ReferencePrevClip.w)
81 Обновляет HistoryScreenPosition операцией -= с Velocity
84 Возвращает HistoryScreenPosition
```

<a id="sym-923188"></a>

## GetHistoryScreenPositionIncludingTAAJitter

Shaders/Private/Lumen/LumenPosition.ush, строка 88 · function

```
float3 GetHistoryScreenPositionIncludingTAAJitter(float2 ScreenPosition,float2 ScreenUV,float DeviceZ)
```

AST · строки 88–93

```
90 Объявляет — float3 HistoryScreenPosition = GetHistoryScreenPosition(ScreenPosition - View.TemporalAAJitter.xy, ScreenUV, DeviceZ);
91 Обновляет HistoryScreenPosition.xy операцией += с View.TemporalAAJitter.zw
92 Возвращает HistoryScreenPosition
```

<a id="sym-923189"></a>

## ComputeHairNormalForPositionBias

Shaders/Private/Lumen/LumenPosition.ush, строка 95 · function

```
float3 ComputeHairNormalForPositionBias(float2 ScreenUV,float SceneDepth,float3 HairN)
```

AST · строки 95–100

```
97 Объявляет — const float3 TranslatedWorldPosition = GetTranslatedWorldPositionFromScreenUV(ScreenUV, SceneDepth);
98 Объявляет — const float3 V = -GetCameraVectorFromTranslatedWorldPosition(TranslatedWorldPosition);
99 Возвращает normalize(V - HairN * dot(V, HairN))
```

<a id="sym-923190"></a>

## ComputeHairNoV

Shaders/Private/Lumen/LumenPosition.ush, строка 103 · function

```
float ComputeHairNoV(float3 HairN,float3 V)
```

AST · строки 103–106

```
105 Возвращает sqrt(saturate(1.0 - Pow2(dot(HairN, V))))
```

<a id="sym-923191"></a>

## SetupProbeIndirectArgsCS

Shaders/Private/Lumen/LumenRadianceCache.usf, строка 88 · function

```
[numthreads (1,1,1)]void SetupProbeIndirectArgsCS()
```

AST · строки 88–133

```
91 Если (RWProbeFreeListAllocator[0] < 0)
93   Записывает в RWProbeFreeListAllocator[0] значение 0
96 Если (RWProbeFreeListAllocator[0] > (int)MaxNumProbes)
98   Записывает в RWProbeFreeListAllocator[0] значение (int)MaxNumProbes
101 Если (RWProbeAllocator[0] > MaxNumProbes)
103   Записывает в RWProbeAllocator[0] значение MaxNumProbes
106 Объявляет — uint NumProbesToTrace = min(ProbeTraceAllocator[0], MaxProbesToTrace);
108 Вызывает WriteDispatchIndirectArgs(RWClearProbePDFsIndirectArgs, 0, (NumProbesToTrace * NUM_RADIANCE_PROBE_PDF_COEFFICIENTS + ClearProbePDFGroupSize - 1) / ClearProbePDFGroupSize, 1, 1)
113 Вызывает WriteDispatchIndirectArgs(RWGenerateProbeTraceTilesIndirectArgs, 0, 1, 1, NumProbesToTrace)
115 Вызывает WriteDispatchIndirectArgs(RWGenerateProbeTraceTilesIndirectArgs, 1, (NumProbesToTrace + GenerateUniformProbeTraceTilesGroupSize - 1) / GenerateUniformProbeTraceTilesGroupSize, 1, 1)
117 Записывает в RWProbeTraceTileAllocator[0] значение 0
119 Вызывает WriteDispatchIndirectArgs(RWFilterProbesIndirectArgs, 0, (RadianceProbeResolution + FilterProbesGroupSizeXY - 1) / FilterProbesGroupSizeXY, (RadianceProbeResolution + FilterProbesGroupSizeXY - 1) / FilterProbesGroupSizeXY, NumProbesToTrace)
124 Вызывает WriteDispatchIndirectArgs(RWPrepareProbeOcclusionIndirectArgs, 0, 1, 1, NumProbesToTrace)
129 Вызывает WriteDispatchIndirectArgs(RWFixupProbeBordersIndirectArgs, 0, (FinalProbeResolution + TraceFromProbesGroupSizeXY - 1) / TraceFromProbesGroupSizeXY, (FinalProbeResolution + TraceFromProbesGroupSizeXY - 1) / TraceFromProbesGroupSizeXY, NumProbesToTrace)
```

<a id="sym-923192"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenRadianceCache.usf, строка 165 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923193"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenRadianceCache.usf, строка 211 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923194"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenRadianceCache.usf, строка 245 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923195"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenRadianceCache.usf, строка 262 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923196"></a>

## InterlockedAdd

Shaders/Private/Lumen/LumenRadianceCache.usf, строка 358 · prototype

```
InterlockedAdd(RWRadianceProbeSH_PDF[ProbeSHBaseCoord+CoefficientIndex],QuantizedCoefficient)
```

Вхождение вызова · строки 358–358

```
358 В теле другой функции вызывается InterlockedAdd(RWRadianceProbeSH_PDF[ProbeSHBaseCoord + CoefficientIndex], QuantizedCoefficient). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923197"></a>

## InterlockedAdd

Shaders/Private/Lumen/LumenRadianceCache.usf, строка 419 · prototype

```
InterlockedAdd(RWProbeTraceTileAllocator[0],NumTraceTiles,GlobalTraceOffset)
```

Вхождение вызова · строки 419–419

```
419 В теле другой функции вызывается InterlockedAdd(RWProbeTraceTileAllocator[0], NumTraceTiles, GlobalTraceOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923198"></a>

## ShouldRefineTraceTile

Shaders/Private/Lumen/LumenRadianceCache.usf, строка 433 · function

```
bool ShouldRefineTraceTile(uint2 TraceTileCoord,uint NumTraceTilesXY,float LevelPDFThreshold,FThreeBandSHVector BRDF)
```

AST · строки 433–442

```
435 Объявляет — float2 ProbeUV = (TraceTileCoord + float2(.5f, .5f)) / float(NumTraceTilesXY);
436 Объявляет — float3 WorldConeDirection = EquiAreaSphericalMapping(ProbeUV);
437 Объявляет — FThreeBandSHVector DirectionSH = SHBasisFunction3(WorldConeDirection);
438 Объявляет — float PDF = max(DotSH3(BRDF, DirectionSH), 0);
440 Объявляет — bool bRefineTraceTile = PDF > LevelPDFThreshold;
441 Возвращает bRefineTraceTile
```

<a id="sym-923199"></a>

## GetBRDF_PDF

Shaders/Private/Lumen/LumenRadianceCache.usf, строка 458 · function

```
FThreeBandSHVector GetBRDF_PDF(uint ProbeIndex)
```

AST · строки 458–482

```
460 Объявляет — uint SHBaseIndex = ProbeIndex * NUM_RADIANCE_PROBE_PDF_COEFFICIENTS;
461 Объявляет — float DequantizeScale = 100000.0f / (float)0xFFFFFFFF;
463 Объявляет — float TotalWeight = RadianceProbeSH_PDF[SHBaseIndex + 9];
464 Объявляет — float DecodeScale = 0.0f;
466 Если (TotalWeight > 0.0f)
468   Записывает в DecodeScale значение DequantizeScale / TotalWeight
471 Объявляет — FThreeBandSHVector BRDF;
472 Записывает в BRDF.V0.x значение RadianceProbeSH_PDF[SHBaseIndex + 0] * DecodeScale
473 Записывает в BRDF.V0.y значение RadianceProbeSH_PDF[SHBaseIndex + 1] * DecodeScale
474 Записывает в BRDF.V0.z значение RadianceProbeSH_PDF[SHBaseIndex + 2] * DecodeScale
475 Записывает в BRDF.V0.w значение RadianceProbeSH_PDF[SHBaseIndex + 3] * DecodeScale
476 Записывает в BRDF.V1.x значение RadianceProbeSH_PDF[SHBaseIndex + 4] * DecodeScale
477 Записывает в BRDF.V1.y значение RadianceProbeSH_PDF[SHBaseIndex + 5] * DecodeScale
478 Записывает в BRDF.V1.z значение RadianceProbeSH_PDF[SHBaseIndex + 6] * DecodeScale
479 Записывает в BRDF.V1.w значение RadianceProbeSH_PDF[SHBaseIndex + 7] * DecodeScale
480 Записывает в BRDF.V2.x значение RadianceProbeSH_PDF[SHBaseIndex + 8] * DecodeScale
481 Возвращает BRDF
```

<a id="sym-923200"></a>

## SubdivideTraceTileTreeOneStep

Shaders/Private/Lumen/LumenRadianceCache.usf, строка 484 · function

```
void SubdivideTraceTileTreeOneStep(uint ThreadIndex,uint BaseNumTraceTilesXY,uint Level,uint NumLevels,uint ProbeTraceIndex,FThreeBandSHVector BRDF,inout uint PendingTraceListStartIndex)
```

AST · строки 484–520

```
493 Объявляет — uint NumTraceTilesXY = BaseNumTraceTilesXY << Level;
494 Объявляет — uint NumPendingTraceTiles = SharedNumPendingTraceTiles;
496 Цикл — for (uint PendingTraceTileIndex = PendingTraceListStartIndex + ThreadIndex; PendingTraceTileIndex < NumPendingTraceTiles; PendingTraceTileIndex += THREADGROUP_SIZE * THREADGROUP_SIZE)
498   Объявляет — uint2 TraceTileCoord = UnpackTraceTileInfo(PendingTraceTileList[PendingTraceTileIndex]);
500   Если (Level < (NumLevels - 1) && ShouldRefineTraceTile(TraceTileCoord, NumTraceTilesXY, SupersampleTileBRDFThreshold, BRDF))
502     Объявляет — uint TileBaseIndex;
503     Вызывает InterlockedAdd(SharedNumPendingTraceTiles, 4, TileBaseIndex)
504     Записывает в PendingTraceTileList[TileBaseIndex + 0] значение PackTraceTileInfo(TraceTileCoord * 2 + uint2(0, 0), Level + 1, ProbeTraceIndex)
505     Записывает в PendingTraceTileList[TileBaseIndex + 1] значение PackTraceTileInfo(TraceTileCoord * 2 + uint2(1, 0), Level + 1, ProbeTraceIndex)
506     Записывает в PendingTraceTileList[TileBaseIndex + 2] значение PackTraceTileInfo(TraceTileCoord * 2 + uint2(0, 1), Level + 1, ProbeTraceIndex)
507     Записывает в PendingTraceTileList[TileBaseIndex + 3] значение PackTraceTileInfo(TraceTileCoord * 2 + uint2(1, 1), Level + 1, ProbeTraceIndex)
509   Иначе
511     Объявляет — uint TileIndex;
512     Вызывает InterlockedAdd(SharedNumCompletedTraceTiles, 1, TileIndex)
513     Записывает в CompletedTraceTileList[TileIndex] значение PackTraceTileInfo(TraceTileCoord, Level, ProbeTraceIndex)
517 Вызывает GroupMemoryBarrierWithGroupSync()
519 Записывает в PendingTraceListStartIndex значение NumPendingTraceTiles
```

<a id="sym-923201"></a>

## SubdivideTraceTileTree

Shaders/Private/Lumen/LumenRadianceCache.usf, строка 522 · function

```
void SubdivideTraceTileTree(uint ThreadIndex,uint BaseTraceTileResolution,uint NumLevels,uint ProbeTraceIndex,FThreeBandSHVector BRDF)
```

AST · строки 522–543

```
529 Объявляет — uint PendingTraceListStartIndex = 0;
534 Если (NumLevels == 3)
536   Вызывает SubdivideTraceTileTreeOneStep(ThreadIndex, BaseTraceTileResolution, 1, 3, ProbeTraceIndex, BRDF, PendingTraceListStartIndex)
537   Вызывает SubdivideTraceTileTreeOneStep(ThreadIndex, BaseTraceTileResolution, 2, 3, ProbeTraceIndex, BRDF, PendingTraceListStartIndex)
539 Иначе
539   Если (NumLevels == 2)
541     Вызывает SubdivideTraceTileTreeOneStep(ThreadIndex, BaseTraceTileResolution, 1, 2, ProbeTraceIndex, BRDF, PendingTraceListStartIndex)
```

<a id="sym-923202"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenRadianceCache.usf, строка 570 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923203"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenRadianceCache.usf, строка 615 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923204"></a>

## SubdivideTraceTileTree

Shaders/Private/Lumen/LumenRadianceCache.usf, строка 620 · prototype

```
SubdivideTraceTileTree(ThreadIndex,NumTraceTilesXY,NumLevels,ProbeTraceIndex,BRDF)
```

Комментарий исходника

```
Queue trace tiles for remaining levels
```

<a id="sym-923205"></a>

## InterlockedAdd

Shaders/Private/Lumen/LumenRadianceCache.usf, строка 624 · prototype

```
InterlockedAdd(RWProbeTraceTileAllocator[0],SharedNumCompletedTraceTiles,GlobalTraceOffset)
```

Вхождение вызова · строки 624–624

```
624 В теле другой функции вызывается InterlockedAdd(RWProbeTraceTileAllocator[0], SharedNumCompletedTraceTiles, GlobalTraceOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923206"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenRadianceCache.usf, строка 627 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923207"></a>

## SetupTraceFromProbesCS

Shaders/Private/Lumen/LumenRadianceCache.usf, строка 667 · function

```
[numthreads (1,1,1)]void SetupTraceFromProbesCS()
```

AST · строки 667–690

```
669 Объявляет — uint NumProbeTraceTiles = ProbeTraceTileAllocator[0];
674 Вызывает WriteDispatchIndirectArgs(RWTraceProbesIndirectArgs, 0, TRACE_TILE_GROUP_STRIDE, (NumProbeTraceTiles + TRACE_TILE_GROUP_STRIDE - 1) / TRACE_TILE_GROUP_STRIDE, 1)
679 Вызывает WriteDispatchIndirectArgs(RWSortProbeTraceTilesIndirectArgs, 0, (NumProbeTraceTiles + SortTraceTilesGroupSize - 1) / SortTraceTilesGroupSize, 1, 1)
684 Вызывает WriteDispatchIndirectArgs(RWRadianceCacheHardwareRayTracingIndirectArgs, 0, RADIANCE_CACHE_TRACE_TILE_SIZE_1D, NumProbeTraceTiles, 1)
689 Записывает в RWHardwareRayTracingRayAllocatorBuffer[0] значение NumProbeTraceTiles * RADIANCE_CACHE_TRACE_TILE_SIZE_1D
```

<a id="sym-923208"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenRadianceCache.usf, строка 721 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923209"></a>

## UnpackTraceTileInfo

Shaders/Private/Lumen/LumenRadianceCache.usf, строка 731 · prototype

```
UnpackTraceTileInfo(ProbeTraceTileData[TraceTileIndex],TraceTileCoord,TraceTileLevel,ProbeTraceIndex)
```

Вхождение вызова · строки 731–731

```
731 В теле другой функции вызывается UnpackTraceTileInfo(ProbeTraceTileData[TraceTileIndex], TraceTileCoord, TraceTileLevel, ProbeTraceIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923210"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenRadianceCache.usf, строка 743 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923211"></a>

## UnpackTraceTileInfo

Shaders/Private/Lumen/LumenRadianceCache.usf, строка 752 · prototype

```
UnpackTraceTileInfo(TraceTileData,TraceTileCoord,TraceTileLevel,ProbeTraceIndex)
```

Вхождение вызова · строки 752–752

```
752 В теле другой функции вызывается UnpackTraceTileInfo(TraceTileData, TraceTileCoord, TraceTileLevel, ProbeTraceIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923212"></a>

## TraceForProbeTexel

Shaders/Private/Lumen/LumenRadianceCache.usf, строка 784 · function

```
FConeTraceResult TraceForProbeTexel(FConeTraceInput TraceInput)
```

AST · строки 784–803

```
786 Объявляет — FConeTraceResult TraceResult;
787 Записывает в TraceResult значение (FConeTraceResult)0
788 Записывает в TraceResult.Lighting значение 0.0
789 Записывает в TraceResult.Transparency значение 1.0
790 Записывает в TraceResult.OpaqueHitDistance значение TraceInput.MaxTraceDistance
791 Записывает в TraceInput.bZeroRadianceIfRayStartsInsideGeometry значение true
793 Записывает в TraceInput.bExpandSurfaceUsingRayTimeInsteadOfMaxDistance значение false
795 Вызывает ConeTraceLumenSceneVoxels(TraceInput, TraceResult)
796 Вызывает ApplySkylightToTraceResult(TraceInput.ConeDirection, TraceResult)
798 Если (CalculateIrradiance > 0)
800   Обновляет TraceResult.Lighting операцией += с GetSkylightLeaking(TraceInput.ConeDirection, TraceResult.OpaqueHitDistance)
802 Возвращает TraceResult
```

<a id="sym-923213"></a>

## UnpackTraceTileInfo

Shaders/Private/Lumen/LumenRadianceCache.usf, строка 833 · prototype

```
UnpackTraceTileInfo(ProbeTraceTileData[TraceTileIndex],TraceTileCoord,TraceTileLevel,ProbeTraceIndex)
```

Вхождение вызова · строки 833–833

```
833 В теле другой функции вызывается UnpackTraceTileInfo(ProbeTraceTileData[TraceTileIndex], TraceTileCoord, TraceTileLevel, ProbeTraceIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923214"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenRadianceCache.usf, строка 896 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923215"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenRadianceCache.usf, строка 1182 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923216"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenRadianceCache.usf, строка 1266 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923217"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenRadianceCache.usf, строка 1358 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923218"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenRadianceCache.usf, строка 1456 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923219"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenRadianceCache.usf, строка 1489 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923220"></a>

## GetRadianceCacheCoverageWithUncertainCoverage

Shaders/Private/Lumen/LumenRadianceCacheCommon.ush, строка 11 · function

```
FRadianceCacheCoverage GetRadianceCacheCoverageWithUncertainCoverage(float3 TranslatedRayOrigin,float3 RayDirection,float ClipmapDitherRandom)
```

AST с фрагментами · строки 11–51

```
13 Объявляет — FRadianceCacheCoverage Coverage;
14 Записывает в Coverage.bValid значение false
15 Записывает в Coverage.MinTraceDistanceBeforeInterpolation значение 10000000.0f
17 Объявляет — uint ClipmapIndex = GetRadianceProbeClipmap(TranslatedRayOrigin, ClipmapDitherRandom);
19 Если (ClipmapIndex < NumRadianceProbeClipmaps)
21   Объявляет — float3 ProbeCoordFloat = GetRadianceProbeCoordFloat(TranslatedRayOrigin, ClipmapIndex);
22   Объявляет — float3 CornerProbeCoordFloat = ProbeCoordFloat - .5f;
23   Объявляет — int3 CornerProbeCoord = floor(CornerProbeCoordFloat);
24   Записывает в Coverage.bValid значение true
26   Объявляет — UNROLL for (int Z = 0;
27   Операция — Z < 2
27   Фрагмент с неоднозначным синтаксисом — Z++)
29   Объявляет — UNROLL for (int Y = 0;
30   Операция — Y < 2
30   Фрагмент с неоднозначным синтаксисом — Y++)
32   Объявляет — UNROLL for (int X = 0;
33   Операция — X < 2
33   Фрагмент с неоднозначным синтаксисом — X++)
35   Объявляет — int3 ProbeCoord = CornerProbeCoord + int3(X, Y, Z);
36   Объявляет — FProbeIndirectionDesc ProbeIndirection = GetProbeIndirection(ProbeCoord, ClipmapIndex);
38   Если (!ProbeIndirection.bValid)
40     Записывает в Coverage.bValid значение false
46   Объявляет — float CellOcclusionDistance = GetRadianceProbeClipmapCellSize(ClipmapIndex) * sqrt(3.0f);
47   Записывает в Coverage.MinTraceDistanceBeforeInterpolation значение GetRadianceProbeTMin(ClipmapIndex) + CellOcclusionDistance
50 Возвращает Coverage
```

<a id="sym-923221"></a>

## GetRadianceCacheCoverageWithClipmapBias

Shaders/Private/Lumen/LumenRadianceCacheCommon.ush, строка 53 · function

```
FRadianceCacheCoverage GetRadianceCacheCoverageWithClipmapBias(float3 TranslatedRayOrigin,float3 RayDirection,uint ClipmapBias,float ClipmapDitherRandom)
```

AST · строки 53–69

```
55 Объявляет — FRadianceCacheCoverage Coverage = InitRadianceCacheCoverage();
57 Записывает в Coverage.ClipmapIndex значение GetRadianceProbeClipmap(TranslatedRayOrigin, ClipmapDitherRandom)
59 Если (Coverage.ClipmapIndex < NumRadianceProbeClipmaps)
61   Записывает в Coverage.ClipmapIndex значение min(Coverage.ClipmapIndex + ClipmapBias, NumRadianceProbeClipmaps - 1)
62   Записывает в Coverage.bValid значение true
64   Объявляет — float CellOcclusionDistance = GetRadianceProbeClipmapCellSize(Coverage.ClipmapIndex) * sqrt(3.0f);
65   Записывает в Coverage.MinTraceDistanceBeforeInterpolation значение GetRadianceProbeTMin(Coverage.ClipmapIndex) + CellOcclusionDistance
68 Возвращает Coverage
```

<a id="sym-923222"></a>

## Newline

Shaders/Private/Lumen/LumenRadianceCacheDebug.usf, строка 30 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 30–30

```
30 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923223"></a>

## Print

Shaders/Private/Lumen/LumenRadianceCacheDebug.usf, строка 35 · prototype

```
Print(Context,PriorityHistogram[BucketIndex])
```

Вхождение вызова · строки 35–35

```
35 В теле другой функции вызывается Print(Context, PriorityHistogram[BucketIndex]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923224"></a>

## Newline

Shaders/Private/Lumen/LumenRadianceCacheDebug.usf, строка 39 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 39–39

```
39 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923225"></a>

## PrintSymbol

Shaders/Private/Lumen/LumenRadianceCacheDebug.usf, строка 43 · prototype

```
PrintSymbol(Context,_SPC_)
```

Вхождение вызова · строки 43–43

```
43 В теле другой функции вызывается PrintSymbol(Context, _SPC_). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923226"></a>

## Newline

Shaders/Private/Lumen/LumenRadianceCacheDebug.usf, строка 50 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 50–50

```
50 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923227"></a>

## Print

Shaders/Private/Lumen/LumenRadianceCacheDebug.usf, строка 52 · prototype

```
Print(Context,MaxUpdateBucketIndex)
```

Вхождение вызова · строки 52–52

```
52 В теле другой функции вызывается Print(Context, MaxUpdateBucketIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923228"></a>

## Newline

Shaders/Private/Lumen/LumenRadianceCacheDebug.usf, строка 54 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 54–54

```
54 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923229"></a>

## Print

Shaders/Private/Lumen/LumenRadianceCacheDebug.usf, строка 56 · prototype

```
Print(Context,LocalMaxTracesFromMaxUpdateBucket)
```

Вхождение вызова · строки 56–56

```
56 В теле другой функции вызывается Print(Context, LocalMaxTracesFromMaxUpdateBucket). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923230"></a>

## Newline

Shaders/Private/Lumen/LumenRadianceCacheDebug.usf, строка 58 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 58–58

```
58 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923231"></a>

## Newline

Shaders/Private/Lumen/LumenRadianceCacheDebug.usf, строка 61 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 61–61

```
61 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923232"></a>

## Newline

Shaders/Private/Lumen/LumenRadianceCacheDebug.usf, строка 67 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 67–67

```
67 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923233"></a>

## Print

Shaders/Private/Lumen/LumenRadianceCacheDebug.usf, строка 69 · prototype

```
Print(Context,ProbesToUpdateTraceCost[1])
```

Вхождение вызова · строки 69–69

```
69 В теле другой функции вызывается Print(Context, ProbesToUpdateTraceCost[1]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923234"></a>

## Newline

Shaders/Private/Lumen/LumenRadianceCacheDebug.usf, строка 71 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 71–71

```
71 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923235"></a>

## Newline

Shaders/Private/Lumen/LumenRadianceCacheDebug.usf, строка 75 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 75–75

```
75 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923236"></a>

## Print

Shaders/Private/Lumen/LumenRadianceCacheDebug.usf, строка 77 · prototype

```
Print(Context,ProbeTraceAllocator[0])
```

Вхождение вызова · строки 77–77

```
77 В теле другой функции вызывается Print(Context, ProbeTraceAllocator[0]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923237"></a>

## Newline

Shaders/Private/Lumen/LumenRadianceCacheDebug.usf, строка 79 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 79–79

```
79 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923238"></a>

## Newline

Shaders/Private/Lumen/LumenRadianceCacheDebug.usf, строка 83 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 83–83

```
83 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923239"></a>

## Print

Shaders/Private/Lumen/LumenRadianceCacheDebug.usf, строка 85 · prototype

```
Print(Context,ProbeTraceTileAllocator[0])
```

Вхождение вызова · строки 85–85

```
85 В теле другой функции вызывается Print(Context, ProbeTraceTileAllocator[0]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923240"></a>

## Newline

Shaders/Private/Lumen/LumenRadianceCacheDebug.usf, строка 87 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 87–87

```
87 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923241"></a>

## Print

Shaders/Private/Lumen/LumenRadianceCacheDebug.usf, строка 89 · prototype

```
Print(Context,MaxNumProbes)
```

Вхождение вызова · строки 89–89

```
89 В теле другой функции вызывается Print(Context, MaxNumProbes). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923242"></a>

## Newline

Shaders/Private/Lumen/LumenRadianceCacheDebug.usf, строка 91 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 91–91

```
91 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923243"></a>

## Newline

Shaders/Private/Lumen/LumenRadianceCacheDebug.usf, строка 96 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 96–96

```
96 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923244"></a>

## Print

Shaders/Private/Lumen/LumenRadianceCacheDebug.usf, строка 98 · prototype

```
Print(Context,ProbeAllocator[0])
```

Вхождение вызова · строки 98–98

```
98 В теле другой функции вызывается Print(Context, ProbeAllocator[0]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923245"></a>

## Newline

Shaders/Private/Lumen/LumenRadianceCacheDebug.usf, строка 100 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 100–100

```
100 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923246"></a>

## Print

Shaders/Private/Lumen/LumenRadianceCacheDebug.usf, строка 102 · prototype

```
Print(Context,ProbeFreeListAllocator[0])
```

Вхождение вызова · строки 102–102

```
102 В теле другой функции вызывается Print(Context, ProbeFreeListAllocator[0]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923247"></a>

## GetTraceTileAtlasCoord

Shaders/Private/Lumen/LumenRadianceCacheHardwareRayTracing.usf, строка 28 · function

```
uint2 GetTraceTileAtlasCoord(uint TraceTileIndex,uint2 CoordInTraceTile)
```

AST · строки 28–32

```
30 Объявляет — uint2 TraceAtlasCoord = (RADIANCE_CACHE_TRACE_TILE_SIZE_2D * uint2(TraceTileIndex % TRACE_TILE_ATLAS_STRITE_IN_TILES, TraceTileIndex / TRACE_TILE_ATLAS_STRITE_IN_TILES)) + CoordInTraceTile;
31 Возвращает TraceAtlasCoord
```

<a id="sym-923248"></a>

## EncodeRadianceCacheTraceTexel

Shaders/Private/Lumen/LumenRadianceCacheHardwareRayTracing.usf, строка 34 · function

```
uint EncodeRadianceCacheTraceTexel(uint TraceTileIndex,uint2 TraceTexelCoord)
```

AST · строки 34–40

```
36 Объявляет — uint Encoded = TraceTileIndex & 0xFFFFFF;
37 Обновляет Encoded операцией |= с (TraceTexelCoord.x << 24)
38 Обновляет Encoded операцией |= с (TraceTexelCoord.y << 28)
39 Возвращает Encoded
```

<a id="sym-923249"></a>

## DecodeRadianceCacheTraceTexel

Shaders/Private/Lumen/LumenRadianceCacheHardwareRayTracing.usf, строка 42 · function

```
void DecodeRadianceCacheTraceTexel(uint Encoded,inout uint TraceTileIndex,inout uint2 TraceTexelCoord)
```

AST · строки 42–47

```
44 Записывает в TraceTileIndex значение Encoded & 0xFFFFFF
45 Записывает в TraceTexelCoord.x значение (Encoded >> 24) & 0xF
46 Записывает в TraceTexelCoord.y значение (Encoded >> 28) & 0xF
```

<a id="sym-923250"></a>

## LumenRadianceCacheHardwareRayTracingIndirectArgsCS

Shaders/Private/Lumen/LumenRadianceCacheHardwareRayTracing.usf, строка 64 · function

```
[numthreads (1,1,1)]void LumenRadianceCacheHardwareRayTracingIndirectArgsCS()
```

AST · строки 64–83

```
66 Объявляет — uint NumRays = CompactedTraceTexelAllocator_0[0];
67 Ветка препроцессора — #if RADIANCE_CACHE_BATCH_SIZE > 1
69   Обновляет NumRays операцией += с CompactedTraceTexelAllocator_1[0]
73 Объявляет — uint NumGroups = (NumRays + OutputThreadGroupSize.x - 1) / OutputThreadGroupSize.x;
74 Объявляет — int3 IndirectArgs = GetRayTracingThreadCountWrapped(NumGroups, RADIANCE_CACHE_TRACE_TILE_SIZE_1D);
75 Вызывает WriteDispatchIndirectArgs(RWHardwareRayTracingIndirectArgs, 0, IndirectArgs)
77 Ветка препроцессора — #if RESOLVE_INDIRECT_ARGS
80   Вызывает WriteDispatchIndirectArgs(RWResolveIndirectArgs, 0, DivideAndRoundUp64(NumRays), 1, 1)
```

<a id="sym-923251"></a>

## LoadRadianceCache

Shaders/Private/Lumen/LumenRadianceCacheHardwareRayTracing.usf, строка 136 · function

```
FRadianceCache LoadRadianceCache(uint RadianceCacheIndex,uint LocalTraceTileIndex)
```

AST с фрагментами · строки 136–178

```
138 Объявляет — FRadianceCache RadianceCache;
140 Ветка препроцессора — #if RADIANCE_CACHE_BATCH_SIZE > 1
141   Если (RadianceCacheIndex == 1)
143     Вызывает UnpackTraceTileInfo(RadianceCache_1_ProbeTraceTileData[LocalTraceTileIndex], RadianceCache.TraceTileCoord, RadianceCache.TraceTileLevel, RadianceCache.ProbeTraceIndex)
145     Объявляет — FProbeTraceData ProbeTraceData = GetProbeTraceDataNoOffset(RadianceCache_1_ProbeTraceData[RadianceCache.ProbeTraceIndex]);
146     Записывает в RadianceCache.ProbeTranslatedWorldCenter значение ProbeTraceData.ProbeTranslatedWorldCenter + RadianceCache_1_ProbeWorldOffset[ProbeTraceData.ProbeIndex].xyz
147     Записывает в RadianceCache.ClipmapIndex значение ProbeTraceData.ClipmapIndex
148     Записывает в RadianceCache.ProbeIndex значение ProbeTraceData.ProbeIndex
150     Записывает в RadianceCache.ProbeTMin значение RadianceCache_1_RadianceProbeSettings[RadianceCache.ClipmapIndex].x
151     Записывает в RadianceCache.ProbeResolution значение RadianceCache_1_RadianceProbeResolution
152     Записывает в RadianceCache.ProbeAtlasResolutionModuloMask значение RadianceCache_1_ProbeAtlasResolutionModuloMask
153     Записывает в RadianceCache.ProbeAtlasResolutionDivideShift значение RadianceCache_1_ProbeAtlasResolutionDivideShift
154     Записывает в RadianceCache.bFarField значение RadianceCache_1_FarField != 0
155     Записывает в RadianceCache.bSkyVisibility значение RadianceCache_1_SkyVisibility != 0
156     Записывает в RadianceCache.bSkylightLeaking значение RadianceCache_1_SkylightLeaking
158   Фрагмент с неоднозначным синтаксисом — else
161 Вызывает UnpackTraceTileInfo(RadianceCache_0_ProbeTraceTileData[LocalTraceTileIndex], RadianceCache.TraceTileCoord, RadianceCache.TraceTileLevel, RadianceCache.ProbeTraceIndex)
163 Объявляет — FProbeTraceData ProbeTraceData = GetProbeTraceDataNoOffset(RadianceCache_0_ProbeTraceData[RadianceCache.ProbeTraceIndex]);
164 Записывает в RadianceCache.ProbeTranslatedWorldCenter значение ProbeTraceData.ProbeTranslatedWorldCenter + RadianceCache_0_ProbeWorldOffset[ProbeTraceData.ProbeIndex].xyz
165 Записывает в RadianceCache.ClipmapIndex значение ProbeTraceData.ClipmapIndex
166 Записывает в RadianceCache.ProbeIndex значение ProbeTraceData.ProbeIndex
168 Записывает в RadianceCache.ProbeTMin значение RadianceCache_0_RadianceProbeSettings[RadianceCache.ClipmapIndex].x
169 Записывает в RadianceCache.ProbeResolution значение RadianceCache_0_RadianceProbeResolution
170 Записывает в RadianceCache.ProbeAtlasResolutionModuloMask значение RadianceCache_0_ProbeAtlasResolutionModuloMask
171 Записывает в RadianceCache.ProbeAtlasResolutionDivideShift значение RadianceCache_0_ProbeAtlasResolutionDivideShift
172 Записывает в RadianceCache.bFarField значение RadianceCache_0_FarField != 0
173 Записывает в RadianceCache.bSkyVisibility значение RadianceCache_0_SkyVisibility != 0
174 Записывает в RadianceCache.bSkylightLeaking значение RadianceCache_0_SkylightLeaking
177 Возвращает RadianceCache
```

<a id="sym-923252"></a>

## TraceRadianceCacheProbeTexel

Shaders/Private/Lumen/LumenRadianceCacheHardwareRayTracing.usf, строка 213 · function

```
void TraceRadianceCacheProbeTexel(uint RadianceCacheIndex,uint LocalTraceTileIndex,uint GlobalTraceTileIndex,uint2 TexelCoord,float TraceHitDistance)
```

AST · строки 213–327

```
220 Объявляет — FRadianceCache RadianceCache = LoadRadianceCache(RadianceCacheIndex, LocalTraceTileIndex);
222 Объявляет — uint TraceResolution = (RadianceCache.ProbeResolution / 2) << RadianceCache.TraceTileLevel;
223 Объявляет — uint2 ProbeTexelCoord = RadianceCache.TraceTileCoord * RADIANCE_CACHE_TRACE_TILE_SIZE_2D + TexelCoord;
225 Если (all(ProbeTexelCoord < TraceResolution))
227   Объявляет — float2 ProbeTexelCenter = float2(0.5, 0.5);
228   Объявляет — float2 ProbeUV = (ProbeTexelCoord + ProbeTexelCenter) / float(TraceResolution);
229   Объявляет — float3 WorldConeDirection = EquiAreaSphericalMapping(ProbeUV);
232   Объявляет — float ConeHalfAngle = acosFast(1.0f - 1.0f / (float)(TraceResolution * TraceResolution));
234   Объявляет — FRayDesc Ray;
235   Записывает в Ray.Origin значение RadianceCache.ProbeTranslatedWorldCenter
236   Записывает в Ray.Direction значение WorldConeDirection
238   Объявляет — float ClippedNearFieldMaxTraceDistance = ClipAndDitherNearFieldMaxTraceDistance( Ray.Origin, Ray.Direction, ProbeTexelCoord, NearFieldSceneRadius, NearFieldMaxTraceDistance, /*NearFieldMaxTraceDistanceDitherScale*/ 0.0f);
246   Записывает в Ray.TMin значение max(RadianceCache.ProbeTMin, TraceHitDistance - PullbackBias)
247   Записывает в Ray.TMax значение max(ClippedNearFieldMaxTraceDistance - PullbackBias, Ray.TMin)
248   Ветка препроцессора — #if ENABLE_FAR_FIELD_TRACING
250     Записывает в Ray.TMin значение max(Ray.TMin, FarFieldBias)
251     Записывает в Ray.TMax значение max(Ray.TMax, FarFieldMaxTraceDistance)
255   Объявляет — FRayCone RayCone = (FRayCone)0;
256   Записывает в RayCone значение PropagateRayCone(RayCone, ConeHalfAngle, 0.0)
258   Объявляет — const uint LinearCoord = ProbeTexelCoord.y * RADIANCE_CACHE_TRACE_TILE_SIZE_2D + ProbeTexelCoord.x;
260   Объявляет — FRayTracedLightingContext Context = CreateRayTracedLightingContext( RayCone, ProbeTexelCoord, LinearCoord, /*CullingMode*/ RAY_FLAG_NONE, // Disable culling in order to minimize leaking when rays start inside walls MaxTraversalIterations, MeshSectionVisibilityTest != 0);
268   Ветка препроцессора — #if LUMEN_HARDWARE_INLINE_RAYTRACING
270     Записывает в Context.HitGroupData значение HitGroupData
271     Записывает в Context.RayTracingSceneMetadata значение RayTracingSceneMetadata
272     Записывает в Context.RWInstanceHitCountBuffer значение RWInstanceHitCountBuffer
276   Объявляет — FRayTracedLightingResult Result = CreateRayTracedLightingResult(Ray);
277   Ветка препроцессора — #if RAY_TRACING_PASS == RAY_TRACING_PASS_HIT_LIGHTING
279     Записывает в Context.bHitLightingDirectLighting значение HitLightingDirectLighting != 0
280     Записывает в Context.bHitLightingSkylight значение HitLightingSkylight != 0
281     Записывает в Context.bUseReflectionCaptures значение false
282     Записывает в Context.bForceOpaque значение HitLightingForceOpaque
283     Записывает в Context.HitLightingShadowMode значение HitLightingShadowMode
284     Записывает в Context.HitLightingShadowTranslucencyMode значение HitLightingShadowTranslucencyMode
285     Записывает в Context.HitLightingShadowMaxTraceDistance значение NearFieldMaxTraceDistance
286     Записывает в Result значение TraceAndCalculateRayTracedLighting(TLAS, FarFieldTLAS, Ray, Context)
288     Ветка препроцессора — #elif RAY_TRACING_PASS == RAY_TRACING_PASS_DEFAULT
290       Записывает в Result значение TraceSurfaceCacheRay(TLAS, Ray, Context)
292       Ветка препроцессора — #elif RAY_TRACING_PASS == RAY_TRACING_PASS_FAR_FIELD
294         Записывает в Result значение TraceSurfaceCacheFarFieldRay(FarFieldTLAS, Ray, Context)
298   Если (!Result.bIsHit)
300     Объявляет — FConeTraceResult TraceResult = (FConeTraceResult)0;
301     Записывает в TraceResult.Transparency значение 1
302     Вызывает ApplySkylightToTraceResult(Ray.Direction, TraceResult)
303     Записывает в Result.Radiance значение TraceResult.Lighting
306   Если (RadianceCache.bSkylightLeaking > 0)
308     Обновляет Result.Radiance операцией += с GetSkylightLeaking(Ray.Direction, Result.TraceHitDistance)
311   Операция — #define DEBUG_VISUALIZE_SAMPLING_RESOLUTION 0
312   Ветка препроцессора — #if DEBUG_VISUALIZE_SAMPLING_RESOLUTION
314     Записывает в Result.Radiance значение RadianceCache.TraceTileLevel == 0 ? float3(0, 1, 0) : (RadianceCache.TraceTileLevel == 1 ? float3(1, 0, 0) : float3(1, 0, 1))
317   Если (GlobalTraceTileIndex < TempAtlasNumTraceTiles)
319     Объявляет — uint2 TraceAtlasCoord = GetTraceTileAtlasCoord(GlobalTraceTileIndex, TexelCoord);
320     Записывает в RWTraceRadianceTexture[TraceAtlasCoord] значение QuantizeForFloatRenderTarget(Result.Radiance * CachedLightingPreExposure, int3(TraceAtlasCoord, View.StateFrameIndexMod8))
321     Ветка препроцессора — #if RADIANCE_CACHE_SKY_VISIBILITY
322       Записывает в RWTraceSkyVisibilityTexture[TraceAtlasCoord] значение Result.bIsHit ? 0.0f : 1.0f
324     Записывает в RWTraceHitTexture[TraceAtlasCoord] значение EncodeProbeDepth(InitProbeDepth(Result.TraceHitDistance, Result.bIsHit, Result.bFrontface, Result.bHitTwoSided))
```

<a id="sym-923253"></a>

## LumenRadianceCacheHardwareRayTracingCommon

Shaders/Private/Lumen/LumenRadianceCacheHardwareRayTracing.usf, строка 330 · function

```
void LumenRadianceCacheHardwareRayTracingCommon(uint GroupId,uint GroupThreadId)
```

AST с фрагментами · строки 330–418

```
332 Ветка препроцессора — #if RAY_TRACING_PASS == RAY_TRACING_PASS_DEFAULT || RAY_TRACING_PASS == RAY_TRACING_PASS_HIT_LIGHTING
336   Объявляет — uint GlobalTraceTileIndex = GroupId;
337   Объявляет — uint MaxLocalTraceTileIndex = RadianceCache_0_ProbeTraceTileAllocator[0];
339   Объявляет — uint RadianceCacheIndex = 0;
340   Объявляет — uint LocalTraceTileIndex = GroupId;
342   Ветка препроцессора — #if RADIANCE_CACHE_BATCH_SIZE == 2
345     Если (GlobalTraceTileIndex >= MaxLocalTraceTileIndex)
347       Записывает в RadianceCacheIndex значение 1
348       Записывает в LocalTraceTileIndex значение GlobalTraceTileIndex - MaxLocalTraceTileIndex
349       Записывает в MaxLocalTraceTileIndex значение RadianceCache_1_ProbeTraceTileAllocator[0]
354   Если (LocalTraceTileIndex < MaxLocalTraceTileIndex)
356     Объявляет — uint2 TexelCoord = uint2(GroupThreadId % RADIANCE_CACHE_TRACE_TILE_SIZE_2D, GroupThreadId / RADIANCE_CACHE_TRACE_TILE_SIZE_2D);
358     Вызывает TraceRadianceCacheProbeTexel( RadianceCacheIndex, LocalTraceTileIndex, GlobalTraceTileIndex, TexelCoord, /*TraceHitDistance*/ 0.0f)
366   Ветка препроцессора — #elif RAY_TRACING_PASS == RAY_TRACING_PASS_FAR_FIELD
369     Объявляет — uint GlobalCompactedTraceIndex = GroupId * RADIANCE_CACHE_TRACE_TILE_SIZE_1D + GroupThreadId;
370     Объявляет — uint LocalCompactedTraceIndex = GlobalCompactedTraceIndex;
371     Объявляет — uint MaxLocalCompactedTraceIndex = RadianceCache_0_CompactedTraceTexelAllocator[0];
372     Объявляет — uint RadianceCacheIndex = 0;
374     Ветка препроцессора — #if RADIANCE_CACHE_BATCH_SIZE == 2
377       Если (GlobalCompactedTraceIndex >= MaxLocalCompactedTraceIndex)
379         Записывает в RadianceCacheIndex значение 1
380         Записывает в LocalCompactedTraceIndex значение GlobalCompactedTraceIndex - MaxLocalCompactedTraceIndex
381         Записывает в MaxLocalCompactedTraceIndex значение RadianceCache_1_CompactedTraceTexelAllocator[0]
386     Если (LocalCompactedTraceIndex < MaxLocalCompactedTraceIndex)
388       Объявляет — uint2 TexelCoord = uint2(GroupThreadId % RADIANCE_CACHE_TRACE_TILE_SIZE_2D, GroupThreadId / RADIANCE_CACHE_TRACE_TILE_SIZE_2D);
389       Объявляет — uint GlobalTraceTileIndex = 0;
390       Объявляет — uint LocalTraceTileIndex = 0;
392       Ветка препроцессора — #if RADIANCE_CACHE_BATCH_SIZE == 2
393         Если (RadianceCacheIndex == 1)
395           Вызывает DecodeRadianceCacheTraceTexel(RadianceCache_1_CompactedTraceTexelData[LocalCompactedTraceIndex], GlobalTraceTileIndex, TexelCoord)
396           Записывает в LocalTraceTileIndex значение GlobalTraceTileIndex - RadianceCache_0_ProbeTraceTileAllocator[0]
398         Фрагмент с неоднозначным синтаксисом — else
401       Вызывает DecodeRadianceCacheTraceTexel(RadianceCache_0_CompactedTraceTexelData[LocalCompactedTraceIndex], GlobalTraceTileIndex, TexelCoord)
402       Записывает в LocalTraceTileIndex значение GlobalTraceTileIndex
405       Объявляет — uint2 TraceAtlasCoord = GetTraceTileAtlasCoord(GlobalTraceTileIndex, TexelCoord);
406       Объявляет — float TraceHitDistance = DecodeProbeDepth(RWTraceHitTexture[TraceAtlasCoord].x).HitDistance;
408       Вызывает TraceRadianceCacheProbeTexel( RadianceCacheIndex, LocalTraceTileIndex, GlobalTraceTileIndex, TexelCoord, TraceHitDistance)
```

<a id="sym-923254"></a>

## RAY_TRACING_ENTRY_RAYGEN

Shaders/Private/Lumen/LumenRadianceCacheHardwareRayTracing.usf, строка 441 · function

```
RAY_TRACING_ENTRY_RAYGEN(LumenRadianceCacheHardwareRayTracingRGS)
```

AST · строки 441–448

```
443 Объявляет — uint ThreadIndex = GetUnWrappedRayTracingDispatchThreadId(DispatchRaysIndex(), RADIANCE_CACHE_TRACE_TILE_SIZE_1D);
445 Вызывает LumenRadianceCacheHardwareRayTracingCommon( ThreadIndex / RADIANCE_CACHE_TRACE_TILE_SIZE_1D, ThreadIndex % RADIANCE_CACHE_TRACE_TILE_SIZE_1D)
```

<a id="sym-923255"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenRadianceCacheHardwareRayTracing.usf, строка 502 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923256"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenRadianceCacheHardwareRayTracing.usf, строка 525 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923257"></a>

## InterlockedAdd

Shaders/Private/Lumen/LumenRadianceCacheHardwareRayTracing.usf, строка 534 · prototype

```
InterlockedAdd(RWCompactedTraceTexelAllocator_1[0],SharedTraceTexelAllocator,SharedGlobalTraceTexelStartOffset)
```

Вхождение вызова · строки 534–534

```
534 В теле другой функции вызывается InterlockedAdd(RWCompactedTraceTexelAllocator_1[0], SharedTraceTexelAllocator, SharedGlobalTraceTexelStartOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923258"></a>

## InterlockedAdd

Shaders/Private/Lumen/LumenRadianceCacheHardwareRayTracing.usf, строка 539 · prototype

```
InterlockedAdd(RWCompactedTraceTexelAllocator_0[0],SharedTraceTexelAllocator,SharedGlobalTraceTexelStartOffset)
```

Вхождение вызова · строки 539–539

```
539 В теле другой функции вызывается InterlockedAdd(RWCompactedTraceTexelAllocator_0[0], SharedTraceTexelAllocator, SharedGlobalTraceTexelStartOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923259"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenRadianceCacheHardwareRayTracing.usf, строка 543 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923260"></a>

## GetRadianceProbeTMin

Shaders/Private/Lumen/LumenRadianceCacheInterpolation.ush, строка 82 · function

```
float GetRadianceProbeTMin(uint ClipmapIndex)
```

AST · строки 82–85

```
84 Возвращает RadianceProbeSettings[ClipmapIndex].x
```

<a id="sym-923261"></a>

## GetRadianceProbeClipmapCornerTWS

Shaders/Private/Lumen/LumenRadianceCacheInterpolation.ush, строка 88 · function

```
float3 GetRadianceProbeClipmapCornerTWS(uint ClipmapIndex)
```

AST · строки 88–91

```
90 Возвращает ClipmapCornerTWSAndCellSize[ClipmapIndex].xyz
```

<a id="sym-923262"></a>

## GetRadianceProbeClipmapCellSize

Shaders/Private/Lumen/LumenRadianceCacheInterpolation.ush, строка 93 · function

```
float GetRadianceProbeClipmapCellSize(uint ClipmapIndex)
```

AST · строки 93–96

```
95 Возвращает ClipmapCornerTWSAndCellSize[ClipmapIndex].w
```

<a id="sym-923263"></a>

## GetRadianceProbeCoordFloat

Shaders/Private/Lumen/LumenRadianceCacheInterpolation.ush, строка 98 · function

```
float3 GetRadianceProbeCoordFloat(float3 ProbeTranslatedWorldPosition,uint ClipmapIndex)
```

AST · строки 98–104

```
100 Объявляет — const float3 CornerTranslatedWorldPosition = GetRadianceProbeClipmapCornerTWS(ClipmapIndex);
101 Объявляет — const float3 CornerToProbe = ProbeTranslatedWorldPosition - CornerTranslatedWorldPosition;
102 Объявляет — const float CellSize = GetRadianceProbeClipmapCellSize(ClipmapIndex);
103 Возвращает CornerToProbe / CellSize
```

<a id="sym-923264"></a>

## GetRadianceProbeCoord

Shaders/Private/Lumen/LumenRadianceCacheInterpolation.ush, строка 106 · function

```
int3 GetRadianceProbeCoord(float3 ProbeTranslatedWorldPosition,uint ClipmapIndex)
```

AST · строки 106–110

```
109 Возвращает floor(GetRadianceProbeCoordFloat(ProbeTranslatedWorldPosition, ClipmapIndex))
```

<a id="sym-923265"></a>

## GetRadianceProbeBottomCornerCoord

Shaders/Private/Lumen/LumenRadianceCacheInterpolation.ush, строка 112 · function

```
int3 GetRadianceProbeBottomCornerCoord(float3 ProbeTranslatedWorldPosition,uint ClipmapIndex)
```

AST · строки 112–115

```
114 Возвращает floor(GetRadianceProbeCoordFloat(ProbeTranslatedWorldPosition, ClipmapIndex) - 0.5f)
```

<a id="sym-923266"></a>

## GetProbeTranslatedWorldPositionNoOffset

Shaders/Private/Lumen/LumenRadianceCacheInterpolation.ush, строка 117 · function

```
float3 GetProbeTranslatedWorldPositionNoOffset(uint3 ProbeCoord,uint ClipmapIndex)
```

AST · строки 117–124

```
119 Объявляет — const float3 CornerTranslatedWorldPosition = GetRadianceProbeClipmapCornerTWS(ClipmapIndex);
120 Объявляет — const float CellSize = GetRadianceProbeClipmapCellSize(ClipmapIndex);
122 Объявляет — const float3 CornerToProbe = (ProbeCoord + 0.5) * CellSize;
123 Возвращает CornerTranslatedWorldPosition + CornerToProbe
```

<a id="sym-923267"></a>

## GetProbeTranslatedWorldPosition

Shaders/Private/Lumen/LumenRadianceCacheInterpolation.ush, строка 126 · function

```
float3 GetProbeTranslatedWorldPosition(uint3 ProbeCoord,uint ClipmapIndex,uint ProbeIndex)
```

AST · строки 126–129

```
128 Возвращает GetProbeTranslatedWorldPositionNoOffset(ProbeCoord, ClipmapIndex) + ProbeWorldOffset[ProbeIndex].xyz
```

<a id="sym-923268"></a>

## IsValidRadianceCacheClipmap

Shaders/Private/Lumen/LumenRadianceCacheInterpolation.ush, строка 131 · function

```
bool IsValidRadianceCacheClipmap(uint FRadianceCacheCoverage)
```

Результат определяет оператор < для левого операнда FRadianceCacheCoverage и правого операнда NumRadianceProbeClipmaps.

AST · строки 131–134

```
133 Возвращает FRadianceCacheCoverage < NumRadianceProbeClipmaps
```

<a id="sym-923269"></a>

## GetRadianceProbeClipmap

Shaders/Private/Lumen/LumenRadianceCacheInterpolation.ush, строка 136 · function

```
uint GetRadianceProbeClipmap(float3 TranslatedWorldSpacePosition,float ClipmapDitherRandom)
```

AST · строки 136–154

```
138 Объявляет — uint ClipmapIndex = 0;
140 Цикл — for (; ClipmapIndex < NumRadianceProbeClipmaps; ++ClipmapIndex)
142   Объявляет — float3 ProbeCoordFloat = GetRadianceProbeCoordFloat(TranslatedWorldSpacePosition, ClipmapIndex);
143   Объявляет — float3 BottomEdgeFades = saturate((ProbeCoordFloat - .5f) * InvClipmapFadeSize);
144   Объявляет — float3 TopEdgeFades = saturate(((float3)RadianceProbeClipmapResolution - .5f - ProbeCoordFloat) * InvClipmapFadeSize);
145   Объявляет — float EdgeFade = min(min3(BottomEdgeFades.x, BottomEdgeFades.y, BottomEdgeFades.z), min3(TopEdgeFades.x, TopEdgeFades.y, TopEdgeFades.z));
147   Если (EdgeFade > ClipmapDitherRandom)
149     Возвращает ClipmapIndex
153 Возвращает NumRadianceProbeClipmaps
```

<a id="sym-923270"></a>

## InitRadianceCacheCoverage

Shaders/Private/Lumen/LumenRadianceCacheInterpolation.ush, строка 167 · function

```
FRadianceCacheCoverage InitRadianceCacheCoverage()
```

AST · строки 167–174

```
169 Объявляет — FRadianceCacheCoverage Out;
170 Записывает в Out.ClipmapIndex значение 0
171 Записывает в Out.MinTraceDistanceBeforeInterpolation значение 10000000.0f
172 Записывает в Out.bValid значение false
173 Возвращает Out
```

<a id="sym-923271"></a>

## GetRadianceCacheCoverage

Shaders/Private/Lumen/LumenRadianceCacheInterpolation.ush, строка 179 · function

```
FRadianceCacheCoverage GetRadianceCacheCoverage(float3 TranslatedRayOrigin,float3 RayDirection,float ClipmapDitherRandom)
```

AST · строки 179–194

```
181 Объявляет — FRadianceCacheCoverage Coverage = InitRadianceCacheCoverage();
183 Записывает в Coverage.ClipmapIndex значение GetRadianceProbeClipmap(TranslatedRayOrigin, ClipmapDitherRandom)
185 Если (Coverage.ClipmapIndex < NumRadianceProbeClipmaps)
187   Записывает в Coverage.bValid значение true
189   Объявляет — float CellOcclusionDistance = GetRadianceProbeClipmapCellSize(Coverage.ClipmapIndex) * sqrt(3.0f);
190   Записывает в Coverage.MinTraceDistanceBeforeInterpolation значение GetRadianceProbeTMin(Coverage.ClipmapIndex) + CellOcclusionDistance
193 Возвращает Coverage
```

<a id="sym-923272"></a>

## InitProbeDepth

Shaders/Private/Lumen/LumenRadianceCacheInterpolation.ush, строка 204 · function

```
FProbeDepth InitProbeDepth(float HitDistance,bool bHit,bool bFrontface,bool bTwoSided)
```

AST · строки 204–212

```
206 Объявляет — FProbeDepth ProbeDepth;
207 Записывает в ProbeDepth.HitDistance значение HitDistance
208 Записывает в ProbeDepth.bHit значение bHit
209 Записывает в ProbeDepth.bFrontface значение bFrontface
210 Записывает в ProbeDepth.bTwoSided значение bTwoSided
211 Возвращает ProbeDepth
```

<a id="sym-923273"></a>

## EncodeProbeDepth

Shaders/Private/Lumen/LumenRadianceCacheInterpolation.ush, строка 215 · function

```
uint EncodeProbeDepth(FProbeDepth ProbeDepth)
```

AST · строки 215–225

```
217 Объявляет — float HitDistance = clamp(ProbeDepth.HitDistance, 0.0f, 65503.0f);
218 Объявляет — uint Encoded = f32tof16(HitDistance) & 0x7FFE;
220 Обновляет Encoded операцией |= с ProbeDepth.bFrontface ? 0x8000 : 0
222 Обновляет Encoded операцией |= с ProbeDepth.bTwoSided ? 0x1 : 0
223 Записывает в Encoded значение ProbeDepth.bHit ? Encoded : 0xFFFF
224 Возвращает Encoded
```

<a id="sym-923274"></a>

## DecodeProbeDepth

Shaders/Private/Lumen/LumenRadianceCacheInterpolation.ush, строка 227 · function

```
FProbeDepth DecodeProbeDepth(uint Encoded)
```

AST · строки 227–235

```
229 Объявляет — FProbeDepth ProbeDepth;
230 Записывает в ProbeDepth.bHit значение Encoded != 0xFFFF
231 Записывает в ProbeDepth.bFrontface значение (Encoded & 0x8000) != 0
232 Записывает в ProbeDepth.bTwoSided значение (Encoded & 0x1) != 0
233 Записывает в ProbeDepth.HitDistance значение ProbeDepth.bHit ? f16tof32(Encoded & 0x7FFE) : 65503.0f
234 Возвращает ProbeDepth
```

<a id="sym-923275"></a>

## SampleRadianceCacheProbe

Shaders/Private/Lumen/LumenRadianceCacheInterpolation.ush, строка 245 · function

```
FRadianceCacheSample SampleRadianceCacheProbe(uint ProbeIndex,float3 WorldSpaceDirection,float MipLevel)
```

AST · строки 245–293

```
247 Объявляет — FRadianceCacheSample Sample;
248 Записывает в Sample.Radiance значение 0.0f
249 Записывает в Sample.SkyVisibility значение 0.0f
250 Записывает в Sample.TraceHitDistance значение 0.0f
252 Объявляет — float2 ProbeUV = InverseEquiAreaSphericalMapping(WorldSpaceDirection);
254 Операция — #define VISUALIZE_PROBE_DEPTH 0
255 Ветка препроцессора — #if VISUALIZE_PROBE_DEPTH
257   Объявляет — uint2 ProbeAtlasCoord = RadianceProbeResolution * uint2(ProbeIndex & ProbeAtlasResolutionModuloMask, ProbeIndex >> ProbeAtlasResolutionDivideShift);
258   Объявляет — float2 ProbeTexelCoord = ProbeUV * RadianceProbeResolution;
259   Записывает в Sample.Radiance значение DecodeProbeDepth(RadianceCacheDepthAtlas[ProbeAtlasCoord + ProbeTexelCoord].x).HitDistance / 10000.0f
261   Ветка препроцессора — #else
263     Объявляет — uint2 ProbeAtlasCoord = FinalProbeResolution * uint2(ProbeIndex & ProbeAtlasResolutionModuloMask, ProbeIndex >> ProbeAtlasResolutionDivideShift);
264     Объявляет — float2 ProbeTexelCoord = ProbeUV * RadianceProbeResolution + (1u << FinalRadianceAtlasMaxMip);
265     Объявляет — float2 ProbeAtlasUV = (ProbeAtlasCoord + ProbeTexelCoord) * InvProbeFinalRadianceAtlasResolution;
267     Записывает в Sample.Radiance значение 0.0f
270     Если (ProbeIndex != INVALID_PROBE_INDEX)
272       Записывает в Sample.Radiance значение RadianceCacheFinalRadianceAtlas.SampleLevel(GlobalTrilinearClampedSampler, ProbeAtlasUV, MipLevel) * RadianceCacheOneOverCachedLightingPreExposure
275     Ветка препроцессора — #if RADIANCE_CACHE_SKY_VISIBILITY
276       Если (ProbeIndex != INVALID_PROBE_INDEX)
278         Записывает в Sample.SkyVisibility значение RadianceCacheFinalSkyVisibilityAtlas.SampleLevel(GlobalBilinearClampedSampler, ProbeAtlasUV, MipLevel)
285 Объявляет — uint2 ProbeAtlasCoord = RadianceProbeResolution * uint2(ProbeIndex & ProbeAtlasResolutionModuloMask, ProbeIndex >> ProbeAtlasResolutionDivideShift);
286 Объявляет — float2 ProbeTexelCoord = ProbeUV * RadianceProbeResolution;
287 Объявляет — FProbeDepth ProbeDepth = DecodeProbeDepth(RadianceCacheDepthAtlas[ProbeAtlasCoord + ProbeTexelCoord].x);
288 Записывает в Sample.TraceHitDistance значение ProbeDepth.HitDistance
289 Записывает в Sample.bBackface значение !ProbeDepth.bFrontface && !ProbeDepth.bTwoSided
292 Возвращает Sample
```

<a id="sym-923276"></a>

## EncodeProbeIndirection

Shaders/Private/Lumen/LumenRadianceCacheInterpolation.ush, строка 302 · function

```
uint EncodeProbeIndirection(FProbeIndirectionDesc ProbeIndirectionDesc)
```

AST · строки 302–309

```
304 Если (!ProbeIndirectionDesc.bValid)
306   Возвращает INVALID_PROBE_INDEX
308 Возвращает (ProbeIndirectionDesc.ProbeIndex & 0xFFFF) | (ProbeIndirectionDesc.NumAdaptiveProbes << 16)
```

<a id="sym-923277"></a>

## DecodeProbeIndirection

Shaders/Private/Lumen/LumenRadianceCacheInterpolation.ush, строка 311 · function

```
FProbeIndirectionDesc DecodeProbeIndirection(uint Encoded)
```

AST · строки 311–318

```
313 Объявляет — FProbeIndirectionDesc Desc;
314 Записывает в Desc.bValid значение Encoded != INVALID_PROBE_INDEX
315 Записывает в Desc.ProbeIndex значение Desc.bValid ? (Encoded & 0xFFFF) : INVALID_PROBE_INDEX
316 Записывает в Desc.NumAdaptiveProbes значение (Encoded >> 16) & 0x7
317 Возвращает Desc
```

<a id="sym-923278"></a>

## GetProbeIndexFromIndirectionTexture

Shaders/Private/Lumen/LumenRadianceCacheInterpolation.ush, строка 320 · function

```
uint GetProbeIndexFromIndirectionTexture(uint3 ProbeCoord,uint ClipmapIndex)
```

AST · строки 320–324

```
322 Объявляет — uint3 ProbeIndirectionTextureCoord = uint3(ProbeCoord.x + ClipmapIndex * RadianceProbeClipmapResolution, ProbeCoord.yz);
323 Возвращает DecodeProbeIndirection(RadianceProbeIndirectionTexture.Load(uint4(ProbeIndirectionTextureCoord, 0))).ProbeIndex
```

<a id="sym-923279"></a>

## GetProbeIndirection

Shaders/Private/Lumen/LumenRadianceCacheInterpolation.ush, строка 326 · function

```
FProbeIndirectionDesc GetProbeIndirection(uint3 ProbeCoord,uint ClipmapIndex)
```

AST · строки 326–330

```
328 Объявляет — uint3 ProbeIndirectionTextureCoord = uint3(ProbeCoord.x + ClipmapIndex * RadianceProbeClipmapResolution, ProbeCoord.yz);
329 Возвращает DecodeProbeIndirection(RadianceProbeIndirectionTexture.Load(uint4(ProbeIndirectionTextureCoord, 0)))
```

<a id="sym-923280"></a>

## SampleRadianceCacheProbeWithParallaxCorrection

Shaders/Private/Lumen/LumenRadianceCacheInterpolation.ush, строка 332 · function

```
FRadianceCacheSample SampleRadianceCacheProbeWithParallaxCorrection(uint3 ProbeCoord,uint ProbeClipmapIndex,float3 TranslatedWorldSpacePosition,float3 WorldSpaceDirection,float MipLevel)
```

AST · строки 332–404

```
334 Объявляет — float ProbeTMin = GetRadianceProbeTMin(ProbeClipmapIndex);
335 Записывает в ProbeTMin значение ProbeTMin == 0.0f ? 1000.0f : ProbeTMin
337 Объявляет — uint ProbeIndex = GetProbeIndexFromIndirectionTexture(ProbeCoord, ProbeClipmapIndex);
338 Объявляет — float3 ProbeTranslatedWorldPosition = GetProbeTranslatedWorldPosition(ProbeCoord, ProbeClipmapIndex, ProbeIndex);
340 Объявляет — float3 ReprojectedDirection = WorldSpaceDirection;
341 Объявляет — float CorrectionFactor = 1.0f;
343 Операция — #define SIMPLE_SPHERE_PARALLAX 1
344 Операция — #define TRACE_THROUGH_PROBE_DEPTHS_REFERENCE 0
346 Ветка препроцессора — #if SIMPLE_SPHERE_PARALLAX
348   Объявляет — float ReprojectionRadius = ReprojectionRadiusScale * ProbeTMin;
349   Объявляет — float T = RayIntersectSphere(TranslatedWorldSpacePosition, WorldSpaceDirection, float4(ProbeTranslatedWorldPosition, ReprojectionRadius)).y;
350   Объявляет — float3 TranslatedIntersectionPosition = TranslatedWorldSpacePosition + WorldSpaceDirection * T;
351   Записывает в ReprojectedDirection значение TranslatedIntersectionPosition - ProbeTranslatedWorldPosition
354   Записывает в CorrectionFactor значение T * T / (ReprojectionRadius * dot(ReprojectedDirection, WorldSpaceDirection))
358   Ветка препроцессора — #if RADIANCE_CACHE_DEPTH_TEST_SPHERE_PARALLAX && 0
360     Объявляет — float2 ProbeUV = InverseEquiAreaSphericalMapping(ReprojectedDirection);
361     Объявляет — uint2 ProbeAtlasCoord = RadianceProbeResolution * uint2(ProbeIndex & ProbeAtlasResolutionModuloMask, ProbeIndex >> ProbeAtlasResolutionDivideShift);
362     Объявляет — float2 ProbeAtlasUV = (ProbeAtlasCoord + ProbeUV * RadianceProbeResolution) * InvProbeDepthAtlasResolution;
363     Объявляет — float2 ProbeGatherAtlasUV = (floor(ProbeAtlasUV / InvProbeDepthAtlasResolution - .5f) + 1.0f) * InvProbeDepthAtlasResolution;
364     Объявляет — float4 HitDistanceFromProbeGather = DecodeProbeDepth(RadianceCacheDepthAtlas.GatherRed(GlobalPointClampedSampler, ProbeGatherAtlasUV).wzxy);
365     Объявляет — float HitDistanceFromProbe = min(min(HitDistanceFromProbeGather.x, HitDistanceFromProbeGather.y), min(HitDistanceFromProbeGather.z, HitDistanceFromProbeGather.w));
367     Если (HitDistanceFromProbe > ReprojectionRadius * 2.0f)
369       Записывает в ReprojectedDirection значение WorldSpaceDirection
374   Ветка препроцессора — #elif TRACE_THROUGH_PROBE_DEPTHS_REFERENCE
376     Объявляет — float3 ProbeTraceStart = TranslatedWorldSpacePosition + WorldSpaceDirection * RayIntersectSphere(TranslatedWorldSpacePosition, WorldSpaceDirection, float4(ProbeTranslatedWorldPosition, ProbeTMin)).y;
377     Объявляет — float3 ProbeTraceEnd = ProbeTranslatedWorldPosition + WorldSpaceDirection * 10000.0f;
378     Объявляет — float3 ProbeTraceDirection = ProbeTraceEnd - ProbeTraceStart;
379     Объявляет — uint2 ProbeAtlasCoord = RadianceProbeResolution * uint2(ProbeIndex & ProbeAtlasResolutionModuloMask, ProbeIndex >> ProbeAtlasResolutionDivideShift);
381     Объявляет — float NumSamples = 100.0f;
383     Цикл — for (float StepIndex = 0; StepIndex < NumSamples; StepIndex++)
385       Объявляет — float3 StepPosition = ProbeTraceStart + StepIndex / (NumSamples - 1) * ProbeTraceDirection;
386       Объявляет — float3 ProbeToStepPosition = StepPosition - ProbeWorldPosition;
387       Объявляет — float2 ProbeUV = InverseEquiAreaSphericalMapping(ProbeToStepPosition);
388       Объявляет — float2 ProbeAtlasUV = (ProbeAtlasCoord + ProbeUV * RadianceProbeResolution) * InvProbeDepthAtlasResolution;
389       Объявляет — float StepHitDistanceFromProbe = DecodeProbeDepth(RadianceCacheDepthAtlas.SampleLevel(GlobalPointClampedSampler, ProbeAtlasUV, MipLevel).x);
390       Объявляет — float StepRayDistanceFromProbeSq = dot(ProbeToStepPosition, ProbeToStepPosition);
392       Если (StepHitDistanceFromProbe * StepHitDistanceFromProbe < StepRayDistanceFromProbeSq)
394         Записывает в ReprojectedDirection значение ProbeToStepPosition
395         Выходит из ближайшего цикла или switch — break;
401 Объявляет — FRadianceCacheSample RadianceCacheSample = SampleRadianceCacheProbe(ProbeIndex, ReprojectedDirection, MipLevel);
402 Обновляет RadianceCacheSample.Radiance операцией *= с CorrectionFactor
403 Возвращает RadianceCacheSample
```

<a id="sym-923281"></a>

## LerpRadianceCacheSample

Shaders/Private/Lumen/LumenRadianceCacheInterpolation.ush, строка 406 · function

```
FRadianceCacheSample LerpRadianceCacheSample(FRadianceCacheSample SampleA,FRadianceCacheSample SampleB,float Alpha)
```

AST · строки 406–413

```
408 Объявляет — FRadianceCacheSample Sample;
409 Записывает в Sample.Radiance значение lerp(SampleA.Radiance, SampleB.Radiance, Alpha)
410 Записывает в Sample.SkyVisibility значение lerp(SampleA.SkyVisibility, SampleB.SkyVisibility, Alpha)
411 Записывает в Sample.TraceHitDistance значение lerp(SampleA.TraceHitDistance, SampleB.TraceHitDistance, Alpha)
412 Возвращает Sample
```

<a id="sym-923282"></a>

## RadianceCacheResolveSky

Shaders/Private/Lumen/LumenRadianceCacheInterpolation.ush, строка 415 · function

```
FRadianceCacheSample RadianceCacheResolveSky(FRadianceCacheSample Sample,float3 WorldSpaceDirection)
```

AST · строки 415–427

```
417 Ветка препроцессора — #if RADIANCE_CACHE_SKY_VISIBILITY
418   Если (Sample.SkyVisibility > 0.0f && ReflectionStruct.SkyLightParameters.y > 0)
420     Объявляет — float SkyAverageBrightness = 1.0f;
421     Объявляет — float3 SkyRadiance = GetSkyLightReflection(WorldSpaceDirection, /*Roughness*/ 0.0f, SkyAverageBrightness);
423     Записывает в Sample.Radiance значение lerp(Sample.Radiance, SkyRadiance, Sample.SkyVisibility)
426 Возвращает Sample
```

<a id="sym-923283"></a>

## SampleRadianceCacheInterpolated

Shaders/Private/Lumen/LumenRadianceCacheInterpolation.ush, строка 429 · function

```
FRadianceCacheSample SampleRadianceCacheInterpolated(FRadianceCacheCoverage Coverage,float3 TranslatedWorldSpacePosition,float3 WorldSpaceDirection,float ConeHalfAngle,float RandomScalarForStochasticInterpolation)
```

AST · строки 429–497

```
432 Операция — #define DEBUG_VISUALIZE_INVALID_COVERAGE 0
433 Ветка препроцессора — #if DEBUG_VISUALIZE_INVALID_COVERAGE
434   Если (!Coverage.bValid)
436     Возвращает View.StateFrameIndexMod8 == 0 ? float3(10, 0, 0) : float3(0, 0, 0)
440 Объявляет — float3 ProbeCoordFloat = GetRadianceProbeCoordFloat(TranslatedWorldSpacePosition, Coverage.ClipmapIndex);
443 Объявляет — float NumTexels = sqrt(1.0f - cos(ConeHalfAngle)) * RadianceProbeResolution;
444 Объявляет — float MipLevel = clamp(log2(NumTexels), 0, (float)FinalRadianceAtlasMaxMip);
446 Объявляет — float3 CornerProbeCoordFloat = ProbeCoordFloat - 0.5f;
447 Объявляет — int3 CornerProbeCoord = floor(CornerProbeCoordFloat);
448 Объявляет — float3 LerpAlphas = frac(CornerProbeCoordFloat);
450 Ветка препроцессора — #if RADIANCE_CACHE_STOCHASTIC_INTERPOLATION
452   Объявляет — float4 InterpolationWeights0;
453   Записывает в InterpolationWeights0.x значение (1.0f - LerpAlphas.x) * (1.0f - LerpAlphas.y) * (1.0f - LerpAlphas.z)
454   Записывает в InterpolationWeights0.y значение LerpAlphas.x * (1.0f - LerpAlphas.y) * (1.0f - LerpAlphas.z)
455   Записывает в InterpolationWeights0.z значение (1.0f - LerpAlphas.x) * LerpAlphas.y * (1.0f - LerpAlphas.z)
456   Записывает в InterpolationWeights0.w значение LerpAlphas.x * LerpAlphas.y * (1.0f - LerpAlphas.z)
458   Объявляет — float4 InterpolationWeights1 = 1.0f;
459   Записывает в InterpolationWeights1.x значение (1.0f - LerpAlphas.x) * (1.0f - LerpAlphas.y) * LerpAlphas.z
460   Записывает в InterpolationWeights1.y значение LerpAlphas.x * (1.0f - LerpAlphas.y) * LerpAlphas.z
461   Записывает в InterpolationWeights1.z значение (1.0f - LerpAlphas.x) * LerpAlphas.y * LerpAlphas.z
462   Записывает в InterpolationWeights1.w значение LerpAlphas.x * LerpAlphas.y * LerpAlphas.z
471   Объявляет — uint3 StochasticOffset = GetStochasticTrilinearOffset(RandomScalarForStochasticInterpolation, InterpolationWeights0, InterpolationWeights1);
472   Объявляет — FRadianceCacheSample InterpolatedSample = SampleRadianceCacheProbeWithParallaxCorrection(CornerProbeCoord + StochasticOffset, Coverage.ClipmapIndex, TranslatedWorldSpacePosition, WorldSpaceDirection, MipLevel);
474   Ветка препроцессора — #else
475     Объявляет — FRadianceCacheSample Sample000 = SampleRadianceCacheProbeWithParallaxCorrection(CornerProbeCoord + int3(0, 0, 0), Coverage.ClipmapIndex, TranslatedWorldSpacePosition, WorldSpaceDirection, MipLevel);
476     Объявляет — FRadianceCacheSample Sample001 = SampleRadianceCacheProbeWithParallaxCorrection(CornerProbeCoord + int3(0, 0, 1), Coverage.ClipmapIndex, TranslatedWorldSpacePosition, WorldSpaceDirection, MipLevel);
477     Объявляет — FRadianceCacheSample Sample010 = SampleRadianceCacheProbeWithParallaxCorrection(CornerProbeCoord + int3(0, 1, 0), Coverage.ClipmapIndex, TranslatedWorldSpacePosition, WorldSpaceDirection, MipLevel);
478     Объявляет — FRadianceCacheSample Sample011 = SampleRadianceCacheProbeWithParallaxCorrection(CornerProbeCoord + int3(0, 1, 1), Coverage.ClipmapIndex, TranslatedWorldSpacePosition, WorldSpaceDirection, MipLevel);
479     Объявляет — FRadianceCacheSample Sample100 = SampleRadianceCacheProbeWithParallaxCorrection(CornerProbeCoord + int3(1, 0, 0), Coverage.ClipmapIndex, TranslatedWorldSpacePosition, WorldSpaceDirection, MipLevel);
480     Объявляет — FRadianceCacheSample Sample101 = SampleRadianceCacheProbeWithParallaxCorrection(CornerProbeCoord + int3(1, 0, 1), Coverage.ClipmapIndex, TranslatedWorldSpacePosition, WorldSpaceDirection, MipLevel);
481     Объявляет — FRadianceCacheSample Sample110 = SampleRadianceCacheProbeWithParallaxCorrection(CornerProbeCoord + int3(1, 1, 0), Coverage.ClipmapIndex, TranslatedWorldSpacePosition, WorldSpaceDirection, MipLevel);
482     Объявляет — FRadianceCacheSample Sample111 = SampleRadianceCacheProbeWithParallaxCorrection(CornerProbeCoord + int3(1, 1, 1), Coverage.ClipmapIndex, TranslatedWorldSpacePosition, WorldSpaceDirection, MipLevel);
484     Объявляет — FRadianceCacheSample ZLerp00 = LerpRadianceCacheSample(Sample000, Sample001, LerpAlphas.z);
485     Объявляет — FRadianceCacheSample ZLerp01 = LerpRadianceCacheSample(Sample010, Sample011, LerpAlphas.z);
486     Объявляет — FRadianceCacheSample ZLerp10 = LerpRadianceCacheSample(Sample100, Sample101, LerpAlphas.z);
487     Объявляет — FRadianceCacheSample ZLerp11 = LerpRadianceCacheSample(Sample110, Sample111, LerpAlphas.z);
489     Объявляет — FRadianceCacheSample YLerp0 = LerpRadianceCacheSample(ZLerp00, ZLerp01, LerpAlphas.y);
490     Объявляет — FRadianceCacheSample YLerp1 = LerpRadianceCacheSample(ZLerp10, ZLerp11, LerpAlphas.y);
492     Объявляет — FRadianceCacheSample InterpolatedSample = LerpRadianceCacheSample(YLerp0, YLerp1, LerpAlphas.x);
495 Записывает в InterpolatedSample значение RadianceCacheResolveSky(InterpolatedSample, WorldSpaceDirection)
496 Возвращает InterpolatedSample
```

<a id="sym-923284"></a>

## SampleRadianceCacheAndApply

Shaders/Private/Lumen/LumenRadianceCacheInterpolation.ush, строка 499 · function

```
void SampleRadianceCacheAndApply(FRadianceCacheCoverage Coverage,float3 TranslatedWorldSpacePosition,float3 WorldSpaceDirection,float ConeHalfAngle,float RandomScalarForStochasticInterpolation,inout float3 Lighting,inout float Transparency,inout float TraceHitDistance)
```

AST · строки 499–513

```
501 Если (Transparency > 0.0f)
503   Объявляет — FRadianceCacheSample RadianceCacheSample = SampleRadianceCacheInterpolated(Coverage, TranslatedWorldSpacePosition, WorldSpaceDirection, ConeHalfAngle, RandomScalarForStochasticInterpolation);
505   Если (ShowBlackRadianceCacheLighting == 0)
507     Обновляет Lighting операцией += с RadianceCacheSample.Radiance * Transparency
510   Записывает в TraceHitDistance значение RadianceCacheSample.TraceHitDistance
511   Записывает в Transparency значение 0.0f
```

<a id="sym-923285"></a>

## SampleRadianceCacheAndApply

Shaders/Private/Lumen/LumenRadianceCacheInterpolation.ush, строка 515 · function

```
void SampleRadianceCacheAndApply(FRadianceCacheCoverage Coverage,float3 TranslatedWorldSpacePosition,float3 WorldSpaceDirection,float ConeHalfAngle,float RandomScalarForStochasticInterpolation,inout float3 Lighting,inout float Transparency)
```

AST · строки 515–519

```
517 Объявляет — float UnusedTraceHitDistance = 0;
518 Вызывает SampleRadianceCacheAndApply(Coverage, TranslatedWorldSpacePosition, WorldSpaceDirection, ConeHalfAngle, RandomScalarForStochasticInterpolation, Lighting, Transparency, UnusedTraceHitDistance)
```

<a id="sym-923286"></a>

## IsValidRadianceCacheClipmapForMark

Shaders/Private/Lumen/LumenRadianceCacheMarkCommon.ush, строка 47 · function

```
bool IsValidRadianceCacheClipmapForMark(uint InClipmapIndex)
```

Результат определяет оператор < для левого операнда InClipmapIndex и правого операнда NumRadianceProbeClipmapsForMark.

AST · строки 47–50

```
49 Возвращает InClipmapIndex < NumRadianceProbeClipmapsForMark
```

<a id="sym-923287"></a>

## GetRadianceProbeCoordFloatForMark

Shaders/Private/Lumen/LumenRadianceCacheMarkCommon.ush, строка 52 · function

```
float3 GetRadianceProbeCoordFloatForMark(float3 ProbeTranslatedWorldPosition,uint ClipmapIndex)
```

AST · строки 52–58

```
54 Объявляет — const float3 CornerTranslatedWorldPosition = GetRadianceProbeClipmapCornerTWSForMark(ClipmapIndex);
55 Объявляет — const float3 CornerToProbe = ProbeTranslatedWorldPosition - CornerTranslatedWorldPosition;
56 Объявляет — const float CellSize = GetRadianceProbeClipmapCellSizeForMark(ClipmapIndex);
57 Возвращает CornerToProbe / CellSize
```

<a id="sym-923288"></a>

## GetRadianceProbeCoord

Shaders/Private/Lumen/LumenRadianceCacheMarkCommon.ush, строка 60 · function

```
FRadianceProbeCoord GetRadianceProbeCoord(float3 ProbeTranslatedWorldPosition,float ClipmapDitherRandom)
```

AST · строки 60–89

```
62 Объявляет — FRadianceProbeCoord Out = (FRadianceProbeCoord)0;
63 Записывает в Out.ClipmapIndex значение NumRadianceProbeClipmapsForMark
65 Объявляет — uint ClipmapIndex = 0;
66 Цикл — for (; ClipmapIndex < NumRadianceProbeClipmapsForMark; ++ClipmapIndex)
68   Объявляет — float3 ProbeCoordFloat = GetRadianceProbeCoordFloatForMark(ProbeTranslatedWorldPosition, ClipmapIndex);
69   Объявляет — float3 BottomEdgeFades = saturate((ProbeCoordFloat - .5f) * InvClipmapFadeSizeForMark);
70   Объявляет — float3 TopEdgeFades = saturate(((float3)RadianceProbeClipmapResolutionForMark - .5f - ProbeCoordFloat) * InvClipmapFadeSizeForMark);
71   Объявляет — float EdgeFade = min(min3(BottomEdgeFades.x, BottomEdgeFades.y, BottomEdgeFades.z), min3(TopEdgeFades.x, TopEdgeFades.y, TopEdgeFades.z));
73   Объявляет — int3 ProbeMinCoord;
74   Объявляет — int3 ProbeMaxCoord;
76   Записывает в ProbeMinCoord значение floor(ProbeCoordFloat - 0.5f)
77   Записывает в ProbeMaxCoord значение ProbeMinCoord + 1
79   Если (EdgeFade > ClipmapDitherRandom)
81     Записывает в Out.ProbeMinCoord значение ProbeMinCoord
82     Записывает в Out.ProbeMaxCoord значение ProbeMaxCoord
83     Записывает в Out.ClipmapIndex значение ClipmapIndex
84     Возвращает Out
88 Возвращает Out
```

<a id="sym-923289"></a>

## GetRadianceProbeClipmapForMark

Shaders/Private/Lumen/LumenRadianceCacheMarkCommon.ush, строка 91 · function

```
uint GetRadianceProbeClipmapForMark(float3 ProbeTranslatedWorldPosition,float ClipmapDitherRandom)
```

AST · строки 91–95

```
93 Объявляет — FRadianceProbeCoord Cell = GetRadianceProbeCoord(ProbeTranslatedWorldPosition, ClipmapDitherRandom);
94 Возвращает Cell.ClipmapIndex
```

<a id="sym-923290"></a>

## GetRadianceProbeClipmapForMark

Shaders/Private/Lumen/LumenRadianceCacheMarkCommon.ush, строка 97 · function

```
uint GetRadianceProbeClipmapForMark(float3 ProbeTranslatedWorldPosition)
```

Возвращает результат GetRadianceProbeClipmapForMark с аргументами ProbeTranslatedWorldPosition, .01f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает GetRadianceProbeClipmapForMark(ProbeTranslatedWorldPosition, .01f)
```

<a id="sym-923291"></a>

## MarkProbeIndirectionTextureCoord

Shaders/Private/Lumen/LumenRadianceCacheMarkCommon.ush, строка 102 · function

```
void MarkProbeIndirectionTextureCoord(int3 ProbeCoord,uint ClipmapIndex)
```

AST · строки 102–109

```
104 Если (all(ProbeCoord >= 0) && all(ProbeCoord < (int3)RadianceProbeClipmapResolutionForMark) && ClipmapIndex < NumRadianceProbeClipmapsForMark)
106   Объявляет — int3 IndirectionTextureCoord = ProbeCoord + int3(ClipmapIndex * RadianceProbeClipmapResolutionForMark, 0, 0);
107   Записывает в RWRadianceProbeIndirectionTexture[IndirectionTextureCoord] значение USED_PROBE_INDEX
```

<a id="sym-923292"></a>

## MarkPositionUsedInIndirectionTexture

Shaders/Private/Lumen/LumenRadianceCacheMarkCommon.ush, строка 111 · function

```
void MarkPositionUsedInIndirectionTexture(float3 ProbeTranslatedWorldPosition,uint ClipmapIndex)
```

AST · строки 111–124

```
113 Объявляет — float3 ProbeCoordFloat = GetRadianceProbeCoordFloatForMark(ProbeTranslatedWorldPosition, ClipmapIndex);
114 Объявляет — int3 BottomCornerProbeCoord = floor(ProbeCoordFloat - 0.5f);
116 Вызывает MarkProbeIndirectionTextureCoord(BottomCornerProbeCoord + int3(0, 0, 0), ClipmapIndex)
117 Вызывает MarkProbeIndirectionTextureCoord(BottomCornerProbeCoord + int3(0, 0, 1), ClipmapIndex)
118 Вызывает MarkProbeIndirectionTextureCoord(BottomCornerProbeCoord + int3(0, 1, 0), ClipmapIndex)
119 Вызывает MarkProbeIndirectionTextureCoord(BottomCornerProbeCoord + int3(0, 1, 1), ClipmapIndex)
120 Вызывает MarkProbeIndirectionTextureCoord(BottomCornerProbeCoord + int3(1, 0, 0), ClipmapIndex)
121 Вызывает MarkProbeIndirectionTextureCoord(BottomCornerProbeCoord + int3(1, 0, 1), ClipmapIndex)
122 Вызывает MarkProbeIndirectionTextureCoord(BottomCornerProbeCoord + int3(1, 1, 0), ClipmapIndex)
123 Вызывает MarkProbeIndirectionTextureCoord(BottomCornerProbeCoord + int3(1, 1, 1), ClipmapIndex)
```

<a id="sym-923293"></a>

## PackProbeTraceData

Shaders/Private/Lumen/LumenRadianceCacheTracingCommon.ush, строка 16 · function

```
float4 PackProbeTraceData(float3 ProbeTranslatedWorldPosition,uint ClipmapIndex,uint ProbeIndex,bool bForceDownsample)
```

AST · строки 16–26

```
18 Объявляет — float4 Packed;
19 Записывает в Packed.xyz значение ProbeTranslatedWorldPosition
21 Объявляет — uint PackedW = (ClipmapIndex << 24u) | ProbeIndex;
22 Обновляет PackedW операцией |= с bForceDownsample ? (1u << 31u) : 0
23 Записывает в Packed.w значение asfloat(PackedW)
25 Возвращает Packed
```

<a id="sym-923294"></a>

## GetProbeTraceDataNoOffset

Shaders/Private/Lumen/LumenRadianceCacheTracingCommon.ush, строка 28 · function

```
FProbeTraceData GetProbeTraceDataNoOffset(float4 InProbeTraceData)
```

AST · строки 28–38

```
30 Объявляет — FProbeTraceData ProbeTraceData;
31 Записывает в ProbeTraceData.ProbeTranslatedWorldCenter значение InProbeTraceData.xyz
32 Объявляет — uint PackedW = asuint(InProbeTraceData.w);
33 Записывает в ProbeTraceData.ClipmapIndex значение (PackedW >> 24u) & 0x7F
34 Записывает в ProbeTraceData.ProbeIndex значение PackedW & 0xFFFFFF
35 Записывает в ProbeTraceData.bForceDownsample значение (PackedW >> 31u) & 0x1 ? true : false
37 Возвращает ProbeTraceData
```

<a id="sym-923295"></a>

## GetProbeIndexFromProbeTraceData

Shaders/Private/Lumen/LumenRadianceCacheTracingCommon.ush, строка 40 · function

```
uint GetProbeIndexFromProbeTraceData(float4 InProbeTraceData)
```

AST · строки 40–43

```
42 Возвращает GetProbeTraceDataNoOffset(InProbeTraceData).ProbeIndex
```

<a id="sym-923296"></a>

## PackTraceTileInfo

Shaders/Private/Lumen/LumenRadianceCacheTracingCommon.ush, строка 45 · function

```
uint2 PackTraceTileInfo(uint2 TraceTileCoord,uint Level,uint ProbeTraceIndex)
```

AST · строки 45–48

```
47 Возвращает uint2((TraceTileCoord.x & 0xFF) | ((TraceTileCoord.y & 0xFF) << 8) | ((Level & 0xFF) << 16), ProbeTraceIndex)
```

<a id="sym-923297"></a>

## UnpackTraceTileInfo

Shaders/Private/Lumen/LumenRadianceCacheTracingCommon.ush, строка 50 · function

```
uint2 UnpackTraceTileInfo(uint2 TraceTileInfo)
```

AST · строки 50–56

```
52 Объявляет — uint2 TraceTileCoord;
53 Записывает в TraceTileCoord.x значение TraceTileInfo.x & 0xFF
54 Записывает в TraceTileCoord.y значение (TraceTileInfo.x >> 8) & 0xFF
55 Возвращает TraceTileCoord
```

<a id="sym-923298"></a>

## UnpackTraceTileInfo

Shaders/Private/Lumen/LumenRadianceCacheTracingCommon.ush, строка 58 · function

```
void UnpackTraceTileInfo(uint2 TraceTileInfo,out uint2 TraceTileCoord,out uint Level,out uint ProbeTraceIndex)
```

AST · строки 58–63

```
60 Записывает в TraceTileCoord значение UnpackTraceTileInfo(TraceTileInfo)
61 Записывает в Level значение (TraceTileInfo.x >> 16) & 0xFF
62 Записывает в ProbeTraceIndex значение TraceTileInfo.y
```

<a id="sym-923299"></a>

## GetLastFrameProbeTranslatedWorldPosition

Shaders/Private/Lumen/LumenRadianceCacheUpdate.usf, строка 59 · function

```
float3 GetLastFrameProbeTranslatedWorldPosition(uint3 LastFrameProbeCoord,uint ClipmapIndex)
```

AST · строки 59–67

```
61 Объявляет — float3 CornerTranslatedWorldSpace = LastFrameClipmapCornerTWSAndCellSize[ClipmapIndex].xyz;
62 Объявляет — float CellSize = LastFrameClipmapCornerTWSAndCellSize[ClipmapIndex].w;
64 Объявляет — const float3 CornerToProbe = (LastFrameProbeCoord + 0.5) * CellSize;
65 Объявляет — float3 PreViewTranslationOffset = DFFastLocalSubtractDemote(PrimaryView.PreViewTranslation, PrimaryView.PrevPreViewTranslation);
66 Возвращает CornerTranslatedWorldSpace + CornerToProbe + PreViewTranslationOffset
```

<a id="sym-923300"></a>

## FreeProbeIndex

Shaders/Private/Lumen/LumenRadianceCacheUpdate.usf, строка 69 · function

```
void FreeProbeIndex(uint ProbeIndex)
```

AST · строки 69–74

```
71 Объявляет — int FreeIndex;
72 Вызывает InterlockedAdd(RWProbeFreeListAllocator[0], 1, FreeIndex)
73 Записывает в RWProbeFreeList[FreeIndex] значение ProbeIndex
```

<a id="sym-923301"></a>

## FreeProbeIndex

Shaders/Private/Lumen/LumenRadianceCacheUpdate.usf, строка 132 · prototype

```
FreeProbeIndex(AdaptiveProbeIndex)
```

Вхождение вызова · строки 132–132

```
132 В теле другой функции вызывается FreeProbeIndex(AdaptiveProbeIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923302"></a>

## FreeProbeIndex

Shaders/Private/Lumen/LumenRadianceCacheUpdate.usf, строка 159 · prototype

```
FreeProbeIndex(RWProbeAdaptiveIndices[LastFrameProbe.ProbeIndex * MAX_ADAPTIVE_PROBES+i])
```

Вхождение вызова · строки 159–159

```
159 В теле другой функции вызывается FreeProbeIndex(RWProbeAdaptiveIndices[LastFrameProbe.ProbeIndex * MAX_ADAPTIVE_PROBES + i]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923303"></a>

## GetPriorityBucketIndex

Shaders/Private/Lumen/LumenRadianceCacheUpdate.usf, строка 221 · function

```
uint GetPriorityBucketIndex(uint LastTracedFrameIndex,uint LastUsedFrameIndex,uint ClipmapIndex)
```

AST · строки 221–241

```
223 Объявляет — uint BucketIndex = 0;
225 Если (LastTracedFrameIndex == PROBE_FRAME_INDEX_NEVER_TRACED)
228   Записывает в BucketIndex значение 0
230 Иначе
233   Объявляет — uint FramesBetweenTracedAndUsed = LastUsedFrameIndex > LastTracedFrameIndex ? LastUsedFrameIndex - LastTracedFrameIndex : 1;
234   Объявляет — float UpdateImportance = FramesBetweenTracedAndUsed / (ClipmapIndex + 1.0f);
237   Записывает в BucketIndex значение PRIORITY_HISTOGRAM_SIZE - 1 - clamp(log2(UpdateImportance), 0, PRIORITY_HISTOGRAM_SIZE - 2)
240 Возвращает BucketIndex
```

<a id="sym-923304"></a>

## AllocateProbeIndex

Shaders/Private/Lumen/LumenRadianceCacheUpdate.usf, строка 245 · function

```
uint AllocateProbeIndex()
```

AST · строки 245–266

```
247 Объявляет — uint ProbeIndex;
249 Ветка препроцессора — #if PERSISTENT_CACHE
250   Объявляет — int NumFree;
251   Вызывает InterlockedAdd(RWProbeFreeListAllocator[0], -1, NumFree)
253   Если (NumFree > 0)
255     Записывает в ProbeIndex значение ProbeFreeList[NumFree - 1]
257   Иначе
259     Вызывает InterlockedAdd(RWProbeAllocator[0], 1, ProbeIndex)
261   Ветка препроцессора — #else
262     Вызывает InterlockedAdd(RWProbeAllocator[0], 1, ProbeIndex)
265 Возвращает ProbeIndex
```

<a id="sym-923305"></a>

## UpdatePriorityHistogram

Shaders/Private/Lumen/LumenRadianceCacheUpdate.usf, строка 270 · function

```
void UpdatePriorityHistogram(uint LastTracedFrameIndex,uint LastUsedFrameIndex,uint ClipmapIndex,uint3 ProbeCoord)
```

AST · строки 270–283

```
273 Объявляет — const uint PriorityBucketIndex = GetPriorityBucketIndex(LastTracedFrameIndex, LastUsedFrameIndex, ClipmapIndex);
274 Объявляет — const float3 ProbeTranslatedWorldPosition = GetProbeTranslatedWorldPositionNoOffset(ProbeCoord, ClipmapIndex);
275 Объявляет — uint ProbeTraceCost = GetProbeTraceCost(ProbeTranslatedWorldPosition);
276 Вызывает InterlockedAdd(RWPriorityHistogram[PriorityBucketIndex], ProbeTraceCost)
278 Если (PriorityBucketIndex == 0)
281   Вызывает InterlockedAdd(RWMinNewProbeTraceCost[0], PROBE_TRACE_COST_DOWNSAMPLED)
```

<a id="sym-923306"></a>

## UpdatePriorityHistogram

Shaders/Private/Lumen/LumenRadianceCacheUpdate.usf, строка 323 · prototype

```
UpdatePriorityHistogram(LastTracedFrameIndex,LastUsedFrameIndex,ClipmapIndex,ProbeCoord)
```

Вхождение вызова · строки 323–323

```
323 В теле другой функции вызывается UpdatePriorityHistogram(LastTracedFrameIndex, LastUsedFrameIndex, ClipmapIndex, ProbeCoord). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923307"></a>

## UpdatePriorityHistogram

Shaders/Private/Lumen/LumenRadianceCacheUpdate.usf, строка 333 · prototype

```
UpdatePriorityHistogram(LastTracedFrameIndex,LastUsedFrameIndex,ClipmapIndex,ProbeCoord)
```

Вхождение вызова · строки 333–333

```
333 В теле другой функции вызывается UpdatePriorityHistogram(LastTracedFrameIndex, LastUsedFrameIndex, ClipmapIndex, ProbeCoord). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923308"></a>

## UpdatePriorityHistogram

Shaders/Private/Lumen/LumenRadianceCacheUpdate.usf, строка 343 · prototype

```
UpdatePriorityHistogram(AdaptiveLastTracedFrameIndex,AdaptiveLastUsedFrameIndex,ClipmapIndex,ProbeCoord)
```

Вхождение вызова · строки 343–343

```
343 В теле другой функции вызывается UpdatePriorityHistogram(AdaptiveLastTracedFrameIndex, AdaptiveLastUsedFrameIndex, ClipmapIndex, ProbeCoord). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923309"></a>

## UpdatePriorityHistogram

Shaders/Private/Lumen/LumenRadianceCacheUpdate.usf, строка 361 · prototype

```
UpdatePriorityHistogram(AdaptiveLastTracedFrameIndex,AdaptiveLastUsedFrameIndex,ClipmapIndex,ProbeCoord)
```

Вхождение вызова · строки 361–361

```
361 В теле другой функции вызывается UpdatePriorityHistogram(AdaptiveLastTracedFrameIndex, AdaptiveLastUsedFrameIndex, ClipmapIndex, ProbeCoord). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923310"></a>

## AllocateProbeTraces

Shaders/Private/Lumen/LumenRadianceCacheUpdate.usf, строка 437 · function

```
void AllocateProbeTraces(uint ProbeTraceCost,uint ProbeIndex,uint ClipmapIndex,uint3 ProbeCoord)
```

AST · строки 437–497

```
439 Если (ProbeIndex < MaxNumProbes)
441   Объявляет — const uint MaxUpdateBucketIndex = MaxUpdateBucket[0];
442   Объявляет — const uint LocalMaxTracesFromMaxUpdateBucket = MaxTracesFromMaxUpdateBucket[0];
443   Объявляет — const uint LastTracedFrameIndex = RWProbeLastTracedFrame[ProbeIndex];
444   Объявляет — const uint LastUsedFrameIndex = ProbeLastUsedFrame[ProbeIndex];
447   Объявляет — const uint PriorityBucketIndex = GetPriorityBucketIndex(LastTracedFrameIndex, LastUsedFrameIndex, ClipmapIndex);
449   Объявляет — bool bTraceProbe = PriorityBucketIndex <= MaxUpdateBucketIndex;
450   Объявляет — bool bForceDownsampleProbe = false;
453   Если (bTraceProbe)
455     Если (PriorityBucketIndex == MaxUpdateBucketIndex && MaxUpdateBucketIndex > 0)
458       Объявляет — uint ProbeTraceAllocatedFromMaxUpdateBucket = 0;
459       Вызывает InterlockedAdd(RWProbesToUpdateTraceCost[1], ProbeTraceCost, ProbeTraceAllocatedFromMaxUpdateBucket)
461       Если (ProbeTraceAllocatedFromMaxUpdateBucket + ProbeTraceCost > LocalMaxTracesFromMaxUpdateBucket)
463         Записывает в bTraceProbe значение false
466     Иначе
466       Если (PriorityBucketIndex == 0)
471         Объявляет — uint PrevMinNewProbeTraceCost = 0;
472         Вызывает InterlockedAdd(RWMinNewProbeTraceCost[0], ProbeTraceCost - PROBE_TRACE_COST_DOWNSAMPLED, PrevMinNewProbeTraceCost)
475         Если (PrevMinNewProbeTraceCost + ProbeTraceCost - PROBE_TRACE_COST_DOWNSAMPLED > GetProbeTraceCostBudget())
477           Записывает в bForceDownsampleProbe значение true
482   Если (bTraceProbe)
484     Вызывает InterlockedAdd(RWProbesToUpdateTraceCost[0], ProbeTraceCost)
486     Объявляет — uint TraceIndex;
487     Вызывает InterlockedAdd(RWProbeTraceAllocator[0], 1, TraceIndex)
489     Если (TraceIndex < MaxProbesToTrace)
491       Объявляет — float3 ProbeTranslatedWorldPosition = GetProbeTranslatedWorldPositionNoOffset(ProbeCoord, ClipmapIndex);
492       Записывает в RWProbeTraceData[TraceIndex] значение PackProbeTraceData(ProbeTranslatedWorldPosition, ClipmapIndex, ProbeIndex, bForceDownsampleProbe)
493       Записывает в RWProbeLastTracedFrame[ProbeIndex] значение FrameNumber
```

<a id="sym-923311"></a>

## AllocateProbeTraces

Shaders/Private/Lumen/LumenRadianceCacheUpdate.usf, строка 524 · prototype

```
AllocateProbeTraces(ProbeTraceCost,AdaptiveProbeIndex,ClipmapIndex,ProbeCoord)
```

Вхождение вызова · строки 524–524

```
524 В теле другой функции вызывается AllocateProbeTraces(ProbeTraceCost, AdaptiveProbeIndex, ClipmapIndex, ProbeCoord). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923312"></a>

## GetProbeTraceCostBudget

Shaders/Private/Lumen/LumenRadianceCacheUpdate.ush, строка 18 · function

```
uint GetProbeTraceCostBudget()
```

AST · строки 18–21

```
20 Возвращает NumProbesToTraceBudget * PROBE_TRACE_COST_NORMAL
```

<a id="sym-923313"></a>

## GetProbeTraceCost

Shaders/Private/Lumen/LumenRadianceCacheUpdate.ush, строка 24 · function

```
uint GetProbeTraceCost(float3 ProbeTranslatedWorldPosition)
```

AST · строки 24–39

```
26 Объявляет — float CameraDistance = GetDistanceToCameraFromViewVector(PrimaryView.TranslatedWorldCameraOrigin - ProbeTranslatedWorldPosition);
27 Объявляет — float DistanceFromCameraSq = CameraDistance * CameraDistance;
29 Если (DistanceFromCameraSq >= DownsampleDistanceFromCameraSq)
31   Возвращает PROBE_TRACE_COST_DOWNSAMPLED
33 Иначе
33   Если (DistanceFromCameraSq < SupersampleDistanceFromCameraSq)
35     Возвращает PROBE_TRACE_COST_SUPERSAMPLED
38 Возвращает PROBE_TRACE_COST_NORMAL
```

<a id="sym-923314"></a>

## GetReservoirTileJitter

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 68 · function

```
uint2 GetReservoirTileJitter(uint TemporalIndex)
```

AST · строки 68–71

```
70 Возвращает Hammersley16(TemporalIndex, 8, 0) * ReservoirDownsampleFactor
```

<a id="sym-923315"></a>

## GetScreenCoordFromReservoirCoord

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 73 · function

```
uint2 GetScreenCoordFromReservoirCoord(uint2 ReservoirCoord,uint FrameIndex)
```

AST · строки 73–77

```
75 Объявляет — uint2 ReservoirJitter = GetReservoirTileJitter(FrameIndex);
76 Возвращает ReservoirCoord * ReservoirDownsampleFactor + ReservoirJitter
```

<a id="sym-923316"></a>

## GetScreenCoordFromReservoirCoord

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 79 · function

```
uint2 GetScreenCoordFromReservoirCoord(uint2 ReservoirCoord)
```

Возвращает результат GetScreenCoordFromReservoirCoord с аргументами ReservoirCoord, GENERAL_FRAME_INDEX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает GetScreenCoordFromReservoirCoord(ReservoirCoord, GENERAL_FRAME_INDEX)
```

<a id="sym-923317"></a>

## GetScreenUVFromReservoirCoord

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 84 · function

```
float2 GetScreenUVFromReservoirCoord(uint2 ReservoirCoord)
```

AST · строки 84–88

```
86 Объявляет — uint2 SvPosition = ReservoirCoord * ReservoirDownsampleFactor + GetReservoirTileJitter(GENERAL_FRAME_INDEX) + View.ViewRectMinAndSize.xy;
87 Возвращает (SvPosition + .5f) * View.BufferSizeAndInvSize.zw
```

<a id="sym-923318"></a>

## LoadSample

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 100 · function

```
FSample LoadSample(uint2 Coord,Texture2D<float4> RayDirectionTexture,Texture2D<float3> TraceRadianceTexture,Texture2D<float> TraceHitDistanceTexture,Texture2D<UNORM float3> TraceHitNormalTexture)
```

AST · строки 100–114

```
107 Объявляет — FSample Sample;
108 Записывает в Sample.RayDirection значение RayDirectionTexture[Coord].xyz
109 Записывает в Sample.PDF значение RayDirectionTexture[Coord].w
110 Записывает в Sample.OutgoingRadiance значение TraceRadianceTexture[Coord]
111 Записывает в Sample.TraceHitDistance значение TraceHitDistanceTexture[Coord]
112 Записывает в Sample.TraceHitNormal значение DecodeNormal(TraceHitNormalTexture[Coord])
113 Возвращает Sample
```

<a id="sym-923319"></a>

## LoadSample

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 116 · function

```
FSample LoadSample(uint2 Coord,Texture2D<float4> RayDirectionTexture,RWTexture2D<float3> TraceRadianceTexture,Texture2D<float> TraceHitDistanceTexture,Texture2D<UNORM float3> TraceHitNormalTexture)
```

AST · строки 116–130

```
123 Объявляет — FSample Sample;
124 Записывает в Sample.RayDirection значение RayDirectionTexture[Coord].xyz
125 Записывает в Sample.PDF значение RayDirectionTexture[Coord].w
126 Записывает в Sample.OutgoingRadiance значение TraceRadianceTexture[Coord]
127 Записывает в Sample.TraceHitDistance значение TraceHitDistanceTexture[Coord]
128 Записывает в Sample.TraceHitNormal значение DecodeNormal(TraceHitNormalTexture[Coord])
129 Возвращает Sample
```

<a id="sym-923320"></a>

## StoreSample

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 132 · function

```
void StoreSample(FSample Sample,uint2 Coord,RWTexture2D<float4> RayDirectionTexture,RWTexture2D<float3> TraceRadianceTexture,RWTexture2D<float> TraceHitDistanceTexture,RWTexture2D<UNORM float3> TraceHitNormalTexture)
```

AST · строки 132–144

```
140 Записывает в RayDirectionTexture[Coord] значение float4(Sample.RayDirection, Sample.PDF)
141 Записывает в TraceRadianceTexture[Coord] значение Sample.OutgoingRadiance
142 Записывает в TraceHitDistanceTexture[Coord] значение Sample.TraceHitDistance
143 Записывает в TraceHitNormalTexture[Coord] значение EncodeNormal(Sample.TraceHitNormal)
```

<a id="sym-923321"></a>

## FReservoir::Initialize

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 160 · function

```
void FReservoir::Initialize()
```

AST · строки 160–165

```
162 Записывает в wSum значение 0
163 Записывает в M значение 0
164 Записывает в W значение 0
```

<a id="sym-923322"></a>

## FReservoir::Update

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 170 · function

```
bool FReservoir::Update(FSample NewSample,float wNew,float Noise)
```

AST · строки 170–183

```
172 Объявляет — bool bChangedSample = false;
173 Обновляет wSum операцией += с wNew
174 Обновляет M операцией += с 1.0f
176 Если (Noise < wNew / wSum)
178   Записывает в Sample значение NewSample
179   Записывает в bChangedSample значение true
182 Возвращает bChangedSample
```

<a id="sym-923323"></a>

## FReservoir::Merge

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 187 · function

```
bool FReservoir::Merge(FReservoir OtherReservoir,float OtherReservoirSamplePDF,float Noise)
```

AST · строки 187–193

```
189 Объявляет — float M0 = M;
190 Объявляет — bool bChangedSample = Update(OtherReservoir.Sample, OtherReservoirSamplePDF * OtherReservoir.W * OtherReservoir.M, Noise);
191 Записывает в M значение M0 + OtherReservoir.M
192 Возвращает bChangedSample
```

<a id="sym-923324"></a>

## FReservoir::WillChangeSampleOnMerge

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 195 · function

```
bool FReservoir::WillChangeSampleOnMerge(FReservoir OtherReservoir,float OtherReservoirSamplePDF,float Noise)
```

AST · строки 195–200

```
197 Объявляет — float wNew = OtherReservoirSamplePDF * OtherReservoir.W * OtherReservoir.M;
198 Объявляет — float FutureWSum = wSum + wNew;
199 Возвращает Noise < wNew / FutureWSum
```

<a id="sym-923325"></a>

## LoadReservoir

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 203 · function

```
FReservoir LoadReservoir(uint2 Coord,Texture2D<float4> RayDirection,Texture2D<float3> TraceRadiance,Texture2D<float> TraceHitDistance,Texture2D<UNORM float3> TraceHitNormal,Texture2D<float3> ReservoirWeights)
```

AST · строки 203–218

```
211 Объявляет — FReservoir Reservoir;
212 Записывает в Reservoir.Sample значение LoadSample(Coord, RayDirection, TraceRadiance, TraceHitDistance, TraceHitNormal)
213 Объявляет — float3 LocalReservoirWeights = ReservoirWeights[Coord];
214 Записывает в Reservoir.wSum значение LocalReservoirWeights.x
215 Записывает в Reservoir.M значение LocalReservoirWeights.y
216 Записывает в Reservoir.W значение LocalReservoirWeights.z
217 Возвращает Reservoir
```

<a id="sym-923326"></a>

## LoadReservoir

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 220 · function

```
FReservoir LoadReservoir(uint2 Coord,Texture2D<float4> RayDirection,RWTexture2D<float3> TraceRadiance,Texture2D<float> TraceHitDistance,Texture2D<UNORM float3> TraceHitNormal,RWTexture2D<float3> ReservoirWeights)
```

AST · строки 220–235

```
228 Объявляет — FReservoir Reservoir;
229 Записывает в Reservoir.Sample значение LoadSample(Coord, RayDirection, TraceRadiance, TraceHitDistance, TraceHitNormal)
230 Объявляет — float3 LocalReservoirWeights = ReservoirWeights[Coord];
231 Записывает в Reservoir.wSum значение LocalReservoirWeights.x
232 Записывает в Reservoir.M значение LocalReservoirWeights.y
233 Записывает в Reservoir.W значение LocalReservoirWeights.z
234 Возвращает Reservoir
```

<a id="sym-923327"></a>

## StoreReservoir

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 237 · function

```
void StoreReservoir(FReservoir Reservoir,uint2 Coord,RWTexture2D<float4> RayDirection,RWTexture2D<float3> TraceRadiance,RWTexture2D<float> TraceHitDistance,RWTexture2D<UNORM float3> TraceHitNormal,RWTexture2D<float3> ReservoirWeights)
```

AST · строки 237–248

```
246 Вызывает StoreSample(Reservoir.Sample, Coord, RayDirection, TraceRadiance, TraceHitDistance, TraceHitNormal)
247 Записывает в ReservoirWeights[Coord] значение float3(Reservoir.wSum, Reservoir.M, Reservoir.W)
```

<a id="sym-923328"></a>

## RAY_TRACING_ENTRY_RAYGEN

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 274 · function

```
RAY_TRACING_ENTRY_RAYGEN(LumenValidateReservoirsRGS)
```

AST · строки 274–380

```
276 Объявляет — uint2 HistoryReservoirCoord = DispatchRaysIndex().xy;
278 Объявляет — float HistorySceneDepth = DownsampledDepthHistory[HistoryReservoirCoord];
280 Если (all(HistoryReservoirCoord < HistoryReservoirViewSize) && HistorySceneDepth > 0.0f)
283   Объявляет — FReservoir HistoryReservoir = LoadReservoir( HistoryReservoirCoord, TemporalReservoirRayDirection, RWTemporalReservoirTraceRadiance, TemporalReservoirTraceHitDistance, TemporalReservoirTraceHitNormal, RWTemporalReservoirWeights);
291   Объявляет — uint2 ScreenCoord = GetScreenCoordFromReservoirCoord(HistoryReservoirCoord, HISTORY_FRAME_INDEX);
292   Объявляет — uint2 SvPosition = ScreenCoord + View.ViewRectMinAndSize.xy;
293   Объявляет — float2 HistoryScreenUV = (SvPosition + 0.5f) * View.BufferSizeAndInvSize.zw;
294   Объявляет — float2 HistoryScreenPosition = (HistoryScreenUV - HistoryScreenPositionScaleBias.wz) / HistoryScreenPositionScaleBias.xy;
295   Объявляет — float3 HistoryTranslatedWorldPosition = GetPrevTranslatedWorldPosition(HistoryScreenPosition, HistorySceneDepth);
296   Объявляет — float3 HistoryWorldPosition = HistoryTranslatedWorldPosition - DFHackToFloat(PrimaryView.PrevPreViewTranslation);
297   Объявляет — float3 HistorySampleWorldNormal = DecodeNormal(DownsampledNormalHistory[HistoryReservoirCoord]);
299   Объявляет — float RayBias = 0.05f;
301   Объявляет — FRayDesc Ray;
302   Записывает в Ray.Origin значение HistoryTranslatedWorldPosition
303   Записывает в Ray.Direction значение HistoryReservoir.Sample.RayDirection
304   Записывает в Ray.TMin значение RayBias
305   Записывает в Ray.TMax значение MaxTraceDistance
307   Объявляет — float NormalBias = 0.05;
308   Вызывает ApplyPositionBias(Ray.Origin, Ray.Direction, HistorySampleWorldNormal, NormalBias)
310   Объявляет — float ConeHalfAngle = 2 * PI;
311   Объявляет — FRayCone RayCone = (FRayCone)0;
312   Записывает в RayCone.SpreadAngle значение View.EyeToPixelSpreadAngle
313   Записывает в RayCone значение PropagateRayCone(RayCone, ConeHalfAngle, HistorySceneDepth)
315   Объявляет — const uint CullingMode = 0;
317   Объявляет — uint LinearCoord = ScreenCoord.y * View.BufferSizeAndInvSize.x + ScreenCoord.x;
319   Объявляет — FRayTracedLightingContext Context = CreateRayTracedLightingContext( RayCone, ScreenCoord, LinearCoord, CullingMode, /* MaxTraversalIterations */8192, /*MeshSectionVisibilityTest*/ true);
327   Объявляет — FRayTracedLightingResult Result = CreateRayTracedLightingResult(Ray);
329   Ветка препроцессора — #if HIT_LIGHTING
330     Записывает в Context.HitLightingShadowMaxTraceDistance значение MaxTraceDistance
331     Записывает в Result значение TraceAndCalculateRayTracedLighting(TLAS, FarFieldTLAS, Ray, Context)
332     Ветка препроцессора — #else
333       Записывает в Result значение TraceSurfaceCacheRay(TLAS, Ray, Context)
336   Объявляет — FConeTraceResult TraceResult;
337   Записывает в TraceResult.Lighting значение Result.Radiance
338   Записывает в TraceResult.Transparency значение 1
339   Записывает в TraceResult.OpaqueHitDistance значение Result.TraceHitDistance
340   Записывает в TraceResult.GeometryWorldNormal значение Result.GeometryWorldNormal
342   Если ((ApplySkyLight != 0) && !Result.bIsHit)
344     Вызывает ApplySkylightToTraceResult(Ray.Direction, TraceResult)
345     Записывает в TraceResult.OpaqueHitDistance значение MaxTraceDistance
348   Обновляет TraceResult.Lighting операцией += с GetSkylightLeaking(Ray.Direction, TraceResult.OpaqueHitDistance)
349   Обновляет TraceResult.Lighting операцией *= с View.PreExposure
351   Объявляет — float MaxLighting = max3(TraceResult.Lighting.x, TraceResult.Lighting.y, TraceResult.Lighting.z);
353   Если (MaxLighting > MaxRayIntensity)
355     Обновляет TraceResult.Lighting операцией *= с MaxRayIntensity / MaxLighting
358   Если (abs(Result.TraceHitDistance - HistoryReservoir.Sample.TraceHitDistance) / HistoryReservoir.Sample.TraceHitDistance < 1.0f)
361     Записывает в RWTemporalReservoirTraceRadiance[HistoryReservoirCoord] значение TraceResult.Lighting / PrevSceneColorPreExposureCorrection
364     Объявляет — float OldLuminance = Luminance(HistoryReservoir.Sample.OutgoingRadiance * PrevSceneColorPreExposureCorrection);
365     Объявляет — float NewLuminance = Luminance(TraceResult.Lighting);
366     Обновляет HistoryReservoir.M операцией *= с clamp(OldLuminance / max(NewLuminance, 1e-6), 0.03f, 1.0f)
368     Объявляет — const float AllowedLuminanceIncreaseFactor = 10.0f;
369     Обновляет HistoryReservoir.W операцией *= с clamp(OldLuminance / max(NewLuminance, 1e-6) * AllowedLuminanceIncreaseFactor, 0.01f, 1.0f)
372     Записывает в RWTemporalReservoirWeights[HistoryReservoirCoord] значение float3(HistoryReservoir.wSum, HistoryReservoir.M, HistoryReservoir.W)
374   Иначе
377     Записывает в RWTemporalReservoirWeights[HistoryReservoirCoord] значение float3(0.0f, 0.0f, 0.0f)
```

<a id="sym-923329"></a>

## RAY_TRACING_ENTRY_RAYGEN

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 387 · function

```
RAY_TRACING_ENTRY_RAYGEN(LumenInitialSamplingRGS)
```

AST · строки 387–499

```
389 Объявляет — uint2 ReservoirCoord = DispatchRaysIndex().xy;
390 Объявляет — uint2 ScreenCoord = GetScreenCoordFromReservoirCoord(ReservoirCoord);
391 Объявляет — const FLumenMaterialData Material = ReadMaterialData(ScreenCoord);
393 Если (all(ScreenCoord < View.ViewRectMinAndSize.zw) && IsValid(Material))
395   Объявляет — uint2 SvPosition = ScreenCoord + View.ViewRectMinAndSize.xy;
396   Объявляет — float2 ScreenUV = (SvPosition + 0.5f) * View.BufferSizeAndInvSize.zw;
398   Объявляет — float3 TranslatedWorldPosition = GetTranslatedWorldPositionFromScreenUV(ScreenUV, Material.SceneDepth);
400   Объявляет — float2 E = BlueNoiseVec2(ReservoirCoord, GENERAL_FRAME_INDEX);
401   Объявляет — float4 HemisphereSample = UniformSampleHemisphere(E);
402   Объявляет — float3 LocalRayDirection = HemisphereSample.xyz;
403   Объявляет — float3x3 TangentBasis = GetTangentBasisFrisvad(Material.WorldNormal);
404   Объявляет — float3 WorldRayDirection = mul(LocalRayDirection, TangentBasis);
406   Объявляет — float RayBias = 0.05f;
408   Объявляет — FRayDesc Ray;
409   Записывает в Ray.Origin значение TranslatedWorldPosition
410   Записывает в Ray.Direction значение WorldRayDirection
411   Записывает в Ray.TMin значение RayBias
412   Записывает в Ray.TMax значение MaxTraceDistance
414   Объявляет — float NormalBias = 0.05;
415   Вызывает ApplyPositionBias(Ray.Origin, Ray.Direction, Material.WorldNormal, NormalBias)
417   Объявляет — float ConeHalfAngle = 1.0f / HemisphereSample.w;
418   Объявляет — FRayCone RayCone = (FRayCone)0;
419   Записывает в RayCone.SpreadAngle значение View.EyeToPixelSpreadAngle
420   Записывает в RayCone значение PropagateRayCone(RayCone, ConeHalfAngle, Material.SceneDepth)
422   Объявляет — const uint CullingMode = 0;
424   Объявляет — uint LinearCoord = ScreenCoord.y * View.BufferSizeAndInvSize.x + ScreenCoord.x;
426   Объявляет — FRayTracedLightingContext Context = CreateRayTracedLightingContext( RayCone, ScreenCoord, LinearCoord, CullingMode, /* MaxTraversalIterations */8192, /*MeshSectionVisibilityTest*/ true);
434   Объявляет — FRayTracedLightingResult Result = CreateRayTracedLightingResult(Ray);
436   Ветка препроцессора — #if HIT_LIGHTING
437     Записывает в Context.HitLightingShadowMaxTraceDistance значение MaxTraceDistance
438     Записывает в Result значение TraceAndCalculateRayTracedLighting(TLAS, FarFieldTLAS, Ray, Context)
439     Ветка препроцессора — #else
440       Записывает в Result значение TraceSurfaceCacheRay(TLAS, Ray, Context)
443   Объявляет — FConeTraceResult TraceResult;
444   Записывает в TraceResult.Lighting значение Result.Radiance
445   Записывает в TraceResult.Transparency значение 1
446   Записывает в TraceResult.OpaqueHitDistance значение Result.TraceHitDistance
447   Записывает в TraceResult.GeometryWorldNormal значение Result.GeometryWorldNormal
449   Если ((ApplySkyLight != 0) && !Result.bIsHit)
451     Вызывает ApplySkylightToTraceResult(Ray.Direction, TraceResult)
452     Записывает в TraceResult.OpaqueHitDistance значение MaxTraceDistance
455   Обновляет TraceResult.Lighting операцией += с GetSkylightLeaking(Ray.Direction, TraceResult.OpaqueHitDistance)
456   Обновляет TraceResult.Lighting операцией *= с View.PreExposure
458   Объявляет — float MaxLighting = max3(TraceResult.Lighting.x, TraceResult.Lighting.y, TraceResult.Lighting.z);
460   Если (MaxLighting > MaxRayIntensity)
462     Обновляет TraceResult.Lighting операцией *= с MaxRayIntensity / MaxLighting
465   Объявляет — FSample InitialSample;
466   Записывает в InitialSample.RayDirection значение Ray.Direction
467   Записывает в InitialSample.OutgoingRadiance значение TraceResult.Lighting
468   Записывает в InitialSample.TraceHitDistance значение TraceResult.OpaqueHitDistance
469   Записывает в InitialSample.TraceHitNormal значение Result.bIsHit ? TraceResult.GeometryWorldNormal : float3(0, 0, 0)
470   Записывает в InitialSample.PDF значение HemisphereSample.w
472   Объявляет — FReservoir Reservoir;
473   Вызывает Reservoir.Initialize()
475   Объявляет — float TargetPDF = Luminance(InitialSample.OutgoingRadiance);
476   Объявляет — float w = TargetPDF / InitialSample.PDF;
477   Вызывает Reservoir.Update(InitialSample, w, 0)
478   Записывает в Reservoir.Sample.PDF значение TargetPDF
479   Записывает в Reservoir.W значение Reservoir.wSum / max(Reservoir.M * Reservoir.Sample.PDF, .00001f)
481   Вызывает StoreReservoir( Reservoir, ReservoirCoord, RWReservoirRayDirection, RWReservoirTraceRadiance, RWReservoirTraceHitDistance, RWReservoirTraceHitNormal, RWReservoirWeights)
490   Записывает в RWDownsampledSceneDepth[ReservoirCoord] значение Material.SceneDepth
491   Записывает в RWDownsampledWorldNormal[ReservoirCoord] значение EncodeNormal(Material.WorldNormal)
493 Иначе
495   Записывает в RWReservoirRayDirection[ReservoirCoord] значение 0
496   Записывает в RWDownsampledSceneDepth[ReservoirCoord] значение -1
497   Записывает в RWDownsampledWorldNormal[ReservoirCoord] значение 0
```

<a id="sym-923330"></a>

## Initialize

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 524 · prototype

```
Reservoir. Initialize()
```

Реализация для этой записи пока не установлена.

<a id="sym-923331"></a>

## StoreReservoir

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 527 · prototype

```
StoreReservoir(Reservoir,ReservoirCoord,RWTemporalReservoirRayDirection,RWTemporalReservoirTraceRadiance,RWTemporalReservoirTraceHitDistance,RWTemporalReservoirTraceHitNormal,RWTemporalReservoirWeights)
```

Вхождение вызова · строки 527–534

```
527 В теле другой функции вызывается StoreReservoir( Reservoir, ReservoirCoord, RWTemporalReservoirRayDirection, RWTemporalReservoirTraceRadiance, RWTemporalReservoirTraceHitDistance, RWTemporalReservoirTraceHitNormal, RWTemporalReservoirWeights). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923332"></a>

## CalculateJacobian

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 541 · function

```
float CalculateJacobian(float3 ReceiverPosition,float3 NeighborReceiverPosition,const FSample NeighborSample)
```

AST · строки 541–574

```
543 Объявляет — float3 NeighborHitPosition = NeighborReceiverPosition + NeighborSample.RayDirection * NeighborSample.TraceHitDistance;
545 Объявляет — float3 SampleToNeighborReceiver = NeighborReceiverPosition - NeighborHitPosition;
546 Объявляет — float OriginalDistance = length(SampleToNeighborReceiver);
547 Объявляет — float OriginalCosAngle = saturate(dot(NeighborSample.TraceHitNormal, SampleToNeighborReceiver / OriginalDistance));
549 Объявляет — float3 SampleToReceiver = ReceiverPosition - NeighborHitPosition;
550 Объявляет — float NewDistance = length(SampleToReceiver);
551 Объявляет — float NewCosAngle = saturate(dot(NeighborSample.TraceHitNormal, SampleToReceiver / NewDistance));
553 Объявляет — float Jacobian = (NewCosAngle * OriginalDistance * OriginalDistance) / (OriginalCosAngle * NewDistance * NewDistance);
556 Если (isinf(Jacobian) || isnan(Jacobian))
558   Записывает в Jacobian значение 0
562 Если (abs(dot(NeighborSample.TraceHitNormal, 1.0f)) < .01f)
564   Записывает в Jacobian значение 1.0f
568 Если (Jacobian > 10.0f || Jacobian < 1 / 10.0f)
570   Записывает в Jacobian значение 0
573 Возвращает Jacobian
```

<a id="sym-923333"></a>

## StoreReservoir

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 716 · prototype

```
StoreReservoir(Reservoir,ReservoirCoord,RWTemporalReservoirRayDirection,RWTemporalReservoirTraceRadiance,RWTemporalReservoirTraceHitDistance,RWTemporalReservoirTraceHitNormal,RWTemporalReservoirWeights)
```

Вхождение вызова · строки 716–723

```
716 В теле другой функции вызывается StoreReservoir( Reservoir, ReservoirCoord, RWTemporalReservoirRayDirection, RWTemporalReservoirTraceRadiance, RWTemporalReservoirTraceHitDistance, RWTemporalReservoirTraceHitNormal, RWTemporalReservoirWeights). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923334"></a>

## ScreenShadowRayCast

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 733 · function

```
float ScreenShadowRayCast(float3 RayOriginTranslatedWorld,float3 RayDirection,float RayLength,int NumSteps,float StepOffset)
```

AST с фрагментами · строки 733–790

```
737 Объявляет — float4 RayStartClip = mul( float4( RayOriginTranslatedWorld, 1 ), View.TranslatedWorldToClip );
738 Объявляет — float4 RayDirClip = mul( float4( RayDirection * RayLength, 0 ), View.TranslatedWorldToClip );
739 Объявляет — float4 RayEndClip = RayStartClip + RayDirClip;
741 Объявляет — float3 RayStartScreen = RayStartClip.xyz / RayStartClip.w;
742 Объявляет — float3 RayEndScreen = RayEndClip.xyz / RayEndClip.w;
744 Объявляет — float3 RayStepScreen = RayEndScreen - RayStartScreen;
746 Объявляет — float3 RayStartUVz = float3( RayStartScreen.xy * View.ScreenPositionScaleBias.xy + View.ScreenPositionScaleBias.wz, RayStartScreen.z );
747 Объявляет — float3 RayStepUVz = float3( RayStepScreen.xy * View.ScreenPositionScaleBias.xy, RayStepScreen.z );
749 Объявляет — float4 RayDepthClip = RayStartClip + mul( float4( 0, 0, RayLength, 0 ), View.ViewToClip );
750 Объявляет — float3 RayDepthScreen = RayDepthClip.xyz / RayDepthClip.w;
752 Объявляет — const float Step = 1.0 / NumSteps;
755 Объявляет — const float CompareTolerance = abs( RayDepthScreen.z - RayStartScreen.z ) * Step * 2;
757 Объявляет — float SampleTime = StepOffset * Step + Step;
759 Объявляет — float FirstHitTime = -1.0;
761 Объявляет — const float StartDepth = SceneTexturesStruct.SceneDepthTexture.SampleLevel( SceneTexturesStruct_SceneDepthTextureSampler, RayStartUVz.xy, 0 ).r;
763 Объявляет — UNROLL for( int i = 0;
764 Операция — i < NumSteps
764 Фрагмент с неоднозначным синтаксисом — i++ )
766 Объявляет — float3 SampleUVz = RayStartUVz + RayStepUVz * SampleTime;
767 Объявляет — float SampleDepth = SceneTexturesStruct.SceneDepthTexture.SampleLevel( SceneTexturesStruct_SceneDepthTextureSampler, SampleUVz.xy, 0 ).r;
769 Объявляет — float DepthDiff = SampleUVz.z - SampleDepth;
770 Объявляет — bool Hit = abs( DepthDiff + CompareTolerance ) < CompareTolerance;
772 Записывает в Hit значение Hit && ( SampleDepth != StartDepth )
774 Записывает в FirstHitTime значение (Hit && FirstHitTime < 0.0) ? SampleTime : FirstHitTime
776 Обновляет SampleTime операцией += с Step
779 Объявляет — float HitDistance = -1.0;
781 Если ( FirstHitTime > 0.0 )
784   Объявляет — float3 HitUVz = RayStartUVz + RayStepUVz * FirstHitTime;
785   Объявляет — bool bValidUV = all(and(0.0 < HitUVz.xy, HitUVz.xy < 1.0));
786   Записывает в HitDistance значение bValidUV ? ( FirstHitTime * RayLength ) : -1.0
789 Возвращает HitDistance
```

<a id="sym-923335"></a>

## StoreReservoir

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 903 · prototype

```
StoreReservoir(Reservoir,ReservoirCoord,RWReservoirRayDirection,RWReservoirTraceRadiance,RWReservoirTraceHitDistance,RWReservoirTraceHitNormal,RWReservoirWeights)
```

Вхождение вызова · строки 903–910

```
903 В теле другой функции вызывается StoreReservoir( Reservoir, ReservoirCoord, RWReservoirRayDirection, RWReservoirTraceRadiance, RWReservoirTraceHitDistance, RWReservoirTraceHitNormal, RWReservoirWeights). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923336"></a>

## CalculateUniformUpsampleInterpolationWeights

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 925 · function

```
void CalculateUniformUpsampleInterpolationWeights(float2 ScreenCoord,float2 NoiseOffset,float3 TranslatedWorldPosition,float SceneDepth,float3 WorldNormal,out FScreenProbeSample ScreenProbeSample)
```

AST · строки 925–986

```
933 Объявляет — uint2 ScreenProbeFullResScreenCoord = clamp(ScreenCoord.xy - View.ViewRectMin.xy - GetReservoirTileJitter(GENERAL_FRAME_INDEX) + NoiseOffset, 0.0f, View.ViewSizeAndInvSize.xy - 1.0f);
934 Объявляет — uint2 ScreenTileCoord00 = min(ScreenProbeFullResScreenCoord / ReservoirDownsampleFactor, (uint2)ReservoirViewSize - 2);
936 Объявляет — uint BilinearExpand = 1;
937 Объявляет — float2 BilinearWeights = (ScreenProbeFullResScreenCoord - ScreenTileCoord00 * ReservoirDownsampleFactor + BilinearExpand) / (float)(ReservoirDownsampleFactor + 2 * BilinearExpand);
939 Объявляет — float4 CornerDepths;
940 Записывает в CornerDepths.x значение DownsampledSceneDepth[ScreenTileCoord00]
941 Записывает в CornerDepths.y значение DownsampledSceneDepth[ScreenTileCoord00 + int2(1, 0)]
942 Записывает в CornerDepths.z значение DownsampledSceneDepth[ScreenTileCoord00 + int2(0, 1)]
943 Записывает в CornerDepths.w значение DownsampledSceneDepth[ScreenTileCoord00 + int2(1, 1)]
945 Объявляет — float4 InterpolationWeights = float4( (1 - BilinearWeights.y) * (1 - BilinearWeights.x), (1 - BilinearWeights.y) * BilinearWeights.x, BilinearWeights.y * (1 - BilinearWeights.x), BilinearWeights.y * BilinearWeights.x);
951 Объявляет — float4 DepthWeights;
953 Операция — #define PLANE_WEIGHTING 1
954 Ветка препроцессора — #if PLANE_WEIGHTING
956   Объявляет — float4 ScenePlane = float4(WorldNormal, dot(TranslatedWorldPosition, WorldNormal));
958   Объявляет — float3 Position00 = GetTranslatedWorldPositionFromScreenUV(GetScreenUVFromReservoirCoord(ScreenTileCoord00), CornerDepths.x);
959   Объявляет — float3 Position10 = GetTranslatedWorldPositionFromScreenUV(GetScreenUVFromReservoirCoord(ScreenTileCoord00 + uint2(1, 0)), CornerDepths.y);
960   Объявляет — float3 Position01 = GetTranslatedWorldPositionFromScreenUV(GetScreenUVFromReservoirCoord(ScreenTileCoord00 + uint2(0, 1)), CornerDepths.z);
961   Объявляет — float3 Position11 = GetTranslatedWorldPositionFromScreenUV(GetScreenUVFromReservoirCoord(ScreenTileCoord00 + uint2(1, 1)), CornerDepths.w);
963   Объявляет — float4 PlaneDistances;
964   Записывает в PlaneDistances.x значение abs(dot(float4(Position00, -1), ScenePlane))
965   Записывает в PlaneDistances.y значение abs(dot(float4(Position10, -1), ScenePlane))
966   Записывает в PlaneDistances.z значение abs(dot(float4(Position01, -1), ScenePlane))
967   Записывает в PlaneDistances.w значение abs(dot(float4(Position11, -1), ScenePlane))
969   Объявляет — float4 RelativeDepthDifference = PlaneDistances / SceneDepth;
971   Записывает в DepthWeights значение select(CornerDepths > 0, exp2(-10000.0f * (RelativeDepthDifference * RelativeDepthDifference)), 0.0)
973   Ветка препроцессора — #else
975     Объявляет — float4 DepthDifference = abs(CornerDepths - SceneDepth.xxxx);
976     Объявляет — float4 RelativeDepthDifference = DepthDifference / SceneDepth;
977     Записывает в DepthWeights значение CornerDepths > 0 ? exp2(-100.0f * (RelativeDepthDifference * RelativeDepthDifference)) : 0
981 Записывает в ScreenProbeSample.Weights значение InterpolationWeights * DepthWeights
982 Записывает в ScreenProbeSample.AtlasCoord[0] значение ScreenTileCoord00
983 Записывает в ScreenProbeSample.AtlasCoord[1] значение ScreenTileCoord00 + uint2(1, 0)
984 Записывает в ScreenProbeSample.AtlasCoord[2] значение ScreenTileCoord00 + uint2(0, 1)
985 Записывает в ScreenProbeSample.AtlasCoord[3] значение ScreenTileCoord00 + uint2(1, 1)
```

<a id="sym-923337"></a>

## TonemapLightingForRoughSpecular

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 990 · function

```
float3 TonemapLightingForRoughSpecular(float3 Lighting)
```

AST · строки 990–997

```
992 Ветка препроцессора — #if TONEMAP_WEIGHTING_ROUGH_SPECULAR
993   Возвращает Lighting / (1.0f + Luminance(Lighting))
994   Ветка препроцессора — #else
995     Возвращает Lighting
```

<a id="sym-923338"></a>

## InverseTonemapLightingForRoughSpecular

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 999 · function

```
float3 InverseTonemapLightingForRoughSpecular(float3 TonemappedLighting)
```

AST · строки 999–1006

```
1001 Ветка препроцессора — #if TONEMAP_WEIGHTING_ROUGH_SPECULAR
1002   Возвращает TonemappedLighting / (1.0f - Luminance(TonemappedLighting))
1003   Ветка препроцессора — #else
1004     Возвращает TonemappedLighting
```

<a id="sym-923339"></a>

## GetNeighborFlattenCoord

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 1262 · function

```
uint2 GetNeighborFlattenCoord(uint2 InScreenCoord,uint InClosureIndex)
```

AST · строки 1262–1265

```
1264 Возвращает InScreenCoord
```

<a id="sym-923340"></a>

## GetPrevUV

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 1268 · function

```
float2 GetPrevUV(const float2 InPrevScreenCoordUV,uint InClosureIndex)
```

AST · строки 1268–1272

```
1270 Объявляет — float2 Out = InPrevScreenCoordUV;
1271 Возвращает Out
```

<a id="sym-923341"></a>

## ClampHistory

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 1286 · function

```
float3 ClampHistory(Texture2DArray<float3> LightingTexture,uint2 ScreenCoord,uint2 MinScreenCoord,uint2 MaxScreenCoord,float3 NewLighting,float3 HistoryLighting,uint InClosureIndex)
```

AST с фрагментами · строки 1286–1313

```
1295 Объявляет — float3 NeighborMin = NewLighting;
1296 Объявляет — float3 NeighborMax = NewLighting;
1298 Объявляет — UNROLL for (uint NeighborId = 0;
1299 Операция — NeighborId < 8
1299 Фрагмент с неоднозначным синтаксисом — NeighborId++)
1301 Объявляет — const int2 SampleOffset = kOffsets3x3[NeighborId];
1303 Объявляет — uint3 NeighborScreenCoord = uint3(ScreenCoord + SampleOffset, InClosureIndex);
1304 Записывает в NeighborScreenCoord.xy значение clamp(NeighborScreenCoord.xy, MinScreenCoord, MaxScreenCoord)
1306 Объявляет — const float3 Lighting = LightingTexture[NeighborScreenCoord].xyz;
1307 Записывает в NeighborMin значение min(NeighborMin, Lighting.xyz)
1308 Записывает в NeighborMax значение max(NeighborMax, Lighting.xyz)
1311 Записывает в HistoryLighting значение clamp(HistoryLighting, NeighborMin, NeighborMax)
1312 Возвращает HistoryLighting
```

<a id="sym-923342"></a>

## GetBilinearFilter

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 1321 · function

```
Bilinear GetBilinearFilter(float2 UV,float2 TextureSize)
```

AST · строки 1321–1327

```
1323 Объявляет — Bilinear Result;
1324 Записывает в Result.Origin значение floor(UV * TextureSize - .5f)
1325 Записывает в Result.Weights значение frac(UV * TextureSize - .5f)
1326 Возвращает Result
```

<a id="sym-923343"></a>

## GetBilinearCustomWeights

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 1329 · function

```
float4 GetBilinearCustomWeights(Bilinear F,float4 CustomWeights)
```

AST · строки 1329–1337

```
1331 Объявляет — float4 Weights;
1332 Записывает в Weights.x значение (1.0f - F.Weights.x) * (1.0f - F.Weights.y)
1333 Записывает в Weights.y значение F.Weights.x * (1.0f - F.Weights.y)
1334 Записывает в Weights.z значение (1.0f - F.Weights.x) * F.Weights.y
1335 Записывает в Weights.w значение F.Weights.x * F.Weights.y
1336 Возвращает Weights * CustomWeights
```

<a id="sym-923344"></a>

## WeightedAverage

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 1339 · function

```
float3 WeightedAverage(float3 V00,float3 V10,float3 V01,float3 V11,float4 Weights)
```

AST · строки 1339–1343

```
1341 Объявляет — float3 Result = V00 * Weights.x + V10 * Weights.y + V01 * Weights.z + V11 * Weights.w;
1342 Возвращает Result / max(dot(Weights, 1), .00001f)
```

<a id="sym-923345"></a>

## WeightedAverage

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 1345 · function

```
float WeightedAverage(float4 V,float4 Weights)
```

AST · строки 1345–1348

```
1347 Возвращает dot(V, Weights) / max(dot(Weights, 1), .00001f)
```

<a id="sym-923346"></a>

## GetGatherUV

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 1358 · function

```
FGatherUV GetGatherUV(Bilinear In,float2 InTexelSize)
```

AST · строки 1358–1366

```
1360 Объявляет — FGatherUV Out;
1361 Записывает в Out.UV00 значение (In.Origin + .5f) * InTexelSize
1362 Записывает в Out.UV10 значение Out.UV00 + float2(InTexelSize.x, 0)
1363 Записывает в Out.UV01 значение Out.UV00 + float2(0, InTexelSize.y)
1364 Записывает в Out.UV11 значение Out.UV00 + InTexelSize
1365 Возвращает Out
```

<a id="sym-923347"></a>

## GetLumenMaterialCoordForReSTIRGather

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 1368 · function

```
FLumenMaterialCoord GetLumenMaterialCoordForReSTIRGather(uint2 DispatchThreadId,uint2 GroupId,inout bool bIsValid,inout uint2 FlattenTileCoord)
```

AST · строки 1368–1375

```
1370 Объявляет — FLumenMaterialCoord Out = (FLumenMaterialCoord)0;
1371 Записывает в bIsValid значение all(DispatchThreadId < View.ViewRectMinAndSize.zw)
1372 Записывает в Out значение GetLumenMaterialCoord(DispatchThreadId + View.ViewRectMinAndSize.xy, false)
1373 Записывает в FlattenTileCoord значение GroupId
1374 Возвращает Out
```

<a id="sym-923348"></a>

## GetLumenMaterialCoordForReSTIRGather

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 1377 · function

```
FLumenMaterialCoord GetLumenMaterialCoordForReSTIRGather(uint2 DispatchThreadId,bool bIncludeTileOffset)
```

Возвращает результат GetLumenMaterialCoord с аргументами DispatchThreadId + View.ViewRectMinAndSize.xy, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1377–1380

```
1379 Возвращает GetLumenMaterialCoord(DispatchThreadId + View.ViewRectMinAndSize.xy, false)
```

<a id="sym-923349"></a>

## TonemapLightingForBilateral

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 1533 · function

```
float3 TonemapLightingForBilateral(float3 Lighting)
```

AST · строки 1533–1540

```
1535 Ветка препроцессора — #if TONEMAP_WEIGHTING_BILATERAL
1536   Возвращает Lighting / (1.0f + Luminance(Lighting))
1537   Ветка препроцессора — #else
1538     Возвращает Lighting
```

<a id="sym-923350"></a>

## InverseTonemapLightingForBilateral

Shaders/Private/Lumen/LumenReSTIRGather.usf, строка 1542 · function

```
float3 InverseTonemapLightingForBilateral(float3 TonemappedLighting)
```

AST · строки 1542–1549

```
1544 Ветка препроцессора — #if TONEMAP_WEIGHTING_BILATERAL
1545   Возвращает TonemappedLighting / (1.0f - Luminance(TonemappedLighting))
1546   Ветка препроцессора — #else
1547     Возвращает TonemappedLighting
```

<a id="sym-923351"></a>

## GetScreenTileJitter

Shaders/Private/Lumen/LumenReflectionCommon.ush, строка 48 · function

```
float2 GetScreenTileJitter(uint2 DownsampledScreenCoord)
```

AST · строки 48–74

```
50 Если (ReflectionDownsampleFactorXY.x > 1)
52   Если (ReflectionDownsampleFactorXY.y > 1)
54     Объявляет — uint2 CellIndex = DownsampledScreenCoord % 2;
55     Объявляет — uint LinearIndex = CellIndex.x + CellIndex.y * 2;
56     Записывает в LinearIndex значение (LinearIndex + ReflectionsStateFrameIndex) % 4
59     Объявляет — uint2 Jitter;
60     Записывает в Jitter.x значение LinearIndex & 0x02 ? 1 : 0
61     Записывает в Jitter.y значение LinearIndex & 0x01 ? 0 : 1
63     Возвращает Jitter
65   Иначе
67     Возвращает float2((DownsampledScreenCoord.y + ReflectionsStateFrameIndex) % 2, 0)
70 Иначе
72   Возвращает 0
```

<a id="sym-923352"></a>

## GetScreenUVFromReflectionTracingCoord

Shaders/Private/Lumen/LumenReflectionCommon.ush, строка 76 · function

```
float2 GetScreenUVFromReflectionTracingCoord(uint2 ReflectionTracingCoord)
```

AST · строки 76–82

```
78 Объявляет — float2 ScreenCoord = ReflectionTracingCoord * ReflectionDownsampleFactorXY + GetScreenTileJitter(ReflectionTracingCoord) + 0.5f;
80 Записывает в ScreenCoord значение min(ScreenCoord, View.ViewRectMin.xy + View.ViewSizeAndInvSize.xy - 1.0f)
81 Возвращает ScreenCoord * View.BufferSizeAndInvSize.zw
```

<a id="sym-923353"></a>

## GetMaxHitDistance

Shaders/Private/Lumen/LumenReflectionCommon.ush, строка 84 · function

```
float GetMaxHitDistance()
```

AST · строки 84–87

```
86 Возвращает MaxHalfFloat
```

<a id="sym-923354"></a>

## EncodeRayDistance

Shaders/Private/Lumen/LumenReflectionCommon.ush, строка 89 · function

```
float EncodeRayDistance(float HitDistance,bool bHit)
```

AST · строки 89–93

```
91 Записывает в HitDistance значение max(HitDistance, 0.0f)
92 Возвращает HitDistance * (bHit ? -1.0f : 1.0f)
```

<a id="sym-923355"></a>

## DecodeRayDistance

Shaders/Private/Lumen/LumenReflectionCommon.ush, строка 95 · function

```
float DecodeRayDistance(float Encoded,out bool bHit)
```

AST · строки 95–99

```
97 Записывает в bHit значение asuint(Encoded) & 0x80000000
98 Возвращает abs(Encoded)
```

<a id="sym-923356"></a>

## DecodeProbeRayDistance

Shaders/Private/Lumen/LumenReflectionCommon.ush, строка 101 · function

```
float DecodeProbeRayDistance(float Encoded)
```

Возвращает результат abs с аргументами Encoded. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает abs(Encoded)
```

<a id="sym-923357"></a>

## PackRayTraceDistance

Shaders/Private/Lumen/LumenReflectionCommon.ush, строка 121 · function

```
uint PackRayTraceDistance(float RayTraceDistance,bool bUseRadianceCache)
```

AST · строки 121–127

```
123 Объявляет — uint PackedData = (f32tof16(min(RayTraceDistance, GetMaxHitDistance())) & 0x7FFF) | (bUseRadianceCache << 15);
126 Возвращает PackedData
```

<a id="sym-923358"></a>

## UnpackRayTraceDistance

Shaders/Private/Lumen/LumenReflectionCommon.ush, строка 129 · function

```
void UnpackRayTraceDistance(uint PackedData,inout float RadianceCacheMaxTraceDistance,inout bool bUseRadianceCache)
```

AST · строки 129–133

```
131 Записывает в RadianceCacheMaxTraceDistance значение f16tof32(PackedData & 0x7FFF)
132 Записывает в bUseRadianceCache значение (PackedData >> 15) != 0
```

<a id="sym-923359"></a>

## GetRayData

Shaders/Private/Lumen/LumenReflectionCommon.ush, строка 135 · function

```
FRayData GetRayData(uint3 TracingCoord)
```

AST · строки 135–148

```
137 Объявляет — float4 PackedRayData = RayBuffer[TracingCoord];
139 Объявляет — FRayData RayData;
140 Записывает в RayData.Direction значение PackedRayData.xyz
141 Записывает в RayData.ConeHalfAngle значение abs(PackedRayData.w)
142 Записывает в RayData.PDF значение 1.0f / abs(PackedRayData.w)
143 Записывает в RayData.bIsFirstPersonPixel значение (PackedRayData.w < 0.0f)
145 Вызывает UnpackRayTraceDistance(RayTraceDistance[TracingCoord], RayData.RadianceCacheMaxTraceDistance, RayData.bUseRadianceCache)
147 Возвращает RayData
```

<a id="sym-923360"></a>

## PackTileData

Shaders/Private/Lumen/LumenReflectionCommon.ush, строка 159 · function

```
uint PackTileData(FReflectionTileData In)
```

AST с фрагментами · строки 159–166

```
161 Возвращает #if SUBSTRATE_GBUFFER_FORMAT==1 ((In.ClosureIndex & 0x7) << 24) | #endif PackTileCoord12bits(In.Coord)
```

<a id="sym-923361"></a>

## UnpackTileData

Shaders/Private/Lumen/LumenReflectionCommon.ush, строка 168 · function

```
FReflectionTileData UnpackTileData(uint In)
```

AST · строки 168–174

```
170 Объявляет — FReflectionTileData Out;
171 Записывает в Out.Coord значение UnpackTileCoord12bits(In)
172 Записывает в Out.ClosureIndex значение SUBSTRATE_GBUFFER_FORMAT == 1 ? ((In>>24) & 0x7) : 0
173 Возвращает Out
```

<a id="sym-923362"></a>

## GetReflectionClearScreenCoord

Shaders/Private/Lumen/LumenReflectionCommon.ush, строка 176 · function

```
uint2 GetReflectionClearScreenCoord(uint TileIndex,uint2 ThreadIndex,inout FReflectionTileData OutTileData)
```

AST · строки 176–181

```
178 Записывает в OutTileData значение UnpackTileData(ReflectionClearTileData[TileIndex])
179 Объявляет — uint2 TileOffset = OutTileData.Coord;
180 Возвращает TileOffset * REFLECTION_THREADGROUP_SIZE_2D + ThreadIndex + View.ViewRectMin.xy
```

<a id="sym-923363"></a>

## GetReflectionResolveScreenCoord

Shaders/Private/Lumen/LumenReflectionCommon.ush, строка 183 · function

```
uint2 GetReflectionResolveScreenCoord(uint TileIndex,uint2 ThreadIndex,inout FReflectionTileData OutTileData)
```

AST · строки 183–188

```
185 Записывает в OutTileData значение UnpackTileData(ReflectionResolveTileData[TileIndex])
186 Объявляет — uint2 TileOffset = OutTileData.Coord;
187 Возвращает TileOffset * REFLECTION_THREADGROUP_SIZE_2D + ThreadIndex + View.ViewRectMin.xy
```

<a id="sym-923364"></a>

## GetReflectionTracingScreenCoord

Shaders/Private/Lumen/LumenReflectionCommon.ush, строка 195 · function

```
uint3 GetReflectionTracingScreenCoord(uint TileIndex,uint ThreadIndex,inout FReflectionTileData OutTileData)
```

AST · строки 195–200

```
197 Записывает в OutTileData значение UnpackTileData(ReflectionTracingTileData[TileIndex])
198 Объявляет — uint2 TileOffset = OutTileData.Coord;
199 Возвращает uint3(TileOffset * REFLECTION_THREADGROUP_SIZE_2D + uint2(ThreadIndex % REFLECTION_THREADGROUP_SIZE_2D, ThreadIndex / REFLECTION_THREADGROUP_SIZE_2D) + ReflectionTracingViewMin, OutTileData.ClosureIndex)
```

<a id="sym-923365"></a>

## GetReflectionTracingScreenCoordZOrder

Shaders/Private/Lumen/LumenReflectionCommon.ush, строка 202 · function

```
uint2 GetReflectionTracingScreenCoordZOrder(uint TileIndex,uint ThreadIndex,inout FReflectionTileData OutTileData)
```

AST · строки 202–207

```
204 Записывает в OutTileData значение UnpackTileData(ReflectionTracingTileData[TileIndex])
205 Объявляет — uint2 TileOffset = OutTileData.Coord;
206 Возвращает TileOffset * REFLECTION_THREADGROUP_SIZE_2D + ZOrder2D(ThreadIndex, log2(REFLECTION_THREADGROUP_SIZE_2D)) + ReflectionTracingViewMin
```

<a id="sym-923366"></a>

## PackTraceMaterialId

Shaders/Private/Lumen/LumenReflectionCommon.ush, строка 218 · function

```
uint PackTraceMaterialId(bool bNeedsHitLightingPass,uint MaterialShaderIndex)
```

AST · строки 218–223

```
220 Объявляет — uint PackedMaterialId = MaterialShaderIndex & 0x7FFF;
221 Обновляет PackedMaterialId операцией |= с bNeedsHitLightingPass ? 0x8000 : false
222 Возвращает PackedMaterialId
```

<a id="sym-923367"></a>

## UnpackTraceMaterialId

Shaders/Private/Lumen/LumenReflectionCommon.ush, строка 225 · function

```
FTraceMaterialId UnpackTraceMaterialId(uint PackedMaterialId)
```

AST · строки 225–231

```
227 Объявляет — FTraceMaterialId TraceMaterialId;
228 Записывает в TraceMaterialId.bNeedsHitLightingPass значение PackedMaterialId & 0x8000 ? true : false
229 Записывает в TraceMaterialId.MaterialId значение PackedMaterialId & 0x7FFF
230 Возвращает TraceMaterialId
```

<a id="sym-923368"></a>

## ApplySmoothBias

Shaders/Private/Lumen/LumenReflectionCommon.ush, строка 233 · function

```
float ApplySmoothBias(float Roughness)
```

AST · строки 233–246

```
235 Объявляет — float NewRoughness = Roughness;
237 Если (ReflectionSmoothBias > 0)
240   Объявляет — float X = saturate(Roughness / ReflectionSmoothBias);
241   Записывает в NewRoughness значение Roughness * X * X * (3.0 - 2.0 * X)
245 Возвращает ReflectionPass == 0 || ReflectionPass == 2 ? NewRoughness : 0.0f
```

<a id="sym-923369"></a>

## GetReflectionTracingCoord

Shaders/Private/Lumen/LumenReflectionCommon.ush, строка 258 · function

```
FReflectionTracingCoord GetReflectionTracingCoord(uint2 InReflectionTracingCoord,uint InClosureIndex)
```

AST · строки 258–265

```
260 Объявляет — FReflectionTracingCoord Out;
261 Записывает в Out.Coord значение InReflectionTracingCoord
262 Записывает в Out.ClosureIndex значение SUBSTRATE_GBUFFER_FORMAT == 1 && SUBSTRATE_MATERIAL_CLOSURE_COUNT > 1? InClosureIndex : 0u
263 Записывает в Out.CoordFlatten значение uint3(Out.Coord, Out.ClosureIndex)
264 Возвращает Out
```

<a id="sym-923370"></a>

## EncodeTraceTexel

Shaders/Private/Lumen/LumenReflectionCommon.ush, строка 267 · function

```
uint EncodeTraceTexel(uint2 ReflectionTracingCoord,uint InClosureIndex)
```

AST с фрагментами · строки 267–275

```
270 Возвращает PackTileCoord14bits(ReflectionTracingCoord)
271 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT == 1 && SUBSTRATE_MATERIAL_CLOSURE_COUNT > 1
274 Операция — ;
```

<a id="sym-923371"></a>

## DecodeTraceTexel

Shaders/Private/Lumen/LumenReflectionCommon.ush, строка 277 · function

```
FReflectionTracingCoord DecodeTraceTexel(uint TraceTexelData)
```

AST · строки 277–282

```
279 Объявляет — const uint2 TraceCoord = UnpackTileCoord14bits(TraceTexelData);
280 Объявляет — const uint ClosureIndex = BitFieldExtractU32(TraceTexelData, 4, 28);
281 Возвращает GetReflectionTracingCoord(TraceCoord, ClosureIndex)
```

<a id="sym-923372"></a>

## InternalGetLumenMaterialCoord_Reflection

Shaders/Private/Lumen/LumenReflectionCommon.ush, строка 284 · function

```
FLumenMaterialCoord InternalGetLumenMaterialCoord_Reflection(in uint2 SvPosition,FReflectionTileData InTileData,bool bForceClosureIndex,uint InForcedClosureIndex)
```

AST · строки 284–299

```
286 Объявляет — FLumenMaterialCoord Out = (FLumenMaterialCoord)0;
287 Записывает в Out.ClosureIndex значение SUBSTRATE_GBUFFER_FORMAT == 1 && SUBSTRATE_MATERIAL_CLOSURE_COUNT > 1? InTileData.ClosureIndex : 0
288 Записывает в Out.SvPosition значение SvPosition
289 Записывает в Out.SvPositionFlatten значение uint3(Out.SvPosition, Out.ClosureIndex)
291 Ветка препроцессора — #if SUBSTRATE_STOCHASTIC_LIGHTING_ALLOWED
292   Если (bForceClosureIndex)
294     Записывает в Out.ClosureIndex значение InForcedClosureIndex
295     Записывает в Out.SvPositionFlatten.z значение InForcedClosureIndex
298 Возвращает Out
```

<a id="sym-923373"></a>

## GetLumenMaterialCoord_Reflection

Shaders/Private/Lumen/LumenReflectionCommon.ush, строка 301 · function

```
FLumenMaterialCoord GetLumenMaterialCoord_Reflection(in uint2 SvPosition,FReflectionTileData InTileData,uint InForcedClosureIndex)
```

Возвращает результат InternalGetLumenMaterialCoord_Reflection с аргументами SvPosition, InTileData, Substrate.bStochasticLighting, InForcedClosureIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–304

```
303 Возвращает InternalGetLumenMaterialCoord_Reflection(SvPosition, InTileData, Substrate.bStochasticLighting, InForcedClosureIndex)
```

<a id="sym-923374"></a>

## GetLumenMaterialCoord_Reflection

Shaders/Private/Lumen/LumenReflectionCommon.ush, строка 306 · function

```
FLumenMaterialCoord GetLumenMaterialCoord_Reflection(in uint2 SvPosition,FReflectionTileData InTileData)
```

Возвращает результат InternalGetLumenMaterialCoord_Reflection с аргументами SvPosition, InTileData, false /*bAllowStochastic*/, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–309

```
308 Возвращает InternalGetLumenMaterialCoord_Reflection(SvPosition, InTileData, false /*bAllowStochastic*/, 0)
```

<a id="sym-923375"></a>

## ApplySmoothBias

Shaders/Private/Lumen/LumenReflectionCommon.ush, строка 311 · function

```
FLumenMaterialData ApplySmoothBias(FLumenMaterialData In,bool bTopLayerRoughness)
```

AST · строки 311–323

```
313 Объявляет — FLumenMaterialData Out = In;
314 Если (bTopLayerRoughness)
316   Записывает в Out.TopLayerRoughness значение ApplySmoothBias(In.TopLayerRoughness)
318 Иначе
320   Записывает в Out.Roughness значение ApplySmoothBias(In.Roughness)
322 Возвращает Out
```

<a id="sym-923376"></a>

## NeedRayTracedReflections

Shaders/Private/Lumen/LumenReflectionCommon.ush, строка 325 · function

```
bool NeedRayTracedReflections(float InRoughness,const FLumenMaterialData In)
```

AST · строки 325–343

```
327 Объявляет — bool bNeedReflections = false;
329 Если (ReflectionPass == 0)
331   Записывает в bNeedReflections значение IsValid(In) && NeedsLumenReflections(InRoughness, In.TopLayerRoughness, HasBackfaceDiffuse(In), IsClearCoat(In))
333 Иначе
333   Если (ReflectionPass == 1)
335     Записывает в bNeedReflections значение IsSingleLayerWater(In)
337   Иначе
339     Записывает в bNeedReflections значение IsFrontLayerTranslucency(In)
342 Возвращает bNeedReflections
```

<a id="sym-923377"></a>

## LumenRGBToYCoCgSafe

Shaders/Private/Lumen/LumenReflectionDenoiserCommon.ush, строка 7 · function

```
float3 LumenRGBToYCoCgSafe(float3 RGB)
```

AST · строки 7–10

```
9 Возвращает IsLightingValid(RGB) ? LumenRGBToYCoCg(RGB) : INVALID_LIGHTING
```

<a id="sym-923378"></a>

## RGBToDenoiserSpace

Shaders/Private/Lumen/LumenReflectionDenoiserCommon.ush, строка 14 · function

```
float3 RGBToDenoiserSpace(float3 V)
```

AST · строки 14–23

```
16 Если (IsLightingValid(V))
18   Объявляет — float Weight = 1.0f / (1.0f + Luminance(V) * ReflectionsDenoiserOneOverTonemapRange);
19   Записывает в V значение V * Weight
22 Возвращает V
```

<a id="sym-923379"></a>

## RGBAToDenoiserSpace

Shaders/Private/Lumen/LumenReflectionDenoiserCommon.ush, строка 25 · function

```
float4 RGBAToDenoiserSpace(float4 V)
```

AST · строки 25–29

```
27 Записывает в V.xyz значение RGBToDenoiserSpace(V.xyz)
28 Возвращает V
```

<a id="sym-923380"></a>

## DenoiserSpaceToRGB

Shaders/Private/Lumen/LumenReflectionDenoiserCommon.ush, строка 31 · function

```
float3 DenoiserSpaceToRGB(float3 V)
```

AST · строки 31–40

```
33 Если (IsLightingValid(V))
35   Объявляет — float InvWeight = 1.0f / (1.0f - Luminance(V) * ReflectionsDenoiserOneOverTonemapRange);
36   Записывает в V значение V * InvWeight
39 Возвращает V
```

<a id="sym-923381"></a>

## GetMaxFramesAccumulated

Shaders/Private/Lumen/LumenReflectionDenoiserCommon.ush, строка 42 · function

```
uint GetMaxFramesAccumulated(uint MaxFrames,float Roughness)
```

AST · строки 42–48

```
46 Записывает в MaxFrames значение lerp(2, MaxFrames, saturate(Roughness / 0.05f))
47 Возвращает MaxFrames
```

<a id="sym-923382"></a>

## PackNumFramesAccumulated

Shaders/Private/Lumen/LumenReflectionDenoiserCommon.ush, строка 51 · function

```
half PackNumFramesAccumulated(half X)
```

AST · строки 51–54

```
53 Возвращает X / 32.0
```

<a id="sym-923383"></a>

## UnpackNumFramesAccumulated

Shaders/Private/Lumen/LumenReflectionDenoiserCommon.ush, строка 56 · function

```
half UnpackNumFramesAccumulated(half X)
```

AST · строки 56–59

```
58 Возвращает X * 32.0
```

<a id="sym-923384"></a>

## TonemapLighting

Shaders/Private/Lumen/LumenReflectionDenoiserSpatial.usf, строка 32 · function

```
float3 TonemapLighting(float3 Lighting,float DisocclusionFactor)
```

AST · строки 32–36

```
35 Возвращает Lighting / (1.0f + DisocclusionFactor * Luminance(Lighting))
```

<a id="sym-923385"></a>

## InverseTonemapLighting

Shaders/Private/Lumen/LumenReflectionDenoiserSpatial.usf, строка 38 · function

```
float3 InverseTonemapLighting(float3 TonemappedLighting,float DisocclusionFactor)
```

AST · строки 38–41

```
40 Возвращает TonemappedLighting / (1.0f - DisocclusionFactor * Luminance(TonemappedLighting))
```

<a id="sym-923386"></a>

## IsLightingValidForDenoiser

Shaders/Private/Lumen/LumenReflectionDenoiserSpatial.usf, строка 44 · function

```
bool IsLightingValidForDenoiser(float3 In)
```

AST · строки 44–51

```
46 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1
47   Возвращает all(In < INVALID_LIGHTING)
48   Ветка препроцессора — #else
49     Возвращает IsLightingValid(In)
```

<a id="sym-923387"></a>

## Newline

Shaders/Private/Lumen/LumenReflectionDenoiserSpatial.usf, строка 157 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 157–157

```
157 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923388"></a>

## Print

Shaders/Private/Lumen/LumenReflectionDenoiserSpatial.usf, строка 159 · prototype

```
Print(Context,KernelRadiusInPixels)
```

Вхождение вызова · строки 159–159

```
159 В теле другой функции вызывается Print(Context, KernelRadiusInPixels). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923389"></a>

## Newline

Shaders/Private/Lumen/LumenReflectionDenoiserSpatial.usf, строка 160 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 160–160

```
160 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923390"></a>

## Print

Shaders/Private/Lumen/LumenReflectionDenoiserSpatial.usf, строка 162 · prototype

```
Print(Context,CenterSpecularStdDev)
```

Вхождение вызова · строки 162–162

```
162 В теле другой функции вызывается Print(Context, CenterSpecularStdDev). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923391"></a>

## Newline

Shaders/Private/Lumen/LumenReflectionDenoiserSpatial.usf, строка 163 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 163–163

```
163 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923392"></a>

## Print

Shaders/Private/Lumen/LumenReflectionDenoiserSpatial.usf, строка 165 · prototype

```
Print(Context,DisocclusionFactor)
```

Вхождение вызова · строки 165–165

```
165 В теле другой функции вызывается Print(Context, DisocclusionFactor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923393"></a>

## Newline

Shaders/Private/Lumen/LumenReflectionDenoiserSpatial.usf, строка 166 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 166–166

```
166 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923394"></a>

## Print

Shaders/Private/Lumen/LumenReflectionDenoiserSpatial.usf, строка 167 · prototype

```
Print(Context,SpecularLighting)
```

Вхождение вызова · строки 167–167

```
167 В теле другой функции вызывается Print(Context, SpecularLighting). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923395"></a>

## Newline

Shaders/Private/Lumen/LumenReflectionDenoiserSpatial.usf, строка 168 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 168–168

```
168 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923396"></a>

## AddTextBackground

Shaders/Private/Lumen/LumenReflectionDenoiserSpatial.usf, строка 172 · prototype

```
AddTextBackground(Context,FontBackground)
```

Вхождение вызова · строки 172–172

```
172 В теле другой функции вызывается AddTextBackground(Context, FontBackground). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923397"></a>

## PackLighting

Shaders/Private/Lumen/LumenReflectionDenoiserTemporal.usf, строка 50 · function

```
uint2 PackLighting(float4 V)
```

AST · строки 50–56

```
52 Объявляет — uint2 Packed = 0;
53 Записывает в Packed.x значение f32tof16(V.x) | (f32tof16(V.y) << 16)
54 Записывает в Packed.y значение f32tof16(V.z) | (f32tof16(V.w) << 16)
55 Возвращает Packed
```

<a id="sym-923398"></a>

## UnpackLighting

Shaders/Private/Lumen/LumenReflectionDenoiserTemporal.usf, строка 58 · function

```
float4 UnpackLighting(uint2 Packed)
```

AST · строки 58–66

```
60 Объявляет — float4 Lighting;
61 Записывает в Lighting.x значение f16tof32(Packed.x & 0xFFFF)
62 Записывает в Lighting.y значение f16tof32(Packed.x >> 16)
63 Записывает в Lighting.z значение f16tof32(Packed.y & 0xFFFF)
64 Записывает в Lighting.w значение f16tof32(Packed.y >> 16)
65 Возвращает Lighting
```

<a id="sym-923399"></a>

## GetNeighborhood

Shaders/Private/Lumen/LumenReflectionDenoiserTemporal.usf, строка 73 · function

```
FNeighborhood GetNeighborhood(uint2 LocalCoord,float3 CenterSample,float CenterSampleSceneDepth,inout FDebug Debug)
```

AST · строки 73–111

```
75 Записывает в CenterSample значение LumenRGBToYCoCg(CenterSample)
77 Объявляет — float WeightSum = 1.0f;
78 Объявляет — float3 SampleSum = CenterSample;
79 Объявляет — float3 SampleSqSum = Pow2(CenterSample);
81 Объявляет — const int KernelSize = 2;
82 Цикл — for (int NeigborOffsetY = -KernelSize; NeigborOffsetY <= KernelSize; ++NeigborOffsetY)
84   Цикл — for (int NeigborOffsetX = -KernelSize; NeigborOffsetX <= KernelSize; ++NeigborOffsetX)
86     Объявляет — const bool bCenter = NeigborOffsetX == 0 && NeigborOffsetY == 0;
87     Объявляет — const bool bCorner = abs(NeigborOffsetX) == KernelSize && abs(NeigborOffsetY) == KernelSize;
91     Если (!bCenter && !bCorner)
93       Объявляет — float4 NeighborSample = UnpackLighting(SharedResolvedSpecularYCoCg[SHARED_TILE_BORDER + LocalCoord.x + NeigborOffsetX][SHARED_TILE_BORDER + LocalCoord.y + NeigborOffsetY]);
95       Обновляет SampleSum операцией += с NeighborSample.xyz
96       Обновляет SampleSqSum операцией += с Pow2(NeighborSample.xyz)
97       Обновляет WeightSum операцией += с NeighborSample.w
102 Объявляет — float3 M1 = SampleSum / WeightSum;
103 Объявляет — float3 M2 = SampleSqSum / WeightSum;
104 Объявляет — float3 Variance = max(M2 - Pow2(M1), 0.0f);
105 Объявляет — float3 StdDev = sqrt(Variance);
107 Объявляет — FNeighborhood Neighborhood = (FNeighborhood)0;
108 Записывает в Neighborhood.Center значение M1
109 Записывает в Neighborhood.Extent значение TemporalNeighborhoodClampScale * StdDev
110 Возвращает Neighborhood
```

<a id="sym-923400"></a>

## DepthPlaneWeight

Shaders/Private/Lumen/LumenReflectionDenoiserTemporal.usf, строка 126 · function

```
float DepthPlaneWeight(float3 HistoryTranslatedWorldPosition,float3 SceneWorldNormal,float3 TranslatedWorldPosition,float DisocclusionDistanceThreshold)
```

AST · строки 126–130

```
128 Объявляет — float PlaneDistance = abs(dot(TranslatedWorldPosition - HistoryTranslatedWorldPosition, SceneWorldNormal));
129 Возвращает PlaneDistance > DisocclusionDistanceThreshold ? 0.0f : 1.0f
```

<a id="sym-923401"></a>

## GetLightingHistory

Shaders/Private/Lumen/LumenReflectionDenoiserTemporal.usf, строка 132 · function

```
FLightingHistory GetLightingHistory(float2 ScreenPosition,uint ClosureIndex,float DeviceZ,float ReflectionHitDeviceZ,float4 EncodedVelocity,bool bFromReflectHit,float3 TranslatedWorldPosition,float3 SceneWorldNormal,float SceneRoughness,float Noise,inout FDebug Debug)
```

AST · строки 132–275

```
134 Объявляет — FLightingHistory History;
136 Объявляет — float3 HistoryScreenPosition;
137 Если (bFromReflectHit)
139   Записывает в HistoryScreenPosition значение GetHistoryScreenPosition(ScreenPosition, DeviceZ, ReflectionHitDeviceZ, EncodedVelocity)
141 Иначе
143   Записывает в HistoryScreenPosition значение GetHistoryScreenPosition(ScreenPosition, DeviceZ, DeviceZ, EncodedVelocity)
146 Объявляет — float2 HistoryScreenUV = HistoryScreenPosition.xy * HistoryScreenPositionScaleBias.xy + HistoryScreenPositionScaleBias.wz;
148 Записывает в History.bValid значение all(HistoryScreenUV >= HistoryUVMinMax.xy) && all(HistoryScreenUV <= HistoryUVMinMax.zw)
149 Записывает в History.Specular значение 0.0f
150 Записывает в History.SpecularSecondMoment значение 0.0f
151 Записывает в History.ScreenUV значение HistoryScreenUV
152 Записывает в History.GatherUV значение 0.0f
153 Записывает в History.GatherWeights значение 0.0f
155 Если (History.bValid)
157   Записывает в HistoryScreenUV значение clamp(HistoryScreenUV, HistoryGatherUVMinMax.xy, HistoryGatherUVMinMax.zw)
158   Объявляет — uint2 HistoryScreenCoord = floor(HistoryScreenUV * HistoryBufferSizeAndInvSize.xy - 0.5f);
159   Объявляет — float2 HistoryBilinearWeights = frac(HistoryScreenUV * HistoryBufferSizeAndInvSize.xy - 0.5f);
161   Объявляет — float3 HistoryGatherUV;
162   Записывает в HistoryGatherUV.xy значение (HistoryScreenCoord + 1.0f) * HistoryBufferSizeAndInvSize.zw
163   Записывает в HistoryGatherUV.z значение (ClosureIndex + 0.5f) * InvSubstrateMaxClosureCount
165   Объявляет — float4 HistoryWeights = float4( (1 - HistoryBilinearWeights.y) * (1 - HistoryBilinearWeights.x), (1 - HistoryBilinearWeights.y) * HistoryBilinearWeights.x, HistoryBilinearWeights.y * (1 - HistoryBilinearWeights.x), HistoryBilinearWeights.y * HistoryBilinearWeights.x);
171   Объявляет — float4 HistorySampleSceneDepth4 = SceneDepthHistory.GatherRed(GlobalPointClampedSampler, HistoryGatherUV.xy).wzxy;
172   Записывает в HistorySampleSceneDepth4.x значение ConvertFromDeviceZ(HistorySampleSceneDepth4.x)
173   Записывает в HistorySampleSceneDepth4.y значение ConvertFromDeviceZ(HistorySampleSceneDepth4.y)
174   Записывает в HistorySampleSceneDepth4.z значение ConvertFromDeviceZ(HistorySampleSceneDepth4.z)
175   Записывает в HistorySampleSceneDepth4.w значение ConvertFromDeviceZ(HistorySampleSceneDepth4.w)
177   Объявляет — float ReprojectedSceneDepth = ConvertFromDeviceZ(HistoryScreenPosition.z);
178   Объявляет — float DisocclusionDistanceThreshold = HistoryDistanceThreshold * lerp(0.5f, 1.5f, Noise);
180   Если (bFromReflectHit)
183     Операция — #define REFLECT_HIT_DEPTH_TEST 0
184     Ветка препроцессора — #if REFLECT_HIT_DEPTH_TEST
185       Объявляет — float3 HistoryTranslatedWorldPosition00 = GetPrevTranslatedWorldPosition(HistoryScreenPosition.xy, HistorySampleSceneDepth4.x);
186       Объявляет — float3 HistoryTranslatedWorldPosition10 = GetPrevTranslatedWorldPosition(HistoryScreenPosition.xy, HistorySampleSceneDepth4.y);
187       Объявляет — float3 HistoryTranslatedWorldPosition01 = GetPrevTranslatedWorldPosition(HistoryScreenPosition.xy, HistorySampleSceneDepth4.z);
188       Объявляет — float3 HistoryTranslatedWorldPosition11 = GetPrevTranslatedWorldPosition(HistoryScreenPosition.xy, HistorySampleSceneDepth4.w);
190       Объявляет — float4 DepthWeights;
191       Записывает в DepthWeights.x значение DepthPlaneWeight(HistoryTranslatedWorldPosition00, SceneWorldNormal, TranslatedWorldPosition, DisocclusionDistanceThreshold)
192       Записывает в DepthWeights.y значение DepthPlaneWeight(HistoryTranslatedWorldPosition10, SceneWorldNormal, TranslatedWorldPosition, DisocclusionDistanceThreshold)
193       Записывает в DepthWeights.z значение DepthPlaneWeight(HistoryTranslatedWorldPosition01, SceneWorldNormal, TranslatedWorldPosition, DisocclusionDistanceThreshold)
194       Записывает в DepthWeights.w значение DepthPlaneWeight(HistoryTranslatedWorldPosition11, SceneWorldNormal, TranslatedWorldPosition, DisocclusionDistanceThreshold)
196       Обновляет HistoryWeights операцией *= с DepthWeights
198       Ветка препроцессора — #if PERMUTATION_DEBUG
199         Если (Debug.bActive)
201           Вызывает Newline(Debug.Context)
202           Вызывает Print(Debug.Context, TEXT("DisocclusionDistanceThreshold: "))
203           Вызывает Print(Debug.Context, DisocclusionDistanceThreshold)
204           Вызывает Newline(Debug.Context)
205           Вызывает Print(Debug.Context, TEXT("DepthWeights: "))
206           Вызывает Print(Debug.Context, DepthWeights)
211   Иначе
211     Если (!bFromReflectHit)
214       Операция — #define EXPAND_HISTORY_DISTANCE_THRESHOLD_FOR_JITTER 1
215       Ветка препроцессора — #if EXPAND_HISTORY_DISTANCE_THRESHOLD_FOR_JITTER
217         Объявляет — const float3 V = normalize(-TranslatedWorldPosition);
220         Обновляет DisocclusionDistanceThreshold операцией /= с clamp(saturate(dot(V, SceneWorldNormal)), 0.1f, 1.0f)
224       Объявляет — const float4 DistanceToHistoryValue = abs(HistorySampleSceneDepth4 - ReprojectedSceneDepth);
225       Объявляет — float4 DepthWeights = select(DistanceToHistoryValue >= ReprojectedSceneDepth * DisocclusionDistanceThreshold, 0.0f, 1.0f);
227       Обновляет HistoryWeights операцией *= с DepthWeights
230   Записывает в History.bValid значение any(HistoryWeights > 0.01f)
231   Если (History.bValid)
233     Объявляет — float4 R4 = SpecularHistoryTexture.GatherRed(GlobalPointClampedSampler, HistoryGatherUV).wzxy;
234     Объявляет — float4 G4 = SpecularHistoryTexture.GatherGreen(GlobalPointClampedSampler, HistoryGatherUV).wzxy;
235     Объявляет — float4 B4 = SpecularHistoryTexture.GatherBlue(GlobalPointClampedSampler, HistoryGatherUV).wzxy;
236     Объявляет — float4 A4 = SpecularHistoryTexture.GatherAlpha(GlobalPointClampedSampler, HistoryGatherUV).wzxy;
238     Объявляет — float4 SpecularHistory00 = RGBAToDenoiserSpace(float4(R4.x, G4.x, B4.x, A4.x));
239     Объявляет — float4 SpecularHistory10 = RGBAToDenoiserSpace(float4(R4.y, G4.y, B4.y, A4.y));
240     Объявляет — float4 SpecularHistory01 = RGBAToDenoiserSpace(float4(R4.z, G4.z, B4.z, A4.z));
241     Объявляет — float4 SpecularHistory11 = RGBAToDenoiserSpace(float4(R4.w, G4.w, B4.w, A4.w));
243     Записывает в HistoryWeights.x значение IsLightingValid(SpecularHistory00.xyz) ? HistoryWeights.x : 0.0f
244     Записывает в HistoryWeights.y значение IsLightingValid(SpecularHistory10.xyz) ? HistoryWeights.y : 0.0f
245     Записывает в HistoryWeights.z значение IsLightingValid(SpecularHistory01.xyz) ? HistoryWeights.z : 0.0f
246     Записывает в HistoryWeights.w значение IsLightingValid(SpecularHistory11.xyz) ? HistoryWeights.w : 0.0f
248     Записывает в History.bValid значение any(HistoryWeights > 0.01f)
249     Если (History.bValid)
251       Объявляет — float4 SpecularAndSecondMomentHistory = 0.0f;
252       Обновляет SpecularAndSecondMomentHistory операцией += с SpecularHistory00 * HistoryWeights.x
253       Обновляет SpecularAndSecondMomentHistory операцией += с SpecularHistory10 * HistoryWeights.y
254       Обновляет SpecularAndSecondMomentHistory операцией += с SpecularHistory01 * HistoryWeights.z
255       Обновляет SpecularAndSecondMomentHistory операцией += с SpecularHistory11 * HistoryWeights.w
256       Записывает в SpecularAndSecondMomentHistory значение SpecularAndSecondMomentHistory / dot(HistoryWeights, 1.0f)
259       Обновляет SpecularAndSecondMomentHistory.xyz операцией *= с PrevSceneColorPreExposureCorrection
260       Обновляет SpecularAndSecondMomentHistory.w операцией *= с Pow2(PrevSceneColorPreExposureCorrection)
262       Записывает в History.GatherUV значение HistoryGatherUV
263       Записывает в History.GatherWeights значение HistoryWeights
265       Записывает в History.Specular значение SpecularAndSecondMomentHistory.xyz
266       Записывает в History.SpecularSecondMoment значение SpecularAndSecondMomentHistory.w
268       Объявляет — float4 NumFramesAccumulated4 = NumFramesAccumulatedHistoryTexture.GatherRed(GlobalPointClampedSampler, HistoryGatherUV).wzxy;
269       Записывает в History.NumFramesAccumulated значение UnpackNumFramesAccumulated(dot(NumFramesAccumulated4, HistoryWeights)) / dot(HistoryWeights, 1.0)
274 Возвращает History
```

<a id="sym-923402"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenReflectionDenoiserTemporal.usf, строка 323 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923403"></a>

## FLumenReflectionHardwareRayTracingIndirectArgsCS

Shaders/Private/Lumen/LumenReflectionHardwareRayTracing.usf, строка 48 · function

```
[numthreads (1,1,1)]void FLumenReflectionHardwareRayTracingIndirectArgsCS()
```

AST · строки 48–51

```
50 Вызывает WriteDispatchIndirectArgs(RWHardwareRayTracingIndirectArgs, 0, (CompactedTraceTexelAllocator[0] + OutputThreadGroupSize.x - 1) / OutputThreadGroupSize.x, 1, 1)
```

<a id="sym-923404"></a>

## LUMEN_HARDWARE_RAY_TRACING_ENTRY

Shaders/Private/Lumen/LumenReflectionHardwareRayTracing.usf, строка 99 · function

```
LUMEN_HARDWARE_RAY_TRACING_ENTRY(LumenReflectionHardwareRayTracing)
```

AST с фрагментами · строки 99–422

```
101 Объявляет — uint ThreadIndex = DispatchThreadIndex.x;
102 Объявляет — uint GroupIndex = DispatchThreadIndex.y;
103 Объявляет — uint DispatchThreadId = GroupIndex * THREADGROUP_SIZE_1D + ThreadIndex;
105 Если (DispatchThreadId < CompactedTraceTexelAllocator[0])
107   Объявляет — const FReflectionTracingCoord ReflectionTracingCoord = DecodeTraceTexel(CompactedTraceTexelData[DispatchThreadId]);
109   Объявляет — bool bUnused;
110   Объявляет — float TraceHitDistance = DecodeRayDistance(RWTraceHit[ReflectionTracingCoord.CoordFlatten], bUnused);
112   Объявляет — float2 ScreenUV = GetScreenUVFromReflectionTracingCoord(ReflectionTracingCoord.Coord);
113   Объявляет — float2 ScreenCoord = ScreenUV * View.BufferSizeAndInvSize.xy;
114   Объявляет — uint LinearCoord = ScreenCoord.y * View.BufferSizeAndInvSize.x + ScreenCoord.x;
116   Объявляет — float SceneDepth = DownsampledDepth.Load(int4(ReflectionTracingCoord.CoordFlatten, 0)).x;
117   Объявляет — float3 TranslatedWorldPosition = GetTranslatedWorldPositionFromScreenUV(ScreenUV, SceneDepth);
118   Объявляет — const float3 WorldNormal = ReadMaterialData(uint2(ScreenCoord)).WorldNormal;
119   Объявляет — FRayData RayData = GetRayData(ReflectionTracingCoord.CoordFlatten);
120   Объявляет — const bool bIsFirstPerson = RayData.bIsFirstPersonPixel;
122   Объявляет — float ClippedNearFieldMaxTraceDistance = ClipAndDitherNearFieldMaxTraceDistance( TranslatedWorldPosition, RayData.Direction, ReflectionTracingCoord.Coord, NearFieldSceneRadius, NearFieldMaxTraceDistance, NearFieldMaxTraceDistanceDitherScale);
130   Объявляет — float TraceMaxDistance = ClippedNearFieldMaxTraceDistance;
131   Ветка препроцессора — #if DIM_RADIANCE_CACHE
133     Записывает в TraceMaxDistance значение min(TraceMaxDistance, RayData.RadianceCacheMaxTraceDistance)
136   Ветка препроцессора — #if RAY_TRACING_PASS == RAY_TRACING_PASS_FAR_FIELD
138     Записывает в TraceMaxDistance значение max(TraceMaxDistance, FarFieldMaxTraceDistance)
141   Ветка препроцессора — #if RAY_TRACING_PASS == RAY_TRACING_PASS_HIT_LIGHTING
143     Если (TraceHitDistance > ClippedNearFieldMaxTraceDistance)
145       Записывает в TraceMaxDistance значение max(TraceMaxDistance, FarFieldMaxTraceDistance)
149     Записывает в TraceHitDistance значение max(TraceHitDistance - 0.001f, 0.0f)
153   Объявляет — float RayBias = (RAY_TRACING_PASS == RAY_TRACING_PASS_FAR_FIELD) ? FarFieldBias : RayTracingBias;
155   Объявляет — FRayDesc Ray;
156   Записывает в Ray.Origin значение TranslatedWorldPosition
157   Записывает в Ray.Direction значение RayData.Direction
158   Записывает в Ray.TMin значение max(TraceHitDistance, RayBias)
159   Записывает в Ray.TMax значение max(TraceMaxDistance, RayBias)
162   Если (Ray.TMin < Ray.TMax)
164     Записывает в Ray.TMin значение max(Ray.TMin - PullbackBias, RayBias)
168   Если (RayTracingNormalBias > 0.0f)
170     Обновляет Ray.Origin операцией += с WorldNormal * saturate(dot(WorldNormal, Ray.Direction)) * RayTracingNormalBias
173   Объявляет — FRayCone RayCone = (FRayCone)0;
174   Записывает в RayCone.SpreadAngle значение View.EyeToPixelSpreadAngle
175   Записывает в RayCone значение PropagateRayCone(RayCone, RayData.ConeHalfAngle, SceneDepth)
177   Объявляет — FRayTracedLightingContext Context = CreateRayTracedLightingContext( RayCone, ReflectionTracingCoord.Coord, LinearCoord, /*CullingMode*/ RAY_FLAG_CULL_BACK_FACING_TRIANGLES, MaxTraversalIterations, MeshSectionVisibilityTest != 0);
185   Записывает в Context.InstanceMask значение RAY_TRACING_MASK_OPAQUE_REFLECTION
186   Записывает в Context.bHiResSurface значение UseHighResSurface != 0
187   Записывает в Context.MaxReflectionBounces значение MaxReflectionBounces
188   Записывает в Context.bUseBookmark значение true
190   Ветка препроцессора — #if RECURSIVE_REFRACTION_TRACES
191     Записывает в Context.MaxRefractionBounces значение MaxRefractionBounces
192     Обновляет Context.InstanceMask операцией |= с RAY_TRACING_MASK_TRANSLUCENT
196   Ветка препроцессора — #if HAS_FIRST_PERSON_GBUFFER_BIT
199     Если (!bIsFirstPerson)
201       Обновляет Context.InstanceMask операцией |= с RAY_TRACING_MASK_OPAQUE_FP_WORLD_SPACE
205   Объявляет — FRayTracedLightingResult Result = CreateRayTracedLightingResult(Ray);
206   Если (Ray.TMin < Ray.TMax)
208     Ветка препроцессора — #if LUMEN_HARDWARE_INLINE_RAYTRACING
210       Записывает в Context.HitGroupData значение HitGroupData
211       Записывает в Context.RayTracingSceneMetadata значение RayTracingSceneMetadata
212       Записывает в Context.RWInstanceHitCountBuffer значение RWInstanceHitCountBuffer
216     Ветка препроцессора — #if RAY_TRACING_PASS == RAY_TRACING_PASS_HIT_LIGHTING
218       Объявляет — FLumenRayHitBookmark RayHitBookmark;
219       Записывает в RayHitBookmark.PackedData значение TraceBookmark[ReflectionTracingCoord.CoordFlatten].xy
221       Если (TraceHitDistance > ClippedNearFieldMaxTraceDistance)
223         Записывает в Context.bIsFarFieldRay значение true
226       Записывает в Context.bHitLightingDirectLighting значение HitLightingDirectLighting != 0
227       Записывает в Context.bHitLightingSkylight значение HitLightingSkylight != 0
228       Записывает в Context.bUseReflectionCaptures значение UseReflectionCaptures != 0
229       Записывает в Context.bForceOpaque значение HitLightingForceOpaque
230       Записывает в Context.HitLightingShadowMode значение HitLightingShadowMode
231       Записывает в Context.HitLightingShadowTranslucencyMode значение HitLightingShadowTranslucencyMode
232       Записывает в Context.HitLightingShadowMaxTraceDistance значение NearFieldMaxTraceDistance
234       Записывает в Result значение TraceAndCalculateRayTracedLighting(TLAS, FarFieldTLAS, Ray, Context, RayHitBookmark)
236       Ветка препроцессора — #elif RAY_TRACING_PASS == RAY_TRACING_PASS_DEFAULT
238         Записывает в Result значение TraceSurfaceCacheRay(TLAS, Ray, Context)
240         Ветка препроцессора — #elif RAY_TRACING_PASS == RAY_TRACING_PASS_FAR_FIELD
242           Записывает в Result значение TraceSurfaceCacheFarFieldRay(FarFieldTLAS, Ray, Context)
247   Объявляет — FConeTraceResult TraceResult;
248   Записывает в TraceResult.Lighting значение Result.Radiance
249   Записывает в TraceResult.Transparency значение 1
250   Записывает в TraceResult.OpaqueHitDistance значение Result.TraceHitDistance
251   Записывает в TraceResult.GeometryWorldNormal значение Result.GeometryWorldNormal
254   Ветка препроцессора — #if DIM_HAIRSTRANDS_VOXEL && RAY_TRACING_PASS != RAY_TRACING_PASS_FAR_FIELD
255     Если (Ray.TMin < Ray.TMax)
257       Объявляет — float HairTraceDistance = min(Ray.TMax, TraceResult.OpaqueHitDistance);
259       Объявляет — bool bHairHit;
260       Объявляет — float HairTransparency;
261       Объявляет — float HairHitT;
263       Вызывает TraceHairVoxels( ReflectionTracingCoord.Coord, SceneDepth, // Use (Translated)WorldPosition instead of SamplePosition, as the bias is too strong otherwise. This is not an issue as // the voxel structure does not cause any self shadowing issue TranslatedWorldPosition, RayData.Direction, HairTraceDistance, true, bHairHit, HairTransparency, HairHitT)
276       Если (bHairHit && HairHitT < HairTraceDistance)
278         Обновляет TraceResult.Lighting операцией *= с HairTransparency
279         Обновляет TraceResult.Transparency операцией *= с HairTransparency
280         Записывает в TraceResult.OpaqueHitDistance значение min(HairHitT, TraceResult.OpaqueHitDistance)
285   Объявляет — bool bNeedsHitLightingPass = false;
286   Объявляет — bool bNeedsFog = true;
287   Ветка препроцессора — #if RAY_TRACING_PASS == RAY_TRACING_PASS_DEFAULT || RAY_TRACING_PASS == RAY_TRACING_PASS_FAR_FIELD
289     Если (Result.bIsHit && (HitLightingForceEnabled != 0 || !Result.bIsRadianceCompleted))
291       Записывает в bNeedsHitLightingPass значение true
294     Если (Result.bIsHit && SampleSceneColor > 0)
296       Объявляет — float3 HitTranslatedWorldPosition = Ray.Origin + Ray.Direction * TraceResult.OpaqueHitDistance;
297       Если (SampleSceneColorAtHit(HitTranslatedWorldPosition, TraceResult.GeometryWorldNormal, ReflectionTracingCoord.Coord, RelativeDepthThickness, TraceResult.Lighting))
299         Записывает в bNeedsHitLightingPass значение false
300         Записывает в bNeedsFog значение false
306   Ветка препроцессора — #if DISTANT_SCREEN_TRACES
308     Если (!Result.bIsHit)
310       Объявляет — float3 TranslatedDistantRayOrigin = Ray.Origin;
311       Объявляет — float MaxTraceDistanceForDistantScreenTrace = DistantScreenTraceMaxTraceDistance;
314       Объявляет — float2 RaySphereHit = RayIntersectSphere(TranslatedDistantRayOrigin, RayData.Direction, float4(View.TranslatedWorldCameraOrigin, DistantScreenTracesStartDistance));
315       Если (RaySphereHit.x < 0 && RaySphereHit.y > 0)
319         Записывает в RaySphereHit.y значение max((32.f / 31.f) * RaySphereHit.y - (1.f / 31.f) * MaxTraceDistanceForDistantScreenTrace, 0)
321         Обновляет TranslatedDistantRayOrigin операцией += с RaySphereHit.y * RayData.Direction
322         Обновляет MaxTraceDistanceForDistantScreenTrace операцией -= с RaySphereHit.y
325       Если (MaxTraceDistanceForDistantScreenTrace > 0)
327         Объявляет — float4 StartRayClip = mul(float4(TranslatedDistantRayOrigin, 1.0), View.TranslatedWorldToClip);
331         Если (StartRayClip.w >= 0.0 && all(-StartRayClip.ww <= StartRayClip.xy) && all(StartRayClip.xy <= StartRayClip.ww))
334           Объявляет — float StartRayDeviceZ = StartRayClip.z / StartRayClip.w;
335           Объявляет — float DistantTracingSceneDepth = ConvertFromDeviceZ(StartRayDeviceZ);
337           Вызывает DistantScreenTrace( ReflectionTracingCoord.Coord + 0.5f, HZBUvFactorAndInvFactor, TranslatedDistantRayOrigin, RayData.Direction, MaxTraceDistanceForDistantScreenTrace, DistantTracingSceneDepth, Result.bIsHit, TraceResult.Lighting)
347           Записывает в bNeedsFog значение !Result.bIsHit
354   Ветка препроцессора — #if DIM_RADIANCE_CACHE
357     Если (!Result.bIsHit && RayData.bUseRadianceCache)
359       Объявляет — float RandomScalarForStochasticIterpolation = BlueNoiseScalar(ReflectionTracingCoord.Coord, ReflectionsStateFrameIndex);
361       Объявляет — FRadianceCacheCoverage Coverage = GetRadianceCacheCoverage(TranslatedWorldPosition, RayData.Direction, InterleavedGradientNoise(ReflectionTracingCoord.Coord, ReflectionsStateFrameIndexMod8));
363       Вызывает SampleRadianceCacheAndApply(Coverage, TranslatedWorldPosition, RayData.Direction, RayData.ConeHalfAngle, RandomScalarForStochasticIterpolation, TraceResult.Lighting, TraceResult.Transparency)
364       Записывает в Result.bIsHit значение true
365       Записывает в bNeedsHitLightingPass значение false
370   Если ((ApplySkyLight != 0) && !Result.bIsHit)
372     Вызывает ApplySkylightToTraceResult(RayData.Direction, TraceResult)
375   Обновляет TraceResult.Lighting операцией += с GetSkylightLeakingForReflections(Ray.Direction, TraceResult.GeometryWorldNormal, TraceResult.OpaqueHitDistance)
376   Обновляет TraceResult.Lighting операцией *= с View.PreExposure
378   Объявляет — float MaxLighting = max3(TraceResult.Lighting.x, TraceResult.Lighting.y, TraceResult.Lighting.z);
380   Если (bNeedsFog && SampleHeightFog > 0)
382     Записывает в TraceResult.Lighting.rgb значение GetFogOnLuminance(TraceResult.Lighting.rgb, TranslatedWorldPosition, Ray.Direction, TraceResult.OpaqueHitDistance, Result.bIsHit)
385   Если (MaxLighting > MaxRayIntensity)
387     Обновляет TraceResult.Lighting операцией *= с MaxRayIntensity / MaxLighting
390   Ветка препроцессора — #if DEBUG_VISUALIZE_TRACE_TYPES
391     Записывает в TraceResult.Lighting значение float3(0, 0, .5f) * View.PreExposure
394   Записывает в RWTraceRadiance[ReflectionTracingCoord.CoordFlatten] значение MakeFinite(TraceResult.Lighting)
395   Записывает в RWTraceHit[ReflectionTracingCoord.CoordFlatten] значение EncodeRayDistance(TraceResult.OpaqueHitDistance, Result.bIsHit)
397   Ветка препроцессора — #if WRITE_DATA_FOR_HIT_LIGHTING_PASS
399     Записывает в RWTraceMaterialId[ReflectionTracingCoord.CoordFlatten] значение PackTraceMaterialId(bNeedsHitLightingPass, Result.MaterialShaderIndex)
400     Записывает в RWTraceBookmark[ReflectionTracingCoord.CoordFlatten] значение Result.Bookmark.PackedData
404   Операция — #define DEBUG_SUPPORT_VISUALIZE_TRACE_COHERENCY 0
405   Ветка препроцессора — #if DEBUG_SUPPORT_VISUALIZE_TRACE_COHERENCY
407     Если (VisualizeTraceCoherency != 0)
409       Объявляет — uint DebugGroupIndex = 10240;
411       Объявляет — int DebugTraceIndex = (int)RayIndex - (int)DebugGroupIndex * 32;
413       Если (DebugTraceIndex >= 0 && DebugTraceIndex < 32)
415         Объявляет — float3 WorldPosition = TranslatedWorldPosition - DFHackToFloat(PrimaryView.PreViewTranslation);
416         Вызывает WriteTraceForVisualization(DebugTraceIndex, WorldPosition, RayData.Direction, TraceResult.OpaqueHitDistance, / *TraceResult.Lighting* /float3(1, 0, 0))
```

<a id="sym-923405"></a>

## IsValidDownsampledCoord

Shaders/Private/Lumen/LumenReflectionResolve.usf, строка 36 · function

```
bool IsValidDownsampledCoord(uint2 DownsampledScreenCoord)
```

Возвращает результат all с аргументами DownsampledScreenCoord - ReflectionTracingViewMin < ReflectionTracingViewSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает all(DownsampledScreenCoord - ReflectionTracingViewMin < ReflectionTracingViewSize)
```

<a id="sym-923406"></a>

## InitReflectionLighting

Shaders/Private/Lumen/LumenReflectionResolve.usf, строка 48 · function

```
FReflectionLighting InitReflectionLighting(float3 InitLighting=0.f)
```

AST · строки 48–55

```
50 Объявляет — FReflectionLighting Out;
51 Записывает в Out.Lighting значение InitLighting
52 Записывает в Out.WeightSum значение 0.0f
53 Записывает в Out.MinRayHitT значение FLOAT_32_MAX
54 Возвращает Out
```

<a id="sym-923407"></a>

## GetSampleWeight

Shaders/Private/Lumen/LumenReflectionResolve.usf, строка 58 · function

```
float GetSampleWeight(float3 RayDir,float RayPDF,const float3x3 TangentBasis,float3 V,bool bHasAnisotropy,float a2,float2 ax_ay)
```

AST · строки 58–73

```
60 Объявляет — float3 H = mul(TangentBasis, normalize(V + RayDir));
62 Объявляет — float SampleNDF = 1.0f;
63 Если (bHasAnisotropy)
65   Записывает в SampleNDF значение D_GGXaniso(ax_ay.x, ax_ay.y, H.z, H.x, H.y)
67 Иначе
69   Записывает в SampleNDF значение D_GGX(a2, H.z)
72 Возвращает SampleNDF / RayPDF
```

<a id="sym-923408"></a>

## Newline

Shaders/Private/Lumen/LumenReflectionResolve.usf, строка 96 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 96–96

```
96 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923409"></a>

## Newline

Shaders/Private/Lumen/LumenReflectionResolve.usf, строка 99 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 99–99

```
99 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923410"></a>

## Print

Shaders/Private/Lumen/LumenReflectionResolve.usf, строка 101 · prototype

```
Print(Context,ClosureIndex,FontValue)
```

Вхождение вызова · строки 101–101

```
101 В теле другой функции вызывается Print(Context, ClosureIndex, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923411"></a>

## Print

Shaders/Private/Lumen/LumenReflectionResolve.usf, строка 326 · prototype

```
Print(Context,UpsampleWeights)
```

Вхождение вызова · строки 326–326

```
326 В теле другой функции вызывается Print(Context, UpsampleWeights). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923412"></a>

## Newline

Shaders/Private/Lumen/LumenReflectionResolve.usf, строка 327 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 327–327

```
327 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923413"></a>

## Newline

Shaders/Private/Lumen/LumenReflectionResolve.usf, строка 403 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 403–403

```
403 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923414"></a>

## Newline

Shaders/Private/Lumen/LumenReflectionResolve.usf, строка 406 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 406–406

```
406 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923415"></a>

## Newline

Shaders/Private/Lumen/LumenReflectionResolve.usf, строка 409 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 409–409

```
409 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923416"></a>

## Print

Shaders/Private/Lumen/LumenReflectionResolve.usf, строка 411 · prototype

```
Print(Context,KernelRadiusInPixels)
```

Вхождение вызова · строки 411–411

```
411 В теле другой функции вызывается Print(Context, KernelRadiusInPixels). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923417"></a>

## Newline

Shaders/Private/Lumen/LumenReflectionResolve.usf, строка 412 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 412–412

```
412 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923418"></a>

## Newline

Shaders/Private/Lumen/LumenReflectionResolve.usf, строка 415 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 415–415

```
415 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923419"></a>

## Newline

Shaders/Private/Lumen/LumenReflectionResolve.usf, строка 481 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 481–481

```
481 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923420"></a>

## Print

Shaders/Private/Lumen/LumenReflectionResolve.usf, строка 483 · prototype

```
Print(Context,KernelMajorAxis)
```

Вхождение вызова · строки 483–483

```
483 В теле другой функции вызывается Print(Context, KernelMajorAxis). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923421"></a>

## Newline

Shaders/Private/Lumen/LumenReflectionResolve.usf, строка 484 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 484–484

```
484 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923422"></a>

## Print

Shaders/Private/Lumen/LumenReflectionResolve.usf, строка 486 · prototype

```
Print(Context,KernelMinorAxis)
```

Вхождение вызова · строки 486–486

```
486 В теле другой функции вызывается Print(Context, KernelMinorAxis). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923423"></a>

## Newline

Shaders/Private/Lumen/LumenReflectionResolve.usf, строка 487 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 487–487

```
487 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923424"></a>

## Print

Shaders/Private/Lumen/LumenReflectionResolve.usf, строка 489 · prototype

```
Print(Context,CenterRayHitT)
```

Вхождение вызова · строки 489–489

```
489 В теле другой функции вызывается Print(Context, CenterRayHitT). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923425"></a>

## Newline

Shaders/Private/Lumen/LumenReflectionResolve.usf, строка 490 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 490–490

```
490 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923426"></a>

## Newline

Shaders/Private/Lumen/LumenReflectionResolve.usf, строка 547 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 547–547

```
547 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923427"></a>

## Print

Shaders/Private/Lumen/LumenReflectionResolve.usf, строка 548 · prototype

```
Print(Context,TraceHitDistance)
```

Вхождение вызова · строки 548–548

```
548 В теле другой функции вызывается Print(Context, TraceHitDistance). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923428"></a>

## Print

Shaders/Private/Lumen/LumenReflectionResolve.usf, строка 549 · prototype

```
Print(Context,SampleWeight)
```

Вхождение вызова · строки 549–549

```
549 В теле другой функции вызывается Print(Context, SampleWeight). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923429"></a>

## Newline

Shaders/Private/Lumen/LumenReflectionResolve.usf, строка 597 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 597–597

```
597 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923430"></a>

## Newline

Shaders/Private/Lumen/LumenReflectionResolve.usf, строка 637 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 637–637

```
637 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923431"></a>

## Newline

Shaders/Private/Lumen/LumenReflectionResolve.usf, строка 640 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 640–640

```
640 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923432"></a>

## AddTextBackground

Shaders/Private/Lumen/LumenReflectionResolve.usf, строка 644 · prototype

```
AddTextBackground(Context,FontBackground)
```

Вхождение вызова · строки 644–644

```
644 В теле другой функции вызывается AddTextBackground(Context, FontBackground). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923433"></a>

## ApplyScreenSpaceRayBias

Shaders/Private/Lumen/LumenReflectionTracing.usf, строка 98 · prototype

```
ApplyScreenSpaceRayBias(TranslatedRayOrigin,WorldNormal,ScreenUV,SceneDepth)
```

Вхождение вызова · строки 98–98

```
98 В теле другой функции вызывается ApplyScreenSpaceRayBias(TranslatedRayOrigin, WorldNormal, ScreenUV, SceneDepth). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923434"></a>

## WAVESIZE

Shaders/Private/Lumen/LumenReflectionTracing.usf, строка 286 · function

```
WAVESIZE(WAVE_OP_WAVE_SIZE)
```

Границы Ctags с фрагментами · строки 286–408

```
293 Если (GroupThreadId == 0)
293   Операция — 
294 Ветка препроцессора — #if WAVE_OP_WAVE_SIZE > 0
296   Записывает в SharedGroupSum значение 0
298   Ветка препроцессора — #else
300     Записывает в SharedTraceTexelAllocator значение 0
303     Вызывает GroupMemoryBarrierWithGroupSync()
306 Объявляет — uint ReflectionTileIndex = GroupId * (THREADGROUP_SIZE / REFLECTION_THREADGROUP_SIZE_1D) + GroupThreadId / REFLECTION_THREADGROUP_SIZE_1D;
307 Объявляет — uint ReflectionGroupThreadId = GroupThreadId % REFLECTION_THREADGROUP_SIZE_1D;
308 Объявляет — uint TraceTexelForThisThread = 0;
309 Объявляет — bool bTraceValid = false;
311 Если (ReflectionTileIndex < ReflectionTracingTileIndirectArgs[0])
313   Объявляет — FReflectionTileData TileData;
314   Объявляет — const uint2 TmpReflectionTracingCoord = GetReflectionTracingScreenCoordZOrder(ReflectionTileIndex/*TileCoord*/, ReflectionGroupThreadId/*InnerTileCoord*/, TileData);
315   Объявляет — const FReflectionTracingCoord ReflectionTracingCoord = GetReflectionTracingCoord(TmpReflectionTracingCoord, TileData.ClosureIndex);
317   Если (all(ReflectionTracingCoord.Coord < ReflectionTracingViewMin + ReflectionTracingViewSize))
319     Объявляет — float2 ScreenUV = GetScreenUVFromReflectionTracingCoord(ReflectionTracingCoord.Coord);
320     Объявляет — float SceneDepth = DownsampledDepth.Load(int4(ReflectionTracingCoord.CoordFlatten, 0)).x;
322     Объявляет — bool bHit;
323     Объявляет — float TraceHitDistance = DecodeRayDistance(TraceHit[ReflectionTracingCoord.CoordFlatten].x, bHit);
324     Объявляет — float MaxTraceDistance = CompactionMaxTraceDistance;
326     Объявляет — bool bAcceptTrace = false;
328     Ветка препроцессора — #if TRACE_COMPACTION_MODE == TRACE_COMPACTION_MODE_HIT_LIGHTING
330       Объявляет — const FTraceMaterialId MaterialId = UnpackTraceMaterialId(TraceMaterialId[ReflectionTracingCoord.CoordFlatten]);
331       Если (bHit && MaterialId.bNeedsHitLightingPass)
333         Записывает в bAcceptTrace значение true
336       Ветка препроцессора — #elif TRACE_COMPACTION_MODE == TRACE_COMPACTION_MODE_FAR_FIELD
338         Записывает в bAcceptTrace значение !bHit
340         Ветка препроцессора — #else
342           Записывает в bAcceptTrace значение !bHit
346     Если (SceneDepth > 0 && bAcceptTrace && (CullByDistanceFromCamera == 0 || SceneDepth < CompactionTracingEndDistanceFromCamera) && TraceHitDistance <= CompactionMaxTraceDistance)
351       Ветка препроцессора — #if WAVE_OP_WAVE_SIZE > 0
352         Записывает в bTraceValid значение true
353         Записывает в TraceTexelForThisThread значение EncodeTraceTexel(ReflectionTracingCoord.Coord, ReflectionTracingCoord.ClosureIndex)
354         Ветка препроцессора — #else
355           Объявляет — uint SharedTexelOffset;
356           Вызывает InterlockedAdd(SharedTraceTexelAllocator, 1, SharedTexelOffset)
357           Записывает в SharedTraceTexels[SharedTexelOffset] значение EncodeTraceTexel(ReflectionTracingCoord.Coord, ReflectionTracingCoord.ClosureIndex)
363 Вызывает GroupMemoryBarrierWithGroupSync()
365 Ветка препроцессора — #if WAVE_OP_WAVE_SIZE > 0
366   Объявляет — const uint LastLaneIndex = WaveGetLaneCount() - 1;
367   Объявляет — const uint LaneIndex = WaveGetLaneIndex();
368   Объявляет — const uint OffsetInWave = WavePrefixCountBits(bTraceValid);
369   Объявляет — uint OffsetInGroup = 0;
371   Если (LaneIndex == LastLaneIndex)
373     Объявляет — const uint ThisWaveSum = OffsetInWave + (bTraceValid ? 1 : 0);
374     Вызывает InterlockedAdd(SharedGroupSum, ThisWaveSum, OffsetInGroup)
376   Записывает в OffsetInGroup значение WaveReadLaneAt(OffsetInGroup, LastLaneIndex) + OffsetInWave
378   Вызывает GroupMemoryBarrierWithGroupSync()
381   Если (GroupThreadId == 0)
383     Вызывает InterlockedAdd(RWCompactedTraceTexelAllocator[0], SharedGroupSum, SharedGlobalTraceTexelStartOffset)
386   Вызывает GroupMemoryBarrierWithGroupSync()
388   Если (bTraceValid)
390     Записывает в RWCompactedTraceTexelData[SharedGlobalTraceTexelStartOffset + OffsetInGroup] значение TraceTexelForThisThread
393   Ветка препроцессора — #else // !WAVE_OP_WAVE_SIZE > 0
394     Объявляет — uint ThreadIndex = GroupThreadId;
396     Если (ThreadIndex == 0)
398       Вызывает InterlockedAdd(RWCompactedTraceTexelAllocator[0], SharedTraceTexelAllocator, SharedGlobalTraceTexelStartOffset)
401     Вызывает GroupMemoryBarrierWithGroupSync()
403     Если (ThreadIndex < SharedTraceTexelAllocator)
405       Записывает в RWCompactedTraceTexelData[SharedGlobalTraceTexelStartOffset + ThreadIndex] значение SharedTraceTexels[ThreadIndex]
```

<a id="sym-923435"></a>

## SetupCompactedTracesIndirectArgsCS

Shaders/Private/Lumen/LumenReflectionTracing.usf, строка 418 · function

```
[numthreads (1,1,1)]void SetupCompactedTracesIndirectArgsCS()
```

AST · строки 418–431

```
421 Вызывает WriteDispatchIndirectArgs(RWReflectionCompactTracingIndirectArgs, 0, DivideAndRoundUp(CompactedTraceTexelAllocator[0],64u), 1, 1)
424 Вызывает WriteDispatchIndirectArgs(RWReflectionCompactTracingIndirectArgs, 1, DivideAndRoundUp(CompactedTraceTexelAllocator[0],32u), 1, 1)
427 Вызывает WriteDispatchIndirectArgs(RWReflectionCompactTracingIndirectArgs, 2, DivideAndRoundUp(CompactedTraceTexelAllocator[0],256u), 1, 1)
430 Вызывает WriteDispatchIndirectArgs(RWReflectionCompactRayTraceDispatchIndirectArgs, 0, CompactedTraceTexelAllocator[0], 1, 1)
```

<a id="sym-923436"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenReflectionTracing.usf, строка 480 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923437"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenReflectionTracing.usf, строка 503 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923438"></a>

## InterlockedAdd

Shaders/Private/Lumen/LumenReflectionTracing.usf, строка 523 · prototype

```
InterlockedAdd(SharedGroupSum,ThisWaveSum,WaveOffset)
```

Вхождение вызова · строки 523–523

```
523 В теле другой функции вызывается InterlockedAdd(SharedGroupSum, ThisWaveSum, WaveOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923439"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenReflectionTracing.usf, строка 527 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923440"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenReflectionTracing.usf, строка 544 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923441"></a>

## ComputeCardGridCellIndex

Shaders/Private/Lumen/LumenReflectionTracing.usf, строка 565 · function

```
uint ComputeCardGridCellIndex(uint2 PixelPos,float SceneDepth)
```

AST · строки 565–572

```
567 Объявляет — uint ZSlice = (uint)(max(0, log2(SceneDepth * CardGridZParams.x + CardGridZParams.y) * CardGridZParams.z));
568 Записывает в ZSlice значение min(ZSlice, (uint)(CullGridSize.z - 1))
569 Объявляет — uint3 GridCoordinate = uint3(PixelPos >> CardGridPixelSizeShift, ZSlice);
570 Объявляет — uint GridIndex = (GridCoordinate.z * CullGridSize.y + GridCoordinate.y) * CullGridSize.x + GridCoordinate.x;
571 Возвращает GridIndex
```

<a id="sym-923442"></a>

## TraceMeshSDFs

Shaders/Private/Lumen/LumenReflectionTracing.usf, строка 578 · function

```
void TraceMeshSDFs(FReflectionTracingCoord ReflectionTracingCoord,float TraceHitDistance)
```

AST · строки 578–685

```
580 Объявляет — float2 ScreenUV = GetScreenUVFromReflectionTracingCoord(ReflectionTracingCoord.Coord);
581 Объявляет — float SceneDepth = DownsampledDepth.Load(int4(ReflectionTracingCoord.CoordFlatten, 0)).x;
583 Объявляет — float3 WorldPosition = GetWorldPositionFromScreenUV(ScreenUV, SceneDepth);
584 Объявляет — float3 TranslatedWorldPosition = GetTranslatedWorldPositionFromScreenUV(ScreenUV, SceneDepth);
585 Объявляет — FRayData RayData = GetRayData(ReflectionTracingCoord.CoordFlatten);
587 Объявляет — float3 SamplePosition = WorldPosition + SurfaceBias * RayData.Direction;
588 Объявляет — float3 SampleTranslatedPosition = TranslatedWorldPosition + SurfaceBias * RayData.Direction;
589 Объявляет — float PullbackForSurfaceExpand = SurfaceBias;
591 Объявляет — FRayCone RayCone = (FRayCone)0;
592 Записывает в RayCone.SpreadAngle значение View.EyeToPixelSpreadAngle
593 Записывает в RayCone значение PropagateRayCone(RayCone, RayData.ConeHalfAngle, SceneDepth)
595 Объявляет — FConeTraceInput TraceInput;
596 Вызывает TraceInput.Setup(SamplePosition, SampleTranslatedPosition, RayData.Direction, RayCone.SpreadAngle, 0.0f, max(TraceHitDistance - PullbackForSurfaceExpand, 0.0f), RayData.RadianceCacheMaxTraceDistance, 1.0f)
597 Записывает в TraceInput.bHiResSurface значение UseHighResSurface != 0
598 Записывает в TraceInput.VoxelTraceStartDistance значение MaxMeshSDFTraceDistance
599 Записывает в TraceInput.DitherScreenCoord значение ReflectionTracingCoord.CoordFlatten.xy
601 Объявляет — uint CardGridCellIndex = ComputeCardGridCellIndex(ReflectionTracingCoord.Coord * ReflectionDownsampleFactorXY, SceneDepth);
602 Записывает в TraceInput.NumMeshSDFs значение NumGridCulledMeshSDFObjects[CardGridCellIndex]
603 Записывает в TraceInput.MeshSDFStartOffset значение GridCulledMeshSDFObjectStartOffsetArray[CardGridCellIndex]
604 Записывает в TraceInput.CardInterpolateInfluenceRadius значение 10
606 Записывает в TraceInput.bExpandSurfaceUsingRayTimeInsteadOfMaxDistance значение false
607 Записывает в TraceInput.InitialMaxDistance значение 0
609 Объявляет — FConeTraceResult TraceResult;
610 Вызывает ConeTraceLumenSceneCards(TraceInput, TraceResult)
612 Записывает в TraceInput.NumHeightfields значение NumGridCulledHeightfieldObjects[CardGridCellIndex]
613 Записывает в TraceInput.HeightfieldStartOffset значение GridCulledHeightfieldObjectStartOffsetArray[CardGridCellIndex]
614 Вызывает ConeTraceLumenSceneHeightfields(TraceInput, TraceResult)
617 Ветка препроцессора — #if USE_HAIRSTRANDS_VOXEL
619   Объявляет — float HairTraceDistance = min(RayData.RadianceCacheMaxTraceDistance, TraceResult.OpaqueHitDistance);
621   Объявляет — bool bHairHit;
622   Объявляет — float HairTransparency;
623   Объявляет — float HairHitT;
625   Вызывает TraceHairVoxels( ReflectionTracingCoord.Coord, SceneDepth, // Use (Translated)WorldPosition instead of SamplePosition, as the bias is too strong otherwise. This is not an issue as // the voxel structure does not cause any self shadowing issue TranslatedWorldPosition, RayData.Direction, HairTraceDistance, true, bHairHit, HairTransparency, HairHitT)
638   Если (bHairHit && HairHitT < HairTraceDistance)
640     Обновляет TraceResult.Lighting операцией *= с HairTransparency
641     Обновляет TraceResult.Transparency операцией *= с HairTransparency
642     Записывает в TraceResult.OpaqueHitDistance значение min(HairHitT, TraceResult.OpaqueHitDistance)
647 Объявляет — float3 Lighting = TraceResult.Lighting * View.PreExposure;
648 Объявляет — float Transparency = TraceResult.Transparency;
649 Объявляет — float OpaqueHitDistance = TraceResult.OpaqueHitDistance;
651 Объявляет — float DistanceFromViewpoint = GetDistanceToCameraFromViewVector(DFHackToFloat(PrimaryView.WorldCameraOrigin) - WorldPosition);
652 Объявляет — float DistanceFade = saturate(4 * DistanceFromViewpoint / CardTraceEndDistanceFromCamera - 3);
653 Записывает в DistanceFade значение max(DistanceFade, saturate((OpaqueHitDistance - MaxMeshSDFTraceDistance * .7f) / (MaxMeshSDFTraceDistance * .3f)))
655 Записывает в Transparency значение lerp(Transparency, 1, DistanceFade)
657 Объявляет — bool bHit = false;
659 Если (Transparency < InterleavedGradientNoise(ReflectionTracingCoord.Coord + 0.5f, 0))
661   Записывает в bHit значение true
664 Если (SampleHeightFog > 0)
666   Записывает в Lighting.rgb значение GetFogOnLuminance(Lighting.rgb, TranslatedWorldPosition, RayData.Direction, TraceResult.OpaqueHitDistance, bHit)
669 Обновляет Lighting операцией += с GetSkylightLeakingForReflections(RayData.Direction, TraceResult.GeometryWorldNormal, OpaqueHitDistance) * View.PreExposure
671 Объявляет — float MaxLighting = max3(Lighting.x, Lighting.y, Lighting.z);
673 Если (MaxLighting > MaxRayIntensity)
675   Обновляет Lighting операцией *= с MaxRayIntensity / MaxLighting
678 Ветка препроцессора — #if DEBUG_VISUALIZE_TRACE_TYPES
679   Записывает в RWTraceRadiance[ReflectionTracingCoord.CoordFlatten] значение float3(0, .5f, 0) * View.PreExposure
680   Ветка препроцессора — #else
681     Записывает в RWTraceRadiance[ReflectionTracingCoord.CoordFlatten] значение Lighting
684 Записывает в RWTraceHit[ReflectionTracingCoord.CoordFlatten] значение EncodeRayDistance(OpaqueHitDistance, bHit)
```

<a id="sym-923443"></a>

## TraceMeshSDFs

Shaders/Private/Lumen/LumenReflectionTracing.usf, строка 705 · prototype

```
TraceMeshSDFs(ReflectionTracingCoord,TraceHitDistance)
```

Вхождение вызова · строки 705–705

```
705 В теле другой функции вызывается TraceMeshSDFs(ReflectionTracingCoord, TraceHitDistance). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923444"></a>

## TraceVoxels

Shaders/Private/Lumen/LumenReflectionTracing.usf, строка 711 · function

```
void TraceVoxels(FReflectionTracingCoord ReflectionTracingCoord,float TraceHitDistance)
```

AST с фрагментами · строки 711–886

```
713 Объявляет — float2 ScreenUV = GetScreenUVFromReflectionTracingCoord(ReflectionTracingCoord.Coord);
714 Объявляет — float SceneDepth = DownsampledDepth.Load(int4(ReflectionTracingCoord.CoordFlatten, 0)).x;
716 Объявляет — float3 WorldPosition = GetWorldPositionFromScreenUV(ScreenUV, SceneDepth);
717 Объявляет — float3 TranslatedWorldPosition = GetTranslatedWorldPositionFromScreenUV(ScreenUV, SceneDepth);
718 Объявляет — FRayData RayData = GetRayData(ReflectionTracingCoord.CoordFlatten);
720 Объявляет — float3 SamplePosition = WorldPosition + SurfaceBias * RayData.Direction;
721 Объявляет — float3 SampleTranslatedPosition = TranslatedWorldPosition + SurfaceBias * RayData.Direction;
723 Объявляет — FRayCone RayCone = (FRayCone)0;
724 Записывает в RayCone.SpreadAngle значение View.EyeToPixelSpreadAngle
725 Записывает в RayCone значение PropagateRayCone(RayCone, RayData.ConeHalfAngle, SceneDepth)
727 Объявляет — FConeTraceInput TraceInput;
728 Вызывает TraceInput.Setup(SamplePosition, SampleTranslatedPosition, RayData.Direction, RayCone.SpreadAngle, 0.0f, 0.0f, RayData.RadianceCacheMaxTraceDistance, 1.0f)
729 Записывает в TraceInput.DitherScreenCoord значение ReflectionTracingCoord.Coord
730 Записывает в TraceInput.bHiResSurface значение UseHighResSurface != 0
732 Объявляет — uint ClipmapForSurfaceExpand = ComputeGlobalDistanceFieldClipmapIndex(TranslatedWorldPosition + TraceHitDistance * RayData.Direction);
734 Объявляет — float PullbackForSurfaceExpand = GlobalVolumeTranslatedCenterAndExtent[ClipmapForSurfaceExpand].w * GlobalVolumeTexelSize * 4.0f;
735 Записывает в TraceInput.VoxelTraceStartDistance значение max(TraceHitDistance - PullbackForSurfaceExpand, 0.0f)
737 Записывает в TraceInput.bExpandSurfaceUsingRayTimeInsteadOfMaxDistance значение false
738 Записывает в TraceInput.InitialMaxDistance значение 0
741 Объявляет — float StepFactorNoise = lerp(.95f, 1.0f / .95f, InterleavedGradientNoise(ReflectionTracingCoord.Coord, ReflectionsStateFrameIndexMod8));
742 Записывает в TraceInput.SDFStepFactor значение lerp(StepFactorNoise, 1.0f, saturate(RayData.ConeHalfAngle / (PI / 256.0f)))
744 Объявляет — FConeTraceResult TraceResult = (FConeTraceResult)0;
745 Записывает в TraceResult.Lighting значение 0
746 Записывает в TraceResult.Transparency значение 1
747 Записывает в TraceResult.OpaqueHitDistance значение TraceInput.MaxTraceDistance
748 Записывает в TraceResult.GeometryWorldNormal значение 0.0f
750 Ветка препроцессора — #if TRACE_GLOBAL_SDF
752   Вызывает ConeTraceLumenSceneVoxels(TraceInput, TraceResult)
757 Ветка препроцессора — #if USE_HAIRSTRANDS_VOXEL
759   Объявляет — float HairTraceDistance = min(RayData.RadianceCacheMaxTraceDistance, TraceResult.OpaqueHitDistance);
761   Объявляет — bool bHairHit;
762   Объявляет — float HairTransparency;
763   Объявляет — float HairHitT;
765   Вызывает TraceHairVoxels( ReflectionTracingCoord.Coord, SceneDepth, // Use (Translated)WorldPosition instead of SamplePosition, as the bias is too strong otherwise. This is not an issue as // the voxel structure does not cause any self shadowing issue TranslatedWorldPosition, RayData.Direction, HairTraceDistance, true, bHairHit, HairTransparency, HairHitT)
778   Если (bHairHit && HairHitT < HairTraceDistance)
780     Обновляет TraceResult.Lighting операцией *= с HairTransparency
781     Обновляет TraceResult.Transparency операцией *= с HairTransparency
782     Записывает в TraceResult.OpaqueHitDistance значение min(HairHitT, TraceResult.OpaqueHitDistance)
787 Объявляет — bool bHit = false;
789 Если (TraceResult.Transparency <= .5f)
791   Записывает в TraceHitDistance значение TraceResult.OpaqueHitDistance
792   Записывает в bHit значение true
794 Иначе
796   Записывает в TraceHitDistance значение GetMaxHitDistance()
799 Объявляет — bool bNeedsFog = true;
800 Ветка препроцессора — #if SAMPLE_SCENE_COLOR
801   Если (bHit)
803     Объявляет — float3 HitTranslatedWorldPosition = SampleTranslatedPosition + RayData.Direction * TraceResult.OpaqueHitDistance;
804     Объявляет — const bool bSampledSceneColor = SampleSceneColorAtHit(HitTranslatedWorldPosition, TraceResult.GeometryWorldNormal, ReflectionTracingCoord.Coord, RelativeDepthThickness, TraceResult.Lighting);
805     Записывает в bNeedsFog значение !bSampledSceneColor
809 Ветка препроцессора — #if DISTANT_SCREEN_TRACES
810   Если (!bHit)
812     Объявляет — float3 TranslatedDistantRayOrigin = TranslatedWorldPosition;
813     Объявляет — float MaxTraceDistanceForDistantScreenTrace = DistantScreenTraceMaxTraceDistance;
816     Вызывает ClipRayToStartOutsideGlobalSDF(TranslatedDistantRayOrigin, RayData.Direction, MaxTraceDistanceForDistantScreenTrace)
818     Если (MaxTraceDistanceForDistantScreenTrace > 0)
820       Объявляет — float4 StartRayClip = mul(float4(TranslatedDistantRayOrigin, 1.0), View.TranslatedWorldToClip);
824       Если (StartRayClip.w >= 0.0 && all(-StartRayClip.ww <= StartRayClip.xy) && all(StartRayClip.xy <= StartRayClip.ww))
827         Объявляет — float StartRayDeviceZ = StartRayClip.z / StartRayClip.w;
828         Объявляет — float DistantTracingSceneDepth = ConvertFromDeviceZ(StartRayDeviceZ);
830         Вызывает DistantScreenTrace( ReflectionTracingCoord.Coord + 0.5f, HZBUvFactorAndInvFactor, TranslatedDistantRayOrigin, RayData.Direction, MaxTraceDistanceForDistantScreenTrace, DistantTracingSceneDepth, bHit, TraceResult.Lighting)
840         Записывает в bNeedsFog значение !bHit
846 Если (!bHit)
848   Ветка препроцессора — #if RADIANCE_CACHE
849     Если (RayData.RadianceCacheMaxTraceDistance < MaxTraceDistance * .99f)
851       Объявляет — FRadianceCacheCoverage Coverage = GetRadianceCacheCoverage(TranslatedWorldPosition, RayData.Direction, InterleavedGradientNoise(ReflectionTracingCoord.Coord, ReflectionsStateFrameIndexMod8));
852       Вызывает SampleRadianceCacheAndApply(Coverage, TranslatedWorldPosition, RayData.Direction, RayData.ConeHalfAngle, /*RandomScalarForStochasticIterpolation*/ 0.5f, TraceResult.Lighting, TraceResult.Transparency)
853       Записывает в TraceHitDistance значение RayData.RadianceCacheMaxTraceDistance
855     Фрагмент с неоднозначным синтаксисом — else
858   Записывает в TraceHitDistance значение MaxTraceDistance
859   Вызывает ApplySkylightToTraceResult(RayData.Direction, TraceResult)
863 Обновляет TraceResult.Lighting операцией += с GetSkylightLeakingForReflections(TraceResult.GeometryWorldNormal, RayData.Direction, TraceResult.OpaqueHitDistance)
865 Обновляет TraceResult.Lighting операцией *= с View.PreExposure
867 Если (bNeedsFog && SampleHeightFog > 0)
869   Записывает в TraceResult.Lighting.rgb значение GetFogOnLuminance(TraceResult.Lighting.rgb, TranslatedWorldPosition, RayData.Direction, TraceHitDistance, bHit)
872 Объявляет — float MaxLighting = max3(TraceResult.Lighting.x, TraceResult.Lighting.y, TraceResult.Lighting.z);
874 Если (MaxLighting > MaxRayIntensity)
876   Обновляет TraceResult.Lighting операцией *= с MaxRayIntensity / MaxLighting
879 Ветка препроцессора — #if DEBUG_VISUALIZE_TRACE_TYPES
880   Записывает в RWTraceRadiance[ReflectionTracingCoord.CoordFlatten] значение float3(0, 0, .5f) * View.PreExposure
881   Ветка препроцессора — #else
882     Записывает в RWTraceRadiance[ReflectionTracingCoord.CoordFlatten] значение TraceResult.Lighting
885 Записывает в RWTraceHit[ReflectionTracingCoord.CoordFlatten] значение EncodeRayDistance(TraceHitDistance, bHit)
```

<a id="sym-923445"></a>

## TraceVoxels

Shaders/Private/Lumen/LumenReflectionTracing.usf, строка 900 · prototype

```
TraceVoxels(ReflectionTracingCoord,TraceHitDistance)
```

Вхождение вызова · строки 900–900

```
900 В теле другой функции вызывается TraceVoxels(ReflectionTracingCoord, TraceHitDistance). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923446"></a>

## Newline

Shaders/Private/Lumen/LumenReflectionTracing.usf, строка 937 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 937–937

```
937 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923447"></a>

## Print

Shaders/Private/Lumen/LumenReflectionTracing.usf, строка 942 · prototype

```
Print(Context,TraceHitDistance)
```

Вхождение вызова · строки 942–942

```
942 В теле другой функции вызывается Print(Context, TraceHitDistance). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923448"></a>

## Newline

Shaders/Private/Lumen/LumenReflectionTracing.usf, строка 943 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 943–943

```
943 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923449"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenReflections.usf, строка 82 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923450"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenReflections.usf, строка 107 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923451"></a>

## InterlockedAdd

Shaders/Private/Lumen/LumenReflections.usf, строка 151 · prototype

```
InterlockedAdd(RWReflectionTileIndirectArgs[0],NumTilesInWave,GlobalTileOffset)
```

Вхождение вызова · строки 151–151

```
151 В теле другой функции вызывается InterlockedAdd(RWReflectionTileIndirectArgs[0], NumTilesInWave, GlobalTileOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923452"></a>

## InterlockedAdd

Shaders/Private/Lumen/LumenReflections.usf, строка 169 · prototype

```
InterlockedAdd(RWReflectionClearTileIndirectArgs[0],NumTilesInWave,GlobalTileOffset)
```

Вхождение вызова · строки 169–169

```
169 В теле другой функции вызывается InterlockedAdd(RWReflectionClearTileIndirectArgs[0], NumTilesInWave, GlobalTileOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923453"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenReflections.usf, строка 243 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923454"></a>

## InterlockedAdd

Shaders/Private/Lumen/LumenReflections.usf, строка 247 · prototype

```
InterlockedAdd(RWReflectionTileIndirectArgs[0],SharedNumTiles,SharedGlobalTileOffset)
```

Вхождение вызова · строки 247–247

```
247 В теле другой функции вызывается InterlockedAdd(RWReflectionTileIndirectArgs[0], SharedNumTiles, SharedGlobalTileOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923455"></a>

## InterlockedAdd

Shaders/Private/Lumen/LumenReflections.usf, строка 252 · prototype

```
InterlockedAdd(RWReflectionClearTileIndirectArgs[0],SharedNumClearTiles,SharedGlobalClearTileOffset)
```

Вхождение вызова · строки 252–252

```
252 В теле другой функции вызывается InterlockedAdd(RWReflectionClearTileIndirectArgs[0], SharedNumClearTiles, SharedGlobalClearTileOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923456"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenReflections.usf, строка 255 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923457"></a>

## GenerateRandom

Shaders/Private/Lumen/LumenReflections.usf, строка 283 · function

```
float2 GenerateRandom(uint2 InReflectionTracingCoord)
```

AST · строки 283–294

```
285 Операция — #define BLUE_NOISE_LUT 1
286 Ветка препроцессора — #if BLUE_NOISE_LUT
287   Объявляет — float2 E = BlueNoiseVec2(InReflectionTracingCoord, ReflectionsRayDirectionFrameIndex);
288   Ветка препроцессора — #else
289     Объявляет — uint2 RandomSeed = Rand3DPCG16(int3(InReflectionTracingCoord, ReflectionsStateFrameIndexMod8)).xy;
290     Объявляет — float2 E = Rand16ToFloat(RandomSeed);
292 Обновляет E.y операцией *= с 1 - GGXSamplingBias
293 Возвращает E
```

<a id="sym-923458"></a>

## LinearStep

Shaders/Private/Lumen/LumenReflections.usf, строка 296 · function

```
float LinearStep(float Edge0,float Edge1,float X)
```

AST · строки 296–299

```
298 Возвращает saturate((X - Edge0) / (Edge1 - Edge0))
```

<a id="sym-923459"></a>

## SubstrateSeekClosure

Shaders/Private/Lumen/LumenReflections.usf, строка 345 · prototype

```
SubstrateSeekClosure(SubstrateAddressing,OffsetAddress)
```

Вхождение вызова · строки 345–345

```
345 В теле другой функции вызывается SubstrateSeekClosure(SubstrateAddressing, OffsetAddress). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923460"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenReflections.usf, строка 500 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923461"></a>

## InterlockedMax

Shaders/Private/Lumen/LumenReflections.usf, строка 511 · prototype

```
InterlockedMax(SharedbIsTileUsed,bUsed)
```

Вхождение вызова · строки 511–511

```
511 В теле другой функции вызывается InterlockedMax(SharedbIsTileUsed, bUsed). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923462"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenReflections.usf, строка 514 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923463"></a>

## LumenCombineReflectionsAlpha

Shaders/Private/Lumen/LumenReflectionsCombine.ush, строка 12 · function

```
float LumenCombineReflectionsAlpha(float InRoughness,bool bHasBackfaceDiffuse)
```

AST · строки 12–16

```
14 Объявляет — float FadeAlpha = saturate(((bHasBackfaceDiffuse != 0 ? MaxRoughnessToTraceForFoliage : MaxRoughnessToTrace) - InRoughness) * InvRoughnessFadeLength);
15 Возвращает FadeAlpha
```

<a id="sym-923464"></a>

## NeedsLumenReflections

Shaders/Private/Lumen/LumenReflectionsCombine.ush, строка 18 · function

```
bool NeedsLumenReflections(float InRoughness,float InTopRoughness,bool bHasBackfaceDiffuse,bool bIsClearCoat)
```

AST · строки 18–25

```
20 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1
21   Возвращает LumenCombineReflectionsAlpha(InRoughness, bHasBackfaceDiffuse) > 0 || (bIsClearCoat && LumenCombineReflectionsAlpha(InTopRoughness, false) > 0)
22   Ветка препроцессора — #else
23     Возвращает LumenCombineReflectionsAlpha(InRoughness, bHasBackfaceDiffuse) > 0 || bIsClearCoat
```

<a id="sym-923465"></a>

## NeedsLumenClearCoatRoughReflections

Shaders/Private/Lumen/LumenReflectionsCombine.ush, строка 27 · function

```
bool NeedsLumenClearCoatRoughReflections(float InTopRoughness,bool bIsClearCoat)
```

AST · строки 27–35

```
29 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1
30   Объявляет — const float FadeAlpha = LumenCombineReflectionsAlpha(InTopRoughness, false/*bHasBackfaceDiffuse*/);
31   Возвращает bIsClearCoat ? FadeAlpha < 1.f : false
32   Ветка препроцессора — #else
33     Возвращает bIsClearCoat
```

<a id="sym-923466"></a>

## RoughReflectionsDiffuseLerp

Shaders/Private/Lumen/LumenReflectionsCombine.ush, строка 39 · function

```
float RoughReflectionsDiffuseLerp(float InMaterialRoughness,bool bHasBackfaceDiffuse,float InFadeLength,float InMaxRoughnessToEvaluateRoughSpecular,float InMaxRoughnessToEvaluateRoughSpecularForFoliage)
```

AST · строки 39–42

```
41 Возвращает saturate((InMaterialRoughness - (bHasBackfaceDiffuse ? InMaxRoughnessToEvaluateRoughSpecularForFoliage : InMaxRoughnessToEvaluateRoughSpecular) + InFadeLength) / InFadeLength)
```

<a id="sym-923467"></a>

## GetLumenPrimitiveGroupData

Shaders/Private/Lumen/LumenScene.usf, строка 28 · function

```
FLumenPrimitiveGroupData GetLumenPrimitiveGroupData(uint PrimitiveGroupId)
```

AST · строки 28–50

```
30 Объявляет — FLumenPrimitiveGroupData PrimitiveGroup = (FLumenPrimitiveGroupData)0;
32 Объявляет — const uint BaseOffset = PrimitiveGroupId * LUMEN_PRIMITIVE_GROUP_DATA_STRIDE;
34 Объявляет — const float4 V0 = LumenCardScene.PrimitiveGroupData[BaseOffset + 0];
35 Объявляет — const float4 V1 = LumenCardScene.PrimitiveGroupData[BaseOffset + 1];
37 Записывает в PrimitiveGroup.WorldSpaceBoundingBoxCenter значение V0.xyz
38 Записывает в PrimitiveGroup.WorldSpaceBoundingBoxExtent значение V1.xyz
40 Записывает в PrimitiveGroup.MeshCardsIndex значение asuint(V0.w)
42 Объявляет — const uint Flags = asuint(V1.w);
43 Записывает в PrimitiveGroup.bValid значение all(PrimitiveGroup.WorldSpaceBoundingBoxExtent > 0.0f)
44 Записывает в PrimitiveGroup.bValidMeshCards значение Flags & 0x01 ? true : false
45 Записывает в PrimitiveGroup.bFarField значение Flags & 0x02 ? true : false
46 Записывает в PrimitiveGroup.bHeightfield значение Flags & 0x04 ? true : false
47 Записывает в PrimitiveGroup.bEmissiveLightSource значение Flags & 0x08 ? true : false
49 Возвращает PrimitiveGroup
```

<a id="sym-923468"></a>

## AddAABB

Shaders/Private/Lumen/LumenScene.usf, строка 147 · prototype

```
AddAABB(Context,BoxMin,BoxMax,BoxColor)
```

Вхождение вызова · строки 147–147

```
147 В теле другой функции вызывается AddAABB(Context, BoxMin, BoxMax, BoxColor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923469"></a>

## Newline

Shaders/Private/Lumen/LumenScene.usf, строка 170 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 170–170

```
170 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923470"></a>

## Newline

Shaders/Private/Lumen/LumenScene.usf, строка 174 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 174–174

```
174 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923471"></a>

## Newline

Shaders/Private/Lumen/LumenScene.usf, строка 178 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 178–178

```
178 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923472"></a>

## Newline

Shaders/Private/Lumen/LumenScene.usf, строка 185 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 185–185

```
185 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923473"></a>

## InitLumenTraceRayInlineCallback

Shaders/Private/Lumen/LumenSceneDebugHardwareRayTracing.usf, строка 40 · function

```
FLumenTraceRayInlineCallback InitLumenTraceRayInlineCallback()
```

AST · строки 40–46

```
42 Объявляет — FLumenTraceRayInlineCallback Callback;
43 Записывает в Callback.HitGroupData значение HitGroupData
44 Записывает в Callback.bShadowRay значение true
45 Возвращает Callback
```

<a id="sym-923474"></a>

## LUMEN_HARDWARE_RAY_TRACING_ENTRY

Shaders/Private/Lumen/LumenSceneDebugHardwareRayTracing.usf, строка 54 · function

```
LUMEN_HARDWARE_RAY_TRACING_ENTRY(LumenSceneDebugHardwareRayTracing)
```

AST · строки 54–130

```
56 Записывает в ResolvedView значение ResolveView()
57 Если (all(DispatchThreadIndex == 0))
59   Объявляет — FShaderPrintContext Ctx = InitShaderPrintContext(true, uint2(800, 50));
60   Объявляет — const int2 PixelCoord = int2(ResolutionScale * GetCursorPos(Ctx));
61   Если (all(PixelCoord >= 0))
63     Объявляет — const float2 BufferUV = (PixelCoord + 0.5f) * View.BufferSizeAndInvSize.zw;
64     Объявляет — FRayDesc Ray = CreatePrimaryRay(BufferUV);
66     Объявляет — FRayCone RayCone = (FRayCone)0;
67     Объявляет — uint2 DummyCoordInCardTile = 0;
68     Объявляет — uint MaxTraversalIterations = 1;
69     Объявляет — uint MeshSectionVisibilityTest = 0;
70     Объявляет — FRayTracedLightingContext Context = CreateRayTracedLightingContext( RayCone, DummyCoordInCardTile, DummyCoordInCardTile.x, // dummy coordinate RAY_FLAG_CULL_BACK_FACING_TRIANGLES, MaxTraversalIterations, MeshSectionVisibilityTest != 0);
78     Записывает в Context.bAcceptFirstHitAndEndSearch значение true
79     Записывает в Context.InstanceMask значение RAY_TRACING_MASK_OPAQUE
80     Записывает в Context.bIsShadowRay значение false
82     Ветка препроцессора — #if LUMEN_HARDWARE_INLINE_RAYTRACING
84       Записывает в Context.HitGroupData значение HitGroupData
85       Записывает в Context.RayTracingSceneMetadata значение RayTracingSceneMetadata
89     Объявляет — FLumenMinimalRayResult Result = TraceLumenMinimalRay(TLAS, Ray, Context);
90     Если (Result.bHit)
92       Объявляет — float Epsilon = 0.01f;
93       Объявляет — const float3 TranslatedWorldSpacePosition = Ray.Origin + Ray.Direction * Result.HitT + Result.HitNormal * Epsilon;
94       Объявляет — const float3 AbsoluteWorldSpacePosition = TranslatedWorldSpacePosition - DFHackToFloat(PrimaryView.PreViewTranslation);
95       Объявляет — const float3 WorldSpaceNormal = Result.HitNormal;
96       Объявляет — const uint MeshCardsIndex = GetMeshCardsIndexFromSceneInstanceIndex(Result.SceneInstanceIndex);
98       Объявляет — FCardSampleAccumulator CardSampleAccumulator;
99       Вызывает InitCardSampleAccumulator(CardSampleAccumulator)
100       Вызывает SampleLumenMeshCards( MeshCardsIndex, AbsoluteWorldSpacePosition, WorldSpaceNormal, 10.f /*SampleRadius*/, 20.0f /*SurfaceCacheBias*/, false /*bHiResSurface*/, CardSampleAccumulator)
109       Объявляет — FLumenSceneDebugData OutDebugData = InitLumenSceneDebugData();
110       Если (CardSampleAccumulator.CardSample.bValid)
112         Записывает в OutDebugData.MeshIndex значение MeshCardsIndex
113         Записывает в OutDebugData.CardIndex значение CardSampleAccumulator.CardSample.CardIndex
114         Записывает в OutDebugData.CardPageIndex значение CardSampleAccumulator.CardSample.CardPageIndex
115         Записывает в OutDebugData.PhysicalAtlasUV значение CardSampleAccumulator.CardSample.PhysicalAtlasUV
117       Вызывает WriteDebugData(OutDebugData, RWDebugData)
120       Ветка препроцессора — #if 0
121         Объявляет — const float3 RayStart = Ray.Origin + Ray.Direction * Ray.TMin;
122         Объявляет — const float3 RayEnd = Ray.Origin + Ray.Direction * (Result.bHit ? Result.HitT : Ray.TMax);
123         Вызывает AddLineTWS(Ctx, RayStart, RayEnd, ColorGreen)
124         Вызывает AddCrossTWS(Ctx, TranslatedWorldSpacePosition, 30.f, ColorRed)
125         Вызывает AddLineTWS(Ctx, RayEnd, RayEnd + WorldSpaceNormal * 100.f, ColorBlue)
```

<a id="sym-923475"></a>

## GetLumenDirectLightingLightData

Shaders/Private/Lumen/LumenSceneDirectLighting.usf, строка 17 · function

```
FDeferredLightData GetLumenDirectLightingLightData(uint LightIndex,float3 PreViewTranslation,float Exposure)
```

AST · строки 17–29

```
19 Объявляет — FDeferredLightData Out;
21 Ветка препроцессора — #if USE_LIGHT_UNIFORM_BUFFER
22   Записывает в Out значение InitDeferredLightFromUniforms(LIGHT_TYPE)
23   Ветка препроцессора — #else
24     Объявляет — FLumenLight LumenLight = LoadLumenLight(LightIndex, PreViewTranslation, Exposure);
25     Записывает в Out значение LumenLight.DeferredLightData
26     Записывает в Out.bRectLight значение HAS_RECT_LIGHTS && Out.bRectLight
28 Возвращает Out
```

<a id="sym-923476"></a>

## GetIrradianceForLight

Shaders/Private/Lumen/LumenSceneDirectLighting.usf, строка 31 · function

```
float3 GetIrradianceForLight(uint LightIndex,FLumenSurfaceCacheData SurfaceCacheData,float3 PreViewTranslation,float Exposure,float3 ShadowFactor)
```

AST · строки 31–41

```
38 Объявляет — FDeferredLightData LightData = GetLumenDirectLightingLightData(LightIndex, PreViewTranslation, Exposure);
39 Объявляет — float3 TranslatedWorldPosition = SurfaceCacheData.WorldPosition + PreViewTranslation;
40 Возвращает GetIrradianceForLight(LightData, SurfaceCacheData.WorldNormal, TranslatedWorldPosition, true /*bSupportRectLight*/) * ShadowFactor
```

<a id="sym-923477"></a>

## TileHasUniformVisibilityToLight

Shaders/Private/Lumen/LumenSceneDirectLighting.usf, строка 57 · function

```
bool TileHasUniformVisibilityToLight(FShadowMaskRay ShadowMaskRay,uint2 TexelCoordInTile,bool bValidTexel)
```

AST · строки 57–94

```
59 Объявляет — bool bTexelVisibleToLight = bValidTexel ? IsVisibleToLight(ShadowMaskRay.ShadowFactor) : true;
60 Объявляет — bool bTexelShadowed = bValidTexel ? !bTexelVisibleToLight : true;
62 Объявляет — bool bTileVisibleToLight;
63 Объявляет — bool bTileShadowed;
65 Ветка препроцессора — #if WAVE_OP_WAVE_SIZE == 64
66   Записывает в bTileVisibleToLight значение WaveActiveAllTrue(bTexelVisibleToLight)
67   Записывает в bTileShadowed значение WaveActiveAllTrue(bTexelShadowed)
68   Ветка препроцессора — #else
69     Если (all(TexelCoordInTile == 0))
71       Записывает в bSharedTileVisibleToLight значение 1
72       Записывает в bSharedTileShadowed значение 1
75     Вызывает GroupMemoryBarrierWithGroupSync()
77     Если (!bTexelVisibleToLight)
79       Записывает в bSharedTileVisibleToLight значение 0
82     Если (!bTexelShadowed)
84       Записывает в bSharedTileShadowed значение 0
87     Вызывает GroupMemoryBarrierWithGroupSync()
89     Записывает в bTileVisibleToLight значение bSharedTileVisibleToLight != 0
90     Записывает в bTileShadowed значение bSharedTileShadowed != 0
93 Возвращает bTileVisibleToLight || bTileShadowed
```

<a id="sym-923478"></a>

## WAVESIZE

Shaders/Private/Lumen/LumenSceneDirectLighting.usf, строка 97 · function

```
WAVESIZE(WAVE_OP_WAVE_SIZE)
```

Границы Ctags · строки 97–164

```
104 Объявляет — uint CardTileIndex = GroupId.x;
105 Объявляет — uint2 TexelCoordInTile = GroupThreadId.xy;
107 Объявляет — uint PackedOffsetNum = LightTileOffsetNumPerCardTile[CardTileIndex];
108 Объявляет — uint LightTilesOffset = BitFieldExtractU32(PackedOffsetNum, 24, 0);
109 Объявляет — uint NumLightTiles = BitFieldExtractU32(PackedOffsetNum, 8, 24);
111 Объявляет — FCardTileData CardTile = UnpackCardTileData(CardTiles[CardTileIndex]);
112 Объявляет — FLumenCardPageData CardPage = GetLumenCardPageData(CardTile.CardPageIndex);
114 Объявляет — uint2 CoordInCardPage = CARD_TILE_SIZE * CardTile.TileCoord + TexelCoordInTile;
115 Объявляет — uint2 AtlasCoord = CardPage.PhysicalAtlasCoord + CoordInCardPage;
117 Объявляет — float2 AtlasUV = CardPage.PhysicalAtlasUVRect.xy + CardPage.PhysicalAtlasUVTexelScale * (CoordInCardPage + 0.5);
118 Объявляет — float2 CardUV = CardPage.CardUVRect.xy + CardPage.CardUVTexelScale * (CoordInCardPage + 0.5);
120 Объявляет — FLumenCardData Card = GetLumenCardData(CardPage.CardIndex);
121 Объявляет — FLumenSurfaceCacheData SurfaceCacheData = GetSurfaceCacheData(Card, CardUV, AtlasUV);
123 Объявляет — bool bValidTexel = SurfaceCacheData.bValid;
124 Объявляет — float3 Irradiance = 0.0f;
125 Объявляет — FTileShadowDownsampleFactor TileShadowDownsampleFactor = (FTileShadowDownsampleFactor)0;
127 Цикл — for (uint CulledLightIndex = 0; CulledLightIndex < NumLightTiles; ++CulledLightIndex)
129   Объявляет — FLightTileForLightPass LightTile = UnpackLightTileForLightPass(LightTilesPerCardTile[LightTilesOffset + CulledLightIndex]);
131   Объявляет — FShadowMaskRay ShadowMaskRay;
132   Записывает в ShadowMaskRay.bShadowFactorComplete значение true
133   Записывает в ShadowMaskRay.ShadowFactor значение 1.0f
135   Если (bValidTexel)
137     Если (LightTile.ShadowMaskIndex != 0xffffffff)
139       Вызывает ReadShadowMaskRay(LightTile.ShadowMaskIndex, TexelCoordInTile, ShadowMaskRay)
142     Если (any(ShadowMaskRay.ShadowFactor > 0.0f))
144       Объявляет — uint ViewIndex = HAS_MULTIPLE_VIEWS ? LightTile.ViewIndex : 0;
145       Объявляет — const FDFVector3 PreViewTranslation = GetPreViewTranslation(ViewIndex);
146       Обновляет Irradiance операцией += с GetIrradianceForLight(LightTile.LightIndex, SurfaceCacheData, DFHackToFloat(PreViewTranslation), GetViewExposure(ViewIndex), ShadowMaskRay.ShadowFactor)
152   Если (TileHasUniformVisibilityToLight(ShadowMaskRay, TexelCoordInTile, bValidTexel))
154     Вызывает SetLumenCardTileShadowDownsampleFactorForLight(TileShadowDownsampleFactor, LightTile.LightIndex)
158 Если (all(TexelCoordInTile == 0))
160   Вызывает WriteLumenCardTileShadowDownsampleFactor(TileShadowDownsampleFactor, AtlasCoord / CARD_TILE_SIZE, LumenCardScene.PhysicalAtlasSize.x / CARD_TILE_SIZE)
163 Записывает в RWDirectLightingAtlas[AtlasCoord] значение QuantizeForFloatRenderTarget(Irradiance * CachedLightingPreExposure, int3(AtlasCoord, CardPage.DirectLightingTemporalIndex))
```

<a id="sym-923479"></a>

## UnpackShadowTrace

Shaders/Private/Lumen/LumenSceneDirectLighting.ush, строка 21 · function

```
FShadowTrace UnpackShadowTrace(uint PackedValue)
```

AST · строки 21–29

```
23 Объявляет — FShadowTrace ShadowTrace;
24 Записывает в ShadowTrace.LightTileIndex значение PackedValue & 0xFFFFFF
25 Записывает в ShadowTrace.LightTileCoord.x значение BitFieldExtractU32(PackedValue, 3, 24)
26 Записывает в ShadowTrace.LightTileCoord.y значение BitFieldExtractU32(PackedValue, 3, 27)
27 Записывает в ShadowTrace.DownSampleLevel значение BitFieldExtractU32(PackedValue, 2, 30)
28 Возвращает ShadowTrace
```

<a id="sym-923480"></a>

## PackShadowTrace

Shaders/Private/Lumen/LumenSceneDirectLighting.ush, строка 31 · function

```
uint PackShadowTrace(FShadowTrace ShadowTrace)
```

AST · строки 31–39

```
33 Объявляет — uint PackedValue = 0;
34 Записывает в PackedValue значение ShadowTrace.LightTileIndex & 0xFFFFFF
35 Обновляет PackedValue операцией |= с (ShadowTrace.LightTileCoord.x & 0x7) << 24
36 Обновляет PackedValue операцией |= с (ShadowTrace.LightTileCoord.y & 0x7) << 27
37 Обновляет PackedValue операцией |= с (ShadowTrace.DownSampleLevel & 0x3) << 30
38 Возвращает PackedValue
```

<a id="sym-923481"></a>

## GetMaskFromColoredShadowFactor

Shaders/Private/Lumen/LumenSceneDirectLighting.ush, строка 79 · function

```
uint GetMaskFromColoredShadowFactor(float3 ShadowFactor)
```

AST · строки 79–83

```
81 Объявляет — uint3 RGB = ShadowFactor * 31.0f;
82 Возвращает (RGB.r & 0x1F) | ((RGB.g & 0x1F) << 5) | ((RGB.b & 0x1F) << 10)
```

<a id="sym-923482"></a>

## GetColoredShadowFactorFromMask

Shaders/Private/Lumen/LumenSceneDirectLighting.ush, строка 84 · function

```
float3 GetColoredShadowFactorFromMask(uint Mask)
```

AST · строки 84–88

```
86 Объявляет — float3 RGB = float3(BitFieldExtractU32(Mask, 5, 0), BitFieldExtractU32(Mask, 5, 5), BitFieldExtractU32(Mask, 5, 10));
87 Возвращает RGB * (1.0f / 31.0f)
```

<a id="sym-923483"></a>

## IsVisibleToLight

Shaders/Private/Lumen/LumenSceneDirectLighting.ush, строка 90 · function

```
bool IsVisibleToLight(float3 ShadowFactor)
```

Возвращает результат any с аргументами ShadowFactor > 0.01f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает any(ShadowFactor > 0.01f)
```

<a id="sym-923484"></a>

## IsVisibleToLight

Shaders/Private/Lumen/LumenSceneDirectLighting.ush, строка 95 · function

```
bool IsVisibleToLight(float ShadowFactor)
```

Результат определяет оператор > для левого операнда ShadowFactor и правого операнда 0.01f.

AST · строки 95–98

```
97 Возвращает ShadowFactor > 0.01f
```

<a id="sym-923485"></a>

## ReadShadowMaskRayRW

Shaders/Private/Lumen/LumenSceneDirectLighting.ush, строка 101 · function

```
void ReadShadowMaskRayRW(uint CardTileIndex,uint2 CoordInCardTile,inout FShadowMaskRay ShadowMaskRay)
```

AST · строки 101–114

```
103 Объявляет — uint BitOffset = SHADOW_MASK_RAY_BITS * (CoordInCardTile.x + CoordInCardTile.y * CARD_TILE_SIZE);
105 Объявляет — uint ShadowMask = RWShadowMaskTiles[SHADOW_MASK_CARD_TILE_DWORDS * CardTileIndex + BitOffset / 32];
106 Записывает в ShadowMask значение ShadowMask >> (BitOffset % 32)
108 Ветка препроцессора — #if LUMEN_COLORED_LIGHT_FUNCTION_ATLAS
109   Записывает в ShadowMaskRay.ShadowFactor значение GetColoredShadowFactorFromMask(ShadowMask)
110   Ветка препроцессора — #else
111     Записывает в ShadowMaskRay.ShadowFactor значение float(ShadowMask & SHADOW_FACTOR_BITS_MASK) / SHADOW_FACTOR_BITS_MASK
113 Записывает в ShadowMaskRay.bShadowFactorComplete значение (ShadowMask & SHADOW_FACTOR_COMPLETE_BITS_MASK) != 0
```

<a id="sym-923486"></a>

## ReadShadowMaskRay

Shaders/Private/Lumen/LumenSceneDirectLighting.ush, строка 116 · function

```
void ReadShadowMaskRay(uint CardTileIndex,uint2 CoordInCardTile,inout FShadowMaskRay ShadowMaskRay)
```

AST · строки 116–129

```
118 Объявляет — uint BitOffset = SHADOW_MASK_RAY_BITS * (CoordInCardTile.x + CoordInCardTile.y * CARD_TILE_SIZE);
120 Объявляет — uint ShadowMask = ShadowMaskTiles[SHADOW_MASK_CARD_TILE_DWORDS * CardTileIndex + BitOffset / 32];
121 Записывает в ShadowMask значение ShadowMask >> (BitOffset % 32)
123 Ветка препроцессора — #if LUMEN_COLORED_LIGHT_FUNCTION_ATLAS
124   Записывает в ShadowMaskRay.ShadowFactor значение GetColoredShadowFactorFromMask(ShadowMask)
125   Ветка препроцессора — #else
126     Записывает в ShadowMaskRay.ShadowFactor значение float(ShadowMask & SHADOW_FACTOR_BITS_MASK) / SHADOW_FACTOR_BITS_MASK
128 Записывает в ShadowMaskRay.bShadowFactorComplete значение (ShadowMask & SHADOW_FACTOR_COMPLETE_BITS_MASK) != 0
```

<a id="sym-923487"></a>

## WriteShadowMaskRay

Shaders/Private/Lumen/LumenSceneDirectLighting.ush, строка 131 · function

```
void WriteShadowMaskRay(FShadowMaskRay Ray,uint CardTileIndex,uint2 CoordInCardTile,const bool bClearExistingMask)
```

AST · строки 131–155

```
133 Ветка препроцессора — #if LUMEN_COLORED_LIGHT_FUNCTION_ATLAS
134   Объявляет — uint Mask = GetMaskFromColoredShadowFactor(Ray.ShadowFactor);
135   Ветка препроцессора — #else
136     Объявляет — uint Mask = uint(Ray.ShadowFactor * SHADOW_FACTOR_BITS_MASK);
139 Если (Ray.bShadowFactorComplete)
141   Обновляет Mask операцией |= с SHADOW_FACTOR_COMPLETE_BITS_MASK
144 Объявляет — uint BitOffset = SHADOW_MASK_RAY_BITS * (CoordInCardTile.x + CoordInCardTile.y * CARD_TILE_SIZE);
146 Если (bClearExistingMask)
148   Вызывает InterlockedAnd(RWShadowMaskTiles[SHADOW_MASK_CARD_TILE_DWORDS * CardTileIndex + BitOffset / 32], ~(SHADOW_MASK_RAY_BITS_MASK << (BitOffset % 32)))
151 Если (Mask != 0)
153   Вызывает InterlockedOr(RWShadowMaskTiles[SHADOW_MASK_CARD_TILE_DWORDS * CardTileIndex + BitOffset / 32], Mask << (BitOffset % 32))
```

<a id="sym-923488"></a>

## LoadLumenLightInfluenceSphere

Shaders/Private/Lumen/LumenSceneDirectLighting.ush, строка 217 · function

```
float4 LoadLumenLightInfluenceSphere(uint LightIndex)
```

Возвращает результат индексирования LumenLightInfluenceSpheres значением LightIndex. Проверка допустимости индекса внутри оператора [] зависит от типа LumenLightInfluenceSpheres.

AST · строки 217–220

```
219 Возвращает LumenLightInfluenceSpheres[LightIndex]
```

<a id="sym-923489"></a>

## LoadLumenLight

Shaders/Private/Lumen/LumenSceneDirectLighting.ush, строка 222 · function

```
FLumenLight LoadLumenLight(uint LightIndex,float3 PreViewTranslation,float Exposure)
```

AST · строки 222–272

```
224 Объявляет — FLumenPackedLight PackedLight = LumenPackedLights[LightIndex];
226 Объявляет — FDFVector3 WorldPosition = MakeDFVector3(PackedLight.WorldPositionHigh, PackedLight.WorldPositionLow);
228 Объявляет — FDeferredLightData DeferredLightData = (FDeferredLightData)0;
229 Записывает в DeferredLightData.TranslatedWorldPosition значение DFHackToFloat(WorldPosition) + PreViewTranslation
230 Записывает в DeferredLightData.InvRadius значение PackedLight.InvRadius
231 Записывает в DeferredLightData.Color значение PackedLight.Color * InverseExposureLerp(Exposure, PackedLight.InverseExposureBlend)
232 Записывает в DeferredLightData.FalloffExponent значение PackedLight.FalloffExponent
233 Записывает в DeferredLightData.Direction значение PackedLight.Direction
234 Записывает в DeferredLightData.Tangent значение PackedLight.Tangent
235 Записывает в DeferredLightData.SpotAngles значение PackedLight.SpotAngles
236 Записывает в DeferredLightData.SourceRadius значение PackedLight.SourceRadius
237 Записывает в DeferredLightData.SourceLength значение PackedLight.SourceLength
238 Записывает в DeferredLightData.SoftSourceRadius значение PackedLight.SoftSourceRadius
239 Записывает в DeferredLightData.DiffuseScale значение UnpackFloat2FromUInt(PackedLight.DiffuseAndSpecularScale).x
240 Записывает в DeferredLightData.SpecularScale значение UnpackFloat2FromUInt(PackedLight.DiffuseAndSpecularScale).y
241 Записывает в DeferredLightData.ContactShadowLength значение 0.0f
242 Записывает в DeferredLightData.ContactShadowLengthInWS значение false
243 Записывает в DeferredLightData.DistanceFadeMAD значение 0.0f
244 Записывает в DeferredLightData.ShadowMapChannelMask значение 0.0f
245 Записывает в DeferredLightData.ShadowedBits значение BitFieldExtractU32(PackedLight.LightFunctionAtlasIndex_bHasShadowMask_bIsStandalone_bCastDynamicShadows, 1, 29) != 0 ? 3 : 0
246 Записывает в DeferredLightData.RectLightData.BarnCosAngle значение PackedLight.RectLightBarnCosAngle
247 Записывает в DeferredLightData.RectLightData.BarnLength значение PackedLight.RectLightBarnLength
248 Записывает в DeferredLightData.RectLightData.AtlasData.AtlasUVScale значение PackedLight.SinCosConeAngleOrRectLightAtlasUVScale
249 Записывает в DeferredLightData.RectLightData.AtlasData.AtlasUVOffset значение PackedLight.RectLightAtlasUVOffset
250 Записывает в DeferredLightData.RectLightData.AtlasData.AtlasMaxLevel значение PackedLight.RectLightAtlasMaxLevel
251 Записывает в DeferredLightData.bInverseSquared значение PackedLight.FalloffExponent == 0.0f
252 Записывает в DeferredLightData.bRadialLight значение PackedLight.LightType != LIGHT_TYPE_DIRECTIONAL
253 Записывает в DeferredLightData.bSpotLight значение PackedLight.LightType == LIGHT_TYPE_SPOT
254 Записывает в DeferredLightData.bRectLight значение PackedLight.LightType == LIGHT_TYPE_RECT
255 Записывает в DeferredLightData.IESAtlasIndex значение PackedLight.IESAtlasIndex
256 Записывает в DeferredLightData.LightFunctionAtlasLightIndex значение PackedLight.LightFunctionAtlasIndex_bHasShadowMask_bIsStandalone_bCastDynamicShadows & 0x1FFFFFFF
258 Объявляет — FLumenLight LumenLight = (FLumenLight)0;
259 Записывает в LumenLight.DeferredLightData значение DeferredLightData
260 Записывает в LumenLight.InfluenceSphere значение LoadLumenLightInfluenceSphere(LightIndex)
261 Записывает в LumenLight.ProxyPosition значение DFHackToFloat(WorldPosition)
262 Записывает в LumenLight.ProxyRadius значение rcp(PackedLight.InvRadius)
263 Записывает в LumenLight.ProxyDirection значение -PackedLight.Direction
264 Записывает в LumenLight.CosConeAngle значение PackedLight.SinCosConeAngleOrRectLightAtlasUVScale.y
265 Записывает в LumenLight.SinConeAngle значение PackedLight.SinCosConeAngleOrRectLightAtlasUVScale.x
266 Записывает в LumenLight.VirtualShadowMapId значение 0
267 Записывает в LumenLight.bHasShadowMask значение PackedLight.LightFunctionAtlasIndex_bHasShadowMask_bIsStandalone_bCastDynamicShadows >> 31
268 Записывает в LumenLight.bIsStandaloneLight значение BitFieldExtractU32(PackedLight.LightFunctionAtlasIndex_bHasShadowMask_bIsStandalone_bCastDynamicShadows, 1, 30)
269 Записывает в LumenLight.LightingChannelMask значение PackedLight.LightingChannelMask
270 Записывает в LumenLight.Type значение PackedLight.LightType
271 Возвращает LumenLight
```

<a id="sym-923490"></a>

## GetLumenLightFunction

Shaders/Private/Lumen/LumenSceneDirectLighting.ush, строка 278 · function

```
float GetLumenLightFunction(float3 TranslatedWorldPosition)
```

AST · строки 278–297

```
280 Объявляет — float4 LightVector = mul(float4(TranslatedWorldPosition, 1), LightFunctionTranslatedWorldToLight);
281 Объявляет — float3 LightFunction = GetLightFunctionColor(LightVector.xyz / LightVector.w, TranslatedWorldPosition);
283 Объявляет — float GreyScale = dot(LightFunction, .3333f).x;
286 Объявляет — float ViewDistance = GetDistanceToCameraFromViewVector(PrimaryView.TranslatedWorldCameraOrigin - TranslatedWorldPosition);
288 Объявляет — float DistanceFadeAlpha = saturate((LightFunctionParameters2.x - ViewDistance) / (LightFunctionParameters2.x * .2f));
290 Записывает в GreyScale значение lerp(LightFunctionParameters2.y, GreyScale, DistanceFadeAlpha)
293 Записывает в GreyScale значение lerp(LightFunctionParameters2.y, GreyScale, LightFunctionParameters.y)
296 Возвращает saturate(GreyScale)
```

<a id="sym-923491"></a>

## PackLumenSampleCoord

Shaders/Private/Lumen/LumenSceneDirectLighting.ush, строка 306 · function

```
uint PackLumenSampleCoord(uint2 Coord,uint LayerIndex)
```

AST · строки 306–309

```
308 Возвращает PackTileCoord12bits(Coord) | (LayerIndex << 24u)
```

<a id="sym-923492"></a>

## PackLumenSampleCoord

Shaders/Private/Lumen/LumenSceneDirectLighting.ush, строка 311 · function

```
uint PackLumenSampleCoord(FLumenSampleCoord In)
```

Возвращает результат PackLumenSampleCoord с аргументами In.Coord, In.LayerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает PackLumenSampleCoord(In.Coord, In.LayerIndex)
```

<a id="sym-923493"></a>

## UnpackLumenSampleCoord

Shaders/Private/Lumen/LumenSceneDirectLighting.ush, строка 316 · function

```
FLumenSampleCoord UnpackLumenSampleCoord(uint In)
```

AST · строки 316–322

```
318 Объявляет — FLumenSampleCoord Out;
319 Записывает в Out.Coord значение UnpackTileCoord12bits(In)
320 Записывает в Out.LayerIndex значение (In >> 24u)
321 Возвращает Out
```

<a id="sym-923494"></a>

## PackLumenSampleSceneData

Shaders/Private/Lumen/LumenSceneDirectLighting.ush, строка 332 · function

```
float4 PackLumenSampleSceneData(float3 InPosition,float3 InNormal,uint InViewIndex,bool bHeightfield)
```

AST · строки 332–343

```
334 Объявляет — uint Packed = 0;
336 Объявляет — const float2 Result = UnitVectorToOctahedron(InNormal);
337 Объявляет — const uint2 PackedXY = uint2(clamp(Result * 2047.0f + 2048.0f, 0.0f, 4095.0f));
338 Записывает в Packed значение PackedXY.x | (PackedXY.y << 12)
340 Обновляет Packed операцией |= с InViewIndex << 24
341 Обновляет Packed операцией |= с bHeightfield ? (1u<<26) : 0u
342 Возвращает float4(InPosition, asfloat(Packed))
```

<a id="sym-923495"></a>

## UnpackLumenSampleSceneData

Shaders/Private/Lumen/LumenSceneDirectLighting.ush, строка 345 · function

```
FLumenSampleSceneData UnpackLumenSampleSceneData(float4 In)
```

AST · строки 345–358

```
347 Объявляет — const uint Packed = asuint(In.w);
348 Объявляет — const int2 XY12Bits = int2(0xFFF & Packed, 0xFFF & (Packed >> 12));
349 Объявляет — const float2 xy = float2(XY12Bits - 2048) / 2047.0f;
351 Объявляет — FLumenSampleSceneData Out;
352 Записывает в Out.TranslatedWorldPosition значение In.xyz
353 Записывает в Out.WorldNormal значение OctahedronToUnitVector(xy)
354 Записывает в Out.ViewIndex значение BitFieldExtractU32(Packed, 2, 24)
355 Записывает в Out.bHeightfield значение BitFieldExtractU32(Packed, 1, 26)
357 Возвращает Out
```

<a id="sym-923496"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenSceneDirectLightingCulling.usf, строка 49 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923497"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenSceneDirectLightingCulling.usf, строка 85 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923498"></a>

## InterlockedAdd

Shaders/Private/Lumen/LumenSceneDirectLightingCulling.usf, строка 89 · prototype

```
InterlockedAdd(RWCardTileAllocator[0],SharedTileAllocator,SharedGlobalTileOffset)
```

Вхождение вызова · строки 89–89

```
89 В теле другой функции вызывается InterlockedAdd(RWCardTileAllocator[0], SharedTileAllocator, SharedGlobalTileOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923499"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenSceneDirectLightingCulling.usf, строка 92 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923500"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenSceneDirectLightingCulling.usf, строка 145 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923501"></a>

## InterlockedMax

Shaders/Private/Lumen/LumenSceneDirectLightingCulling.usf, строка 160 · prototype

```
InterlockedMax(SharedMaxTileDepth,asuint (Depth))
```

Вхождение вызова · строки 160–160

```
160 В теле другой функции вызывается InterlockedMax(SharedMaxTileDepth, asuint(Depth)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923502"></a>

## InterlockedMin

Shaders/Private/Lumen/LumenSceneDirectLightingCulling.usf, строка 161 · prototype

```
InterlockedMin(SharedMinTileDepth,asuint (Depth))
```

Вхождение вызова · строки 161–161

```
161 В теле другой функции вызывается InterlockedMin(SharedMinTileDepth, asuint(Depth)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923503"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenSceneDirectLightingCulling.usf, строка 166 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923504"></a>

## GetCardTileDepthRange

Shaders/Private/Lumen/LumenSceneDirectLightingCulling.usf, строка 181 · function

```
float2 GetCardTileDepthRange(uint CardTileIndex)
```

AST · строки 181–190

```
183 Если (CullToCardTileDepthRange)
185   Объявляет — uint Packed = CardTileDepthRanges[CardTileIndex];
186   Возвращает float2(f16tof32(Packed & 0xFFFF), f16tof32(Packed >> 16))
189 Возвращает float2(0.0f, 1.0f)
```

<a id="sym-923505"></a>

## DoesLightInfluenceSphereAffectCardPageUVRange

Shaders/Private/Lumen/LumenSceneDirectLightingCulling.usf, строка 192 · function

```
bool DoesLightInfluenceSphereAffectCardPageUVRange(float4 InfluenceSphere,FLumenCardPageData CardPage,FLumenCardData Card,float2 UVMin,float2 UVMax,float2 CardTileDepthRange)
```

AST · строки 192–201

```
194 Объявляет — float3 CardPageLocalCenter;
195 Объявляет — float3 CardPageLocalExtent;
196 Вызывает GetCardLocalBBox(CardPage, Card, UVMin, UVMax, CardTileDepthRange, CardPageLocalCenter, CardPageLocalExtent)
198 Объявляет — float3 LightInfluenceSphereLocalCenter = mul(InfluenceSphere.xyz - Card.Origin, Card.WorldToLocalRotation);
199 Объявляет — const float BoxDistanceSq = ComputeSquaredDistanceFromBoxToPoint(CardPageLocalCenter, CardPageLocalExtent, LightInfluenceSphereLocalCenter);
200 Возвращает BoxDistanceSq < InfluenceSphere.w * InfluenceSphere.w
```

<a id="sym-923506"></a>

## DoesLightAffectCardPageUVRange

Shaders/Private/Lumen/LumenSceneDirectLightingCulling.usf, строка 204 · function

```
bool DoesLightAffectCardPageUVRange(FLumenLight LumenLight,FLumenCardPageData CardPage,FLumenCardData Card,float2 UVMin,float2 UVMax,float2 CardTileDepthRange,inout float3 OutCardPageWorldCenter)
```

AST · строки 204–259

```
207 Если (!(Card.LightingChannelMask & LumenLight.LightingChannelMask))
209   Возвращает false
212 Объявляет — float3 CardPageLocalCenter;
213 Объявляет — float3 CardPageLocalExtent;
214 Вызывает GetCardLocalBBox(CardPage, Card, UVMin, UVMax, CardTileDepthRange, CardPageLocalCenter, CardPageLocalExtent)
216 Объявляет — float3 CardPageWorldCenter = mul(Card.WorldToLocalRotation, CardPageLocalCenter) + Card.Origin;
217 Объявляет — float3 CardPageWorldExtent = mul(abs(Card.WorldToLocalRotation), CardPageLocalExtent);
218 Объявляет — float CardPageWorldBoundingSphere = length(CardPageLocalExtent);
219 Записывает в OutCardPageWorldCenter значение CardPageWorldCenter
221 Объявляет — const uint LightType = LumenLight.Type;
222 Объявляет — const float3 LightPosition = LumenLight.ProxyPosition;
223 Объявляет — const float3 LightDirection = LumenLight.ProxyDirection;
224 Объявляет — const float LightRadius = LumenLight.ProxyRadius;
226 Если (LightType == LIGHT_TYPE_DIRECTIONAL)
228   Возвращает true
230 Иначе
230   Если (LightType == LIGHT_TYPE_POINT)
233     Возвращает true
235   Иначе
235     Если (LightType == LIGHT_TYPE_SPOT)
237       Объявляет — float CosConeAngle = LumenLight.CosConeAngle;
238       Объявляет — float SinConeAngle = LumenLight.SinConeAngle;
240       Объявляет — float ConeAxisDistance = dot(CardPageWorldCenter - LightPosition, LightDirection);
241       Объявляет — float2 ConeAxisDistanceMinMax = float2(ConeAxisDistance + CardPageWorldBoundingSphere, ConeAxisDistance - CardPageWorldBoundingSphere);
244       Возвращает SphereIntersectCone(float4(CardPageWorldCenter, CardPageWorldBoundingSphere), LightPosition, LightDirection, CosConeAngle, SinConeAngle) && ConeAxisDistanceMinMax.x > 0 && ConeAxisDistanceMinMax.y < LightRadius
247     Иначе
247       Если (LightType == LIGHT_TYPE_RECT)
250         Объявляет — float4 BackPlane = float4(LightDirection, dot(LightPosition, LightDirection));
251         Объявляет — float DistanceFromBoxCenterToPlane = dot(BackPlane.xyz, CardPageWorldCenter) - BackPlane.w;
252         Объявляет — float MaxExtent = dot(CardPageWorldExtent, abs(BackPlane.xyz));
253         Объявляет — bool bInFrontOfPlane = DistanceFromBoxCenterToPlane + MaxExtent > 0.0f;
254         Возвращает bInFrontOfPlane
258 Возвращает false
```

<a id="sym-923507"></a>

## InitLightSampleAccumulator

Shaders/Private/Lumen/LumenSceneDirectLightingCulling.usf, строка 285 · function

```
FLightSampleAccumulator InitLightSampleAccumulator()
```

AST · строки 285–293

```
287 Объявляет — FLightSampleAccumulator LightSampleAccumulator = (FLightSampleAccumulator)0;
288 Цикл — for (uint PackedSampleIndex = 0; PackedSampleIndex < MAX_LIGHT_SAMPLES; ++PackedSampleIndex)
290   Записывает в LightSampleAccumulator.PackedSamples[PackedSampleIndex] значение 0
292 Возвращает LightSampleAccumulator
```

<a id="sym-923508"></a>

## PackLightSample

Shaders/Private/Lumen/LumenSceneDirectLightingCulling.usf, строка 295 · function

```
uint PackLightSample(FLightSample LightSample)
```

AST · строки 295–302

```
297 Объявляет — uint PackedLightSample = LightSample.LightIndex & 0x3FFF;
298 Обновляет PackedLightSample операцией |= с (LightSample.LightType << 14u) & 0xC000
299 Обновляет PackedLightSample операцией |= с LightSample.bHasShadowMask ? 0x10000 : 0
300 Обновляет PackedLightSample операцией |= с (asuint(LightSample.Weight) << 1u) & 0xFFFE0000
301 Возвращает PackedLightSample
```

<a id="sym-923509"></a>

## UnpackLightSample

Shaders/Private/Lumen/LumenSceneDirectLightingCulling.usf, строка 304 · function

```
FLightSample UnpackLightSample(uint PackedLightSample)
```

AST · строки 304–312

```
306 Объявляет — FLightSample LightSample = (FLightSample)0;
307 Записывает в LightSample.LightIndex значение PackedLightSample & 0x3FFF
308 Записывает в LightSample.LightType значение BitFieldExtractU32(PackedLightSample, 2, 14)
309 Записывает в LightSample.bHasShadowMask значение PackedLightSample & 0x10000 ? true : false
310 Записывает в LightSample.Weight значение 0.0f
311 Возвращает LightSample
```

<a id="sym-923510"></a>

## AddLightSample

Shaders/Private/Lumen/LumenSceneDirectLightingCulling.usf, строка 314 · function

```
void AddLightSample(inout FLightSampleAccumulator LightSampleAccumulator,FLightSample LightSample)
```

AST · строки 314–334

```
316 Объявляет — uint PackedLightSample = PackLightSample(LightSample);
319 Цикл — for (uint PackedSampleIndex = 0; PackedSampleIndex < MAX_LIGHT_SAMPLES; ++PackedSampleIndex)
321   Объявляет — uint Temp = LightSampleAccumulator.PackedSamples[PackedSampleIndex];
322   Если (PackedLightSample > Temp)
324     Записывает в LightSampleAccumulator.PackedSamples[PackedSampleIndex] значение PackedLightSample
325     Записывает в PackedLightSample значение Temp
326     Ветка препроцессора — #if MAX_LIGHT_SAMPLES <= 16 // workaround for a shader compiler bug
327       Если (PackedLightSample == 0)
329         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-923511"></a>

## GetLightWeight

Shaders/Private/Lumen/LumenSceneDirectLightingCulling.usf, строка 336 · function

```
float GetLightWeight(FLumenLight LumenLight,float3 TranslatedWorldPosition)
```

AST · строки 336–363

```
338 Объявляет — FDeferredLightData LightData = LumenLight.DeferredLightData;
339 Объявляет — float Weight = Luminance(LightData.Color);
341 Если (LightData.bRadialLight)
343   Объявляет — float3 L = LightData.Direction;
344   Объявляет — float3 ToLight = L;
345   Обновляет Weight операцией *= с GetLocalLightAttenuation(TranslatedWorldPosition, LightData, ToLight, L)
347   Объявляет — float Attenuation = 1.0f;
348   Если (LightData.bRectLight)
350     Объявляет — FRect Rect = GetRect(ToLight, LightData);
351     Записывает в Attenuation значение IntegrateLight(Rect)
353   Иначе
355     Объявляет — FCapsuleLight Capsule = GetCapsule(ToLight, LightData);
356     Записывает в Capsule.DistBiasSqr значение 0
357     Записывает в Attenuation значение IntegrateLight(Capsule, LightData.bInverseSquared)
359   Обновляет Weight операцией *= с Attenuation
362 Возвращает Weight
```

<a id="sym-923512"></a>

## GetGroupMax

Shaders/Private/Lumen/LumenSceneDirectLightingCulling.usf, строка 369 · function

```
uint GetGroupMax(uint GroupThreadIndex,uint Value)
```

AST · строки 369–403

```
371 Объявляет — uint WaveLaneCount = 1;
373 Ветка препроцессора — #if WAVE_OP_WAVE_SIZE > 0
374   Записывает в WaveLaneCount значение WaveGetLaneCount()
375   Записывает в Value значение WaveActiveMax(Value)
378 Если (WaveLaneCount < THREADGROUP_SIZE)
380   Объявляет — uint WaveIndex = GroupThreadIndex / WaveLaneCount;
382   Если (GroupThreadIndex % WaveLaneCount == 0)
384     Записывает в SharedScratchMemory[WaveIndex] значение Value
387   Цикл — for (uint Stride = THREADGROUP_SIZE / WaveLaneCount / 2; Stride >= 1; Stride /= 2)
389     Вызывает GroupMemoryBarrierWithGroupSync()
391     Если (GroupThreadIndex < Stride)
393       Записывает в SharedScratchMemory[GroupThreadIndex] значение max(SharedScratchMemory[GroupThreadIndex], SharedScratchMemory[GroupThreadIndex + Stride])
397   Вызывает GroupMemoryBarrierWithGroupSync()
399   Записывает в Value значение SharedScratchMemory[0]
402 Возвращает Value
```

<a id="sym-923513"></a>

## GroupReadThreadFirst

Shaders/Private/Lumen/LumenSceneDirectLightingCulling.usf, строка 405 · function

```
uint GroupReadThreadFirst(uint GroupThreadIndex,uint Value)
```

AST с фрагментами · строки 405–428

```
407 Ветка препроцессора — #if WAVE_OP_WAVE_SIZE > 0
408   Если (WaveGetLaneCount() >= THREADGROUP_SIZE)
410     Записывает в Value значение WaveReadLaneFirst(Value)
412   Фрагмент с неоднозначным синтаксисом — else
415 Вызывает GroupMemoryBarrierWithGroupSync()
417 Если (GroupThreadIndex == 0)
419   Записывает в SharedScratchMemory[0] значение Value
422 Вызывает GroupMemoryBarrierWithGroupSync()
424 Записывает в Value значение SharedScratchMemory[0]
427 Возвращает Value
```

<a id="sym-923514"></a>

## WAVESIZE

Shaders/Private/Lumen/LumenSceneDirectLightingCulling.usf, строка 434 · function

```
WAVESIZE(WAVE_OP_WAVE_SIZE)
```

Текст тела в диапазоне Ctags · строки 434–593

```
442 Директива препроцессора — #if ONE_GROUP_PER_TILE
443 Строка реализации — uint CardTileIndex = GroupId.x;
444 Директива препроцессора — #else
446 Строка реализации — uint CardTileIndex = DispatchThreadId.x;
447 Директива препроцессора — #endif
449 Строка реализации — FLightSampleAccumulator LightSampleAccumulator = InitLightSampleAccumulator();
451 Условие в исходнике — if (CardTileIndex < CardTileAllocator[0])
453 Строка реализации — FCardTileData CardTile = UnpackCardTileData(CardTiles[CardTileIndex]);
454 Строка реализации — FLumenCardPageData CardPage = GetLumenCardPageData(CardTile.CardPageIndex);
455 Строка реализации — uint PackedOffsetNum = 0;
457 Условие в исходнике — if (CardPage.CardIndex >= 0)
459 Строка реализации — FLumenCardData Card = GetLumenCardData(CardPage.CardIndex);
461 Строка реализации — const uint2 SizeInTiles = CardPage.SizeInTexels / CARD_TILE_SIZE;
462 Строка реализации — float2 UVMin = float2(CardTile.TileCoord) / SizeInTiles;
463 Строка реализации — float2 UVMax = float2(CardTile.TileCoord + 1) / SizeInTiles;
465 Строка реализации — float SwapY = UVMin.y;
466 Строка реализации — UVMin.y = 1.0f - UVMax.y;
467 Строка реализации — UVMax.y = 1.0f - SwapY;
469 Строка реализации — float2 CardTileDepthRange = GetCardTileDepthRange(CardTileIndex);
471 Строка реализации — uint ViewIndex = GetCardViewIndex(CardPage, Card, UVMin, UVMax, CardTileDepthRange, NumViews, true);
474 Директива препроцессора — #if ONE_GROUP_PER_TILE
475 Цикл — for (uint LightIndex = GroupThreadId.x; LightIndex < NumLights; LightIndex += THREADGROUP_SIZE)
476 Директива препроцессора — #else
477 Цикл — for (uint LightIndex = 0; LightIndex < NumLights; ++LightIndex)
478 Директива препроцессора — #endif
480 Условие в исходнике — if (DoesLightInfluenceSphereAffectCardPageUVRange(LoadLumenLightInfluenceSphere(LightIndex), CardPage, Card, UVMin, UVMax, CardTileDepthRange))
482 Строка реализации — const FDFVector3 PreViewTranslation = GetPreViewTranslation(ViewIndex);
483 Строка реализации — FLumenLight LumenLight = LoadLumenLight(LightIndex, DFHackToFloat(PreViewTranslation), GetViewExposure(ViewIndex));
485 Строка реализации — float3 CardPageWorldCenter = 0.0f; // LWC_TODO:
486 Строка реализации — bool bLightAffectsCard = DoesLightAffectCardPageUVRange(LumenLight, CardPage, Card, UVMin, UVMax, CardTileDepthRange, CardPageWorldCenter);
487 Условие в исходнике — if (bLightAffectsCard)
490 Строка реализации — float3 TranslatedWorldPosition = CardPageWorldCenter + DFHackToFloat(PrimaryView.PreViewTranslation);
492 Строка реализации — FLightSample LightSample;
493 Строка реализации — LightSample.Weight = GetLightWeight(LumenLight, TranslatedWorldPosition);
494 Строка реализации — LightSample.LightIndex = LightIndex;
495 Строка реализации — LightSample.LightType = LumenLight.bIsStandaloneLight ? 0 : LumenLight.Type;
496 Строка реализации — LightSample.bHasShadowMask = LumenLight.bHasShadowMask;
497 Строка реализации — AddLightSample(LightSampleAccumulator, LightSample);
502 Директива препроцессора — #if ONE_GROUP_PER_TILE
503 Строка реализации — FLightSampleAccumulator MergedLightSampleAccumulator;
504 Строка реализации — uint NumPackedLightSamples = 0;
505 Строка реализации — uint PackedSampleIndex = 0;
507 Условие цикла — while (NumPackedLightSamples < MAX_LIGHT_SAMPLES)
509 Строка реализации — uint PackedSample = 0;
510 Условие в исходнике — if (PackedSampleIndex < MAX_LIGHT_SAMPLES)
512 Строка реализации — PackedSample = LightSampleAccumulator.PackedSamples[PackedSampleIndex];
515 Строка реализации — uint SelectedPackedSample = GetGroupMax(GroupThreadId.x, PackedSample);
516 Условие в исходнике — if (SelectedPackedSample == 0)
518 Строка реализации — break;
521 Строка реализации — PackedSampleIndex += SelectedPackedSample == PackedSample ? 1 : 0;
522 Строка реализации — MergedLightSampleAccumulator.PackedSamples[NumPackedLightSamples] = SelectedPackedSample;
523 Строка реализации — ++NumPackedLightSamples;
526 Строка реализации — LightSampleAccumulator = MergedLightSampleAccumulator;
527 Директива препроцессора — #else
528 Строка реализации — uint NumPackedLightSamples = 0;
529 Цикл — for (uint PackedSampleIndex = 0; PackedSampleIndex < MAX_LIGHT_SAMPLES; ++PackedSampleIndex)
531 Условие в исходнике — if (LightSampleAccumulator.PackedSamples[PackedSampleIndex] > 0)
533 Строка реализации — ++NumPackedLightSamples;
536 Директива препроцессора — #endif
538 Строка реализации — uint LightTileOffset = 0;
539 Директива препроцессора — #if ONE_GROUP_PER_TILE
540 Условие в исходнике — if (NumPackedLightSamples > 0 && GroupThreadId.x == 0)
541 Директива препроцессора — #else
542 Условие в исходнике — if (NumPackedLightSamples > 0)
543 Директива препроцессора — #endif
545 Строка реализации — InterlockedAdd(RWLightTileAllocator[0], NumPackedLightSamples, LightTileOffset);
548 Директива препроцессора — #if ONE_GROUP_PER_TILE
549 Строка реализации — LightTileOffset = GroupReadThreadFirst(GroupThreadId.x, LightTileOffset);
551 Цикл — for (uint LightSampleIndex = GroupThreadId.x; LightSampleIndex < NumPackedLightSamples; LightSampleIndex += THREADGROUP_SIZE)
552 Директива препроцессора — #else
553 Цикл — for (uint LightSampleIndex = 0; LightSampleIndex < NumPackedLightSamples; ++LightSampleIndex)
554 Директива препроцессора — #endif
556 Строка реализации — FLightSample LightSample = UnpackLightSample(LightSampleAccumulator.PackedSamples[LightSampleIndex]);
559 Строка реализации — FLightTileForCompactionPass LightTile;
560 Строка реализации — LightTile.LightIndex = LightSample.LightIndex;
561 Строка реализации — LightTile.ViewIndex = ViewIndex;
562 Строка реализации — LightTile.bHasShadowMask = LightSample.bHasShadowMask;
563 Строка реализации — LightTile.CardTileIndex = CardTileIndex;
564 Строка реализации — LightTile.CulledLightIndex = LightSampleIndex;
565 Строка реализации — LightTile.LightType = LightSample.LightType;
566 Строка реализации — RWLightTiles[LightTileOffset + LightSampleIndex] = PackLightTileForCompactionPass(LightTile);
568 Строка реализации — uint SlotIndex = bUseLightTilesPerLightType != 0 && LightSample.LightType > 0 ?
569 Строка реализации — LightSample.LightType - 1 :
570 Строка реализации — NUM_BATCHABLE_LIGHT_TYPES + LightSample.LightIndex;
571 Строка реализации — InterlockedAdd(RWLightTileAllocatorPerLight[SlotIndex * NumViews + ViewIndex], 1);
574 Директива препроцессора — #if ONE_GROUP_PER_TILE
575 Условие в исходнике — if (NumPackedLightSamples > 0 && GroupThreadId.x == 0)
576 Директива препроцессора — #else
577 Условие в исходнике — if (NumPackedLightSamples > 0)
578 Директива препроцессора — #endif
580 Строка реализации — uint CardLightTilesOffset;
581 Строка реализации — InterlockedAdd(RWLightTileAllocatorForPerCardTileDispatch[0], NumPackedLightSamples, CardLightTilesOffset);
582 Строка реализации — PackedOffsetNum = (NumPackedLightSamples << 24) | CardLightTilesOffset;
586 Директива препроцессора — #if ONE_GROUP_PER_TILE
587 Условие в исходнике — if (GroupThreadId.x == 0)
588 Директива препроцессора — #endif
590 Строка реализации — RWLightTileOffsetNumPerCardTile[CardTileIndex] = PackedOffsetNum;
```

<a id="sym-923515"></a>

## LumenDirectLightingHardwareRayTracingIndirectArgsCS

Shaders/Private/Lumen/LumenSceneDirectLightingHardwareRayTracing.usf, строка 41 · function

```
[numthreads (1,1,1)]void LumenDirectLightingHardwareRayTracingIndirectArgsCS()
```

AST · строки 41–53

```
43 Объявляет — uint GroupOf64Traces = DispatchLightTilesIndirectArgs[0];
44 Если (bStochastic)
46   Записывает в GroupOf64Traces значение DivideAndRoundUp64(GroupOf64Traces)
49 Вызывает WriteDispatchIndirectArgs(RWHardwareRayTracingIndirectArgs, 0, (CARD_TILE_SIZE * CARD_TILE_SIZE + OutputThreadGroupSize.x - 1) / OutputThreadGroupSize.x, (GroupOf64Traces + OutputThreadGroupSize.y - 1) / OutputThreadGroupSize.y, 1)
```

<a id="sym-923516"></a>

## IsRayOccluded

Shaders/Private/Lumen/LumenSceneDirectLightingHardwareRayTracing.usf, строка 87 · function

```
bool IsRayOccluded(FLumenMinimalRayResult RayResult)
```

AST · строки 87–90

```
89 Возвращает RayResult.bHit || !RayResult.bCompleted
```

<a id="sym-923517"></a>

## IsRayOccluded

Shaders/Private/Lumen/LumenSceneDirectLightingHardwareRayTracing.usf, строка 92 · function

```
bool IsRayOccluded(FRayTracedLightingResult RayResult)
```

AST · строки 92–95

```
94 Возвращает RayResult.bIsHit || !RayResult.bIsCompleted
```

<a id="sym-923518"></a>

## GetLumenLightData

Shaders/Private/Lumen/LumenSceneDirectLightingHardwareRayTracing.usf, строка 106 · function

```
FLumenLight GetLumenLightData(uint LightIndex,uint ViewIndex)
```

AST · строки 106–110

```
108 Объявляет — const FDFVector3 PreViewTranslation = GetPreViewTranslation(ViewIndex);
109 Возвращает LoadLumenLight(LightIndex, DFHackToFloat(PreViewTranslation), GetViewExposure(ViewIndex))
```

<a id="sym-923519"></a>

## GetLightSampleTrace

Shaders/Private/Lumen/LumenSceneDirectLightingHardwareRayTracing.usf, строка 116 · function

```
FLightSampleTrace GetLightSampleTrace(float3 TranslatedWorldPosition,uint LocalLightIndex,uint2 SampleCoord,uint ViewIndex)
```

AST · строки 116–147

```
118 Объявляет — const float2 LightSampleRandom = BlueNoiseVec2(SampleCoord, MegaLightsStateFrameIndex);
120 Объявляет — FLightSampleTrace LightSampleTrace;
121 Записывает в LightSampleTrace.Direction значение 0.0f
122 Записывает в LightSampleTrace.Distance значение 0.0f
124 Если (LocalLightIndex != MAX_LOCAL_LIGHT_INDEX)
126   Объявляет — const FDeferredLightData LightData = GetLumenLightData(LocalLightIndex, ViewIndex).DeferredLightData;
127   Объявляет — const FLightShaderParameters LightParameters = ConvertToLightShaderParameters(LightData);
129   Объявляет — float3 Unused;
130   Объявляет — float Unused2;
132   Объявляет — bool bValid = GenerateShadowRay( LightParameters, LightData.bSpotLight, LightData.bRectLight, !LightData.bRadialLight, TranslatedWorldPosition, float3(0, 0, 0), LightSampleRandom, Unused, LightSampleTrace.Direction, Unused2, LightSampleTrace.Distance);
146 Возвращает LightSampleTrace
```

<a id="sym-923520"></a>

## LUMEN_HARDWARE_RAY_TRACING_ENTRY

Shaders/Private/Lumen/LumenSceneDirectLightingHardwareRayTracing.usf, строка 150 · function

```
LUMEN_HARDWARE_RAY_TRACING_ENTRY(LumenSceneDirectLightingHardwareRayTracing)
```

AST · строки 150–419

```
152 Объявляет — const uint ThreadIndex = DispatchThreadIndex.x;
153 Объявляет — const uint GroupIndex = DispatchThreadIndex.y;
154 Объявляет — const uint ShadowTraceIndex = GroupIndex * 64 + ThreadIndex;
156 Ветка препроцессора — #if USE_STOCHASTIC
157   Если (ShadowTraceIndex < CompactedLightSampleAllocator[0])
159     Объявляет — const FLumenSampleCoord SampleCoord = UnpackLumenSampleCoord(CompactedLightSampleData[ShadowTraceIndex]);
160     Объявляет — const FLumenSampleSceneData SceneData = UnpackLumenSampleSceneData(LumenSceneData[SampleCoord.Coord]);
161     Объявляет — FLightSample LightSample = UnpackLightSample(RWLightSamples[uint3(SampleCoord.Coord, SampleCoord.LayerIndex)]);
162     Объявляет — const FLumenLight LumenLight = GetLumenLightData(LightSample.LocalLightIndex, SceneData.ViewIndex);
166     Объявляет — float3 L = LumenLight.DeferredLightData.Direction;
167     Объявляет — float3 ToLight = L;
168     Объявляет — float NearFieldTMax = MaxTraceDistance;
169     Объявляет — float FarFieldTMax = FarFieldMaxTraceDistance;
171     Если (LumenLight.Type != LIGHT_TYPE_DIRECTIONAL)
173       Записывает в ToLight значение LumenLight.DeferredLightData.TranslatedWorldPosition - SceneData.TranslatedWorldPosition
174       Объявляет — float LengthToLight = max(length(ToLight) - HardwareRayTracingEndBias, 0.0f);
175       Записывает в NearFieldTMax значение min(NearFieldTMax, LengthToLight)
176       Записывает в FarFieldTMax значение min(FarFieldTMax, LengthToLight)
177       Записывает в L значение normalize(ToLight)
180     Объявляет — FRayDesc Ray;
181     Объявляет — const float2 RandSample = 0.5;
183     Объявляет — float ReceiverBias = 0.0f;
184     Ветка препроцессора — #if !ENABLE_HEIGHTFIELD_PROJECTION_BIAS
185       Если (SceneData.bHeightfield)
187         Записывает в ReceiverBias значение CalculateDistanceBasedHeightfieldBias(HeightfieldShadowReceiverBias, SceneData.TranslatedWorldPosition, PrimaryView.TranslatedWorldCameraOrigin)
191     Записывает в Ray.Origin значение GetCardWorldPositionForShadowing(SceneData.TranslatedWorldPosition, L, SceneData.WorldNormal, HardwareRayTracingShadowRayBias + ReceiverBias)
192     Записывает в Ray.Direction значение L
193     Записывает в Ray.TMin значение 0
194     Записывает в Ray.TMax значение NearFieldTMax
196     Объявляет — FRayCone RayCone = (FRayCone)0;
198     Объявляет — FRayTracedLightingContext Context = CreateRayTracedLightingContext( RayCone, 0, //TODO - CoordInCardTile, 0, //TODO - CoordInCardTile.x, // dummy coordinate /*CullingMode*/ FORCE_TWO_SIDED ? RAY_FLAG_NONE : RAY_FLAG_CULL_FRONT_FACING_TRIANGLES, MaxTraversalIterations, MeshSectionVisibilityTest != 0);
207     Записывает в Context.bAcceptFirstHitAndEndSearch значение true
209     Ветка препроцессора — #if LUMEN_HARDWARE_INLINE_RAYTRACING
211       Записывает в Context.HitGroupData значение HitGroupData
212       Записывает в Context.RayTracingSceneMetadata значение RayTracingSceneMetadata
213       Записывает в Context.RWInstanceHitCountBuffer значение RWInstanceHitCountBuffer
217     Объявляет — bool bRayOccluded = false;
219     Ветка препроцессора — #if ENABLE_FAR_FIELD_TRACING
221       Объявляет — FRayDesc FarFieldRay = Ray;
222       Записывает в FarFieldRay.TMin значение max(FarFieldRay.TMin, FarFieldBias)
223       Записывает в FarFieldRay.TMax значение FarFieldTMax
225       Объявляет — FRayTracedLightingResult RayResult = TraceSurfaceCacheFarFieldRay(FarFieldTLAS, FarFieldRay, Context);
226       Записывает в bRayOccluded значение IsRayOccluded(RayResult)
230     Если (!bRayOccluded)
232       Записывает в Context.InstanceMask значение RAY_TRACING_MASK_OPAQUE_SHADOW
233       Записывает в Context.bIsShadowRay значение true
235       Объявляет — FRayTracedLightingResult RayResult = TraceSurfaceCacheRay(TLAS, Ray, Context);
236       Записывает в bRayOccluded значение IsRayOccluded(RayResult)
239     Если (bRayOccluded)
241       Записывает в LightSample.bCompleted значение true
242       Записывает в LightSample.bVisible значение false
243       Записывает в RWLightSamples[uint3(SampleCoord.Coord, SampleCoord.LayerIndex)] значение PackLightSample(LightSample)
247   Ветка препроцессора — #else
248     Если (ShadowTraceIndex < ShadowTraceAllocator[0])
250       Объявляет — FShadowTrace ShadowTrace = UnpackShadowTrace(ShadowTraces[ShadowTraceIndex]);
251       Объявляет — uint2 CoordInCardTile = ShadowTrace.LightTileCoord;
252       Объявляет — const FLightTileForShadowMaskPass LightTile = UnpackLightTileForShadowMaskPass(LightTiles[ShadowTrace.LightTileIndex]);
254       Если (LightTile.ViewIndex == ViewIndex)
256         Объявляет — uint2 TexelInCardPageCoord = LightTile.TileCoord * CARD_TILE_SIZE + CoordInCardTile;
258         Объявляет — const FLumenLight LumenLight = LoadLumenLight(LightTile.LightIndex, DFHackToFloat(PrimaryView.PreViewTranslation), PrimaryView.PreExposure);
260         Если (all(CoordInCardTile < CARD_TILE_SIZE))
262           Объявляет — FShadowMaskRay ShadowMaskRay;
263           Вызывает ReadShadowMaskRayRW(ShadowTrace.LightTileIndex, CoordInCardTile, ShadowMaskRay)
266           Если (!ShadowMaskRay.bShadowFactorComplete)
268             Объявляет — FLumenCardPageData CardPage = GetLumenCardPageData(LightTile.CardPageIndex);
269             Объявляет — FLumenCardData Card = GetLumenCardData(CardPage.CardIndex);
270             Объявляет — float2 AtlasUV = CardPage.PhysicalAtlasUVRect.xy + CardPage.PhysicalAtlasUVTexelScale * (TexelInCardPageCoord + 0.5f);
271             Объявляет — float2 CardUV = CardPage.CardUVRect.xy + CardPage.CardUVTexelScale * (TexelInCardPageCoord + 0.5f);
273             Объявляет — FLumenSurfaceCacheData SurfaceCacheData = GetSurfaceCacheData(Card, CardUV, AtlasUV);
275             Объявляет — float3 WorldPosition = SurfaceCacheData.WorldPosition;
276             Объявляет — float3 WorldNormal = SurfaceCacheData.WorldNormal;
277             Объявляет — float3 TranslatedWorldPosition = WorldPosition + DFHackToFloat(PrimaryView.PreViewTranslation);
279             Объявляет — float3 L = LumenLight.DeferredLightData.Direction;
280             Объявляет — float3 ToLight = L;
281             Объявляет — float NearFieldTMax = MaxTraceDistance;
282             Объявляет — float FarFieldTMax = FarFieldMaxTraceDistance;
284             Если (LumenLight.Type != LIGHT_TYPE_DIRECTIONAL)
286               Записывает в ToLight значение LumenLight.DeferredLightData.TranslatedWorldPosition - TranslatedWorldPosition
287               Объявляет — float LengthToLight = max(length(ToLight) - HardwareRayTracingEndBias, 0.0f);
288               Записывает в NearFieldTMax значение min(NearFieldTMax, LengthToLight)
289               Записывает в FarFieldTMax значение min(FarFieldTMax, LengthToLight)
290               Записывает в L значение normalize(ToLight)
293             Объявляет — FRayDesc Ray;
294             Объявляет — const float2 RandSample = 0.5;
296             Объявляет — float ReceiverBias = 0.0f;
297             Ветка препроцессора — #if !ENABLE_HEIGHTFIELD_PROJECTION_BIAS
298               Если (Card.bHeightfield)
300                 Записывает в ReceiverBias значение CalculateDistanceBasedHeightfieldBias(HeightfieldShadowReceiverBias, TranslatedWorldPosition, PrimaryView.TranslatedWorldCameraOrigin)
304             Записывает в Ray.Origin значение GetCardWorldPositionForShadowing(TranslatedWorldPosition, L, WorldNormal, HardwareRayTracingShadowRayBias + ReceiverBias)
305             Записывает в Ray.Direction значение L
306             Записывает в Ray.TMin значение 0
307             Записывает в Ray.TMax значение NearFieldTMax
309             Объявляет — FRayCone RayCone = (FRayCone)0;
311             Объявляет — FRayTracedLightingContext Context = CreateRayTracedLightingContext( RayCone, CoordInCardTile, CoordInCardTile.x, // dummy coordinate /*CullingMode*/ FORCE_TWO_SIDED ? RAY_FLAG_NONE : RAY_FLAG_CULL_FRONT_FACING_TRIANGLES, MaxTraversalIterations, MeshSectionVisibilityTest != 0);
320             Записывает в Context.bAcceptFirstHitAndEndSearch значение true
322             Ветка препроцессора — #if LUMEN_HARDWARE_INLINE_RAYTRACING
324               Записывает в Context.HitGroupData значение HitGroupData
325               Записывает в Context.RayTracingSceneMetadata значение RayTracingSceneMetadata
326               Записывает в Context.RWInstanceHitCountBuffer значение RWInstanceHitCountBuffer
330             Объявляет — bool bRayOccluded = false;
332             Ветка препроцессора — #if ENABLE_FAR_FIELD_TRACING
334               Объявляет — FRayDesc FarFieldRay = Ray;
335               Записывает в FarFieldRay.TMin значение Card.bFarField ? FarFieldRay.TMin : max(FarFieldRay.TMin, FarFieldBias)
336               Записывает в FarFieldRay.TMax значение FarFieldTMax
338               Объявляет — FRayTracedLightingResult RayResult = TraceSurfaceCacheFarFieldRay(FarFieldTLAS, FarFieldRay, Context);
339               Записывает в bRayOccluded значение IsRayOccluded(RayResult)
344             Ветка препроцессора — #if ENABLE_HEIGHTFIELD_PROJECTION_BIAS
345               Если (Card.bHeightfield && !bRayOccluded)
347                 Объявляет — float SearchRadius = HeightfieldProjectionBiasSearchRadius;
348                 Объявляет — float3 SearchDirection = float3(0.0, 0.0, 1.0);
350                 Объявляет — FRayDesc ProjectedRay;
351                 Записывает в ProjectedRay.Origin значение Ray.Origin - SearchDirection * SearchRadius
352                 Записывает в ProjectedRay.Direction значение SearchDirection
353                 Записывает в ProjectedRay.TMin значение 0.0f
354                 Записывает в ProjectedRay.TMax значение 2.0f * SearchRadius
355                 Записывает в Context.CullingMode значение RAY_FLAG_CULL_FRONT_FACING_TRIANGLES
357                 Объявляет — FLumenMinimalRayResult SearchResult = TraceLumenMinimalRay(TLAS, ProjectedRay, Context);
359                 Если (IsRayOccluded(SearchResult))
361                   Объявляет — float Epsilon = 0.01;
362                   Записывает в Ray.Origin значение ProjectedRay.Origin + ProjectedRay.Direction * SearchResult.HitT + SearchResult.HitNormal * Epsilon
367             Если (!bRayOccluded && !Card.bFarField)
369               Записывает в Context.InstanceMask значение RAY_TRACING_MASK_OPAQUE_SHADOW
370               Записывает в Context.bIsShadowRay значение true
372               Объявляет — FRayTracedLightingResult RayResult = TraceSurfaceCacheRay(TLAS, Ray, Context);
373               Записывает в bRayOccluded значение IsRayOccluded(RayResult)
376             Обновляет ShadowMaskRay.ShadowFactor операцией *= с bRayOccluded ? 0.0f : 1.0f
379           Записывает в ShadowMaskRay.bShadowFactorComplete значение true
380           Записывает в ShadowTrace значение UnpackShadowTrace(ShadowTraces[ShadowTraceIndex])
382           Вызывает WriteShadowMaskRay(ShadowMaskRay, ShadowTrace.LightTileIndex, CoordInCardTile, true)
384           Если (ShadowTrace.DownSampleLevel > 0)
386             Объявляет — const uint2 QuadBaseCoord = CoordInCardTile & ~0x1;
387             Объявляет — const uint2 SubQuadCoord = CoordInCardTile - QuadBaseCoord;
388             Объявляет — const uint SubQuadIndex = SubQuadCoord.y * 2 + SubQuadCoord.x;
389             Объявляет — const bool bRayOccluded = all(ShadowMaskRay.ShadowFactor == 0.0f);
390             Объявляет — FShadowMaskRay NeighborShadowMaskRays[3];
392             Цикл — for (uint Index = 0, NeighborIndex = 0; Index < 4; ++Index)
394               Если (Index != SubQuadIndex)
396                 Объявляет — const uint2 Offset = uint2(Index % 2, Index / 2);
397                 Вызывает ReadShadowMaskRayRW(ShadowTrace.LightTileIndex, QuadBaseCoord + Offset, NeighborShadowMaskRays[NeighborIndex])
398                 Операция — ++NeighborIndex
402             Цикл — for (uint Index = 0, NeighborIndex = 0; Index < 4; ++Index)
404               Если (Index != SubQuadIndex)
406                 Объявляет — const uint2 Offset = uint2(Index % 2, Index / 2);
407                 Объявляет — FShadowMaskRay NeighborShadowMaskRay = NeighborShadowMaskRays[NeighborIndex];
408                 Обновляет NeighborShadowMaskRay.ShadowFactor операцией *= с bRayOccluded ? 0.0f : 1.0f
409                 Записывает в NeighborShadowMaskRay.bShadowFactorComplete значение true
410                 Вызывает WriteShadowMaskRay(NeighborShadowMaskRay, ShadowTrace.LightTileIndex, QuadBaseCoord + Offset, true)
411                 Операция — ++NeighborIndex
```

<a id="sym-923521"></a>

## ReadSharedShadowMaskRay

Shaders/Private/Lumen/LumenSceneDirectLightingPerLightShadowCommon.ush, строка 28 · function

```
void ReadSharedShadowMaskRay(uint2 CoordInCardTile,inout FShadowMaskRay ShadowMaskRay)
```

AST · строки 28–41

```
30 Объявляет — uint BitOffset = SHADOW_MASK_RAY_BITS * (CoordInCardTile.x + CoordInCardTile.y * CARD_TILE_SIZE);
32 Объявляет — uint ShadowMask = SharedShadowMask[BitOffset / 32];
33 Записывает в ShadowMask значение ShadowMask >> (BitOffset % 32)
35 Ветка препроцессора — #if LUMEN_COLORED_LIGHT_FUNCTION_ATLAS
36   Записывает в ShadowMaskRay.ShadowFactor значение GetColoredShadowFactorFromMask(ShadowMask)
37   Ветка препроцессора — #else
38     Записывает в ShadowMaskRay.ShadowFactor значение float(ShadowMask & SHADOW_FACTOR_BITS_MASK) / SHADOW_FACTOR_BITS_MASK
40 Записывает в ShadowMaskRay.bShadowFactorComplete значение (ShadowMask & SHADOW_FACTOR_COMPLETE_BITS_MASK) != 0
```

<a id="sym-923522"></a>

## WriteSharedShadowMaskRay

Shaders/Private/Lumen/LumenSceneDirectLightingPerLightShadowCommon.ush, строка 43 · function

```
void WriteSharedShadowMaskRay(FShadowMaskRay Ray,uint2 CoordInCardTile,const bool bClearExistingMask)
```

AST · строки 43–67

```
45 Ветка препроцессора — #if LUMEN_COLORED_LIGHT_FUNCTION_ATLAS
46   Объявляет — uint Mask = GetMaskFromColoredShadowFactor(Ray.ShadowFactor);
47   Ветка препроцессора — #else
48     Объявляет — uint Mask = uint(Ray.ShadowFactor * SHADOW_FACTOR_BITS_MASK);
51 Если (Ray.bShadowFactorComplete)
53   Обновляет Mask операцией |= с SHADOW_FACTOR_COMPLETE_BITS_MASK
56 Объявляет — uint BitOffset = SHADOW_MASK_RAY_BITS * (CoordInCardTile.x + CoordInCardTile.y * CARD_TILE_SIZE);
58 Если (bClearExistingMask)
60   Вызывает InterlockedAnd(SharedShadowMask[BitOffset / 32], ~(SHADOW_MASK_RAY_BITS_MASK << (BitOffset % 32)))
63 Если (Mask != 0)
65   Вызывает InterlockedOr(SharedShadowMask[BitOffset / 32], Mask << (BitOffset % 32))
```

<a id="sym-923523"></a>

## ComputeTileTraceDownsampleLevel

Shaders/Private/Lumen/LumenSceneDirectLightingShadowMask.usf, строка 43 · function

```
uint ComputeTileTraceDownsampleLevel(uint2 GroupThreadId,bool bWriteTrace,bool bTileHasUniformlyVisibility)
```

AST · строки 43–78

```
45 Объявляет — uint DownsampleLevel = 0;
47 Если (bTileHasUniformlyVisibility)
49   Объявляет — const uint2 QuadId = GroupThreadId.xy / 2;
50   Объявляет — const uint QuadIndex = QuadId.y * (THREADGROUP_SIZE_X / 2) + QuadId.x;
52   Ветка препроцессора — #if ADAPTIVE_SHADOW_TRACING_USE_WAVE_OP
53     Объявляет — uint Ballot = ~((bWriteTrace ? 0u : 1u) << QuadIndex);
54     Записывает в Ballot значение WaveActiveBitAnd(Ballot)
55     Записывает в DownsampleLevel значение (Ballot & (1u << QuadIndex)) != 0 ? 1 : 0
56     Ветка препроцессора — #else
57       Объявляет — uint GroupThreadIndex = GroupThreadId.y * THREADGROUP_SIZE_X + GroupThreadId.x;
59       Если (GroupThreadIndex < (THREADGROUP_SIZE_X / 2) * (THREADGROUP_SIZE_Y / 2))
61         Записывает в bSharedAllTexelsInQuadWriteTrace[GroupThreadIndex] значение 1
64       Вызывает GroupMemoryBarrierWithGroupSync()
66       Если (!bWriteTrace)
68         Записывает в bSharedAllTexelsInQuadWriteTrace[QuadIndex] значение 0
71       Вызывает GroupMemoryBarrierWithGroupSync()
73       Записывает в DownsampleLevel значение bSharedAllTexelsInQuadWriteTrace[QuadIndex] != 0 ? 1 : 0
77 Возвращает DownsampleLevel
```

<a id="sym-923524"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenSceneDirectLightingShadowMask.usf, строка 113 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923525"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenSceneDirectLightingShadowMask.usf, строка 269 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923526"></a>

## InterlockedAdd

Shaders/Private/Lumen/LumenSceneDirectLightingShadowMask.usf, строка 275 · prototype

```
InterlockedAdd(RWShadowTraceAllocator[0],SharedNumShadowTraces,SharedGlobalShadowTraceOffset)
```

Вхождение вызова · строки 275–275

```
275 В теле другой функции вызывается InterlockedAdd(RWShadowTraceAllocator[0], SharedNumShadowTraces, SharedGlobalShadowTraceOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923527"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenSceneDirectLightingShadowMask.usf, строка 280 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923528"></a>

## ShadowTraceHeightfield

Shaders/Private/Lumen/LumenSceneDirectLightingSoftwareRayTracing.usf, строка 31 · function

```
float ShadowTraceHeightfield(float3 WorldRayStart,float3 TranslatedWorldRayStart,float3 WorldRayDirection,float MaxTraceDistance)
```

AST · строки 31–70

```
37 Объявляет — float ConeAngle = 0.0f;
38 Объявляет — float MinSampleRadius = 0.0f;
39 Объявляет — FConeTraceInput ConeTraceInput;
40 Вызывает ConeTraceInput.Setup( WorldRayStart, TranslatedWorldRayStart, WorldRayDirection, ConeAngle, MinSampleRadius, /*MinTraceDistance*/ 0.0f, MaxTraceDistance, /*StepFactor*/ 1.0f )
51 Объявляет — uint NumIntersectingObjects = 0;
52 Объявляет — uint CulledDataStart = 0;
53 Вызывает GetHeightfieldShadowTileCulledData(TranslatedWorldRayStart, CulledDataStart, NumIntersectingObjects)
55 Цикл — for (uint IndexInCulledList = 0; IndexInCulledList < NumIntersectingObjects; ++IndexInCulledList)
57   Объявляет — const uint HeightfieldObjectIndex = HeightfieldShadowTileArrayData.Load(IndexInCulledList + CulledDataStart);
58   Объявляет — FLumenHeightfieldData LumenHeightfield = GetLumenHeightfieldData(HeightfieldObjectIndex);
59   Если (LumenHeightfield.bValid)
61     Объявляет — FConeTraceHeightfieldSimpleResult SimpleResult = ConeTraceHeightfieldSimple(ConeTraceInput, HeightfieldObjectIndex);
62     Если (SimpleResult.bIsHit)
64       Возвращает 0.0f
69 Возвращает 1.0f
```

<a id="sym-923529"></a>

## TraceOffscreenShadows

Shaders/Private/Lumen/LumenSceneDirectLightingSoftwareRayTracing.usf, строка 72 · function

```
float TraceOffscreenShadows(FLumenCardData CardData,uint2 TexelCoord,float3 WorldPosition,float3 TranslatedWorldPosition,float3 L,float3 ToLight,float3 WorldNormal,bool bLocalLight)
```

AST · строки 72–150

```
74 Объявляет — float ShadowFactor = 1.0f;
77 Объявляет — float TraceDistance = MaxTraceDistance;
79 Ветка препроцессора — #if LIGHT_TYPE != LIGHT_TYPE_DIRECTIONAL
80   Записывает в TraceDistance значение min(length(ToLight), MaxTraceDistance)
83 Ветка препроцессора — #if (LIGHT_TYPE == LIGHT_TYPE_DIRECTIONAL) && (OFFSCREEN_SHADOWING_TRACE_MESH_SDF || OFFSCREEN_SHADOWING_TRACE_HEIGHTFIELDS)
85   Ветка препроцессора — #if OFFSCREEN_SHADOWING_TRACE_MESH_SDF
87     Объявляет — float3 TranslatedWorldPositionForShadowing = GetCardWorldPositionForShadowing(TranslatedWorldPosition, L, WorldNormal, MeshSDFShadowRayBias);
88     Объявляет — float3 TranslatedWorldRayStart = TranslatedWorldPositionForShadowing;
89     Объявляет — float3 TranslatedWorldRayEnd = TranslatedWorldRayStart + L * TraceDistance;
91     Объявляет — uint NumIntersectingObjects = GetCulledNumObjects();
92     Объявляет — uint CulledDataParameter = 0;
93     Вызывает GetShadowTileCulledData(TranslatedWorldRayStart, CulledDataParameter, NumIntersectingObjects)
95     Объявляет — float SubsurfaceDensity = 0;
96     Объявляет — bool bUseSubsurfaceTransmission = false;
98     Записывает в ShadowFactor значение ShadowRayTraceThroughCulledObjects( TranslatedWorldRayStart, TranslatedWorldRayEnd, TraceDistance, 0, //@todo - TanLightSourceAngle - causes mismatch with CSM which doesn't support LightSourceAngle 0, 100, SubsurfaceDensity, CulledDataParameter, NumIntersectingObjects, true, true, bUseSubsurfaceTransmission, /*bExpandSurface*/ true)
115   Ветка препроцессора — #if OFFSCREEN_SHADOWING_TRACE_HEIGHTFIELDS
117     Объявляет — float3 WorldPositionForShadowing = GetCardWorldPositionForShadowing(WorldPosition, L, WorldNormal, HeightfieldShadowRayBias * CardData.TexelSize);
118     Объявляет — float3 TranslatedWorldPositionForShadowing = GetCardWorldPositionForShadowing(TranslatedWorldPosition, L, WorldNormal, HeightfieldShadowRayBias * CardData.TexelSize);
120     Обновляет ShadowFactor операцией *= с ShadowTraceHeightfield( WorldPositionForShadowing, TranslatedWorldPositionForShadowing, L, TraceDistance)
128   Ветка препроцессора — #elif OFFSCREEN_SHADOWING_TRACE_GLOBAL_SDF
130     Объявляет — FGlobalSDFTraceInput TraceInput = SetupGlobalSDFTraceInput(TranslatedWorldPosition, L, 0.0f, TraceDistance, 1.0f, 1.0f);
133     Записывает в TraceInput.VoxelSizeRelativeBias значение GetCardBiasForShadowing(L, WorldNormal, GlobalSDFShadowRayBias)
134     Записывает в TraceInput.DitherScreenCoord значение TexelCoord
136     Если (bLocalLight)
139       Записывает в TraceInput.VoxelSizeRelativeRayEndBias значение GlobalSDFShadowRayBias
142     Объявляет — FGlobalSDFTraceResult SDFResult = RayTraceGlobalDistanceField(TraceInput);
145     Записывает в ShadowFactor значение GlobalSDFTraceResultIsHit(SDFResult) ? 0.0f : 1.0f
149 Возвращает ShadowFactor
```

<a id="sym-923530"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenSceneDirectLightingSoftwareRayTracing.usf, строка 181 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923531"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenSceneDirectLightingSoftwareRayTracing.usf, строка 231 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923532"></a>

## GetTile1dToTile2D

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 55 · function

```
uint2 GetTile1dToTile2D(uint LinearTileIndex)
```

Возвращает результат uint2 с аргументами LinearTileIndex % 128u, LinearTileIndex / 128u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–59

```
58 Возвращает uint2(LinearTileIndex % 128u, LinearTileIndex / 128u)
```

<a id="sym-923533"></a>

## GetTransientCoord

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 61 · function

```
FTransientCoord GetTransientCoord(uint LinearTileIndex,uint2 GroupThreadId)
```

AST · строки 61–69

```
63 Объявляет — FTransientCoord Out;
64 Записывает в Out.TileCoord значение GetTile1dToTile2D(LinearTileIndex)
65 Записывает в Out.TexelCoord значение Out.TileCoord * CARD_TILE_SIZE + GroupThreadId.xy
66 Записывает в Out.BaseTexelCoord значение Out.TileCoord * CARD_TILE_SIZE
67 Записывает в Out.TexelCoordWithinTile значение GroupThreadId.xy
68 Возвращает Out
```

<a id="sym-923534"></a>

## InitDebugContext

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 72 · function

```
FShaderPrintContext InitDebugContext(StructuredBuffer<uint> InLumenSceneDebugData,FCardTileData InCardTile,FLumenCardPageData InCardPage,float2 InAtlasUV,uint2 InStartCoord=uint2 (50,50))
```

AST · строки 72–85

```
74 Объявляет — FShaderPrintContext Out = InitShaderPrintContext(false, 0);
75 Объявляет — const FLumenSceneDebugData DebugData = ReadDebugData(InLumenSceneDebugData);
76 Если (DebugData.bValid && DebugData.CardPageIndex == InCardTile.CardPageIndex)
78   Объявляет — const bool bDebug = all(uint2(DebugData.PhysicalAtlasUV/InCardPage.PhysicalAtlasUVTexelScale) == uint2(InAtlasUV/InCardPage.PhysicalAtlasUVTexelScale));
79   Если (bDebug)
81     Записывает в Out значение InitShaderPrintContext(true, InStartCoord)
84 Возвращает Out
```

<a id="sym-923535"></a>

## InitLightTargetPDF

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 93 · function

```
FLightTargetPDF InitLightTargetPDF()
```

AST · строки 93–99

```
95 Объявляет — FLightTargetPDF LightTargetPDF;
96 Записывает в LightTargetPDF.Diffuse значение 0.0f
97 Записывает в LightTargetPDF.Weight значение 0.0f
98 Возвращает LightTargetPDF
```

<a id="sym-923536"></a>

## GetLocalLightTargetPDF

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 101 · function

```
FLightTargetPDF GetLocalLightTargetPDF(FDeferredLightData LightData,float3 TranslatedWorldPosition,float3 WorldNormal,float Exposure)
```

AST · строки 101–126

```
103 Объявляет — FLightTargetPDF LightTargetPDF = InitLightTargetPDF();
104 Объявляет — float3 CameraVector = normalize(TranslatedWorldPosition - View.TranslatedWorldCameraOrigin);
105 Записывает в LightTargetPDF.Diffuse значение GetIrradianceForLight(LightData, WorldNormal, TranslatedWorldPosition, USE_RECT_LIGHT)
107 Ветка препроцессора — #if USE_IES_PROFILE
108   Если (LightData.IESAtlasIndex >= 0 && Luminance(LightTargetPDF.Diffuse) > 0.01f)
110     Объявляет — const float LightProfileMult = ComputeLightProfileMultiplier(TranslatedWorldPosition, LightData.TranslatedWorldPosition, -LightData.Direction, LightData.Tangent, LightData.IESAtlasIndex);
111     Обновляет LightTargetPDF.Diffuse операцией *= с LightProfileMult
115 Ветка препроцессора — #if USE_LIGHT_FUNCTION_ATLAS
116   Если (LightData.LightFunctionAtlasLightIndex > 0 && Luminance(LightTargetPDF.Diffuse) > 0.01f)
118     Обновляет LightTargetPDF.Diffuse операцией *= с GetLocalLightFunctionCommon(TranslatedWorldPosition, LightData.LightFunctionAtlasLightIndex)
123 Записывает в LightTargetPDF.Weight значение log2(Luminance(LightTargetPDF.Diffuse) + 1.0f)
125 Возвращает LightTargetPDF
```

<a id="sym-923537"></a>

## GetLumenLightData

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 129 · function

```
FLumenLight GetLumenLightData(uint LightIndex,uint ViewIndex)
```

AST · строки 129–133

```
131 Объявляет — const FDFVector3 PreViewTranslation = GetPreViewTranslation(ViewIndex);
132 Возвращает LoadLumenLight(LightIndex, DFHackToFloat(PreViewTranslation), GetViewExposure(ViewIndex))
```

<a id="sym-923538"></a>

## DoesLightAffectCardPageUVRange

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 140 · function

```
bool DoesLightAffectCardPageUVRange(FLumenLight LumenLight,FLumenCardPageData CardPage,FLumenCardData Card,float2 UVMin,float2 UVMax,inout float3 OutCardPageWorldCenter)
```

AST с фрагментами · строки 140–209

```
143 Если (!(Card.LightingChannelMask & LumenLight.LightingChannelMask))
145   Возвращает false
148 Объявляет — float3 CardPageLocalCenter;
149 Объявляет — float3 CardPageLocalExtent;
150 Вызывает GetCardLocalBBox(CardPage, Card, UVMin, UVMax, CardPageLocalCenter, CardPageLocalExtent)
152 Объявляет — float3 CardPageWorldCenter = mul(Card.WorldToLocalRotation, CardPageLocalCenter) + Card.Origin;
153 Объявляет — float3 CardPageWorldExtent = mul(abs(Card.WorldToLocalRotation), CardPageLocalExtent);
154 Объявляет — float CardPageWorldBoundingSphere = length(CardPageLocalExtent);
155 Записывает в OutCardPageWorldCenter значение CardPageWorldCenter
157 Объявляет — float4 InfluenceSphere = LumenLight.InfluenceSphere;
158 Объявляет — float3 LightInfluenceSphereLocalCenter = mul(InfluenceSphere.xyz - Card.Origin, Card.WorldToLocalRotation);
159 Объявляет — const float BoxDistanceSq = ComputeSquaredDistanceFromBoxToPoint(CardPageLocalCenter, CardPageLocalExtent, LightInfluenceSphereLocalCenter);
160 Объявляет — const bool bCardAffectedByInfluenceSphere = BoxDistanceSq < InfluenceSphere.w * InfluenceSphere.w;
162 Объявляет — const uint LightType = LumenLight.Type;
163 Объявляет — const float3 LightPosition = LumenLight.ProxyPosition;
164 Объявляет — const float3 LightDirection = LumenLight.ProxyDirection;
165 Объявляет — const float LightRadius = LumenLight.ProxyRadius;
168 Если (LightType != LIGHT_TYPE_DIRECTIONAL && !bCardAffectedByInfluenceSphere)
170   Возвращает false
173 Если (LightType == LIGHT_TYPE_DIRECTIONAL)
175   Возвращает true
177 Иначе
177   Если (LightType == LIGHT_TYPE_POINT)
180     Возвращает bCardAffectedByInfluenceSphere
182   Иначе
182     Если (LightType == LIGHT_TYPE_SPOT)
184       Объявляет — float CosConeAngle = LumenLight.CosConeAngle;
185       Объявляет — float SinConeAngle = LumenLight.SinConeAngle;
187       Объявляет — float ConeAxisDistance = dot(CardPageWorldCenter - LightPosition, LightDirection);
188       Объявляет — float2 ConeAxisDistanceMinMax = float2(ConeAxisDistance + CardPageWorldBoundingSphere, ConeAxisDistance - CardPageWorldBoundingSphere);
191       Возвращает bCardAffectedByInfluenceSphere && SphereIntersectCone(float4(CardPageWorldCenter, CardPageWorldBoundingSphere), LightPosition, LightDirection, CosConeAngle, SinConeAngle) && ConeAxisDistanceMinMax.x > 0 && ConeAxisDistanceMinMax.y < LightRadius
195 Ветка препроцессора — #if USE_RECT_LIGHT
196   Объявляет — else if (LightType == LIGHT_TYPE_RECT)
199   Объявляет — float4 BackPlane = float4(LightDirection, dot(LightPosition, LightDirection));
200   Объявляет — float DistanceFromBoxCenterToPlane = dot(BackPlane.xyz, CardPageWorldCenter) - BackPlane.w;
201   Объявляет — float MaxExtent = dot(CardPageWorldExtent, abs(BackPlane.xyz));
202   Объявляет — bool bInFrontOfPlane = DistanceFromBoxCenterToPlane + MaxExtent > 0.0f;
203   Возвращает bCardAffectedByInfluenceSphere && bInFrontOfPlane
208 Возвращает false
```

<a id="sym-923539"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 272 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923540"></a>

## InterlockedOr

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 325 · prototype

```
InterlockedOr(SharedCandidateLightMask[DWORDIndex],BitMask)
```

Вхождение вызова · строки 325–325

```
325 В теле другой функции вызывается InterlockedOr(SharedCandidateLightMask[DWORDIndex], BitMask). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923541"></a>

## InterlockedOr

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 328 · prototype

```
InterlockedOr(SharedStandaloneLightMask[DWORDIndex],BitMask)
```

Вхождение вызова · строки 328–328

```
328 В теле другой функции вызывается InterlockedOr(SharedStandaloneLightMask[DWORDIndex], BitMask). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923542"></a>

## InterlockedOr

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 340 · prototype

```
InterlockedOr(SharedCandidateLightHiMask,WaveHiMask)
```

Вхождение вызова · строки 340–340

```
340 В теле другой функции вызывается InterlockedOr(SharedCandidateLightHiMask, WaveHiMask). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923543"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 343 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923544"></a>

## InterlockedAdd

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 348 · prototype

```
InterlockedAdd(SharedCandidateLightCount,LocalLightCount)
```

Вхождение вызова · строки 348–348

```
348 В теле другой функции вызывается InterlockedAdd(SharedCandidateLightCount, LocalLightCount). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923545"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 351 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923546"></a>

## Print

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 463 · prototype

```
Print(Ctx,uint (NUM_SAMPLES_PER_PIXEL_1D),FontYellow)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-923547"></a>

## Newline

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 463 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 463–463

```
463 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923548"></a>

## Print

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 464 · prototype

```
Print(Ctx,WeightSum,FontYellow)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-923549"></a>

## Newline

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 464 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 464–464

```
464 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923550"></a>

## Newline

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 465 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 465–465

```
465 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923551"></a>

## Newline

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 479 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 479–479

```
479 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923552"></a>

## Newline

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 480 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 480–480

```
480 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923553"></a>

## SHADER_PRINT_RWENTRYBUFFER

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 499 · prototype

```
SHADER_PRINT_INTERLOCKEDADD (,1,OutOffset) SHADER_PRINT_RWENTRYBUFFER(Ctx2,SHADER_PRINT_COUNTER_OFFSET_FREE)
```

[Одноимённые определения макроса](macros.md#macro-1793)

<a id="sym-923554"></a>

## Newline

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 511 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 511–511

```
511 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923555"></a>

## Newline

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 512 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 512–512

```
512 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923556"></a>

## Newline

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 513 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 513–513

```
513 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923557"></a>

## Newline

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 514 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 514–514

```
514 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923558"></a>

## Print

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 515 · prototype

```
Print(Ctx,SampleDiffuseLighting[LightSampleIndex],FontYellow)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-923559"></a>

## Newline

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 515 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 515–515

```
515 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923560"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 524 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923561"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 632 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923562"></a>

## InterlockedAdd

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 644 · prototype

```
InterlockedAdd(SharedGroupSum,ThisWaveSum,OffsetInGroup)
```

Вхождение вызова · строки 644–644

```
644 В теле другой функции вызывается InterlockedAdd(SharedGroupSum, ThisWaveSum, OffsetInGroup). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923563"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 648 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923564"></a>

## InterlockedAdd

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 653 · prototype

```
InterlockedAdd(RWCompactedTraceTexelAllocator[0],SharedGroupSum,SharedGlobalTraceTexelStartOffset)
```

Вхождение вызова · строки 653–653

```
653 В теле другой функции вызывается InterlockedAdd(RWCompactedTraceTexelAllocator[0], SharedGroupSum, SharedGlobalTraceTexelStartOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923565"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 656 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923566"></a>

## InterlockedAdd

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 667 · prototype

```
InterlockedAdd(RWCompactedTraceTexelAllocator[0],SharedTraceTexelAllocator,SharedGlobalTraceTexelStartOffset)
```

Вхождение вызова · строки 667–667

```
667 В теле другой функции вызывается InterlockedAdd(RWCompactedTraceTexelAllocator[0], SharedTraceTexelAllocator, SharedGlobalTraceTexelStartOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923567"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 670 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923568"></a>

## GetFinalLighting

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 696 · function

```
float3 GetFinalLighting(float2 AtlasUV,float3 DirectLighting,FLumenCardPageData CardPage)
```

AST · строки 696–710

```
698 Ветка препроцессора — #if RADIOSITY_ATLAS_DOWNSAMPLE_FACTOR == 1
699   Объявляет — float2 IndirectLightingAtlasUV = AtlasUV;
700   Ветка препроцессора — #else
702     Объявляет — float2 IndirectLightingAtlasUV = clamp(AtlasUV, CardPage.PhysicalAtlasUVRect.xy + IndirectLightingAtlasHalfTexelSize, CardPage.PhysicalAtlasUVRect.zw - IndirectLightingAtlasHalfTexelSize);
705 Объявляет — const float3 Albedo = Texture2DSampleLevel(AlbedoAtlas, BilinearClampedSampler, AtlasUV, 0).xyz;
706 Объявляет — const float3 Emissive = Texture2DSampleLevel(EmissiveAtlas, BilinearClampedSampler, AtlasUV, 0).xyz;
707 Объявляет — const float3 IndirectLighting = Texture2DSampleLevel(IndirectLightingAtlas, BilinearClampedSampler, IndirectLightingAtlasUV, 0).xyz;
709 Возвращает CombineFinalLighting(Albedo, Emissive, DirectLighting, IndirectLighting)
```

<a id="sym-923569"></a>

## Newline

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 767 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 767–767

```
767 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923570"></a>

## Newline

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 768 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 768–768

```
768 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923571"></a>

## Newline

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 769 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 769–769

```
769 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923572"></a>

## Newline

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 770 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 770–770

```
770 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923573"></a>

## Print

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 771 · prototype

```
Print(Ctx,LightSampleDiffuseLighting,FontYellow)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-923574"></a>

## Newline

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 771 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 771–771

```
771 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923575"></a>

## GetNeighborhood

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 813 · function

```
FNeighborhood GetNeighborhood(uint2 BaseTexelCoord,uint2 TexelCoordWithinTile,Texture2D SampleTexture,float3 CenterSample,float2 CardPageMinInPixels,float2 CardPageMaxInPixels)
```

AST · строки 813–853

```
821 Объявляет — float3 SampleSum = CenterSample;
822 Объявляет — float3 SampleSqSum = Pow2(CenterSample);
824 Объявляет — const int KernelSize = 2;
825 Цикл — for (int NeigborOffsetY = -KernelSize; NeigborOffsetY <= KernelSize; ++NeigborOffsetY)
827   Цикл — for (int NeigborOffsetX = -KernelSize; NeigborOffsetX <= KernelSize; ++NeigborOffsetX)
829     Если (!(NeigborOffsetX == 0 && NeigborOffsetY == 0))
831       Объявляет — uint2 NeigborScreenCoord = int2(TexelCoordWithinTile) + int2(NeigborOffsetX, NeigborOffsetY) + BaseTexelCoord;
832       Записывает в NeigborScreenCoord.x значение clamp(NeigborScreenCoord.x, CardPageMinInPixels.x, CardPageMaxInPixels.x-1)
833       Записывает в NeigborScreenCoord.y значение clamp(NeigborScreenCoord.y, CardPageMinInPixels.y, CardPageMaxInPixels.y-1)
835       Объявляет — float3 NeigborSample = SampleTexture[NeigborScreenCoord].xyz;
836       Обновляет SampleSum операцией += с NeigborSample
837       Обновляет SampleSqSum операцией += с Pow2(NeigborSample)
842 Объявляет — float NumSamples = Pow2(2.0f * KernelSize + 1.0f);
843 Объявляет — float3 M1 = SampleSum / NumSamples;
844 Объявляет — float3 M2 = SampleSqSum / NumSamples;
845 Объявляет — float3 Variance = max(M2 - Pow2(M1), 0.0f);
846 Объявляет — float3 StdDev = sqrt(Variance);
848 Объявляет — FNeighborhood Neighborhood = (FNeighborhood)0;
849 Записывает в Neighborhood.Mean значение M1
850 Записывает в Neighborhood.ClampMin значение M1 - TemporalNeighborhoodClampScale * StdDev
851 Записывает в Neighborhood.ClampMax значение M1 + TemporalNeighborhoodClampScale * StdDev
852 Возвращает Neighborhood
```

<a id="sym-923576"></a>

## ClampLuminance

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.usf, строка 855 · function

```
float3 ClampLuminance(float3 Lighting,float LuminanceClamp)
```

AST · строки 855–863

```
857 Если (Luminance(Lighting) > LuminanceClamp)
859   Обновляет Lighting операцией *= с LuminanceClamp / Luminance(Lighting)
862 Возвращает Lighting
```

<a id="sym-923577"></a>

## InitLightSample

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.ush, строка 21 · function

```
FLightSample InitLightSample()
```

AST · строки 21–29

```
23 Объявляет — FLightSample LightSample;
24 Записывает в LightSample.LocalLightIndex значение MAX_LOCAL_LIGHT_INDEX
25 Записывает в LightSample.Weight значение 0.0f
26 Записывает в LightSample.bVisible значение false
27 Записывает в LightSample.bCompleted значение true
28 Возвращает LightSample
```

<a id="sym-923578"></a>

## PackLightSample

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.ush, строка 31 · function

```
uint PackLightSample(FLightSample LightSample)
```

AST · строки 31–38

```
33 Объявляет — uint PackedLightSample = LightSample.LocalLightIndex & 0xFFF;
34 Обновляет PackedLightSample операцией |= с LightSample.bVisible ? 0x8000 : 0
35 Обновляет PackedLightSample операцией |= с LightSample.bCompleted ? 0x4000 : 0
36 Обновляет PackedLightSample операцией |= с f32tof16(LightSample.Weight) << 16
37 Возвращает PackedLightSample
```

<a id="sym-923579"></a>

## UnpackLightSample

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.ush, строка 40 · function

```
FLightSample UnpackLightSample(uint PackedLightSample)
```

AST · строки 40–48

```
42 Объявляет — FLightSample LightSample;
43 Записывает в LightSample.LocalLightIndex значение PackedLightSample & 0xFFF
44 Записывает в LightSample.bVisible значение PackedLightSample & 0x8000 ? true : false
45 Записывает в LightSample.bCompleted значение PackedLightSample & 0x4000 ? true : false
46 Записывает в LightSample.Weight значение f16tof32(PackedLightSample >> 16)
47 Возвращает LightSample
```

<a id="sym-923580"></a>

## GetSampleScreenCoordJitter

Shaders/Private/Lumen/LumenSceneDirectLightingStochastic.ush, строка 56 · function

```
uint2 GetSampleScreenCoordJitter(uint2 DownsampledScreenCoord)
```

AST · строки 56–67

```
58 Объявляет — uint2 CellIndex = DownsampledScreenCoord % 2;
59 Объявляет — uint LinearIndex = CellIndex.x + CellIndex.y * 2;
60 Записывает в LinearIndex значение (LinearIndex + MegaLightsStateFrameIndex) % 4
63 Объявляет — uint2 Jitter;
64 Записывает в Jitter.x значение LinearIndex & 0x02 ? 1 : 0
65 Записывает в Jitter.y значение LinearIndex & 0x01 ? 0 : 1
66 Возвращает Jitter
```

<a id="sym-923581"></a>

## GetMaxTilesToUpdate

Shaders/Private/Lumen/LumenSceneLighting.usf, строка 85 · function

```
uint GetMaxTilesToUpdate(uint CardUpdateContext)
```

AST · строки 85–88

```
87 Возвращает CardUpdateContext == CARD_UPDATE_CONTEXT_DIRECT_LIGHTING ? MaxDirectLightingTilesToUpdate : MaxIndirectLightingTilesToUpdate
```

<a id="sym-923582"></a>

## GetLastLightingUpdateFrameIndex

Shaders/Private/Lumen/LumenSceneLighting.usf, строка 90 · function

```
uint GetLastLightingUpdateFrameIndex(FLumenCardPageData CardPage,uint CardUpdateContext)
```

AST · строки 90–93

```
92 Возвращает CardUpdateContext == CARD_UPDATE_CONTEXT_DIRECT_LIGHTING ? CardPage.LastDirectLightingUpdateFrameIndex : CardPage.LastIndirectLightingUpdateFrameIndex
```

<a id="sym-923583"></a>

## GetUpdateFactor

Shaders/Private/Lumen/LumenSceneLighting.usf, строка 95 · function

```
uint GetUpdateFactor(uint CardUpdateContext)
```

AST · строки 95–98

```
97 Возвращает CardUpdateContext == CARD_UPDATE_CONTEXT_DIRECT_LIGHTING ? DirectLightingUpdateFactor : IndirectLightingUpdateFactor
```

<a id="sym-923584"></a>

## GetNumCardPageTiles

Shaders/Private/Lumen/LumenSceneLighting.usf, строка 100 · function

```
uint GetNumCardPageTiles(FLumenCardPageData CardPage)
```

AST · строки 100–103

```
102 Возвращает (CardPage.SizeInTexels.x * CardPage.SizeInTexels.y) / (CARD_TILE_SIZE * CARD_TILE_SIZE)
```

<a id="sym-923585"></a>

## GetPriorityBucketIndex

Shaders/Private/Lumen/LumenSceneLighting.usf, строка 105 · function

```
uint GetPriorityBucketIndex(FLumenCardData Card,FLumenCardPageData CardPage,uint CardPageIndex,uint CardUpdateContext)
```

AST · строки 105–178

```
107 Объявляет — uint LastLightingUpdateFrameIndex = GetLastLightingUpdateFrameIndex(CardPage, CardUpdateContext);
108 Объявляет — const float UpdateFactor = GetUpdateFactor(CardUpdateContext);
111 Объявляет — uint FramesSinceLastUpdated = SurfaceCacheUpdateFrameIndex - LastLightingUpdateFrameIndex;
113 Объявляет — float UpdateSpeed = 1.0f;
115 Объявляет — bool bNearAnyFrustum = false;
116 Объявляет — float DistanceFromViewer = 100000000.0f;
118 Цикл — for (uint ViewIndex = 0; ViewIndex < NumCameraOrigins; ViewIndex++)
120   Объявляет — float3 CardSpaceViewPosition = mul(WorldCameraOrigins[ViewIndex].xyz - Card.Origin, Card.WorldToLocalRotation);
121   Объявляет — float3 CardPageLocalCenter;
122   Объявляет — float3 CardPageLocalExtent;
123   Вызывает GetCardPageLocalBBox(CardPage, Card, CardPageLocalCenter, CardPageLocalExtent)
124   Записывает в DistanceFromViewer значение min(DistanceFromViewer, sqrt(ComputeSquaredDistanceFromBoxToPoint(CardPageLocalCenter, CardPageLocalExtent, CardSpaceViewPosition)))
127   Объявляет — float3 CardPageWorldCenter = mul(Card.WorldToLocalRotation, CardPageLocalCenter) + DFFastToTranslatedWorld(Card.Origin, GetPreViewTranslation(ViewIndex));
128   Объявляет — float3 CardPageWorldExtent = mul(abs(Card.WorldToLocalRotation), CardPageLocalExtent);
130   Если (MaxDistanceFromFrustumToPrioritize >= 0.0f)
132     Объявляет — bool bNearFrustum = true;
133     Цикл — for (uint PlaneIndex = 0; PlaneIndex < LUMEN_MAX_CAMERA_PLANES; ++PlaneIndex)
135       Объявляет — float DistanceFromPageCenterToPlane = dot(CameraFrustumPlanes[LUMEN_MAX_CAMERA_PLANES * ViewIndex + PlaneIndex], float4(CardPageWorldCenter, 1.0f));
136       Объявляет — float Radius = dot(CardPageWorldExtent, abs(CameraFrustumPlanes[LUMEN_MAX_CAMERA_PLANES * ViewIndex + PlaneIndex].xyz));
137       Записывает в bNearFrustum значение bNearFrustum && (DistanceFromPageCenterToPlane <= Radius + MaxDistanceFromFrustumToPrioritize)
140     Если (bNearFrustum)
142       Записывает в bNearAnyFrustum значение true
147 Записывает в UpdateSpeed значение 1.0f / (1.0f + max(DistanceFromViewer * FirstClipmapWorldExtentRcp, 0.0f))
150 Если (bNearAnyFrustum)
152   Обновляет UpdateSpeed операцией *= с 2.0f
157 Ветка препроцессора — #if SURFACE_CACHE_FEEDBACK
159   Объявляет — const uint LastUsedHighResFrameIndex = CardPageHighResLastUsedBuffer[CardPageIndex];
162   Если (LastUsedHighResFrameIndex + 2 >= SurfaceCacheUpdateFrameIndex && LastUsedHighResFrameIndex <= SurfaceCacheUpdateFrameIndex)
164     Записывает в UpdateSpeed значение 4.0
169 Если (LastLightingUpdateFrameIndex == 0)
172   Записывает в FramesSinceLastUpdated значение 2048
176 Объявляет — uint BucketIndex = PRIORITY_HISTOGRAM_SIZE - 1 - clamp(log2(max(4.0f * FramesSinceLastUpdated * UpdateSpeed, 1.0f)), 0, PRIORITY_HISTOGRAM_SIZE - 1);
177 Возвращает BucketIndex
```

<a id="sym-923586"></a>

## BuildUpdatePriorityHistogram

Shaders/Private/Lumen/LumenSceneLighting.usf, строка 180 · function

```
void BuildUpdatePriorityHistogram(FLumenCardData Card,FLumenCardPageData CardPage,uint CardPageIndex,uint NumCardPageTiles,uint CardUpdateContext)
```

AST · строки 180–184

```
182 Объявляет — uint PriorityBucketIndex = GetPriorityBucketIndex(Card, CardPage, CardPageIndex, CardUpdateContext);
183 Вызывает InterlockedAdd(RWPriorityHistogram[CardUpdateContext * PRIORITY_HISTOGRAM_SIZE + PriorityBucketIndex], NumCardPageTiles)
```

<a id="sym-923587"></a>

## BuildUpdatePriorityHistogram

Shaders/Private/Lumen/LumenSceneLighting.usf, строка 204 · prototype

```
BuildUpdatePriorityHistogram(Card,CardPage,CardPageIndex,NumCardPageTiles,CARD_UPDATE_CONTEXT_DIRECT_LIGHTING)
```

Вхождение вызова · строки 204–204

```
204 В теле другой функции вызывается BuildUpdatePriorityHistogram(Card, CardPage, CardPageIndex, NumCardPageTiles, CARD_UPDATE_CONTEXT_DIRECT_LIGHTING). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923588"></a>

## BuildUpdatePriorityHistogram

Shaders/Private/Lumen/LumenSceneLighting.usf, строка 205 · prototype

```
BuildUpdatePriorityHistogram(Card,CardPage,CardPageIndex,NumCardPageTiles,CARD_UPDATE_CONTEXT_INDIRECT_LIGHTING)
```

Вхождение вызова · строки 205–205

```
205 В теле другой функции вызывается BuildUpdatePriorityHistogram(Card, CardPage, CardPageIndex, NumCardPageTiles, CARD_UPDATE_CONTEXT_INDIRECT_LIGHTING). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923589"></a>

## SelectMaxUpdateBucket

Shaders/Private/Lumen/LumenSceneLighting.usf, строка 210 · function

```
void SelectMaxUpdateBucket(uint CardUpdateContext)
```

AST · строки 210–233

```
212 Объявляет — const uint MaxTilesToUpdate = GetMaxTilesToUpdate(CardUpdateContext);
214 Объявляет — uint UpdateTileSum = 0;
215 Объявляет — uint PriorityBucketIndex = 0;
216 Объявляет — uint PriorityBucketMaxTiles = MaxTilesToUpdate;
218 Цикл — for (; PriorityBucketIndex < PRIORITY_HISTOGRAM_SIZE; ++PriorityBucketIndex)
220   Объявляет — uint TilesPerBucket = PriorityHistogram[CardUpdateContext * PRIORITY_HISTOGRAM_SIZE + PriorityBucketIndex];
222   Если (UpdateTileSum + TilesPerBucket >= MaxTilesToUpdate)
224     Записывает в PriorityBucketMaxTiles значение MaxTilesToUpdate - UpdateTileSum
225     Выходит из ближайшего цикла или switch — break;
228   Обновляет UpdateTileSum операцией += с TilesPerBucket
231 Записывает в RWMaxUpdateBucket[MAX_UPDATE_BUCKET_STRIDE * CardUpdateContext + 0] значение PriorityBucketIndex
232 Записывает в RWMaxUpdateBucket[MAX_UPDATE_BUCKET_STRIDE * CardUpdateContext + 1] значение PriorityBucketMaxTiles
```

<a id="sym-923590"></a>

## SelectMaxUpdateBucket

Shaders/Private/Lumen/LumenSceneLighting.usf, строка 246 · prototype

```
SelectMaxUpdateBucket(CARD_UPDATE_CONTEXT_DIRECT_LIGHTING)
```

Вхождение вызова · строки 246–246

```
246 В теле другой функции вызывается SelectMaxUpdateBucket(CARD_UPDATE_CONTEXT_DIRECT_LIGHTING). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923591"></a>

## SelectMaxUpdateBucket

Shaders/Private/Lumen/LumenSceneLighting.usf, строка 250 · prototype

```
SelectMaxUpdateBucket(CARD_UPDATE_CONTEXT_INDIRECT_LIGHTING)
```

Вхождение вызова · строки 250–250

```
250 В теле другой функции вызывается SelectMaxUpdateBucket(CARD_UPDATE_CONTEXT_INDIRECT_LIGHTING). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923592"></a>

## BuildCardsUpdateList

Shaders/Private/Lumen/LumenSceneLighting.usf, строка 254 · function

```
bool BuildCardsUpdateList(FLumenCardData Card,FLumenCardPageData CardPage,uint CardPageIndex,uint NumCardPageTiles,uint CardUpdateContext,RWStructuredBuffer<uint> RWCardPageIndexAllocator,RWStructuredBuffer<uint> RWCardPageIndexData)
```

AST · строки 254–303

```
263 Объявляет — const uint MaxTilesToUpdate = GetMaxTilesToUpdate(CardUpdateContext);
264 Объявляет — const uint MaxUpdateBucketIndex = MaxUpdateBucket[MAX_UPDATE_BUCKET_STRIDE * CardUpdateContext + 0];
265 Объявляет — const uint MaxUpdateBucketMaxTiles = MaxUpdateBucket[MAX_UPDATE_BUCKET_STRIDE * CardUpdateContext + 1];
268 Объявляет — uint PriorityBucketIndex = GetPriorityBucketIndex(Card, CardPage, CardPageIndex, CardUpdateContext);
269 Объявляет — bool bUpdateThisPage = PriorityBucketIndex <= MaxUpdateBucketIndex;
271 Если (bUpdateThisPage && PriorityBucketIndex == MaxUpdateBucketIndex)
274   Объявляет — uint NumAllocatedTilesInMaxUpdateBucket = 0;
275   Вызывает InterlockedAdd(RWCardPageTileAllocator[CARD_PAGE_TILE_ALLOCATOR_STRIDE * CardUpdateContext + 1], NumCardPageTiles, NumAllocatedTilesInMaxUpdateBucket)
277   Если (!(NumAllocatedTilesInMaxUpdateBucket + NumCardPageTiles <= MaxUpdateBucketMaxTiles))
279     Записывает в bUpdateThisPage значение false
283 Если (bUpdateThisPage)
285   Записывает в bUpdateThisPage значение false
286   Объявляет — uint NumAllocatedTiles = 0;
287   Вызывает InterlockedAdd(RWCardPageTileAllocator[CARD_PAGE_TILE_ALLOCATOR_STRIDE * CardUpdateContext + 0], NumCardPageTiles, NumAllocatedTiles)
289   Если (NumAllocatedTiles + NumCardPageTiles <= MaxTilesToUpdate)
291     Объявляет — uint NextIndex = 0;
292     Вызывает InterlockedAdd(RWCardPageIndexAllocator[0], 1, NextIndex)
294     Если (NextIndex < CardPageNum)
296       Записывает в RWCardPageIndexData[NextIndex] значение CardPageIndex
297       Записывает в bUpdateThisPage значение true
302 Возвращает bUpdateThisPage
```

<a id="sym-923593"></a>

## SetCardPageUpdateData

Shaders/Private/Lumen/LumenSceneLighting.usf, строка 362 · prototype

```
SetCardPageUpdateData(CardPageIndex,CardPage)
```

Вхождение вызова · строки 362–362

```
362 В теле другой функции вызывается SetCardPageUpdateData(CardPageIndex, CardPage). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923594"></a>

## WAVESIZE

Shaders/Private/Lumen/LumenSceneLighting.usf, строка 551 · function

```
WAVESIZE(WAVE_OP_WAVE_SIZE)
```

Границы Ctags · строки 551–674

```
556 Объявляет — const uint TileIndex = GroupId.x;
557 Объявляет — const uint PackedTileData = NewCardTileResampleData[TileIndex];
558 Объявляет — const uint2 TileCoordInRect = uint2(BitFieldExtractU32(PackedTileData, 4, 0), BitFieldExtractU32(PackedTileData, 4, 4));
559 Объявляет — const uint RectIndex = BitFieldExtractU32(PackedTileData, 24, 8);
560 Объявляет — const uint4 RectCoord = RectCoordBuffer[RectIndex];
562 Объявляет — const uint2 TexelCoordInRect = TileCoordInRect * CARD_TILE_SIZE + GroupThreadId.xy;
563 Объявляет — const uint2 RectSize = RectCoord.zw - RectCoord.xy;
564 Объявляет — const float2 RectUV = (TexelCoordInRect + float2(0.5, 0.5)) / RectSize;
566 Объявляет — float3 OutDirectLightingCardCaptureAtlas = 0;
567 Объявляет — float3 OutRadiosityCardCaptureAtlas = 0;
568 Объявляет — float RadiosityNumFramesAccumulated = 0.0f;
569 Объявляет — FTileShadowDownsampleFactor ShadowDownsampleFactor = (FTileShadowDownsampleFactor)0;
571 Объявляет — uint CardIndex = NewCardPageResampleData[RectIndex * 2 + 0].x;
573 Если (CardIndex != LUMEN_INVALID_CARD_INDEX)
576   Объявляет — float4 NewCardUVRect = asfloat(NewCardPageResampleData[RectIndex * 2 + 1]);
577   Объявляет — float2 NewCardUV = RectUV * (NewCardUVRect.zw - NewCardUVRect.xy) + NewCardUVRect.xy;
580   Объявляет — FLumenCardData OldCard = GetLumenCardData(CardIndex);
583   Объявляет — float2 LocalSamplePosition = GetCardLocalPosition(OldCard.LocalExtent, NewCardUV, 0.0f).xy;
585   Объявляет — FLumenCardSample CardSample = ComputeSurfaceCacheSample(OldCard, CardIndex, LocalSamplePosition, 0.0f, true);
586   Если (CardSample.bValid)
588     Записывает в OutDirectLightingCardCaptureAtlas значение Texture2DSampleLevel(DirectLightingAtlas, GlobalBilinearClampedSampler, CardSample.PhysicalAtlasUV, 0.0f).xyz
589     Ветка препроцессора — #if INDIRECT_LIGHTING
590       Записывает в OutRadiosityCardCaptureAtlas значение Texture2DSampleLevel(IndirectLightingAtlas, GlobalBilinearClampedSampler, CardSample.IndirectLightingPhysicalAtlasUV, 0.0f).xyz
591       Записывает в RadiosityNumFramesAccumulated значение RadiosityNumFramesAccumulatedAtlas[CardSample.CardTileAtlasCoord].x
594     Объявляет — const uint PhysicalAtlasWidthInTiles = LumenCardScene.PhysicalAtlasSize.x / CARD_TILE_SIZE;
595     Записывает в ShadowDownsampleFactor значение LoadLumenCardTileShadowDownsampleFactor(CardSample.CardTileAtlasCoord, PhysicalAtlasWidthInTiles)
599 Объявляет — const uint2 WriteTexelCoord = RectCoord.xy + TexelCoordInRect;
600 Объявляет — const uint2 WriteTileCoord = WriteTexelCoord / CARD_TILE_SIZE;
602 Записывает в RWDirectLightingCardCaptureAtlas[WriteTexelCoord] значение float4(OutDirectLightingCardCaptureAtlas, 0.f)
603 Ветка препроцессора — #if INDIRECT_LIGHTING
604   Записывает в RWRadiosityCardCaptureAtlas[WriteTexelCoord] значение float4(OutRadiosityCardCaptureAtlas, 0.f)
609 Ветка препроцессора — #if WAVE_OP_WAVE_SIZE > 0
610   Записывает в ShadowDownsampleFactor.Data[0] значение WaveActiveBitAnd(ShadowDownsampleFactor.Data[0])
611   Записывает в ShadowDownsampleFactor.Data[1] значение WaveActiveBitAnd(ShadowDownsampleFactor.Data[1])
612   Записывает в RadiosityNumFramesAccumulated значение WaveActiveSum(RadiosityNumFramesAccumulated)
615 Ветка препроцессора — #if WAVE_OP_WAVE_SIZE < 64
616   Цикл — for (uint DwordIndex = 0; DwordIndex < 4; ++DwordIndex)
618     Если (DwordIndex > 0)
620       Вызывает GroupMemoryBarrierWithGroupSync()
623     Объявляет — const uint InitStride = (WAVE_OP_WAVE_SIZE == 32 ? 32 : 1);
625     Если (GroupThreadIndex % InitStride == 0)
627       Записывает в SharedShadowDownsampleFactorLow[GroupThreadIndex / InitStride] значение ShadowDownsampleFactor.Data[0][DwordIndex]
628       Записывает в SharedShadowDownsampleFactorHigh[GroupThreadIndex / InitStride] значение ShadowDownsampleFactor.Data[1][DwordIndex]
630       Если (DwordIndex == 0)
632         Записывает в SharedRadiosityNumFramesAccumulated[GroupThreadIndex / InitStride] значение RadiosityNumFramesAccumulated
636     Цикл — for (uint Stride = (WAVE_OP_WAVE_SIZE == 32 ? 1 : 32); Stride >= 1; Stride /= 2)
638       Вызывает GroupMemoryBarrierWithGroupSync()
640       Если (GroupThreadIndex < Stride)
642         Записывает в SharedShadowDownsampleFactorLow[GroupThreadIndex] значение SharedShadowDownsampleFactorLow[GroupThreadIndex] & SharedShadowDownsampleFactorLow[GroupThreadIndex + Stride]
643         Записывает в SharedShadowDownsampleFactorHigh[GroupThreadIndex] значение SharedShadowDownsampleFactorHigh[GroupThreadIndex] & SharedShadowDownsampleFactorHigh[GroupThreadIndex + Stride]
645         Если (DwordIndex == 0)
647           Записывает в SharedRadiosityNumFramesAccumulated[GroupThreadIndex] значение SharedRadiosityNumFramesAccumulated[GroupThreadIndex] + SharedRadiosityNumFramesAccumulated[GroupThreadIndex + Stride]
652     Вызывает GroupMemoryBarrierWithGroupSync()
654     Записывает в ShadowDownsampleFactor.Data[0][DwordIndex] значение SharedShadowDownsampleFactorLow[0]
655     Записывает в ShadowDownsampleFactor.Data[1][DwordIndex] значение SharedShadowDownsampleFactorHigh[0]
656     Если (DwordIndex == 0)
658       Записывает в RadiosityNumFramesAccumulated значение SharedRadiosityNumFramesAccumulated[0]
664 Обновляет RadiosityNumFramesAccumulated операцией /= с (CARD_TILE_SIZE * CARD_TILE_SIZE)
667 Если (GroupThreadIndex == 0)
669   Вызывает WriteLumenCardTileShadowDownsampleFactor(ShadowDownsampleFactor, WriteTileCoord, CardCaptureAtlasWidthInTiles)
670   Ветка препроцессора — #if INDIRECT_LIGHTING
671     Записывает в RWRadiosityNumFramesAccumulatedCardCaptureAtlas[WriteTileCoord] значение RadiosityNumFramesAccumulated
```

<a id="sym-923595"></a>

## CalculateDistanceBasedHeightfieldBias

Shaders/Private/Lumen/LumenSceneLighting.ush, строка 17 · function

```
float CalculateDistanceBasedHeightfieldBias(float SurfaceBias,float3 WorldPosition,float3 WorldCameraOrigin)
```

AST · строки 17–24

```
19 Объявляет — float DistanceBasedHeightfieldBias = SurfaceBias;
20 Объявляет — float WorldPositionDistanceToCamera = GetDistanceToCameraFromViewVector(WorldPosition - WorldCameraOrigin);
21 Записывает в DistanceBasedHeightfieldBias значение SurfaceBias * WorldPositionDistanceToCamera
23 Возвращает clamp(DistanceBasedHeightfieldBias, 0.01, 100.0)
```

<a id="sym-923596"></a>

## GetCardBiasForShadowing

Shaders/Private/Lumen/LumenSceneLighting.ush, строка 26 · function

```
float GetCardBiasForShadowing(float3 L,float3 WorldNormal,float BiasValue)
```

AST · строки 26–31

```
28 Объявляет — float SurfaceBias = BiasValue;
29 Объявляет — float SlopeScaledSurfaceBias = 2.0f * BiasValue;
30 Возвращает SurfaceBias + SlopeScaledSurfaceBias * saturate(1 - dot(L, WorldNormal))
```

<a id="sym-923597"></a>

## GetCardWorldPositionForShadowing

Shaders/Private/Lumen/LumenSceneLighting.ush, строка 33 · function

```
float3 GetCardWorldPositionForShadowing(float3 WorldPosition,float3 L,float3 WorldNormal,float BiasValue)
```

AST · строки 33–36

```
35 Возвращает WorldPosition + L * GetCardBiasForShadowing(L, WorldNormal, BiasValue)
```

<a id="sym-923598"></a>

## LumenSceneLightingStats

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 23 · function

```
void LumenSceneLightingStats(uint CardUpdateContext,StructuredBuffer<uint> CardPageIndexAllocator)
```

AST с фрагментами · строки 23–64

```
25 Объявляет — FShaderPrintContext Context = InitShaderPrintContext(true, float2(0.1, 0.1));
26 Вызывает Newline(Context)
28 Объявляет — LOOP for (uint BucketIndex = 0;
29 Операция — BucketIndex < PRIORITY_HISTOGRAM_SIZE
29 Фрагмент с неоднозначным синтаксисом — ++BucketIndex)
31 Вызывает Print(Context, PriorityHistogram[CardUpdateContext * PRIORITY_HISTOGRAM_SIZE + BucketIndex])
33 Если ((BucketIndex + 1) % 8 == 0)
35   Вызывает Newline(Context)
37 Иначе
39   Вызывает PrintSymbol(Context, _SPC_)
43 Объявляет — const uint MaxUpdateBucketIndex = MaxUpdateBucket[MAX_UPDATE_BUCKET_STRIDE * CardUpdateContext + 0];
44 Объявляет — const uint MaxTilesFromMaxUpdateBucket = MaxUpdateBucket[MAX_UPDATE_BUCKET_STRIDE * CardUpdateContext + 1];
46 Вызывает Newline(Context)
47 Вызывает Print(Context, TEXT("MaxBucket "))
48 Вызывает Print(Context, MaxUpdateBucketIndex)
50 Вызывает Newline(Context)
51 Вызывает Print(Context, TEXT("MaxTilesFromMaxBucket "))
52 Вызывает Print(Context, MaxTilesFromMaxUpdateBucket)
54 Вызывает Newline(Context)
55 Вызывает Print(Context, TEXT("Out "))
57 Вызывает Newline(Context)
58 Вызывает Print(Context, TEXT(" Pages "))
59 Вызывает Print(Context, CardPageIndexAllocator[0])
61 Вызывает Newline(Context)
62 Вызывает Print(Context, TEXT(" Tiles "))
63 Вызывает Print(Context, CardPageTileAllocator[CARD_PAGE_TILE_ALLOCATOR_STRIDE * CardUpdateContext + 0])
```

<a id="sym-923599"></a>

## LumenSceneLightingStats

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 77 · prototype

```
LumenSceneLightingStats(CARD_UPDATE_CONTEXT_DIRECT_LIGHTING,DirectLightingCardPageIndexAllocator)
```

Вхождение вызова · строки 77–77

```
77 В теле другой функции вызывается LumenSceneLightingStats(CARD_UPDATE_CONTEXT_DIRECT_LIGHTING, DirectLightingCardPageIndexAllocator). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923600"></a>

## LumenSceneLightingStats

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 81 · prototype

```
LumenSceneLightingStats(CARD_UPDATE_CONTEXT_INDIRECT_LIGHTING,IndirectLightingCardPageIndexAllocator)
```

Вхождение вызова · строки 81–81

```
81 В теле другой функции вызывается LumenSceneLightingStats(CARD_UPDATE_CONTEXT_INDIRECT_LIGHTING, IndirectLightingCardPageIndexAllocator). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923601"></a>

## DrawTile

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 115 · function

```
void DrawTile(inout FShaderPrintContext Ctx,uint InCardIndex,float2 UVMin,float2 UVMax,float4 Color)
```

AST · строки 115–125

```
117 Объявляет — const float Depth = 0.f;
118 Объявляет — const FLumenCardData Card = GetLumenCardData(InCardIndex);
119 Объявляет — const float3 P0 = GetCardWorldPosition(Card, float2(UVMin.x, UVMin.y), Depth);
120 Объявляет — const float3 P1 = GetCardWorldPosition(Card, float2(UVMax.x, UVMin.y), Depth);
121 Объявляет — const float3 P2 = GetCardWorldPosition(Card, float2(UVMax.x, UVMax.y), Depth);
122 Объявляет — const float3 P3 = GetCardWorldPosition(Card, float2(UVMin.x, UVMax.y), Depth);
124 Вызывает AddQuadWS(Ctx, P0, P1, P2, P3, Color)
```

<a id="sym-923602"></a>

## Newline

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 137 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 137–137

```
137 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923603"></a>

## Print

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 138 · prototype

```
Print(Ctx,NumViews,FontYellow)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-923604"></a>

## Newline

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 138 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 138–138

```
138 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923605"></a>

## Print

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 139 · prototype

```
Print(Ctx,NumLights,FontYellow)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-923606"></a>

## Newline

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 139 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 139–139

```
139 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923607"></a>

## Newline

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 140 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 140–140

```
140 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923608"></a>

## Newline

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 142 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 142–142

```
142 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923609"></a>

## Print

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 143 · prototype

```
Print(Ctx,NumBatchedLights,FontYellow)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-923610"></a>

## Newline

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 143 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 143–143

```
143 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923611"></a>

## Print

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 144 · prototype

```
Print(Ctx,NumStandaloneLights,FontYellow)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-923612"></a>

## Newline

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 144 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 144–144

```
144 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923613"></a>

## Newline

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 145 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 145–145

```
145 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923614"></a>

## Newline

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 146 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 146–146

```
146 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923615"></a>

## Newline

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 147 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 147–147

```
147 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923616"></a>

## Newline

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 148 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 148–148

```
148 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923617"></a>

## Newline

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 150 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 150–150

```
150 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923618"></a>

## Print

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 151 · prototype

```
Print(Ctx,AtlasResolution,FontYellow)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-923619"></a>

## Newline

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 151 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 151–151

```
151 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923620"></a>

## Print

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 152 · prototype

```
Print(Ctx,UpdateAtlasSize,FontYellow)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-923621"></a>

## Newline

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 152 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 152–152

```
152 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923622"></a>

## Print

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 153 · prototype

```
Print(Ctx,MaxUpdateTiles,FontYellow)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-923623"></a>

## Newline

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 153 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 153–153

```
153 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923624"></a>

## Print

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 154 · prototype

```
Print(Ctx,UpdateFactor,FontYellow)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-923625"></a>

## Newline

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 154 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 154–154

```
154 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923626"></a>

## Newline

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 155 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 155–155

```
155 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923627"></a>

## Newline

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 160 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 160–160

```
160 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923628"></a>

## Newline

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 161 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 161–161

```
161 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923629"></a>

## Print

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 162 · prototype

```
Print(Ctx,TraceCount,FontYellow)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-923630"></a>

## Newline

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 162 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 162–162

```
162 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923631"></a>

## Newline

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 163 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 163–163

```
163 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923632"></a>

## Newline

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 168 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 168–168

```
168 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923633"></a>

## Print

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 169 · prototype

```
Print(Ctx,AllocatedCard,FontYellow)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-923634"></a>

## Newline

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 169 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 169–169

```
169 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923635"></a>

## Print

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 170 · prototype

```
Print(Ctx,AllocatedCardTile,FontYellow)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-923636"></a>

## Newline

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 170 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 170–170

```
170 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923637"></a>

## Newline

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 171 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 171–171

```
171 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923638"></a>

## Newline

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 172 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 172–172

```
172 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923639"></a>

## DrawTile

Shaders/Private/Lumen/LumenSceneLightingDebug.usf, строка 240 · prototype

```
DrawTile(Ctx,SelectedCardIndex,SelectedUVMin,SelectedUVMax,ColorPurple)
```

Вхождение вызова · строки 240–240

```
240 В теле другой функции вызывается DrawTile(Ctx, SelectedCardIndex, SelectedUVMin, SelectedUVMax, ColorPurple). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923640"></a>

## GetScreenTileJitter

Shaders/Private/Lumen/LumenScreenProbeCommon.ush, строка 72 · function

```
uint2 GetScreenTileJitter(uint TemporalIndex)
```

AST · строки 72–76

```
74 Возвращает Hammersley16(TemporalIndex, 8, 0) * ScreenProbeDownsampleFactor
```

<a id="sym-923641"></a>

## GetScreenProbeDepth

Shaders/Private/Lumen/LumenScreenProbeCommon.ush, строка 79 · function

```
float GetScreenProbeDepth(uint2 ScreenProbeAtlasCoord,Texture2D<uint> ProbeSceneDepthTexture)
```

Возвращает результат asfloat с аргументами ScreenProbeSceneDepth[ScreenProbeAtlasCoord]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает asfloat(ScreenProbeSceneDepth[ScreenProbeAtlasCoord])
```

<a id="sym-923642"></a>

## GetScreenProbeDepth

Shaders/Private/Lumen/LumenScreenProbeCommon.ush, строка 84 · function

```
float GetScreenProbeDepth(uint2 ScreenProbeAtlasCoord)
```

Возвращает результат GetScreenProbeDepth с аргументами ScreenProbeAtlasCoord, ScreenProbeSceneDepth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает GetScreenProbeDepth(ScreenProbeAtlasCoord, ScreenProbeSceneDepth)
```

<a id="sym-923643"></a>

## GetScreenProbeNormal

Shaders/Private/Lumen/LumenScreenProbeCommon.ush, строка 89 · function

```
float3 GetScreenProbeNormal(uint2 ScreenProbeAtlasCoord)
```

Возвращает результат OctahedronToUnitVector с аргументами ScreenProbeWorldNormal[ScreenProbeAtlasCoord] * 2.0 - 1.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает OctahedronToUnitVector(ScreenProbeWorldNormal[ScreenProbeAtlasCoord] * 2.0 - 1.0)
```

<a id="sym-923644"></a>

## GetNumAdaptiveScreenProbes

Shaders/Private/Lumen/LumenScreenProbeCommon.ush, строка 94 · function

```
uint GetNumAdaptiveScreenProbes()
```

Возвращает результат min с аргументами NumAdaptiveScreenProbes[0], MaxNumAdaptiveProbes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает min(NumAdaptiveScreenProbes[0], MaxNumAdaptiveProbes)
```

<a id="sym-923645"></a>

## GetAdaptiveProbeCoord

Shaders/Private/Lumen/LumenScreenProbeCommon.ush, строка 99 · function

```
uint2 GetAdaptiveProbeCoord(uint2 ScreenTileCoord,uint AdaptiveProbeListIndex)
```

AST · строки 99–104

```
101 Объявляет — uint2 AdaptiveProbeCoord = uint2(AdaptiveProbeListIndex % ScreenProbeDownsampleFactor, AdaptiveProbeListIndex / ScreenProbeDownsampleFactor);
103 Возвращает AdaptiveProbeCoord * ScreenProbeViewSize + ScreenTileCoord
```

<a id="sym-923646"></a>

## GetNumScreenProbes

Shaders/Private/Lumen/LumenScreenProbeCommon.ush, строка 106 · function

```
uint GetNumScreenProbes()
```

AST · строки 106–109

```
108 Возвращает NumUniformScreenProbes + GetNumAdaptiveScreenProbes()
```

<a id="sym-923647"></a>

## EncodeScreenProbeData

Shaders/Private/Lumen/LumenScreenProbeCommon.ush, строка 111 · function

```
uint EncodeScreenProbeData(uint2 ScreenProbeScreenPosition)
```

AST · строки 111–114

```
113 Возвращает (ScreenProbeScreenPosition.x & 0xFFFF) | ((ScreenProbeScreenPosition.y & 0xFFFF) << 16)
```

<a id="sym-923648"></a>

## DecodeScreenProbeData

Shaders/Private/Lumen/LumenScreenProbeCommon.ush, строка 116 · function

```
uint2 DecodeScreenProbeData(uint EncodedProbeData)
```

AST · строки 116–119

```
118 Возвращает uint2(EncodedProbeData & 0xFFFF, (EncodedProbeData >> 16) & 0xFFFF)
```

<a id="sym-923649"></a>

## GetScreenProbeScreenPosition

Shaders/Private/Lumen/LumenScreenProbeCommon.ush, строка 122 · function

```
uint2 GetScreenProbeScreenPosition(uint ScreenProbeIndex)
```

AST · строки 122–133

```
124 Объявляет — uint2 ScreenProbeAtlasCoord = uint2(ScreenProbeIndex % ScreenProbeViewSize.x, ScreenProbeIndex / ScreenProbeViewSize.x);
125 Объявляет — uint2 ScreenProbeScreenPosition = ScreenProbeAtlasCoord * ScreenProbeDownsampleFactor + GetScreenTileJitter(SCREEN_TEMPORAL_INDEX) + View.ViewRectMinAndSize.xy;
127 Если (ScreenProbeIndex >= NumUniformScreenProbes)
129   Записывает в ScreenProbeScreenPosition значение DecodeScreenProbeData(AdaptiveScreenProbeData[ScreenProbeIndex - NumUniformScreenProbes])
132 Возвращает ScreenProbeScreenPosition
```

<a id="sym-923650"></a>

## GetScreenTileCoord

Shaders/Private/Lumen/LumenScreenProbeCommon.ush, строка 135 · function

```
uint2 GetScreenTileCoord(uint2 ScreenProbeScreenPosition)
```

AST · строки 135–138

```
137 Возвращает (ScreenProbeScreenPosition - GetScreenTileJitter(SCREEN_TEMPORAL_INDEX) - View.ViewRectMinAndSize.xy) / ScreenProbeDownsampleFactor
```

<a id="sym-923651"></a>

## GetUniformScreenProbeScreenPosition

Shaders/Private/Lumen/LumenScreenProbeCommon.ush, строка 140 · function

```
uint2 GetUniformScreenProbeScreenPosition(uint2 ScreenTileCoord)
```

AST · строки 140–145

```
142 Объявляет — uint2 ScreenJitter = GetScreenTileJitter(SCREEN_TEMPORAL_INDEX);
143 Объявляет — uint2 ScreenProbeScreenPosition = min((uint2)(View.ViewRectMinAndSize.xy + ScreenTileCoord * ScreenProbeDownsampleFactor + ScreenJitter), (uint2)(View.ViewRectMinAndSize.xy + View.ViewRectMinAndSize.zw) - 1);
144 Возвращает ScreenProbeScreenPosition
```

<a id="sym-923652"></a>

## GetScreenTileCoordFromScreenUV

Shaders/Private/Lumen/LumenScreenProbeCommon.ush, строка 147 · function

```
float2 GetScreenTileCoordFromScreenUV(float2 ScreenUV,uint TemporalIndex)
```

AST · строки 147–150

```
149 Возвращает (ScreenUV - (View.ViewRectMin.xy + GetScreenTileJitter(TemporalIndex) + 0.5f) * View.BufferSizeAndInvSize.zw) / (ScreenProbeDownsampleFactor * View.BufferSizeAndInvSize.zw)
```

<a id="sym-923653"></a>

## GetScreenUVFromScreenTileCoord

Shaders/Private/Lumen/LumenScreenProbeCommon.ush, строка 152 · function

```
float2 GetScreenUVFromScreenTileCoord(uint2 ScreenTileCoord)
```

AST · строки 152–156

```
154 Объявляет — uint2 ScreenProbeScreenPosition = ScreenTileCoord * ScreenProbeDownsampleFactor + GetScreenTileJitter(SCREEN_TEMPORAL_INDEX) + View.ViewRectMinAndSize.xy;
155 Возвращает (ScreenProbeScreenPosition + .5f) * View.BufferSizeAndInvSize.zw
```

<a id="sym-923654"></a>

## GetScreenUVFromScreenProbePosition

Shaders/Private/Lumen/LumenScreenProbeCommon.ush, строка 158 · function

```
float2 GetScreenUVFromScreenProbePosition(uint2 ScreenProbeScreenPosition)
```

AST · строки 158–163

```
161 Объявляет — float2 ScreenCoord = min((float2)ScreenProbeScreenPosition, View.ViewRectMin.xy + View.ViewSizeAndInvSize.xy - 1.0f);
162 Возвращает (ScreenCoord + .5f) * View.BufferSizeAndInvSize.zw
```

<a id="sym-923655"></a>

## EncodeScreenProbeSpeed

Shaders/Private/Lumen/LumenScreenProbeCommon.ush, строка 165 · function

```
uint EncodeScreenProbeSpeed(float ProbeSpeed,bool bTwoSidedFoliage,bool bHair)
```

AST · строки 165–172

```
171 Возвращает (f32tof16(ProbeSpeed) & 0x7FFE) | (bTwoSidedFoliage ? 0x8000 : 0) | (bHair ? 0x1 : 0)
```

<a id="sym-923656"></a>

## GetScreenProbeIsTwoSidedFoliage

Shaders/Private/Lumen/LumenScreenProbeCommon.ush, строка 174 · function

```
bool GetScreenProbeIsTwoSidedFoliage(uint2 ScreenProbeAtlasCoord)
```

AST · строки 174–178

```
176 Объявляет — uint Encoded = ScreenProbeWorldSpeed.Load(int3(ScreenProbeAtlasCoord, 0));
177 Возвращает (Encoded & 0x8000) != 0
```

<a id="sym-923657"></a>

## GetScreenProbeIsHair

Shaders/Private/Lumen/LumenScreenProbeCommon.ush, строка 180 · function

```
bool GetScreenProbeIsHair(uint2 ScreenProbeAtlasCoord)
```

AST · строки 180–184

```
182 Объявляет — uint Encoded = ScreenProbeWorldSpeed.Load(int3(ScreenProbeAtlasCoord, 0));
183 Возвращает (Encoded & 0x1) != 0
```

<a id="sym-923658"></a>

## GetScreenProbeSpeed

Shaders/Private/Lumen/LumenScreenProbeCommon.ush, строка 186 · function

```
float GetScreenProbeSpeed(uint2 ScreenProbeAtlasCoord)
```

AST · строки 186–190

```
188 Объявляет — uint Encoded = ScreenProbeWorldSpeed.Load(int3(ScreenProbeAtlasCoord, 0));
189 Возвращает f16tof32(Encoded & 0x7FFE)
```

<a id="sym-923659"></a>

## GetScreenProbeMoving

Shaders/Private/Lumen/LumenScreenProbeCommon.ush, строка 194 · function

```
float GetScreenProbeMoving(uint2 ScreenProbeAtlasCoord)
```

Возвращает результат индексирования ScreenProbeMoving значением ScreenProbeAtlasCoord. Проверка допустимости индекса внутри оператора [] зависит от типа ScreenProbeMoving.

AST · строки 194–197

```
196 Возвращает ScreenProbeMoving[ScreenProbeAtlasCoord]
```

<a id="sym-923660"></a>

## EncodeScreenProbeTraceTexel

Shaders/Private/Lumen/LumenScreenProbeCommon.ush, строка 202 · function

```
uint EncodeScreenProbeTraceTexel(uint ScreenProbeIndex,uint2 TraceTexelCoord)
```

AST · строки 202–205

```
204 Возвращает (ScreenProbeIndex & 0xFFFFF) | ((TraceTexelCoord.x & 0x1F) << 20) | ((TraceTexelCoord.y & 0x1F) << 25)
```

<a id="sym-923661"></a>

## DecodeScreenProbeTraceTexel

Shaders/Private/Lumen/LumenScreenProbeCommon.ush, строка 207 · function

```
void DecodeScreenProbeTraceTexel(uint TraceTexelData,out uint ScreenProbeIndex,out uint2 TraceTexelCoord)
```

AST · строки 207–212

```
209 Записывает в ScreenProbeIndex значение TraceTexelData & 0xFFFFF
210 Записывает в TraceTexelCoord.x значение (TraceTexelData >> 20) & 0x1F
211 Записывает в TraceTexelCoord.y значение (TraceTexelData >> 25) & 0x1F
```

<a id="sym-923662"></a>

## HasDistanceFieldRepresentation

Shaders/Private/Lumen/LumenScreenProbeCommon.ush, строка 216 · function

```
bool HasDistanceFieldRepresentation(float2 ScreenUV)
```

AST · строки 216–223

```
218 Ветка препроцессора — #if USE_DISTANCE_FIELD_REPRESENTATION_BIT
219   Возвращает (LightingChannelsTexture[(int2)(ScreenUV * View.BufferSizeAndInvSize.xy)] & (1 << LIGHTING_CHANNELS_TEXTURE_RAY_TRACING_REPRESENTATION_BIT)) != 0
220   Ветка препроцессора — #else
221     Возвращает true
```

<a id="sym-923663"></a>

## GetScreenTraceDepthThresholdScale

Shaders/Private/Lumen/LumenScreenProbeCommon.ush, строка 225 · function

```
float GetScreenTraceDepthThresholdScale(float2 ScreenUV)
```

AST · строки 225–232

```
227 Если (HasDistanceFieldRepresentation(ScreenUV))
229   Возвращает 1.0f
231 Возвращает ScreenTraceNoFallbackThicknessScale
```

<a id="sym-923664"></a>

## GetProbeMaxHitDistance

Shaders/Private/Lumen/LumenScreenProbeCommon.ush, строка 234 · function

```
float GetProbeMaxHitDistance()
```

AST · строки 234–237

```
236 Возвращает MaxHalfFloat
```

<a id="sym-923665"></a>

## EncodeProbeRayDistance

Shaders/Private/Lumen/LumenScreenProbeCommon.ush, строка 239 · function

```
uint EncodeProbeRayDistance(float HitDistance,bool bHit,bool bMoving,bool bReachedRadianceCache)
```

AST · строки 239–252

```
241 Записывает в HitDistance значение max(HitDistance, 0.0f)
243 Объявляет — uint EncodedRay = 0;
246 Записывает в EncodedRay значение asuint(HitDistance) & 0x7FFFFFFC
247 Обновляет EncodedRay операцией |= с bHit ? (1 << 0) : 0
248 Обновляет EncodedRay операцией |= с bMoving ? (1 << 1) : 0
249 Обновляет EncodedRay операцией |= с bReachedRadianceCache ? (1 << 31) : 0
251 Возвращает EncodedRay
```

<a id="sym-923666"></a>

## DecodeProbeRayDistance

Shaders/Private/Lumen/LumenScreenProbeCommon.ush, строка 262 · function

```
FProbeRayDistance DecodeProbeRayDistance(uint Encoded)
```

AST · строки 262–270

```
264 Объявляет — FProbeRayDistance ProbeRayDistance;
265 Записывает в ProbeRayDistance.bHit значение (Encoded & (1 << 0)) != 0
266 Записывает в ProbeRayDistance.bMoving значение (Encoded & (1 << 1)) != 0
267 Записывает в ProbeRayDistance.bReachedRadianceCache значение (Encoded & (1 << 31)) != 0
268 Записывает в ProbeRayDistance.HitDistance значение asfloat(Encoded & 0x7FFFFFFC)
269 Возвращает ProbeRayDistance
```

<a id="sym-923667"></a>

## DrawPoint

Shaders/Private/Lumen/LumenScreenProbeDebug.usf, строка 11 · function

```
void DrawPoint(FShaderPrintContext Context,uint2 ScreenCoord,float4 Color)
```

AST · строки 11–16

```
14 Обновляет ScreenCoord операцией /= с View.ViewResolutionFraction
15 Вызывает AddQuadSS(Context, ScreenCoord - 1.0f, ScreenCoord + 1.0f, Color)
```

<a id="sym-923668"></a>

## Print

Shaders/Private/Lumen/LumenScreenProbeDebug.usf, строка 29 · prototype

```
Print(Context,GetNumScreenProbes ())
```

Вхождение вызова · строки 29–29

```
29 В теле другой функции вызывается Print(Context, GetNumScreenProbes()). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923669"></a>

## Newline

Shaders/Private/Lumen/LumenScreenProbeDebug.usf, строка 31 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 31–31

```
31 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923670"></a>

## Print

Shaders/Private/Lumen/LumenScreenProbeDebug.usf, строка 33 · prototype

```
Print(Context,NumUniformScreenProbes)
```

Вхождение вызова · строки 33–33

```
33 В теле другой функции вызывается Print(Context, NumUniformScreenProbes). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923671"></a>

## Newline

Shaders/Private/Lumen/LumenScreenProbeDebug.usf, строка 35 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 35–35

```
35 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923672"></a>

## Print

Shaders/Private/Lumen/LumenScreenProbeDebug.usf, строка 37 · prototype

```
Print(Context,GetNumAdaptiveScreenProbes ())
```

Вхождение вызова · строки 37–37

```
37 В теле другой функции вызывается Print(Context, GetNumAdaptiveScreenProbes()). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923673"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenScreenProbeFiltering.usf, строка 57 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923674"></a>

## UnpackRayInfo

Shaders/Private/Lumen/LumenScreenProbeFiltering.usf, строка 69 · prototype

```
UnpackRayInfo(RayInfo,RayTexelCoord,RayLevel)
```

Вхождение вызова · строки 69–69

```
69 В теле другой функции вызывается UnpackRayInfo(RayInfo, RayTexelCoord, RayLevel). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923675"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenScreenProbeFiltering.usf, строка 133 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923676"></a>

## GetFilterPositionWeight

Shaders/Private/Lumen/LumenScreenProbeFiltering.usf, строка 292 · function

```
float GetFilterPositionWeight(float ProbeDepth,float SceneDepth)
```

AST · строки 292–297

```
294 Объявляет — float DepthDifference = abs(ProbeDepth - SceneDepth);
295 Объявляет — float RelativeDepthDifference = DepthDifference / SceneDepth;
296 Возвращает ProbeDepth >= 0 ? exp2(-SpatialFilterPositionWeightScale * (RelativeDepthDifference * RelativeDepthDifference)) : 0
```

<a id="sym-923677"></a>

## GatherNeighborRadiance

Shaders/Private/Lumen/LumenScreenProbeFiltering.usf, строка 299 · function

```
void GatherNeighborRadiance(int2 NeighborScreenTileCoord,uint2 ProbeTexelCoord,float3 WorldPosition,float3 WorldConeDirection,float SceneDepth,float HitDistance,bool bRelaxAngleWeight,inout float3 TotalRadiance,inout float TotalAO,inout float TotalWeight)
```

AST · строки 299–382

```
311 Если (all(and(NeighborScreenTileCoord >= 0, NeighborScreenTileCoord < (int2)ScreenProbeViewSize)))
313   Объявляет — uint2 NeighborScreenProbeAtlasCoord = NeighborScreenTileCoord;
314   Объявляет — uint2 NeighborScreenProbeScreenPosition = GetUniformScreenProbeScreenPosition(NeighborScreenProbeAtlasCoord);
315   Объявляет — float NeighborSceneDepth = GetScreenProbeDepth(NeighborScreenProbeAtlasCoord);
316   Объявляет — float PositionWeight = GetFilterPositionWeight(NeighborSceneDepth, SceneDepth);
318   Операция — #define FILTER_SEARCH_ADAPTIVE_PROBES 0
319   Ветка препроцессора — #if FILTER_SEARCH_ADAPTIVE_PROBES
320     Если (PositionWeight <= 0.0f)
322       Объявляет — uint NumAdaptiveProbes = ScreenTileAdaptiveProbeHeader[NeighborScreenTileCoord];
324       Цикл — for (uint AdaptiveProbeListIndex = 0; AdaptiveProbeListIndex < NumAdaptiveProbes; AdaptiveProbeListIndex++)
326         Объявляет — uint2 AdaptiveProbeCoord = GetAdaptiveProbeCoord(NeighborScreenTileCoord, AdaptiveProbeListIndex);
327         Объявляет — uint AdaptiveProbeIndex = ScreenTileAdaptiveProbeIndices[AdaptiveProbeCoord];
328         Объявляет — uint ScreenProbeIndex = AdaptiveProbeIndex + NumUniformScreenProbes;
330         Объявляет — uint2 NewNeighborScreenProbeScreenPosition = GetScreenProbeScreenPosition(ScreenProbeIndex);
331         Объявляет — uint2 NewNeighborScreenProbeAtlasCoord = uint2(ScreenProbeIndex % ScreenProbeAtlasViewSize.x, ScreenProbeIndex / ScreenProbeAtlasViewSize.x);
332         Объявляет — float NewNeighborSceneDepth = GetScreenProbeDepth(NewNeighborScreenProbeAtlasCoord);
333         Объявляет — float NewPositionWeight = GetFilterPositionWeight(NewNeighborSceneDepth, SceneDepth);
335         Если (NewPositionWeight > PositionWeight)
337           Записывает в PositionWeight значение NewPositionWeight
338           Записывает в NeighborScreenProbeAtlasCoord значение NewNeighborScreenProbeAtlasCoord
339           Записывает в NeighborScreenProbeScreenPosition значение NewNeighborScreenProbeScreenPosition
340           Записывает в NeighborSceneDepth значение NewNeighborSceneDepth
346   Если (PositionWeight > 0.0f)
348     Объявляет — uint2 NeighborTraceCoord = NeighborScreenProbeAtlasCoord * ScreenProbeGatherOctahedronResolution + ProbeTexelCoord;
349     Объявляет — float NeighborRadianceDepth = DecodeProbeHitDistanceForFiltering(ScreenProbeHitDistance.Load(int3(NeighborTraceCoord, 0)).x);
351     Если (NeighborRadianceDepth >= 0)
353       Объявляет — float AngleWeight = 1.0f;
355       Если (!bRelaxAngleWeight)
358         Если (HitDistance >= 0)
360           Записывает в NeighborRadianceDepth значение min(NeighborRadianceDepth, HitDistance)
362         Объявляет — float2 NeighborScreenUV = (NeighborScreenProbeScreenPosition + .5f) * View.BufferSizeAndInvSize.zw;
363         Объявляет — float3 NeighborWorldPosition = GetWorldPositionFromScreenUV(NeighborScreenUV, NeighborSceneDepth);
364         Объявляет — float3 NeighborHitPosition = NeighborWorldPosition + WorldConeDirection * NeighborRadianceDepth;
365         Объявляет — float3 ToNeighborHit = NeighborHitPosition - WorldPosition;
367         Объявляет — float NeighborAngle = acosFast(dot(ToNeighborHit, WorldConeDirection) / length(ToNeighborHit));
368         Записывает в AngleWeight значение 1.0f - saturate(NeighborAngle / SpatialFilterMaxRadianceHitAngle)
371       Объявляет — float Weight = PositionWeight * AngleWeight;
372       Обновляет TotalRadiance операцией += с ScreenProbeRadiance.Load(int3(NeighborTraceCoord, 0)).xyz * Weight
374       Ветка препроцессора — #if SCREEN_PROBE_EXTRA_AO
375         Обновляет TotalAO операцией += с ScreenProbeExtraAO.Load(int3(NeighborTraceCoord, 0)) * Weight
378       Обновляет TotalWeight операцией += с Weight
```

<a id="sym-923678"></a>

## WaveActiveSumFloat3

Shaders/Private/Lumen/LumenScreenProbeFiltering.usf, строка 509 · function

```
float3 WaveActiveSumFloat3(float3 Vec)
```

AST · строки 509–515

```
511 Возвращает float3( WaveActiveSum(Vec.x), WaveActiveSum(Vec.y), WaveActiveSum(Vec.z))
```

<a id="sym-923679"></a>

## WaveActiveSumFloat4

Shaders/Private/Lumen/LumenScreenProbeFiltering.usf, строка 517 · function

```
float4 WaveActiveSumFloat4(float4 Vec)
```

AST · строки 517–524

```
519 Возвращает float4( WaveActiveSum(Vec.x), WaveActiveSum(Vec.y), WaveActiveSum(Vec.z), WaveActiveSum(Vec.w))
```

<a id="sym-923680"></a>

## WriteExtraAO

Shaders/Private/Lumen/LumenScreenProbeFiltering.usf, строка 554 · function

```
void WriteExtraAO(uint2 ScreenProbeAtlasCoord,uint2 IrradianceProbeTexelCoord,float AO)
```

AST · строки 554–557

```
556 Записывает в RWScreenProbeExtraAOWithBorder[ScreenProbeAtlasCoord * IRRADIANCE_PROBE_WITH_BORDER_RES + IrradianceProbeTexelCoord] значение AO
```

<a id="sym-923681"></a>

## IntegrateExtraAO

Shaders/Private/Lumen/LumenScreenProbeFiltering.usf, строка 560 · function

```
float IntegrateExtraAO(float3 ProbeTexelDirection)
```

AST · строки 560–591

```
562 Объявляет — float InvHemisphereResolution = 1.0f / ScreenProbeGatherOctahedronResolution;
564 Объявляет — float TotalAO = 0;
565 Объявляет — float TotalWeight = 0;
567 Цикл — for (uint TexelY = 0; TexelY < ScreenProbeGatherOctahedronResolution; TexelY++)
569   Цикл — for (uint TexelX = 0; TexelX < ScreenProbeGatherOctahedronResolution; TexelX++)
571     Объявляет — float2 ProbeTexelCenter = float2(0.5, 0.5);
572     Объявляет — float2 ReadProbeUV = (float2(TexelX, TexelY) + ProbeTexelCenter) * InvHemisphereResolution;
573     Объявляет — float3 WorldConeDirection = EquiAreaSphericalMapping(ReadProbeUV);
574     Объявляет — float NdotL = dot(WorldConeDirection, ProbeTexelDirection);
576     Если (NdotL > 0)
578       Объявляет — float SampleWeight = saturate(NdotL);
579       Объявляет — float AO = SharedAO[TexelY][TexelX];
581       Если (AO >= 0)
583         Обновляет TotalAO операцией += с AO * SampleWeight
584         Обновляет TotalWeight операцией += с SampleWeight
590 Возвращает TotalAO / TotalWeight
```

<a id="sym-923682"></a>

## WAVESIZE

Shaders/Private/Lumen/LumenScreenProbeFiltering.usf, строка 595 · function

```
WAVESIZE(WAVE_OP_WAVE_SIZE)
```

Текст тела в диапазоне Ctags · строки 595–998

```
604 Строка реализации — const uint LinearThreadIndex = GroupThreadId.y * THREADGROUP_SIZE + GroupThreadId.x;
605 Директива препроцессора — #if WAVE_OP_WAVE_SIZE == 32
606 Условие в исходнике — if (LinearThreadIndex < 2)
608 Строка реализации — SharedWaveSumRadianceSH[LinearThreadIndex] = (FThreeBandSHVectorRGB)0;
609 Директива препроцессора — #if SCREEN_PROBE_EXTRA_AO
610 Строка реализации — SharedWaveSumAOSH[LinearThreadIndex] = (FThreeBandSHVector)0;
611 Строка реализации — SharedWaveSumAOWeightSH[LinearThreadIndex] = (FThreeBandSHVector)0;
612 Директива препроцессора — #endif
614 Директива препроцессора — #endif
616 Строка реализации — uint2 ScreenProbeAtlasCoord = GroupId.xy;
617 Строка реализации — uint ScreenProbeIndex = ScreenProbeAtlasCoord.y * ScreenProbeAtlasViewSize.x + ScreenProbeAtlasCoord.x;
619 Условие в исходнике — if (ScreenProbeIndex < GetNumScreenProbes() && ScreenProbeAtlasCoord.x < ScreenProbeAtlasViewSize.x)
621 Строка реализации — float SceneDepth = GetScreenProbeDepth(ScreenProbeAtlasCoord);
623 Условие в исходнике — if (SceneDepth > 0)
625 Строка реализации — uint ThreadIndex = GroupThreadId.y * ScreenProbeGatherOctahedronResolution + GroupThreadId.x;
626 Строка реализации — uint2 ProbeTexelCoord = GroupThreadId.xy;
632 Строка реализации — bool bValidTexel = all(ProbeTexelCoord < ScreenProbeGatherOctahedronResolution);
633 Строка реализации — FThreeBandSHVectorRGB RadianceSH = (FThreeBandSHVectorRGB)0;
634 Строка реализации — FThreeBandSHVector AOSHSum = (FThreeBandSHVector)0;
635 Строка реализации — FThreeBandSHVector AOWeightSHSum = (FThreeBandSHVector)0;
637 Условие в исходнике — if (bValidTexel)
639 Строка реализации — float2 ProbeTexelCenter = float2(0.5, 0.5);
640 Строка реализации — float2 ProbeUV = (ProbeTexelCoord + ProbeTexelCenter) / (float)ScreenProbeGatherOctahedronResolution;
641 Строка реализации — float3 WorldConeDirection = EquiAreaSphericalMapping(ProbeUV);
643 Строка реализации — uint2 ReadIndex = ScreenProbeAtlasCoord * ScreenProbeGatherOctahedronResolution + ProbeTexelCoord;
644 Строка реализации — float3 Radiance = ScreenProbeRadiance.Load(int3(ReadIndex, 0)).xyz;
646 Директива препроцессора — #if SCREEN_PROBE_EXTRA_AO
647 Строка реализации — float HitDistance = DecodeProbeHitDistanceForFiltering(ScreenProbeHitDistance.Load(int3(DispatchThreadId.xy, 0)).x);
648 Строка реализации — float AO = -1.0;
649 Строка реализации — float AOWeight = 0.0;
650 Условие в исходнике — if (HitDistance >= 0.0)
652 Строка реализации — AO = ScreenProbeExtraAO.Load(int3(ReadIndex, 0));
653 Строка реализации — AOWeight = 1.0;
655 Директива препроцессора — #endif
657 Строка реализации — FThreeBandSHVector BasisFunction = SHBasisFunction3(WorldConeDirection);
658 Директива препроцессора — #if WAVE_OP_WAVE_SIZE > 0
659 Строка реализации — FThreeBandSHVectorRGB LightingSH = MulSH3(BasisFunction, Radiance);
661 Строка реализации — float InvNumSamples = 1.0f / (ScreenProbeGatherOctahedronResolution * ScreenProbeGatherOctahedronResolution);
662 Строка реализации — RadianceSH.R.V0 = WaveActiveSumFloat4(LightingSH.R.V0) * InvNumSamples;
663 Строка реализации — RadianceSH.G.V0 = WaveActiveSumFloat4(LightingSH.G.V0) * InvNumSamples;
664 Строка реализации — RadianceSH.B.V0 = WaveActiveSumFloat4(LightingSH.B.V0) * InvNumSamples;
666 Строка реализации — RadianceSH.R.V1 = WaveActiveSumFloat4(LightingSH.R.V1) * InvNumSamples;
667 Строка реализации — RadianceSH.G.V1 = WaveActiveSumFloat4(LightingSH.G.V1) * InvNumSamples;
668 Строка реализации — RadianceSH.B.V1 = WaveActiveSumFloat4(LightingSH.B.V1) * InvNumSamples;
670 Строка реализации — RadianceSH.R.V2 = WaveActiveSum(LightingSH.R.V2) * InvNumSamples;
671 Строка реализации — RadianceSH.G.V2 = WaveActiveSum(LightingSH.G.V2) * InvNumSamples;
672 Строка реализации — RadianceSH.B.V2 = WaveActiveSum(LightingSH.B.V2) * InvNumSamples;
674 Директива препроцессора — #if SCREEN_PROBE_EXTRA_AO
675 Строка реализации — FThreeBandSHVector AOSH = (FThreeBandSHVector)0;
676 Строка реализации — FThreeBandSHVector AOWeightSH = (FThreeBandSHVector)0;
677 Условие в исходнике — if (AO>= 0.0)
679 Строка реализации — AOSH = MulSH3(BasisFunction, AO);
680 Строка реализации — AOWeightSH = MulSH3(BasisFunction, AOWeight);
683 Строка реализации — AOSHSum.V0 = WaveActiveSum(AOSH.V0);
684 Строка реализации — AOSHSum.V1 = WaveActiveSum(AOSH.V1);
685 Строка реализации — AOSHSum.V2 = WaveActiveSum(AOSH.V2);
687 Строка реализации — AOWeightSHSum.V0 = WaveActiveSum(AOWeightSH.V0);
688 Строка реализации — AOWeightSHSum.V1 = WaveActiveSum(AOWeightSH.V1);
689 Строка реализации — AOWeightSHSum.V2 = WaveActiveSum(AOWeightSH.V2);
690 Директива препроцессора — #endif
691 Директива препроцессора — #if WAVE_OP_WAVE_SIZE == 32
693 Строка реализации — const uint WaveIndex = ThreadIndex < WAVE_OP_WAVE_SIZE ? 0 : 1;
695 Условие в исходнике — if (WaveIsFirstLane())
697 Строка реализации — SharedWaveSumRadianceSH[WaveIndex].R.V0 = RadianceSH.R.V0;
698 Строка реализации — SharedWaveSumRadianceSH[WaveIndex].G.V0 = RadianceSH.G.V0;
699 Строка реализации — SharedWaveSumRadianceSH[WaveIndex].B.V0 = RadianceSH.B.V0;
700 Строка реализации — SharedWaveSumRadianceSH[WaveIndex].R.V1 = RadianceSH.R.V1;
701 Строка реализации — SharedWaveSumRadianceSH[WaveIndex].G.V1 = RadianceSH.G.V1;
702 Строка реализации — SharedWaveSumRadianceSH[WaveIndex].B.V1 = RadianceSH.B.V1;
703 Строка реализации — SharedWaveSumRadianceSH[WaveIndex].R.V2 = RadianceSH.R.V2;
704 Строка реализации — SharedWaveSumRadianceSH[WaveIndex].G.V2 = RadianceSH.G.V2;
705 Строка реализации — SharedWaveSumRadianceSH[WaveIndex].B.V2 = RadianceSH.B.V2;
707 Директива препроцессора — #if SCREEN_PROBE_EXTRA_AO
708 Строка реализации — SharedWaveSumAOSH[WaveIndex].V0 = AOSHSum.V0;
709 Строка реализации — SharedWaveSumAOSH[WaveIndex].V1 = AOSHSum.V1;
710 Строка реализации — SharedWaveSumAOSH[WaveIndex].V2 = AOSHSum.V2;
712 Строка реализации — SharedWaveSumAOWeightSH[WaveIndex].V0 = AOWeightSHSum.V0;
713 Строка реализации — SharedWaveSumAOWeightSH[WaveIndex].V1 = AOWeightSHSum.V1;
714 Строка реализации — SharedWaveSumAOWeightSH[WaveIndex].V2 = AOWeightSHSum.V2;
715 Директива препроцессора — #endif
719 Строка реализации — GroupMemoryBarrierWithGroupSync();
721 Условие в исходнике — if (bValidTexel)
723 Строка реализации — const uint OtherWaveIndex = ThreadIndex < WAVE_OP_WAVE_SIZE ? 1 : 0;
725 Строка реализации — RadianceSH.R.V0 += SharedWaveSumRadianceSH[OtherWaveIndex].R.V0;
726 Строка реализации — RadianceSH.G.V0 += SharedWaveSumRadianceSH[OtherWaveIndex].G.V0;
727 Строка реализации — RadianceSH.B.V0 += SharedWaveSumRadianceSH[OtherWaveIndex].B.V0;
728 Строка реализации — RadianceSH.R.V1 += SharedWaveSumRadianceSH[OtherWaveIndex].R.V1;
729 Строка реализации — RadianceSH.G.V1 += SharedWaveSumRadianceSH[OtherWaveIndex].G.V1;
730 Строка реализации — RadianceSH.B.V1 += SharedWaveSumRadianceSH[OtherWaveIndex].B.V1;
731 Строка реализации — RadianceSH.R.V2 += SharedWaveSumRadianceSH[OtherWaveIndex].R.V2;
732 Строка реализации — RadianceSH.G.V2 += SharedWaveSumRadianceSH[OtherWaveIndex].G.V2;
733 Строка реализации — RadianceSH.B.V2 += SharedWaveSumRadianceSH[OtherWaveIndex].B.V2;
735 Директива препроцессора — #if SCREEN_PROBE_EXTRA_AO
736 Строка реализации — AOSHSum.V0 += SharedWaveSumAOSH[OtherWaveIndex].V0;
737 Строка реализации — AOSHSum.V1 += SharedWaveSumAOSH[OtherWaveIndex].V1;
738 Строка реализации — AOSHSum.V2 += SharedWaveSumAOSH[OtherWaveIndex].V2;
740 Строка реализации — AOWeightSHSum.V0 += SharedWaveSumAOWeightSH[OtherWaveIndex].V0;
741 Строка реализации — AOWeightSHSum.V1 += SharedWaveSumAOWeightSH[OtherWaveIndex].V1;
742 Строка реализации — AOWeightSHSum.V2 += SharedWaveSumAOWeightSH[OtherWaveIndex].V2;
743 Директива препроцессора — #endif
744 Директива препроцессора — #endif
746 Директива препроцессора — #if PROBE_IRRADIANCE_FORMAT == PROBE_IRRADIANCE_FORMAT_SH3
748 Строка реализации — float3 AmbientRGB = float3(RadianceSH.R.V0.x, RadianceSH.G.V0.x, RadianceSH.B.V0.x);
750 Условие в исходнике — if (ThreadIndex == 0)
752 Строка реализации — RWScreenProbeRadianceSHAmbient[ScreenProbeAtlasCoord] = QuantizeForFloatRenderTarget(AmbientRGB, int3(ScreenProbeAtlasCoord, View.StateFrameIndexMod8));
755 Строка реализации — float4 DirectionalSH0[3];
756 Строка реализации — DirectionalSH0[0] = float4(RadianceSH.R.V0.yzw, RadianceSH.R.V1.x);
757 Строка реализации — DirectionalSH0[1] = float4(RadianceSH.G.V0.yzw, RadianceSH.G.V1.x);
758 Строка реализации — DirectionalSH0[2] = float4(RadianceSH.B.V0.yzw, RadianceSH.B.V1.x);
760 Строка реализации — float4 DirectionalSH1[3];
761 Строка реализации — DirectionalSH1[0] = float4(RadianceSH.R.V1.yzw, RadianceSH.R.V2);
762 Строка реализации — DirectionalSH1[1] = float4(RadianceSH.G.V1.yzw, RadianceSH.G.V2);
763 Строка реализации — DirectionalSH1[2] = float4(RadianceSH.B.V1.yzw, RadianceSH.B.V2);
765 Условие в исходнике — if (ThreadIndex < 3)
767 Строка реализации — float4 ThreadDirectionalSH0 = DirectionalSH0[ThreadIndex];
768 Строка реализации — float4 ThreadDirectionalSH1 = DirectionalSH1[ThreadIndex];
770 Директива препроцессора — #if SH_QUANTIZE_DIRECTIONAL_COEFFICIENTS
771 Строка реализации — float4 CoefficientNormalizationScale0 = float4(
772 Строка реализации — 0.282095f / 0.488603f,
773 Строка реализации — 0.282095f / 0.488603f,
774 Строка реализации — 0.282095f / 0.488603f,
775 Строка реализации — 0.282095f / 1.092548f);
777 Строка реализации — float4 CoefficientNormalizationScale1 = float4(
778 Строка реализации — 0.282095f / 1.092548f,
779 Строка реализации — 0.282095f / (4.0f * 0.315392f),
780 Строка реализации — 0.282095f / 1.092548f,
781 Строка реализации — 0.282095f / (2.0f * 0.546274f));
783 Строка реализации — ThreadDirectionalSH0 = ThreadDirectionalSH0 * CoefficientNormalizationScale0 / max(AmbientRGB[ThreadIndex], .00001f) * .5f + .5f;
784 Строка реализации — ThreadDirectionalSH1 = ThreadDirectionalSH1 * CoefficientNormalizationScale1 / max(AmbientRGB[ThreadIndex], .00001f) * .5f + .5f;
785 Директива препроцессора — #endif
787 Строка реализации — RWScreenProbeRadianceSHDirectional[uint2(ScreenProbeAtlasCoord.x + (ThreadIndex * 2 + 0) * ScreenProbeAtlasViewSize.x, ScreenProbeAtlasCoord.y)] = ThreadDirectionalSH0;
788 Строка реализации — RWScreenProbeRadianceSHDirectional[uint2(ScreenProbeAtlasCoord.x + (ThreadIndex * 2 + 1) * ScreenProbeAtlasViewSize.x, ScreenProbeAtlasCoord.y)] = ThreadDirectionalSH1;
791 Директива препроцессора — #endif
793 Директива препроцессора — #if PROBE_IRRADIANCE_FORMAT == PROBE_IRRADIANCE_FORMAT_OCT || SCREEN_PROBE_EXTRA_AO
795 Цикл — for (uint Y = ProbeTexelCoord.y; Y < IRRADIANCE_PROBE_WITH_BORDER_RES; Y += ScreenProbeGatherOctahedronResolution)
797 Цикл — for (uint X = ProbeTexelCoord.x; X < IRRADIANCE_PROBE_WITH_BORDER_RES; X += ScreenProbeGatherOctahedronResolution)
799 Строка реализации — uint2 IrradianceProbeTexelCoord = uint2(X, Y);
800 Строка реализации — uint2 WrappedProbeTexelCoord = OctahedralMapWrapBorder(IrradianceProbeTexelCoord, IRRADIANCE_PROBE_WITH_BORDER_RES, 1);
801 Строка реализации — float2 ProbeUV = (WrappedProbeTexelCoord + 0.5f) / IRRADIANCE_PROBE_RES;
802 Строка реализации — float3 ProbeTexelDirection = EquiAreaSphericalMapping(ProbeUV);
803 Строка реализации — FThreeBandSHVector DiffuseTransferSH = CalcDiffuseTransferSH3(ProbeTexelDirection, 1.0f);
805 Директива препроцессора — #if PROBE_IRRADIANCE_FORMAT == PROBE_IRRADIANCE_FORMAT_OCT
806 Строка реализации — float3 Irradiance = 4.0f * PI * DotSH3(RadianceSH, DiffuseTransferSH);
807 Строка реализации — uint2 TexelAtlasCoord = ScreenProbeAtlasCoord * IRRADIANCE_PROBE_WITH_BORDER_RES + IrradianceProbeTexelCoord;
808 Строка реализации — RWScreenProbeIrradianceWithBorder[TexelAtlasCoord] = QuantizeForFloatRenderTarget(Irradiance, int3(TexelAtlasCoord, View.StateFrameIndexMod8));
809 Директива препроцессора — #endif
811 Директива препроцессора — #if SCREEN_PROBE_EXTRA_AO
812 Строка реализации — float ExtraAOWeightSum = DotSH3(AOWeightSHSum, DiffuseTransferSH);
813 Строка реализации — float ExtraAO = DotSH3(AOSHSum, DiffuseTransferSH) / ExtraAOWeightSum;
814 Строка реализации — WriteExtraAO(ScreenProbeAtlasCoord, IrradianceProbeTexelCoord, ExtraAO);
815 Директива препроцессора — #endif
819 Директива препроцессора — #endif
820 Директива препроцессора — #else
821 Строка реализации — SharedSHBasisFunctions[ThreadIndex][0] = BasisFunction.V0.x;
822 Строка реализации — SharedSHBasisFunctions[ThreadIndex][1] = BasisFunction.V0.y;
823 Строка реализации — SharedSHBasisFunctions[ThreadIndex][2] = BasisFunction.V0.z;
824 Строка реализации — SharedSHBasisFunctions[ThreadIndex][3] = BasisFunction.V0.w;
825 Строка реализации — SharedSHBasisFunctions[ThreadIndex][4] = BasisFunction.V1.x;
826 Строка реализации — SharedSHBasisFunctions[ThreadIndex][5] = BasisFunction.V1.y;
827 Строка реализации — SharedSHBasisFunctions[ThreadIndex][6] = BasisFunction.V1.z;
828 Строка реализации — SharedSHBasisFunctions[ThreadIndex][7] = BasisFunction.V1.w;
829 Строка реализации — SharedSHBasisFunctions[ThreadIndex][8] = BasisFunction.V2;
830 Строка реализации — SharedLightingRadiance[ThreadIndex][0] = Radiance.x;
831 Строка реализации — SharedLightingRadiance[ThreadIndex][1] = Radiance.y;
832 Строка реализации — SharedLightingRadiance[ThreadIndex][2] = Radiance.z;
833 Строка реализации — SharedLightingRadiance[ThreadIndex][3] = 1.0f;
835 Директива препроцессора — #if SCREEN_PROBE_EXTRA_AO
836 Строка реализации — SharedAO[ProbeTexelCoord.y][ProbeTexelCoord.x] = AO;
837 Директива препроцессора — #endif
838 Директива препроцессора — #endif
841 Директива препроцессора — #if WAVE_OP_WAVE_SIZE == 0
842 Строка реализации — GroupMemoryBarrierWithGroupSync();
844 Строка реализации — uint NumValuesToSum = ScreenProbeGatherOctahedronResolution * ScreenProbeGatherOctahedronResolution;
845 Строка реализации — ThreadIndex = GroupThreadId.y * THREADGROUP_SIZE + GroupThreadId.x;
847 Цикл — for (uint SumIndex = ThreadIndex; SumIndex < NUM_LIGHTING_SH_COEFFICIENTS * 4; SumIndex += THREADGROUP_SIZE * THREADGROUP_SIZE)
849 Строка реализации — uint SHCoefficientIndex = SumIndex % NUM_LIGHTING_SH_COEFFICIENTS;
850 Строка реализации — uint RadianceCoefficientIndex = SumIndex % 4;
851 Строка реализации — float Sum = 0;
853 Цикл — for (uint SumThreadIndex = 0; SumThreadIndex < NumValuesToSum; SumThreadIndex++)
855 Строка реализации — float SHCoefficient = (RadianceCoefficientIndex == 3) ? 1.0f : SharedSHBasisFunctions[SumThreadIndex][SHCoefficientIndex];
856 Строка реализации — Sum += SHCoefficient * SharedLightingRadiance[SumThreadIndex][RadianceCoefficientIndex];
859 Строка реализации — SharedSums[RadianceCoefficientIndex * NUM_LIGHTING_SH_COEFFICIENTS + SHCoefficientIndex] = Sum;
862 Строка реализации — GroupMemoryBarrierWithGroupSync();
864 Строка реализации — float NormalizeWeight = 1.0f / SharedSums[3 * NUM_LIGHTING_SH_COEFFICIENTS];
866 Директива препроцессора — #if PROBE_IRRADIANCE_FORMAT == PROBE_IRRADIANCE_FORMAT_SH3
868 Строка реализации — float3 AmbientRGB = float3(SharedSums[0 * NUM_LIGHTING_SH_COEFFICIENTS], SharedSums[1 * NUM_LIGHTING_SH_COEFFICIENTS], SharedSums[2 * NUM_LIGHTING_SH_COEFFICIENTS]) * NormalizeWeight;
870 Условие в исходнике — if (ThreadIndex == 0)
872 Строка реализации — RWScreenProbeRadianceSHAmbient[ScreenProbeAtlasCoord] = QuantizeForFloatRenderTarget(AmbientRGB, int3(ScreenProbeAtlasCoord, View.StateFrameIndexMod8));
875 Условие в исходнике — if (ThreadIndex < 3)
877 Строка реализации — float4 DirectionalSH0 = float4(
878 Строка реализации — SharedSums[ThreadIndex * NUM_LIGHTING_SH_COEFFICIENTS + 1],
879 Строка реализации — SharedSums[ThreadIndex * NUM_LIGHTING_SH_COEFFICIENTS + 2],
880 Строка реализации — SharedSums[ThreadIndex * NUM_LIGHTING_SH_COEFFICIENTS + 3],
881 Строка реализации — SharedSums[ThreadIndex * NUM_LIGHTING_SH_COEFFICIENTS + 4]) * NormalizeWeight;
883 Строка реализации — float4 DirectionalSH1 = float4(
884 Строка реализации — SharedSums[ThreadIndex * NUM_LIGHTING_SH_COEFFICIENTS + 5],
885 Строка реализации — SharedSums[ThreadIndex * NUM_LIGHTING_SH_COEFFICIENTS + 6],
886 Строка реализации — SharedSums[ThreadIndex * NUM_LIGHTING_SH_COEFFICIENTS + 7],
887 Строка реализации — SharedSums[ThreadIndex * NUM_LIGHTING_SH_COEFFICIENTS + 8]) * NormalizeWeight;
889 Директива препроцессора — #if SH_QUANTIZE_DIRECTIONAL_COEFFICIENTS
891 Строка реализации — float4 CoefficientNormalizationScale0 = float4(
892 Строка реализации — 0.282095f / 0.488603f,
893 Строка реализации — 0.282095f / 0.488603f,
894 Строка реализации — 0.282095f / 0.488603f,
895 Строка реализации — 0.282095f / 1.092548f);
897 Строка реализации — float4 CoefficientNormalizationScale1 = float4(
898 Строка реализации — 0.282095f / 1.092548f,
899 Строка реализации — 0.282095f / (4.0f * 0.315392f),
900 Строка реализации — 0.282095f / 1.092548f,
901 Строка реализации — 0.282095f / (2.0f * 0.546274f));
903 Строка реализации — DirectionalSH0 = DirectionalSH0 * CoefficientNormalizationScale0 / max(AmbientRGB[ThreadIndex], .00001f) * .5f + .5f;
904 Строка реализации — DirectionalSH1 = DirectionalSH1 * CoefficientNormalizationScale1 / max(AmbientRGB[ThreadIndex], .00001f) * .5f + .5f;
905 Директива препроцессора — #endif
907 Строка реализации — RWScreenProbeRadianceSHDirectional[uint2(ScreenProbeAtlasCoord.x + (ThreadIndex * 2 + 0) * ScreenProbeAtlasViewSize.x, ScreenProbeAtlasCoord.y)] = DirectionalSH0;
908 Строка реализации — RWScreenProbeRadianceSHDirectional[uint2(ScreenProbeAtlasCoord.x + (ThreadIndex * 2 + 1) * ScreenProbeAtlasViewSize.x, ScreenProbeAtlasCoord.y)] = DirectionalSH1;
911 Директива препроцессора — #endif
913 Директива препроцессора — #if PROBE_IRRADIANCE_FORMAT == PROBE_IRRADIANCE_FORMAT_OCT || SCREEN_PROBE_EXTRA_AO
915 Цикл — for (uint Y = GroupThreadId.y; Y < IRRADIANCE_PROBE_WITH_BORDER_RES; Y += THREADGROUP_SIZE)
917 Цикл — for (uint X = GroupThreadId.x; X < IRRADIANCE_PROBE_WITH_BORDER_RES; X += THREADGROUP_SIZE)
919 Строка реализации — uint2 IrradianceProbeTexelCoord = uint2(X, Y);
920 Строка реализации — uint2 WrappedProbeTexelCoord = OctahedralMapWrapBorder(IrradianceProbeTexelCoord, IRRADIANCE_PROBE_WITH_BORDER_RES, 1);
921 Строка реализации — float2 ProbeUV = (WrappedProbeTexelCoord + 0.5f) / IRRADIANCE_PROBE_RES;
922 Строка реализации — float3 ProbeTexelDirection = EquiAreaSphericalMapping(ProbeUV);
924 Директива препроцессора — #if PROBE_IRRADIANCE_FORMAT == PROBE_IRRADIANCE_FORMAT_OCT
925 Строка реализации — FThreeBandSHVector DiffuseTransferSH = CalcDiffuseTransferSH3(ProbeTexelDirection, 1.0f);
927 Строка реализации — FThreeBandSHVectorRGB RadianceSH3;
928 Строка реализации — RadianceSH3.R.V0 = float4(SharedSums[0 + 0 * NUM_LIGHTING_SH_COEFFICIENTS], SharedSums[1 + 0 * NUM_LIGHTING_SH_COEFFICIENTS], SharedSums[2 + 0 * NUM_LIGHTING_SH_COEFFICIENTS], SharedSums[3 + 0 * NUM_LIGHTING_SH_COEFFICIENTS]) * NormalizeWeight;
929 Строка реализации — RadianceSH3.G.V0 = float4(SharedSums[0 + 1 * NUM_LIGHTING_SH_COEFFICIENTS], SharedSums[1 + 1 * NUM_LIGHTING_SH_COEFFICIENTS], SharedSums[2 + 1 * NUM_LIGHTING_SH_COEFFICIENTS], SharedSums[3 + 1 * NUM_LIGHTING_SH_COEFFICIENTS]) * NormalizeWeight;
930 Строка реализации — RadianceSH3.B.V0 = float4(SharedSums[0 + 2 * NUM_LIGHTING_SH_COEFFICIENTS], SharedSums[1 + 2 * NUM_LIGHTING_SH_COEFFICIENTS], SharedSums[2 + 2 * NUM_LIGHTING_SH_COEFFICIENTS], SharedSums[3 + 2 * NUM_LIGHTING_SH_COEFFICIENTS]) * NormalizeWeight;
932 Строка реализации — RadianceSH3.R.V1 = float4(SharedSums[4 + 0 * NUM_LIGHTING_SH_COEFFICIENTS], SharedSums[5 + 0 * NUM_LIGHTING_SH_COEFFICIENTS], SharedSums[6 + 0 * NUM_LIGHTING_SH_COEFFICIENTS], SharedSums[7 + 0 * NUM_LIGHTING_SH_COEFFICIENTS]) * NormalizeWeight;
933 Строка реализации — RadianceSH3.G.V1 = float4(SharedSums[4 + 1 * NUM_LIGHTING_SH_COEFFICIENTS], SharedSums[5 + 1 * NUM_LIGHTING_SH_COEFFICIENTS], SharedSums[6 + 1 * NUM_LIGHTING_SH_COEFFICIENTS], SharedSums[7 + 1 * NUM_LIGHTING_SH_COEFFICIENTS]) * NormalizeWeight;
934 Строка реализации — RadianceSH3.B.V1 = float4(SharedSums[4 + 2 * NUM_LIGHTING_SH_COEFFICIENTS], SharedSums[5 + 2 * NUM_LIGHTING_SH_COEFFICIENTS], SharedSums[6 + 2 * NUM_LIGHTING_SH_COEFFICIENTS], SharedSums[7 + 2 * NUM_LIGHTING_SH_COEFFICIENTS]) * NormalizeWeight;
936 Строка реализации — RadianceSH3.R.V2 = SharedSums[8 + 0 * NUM_LIGHTING_SH_COEFFICIENTS] * NormalizeWeight;
937 Строка реализации — RadianceSH3.G.V2 = SharedSums[8 + 1 * NUM_LIGHTING_SH_COEFFICIENTS] * NormalizeWeight;
938 Строка реализации — RadianceSH3.B.V2 = SharedSums[8 + 2 * NUM_LIGHTING_SH_COEFFICIENTS] * NormalizeWeight;
940 Строка реализации — float3 Irradiance = 4.0f * PI * DotSH3(RadianceSH3, DiffuseTransferSH);
941 Строка реализации — uint2 TexelAtlasCoord = ScreenProbeAtlasCoord * IRRADIANCE_PROBE_WITH_BORDER_RES + IrradianceProbeTexelCoord;
942 Строка реализации — RWScreenProbeIrradianceWithBorder[TexelAtlasCoord] = QuantizeForFloatRenderTarget(Irradiance, int3(TexelAtlasCoord, View.StateFrameIndexMod8));
943 Директива препроцессора — #endif
945 Директива препроцессора — #if SCREEN_PROBE_EXTRA_AO
946 Строка реализации — float AO = IntegrateExtraAO(ProbeTexelDirection);
947 Строка реализации — WriteExtraAO(ScreenProbeAtlasCoord, IrradianceProbeTexelCoord, AO);
948 Директива препроцессора — #endif
952 Директива препроцессора — #endif
953 Директива препроцессора — #endif
955 Альтернативная ветвь — else
958 Строка реализации — uint ThreadIndex = GroupThreadId.y * THREADGROUP_SIZE + GroupThreadId.x;
960 Директива препроцессора — #if PROBE_IRRADIANCE_FORMAT == PROBE_IRRADIANCE_FORMAT_SH3
962 Условие в исходнике — if (ThreadIndex == 0)
964 Строка реализации — RWScreenProbeRadianceSHAmbient[ScreenProbeAtlasCoord] = 0;
967 Условие в исходнике — if (ThreadIndex < 3)
969 Строка реализации — RWScreenProbeRadianceSHDirectional[uint2(ScreenProbeAtlasCoord.x + (ThreadIndex * 2 + 0) * ScreenProbeAtlasViewSize.x, ScreenProbeAtlasCoord.y)] = 0;
970 Строка реализации — RWScreenProbeRadianceSHDirectional[uint2(ScreenProbeAtlasCoord.x + (ThreadIndex * 2 + 1) * ScreenProbeAtlasViewSize.x, ScreenProbeAtlasCoord.y)] = 0;
973 Директива препроцессора — #elif PROBE_IRRADIANCE_FORMAT == PROBE_IRRADIANCE_FORMAT_OCT
975 Цикл — for (uint Y = GroupThreadId.y; Y < IRRADIANCE_PROBE_WITH_BORDER_RES; Y += THREADGROUP_SIZE)
977 Цикл — for (uint X = GroupThreadId.x; X < IRRADIANCE_PROBE_WITH_BORDER_RES; X += THREADGROUP_SIZE)
979 Строка реализации — uint2 IrradianceProbeTexelCoord = uint2(X, Y);
980 Строка реализации — RWScreenProbeIrradianceWithBorder[ScreenProbeAtlasCoord * IRRADIANCE_PROBE_WITH_BORDER_RES + IrradianceProbeTexelCoord] = float3(0.0f, 0.0f, 0.0f);
984 Директива препроцессора — #endif
986 Директива препроцессора — #if SCREEN_PROBE_EXTRA_AO
987 Цикл — for (uint Y = GroupThreadId.y; Y < IRRADIANCE_PROBE_WITH_BORDER_RES; Y += THREADGROUP_SIZE)
989 Цикл — for (uint X = GroupThreadId.x; X < IRRADIANCE_PROBE_WITH_BORDER_RES; X += THREADGROUP_SIZE)
991 Строка реализации — uint2 IrradianceProbeTexelCoord = uint2(X, Y);
992 Строка реализации — WriteExtraAO(ScreenProbeAtlasCoord, IrradianceProbeTexelCoord, 0.0);
995 Директива препроцессора — #endif
```

<a id="sym-923683"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenScreenProbeFiltering.usf, строка 1029 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923684"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenScreenProbeFiltering.usf, строка 1063 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923685"></a>

## GetScreenProbeMaterial

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 64 · function

```
FScreenProbeMaterial GetScreenProbeMaterial(uint2 PixelPos)
```

AST · строки 64–74

```
66 Объявляет — const FLumenMaterialData Material = ReadMaterialData(PixelPos);
67 Объявляет — FScreenProbeMaterial Out;
68 Записывает в Out.WorldNormal значение Material.WorldNormal
69 Записывает в Out.SceneDepth значение Material.SceneDepth
70 Записывает в Out.bIsValid значение IsValid(Material)
71 Записывает в Out.bHasBackfaceDiffuse значение HasBackfaceDiffuse(Material)
72 Записывает в Out.bHair значение IsHair(Material)
73 Возвращает Out
```

<a id="sym-923686"></a>

## GetMaterialWorldNormal

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 76 · function

```
float3 GetMaterialWorldNormal(uint2 PixelPos)
```

AST · строки 76–79

```
78 Возвращает ReadMaterialData(PixelPos).WorldNormal
```

<a id="sym-923687"></a>

## WriteDownsampledProbeMaterial

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 83 · function

```
void WriteDownsampledProbeMaterial(float2 ScreenUV,uint2 ScreenProbeAtlasCoord,FScreenProbeMaterial ProbeMaterial)
```

AST · строки 83–112

```
85 Объявляет — float EncodedDepth = ProbeMaterial.SceneDepth;
87 Если (!ProbeMaterial.bIsValid)
90   Обновляет EncodedDepth операцией *= с -1.0f
93 Записывает в RWScreenProbeSceneDepth[ScreenProbeAtlasCoord] значение asuint(EncodedDepth)
95 Записывает в RWScreenProbeWorldNormal[ScreenProbeAtlasCoord] значение UnitVectorToOctahedron(ProbeMaterial.WorldNormal) * 0.5 + 0.5
97 Объявляет — float3 ProbeWorldVelocity;
98 Объявляет — float3 ProbeTranslatedWorldPosition;
100 Объявляет — float2 ProbeScreenPosition = (ScreenUV - View.ScreenPositionScaleBias.wz) / View.ScreenPositionScaleBias.xy;
102 Объявляет — float ProbeDeviceZ = ConvertToDeviceZ(ProbeMaterial.SceneDepth);
103 Объявляет — float3 ProbeHistoryScreenPosition = GetHistoryScreenPositionIncludingTAAJitter(ProbeScreenPosition, ScreenUV, ProbeDeviceZ);
105 Записывает в ProbeTranslatedWorldPosition значение mul(float4(GetScreenPositionForProjectionType(ProbeScreenPosition, ProbeMaterial.SceneDepth), ProbeMaterial.SceneDepth, 1), View.ScreenToTranslatedWorld).xyz
106 Записывает в ProbeWorldVelocity значение ProbeTranslatedWorldPosition - GetPrevTranslatedWorldPosition(ProbeHistoryScreenPosition)
109 Записывает в RWScreenProbeWorldSpeed[ScreenProbeAtlasCoord] значение EncodeScreenProbeSpeed(length(ProbeWorldVelocity), ProbeMaterial.bHasBackfaceDiffuse, ProbeMaterial.bHair)
111 Записывает в RWScreenProbeTranslatedWorldPosition[ScreenProbeAtlasCoord] значение float4(ProbeTranslatedWorldPosition, 0.0f)
```

<a id="sym-923688"></a>

## WriteDownsampledProbeMaterial

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 129 · prototype

```
WriteDownsampledProbeMaterial(ScreenUV,ScreenProbeAtlasCoord,GetScreenProbeMaterial (ScreenProbeScreenPosition))
```

Вхождение вызова · строки 129–129

```
129 В теле другой функции вызывается WriteDownsampledProbeMaterial(ScreenUV, ScreenProbeAtlasCoord, GetScreenProbeMaterial(ScreenProbeScreenPosition)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923689"></a>

## GetScreenProbeDepthFromUAV

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 135 · function

```
float GetScreenProbeDepthFromUAV(uint2 ScreenProbeAtlasCoord)
```

Возвращает результат asfloat с аргументами RWScreenProbeSceneDepth[ScreenProbeAtlasCoord]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает asfloat(RWScreenProbeSceneDepth[ScreenProbeAtlasCoord])
```

<a id="sym-923690"></a>

## CalculateUniformUpsampleInterpolationWeights

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 147 · function

```
void CalculateUniformUpsampleInterpolationWeights(float2 ScreenCoord,float2 NoiseOffset,float3 WorldPosition,float SceneDepth,float3 WorldNormal,uniform bool bIsUpsamplePass,bool bFoliage,out uint2 ScreenTileCoord00,inout FScreenProbeSample ScreenProbeSample)
```

AST · строки 147–210

```
158 Объявляет — uint2 ScreenProbeFullResScreenCoord = clamp(ScreenCoord.xy - View.ViewRectMin.xy - GetScreenTileJitter(SCREEN_TEMPORAL_INDEX) + NoiseOffset, 0.0f, View.ViewSizeAndInvSize.xy - 1.0f);
159 Записывает в ScreenTileCoord00 значение min(ScreenProbeFullResScreenCoord / ScreenProbeDownsampleFactor, (uint2)ScreenProbeViewSize - 2)
161 Объявляет — uint BilinearExpand = 1;
162 Объявляет — float2 BilinearWeights = (ScreenProbeFullResScreenCoord - ScreenTileCoord00 * ScreenProbeDownsampleFactor + BilinearExpand) / (float)(ScreenProbeDownsampleFactor + 2 * BilinearExpand);
164 Объявляет — float4 CornerDepths;
165 Записывает в CornerDepths.x значение bIsUpsamplePass ? GetScreenProbeDepth(ScreenTileCoord00) : GetScreenProbeDepthFromUAV(ScreenTileCoord00)
166 Записывает в CornerDepths.y значение bIsUpsamplePass ? GetScreenProbeDepth(ScreenTileCoord00 + int2(1, 0)) : GetScreenProbeDepthFromUAV(ScreenTileCoord00 + int2(1, 0))
167 Записывает в CornerDepths.z значение bIsUpsamplePass ? GetScreenProbeDepth(ScreenTileCoord00 + int2(0, 1)) : GetScreenProbeDepthFromUAV(ScreenTileCoord00 + int2(0, 1))
168 Записывает в CornerDepths.w значение bIsUpsamplePass ? GetScreenProbeDepth(ScreenTileCoord00 + int2(1, 1)) : GetScreenProbeDepthFromUAV(ScreenTileCoord00 + int2(1, 1))
170 Объявляет — float4 InterpolationWeights = float4( (1 - BilinearWeights.y) * (1 - BilinearWeights.x), (1 - BilinearWeights.y) * BilinearWeights.x, BilinearWeights.y * (1 - BilinearWeights.x), BilinearWeights.y * BilinearWeights.x);
176 Объявляет — float4 DepthWeights = 0.0;
177 Объявляет — float4 FallbackDepthWeights = 0.0;
179 Операция — #define PLANE_WEIGHTING 1
180 Ветка препроцессора — #if PLANE_WEIGHTING
182   Объявляет — float4 ScenePlane = float4(WorldNormal, dot(WorldPosition, WorldNormal));
184   Объявляет — float3 Position00 = GetWorldPositionFromScreenUV(GetScreenUVFromScreenTileCoord(ScreenTileCoord00), CornerDepths.x);
185   Объявляет — float3 Position10 = GetWorldPositionFromScreenUV(GetScreenUVFromScreenTileCoord(ScreenTileCoord00 + uint2(1, 0)), CornerDepths.y);
186   Объявляет — float3 Position01 = GetWorldPositionFromScreenUV(GetScreenUVFromScreenTileCoord(ScreenTileCoord00 + uint2(0, 1)), CornerDepths.z);
187   Объявляет — float3 Position11 = GetWorldPositionFromScreenUV(GetScreenUVFromScreenTileCoord(ScreenTileCoord00 + uint2(1, 1)), CornerDepths.w);
189   Объявляет — float4 PlaneDistances;
190   Записывает в PlaneDistances.x значение abs(dot(float4(Position00, -1), ScenePlane))
191   Записывает в PlaneDistances.y значение abs(dot(float4(Position10, -1), ScenePlane))
192   Записывает в PlaneDistances.z значение abs(dot(float4(Position01, -1), ScenePlane))
193   Записывает в PlaneDistances.w значение abs(dot(float4(Position11, -1), ScenePlane))
195   Объявляет — float4 RelativeDepthDifference = Pow2(PlaneDistances / SceneDepth);
197   Записывает в DepthWeights значение select(CornerDepths > 0, exp2((bFoliage ? ScreenProbeInterpolationDepthWeightFoliage : ScreenProbeInterpolationDepthWeight) * RelativeDepthDifference), 0.0)
198   Записывает в FallbackDepthWeights значение select(CornerDepths > 0, exp2(ScreenProbeInterpolationDepthWeightFallback * RelativeDepthDifference), 0.0)
200   Ветка препроцессора — #else
202     Объявляет — float4 DepthDifference = abs(CornerDepths - SceneDepth.xxxx);
203     Объявляет — float4 RelativeDepthDifference = DepthDifference / SceneDepth;
204     Записывает в DepthWeights значение CornerDepths > 0 ? exp2(-100.0f * (RelativeDepthDifference * RelativeDepthDifference)) : 0
208 Записывает в ScreenProbeSample.Weights значение InterpolationWeights * DepthWeights
209 Записывает в ScreenProbeSample.FallbackWeights значение InterpolationWeights * FallbackDepthWeights
```

<a id="sym-923691"></a>

## GetAdaptiveProbeInterpolationWeight

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 216 · function

```
float2 GetAdaptiveProbeInterpolationWeight(float2 ScreenCoord,float4 ScenePlane,float SceneDepth,bool bFoliage,uint2 AdaptiveProbeScreenPosition,float AdaptiveProbeDepth)
```

AST · строки 216–242

```
218 Объявляет — float NewDepthWeight = 0.0;
219 Объявляет — float NewFallbackDepthWeight = 0.0;
221 Объявляет — bool bPlaneWeighting = true;
222 Если (bPlaneWeighting)
224   Объявляет — float3 ProbePosition = GetWorldPositionFromScreenUV(GetScreenUVFromScreenProbePosition(AdaptiveProbeScreenPosition), AdaptiveProbeDepth);
225   Объявляет — float PlaneDistance = abs(dot(float4(ProbePosition, -1), ScenePlane));
226   Объявляет — float RelativeDepthDifference = Pow2(PlaneDistance / SceneDepth);
228   Записывает в NewDepthWeight значение exp2((bFoliage ? ScreenProbeInterpolationDepthWeightFoliage : ScreenProbeInterpolationDepthWeight) * RelativeDepthDifference)
229   Записывает в NewFallbackDepthWeight значение exp2(ScreenProbeInterpolationDepthWeightFallback * RelativeDepthDifference)
231 Иначе
233   Объявляет — float DepthDifference = abs(AdaptiveProbeDepth - SceneDepth);
234   Объявляет — float RelativeDepthDifference = DepthDifference / SceneDepth;
235   Записывает в NewDepthWeight значение AdaptiveProbeDepth > 0 ? exp2(-100.0f * (RelativeDepthDifference * RelativeDepthDifference)) : 0
238 Объявляет — float2 DistanceToScreenProbe = abs(AdaptiveProbeScreenPosition - ScreenCoord);
239 Объявляет — float NewCornerWeight = 1.0f - saturate(min(DistanceToScreenProbe.x, DistanceToScreenProbe.y) / (float)ScreenProbeDownsampleFactor);
241 Возвращает float2(NewDepthWeight * NewCornerWeight, NewFallbackDepthWeight * NewCornerWeight)
```

<a id="sym-923692"></a>

## CalculateUpsampleInterpolationWeights

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 244 · function

```
void CalculateUpsampleInterpolationWeights(float2 ScreenCoord,float2 NoiseOffset,float3 WorldPosition,float SceneDepth,float3 WorldNormal,bool bIsUpsamplePass,bool bUseAdaptiveProbes,bool bFoliage,inout FScreenProbeSample ScreenProbeSample)
```

AST с фрагментами · строки 244–303

```
255 Объявляет — uint2 ScreenTileCoord00;
256 Вызывает CalculateUniformUpsampleInterpolationWeights(ScreenCoord, NoiseOffset, WorldPosition, SceneDepth, WorldNormal, bIsUpsamplePass, bFoliage, ScreenTileCoord00, ScreenProbeSample)
258 Записывает в ScreenProbeSample.AtlasCoord[0] значение ScreenTileCoord00
259 Записывает в ScreenProbeSample.AtlasCoord[1] значение ScreenTileCoord00 + uint2(1, 0)
260 Записывает в ScreenProbeSample.AtlasCoord[2] значение ScreenTileCoord00 + uint2(0, 1)
261 Записывает в ScreenProbeSample.AtlasCoord[3] значение ScreenTileCoord00 + uint2(1, 1)
263 Если (bUseAdaptiveProbes)
265   Объявляет — float4 ScenePlane = float4(WorldNormal, dot(WorldPosition, WorldNormal));
267   Объявляет — UNROLL for (uint CornerIndex = 0;
268   Операция — CornerIndex < 4
268   Фрагмент с неоднозначным синтаксисом — CornerIndex++)
270   Если (ScreenProbeSample.Weights[CornerIndex] < MIN_PROBE_INTERPOLATION_WEIGHT)
272     Объявляет — uint2 ScreenTileCoord = ScreenTileCoord00 + uint2(CornerIndex % 2, CornerIndex / 2);
273     Объявляет — uint NumAdaptiveProbes = bIsUpsamplePass ? ScreenTileAdaptiveProbeHeader[ScreenTileCoord] : RWScreenTileAdaptiveProbeHeader[ScreenTileCoord];
275     Цикл — for (uint AdaptiveProbeListIndex = 0; AdaptiveProbeListIndex < NumAdaptiveProbes; AdaptiveProbeListIndex++)
277       Объявляет — uint2 AdaptiveProbeCoord = GetAdaptiveProbeCoord(ScreenTileCoord, AdaptiveProbeListIndex);
278       Объявляет — uint AdaptiveProbeIndex = bIsUpsamplePass ? ScreenTileAdaptiveProbeIndices[AdaptiveProbeCoord] : RWScreenTileAdaptiveProbeIndices[AdaptiveProbeCoord];
279       Объявляет — uint ScreenProbeIndex = AdaptiveProbeIndex + NumUniformScreenProbes;
281       Объявляет — uint2 ScreenProbeScreenPosition = bIsUpsamplePass ? GetScreenProbeScreenPosition(ScreenProbeIndex) : DecodeScreenProbeData(RWAdaptiveScreenProbeData[AdaptiveProbeIndex]);
282       Объявляет — uint2 ScreenProbeAtlasCoord = uint2(ScreenProbeIndex % ScreenProbeAtlasViewSize.x, ScreenProbeIndex / ScreenProbeAtlasViewSize.x);
283       Объявляет — float ProbeDepth = bIsUpsamplePass ? GetScreenProbeDepth(ScreenProbeAtlasCoord) : GetScreenProbeDepthFromUAV(ScreenProbeAtlasCoord);
285       Объявляет — const float2 NewInterpolationWeight = GetAdaptiveProbeInterpolationWeight( ScreenCoord, ScenePlane, SceneDepth, bFoliage, ScreenProbeScreenPosition, ProbeDepth);
293       Если (NewInterpolationWeight.x > ScreenProbeSample.Weights[CornerIndex])
295         Записывает в ScreenProbeSample.Weights[CornerIndex] значение NewInterpolationWeight.x
296         Записывает в ScreenProbeSample.FallbackWeights[CornerIndex] значение NewInterpolationWeight.y
297         Записывает в ScreenProbeSample.AtlasCoord[CornerIndex] значение ScreenProbeAtlasCoord
```

<a id="sym-923693"></a>

## WriteArgs2D

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 307 · function

```
void WriteArgs2D(uint Index,uint GroupSize,uint2 ThreadCount)
```

AST · строки 307–313

```
309 Вызывает WriteDispatchIndirectArgs(RWScreenProbeIndirectArgs, Index, (ThreadCount.x + GroupSize - 1) / GroupSize, (ThreadCount.y + GroupSize - 1) / GroupSize, 1)
```

<a id="sym-923694"></a>

## MarkPositionUsedInIndirectionTexture

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 362 · prototype

```
MarkPositionUsedInIndirectionTexture(TranslatedWorldPosition,ClipmapIndex)
```

Комментарий исходника

```
@todo - cull by screen size
@todo - cull probes too small for voxel tracing and too large for max trace distance
```

<a id="sym-923695"></a>

## MarkPositionUsedInIndirectionTexture

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 437 · prototype

```
MarkPositionUsedInIndirectionTexture(P0,ClipmapIndex)
```

Вхождение вызова · строки 437–437

```
437 В теле другой функции вызывается MarkPositionUsedInIndirectionTexture(P0, ClipmapIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923696"></a>

## MarkPositionUsedInIndirectionTexture

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 438 · prototype

```
MarkPositionUsedInIndirectionTexture(P1,ClipmapIndex)
```

Вхождение вызова · строки 438–438

```
438 В теле другой функции вызывается MarkPositionUsedInIndirectionTexture(P1, ClipmapIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923697"></a>

## MarkPositionUsedInIndirectionTexture

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 439 · prototype

```
MarkPositionUsedInIndirectionTexture(P2,ClipmapIndex)
```

Вхождение вызова · строки 439–439

```
439 В теле другой функции вызывается MarkPositionUsedInIndirectionTexture(P2, ClipmapIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923698"></a>

## MarkPositionUsedInIndirectionTexture

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 440 · prototype

```
MarkPositionUsedInIndirectionTexture(P3,ClipmapIndex)
```

Вхождение вызова · строки 440–440

```
440 В теле другой функции вызывается MarkPositionUsedInIndirectionTexture(P3, ClipmapIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923699"></a>

## MarkPositionUsedInIndirectionTexture

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 441 · prototype

```
MarkPositionUsedInIndirectionTexture(P4,ClipmapIndex)
```

Вхождение вызова · строки 441–441

```
441 В теле другой функции вызывается MarkPositionUsedInIndirectionTexture(P4, ClipmapIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923700"></a>

## MarkPositionUsedInIndirectionTexture

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 442 · prototype

```
MarkPositionUsedInIndirectionTexture(P5,ClipmapIndex)
```

Вхождение вызова · строки 442–442

```
442 В теле другой функции вызывается MarkPositionUsedInIndirectionTexture(P5, ClipmapIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923701"></a>

## MarkPositionUsedInIndirectionTexture

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 443 · prototype

```
MarkPositionUsedInIndirectionTexture(P6,ClipmapIndex)
```

Вхождение вызова · строки 443–443

```
443 В теле другой функции вызывается MarkPositionUsedInIndirectionTexture(P6, ClipmapIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923702"></a>

## MarkPositionUsedInIndirectionTexture

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 444 · prototype

```
MarkPositionUsedInIndirectionTexture(P7,ClipmapIndex)
```

Вхождение вызова · строки 444–444

```
444 В теле другой функции вызывается MarkPositionUsedInIndirectionTexture(P7, ClipmapIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923703"></a>

## MarkPositionUsedInIndirectionTexture

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 450 · prototype

```
MarkPositionUsedInIndirectionTexture(P0,ClipmapIndex0)
```

Комментарий исходника

```
If AABB is crossing clipmap boundary
```

<a id="sym-923704"></a>

## MarkPositionUsedInIndirectionTexture

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 451 · prototype

```
MarkPositionUsedInIndirectionTexture(P1,ClipmapIndex1)
```

Вхождение вызова · строки 451–451

```
451 В теле другой функции вызывается MarkPositionUsedInIndirectionTexture(P1, ClipmapIndex1). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923705"></a>

## MarkPositionUsedInIndirectionTexture

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 452 · prototype

```
MarkPositionUsedInIndirectionTexture(P2,ClipmapIndex2)
```

Вхождение вызова · строки 452–452

```
452 В теле другой функции вызывается MarkPositionUsedInIndirectionTexture(P2, ClipmapIndex2). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923706"></a>

## MarkPositionUsedInIndirectionTexture

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 453 · prototype

```
MarkPositionUsedInIndirectionTexture(P3,ClipmapIndex3)
```

Вхождение вызова · строки 453–453

```
453 В теле другой функции вызывается MarkPositionUsedInIndirectionTexture(P3, ClipmapIndex3). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923707"></a>

## MarkPositionUsedInIndirectionTexture

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 454 · prototype

```
MarkPositionUsedInIndirectionTexture(P4,ClipmapIndex4)
```

Вхождение вызова · строки 454–454

```
454 В теле другой функции вызывается MarkPositionUsedInIndirectionTexture(P4, ClipmapIndex4). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923708"></a>

## MarkPositionUsedInIndirectionTexture

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 455 · prototype

```
MarkPositionUsedInIndirectionTexture(P5,ClipmapIndex5)
```

Вхождение вызова · строки 455–455

```
455 В теле другой функции вызывается MarkPositionUsedInIndirectionTexture(P5, ClipmapIndex5). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923709"></a>

## MarkPositionUsedInIndirectionTexture

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 456 · prototype

```
MarkPositionUsedInIndirectionTexture(P6,ClipmapIndex6)
```

Вхождение вызова · строки 456–456

```
456 В теле другой функции вызывается MarkPositionUsedInIndirectionTexture(P6, ClipmapIndex6). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923710"></a>

## MarkPositionUsedInIndirectionTexture

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 457 · prototype

```
MarkPositionUsedInIndirectionTexture(P7,ClipmapIndex7)
```

Вхождение вызова · строки 457–457

```
457 В теле другой функции вызывается MarkPositionUsedInIndirectionTexture(P7, ClipmapIndex7). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923711"></a>

## PackScreenProbeIntegrateTileData

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 510 · function

```
uint PackScreenProbeIntegrateTileData(FScreenProbeIntegrateTileData In)
```

AST с фрагментами · строки 510–517

```
512 Возвращает #if SUBSTRATE_ENABLED && SUBSTRATE_GBUFFER_FORMAT==1 && SUBSTRATE_MATERIAL_CLOSURE_COUNT > 1 ((In.ClosureIndex & 0x7) << 24) | #endif PackTileCoord12bits(In.Coord)
```

<a id="sym-923712"></a>

## UnpackScreenProbeIntegrateTileData

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 519 · function

```
FScreenProbeIntegrateTileData UnpackScreenProbeIntegrateTileData(uint In)
```

AST · строки 519–525

```
521 Объявляет — FScreenProbeIntegrateTileData Out;
522 Записывает в Out.Coord значение UnpackTileCoord12bits(In)
523 Записывает в Out.ClosureIndex значение SUBSTRATE_ENABLED && SUBSTRATE_GBUFFER_FORMAT == 1 && SUBSTRATE_MATERIAL_CLOSURE_COUNT > 1? ((In>>24) & 0x7) : 0
524 Возвращает Out
```

<a id="sym-923713"></a>

## WriteDispatchIndirectArgs

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 549 · prototype

```
WriteDispatchIndirectArgs(RWIntegrateIndirectArgs,LinearThreadIndex,ClearValue)
```

Вхождение вызова · строки 549–549

```
549 В теле другой функции вызывается WriteDispatchIndirectArgs(RWIntegrateIndirectArgs, LinearThreadIndex, ClearValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923714"></a>

## GetTileDataOffset

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 569 · function

```
uint GetTileDataOffset(uint2 InViewportIntegrateTileDimensions,uint InMode,bool bOverflow)
```

AST · строки 569–586

```
574 Объявляет — const uint ViewportTileCount_Closure0 = InViewportIntegrateTileDimensions.x * InViewportIntegrateTileDimensions.y;
575 Объявляет — const uint ViewportTileCount_Closure1N = InViewportIntegrateTileDimensions.x * InViewportIntegrateTileDimensions.y * (MaxClosurePerPixel-1u);
576 Объявляет — uint Out = 0;
577 Если (bOverflow)
579   Записывает в Out значение ViewportTileCount_Closure0 * TILE_CLASSIFICATION_NUM + ViewportTileCount_Closure1N * InMode
581 Иначе
583   Записывает в Out значение ViewportTileCount_Closure0 * InMode
585 Возвращает Out
```

<a id="sym-923715"></a>

## GetLumenTileMode

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 590 · function

```
uint GetLumenTileMode(FScreenProbeIntegrateTileData TileData)
```

AST · строки 590–619

```
592 Объявляет — uint TileBitmask = 0;
593 Цикл — for (uint Y = 0; Y < INTEGRATE_DOWNSAMPLE_FACTOR; ++Y)
595   Цикл — for (uint X = 0; X < INTEGRATE_DOWNSAMPLE_FACTOR; ++X)
597     Объявляет — uint3 TileCoord = uint3(TileData.Coord * INTEGRATE_DOWNSAMPLE_FACTOR + uint2(X, Y) + ViewportTileMin, TileData.ClosureIndex);
598     Если (all(TileCoord.xy < ViewportTileMin + ViewportTileDimensions))
600       Обновляет TileBitmask операцией |= с LumenTileBitmask[TileCoord]
605 Если (TileBitmask & LUMEN_TILE_BITMASK_GI_ALL)
607   Возвращает TILE_CLASSIFICATION_SUPPORT_ALL
609 Иначе
609   Если (TileBitmask & LUMEN_TILE_BITMASK_GI_IMPORTANCE_SAMPLE_BRDF)
611     Возвращает TILE_CLASSIFICATION_SUPPORT_IMPORTANCE_SAMPLE_BRDF
613   Иначе
613     Если (TileBitmask & LUMEN_TILE_BITMASK_GI_SIMPLE_DIFFUSE)
615       Возвращает TILE_CLASSIFICATION_SIMPLE_DIFFUSE
618 Возвращает 0xFF
```

<a id="sym-923716"></a>

## InterlockedAdd

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 668 · prototype

```
InterlockedAdd(RWIntegrateIndirectArgs[TILE_CLASSIFICATION_ARGS_OFFSET+ModeIndex * DISPATCH_INDIRECT_UINT_COUNT],NumTilesInWave,GlobalTileOffset)
```

Вхождение вызова · строки 668–668

```
668 В теле другой функции вызывается InterlockedAdd(RWIntegrateIndirectArgs[TILE_CLASSIFICATION_ARGS_OFFSET + ModeIndex * DISPATCH_INDIRECT_UINT_COUNT], NumTilesInWave, GlobalTileOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923717"></a>

## InterlockedAdd

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 686 · prototype

```
InterlockedAdd(RWClearUnusedIntegrateTileIndirectArgs[0],NumTilesInWave,GlobalTileOffset)
```

Вхождение вызова · строки 686–686

```
686 В теле другой функции вызывается InterlockedAdd(RWClearUnusedIntegrateTileIndirectArgs[0], NumTilesInWave, GlobalTileOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923718"></a>

## GetScreenProbeSH

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 800 · function

```
FThreeBandSHVectorRGB GetScreenProbeSH(uint2 ScreenProbeAtlasCoord,float InterpolationWeight)
```

AST · строки 800–844

```
802 Объявляет — float3 AmbientVector = ScreenProbeRadianceSHAmbient[ScreenProbeAtlasCoord].xyz;
804 Объявляет — float4 SHCoefficients0Red = ScreenProbeRadianceSHDirectional[uint2(ScreenProbeAtlasCoord.x + 0 * ScreenProbeAtlasViewSize.x, ScreenProbeAtlasCoord.y)];
805 Объявляет — float4 SHCoefficients1Red = ScreenProbeRadianceSHDirectional[uint2(ScreenProbeAtlasCoord.x + 1 * ScreenProbeAtlasViewSize.x, ScreenProbeAtlasCoord.y)];
806 Объявляет — float4 SHCoefficients0Green = ScreenProbeRadianceSHDirectional[uint2(ScreenProbeAtlasCoord.x + 2 * ScreenProbeAtlasViewSize.x, ScreenProbeAtlasCoord.y)];
807 Объявляет — float4 SHCoefficients1Green = ScreenProbeRadianceSHDirectional[uint2(ScreenProbeAtlasCoord.x + 3 * ScreenProbeAtlasViewSize.x, ScreenProbeAtlasCoord.y)];
808 Объявляет — float4 SHCoefficients0Blue = ScreenProbeRadianceSHDirectional[uint2(ScreenProbeAtlasCoord.x + 4 * ScreenProbeAtlasViewSize.x, ScreenProbeAtlasCoord.y)];
809 Объявляет — float4 SHCoefficients1Blue = ScreenProbeRadianceSHDirectional[uint2(ScreenProbeAtlasCoord.x + 5 * ScreenProbeAtlasViewSize.x, ScreenProbeAtlasCoord.y)];
811 Ветка препроцессора — #if SH_QUANTIZE_DIRECTIONAL_COEFFICIENTS
812   Объявляет — float4 SHDenormalizationScales0 = float4( 0.488603f / 0.282095f, 0.488603f / 0.282095f, 0.488603f / 0.282095f, 1.092548f / 0.282095f);
818   Объявляет — float4 SHDenormalizationScales1 = float4( 1.092548f / 0.282095f, 4.0f * 0.315392f / 0.282095f, 1.092548f / 0.282095f, 2.0f * 0.546274f / 0.282095f);
824   Записывает в SHCoefficients0Red значение (SHCoefficients0Red * 2 - 1) * AmbientVector.x * SHDenormalizationScales0
825   Записывает в SHCoefficients1Red значение (SHCoefficients1Red * 2 - 1) * AmbientVector.x * SHDenormalizationScales1
826   Записывает в SHCoefficients0Green значение (SHCoefficients0Green * 2 - 1) * AmbientVector.y * SHDenormalizationScales0
827   Записывает в SHCoefficients1Green значение (SHCoefficients1Green * 2 - 1) * AmbientVector.y * SHDenormalizationScales1
828   Записывает в SHCoefficients0Blue значение (SHCoefficients0Blue * 2 - 1) * AmbientVector.z * SHDenormalizationScales0
829   Записывает в SHCoefficients1Blue значение (SHCoefficients1Blue * 2 - 1) * AmbientVector.z * SHDenormalizationScales1
832 Объявляет — FThreeBandSHVectorRGB LightingSH;
833 Записывает в LightingSH.R.V0 значение float4(AmbientVector.x, SHCoefficients0Red.xyz) * InterpolationWeight
834 Записывает в LightingSH.R.V1 значение float4(SHCoefficients0Red.w, SHCoefficients1Red.xyz) * InterpolationWeight
835 Записывает в LightingSH.R.V2 значение SHCoefficients1Red.w * InterpolationWeight
836 Записывает в LightingSH.G.V0 значение float4(AmbientVector.y, SHCoefficients0Green.xyz) * InterpolationWeight
837 Записывает в LightingSH.G.V1 значение float4(SHCoefficients0Green.w, SHCoefficients1Green.xyz) * InterpolationWeight
838 Записывает в LightingSH.G.V2 значение SHCoefficients1Green.w * InterpolationWeight
839 Записывает в LightingSH.B.V0 значение float4(AmbientVector.z, SHCoefficients0Blue.xyz) * InterpolationWeight
840 Записывает в LightingSH.B.V1 значение float4(SHCoefficients0Blue.w, SHCoefficients1Blue.xyz) * InterpolationWeight
841 Записывает в LightingSH.B.V2 значение SHCoefficients1Blue.w * InterpolationWeight
843 Возвращает LightingSH
```

<a id="sym-923719"></a>

## GetScreenProbeIrradiance

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 846 · function

```
float3 GetScreenProbeIrradiance(uint2 ScreenProbeAtlasCoord,float2 IrradianceProbeUV)
```

AST · строки 846–851

```
848 Объявляет — float2 IrradianceProbeUVCoord = IrradianceProbeUV * IRRADIANCE_PROBE_RES + 1.0f;
849 Объявляет — float2 AtlasUV = (ScreenProbeAtlasCoord * IRRADIANCE_PROBE_WITH_BORDER_RES + IrradianceProbeUVCoord) / (ScreenProbeAtlasBufferSize * IRRADIANCE_PROBE_WITH_BORDER_RES);
850 Возвращает ScreenProbeIrradianceWithBorder.SampleLevel(GlobalBilinearClampedSampler, AtlasUV, 0).xyz
```

<a id="sym-923720"></a>

## GetScreenProbeExtraAO

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 855 · function

```
float GetScreenProbeExtraAO(uint2 ScreenProbeAtlasCoord,float2 IrradianceProbeUV)
```

AST · строки 855–860

```
857 Объявляет — float2 IrradianceProbeUVCoord = IrradianceProbeUV * IRRADIANCE_PROBE_RES + 1.0f;
858 Объявляет — float2 AtlasUV = (ScreenProbeAtlasCoord * IRRADIANCE_PROBE_WITH_BORDER_RES + IrradianceProbeUVCoord) / (ScreenProbeAtlasBufferSize * IRRADIANCE_PROBE_WITH_BORDER_RES);
859 Возвращает ScreenProbeExtraAOWithBorder.SampleLevel(GlobalBilinearClampedSampler, AtlasUV, 0)
```

<a id="sym-923721"></a>

## BiasBSDFImportantSample

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 863 · function

```
float4 BiasBSDFImportantSample(float4 E)
```

AST · строки 863–870

```
865 Объявляет — float Bias = 1.0 - 0.1;
867 Записывает в E.y значение (E.y - 0.5) * Bias + 0.5
869 Возвращает E
```

<a id="sym-923722"></a>

## InterpolateFromScreenProbes

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 875 · function

```
float3 InterpolateFromScreenProbes(float3 ConeDirection,float MipLevel,FScreenProbeSample ScreenProbeSample)
```

AST · строки 875–906

```
877 Объявляет — float2 ProbeUV = InverseEquiAreaSphericalMapping(ConeDirection);
879 Операция — #define COMBINED_FACTORS 1
880 Ветка препроцессора — #if COMBINED_FACTORS
881   Объявляет — float2 AtlasUVMul = SampleRadianceAtlasUVMul;
882   Объявляет — float2 AtlasUVAdd = ProbeUV * SampleRadianceProbeUVMul + SampleRadianceProbeUVAdd;
883   Ветка препроцессора — #else
884     Объявляет — float BorderSize = exp2(ScreenProbeGatherMaxMip);
885     Объявляет — float2 ProbeCoord = ProbeUV * ScreenProbeGatherOctahedronResolution;
886     Объявляет — float2 InvBufferSize = 1.0f / (float2)(ScreenProbeGatherOctahedronResolutionWithBorder * ScreenProbeAtlasBufferSize);
887     Объявляет — float2 AtlasUVMul = ScreenProbeGatherOctahedronResolutionWithBorder * InvBufferSize;
888     Объявляет — float2 AtlasUVAdd = (ProbeCoord + BorderSize) * InvBufferSize;
891 Объявляет — float2 UV0 = ScreenProbeSample.AtlasCoord[0] * AtlasUVMul + AtlasUVAdd;
892 Объявляет — float3 InterpolatedRadiance = ScreenProbeRadianceWithBorder.SampleLevel(GlobalBilinearClampedSampler, UV0, MipLevel).xyz * ScreenProbeSample.Weights.x;
894 Ветка препроцессора — #if !STOCHASTIC_PROBE_INTERPOLATION
895   Объявляет — float2 UV1 = ScreenProbeSample.AtlasCoord[1] * AtlasUVMul + AtlasUVAdd;
896   Обновляет InterpolatedRadiance операцией += с ScreenProbeRadianceWithBorder.SampleLevel(GlobalBilinearClampedSampler, UV1, MipLevel).xyz * ScreenProbeSample.Weights.y
898   Объявляет — float2 UV2 = ScreenProbeSample.AtlasCoord[2] * AtlasUVMul + AtlasUVAdd;
899   Обновляет InterpolatedRadiance операцией += с ScreenProbeRadianceWithBorder.SampleLevel(GlobalBilinearClampedSampler, UV2, MipLevel).xyz * ScreenProbeSample.Weights.z
901   Объявляет — float2 UV3 = ScreenProbeSample.AtlasCoord[3] * AtlasUVMul + AtlasUVAdd;
902   Обновляет InterpolatedRadiance операцией += с ScreenProbeRadianceWithBorder.SampleLevel(GlobalBilinearClampedSampler, UV3, MipLevel).xyz * ScreenProbeSample.Weights.w
905 Возвращает InterpolatedRadiance
```

<a id="sym-923723"></a>

## SampleBxDFWrapper

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 910 · function

```
FBxDFSample SampleBxDFWrapper(const uint TermMask,FLumenMaterialData MaterialData,float3 V,float4 E)
```

AST · строки 910–917

```
912 Ветка препроцессора — #if INTEGRATE_TILE_CLASSIFICATION_MODE == TILE_CLASSIFICATION_SIMPLE_DIFFUSE || INTEGRATE_TILE_CLASSIFICATION_MODE == TILE_CLASSIFICATION_SUPPORT_IMPORTANCE_SAMPLE_BRDF
913   Возвращает SampleSimpleBxDF(TermMask, MaterialData, V, E)
914   Ветка препроцессора — #else
915     Возвращает SampleBxDF(TermMask, MaterialData, V, E)
```

<a id="sym-923724"></a>

## InterpolateScreenProbeIrradiance

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 919 · function

```
float3 InterpolateScreenProbeIrradiance(FScreenProbeSample ScreenProbeSample,float3 WorldNormal)
```

AST · строки 919–932

```
921 Объявляет — float2 IrradianceProbeUV = InverseEquiAreaSphericalMapping(WorldNormal);
923 Объявляет — float3 Irradiance = GetScreenProbeIrradiance(ScreenProbeSample.AtlasCoord[0], IrradianceProbeUV) * ScreenProbeSample.Weights.x;
925 Ветка препроцессора — #if !STOCHASTIC_PROBE_INTERPOLATION
926   Обновляет Irradiance операцией += с GetScreenProbeIrradiance(ScreenProbeSample.AtlasCoord[1], IrradianceProbeUV) * ScreenProbeSample.Weights.y
927   Обновляет Irradiance операцией += с GetScreenProbeIrradiance(ScreenProbeSample.AtlasCoord[2], IrradianceProbeUV) * ScreenProbeSample.Weights.z
928   Обновляет Irradiance операцией += с GetScreenProbeIrradiance(ScreenProbeSample.AtlasCoord[3], IrradianceProbeUV) * ScreenProbeSample.Weights.w
931 Возвращает Irradiance
```

<a id="sym-923725"></a>

## InterpolateScreenProbeExtraAO

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 934 · function

```
float InterpolateScreenProbeExtraAO(FScreenProbeSample ScreenProbeSample,float3 WorldNormal)
```

AST · строки 934–947

```
936 Объявляет — float2 IrradianceProbeUV = InverseEquiAreaSphericalMapping(WorldNormal);
938 Объявляет — float AO = GetScreenProbeExtraAO(ScreenProbeSample.AtlasCoord[0], IrradianceProbeUV) * ScreenProbeSample.Weights.x;
940 Ветка препроцессора — #if !STOCHASTIC_PROBE_INTERPOLATION
941   Обновляет AO операцией += с GetScreenProbeExtraAO(ScreenProbeSample.AtlasCoord[1], IrradianceProbeUV) * ScreenProbeSample.Weights.y
942   Обновляет AO операцией += с GetScreenProbeExtraAO(ScreenProbeSample.AtlasCoord[2], IrradianceProbeUV) * ScreenProbeSample.Weights.z
943   Обновляет AO операцией += с GetScreenProbeExtraAO(ScreenProbeSample.AtlasCoord[3], IrradianceProbeUV) * ScreenProbeSample.Weights.w
946 Возвращает AO
```

<a id="sym-923726"></a>

## EvaluateDiffuse

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 958 · function

```
float3 EvaluateDiffuse(FScreenProbeSample ScreenProbeSample,FLumenMaterialData Material,float3 RoughSpecularMainDirection,bool bHasBackfaceDiffuse,float3 UnitBentNormal,float AO,inout float3 BackfaceDiffuseLighting,inout float3 RoughSpecularLighting)
```

AST · строки 958–1030

```
960 Объявляет — float3 DiffuseLighting = 0.0f;
961 Объявляет — const float PreintegratedTwoSidedBxDF = 1.0f / PI;
963 Объявляет — float3 ProbeLightingNormal = Material.WorldNormal;
965 Ветка препроцессора — #if SHORT_RANGE_AO_BENT_NORMAL
967   Записывает в ProbeLightingNormal значение normalize(lerp(UnitBentNormal, Material.WorldNormal, AO))
970 Ветка препроцессора — #if PROBE_IRRADIANCE_FORMAT == PROBE_IRRADIANCE_FORMAT_SH3
972   Объявляет — FThreeBandSHVectorRGB LightingSH = GetScreenProbeSH(ScreenProbeSample.AtlasCoord[0], ScreenProbeSample.Weights.x);
974   Ветка препроцессора — #if !STOCHASTIC_PROBE_INTERPOLATION
975     Записывает в LightingSH значение AddSH3(LightingSH, GetScreenProbeSH(ScreenProbeSample.AtlasCoord[1], ScreenProbeSample.Weights.y))
976     Записывает в LightingSH значение AddSH3(LightingSH, GetScreenProbeSH(ScreenProbeSample.AtlasCoord[2], ScreenProbeSample.Weights.z))
977     Записывает в LightingSH значение AddSH3(LightingSH, GetScreenProbeSH(ScreenProbeSample.AtlasCoord[3], ScreenProbeSample.Weights.w))
980   Операция — #define SH_DIRECTIONAL_OCCLUSION 1
981   Ветка препроцессора — #if SH_DIRECTIONAL_OCCLUSION
982     Объявляет — float3 SHDiffuseLighting = EvaluateSHIrradiance(ProbeLightingNormal, AO, LightingSH);
983     Ветка препроцессора — #else
984       Объявляет — FThreeBandSHVector DiffuseTransferSH = CalcDiffuseTransferSH3(ProbeLightingNormal, 1);
985       Объявляет — float3 SHDiffuseLighting = max(float3(0.0f, 0.0f, 0.0f), DotSH3(LightingSH, DiffuseTransferSH)) * AO;
988   Обновляет DiffuseLighting операцией += с 4 * PI * SHDiffuseLighting
990   Ветка препроцессора — #if ROUGH_SPECULAR_ALONG_REFLECTION_DIRECTION
993     Объявляет — const float3 SHRoughSpecularLighting = EvaluateSHIrradiance(RoughSpecularMainDirection, AO, LightingSH);
994     Обновляет RoughSpecularLighting операцией += с (4 * PI * SHRoughSpecularLighting) / PI
995     Ветка препроцессора — #else
996       Обновляет RoughSpecularLighting операцией += с 0
999   Ветка препроцессора — #if SUPPORT_BACKFACE_DIFFUSE
1000     Если (bHasBackfaceDiffuse)
1002       Объявляет — float3 BackfaceSHDiffuseLighting = EvaluateSHIrradiance(-Material.WorldNormal, 1.0f, LightingSH);
1003       Обновляет BackfaceDiffuseLighting операцией += с 4 * PI * PreintegratedTwoSidedBxDF * BackfaceSHDiffuseLighting
1007   Ветка препроцессора — #else
1009     Обновляет DiffuseLighting операцией += с InterpolateScreenProbeIrradiance(ScreenProbeSample, ProbeLightingNormal) * AO
1011     Обновляет RoughSpecularLighting операцией += с InterpolateScreenProbeIrradiance(ScreenProbeSample, RoughSpecularMainDirection) * AO
1013     Ветка препроцессора — #if SUPPORT_BACKFACE_DIFFUSE
1014       Если (bHasBackfaceDiffuse)
1016         Обновляет BackfaceDiffuseLighting операцией += с PreintegratedTwoSidedBxDF * InterpolateScreenProbeIrradiance(ScreenProbeSample, -Material.WorldNormal)
1024 Если (AO > 0.0f)
1026   Обновляет DiffuseLighting операцией *= с AOMultiBounce(min(Material.DiffuseAlbedo, MaxAOMultibounceAlbedo), AO) / AO
1029 Возвращает DiffuseLighting
```

<a id="sym-923727"></a>

## SimpleSpecularShading

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1032 · function

```
float SimpleSpecularShading(float Roughness,float3 L,float3 V,half3 N)
```

AST · строки 1032–1044

```
1034 Объявляет — const float NoV = saturate(dot(N, V));
1036 Объявляет — float3 H = normalize(V + L);
1037 Объявляет — float NoH = saturate(dot(N, H));
1040 Объявляет — float D = D_GGX(Pow4(Roughness), NoH);
1041 Объявляет — float Vis = Vis_Implicit();
1043 Возвращает D * Vis
```

<a id="sym-923728"></a>

## SimpleSpecularShading2

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1046 · function

```
float3 SimpleSpecularShading2(float Roughness,float3 SpecularColor,float3 L,float3 V,float3 N)
```

AST · строки 1046–1062

```
1048 Объявляет — const float NoV = saturate(dot(N, V));
1049 Объявляет — float NoL = saturate(dot(N, L));
1050 Объявляет — float3 H = normalize(V + L);
1051 Объявляет — float NoH = saturate(dot(N, H));
1052 Объявляет — float VoH = saturate(dot(V, H));
1054 Объявляет — float a2 = Pow4(Roughness);
1057 Объявляет — float D = D_GGX(a2, NoH);
1058 Объявляет — float Vis = Vis_SmithJointApprox(a2, NoV, NoL);
1059 Объявляет — float3 F = F_Schlick(SpecularColor, VoH);
1061 Возвращает (D * Vis) * F
```

<a id="sym-923729"></a>

## TonemapLighting

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1066 · function

```
float3 TonemapLighting(float3 Lighting)
```

AST · строки 1066–1073

```
1068 Ветка препроцессора — #if TONEMAP_DURING_INTEGRATION
1069   Возвращает Lighting / (1.0f + Luminance(Lighting))
1070   Ветка препроцессора — #else
1071     Возвращает Lighting
```

<a id="sym-923730"></a>

## InverseTonemapLighting

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1075 · function

```
float3 InverseTonemapLighting(float3 TonemappedLighting)
```

AST · строки 1075–1082

```
1077 Ветка препроцессора — #if TONEMAP_DURING_INTEGRATION
1078   Возвращает TonemappedLighting / (1.0f - Luminance(TonemappedLighting))
1079   Ветка препроцессора — #else
1080     Возвращает TonemappedLighting
```

<a id="sym-923731"></a>

## GetTileCount

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1598 · function

```
uint GetTileCount(uint InMode,bool bOverflow)
```

AST · строки 1598–1602

```
1600 Объявляет — const uint Offset = InMode * DISPATCH_INDIRECT_UINT_COUNT + (bOverflow ? TILE_CLASSIFICATION_NUM * DISPATCH_INDIRECT_UINT_COUNT : 0);
1601 Возвращает IntegrateIndirectArgs[Offset]
```

<a id="sym-923732"></a>

## GetValidColor

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1604 · function

```
FFontColor GetValidColor(bool bIsValid)
```

AST · строки 1604–1609

```
1606 Объявляет — FFontColor C = FontLightRed;
1607 Если (bIsValid)
1607   Записывает в C значение FontLightGreen
1608 Возвращает C
```

<a id="sym-923733"></a>

## PrintTile

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1610 · function

```
void PrintTile(inout FShaderPrintContext Context,uint LinearCoord,uint InMode,bool bOverflow,uint TileIndexFilter,float4 TileColor)
```

AST · строки 1610–1624

```
1612 Если (LinearCoord < GetTileCount(InMode, bOverflow))
1614   Объявляет — const uint TileDataOffset = LinearCoord + GetTileDataOffset(ViewportIntegrateTileDimensions, InMode, bOverflow);
1615   Объявляет — const FScreenProbeIntegrateTileData TileData = UnpackScreenProbeIntegrateTileData(IntegrateTileData[TileDataOffset]);
1616   Если (TileData.ClosureIndex == TileIndexFilter)
1619     Объявляет — uint2 RectMin = ((TileData.Coord + 0) * INTEGRATE_TILE_SIZE) / View.ViewResolutionFraction;
1620     Объявляет — uint2 RectMax = ((TileData.Coord + 1) * INTEGRATE_TILE_SIZE) / View.ViewResolutionFraction;
1621     Вызывает AddFilledQuadSS(RectMin, RectMax, TileColor)
```

<a id="sym-923734"></a>

## PrintTileLegend

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1626 · function

```
void PrintTileLegend(inout FShaderPrintContext Context)
```

AST · строки 1626–1631

```
1628 Вызывает Print(Context, TEXT("Simple           "), FontGreen)
1628 Вызывает Newline(Context)
1629 Вызывает Print(Context, TEXT("ImportanceSample "), FontOrange)
1629 Вызывает Newline(Context)
1630 Вызывает Print(Context, TEXT("All              "), FontCyan)
1630 Вызывает Newline(Context)
```

<a id="sym-923735"></a>

## PrintTiles

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1633 · function

```
void PrintTiles(inout FShaderPrintContext Context,uint LinearCoord,bool bOverflow,int TileIndex)
```

AST · строки 1633–1643

```
1635 Объявляет — const float Alpha = 0.5f;
1636 Объявляет — float4 TileColor_Simple = ColorGreen;
1636 Записывает в TileColor_Simple.a значение Alpha
1637 Объявляет — float4 TileColor_IS = ColorOrange;
1637 Записывает в TileColor_IS.a значение Alpha
1638 Объявляет — float4 TileColor_All = ColorCyan;
1638 Записывает в TileColor_All.a значение Alpha
1640 Вызывает PrintTile(Context, LinearCoord, TILE_CLASSIFICATION_SIMPLE_DIFFUSE, bOverflow, TileIndex, TileColor_Simple)
1641 Вызывает PrintTile(Context, LinearCoord, TILE_CLASSIFICATION_SUPPORT_IMPORTANCE_SAMPLE_BRDF, bOverflow, TileIndex, TileColor_IS)
1642 Вызывает PrintTile(Context, LinearCoord, TILE_CLASSIFICATION_SUPPORT_ALL, bOverflow, TileIndex, TileColor_All)
```

<a id="sym-923736"></a>

## PrintTileStats

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1645 · function

```
void PrintTileStats(inout FShaderPrintContext Context,bool bOverflow)
```

AST · строки 1645–1655

```
1647 Объявляет — const uint Simple = GetTileCount(0, bOverflow);
1648 Объявляет — const uint IS = GetTileCount(1, bOverflow);
1649 Объявляет — const uint All = GetTileCount(2, bOverflow);
1650 Объявляет — const uint Total = Simple + IS + All;
1651 Вызывает Print(Context, TEXT("Simple           : "), FontSilver)
1651 Вызывает Print(Context, Simple, FontSilver)
1651 Вызывает Newline(Context)
1652 Вызывает Print(Context, TEXT("ImportanceSample : "), FontSilver)
1652 Вызывает Print(Context, IS, FontSilver)
1652 Вызывает Newline(Context)
1653 Вызывает Print(Context, TEXT("All              : "), FontSilver)
1653 Вызывает Print(Context, All, FontSilver)
1653 Вызывает Newline(Context)
1654 Вызывает Print(Context, TEXT("Total            : "), FontSilver)
1654 Вызывает Print(Context, Total, GetValidColor(Total > 0))
1654 Вызывает Newline(Context)
```

<a id="sym-923737"></a>

## Newline

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1664 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1664–1664

```
1664 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923738"></a>

## Newline

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1678 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1678–1678

```
1678 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923739"></a>

## Newline

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1679 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1679–1679

```
1679 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923740"></a>

## Newline

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1680 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1680–1680

```
1680 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923741"></a>

## Newline

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1681 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1681–1681

```
1681 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923742"></a>

## Newline

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1685 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1685–1685

```
1685 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923743"></a>

## PrintTileStats

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1686 · prototype

```
PrintTileStats(Context,false)
```

Вхождение вызова · строки 1686–1686

```
1686 В теле другой функции вызывается PrintTileStats(Context, false). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923744"></a>

## Newline

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1687 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1687–1687

```
1687 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923745"></a>

## Newline

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1693 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1693–1693

```
1693 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923746"></a>

## PrintTileStats

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1694 · prototype

```
PrintTileStats(Context,true)
```

Вхождение вызова · строки 1694–1694

```
1694 В теле другой функции вызывается PrintTileStats(Context, true). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923747"></a>

## Newline

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1695 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1695–1695

```
1695 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923748"></a>

## PrintTileLegend

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1699 · prototype

```
PrintTileLegend(Context)
```

Вхождение вызова · строки 1699–1699

```
1699 В теле другой функции вызывается PrintTileLegend(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923749"></a>

## Newline

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1700 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1700–1700

```
1700 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923750"></a>

## Print

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1708 · prototype

```
Print(Context,LayerIndex,FontEmerald)
```

Вхождение вызова · строки 1708–1708

```
1708 В теле другой функции вызывается Print(Context, LayerIndex, FontEmerald). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923751"></a>

## Newline

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1708 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1708–1708

```
1708 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923752"></a>

## GetAdaptiveSampleCoord

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1722 · function

```
uint2 GetAdaptiveSampleCoord(uint2 UniformScreenProbeCoord,uint SampleIndex)
```

AST · строки 1722–1728

```
1724 Объявляет — uint2 UniformSampleScreenCoord = UniformScreenProbeCoord * ScreenProbeDownsampleFactor + GetScreenTileJitter(SCREEN_TEMPORAL_INDEX) + View.ViewRectMinAndSize.xy;
1725 Объявляет — uint2 SampleSeed = Rand3DPCG16(int3(UniformScreenProbeCoord, SCREEN_TEMPORAL_INDEX)).xy;
1726 Объявляет — uint2 AdaptiveSampleScreenCoord = UniformSampleScreenCoord + clamp(Hammersley16(SampleIndex, NUM_SAMPLES_PER_UNIFORM_PROBE, SampleSeed) * ScreenProbeDownsampleFactor, 0, ScreenProbeDownsampleFactor - 1);
1727 Возвращает AdaptiveSampleScreenCoord
```

<a id="sym-923753"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1754 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923754"></a>

## InterlockedOr

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1797 · prototype

```
InterlockedOr(SharedProbePlacementMask[LocalUniformProbeOffset.x][LocalUniformProbeOffset.y],SampleMask)
```

Вхождение вызова · строки 1797–1797

```
1797 В теле другой функции вызывается InterlockedOr(SharedProbePlacementMask[LocalUniformProbeOffset.x][LocalUniformProbeOffset.y], SampleMask). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923755"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1800 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923756"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1835 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923757"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1919 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923758"></a>

## InterlockedAdd

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1923 · prototype

```
InterlockedAdd(RWNumAdaptiveScreenProbes[0],SharedNumProbesToAllocate,SharedAdaptiveProbeBaseIndex)
```

Вхождение вызова · строки 1923–1923

```
1923 В теле другой функции вызывается InterlockedAdd(RWNumAdaptiveScreenProbes[0], SharedNumProbesToAllocate, SharedAdaptiveProbeBaseIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923759"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1926 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923760"></a>

## WriteDownsampledProbeMaterial

Shaders/Private/Lumen/LumenScreenProbeGather.usf, строка 1943 · prototype

```
WriteDownsampledProbeMaterial(ScreenUV,ScreenProbeAtlasCoord,ScreenProbeMaterial)
```

Вхождение вызова · строки 1943–1943

```
1943 В теле другой функции вызывается WriteDownsampledProbeMaterial(ScreenUV, ScreenProbeAtlasCoord, ScreenProbeMaterial). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923761"></a>

## GetGroupSharedSH

Shaders/Private/Lumen/LumenScreenProbeGatherScreenData.usf, строка 33 · function

```
FThreeBandSHVector GetGroupSharedSH(uint ThreadIndex)
```

AST · строки 33–46

```
35 Объявляет — FThreeBandSHVector BRDF;
36 Записывает в BRDF.V0.x значение SharedSphericalHarmonic[ThreadIndex][0]
37 Записывает в BRDF.V0.y значение SharedSphericalHarmonic[ThreadIndex][1]
38 Записывает в BRDF.V0.z значение SharedSphericalHarmonic[ThreadIndex][2]
39 Записывает в BRDF.V0.w значение SharedSphericalHarmonic[ThreadIndex][3]
40 Записывает в BRDF.V1.x значение SharedSphericalHarmonic[ThreadIndex][4]
41 Записывает в BRDF.V1.y значение SharedSphericalHarmonic[ThreadIndex][5]
42 Записывает в BRDF.V1.z значение SharedSphericalHarmonic[ThreadIndex][6]
43 Записывает в BRDF.V1.w значение SharedSphericalHarmonic[ThreadIndex][7]
44 Записывает в BRDF.V2.x значение SharedSphericalHarmonic[ThreadIndex][8]
45 Возвращает BRDF
```

<a id="sym-923762"></a>

## GetGroupSharedNumDisocclusionPixels

Shaders/Private/Lumen/LumenScreenProbeGatherScreenData.usf, строка 48 · function

```
float GetGroupSharedNumDisocclusionPixels(uint ThreadIndex)
```

AST · строки 48–55

```
50 Ветка препроцессора — #if SCREEN_PROBE_DISOCCLUSION
51   Возвращает SharedNumDisocclusionPixels[ThreadIndex]
52   Ветка препроцессора — #else
53     Возвращает 0.0
```

<a id="sym-923763"></a>

## WriteGroupSharedSH

Shaders/Private/Lumen/LumenScreenProbeGatherScreenData.usf, строка 57 · function

```
void WriteGroupSharedSH(FThreeBandSHVector SH,uint ThreadIndex)
```

AST · строки 57–68

```
59 Записывает в SharedSphericalHarmonic[ThreadIndex][0] значение SH.V0.x
60 Записывает в SharedSphericalHarmonic[ThreadIndex][1] значение SH.V0.y
61 Записывает в SharedSphericalHarmonic[ThreadIndex][2] значение SH.V0.z
62 Записывает в SharedSphericalHarmonic[ThreadIndex][3] значение SH.V0.w
63 Записывает в SharedSphericalHarmonic[ThreadIndex][4] значение SH.V1.x
64 Записывает в SharedSphericalHarmonic[ThreadIndex][5] значение SH.V1.y
65 Записывает в SharedSphericalHarmonic[ThreadIndex][6] значение SH.V1.z
66 Записывает в SharedSphericalHarmonic[ThreadIndex][7] значение SH.V1.w
67 Записывает в SharedSphericalHarmonic[ThreadIndex][8] значение SH.V2.x
```

<a id="sym-923764"></a>

## WriteGroupSharedNumDisocclusionPixels

Shaders/Private/Lumen/LumenScreenProbeGatherScreenData.usf, строка 70 · function

```
void WriteGroupSharedNumDisocclusionPixels(float NumDisocclusionPixels,uint ThreadIndex)
```

AST · строки 70–75

```
72 Ветка препроцессора — #if SCREEN_PROBE_DISOCCLUSION
73   Записывает в SharedNumDisocclusionPixels[ThreadIndex] значение NumDisocclusionPixels
```

<a id="sym-923765"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenScreenProbeGatherScreenData.usf, строка 88 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923766"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenScreenProbeGatherScreenData.usf, строка 104 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923767"></a>

## WriteGroupSharedSH

Shaders/Private/Lumen/LumenScreenProbeGatherScreenData.usf, строка 148 · prototype

```
WriteGroupSharedSH(BRDF,Index)
```

Вхождение вызова · строки 148–148

```
148 В теле другой функции вызывается WriteGroupSharedSH(BRDF, Index). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923768"></a>

## UnpackFastUpdateModeAmountAndNumFramesAccumulated

Shaders/Private/Lumen/LumenScreenProbeGatherScreenData.usf, строка 165 · prototype

```
UnpackFastUpdateModeAmountAndNumFramesAccumulated(Packed4,HistoryFastUpdateModeAmount4,HistoryNumFramesAccumulated4)
```

Вхождение вызова · строки 165–165

```
165 В теле другой функции вызывается UnpackFastUpdateModeAmountAndNumFramesAccumulated(Packed4, HistoryFastUpdateModeAmount4, HistoryNumFramesAccumulated4). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923769"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenScreenProbeGatherScreenData.usf, строка 180 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923770"></a>

## WriteGroupSharedSH

Shaders/Private/Lumen/LumenScreenProbeGatherScreenData.usf, строка 195 · prototype

```
WriteGroupSharedSH(PDF,ThreadIndex)
```

Вхождение вызова · строки 195–195

```
195 В теле другой функции вызывается WriteGroupSharedSH(PDF, ThreadIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923771"></a>

## WriteGroupSharedNumDisocclusionPixels

Shaders/Private/Lumen/LumenScreenProbeGatherScreenData.usf, строка 196 · prototype

```
WriteGroupSharedNumDisocclusionPixels(NumDisocclusionPixels,ThreadIndex)
```

Вхождение вызова · строки 196–196

```
196 В теле другой функции вызывается WriteGroupSharedNumDisocclusionPixels(NumDisocclusionPixels, ThreadIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923772"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenScreenProbeGatherScreenData.usf, строка 199 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923773"></a>

## InitShortRangeAO

Shaders/Private/Lumen/LumenScreenProbeGatherTemporal.usf, строка 28 · function

```
half4 InitShortRangeAO()
```

Возвращает результат half4 с аргументами 0.0, 0.0, 1.0, 1.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает half4(0.0, 0.0, 1.0, 1.0)
```

<a id="sym-923774"></a>

## PackSharedShortRangeAO

Shaders/Private/Lumen/LumenScreenProbeGatherTemporal.usf, строка 33 · function

```
uint PackSharedShortRangeAO(half4 BentNormalAndAO)
```

AST · строки 33–43

```
35 Объявляет — half3 BentNormal = normalize(BentNormalAndAO.xyz) * BentNormalAndAO.w;
36 Записывает в BentNormal значение saturate(BentNormal * 0.5 + 0.5)
38 Объявляет — uint Packed = 0;
39 Обновляет Packed операцией |= с uint(BentNormal.x * 2047.0 + 0.5) << 21
40 Обновляет Packed операцией |= с uint(BentNormal.y * 2047.0 + 0.5) << 10
41 Обновляет Packed операцией |= с uint(BentNormal.z * 1023.0 + 0.5)
42 Возвращает Packed
```

<a id="sym-923775"></a>

## UnpackSharedShortRangeAO

Shaders/Private/Lumen/LumenScreenProbeGatherTemporal.usf, строка 45 · function

```
half4 UnpackSharedShortRangeAO(uint Packed)
```

AST · строки 45–55

```
47 Объявляет — half3 BentNormal;
48 Записывает в BentNormal.x значение half(Packed >> 21) / 2047.0
49 Записывает в BentNormal.y значение half((Packed >> 10) & 2047) / 2047.0
50 Записывает в BentNormal.z значение half(Packed & 1023) / 1023.0
51 Записывает в BentNormal значение BentNormal * 2.0 - 1.0
53 Объявляет — half Len = sqrt(dot(BentNormal, BentNormal));
54 Возвращает half4(BentNormal / max(Len, half(0.0001)), Len)
```

<a id="sym-923776"></a>

## InitShortRangeAO

Shaders/Private/Lumen/LumenScreenProbeGatherTemporal.usf, строка 63 · function

```
half InitShortRangeAO()
```

AST · строки 63–66

```
65 Возвращает 1.0
```

<a id="sym-923777"></a>

## PackSharedShortRangeAO

Shaders/Private/Lumen/LumenScreenProbeGatherTemporal.usf, строка 68 · function

```
half PackSharedShortRangeAO(half AmbientOcclusion)
```

AST · строки 68–71

```
70 Возвращает AmbientOcclusion
```

<a id="sym-923778"></a>

## UnpackSharedShortRangeAO

Shaders/Private/Lumen/LumenScreenProbeGatherTemporal.usf, строка 73 · function

```
half UnpackSharedShortRangeAO(half AmbientOcclusion)
```

AST · строки 73–76

```
75 Возвращает AmbientOcclusion
```

<a id="sym-923779"></a>

## IsNeighborPixelValid

Shaders/Private/Lumen/LumenScreenProbeGatherTemporal.usf, строка 124 · function

```
bool IsNeighborPixelValid(uint2 InNeighborScreenCoord,uint InClosureIndex,bool bDefaultValue)
```

AST · строки 124–140

```
130 Объявляет — bool bIsValid = bDefaultValue;
131 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1 && SUBSTRATE_MATERIAL_CLOSURE_COUNT > 1
132   Если (InClosureIndex > 0)
134     Объявляет — FSubstrateAddressing SubstrateAddressing = GetSubstratePixelDataByteOffset(InNeighborScreenCoord.xy, uint2(View.BufferSizeAndInvSize.xy), Substrate.MaxBytesPerPixel);
135     Объявляет — const FSubstratePixelHeader SubstratePixelHeader = UnpackSubstrateHeaderIn(Substrate.MaterialTextureArray, SubstrateAddressing, Substrate.TopLayerTexture);
136     Записывает в bIsValid значение InClosureIndex < SubstratePixelHeader.ClosureCount
139 Возвращает bIsValid
```

<a id="sym-923780"></a>

## GetFilteredNeighborhoodLighting

Shaders/Private/Lumen/LumenScreenProbeGatherTemporal.usf, строка 142 · function

```
float3 GetFilteredNeighborhoodLighting(Texture2DArray LightingTexture,uint2 ScreenCoord,uint2 MinScreenCoord,uint2 MaxScreenCoord,uint InClosureIndex,out bool bLightingIsValid)
```

AST · строки 142–170

```
150 Объявляет — float3 FilteredLighting = 0;
151 Объявляет — float TotalWeight = 0;
153 Цикл — for (uint NeighborId = 0; NeighborId < 8; NeighborId++)
155   Объявляет — const int2 SampleOffset = kOffsets3x3[NeighborId];
156   Объявляет — const uint3 NeighborScreenCoord = uint3(clamp(int2(ScreenCoord) + SampleOffset, int2(MinScreenCoord), int2(MaxScreenCoord)), InClosureIndex);
158   Объявляет — const float4 Lighting = LightingTexture[NeighborScreenCoord];
160   Объявляет — const bool bSampleLightingIsValid = IsNeighborPixelValid(NeighborScreenCoord.xy, InClosureIndex, Lighting.w > 0.0f /*DefaultValue*/);
161   Если (bSampleLightingIsValid)
163     Обновляет FilteredLighting операцией += с Lighting.xyz
164     Операция — TotalWeight++
168 Записывает в bLightingIsValid значение TotalWeight > 0
169 Возвращает FilteredLighting /= max(TotalWeight, 1.0f)
```

<a id="sym-923781"></a>

## ClampHistory

Shaders/Private/Lumen/LumenScreenProbeGatherTemporal.usf, строка 172 · function

```
float3 ClampHistory(Texture2DArray LightingTexture,uint2 ScreenCoord,uint2 MinScreenCoord,uint2 MaxScreenCoord,float3 NewLighting,float3 HistoryLighting,uint InClosureIndex)
```

AST с фрагментами · строки 172–201

```
181 Объявляет — float3 NeighborMin = NewLighting;
182 Объявляет — float3 NeighborMax = NewLighting;
184 Объявляет — UNROLL for (uint NeighborId = 0;
185 Операция — NeighborId < 8
185 Фрагмент с неоднозначным синтаксисом — NeighborId++)
187 Объявляет — const int2 SampleOffset = kOffsets3x3[NeighborId];
188 Объявляет — const uint3 NeighborScreenCoord = uint3(clamp(int2(ScreenCoord) + SampleOffset, int2(MinScreenCoord), int2(MaxScreenCoord)), InClosureIndex);
190 Объявляет — const bool bSampleLightingIsValid = IsNeighborPixelValid(NeighborScreenCoord.xy, InClosureIndex, true /*DefaultValue*/);
191 Если (bSampleLightingIsValid)
193   Объявляет — const float3 Lighting = LightingTexture[NeighborScreenCoord].xyz;
194   Записывает в NeighborMin значение min(NeighborMin, Lighting.xyz)
195   Записывает в NeighborMax значение max(NeighborMax, Lighting.xyz)
199 Записывает в HistoryLighting значение clamp(HistoryLighting, NeighborMin, NeighborMax)
200 Возвращает HistoryLighting
```

<a id="sym-923782"></a>

## GetGatherUV

Shaders/Private/Lumen/LumenScreenProbeGatherTemporal.usf, строка 211 · function

```
FGatherUV GetGatherUV(Bilinear In,float2 InTexelSize)
```

AST · строки 211–219

```
213 Объявляет — FGatherUV Out;
214 Записывает в Out.UV00 значение (In.Origin + .5f) * InTexelSize
215 Записывает в Out.UV10 значение Out.UV00 + float2(InTexelSize.x, 0)
216 Записывает в Out.UV01 значение Out.UV00 + float2(0, InTexelSize.y)
217 Записывает в Out.UV11 значение Out.UV00 + InTexelSize
218 Возвращает Out
```

<a id="sym-923783"></a>

## GetShortRangeAONeighborhood

Shaders/Private/Lumen/LumenScreenProbeGatherTemporal.usf, строка 234 · function

```
FShortRangeAONeighborhood GetShortRangeAONeighborhood(uint2 SharedCoord,TShortRangeAO CenterShortRangeAO)
```

AST · строки 234–285

```
236 Объявляет — TShortRangeAO AOSum = CenterShortRangeAO;
237 Объявляет — TShortRangeAO AOSqSum = CenterShortRangeAO * CenterShortRangeAO;
238 Объявляет — half WeightSum = 1.0;
240 Объявляет — const int KernelSize = 1;
241 Цикл — for (int NeigborOffsetY = -KernelSize; NeigborOffsetY <= KernelSize; ++NeigborOffsetY)
243   Цикл — for (int NeigborOffsetX = -KernelSize; NeigborOffsetX <= KernelSize; ++NeigborOffsetX)
245     Объявляет — const bool bCenter = NeigborOffsetX == 0 && NeigborOffsetY == 0;
246     Объявляет — const int2 NeigborSharedCoord = int2(SharedCoord.x + NeigborOffsetX, SharedCoord.y + NeigborOffsetY);
248     Объявляет — bool bValidCoord = true;
249     Если (NeigborOffsetX < 0)
251       Записывает в bValidCoord значение bValidCoord && SharedCoord.x >= -NeigborOffsetX
253     Если (NeigborOffsetY < 0)
255       Записывает в bValidCoord значение bValidCoord && SharedCoord.y >= -NeigborOffsetY
257     Если (NeigborOffsetX > 0)
259       Записывает в bValidCoord значение bValidCoord && SharedCoord.x < SHARED_TILE_SIZE - NeigborOffsetX
261     Если (NeigborOffsetY > 0)
263       Записывает в bValidCoord значение bValidCoord && SharedCoord.y < SHARED_TILE_SIZE - NeigborOffsetY
266     Если (!bCenter && bValidCoord)
268       Объявляет — TShortRangeAO NeigborAO = SharedShortRangeAO[NeigborSharedCoord.x][NeigborSharedCoord.y];
269       Обновляет AOSum операцией += с NeigborAO
270       Обновляет AOSqSum операцией += с NeigborAO * NeigborAO
271       Обновляет WeightSum операцией += с 1.0
276 Объявляет — TShortRangeAO M1 = AOSum / WeightSum;
277 Объявляет — TShortRangeAO M2 = AOSqSum / WeightSum;
278 Объявляет — TShortRangeAO Variance = max(M2 - M1 * M1, half(0.0));
279 Объявляет — TShortRangeAO StdDev = sqrt(Variance);
281 Объявляет — FShortRangeAONeighborhood Neighborhood;
282 Записывает в Neighborhood.Center значение M1
283 Записывает в Neighborhood.Extent значение half(ShortRangeAOTemporalNeighborhoodClampScale) * StdDev
284 Возвращает Neighborhood
```

<a id="sym-923784"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenScreenProbeGatherTemporal.usf, строка 319 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923785"></a>

## UnpackFastUpdateModeAmountAndNumFramesAccumulated

Shaders/Private/Lumen/LumenScreenProbeGatherTemporal.usf, строка 484 · prototype

```
UnpackFastUpdateModeAmountAndNumFramesAccumulated(Packed4,HistoryFastUpdateModeAmount4,HistoryNumFramesAccumulated4)
```

Вхождение вызова · строки 484–484

```
484 В теле другой функции вызывается UnpackFastUpdateModeAmountAndNumFramesAccumulated(Packed4, HistoryFastUpdateModeAmount4, HistoryNumFramesAccumulated4). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923786"></a>

## GetBilinearFilter

Shaders/Private/Lumen/LumenScreenProbeGatherTemporal.ush, строка 20 · function

```
Bilinear GetBilinearFilter(uint2 ScreenCoord)
```

AST · строки 20–29

```
22 Объявляет — uint2 Encoded = EncodedHistoryScreenCoordTexture[ScreenCoord];
23 Объявляет — float4 Decoded = DecodeHistoryScreenCoord(Encoded, HistoryScreenCoordDecodeShift, HistorySubPixelGridSizeAndInvSize.zw);
25 Объявляет — Bilinear Result;
26 Записывает в Result.Origin значение Decoded.xy
27 Записывает в Result.Weights значение Decoded.zw
28 Возвращает Result
```

<a id="sym-923787"></a>

## GetBilinearCustomWeights

Shaders/Private/Lumen/LumenScreenProbeGatherTemporal.ush, строка 31 · function

```
float4 GetBilinearCustomWeights(Bilinear F,float4 CustomWeights)
```

AST · строки 31–39

```
33 Объявляет — float4 Weights;
34 Записывает в Weights.x значение (1.0f - F.Weights.x) * (1.0f - F.Weights.y)
35 Записывает в Weights.y значение F.Weights.x * (1.0f - F.Weights.y)
36 Записывает в Weights.z значение (1.0f - F.Weights.x) * F.Weights.y
37 Записывает в Weights.w значение F.Weights.x * F.Weights.y
38 Возвращает Weights * CustomWeights
```

<a id="sym-923788"></a>

## WeightedAverage

Shaders/Private/Lumen/LumenScreenProbeGatherTemporal.ush, строка 41 · function

```
float4 WeightedAverage(float4 V00,float4 V10,float4 V01,float4 V11,float4 Weights)
```

AST · строки 41–45

```
43 Объявляет — float4 Result = V00 * Weights.x + V10 * Weights.y + V01 * Weights.z + V11 * Weights.w;
44 Возвращает Result / max(dot(Weights, 1), .00001f)
```

<a id="sym-923789"></a>

## WeightedAverage

Shaders/Private/Lumen/LumenScreenProbeGatherTemporal.ush, строка 47 · function

```
float3 WeightedAverage(float3 V00,float3 V10,float3 V01,float3 V11,float4 Weights)
```

AST · строки 47–51

```
49 Объявляет — float3 Result = V00 * Weights.x + V10 * Weights.y + V01 * Weights.z + V11 * Weights.w;
50 Возвращает Result / max(dot(Weights, 1), .00001f)
```

<a id="sym-923790"></a>

## WeightedAverage

Shaders/Private/Lumen/LumenScreenProbeGatherTemporal.ush, строка 53 · function

```
float WeightedAverage(float4 V,float4 Weights)
```

AST · строки 53–56

```
55 Возвращает dot(V, Weights) / max(dot(Weights, 1), .00001f)
```

<a id="sym-923791"></a>

## WeightedAverage

Shaders/Private/Lumen/LumenScreenProbeGatherTemporal.ush, строка 59 · function

```
half4 WeightedAverage(half4 V00,half4 V10,half4 V01,half4 V11,half4 Weights)
```

AST · строки 59–63

```
61 Объявляет — half4 Result = V00 * Weights.x + V10 * Weights.y + V01 * Weights.z + V11 * Weights.w;
62 Возвращает Result / max(dot(Weights, half(1.0)), half(0.0001))
```

<a id="sym-923792"></a>

## WeightedAverage

Shaders/Private/Lumen/LumenScreenProbeGatherTemporal.ush, строка 65 · function

```
half WeightedAverage(half4 V,half4 Weights)
```

AST · строки 65–68

```
67 Возвращает dot(V, Weights) / max(dot(Weights, half(1.0)), half(0.0001))
```

<a id="sym-923793"></a>

## PackFastUpdateModeAmountAndNumFramesAccumulated

Shaders/Private/Lumen/LumenScreenProbeGatherTemporal.ush, строка 72 · function

```
float PackFastUpdateModeAmountAndNumFramesAccumulated(float FastUpdateModeAmount,float NumFramesAccumulated)
```

AST · строки 72–82

```
75 Объявляет — float EncodedFastUpdateModeAmount = ceil(FastUpdateModeAmount * 15.0f);
78 Объявляет — float LocalMaxFramesAccumulated = min(MaxFramesAccumulated, 15.0f);
79 Объявляет — float EncodedNumFramesAccumulated = round(saturate(NumFramesAccumulated / LocalMaxFramesAccumulated) * 15.0f);
81 Возвращает (EncodedFastUpdateModeAmount * 16.0f + EncodedNumFramesAccumulated) / 255.0f
```

<a id="sym-923794"></a>

## UnpackFastUpdateModeAmountAndNumFramesAccumulated

Shaders/Private/Lumen/LumenScreenProbeGatherTemporal.ush, строка 84 · function

```
void UnpackFastUpdateModeAmountAndNumFramesAccumulated(float4 Packed,out float4 OutFastUpdateModeAmount,out float4 OutNumFramesAccumulated)
```

AST · строки 84–91

```
86 Записывает в Packed значение round(Packed * 255.0f)
87 Объявляет — float4 EncodedFastUpdateModeAmount = floor(Packed / 16.0f);
88 Объявляет — float4 EncodedNumFramesAccumulated = Packed - EncodedFastUpdateModeAmount * 16.0f;
89 Записывает в OutFastUpdateModeAmount значение EncodedFastUpdateModeAmount / 15.0f
90 Записывает в OutNumFramesAccumulated значение select(EncodedNumFramesAccumulated == 15.0f, MaxFramesAccumulated, EncodedNumFramesAccumulated / 15.0f * min(MaxFramesAccumulated, 15.0f))
```

<a id="sym-923795"></a>

## FLumenScreenProbeHardwareRayTracingIndirectArgsCS

Shaders/Private/Lumen/LumenScreenProbeHardwareRayTracing.usf, строка 32 · function

```
[numthreads (1,1,1)]void FLumenScreenProbeHardwareRayTracingIndirectArgsCS()
```

AST · строки 32–35

```
34 Вызывает WriteDispatchIndirectArgs(RWHardwareRayTracingIndirectArgs, 0, (CompactedTraceTexelAllocator[0] + OutputThreadGroupSize.x - 1) / OutputThreadGroupSize.x, 1, 1)
```

<a id="sym-923796"></a>

## LUMEN_HARDWARE_RAY_TRACING_ENTRY

Shaders/Private/Lumen/LumenScreenProbeHardwareRayTracing.usf, строка 71 · function

```
LUMEN_HARDWARE_RAY_TRACING_ENTRY(LumenScreenProbeGatherHardwareRayTracing)
```

AST · строки 71–227

```
73 Объявляет — uint ThreadIndex = DispatchThreadIndex.x;
74 Объявляет — uint GroupIndex = DispatchThreadIndex.y;
75 Объявляет — uint CompactedTraceIndex = GroupIndex * THREADGROUP_SIZE_1D + ThreadIndex;
77 Если (CompactedTraceIndex < CompactedTraceTexelAllocator[0])
79   Объявляет — uint ScreenProbeIndex;
80   Объявляет — uint2 TraceTexelCoord;
81   Вызывает DecodeScreenProbeTraceTexel(CompactedTraceTexelData[CompactedTraceIndex], ScreenProbeIndex, TraceTexelCoord)
83   Объявляет — uint2 ScreenProbeScreenPosition = GetScreenProbeScreenPosition(ScreenProbeIndex);
84   Объявляет — uint2 ScreenTileCoord = GetScreenTileCoord(ScreenProbeScreenPosition);
85   Объявляет — uint LinearCoord = ScreenTileCoord.y * ScreenProbeViewSize.x + ScreenTileCoord.x;
87   Объявляет — float2 ScreenUV = GetScreenUVFromScreenProbePosition(ScreenProbeScreenPosition);
88   Объявляет — uint2 ScreenProbeAtlasCoord = uint2(ScreenProbeIndex % ScreenProbeAtlasViewSize.x, ScreenProbeIndex / ScreenProbeAtlasViewSize.x);
89   Объявляет — uint2 ScreenProbeTraceCoord = GetTraceBufferCoord(ScreenProbeAtlasCoord, TraceTexelCoord);
91   Объявляет — float TraceHitDistance = DecodeProbeRayDistance(RWTraceHit[ScreenProbeTraceCoord]).HitDistance;
93   Объявляет — float SceneDepth = GetScreenProbeDepth(ScreenProbeAtlasCoord);
94   Объявляет — float3 TranslatedWorldPosition = GetTranslatedWorldPositionFromScreenUV(ScreenUV, SceneDepth);
96   Объявляет — float2 ProbeTexelCenter = GetProbeTexelCenter(ScreenTileCoord);
97   Объявляет — const float Noise = ProbeTexelCenter.y;
99   Объявляет — float2 ProbeUV;
100   Объявляет — float ConeHalfAngle;
101   Вызывает GetProbeTracingUV(ScreenProbeTraceCoord, TraceTexelCoord, ProbeTexelCenter, 1, ProbeUV, ConeHalfAngle)
103   Объявляет — float RayBias = RayTracingBias;
105   Если (GetScreenProbeIsHair(ScreenProbeAtlasCoord))
107     Записывает в RayBias значение max(RayBias, BiasForTracesFromHairPixels)
110   Ветка препроцессора — #if ENABLE_FAR_FIELD_TRACING
112     Записывает в RayBias значение max(RayBias, FarFieldBias)
116   Объявляет — float3 RayDirection = EquiAreaSphericalMapping(ProbeUV);
118   Объявляет — float ClippedNearFieldMaxTraceDistance = ClipAndDitherNearFieldMaxTraceDistance( TranslatedWorldPosition, RayDirection, ScreenTileCoord, NearFieldSceneRadius, NearFieldMaxTraceDistance, /*NearFieldMaxTraceDistanceDitherScale*/ 0.0f);
126   Объявляет — float TraceMaxDistance = ClippedNearFieldMaxTraceDistance;
128   Объявляет — bool bReachedRadianceCache = false;
129   Ветка препроцессора — #if DIM_RADIANCE_CACHE
131     Объявляет — FRadianceCacheCoverage Coverage = GetRadianceCacheCoverage(TranslatedWorldPosition, RayDirection, 0);
132     Если (Coverage.bValid)
134       Записывает в TraceMaxDistance значение min(TraceMaxDistance, Coverage.MinTraceDistanceBeforeInterpolation)
135       Записывает в bReachedRadianceCache значение true
139   Ветка препроцессора — #if RAY_TRACING_PASS == RAY_TRACING_PASS_FAR_FIELD
141     Записывает в TraceMaxDistance значение max(TraceMaxDistance, FarFieldMaxTraceDistance)
145   Объявляет — FRayDesc Ray;
146   Записывает в Ray.Origin значение TranslatedWorldPosition
147   Записывает в Ray.Direction значение RayDirection
148   Записывает в Ray.TMin значение max(TraceHitDistance, RayBias)
149   Записывает в Ray.TMax значение max(TraceMaxDistance, RayBias)
152   Если (Ray.TMin < Ray.TMax)
154     Записывает в Ray.TMin значение max(Ray.TMin - PullbackBias, RayBias)
157   Объявляет — float3 ProbeWorldNormalForBiasing = GetScreenProbeNormalForBiasing(ScreenProbeAtlasCoord, Ray.Direction);
158   Обновляет Ray.Origin операцией += с RayTracingNormalBias * ProbeWorldNormalForBiasing
160   Объявляет — FRayCone RayCone = (FRayCone)0;
161   Записывает в RayCone значение PropagateRayCone(RayCone, ConeHalfAngle, 0.0)
163   Объявляет — FRayTracedLightingContext Context = CreateRayTracedLightingContext( RayCone, ScreenTileCoord, ScreenTileCoord.y * ScreenProbeViewSize.x + ScreenTileCoord.x, /*CullingMode*/ RAY_FLAG_CULL_BACK_FACING_TRIANGLES, MaxTraversalIterations, MeshSectionVisibilityTest != 0);
171   Записывает в Context.MinTraceDistanceToSampleSurfaceCache значение MinTraceDistanceToSampleSurfaceCache
173   Ветка препроцессора — #if LUMEN_HARDWARE_INLINE_RAYTRACING
175     Записывает в Context.HitGroupData значение HitGroupData
176     Записывает в Context.RayTracingSceneMetadata значение RayTracingSceneMetadata
177     Записывает в Context.RWInstanceHitCountBuffer значение RWInstanceHitCountBuffer
181   Объявляет — FRayTracedLightingResult Result = CreateRayTracedLightingResult(Ray);
182   Если (Ray.TMin < Ray.TMax)
184     Ветка препроцессора — #if RAY_TRACING_PASS == RAY_TRACING_PASS_HIT_LIGHTING
186       Записывает в Context.bHitLightingDirectLighting значение HitLightingDirectLighting != 0
187       Записывает в Context.bHitLightingSkylight значение HitLightingSkylight != 0
188       Записывает в Context.bUseReflectionCaptures значение false
189       Записывает в Context.bForceOpaque значение HitLightingForceOpaque
190       Записывает в Context.HitLightingShadowMode значение HitLightingShadowMode
191       Записывает в Context.HitLightingShadowTranslucencyMode значение HitLightingShadowTranslucencyMode
192       Записывает в Context.HitLightingShadowMaxTraceDistance значение NearFieldMaxTraceDistance
194       Записывает в Result значение TraceAndCalculateRayTracedLighting(TLAS, FarFieldTLAS, Ray, Context)
196       Ветка препроцессора — #elif RAY_TRACING_PASS == RAY_TRACING_PASS_DEFAULT
198         Записывает в Result значение TraceSurfaceCacheRay(TLAS, Ray, Context)
200         Ветка препроцессора — #elif RAY_TRACING_PASS == RAY_TRACING_PASS_FAR_FIELD
202           Записывает в Result значение TraceSurfaceCacheFarFieldRay(FarFieldTLAS, Ray, Context)
207   Объявляет — bool bMoving = false;
208   Если (Result.bIsHit)
210     Объявляет — float3 HitTranslatedWorldPosition = Ray.Origin + Ray.Direction * Result.TraceHitDistance;
211     Объявляет — float3 HitWorldVelocity = HitTranslatedWorldPosition - CalcPrevTranslatedWorldPositionFromGPUSceneInstanceIndex(HitTranslatedWorldPosition, Result.SceneInstanceIndex);
212     Записывает в bMoving значение IsTraceMoving(TranslatedWorldPosition, SceneDepth, ScreenProbeAtlasCoord, HitTranslatedWorldPosition, HitWorldVelocity)
214     Обновляет Result.Radiance операцией += с GetSkylightLeaking(Ray.Direction, Result.TraceHitDistance)
215     Обновляет Result.Radiance операцией *= с View.PreExposure
217     Если (SampleHeightFogOnGI > 0)
219       Записывает в Result.Radiance.rgb значение GetFogOnLuminance(Result.Radiance.rgb, Ray.Origin, Ray.Direction, Result.TraceHitDistance, Result.bIsHit)
222     Записывает в RWTraceRadiance[ScreenProbeTraceCoord] значение QuantizeForFloatRenderTarget(Result.Radiance, Noise)
225   Записывает в RWTraceHit[ScreenProbeTraceCoord] значение EncodeProbeRayDistance(min(Result.TraceHitDistance, MaxTraceDistance), Result.bIsHit, bMoving, bReachedRadianceCache)
```

<a id="sym-923797"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenScreenProbeImportanceSampling.usf, строка 149 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923798"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenScreenProbeImportanceSampling.usf, строка 184 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923799"></a>

## PackRaySortInfo

Shaders/Private/Lumen/LumenScreenProbeImportanceSampling.usf, строка 206 · function

```
uint2 PackRaySortInfo(uint2 TexelCoord,uint Level,float PDF)
```

AST · строки 206–209

```
208 Возвращает uint2((TexelCoord.x & 0xFF) | ((TexelCoord.y & 0xFF) << 8) | ((Level & 0xFF) << 16), asuint(PDF))
```

<a id="sym-923800"></a>

## UnpackRaySortInfo

Shaders/Private/Lumen/LumenScreenProbeImportanceSampling.usf, строка 211 · function

```
void UnpackRaySortInfo(uint2 RaySortInfo,out uint2 TexelCoord,out uint Level,out float PDF)
```

AST · строки 211–217

```
213 Записывает в TexelCoord.x значение RaySortInfo.x & 0xFF
214 Записывает в TexelCoord.y значение (RaySortInfo.x >> 8) & 0xFF
215 Записывает в Level значение (RaySortInfo.x >> 16) & 0xFF
216 Записывает в PDF значение asfloat(RaySortInfo.y)
```

<a id="sym-923801"></a>

## Compute1dIndex

Shaders/Private/Lumen/LumenScreenProbeImportanceSampling.usf, строка 219 · function

```
uint Compute1dIndex(uint2 Coord,uint2 Size)
```

AST · строки 219–222

```
221 Возвращает Coord.y * Size.x + Coord.x
```

<a id="sym-923802"></a>

## WriteRay

Shaders/Private/Lumen/LumenScreenProbeImportanceSampling.usf, строка 224 · function

```
void WriteRay(uint2 ScreenProbeCoord,uint2 TracingRayCoord,uint2 SourceTexelCoord,uint SourceLevel)
```

AST · строки 224–231

```
226 Если (TracingRayCoord.x != INVALID_TRACING_COORD)
228   Объявляет — uint2 TraceBufferCoord = GetTraceBufferCoord(ScreenProbeCoord, TracingRayCoord);
229   Записывает в RWStructuredImportanceSampledRayInfosForTracing[TraceBufferCoord] значение PackRayInfo(SourceTexelCoord, SourceLevel)
```

<a id="sym-923803"></a>

## SubdivideRaysSerialReference

Shaders/Private/Lumen/LumenScreenProbeImportanceSampling.usf, строка 233 · function

```
uint SubdivideRaysSerialReference(uint2 GroupThreadId)
```

AST · строки 233–304

```
237 Объявляет — uint NumRaysToTrace = ScreenProbeTracingOctahedronResolution * ScreenProbeTracingOctahedronResolution;
238 Объявляет — uint ThreadIndex = GroupThreadId.y * ScreenProbeTracingOctahedronResolution + GroupThreadId.x;
239 Объявляет — uint MaxPasses = NumRaysToTrace;
241 Если (ThreadIndex == 0)
243   Цикл — for (uint PassIndex = 0; PassIndex < MaxPasses; PassIndex++)
245     Объявляет — float HighestPDF = 0.0f;
246     Объявляет — uint RayIndexToRefine = NumRaysToTrace;
247     Объявляет — uint LowPDFRayIndex0 = NumRaysToTrace;
248     Объявляет — uint LowPDFRayIndex1 = NumRaysToTrace;
249     Объявляет — uint LowPDFRayIndex2 = NumRaysToTrace;
252     Цикл — for (uint RayIndex = 0; RayIndex < NumRaysToTrace; RayIndex++)
254       Объявляет — uint2 RayTexelCoord;
255       Объявляет — uint RayLevel;
256       Объявляет — float PDF;
257       Вызывает UnpackRaySortInfo(RaysToRefine[RayIndex], RayTexelCoord, RayLevel, PDF)
259       Если (PDF > HighestPDF && PDF >= MinPDFToTrace && RayLevel > 0)
261         Записывает в HighestPDF значение PDF
262         Записывает в RayIndexToRefine значение RayIndex
265       Если (PDF < MinPDFToTrace)
267         Если (LowPDFRayIndex0 == NumRaysToTrace)
269           Записывает в LowPDFRayIndex0 значение RayIndex
271         Иначе
271           Если (LowPDFRayIndex1 == NumRaysToTrace)
273             Записывает в LowPDFRayIndex1 значение RayIndex
275           Иначе
275             Если (LowPDFRayIndex2 == NumRaysToTrace)
277               Записывает в LowPDFRayIndex2 значение RayIndex
283     Если (LowPDFRayIndex2 < NumRaysToTrace && HighestPDF >= MinPDFToTrace)
285       Объявляет — uint2 OriginalRayTexelCoord;
286       Объявляет — uint OriginalRayLevel;
287       Объявляет — float OriginalPDF;
288       Вызывает UnpackRaySortInfo(RaysToRefine[RayIndexToRefine], OriginalRayTexelCoord, OriginalRayLevel, OriginalPDF)
290       Объявляет — float NewPDF = max(OriginalPDF / 4.0f, MinPDFToTrace);
291       Записывает в RaysToRefine[RayIndexToRefine] значение PackRaySortInfo(OriginalRayTexelCoord * 2 + uint2(0, 0), OriginalRayLevel - 1, NewPDF)
292       Записывает в RaysToRefine[LowPDFRayIndex0] значение PackRaySortInfo(OriginalRayTexelCoord * 2 + uint2(1, 0), OriginalRayLevel - 1, NewPDF)
293       Записывает в RaysToRefine[LowPDFRayIndex1] значение PackRaySortInfo(OriginalRayTexelCoord * 2 + uint2(0, 1), OriginalRayLevel - 1, NewPDF)
294       Записывает в RaysToRefine[LowPDFRayIndex2] значение PackRaySortInfo(OriginalRayTexelCoord * 2 + uint2(1, 1), OriginalRayLevel - 1, NewPDF)
296     Иначе
298       Выходит из ближайшего цикла или switch — break;
303 Возвращает 0
```

<a id="sym-923804"></a>

## WriteRay

Shaders/Private/Lumen/LumenScreenProbeImportanceSampling.usf, строка 330 · prototype

```
WriteRay(ScreenProbeAtlasCoord,TexelCoord,TexelCoord,UniformLevel)
```

Вхождение вызова · строки 330–330

```
330 В теле другой функции вызывается WriteRay(ScreenProbeAtlasCoord, TexelCoord, TexelCoord, UniformLevel). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923805"></a>

## RoughReflectionsDiffuseLerp

Shaders/Private/Lumen/LumenScreenProbeTileClassication.ush, строка 25 · function

```
float RoughReflectionsDiffuseLerp(FLumenMaterialData Material)
```

AST · строки 25–37

```
27 Объявляет — const bool bHasBackfaceDiffuse = HasBackfaceDiffuse(Material);
30 Объявляет — const float LumenSpecularRayAlpha = LumenCombineReflectionsAlpha(Material.Roughness, bHasBackfaceDiffuse);
31 Если (LumenSpecularRayAlpha >= 1.0f && !NeedsLumenClearCoatRoughReflections(Material.TopLayerRoughness, IsClearCoat(Material)))
33   Возвращает 1.0f
36 Возвращает RoughReflectionsDiffuseLerp(Material.Roughness, bHasBackfaceDiffuse, 0.2f /*FadeLength*/, MaxRoughnessToEvaluateRoughSpecular, MaxRoughnessToEvaluateRoughSpecularForFoliage)
```

<a id="sym-923806"></a>

## GetDiffuseIntegrationMethod

Shaders/Private/Lumen/LumenScreenProbeTileClassication.ush, строка 39 · function

```
uint GetDiffuseIntegrationMethod(FLumenMaterialData In)
```

AST · строки 39–56

```
41 Объявляет — uint DiffuseIntegrationMethod = DefaultDiffuseIntegrationMethod;
43 Если (In.bRequiresBxDFImportanceSampling)
45   Записывает в DiffuseIntegrationMethod значение DIFFUSE_INTEGRATION_IMPORTANCE_SAMPLE_BRDF
48 Ветка препроцессора — #if GBUFFER_HAS_DIFFUSE_SAMPLE_OCCLUSION
49   Если (In.DiffuseIndirectSampleOcclusion != 0)
51     Записывает в DiffuseIntegrationMethod значение DIFFUSE_INTEGRATION_IMPORTANCE_SAMPLE_BRDF
55 Возвращает DiffuseIntegrationMethod
```

<a id="sym-923807"></a>

## GetScreenProbeTexelRay

Shaders/Private/Lumen/LumenScreenProbeTracing.usf, строка 87 · prototype

```
GetScreenProbeTexelRay(TraceBufferCoord,TraceTexelCoord,ScreenTileCoord,TranslatedWorldPosition,RayWorldDirection,TraceDistance,ConeHalfAngle)
```

Вхождение вызова · строки 87–94

```
87 В теле другой функции вызывается GetScreenProbeTexelRay( TraceBufferCoord, TraceTexelCoord, ScreenTileCoord, TranslatedWorldPosition, RayWorldDirection, TraceDistance, ConeHalfAngle). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923808"></a>

## ApplyScreenSpaceRayBias

Shaders/Private/Lumen/LumenScreenProbeTracing.usf, строка 107 · prototype

```
ApplyScreenSpaceRayBias(TranslatedRayOrigin,ScreenProbeNormal,ScreenUV,SceneDepth)
```

Вхождение вызова · строки 107–107

```
107 В теле другой функции вызывается ApplyScreenSpaceRayBias(TranslatedRayOrigin, ScreenProbeNormal, ScreenUV, SceneDepth). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923809"></a>

## TraceScreen

Shaders/Private/Lumen/LumenScreenProbeTracing.usf, строка 144 · prototype

```
TraceScreen(TranslatedRayOrigin,RayWorldDirection,TraceDistance,HZBUvFactorAndInvFactor,MaxHierarchicalScreenTraceIterations,RelativeDepthThickness * DepthThresholdScale,NumThicknessStepsToDetermineCertainty,MinimumTracingThreadOccupancy,bHit,bUncertain,HitUVz,LastVisibleHitUVz,Unused)
```

Вхождение вызова · строки 144–157

```
144 В теле другой функции вызывается TraceScreen( TranslatedRayOrigin, RayWorldDirection, TraceDistance, HZBUvFactorAndInvFactor, MaxHierarchicalScreenTraceIterations, RelativeDepthThickness * DepthThresholdScale, NumThicknessStepsToDetermineCertainty, MinimumTracingThreadOccupancy, bHit, bUncertain, HitUVz, LastVisibleHitUVz, Unused). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923810"></a>

## TraceHairScreen

Shaders/Private/Lumen/LumenScreenProbeTracing.usf, строка 167 · prototype

```
TraceHairScreen(TranslatedWorldPosition,RayWorldDirection,TraceDistance,HZBUvFactorAndInvFactor,MaxHierarchicalScreenTraceIterations,RelativeDepthThickness * DepthThresholdScale,NumThicknessStepsToDetermineCertainty,Hair_bHit,Hair_bUncertain,Hair_HitUVz,Hair_LastVisibleHitUVz,Unused)
```

Вхождение вызова · строки 167–179

```
167 В теле другой функции вызывается TraceHairScreen( TranslatedWorldPosition, RayWorldDirection, TraceDistance, HZBUvFactorAndInvFactor, MaxHierarchicalScreenTraceIterations, RelativeDepthThickness * DepthThresholdScale, NumThicknessStepsToDetermineCertainty, Hair_bHit, Hair_bUncertain, Hair_HitUVz, Hair_LastVisibleHitUVz, Unused). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923811"></a>

## CastScreenSpaceRay

Shaders/Private/Lumen/LumenScreenProbeTracing.usf, строка 228 · prototype

```
CastScreenSpaceRay(FurthestHZBTexture,FurthestHZBTextureSampler,StartMipLevel,CastSettings,Ray,RayRoughness,NumSteps,StepOffset,HZBUvFactorAndInvFactor,false,DebugOutput,HitUVz,Level,bHit,bUncertain)
```

Вхождение вызова · строки 228–238

```
228 В теле другой функции вызывается CastScreenSpaceRay( FurthestHZBTexture, FurthestHZBTextureSampler, StartMipLevel, CastSettings, Ray, RayRoughness, NumSteps, StepOffset, HZBUvFactorAndInvFactor, false, /* out */ DebugOutput, /* out */ HitUVz, /* out */ Level, /* out */ bHit, /* out */ bUncertain). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923812"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenScreenProbeTracing.usf, строка 453 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923813"></a>

## InterlockedAdd

Shaders/Private/Lumen/LumenScreenProbeTracing.usf, строка 465 · prototype

```
InterlockedAdd(SharedGroupSum,ThisWaveSum,OffsetInGroup)
```

Вхождение вызова · строки 465–465

```
465 В теле другой функции вызывается InterlockedAdd(SharedGroupSum, ThisWaveSum, OffsetInGroup). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923814"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenScreenProbeTracing.usf, строка 469 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923815"></a>

## InterlockedAdd

Shaders/Private/Lumen/LumenScreenProbeTracing.usf, строка 474 · prototype

```
InterlockedAdd(RWCompactedTraceTexelAllocator[0],SharedGroupSum,SharedGlobalTraceTexelStartOffset)
```

Вхождение вызова · строки 474–474

```
474 В теле другой функции вызывается InterlockedAdd(RWCompactedTraceTexelAllocator[0], SharedGroupSum, SharedGlobalTraceTexelStartOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923816"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenScreenProbeTracing.usf, строка 477 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923817"></a>

## InterlockedAdd

Shaders/Private/Lumen/LumenScreenProbeTracing.usf, строка 488 · prototype

```
InterlockedAdd(RWCompactedTraceTexelAllocator[0],SharedTraceTexelAllocator,SharedGlobalTraceTexelStartOffset)
```

Вхождение вызова · строки 488–488

```
488 В теле другой функции вызывается InterlockedAdd(RWCompactedTraceTexelAllocator[0], SharedTraceTexelAllocator, SharedGlobalTraceTexelStartOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923818"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenScreenProbeTracing.usf, строка 491 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923819"></a>

## ComputeCardGridCellIndex

Shaders/Private/Lumen/LumenScreenProbeTracing.usf, строка 532 · function

```
uint ComputeCardGridCellIndex(uint2 PixelPos,float SceneDepth)
```

AST · строки 532–539

```
534 Объявляет — uint ZSlice = (uint)(max(0, log2(SceneDepth * CardGridZParams.x + CardGridZParams.y) * CardGridZParams.z));
535 Записывает в ZSlice значение min(ZSlice, (uint)(CullGridSize.z - 1))
536 Объявляет — uint3 GridCoordinate = uint3(PixelPos >> CardGridPixelSizeShift, ZSlice);
537 Объявляет — uint GridIndex = (GridCoordinate.z * CullGridSize.y + GridCoordinate.y) * CullGridSize.x + GridCoordinate.x;
538 Возвращает GridIndex
```

<a id="sym-923820"></a>

## TraceMeshSDFs

Shaders/Private/Lumen/LumenScreenProbeTracing.usf, строка 549 · function

```
void TraceMeshSDFs(uint2 ScreenProbeAtlasCoord,uint2 TraceTexelCoord,uint ScreenProbeIndex)
```

AST · строки 549–683

```
554 Объявляет — uint2 ScreenProbeScreenPosition = GetScreenProbeScreenPosition(ScreenProbeIndex);
555 Объявляет — uint2 ScreenTileCoord = GetScreenTileCoord(ScreenProbeScreenPosition);
556 Объявляет — uint ProbeTracingResolution = ScreenProbeTracingOctahedronResolution;
559 Объявляет — float2 ScreenUV = GetScreenUVFromScreenProbePosition(ScreenProbeScreenPosition);
560 Объявляет — float SceneDepth = GetScreenProbeDepth(ScreenProbeAtlasCoord);
562 Объявляет — uint2 TraceBufferCoord = GetTraceBufferCoord(ScreenProbeAtlasCoord, TraceTexelCoord);
563 Объявляет — float3 TranslatedWorldPosition = GetTranslatedWorldPositionFromScreenUV(ScreenUV, SceneDepth);
564 Объявляет — float3 WorldPosition = TranslatedWorldPosition - DFHackToFloat(PrimaryView.PreViewTranslation);
566 Объявляет — float TraceHitDistance = DecodeProbeRayDistance(RWTraceHit[TraceBufferCoord]).HitDistance;
568 Объявляет — bool bHit = false;
569 Объявляет — bool bMoving = false;
572 Объявляет — float3 RayWorldDirection = 0;
573 Объявляет — float TraceDistance = MaxTraceDistance;
574 Объявляет — float ConeHalfAngle = 0;
576 Вызывает GetScreenProbeTexelRay( TraceBufferCoord, TraceTexelCoord, ScreenTileCoord, TranslatedWorldPosition, RayWorldDirection, TraceDistance, ConeHalfAngle)
585 Объявляет — float3 TranslatedSamplePosition = TranslatedWorldPosition + SurfaceBias * RayWorldDirection;
586 Обновляет TranslatedSamplePosition операцией += с SurfaceBias * GetScreenProbeNormalForBiasing(ScreenProbeAtlasCoord, RayWorldDirection)
588 Объявляет — float3 SamplePosition = TranslatedSamplePosition - DFHackToFloat(PrimaryView.PreViewTranslation);
590 Объявляет — FConeTraceInput TraceInput;
591 Вызывает TraceInput.Setup(SamplePosition, TranslatedSamplePosition, RayWorldDirection, ConeHalfAngle, MinSampleRadius, max(MinTraceDistance, TraceHitDistance - SurfaceBias * 2), MaxTraceDistance, StepFactor)
592 Записывает в TraceInput.VoxelTraceStartDistance значение min(MaxMeshSDFTraceDistance, TraceDistance)
593 Записывает в TraceInput.bDitheredTransparency значение true
594 Записывает в TraceInput.DitherScreenCoord значение ScreenTileCoord * ProbeTracingResolution + TraceTexelCoord
596 Объявляет — uint CardGridCellIndex = ComputeCardGridCellIndex(ScreenProbeScreenPosition - PrimaryView.ViewRectMinAndSize.xy, SceneDepth);
597 Записывает в TraceInput.NumMeshSDFs значение NumGridCulledMeshSDFObjects[CardGridCellIndex]
598 Записывает в TraceInput.MeshSDFStartOffset значение GridCulledMeshSDFObjectStartOffsetArray[CardGridCellIndex]
599 Записывает в TraceInput.CardInterpolateInfluenceRadius значение CardInterpolateInfluenceRadius
600 Записывает в TraceInput.bCalculateHitVelocity значение true
602 Объявляет — FConeTraceResult TraceResult;
603 Вызывает ConeTraceLumenSceneCards(TraceInput, TraceResult)
605 Записывает в TraceInput.NumHeightfields значение NumGridCulledHeightfieldObjects[CardGridCellIndex]
606 Записывает в TraceInput.HeightfieldStartOffset значение GridCulledHeightfieldObjectStartOffsetArray[CardGridCellIndex]
607 Вызывает ConeTraceLumenSceneHeightfields(TraceInput, TraceResult)
610 Ветка препроцессора — #if USE_HAIRSTRANDS_VOXEL
612   Объявляет — float HairTraceDistance = min(TraceInput.MaxTraceDistance, TraceResult.OpaqueHitDistance);
614   Объявляет — bool bHairHit;
615   Объявляет — float HairTransparency;
616   Объявляет — float HairHitT;
618   Вызывает TraceHairVoxels( ScreenProbeScreenPosition, SceneDepth, // Use (Translated)WorldPosition instead of SamplePosition, as the bias is too strong otherwise. This is not an issue as // the voxel structure does not cause any self shadowing issue TranslatedWorldPosition, RayWorldDirection, HairTraceDistance, false, bHairHit, HairTransparency, HairHitT)
631   Если (bHairHit && HairHitT < HairTraceDistance)
633     Обновляет TraceResult.Lighting операцией *= с HairTransparency
634     Обновляет TraceResult.Transparency операцией *= с HairTransparency
635     Записывает в TraceResult.OpaqueHitDistance значение min(HairHitT, TraceResult.OpaqueHitDistance)
640 Объявляет — float3 Lighting = TraceResult.Lighting;
641 Объявляет — float Transparency = TraceResult.Transparency;
642 Объявляет — float OpaqueHitDistance = TraceResult.OpaqueHitDistance;
645 Объявляет — float3 HitWorldPosition = SamplePosition + RayWorldDirection * OpaqueHitDistance;
646 Записывает в bMoving значение IsTraceMoving(WorldPosition, SceneDepth, ScreenProbeAtlasCoord, HitWorldPosition, TraceResult.WorldVelocity)
649 Объявляет — float DistanceFromViewpoint = GetDistanceToCameraFromViewVector(DFHackToFloat(PrimaryView.WorldCameraOrigin) - WorldPosition);
650 Объявляет — float DistanceFade = saturate(6 * DistanceFromViewpoint / CardTraceEndDistanceFromCamera - 5);
652 Записывает в Transparency значение lerp(Transparency, 1, DistanceFade)
654 Если (Transparency < InterleavedGradientNoise(TraceBufferCoord + 0.5f, 0))
656   Записывает в bHit значение true
659 Если (bHit)
661   Обновляет Lighting операцией *= с 1 - DistanceFade
662   Обновляет Lighting операцией += с GetSkylightLeaking(RayWorldDirection, OpaqueHitDistance)
663   Обновляет Lighting операцией *= с View.PreExposure
665   Если (SampleHeightFogOnGI > 0)
667     Записывает в Lighting.rgb значение GetFogOnLuminance(Lighting.rgb, SamplePosition, RayWorldDirection, OpaqueHitDistance, bHit)
670   Ветка препроцессора — #if DEBUG_VISUALIZE_TRACE_TYPES
671     Записывает в RWTraceRadiance[TraceBufferCoord] значение float3(0, .5f, 0) * View.PreExposure
672     Ветка препроцессора — #else
673       Записывает в RWTraceRadiance[TraceBufferCoord] значение Lighting
677 Записывает в TraceHitDistance значение OpaqueHitDistance + length(WorldPosition - SamplePosition)
681 Вызывает WriteTraceHit(TraceBufferCoord, min(TraceHitDistance, MaxTraceDistance), bHit, bMoving, /*bReachedRadianceCache*/ false)
```

<a id="sym-923821"></a>

## TraceMeshSDFs

Shaders/Private/Lumen/LumenScreenProbeTracing.usf, строка 706 · prototype

```
TraceMeshSDFs(ScreenProbeAtlasCoord,TraceTexelCoord,ScreenProbeIndex)
```

Вхождение вызова · строки 706–706

```
706 В теле другой функции вызывается TraceMeshSDFs(ScreenProbeAtlasCoord, TraceTexelCoord, ScreenProbeIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923822"></a>

## TraceVoxels

Shaders/Private/Lumen/LumenScreenProbeTracing.usf, строка 714 · function

```
void TraceVoxels(uint2 ScreenProbeAtlasCoord,uint2 TraceTexelCoord,uint ScreenProbeIndex)
```

AST с фрагментами · строки 714–872

```
719 Объявляет — uint2 ScreenProbeScreenPosition = GetScreenProbeScreenPosition(ScreenProbeIndex);
720 Объявляет — uint2 ScreenTileCoord = GetScreenTileCoord(ScreenProbeScreenPosition);
721 Объявляет — uint ProbeTracingResolution = ScreenProbeTracingOctahedronResolution;
722 Объявляет — uint2 TraceBufferCoord = GetTraceBufferCoord(ScreenProbeAtlasCoord, TraceTexelCoord);
724 Объявляет — float TraceHitDistance = DecodeProbeRayDistance(RWTraceHit[TraceBufferCoord]).HitDistance;
725 Объявляет — float TraceHitDistanceForSpatialFiltering = TraceHitDistance;
728 Объявляет — float2 ScreenUV = GetScreenUVFromScreenProbePosition(ScreenProbeScreenPosition);
729 Объявляет — float SceneDepth = GetScreenProbeDepth(ScreenProbeAtlasCoord);
731 Объявляет — bool bHit = false;
734 Объявляет — float3 TranslatedWorldPosition = GetTranslatedWorldPositionFromScreenUV(ScreenUV, SceneDepth);
736 Объявляет — float3 RayWorldDirection = 0;
737 Объявляет — float TraceDistance = MaxTraceDistance;
738 Объявляет — float ConeHalfAngle = 0;
740 Вызывает GetScreenProbeTexelRay( TraceBufferCoord, TraceTexelCoord, ScreenTileCoord, TranslatedWorldPosition, RayWorldDirection, TraceDistance, ConeHalfAngle)
749 Объявляет — float3 TranslatedSamplePosition = TranslatedWorldPosition + SurfaceBias * RayWorldDirection;
750 Обновляет TranslatedSamplePosition операцией += с SurfaceBias * GetScreenProbeNormalForBiasing(ScreenProbeAtlasCoord, RayWorldDirection)
752 Объявляет — float3 SamplePosition = TranslatedSamplePosition - DFHackToFloat(PrimaryView.PreViewTranslation);
754 Объявляет — FRadianceCacheCoverage Coverage;
755 Записывает в Coverage.bValid значение false
756 Ветка препроцессора — #if RADIANCE_CACHE
757   Записывает в Coverage значение GetRadianceCacheCoverage(TranslatedWorldPosition, RayWorldDirection, 0)
759   Если (Coverage.bValid)
761     Записывает в TraceDistance значение min(TraceDistance, Coverage.MinTraceDistanceBeforeInterpolation)
765 Объявляет — FConeTraceInput TraceInput;
766 Вызывает TraceInput.Setup(SamplePosition, TranslatedSamplePosition, RayWorldDirection, ConeHalfAngle, MinSampleRadius, MinTraceDistance, TraceDistance, StepFactor)
767 Записывает в TraceInput.VoxelTraceStartDistance значение max(MinTraceDistance, TraceHitDistance - SurfaceBias * 2)
768 Записывает в TraceInput.bDitheredTransparency значение true
769 Записывает в TraceInput.DitherScreenCoord значение ScreenTileCoord * ProbeTracingResolution + TraceTexelCoord
771 Объявляет — FConeTraceResult TraceResult = (FConeTraceResult)0;
772 Записывает в TraceResult.Lighting значение 0
773 Записывает в TraceResult.Transparency значение 1
774 Записывает в TraceResult.OpaqueHitDistance значение TraceInput.MaxTraceDistance
776 Ветка препроцессора — #if TRACE_VOXELS
777   Вызывает ConeTraceLumenSceneVoxels(TraceInput, TraceResult)
781 Ветка препроцессора — #if USE_HAIRSTRANDS_VOXEL
783   Объявляет — float HairTraceDistance = min(TraceDistance, TraceResult.OpaqueHitDistance);
785   Объявляет — bool bHairHit;
786   Объявляет — float HairTransparency;
787   Объявляет — float HairHitT;
789   Вызывает TraceHairVoxels( ScreenProbeScreenPosition, SceneDepth, // Use (Translated)WorldPosition instead of SamplePosition, as the bias is too strong otherwise. This is not an issue as // the voxel structure does not cause any self shadowing issue TranslatedWorldPosition, RayWorldDirection, HairTraceDistance, false, bHairHit, HairTransparency, HairHitT)
802   Если (bHairHit && HairHitT < HairTraceDistance)
804     Обновляет TraceResult.Lighting операцией *= с HairTransparency
805     Обновляет TraceResult.Transparency операцией *= с HairTransparency
806     Записывает в TraceResult.OpaqueHitDistance значение min(HairHitT, TraceResult.OpaqueHitDistance)
811 Если (TraceResult.Transparency <= .5f)
814   Операция — #define USE_VOXEL_TRACE_HIT_DISTANCE 0
815   Ветка препроцессора — #if USE_VOXEL_TRACE_HIT_DISTANCE
816     Записывает в TraceHitDistanceForSpatialFiltering значение TraceResult.OpaqueHitDistance
817     Ветка препроцессора — #else
818       Записывает в TraceHitDistanceForSpatialFiltering значение TraceDistance
821   Записывает в TraceHitDistance значение TraceResult.OpaqueHitDistance
822   Записывает в bHit значение true
825 Ветка препроцессора — #if RADIANCE_CACHE
826   Если (Coverage.bValid)
828     Объявляет — float TransparencyBeforeRadianceCache = TraceResult.Transparency;
830     Объявляет — float RadianceCacheHitDistance = TraceHitDistance;
831     Вызывает SampleRadianceCacheAndApply(Coverage, TranslatedWorldPosition, RayWorldDirection, ConeHalfAngle, /*RandomScalarForStochasticIterpolation*/ 0.5f, TraceResult.Lighting, TraceResult.Transparency, RadianceCacheHitDistance)
833     Если (TransparencyBeforeRadianceCache > 0.0f)
835       Записывает в TraceHitDistance значение TraceHitDistanceForSpatialFiltering = RadianceCacheHitDistance
838   Фрагмент с неоднозначным синтаксисом — else
841 Если (TraceResult.Transparency > .5f)
843   Записывает в TraceHitDistance значение TraceHitDistanceForSpatialFiltering = MaxTraceDistance
846 Вызывает ApplySkylightToTraceResult(RayWorldDirection, TraceResult)
849 Обновляет TraceResult.Lighting операцией += с GetSkylightLeaking(RayWorldDirection, TraceHitDistance)
851 Обновляет TraceResult.Lighting операцией *= с View.PreExposure
853 Если (SampleHeightFogOnGI > 0)
855   Записывает в TraceResult.Lighting.rgb значение GetFogOnLuminance(TraceResult.Lighting.rgb, TranslatedWorldPosition, RayWorldDirection, TraceHitDistance, bHit)
858 Ветка препроцессора — #if DEBUG_VISUALIZE_TRACE_TYPES
859   Записывает в RWTraceRadiance[TraceBufferCoord] значение float3(0, 0, .5f) * View.PreExposure
860   Ветка препроцессора — #else
861     Записывает в RWTraceRadiance[TraceBufferCoord] значение QuantizeForFloatRenderTarget(TraceResult.Lighting, int3(TraceBufferCoord, View.StateFrameIndexMod8))
865 Если (TraceHitDistanceForSpatialFiltering >= GetProbeMaxHitDistance())
867   Записывает в TraceHitDistanceForSpatialFiltering значение MaxTraceDistance
870 Вызывает WriteTraceHit(TraceBufferCoord, TraceHitDistanceForSpatialFiltering, bHit, false, /*bReachedRadianceCache*/ false)
```

<a id="sym-923823"></a>

## TraceVoxels

Shaders/Private/Lumen/LumenScreenProbeTracing.usf, строка 887 · prototype

```
TraceVoxels(ScreenProbeAtlasCoord,TraceTexelCoord,ScreenProbeIndex)
```

Вхождение вызова · строки 887–887

```
887 В теле другой функции вызывается TraceVoxels(ScreenProbeAtlasCoord, TraceTexelCoord, ScreenProbeIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923824"></a>

## GetProbeTexelCenter

Shaders/Private/Lumen/LumenScreenProbeTracingCommon.ush, строка 8 · function

```
float2 GetProbeTexelCenter(uint2 ScreenTileCoord)
```

AST · строки 8–22

```
10 Операция — #define JITTER_RAY_DIRECTION 1
11 Ветка препроцессора — #if JITTER_RAY_DIRECTION
12   Операция — #define BLUE_NOISE_LUT 1
13   Ветка препроцессора — #if BLUE_NOISE_LUT
14     Возвращает BlueNoiseVec2(ScreenTileCoord, ScreenProbeRayDirectionFrameIndex)
15     Ветка препроцессора — #else
16       Объявляет — uint2 RandomSeed = Rand3DPCG16(int3(ScreenTileCoord, 0)).xy;
17       Возвращает Hammersley16(ScreenProbeRayDirectionFrameIndex % 8, 8, RandomSeed)
19   Ветка препроцессора — #else
20     Возвращает float2(0.5, 0.5)
```

<a id="sym-923825"></a>

## IsTraceMoving

Shaders/Private/Lumen/LumenScreenProbeTracingCommon.ush, строка 28 · function

```
bool IsTraceMoving(float3 ProbeWorldPosition,float ProbeSceneDepth,uint2 ScreenProbeAtlasCoord,float3 HitWorldPosition,float3 HitWorldVelocity)
```

AST · строки 28–46

```
32 Операция — #define VELOCITY_IS_ACCURATE 0
33 Ветка препроцессора — #if VELOCITY_IS_ACCURATE
34   Объявляет — float3 ProbeWorldVelocity = ScreenProbeWorldVelocity.Load(int3(ScreenProbeAtlasCoord, 0)).xyz;
35   Объявляет — float VelocityDampening = lerp(1, .1f, saturate(ProbeSceneDepth / 10000.0f));
36   Объявляет — float3 ProbeToHit = HitWorldPosition - ProbeWorldPosition;
37   Объявляет — float3 PrevProbeToPrevHit = HitWorldPosition - HitWorldVelocity * VelocityDampening - (ProbeWorldPosition - ProbeWorldVelocity * VelocityDampening);
38   Объявляет — float3 CosAngle = dot(ProbeToHit, PrevProbeToPrevHit) / max(length(ProbeToHit) * length(PrevProbeToPrevHit), .0001f);
39   Объявляет — float CosProbeTraceVelocityAngleThreshold = cos(1.0f * (float)PI / 180.0f);
40   Возвращает CosAngle < CosProbeTraceVelocityAngleThreshold
41   Ветка препроцессора — #else
42     Объявляет — float ProbeWorldSpeed = GetScreenProbeSpeed(ScreenProbeAtlasCoord);
44     Возвращает abs(ProbeWorldSpeed - length(HitWorldVelocity)) / max(ProbeSceneDepth, 100.0f) > RelativeSpeedDifferenceToConsiderLightingMoving
```

<a id="sym-923826"></a>

## EncodeProbeHitDistanceForFiltering

Shaders/Private/Lumen/LumenScreenProbeTracingCommon.ush, строка 48 · function

```
float EncodeProbeHitDistanceForFiltering(float HitDistance)
```

AST · строки 48–52

```
51 Возвращает sqrt(HitDistance / GetProbeMaxHitDistance()) * 254.0f / 255.0f + 1.0f / 255.0f
```

<a id="sym-923827"></a>

## DecodeProbeHitDistanceForFiltering

Shaders/Private/Lumen/LumenScreenProbeTracingCommon.ush, строка 54 · function

```
float DecodeProbeHitDistanceForFiltering(float Encoded)
```

AST · строки 54–58

```
56 Объявляет — float Linear = Encoded * Encoded * GetProbeMaxHitDistance();
57 Возвращает (Linear - 1.0f / 255.0f) * 255.0f / 254.0f
```

<a id="sym-923828"></a>

## PackRayInfo

Shaders/Private/Lumen/LumenScreenProbeTracingCommon.ush, строка 67 · function

```
uint PackRayInfo(uint2 TexelCoord,uint Level)
```

AST · строки 67–71

```
70 Возвращает (TexelCoord.x & 0x3F) | ((TexelCoord.y & 0x3F) << 6) | ((Level & 0xF) << 12)
```

<a id="sym-923829"></a>

## UnpackRayInfo

Shaders/Private/Lumen/LumenScreenProbeTracingCommon.ush, строка 73 · function

```
void UnpackRayInfo(uint RayInfo,out uint2 TexelCoord,out uint Level)
```

AST · строки 73–78

```
75 Записывает в TexelCoord.x значение RayInfo & 0x3F
76 Записывает в TexelCoord.y значение (RayInfo >> 6) & 0x3F
77 Записывает в Level значение (RayInfo >> 12) & 0xF
```

<a id="sym-923830"></a>

## GetProbeTracingUV

Shaders/Private/Lumen/LumenScreenProbeTracingCommon.ush, строка 80 · function

```
void GetProbeTracingUV(uint2 TraceBufferCoord,uint2 TracingTexelCoord,float2 ProbeTexelCenter,float NumSupersamples,out float2 ProbeUV,out float ConeHalfAngle)
```

AST · строки 80–104

```
88 Ветка препроцессора — #if STRUCTURED_IMPORTANCE_SAMPLING
89   Объявляет — uint RayInfo = StructuredImportanceSampledRayInfosForTracing[TraceBufferCoord];
90   Объявляет — uint2 RayTexelCoord;
91   Объявляет — uint RayLevel;
92   Вызывает UnpackRayInfo(RayInfo, RayTexelCoord, RayLevel)
94   Объявляет — uint MipSize = MaxImportanceSamplingOctahedronResolution >> RayLevel;
95   Объявляет — float InvSupersampledMipSize = 1.0f / (MipSize * NumSupersamples);
96   Записывает в ProbeUV значение (RayTexelCoord * NumSupersamples + ProbeTexelCenter) * InvSupersampledMipSize
97   Записывает в ConeHalfAngle значение acosFast(1.0f - 1.0f * InvSupersampledMipSize * InvSupersampledMipSize)
99   Ветка препроцессора — #else
100     Записывает в ProbeUV значение (TracingTexelCoord * NumSupersamples + ProbeTexelCenter) / float(ScreenProbeTracingOctahedronResolution * NumSupersamples)
102     Записывает в ConeHalfAngle значение acosFast(1.0f - 1.0f / (float)(ScreenProbeTracingOctahedronResolution * ScreenProbeTracingOctahedronResolution * NumSupersamples * NumSupersamples))
```

<a id="sym-923831"></a>

## GetTraceBufferCoord

Shaders/Private/Lumen/LumenScreenProbeTracingCommon.ush, строка 106 · function

```
uint2 GetTraceBufferCoord(uint2 ScreenProbeAtlasCoord,uint2 TraceTexelCoord)
```

AST · строки 106–114

```
108 Операция — #define DEINTERLEAVED_TRACE_BUFFER_STORAGE 0
109 Ветка препроцессора — #if DEINTERLEAVED_TRACE_BUFFER_STORAGE
110   Возвращает TraceTexelCoord * ScreenProbeAtlasViewSize + ScreenProbeAtlasCoord
111   Ветка препроцессора — #else
112     Возвращает ScreenProbeAtlasCoord * ScreenProbeTracingOctahedronResolution + TraceTexelCoord
```

<a id="sym-923832"></a>

## ShouldTraceScreenProbeTexel

Shaders/Private/Lumen/LumenScreenProbeTracingCommon.ush, строка 116 · function

```
bool ShouldTraceScreenProbeTexel(uint2 TraceBufferCoord,float ProbeSceneDepth)
```

AST · строки 116–120

```
118 Объявляет — bool bShouldTrace = ProbeSceneDepth > 0.0f;
119 Возвращает bShouldTrace
```

<a id="sym-923833"></a>

## GetScreenProbeTexelRay

Shaders/Private/Lumen/LumenScreenProbeTracingCommon.ush, строка 122 · function

```
void GetScreenProbeTexelRay(uint2 TraceBufferCoord,uint2 TraceTexelCoord,uint2 ScreenTileCoord,float3 TranslatedWorldPosition,inout float3 RayDirection,inout float TraceDistance,inout float ConeHalfAngle)
```

AST · строки 122–135

```
131 Объявляет — float2 ProbeUV;
132 Вызывает GetProbeTracingUV(TraceBufferCoord, TraceTexelCoord, GetProbeTexelCenter(ScreenTileCoord), 1, ProbeUV, ConeHalfAngle)
134 Записывает в RayDirection значение EquiAreaSphericalMapping(ProbeUV)
```

<a id="sym-923834"></a>

## GetScreenProbeNormalForBiasing

Shaders/Private/Lumen/LumenScreenProbeTracingCommon.ush, строка 137 · function

```
float3 GetScreenProbeNormalForBiasing(uint2 ScreenProbeAtlasCoord,float3 RayWorldDirection,out bool bBackfaceRay)
```

AST · строки 137–153

```
139 Записывает в bBackfaceRay значение false
140 Объявляет — float3 SceneNormal = GetScreenProbeNormal(ScreenProbeAtlasCoord);
142 Если (GetScreenProbeIsTwoSidedFoliage(ScreenProbeAtlasCoord))
144   Записывает в bBackfaceRay значение dot(SceneNormal, RayWorldDirection) < 0.0f
146   Если (bBackfaceRay)
148     Обновляет SceneNormal операцией *= с -1
152 Возвращает SceneNormal
```

<a id="sym-923835"></a>

## GetScreenProbeNormalForBiasing

Shaders/Private/Lumen/LumenScreenProbeTracingCommon.ush, строка 155 · function

```
float3 GetScreenProbeNormalForBiasing(uint2 ScreenProbeAtlasCoord,float3 RayWorldDirection)
```

AST · строки 155–159

```
157 Объявляет — bool bBackfaceRay;
158 Возвращает GetScreenProbeNormalForBiasing(ScreenProbeAtlasCoord, RayWorldDirection, bBackfaceRay)
```

<a id="sym-923836"></a>

## WriteTraceHit

Shaders/Private/Lumen/LumenScreenProbeTracingCommon.ush, строка 161 · function

```
void WriteTraceHit(uint2 TraceBufferCoord,float HitDistance,bool bHit,bool bFastMoving,bool bReachedRadianceCache)
```

AST · строки 161–164

```
163 Записывает в RWTraceHit[TraceBufferCoord] значение EncodeProbeRayDistance(HitDistance, bHit, bFastMoving, bReachedRadianceCache)
```

<a id="sym-923837"></a>

## ReadTraceHit

Shaders/Private/Lumen/LumenScreenProbeTracingCommon.ush, строка 166 · function

```
FProbeRayDistance ReadTraceHit(uint2 TraceBufferCoord)
```

Возвращает результат DecodeProbeRayDistance с аргументами TraceHit[TraceBufferCoord].x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает DecodeProbeRayDistance(TraceHit[TraceBufferCoord].x)
```

<a id="sym-923838"></a>

## ReadTraceTexel

Shaders/Private/Lumen/LumenScreenProbeTracingCommon.ush, строка 171 · function

```
void ReadTraceTexel(uint DispatchThreadId,out uint ScreenProbeIndex,out uint2 TraceTexelCoord)
```

Передаёт управление DecodeScreenProbeTraceTexel с аргументами CompactedTraceTexelData[DispatchThreadId], ScreenProbeIndex, TraceTexelCoord. Сам вызов записан как отдельная инструкция.

AST · строки 171–174

```
173 Вызывает DecodeScreenProbeTraceTexel(CompactedTraceTexelData[DispatchThreadId], ScreenProbeIndex, TraceTexelCoord)
```

<a id="sym-923839"></a>

## BuildRotationMatrix

Shaders/Private/Lumen/LumenScreenSpaceBentNormal.usf, строка 24 · function

```
float3x3 BuildRotationMatrix(float3 FromDirection,float3 ToDirection)
```

AST · строки 24–56

```
26 Объявляет — const float e = dot(FromDirection, ToDirection);
27 Объявляет — const float f = abs(e);
29 Если (f > float(1.0f - 0.0003f))
31   Возвращает float3x3(1, 0, 0, 0, 1, 0, 0, 0, 1)
34 Объявляет — const float3 v = cross(FromDirection, ToDirection);
35 Объявляет — const float h = (1.0) / (1.0 + e);
36 Объявляет — const float hvx = h * v.x;
37 Объявляет — const float hvz = h * v.z;
38 Объявляет — const float hvxy = hvx * v.y;
39 Объявляет — const float hvxz = hvx * v.z;
40 Объявляет — const float hvyz = hvz * v.y;
42 Объявляет — float3x3 mtx;
43 Записывает в mtx[0][0] значение e + hvx * v.x
44 Записывает в mtx[0][1] значение hvxy - v.z
45 Записывает в mtx[0][2] значение hvxz + v.y
47 Записывает в mtx[1][0] значение hvxy + v.z
48 Записывает в mtx[1][1] значение e + h * v.y * v.y
49 Записывает в mtx[1][2] значение hvyz - v.x
51 Записывает в mtx[2][0] значение hvxz - v.y
52 Записывает в mtx[2][1] значение hvyz + v.x
53 Записывает в mtx[2][2] значение e + hvz * v.z
55 Возвращает mtx
```

<a id="sym-923840"></a>

## GetOccludedBitmaskFromHorizonAngles

Shaders/Private/Lumen/LumenScreenSpaceBentNormal.usf, строка 62 · function

```
uint GetOccludedBitmaskFromHorizonAngles(inout FShaderPrintContext Context,float MinHorizon,float MaxHorizon)
```

AST · строки 62–70

```
64 Объявляет — uint StartHorizonInt = MinHorizon * BITMASK_SECTOR_COUNT;
66 Объявляет — uint AngleHorizonInt = ceil((MaxHorizon - MinHorizon) * BITMASK_SECTOR_COUNT);
67 Объявляет — uint AngleHorizonBitfield = AngleHorizonInt > 0u ? (0xFFFFFFFFu >> (BITMASK_SECTOR_COUNT - AngleHorizonInt)) : 0u;
68 Объявляет — uint StepOccludedBitmask = AngleHorizonBitfield << StartHorizonInt;
69 Возвращает StepOccludedBitmask
```

<a id="sym-923841"></a>

## SampleSceneColor

Shaders/Private/Lumen/LumenScreenSpaceBentNormal.usf, строка 77 · function

```
float3 SampleSceneColor(float3 HitUVz)
```

AST · строки 77–129

```
79 Объявляет — float3 Lighting = 0;
82 Операция — #define USE_SCENE_COLOR_HISTORY 1
83 Ветка препроцессора — #if USE_SCENE_COLOR_HISTORY
84   Объявляет — float2 HitScreenUV = HitUVz.xy;
85   Объявляет — float2 HitScreenPosition = (HitUVz.xy - View.ScreenPositionScaleBias.wz) / View.ScreenPositionScaleBias.xy;
86   Объявляет — float HitDeviceZ = HitUVz.z;
88   Объявляет — float3 HitHistoryScreenPosition = GetHistoryScreenPosition(HitScreenPosition, HitScreenUV, HitDeviceZ);
90   Объявляет — float Vignette = min(ComputeHitVignetteFromScreenPos(HitScreenPosition), ComputeHitVignetteFromScreenPos(HitHistoryScreenPosition.xy));
91   Объявляет — float Noise = InterleavedGradientNoise(HitUVz.xy * View.BufferSizeAndInvSize.xy, ScreenProbeGatherStateFrameIndex % 8);
93   Объявляет — bool bHit = true;
96   Если (Vignette < Noise)
98     Записывает в bHit значение false
101   Если (bHit)
104     Объявляет — float PrevDeviceZ = HitHistoryScreenPosition.z;
107     Объявляет — float2 HitHistoryScreenUVForDepth = HitHistoryScreenPosition.xy * PrevScreenPositionScaleBiasForDepth.xy + PrevScreenPositionScaleBiasForDepth.zw;
108     Объявляет — float HistoryDeviceZ = Texture2DSampleLevel(HistorySceneDepth, GlobalPointClampedSampler, HitHistoryScreenUVForDepth, 0).x;
110     Записывает в bHit значение abs(HistoryDeviceZ - PrevDeviceZ) < HistoryDepthTestRelativeThickness * lerp(.5f, 2.0f, Noise)
113   Если (bHit)
115     Объявляет — float2 HitHistoryScreenUV = HitHistoryScreenPosition.xy * PrevScreenPositionScaleBias.xy + PrevScreenPositionScaleBias.zw;
116     Записывает в HitHistoryScreenUV значение clamp(HitHistoryScreenUV, PrevSceneColorBilinearUVMin, PrevSceneColorBilinearUVMax)
117     Записывает в Lighting значение SampleScreenColor(PrevSceneColorTexture, GlobalPointClampedSampler, HitHistoryScreenUV).xyz * PrevSceneColorPreExposureCorrection
119   Ветка препроцессора — #else
120     Записывает в Lighting значение Texture2DSampleLevel(SceneTexturesStruct.SceneColorTexture, GlobalPointClampedSampler, HitUVz.xy, 0).xyz
123 Объявляет — float MaxLighting = max3(Lighting.x, Lighting.y, Lighting.z);
124 Если (MaxLighting > MaxRayIntensity)
126   Обновляет Lighting операцией *= с MaxRayIntensity / MaxLighting
128 Возвращает Lighting
```

<a id="sym-923842"></a>

## SampleSceneDepth

Shaders/Private/Lumen/LumenScreenSpaceBentNormal.usf, строка 131 · function

```
float SampleSceneDepth(float2 ScreenUV)
```

AST · строки 131–140

```
133 Ветка препроцессора — #if HORIZON_SEARCH_USE_HZB
134   Объявляет — float2 HZBUV = (ScreenUV - HZBUVToScreenUVScaleBias.zw) / HZBUVToScreenUVScaleBias.xy;
135   Объявляет — float DeviceHZB = FurthestHZBTexture.SampleLevel(GlobalPointClampedSampler, HZBUV, 0.0).x;
136   Возвращает ConvertFromDeviceZ(DeviceHZB)
137   Ветка препроцессора — #else
138     Возвращает CalcSceneDepth(ScreenUV)
```

<a id="sym-923843"></a>

## UpdateOccludedBitmaskForStep

Shaders/Private/Lumen/LumenScreenSpaceBentNormal.usf, строка 142 · function

```
void UpdateOccludedBitmaskForStep(inout FShaderPrintContext Context,float2 SampleScreenPos,float3 ViewSpacePosition,float3 ViewVector,float3 ViewNormal,float SampleThickness,float InvForegroundDistance,float SamplingDirection,float NormalAngle,bool bUpdateAO,float FadeForGI,inout uint OccludedBitmask,inout uint OccludedBitmaskForGI,inout float3 Lighting)
```

AST · строки 142–205

```
158 Объявляет — float2 SampleScreenPosUV = SampleScreenPos * View.ScreenPositionScaleBias.xy + View.ScreenPositionScaleBias.wz;
159 Объявляет — float SampleDepth = SampleSceneDepth(SampleScreenPosUV);
160 Объявляет — float3 SampleViewPos = ScreenToViewPos(SampleScreenPosUV, SampleDepth);
161 Объявляет — float3 SampleDelta = SampleViewPos - ViewSpacePosition;
162 Объявляет — float3 SampleDeltaBackface = SampleDelta - ViewVector * SampleThickness;
163 Объявляет — float3 ToSample = normalize(SampleDelta);
165 Объявляет — float2 HorizonAngles = acosFast(float2(dot(ToSample, ViewVector), dot(normalize(SampleDeltaBackface), ViewVector)));
166 Записывает в HorizonAngles значение saturate((SamplingDirection * -HorizonAngles + NormalAngle + .5f * PI) / PI)
167 Записывает в HorizonAngles значение select(SamplingDirection > 0, HorizonAngles.yx, HorizonAngles.xy)
169 Объявляет — uint StepOccludedBitmask = GetOccludedBitmaskFromHorizonAngles(Context, HorizonAngles.x, HorizonAngles.y);
171 Ветка препроцессора — #if SHORT_RANGE_GI
172   Объявляет — float LightingVisibility = (float)countbits(StepOccludedBitmask & ~OccludedBitmaskForGI) / (float)BITMASK_SECTOR_COUNT * saturate(dot(ViewNormal, ToSample)) // Fade out lighting from samples that are in front of the search area * (1.0f - saturate(abs(SampleDelta.z) * InvForegroundDistance * 2.0f - 1.0f));
177   Если (LightingVisibility > 0.0f)
179     Объявляет — float3 SampleViewNormal = ViewNormal;
181     Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1
182       Объявляет — const uint2 PixelPos = SampleScreenPosUV.xy * View.BufferSizeAndInvSize.xy - View.ViewRectMin.xy;
183       Объявляет — float3 SampleWorldNormal = SubstrateUnpackTopLayerData(Substrate.TopLayerTexture.Load(uint3(PixelPos, 0))).WorldNormal;
184       Ветка препроцессора — #elif SUBSTRATE_GBUFFER_FORMAT==0 || SUBSTRATE_ENABLED==0
185         Объявляет — float3 SampleWorldNormal = DecodeNormal(Texture2DSampleLevel(GBufferATexture, GlobalPointClampedSampler, SampleScreenPosUV, 0).xyz);
187     Записывает в SampleViewNormal значение mul(float4(SampleWorldNormal, 0), View.TranslatedWorldToView).xyz
189     Объявляет — float NormalCos = saturate(dot(SampleViewNormal, -ToSample));
191     Если (NormalCos > 0.0f)
193       Объявляет — float3 SceneColor = SampleSceneColor(float3(SampleScreenPosUV, ConvertToDeviceZ(SampleDepth)));
194       Обновляет Lighting операцией += с SceneColor * (NormalCos * LightingVisibility * FadeForGI)
198   Обновляет OccludedBitmaskForGI операцией |= с StepOccludedBitmask
201 Если (bUpdateAO)
203   Обновляет OccludedBitmask операцией |= с StepOccludedBitmask
```

<a id="sym-923844"></a>

## UpdateOccludedHorizonForStep

Shaders/Private/Lumen/LumenScreenSpaceBentNormal.usf, строка 210 · function

```
void UpdateOccludedHorizonForStep(inout FShaderPrintContext Context,float2 SampleScreenPos,float3 ViewSpacePosition,float3 ViewVector,float3 ViewNormal,float InvForegroundDistance,float LowHorizonCos,bool bUpdateAO,float FadeForGI,inout float HorizonCos,inout float HorizonCosForGI,inout float3 Lighting)
```

AST · строки 210–274

```
224 Объявляет — float2 SampleScreenPosUV = SampleScreenPos * View.ScreenPositionScaleBias.xy + View.ScreenPositionScaleBias.wz;
225 Объявляет — float SampleDepth = SampleSceneDepth(SampleScreenPosUV);
226 Объявляет — float3 SampleViewPos = ScreenToViewPos(SampleScreenPosUV, SampleDepth);
227 Объявляет — float3 SampleDelta = SampleViewPos - ViewSpacePosition;
229 Объявляет — float SampleDist = length(SampleDelta);
230 Объявляет — float3 ToSample = SampleDelta / SampleDist;
232 Объявляет — float NewHorizonCos = dot(ToSample, ViewVector);
234 Ветка препроцессора — #if SHORT_RANGE_GI
235   Если (NewHorizonCos > HorizonCosForGI)
237     Объявляет — float2 HorizonAngles = acosFast(float2(NewHorizonCos, HorizonCosForGI));
238     Объявляет — float LightingVisibility = abs(HorizonAngles.x - HorizonAngles.y) / PI * saturate(dot(ViewNormal, ToSample)) // Fade out lighting from samples that are in front of the search area * (1.0f - saturate(abs(SampleDelta.z) * InvForegroundDistance * 2.0f - 1.0f));
243     Если (LightingVisibility > 0.0f)
245       Объявляет — float3 SampleViewNormal = ViewNormal;
247       Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1
248         Объявляет — const uint2 PixelPos = SampleScreenPosUV.xy * View.BufferSizeAndInvSize.xy - View.ViewRectMin.xy;
249         Объявляет — float3 SampleWorldNormal = SubstrateUnpackTopLayerData(Substrate.TopLayerTexture.Load(uint3(PixelPos, 0))).WorldNormal;
250         Ветка препроцессора — #elif SUBSTRATE_GBUFFER_FORMAT==0 || SUBSTRATE_ENABLED==0
251           Объявляет — float3 SampleWorldNormal = DecodeNormal(Texture2DSampleLevel(GBufferATexture, GlobalPointClampedSampler, SampleScreenPosUV, 0).xyz);
253       Записывает в SampleViewNormal значение mul(float4(SampleWorldNormal, 0), View.TranslatedWorldToView).xyz
255       Объявляет — float NormalCos = saturate(dot(SampleViewNormal, -ToSample));
257       Если (NormalCos > 0.0f)
259         Объявляет — float3 SceneColor = SampleSceneColor(float3(SampleScreenPosUV, ConvertToDeviceZ(SampleDepth)));
260         Обновляет Lighting операцией += с SceneColor * (NormalCos * LightingVisibility * FadeForGI)
265   Записывает в HorizonCosForGI значение max(HorizonCosForGI, NewHorizonCos)
268 Если (bUpdateAO)
271   Записывает в NewHorizonCos значение lerp(NewHorizonCos, LowHorizonCos, saturate(pow(abs(SampleDelta.z) * InvForegroundDistance, ForegroundSampleRejectPower)))
272   Записывает в HorizonCos значение max(HorizonCos, NewHorizonCos)
```

<a id="sym-923845"></a>

## CalculateAOHorizonSearch

Shaders/Private/Lumen/LumenScreenSpaceBentNormal.usf, строка 280 · function

```
void CalculateAOHorizonSearch(FLumenMaterialCoord Coord,float SceneDepth,float3 WorldNormal,out float OutAO,out float3 OutBentNormal,out float3 OutLighting)
```

AST · строки 280–481

```
288 Объявляет — const float2 ScreenUV = (Coord.SvPosition + 0.5f) * View.BufferSizeAndInvSize.zw;
289 Объявляет — float2 ScreenPos = (ScreenUV - View.ScreenPositionScaleBias.wz) / View.ScreenPositionScaleBias.xy;
292 Объявляет — float InvForegroundDistance = 1.0f / (SceneDepth * ForegroundSampleRejectDistanceFraction);
294 Объявляет — float SampleThickness = SceneDepth * ForegroundSampleRejectDistanceFraction * .5f;
296 Объявляет — float3 ViewSpacePosition = ScreenToViewPos(ScreenUV, SceneDepth);
297 Объявляет — float DistanceToCamera = length(ViewSpacePosition);
299 Объявляет — float3 ViewVector = -ViewSpacePosition / DistanceToCamera;
300 Объявляет — float3 ViewNormal = mul(float4(WorldNormal, 0), View.TranslatedWorldToView).xyz;
302 Объявляет — FShaderPrintContext Context = InitShaderPrintContext(all(Coord.SvPosition == int2(floor(View.CursorPosition * View.ViewResolutionFraction))), uint2(50, 100));
303 Ветка препроцессора — #if 0
304   Объявляет — int2 DebugViewportCoord = floor(ScreenPosToViewportUV(ScreenPos) * View.ViewSizeAndInvSize.xy);
305   Вызывает Print(Context, TEXT("ShortRangeAO Pixel: "))
306   Вызывает Print(Context, DebugViewportCoord.x)
307   Вызывает Print(Context, DebugViewportCoord.y)
308   Вызывает Newline(Context)
311 Объявляет — float2 UniformRandom = BlueNoiseVec2(Coord.SvPosition, ScreenProbeGatherStateFrameIndex);
312 Объявляет — float2 ViewportUVToBufferUVScale = View.ViewSizeAndInvSize.xy * View.BufferSizeAndInvSize.zw;
314 Объявляет — float Visibility = 0;
315 Объявляет — float3 ViewBentNormal = 0;
316 Объявляет — float3 Lighting = 0;
317 Объявляет — float Correction = 0;
319 Объявляет — float EffectiveSliceCount = SliceCount;
322 Цикл — for (float SliceIndex = 0; SliceIndex < EffectiveSliceCount; SliceIndex++)
324   Объявляет — float SliceFraction = (SliceIndex + UniformRandom.x) / EffectiveSliceCount;
325   Объявляет — float Phi = SliceFraction * PI;
326   Объявляет — float CosPhi = cos(Phi);
327   Объявляет — float SinPhi = sin(Phi);
328   Объявляет — float3 SliceDirection = float3(CosPhi, SinPhi, 0);
330   Объявляет — float3 OrthogonalSliceDirection = SliceDirection - dot(SliceDirection, ViewVector) * ViewVector;
331   Объявляет — float3 AxisVector = normalize( cross(OrthogonalSliceDirection, ViewVector) );
332   Объявляет — float3 ProjectedNormal = ViewNormal - AxisVector * dot(ViewNormal, AxisVector);
333   Объявляет — float SignNorm = sign(dot(OrthogonalSliceDirection, ProjectedNormal));
334   Объявляет — float ProjectedNormalLength = length(ProjectedNormal);
335   Объявляет — float CosNormal = (float)saturate(dot(ProjectedNormal, ViewVector) / ProjectedNormalLength);
336   Объявляет — float NormalAngle = SignNorm * acosFast(CosNormal);
337   Объявляет — float SinNormal = sin(NormalAngle);
339   Объявляет — float StepsPerSlice = SHORT_RANGE_GI ? StepsPerSliceForGI : StepsPerSliceForAO;
340   Объявляет — float FadeMulForGI = 5.0f / MaxScreenFractionForGI;
341   Объявляет — float FadeAddForGI = -4.0f;
343   Объявляет — float LowHorizonCos0 = cos(NormalAngle + .5f * PI);
344   Объявляет — float LowHorizonCos1 = cos(NormalAngle - .5f * PI);
346   Объявляет — float HorizonCos0 = LowHorizonCos0;
347   Объявляет — float HorizonCos1 = LowHorizonCos1;
348   Объявляет — float HorizonCos0ForGI = LowHorizonCos0;
349   Объявляет — float HorizonCos1ForGI = LowHorizonCos1;
350   Объявляет — uint OccludedBitmask = 0;
351   Объявляет — uint OccludedBitmaskForGI = 0;
353   Цикл — for (float StepIndex = 0; StepIndex < StepsPerSlice; StepIndex++)
355     Объявляет — float StepFraction = (StepIndex + UniformRandom.y) / StepsPerSliceForAO;
358     Объявляет — float2 StepRadius = StepFraction * StepFraction * MaxScreenFractionForAO;
361     Объявляет — bool bUpdateAO = SHORT_RANGE_GI ? StepIndex < StepsPerSliceForAO : true;
363     Объявляет — float2 SampleOffset = 2.0f * (StepRadius + View.ViewSizeAndInvSize.zw) * SliceDirection.xy;
365     Объявляет — float2 SampleScreenPos0 = ScreenPos + SampleOffset;
366     Объявляет — float FadeForGI = 1.0f - saturate(StepRadius.x * FadeMulForGI + FadeAddForGI);
368     Если (all(SampleScreenPos0 > -1) && all(SampleScreenPos0 < 1))
370       Ветка препроцессора — #if HORIZON_SEARCH_VISIBILITY_BITMASK
371         Вызывает UpdateOccludedBitmaskForStep(Context, SampleScreenPos0, ViewSpacePosition, ViewVector, ViewNormal, SampleThickness, InvForegroundDistance, 1.0f, NormalAngle, bUpdateAO, FadeForGI, OccludedBitmask, OccludedBitmaskForGI, Lighting)
372         Ветка препроцессора — #else
373           Вызывает UpdateOccludedHorizonForStep(Context, SampleScreenPos0, ViewSpacePosition, ViewVector, ViewNormal, InvForegroundDistance, LowHorizonCos0, bUpdateAO, FadeForGI, HorizonCos0, HorizonCos0ForGI, Lighting)
377     Объявляет — float2 SampleScreenPos1 = ScreenPos - SampleOffset;
379     Если (all(SampleScreenPos1 > -1) && all(SampleScreenPos1 < 1))
381       Ветка препроцессора — #if HORIZON_SEARCH_VISIBILITY_BITMASK
382         Вызывает UpdateOccludedBitmaskForStep(Context, SampleScreenPos1, ViewSpacePosition, ViewVector, ViewNormal, SampleThickness, InvForegroundDistance, -1.0f, NormalAngle, bUpdateAO, FadeForGI, OccludedBitmask, OccludedBitmaskForGI, Lighting)
383         Ветка препроцессора — #else
384           Вызывает UpdateOccludedHorizonForStep(Context, SampleScreenPos1, ViewSpacePosition, ViewVector, ViewNormal, InvForegroundDistance, LowHorizonCos1, bUpdateAO, FadeForGI, HorizonCos1, HorizonCos1ForGI, Lighting)
389   Объявляет — float SliceVisibility;
391   Ветка препроцессора — #if HORIZON_SEARCH_VISIBILITY_BITMASK
392     Записывает в SliceVisibility значение 1.0f - (float)countbits(OccludedBitmask) / (float)BITMASK_SECTOR_COUNT
393     Ветка препроцессора — #if OUTPUT_BENT_NORMAL
395       Записывает в ViewBentNormal значение float3(1, 0, 0)
397     Ветка препроцессора — #else
398       Объявляет — float H0 = -acosFast(HorizonCos1);
399       Объявляет — float H1 = acosFast(HorizonCos0);
402       Объявляет — float IntegralArc0 = (CosNormal + 2 * H0 * SinNormal - cos(2 * H0 - NormalAngle)) / 4.0f;
403       Объявляет — float IntegralArc1 = (CosNormal + 2 * H1 * SinNormal - cos(2 * H1 - NormalAngle)) / 4.0f;
404       Записывает в SliceVisibility значение ProjectedNormalLength * (IntegralArc0 + IntegralArc1)
406       Ветка препроцессора — #if OUTPUT_BENT_NORMAL
408         Объявляет — float t0 = (6 * sin(H0 - NormalAngle) - sin(3 * H0 - NormalAngle) + 6 * sin(H1 - NormalAngle) - sin(3 * H1 - NormalAngle) + 16 * SinNormal - 3 * (sin(H0 + NormalAngle) + sin(H1 + NormalAngle))) / 12.0f;
409         Объявляет — float t1 = (-cos(3 * H0 - NormalAngle) - cos(3 * H1 - NormalAngle) + 8 * cos(NormalAngle) - 3 * (cos(H0 + NormalAngle) + cos(H1 + NormalAngle))) / 12.0f;
410         Объявляет — float3 LocalBentNormal = float3(SliceDirection.x * t0, SliceDirection.y * t0, -t1);
411         Записывает в LocalBentNormal значение mul(BuildRotationMatrix(float3(0, 0, -1), ViewVector), LocalBentNormal) * ProjectedNormalLength
412         Обновляет ViewBentNormal операцией += с LocalBentNormal
416   Обновляет Visibility операцией += с SliceVisibility
419   Обновляет Correction операцией += с ProjectedNormalLength * (NormalAngle * SinNormal + CosNormal)
422 Ветка препроцессора — #if HORIZON_SEARCH_VISIBILITY_BITMASK
423   Записывает в Visibility значение max(Visibility / EffectiveSliceCount, 0.03f)
424   Ветка препроцессора — #else
425     Записывает в Visibility значение max(Visibility / Correction, 0.03f)
428 Ветка препроцессора — #if USE_HAIRSTRANDS_VOXEL
429   Если (VirtualVoxel.NodeDescCount > 0)
431     Объявляет — uint NumPixelSamples = NUM_PIXEL_RAYS;
433     Объявляет — float3 TranslatedWorldPosition = GetTranslatedWorldPositionFromScreenUV(ScreenUV, SceneDepth);
434     Объявляет — float TraceDistance = MaxScreenFractionForAO.x * 2.0 * GetScreenRayLengthMultiplierForProjectionType(SceneDepth).x;
435     Объявляет — float3x3 TangentBasis = GetTangentBasis(WorldNormal);
436     Объявляет — float HairVisibility = 1.0f;
438     Цикл — for (uint PixelRayIndex = 0; PixelRayIndex < NumPixelSamples; PixelRayIndex++)
440       Объявляет — float2 UniformRandom = BlueNoiseVec2(Coord.SvPosition, (ScreenProbeGatherStateFrameIndex * NumPixelSamples + PixelRayIndex));
443       Объявляет — float4 HemisphereSample = CosineSampleHemisphere(UniformRandom);
444       Объявляет — float3 RayDirection = mul(HemisphereSample.xyz, TangentBasis);
445       Объявляет — uint2 NoiseCoord = Coord.SvPosition * uint2(NumPixelSamples, 1) + uint2(PixelRayIndex, 0);
447       Объявляет — bool bHairHit;
448       Объявляет — float HairTransparency;
449       Объявляет — float HairHitT;
451       Вызывает TraceHairVoxels( NoiseCoord, SceneDepth, TranslatedWorldPosition, RayDirection, TraceDistance, false, bHairHit, HairTransparency, HairHitT)
462       Если (bHairHit && HairHitT < TraceDistance)
464         Обновляет HairVisibility операцией -= с 1.0f / (float)NumPixelSamples
468     Обновляет Visibility операцией *= с HairVisibility
472 Ветка препроцессора — #if OUTPUT_BENT_NORMAL
474   Записывает в OutBentNormal значение mul(normalize(ViewBentNormal), (float3x3)View.ViewToTranslatedWorld) * Visibility
475   Ветка препроцессора — #else
476     Записывает в OutBentNormal значение 0
479 Записывает в OutAO значение Visibility
480 Записывает в OutLighting значение Lighting * (PI / EffectiveSliceCount)
```

<a id="sym-923846"></a>

## CalculateAOStochasticHemisphere

Shaders/Private/Lumen/LumenScreenSpaceBentNormal.usf, строка 485 · function

```
void CalculateAOStochasticHemisphere(float2 ScreenUV,FLumenMaterialCoord Coord,float SceneDepth,float3 TranslatedWorldPosition,float3 WorldNormal,float TraceDistance,out float OutAO,out float3 OutBentNormal)
```

AST с фрагментами · строки 485–627

```
495 Объявляет — float3x3 TangentBasis = GetTangentBasis(WorldNormal);
496 Объявляет — float DepthThresholdScale = GetScreenTraceDepthThresholdScale(ScreenUV);
497 Объявляет — uint NumPixelSamples = NUM_PIXEL_RAYS;
499 Объявляет — float3 UnoccludedSum = 0;
500 Записывает в OutBentNormal значение 0
501 Записывает в OutAO значение 0.0f
503 Объявляет — UNROLL for (uint PixelRayIndex = 0;
504 Операция — PixelRayIndex < NumPixelSamples
504 Фрагмент с неоднозначным синтаксисом — PixelRayIndex++)
506 Объявляет — float2 UniformRandom = BlueNoiseVec2(Coord.SvPosition, (ScreenProbeGatherStateFrameIndex * NumPixelSamples + PixelRayIndex));
509 Объявляет — float4 HemisphereSample = CosineSampleHemisphere(UniformRandom);
510 Объявляет — float3 RayDirection = mul(HemisphereSample.xyz, TangentBasis);
511 Объявляет — float DirectionVisible = 1;
513 Операция — #define TRACE_SCREEN 1
514 Ветка препроцессора — #if TRACE_SCREEN
516   Объявляет — uint NumSteps = 4;
517   Объявляет — float StartMipLevel = 0;
519   Объявляет — uint2 NoiseCoord = Coord.SvPosition * uint2(NumPixelSamples, 1) + uint2(PixelRayIndex, 0);
520   Объявляет — float StepOffset = InterleavedGradientNoise(NoiseCoord + 0.5f, 0.0f);
522   Объявляет — float RayRoughness = .2f;
524   Объявляет — FSSRTCastingSettings CastSettings = CreateDefaultCastSettings();
525   Записывает в CastSettings.bStopWhenUncertain значение true
527   Объявляет — bool bHit = false;
528   Объявляет — float Level;
529   Объявляет — float3 HitUVz;
530   Объявляет — bool bRayWasClipped;
532   Объявляет — FSSRTRay Ray = InitScreenSpaceRayFromWorldSpace( TranslatedWorldPosition, RayDirection, /* WorldTMax = */ TraceDistance, /* SceneDepth = */ SceneDepth, /* SlopeCompareToleranceScale */ SlopeCompareToleranceScale * DepthThresholdScale * (float)NumSteps * View.ProjectionDepthThicknessScale, /* bExtendRayToScreenBorder = */ false, /* out */ bRayWasClipped);
540   Объявляет — bool bUncertain;
541   Объявляет — float3 DebugOutput;
543   Вызывает CastScreenSpaceRay( FurthestHZBTexture, FurthestHZBTextureSampler, StartMipLevel, CastSettings, Ray, RayRoughness, NumSteps, StepOffset - .9f, HZBUvFactorAndInvFactor, false, /* out */ DebugOutput, /* out */ HitUVz, /* out */ Level, /* out */ bHit, /* out */ bUncertain)
555   Ветка препроцессора — #if USE_HAIRSTRANDS_SCREEN
556     Если (!bHit)
558       Объявляет — float3 Hair_DebugOutput;
559       Объявляет — float3 Hair_HitUVz;
560       Объявляет — float Hair_Level;
561       Объявляет — bool Hair_bHit = false;
562       Объявляет — bool Hair_bUncertain = bUncertain;
564       Вызывает CastScreenSpaceRay( HairStrands.HairOnlyDepthFurthestHZBTexture, FurthestHZBTextureSampler, StartMipLevel, CastSettings, Ray, RayRoughness, NumSteps, StepOffset, HZBUvFactorAndInvFactor, false, /* out */ Hair_DebugOutput, /* out */ Hair_HitUVz, /* out */ Hair_Level, /* out */ Hair_bHit, /* out */ Hair_bUncertain)
576       Если (Hair_bHit && !Hair_bUncertain)
578         Записывает в DebugOutput значение Hair_DebugOutput
579         Записывает в HitUVz значение Hair_HitUVz
580         Записывает в bHit значение Hair_bHit
581         Записывает в bUncertain значение Hair_bUncertain
586   Записывает в bHit значение bHit && !bUncertain
588   Ветка препроцессора — #if USE_HAIRSTRANDS_VOXEL
589     Если (!bHit)
591       Объявляет — bool bHairHit;
592       Объявляет — float HairTransparency;
593       Объявляет — float HairHitT;
595       Вызывает TraceHairVoxels( NoiseCoord, SceneDepth, TranslatedWorldPosition, RayDirection, TraceDistance, false, bHairHit, HairTransparency, HairHitT)
606       Записывает в bHit значение bHairHit && HairHitT < TraceDistance
610   Записывает в DirectionVisible значение bHit ? 0.0f : 1.0f
614 Обновляет UnoccludedSum операцией += с RayDirection
615 Обновляет OutBentNormal операцией += с RayDirection * DirectionVisible
616 Обновляет OutAO операцией += с DirectionVisible
619 Обновляет OutAO операцией /= с NumPixelSamples
621 Объявляет — float NormalizeFactor = length(OutBentNormal);
623 Если (NormalizeFactor > 0)
625   Записывает в OutBentNormal значение OutBentNormal * (OutAO / NormalizeFactor)
```

<a id="sym-923847"></a>

## CalculateAOHorizonSearch

Shaders/Private/Lumen/LumenScreenSpaceBentNormal.usf, строка 682 · prototype

```
CalculateAOHorizonSearch(Coord,SceneDepth,WorldNormal,AmbientOcclusion,BentNormal,Lighting)
```

Вхождение вызова · строки 682–682

```
682 В теле другой функции вызывается CalculateAOHorizonSearch(Coord, SceneDepth, WorldNormal, AmbientOcclusion, BentNormal, Lighting). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923848"></a>

## IrradianceBounce0Rescale

Shaders/Private/Lumen/LumenScreenSpaceBentNormal.ush, строка 5 · function

```
float IrradianceBounce0Rescale(float AO)
```

AST · строки 5–8

```
7 Возвращает AO * (1 + (1 - AO) / (2 * sqrt(sqrt(1 - AO))))
```

<a id="sym-923849"></a>

## IrradianceBounce1Rescale

Shaders/Private/Lumen/LumenScreenSpaceBentNormal.ush, строка 10 · function

```
float IrradianceBounce1Rescale(float AO)
```

AST · строки 10–15

```
12 Объявляет — float A = 27.576937094210385f;
13 Объявляет — float B = 3.3364392003423804f;
14 Возвращает A * AO * pow(1 - AO, 1.5f) * exp(-B * sqrt(sqrt(AO)))
```

<a id="sym-923850"></a>

## DistantIlluminationRescale

Shaders/Private/Lumen/LumenScreenSpaceBentNormal.ush, строка 19 · function

```
float3 DistantIlluminationRescale(float3 DiffuseColor,float AO)
```

AST · строки 19–26

```
21 Объявляет — float F0 = IrradianceBounce0Rescale(min(AO, .999f));
22 Объявляет — float F1 = IrradianceBounce1Rescale(min(AO, .999f));
23 Объявляет — float Tau = 1 - F1 / max(1 - F0, 0.00001f);
25 Возвращает F0 + DiffuseColor / max(1 - DiffuseColor * Tau, 0.00001f) * F1
```

<a id="sym-923851"></a>

## ApproximateConeConeIntersection

Shaders/Private/Lumen/LumenScreenSpaceBentNormal.ush, строка 28 · function

```
float ApproximateConeConeIntersection(float ArcLength0,float ArcLength1,float AngleBetweenCones)
```

AST · строки 28–38

```
30 Объявляет — float AngleDifference = abs(ArcLength0 - ArcLength1);
32 Объявляет — float Intersection = smoothstep( 0, 1.0, 1.0 - saturate((AngleBetweenCones - AngleDifference) / (ArcLength0 + ArcLength1 - AngleDifference)));
37 Возвращает Intersection
```

<a id="sym-923852"></a>

## CalculateSpecularOcclusion

Shaders/Private/Lumen/LumenScreenSpaceBentNormal.ush, строка 40 · function

```
float CalculateSpecularOcclusion(float3 N,float Roughness,float AO,float3 V,float3 BentNormalOcclusion)
```

AST · строки 40–51

```
42 Объявляет — float ReflectionConeAngle = max(Roughness, .1f) * PI;
43 Объявляет — float UnoccludedAngle = AO * PI;
44 Объявляет — float3 ReflectionVector = reflect(-V, N);
45 Объявляет — float AngleBetween = acosFast(clamp(dot(BentNormalOcclusion, ReflectionVector) / max(AO, .001f), -1, 1));
46 Объявляет — float SpecularOcclusion = ApproximateConeConeIntersection(ReflectionConeAngle, UnoccludedAngle, AngleBetween);
49 Записывает в SpecularOcclusion значение lerp(0, SpecularOcclusion, saturate((UnoccludedAngle - .1f) / .2f))
50 Возвращает SpecularOcclusion
```

<a id="sym-923853"></a>

## PackScreenBentNormal

Shaders/Private/Lumen/LumenScreenSpaceBentNormal.ush, строка 53 · function

```
uint PackScreenBentNormal(float3 BentNormal)
```

Возвращает результат PackRGB111110 с аргументами BentNormal * 0.5f + 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает PackRGB111110(BentNormal * 0.5f + 0.5f)
```

<a id="sym-923854"></a>

## UnpackScreenBentNormal

Shaders/Private/Lumen/LumenScreenSpaceBentNormal.ush, строка 58 · function

```
float3 UnpackScreenBentNormal(uint PackedBentNormal)
```

AST · строки 58–61

```
60 Возвращает UnpackRGB111110(PackedBentNormal) * 2.0f - 1.0f
```

<a id="sym-923855"></a>

## ApplyScreenSpaceRayBias

Shaders/Private/Lumen/LumenScreenTracing.ush, строка 17 · function

```
void ApplyScreenSpaceRayBias(inout float3 TranslatedWorldPosition,float3 SceneWorldNormal,float2 ScreenUV,float SceneDepth)
```

AST · строки 17–26

```
19 Объявляет — float2 CornerScreenUV = ScreenUV + 0.5 * View.BufferSizeAndInvSize.zw;
20 Объявляет — float2 CornerScreenPosition = (CornerScreenUV - View.ScreenPositionScaleBias.wz) / View.ScreenPositionScaleBias.xy;
21 Объявляет — float3 CornerTranslatedWorldPosition = mul(float4(GetScreenPositionForProjectionType(CornerScreenPosition, SceneDepth), SceneDepth, 1), View.ScreenToTranslatedWorld).xyz;
24 Объявляет — float NormalBias = abs(dot(CornerTranslatedWorldPosition - TranslatedWorldPosition, SceneWorldNormal)) * 2.0;
25 Обновляет TranslatedWorldPosition операцией += с NormalBias * SceneWorldNormal
```

<a id="sym-923856"></a>

## TraceScreen

Shaders/Private/Lumen/LumenScreenTracing.ush, строка 28 · function

```
void TraceScreen(float3 RayTranslatedWorldOrigin,float3 RayWorldDirection,float MaxWorldTraceDistance,float4 InHZBUvFactorAndInvFactor,float MaxIterations,float RelativeDepthThickness,float NumThicknessStepsToDetermineCertainty,uint MinimumTracingThreadOccupancy,inout bool bHit,inout bool bUncertain,inout float3 OutScreenUV,inout float3 OutLastVisibleScreenUV,inout float OutHitTileZ)
```

Передаёт управление TraceHZB с аргументами  SceneDepthTexture, ClosestHZBTexture, HZBBaseTexelSize, HZBUVToScreenUVScaleBias, RayTranslatedWorldOrigin, RayWorldDirection, MaxWorldTraceDistance, InHZBUvFactorAndInvFactor, MaxIterations, RelativeDepthThickness, NumThicknessStepsToDetermineCertainty, MinimumTracingThreadOccupancy, bHit, bUncertain, OutScreenUV, OutLastVisibleScreenUV, OutHitTileZ. Сам вызов записан как отдельная инструкция.

AST · строки 28–61

```
43 Вызывает TraceHZB( SceneDepthTexture, ClosestHZBTexture, HZBBaseTexelSize, HZBUVToScreenUVScaleBias, RayTranslatedWorldOrigin, RayWorldDirection, MaxWorldTraceDistance, InHZBUvFactorAndInvFactor, MaxIterations, RelativeDepthThickness, NumThicknessStepsToDetermineCertainty, MinimumTracingThreadOccupancy, bHit, bUncertain, OutScreenUV, OutLastVisibleScreenUV, OutHitTileZ)
```

<a id="sym-923857"></a>

## SampleSceneColorAtHit

Shaders/Private/Lumen/LumenScreenTracing.ush, строка 78 · function

```
bool SampleSceneColorAtHit(float3 HitTranslatedWorldPosition,float3 HitGeometryWorldNormal,uint2 SvPosition,float RelativeDepthThickness,inout float3 Lighting)
```

AST · строки 78–137

```
80 Объявляет — float4 HitClipPosition = mul(float4(HitTranslatedWorldPosition, 1.0f), View.TranslatedWorldToClip);
82 Если (HitClipPosition.w > 0)
84   Объявляет — float2 HitScreenPosition = HitClipPosition.xy / HitClipPosition.w;
86   Если (all(abs(HitScreenPosition) < float2(1, 1)))
88     Объявляет — float2 HitScreenUV = HitScreenPosition * View.ScreenPositionScaleBias.xy + View.ScreenPositionScaleBias.wz;
89     Объявляет — float HitDeviceZ = SceneDepthTexture.SampleLevel(GlobalPointClampedSampler, HitScreenUV, 0).r;
90     Объявляет — float HitSceneDepth = ConvertFromDeviceZ(HitDeviceZ);
91     Объявляет — float RayHitSceneDepth = HitClipPosition.w;
93     Объявляет — float3 PixelToCameraDirection = -GetCameraVectorFromTranslatedWorldPosition(HitTranslatedWorldPosition);
97     Если (abs(RayHitSceneDepth - HitSceneDepth) < RelativeDepthThickness * max(HitSceneDepth, .00001f) && dot(PixelToCameraDirection, HitGeometryWorldNormal) >= SampleSceneColorNormalTreshold)
100       Объявляет — float3 HitHistoryScreenPosition = GetHistoryScreenPosition(HitScreenPosition, HitScreenUV, HitDeviceZ);
102       Объявляет — float Vignette = min(ComputeHitVignetteFromScreenPos(HitScreenPosition), ComputeHitVignetteFromScreenPos(HitHistoryScreenPosition.xy));
103       Объявляет — float Noise = InterleavedGradientNoise(SvPosition + 0.5f, View.StateFrameIndexMod8);
105       Объявляет — bool bSampleSceneColor = true;
108       Если (Vignette < Noise)
110         Записывает в bSampleSceneColor значение false
113       Если (bSampleSceneColor)
116         Объявляет — float PrevDeviceZ = HitHistoryScreenPosition.z;
119         Объявляет — float2 HitHistoryScreenUVForDepth = HitHistoryScreenPosition.xy * PrevScreenPositionScaleBiasForDepth.xy + PrevScreenPositionScaleBiasForDepth.zw;
120         Объявляет — float HistoryDeviceZ = Texture2DSampleLevel(HistorySceneDepth, GlobalPointClampedSampler, HitHistoryScreenUVForDepth, 0).x;
122         Записывает в bSampleSceneColor значение abs(HistoryDeviceZ - PrevDeviceZ) < RelativeDepthThickness * lerp(.5f, 2.0f, Noise)
125       Если (bSampleSceneColor)
127         Объявляет — float2 HitHistoryScreenUV = HitHistoryScreenPosition.xy * PrevScreenPositionScaleBias.xy + PrevScreenPositionScaleBias.zw;
128         Записывает в HitHistoryScreenUV значение clamp(HitHistoryScreenUV, PrevSceneColorBilinearUVMin, PrevSceneColorBilinearUVMax)
129         Записывает в Lighting значение SampleScreenColor(PrevSceneColorTexture, GlobalPointClampedSampler, HitHistoryScreenUV).xyz * PrevSceneColorPreExposureCorrection * View.OneOverPreExposure
130         Возвращает true
136 Возвращает false
```

<a id="sym-923858"></a>

## DistantScreenTrace

Shaders/Private/Lumen/LumenScreenTracing.ush, строка 144 · function

```
void DistantScreenTrace(float2 NoiseCoord,float4 InHZBUvFactorAndInvFactor,float3 TranslatedRayOrigin,float3 RayDirection,float TraceDistance,float SceneDepth,inout bool bHit,inout float3 TraceRadiance)
```

AST · строки 144–213

```
154 Объявляет — uint NumSteps = 16;
155 Объявляет — float StartMipLevel = 0.0f;
156 Объявляет — float RayRoughness = 0.0f;
157 Объявляет — float Noise = InterleavedGradientNoise(NoiseCoord, View.StateFrameIndexMod8);
158 Объявляет — float StepOffset = Noise + DistantScreenTraceStepOffsetBias;
160 Объявляет — FSSRTCastingSettings CastSettings = CreateDefaultCastSettings();
162 Объявляет — float Level;
163 Объявляет — float3 HitUVz;
164 Объявляет — bool bRayWasClipped;
166 Объявляет — FSSRTRay Ray = InitScreenSpaceRayFromWorldSpace( TranslatedRayOrigin, RayDirection, /* WorldTMax = */ TraceDistance, /* SceneDepth = */ SceneDepth, /* SlopeCompareToleranceScale */ DistantScreenTraceSlopeCompareTolerance, /* bExtendRayToScreenBorder = */ false, /* out */ bRayWasClipped, /* WorldTMaxClamp */ 10000000.f);
175 Объявляет — bool bUncertain;
176 Объявляет — float3 DebugOutput;
178 Вызывает CastScreenSpaceRay( DistantScreenTraceFurthestHZBTexture, GlobalPointClampedSampler, StartMipLevel, CastSettings, Ray, RayRoughness, NumSteps, StepOffset, InHZBUvFactorAndInvFactor, false, /* out */ DebugOutput, /* out */ HitUVz, /* out */ Level, /* out */ bHit, /* out */ bUncertain)
190 Если (bHit)
192   Объявляет — float2 HitScreenUV = HitUVz.xy;
193   Объявляет — float2 HitScreenPosition = (HitUVz.xy - View.ScreenPositionScaleBias.wz) / View.ScreenPositionScaleBias.xy;
194   Объявляет — float HitDeviceZ = HitUVz.z;
196   Объявляет — float3 HitHistoryScreenPosition = GetHistoryScreenPosition(HitScreenPosition, HitScreenUV, HitDeviceZ);
198   Объявляет — float Vignette = min(ComputeHitVignetteFromScreenPos(HitScreenPosition), ComputeHitVignetteFromScreenPos(HitHistoryScreenPosition.xy));
201   Если (Vignette < Noise)
203     Записывает в bHit значение false
206   Если (bHit)
208     Объявляет — float2 HitHistoryScreenUV = HitHistoryScreenPosition.xy * PrevScreenPositionScaleBias.xy + PrevScreenPositionScaleBias.zw;
209     Записывает в HitHistoryScreenUV значение clamp(HitHistoryScreenUV, PrevSceneColorBilinearUVMin, PrevSceneColorBilinearUVMax)
210     Записывает в TraceRadiance значение SampleScreenColor(PrevSceneColorTexture, GlobalPointClampedSampler, HitHistoryScreenUV).xyz * (PrevSceneColorPreExposureCorrection * View.OneOverPreExposure)
```

<a id="sym-923859"></a>

## RAY_TRACING_ENTRY_RAYGEN

Shaders/Private/Lumen/LumenShortRangeAOHardwareRayTracing.usf, строка 41 · function

```
RAY_TRACING_ENTRY_RAYGEN(LumenShortRangeAOHardwareRayTracing)
```

AST · строки 41–167

```
43 Объявляет — const uint2 DispatchThreadId = DispatchRaysIndex().xy;
44 Объявляет — const uint2 GroupId = DispatchThreadId / 8;
45 Объявляет — const uint2 GroupThreadId = DispatchThreadId % 8;
47 Объявляет — const FLumenMaterialCoord Coord = GetLumenMaterialCoordDownsampled(DispatchThreadId, GroupId, GroupThreadId, DOWNSAMPLE_FACTOR, ShortRangeAOViewMin, ShortRangeAOViewSize);
48 Объявляет — const uint3 ShortRangeAOCoord = Coord.DownsampledCoord;
50 Если (Coord.bIsValid)
52   Объявляет — const float2 ScreenUV = (Coord.SvPosition + .5f) * View.BufferSizeAndInvSize.zw;
54   Объявляет — float SceneDepth = -1.0f;
55   Объявляет — float3 WorldNormal = float3(0, 0, 1);
57   Ветка препроцессора — #if DOWNSAMPLE_FACTOR == 2
59     Записывает в SceneDepth значение DownsampledSceneDepth[Coord.DownsampledCoord.xy]
60     Записывает в WorldNormal значение normalize(DecodeNormal(DownsampledWorldNormal[Coord.DownsampledCoord.xy]))
62     Ветка препроцессора — #else
64       Объявляет — const float DummyMaxRoughnessToTrace = 0.5f;
65       Объявляет — const FLumenMaterialData Material = ReadMaterialData(Coord, DummyMaxRoughnessToTrace);
66       Если (IsValid(Material))
68         Записывает в SceneDepth значение Material.SceneDepth
69         Записывает в WorldNormal значение Material.WorldNormal
74   Объявляет — float3 BentNormal = WorldNormal;
75   Объявляет — float AmbientOcclusion = 1.0f;
77   Если (SceneDepth >= 0.0f)
79     Объявляет — float3 TranslatedWorldPosition = GetTranslatedWorldPositionFromScreenUV(ScreenUV, SceneDepth);
80     Объявляет — float3x3 TangentBasis = GetTangentBasis(WorldNormal);
81     Объявляет — float TraceDistance = MaxScreenTraceFraction * 2.0 * GetScreenRayLengthMultiplierForProjectionType(SceneDepth).x;
83     Объявляет — float3 UnoccludedSum = 0;
84     Записывает в AmbientOcclusion значение 0.0f
85     Записывает в BentNormal значение 0
87     Цикл — for (uint PixelRayIndex = 0; PixelRayIndex < NumRays; PixelRayIndex++)
89       Объявляет — float2 UniformRandom = BlueNoiseVec2(Coord.SvPosition, ScreenProbeGatherStateFrameIndex * NumRays + PixelRayIndex);
91       Объявляет — float4 HemisphereSample = CosineSampleHemisphere(UniformRandom);
92       Объявляет — float3 RayDirection = mul(HemisphereSample.xyz, TangentBasis);
93       Объявляет — float DirectionVisible = 1;
96       Объявляет — FRayDesc Ray;
98       Записывает в Ray.Origin значение TranslatedWorldPosition
99       Записывает в Ray.TMin значение 0
100       Записывает в Ray.Direction значение RayDirection
101       Записывает в Ray.TMax значение TraceDistance
103       Вызывает ApplyCameraRelativeDepthBias(Ray, Coord.SvPosition, ConvertToDeviceZ(SceneDepth), WorldNormal, NormalBias)
105       Объявляет — uint RayFlags = RAY_FLAG_SKIP_CLOSEST_HIT_SHADER | RAY_FLAG_ACCEPT_FIRST_HIT_AND_END_SEARCH;
106       Объявляет — const uint InstanceInclusionMask = RAY_TRACING_MASK_OPAQUE;
108       Объявляет — FMinimalPayload MinimalPayload = TraceVisibilityRay( TLAS, RayFlags, InstanceInclusionMask, Ray);
114       Объявляет — bool bHit = MinimalPayload.IsHit();
116       Ветка препроцессора — #if USE_HAIRSTRANDS_VOXEL
117         Если (!bHit)
119           Объявляет — bool bHairHit;
120           Объявляет — float HairTransparency;
121           Объявляет — float HairHitT;
123           Объявляет — uint2 NoiseCoord = Coord.SvPosition * uint2(NumRays, 1) + uint2(PixelRayIndex, 0);
125           Вызывает TraceHairVoxels( NoiseCoord, SceneDepth, TranslatedWorldPosition, RayDirection, TraceDistance, false, bHairHit, HairTransparency, HairHitT)
136           Записывает в bHit значение bHairHit && HairHitT < TraceDistance
140       Записывает в DirectionVisible значение bHit ? 0.0f : 1.0f
143       Обновляет UnoccludedSum операцией += с RayDirection
144       Обновляет BentNormal операцией += с RayDirection * DirectionVisible
145       Обновляет AmbientOcclusion операцией += с DirectionVisible
148     Объявляет — float NormalizeFactor = length(UnoccludedSum);
150     Если (NormalizeFactor > 0)
152       Обновляет BentNormal операцией /= с NormalizeFactor
155     Обновляет AmbientOcclusion операцией /= с NumRays
161   Ветка препроцессора — #if OUTPUT_BENT_NORMAL
162     Записывает в RWShortRangeAO[ShortRangeAOCoord] значение PackScreenBentNormal(BentNormal)
163     Ветка препроцессора — #else
164       Записывает в RWShortRangeAO[ShortRangeAOCoord] значение AmbientOcclusion
```

<a id="sym-923860"></a>

## FConeTraceInput::Setup

Shaders/Private/Lumen/LumenSoftwareRayTracing.ush, строка 70 · function

```
void FConeTraceInput::Setup(float3 InConeOrigin,float3 InConeTranslatedOrigin,float3 InConeDirection,float InConeAngle,float InMinSampleRadius,float InMinTraceDistance,float InMaxTraceDistance,float InStepFactor)
```

AST · строки 70–106

```
80 Записывает в ConeOrigin значение InConeOrigin
81 Записывает в ConeTranslatedOrigin значение InConeTranslatedOrigin
82 Записывает в ConeDirection значение InConeDirection
83 Записывает в ConeAngle значение InConeAngle
84 Записывает в TanConeAngle значение tan(ConeAngle)
85 Записывает в ConeStartRadius значение 0
86 Записывает в MinSampleRadius значение InMinSampleRadius
87 Записывает в MinTraceDistance значение InMinTraceDistance
88 Записывает в MaxTraceDistance значение InMaxTraceDistance
89 Записывает в StepFactor значение InStepFactor
90 Записывает в VoxelTraceStartDistance значение InMaxTraceDistance
92 Записывает в SDFStepFactor значение 1.0f
93 Записывает в MinSDFStepFactor значение 1.0f
96 Записывает в bExpandSurfaceUsingRayTimeInsteadOfMaxDistance значение true
97 Записывает в InitialMaxDistance значение 0
99 Записывает в bDitheredTransparency значение false
100 Записывает в DitherScreenCoord значение uint2(0, 0)
101 Записывает в bHiResSurface значение false
102 Записывает в bCalculateHitVelocity значение false
104 Записывает в bUseEpsilonTraceForHeightfields значение true
105 Записывает в bZeroRadianceIfRayStartsInsideGeometry значение false
```

<a id="sym-923861"></a>

## RayTraceSingleMeshSDF

Shaders/Private/Lumen/LumenSoftwareRayTracing.ush, строка 124 · function

```
void RayTraceSingleMeshSDF(float3 WorldRayStart,float3 WorldRayDirection,float TanConeHalfAngle,float MinTraceDistance,float MaxTraceDistance,uint ObjectIndex,bool bExpandSurfaceUsingRayTimeInsteadOfMaxDistance,float InitialMaxDistance,bool bDitheredTransparency,float2 DitherScreenCoord,inout FTraceMeshSDFResult TraceResult)
```

AST с фрагментами · строки 124–260

```
140 Объявляет — FDFObjectData DFObjectData = LoadDFObjectData(ObjectIndex);
141 Объявляет — float4x4 WorldToVolume = DFHackToFloat(DFObjectData.WorldToVolume);
143 Если (!bDitheredTransparency || !DFObjectData.bMostlyTwoSided)
146   Записывает в MaxTraceDistance значение min(MaxTraceDistance, TraceResult.HitDistance + DFObjectData.VolumeSurfaceBias)
149 Объявляет — float3 WorldRayEnd = WorldRayStart + WorldRayDirection * MaxTraceDistance;
150 Объявляет — float3 VolumeRayStart = mul(float4(WorldRayStart, 1), WorldToVolume).xyz;
151 Объявляет — float3 VolumeRayEnd = mul(float4(WorldRayEnd, 1), WorldToVolume).xyz;
152 Объявляет — float3 VolumeRayDirection = VolumeRayEnd - VolumeRayStart;
154 Объявляет — float VolumeMaxTraceDistance = length(VolumeRayDirection);
155 Объявляет — float VolumeMinTraceDistance = VolumeMaxTraceDistance * (MinTraceDistance / MaxTraceDistance);
156 Обновляет VolumeRayDirection операцией /= с VolumeMaxTraceDistance
158 Объявляет — float2 VolumeSpaceIntersectionTimes = LineBoxIntersect(VolumeRayStart, VolumeRayEnd, -DFObjectData.VolumePositionExtent, DFObjectData.VolumePositionExtent);
160 Обновляет VolumeSpaceIntersectionTimes операцией *= с VolumeMaxTraceDistance
161 Записывает в VolumeSpaceIntersectionTimes.x значение max(VolumeSpaceIntersectionTimes.x, VolumeMinTraceDistance)
163 Объявляет — BRANCH if (VolumeSpaceIntersectionTimes.x < VolumeSpaceIntersectionTimes.y)
166 Объявляет — uint MaxMipIndex = LoadDFAssetData(DFObjectData.AssetIndex, 0).NumMips - 1;
168 Объявляет — uint ReversedMipIndex = MaxMipIndex;
169 Объявляет — FDFAssetData DFAssetMipData = LoadDFAssetData(DFObjectData.AssetIndex, ReversedMipIndex);
171 Ветка препроцессора — #if !SDF_TRACING_TRAVERSE_MIPS
172   Записывает в ReversedMipIndex значение MaxMipIndex
173   Записывает в DFAssetMipData значение LoadDFAssetData(DFObjectData.AssetIndex, ReversedMipIndex)
176 Объявляет — float Coverage = DFObjectData.bMostlyTwoSided && bDitheredTransparency ? 0.0f : 1.0f;
177 Объявляет — float ExpandSurfaceScale = lerp(MeshSDFNotCoveredExpandSurfaceScale, 1.0f, Coverage);
179 Объявляет — float SampleRayTime = VolumeSpaceIntersectionTimes.x;
181 Объявляет — uint MaxSteps = 64;
182 Объявляет — float MinStepSize = 1.0f / (16.0f * MaxSteps);
183 Объявляет — uint StepIndex = 0;
184 Объявляет — bool bHit = false;
185 Объявляет — float MaxDistance = InitialMaxDistance;
187 Объявляет — LOOP for (;
188 Операция — StepIndex < MaxSteps
188 Фрагмент с неоднозначным синтаксисом — StepIndex++)
190 Объявляет — float3 SampleVolumePosition = VolumeRayStart + VolumeRayDirection * SampleRayTime;
191 Объявляет — float DistanceField = SampleSparseMeshSignedDistanceField(SampleVolumePosition, DFAssetMipData);
193 Записывает в MaxDistance значение max(DistanceField, MaxDistance)
194 Объявляет — float ExpandSurfaceTime = bExpandSurfaceUsingRayTimeInsteadOfMaxDistance ? SampleRayTime : MaxDistance;
198 Объявляет — float ExpandSurfaceDistance = DFObjectData.VolumeSurfaceBias;
199 Объявляет — const float ExpandSurfaceFalloff = 2.0f * ExpandSurfaceDistance;
200 Объявляет — const float ExpandSurfaceAmount = ExpandSurfaceDistance * saturate(ExpandSurfaceTime / ExpandSurfaceFalloff) * ExpandSurfaceScale;
202 Объявляет — float StepNoise = InterleavedGradientNoise(DitherScreenCoord.xy, View.StateFrameIndexMod8 * MaxSteps + StepIndex);
204 Ветка препроцессора — #if SDF_TRACING_TRAVERSE_MIPS
206   Объявляет — float MaxEncodedDistance = DFAssetMipData.DistanceFieldToVolumeScaleBias.x + DFAssetMipData.DistanceFieldToVolumeScaleBias.y;
209   Если (abs(DistanceField) > MaxEncodedDistance && ReversedMipIndex > 0)
211     Операция — ReversedMipIndex--
212     Записывает в DFAssetMipData значение LoadDFAssetData(DFObjectData.AssetIndex, ReversedMipIndex)
215   Иначе
215     Если (abs(DistanceField) < .25f * MaxEncodedDistance && ReversedMipIndex < MaxMipIndex)
217       Обновляет DistanceField операцией -= с 6.0f * DFObjectData.VolumeSurfaceBias
218       Операция — ReversedMipIndex++
219       Записывает в DFAssetMipData значение LoadDFAssetData(DFObjectData.AssetIndex, ReversedMipIndex)
221   Фрагмент с неоднозначным синтаксисом — else
223 Если (DistanceField < ExpandSurfaceAmount && ReversedMipIndex == MaxMipIndex && (!bDitheredTransparency || StepNoise * (1 - Coverage) <= MeshSDFDitheredTransparencyStepThreshold))
229   Записывает в SampleRayTime значение clamp(SampleRayTime + DistanceField - ExpandSurfaceAmount, VolumeSpaceIntersectionTimes.x, VolumeSpaceIntersectionTimes.y)
230   Записывает в bHit значение true
231   Выходит из ближайшего цикла или switch — break;
234 Объявляет — float LocalMinStepSize = MinStepSize * lerp(MeshSDFNotCoveredMinStepScale, 1.0f, Coverage);
235 Объявляет — float StepDistance = max(DistanceField, LocalMinStepSize);
236 Обновляет SampleRayTime операцией += с StepDistance
238 Если (SampleRayTime > VolumeSpaceIntersectionTimes.y + ExpandSurfaceAmount)
240   Выходит из ближайшего цикла или switch — break;
244 Если (StepIndex == MaxSteps)
246   Записывает в bHit значение true
249 Если (bHit)
251   Объявляет — float NewHitDistance = length(VolumeRayDirection * SampleRayTime * DFObjectData.VolumeToWorldScale);
253   Если (NewHitDistance < TraceResult.HitDistance)
255     Записывает в TraceResult.HitObject значение ObjectIndex
256     Записывает в TraceResult.HitDistance значение NewHitDistance
```

<a id="sym-923862"></a>

## GetPrevWorldPositionFromGPUSceneInstanceIndex

Shaders/Private/Lumen/LumenSoftwareRayTracing.ush, строка 262 · function

```
float3 GetPrevWorldPositionFromGPUSceneInstanceIndex(float3 WorldPosition,uint GPUSceneInstanceIndex)
```

AST · строки 262–268

```
264 Объявляет — FInstanceSceneData InstanceSceneData = GetInstanceSceneData(GPUSceneInstanceIndex);
265 Объявляет — float4 LocalPosition = mul(float4(WorldPosition, 1), DFHackToFloat(InstanceSceneData.WorldToLocal));
266 Объявляет — float3 PrevWorldPosition = mul(LocalPosition, DFHackToFloat(InstanceSceneData.PrevLocalToWorld)).xyz;
267 Возвращает PrevWorldPosition
```

<a id="sym-923863"></a>

## CalculateMeshSDFDerivedData

Shaders/Private/Lumen/LumenSoftwareRayTracing.ush, строка 278 · function

```
FTraceMeshSDFDerivedData CalculateMeshSDFDerivedData(float3 WorldRayStart,float3 WorldRayDirection,float TraceDistance,bool bCalculateHitVelocity,FTraceMeshSDFResult TraceMeshSDFResult)
```

AST · строки 278–315

```
285 Объявляет — FTraceMeshSDFDerivedData TraceSDFData;
287 Объявляет — uint DFObjectIndex = TraceMeshSDFResult.HitObject;
288 Объявляет — FDFObjectData DFObjectData = LoadDFObjectData(DFObjectIndex);
289 Объявляет — float4x4 WorldToVolume = DFHackToFloat(DFObjectData.WorldToVolume);
291 Объявляет — float3 HitPosition = WorldRayStart + WorldRayDirection * TraceMeshSDFResult.HitDistance;
292 Объявляет — float3 SampleVolumePosition = mul(float4(HitPosition, 1), WorldToVolume).xyz;
295 Записывает в SampleVolumePosition значение clamp(SampleVolumePosition, -DFObjectData.VolumePositionExtent, DFObjectData.VolumePositionExtent)
297 Объявляет — FDFAssetData DFAssetData = LoadDFAssetDataHighestResolution(DFObjectData.AssetIndex);
298 Объявляет — float3 VolumeGradient = CalculateMeshSDFGradient(SampleVolumePosition, DFAssetData);
299 Объявляет — float VolumeGradientLength = length(VolumeGradient);
300 Объявляет — float3 VolumeNormal = VolumeGradientLength > 0.0f ? VolumeGradient / VolumeGradientLength : 0;
302 Объявляет — float3 WorldGradient = mul(VolumeNormal, transpose((float3x3)DFObjectData.WorldToVolume.M));
303 Объявляет — float WorldGradientLength = length(WorldGradient);
304 Записывает в TraceSDFData.HitNormal значение WorldGradientLength > 0.0f ? WorldGradient / WorldGradientLength : 0
306 Если (bCalculateHitVelocity)
308   Записывает в TraceSDFData.WorldVelocity значение HitPosition - GetPrevWorldPositionFromGPUSceneInstanceIndex(HitPosition, DFObjectData.GPUSceneInstanceIndex)
311 Записывает в TraceSDFData.SceneInstanceIndex значение DFObjectData.GPUSceneInstanceIndex
312 Записывает в TraceSDFData.MeshCardsIndex значение GetMeshCardsIndexFromSceneInstanceIndex(TraceSDFData.SceneInstanceIndex)
314 Возвращает TraceSDFData
```

<a id="sym-923864"></a>

## HeightfieldRayStep

Shaders/Private/Lumen/LumenSoftwareRayTracing.ush, строка 339 · function

```
FHeightfieldRayStep HeightfieldRayStep(FLumenCardData LumenCardData,uint LocalCardIndex,FConeTraceInput TraceInput,float3 LocalConeOrigin,float3 LocalConeDirection,float tValue)
```

AST · строки 339–355

```
341 Объявляет — float SampleRadius = max(TraceInput.ConeStartRadius + TraceInput.TanConeAngle * tValue, TraceInput.MinSampleRadius);
342 Объявляет — float3 LocalSamplePosition = LocalConeOrigin + LocalConeDirection * tValue;
343 Объявляет — bool bHiResSurface = false;
345 Объявляет — FLumenCardSample CardSample = ComputeSurfaceCacheSample(LumenCardData, LocalCardIndex, LocalSamplePosition.xy, SampleRadius, bHiResSurface);
347 Объявляет — float NormalizedDepth = Texture2DSampleLevel(LumenCardScene.DepthAtlas, GlobalBilinearClampedSampler, CardSample.PhysicalAtlasUV, 0).x;
349 Объявляет — FHeightfieldRayStep RayStep;
350 Записывает в RayStep.tValue значение tValue
351 Записывает в RayStep.LocalSamplePosition значение LocalSamplePosition
352 Записывает в RayStep.LocalHeightfieldDepth значение -(2.0f * NormalizedDepth - 1.0f) * LumenCardData.LocalExtent.z
353 Записывает в RayStep.bAboveHeightfield значение RayStep.LocalSamplePosition.z > RayStep.LocalHeightfieldDepth
354 Возвращает RayStep
```

<a id="sym-923865"></a>

## EvaluateHeightfieldHit

Shaders/Private/Lumen/LumenSoftwareRayTracing.ush, строка 357 · function

```
bool EvaluateHeightfieldHit(FLumenCardData LumenCardData,uint LocalCardIndex,FConeTraceInput TraceInput,float3 LocalConeOrigin,float3 LocalConeDirection,FHeightfieldRayStep PrevStep,FHeightfieldRayStep Step,float StepSize,float tMinValue,float tMaxValue,inout FConeTraceHeightfieldSimpleResult Result)
```

AST · строки 357–380

```
372 Объявляет — float DeltaT = (PrevStep.LocalSamplePosition.z - PrevStep.LocalHeightfieldDepth) / (PrevStep.LocalSamplePosition.z - Step.LocalSamplePosition.z - PrevStep.LocalHeightfieldDepth + Step.LocalHeightfieldDepth);
373 Объявляет — float HitDistance = clamp(PrevStep.tValue + DeltaT * StepSize, tMinValue, tMaxValue);
375 Записывает в Result.HitDistance значение HitDistance
376 Записывает в Result.bIsHit значение true
377 Записывает в Result.bHitFrontFace значение !Step.bAboveHeightfield
379 Возвращает Result.bIsHit
```

<a id="sym-923866"></a>

## ConeTraceHeightfieldSimple

Shaders/Private/Lumen/LumenSoftwareRayTracing.ush, строка 384 · function

```
FConeTraceHeightfieldSimpleResult ConeTraceHeightfieldSimple(FConeTraceInput TraceInput,uint HeightfieldIndex)
```

AST · строки 384–489

```
389 Объявляет — FConeTraceHeightfieldSimpleResult Result;
390 Записывает в Result.bIsHit значение false
391 Записывает в Result.bHitFrontFace значение false
392 Записывает в Result.HitDistance значение TraceInput.MaxTraceDistance
394 Объявляет — FLumenHeightfieldData LumenHeightfield = GetLumenHeightfieldData(HeightfieldIndex);
395 Объявляет — FLumenMeshCardsData MeshCardsData = GetLumenMeshCardsData(LumenHeightfield.MeshCardsIndex);
398 Объявляет — int LocalCardIndex = LUMEN_HEIGHTFIELD_LOCAL_CARD_INDEX;
399 Объявляет — FLumenCardData LumenCardData = GetLumenCardData(MeshCardsData.CardOffset + LocalCardIndex);
402 Объявляет — float3 LocalConeOrigin = mul(TraceInput.ConeOrigin - LumenCardData.Origin, LumenCardData.WorldToLocalRotation);
403 Объявляет — float3 LocalConeDirection = mul(TraceInput.ConeDirection, LumenCardData.WorldToLocalRotation);
404 Объявляет — float3 LocalConeEndPoint = LocalConeOrigin + LocalConeDirection * TraceInput.MaxTraceDistance;
407 Объявляет — float2 HitT = LineBoxIntersect(LocalConeOrigin, LocalConeEndPoint, -LumenCardData.LocalExtent, LumenCardData.LocalExtent);
408 Обновляет HitT операцией *= с length(LocalConeEndPoint - LocalConeOrigin)
411 Объявляет — float tMinValue = max(HitT.x, TraceInput.MinTraceDistance);
412 Объявляет — float tMaxValue = min(HitT.y, TraceInput.MaxTraceDistance);
415 Если (tMinValue < tMaxValue && LumenCardData.bVisible)
418   Объявляет — FHeightfieldRayStep PrevStep = HeightfieldRayStep(LumenCardData, LocalCardIndex, TraceInput, LocalConeOrigin, LocalConeDirection, tMinValue);
421   Объявляет — float EpsilonTraceLength = LumenCardData.TexelSize;
422   Если (TraceInput.bUseEpsilonTraceForHeightfields && tMinValue < EpsilonTraceLength)
424     Объявляет — FHeightfieldRayStep Step = HeightfieldRayStep(LumenCardData, LocalCardIndex, TraceInput, LocalConeOrigin, LocalConeDirection, EpsilonTraceLength);
427     Если (PrevStep.bAboveHeightfield && !Step.bAboveHeightfield)
429       Вызывает EvaluateHeightfieldHit( LumenCardData, LocalCardIndex, TraceInput, LocalConeOrigin, LocalConeDirection, PrevStep, Step, /*StepSize*/ EpsilonTraceLength, tMinValue, tMaxValue, Result)
443     Записывает в PrevStep значение Step
444     Записывает в tMinValue значение EpsilonTraceLength
447   Если (!Result.bIsHit)
449     Объявляет — const int MaxSteps = HeightfieldMaxTracingSteps;
450     Объявляет — float MinStepSize = (tMaxValue - tMinValue) / MaxSteps;
451     Объявляет — float StepSize = max(LumenCardData.TexelSize * TraceInput.StepFactor, MinStepSize);
453     Объявляет — float tValue = tMinValue;
454     Цикл — for (int StepIndex = 0; StepIndex < MaxSteps; ++StepIndex)
456       Записывает в tValue значение min(tValue + StepSize, tMaxValue)
458       Объявляет — FHeightfieldRayStep Step = HeightfieldRayStep(LumenCardData, LocalCardIndex, TraceInput, LocalConeOrigin, LocalConeDirection, tValue);
461       Если (PrevStep.bAboveHeightfield != Step.bAboveHeightfield)
463         Вызывает EvaluateHeightfieldHit( LumenCardData, LocalCardIndex, TraceInput, LocalConeOrigin, LocalConeDirection, PrevStep, Step, /*StepSize*/ StepSize, tMinValue, tMaxValue, Result)
477       Записывает в PrevStep значение Step
480       Если (Result.bIsHit || tValue >= tMaxValue)
482         Выходит из ближайшего цикла или switch — break;
488 Возвращает Result
```

<a id="sym-923867"></a>

## ConeTraceHeightfield

Shaders/Private/Lumen/LumenSoftwareRayTracing.ush, строка 506 · function

```
FTraceMeshHeightfieldResult ConeTraceHeightfield(FConeTraceInput TraceInput,inout FConeTraceResult OutResult)
```

AST · строки 506–571

```
511 Записывает в OutResult значение (FConeTraceResult)0
512 Объявляет — FTraceMeshHeightfieldResult TraceMeshHeightfieldResult = (FTraceMeshHeightfieldResult)0;
513 Записывает в TraceMeshHeightfieldResult.HitDistance значение TraceInput.MaxTraceDistance
515 Объявляет — bool bHitFrontFace = false;
516 Ветка препроцессора — #if USE_HEIGHTFIELD_VIEW_CULLING_ONLY
517   Объявляет — uint NumHeightfields = NumCulledHeightfieldObjects[0];
518   Ветка препроцессора — #else // Use froxel-based culling
519     Объявляет — uint NumHeightfields = TraceInput.NumHeightfields;
522 Ветка препроцессора — #if SCENE_TRACE_HEIGHTFIELDS
523   Цикл — for (uint Index = 0; Index < NumHeightfields; Index++)
525     Ветка препроцессора — #if USE_HEIGHTFIELD_VIEW_CULLING_ONLY
526       Объявляет — uint HeightfieldObjectIndex = CulledHeightfieldObjectIndexBuffer[Index];
527       Ветка препроцессора — #else // Use froxel-based culling
528         Объявляет — uint HeightfieldObjectIndex = GridCulledHeightfieldObjectIndicesArray[TraceInput.HeightfieldStartOffset + Index];
530     Объявляет — FConeTraceHeightfieldSimpleResult SimpleResult = ConeTraceHeightfieldSimple(TraceInput, HeightfieldObjectIndex);
532     Если (SimpleResult.bIsHit && (SimpleResult.HitDistance < TraceMeshHeightfieldResult.HitDistance))
534       Записывает в TraceMeshHeightfieldResult.HitDistance значение SimpleResult.HitDistance
535       Записывает в TraceMeshHeightfieldResult.HeightfieldObjectIndex значение HeightfieldObjectIndex
536       Записывает в bHitFrontFace значение SimpleResult.bHitFrontFace
540   Если (TraceMeshHeightfieldResult.HitDistance < TraceInput.MaxTraceDistance)
542     Объявляет — FLumenHeightfieldData LumenHeightfield = GetLumenHeightfieldData(TraceMeshHeightfieldResult.HeightfieldObjectIndex);
543     Объявляет — float3 SamplePosition = TraceInput.ConeOrigin + TraceInput.ConeDirection * TraceMeshHeightfieldResult.HitDistance;
544     Объявляет — float3 SampleNormal = float3(0, 0, 1);
545     Объявляет — float SampleRadius = max(TraceInput.ConeStartRadius + TraceInput.TanConeAngle * TraceMeshHeightfieldResult.HitDistance, TraceInput.MinSampleRadius);
546     Объявляет — float SurfaceCacheBias = 20.0f;
548     Если (bHitFrontFace)
550       Объявляет — FSurfaceCacheSample SurfaceCacheSample = EvaluateRayHitFromSurfaceCache( TraceInput.DitherScreenCoord, LumenHeightfield.MeshCardsIndex, SamplePosition, SampleNormal, SampleRadius, SurfaceCacheBias, TraceInput.bHiResSurface);
559       Записывает в OutResult.Lighting значение SurfaceCacheSample.Radiance
561     Иначе
563       Записывает в OutResult.Lighting значение 0
565     Записывает в OutResult.Transparency значение 0
568 Записывает в OutResult.NumOverlaps значение NumHeightfields
569 Записывает в OutResult.OpaqueHitDistance значение TraceMeshHeightfieldResult.HitDistance
570 Возвращает TraceMeshHeightfieldResult
```

<a id="sym-923868"></a>

## ConeTraceMeshSDFsAndInterpolateFromCards

Shaders/Private/Lumen/LumenSoftwareRayTracing.ush, строка 573 · function

```
void ConeTraceMeshSDFsAndInterpolateFromCards(FConeTraceInput TraceInput,inout FConeTraceResult OutResult)
```

AST · строки 573–632

```
577 Объявляет — FTraceMeshSDFResult TraceMeshSDFResult;
578 Записывает в TraceMeshSDFResult.HitDistance значение TraceInput.MaxTraceDistance
579 Записывает в TraceMeshSDFResult.HitObject значение 0
581 Цикл — for (uint GridCulledMeshSDFIndex = 0; GridCulledMeshSDFIndex < TraceInput.NumMeshSDFs; GridCulledMeshSDFIndex++)
583   Объявляет — uint ObjectIndex = GridCulledMeshSDFObjectIndicesArray[TraceInput.MeshSDFStartOffset + GridCulledMeshSDFIndex];
585   Вызывает RayTraceSingleMeshSDF( TraceInput.ConeOrigin, TraceInput.ConeDirection, TraceInput.TanConeAngle, TraceInput.MinTraceDistance, TraceInput.MaxTraceDistance, ObjectIndex, TraceInput.bExpandSurfaceUsingRayTimeInsteadOfMaxDistance, TraceInput.InitialMaxDistance, TraceInput.bDitheredTransparency, TraceInput.DitherScreenCoord, TraceMeshSDFResult)
599 Если (TraceMeshSDFResult.HitDistance < TraceInput.MaxTraceDistance)
601   Объявляет — FTraceMeshSDFDerivedData TraceSDFData = CalculateMeshSDFDerivedData( TraceInput.ConeOrigin, TraceInput.ConeDirection, TraceInput.MaxTraceDistance, TraceInput.bCalculateHitVelocity, TraceMeshSDFResult);
611   Объявляет — float3 InterpolatePosition = TraceInput.ConeOrigin + TraceInput.ConeDirection * TraceMeshSDFResult.HitDistance;
612   Объявляет — float InterpolateRadius = TraceMeshSDFResult.HitDistance * TraceInput.TanConeAngle;
617   Объявляет — FSurfaceCacheSample SurfaceCacheSample = EvaluateRayHitFromSurfaceCache( TraceInput.DitherScreenCoord, TraceSDFData.MeshCardsIndex, InterpolatePosition, TraceSDFData.HitNormal, InterpolateRadius, /*SurfaceCacheBias*/ 20.0f, TraceInput.bHiResSurface);
626   Записывает в OutResult.Lighting значение SurfaceCacheSample.Radiance
627   Записывает в OutResult.Transparency значение 0.0f
628   Записывает в OutResult.WorldVelocity значение TraceSDFData.WorldVelocity
631 Записывает в OutResult.OpaqueHitDistance значение TraceMeshSDFResult.HitDistance
```

<a id="sym-923869"></a>

## EvaluateGlobalDistanceFieldHit

Shaders/Private/Lumen/LumenSoftwareRayTracing.ush, строка 637 · function

```
void EvaluateGlobalDistanceFieldHit(FConeTraceInput TraceInput,FGlobalSDFTraceResult SDFTraceResult,inout FConeTraceResult ConeTraceResult)
```

AST · строки 637–763

```
639 Объявляет — const float3 SampleWorldPosition = TraceInput.ConeOrigin + TraceInput.ConeDirection * SDFTraceResult.HitTime;
640 Объявляет — const float3 SampleTranslatedWorldPosition = TraceInput.ConeTranslatedOrigin + TraceInput.ConeDirection * SDFTraceResult.HitTime;
641 Объявляет — const float3 SampleWorldNormal = ComputeGlobalDistanceFieldNormal(SampleTranslatedWorldPosition, SDFTraceResult.HitClipmapIndex, -TraceInput.ConeDirection);
642 Объявляет — const float ClipmapVoxelExtent = GlobalVolumeTranslatedCenterAndExtent[SDFTraceResult.HitClipmapIndex].w * GlobalVolumeTexelSize;
645 Объявляет — float3 GridSampleTranslatedWorldPosition = SampleTranslatedWorldPosition + SampleWorldNormal * ClipmapVoxelExtent;
648 Объявляет — float3 CardSampleWorldPosition = SampleWorldPosition + TraceInput.ConeDirection * 0.5f * SDFTraceResult.ExpandSurfaceAmount;
650 Объявляет — float3 Radiance = 0.0f;
651 Объявляет — float RadianceFactor = 1.0f;
652 Если (TraceInput.bExpandSurfaceUsingRayTimeInsteadOfMaxDistance)
655   Записывает в RadianceFactor значение smoothstep(1.5f * ClipmapVoxelExtent, 2.0f * ClipmapVoxelExtent, SDFTraceResult.HitTime)
658 Если (TraceInput.bZeroRadianceIfRayStartsInsideGeometry && SDFTraceResult.HitTime <= TraceInput.MinTraceDistance)
660   Записывает в RadianceFactor значение 0.0f
663 Объявляет — float3 ClipmapVolumeUV = ComputeGlobalUV(GridSampleTranslatedWorldPosition, SDFTraceResult.HitClipmapIndex);
664 Объявляет — FGlobalDistanceFieldPage Page = GetGlobalDistanceFieldPage(ClipmapVolumeUV, SDFTraceResult.HitClipmapIndex);
665 Если (RadianceFactor > 0.0f && Page.bValid)
667   Объявляет — float3 PageTableCoord = saturate(ClipmapVolumeUV) * GlobalDistanceFieldClipmapSizeInPages;
668   Объявляет — uint3 CellCoordInPage = frac(frac(PageTableCoord)) * DISTANCE_FIELD_OBJECT_GRID_PAGE_RESOLUTION;
669   Объявляет — uint CellOffsetInPage = ZOrder3DEncode(CellCoordInPage, log2(DISTANCE_FIELD_OBJECT_GRID_PAGE_RESOLUTION));
670   Объявляет — uint PageObjectGridBufferIndex = DISTANCE_FIELD_OBJECT_GRID_PAGE_STRIDE * Page.PageIndex + CellOffsetInPage;
672   Если (PageObjectGridBufferIndex < GlobalDistanceFieldPageObjectGridBufferSize)
674     Объявляет — uint4 DistanceFieldObjectGridCell = GlobalDistanceFieldPageObjectGridBuffer[PageObjectGridBufferIndex];
676     Объявляет — FCardSampleAccumulator CardSampleAccumulator;
677     Вызывает InitCardSampleAccumulator(CardSampleAccumulator)
679     Цикл — for (uint ObjectIndexInList = 0; ObjectIndexInList < DISTANCE_FIELD_OBJECT_GRID_CELL_SIZE; ++ObjectIndexInList)
681       Объявляет — FObjectGridCellIndex GridCellIndex = UnpackObjectGridCellIndex(DistanceFieldObjectGridCell[ObjectIndexInList]);
682       Если (GridCellIndex.bValid)
684         Объявляет — uint MeshCardsIndex = GetMeshCardsIndexFromSceneInstanceIndex(GridCellIndex.GPUSceneInstanceIndex);
685         Если (MeshCardsIndex < LumenCardScene.NumMeshCards)
687           Объявляет — float SurfaceCacheBias = DISTANCE_FIELD_OBJECT_GRID_CARD_INTERPOLATION_RANGE_IN_VOXELS * ClipmapVoxelExtent;
688           Объявляет — float SampleRadius = TraceInput.ConeStartRadius + TraceInput.TanConeAngle * SDFTraceResult.HitTime;
690           Вызывает SampleLumenMeshCards( MeshCardsIndex, SampleWorldPosition, SampleWorldNormal, SampleRadius, SurfaceCacheBias, TraceInput.bHiResSurface, CardSampleAccumulator )
700           Если (CardSampleAccumulator.SampleWeightSum >= 0.9f)
702             Выходит из ближайшего цикла или switch — break;
706       Иначе
708         Выходит из ближайшего цикла или switch — break;
712     Операция — #define DEBUG_CELL_COUNTER 0
713     Ветка препроцессора — #if DEBUG_CELL_COUNTER
715       Объявляет — uint NumCells = 0;
716       Цикл — for (uint ObjectIndexInList = 0; ObjectIndexInList < DISTANCE_FIELD_OBJECT_GRID_CELL_SIZE; ++ObjectIndexInList)
718         Объявляет — FObjectGridCellIndex GridCellIndex = UnpackObjectGridCellIndex(DistanceFieldObjectGridCell[ObjectIndexInList]);
719         Если (GridCellIndex.bValid)
721           Объявляет — uint MeshCardsIndex = GetMeshCardsIndexFromSceneInstanceIndex(GridCellIndex.GPUSceneInstanceIndex);
722           Если (MeshCardsIndex < LUMEN_INVALID_MESH_CARDS_INDEX)
724             Операция — ++NumCells
728       Записывает в LightingSum значение 0.0f
729       Если (NumCells == 1)
731         Записывает в LightingSum значение float3(1, 0, 0)
733       Иначе
733         Если (NumCells == 2)
735           Записывает в LightingSum значение float3(0, 1, 0)
737         Иначе
737           Если (NumCells == 3)
739             Записывает в LightingSum значение float3(0, 0, 1)
741           Иначе
743             Записывает в LightingSum значение float3(1, 1, 1)
745       Записывает в SampleWeightSum значение 1.0f
749     Объявляет — FSurfaceCacheSample SurfaceCacheSample = EvaluateRayHitFromCardSampleAccumulator( TraceInput.DitherScreenCoord, SampleWorldPosition, SampleWorldNormal, CardSampleAccumulator );
755     Записывает в Radiance значение RadianceFactor * SurfaceCacheSample.Radiance
759 Записывает в ConeTraceResult.Lighting значение Radiance
760 Записывает в ConeTraceResult.Transparency значение 0.0f
761 Записывает в ConeTraceResult.OpaqueHitDistance значение SDFTraceResult.HitTime
762 Записывает в ConeTraceResult.GeometryWorldNormal значение SampleWorldNormal
```

<a id="sym-923870"></a>

## RayTraceGlobalDistanceField

Shaders/Private/Lumen/LumenSoftwareRayTracing.ush, строка 768 · function

```
void RayTraceGlobalDistanceField(FConeTraceInput TraceInput,inout FConeTraceResult OutResult)
```

AST · строки 768–796

```
772 Объявляет — FGlobalSDFTraceResult SDFTraceResult;
776 Объявляет — FGlobalSDFTraceInput SDFTraceInput = SetupGlobalSDFTraceInput(TraceInput.ConeTranslatedOrigin, TraceInput.ConeDirection, TraceInput.MinTraceDistance, TraceInput.MaxTraceDistance, TraceInput.SDFStepFactor, TraceInput.MinSDFStepFactor);
777 Записывает в SDFTraceInput.bDitheredTransparency значение TraceInput.bDitheredTransparency
778 Записывает в SDFTraceInput.DitherScreenCoord значение TraceInput.DitherScreenCoord
779 Записывает в SDFTraceInput.bExpandSurfaceUsingRayTimeInsteadOfMaxDistance значение TraceInput.bExpandSurfaceUsingRayTimeInsteadOfMaxDistance
780 Записывает в SDFTraceInput.InitialMaxDistance значение TraceInput.InitialMaxDistance
782 Записывает в SDFTraceResult значение RayTraceGlobalDistanceField(SDFTraceInput)
785 Записывает в OutResult значение (FConeTraceResult)0
786 Записывает в OutResult.Lighting значение float3(0.0f, 0.0f, 0.0f)
787 Записывает в OutResult.Transparency значение 1.0f
788 Записывает в OutResult.NumSteps значение SDFTraceResult.TotalStepsTaken
789 Записывает в OutResult.OpaqueHitDistance значение TraceInput.MaxTraceDistance
790 Записывает в OutResult.ExpandSurfaceAmount значение SDFTraceResult.ExpandSurfaceAmount
792 Если (GlobalSDFTraceResultIsHit(SDFTraceResult))
794   Вызывает EvaluateGlobalDistanceFieldHit(TraceInput, SDFTraceResult, OutResult)
```

<a id="sym-923871"></a>

## ComputeSquaredDistanceBetweenAABBs

Shaders/Private/Lumen/LumenSoftwareRayTracing.ush, строка 798 · function

```
float ComputeSquaredDistanceBetweenAABBs(float3 CenterA,float3 ExtentA,float3 CenterB,float3 ExtentB)
```

AST · строки 798–802

```
800 Объявляет — float3 AxisDistances = max(abs(CenterB - CenterA) - (ExtentA + ExtentB), 0);
801 Возвращает dot(AxisDistances, AxisDistances)
```

<a id="sym-923872"></a>

## CalculateVoxelTraceStartDistance

Shaders/Private/Lumen/LumenSoftwareRayTracing.ush, строка 804 · function

```
float CalculateVoxelTraceStartDistance(float MinTraceDistance,float MaxTraceDistance,float MaxMeshSDFTraceDistance,bool bContinueCardTracing)
```

AST · строки 804–819

```
806 Объявляет — float VoxelTraceStartDistance = MaxTraceDistance;
808 Если (NumGlobalSDFClipmaps > 0)
810   Записывает в VoxelTraceStartDistance значение MinTraceDistance
812   Если (bContinueCardTracing)
814     Записывает в VoxelTraceStartDistance значение max(VoxelTraceStartDistance, MaxMeshSDFTraceDistance)
818 Возвращает VoxelTraceStartDistance
```

<a id="sym-923873"></a>

## ConeTraceLumenSceneCards

Shaders/Private/Lumen/LumenSoftwareRayTracing.ush, строка 821 · function

```
void ConeTraceLumenSceneCards(FConeTraceInput TraceInput,inout FConeTraceResult OutResult)
```

AST · строки 821–838

```
825 Записывает в OutResult значение (FConeTraceResult)0
826 Записывает в OutResult.Transparency значение 1
827 Записывает в OutResult.OpaqueHitDistance значение TraceInput.MaxTraceDistance
829 Ветка препроцессора — #if SCENE_TRACE_MESH_SDFS
830   Если (TraceInput.VoxelTraceStartDistance > TraceInput.MinTraceDistance)
832     Объявляет — FConeTraceInput CardTraceInput = TraceInput;
833     Записывает в CardTraceInput.MaxTraceDistance значение TraceInput.VoxelTraceStartDistance
835     Вызывает ConeTraceMeshSDFsAndInterpolateFromCards(CardTraceInput, OutResult)
```

<a id="sym-923874"></a>

## ConeTraceLumenSceneHeightfields

Shaders/Private/Lumen/LumenSoftwareRayTracing.ush, строка 840 · function

```
void ConeTraceLumenSceneHeightfields(FConeTraceInput TraceInput,inout FConeTraceResult OutResult)
```

AST · строки 840–860

```
844 Ветка препроцессора — #if SCENE_TRACE_HEIGHTFIELDS
845   Если (TraceInput.VoxelTraceStartDistance > TraceInput.MinTraceDistance)
847     Объявляет — FConeTraceInput CardTraceInput = TraceInput;
848     Записывает в CardTraceInput.MaxTraceDistance значение min(TraceInput.VoxelTraceStartDistance, OutResult.OpaqueHitDistance)
850     Объявляет — FConeTraceResult HeightfieldResult = OutResult;
851     Вызывает ConeTraceHeightfield(CardTraceInput, HeightfieldResult)
853     Если (HeightfieldResult.OpaqueHitDistance < CardTraceInput.MaxTraceDistance)
855       Записывает в OutResult значение HeightfieldResult
857     Обновляет OutResult.NumSteps операцией += с HeightfieldResult.NumSteps
```

<a id="sym-923875"></a>

## ConeTraceLumenSceneVoxels

Shaders/Private/Lumen/LumenSoftwareRayTracing.ush, строка 862 · function

```
void ConeTraceLumenSceneVoxels(FConeTraceInput TraceInput,inout FConeTraceResult OutResult)
```

AST · строки 862–880

```
866 Если (TraceInput.VoxelTraceStartDistance < TraceInput.MaxTraceDistance)
868   Объявляет — FConeTraceInput VoxelTraceInput = TraceInput;
869   Записывает в VoxelTraceInput.MinTraceDistance значение TraceInput.VoxelTraceStartDistance
870   Объявляет — FConeTraceResult VoxelTraceResult;
871   Вызывает RayTraceGlobalDistanceField(VoxelTraceInput, VoxelTraceResult)
873   Обновляет OutResult.Lighting операцией += с VoxelTraceResult.Lighting * OutResult.Transparency
874   Обновляет OutResult.Transparency операцией *= с VoxelTraceResult.Transparency
875   Обновляет OutResult.NumSteps операцией += с VoxelTraceResult.NumSteps
876   Записывает в OutResult.OpaqueHitDistance значение min(OutResult.OpaqueHitDistance, VoxelTraceResult.OpaqueHitDistance)
877   Записывает в OutResult.GeometryWorldNormal значение VoxelTraceResult.GeometryWorldNormal
878   Записывает в OutResult.WorldVelocity значение VoxelTraceResult.WorldVelocity
```

<a id="sym-923876"></a>

## ConeTraceLumenScene

Shaders/Private/Lumen/LumenSoftwareRayTracing.ush, строка 882 · function

```
void ConeTraceLumenScene(FConeTraceInput TraceInput,inout FConeTraceResult OutResult)
```

AST · строки 882–889

```
886 Вызывает ConeTraceLumenSceneCards(TraceInput, OutResult)
887 Вызывает ConeTraceLumenSceneHeightfields(TraceInput, OutResult)
888 Вызывает ConeTraceLumenSceneVoxels(TraceInput, OutResult)
```

<a id="sym-923877"></a>

## TanConeAngleToRoughness

Shaders/Private/Lumen/LumenTracingCommon.ush, строка 26 · function

```
float TanConeAngleToRoughness(float TanConeAngle)
```

AST · строки 26–30

```
29 Возвращает sqrt(saturate(TanConeAngle / (.5f * PI)))
```

<a id="sym-923878"></a>

## EvaluateSkyRadiance

Shaders/Private/Lumen/LumenTracingCommon.ush, строка 32 · function

```
float3 EvaluateSkyRadiance(float3 Direction)
```

AST · строки 32–48

```
34 Объявляет — float3 SkyRadiance = 0.0f;
36 Ветка препроцессора — #if ENABLE_DYNAMIC_SKY_LIGHT
37   Если (ReflectionStruct.SkyLightParameters.y > 0)
39     Объявляет — float SkyAverageBrightness = 1.0f;
40     Объявляет — float TanConeAngle = 0.0f;
41     Объявляет — float Roughness = TanConeAngleToRoughness(TanConeAngle);
43     Записывает в SkyRadiance значение GetSkyLightReflection(Direction, Roughness, SkyAverageBrightness)
47 Возвращает SkyRadiance
```

<a id="sym-923879"></a>

## ApplySkylightToTraceResult

Shaders/Private/Lumen/LumenTracingCommon.ush, строка 50 · function

```
void ApplySkylightToTraceResult(float3 ConeDirection,inout FConeTraceResult TraceResult)
```

AST · строки 50–62

```
52 Ветка препроцессора — #if ENABLE_DYNAMIC_SKY_LIGHT
53   Если (ReflectionStruct.SkyLightParameters.y > 0)
55     Объявляет — float SkyAverageBrightness = 1.0f;
56     Объявляет — float TanConeAngle = 0.0f;
57     Объявляет — float Roughness = TanConeAngleToRoughness(TanConeAngle);
59     Обновляет TraceResult.Lighting операцией += с GetSkyLightReflection(ConeDirection, Roughness, SkyAverageBrightness) * TraceResult.Transparency
```

<a id="sym-923880"></a>

## CalculateSkylightLeakingDistanceFactor

Shaders/Private/Lumen/LumenTracingCommon.ush, строка 72 · function

```
float CalculateSkylightLeakingDistanceFactor(float HitDistance)
```

Возвращает результат saturate с аргументами HitDistance * InvFullSkylightLeakingDistance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает saturate(HitDistance * InvFullSkylightLeakingDistance)
```

<a id="sym-923881"></a>

## GetSkylightLeaking

Shaders/Private/Lumen/LumenTracingCommon.ush, строка 77 · function

```
float3 GetSkylightLeaking(float3 ConeDirection,float HitDistance)
```

AST · строки 77–88

```
79 Объявляет — float3 Lighting = 0;
81 Если (ReflectionStruct.SkyLightParameters.y > 0 && any(SkylightLeakingColor > 0.0f))
83   Объявляет — float SkyAverageBrightness = 1.0f;
84   Записывает в Lighting значение GetSkyLightReflection(ConeDirection, SkylightLeakingRoughness, SkyAverageBrightness) * SkylightLeakingColor * CalculateSkylightLeakingDistanceFactor(HitDistance)
87 Возвращает Lighting
```

<a id="sym-923882"></a>

## GetSkylightLeakingForReflections

Shaders/Private/Lumen/LumenTracingCommon.ush, строка 92 · function

```
float3 GetSkylightLeakingForReflections(float3 ConeDirection,float3 HitNormal,float HitDistance)
```

AST · строки 92–103

```
94 Объявляет — float3 Lighting = 0;
95 Объявляет — float3 SkylightLeakingMult = View.SkyLightColor.rgb * SkylightLeakingColor * ReflectionSkylightLeakingAverageAlbedo;
97 Если (and(ReflectionStruct.SkyLightParameters.y > 0.0f, any(SkylightLeakingMult > 0.0f)))
99   Записывает в Lighting значение GetSkySHDiffuse(HitNormal) * SkylightLeakingMult
102 Возвращает Lighting
```

<a id="sym-923883"></a>

## ClampMaxRayIntensity

Shaders/Private/Lumen/LumenTracingCommon.ush, строка 105 · function

```
float3 ClampMaxRayIntensity(float3 Radiance,float MaxRayIntensity)
```

AST · строки 105–113

```
107 Объявляет — float MaxLighting = max3(Radiance.x, Radiance.y, Radiance.z);
108 Если (MaxLighting > MaxRayIntensity * View.OneOverPreExposure)
110   Обновляет Radiance операцией *= с MaxRayIntensity * View.OneOverPreExposure / MaxLighting
112 Возвращает Radiance
```

<a id="sym-923884"></a>

## GetFogOnLuminance

Shaders/Private/Lumen/LumenTracingCommon.ush, строка 115 · function

```
float3 GetFogOnLuminance(in float3 SurfaceLuminance,in float3 RayOrigin,in float3 RayDir,in float HitPosDistance,bool bIsHit)
```

AST · строки 115–128

```
117 Объявляет — const float ExcludeDistance = 0.0f;
120 Объявляет — float FoggingDistance = bIsHit ? HitPosDistance : max(MinDistanceForFoggingSky, HitPosDistance);
122 Объявляет — bool bOverrideOrigin = true;
123 Объявляет — float4 HeightFogInscatteringAndTransmittance = GetExponentialHeightFog(0, ExcludeDistance, 0, GetPrimaryView(), bOverrideOrigin, RayOrigin, RayDir, FoggingDistance);
125 Обновляет HeightFogInscatteringAndTransmittance.rgb операцией *= с View.PreExposure
127 Возвращает SurfaceLuminance * HeightFogInscatteringAndTransmittance.a + HeightFogInscatteringAndTransmittance.rgb
```

<a id="sym-923885"></a>

## MainVS

Shaders/Private/Lumen/LumenTranslucencyRadianceCacheMarkShaders.usf, строка 44 · function

```
void MainVS(FVertexFactoryInput Input,out FLumenTranslucencyRadianceCacheMarkVSToPS Output)
```

AST с фрагментами · строки 44–70

```
49 Объявляет — uint EyeIndex = 0;
50 Записывает в ResolvedView значение ResolveView()
52 Объявляет — FVertexFactoryIntermediates VFIntermediates = GetVertexFactoryIntermediates(Input);
53 Объявляет — float4 WorldPositionExcludingWPO = VertexFactoryGetWorldPosition(Input, VFIntermediates);
54 Объявляет — float4 WorldPosition = WorldPositionExcludingWPO;
55 Объявляет — float4 ClipSpacePosition;
57 Объявляет — float3x3 TangentToLocal = VertexFactoryGetTangentToLocal(Input, VFIntermediates);
58 Объявляет — FMaterialVertexParameters VertexParameters = GetMaterialVertexParameters(Input, VFIntermediates, WorldPosition.xyz, TangentToLocal);
60 Операция — ISOLATE { WorldPosition.xyz += GetMaterialWorldPositionOffset(VertexParameters)
63 Вызывает ApplyMaterialFirstPersonTransform(VertexParameters, WorldPosition.xyz)
64 Объявляет — float4 RasterizedWorldPosition = VertexFactoryGetRasterizedWorldPosition(Input, VFIntermediates, WorldPosition);
65 Записывает в ClipSpacePosition значение mul(RasterizedWorldPosition, ResolvedView.TranslatedWorldToClip)
66 Записывает в Output.Position значение ClipSpacePosition
```

<a id="sym-923886"></a>

## MarkTranslucencyLightingVoxel

Shaders/Private/Lumen/LumenTranslucencyRadianceCacheMarkShaders.usf, строка 72 · function

```
void MarkTranslucencyLightingVoxel(RWTexture3D<uint> MarkTexture,int3 VoxelCoord)
```

AST · строки 72–78

```
74 Если (all(VoxelCoord >= 0) && all(VoxelCoord < (int3)LumenTranslucencyRadianceCacheMarkPass.TranslucencyLightingVolumeSize))
76   Записывает в MarkTexture[VoxelCoord] значение 255
```

<a id="sym-923887"></a>

## MarkTranslucencyLightingVoxelTrilinear

Shaders/Private/Lumen/LumenTranslucencyRadianceCacheMarkShaders.usf, строка 80 · function

```
void MarkTranslucencyLightingVoxelTrilinear(RWTexture3D<uint> MarkTexture,float3 UVs)
```

AST · строки 80–93

```
82 Объявляет — float3 VoxelCoord = UVs / View.TranslucencyLightingVolumeMin[0].w;
83 Объявляет — int3 BottomCornerCoord = floor(VoxelCoord - 0.5f);
85 Вызывает MarkTranslucencyLightingVoxel(MarkTexture, BottomCornerCoord + int3(0, 0, 0))
86 Вызывает MarkTranslucencyLightingVoxel(MarkTexture, BottomCornerCoord + int3(0, 0, 1))
87 Вызывает MarkTranslucencyLightingVoxel(MarkTexture, BottomCornerCoord + int3(0, 1, 0))
88 Вызывает MarkTranslucencyLightingVoxel(MarkTexture, BottomCornerCoord + int3(0, 1, 1))
89 Вызывает MarkTranslucencyLightingVoxel(MarkTexture, BottomCornerCoord + int3(1, 0, 0))
90 Вызывает MarkTranslucencyLightingVoxel(MarkTexture, BottomCornerCoord + int3(1, 0, 1))
91 Вызывает MarkTranslucencyLightingVoxel(MarkTexture, BottomCornerCoord + int3(1, 1, 0))
92 Вызывает MarkTranslucencyLightingVoxel(MarkTexture, BottomCornerCoord + int3(1, 1, 1))
```

<a id="sym-923888"></a>

## CalcMaterialParametersEx

Shaders/Private/Lumen/LumenTranslucencyRadianceCacheMarkShaders.usf, строка 110 · prototype

```
CalcMaterialParametersEx(MaterialParameters,PixelMaterialInputs,SvPosition,ScreenPosition,bIsFrontFace,TranslatedWorldPosition,TranslatedWorldPosition)
```

Вхождение вызова · строки 110–110

```
110 В теле другой функции вызывается CalcMaterialParametersEx(MaterialParameters, PixelMaterialInputs, SvPosition, ScreenPosition, bIsFrontFace, TranslatedWorldPosition, TranslatedWorldPosition). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923889"></a>

## GetMaterialCoverageAndClipping

Shaders/Private/Lumen/LumenTranslucencyRadianceCacheMarkShaders.usf, строка 113 · prototype

```
GetMaterialCoverageAndClipping(MaterialParameters,PixelMaterialInputs)
```

Вхождение вызова · строки 113–113

```
113 В теле другой функции вызывается GetMaterialCoverageAndClipping(MaterialParameters, PixelMaterialInputs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923890"></a>

## MarkPositionUsedInIndirectionTexture

Shaders/Private/Lumen/LumenTranslucencyRadianceCacheMarkShaders.usf, строка 134 · prototype

```
MarkPositionUsedInIndirectionTexture(GetTranslatedWorldPosition (MaterialParameters),ClipmapIndex)
```

Вхождение вызова · строки 134–134

```
134 В теле другой функции вызывается MarkPositionUsedInIndirectionTexture(GetTranslatedWorldPosition(MaterialParameters), ClipmapIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923891"></a>

## ComputeVolumeUVs

Shaders/Private/Lumen/LumenTranslucencyRadianceCacheMarkShaders.usf, строка 145 · prototype

```
ComputeVolumeUVs(GetTranslatedWorldPosition (MaterialParameters),LightingPositionOffset,InnerVolumeUVs,OuterVolumeUVs,FinalLerpFactor)
```

Вхождение вызова · строки 145–145

```
145 В теле другой функции вызывается ComputeVolumeUVs(GetTranslatedWorldPosition(MaterialParameters), LightingPositionOffset, InnerVolumeUVs, OuterVolumeUVs, FinalLerpFactor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923892"></a>

## LUMEN_HARDWARE_RAY_TRACING_ENTRY

Shaders/Private/Lumen/LumenTranslucencyVolumeHardwareRayTracing.usf, строка 44 · function

```
LUMEN_HARDWARE_RAY_TRACING_ENTRY(LumenTranslucencyVolumeHardwareRayTracing)
```

AST с фрагментами · строки 44–160

```
46 Объявляет — uint OctahedralAtlasSizeX = TranslucencyGIGridSize.x * TranslucencyVolumeTracingOctahedronResolution;
48 Объявляет — uint3 DispatchThreadId = uint3(DispatchThreadIndex.x % OctahedralAtlasSizeX, DispatchThreadIndex.y, DispatchThreadIndex.x / OctahedralAtlasSizeX);
50 Операция — #define DEINTERLEAVED_VOLUME_TRACING 0
51 Ветка препроцессора — #if DEINTERLEAVED_VOLUME_TRACING
52   Объявляет — uint3 GridCoordinate = uint3(DispatchThreadId.xy % TranslucencyGIGridSize.xy, DispatchThreadId.z);
53   Объявляет — uint2 TraceTexelCoord = DispatchThreadId.xy / TranslucencyGIGridSize.xy;
54   Ветка препроцессора — #else
55     Объявляет — uint3 GridCoordinate = uint3(DispatchThreadId.xy / TranslucencyVolumeTracingOctahedronResolution, DispatchThreadId.z);
56     Объявляет — uint2 TraceTexelCoord = DispatchThreadId.xy - GridCoordinate.xy * TranslucencyVolumeTracingOctahedronResolution;
59 Если (all(GridCoordinate < TranslucencyGIGridSize) && all(TraceTexelCoord < TranslucencyVolumeTracingOctahedronResolution))
61   Объявляет — FRayTracedLightingResult TraceLightingResult;
62   Записывает в TraceLightingResult.Radiance значение 0
63   Записывает в TraceLightingResult.TraceHitDistance значение MaxTraceDistance
65   Если (IsFroxelVisible(GridCoordinate))
67     Объявляет — float3 LocalFrameJitterOffset = FrameJitterOffset.xyz;
68     Вызывает ApplyDepthConstraintsToOffset(GridCoordinate, LocalFrameJitterOffset)
69     Объявляет — float3 TranslatedWorldPosition = ComputeCellTranslatedWorldPosition(GridCoordinate, LocalFrameJitterOffset);
71     Объявляет — float2 ProbeUV;
72     Объявляет — float ConeHalfAngle;
73     Вызывает GetProbeTracingUV(TraceTexelCoord, GetProbeTexelCenter(GridCoordinate.xy), ProbeUV, ConeHalfAngle)
75     Объявляет — float3 WorldConeDirection = EquiAreaSphericalMapping(ProbeUV);
77     Объявляет — float TraceDistance = MaxTraceDistance;
79     Объявляет — FRadianceCacheCoverage Coverage;
80     Записывает в Coverage.bValid значение false
82     Ветка препроцессора — #if PROBE_SOURCE_MODE == PROBE_SOURCE_MODE_RADIANCE_CACHE
83       Записывает в Coverage значение GetRadianceCacheCoverageWithClipmapBias(TranslatedWorldPosition, WorldConeDirection, RadianceCacheClipmapBias, .5f)
85       Если (Coverage.bValid)
87         Записывает в TraceDistance значение min(TraceDistance, Coverage.MinTraceDistanceBeforeInterpolation)
91     Объявляет — FRayDesc Ray;
92     Записывает в Ray.Origin значение TranslatedWorldPosition
93     Записывает в Ray.Direction значение WorldConeDirection
94     Записывает в Ray.TMin значение 0
95     Записывает в Ray.TMax значение TraceDistance
97     Объявляет — FRayCone RayCone = (FRayCone)0;
98     Записывает в RayCone значение PropagateRayCone(RayCone, ConeHalfAngle, 0.0)
100     Объявляет — const uint LinearCoord = GridCoordinate.y * TranslucencyGIGridSize.x + GridCoordinate.x;
102     Объявляет — FRayTracedLightingContext Context = CreateRayTracedLightingContext( RayCone, GridCoordinate.xy, LinearCoord, /*CullingMode*/ RAY_FLAG_NONE, // Disable culling in order to minimize leaking when rays start inside walls MaxTraversalIterations, MeshSectionVisibilityTest != 0);
110     Ветка препроцессора — #if DIM_LIGHTING_MODE == LIGHTING_FROM_SURFACE_CACHE
112       Ветка препроцессора — #if LUMEN_HARDWARE_INLINE_RAYTRACING
113         Записывает в Context.HitGroupData значение HitGroupData
114         Записывает в Context.RayTracingSceneMetadata значение RayTracingSceneMetadata
115         Записывает в Context.RWInstanceHitCountBuffer значение RWInstanceHitCountBuffer
117       Записывает в TraceLightingResult значение TraceSurfaceCacheRay(TLAS, Ray, Context)
119       Ветка препроцессора — #else
121         Записывает в TraceLightingResult значение TraceAndCalculateRayTracedLighting(TLAS, FarFieldTLAS, Ray, Context, DIM_LIGHTING_MODE, false)
125     Если (!TraceLightingResult.bIsHit)
127       Объявляет — float Transparency = 1.0f;
129       Ветка препроцессора — #if PROBE_SOURCE_MODE == PROBE_SOURCE_MODE_RADIANCE_CACHE
130         Если (Coverage.bValid)
132           Вызывает SampleRadianceCacheAndApply(Coverage, TranslatedWorldPosition, WorldConeDirection, ConeHalfAngle, /*RandomScalarForStochasticIterpolation*/ 0.5f, TraceLightingResult.Radiance, Transparency, TraceLightingResult.TraceHitDistance)
134         Фрагмент с неоднозначным синтаксисом — else
137       Объявляет — FConeTraceResult TraceResult;
138       Записывает в TraceResult.Lighting значение TraceLightingResult.Radiance
139       Записывает в TraceResult.Transparency значение Transparency
140       Вызывает ApplySkylightToTraceResult(WorldConeDirection, TraceResult)
141       Записывает в TraceLightingResult.Radiance значение TraceResult.Lighting
145     Обновляет TraceLightingResult.Radiance операцией += с GetSkylightLeaking(WorldConeDirection, TraceLightingResult.TraceHitDistance)
146     Обновляет TraceLightingResult.Radiance операцией *= с View.PreExposure
148     Объявляет — float MaxLighting = max3(TraceLightingResult.Radiance.x, TraceLightingResult.Radiance.y, TraceLightingResult.Radiance.z);
150     Если (MaxLighting > MaxRayIntensity)
152       Обновляет TraceLightingResult.Radiance операцией *= с MaxRayIntensity / MaxLighting
156   Объявляет — uint3 WriteCoord = uint3(GridCoordinate.xy * TranslucencyVolumeTracingOctahedronResolution + TraceTexelCoord, GridCoordinate.z);
157   Записывает в RWVolumeTraceRadiance[WriteCoord] значение QuantizeForFloatRenderTarget(TraceLightingResult.Radiance, int3(WriteCoord.xy, WriteCoord.z * 8 + View.StateFrameIndexMod8))
158   Записывает в RWVolumeTraceHitDistance[WriteCoord] значение min(TraceLightingResult.TraceHitDistance, MaxHalfFloat)
```

<a id="sym-923893"></a>

## MarkPositionUsedInIndirectionTexture

Shaders/Private/Lumen/LumenTranslucencyVolumeLighting.usf, строка 65 · prototype

```
MarkPositionUsedInIndirectionTexture(TranslatedWorldPosition,ClipmapIndex)
```

Вхождение вызова · строки 65–65

```
65 В теле другой функции вызывается MarkPositionUsedInIndirectionTexture(TranslatedWorldPosition, ClipmapIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923894"></a>

## ApplyDepthConstraintsToOffset

Shaders/Private/Lumen/LumenTranslucencyVolumeLighting.usf, строка 99 · prototype

```
ApplyDepthConstraintsToOffset(GridCoordinate,LocalFrameJitterOffset)
```

Вхождение вызова · строки 99–99

```
99 В теле другой функции вызывается ApplyDepthConstraintsToOffset(GridCoordinate, LocalFrameJitterOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923895"></a>

## RayTraceGlobalDistanceField

Shaders/Private/Lumen/LumenTranslucencyVolumeLighting.usf, строка 133 · prototype

```
RayTraceGlobalDistanceField(TraceInput,TraceResult)
```

Вхождение вызова · строки 133–133

```
133 В теле другой функции вызывается RayTraceGlobalDistanceField(TraceInput, TraceResult). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923896"></a>

## ApplySkylightToTraceResult

Shaders/Private/Lumen/LumenTranslucencyVolumeLighting.usf, строка 149 · prototype

```
ApplySkylightToTraceResult(WorldConeDirection,TraceResult)
```

Вхождение вызова · строки 149–149

```
149 В теле другой функции вызывается ApplySkylightToTraceResult(WorldConeDirection, TraceResult). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923897"></a>

## GaussianWeight1d

Shaders/Private/Lumen/LumenTranslucencyVolumeLighting.usf, строка 181 · function

```
float GaussianWeight1d(float Distance)
```

AST · строки 181–187

```
183 Объявляет — const float StandardDev = SpatialFilterGaussParams.x;
184 Объявляет — const float InvStandardDevSquaredTimes2 = SpatialFilterGaussParams.y;
185 Объявляет — const float InvStandardDevTimesSqrt2 = SpatialFilterGaussParams.z;
186 Возвращает InvStandardDevTimesSqrt2 * exp(-Distance * Distance * InvStandardDevSquaredTimes2)
```

<a id="sym-923898"></a>

## ComputeDepthFromZSlice

Shaders/Private/Lumen/LumenTranslucencyVolumeLightingShared.ush, строка 29 · function

```
float ComputeDepthFromZSlice(float ZSlice)
```

AST · строки 29–33

```
31 Объявляет — float SliceDepth = (exp2(ZSlice / TranslucencyGIGridZParams.z) - TranslucencyGIGridZParams.y) / TranslucencyGIGridZParams.x;
32 Возвращает SliceDepth
```

<a id="sym-923899"></a>

## ComputeZSliceFromDepth

Shaders/Private/Lumen/LumenTranslucencyVolumeLightingShared.ush, строка 35 · function

```
float ComputeZSliceFromDepth(float SliceDepth)
```

AST · строки 35–39

```
37 Объявляет — float ZSlice = log2(SliceDepth * TranslucencyGIGridZParams.x + TranslucencyGIGridZParams.y) * TranslucencyGIGridZParams.z;
38 Возвращает ZSlice
```

<a id="sym-923900"></a>

## ComputeCellTranslatedWorldPosition

Shaders/Private/Lumen/LumenTranslucencyVolumeLightingShared.ush, строка 41 · function

```
float3 ComputeCellTranslatedWorldPosition(uint3 GridCoordinate,float3 CellOffset,out float SceneDepth)
```

AST · строки 41–51

```
43 Объявляет — float2 VolumeUV = (GridCoordinate.xy + CellOffset.xy) / TranslucencyGIGridSize.xy;
44 Объявляет — float2 VolumeNDC = (VolumeUV * 2 - 1) * float2(1, -1);
46 Записывает в SceneDepth значение ComputeDepthFromZSlice(GridCoordinate.z + CellOffset.z)
48 Объявляет — float TileDeviceZ = ConvertToDeviceZ(SceneDepth);
49 Объявляет — float4 CenterPosition = mul(float4(VolumeNDC, TileDeviceZ, 1), UnjitteredClipToTranslatedWorld);
50 Возвращает CenterPosition.xyz / CenterPosition.w
```

<a id="sym-923901"></a>

## ComputeCellTranslatedWorldPosition

Shaders/Private/Lumen/LumenTranslucencyVolumeLightingShared.ush, строка 53 · function

```
float3 ComputeCellTranslatedWorldPosition(uint3 GridCoordinate,float3 CellOffset)
```

AST · строки 53–57

```
55 Объявляет — float Unused;
56 Возвращает ComputeCellTranslatedWorldPosition(GridCoordinate, CellOffset, Unused)
```

<a id="sym-923902"></a>

## ComputeCellWorldPosition

Shaders/Private/Lumen/LumenTranslucencyVolumeLightingShared.ush, строка 59 · function

```
float3 ComputeCellWorldPosition(uint3 GridCoordinate,float3 CellOffset)
```

AST · строки 59–62

```
61 Возвращает ComputeCellTranslatedWorldPosition(GridCoordinate, CellOffset) - DFHackToFloat(PrimaryView.PreViewTranslation)
```

<a id="sym-923903"></a>

## ApplyDepthConstraintsToOffset

Shaders/Private/Lumen/LumenTranslucencyVolumeLightingShared.ush, строка 65 · function

```
void ApplyDepthConstraintsToOffset(float3 GridCoordinate,inout float3 LocalFrameJitterOffset)
```

AST · строки 65–87

```
67 Если (GridCenterOffsetFromDepthBuffer >= 0.0)
69   Объявляет — float4 GridSampleClip = mul(float4(ComputeCellTranslatedWorldPosition(GridCoordinate, LocalFrameJitterOffset), 1), View.TranslatedWorldToClip);
70   Объявляет — float3 GridSampleScreen = GridSampleClip.xyz / GridSampleClip.w;
71   Объявляет — float3 GridSampleUVz = float3(GridSampleScreen.xy * View.ScreenPositionScaleBias.xy + View.ScreenPositionScaleBias.wz, GridSampleScreen.z);
72   Объявляет — float GridSampleSceneDepth = ConvertFromDeviceZ(SceneTexturesStruct.SceneDepthTexture.SampleLevel(SceneTexturesStruct_SceneDepthTextureSampler, GridSampleUVz.xy, 0).r);
74   Объявляет — float DepthGridCoordinateWithZOffset = ComputeZSliceFromDepth(GridSampleSceneDepth) - GridCenterOffsetFromDepthBuffer;
76   Объявляет — float3 GridCoordinateOffset = float3(GridCoordinate) + LocalFrameJitterOffset;
78   Объявляет — const float DepthToSampleGridOffset = DepthGridCoordinateWithZOffset - GridCoordinateOffset.z;
79   Если (DepthToSampleGridOffset < 0.0 // Move the sample forward only if the depth buffer grid coordinate is closer, && (-DepthToSampleGridOffset < GridCenterOffsetThresholdToAcceptDepthBufferOffset) // But only if it is less than N slice away (to not bring all the sample behind forward) )
84     Обновляет LocalFrameJitterOffset.z операцией += с DepthToSampleGridOffset
```

<a id="sym-923904"></a>

## ComputeTranslucencyGIVolumeUV

Shaders/Private/Lumen/LumenTranslucencyVolumeLightingShared.ush, строка 89 · function

```
float3 ComputeTranslucencyGIVolumeUV(float3 WorldPosition,float4x4 WorldToClip,out float3 ScreenUV)
```

AST · строки 89–101

```
91 Объявляет — float4 NDCPosition = mul(float4(WorldPosition, 1), WorldToClip);
92 Обновляет NDCPosition.xy операцией /= с NDCPosition.w
94 Записывает в ScreenUV.xy значение NDCPosition.xy * float2(.5f, -.5f) + .5f
95 Объявляет — float2 ResourceUV = min(ScreenUV.xy * TranslucencyGIScreenToResourceUV, TranslucencyGIScreenToResourceMaxUV);
97 Объявляет — float NormalizedZSlice = log2(NDCPosition.w * TranslucencyGIGridZParams.x + TranslucencyGIGridZParams.y) * TranslucencyGIGridZParams.z / (float)TranslucencyGIGridSize.z;
98 Записывает в ScreenUV.z значение NormalizedZSlice
100 Возвращает float3(ResourceUV, NormalizedZSlice)
```

<a id="sym-923905"></a>

## GetProbeTracingUV

Shaders/Private/Lumen/LumenTranslucencyVolumeLightingShared.ush, строка 103 · function

```
void GetProbeTracingUV(float2 TracingTexelCoord,float2 ProbeTexelCenter,out float2 ProbeUV,out float ConeHalfAngle)
```

AST · строки 103–112

```
109 Записывает в ProbeUV значение (TracingTexelCoord + ProbeTexelCenter) / float(TranslucencyVolumeTracingOctahedronResolution)
111 Записывает в ConeHalfAngle значение acosFast(1.0f - 1.0f / (float)(TranslucencyVolumeTracingOctahedronResolution * TranslucencyVolumeTracingOctahedronResolution))
```

<a id="sym-923906"></a>

## GetProbeTexelCenter

Shaders/Private/Lumen/LumenTranslucencyVolumeLightingShared.ush, строка 114 · function

```
float2 GetProbeTexelCenter(uint2 GridCoordinate)
```

Возвращает результат BlueNoiseVec2 с аргументами GridCoordinate, FroxelDirectionJitterFrameIndex < 0 ? 0 : FroxelDirectionJitterFrameIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает BlueNoiseVec2(GridCoordinate, FroxelDirectionJitterFrameIndex < 0 ? 0 : FroxelDirectionJitterFrameIndex)
```

<a id="sym-923907"></a>

## GetMaxVisibleDepth

Shaders/Private/Lumen/LumenTranslucencyVolumeLightingShared.ush, строка 121 · function

```
float GetMaxVisibleDepth(uint2 GridCoordinate)
```

AST · строки 121–126

```
123 Объявляет — float2 HZBScreenUV = (GridCoordinate.xy + .5f) * (1U << TranslucencyGIGridPixelSizeShift) * View.ViewSizeAndInvSize.zw * ViewportUVToHZBBufferUV;
124 Объявляет — float TrilinearFootprintMipBias = 1.0f;
125 Возвращает ConvertFromDeviceZ(FurthestHZBTexture.SampleLevel(GlobalPointClampedSampler, HZBScreenUV, HZBMipLevel + TrilinearFootprintMipBias).x)
```

<a id="sym-923908"></a>

## IsFroxelVisible

Shaders/Private/Lumen/LumenTranslucencyVolumeLightingShared.ush, строка 128 · function

```
bool IsFroxelVisible(uint3 GridCoordinate)
```

AST · строки 128–139

```
130 Операция — #define HZB_OCCLUSION_TEST 1
131 Ветка препроцессора — #if HZB_OCCLUSION_TEST
132   Объявляет — float MaxVisibleDepth = GetMaxVisibleDepth(GridCoordinate.xy);
133   Объявляет — float TrilinearFootprintBias = -1.0f;
134   Объявляет — float FroxelMinSceneDepth = ComputeDepthFromZSlice(max((float)GridCoordinate.z + TrilinearFootprintBias, 0.0f));
135   Возвращает FroxelMinSceneDepth < MaxVisibleDepth
136   Ветка препроцессора — #else
137     Возвращает true
```

<a id="sym-923909"></a>

## IsLumenTranslucencyGIEnabled

Shaders/Private/Lumen/LumenTranslucencyVolumeShared.ush, строка 20 · function

```
bool IsLumenTranslucencyGIEnabled()
```

Результат определяет оператор > для левого операнда LumenGIVolumeStruct.TranslucencyGIGridSize.z и правого операнда 0.

AST · строки 20–23

```
22 Возвращает LumenGIVolumeStruct.TranslucencyGIGridSize.z > 0
```

<a id="sym-923910"></a>

## ComputeTranslucencyGIVolumeUV

Shaders/Private/Lumen/LumenTranslucencyVolumeShared.ush, строка 25 · function

```
float3 ComputeTranslucencyGIVolumeUV(FDFVector3 WorldPosition,FDFInverseMatrix WorldToClip)
```

AST · строки 25–36

```
27 Объявляет — float4 NDCPosition = DFMultiplyDemote(MakeDFVector(WorldPosition, 1.0f), WorldToClip);
28 Обновляет NDCPosition.xy операцией /= с NDCPosition.w
30 Объявляет — float2 ScreenUV = NDCPosition.xy * float2(.5f, -.5f) + .5f;
31 Объявляет — float2 ResourceUV = min(ScreenUV * LumenGIVolumeStruct.TranslucencyGIScreenToResourceUV, LumenGIVolumeStruct.TranslucencyGIScreenToResourceMaxUV);
33 Объявляет — float NormalizedZSlice = log2(NDCPosition.w * LumenGIVolumeStruct.TranslucencyGIGridZParams.x + LumenGIVolumeStruct.TranslucencyGIGridZParams.y) * LumenGIVolumeStruct.TranslucencyGIGridZParams.z / (float)LumenGIVolumeStruct.TranslucencyGIGridSize.z;
35 Возвращает float3(ResourceUV, NormalizedZSlice)
```

<a id="sym-923911"></a>

## GetTranslucencyGIVolumeLighting

Shaders/Private/Lumen/LumenTranslucencyVolumeShared.ush, строка 38 · function

```
FTwoBandSHVectorRGB GetTranslucencyGIVolumeLighting(FDFVector3 WorldPosition,FDFInverseMatrix WorldToClip,bool bTemporalFiltered)
```

AST · строки 38–68

```
40 Объявляет — float3 VolumeUV = ComputeTranslucencyGIVolumeUV(WorldPosition, WorldToClip);
42 Объявляет — float3 AmbientLightingVector;
43 Объявляет — float3 DirectionalLightingVector;
45 Если (bTemporalFiltered)
47   Записывает в AmbientLightingVector значение Texture3DSampleLevel(LumenGIVolumeStruct.TranslucencyGIVolumeHistory0, LumenTransLightVolumeSharedSampler, VolumeUV, 0).xyz
48   Записывает в DirectionalLightingVector значение Texture3DSampleLevel(LumenGIVolumeStruct.TranslucencyGIVolumeHistory1, LumenTransLightVolumeSharedSampler, VolumeUV, 0).xyz
50 Иначе
52   Записывает в AmbientLightingVector значение Texture3DSampleLevel(LumenGIVolumeStruct.TranslucencyGIVolume0, LumenTransLightVolumeSharedSampler, VolumeUV, 0).xyz
53   Записывает в DirectionalLightingVector значение Texture3DSampleLevel(LumenGIVolumeStruct.TranslucencyGIVolume1, LumenTransLightVolumeSharedSampler, VolumeUV, 0).xyz
57 Объявляет — FTwoBandSHVectorRGB TranslucentLighting;
58 Записывает в TranslucentLighting.R.V.x значение AmbientLightingVector.r
59 Записывает в TranslucentLighting.G.V.x значение AmbientLightingVector.g
60 Записывает в TranslucentLighting.B.V.x значение AmbientLightingVector.b
61 Объявляет — float3 NormalizedAmbientColor = AmbientLightingVector.rgb / ( Luminance( AmbientLightingVector.rgb ) + 0.00001f );
64 Записывает в TranslucentLighting.R.V.yzw значение DirectionalLightingVector.rgb * NormalizedAmbientColor.r
65 Записывает в TranslucentLighting.G.V.yzw значение DirectionalLightingVector.rgb * NormalizedAmbientColor.g
66 Записывает в TranslucentLighting.B.V.yzw значение DirectionalLightingVector.rgb * NormalizedAmbientColor.b
67 Возвращает TranslucentLighting
```

<a id="sym-923912"></a>

## DownsampledCoordToScreenUV

Shaders/Private/Lumen/LumenUpsample.ush, строка 17 · function

```
float2 DownsampledCoordToScreenUV(uint2 DownsampledCoord,uint DownsampleFactor)
```

AST · строки 17–22

```
19 Объявляет — uint2 ScreenCoord = DownsampledCoord * DownsampleFactor + GetDownsampledCoordJitter(DownsampledCoord, DownsampleFactor);
20 Объявляет — float2 ScreenUV = (ScreenCoord + 0.5f) * View.BufferSizeAndInvSize.zw;
21 Возвращает ScreenUV
```

<a id="sym-923913"></a>

## GetNormalWeight

Shaders/Private/Lumen/LumenUpsample.ush, строка 27 · function

```
float GetNormalWeight(float3 SceneWorldNormal,uint2 DownsampledScreenCoord)
```

AST · строки 27–35

```
29 Объявляет — float3 SampleWorldNormal = normalize(DecodeNormal(DownsampledSceneWorldNormal[DownsampledScreenCoord]));
31 Объявляет — float AngleBetweenNormals = acosFast(saturate(dot(SampleWorldNormal, SceneWorldNormal)));
32 Объявляет — float NormalWeight = 1.0f - saturate(AngleBetweenNormals);
34 Возвращает Pow2(NormalWeight)
```

<a id="sym-923914"></a>

## GetStochasticBilinearOffsetForUpsample

Shaders/Private/Lumen/LumenUpsample.ush, строка 37 · function

```
uint2 GetStochasticBilinearOffsetForUpsample(uint2 SvPosition,float2 ScreenUV,float3 TranslatedWorldPosition,float3 WorldNormal,float SceneDepth,float RandomScalar,uint DownsampleFactor)
```

AST · строки 37–91

```
40 Объявляет — float4 UpsampleWeights = 0.0f;
42 Объявляет — int2 DownsampledCoord00 = floor(ScreenUV * View.BufferSizeAndInvSize.xy / DownsampleFactor - 0.5f);
43 Объявляет — float2 DownsampledGatherUV = (DownsampledCoord00 + 1.0f) * DownsampledBufferInvSize;
45 Объявляет — float4 CornerDepths = DownsampledSceneDepth.GatherRed(GlobalPointClampedSampler, DownsampledGatherUV).wzxy;
47 Объявляет — int2 ScreenCoordOffset = SvPosition - DownsampledCoord00 * 2;
48 Объявляет — int2 SampleOffset00 = GetDownsampledCoordJitter(DownsampledCoord00 + uint2(0, 0), DownsampleFactor) + uint2(0, 0) * 2 - ScreenCoordOffset;
49 Объявляет — int2 SampleOffset10 = GetDownsampledCoordJitter(DownsampledCoord00 + uint2(1, 0), DownsampleFactor) + uint2(1, 0) * 2 - ScreenCoordOffset;
50 Объявляет — int2 SampleOffset01 = GetDownsampledCoordJitter(DownsampledCoord00 + uint2(0, 1), DownsampleFactor) + uint2(0, 1) * 2 - ScreenCoordOffset;
51 Объявляет — int2 SampleOffset11 = GetDownsampledCoordJitter(DownsampledCoord00 + uint2(1, 1), DownsampleFactor) + uint2(1, 1) * 2 - ScreenCoordOffset;
54 Записывает в UpsampleWeights.x значение (2.0f - abs(SampleOffset00.x)) * (2.0f - abs(SampleOffset00.y))
55 Записывает в UpsampleWeights.y значение (2.0f - abs(SampleOffset10.x)) * (2.0f - abs(SampleOffset10.y))
56 Записывает в UpsampleWeights.z значение (2.0f - abs(SampleOffset01.x)) * (2.0f - abs(SampleOffset01.y))
57 Записывает в UpsampleWeights.w значение (2.0f - abs(SampleOffset11.x)) * (2.0f - abs(SampleOffset11.y))
59 Объявляет — float4 DepthWeights = 0.0f;
61 Объявляет — float4 ScenePlane = float4(WorldNormal, dot(TranslatedWorldPosition, WorldNormal));
63 Объявляет — float3 Position00 = GetTranslatedWorldPositionFromScreenUV(DownsampledCoordToScreenUV(DownsampledCoord00 + uint2(0, 0), DownsampleFactor), CornerDepths.x);
64 Объявляет — float3 Position10 = GetTranslatedWorldPositionFromScreenUV(DownsampledCoordToScreenUV(DownsampledCoord00 + uint2(1, 0), DownsampleFactor), CornerDepths.y);
65 Объявляет — float3 Position01 = GetTranslatedWorldPositionFromScreenUV(DownsampledCoordToScreenUV(DownsampledCoord00 + uint2(0, 1), DownsampleFactor), CornerDepths.z);
66 Объявляет — float3 Position11 = GetTranslatedWorldPositionFromScreenUV(DownsampledCoordToScreenUV(DownsampledCoord00 + uint2(1, 1), DownsampleFactor), CornerDepths.w);
68 Объявляет — float4 PlaneDistances;
69 Записывает в PlaneDistances.x значение abs(dot(float4(Position00, -1), ScenePlane))
70 Записывает в PlaneDistances.y значение abs(dot(float4(Position10, -1), ScenePlane))
71 Записывает в PlaneDistances.z значение abs(dot(float4(Position01, -1), ScenePlane))
72 Записывает в PlaneDistances.w значение abs(dot(float4(Position11, -1), ScenePlane))
74 Объявляет — float4 RelativeDepthDifference = PlaneDistances / SceneDepth;
76 Записывает в DepthWeights значение select(CornerDepths > 0.0f, exp2(-10000.0f * (RelativeDepthDifference * RelativeDepthDifference)), 0.0f)
78 Обновляет UpsampleWeights операцией *= с DepthWeights
80 Объявляет — float4 NormalWeights = 1.0f;
82 Записывает в NormalWeights.x значение GetNormalWeight(WorldNormal, DownsampledCoord00 + uint2(0, 0))
83 Записывает в NormalWeights.y значение GetNormalWeight(WorldNormal, DownsampledCoord00 + uint2(1, 0))
84 Записывает в NormalWeights.z значение GetNormalWeight(WorldNormal, DownsampledCoord00 + uint2(0, 1))
85 Записывает в NormalWeights.w значение GetNormalWeight(WorldNormal, DownsampledCoord00 + uint2(1, 1))
87 Обновляет UpsampleWeights операцией *= с NormalWeights
90 Возвращает GetStochasticBilinearOffset(RandomScalar, UpsampleWeights)
```

<a id="sym-923915"></a>

## SampleVirtualTextureLayer

Shaders/Private/Lumen/LumenVirtualTextureCommon.ush, строка 8 · function

```
float4 SampleVirtualTextureLayer(float2 InSampleUV,Texture2D InTexture,SamplerState InSampler,Texture2D<uint4> InPageTable,Texture2D<uint> InPageTableIndirection,uint InAdaptive,uint4 InUniforms,uint4 PageTableUniform0,uint4 PageTableUniform1,out uint OutSampledMipLevel)
```

AST · строки 8–47

```
20 Объявляет — VTPageTableResult PageTable;
22 Если (InAdaptive == 0)
24   Записывает в PageTable значение TextureLoadVirtualPageTableLevel( InPageTable, VTPageTableUniform_Unpack(PageTableUniform0, PageTableUniform1), InSampleUV, VTADDRESSMODE_CLAMP, VTADDRESSMODE_CLAMP, 0.0f)
32 Иначе
34   Записывает в PageTable значение TextureLoadVirtualPageTableAdaptiveLevel( InPageTable, InPageTableIndirection, VTPageTableUniform_Unpack(PageTableUniform0, PageTableUniform1), InSampleUV, VTADDRESSMODE_CLAMP, VTADDRESSMODE_CLAMP, 0.0f)
44 Записывает в OutSampledMipLevel значение IsValid(PageTable, 0) ? PageTable.PageTableValue[0].x & 0xf : 0xffffffff
46 Возвращает TextureVirtualSample(InTexture, InSampler, PageTable, 0, VTUniform_Unpack(InUniforms))
```

<a id="sym-923916"></a>

## SampleHeightVirtualTexture

Shaders/Private/Lumen/LumenVirtualTextureCommon.ush, строка 61 · function

```
void SampleHeightVirtualTexture(float3 InWorldPos,out bool bOutInsideVolume,out uint OutSampledMipLevel,out float OutWorldHeight)
```

AST · строки 61–100

```
67 Записывает в bOutInsideVolume значение false
68 Записывает в OutWorldHeight значение 0.0f
71 Объявляет — const float4x4 WorldToUVTransform = HeightVirtualTextureWorldToUVTransform;
72 Объявляет — const float3 UnpackOrigin = WorldToUVTransform[0].xyz;
73 Объявляет — const float3 UnpackU = WorldToUVTransform[1].xyz;
74 Объявляет — const float3 UnpackV = WorldToUVTransform[2].xyz;
75 Объявляет — const float3 LWCTile = (float3)0;
77 Объявляет — const FDFVector3 LWCWorldPos = DFFromTileOffset_Hack(MakeLWCVector3(LWCTile, InWorldPos));
78 Объявляет — const FDFVector3 LWCUVOrigin = DFFromTileOffset_Hack(MakeLWCVector3(HeightVirtualTextureLWCTile, UnpackOrigin));
79 Объявляет — const float2 SampleUV = VirtualTextureWorldToUV(LWCWorldPos, LWCUVOrigin, UnpackU, UnpackV);
82 Записывает в bOutInsideVolume значение all(SampleUV > 0.0f) && all(SampleUV < 1.0f)
85 Объявляет — float4 LayerSample = SampleVirtualTextureLayer( SampleUV, HeightVirtualTexture, HeightVirtualTextureSampler, HeightVirtualTexturePageTable, HeightVirtualTexturePageTableIndirection, HeightVirtualTextureAdaptive, HeightVirtualTextureUniforms, HeightVirtualTexturePackedUniform0, HeightVirtualTexturePackedUniform1, OutSampledMipLevel);
98 Объявляет — const float2 UnpackScaleBias = WorldToUVTransform[3].xy;
99 Записывает в OutWorldHeight значение VirtualTextureUnpackHeight(LayerSample, UnpackScaleBias)
```

<a id="sym-923917"></a>

## ConeTraceLumenSceneCards

Shaders/Private/Lumen/LumenVisualize.usf, строка 109 · prototype

```
ConeTraceLumenSceneCards(TraceInput,TraceResult)
```

Вхождение вызова · строки 109–109

```
109 В теле другой функции вызывается ConeTraceLumenSceneCards(TraceInput, TraceResult). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923918"></a>

## ConeTraceLumenSceneHeightfields

Shaders/Private/Lumen/LumenVisualize.usf, строка 121 · prototype

```
ConeTraceLumenSceneHeightfields(TraceInput,TraceResult)
```

Вхождение вызова · строки 121–121

```
121 В теле другой функции вызывается ConeTraceLumenSceneHeightfields(TraceInput, TraceResult). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923919"></a>

## ConeTraceLumenSceneVoxels

Shaders/Private/Lumen/LumenVisualize.usf, строка 125 · prototype

```
ConeTraceLumenSceneVoxels(TraceInput,TraceResult)
```

Вхождение вызова · строки 125–125

```
125 В теле другой функции вызывается ConeTraceLumenSceneVoxels(TraceInput, TraceResult). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923920"></a>

## ApplySkylightToTraceResult

Shaders/Private/Lumen/LumenVisualize.usf, строка 134 · prototype

```
ApplySkylightToTraceResult(CameraVector,TraceResult)
```

Вхождение вызова · строки 134–134

```
134 В теле другой функции вызывается ApplySkylightToTraceResult(CameraVector, TraceResult). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923921"></a>

## Newline

Shaders/Private/Lumen/LumenVisualize.usf, строка 231 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 231–231

```
231 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923922"></a>

## Newline

Shaders/Private/Lumen/LumenVisualize.usf, строка 232 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 232–232

```
232 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923923"></a>

## Newline

Shaders/Private/Lumen/LumenVisualize.usf, строка 235 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 235–235

```
235 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923924"></a>

## Newline

Shaders/Private/Lumen/LumenVisualize.usf, строка 238 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 238–238

```
238 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923925"></a>

## Newline

Shaders/Private/Lumen/LumenVisualize.usf, строка 241 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 241–241

```
241 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923926"></a>

## Newline

Shaders/Private/Lumen/LumenVisualize.usf, строка 244 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 244–244

```
244 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923927"></a>

## LumenVisualizationFinalize

Shaders/Private/Lumen/LumenVisualize.ush, строка 19 · function

```
ISOLATE void LumenVisualizationFinalize(uint2 OutputScreenCoord,float2 ViewportUV,float3 CameraVector,inout float3 FinalColor)
```

AST · строки 19–76

```
25 Ветка препроцессора — #if ENABLE_VISUALIZE_MODE
26   Объявляет — const int2 DebugScreenCoord = View.CursorPosition.x >= 0 ? View.CursorPosition : View.BufferSizeAndInvSize.xy / 2;
27   Объявляет — FShaderPrintContext DebugContext = InitShaderPrintContext(all(OutputScreenCoord == DebugScreenCoord), float2(0.6, 0.1));
28   Если (DebugContext.bIsActive && VisualizeMode == VISUALIZE_MODE_ALBEDO)
30     Вызывает Print(DebugContext, TEXT("LinearDiffuseColor: "))
31     Вызывает Print(DebugContext, FinalColor)
34   Если (VisualizeMode == VISUALIZE_MODE_ALBEDO)
36     Записывает в FinalColor значение LinearToSrgbBranchless(FinalColor)
38   Иначе
38     Если (VisualizeMode == VISUALIZE_MODE_NORMALS || VisualizeMode == VISUALIZE_MODE_GEOMETRY_NORMALS)
43     Иначе
46       Записывает в FinalColor значение VisualizeTonemap(FinalColor)
49   Если (VisualizeMode == VISUALIZE_MODE_DEDICATED_REFLECTION_RAYS)
51     Объявляет — float2 GBufferCoord = clamp(ViewportUV * View.ViewRectMinAndSize.zw, 0, View.ViewRectMinAndSize.zw) + View.ViewRectMinAndSize.xy;
52     Объявляет — float2 GBufferUV = GBufferCoord * View.BufferSizeAndInvSize.zw;
53     Объявляет — const FLumenMaterialData Material = ReadMaterialDataFromSceneTextures(GBufferCoord, GBufferUV);
55     Объявляет — float3 LightDirection = float3(0.707, 0.0, 0.707);
56     Объявляет — float Lighting = 0.5 * dot(LightDirection, Material.WorldNormal) + 0.5;
57     Записывает в FinalColor.xyz значение sqrt(Luminance(Material.DiffuseAlbedo) * Lighting * 1.5)
60     Если (Material.IsValid())
62       Если (LumenCombineReflectionsAlpha(Material.Roughness, Material.bHasBackfaceDiffuse) > 0.0f || IsClearCoat(Material))
64         Записывает в FinalColor.rgb значение Material.bHasBackfaceDiffuse ? float3(0, 1, 0) : float3(1, 0, 0)
65         Обновляет FinalColor.rgb операцией *= с (1.0f - Material.Roughness) * 0.8f + 0.2f
70     Если (Material.DeviceZ == 0.0)
72       Записывает в FinalColor.rgb значение VisualizeTonemap(EvaluateSkyRadiance(CameraVector))
```

<a id="sym-923928"></a>

## CreateTileData

Shaders/Private/Lumen/LumenVisualizeHardwareRayTracing.usf, строка 55 · function

```
FTileData CreateTileData(uint2 TileCoord)
```

AST · строки 55–61

```
57 Объявляет — FTileData TileData;
58 Записывает в TileData.TileCoord значение TileCoord
60 Возвращает TileData
```

<a id="sym-923929"></a>

## PackTileData

Shaders/Private/Lumen/LumenVisualizeHardwareRayTracing.usf, строка 68 · function

```
FTileDataPacked PackTileData(FTileData TileData)
```

AST · строки 68–74

```
70 Объявляет — FTileDataPacked TileDataPacked;
71 Записывает в TileDataPacked.PackedData значение ((TileData.TileCoord.y & 0xFFFF) << 16) | (TileData.TileCoord.x & 0xFFFF)
73 Возвращает TileDataPacked
```

<a id="sym-923930"></a>

## UnpackTileData

Shaders/Private/Lumen/LumenVisualizeHardwareRayTracing.usf, строка 76 · function

```
FTileData UnpackTileData(FTileDataPacked TileDataPacked)
```

AST · строки 76–83

```
78 Объявляет — FTileData TileData;
79 Записывает в TileData.TileCoord.x значение TileDataPacked.PackedData & 0xFFFF
80 Записывает в TileData.TileCoord.y значение (TileDataPacked.PackedData >> 16) & 0xFFFF
82 Возвращает TileData
```

<a id="sym-923931"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenVisualizeHardwareRayTracing.usf, строка 98 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923932"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenVisualizeHardwareRayTracing.usf, строка 108 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923933"></a>

## CreateRayData

Shaders/Private/Lumen/LumenVisualizeHardwareRayTracing.usf, строка 127 · function

```
FRayData CreateRayData(uint2 TraceCoord)
```

AST · строки 127–133

```
129 Объявляет — FRayData RayData;
130 Записывает в RayData.TraceCoord значение TraceCoord
132 Возвращает RayData
```

<a id="sym-923934"></a>

## PackRayData

Shaders/Private/Lumen/LumenVisualizeHardwareRayTracing.usf, строка 140 · function

```
FRayDataPacked PackRayData(FRayData RayData)
```

AST · строки 140–147

```
142 Объявляет — FRayDataPacked RayDataPacked;
143 Записывает в RayDataPacked.PackedData значение (RayData.TraceCoord.x & 0xFFFF) | ((RayData.TraceCoord.y & 0xFFFF) << 16)
146 Возвращает RayDataPacked
```

<a id="sym-923935"></a>

## UnpackRayData

Shaders/Private/Lumen/LumenVisualizeHardwareRayTracing.usf, строка 149 · function

```
FRayData UnpackRayData(FRayDataPacked RayDataPacked)
```

AST · строки 149–156

```
151 Объявляет — FRayData RayData;
152 Записывает в RayData.TraceCoord.x значение RayDataPacked.PackedData & 0xFFFF
153 Записывает в RayData.TraceCoord.y значение (RayDataPacked.PackedData >> 16) & 0xFFFF
155 Возвращает RayData
```

<a id="sym-923936"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenVisualizeHardwareRayTracing.usf, строка 177 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923937"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenVisualizeHardwareRayTracing.usf, строка 200 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923938"></a>

## InterlockedAdd

Shaders/Private/Lumen/LumenVisualizeHardwareRayTracing.usf, строка 204 · prototype

```
InterlockedAdd(RWRayAllocator[0],SharedRayAllocator,SharedGroupOffset)
```

Вхождение вызова · строки 204–204

```
204 В теле другой функции вызывается InterlockedAdd(RWRayAllocator[0], SharedRayAllocator, SharedGroupOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923939"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenVisualizeHardwareRayTracing.usf, строка 206 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923940"></a>

## FLumenVisualizeCompactRaysIndirectArgsCS

Shaders/Private/Lumen/LumenVisualizeHardwareRayTracing.usf, строка 221 · function

```
[numthreads (1,1,1)]void FLumenVisualizeCompactRaysIndirectArgsCS()
```

AST · строки 221–224

```
223 Вызывает WriteDispatchIndirectArgs(RWCompactRaysIndirectArgs, 0, (RayAllocator[0] + THREADGROUP_SIZE_1D - 1) / THREADGROUP_SIZE_1D, 1, 1)
```

<a id="sym-923941"></a>

## CreateTraceData

Shaders/Private/Lumen/LumenVisualizeHardwareRayTracing.usf, строка 250 · function

```
FTraceDataLocal CreateTraceData(float TraceDistance,uint MaterialId,bool bIsHit,bool bIsValidMeshCardIndex,bool bIsFarField)
```

AST · строки 250–260

```
252 Объявляет — FTraceDataLocal TraceData;
253 Записывает в TraceData.TraceDistance значение TraceDistance
254 Записывает в TraceData.MaterialId значение MaterialId
255 Записывает в TraceData.bIsHit значение bIsHit
256 Записывает в TraceData.bIsValidMeshCardIndex значение bIsValidMeshCardIndex
257 Записывает в TraceData.bIsFarField значение bIsFarField
259 Возвращает TraceData
```

<a id="sym-923942"></a>

## PackTraceData

Shaders/Private/Lumen/LumenVisualizeHardwareRayTracing.usf, строка 262 · function

```
FTraceDataLocalPacked PackTraceData(FTraceDataLocal TraceData)
```

AST · строки 262–273

```
264 Объявляет — FTraceDataLocalPacked TraceDataPacked;
265 Записывает в TraceDataPacked.PackedData[0] значение (asuint(TraceData.TraceDistance) & 0xFFFFFFF8) | (TraceData.bIsHit ? 0x01 : 0) | (TraceData.bIsValidMeshCardIndex ? 0x02 : 0) | (TraceData.bIsFarField ? 0x04 : 0)
270 Записывает в TraceDataPacked.PackedData[1] значение TraceData.MaterialId
272 Возвращает TraceDataPacked
```

<a id="sym-923943"></a>

## UnpackTraceData

Shaders/Private/Lumen/LumenVisualizeHardwareRayTracing.usf, строка 275 · function

```
FTraceDataLocal UnpackTraceData(FTraceDataLocalPacked TraceDataPacked)
```

AST · строки 275–285

```
277 Объявляет — FTraceDataLocal TraceData;
278 Записывает в TraceData.TraceDistance значение asfloat(asuint(TraceDataPacked.PackedData[0] & 0xFFFFFFFc))
279 Записывает в TraceData.bIsHit значение (TraceDataPacked.PackedData[0] & 0x01) != 0
280 Записывает в TraceData.bIsValidMeshCardIndex значение (TraceDataPacked.PackedData[0] & 0x02) != 0
281 Записывает в TraceData.bIsFarField значение (TraceDataPacked.PackedData[0] & 0x04) != 0
282 Записывает в TraceData.MaterialId значение TraceDataPacked.PackedData[1]
284 Возвращает TraceData
```

<a id="sym-923944"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenVisualizeHardwareRayTracing.usf, строка 309 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923945"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenVisualizeHardwareRayTracing.usf, строка 332 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923946"></a>

## InterlockedAdd

Shaders/Private/Lumen/LumenVisualizeHardwareRayTracing.usf, строка 336 · prototype

```
InterlockedAdd(RWCompactedRayAllocator[0],SharedRayAllocator,SharedGroupOffset)
```

Вхождение вызова · строки 336–336

```
336 В теле другой функции вызывается InterlockedAdd(RWCompactedRayAllocator[0], SharedRayAllocator, SharedGroupOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923947"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenVisualizeHardwareRayTracing.usf, строка 338 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923948"></a>

## FLumenVisualizeBucketRaysByMaterialIdIndirectArgsCS

Shaders/Private/Lumen/LumenVisualizeHardwareRayTracing.usf, строка 357 · function

```
[numthreads (1,1,1)]void FLumenVisualizeBucketRaysByMaterialIdIndirectArgsCS()
```

AST · строки 357–361

```
359 Объявляет — const uint ElementsPerGroup = THREADGROUP_SIZE_1D * ELEMENTS_PER_THREAD;
360 Вызывает WriteDispatchIndirectArgs(RWBucketRaysByMaterialIdIndirectArgs, 0, (RayAllocator[0] + ElementsPerGroup - 1) / ElementsPerGroup, 1, 1)
```

<a id="sym-923949"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenVisualizeHardwareRayTracing.usf, строка 386 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923950"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenVisualizeHardwareRayTracing.usf, строка 407 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923951"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/LumenVisualizeHardwareRayTracing.usf, строка 417 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923952"></a>

## LUMEN_HARDWARE_RAY_TRACING_ENTRY

Shaders/Private/Lumen/LumenVisualizeHardwareRayTracing.usf, строка 475 · function

```
LUMEN_HARDWARE_RAY_TRACING_ENTRY(LumenVisualizeHardwareRayTracing)
```

AST · строки 475–664

```
477 Объявляет — uint GroupIndex = DispatchThreadIndex.x;
478 Объявляет — uint ThreadIndex = DispatchThreadIndex.y;
479 Объявляет — uint RayIndex = GroupIndex * THREADGROUP_SIZE_1D + ThreadIndex;
481 Если (RayIndex < RayAllocator[0])
483   Объявляет — FRayData RayData = UnpackRayData(RayDataPacked[RayIndex]);
484   Объявляет — uint2 TraceCoord = RayData.TraceCoord;
485   Объявляет — uint2 OutputScreenCoord = TraceCoord + OutputViewOffset;
488   Объявляет — float2 ViewportUV = (TraceCoord + 0.5f) / OutputViewSize + float2(0.5, -0.5) * View.TemporalAAJitter.xy;
489   Объявляет — float2 BufferUV = (ViewportUV * View.ViewRectMinAndSize.zw + View.ViewRectMinAndSize.xy) * View.BufferSizeAndInvSize.zw;
491   Если (!IsInsideVisualizeRect(TraceCoord, OutputViewSize, OutputViewOffset))
493     Завершает вызов без значения
496   Объявляет — FRayDesc Ray = CreatePrimaryRay(BufferUV);
498   Объявляет — float ClippedNearFieldMaxTraceDistance = ClipAndDitherNearFieldMaxTraceDistance( Ray.Origin, Ray.Direction, TraceCoord, NearFieldSceneRadius, MaxTraceDistance, NearFieldMaxTraceDistanceDitherScale);
506   Записывает в Ray.TMax значение min(Ray.TMax, ClippedNearFieldMaxTraceDistance)
507   Ветка препроцессора — #if DIM_HIT_LIGHTING
508     Объявляет — FTraceDataLocal TraceData = UnpackTraceData(TraceDataPacked[RayIndex]);
509     Объявляет — const float Epsilon = 0.5;
510     Записывает в Ray.TMin значение max(TraceData.TraceDistance - Epsilon, 0)
513   Объявляет — FRayCone RayCone = (FRayCone)0;
514   Записывает в RayCone.SpreadAngle значение View.EyeToPixelSpreadAngle
515   Объявляет — int LinearCoord = TraceCoord.y * View.BufferSizeAndInvSize.x + TraceCoord.x;
517   Объявляет — uint CullingMode = RAY_FLAG_NONE;
518   Если (VisualizeCullingMode == 1)
520     Записывает в CullingMode значение RAY_FLAG_CULL_BACK_FACING_TRIANGLES
522   Иначе
522     Если (VisualizeCullingMode == 2)
524       Записывает в CullingMode значение RAY_FLAG_CULL_FRONT_FACING_TRIANGLES
527   Объявляет — FRayTracedLightingContext Context = CreateRayTracedLightingContext( RayCone, TraceCoord, LinearCoord, CullingMode, MaxTraversalIterations, MeshSectionVisibilityTest != 0);
535   Записывает в Context.bHiResSurface значение VisualizeHiResSurface != 0
536   Записывает в Context.MaxReflectionBounces значение MaxReflectionBounces
538   Ветка препроцессора — #if RECURSIVE_REFRACTION_TRACES
539     Записывает в Context.MaxRefractionBounces значение MaxRefractionBounces
540     Обновляет Context.InstanceMask операцией |= с RAY_TRACING_MASK_TRANSLUCENT
543   Объявляет — FRayTracedLightingResult Result = CreateRayTracedLightingResult(Ray);
544   Ветка препроцессора — #if DIM_HIT_LIGHTING
546     Если (TraceData.bIsFarField)
548       Записывает в Context.bIsFarFieldRay значение true
549       Записывает в Ray.TMax значение FarFieldMaxTraceDistance
552     Записывает в Context.bHitLightingDirectLighting значение HitLightingDirectLighting != 0
553     Записывает в Context.bHitLightingSkylight значение HitLightingSkylight != 0
554     Записывает в Context.bUseReflectionCaptures значение UseReflectionCaptures != 0
555     Записывает в Context.bForceOpaque значение HitLightingForceOpaque
556     Записывает в Context.HitLightingShadowMode значение HitLightingShadowMode
557     Записывает в Context.HitLightingShadowTranslucencyMode значение HitLightingShadowTranslucencyMode
558     Записывает в Context.HitLightingShadowMaxTraceDistance значение MaxTraceDistance
560     Записывает в Result значение TraceAndCalculateRayTracedLighting(TLAS, FarFieldTLAS, Ray, Context)
562     Операция — #define DEBUG_VISUAL_ASSERT_ON_RETRACE_MISS 0
563     Ветка препроцессора — #if DEBUG_VISUAL_ASSERT_ON_RETRACE_MISS && DIM_HIT_LIGHTING
565       Если (TraceData.bIsHit && !Result.bIsHit)
567         Записывает в Result.Radiance значение float3(10, 0, 10)
568         Записывает в Result.bIsHit значение true
573     Ветка препроцессора — #else
575       Ветка препроцессора — #if LUMEN_HARDWARE_INLINE_RAYTRACING
576         Записывает в Context.HitGroupData значение HitGroupData
577         Записывает в Context.RayTracingSceneMetadata значение RayTracingSceneMetadata
580       Записывает в Result значение TraceSurfaceCacheRay(TLAS, Ray, Context)
582       Операция — #define DEBUG_VISUALIZE_BACKFACE_HITS 0
583       Ветка препроцессора — #if DEBUG_VISUALIZE_BACKFACE_HITS
584         Если (Result.bIsHit)
586           Записывает в Result.Radiance значение (Result.bFrontface || Result.bHitTwoSided) ? 0 : float3(1, 0, 0)
590       Ветка препроцессора — #if ENABLE_FAR_FIELD_TRACING
591         Если (!Result.bIsHit)
593           Записывает в Ray.TMin значение Result.TraceHitDistance
594           Записывает в Ray.TMax значение FarFieldMaxTraceDistance
595           Записывает в Result значение TraceSurfaceCacheFarFieldRay(FarFieldTLAS, Ray, Context)
601   Ветка препроцессора — #if !DIM_HIT_LIGHTING
602     Записывает в RWTraceDataPacked[RayIndex] значение PackTraceData(CreateTraceData(Result.TraceHitDistance, Result.MaterialShaderIndex, Result.bIsHit, Result.bIsRadianceCompleted, Result.bIsFarField))
605   Объявляет — FConeTraceResult TraceResult;
606   Записывает в TraceResult.Lighting значение Result.Radiance
607   Записывает в TraceResult.Transparency значение 1
608   Записывает в TraceResult.OpaqueHitDistance значение Result.TraceHitDistance
611   Ветка препроцессора — #if DIM_HAIRSTRANDS_VOXEL
613     Объявляет — float HairTraceDistance = min(Ray.TMax, TraceResult.OpaqueHitDistance);
615     Объявляет — bool bHairHit;
616     Объявляет — float HairTransparency;
617     Объявляет — float HairHitT;
619     Вызывает TraceHairVoxels( TraceCoord, Result.TraceHitDistance, Ray.Origin, Ray.Direction, HairTraceDistance, true, bHairHit, HairTransparency, HairHitT)
630     Если (bHairHit && HairHitT < HairTraceDistance)
632       Обновляет TraceResult.Lighting операцией *= с HairTransparency
633       Обновляет TraceResult.Transparency операцией *= с HairTransparency
634       Записывает в TraceResult.OpaqueHitDistance значение min(HairHitT, TraceResult.OpaqueHitDistance)
639   Если (ApplySkylightStage != 0 && !Result.bIsHit)
641     Вызывает ApplySkylightToTraceResult(Ray.Direction, TraceResult)
644   Операция — #define DEBUG_VISUALIZE_SKYLIGHT_LEAKING 0
645   Ветка препроцессора — #if DEBUG_VISUALIZE_SKYLIGHT_LEAKING
646     Обновляет TraceResult.Lighting операцией += с GetSkylightLeaking(Ray.Direction, TraceResult.OpaqueHitDistance)
649   Обновляет TraceResult.Lighting операцией *= с View.PreExposure
651   Если (SampleHeightFog > 0)
653     Записывает в TraceResult.Lighting.rgb значение GetFogOnLuminance(TraceResult.Lighting.rgb, Ray.Origin, Ray.Direction, TraceResult.OpaqueHitDistance, Result.bIsHit)
656   Вызывает LumenVisualizationFinalize( OutputScreenCoord, ViewportUV, Ray.Direction, TraceResult.Lighting)
662   Записывает в RWRadiance[OutputScreenCoord] значение TraceResult.Lighting
```

<a id="sym-923953"></a>

## GetProbeTranslatedWorldPositionForVisualization

Shaders/Private/Lumen/LumenVisualizeRadianceCache.usf, строка 88 · function

```
float3 GetProbeTranslatedWorldPositionForVisualization(uint3 ProbeCoord,uint ProbeIndex)
```

AST · строки 88–97

```
90 Объявляет — const float3 ClipmapCornerTWS = ClipmapCornerTWSAndCellSizeForVisualization.xyz;
91 Объявляет — const float CellSize = ClipmapCornerTWSAndCellSizeForVisualization.w;
93 Объявляет — const float3 CornerTranslatedWorldPosition = ClipmapCornerTWS;
95 Объявляет — const float3 CornerToProbe = ((ProbeCoord + 0.5f) * CellSize);
96 Возвращает CornerTranslatedWorldPosition + CornerToProbe + ProbeWorldOffset[ProbeIndex].xyz
```

<a id="sym-923954"></a>

## WriteTraceForVisualization

Shaders/Private/Lumen/LumenVisualizeTraces.ush, строка 11 · function

```
void WriteTraceForVisualization(uint TraceIndex,float3 WorldPosition,float3 WorldDirection,float TraceHitDistance,float3 TraceRadiance)
```

AST · строки 11–16

```
13 Записывает в RWVisualizeTracesData[TraceIndex * VISUALIZE_TRACE_DATA_STRIDE + 0] значение float4(WorldPosition, 0)
14 Записывает в RWVisualizeTracesData[TraceIndex * VISUALIZE_TRACE_DATA_STRIDE + 1] значение float4(WorldDirection * TraceHitDistance, 0)
15 Записывает в RWVisualizeTracesData[TraceIndex * VISUALIZE_TRACE_DATA_STRIDE + 2] значение float4(TraceRadiance, 0)
```

<a id="sym-923955"></a>

## SetHardwareRayTracingIndirectArgs

Shaders/Private/Lumen/Radiosity/LumenRadiosity.usf, строка 22 · function

```
void SetHardwareRayTracingIndirectArgs(uint ArgIndex,uint NumThreads,uint ThreadGroupSize)
```

AST · строки 22–27

```
24 Объявляет — uint NumGroups = (NumThreads + HardwareRayTracingThreadGroupSize - 1) / HardwareRayTracingThreadGroupSize;
25 Объявляет — int3 DispatchDimension = GetRayTracingThreadCountWrapped(NumGroups, ThreadGroupSize);
26 Вызывает WriteDispatchIndirectArgs(RWDispatchRadiosityTilesIndirectArgs, ArgIndex, DispatchDimension)
```

<a id="sym-923956"></a>

## UnswizzleTexelTraceCoords

Shaders/Private/Lumen/Radiosity/LumenRadiosity.usf, строка 92 · prototype

```
UnswizzleTexelTraceCoords(DispatchThreadId,RadiosityTileIndex,CoordInRadiosityTile,TraceTexelCoord)
```

Вхождение вызова · строки 92–92

```
92 В теле другой функции вызывается UnswizzleTexelTraceCoords(DispatchThreadId, RadiosityTileIndex, CoordInRadiosityTile, TraceTexelCoord). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923957"></a>

## RayTraceGlobalDistanceField

Shaders/Private/Lumen/Radiosity/LumenRadiosity.usf, строка 132 · prototype

```
RayTraceGlobalDistanceField(TraceInput,TraceResult)
```

Вхождение вызова · строки 132–132

```
132 В теле другой функции вызывается RayTraceGlobalDistanceField(TraceInput, TraceResult). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923958"></a>

## CalculatePlaneWeight

Shaders/Private/Lumen/Radiosity/LumenRadiosity.usf, строка 175 · function

```
float CalculatePlaneWeight(float3 WorldPosition,float3 WorldNormal,float3 ProbeWorldPosition)
```

AST · строки 175–182

```
177 Объявляет — float4 TexelPlane = float4(WorldNormal, dot(ProbeWorldPosition, WorldNormal));
178 Объявляет — float PlaneDistance = abs(dot(float4(WorldPosition, -1), TexelPlane));
179 Объявляет — float RelativeDistance = max(PlaneDistance / (length(ProbeWorldPosition - WorldPosition) + .01f), .1f);
180 Объявляет — float DepthWeight = exp2(ProbePlaneWeightingDepthScale * (RelativeDistance * RelativeDistance));
181 Возвращает DepthWeight > .01f ? 1 : 0
```

<a id="sym-923959"></a>

## SampleTraceRadianceAtlas

Shaders/Private/Lumen/Radiosity/LumenRadiosity.usf, строка 184 · function

```
void SampleTraceRadianceAtlas(FRadiosityTexel GatherProbeTexel,uint2 GatherProbeAtlasCoord,uint ResLevelPageTableOffset,uint2 ResLevelSizeInProbes,int2 ProbeCoordInCard,uint2 TraceTexelCoord,float InterpolationWeight,inout float3 Radiance,inout float WeightSum)
```

AST · строки 184–247

```
195 Если (all(ProbeCoordInCard >= 0))
197   Объявляет — uint2 ResLevelSizeInPages = (ResLevelSizeInProbes * ProbeSpacingInCardTexels) / PHYSICAL_PAGE_SIZE;
198   Объявляет — uint2 CoordInCard = ProbeCoordInCard * ProbeSpacingInCardTexels;
200   Объявляет — uint2 PageCoordInCard = CoordInCard / PHYSICAL_PAGE_SIZE;
205   Объявляет — uint LinearCardPageIndex = PageCoordInCard.x + PageCoordInCard.y * ResLevelSizeInPages.x;
206   Объявляет — FLumenCardPageData CardPage = GetLumenCardPageData(ResLevelPageTableOffset + LinearCardPageIndex);
209   Если (CardPage.bMapped && CardPage.LastIndirectLightingUpdateFrameIndex != 0)
212     Объявляет — uint2 CoordInCardPage = CoordInCard - (PageCoordInCard * PHYSICAL_PAGE_SIZE) + GetProbeJitter(CardPage.IndirectLightingTemporalIndex);
213     Объявляет — uint2 ProbeAtlasCoord = ((uint2)CardPage.PhysicalAtlasCoord + CoordInCardPage) >> ProbeSpacingInCardTexelsDivideShift;
215     Объявляет — FRadiosityTexel ProbeTexel = GetRadiosityTexel(CardPage, CoordInCardPage);
217     Если (ProbeTexel.bInsideAtlas && ProbeTexel.bValid)
219       Объявляет — float Weight = InterpolationWeight;
221       Ветка препроцессора — #if FILTERING_PLANE_WEIGHTING
223         Объявляет — float PlaneWeight = CalculatePlaneWeight(GatherProbeTexel.WorldPosition, GatherProbeTexel.WorldNormal, ProbeTexel.WorldPosition);
224         Записывает в Weight значение min(Weight, PlaneWeight)
228       Ветка препроцессора — #if FILTERING_PROBE_OCCLUSION
230         Объявляет — float VisibilityWeight = CalculateProbeVisibility(GatherProbeTexel.WorldPosition, ProbeTexel, ProbeAtlasCoord);
231         Записывает в Weight значение min(Weight, VisibilityWeight)
233         Объявляет — float VisibilityWeight2 = CalculateProbeVisibility(ProbeTexel.WorldPosition, GatherProbeTexel, GatherProbeAtlasCoord);
234         Записывает в Weight значение min(Weight, VisibilityWeight2)
238       Если (Weight > 0)
240         Обновляет Radiance операцией += с TraceRadianceAtlas[ProbeAtlasCoord * HemisphereProbeResolution + TraceTexelCoord] * Weight
241         Обновляет WeightSum операцией += с Weight
```

<a id="sym-923960"></a>

## UnswizzleTexelTraceCoords

Shaders/Private/Lumen/Radiosity/LumenRadiosity.usf, строка 260 · prototype

```
UnswizzleTexelTraceCoords(DispatchThreadId,RadiosityTileIndex,CoordInRadiosityTile,TraceTexelCoord)
```

Вхождение вызова · строки 260–260

```
260 В теле другой функции вызывается UnswizzleTexelTraceCoords(DispatchThreadId, RadiosityTileIndex, CoordInRadiosityTile, TraceTexelCoord). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923961"></a>

## UnswizzleRadiosityTileIndex

Shaders/Private/Lumen/Radiosity/LumenRadiosity.usf, строка 342 · prototype

```
UnswizzleRadiosityTileIndex(DispatchThreadId,RadiosityTileIndex,CoordInRadiosityTile)
```

Вхождение вызова · строки 342–342

```
342 В теле другой функции вызывается UnswizzleRadiosityTileIndex(DispatchThreadId, RadiosityTileIndex, CoordInRadiosityTile). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-923962"></a>

## GetRadiosityProbeSH

Shaders/Private/Lumen/Radiosity/LumenRadiosity.usf, строка 391 · function

```
FTwoBandSHVectorRGB GetRadiosityProbeSH(uint2 RadiosityProbeAtlasCoord)
```

AST · строки 391–403

```
393 Объявляет — float4 SHRed = RadiosityProbeSHRedAtlas.Load(int3(RadiosityProbeAtlasCoord, 0));
394 Объявляет — float4 SHGreen = RadiosityProbeSHGreenAtlas.Load(int3(RadiosityProbeAtlasCoord, 0));
395 Объявляет — float4 SHBlue = RadiosityProbeSHBlueAtlas.Load(int3(RadiosityProbeAtlasCoord, 0));
397 Объявляет — FTwoBandSHVectorRGB IrradianceSH;
398 Записывает в IrradianceSH.R.V значение SHRed
399 Записывает в IrradianceSH.G.V значение SHGreen
400 Записывает в IrradianceSH.B.V значение SHBlue
402 Возвращает IrradianceSH
```

<a id="sym-923963"></a>

## SampleRadiositySH

Shaders/Private/Lumen/Radiosity/LumenRadiosity.usf, строка 405 · function

```
void SampleRadiositySH(uint2 TexelCoordInCard,float3 TexelWorldPosition,float3 TexelNormal,uint ResLevelPageTableOffset,uint2 ResLevelSizeInProbes,uint2 ProbeCoordInCard,float InterpolationWeight,inout FTwoBandSHVectorRGB IrradianceSH,inout float WeightSum,inout float3 Debug)
```

AST · строки 405–465

```
417 Если (all(ProbeCoordInCard < ResLevelSizeInProbes))
419   Объявляет — uint2 ResLevelSizeInPages = (ResLevelSizeInProbes * ProbeSpacingInCardTexels) / PHYSICAL_PAGE_SIZE;
422   Объявляет — uint2 PageCoordInCard = (ProbeCoordInCard * ProbeSpacingInCardTexels) / PHYSICAL_PAGE_SIZE;
423   Объявляет — uint LinearCardPageIndex = PageCoordInCard.x + PageCoordInCard.y * ResLevelSizeInPages.x;
424   Объявляет — FLumenCardPageData CardPage = GetLumenCardPageData(ResLevelPageTableOffset + LinearCardPageIndex);
427   Если (CardPage.bMapped && CardPage.LastIndirectLightingUpdateFrameIndex != 0)
430     Объявляет — uint2 CoordInCardPage = ProbeCoordInCard * ProbeSpacingInCardTexels - (PageCoordInCard * PHYSICAL_PAGE_SIZE) + GetProbeJitter(CardPage.IndirectLightingTemporalIndex);
431     Объявляет — uint2 ProbeAtlasCoord = ((uint2)CardPage.PhysicalAtlasCoord + CoordInCardPage) >> ProbeSpacingInCardTexelsDivideShift;
433     Если (all(CoordInCardPage < CardPage.SizeInTexels))
435       Объявляет — FRadiosityTexel NeighborProbeTexel = GetRadiosityTexel(CardPage, CoordInCardPage);
437       Если (NeighborProbeTexel.bInsideAtlas && NeighborProbeTexel.bValid)
439         Объявляет — float Weight = InterpolationWeight;
441         Ветка препроцессора — #if INTERPOLATION_PLANE_WEIGHTING
443           Объявляет — float PlaneWeight = CalculatePlaneWeight(TexelWorldPosition, TexelNormal, NeighborProbeTexel.WorldPosition);
444           Записывает в Weight значение min(Weight, PlaneWeight)
448         Ветка препроцессора — #if INTERPOLATION_PROBE_OCCLUSION
450           Объявляет — float VisibilityWeight = CalculateProbeVisibility(TexelWorldPosition, NeighborProbeTexel, ProbeAtlasCoord);
451           Записывает в Weight значение min(Weight, VisibilityWeight)
455         Если (Weight > 0.0f)
457           Объявляет — FTwoBandSHVectorRGB ProbeSH = GetRadiosityProbeSH(ProbeAtlasCoord);
458           Записывает в IrradianceSH значение AddSH(IrradianceSH, MulSH(ProbeSH, Weight))
459           Обновляет WeightSum операцией += с Weight
```

<a id="sym-923964"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/Radiosity/LumenRadiosity.usf, строка 509 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-923965"></a>

## PackRadiosityTileData

Shaders/Private/Lumen/Radiosity/LumenRadiosity.ush, строка 67 · function

```
uint PackRadiosityTileData(FRadiosityTileData TileData)
```

AST · строки 67–73

```
69 Объявляет — uint Packed = TileData.CardPageIndex;
70 Обновляет Packed операцией |= с (TileData.TileCoord.x << 22u)
71 Обновляет Packed операцией |= с (TileData.TileCoord.y << 27u)
72 Возвращает Packed
```

<a id="sym-923966"></a>

## UnpackRadiosityTileData

Shaders/Private/Lumen/Radiosity/LumenRadiosity.ush, строка 75 · function

```
FRadiosityTileData UnpackRadiosityTileData(uint Packed)
```

AST · строки 75–82

```
77 Объявляет — FRadiosityTileData TileData;
78 Записывает в TileData.CardPageIndex значение Packed & 0x003FFFFF
79 Записывает в TileData.TileCoord.x значение BitFieldExtractU32(Packed, 5, 22)
80 Записывает в TileData.TileCoord.y значение BitFieldExtractU32(Packed, 5, 27)
81 Возвращает TileData
```

<a id="sym-923967"></a>

## GetRadiosityTileCount

Shaders/Private/Lumen/Radiosity/LumenRadiosity.ush, строка 84 · function

```
uint GetRadiosityTileCount(uint ViewIndex)
```

Возвращает результат индексирования RadiosityTileAllocator значением ViewIndex. Проверка допустимости индекса внутри оператора [] зависит от типа RadiosityTileAllocator.

AST · строки 84–87

```
86 Возвращает RadiosityTileAllocator[ViewIndex]
```

<a id="sym-923968"></a>

## GetProbeJitter

Shaders/Private/Lumen/Radiosity/LumenRadiosity.ush, строка 90 · function

```
uint2 GetProbeJitter(uint IndirectLightingTemporalIndex)
```

AST · строки 90–94

```
92 Объявляет — uint TemporalIndex = (FixedJitterIndex < 0 ? IndirectLightingTemporalIndex : FixedJitterIndex);
93 Возвращает Hammersley16(TemporalIndex % MaxFramesAccumulated, MaxFramesAccumulated, uint2(0x4ae4, 0x9bdb)) * ProbeSpacingInCardTexels
```

<a id="sym-923969"></a>

## GetRadiosityTile

Shaders/Private/Lumen/Radiosity/LumenRadiosity.ush, строка 96 · function

```
FRadiosityTileData GetRadiosityTile(uint TileIndex)
```

Возвращает результат UnpackRadiosityTileData с аргументами RadiosityTileData[ViewIndex * MaxRadiosityTiles + TileIndex]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает UnpackRadiosityTileData(RadiosityTileData[ViewIndex * MaxRadiosityTiles + TileIndex])
```

<a id="sym-923970"></a>

## UnswizzleRadiosityTileIndex

Shaders/Private/Lumen/Radiosity/LumenRadiosity.ush, строка 101 · function

```
void UnswizzleRadiosityTileIndex(uint RadiosityProbeIndex,inout uint RadiosityTileIndex,inout uint2 CoordInRadiosityTile)
```

AST · строки 101–114

```
106 Объявляет — uint NumProbesPerTile = RadiosityTileSizeInProbes * RadiosityTileSizeInProbes;
107 Записывает в RadiosityTileIndex значение RadiosityProbeIndex / NumProbesPerTile
108 Объявляет — uint LinearIndexInRadiosityTile = RadiosityProbeIndex - RadiosityTileIndex * NumProbesPerTile;
109 Объявляет — uint2 ProbeCoord = uint2(LinearIndexInRadiosityTile % RadiosityTileSizeInProbes, LinearIndexInRadiosityTile / RadiosityTileSizeInProbes);
111 Объявляет — FRadiosityTileData RadiosityTile = GetRadiosityTile(RadiosityTileIndex);
112 Объявляет — FLumenCardPageData CardPage = GetLumenCardPageData(RadiosityTile.CardPageIndex);
113 Записывает в CoordInRadiosityTile значение ProbeCoord * ProbeSpacingInCardTexels + GetProbeJitter(CardPage.IndirectLightingTemporalIndex)
```

<a id="sym-923971"></a>

## UnswizzleTexelTraceCoords

Shaders/Private/Lumen/Radiosity/LumenRadiosity.ush, строка 116 · function

```
void UnswizzleTexelTraceCoords(uint DispatchThreadId,inout uint RadiosityTileIndex,inout uint2 CoordInRadiosityTile,inout uint2 TraceTexelCoord)
```

AST · строки 116–128

```
122 Объявляет — uint RadiosityProbeIndex = DispatchThreadId / NumTracesPerProbe;
124 Вызывает UnswizzleRadiosityTileIndex(RadiosityProbeIndex, RadiosityTileIndex, CoordInRadiosityTile)
126 Объявляет — uint LinearTexelIndex = DispatchThreadId - RadiosityProbeIndex * NumTracesPerProbe;
127 Записывает в TraceTexelCoord значение uint2(LinearTexelIndex % HemisphereProbeResolution, LinearTexelIndex / HemisphereProbeResolution)
```

<a id="sym-923972"></a>

## GetRadiosityTexel

Shaders/Private/Lumen/Radiosity/LumenRadiosity.ush, строка 145 · function

```
FRadiosityTexel GetRadiosityTexel(FLumenCardPageData CardPage,uint2 CoordInCardPage)
```

AST · строки 145–208

```
147 Объявляет — FRadiosityTexel RadiosityTexel = (FRadiosityTexel)0;
148 Записывает в RadiosityTexel.bInsideAtlas значение false
149 Записывает в RadiosityTexel.bHeightfield значение false
150 Записывает в RadiosityTexel.bValid значение false
151 Записывает в RadiosityTexel.WorldPosition значение float3(0.0f, 0.0f, 0.0f)
152 Записывает в RadiosityTexel.WorldNormal значение float3(0.0f, 0.0f, 0.0f)
154 Объявляет — FLumenCardData Card = GetLumenCardData(CardPage.CardIndex);
155 Объявляет — float2 AtlasUV = CardPage.PhysicalAtlasUVRect.xy + CardPage.PhysicalAtlasUVTexelScale * (CoordInCardPage + 0.5f * RADIOSITY_ATLAS_DOWNSAMPLE_FACTOR);
156 Объявляет — float2 CardUV = CardPage.CardUVRect.xy + CardPage.CardUVTexelScale * (CoordInCardPage + 0.5f * RADIOSITY_ATLAS_DOWNSAMPLE_FACTOR);
158 Если (all(CoordInCardPage < (uint2)CardPage.SizeInTexels))
160   Записывает в RadiosityTexel.bInsideAtlas значение true
161   Записывает в RadiosityTexel.bHeightfield значение Card.bHeightfield
162   Записывает в RadiosityTexel.AtlasCoord значение AtlasUV * RadiosityAtlasSize
163   Записывает в RadiosityTexel.CardCoord значение (CardPage.CardUVRect.xy * CardPage.ResLevelSizeInTiles) * CARD_TILE_SIZE + CoordInCardPage
164   Записывает в RadiosityTexel.IndirectLightingTemporalIndex значение CardPage.IndirectLightingTemporalIndex
165   Записывает в RadiosityTexel.WorldToLocalRotation значение Card.WorldToLocalRotation
167   Ветка препроцессора — #if RADIOSITY_ATLAS_DOWNSAMPLE_FACTOR == 2
169     Объявляет — float4 TexelDepths = LumenCardScene.DepthAtlas.Gather(GlobalPointClampedSampler, AtlasUV, 0.0f);
170     Объявляет — float4 NormalX4 = LumenCardScene.NormalAtlas.GatherRed(GlobalPointClampedSampler, AtlasUV);
171     Объявляет — float4 NormalY4 = LumenCardScene.NormalAtlas.GatherGreen(GlobalPointClampedSampler, AtlasUV);
173     Объявляет — float NumValidTexels = 0.0f;
174     Объявляет — float DepthSum = 0.0f;
175     Объявляет — float2 EncodedNormalSum = float2(0.0f, 0.0f);
176     Цикл — for (uint TexelIndex = 0; TexelIndex < 4; ++TexelIndex)
178       Если (IsSurfaceCacheDepthValid(TexelDepths[TexelIndex]))
180         Обновляет NumValidTexels операцией += с 1.0f
181         Обновляет DepthSum операцией += с DepthData[TexelIndex].Depth
182         Обновляет EncodedNormalSum.x операцией += с NormalX4[TexelIndex]
183         Обновляет EncodedNormalSum.y операцией += с NormalY4[TexelIndex]
187     Если (NumValidTexels > 0.0f)
189       Объявляет — float AvgDepth = DepthSum / NumValidTexels;
190       Объявляет — float2 AvgEncodedNormal = EncodedNormalSum / NumValidTexels;
192       Записывает в RadiosityTexel.bValid значение true
193       Записывает в RadiosityTexel.WorldPosition значение GetCardWorldPosition(Card, CardUV, AvgDepth)
194       Записывает в RadiosityTexel.WorldNormal значение DecodeSurfaceCacheNormal(Card, AvgEncodedNormal)
197     Ветка препроцессора — #else
199       Объявляет — FLumenSurfaceCacheData SurfaceCacheData = GetSurfaceCacheData(Card, CardUV, AtlasUV);
200       Записывает в RadiosityTexel.bValid значение SurfaceCacheData.bValid
201       Записывает в RadiosityTexel.WorldPosition значение SurfaceCacheData.WorldPosition
202       Записывает в RadiosityTexel.WorldNormal значение SurfaceCacheData.WorldNormal
207 Возвращает RadiosityTexel
```

<a id="sym-923973"></a>

## GetRadiosityTexelFromRadiosityTile

Shaders/Private/Lumen/Radiosity/LumenRadiosity.ush, строка 210 · function

```
FRadiosityTexel GetRadiosityTexelFromRadiosityTile(uint RadiosityTileIndex,uint2 CoordInRadiosityTile)
```

AST · строки 210–226

```
212 Объявляет — FRadiosityTexel RadiosityTexel = (FRadiosityTexel)0;
213 Записывает в RadiosityTexel.bInsideAtlas значение false
215 Если (RadiosityTileIndex < GetRadiosityTileCount(ViewIndex))
217   Объявляет — FRadiosityTileData RadiosityTile = GetRadiosityTile(RadiosityTileIndex);
218   Объявляет — uint RadiosityTileSize = RadiosityTileSizeInProbes * ProbeSpacingInCardTexels;
219   Объявляет — uint2 CoordInCardPage = RadiosityTile.TileCoord * RadiosityTileSize + CoordInRadiosityTile;
221   Объявляет — FLumenCardPageData CardPage = GetLumenCardPageData(RadiosityTile.CardPageIndex);
222   Записывает в RadiosityTexel значение GetRadiosityTexel(CardPage, CoordInCardPage)
225 Возвращает RadiosityTexel
```

<a id="sym-923974"></a>

## GetRadiosityProbeAtlasCoord

Shaders/Private/Lumen/Radiosity/LumenRadiosity.ush, строка 229 · function

```
uint2 GetRadiosityProbeAtlasCoord(FLumenCardPageData CardPage,FRadiosityTileData RadiosityTile,uint2 CoordInRadiosityTile)
```

AST · строки 229–234

```
231 Объявляет — uint RadiosityTileSize = RadiosityTileSizeInProbes * ProbeSpacingInCardTexels;
232 Объявляет — uint2 AtlasCoord = CardPage.PhysicalAtlasCoord + RadiosityTile.TileCoord * RadiosityTileSize + CoordInRadiosityTile;
233 Возвращает AtlasCoord >> ProbeSpacingInCardTexelsDivideShift
```

<a id="sym-923975"></a>

## GetProbeTexelCenter

Shaders/Private/Lumen/Radiosity/LumenRadiosity.ush, строка 236 · function

```
float2 GetProbeTexelCenter(uint IndirectLightingTemporalIndex,uint2 ProbeTileCoord)
```

AST · строки 236–251

```
238 Операция — #define JITTER_RAY_DIRECTION 1
239 Ветка препроцессора — #if JITTER_RAY_DIRECTION
240   Объявляет — uint TemporalIndex = (FixedJitterIndex < 0 ? IndirectLightingTemporalIndex : FixedJitterIndex);
241   Операция — #define BLUE_NOISE 1
242   Ветка препроцессора — #if BLUE_NOISE
243     Возвращает BlueNoiseVec2(ProbeTileCoord, TemporalIndex)
244     Ветка препроцессора — #else
245       Объявляет — uint2 RandomSeed = Rand3DPCG16(int3(ProbeTileCoord, 0)).xy;
246       Возвращает Hammersley16(TemporalIndex % MaxFramesAccumulated, MaxFramesAccumulated, RandomSeed)
248   Ветка препроцессора — #else
249     Возвращает float2(0.5, 0.5)
```

<a id="sym-923976"></a>

## CosineSampleHemisphereInverseFast

Shaders/Private/Lumen/Radiosity/LumenRadiosity.ush, строка 253 · function

```
float2 CosineSampleHemisphereInverseFast(float3 Vector)
```

AST · строки 253–263

```
255 Объявляет — float CosTheta = Vector.z;
256 Объявляет — float SinTheta = sqrt(1 - CosTheta * CosTheta);
257 Объявляет — float Phi = atan2Fast(-Vector.y, -Vector.x) + PI;
259 Объявляет — float2 E;
260 Записывает в E.x значение Phi / (2 * PI)
261 Записывает в E.y значение Vector.z * Vector.z
262 Возвращает E
```

<a id="sym-923977"></a>

## UniformSampleHemisphereInverseFast

Shaders/Private/Lumen/Radiosity/LumenRadiosity.ush, строка 265 · function

```
float2 UniformSampleHemisphereInverseFast(float3 Vector)
```

AST · строки 265–275

```
267 Объявляет — float CosTheta = Vector.z;
268 Объявляет — float SinTheta = sqrt(1 - CosTheta * CosTheta);
269 Объявляет — float Phi = atan2Fast(-Vector.y, -Vector.x) + PI;
271 Объявляет — float2 E;
272 Записывает в E.x значение Phi / (2 * PI)
273 Записывает в E.y значение Vector.z
274 Возвращает E
```

<a id="sym-923978"></a>

## GetRadiosityRay

Shaders/Private/Lumen/Radiosity/LumenRadiosity.ush, строка 283 · function

```
void GetRadiosityRay(FRadiosityTexel RadiosityTexel,uint2 ProbeCoord,uint2 TracingTexelCoord,out float3 WorldRayDirection,out float ConeHalfAngle,out float PDF)
```

AST · строки 283–315

```
285 Объявляет — float2 ProbeTexelCenter = GetProbeTexelCenter(RadiosityTexel.IndirectLightingTemporalIndex, ProbeCoord);
286 Объявляет — float2 ProbeUV = (TracingTexelCoord + ProbeTexelCenter) / float(HemisphereProbeResolution);
288 Объявляет — float3 LocalRayDirection;
290 Объявляет — uint RadiosityProbeHemisphereMapping = RADIOSITY_PROBE_MAPPING;
292 Если (RadiosityProbeHemisphereMapping == PROBE_HEMISPHERE_HEMI_OCTAHEDRON)
294   Записывает в LocalRayDirection значение HemiOctahedronToUnitVector(ProbeUV * 2 - 1)
296   Записывает в PDF значение 1.0 / (2 * PI)
298 Иначе
298   Если (RadiosityProbeHemisphereMapping == PROBE_HEMISPHERE_UNIFORM)
300     Объявляет — float4 Sample = UniformSampleHemisphere(ProbeUV);
301     Записывает в LocalRayDirection значение Sample.xyz
302     Записывает в PDF значение Sample.w
304   Иначе
306     Объявляет — float4 Sample = CosineSampleHemisphere(ProbeUV);
307     Записывает в LocalRayDirection значение Sample.xyz
308     Записывает в PDF значение Sample.w
311 Объявляет — float3x3 TangentBasis = GetTangentBasisFrisvad(RadiosityTexel.WorldNormal);
312 Записывает в WorldRayDirection значение mul(LocalRayDirection, TangentBasis)
314 Записывает в ConeHalfAngle значение acosFast(1.0f - 1.0f / (float)(NumTracesPerProbe))
```

<a id="sym-923979"></a>

## CalculateProbeVisibility

Shaders/Private/Lumen/Radiosity/LumenRadiosity.ush, строка 317 · function

```
float CalculateProbeVisibility(float3 WorldPositionBeingTested,FRadiosityTexel ProbeTexel,uint2 ProbeAtlasCoord)
```

AST · строки 317–357

```
319 Объявляет — float VisibilityWeight = 1.0f;
320 Объявляет — float3 ProbeToTexel = WorldPositionBeingTested - ProbeTexel.WorldPosition;
322 Если (dot(ProbeToTexel, ProbeToTexel) > .01f)
324   Объявляет — float3x3 TangentBasis = GetTangentBasisFrisvad(ProbeTexel.WorldNormal);
325   Объявляет — float3 LocalProbeToTexel = mul(ProbeToTexel, transpose(TangentBasis));
327   Объявляет — uint RadiosityProbeHemisphereMapping = RADIOSITY_PROBE_MAPPING;
328   Объявляет — float2 TexelUV;
330   Если (RadiosityProbeHemisphereMapping == PROBE_HEMISPHERE_HEMI_OCTAHEDRON)
332     Записывает в TexelUV значение UnitVectorToHemiOctahedron(LocalProbeToTexel) * .5f + .5f
334   Иначе
334     Если (RadiosityProbeHemisphereMapping == PROBE_HEMISPHERE_UNIFORM)
336       Записывает в TexelUV значение UniformSampleHemisphereInverseFast(LocalProbeToTexel)
338     Иначе
340       Записывает в TexelUV значение CosineSampleHemisphereInverseFast(LocalProbeToTexel)
343   Записывает в TexelUV значение clamp(TexelUV, 0.0f, .99f)
345   Объявляет — uint2 RadiosityProbeTracingAtlasCoord = (ProbeAtlasCoord + TexelUV) * HemisphereProbeResolution;
346   Объявляет — float TraceHitDistance = TraceHitDistanceAtlas[RadiosityProbeTracingAtlasCoord];
348   Объявляет — float ProbeToTexelDistance = sqrt(dot(ProbeToTexel, ProbeToTexel));
349   Объявляет — float TransitionScale = 1.0f / max((1.0f - ProbeOcclusionStrength) * ProbeToTexelDistance, .0001f);
350   Записывает в VisibilityWeight значение saturate((TraceHitDistance - ProbeToTexelDistance) * TransitionScale + 1)
356 Возвращает VisibilityWeight
```

<a id="sym-923980"></a>

## LUMEN_HARDWARE_RAY_TRACING_ENTRY

Shaders/Private/Lumen/Radiosity/LumenRadiosityHardwareRayTracing.usf, строка 49 · function

```
LUMEN_HARDWARE_RAY_TRACING_ENTRY(LumenRadiosityHardwareRayTracing)
```

AST · строки 49–154

```
51 Объявляет — uint GlobalThreadIndex = GetUnWrappedRayTracingDispatchThreadId(DispatchGroupId, THREADGROUP_SIZE);
54 Ветка препроцессора — #if LUMEN_HARDWARE_INLINE_RAYTRACING
55   Записывает в GlobalThreadIndex значение GlobalThreadIndex * INLINE_RAY_TRACING_THREAD_GROUP_SIZE_X + DispatchGroupIndex
58 Объявляет — uint NumTracesPerRadiosityTile = RadiosityTileSizeInProbes * RadiosityTileSizeInProbes * NumTracesPerProbe;
60 Если (GlobalThreadIndex < GetRadiosityTileCount(ViewIndex) * NumTracesPerRadiosityTile)
62   Объявляет — uint RadiosityTileIndex;
63   Объявляет — uint2 CoordInRadiosityTile;
64   Объявляет — uint2 TraceTexelCoord;
65   Вызывает UnswizzleTexelTraceCoords(GlobalThreadIndex, RadiosityTileIndex, CoordInRadiosityTile, TraceTexelCoord)
67   Объявляет — FRadiosityTexel RadiosityTexel = GetRadiosityTexelFromRadiosityTile(RadiosityTileIndex, CoordInRadiosityTile);
69   Если (RadiosityTexel.bInsideAtlas)
71     Объявляет — float3 Radiance = 0.0f;
72     Объявляет — float TraceHitDistance = MaxTraceDistance;
74     Если (RadiosityTexel.bValid)
76       Объявляет — float3 TranslatedWorldPosition = RadiosityTexel.WorldPosition + DFHackToFloat(PrimaryView.PreViewTranslation);
77       Объявляет — float3 WorldNormal = RadiosityTexel.WorldNormal;
79       Объявляет — float3 WorldRayDirection;
80       Объявляет — float ConeHalfAngle;
81       Объявляет — float PDF;
82       Вызывает GetRadiosityRay(RadiosityTexel, RadiosityTexel.CardCoord / ProbeSpacingInCardTexels, TraceTexelCoord, WorldRayDirection, ConeHalfAngle, PDF)
84       Объявляет — float ReceiverBias = 0.0f;
85       Если (RadiosityTexel.bHeightfield)
87         Объявляет — float3 TranslatedWorldCameraOrigin = PrimaryView.TranslatedWorldCameraOrigin;
88         Записывает в ReceiverBias значение CalculateDistanceBasedHeightfieldBias(HeightfieldSurfaceBias, TranslatedWorldPosition, TranslatedWorldCameraOrigin)
91       Объявляет — FRayDesc Ray;
92       Записывает в Ray.Origin значение TranslatedWorldPosition + WorldNormal * (RayTracingNormalBias + ReceiverBias)
93       Записывает в Ray.Direction значение WorldRayDirection
94       Записывает в Ray.TMin значение RayTracingBias
96       Объявляет — FRayCone RayCone = (FRayCone)0;
97       Записывает в RayCone значение PropagateRayCone(RayCone, ConeHalfAngle, 0.0)
99       Объявляет — const uint RadiosityTileSize = RadiosityTileSizeInProbes * ProbeSpacingInCardTexels;
100       Объявляет — const uint LinearCoord = CoordInRadiosityTile.y * RadiosityTileSize + CoordInRadiosityTile.x;
102       Объявляет — FRayTracedLightingContext Context = CreateRayTracedLightingContext( RayCone, CoordInRadiosityTile, LinearCoord, /*CullingMode*/ RAY_FLAG_CULL_BACK_FACING_TRIANGLES, MaxTraversalIterations, MeshSectionVisibilityTest != 0);
110       Записывает в Context.MinTraceDistanceToSampleSurfaceCache значение MinTraceDistanceToSampleSurfaceCache
112       Ветка препроцессора — #if LUMEN_HARDWARE_INLINE_RAYTRACING
113         Записывает в Context.HitGroupData значение HitGroupData
114         Записывает в Context.RayTracingSceneMetadata значение RayTracingSceneMetadata
115         Записывает в Context.RWInstanceHitCountBuffer значение RWInstanceHitCountBuffer
118       Записывает в Ray.TMax значение MaxTraceDistance
119       Объявляет — FRayTracedLightingResult RayResult = TraceSurfaceCacheRay(TLAS, Ray, Context);
121       Если (RayResult.bIsHit)
123         Записывает в Radiance значение RayResult.Radiance
126         Объявляет — float3 HitPosition = Ray.Origin + Ray.Direction * RayResult.TraceHitDistance;
127         Записывает в TraceHitDistance значение length(TranslatedWorldPosition - HitPosition)
129       Иначе
131         Записывает в Radiance значение EvaluateSkyRadiance(WorldRayDirection)
134       Объявляет — float MaxLighting = max3(Radiance.x, Radiance.y, Radiance.z);
136       Если (MaxLighting > MaxRayIntensity * View.OneOverPreExposure)
138         Обновляет Radiance операцией *= с MaxRayIntensity * View.OneOverPreExposure / MaxLighting
142     Объявляет — FRadiosityTileData RadiosityTile = GetRadiosityTile(RadiosityTileIndex);
143     Объявляет — FLumenCardPageData CardPage = GetLumenCardPageData(RadiosityTile.CardPageIndex);
144     Объявляет — uint2 RadiosityProbeTracingAtlasCoord = GetRadiosityProbeAtlasCoord(CardPage, RadiosityTile, CoordInRadiosityTile) * HemisphereProbeResolution + TraceTexelCoord;
145     Записывает в RWTraceRadianceAtlas[RadiosityProbeTracingAtlasCoord] значение Radiance * CachedLightingPreExposure
147     Ветка препроцессора — #if PROBE_OCCLUSION
149       Записывает в RWTraceHitDistanceAtlas[RadiosityProbeTracingAtlasCoord] значение TraceHitDistance
```

<a id="sym-923981"></a>

## IsProbeValid

Shaders/Private/Lumen/Radiosity/LumenVisualizeRadiosityProbes.usf, строка 109 · function

```
bool IsProbeValid(uint PackedProbeAtlasCoord)
```

Результат определяет оператор != для левого операнда PackedProbeAtlasCoord и правого операнда INVALID_PACKED_PROBE_ATLAS_COORD.

AST · строки 109–112

```
111 Возвращает PackedProbeAtlasCoord != INVALID_PACKED_PROBE_ATLAS_COORD
```

<a id="sym-923982"></a>

## IsProbeValid

Shaders/Private/Lumen/Radiosity/LumenVisualizeRadiosityProbes.usf, строка 114 · function

```
bool IsProbeValid(uint2 ProbeAtlasCoord)
```

AST · строки 114–117

```
116 Возвращает IsProbeValid(ProbeAtlasCoord.x | (ProbeAtlasCoord.y << 16))
```

<a id="sym-923983"></a>

## GetRadiosityProbeSH

Shaders/Private/Lumen/Radiosity/LumenVisualizeRadiosityProbes.usf, строка 162 · function

```
FTwoBandSHVectorRGB GetRadiosityProbeSH(uint2 RadiosityProbeAtlasCoord)
```

AST · строки 162–174

```
164 Объявляет — float4 SHRed = RadiosityProbeSHRedAtlas.Load(int3(RadiosityProbeAtlasCoord, 0));
165 Объявляет — float4 SHGreen = RadiosityProbeSHGreenAtlas.Load(int3(RadiosityProbeAtlasCoord, 0));
166 Объявляет — float4 SHBlue = RadiosityProbeSHBlueAtlas.Load(int3(RadiosityProbeAtlasCoord, 0));
168 Объявляет — FTwoBandSHVectorRGB IrradianceSH;
169 Записывает в IrradianceSH.R.V значение SHRed
170 Записывает в IrradianceSH.G.V значение SHGreen
171 Записывает в IrradianceSH.B.V значение SHBlue
173 Возвращает IrradianceSH
```

<a id="sym-923984"></a>

## TraceRayWithPotentialRetrace

Shaders/Private/Lumen/RayTracedTranslucency.usf, строка 71 · function

```
void TraceRayWithPotentialRetrace(RaytracingAccelerationStructure TLAS,FRayDesc Ray,FRayTracedLightingContext Context,inout FLumenRayHitBookmark Bookmark,inout FPackedMaterialClosestHitPayload Payload)
```

AST · строки 71–101

```
78 Вызывает TraceLumenHitLightingRay(TLAS, Ray, Context, Bookmark, Payload)
80 Ветка препроцессора — #if AVOID_SELF_INTERSECTIONS_MODE == AVOID_SELF_INTERSECTIONS_MODE_RETRACE
81   Если (!Context.bIsFarFieldRay && Payload.IsHit())
83     Объявляет — float SkipDistance = -1;
85     Если (Payload.IsTwoSided() && Payload.HitT < LumenHardwareRayTracingUniformBuffer.SkipTwoSidedHitDistance)
87       Записывает в SkipDistance значение Payload.HitT + 0.01f
89     Иначе
89       Если (!Payload.IsTwoSided() && Payload.HitT < LumenHardwareRayTracingUniformBuffer.SkipBackFaceHitDistance)
91         Записывает в SkipDistance значение LumenHardwareRayTracingUniformBuffer.SkipBackFaceHitDistance
94     Если (SkipDistance > 0.0f)
96       Записывает в Ray.TMin значение SkipDistance
97       Вызывает TraceLumenHitLightingRay(TLAS, Ray, Context, Bookmark, Payload)
```

<a id="sym-923985"></a>

## IsPrimaryRay

Shaders/Private/Lumen/RayTracedTranslucency.usf, строка 103 · function

```
bool IsPrimaryRay(int SecondaryPathIndex)
```

Результат определяет оператор == для левого операнда SecondaryPathIndex и правого операнда 0.

AST · строки 103–106

```
105 Возвращает SecondaryPathIndex == 0
```

<a id="sym-923986"></a>

## IsRayBent

Shaders/Private/Lumen/RayTracedTranslucency.usf, строка 109 · function

```
bool IsRayBent(int SecondaryPathIndex,float3 PrimaryPathThroughput)
```

AST · строки 109–120

```
111 Объявляет — const uint RayBentBitMask = 0x80000000;
112 Если (IsPrimaryRay(SecondaryPathIndex))
114   Возвращает (asuint(PrimaryPathThroughput.x) & RayBentBitMask) != 0
116 Иначе
118   Возвращает (asuint(PrimaryPathThroughput.y) & RayBentBitMask) != 0
```

<a id="sym-923987"></a>

## SetRayBent

Shaders/Private/Lumen/RayTracedTranslucency.usf, строка 122 · function

```
void SetRayBent(bool bValue,int SecondaryPathIndex,inout float3 PrimaryPathThroughput)
```

AST · строки 122–133

```
124 Объявляет — const uint RayBentBitMask = bValue ? 0x80000000 : 0;
125 Если (IsPrimaryRay(SecondaryPathIndex))
127   Записывает в PrimaryPathThroughput.x значение asfloat((asuint(PrimaryPathThroughput.x) & 0x7fffffff) | RayBentBitMask)
129 Иначе
131   Записывает в PrimaryPathThroughput.y значение asfloat((asuint(PrimaryPathThroughput.y) & 0x7fffffff) | RayBentBitMask)
```

<a id="sym-923988"></a>

## UpdatePrimaryPathThroughput

Shaders/Private/Lumen/RayTracedTranslucency.usf, строка 135 · function

```
void UpdatePrimaryPathThroughput(float3 NewValue,inout float3 PrimaryPathThroughput)
```

AST · строки 135–141

```
137 Объявляет — const uint RayBentBitMask = 0x80000000;
138 Записывает в PrimaryPathThroughput.x значение asfloat((asuint(PrimaryPathThroughput.x) & RayBentBitMask) | asuint(NewValue.x))
139 Записывает в PrimaryPathThroughput.y значение asfloat((asuint(PrimaryPathThroughput.y) & RayBentBitMask) | asuint(NewValue.y))
140 Записывает в PrimaryPathThroughput.z значение NewValue.z
```

<a id="sym-923989"></a>

## IsRayBent

Shaders/Private/Lumen/RayTracedTranslucency.usf, строка 145 · function

```
bool IsRayBent(int SecondaryPathIndex,float3 PrimaryPathThroughput)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 145–145

```
145 Возвращает false
```

<a id="sym-923990"></a>

## SetRayBent

Shaders/Private/Lumen/RayTracedTranslucency.usf, строка 146 · function

```
void SetRayBent(bool bValue,int SecondaryPathIndex,inout float3 PrimaryPathThroughput)
```

AST · строки 146–146

```
146 Пустое тело функции.
```

<a id="sym-923991"></a>

## UpdatePrimaryPathThroughput

Shaders/Private/Lumen/RayTracedTranslucency.usf, строка 147 · function

```
void UpdatePrimaryPathThroughput(float3 NewValue,inout float3 PrimaryPathThroughput)
```

Выполняет присваивание PrimaryPathThroughput из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–147

```
147 Записывает в PrimaryPathThroughput значение NewValue
```

<a id="sym-923992"></a>

## LockBackgroundVisibilityUpdate

Shaders/Private/Lumen/RayTracedTranslucency.usf, строка 151 · function

```
void LockBackgroundVisibilityUpdate(inout float BackgroundVisibility)
```

AST · строки 151–154

```
153 Записывает в BackgroundVisibility значение asfloat(asuint(BackgroundVisibility) | 0x80000000)
```

<a id="sym-923993"></a>

## CanUpdateBackgroundVisibility

Shaders/Private/Lumen/RayTracedTranslucency.usf, строка 156 · function

```
bool CanUpdateBackgroundVisibility(float BackgroundVisibility)
```

AST · строки 156–159

```
158 Возвращает (asuint(BackgroundVisibility) & 0x80000000) == 0
```

<a id="sym-923994"></a>

## SanitizeLumenMaterial

Shaders/Private/Lumen/RayTracedTranslucency.usf, строка 161 · function

```
FLumenHitLightingMaterial SanitizeLumenMaterial(FLumenHitLightingMaterial LumenMaterial)
```

AST · строки 161–167

```
163 Ветка препроцессора — #if !USE_RAY_TRACED_REFRACTION
164   Записывает в LumenMaterial.Ior значение 1.0f
166 Возвращает LumenMaterial
```

<a id="sym-923995"></a>

## GetPathSegmentThroughput

Shaders/Private/Lumen/RayTracedTranslucency.usf, строка 169 · function

```
float3 GetPathSegmentThroughput(float3 ThroughputPreCoverage,float Coverage)
```

AST · строки 169–178

```
171 Объявляет — float3 Result = 1.0f - Coverage;
174 Ветка препроцессора — #if SUBSTRATE_ENABLED && SUBSTRATE_GBUFFER_FORMAT==1
175   Обновляет Result операцией += с ThroughputPreCoverage * Coverage
177 Возвращает Result
```

<a id="sym-923996"></a>

## TraceRayLighting_Internal

Shaders/Private/Lumen/RayTracedTranslucency.usf, строка 180 · function

```
FRayTracedLightingResult TraceRayLighting_Internal(RaytracingAccelerationStructure TLAS,RaytracingAccelerationStructure FarFieldTLAS,FRayDesc Ray,FRayTracedLightingContext Context,FRandomSequence RandSequence,inout FLumenRayHitBookmark Bookmark)
```

AST с фрагментами · строки 180–629

```
188 Объявляет — FRayTracedLightingResult Result = CreateRayTracedLightingResult(Ray);
189 Записывает в Result.bIsHit значение false
190 Записывает в Result.TraceHitDistance значение 0
192 Объявляет — const bool bSkipCountingTranslucentBackfaceHit = true;
194 Объявляет — float3 PrimaryPathThroughput = 1.0f;
195 Объявляет — float PrimaryBackgroundVisibility = 0.0f;
196 Объявляет — float3 PrimaryRayOrigin = Ray.Origin;
197 Объявляет — float3 PrimaryRayDirection = Ray.Direction;
198 Объявляет — float PrimaryRayTMax = Ray.TMax;
200 Объявляет — float MaxSecondaryPathLuminance = -1.0f;
202 Цикл — for (int PrimaryPathIndex = 0; PrimaryPathIndex < MaxPrimaryHitEvents; ++PrimaryPathIndex)
204   Объявляет — float3 SecondaryPathThroughput = abs(PrimaryPathThroughput);
205   Объявляет — float ReflectionPathRoughness = 0.0f;
207   Объявляет — float SecondaryPathLuminance = 0.0f;
208   Объявляет — float CurrentPathT = length(PrimaryRayOrigin - View.TranslatedWorldCameraOrigin);
210   Записывает в Ray.Origin значение PrimaryRayOrigin
211   Записывает в Ray.Direction значение PrimaryRayDirection
212   Записывает в Ray.TMin значение IsRayBent(0, PrimaryPathThroughput) ? 0.0f : 0.05f
213   Записывает в Ray.TMax значение IsRayBent(0, PrimaryPathThroughput) ? NearFieldMaxTraceDistance : PrimaryRayTMax
216   Вызывает SetRayBent(false, 1, PrimaryPathThroughput)
218   Цикл — for (int SecondaryPathIndex = 0; SecondaryPathIndex < MaxSecondaryHitEvents + 1; ++SecondaryPathIndex)
221     Записывает в Context.CullingMode значение IsRayBent(SecondaryPathIndex, PrimaryPathThroughput) ? 0 : RAY_FLAG_CULL_BACK_FACING_TRIANGLES
223     Записывает в Context.InstanceMask значение IsPrimaryRay(SecondaryPathIndex) && !IsRayBent(SecondaryPathIndex, PrimaryPathThroughput) ? RAY_TRACING_MASK_TRANSLUCENT : RAY_TRACING_MASK_OPAQUE | RAY_TRACING_MASK_TRANSLUCENT | (HAS_FIRST_PERSON_GBUFFER_BIT ? RAY_TRACING_MASK_OPAQUE_FP_WORLD_SPACE : 0)
227     Объявляет — FPackedMaterialClosestHitPayload Payload = (FPackedMaterialClosestHitPayload)0;
228     Вызывает Payload.SetLumenPayload()
230     Вызывает Payload.SetRandom(RandSequence.Get1D())
232     Если (IsPrimaryRay(SecondaryPathIndex))
234       Если (!IsRayBent(SecondaryPathIndex, PrimaryPathThroughput))
237         Вызывает Payload.SetCameraRay()
240     Иначе
242       Вызывает Payload.SetIndirectLightingRay()
245     Если (Context.bHitLightingSkylight)
247       Вызывает Payload.SetEnableSkyLightContribution()
250     Вызывает TraceRayWithPotentialRetrace(TLAS, Ray, Context, Bookmark, Payload)
252     Если (Payload.IsHit() && (Payload.IsFrontFace() || Payload.IsTwoSided()))
254       Записывает в Result.bIsHit значение true
255       Обновляет CurrentPathT операцией += с Payload.HitT
257       Объявляет — float3 RayHitTranslatedWorldPosition = Ray.Origin + Ray.Direction * Payload.HitT;
258       Объявляет — float NextReflectionRayAlpha = 0.0f;
259       Объявляет — float SurfaceCoverage = Payload.GetBlendingMode() == RAY_TRACING_BLEND_MODE_OPAQUE ? 1.f : Payload.GetOpacity();
260       Объявляет — FLumenHitLightingMaterial LumenMaterial = GetLumenHitLightingMaterial(Context, Payload, Ray);
262       Объявляет — bool bHitTranslucent = Payload.GetBlendingMode() != RAY_TRACING_BLEND_MODE_OPAQUE;
263       Объявляет — bool bHitHoldout = UnpackRayTracingPayload(Payload, Ray).IsHoldout();
264       Объявляет — bool bHitRefractiveSurface = LumenMaterial.Ior > 1.0f;
266       Записывает в LumenMaterial значение SanitizeLumenMaterial(LumenMaterial)
269       Записывает в ReflectionPathRoughness значение 1.0f - (1.0f - ReflectionPathRoughness) * (1.0f - LumenMaterial.TopLayerRoughness)
272       Если ((Context.bHitLightingDirectLighting || Context.bHitLightingSkylight) && SecondaryPathIndex < MaxSecondaryHitEvents)
274         Записывает в NextReflectionRayAlpha значение LumenCombineReflectionsAlpha(ReflectionPathRoughness, /*bHasBackfaceDiffuse*/ false)
277       Объявляет — float3 Radiance = 0.0f;
278       Если (Payload.IsValid())
280         Обновляет Radiance операцией += с CalculateLightingAtHit(TLAS, FarFieldTLAS, Ray, Context, RandSequence, LumenMaterial, NextReflectionRayAlpha, Payload)
282       Обновляет Radiance операцией += с Payload.GetRadiance()
283       Ветка препроцессора — #if SUBSTRATE_ENABLED
284         Записывает в Radiance значение SurfaceCoverage * SecondaryPathThroughput * Radiance
285         Ветка препроцессора — #else
286           Записывает в Radiance значение (Payload.GetBlendingMode() == RAY_TRACING_BLEND_MODE_ALPHA_COMPOSITE ? 1.0f : SurfaceCoverage) * SecondaryPathThroughput * Radiance
289       Если (!IsPrimaryRay(SecondaryPathIndex))
291         Обновляет SecondaryPathLuminance операцией += с Luminance(Radiance)
294       Ветка препроцессора — #if SUPPORT_PRIMITIVE_ALPHA_HOLDOUT
295         Если (bHitTranslucent && IsPrimaryRay(SecondaryPathIndex) // Background visibility can update iff we haven't hit any refractive surface && CanUpdateBackgroundVisibility(PrimaryBackgroundVisibility))
300           Объявляет — float BackgroundVisibilityAdd = 0.0f;
303           Если (bHitHoldout)
306             Записывает в Radiance значение 0.0f
307             Записывает в NextReflectionRayAlpha значение 0.0f
310             Если (bHitRefractiveSurface)
312               Записывает в LumenMaterial.RefractedThroughputPreCoverage значение 0.0f
313               Записывает в SurfaceCoverage значение 1.0f
316             Ветка препроцессора — #if SUBSTRATE_ENABLED && SUBSTRATE_GBUFFER_FORMAT==1
317               Записывает в BackgroundVisibilityAdd значение LumenMaterial.RefractedThroughputPreCoverage * SurfaceCoverage
318               Ветка препроцессора — #else
319                 Записывает в BackgroundVisibilityAdd значение SurfaceCoverage
323           Обновляет PrimaryBackgroundVisibility операцией += с dot(SecondaryPathThroughput, 1.0f / 3.0f) * BackgroundVisibilityAdd
327           Если (bHitRefractiveSurface)
329             Вызывает LockBackgroundVisibilityUpdate(PrimaryBackgroundVisibility)
334       Обновляет Result.Radiance операцией += с Radiance
336       Объявляет — float3 ReflectionPathThroughput = 0.0f;
337       Объявляет — float3 WorldH = Payload.GetWorldNormal();
340       Если (NextReflectionRayAlpha > 0.0f)
342         Записывает в ReflectionPathThroughput значение SecondaryPathThroughput * NextReflectionRayAlpha
344         Ветка препроцессора — #if SUBSTRATE_ENABLED
345           Операция — * SurfaceCoverage #else * (Payload.GetBlendingMode() == RAY_TRACING_BLEND_MODE_ALPHA_COMPOSITE ? 1.0f : SurfaceCoverage)
349         Операция — * LumenMaterial.TopLayerSpecularColor
353       Если (bHitTranslucent)
355         Обновляет SecondaryPathThroughput операцией *= с GetPathSegmentThroughput(LumenMaterial.RefractedThroughputPreCoverage, SurfaceCoverage)
357       Иначе
359         Записывает в SecondaryPathThroughput значение ReflectionPathThroughput
362       Объявляет — bool bSampleReflection = any(ReflectionPathThroughput > PathThroughputThreshold);
363       Если (!bSampleReflection)
365         Записывает в ReflectionPathThroughput значение 0.0f
369       Если (LumenMaterial.TopLayerRoughness > 0.0f && (bSampleReflection || (LumenMaterial.Ior > 1.0f && any(SecondaryPathThroughput > PathThroughputThreshold))))
371         Объявляет — float GGXSamplingBias = 0.1f;
372         Объявляет — float2 E = RandSequence.Get2D();
373         Обновляет E.y операцией *= с 1.0f - GGXSamplingBias
375         Объявляет — float3x3 TangentBasis = GetTangentBasis(Payload.GetWorldNormal());
376         Объявляет — float3 TangentV = mul(TangentBasis, -Ray.Direction);
378         Объявляет — float4 GGXSample = ImportanceSampleVisibleGGX(E, Pow2(LumenMaterial.TopLayerRoughness), TangentV);
379         Записывает в WorldH значение mul(GGXSample.xyz, TangentBasis)
383       Если (bHitTranslucent && any(SecondaryPathThroughput > PathThroughputThreshold))
385         Если (LumenMaterial.Ior > 1.0f)
387           Вызывает SetRayBent(true, SecondaryPathIndex, PrimaryPathThroughput)
389           Объявляет — const float RandSample = 1.0f;
390           Объявляет — float Eta = LumenMaterial.Ior;
391           Объявляет — float3 RefractedDirection;
392           Объявляет — float Fresnel;
393           Объявляет — bool bRefracted = SampleRefraction(Ray.Direction, WorldH, Eta, RandSample, RefractedDirection, Fresnel);
398           Ветка препроцессора — #if SUBSTRATE_ENABLED && SUBSTRATE_GBUFFER_FORMAT==1
399             Если (Payload.IsThinSurface())
401               Объявляет — const float CosI = abs(dot(Ray.Direction, WorldH));
402               Записывает в RefractedDirection значение Ray.Direction + (2 * CosI) * WorldH
404               Объявляет — const float CosN = abs(dot(RefractedDirection, Payload.GetWorldNormal()));
405               Записывает в RefractedDirection значение RefractedDirection - (2 * CosN) * Payload.GetWorldNormal()
409           Если (IsPrimaryRay(SecondaryPathIndex))
412             Записывает в PrimaryRayOrigin значение RayHitTranslatedWorldPosition - 0.05f * (Payload.IsFrontFace() ? 1.0f : -1.0f) * Payload.GetGeometryNormal()
413             Записывает в PrimaryRayDirection значение RefractedDirection
415           Иначе
417             Объявляет — bool bPickRefractionRay = true;
418             Если (bSampleReflection && SampleTranslucentReflectionInReflections != 0)
420               Объявляет — float RefractionWeight = Luminance(SecondaryPathThroughput) * Fresnel;
421               Объявляет — float ReflectionWeight = Luminance(ReflectionPathThroughput) * (1.0f - Fresnel);
422               Объявляет — float RefractionThreshold = RefractionWeight / max(RefractionWeight + ReflectionWeight, 1e-5f);
423               Объявляет — float E = RandSequence.Get1D();
424               Записывает в bPickRefractionRay значение E < RefractionThreshold
427             Если (bPickRefractionRay)
429               Записывает в Ray.Origin значение RayHitTranslatedWorldPosition - 0.05f * (Payload.IsFrontFace() ? 1.0f : -1.0f) * Payload.GetGeometryNormal()
430               Записывает в Ray.Direction значение RefractedDirection
431               Записывает в Ray.TMin значение 0
432               Записывает в Ray.TMax значение NearFieldMaxTraceDistance
433               Записывает в bSampleReflection значение false
437         Иначе
439           Если (IsPrimaryRay(SecondaryPathIndex))
441             Записывает в PrimaryRayOrigin значение RayHitTranslatedWorldPosition
442             Записывает в PrimaryRayDirection значение Ray.Direction
444             Если (IsRayBent(SecondaryPathIndex, PrimaryPathThroughput))
446               Обновляет PrimaryRayOrigin операцией += с 0.05f * PrimaryRayDirection
448             Иначе
451               Обновляет PrimaryRayTMax операцией -= с Payload.HitT
454           Иначе
456             Объявляет — bool bPickRefractionRay = true;
457             Если (bSampleReflection && SampleTranslucentReflectionInReflections != 0)
459               Объявляет — float RefractionWeight = Luminance(SecondaryPathThroughput);
460               Объявляет — float ReflectionWeight = Luminance(ReflectionPathThroughput);
461               Объявляет — float RefractionThreshold = RefractionWeight / max(RefractionWeight + ReflectionWeight, 1e-5f);
462               Объявляет — float E = RandSequence.Get1D();
463               Записывает в bPickRefractionRay значение E < RefractionThreshold
466             Если (bPickRefractionRay)
468               Записывает в Ray.Origin значение RayHitTranslatedWorldPosition + 0.05f * Ray.Direction
469               Записывает в Ray.TMin значение 0
470               Записывает в Ray.TMax значение NearFieldMaxTraceDistance
471               Записывает в bSampleReflection значение false
477       Если (IsPrimaryRay(SecondaryPathIndex))
479         Если (bHitTranslucent)
481           Вызывает UpdatePrimaryPathThroughput(SecondaryPathThroughput, PrimaryPathThroughput)
483         Иначе
486           Вызывает UpdatePrimaryPathThroughput(0.0f, PrimaryPathThroughput)
487           Записывает в PrimaryPathIndex значение MaxPrimaryHitEvents - 1
492       Если (bSampleReflection)
494         Записывает в SecondaryPathThroughput значение ReflectionPathThroughput
496         Записывает в Ray.Direction значение reflect(Ray.Direction, WorldH)
497         Записывает в Ray.TMax значение NearFieldMaxTraceDistance
499         Объявляет — float3 GeometryNormal = (Payload.IsFrontFace() ? 1.0f : -1.0f) * Payload.GetGeometryNormal();
500         Если (IsPrimaryRay(SecondaryPathIndex))
504           Объявляет — float3 NormalBias = saturate(dot(GeometryNormal, Ray.Direction)) * SecondaryPathStartNormalBias * GeometryNormal;
505           Записывает в Ray.Origin значение RayHitTranslatedWorldPosition + NormalBias
506           Записывает в Ray.TMin значение SecondaryPathStartBias
508         Иначе
510           Записывает в Ray.Origin значение RayHitTranslatedWorldPosition + 0.05f * GeometryNormal
511           Записывает в Ray.TMin значение 0
515       Если ((IsPrimaryRay(SecondaryPathIndex) && !bSampleReflection) || all(SecondaryPathThroughput <= PathThroughputThreshold))
517         Выходит из ближайшего цикла или switch — break;
520     Иначе
520       Если (Payload.IsHit())
524         Объявляет — bool bHitTranslucent = Payload.GetBlendingMode() != RAY_TRACING_BLEND_MODE_OPAQUE;
526         Если (bHitTranslucent)
528           Объявляет — float3 RayHitTranslatedWorldPosition = Ray.Origin + Ray.Direction * Payload.HitT;
529           Объявляет — FLumenHitLightingMaterial LumenMaterial = SanitizeLumenMaterial(GetLumenHitLightingMaterial(Context, Payload, Ray));
530           Объявляет — bool bRefracted = true;
532           Если (LumenMaterial.Ior > 1.0f)
534             Вызывает SetRayBent(true, SecondaryPathIndex, PrimaryPathThroughput)
536             Объявляет — const float RandSample = 1.0f;
537             Объявляет — float Eta = rcp(LumenMaterial.Ior);
538             Объявляет — float3 RefractedDirection;
539             Объявляет — float Fresnel;
540             Записывает в bRefracted значение SampleRefraction(Ray.Direction, Payload.GetWorldNormal(), Eta, RandSample, RefractedDirection, Fresnel)
542             Записывает в Ray.Origin значение RayHitTranslatedWorldPosition + (bRefracted ? 0.05f : -0.05f) * Payload.GetGeometryNormal()
543             Записывает в Ray.Direction значение RefractedDirection
544             Записывает в Ray.TMin значение 0
545             Записывает в Ray.TMax значение NearFieldMaxTraceDistance
547           Иначе
549             Записывает в Ray.Origin значение RayHitTranslatedWorldPosition + 0.05f * Ray.Direction
550             Записывает в Ray.TMin значение 0
551             Записывает в Ray.TMax значение NearFieldMaxTraceDistance
554           Если (IsPrimaryRay(SecondaryPathIndex))
556             Записывает в PrimaryRayOrigin значение Ray.Origin
557             Записывает в PrimaryRayDirection значение Ray.Direction
559             Если (bSkipCountingTranslucentBackfaceHit && bRefracted)
561               Операция — --PrimaryPathIndex
564             Выходит из ближайшего цикла или switch — break;
568           Если (bSkipCountingTranslucentBackfaceHit && bRefracted)
570             Операция — --SecondaryPathIndex
573         Иначе
575           Если (IsPrimaryRay(SecondaryPathIndex))
577             Записывает в Result.bIsHit значение true
579             Вызывает UpdatePrimaryPathThroughput(0.0f, PrimaryPathThroughput)
580             Записывает в PrimaryPathIndex значение MaxPrimaryHitEvents - 1
582           Выходит из ближайшего цикла или switch — break;
585       Иначе
587         Если (IsPrimaryRay(SecondaryPathIndex))
589           Если (IsRayBent(SecondaryPathIndex, PrimaryPathThroughput))
591             Обновляет Result.Radiance операцией += с SecondaryPathThroughput * EvaluateSkyRadiance(Ray.Direction)
592             Вызывает UpdatePrimaryPathThroughput(0.0f, PrimaryPathThroughput)
595           Записывает в PrimaryPathIndex значение MaxPrimaryHitEvents - 1
597         Иначе
599           Объявляет — float3 Radiance = SecondaryPathThroughput * EvaluateSkyRadiance(Ray.Direction);
600           Обновляет SecondaryPathLuminance операцией += с Luminance(Radiance)
601           Обновляет Result.Radiance операцией += с Radiance
602           Записывает в CurrentPathT значение MaxHalfFloat
604         Выходит из ближайшего цикла или switch — break;
613   Если (SecondaryPathLuminance > MaxSecondaryPathLuminance)
615     Записывает в MaxSecondaryPathLuminance значение SecondaryPathLuminance
616     Записывает в Result.TraceHitDistance значение CurrentPathT
619   Если (all(abs(PrimaryPathThroughput) <= PathThroughputThreshold))
621     Выходит из ближайшего цикла или switch — break;
625 Записывает в Result.PathThroughput значение abs(PrimaryPathThroughput)
626 Записывает в Result.BackgroundVisibility значение float2(abs(PrimaryBackgroundVisibility), CanUpdateBackgroundVisibility(PrimaryBackgroundVisibility) ? dot(Result.PathThroughput, 1.0f / 3.0f) : 0.0f)
628 Возвращает Result
```

<a id="sym-923997"></a>

## LUMEN_HARDWARE_RAY_TRACING_ENTRY

Shaders/Private/Lumen/RayTracedTranslucency.usf, строка 631 · function

```
LUMEN_HARDWARE_RAY_TRACING_ENTRY(RayTracedTranslucencyHardwareRayTracing)
```

AST · строки 631–716

```
633 Объявляет — uint ThreadIndex = DispatchThreadIndex.x;
634 Объявляет — uint GroupIndex = DispatchThreadIndex.y;
635 Объявляет — uint DispatchThreadId = GroupIndex * THREADGROUP_SIZE_1D + ThreadIndex;
637 Если (DispatchThreadId < CompactedTraceTexelAllocator[0])
639   Объявляет — FReflectionTracingCoord ReflectionTracingCoord = DecodeTraceTexel(CompactedTraceTexelData[DispatchThreadId]);
640   Записывает в ReflectionTracingCoord.CoordFlatten.z значение 0
641   Записывает в ReflectionTracingCoord.ClosureIndex значение 0
643   Объявляет — float2 ScreenUV = GetScreenUVFromReflectionTracingCoord(ReflectionTracingCoord.Coord);
644   Объявляет — uint2 ScreenCoord = ScreenUV * View.BufferSizeAndInvSize.xy;
645   Объявляет — uint LinearCoord = ScreenCoord.y * View.BufferSizeAndInvSize.x + ScreenCoord.x;
647   Объявляет — float FrontLayerSceneDepth = DownsampledDepth.Load(int4(ReflectionTracingCoord.CoordFlatten, 0)).x;
648   Объявляет — float3 FrontLayerTranslatedWorldPosition = GetTranslatedWorldPositionFromScreenUV(ScreenUV, FrontLayerSceneDepth);
649   Объявляет — float OpaqueSceneDepth = CalcSceneDepth(ScreenUV);
650   Объявляет — float3 OpaqueTranslatedWorldPosition = GetTranslatedWorldPositionFromScreenUV(ScreenUV, OpaqueSceneDepth);
652   Объявляет — FRayDesc Ray;
653   Записывает в Ray.Direction значение GetCameraVectorFromTranslatedWorldPosition(FrontLayerTranslatedWorldPosition)
654   Записывает в Ray.Origin значение View.TranslatedWorldCameraOrigin
655   Записывает в Ray.TMin значение 0
656   Записывает в Ray.TMax значение dot(OpaqueTranslatedWorldPosition - Ray.Origin, Ray.Direction) - 0.1f
658   Объявляет — FRayCone RayCone;
659   Записывает в RayCone.Width значение 0
660   Записывает в RayCone.SpreadAngle значение View.EyeToPixelSpreadAngle
662   Объявляет — FRayTracedLightingContext Context = CreateRayTracedLightingContext( RayCone, ReflectionTracingCoord.Coord, LinearCoord, /*CullingMode*/ RAY_FLAG_CULL_BACK_FACING_TRIANGLES, MaxTraversalIterations, MeshSectionVisibilityTest != 0);
670   Записывает в Context.InstanceMask значение RAY_TRACING_MASK_TRANSLUCENT
671   Записывает в Context.bHiResSurface значение UseHighResSurface != 0
672   Записывает в Context.bHitLightingDirectLighting значение HitLightingDirectLighting != 0
673   Записывает в Context.bHitLightingSkylight значение HitLightingSkylight != 0
674   Записывает в Context.bUseReflectionCaptures значение UseReflectionCaptures != 0
675   Записывает в Context.bForceOpaque значение TranslucencyForceOpaque
676   Записывает в Context.HitLightingShadowMode значение HitLightingShadowMode
677   Записывает в Context.HitLightingShadowTranslucencyMode значение HitLightingShadowTranslucencyMode
678   Записывает в Context.HitLightingShadowMaxTraceDistance значение NearFieldMaxTraceDistance
681   Объявляет — FRandomSequence RandSequence = RandomSequenceCreate(Context.LinearCoord, ReflectionsStateFrameIndex);
683   Записывает в Context.bUseBookmark значение false
684   Объявляет — FLumenRayHitBookmark Bookmark;
686   Объявляет — FRayTracedLightingResult Result = TraceRayLighting_Internal(TLAS, FarFieldTLAS, Ray, Context, RandSequence, Bookmark);
689   Обновляет Result.Radiance операцией *= с View.PreExposure
691   Объявляет — float MaxLighting = max3(Result.Radiance.x, Result.Radiance.y, Result.Radiance.z);
693   Если (SampleHeightFog > 0)
695     Объявляет — float3 ReceiverTranslatedWorldPosition = GetTranslatedWorldPositionFromScreenUV(ScreenUV, FrontLayerSceneDepth);
696     Объявляет — float DistanceToReceiver = length(ReceiverTranslatedWorldPosition);
697     Объявляет — float3 CameraToReceiver = ReceiverTranslatedWorldPosition / DistanceToReceiver;
699     Записывает в Result.Radiance значение GetFogOnLuminance(Result.Radiance, View.TranslatedWorldCameraOrigin, CameraToReceiver, DistanceToReceiver, Result.bIsHit)
702   Если (MaxLighting > MaxRayIntensity)
704     Обновляет Result.Radiance операцией *= с MaxRayIntensity / MaxLighting
707   Записывает в RWTraceRadiance[ReflectionTracingCoord.CoordFlatten] значение MakeFinite(Result.Radiance)
708   Записывает в RWTraceThroughput[ReflectionTracingCoord.CoordFlatten] значение MakeFinite(Result.PathThroughput)
709   Ветка препроцессора — #if SUPPORT_PRIMITIVE_ALPHA_HOLDOUT
710     Записывает в RWTraceBackgroundVisibility[ReflectionTracingCoord.CoordFlatten] значение Result.BackgroundVisibility
712   Записывает в RWTraceHit[ReflectionTracingCoord.CoordFlatten] значение EncodeRayDistance(Result.TraceHitDistance, Result.bIsHit)
```

<a id="sym-923998"></a>

## PackTileData

Shaders/Private/Lumen/SurfaceCache/LumenSurfaceCache.usf, строка 302 · function

```
uint PackTileData(uint2 TileCoord,uint PageIndex)
```

AST · строки 302–305

```
304 Возвращает TileCoord.x | (TileCoord.y << 4u) | (PageIndex << 8u)
```

<a id="sym-923999"></a>

## UnpackTileData

Shaders/Private/Lumen/SurfaceCache/LumenSurfaceCache.usf, строка 307 · function

```
void UnpackTileData(uint Packed,out uint2 TileCoord,out uint PageIndex)
```

AST · строки 307–312

```
309 Записывает в TileCoord.x значение BitFieldExtractU32(Packed, 4, 0)
310 Записывает в TileCoord.y значение BitFieldExtractU32(Packed, 4, 4)
311 Записывает в PageIndex значение BitFieldExtractU32(Packed, 24, 8)
```

<a id="sym-924000"></a>

## LoadGroupAlbedo

Shaders/Private/Lumen/SurfaceCache/LumenSurfaceCache.usf, строка 324 · function

```
float4 LoadGroupAlbedo(uint2 Coord)
```

AST · строки 324–333

```
326 Объявляет — uint PackedAlbedo = GroupAlbedoStorage[Coord.y][Coord.x];
327 Объявляет — float4 Result;
328 Записывает в Result.r значение float(BitFieldExtractU32(PackedAlbedo, 8, 0)) / 255.0
329 Записывает в Result.g значение float(BitFieldExtractU32(PackedAlbedo, 8, 8)) / 255.0
330 Записывает в Result.b значение float(BitFieldExtractU32(PackedAlbedo, 8, 16)) / 255.0
331 Записывает в Result.a значение float(BitFieldExtractU32(PackedAlbedo, 8, 24)) / 255.0
332 Возвращает Result
```

