# Записи 924001–925000

[По модулям](README.md) · [Предыдущий том](symbols-0924.md) · [Следующий том](symbols-0926.md)

<a id="sym-924001"></a>

## StoreGroupAlbedo

Shaders/Private/Lumen/SurfaceCache/LumenSurfaceCache.usf, строка 335 · function

```
void StoreGroupAlbedo(uint2 Coord,float4 Albedo)
```

AST · строки 335–340

```
337 Объявляет — uint4 Temp = uint4((Albedo + 1.0 / 512.0) * 255.0);
338 Объявляет — uint PackedAlbedo = Temp.x | (Temp.y << 8u) | (Temp.z << 16u) | (Temp.w << 24u);
339 Записывает в GroupAlbedoStorage[Coord.y][Coord.x] значение PackedAlbedo
```

<a id="sym-924002"></a>

## LoadGroupNormal

Shaders/Private/Lumen/SurfaceCache/LumenSurfaceCache.usf, строка 342 · function

```
float4 LoadGroupNormal(uint2 Coord)
```

AST · строки 342–352

```
344 Объявляет — uint PackedNormal = GroupNormalStorage[Coord.y][Coord.x];
345 Объявляет — float4 Result;
346 Записывает в Result.x значение float(BitFieldExtractU32(PackedNormal, 10, 0)) / 1023.0
347 Записывает в Result.y значение float(BitFieldExtractU32(PackedNormal, 10, 10)) / 1023.0
348 Записывает в Result.z значение float(BitFieldExtractU32(PackedNormal, 10, 20)) / 1023.0
349 Записывает в Result.w значение float(BitFieldExtractU32(PackedNormal, 1, 31))
350 Записывает в Result.xyz значение Result.xyz * 2.0 - 1.0
351 Возвращает Result
```

<a id="sym-924003"></a>

## StoreGroupNormal

Shaders/Private/Lumen/SurfaceCache/LumenSurfaceCache.usf, строка 354 · function

```
void StoreGroupNormal(uint2 Coord,float4 Normal)
```

AST · строки 354–360

```
356 Записывает в Normal.xyz значение saturate(Normal.xyz * 0.5 + 0.5)
357 Объявляет — uint4 Temp = uint4((Normal.xyz + 1.0 / 2048.0) * 1023.0, Normal.w > 0.5 ? 1 : 0);
358 Объявляет — uint PackedNormal = Temp.x | (Temp.y << 10u) | (Temp.z << 20u) | (Temp.w << 31u);
359 Записывает в GroupNormalStorage[Coord.y][Coord.x] значение PackedNormal
```

<a id="sym-924004"></a>

## UnpackTileData

Shaders/Private/Lumen/SurfaceCache/LumenSurfaceCache.usf, строка 375 · prototype

```
UnpackTileData(PackedCardTileDataBuffer[TileDataOffset+GroupId.x],TileCoord,PageIndex)
```

Вхождение вызова · строки 375–375

```
375 В теле другой функции вызывается UnpackTileData(PackedCardTileDataBuffer[TileDataOffset + GroupId.x], TileCoord, PageIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924005"></a>

## StoreGroupAlbedo

Shaders/Private/Lumen/SurfaceCache/LumenSurfaceCache.usf, строка 406 · prototype

```
StoreGroupAlbedo(SharedCoord,Albedo)
```

Вхождение вызова · строки 406–406

```
406 В теле другой функции вызывается StoreGroupAlbedo(SharedCoord, Albedo). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924006"></a>

## StoreGroupNormal

Shaders/Private/Lumen/SurfaceCache/LumenSurfaceCache.usf, строка 407 · prototype

```
StoreGroupNormal(SharedCoord,Normal)
```

Вхождение вызова · строки 407–407

```
407 В теле другой функции вызывается StoreGroupNormal(SharedCoord, Normal). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924007"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Lumen/SurfaceCache/LumenSurfaceCache.usf, строка 413 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-924008"></a>

## InterlockedAdd

Shaders/Private/Lumen/SurfaceCache/LumenSurfaceCache.usf, строка 512 · prototype

```
InterlockedAdd(RWDilationTileAllocator[0],TileCount,TileDataOffset)
```

Вхождение вызова · строки 512–512

```
512 В теле другой функции вызывается InterlockedAdd(RWDilationTileAllocator[0], TileCount, TileDataOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924009"></a>

## InterlockedAdd

Shaders/Private/Lumen/SurfaceCache/LumenSurfaceCache.usf, строка 517 · prototype

```
InterlockedAdd(RWTileAllocator[0],TileCount,TileDataOffset)
```

Вхождение вызова · строки 517–517

```
517 В теле другой функции вызывается InterlockedAdd(RWTileAllocator[0], TileCount, TileDataOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924010"></a>

## EncodeSurfaceCacheDepth

Shaders/Private/Lumen/SurfaceCache/LumenSurfaceCache.ush, строка 13 · function

```
float EncodeSurfaceCacheDepth(float Depth,bool bValid)
```

AST · строки 13–19

```
16 Объявляет — float MaxValidDepth = float(0xFFFF - 1 - 0.5f) / float(0xFFFF);
17 Записывает в Depth значение min(Depth, MaxValidDepth)
18 Возвращает bValid ? Depth : 1.0f
```

<a id="sym-924011"></a>

## IsSurfaceCacheDepthValid

Shaders/Private/Lumen/SurfaceCache/LumenSurfaceCache.ush, строка 21 · function

```
bool IsSurfaceCacheDepthValid(float Depth)
```

Результат определяет оператор < для левого операнда Depth и правого операнда 1.0f.

AST · строки 21–24

```
23 Возвращает Depth < 1.0f
```

<a id="sym-924012"></a>

## DecodeSurfaceCacheCardSpaceNormal

Shaders/Private/Lumen/SurfaceCache/LumenSurfaceCache.ush, строка 26 · function

```
float3 DecodeSurfaceCacheCardSpaceNormal(float2 EncodedNormal)
```

AST · строки 26–32

```
28 Объявляет — float3 CardSpaceNormal;
29 Записывает в CardSpaceNormal.xy значение EncodedNormal.xy * 2.0f - 1.0f
30 Записывает в CardSpaceNormal.z значение sqrt(max(1.0f - length2(CardSpaceNormal.xy), 0.0001f))
31 Возвращает CardSpaceNormal
```

<a id="sym-924013"></a>

## DecodeSurfaceCacheNormal

Shaders/Private/Lumen/SurfaceCache/LumenSurfaceCache.ush, строка 35 · function

```
float3 DecodeSurfaceCacheNormal(FLumenCardData Card,float2 EncodedNormal)
```

AST · строки 35–39

```
37 Объявляет — float3 CardSpaceNormal = DecodeSurfaceCacheCardSpaceNormal(EncodedNormal);
38 Возвращает normalize(mul(Card.WorldToLocalRotation, CardSpaceNormal))
```

<a id="sym-924014"></a>

## DecodeSurfaceCacheAlbedo

Shaders/Private/Lumen/SurfaceCache/LumenSurfaceCache.ush, строка 44 · function

```
float3 DecodeSurfaceCacheAlbedo(float3 EncodedAlbedo)
```

AST · строки 44–48

```
46 Объявляет — float3 Albedo = ApplyDiffuseColorBoost(EncodedAlbedo * EncodedAlbedo, DiffuseColorBoost);
47 Возвращает Albedo
```

<a id="sym-924015"></a>

## CombineFinalLighting

Shaders/Private/Lumen/SurfaceCache/LumenSurfaceCache.ush, строка 50 · function

```
float3 CombineFinalLighting(float3 Albedo,float3 Emissive,float3 DirectLighting,float3 IndirectLighting)
```

AST · строки 50–61

```
52 Записывает в Albedo значение DecodeSurfaceCacheAlbedo(Albedo)
54 Объявляет — float3 DiffuseLambert = Albedo * (1 / PI);
55 Объявляет — float3 FinalLighting = (DirectLighting + IndirectLighting) * DiffuseLambert + Emissive;
58 Записывает в FinalLighting значение max(MakeFinite(FinalLighting), float3(0.0f, 0.0f, 0.0f))
60 Возвращает FinalLighting
```

<a id="sym-924016"></a>

## GetSurfaceCacheData

Shaders/Private/Lumen/SurfaceCache/LumenSurfaceCache.ush, строка 77 · function

```
FLumenSurfaceCacheData GetSurfaceCacheData(FLumenCardData Card,float2 CardUV,float2 AtlasUV)
```

AST · строки 77–100

```
79 Объявляет — float Depth = Texture2DSampleLevel(LumenCardScene.DepthAtlas, GlobalPointClampedSampler, AtlasUV, 0).x;
81 Объявляет — FLumenSurfaceCacheData SurfaceCacheData;
82 Записывает в SurfaceCacheData.Depth значение Depth
83 Записывает в SurfaceCacheData.bValid значение IsSurfaceCacheDepthValid(Depth)
84 Записывает в SurfaceCacheData.Albedo значение float3(0.0f, 0.0f, 0.0f)
85 Записывает в SurfaceCacheData.Emissive значение float3(0.0f, 0.0f, 0.0f)
87 Объявляет — float2 NormalXY = float2(0.5f, 0.5f);
89 Если (SurfaceCacheData.bValid)
91   Записывает в SurfaceCacheData.Albedo значение DecodeSurfaceCacheAlbedo(Texture2DSampleLevel(LumenCardScene.AlbedoAtlas, GlobalPointClampedSampler, AtlasUV, 0).xyz)
92   Записывает в SurfaceCacheData.Emissive значение Texture2DSampleLevel(LumenCardScene.EmissiveAtlas, GlobalPointClampedSampler, AtlasUV, 0).x
93   Записывает в NormalXY значение Texture2DSampleLevel(LumenCardScene.NormalAtlas, GlobalPointClampedSampler, AtlasUV, 0).xy
96 Записывает в SurfaceCacheData.WorldNormal значение DecodeSurfaceCacheNormal(Card, NormalXY)
97 Записывает в SurfaceCacheData.WorldPosition значение GetCardWorldPosition(Card, CardUV, SurfaceCacheData.Depth)
99 Возвращает SurfaceCacheData
```

<a id="sym-924017"></a>

## ResLevelXYToSizeInPages

Shaders/Private/Lumen/SurfaceCache/LumenSurfaceCacheSampling.ush, строка 88 · function

```
uint2 ResLevelXYToSizeInPages(uint2 ResLevelXY)
```

AST · строки 88–91

```
90 Возвращает select(ResLevelXY > SUB_ALLOCATION_RES_LEVEL, 1u << (ResLevelXY - SUB_ALLOCATION_RES_LEVEL), 1)
```

<a id="sym-924018"></a>

## GetSizeInPages

Shaders/Private/Lumen/SurfaceCache/LumenSurfaceCacheSampling.ush, строка 93 · function

```
uint2 GetSizeInPages(FLumenCardData Card,uint ResLevel)
```

AST · строки 93–97

```
95 Объявляет — uint2 ResLevelXY = ResLevel - Card.ResLevelToResLevelXYBias;
96 Возвращает ResLevelXYToSizeInPages(ResLevelXY)
```

<a id="sym-924019"></a>

## ComputeSurfaceCacheSample

Shaders/Private/Lumen/SurfaceCache/LumenSurfaceCacheSampling.ush, строка 99 · function

```
FLumenCardSample ComputeSurfaceCacheSample(FLumenCardData Card,uint CardIndex,float2 LocalSamplePosition,float SampleRadius,bool bHiResSurface)
```

AST · строки 99–190

```
102 Объявляет — float2 CardUV = min(SamplePositonToCardUV(Card, LocalSamplePosition), 0.999999f);
104 Объявляет — uint2 SizeInPages = Card.SizeInPages;
105 Объявляет — uint PageTableOffset = Card.PageTableOffset;
107 Если (bHiResSurface)
109   Записывает в SizeInPages значение Card.HiResSizeInPages
110   Записывает в PageTableOffset значение Card.HiResPageTableOffset
113 Объявляет — uint2 PageCoord = CardUV * SizeInPages;
114 Объявляет — uint LinearPageCoord = PageCoord.x + PageCoord.y * SizeInPages.x;
116 Объявляет — const uint PageTableIndex = PageTableOffset + LinearPageCoord;
117 Объявляет — const uint2 PageTableValue = LumenCardScene.PageTableBuffer.Load2(8 * PageTableIndex);
119 Объявляет — uint2 AtlasBias;
120 Записывает в AtlasBias.x значение ((PageTableValue.x >> 0) & 0xFFF) * MIN_CARD_RESOLUTION
121 Записывает в AtlasBias.y значение ((PageTableValue.x >> 12) & 0xFFF) * MIN_CARD_RESOLUTION
123 Объявляет — uint2 ResLevelXY;
124 Записывает в ResLevelXY.x значение (PageTableValue.x >> 24) & 0xF
125 Записывает в ResLevelXY.y значение (PageTableValue.x >> 28) & 0xF
128 Объявляет — const uint CardPageIndex = PageTableValue.y;
131 Записывает в SizeInPages значение ResLevelXYToSizeInPages(ResLevelXY)
132 Записывает в PageCoord значение CardUV * SizeInPages
133 Объявляет — uint2 AtlasScale = select(ResLevelXY > SUB_ALLOCATION_RES_LEVEL, PHYSICAL_PAGE_SIZE, (1u << ResLevelXY));
135 Объявляет — float2 PageUV = frac(CardUV * SizeInPages);
139 Объявляет — float2 MinUVBorder = select(PageCoord.xy == 0, 0.0f, 0.5f);
140 Объявляет — float2 MaxUVBorder = select(PageCoord.xy + 1 == SizeInPages.xy, 0.0f, 0.5f);
141 Объявляет — float2 CoordInPage = (PageUV * (AtlasScale - MinUVBorder - MaxUVBorder)) + MinUVBorder;
143 Объявляет — float SubTexelPrecisionBias = 1.0f / 512.0f;
146 Записывает в CoordInPage значение clamp(CoordInPage, 0.5f, AtlasScale - 0.5f - SubTexelPrecisionBias)
148 Объявляет — float2 PhysicalAtlasUV = (CoordInPage + AtlasBias) * LumenCardScene.InvPhysicalAtlasSize;
149 Объявляет — uint2 CardTileAtlasCoord = (CoordInPage + AtlasBias) / CARD_TILE_SIZE;
154 Объявляет — float2 IndirectLightingPhysicalAtlasUV = PhysicalAtlasUV;
157 Объявляет — uint2 PackedFeedback = 0;
158 Ветка препроцессора — #if SURFACE_CACHE_FEEDBACK && SURFACE_CACHE_HIGH_RES_PAGES
161   Объявляет — float SampleResolution = max(Card.LocalExtent.x, Card.LocalExtent.y) / max(SampleRadius, 1.0f);
162   Объявляет — uint DesiredResLevel = clamp(log2(SampleResolution) + SurfaceCacheFeedbackResLevelBias, MIN_RES_LEVEL, MAX_RES_LEVEL);
164   Объявляет — uint2 LevelSizeInPages = GetSizeInPages(Card, DesiredResLevel);
165   Объявляет — uint2 LocalPageCoord = CardUV * LevelSizeInPages;
167   Записывает в PackedFeedback.x значение CardIndex | (DesiredResLevel << 24)
168   Записывает в PackedFeedback.y значение LocalPageCoord.x + (LocalPageCoord.y << 8)
172 Объявляет — float2 FracUV = frac(PhysicalAtlasUV * LumenCardScene.PhysicalAtlasSize + 0.5f + SubTexelPrecisionBias);
174 Объявляет — float4 TexelBilinearWeights;
175 Записывает в TexelBilinearWeights.x значение (1.0 - FracUV.x) * (FracUV.y)
176 Записывает в TexelBilinearWeights.y значение (FracUV.x) * (FracUV.y)
177 Записывает в TexelBilinearWeights.z значение (FracUV.x) * (1 - FracUV.y)
178 Записывает в TexelBilinearWeights.w значение (1 - FracUV.x) * (1 - FracUV.y)
180 Объявляет — FLumenCardSample CardSample;
181 Записывает в CardSample.CardIndex значение CardIndex
182 Записывает в CardSample.CardPageIndex значение CardPageIndex
183 Записывает в CardSample.PhysicalAtlasUV значение PhysicalAtlasUV
184 Записывает в CardSample.TexelBilinearWeights значение TexelBilinearWeights
185 Записывает в CardSample.IndirectLightingPhysicalAtlasUV значение IndirectLightingPhysicalAtlasUV
186 Записывает в CardSample.bValid значение ResLevelXY.x > 0
187 Записывает в CardSample.PackedFeedback значение PackedFeedback
188 Записывает в CardSample.CardTileAtlasCoord значение CardTileAtlasCoord
189 Возвращает CardSample
```

<a id="sym-924020"></a>

## InitCardSampleAccumulator

Shaders/Private/Lumen/SurfaceCache/LumenSurfaceCacheSampling.ush, строка 208 · function

```
void InitCardSampleAccumulator(inout FCardSampleAccumulator CardSampleAccumulator)
```

AST · строки 208–220

```
210 Записывает в CardSampleAccumulator.MaxSampleWeight значение 0.0f
211 Записывает в CardSampleAccumulator.DirectLightingSum значение 0.0f
212 Записывает в CardSampleAccumulator.IndirectLightingSum значение 0.0f
213 Записывает в CardSampleAccumulator.FinalLightingSum значение 0.0f
214 Записывает в CardSampleAccumulator.SampleWeightSum значение 0.0f
216 Записывает в CardSampleAccumulator.CardSample значение (FLumenCardSample) 0
217 Записывает в CardSampleAccumulator.CardSample.bValid значение false
218 Записывает в CardSampleAccumulator.bHeightfield значение false
219 Записывает в CardSampleAccumulator.bValidMeshCardsIndex значение false
```

<a id="sym-924021"></a>

## SampleSurfaceCacheAtlas

Shaders/Private/Lumen/SurfaceCache/LumenSurfaceCacheSampling.ush, строка 222 · function

```
float3 SampleSurfaceCacheAtlas(Texture2D AtlasTexture,float2 AtlasUV,float4 TexelWeights)
```

AST · строки 222–233

```
224 Объявляет — float4 SampleX4 = AtlasTexture.GatherRed(GlobalPointClampedSampler, AtlasUV);
225 Объявляет — float4 SampleY4 = AtlasTexture.GatherGreen(GlobalPointClampedSampler, AtlasUV);
226 Объявляет — float4 SampleZ4 = AtlasTexture.GatherBlue(GlobalPointClampedSampler, AtlasUV);
228 Объявляет — float3 Sample;
229 Записывает в Sample.x значение dot(SampleX4, TexelWeights)
230 Записывает в Sample.y значение dot(SampleY4, TexelWeights)
231 Записывает в Sample.z значение dot(SampleZ4, TexelWeights)
232 Возвращает Sample
```

<a id="sym-924022"></a>

## SampleLumenCard

Shaders/Private/Lumen/SurfaceCache/LumenSurfaceCacheSampling.ush, строка 235 · function

```
void SampleLumenCard(float3 MeshCardsSpacePosition,float3 MeshCardsSpaceNormal,float SampleRadius,float SurfaceCacheBias,uint CardIndex,float3 AxisWeights,bool bHiResSurface,bool bHeightfield,inout FCardSampleAccumulator CardSampleAccumulator)
```

AST · строки 235–437

```
246 Если (CardIndex < LumenCardScene.NumCards)
248   Объявляет — FLumenCardData LumenCardData = GetLumenCardData(CardIndex);
249   Если (LumenCardData.bVisible)
251     Объявляет — float3 CardSpacePosition = RotateMeshCardsToCard(MeshCardsSpacePosition - LumenCardData.MeshCardsOrigin, LumenCardData);
252     Если (all(abs(CardSpacePosition) <= LumenCardData.LocalExtent + 0.5f * SurfaceCacheBias))
254       Записывает в CardSpacePosition.xy значение clamp(CardSpacePosition.xy, -LumenCardData.LocalExtent.xy, LumenCardData.LocalExtent.xy)
256       Объявляет — FLumenCardSample CardSample = ComputeSurfaceCacheSample(LumenCardData, CardIndex, CardSpacePosition.xy, SampleRadius, bHiResSurface);
257       Если (CardSample.bValid)
260         Объявляет — float NormalWeight = 1.0f;
261         Если (!bHeightfield)
263           Если (LumenCardData.AxisAlignedDirection < 2)
265             Записывает в NormalWeight значение AxisWeights.x
267           Иначе
267             Если (LumenCardData.AxisAlignedDirection < 4)
269               Записывает в NormalWeight значение AxisWeights.y
271             Иначе
273               Записывает в NormalWeight значение AxisWeights.z
277         Если (NormalWeight > 0.0f)
279           Объявляет — float4 TexelDepths = DepthAtlas.Gather(GlobalPointClampedSampler, CardSample.PhysicalAtlasUV, 0.0f);
281           Объявляет — float NormalizedHitDistance = -(CardSpacePosition.z / LumenCardData.LocalExtent.z) * 0.5f + 0.5f;
282           Объявляет — float BiasTreshold = SurfaceCacheBias / LumenCardData.LocalExtent.z;
283           Объявляет — float BiasFalloff = 0.25f * BiasTreshold;
285           Объявляет — float4 TexelVisibility = 0.0f;
286           Цикл — for (uint TexelIndex = 0; TexelIndex < 4; ++TexelIndex)
289             Если (IsSurfaceCacheDepthValid(TexelDepths[TexelIndex]))
292               Если (bHeightfield)
294                 Записывает в TexelVisibility[TexelIndex] значение 1.0f
296               Иначе
298                 Записывает в TexelVisibility[TexelIndex] значение 1.0f - saturate((abs(NormalizedHitDistance - TexelDepths[TexelIndex]) - BiasTreshold) / BiasFalloff)
303           Объявляет — float4 TexelWeights = CardSample.TexelBilinearWeights * TexelVisibility;
305           Объявляет — float CardSampleWeight = NormalWeight * dot(TexelWeights, 1.0f);
306           Если (CardSampleWeight > 0.0f)
309             Объявляет — float TexelWeightSum = dot(TexelWeights, 1.0f);
310             Обновляет TexelWeights операцией /= с TexelWeightSum
312             Объявляет — float3 DirectLighting = SampleSurfaceCacheAtlas(DirectLightingAtlas, CardSample.PhysicalAtlasUV, TexelWeights) * OneOverCachedLightingPreExposure;
313             Объявляет — float3 IndirectLighting = SampleSurfaceCacheAtlas(IndirectLightingAtlas, CardSample.IndirectLightingPhysicalAtlasUV, TexelWeights) * OneOverCachedLightingPreExposure;
314             Объявляет — float3 FinalLighting = SampleSurfaceCacheAtlas(FinalLightingAtlas, CardSample.PhysicalAtlasUV, TexelWeights) * OneOverCachedLightingPreExposure;
317             Ветка препроцессора — #if ENABLE_VISUALIZE_MODE == 1
319               Если (VisualizeMode == VISUALIZE_MODE_DIRECT_LIGHTING)
321                 Записывает в FinalLighting значение DirectLighting
323               Иначе
323                 Если (VisualizeMode == VISUALIZE_MODE_INDIRECT_LIGHTING)
325                   Записывает в FinalLighting значение IndirectLighting
327                 Иначе
327                   Если (VisualizeMode == VISUALIZE_MODE_ALBEDO || VisualizeMode == VISUALIZE_MODE_CARD_SHARING_ID)
329                     Объявляет — float3 Albedo = DecodeSurfaceCacheAlbedo(SampleSurfaceCacheAtlas(AlbedoAtlas, CardSample.PhysicalAtlasUV, TexelWeights));
330                     Записывает в FinalLighting значение Albedo * View.OneOverPreExposure
332                   Иначе
332                     Если (VisualizeMode == VISUALIZE_MODE_NORMALS)
334                       Объявляет — FLumenCardData Card = GetLumenCardData(CardSample.CardIndex);
335                       Объявляет — float3 WorldSpaceNormal = DecodeSurfaceCacheNormal(Card, SampleSurfaceCacheAtlas(NormalAtlas, CardSample.PhysicalAtlasUV, TexelWeights).xy);
336                       Записывает в FinalLighting значение (WorldSpaceNormal * 0.5f + 0.5f) * View.OneOverPreExposure
338                     Иначе
338                       Если (VisualizeMode == VISUALIZE_MODE_EMISSIVE)
340                         Объявляет — float3 Emissive = SampleSurfaceCacheAtlas(EmissiveAtlas, CardSample.PhysicalAtlasUV, TexelWeights) * OneOverCachedLightingPreExposure;
341                         Записывает в FinalLighting значение Emissive
343                       Иначе
343                         Если (VisualizeMode == VISUALIZE_MODE_CARD_WEIGHTS)
345                           Объявляет — float3 RandomColor;
346                           Записывает в RandomColor.x значение (CardSample.CardIndex % 4) / 3.0f
347                           Записывает в RandomColor.y значение ((CardSample.CardIndex / 4) % 4) / 3.0f
348                           Записывает в RandomColor.z значение saturate(1.0f - RandomColor.x - RandomColor.y)
351                           Объявляет — float2 UVGrid = frac(CardSample.PhysicalAtlasUV * LumenCardScene.PhysicalAtlasSize / 8.0f);
352                           Записывает в UVGrid значение smoothstep(abs(UVGrid - 0.5f), 0.0f, 0.01f)
353                           Обновляет RandomColor операцией *= с lerp(0.25f, 1.0f, saturate(UVGrid.x * UVGrid.y))
355                           Записывает в FinalLighting значение RandomColor * View.OneOverPreExposure
357                         Иначе
357                           Если (VisualizeMode == VISUALIZE_MODE_TILE_SHADOW_DOWNSAMPLE_FACTOR)
359                             Объявляет — uint2 TileCoordInAtlas = uint2(CardSample.PhysicalAtlasUV * LumenCardScene.PhysicalAtlasSize / 8);
360                             Объявляет — uint AtlasWidthInTiles = LumenCardScene.PhysicalAtlasSize.x / 8;
362                             Объявляет — float3 TileColor = GetLumenCardTileShadowDownsampleFactorVisualizationColor(TileCoordInAtlas, AtlasWidthInTiles);
365                             Объявляет — float2 UVGrid = frac(CardSample.PhysicalAtlasUV * LumenCardScene.PhysicalAtlasSize / 8.0f);
366                             Записывает в UVGrid значение abs(UVGrid * 2 - 1)
367                             Записывает в UVGrid значение select(UVGrid > 0.98, float2(0, 0), float2(1, 1))
369                             Записывает в FinalLighting значение View.OneOverPreExposure * UVGrid.x * UVGrid.y * TileColor
371                           Иначе
371                             Если (VisualizeMode == VISUALIZE_MODE_DIRECT_LIGHTING_UPDATES || VisualizeMode == VISUALIZE_MODE_INDIRECT_LIGHTING_UPDATES || VisualizeMode == VISUALIZE_MODE_LAST_USED_PAGE || VisualizeMode == VISUALIZE_MODE_LAST_USED_PAGE_HIGH_RES)
373                               Объявляет — FLumenCardPageData LumenCardPage = GetLumenCardPageData(CardSample.CardPageIndex);
375                               Объявляет — uint LastUpdateFrameIndex = 0;
376                               Объявляет — float VisScale = 8.0f;
377                               Если (VisualizeMode == VISUALIZE_MODE_DIRECT_LIGHTING_UPDATES)
379                                 Записывает в LastUpdateFrameIndex значение LumenCardPage.LastDirectLightingUpdateFrameIndex
381                               Иначе
381                                 Если (VisualizeMode == VISUALIZE_MODE_INDIRECT_LIGHTING_UPDATES)
383                                   Записывает в LastUpdateFrameIndex значение LumenCardPage.LastIndirectLightingUpdateFrameIndex
384                                   Обновляет VisScale операцией *= с 2.0f
386                                 Иначе
386                                   Если (VisualizeMode == VISUALIZE_MODE_LAST_USED_PAGE)
388                                     Ветка препроцессора — #if SURFACE_CACHE_FEEDBACK
389                                       Записывает в LastUpdateFrameIndex значение RWCardPageLastUsedBuffer[CardSample.CardPageIndex]
392                                   Иначе
392                                     Если (VisualizeMode == VISUALIZE_MODE_LAST_USED_PAGE_HIGH_RES)
394                                       Ветка препроцессора — #if SURFACE_CACHE_FEEDBACK
395                                         Записывает в LastUpdateFrameIndex значение RWCardPageHighResLastUsedBuffer[CardSample.CardPageIndex]
399                               Объявляет — uint FramesSinceLastUpdated = SurfaceCacheUpdateFrameIndex - LastUpdateFrameIndex;
400                               Объявляет — float3 VisColor = lerp(float3(1, 0, 0), float3(0, 0, 1), saturate(FramesSinceLastUpdated / VisScale));
401                               Если (FramesSinceLastUpdated < 1)
403                                 Записывает в VisColor значение float3(1, 1, 1)
405                               Записывает в FinalLighting значение VisColor * View.OneOverPreExposure
407                             Иначе
407                               Если (VisualizeMode == VISUALIZE_MODE_RADIOSITY_NUM_FRAMES_ACCUMULATED)
410                                 Объявляет — float2 UVGrid = frac(CardSample.PhysicalAtlasUV * LumenCardScene.PhysicalAtlasSize / 8.0f);
411                                 Записывает в UVGrid значение abs(UVGrid * 2 - 1)
412                                 Записывает в UVGrid значение select(UVGrid > 0.98, float2(0, 0), float2(1, 1))
414                                 Объявляет — float NumFramesAccumulated = RadiosityNumFramesAccumulatedAtlas[CardSample.CardTileAtlasCoord].x * 255.0f;
415                                 Записывает в FinalLighting значение NumFramesAccumulated / 4.0f * UVGrid.x * UVGrid.y * View.OneOverPreExposure
420             Обновляет CardSampleAccumulator.DirectLightingSum операцией += с DirectLighting * CardSampleWeight
421             Обновляет CardSampleAccumulator.IndirectLightingSum операцией += с IndirectLighting * CardSampleWeight
422             Обновляет CardSampleAccumulator.FinalLightingSum операцией += с FinalLighting * CardSampleWeight
423             Обновляет CardSampleAccumulator.SampleWeightSum операцией += с CardSampleWeight
426             Если (CardSampleWeight > CardSampleAccumulator.MaxSampleWeight)
428               Записывает в CardSampleAccumulator.CardSample значение CardSample
429               Записывает в CardSampleAccumulator.MaxSampleWeight значение CardSampleWeight
```

<a id="sym-924023"></a>

## SampleLumenMeshCards

Shaders/Private/Lumen/SurfaceCache/LumenSurfaceCacheSampling.ush, строка 442 · function

```
void SampleLumenMeshCards(uint MeshCardsIndex,float3 WorldSpacePosition,float3 WorldSpaceNormal,float SampleRadius,float SurfaceCacheBias,bool bHiResSurface,inout FCardSampleAccumulator CardSampleAccumulator)
```

AST · строки 442–556

```
452 Если (MeshCardsIndex < LumenCardScene.NumMeshCards)
454   Объявляет — FLumenMeshCardsData MeshCardsData = GetLumenMeshCardsData(MeshCardsIndex);
455   Если (MeshCardsData.bMostlyTwoSided)
458     Обновляет SurfaceCacheBias операцией += с 50.0f
461   Объявляет — float3 MeshCardsSpacePosition = mul(WorldSpacePosition - MeshCardsData.WorldOrigin, MeshCardsData.WorldToLocalRotation);
462   Объявляет — float3 MeshCardsSpaceNormal = mul(WorldSpaceNormal, MeshCardsData.WorldToLocalRotation);
464   Объявляет — uint CardMask = 0;
465   Объявляет — float3 AxisWeights = MeshCardsSpaceNormal * MeshCardsSpaceNormal;
468   Если (AxisWeights.x > 0.0f)
470     Обновляет CardMask операцией |= с MeshCardsData.CardLookup[MeshCardsSpaceNormal.x < 0.0f ? 0 : 1]
472   Если (AxisWeights.y > 0.0f)
474     Обновляет CardMask операцией |= с MeshCardsData.CardLookup[MeshCardsSpaceNormal.y < 0.0f ? 2 : 3]
476   Если (AxisWeights.z > 0.0f)
478     Обновляет CardMask операцией |= с MeshCardsData.CardLookup[MeshCardsSpaceNormal.z < 0.0f ? 4 : 5]
483   Объявляет — uint CulledCardMask = 0;
484   Цикл с условием — while (CardMask != 0)
486     Объявляет — const uint NextBitIndex = firstbitlow(CardMask);
487     Объявляет — const uint NextBitMask = 1u << NextBitIndex;
488     Обновляет CardMask операцией ^= с NextBitMask
490     Объявляет — uint CardIndex = MeshCardsData.CardOffset + NextBitIndex;
491     Объявляет — FLumenCardData LumenCardData = GetLumenCardData(CardIndex);
493     Если (all(abs(MeshCardsSpacePosition - LumenCardData.MeshCardsOrigin) <= LumenCardData.MeshCardsExtent + 0.5f * SurfaceCacheBias))
495       Обновляет CulledCardMask операцией |= с NextBitMask
498   Записывает в CardMask значение CulledCardMask
501   Если (MeshCardsData.bHeightfield)
503     Записывает в CardMask значение (1 << LUMEN_HEIGHTFIELD_LOCAL_CARD_INDEX)
507   Цикл с условием — while (CardMask != 0)
509     Объявляет — const uint NextBitIndex = firstbitlow(CardMask);
510     Обновляет CardMask операцией ^= с 1u << NextBitIndex
512     Объявляет — uint CardIndex = MeshCardsData.CardOffset + NextBitIndex;
513     Объявляет — FLumenCardData LumenCardData = GetLumenCardData(CardIndex);
514     Если (LumenCardData.bVisible)
516       Вызывает SampleLumenCard( MeshCardsSpacePosition, MeshCardsSpaceNormal, SampleRadius, SurfaceCacheBias, CardIndex, AxisWeights, bHiResSurface, MeshCardsData.bHeightfield, CardSampleAccumulator)
529   Записывает в CardSampleAccumulator.bHeightfield значение CardSampleAccumulator.bHeightfield || MeshCardsData.bHeightfield
530   Записывает в CardSampleAccumulator.bValidMeshCardsIndex значение true
533   Ветка препроцессора — #if ENABLE_VISUALIZE_MODE == 1
534     Если (VisualizeMode == VISUALIZE_MODE_CARD_SHARING_ID)
536       Если (CardSampleAccumulator.SampleWeightSum <= 0.0f)
538         Записывает в CardSampleAccumulator.SampleWeightSum значение 1.0f
541       Объявляет — uint CardSharingId = MeshCardsIndexToCardSharingIdBuffer[MeshCardsIndex];
542       Объявляет — float3 DebugColor;
543       Если (CardSharingId == 0xffffffff)
545         Записывает в DebugColor значение 0.0f
547       Иначе
549         Записывает в DebugColor значение IntToColor(CardSharingId) * View.OneOverPreExposure * CardSampleAccumulator.SampleWeightSum
552       Записывает в CardSampleAccumulator.FinalLightingSum значение lerp(CardSampleAccumulator.FinalLightingSum, DebugColor, 0.9f)
```

<a id="sym-924024"></a>

## InitSurfaceCacheSample

Shaders/Private/Lumen/SurfaceCache/LumenSurfaceCacheSampling.ush, строка 567 · function

```
FSurfaceCacheSample InitSurfaceCacheSample()
```

AST · строки 567–576

```
569 Объявляет — FSurfaceCacheSample SurfaceCacheSample;
570 Записывает в SurfaceCacheSample.Radiance значение 0.0f
571 Записывает в SurfaceCacheSample.DirectLighting значение 0.0f
572 Записывает в SurfaceCacheSample.IndirectLighting значение 0.0f
573 Записывает в SurfaceCacheSample.bValid значение false
574 Записывает в SurfaceCacheSample.bHeightfield значение false
575 Возвращает SurfaceCacheSample
```

<a id="sym-924025"></a>

## EvaluateRayHitFromCardSampleAccumulator

Shaders/Private/Lumen/SurfaceCache/LumenSurfaceCacheSampling.ush, строка 578 · function

```
FSurfaceCacheSample EvaluateRayHitFromCardSampleAccumulator(uint2 DitherScreenCoord,float3 HitWorldPosition,float3 HitWorldNormal,FCardSampleAccumulator CardSampleAccumulator)
```

AST · строки 578–642

```
584 Объявляет — FSurfaceCacheSample SurfaceCacheSample = InitSurfaceCacheSample();
585 Записывает в SurfaceCacheSample.bHeightfield значение CardSampleAccumulator.bHeightfield
587 Если (CardSampleAccumulator.SampleWeightSum > 0.0f)
589   Записывает в SurfaceCacheSample.bValid значение true
590   Записывает в SurfaceCacheSample.Radiance значение CardSampleAccumulator.FinalLightingSum / CardSampleAccumulator.SampleWeightSum
591   Записывает в SurfaceCacheSample.DirectLighting значение CardSampleAccumulator.DirectLightingSum / CardSampleAccumulator.SampleWeightSum
592   Записывает в SurfaceCacheSample.IndirectLighting значение CardSampleAccumulator.IndirectLightingSum / CardSampleAccumulator.SampleWeightSum
594   Ветка препроцессора — #if SURFACE_CACHE_FEEDBACK
597     Если (all((DitherScreenCoord & SurfaceCacheFeedbackBufferTileWrapMask) == SurfaceCacheFeedbackBufferTileJitter) && SurfaceCacheFeedbackBufferSize > 0 && CardSampleAccumulator.SampleWeightSum > 0.1f)
601       Ветка препроцессора — #if SURFACE_CACHE_HIGH_RES_PAGES
603         Объявляет — uint WriteOffset = 0;
604         Вызывает InterlockedAdd(RWSurfaceCacheFeedbackBufferAllocator[0], 1, WriteOffset)
606         Если (WriteOffset < SurfaceCacheFeedbackBufferSize)
608           Записывает в RWSurfaceCacheFeedbackBuffer[WriteOffset] значение CardSampleAccumulator.CardSample.PackedFeedback
611         Записывает в RWCardPageHighResLastUsedBuffer[CardSampleAccumulator.CardSample.CardPageIndex] значение SurfaceCacheUpdateFrameIndex
613         Ветка препроцессора — #else
615           Записывает в RWCardPageLastUsedBuffer[CardSampleAccumulator.CardSample.CardPageIndex] значение SurfaceCacheUpdateFrameIndex
624 Ветка препроцессора — #if ENABLE_VISUALIZE_MODE == 1
626   Если ((VisualizeMode == VISUALIZE_MODE_SURFACE_CACHE || VisualizeMode == VISUALIZE_MODE_RADIOSITY_NUM_FRAMES_ACCUMULATED) && CardSampleAccumulator.SampleWeightSum <= 0.0f)
630     Записывает в SurfaceCacheSample.Radiance значение (CardSampleAccumulator.bValidMeshCardsIndex ? float3(1, 0, 1) : float3(1, 1, 0)) * View.OneOverPreExposure
633   Если (VisualizeMode == VISUALIZE_MODE_GEOMETRY_NORMALS)
635     Записывает в SurfaceCacheSample.Radiance значение (HitWorldNormal * 0.5f + 0.5f) * View.OneOverPreExposure
636     Записывает в SurfaceCacheSample.bValid значение true
641 Возвращает SurfaceCacheSample
```

<a id="sym-924026"></a>

## EvaluateRayHitFromSurfaceCache

Shaders/Private/Lumen/SurfaceCache/LumenSurfaceCacheSampling.ush, строка 647 · function

```
FSurfaceCacheSample EvaluateRayHitFromSurfaceCache(uint2 DitherScreenCoord,uint MeshCardsIndex,float3 HitWorldPosition,float3 HitWorldNormal,float SampleRadius,float SurfaceCacheBias,bool bHiResSurface)
```

AST · строки 647–673

```
656 Объявляет — FCardSampleAccumulator CardSampleAccumulator;
657 Вызывает InitCardSampleAccumulator(CardSampleAccumulator)
659 Вызывает SampleLumenMeshCards( MeshCardsIndex, HitWorldPosition, HitWorldNormal, SampleRadius, SurfaceCacheBias, bHiResSurface, /*inout*/ CardSampleAccumulator)
668 Возвращает EvaluateRayHitFromCardSampleAccumulator( DitherScreenCoord, HitWorldPosition, HitWorldNormal, CardSampleAccumulator)
```

<a id="sym-924027"></a>

## FindNearestInfillMaskPixel

Shaders/Private/MaterialCache/MaterialCacheABufferBorderFillHardwarePages.usf, строка 17 · function

```
bool FindNearestInfillMaskPixel(uint3 ABufferPhysicalLocation,out uint3 ABufferPhysicalLocationInFill)
```

AST с фрагментами · строки 17–50

```
19 Объявляет — static const uint TriangularIndices[] = { 0, 1, 1, 2, 2, 2, 3, 3, 3, 3 };
21 Объявляет — const uint SampleCount = BorderWidth * (BorderWidth + 1) >> 1;
25 Цикл — for (uint i = 0; i < SampleCount; i++)
27   Объявляет — const uint TriIndex = TriangularIndices[i];
28   Объявляет — const uint TriSampleIndex = i - (TriIndex * (TriIndex + 1) >> 1);
29   Объявляет — const int2 TriSample = int2(TriSampleIndex, TriIndex - TriSampleIndex);
31   Объявляет — const int2 OffsetSwizzles[] = { int2( TriSample.x + 1, TriSample.y ), int2( TriSample.x , -TriSample.y - 1), int2(-TriSample.x - 1, -TriSample.y - 1), int2(-TriSample.x - 1, TriSample.y ), };
38   Вызывает UNROLL_N(4)
39   Цикл — for (uint j = 0; j < 4; j++)
41     Если (R8Mask[ABufferPhysicalLocation + uint3(OffsetSwizzles[j], 0)])
43       Записывает в ABufferPhysicalLocationInFill значение ABufferPhysicalLocation + uint3(OffsetSwizzles[j], 0)
44       Возвращает true
49 Возвращает false
```

<a id="sym-924028"></a>

## GetMaterialCacheUV

Shaders/Private/MaterialCache/MaterialCacheCommon.ush, строка 14 · function

```
float2 GetMaterialCacheUV(FMaterialCacheDescriptor Descriptor,float2 SourceUV)
```

AST · строки 14–17

```
16 Возвращает SourceUV
```

<a id="sym-924029"></a>

## GetMaterialCacheUnwrapClipPosition

Shaders/Private/MaterialCache/MaterialCacheCommon.ush, строка 19 · function

```
float4 GetMaterialCacheUnwrapClipPosition(FMaterialCacheDescriptor Descriptor,float2 TexCoord,float4 UnwrapMinAndInvSize,float4 PageOffsetAndInvSize=float4 (0,0,1,1))
```

AST · строки 19–38

```
22 Записывает в TexCoord значение GetMaterialCacheUV(Descriptor, TexCoord)
25 Записывает в TexCoord значение (TexCoord - UnwrapMinAndInvSize.xy) * UnwrapMinAndInvSize.zw
29 Записывает в TexCoord значение PageOffsetAndInvSize.xy + PageOffsetAndInvSize.zw * TexCoord
32 Возвращает float4( TexCoord.x * 2.0f - 1.0f, 1.0f - TexCoord.y * 2.0f, 0.0f, 1.0f )
```

<a id="sym-924030"></a>

## GetMaterialCacheShadingData

Shaders/Private/MaterialCache/MaterialCacheCommon.ush, строка 40 · function

```
FMaterialCacheBinData GetMaterialCacheShadingData(uint Index)
```

AST · строки 40–55

```
44 Объявляет — const uint StrideDW4 = 4;
45 Объявляет — uint4 DW0 = MaterialCachePass.ShadingBinData[StrideDW4 * Index + 0];
46 Объявляет — uint4 DW4 = MaterialCachePass.ShadingBinData[StrideDW4 * Index + 1];
47 Объявляет — uint4 DW8 = MaterialCachePass.ShadingBinData[StrideDW4 * Index + 2];
49 Объявляет — FMaterialCacheBinData Data = (FMaterialCacheBinData)0;
50 Записывает в Data.ABufferPhysicalPosition значение DW0.xyz
51 Записывает в Data.PrimitiveData значение DW0.w
52 Записывает в Data.UVMinAndThreadAdvance значение asfloat(DW4)
53 Записывает в Data.UVMinAndInvSize значение asfloat(DW8)
54 Возвращает Data
```

<a id="sym-924031"></a>

## GetMaterialCacheCSShadePixel

Shaders/Private/MaterialCache/MaterialCacheCommon.ush, строка 57 · function

```
uint2 GetMaterialCacheCSShadePixel(uint3 DTid,uint4 TileParams,uint4 TileOrderingParams)
```

AST · строки 57–86

```
64 Если (DTid.x < TileParams.y)
66   Возвращает MortonDecode(DTid.x)
70 Обновляет DTid.x операцией -= с TileParams.y
73 Объявляет — uint2 Offset = MortonDecode(DTid.x & TileOrderingParams.x);
76 Объявляет — uint2 AxisOffset = uint2( TileParams.x, (DTid.x >> TileOrderingParams.y) << TileOrderingParams.z );
82 Объявляет — bool bAxis = DTid.x >= TileParams.z;
83 Обновляет Offset операцией += с bAxis ? uint2(AxisOffset.y - TileParams.x, AxisOffset.x) : AxisOffset.xy
85 Возвращает Offset
```

<a id="sym-924032"></a>

## GetMaterialCacheUVCoordinateIndex

Shaders/Private/MaterialCache/MaterialCacheCommon.ush, строка 88 · function

```
uint GetMaterialCacheUVCoordinateIndex(in FPrimitiveSceneData Data)
```

AST · строки 88–91

```
90 Возвращает Data.MaterialCacheDescriptor.x >> 30
```

<a id="sym-924033"></a>

## GetMaterialCacheState

Shaders/Private/MaterialCache/MaterialCacheMaterialCommon.ush, строка 11 · function

```
bool GetMaterialCacheState()
```

AST · строки 11–18

```
13 Ветка препроцессора — #if MATERIAL_CACHE
14   Возвращает true
15   Ветка препроцессора — #else // MATERIAL_CACHE
16     Возвращает false
```

<a id="sym-924034"></a>

## MaterialCacheUnpackPageTableUniform

Shaders/Private/MaterialCache/MaterialCacheMaterialCommon.ush, строка 21 · function

```
VTPageTableUniform MaterialCacheUnpackPageTableUniform(uint2 PackedPageTableUniform)
```

AST · строки 21–38

```
23 Объявляет — VTPageTableUniform Result;
24 Записывает в Result.UVScale значение 1.f
25 Записывает в Result.SizeInPages.x значение PackedPageTableUniform.y & 0xfff
26 Записывает в Result.SizeInPages.y значение Result.SizeInPages.x
27 Записывает в Result.MaxAnisoLog2 значение 0
28 Записывает в Result.XOffsetInPages значение PackedPageTableUniform.x & 0xfff
29 Записывает в Result.YOffsetInPages значение (PackedPageTableUniform.x >> 12) & 0xfff
30 Записывает в Result.vPageTableMipBias значение (PackedPageTableUniform.x >> 24) & 0xf
31 Записывает в Result.MipBiasGroup значение 0
32 Записывает в Result.MaxLevel значение (PackedPageTableUniform.y >> 24) & 0xf
33 Записывает в Result.AdaptiveLevelBias значение 0
34 Записывает в Result.AllocatedAdaptiveLevelBias значение PackedPageTableUniform.y >> 28
35 Записывает в Result.bPageTable32Bit значение (PackedPageTableUniform.y >> 12) & 0x1
36 Записывает в Result.ShiftedPageTableID значение PackedPageTableUniform.x & 0xf0000000
37 Возвращает Result
```

<a id="sym-924035"></a>

## GetMaterialCacheTextureDescriptor

Shaders/Private/MaterialCache/MaterialCacheMaterialCommon.ush, строка 41 · function

```
FMaterialCacheDescriptor GetMaterialCacheTextureDescriptor(FPrimitiveSceneData PrimitiveData)
```

AST · строки 41–48

```
43 Объявляет — FMaterialCacheDescriptor Out = (FMaterialCacheDescriptor)0;
44 Записывает в Out.TagOffset значение PrimitiveData.MaterialCacheDescriptor & 0xFFFF
46 Записывает в Out.UVChannel значение (PrimitiveData.MaterialCacheDescriptor >> 30)
47 Возвращает Out
```

<a id="sym-924036"></a>

## GetMaterialCacheTagOffset

Shaders/Private/MaterialCache/MaterialCacheMaterialCommon.ush, строка 50 · function

```
uint GetMaterialCacheTagOffset(FPrimitiveSceneData PrimitiveData)
```

AST · строки 50–53

```
52 Возвращает GetMaterialCacheTextureDescriptor(PrimitiveData).TagOffset
```

<a id="sym-924037"></a>

## GetMaterialCacheTextureDescriptorIsValid

Shaders/Private/MaterialCache/MaterialCacheMaterialCommon.ush, строка 55 · function

```
bool GetMaterialCacheTextureDescriptorIsValid(FPrimitiveSceneData PrimitiveData)
```

AST · строки 55–58

```
57 Возвращает GetMaterialCacheTagOffset(PrimitiveData) != ~0u
```

<a id="sym-924038"></a>

## GetMaterialPixelParameters

Shaders/Private/MaterialCache/MaterialCacheShade.usf, строка 28 · function

```
FMaterialPixelParameters GetMaterialPixelParameters(in FMaterialCacheBinData BinData,uint2 ThreadIndex)
```

AST · строки 28–48

```
30 Объявляет — FMaterialPixelParameters Out = (FMaterialPixelParameters)0;
31 Записывает в Out.PrimitiveId значение BinData.PrimitiveData.x
34 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
35   Объявляет — const uint UVCoordinateIndex = GetRootConstant2();
36   Объявляет — const float2 CenterThreadPosition = ThreadIndex + 0.5f.xx;
38   Записывает в Out.TexCoords[UVCoordinateIndex] значение BinData.UVMinAndThreadAdvance.xy + BinData.UVMinAndThreadAdvance.zw * CenterThreadPosition
40   Ветка препроцессора — #if USE_ANALYTIC_DERIVATIVES
42     Записывает в Out.TexCoords_DDX[0] значение 0.0f
43     Записывает в Out.TexCoords_DDY[0] значение 0.0f
47 Возвращает Out
```

<a id="sym-924039"></a>

## ShadeAttributes

Shaders/Private/MaterialCache/MaterialCacheShade.usf, строка 50 · function

```
FMaterialCacheABufferTag ShadeAttributes(in FMaterialCacheBinData BinData,uint2 ThreadIndex)
```

AST · строки 50–68

```
52 Записывает в ResolvedView значение ResolveView()
54 Объявляет — FVertexFactoryInterpolantsVSToPS Interpolants = (FVertexFactoryInterpolantsVSToPS)0;
55 Записывает в Interpolants.PixelPos значение ThreadIndex
57 Объявляет — float4 SvPosition = float4(ThreadIndex + 0.5f.xx, 0.0f, 1.0f);
58 Объявляет — const float4 ScreenPosition = SvPositionToResolvedScreenPosition(SvPosition);
59 Объявляет — const float3 TranslatedWorldPosition = SvPositionToResolvedTranslatedWorld(SvPosition);
61 Объявляет — FMaterialPixelParameters MaterialParameters = GetMaterialPixelParameters(BinData, ThreadIndex);
63 Объявляет — FPixelMaterialInputs PixelMaterialInputs;
64 Вызывает CalcMaterialParametersEx(MaterialParameters, PixelMaterialInputs, SvPosition, ScreenPosition, true, TranslatedWorldPosition, TranslatedWorldPosition)
66 Объявляет — FMaterialCacheABufferTag ABuffer = GetMaterialABuffer(MaterialParameters, PixelMaterialInputs);
67 Возвращает ABuffer
```

<a id="sym-924040"></a>

## GetMaterialABuffer

Shaders/Private/MaterialCache/MaterialCacheShadeCommon.ush, строка 18 · function

```
FMaterialCacheABufferTag GetMaterialABuffer(in FMaterialPixelParameters MaterialParameters,in FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 18–47

```
21 Ветка препроцессора — #if MATERIALBLENDING_ANY_TRANSLUCENT
22   Объявляет — bool bClipped = GetMaterialOpacity(PixelMaterialInputs) - 1e-2f < 0.0f;
23   Ветка препроцессора — #elif MATERIALBLENDING_MASKED // MATERIALBLENDING_ANY_TRANSLUCENT
24     Объявляет — bool bClipped = GetMaterialMask(PixelMaterialInputs) < 0.0f;
25     Ветка препроцессора — #else // MATERIALBLENDING_MASKED
26       Объявляет — bool bClipped = false;
30 Если (bClipped)
38 Ветка препроцессора — #if NUM_MATERIAL_OUTPUTS_GETMATERIALCACHE > 0
39   Ветка препроцессора — #if USE_ANALYTIC_DERIVATIVES
40     Возвращает TAG_NAME_ANALYTIC(GetMaterialCache)(MaterialParameters)
41     Ветка препроцессора — #else // USE_ANALYTIC_DERIVATIVES
42       Возвращает TAG_NAME(GetMaterialCache)(MaterialParameters)
44   Ветка препроцессора — #else // NUM_MATERIAL_OUTPUTS_GETMATERIALCACHE > 0
45     Возвращает TAG_NAME(GetABufferFromMaterialInputs_)(PixelMaterialInputs)
```

<a id="sym-924041"></a>

## GetMaterialBottomABuffer

Shaders/Private/MaterialCache/MaterialCacheShadeCommon.ush, строка 49 · function

```
FMaterialCacheABufferTag GetMaterialBottomABuffer(EMaterialCacheFlag Flags,uint3 ABufferPhysicalPosition,uint2 PagePixelPos)
```

AST · строки 49–59

```
51 Если (Flags & MatCache_DefaultBottomLayer)
53   Возвращает TAG_NAME(DefaultMaterialCacheABuffer_)()
55 Иначе
57   Возвращает TAG_NAME(LoadMaterialCacheABufferPixel_)(ABufferPhysicalPosition, PagePixelPos)
```

<a id="sym-924042"></a>

## StoreMaterialABufferPixel

Shaders/Private/MaterialCache/MaterialCacheShadeCommon.ush, строка 61 · function

```
void StoreMaterialABufferPixel(FMaterialCacheABufferTag Top,EMaterialCacheFlag Flags,uint3 ABufferPhysicalPosition,uint2 PagePixelPos)
```

AST · строки 61–68

```
63 Объявляет — FMaterialCacheABufferTag Bottom = GetMaterialBottomABuffer(Flags, ABufferPhysicalPosition, PagePixelPos);
65 Записывает в Top значение TAG_NAME(BlendMaterialCacheFixedFunctionLerp_)(Bottom, Top, Top.Weight)
67 Вызывает TAG_NAME(StoreMaterialCacheABufferPixel_)(Top, ABufferPhysicalPosition, PagePixelPos)
```

<a id="sym-924043"></a>

## ShadeAttributes

Shaders/Private/MaterialCache/MaterialCacheUnwrapNaniteShade.usf, строка 22 · function

```
FMaterialCacheABufferTag ShadeAttributes(in FPackedNaniteView PackedView,uint2 VisBufferPixelPos,uint ViewIndex)
```

AST · строки 22–51

```
24 Записывает в ResolvedView значение ResolveView()
26 Объявляет — FVertexFactoryInterpolantsVSToPS Interpolants = (FVertexFactoryInterpolantsVSToPS)0;
27 Записывает в Interpolants.PixelPos значение VisBufferPixelPos
28 Записывает в Interpolants.ViewIndex значение ViewIndex
30 Объявляет — FNaniteView NaniteView = UnpackNaniteView(PackedView);
31 Вызывает PatchViewState(NaniteView, ResolvedView)
33 Объявляет — float4 SvPosition = float4(VisBufferPixelPos + 0.5f.xx, 0.0f, 1.0f);
35 Объявляет — FMaterialPixelParameters MaterialParameters = GetMaterialPixelParameters(NaniteView, Interpolants, SvPosition);
37 Объявляет — const float4 ScreenPosition = SvPositionToResolvedScreenPosition(SvPosition);
39 Объявляет — FPixelMaterialInputs PixelMaterialInputs;
40 Вызывает CalcMaterialParametersEx( MaterialParameters, PixelMaterialInputs, SvPosition, ScreenPosition, true, MaterialParameters.WorldPosition_CamRelative, MaterialParameters.WorldPosition_NoOffsets_CamRelative )
50 Возвращает GetMaterialABuffer(MaterialParameters, PixelMaterialInputs)
```

<a id="sym-924044"></a>

## FindNearestInfillVisPixel

Shaders/Private/MaterialCache/MaterialCacheUnwrapNaniteShade.usf, строка 53 · function

```
bool FindNearestInfillVisPixel(inout uint2 VisBufferPixelPos,out uint DepthInt,out uint VisibleClusterIndex,out uint VisTriIndex)
```

AST с фрагментами · строки 53–88

```
55 Объявляет — static const uint TriangularIndices[] = { 0, 1, 1, 2, 2, 2, 3, 3, 3, 3 };
57 Объявляет — const uint BorderWidth = min(MaterialCachePass.TileOrderingParams.w, 4);
58 Объявляет — const uint SampleCount = BorderWidth * (BorderWidth + 1) >> 1;
62 Цикл — for (uint i = 0; i < SampleCount; i++)
64   Объявляет — const uint TriIndex = TriangularIndices[i];
65   Объявляет — const uint TriSampleIndex = i - (TriIndex * (TriIndex + 1) >> 1);
66   Объявляет — const int2 TriSample = int2(TriSampleIndex, TriIndex - TriSampleIndex);
68   Объявляет — const int2 OffsetSwizzles[] = { int2( TriSample.x + 1, TriSample.y ), int2( TriSample.x , -TriSample.y - 1), int2(-TriSample.x - 1, -TriSample.y - 1), int2(-TriSample.x - 1, TriSample.y ), };
75   Вызывает UNROLL_N(4)
76   Цикл — for (uint j = 0; j < 4; j++)
78     Вызывает UnpackVisPixel(NaniteShading.VisBuffer64[VisBufferPixelPos + OffsetSwizzles[j]], DepthInt, VisibleClusterIndex, VisTriIndex)
79     Если (VisibleClusterIndex != 0xFFFFFFFF)
81       Обновляет VisBufferPixelPos операцией += с OffsetSwizzles[j]
82       Возвращает true
87 Возвращает false
```

<a id="sym-924045"></a>

## Main

Shaders/Private/MaterialCache/MaterialCacheUnwrapVertexShader.usf, строка 33 · function

```
void Main(FVertexFactoryInput Input,out FMaterialCacheVSToPS Output)
```

AST · строки 33–70

```
35 Записывает в ResolvedView значение ResolveView()
37 Объявляет — FVertexFactoryIntermediates VFIntermediates = GetVertexFactoryIntermediates(Input);
39 Объявляет — const float4 WorldPositionExcludingWPO = VertexFactoryGetWorldPosition(Input, VFIntermediates);
40 Объявляет — const float3x3 TangentToLocal = VertexFactoryGetTangentToLocal(Input, VFIntermediates);
41 Объявляет — const float4 WorldPosition = WorldPositionExcludingWPO;
43 Объявляет — FMaterialVertexParameters VertexParameters = GetMaterialVertexParameters(Input, VFIntermediates, WorldPosition.xyz, TangentToLocal);
45 Записывает в Output.FactoryInterpolants значение VertexFactoryGetInterpolantsVSToPS(Input, VFIntermediates, VertexParameters)
47 Объявляет — const uint PageIndex = GetRootConstant0();
48 Объявляет — const uint ABufferPageIndex = GetRootConstant1();
50 Объявляет — const FMaterialCacheBinData BinData = GetMaterialCacheShadingData(PageIndex);
52 Ветка препроцессора — #if SUPPORTS_VIEWPORT_FROM_VS
53   Записывает в Output.PageIndex значение ABufferPageIndex
56 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 0
57   Объявляет — const uint UVCoordinateIndex = GetRootConstant3();
58   Объявляет — const float2 MaterialCacheUV = VertexParameters.TexCoords[UVCoordinateIndex].xy;
59   Ветка препроцессора — #else // NUM_MATERIAL_TEXCOORDS_VERTEX > 0
60     Объявляет — float2 MaterialCacheUV = 0.0f;
63 Записывает в Output.Position значение GetMaterialCacheUnwrapClipPosition( GetMaterialCacheTextureDescriptor(GetPrimitiveData(VertexParameters)), MaterialCacheUV, BinData.UVMinAndInvSize )
69 Записывает в Output.DualWorldPosition значение VertexFactoryGetRasterizedWorldPosition(Input, VFIntermediates, WorldPosition)
```

<a id="sym-924046"></a>

## GetInitialisedSubstrateData

Shaders/Private/MaterialTemplate.ush, строка 228 · function

```
FSubstrateData GetInitialisedSubstrateData()
```

AST · строки 228–228

```
228 Возвращает (FSubstrateData)0
```

<a id="sym-924047"></a>

## GetDynamicParameter

Shaders/Private/MaterialTemplate.ush, строка 302 · function

```
float4 GetDynamicParameter(FMaterialParticleParameters Parameters,float4 Default,int ParameterIndex=0)
```

AST · строки 302–354

```
304 Ветка препроцессора — #if (NIAGARA_PARTICLE_FACTORY)
305   Выбор ветви — switch ( ParameterIndex )
307     Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 1)
308       Ветка 0
309         Возвращает float4( (Parameters.DynamicParameterValidMask & 0x0001) == 0 ? Default.x : Parameters.DynamicParameter.x, (Parameters.DynamicParameterValidMask & 0x0002) == 0 ? Default.y : Parameters.DynamicParameter.y, (Parameters.DynamicParameterValidMask & 0x0004) == 0 ? Default.z : Parameters.DynamicParameter.z, (Parameters.DynamicParameterValidMask & 0x0008) == 0 ? Default.w : Parameters.DynamicParameter.w )
316     Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 2)
317       Ветка 1
318         Возвращает float4( (Parameters.DynamicParameterValidMask & 0x0010) == 0 ? Default.x : Parameters.DynamicParameter1.x, (Parameters.DynamicParameterValidMask & 0x0020) == 0 ? Default.y : Parameters.DynamicParameter1.y, (Parameters.DynamicParameterValidMask & 0x0040) == 0 ? Default.z : Parameters.DynamicParameter1.z, (Parameters.DynamicParameterValidMask & 0x0080) == 0 ? Default.w : Parameters.DynamicParameter1.w )
325     Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 4)
326       Ветка 2
327         Возвращает float4( (Parameters.DynamicParameterValidMask & 0x0100) == 0 ? Default.x : Parameters.DynamicParameter2.x, (Parameters.DynamicParameterValidMask & 0x0200) == 0 ? Default.y : Parameters.DynamicParameter2.y, (Parameters.DynamicParameterValidMask & 0x0400) == 0 ? Default.z : Parameters.DynamicParameter2.z, (Parameters.DynamicParameterValidMask & 0x0800) == 0 ? Default.w : Parameters.DynamicParameter2.w )
334     Ветка препроцессора — #if (DYNAMIC_PARAMETERS_MASK & 8)
335       Ветка 3
336         Возвращает float4( (Parameters.DynamicParameterValidMask & 0x1000) == 0 ? Default.x : Parameters.DynamicParameter3.x, (Parameters.DynamicParameterValidMask & 0x2000) == 0 ? Default.y : Parameters.DynamicParameter3.y, (Parameters.DynamicParameterValidMask & 0x4000) == 0 ? Default.z : Parameters.DynamicParameter3.z, (Parameters.DynamicParameterValidMask & 0x8000) == 0 ? Default.w : Parameters.DynamicParameter3.w )
343     Ветка default
344       Возвращает Default
346   Ветка препроцессора — #elif (PARTICLE_FACTORY)
347     Если ( ParameterIndex == 0 )
349       Возвращает Parameters.DynamicParameter
352 Возвращает Default
```

<a id="sym-924048"></a>

## FPixelMaterialInputs::GetFrontSubstrateData

Shaders/Private/MaterialTemplate.ush, строка 376 · function

```
FSubstrateData FPixelMaterialInputs::GetFrontSubstrateData()
```

AST · строки 376–383

```
378 Ветка препроцессора — #if SUBSTRATE_USE_FULLYSIMPLIFIED_MATERIAL == 1
379   Возвращает FullySimplifiedFrontMaterial
380   Ветка препроцессора — #else
381     Возвращает FrontMaterial
```

<a id="sym-924049"></a>

## FMaterialPixelParameters::GetFrontSubstrateHeader

Shaders/Private/MaterialTemplate.ush, строка 626 · function

```
FSubstratePixelHeader FMaterialPixelParameters::GetFrontSubstrateHeader()
```

AST · строки 626–640

```
628 Объявляет — FSubstratePixelHeader SubstratePixelHeader = InitialiseSubstratePixelHeader();
629 Ветка препроцессора — #if SUBSTRATE_USE_FULLYSIMPLIFIED_MATERIAL == 1
630   Записывает в SubstratePixelHeader.SubstrateTree значение SubstrateTreeFullySimplified
631   Записывает в SubstratePixelHeader.ClosureCount значение SubstrateTreeFullySimplified.BSDFCount
632   Записывает в SubstratePixelHeader.SharedLocalBases значение SharedLocalBasesFullySimplified
633   Ветка препроцессора — #else
634     Записывает в SubstratePixelHeader.SubstrateTree значение SubstrateTree
635     Записывает в SubstratePixelHeader.ClosureCount значение SubstrateTree.BSDFCount
636     Записывает в SubstratePixelHeader.SharedLocalBases значение SharedLocalBases
638 Записывает в SubstratePixelHeader.IrradianceAO значение InitIrradianceAndOcclusion()
639 Возвращает SubstratePixelHeader
```

<a id="sym-924050"></a>

## MakeInitializedMaterialPixelParameters

Shaders/Private/MaterialTemplate.ush, строка 664 · function

```
FMaterialPixelParameters MakeInitializedMaterialPixelParameters()
```

AST · строки 664–671

```
666 Объявляет — FMaterialPixelParameters MPP;
667 Записывает в MPP значение (FMaterialPixelParameters)0
668 Записывает в MPP.TangentToWorld значение float3x3(1,0,0,0,1,0,0,0,1)
669 Записывает в MPP.Particle.Color значение half4(1,1,1,1)
670 Возвращает MPP
```

<a id="sym-924051"></a>

## MakeInitializedMaterialVertexParameters

Shaders/Private/MaterialTemplate.ush, строка 756 · function

```
FMaterialVertexParameters MakeInitializedMaterialVertexParameters()
```

AST · строки 756–764

```
758 Объявляет — FMaterialVertexParameters Result = (FMaterialVertexParameters)0;
759 Записывает в Result.PrimitiveId значение INVALID_PRIMITIVE_ID
760 Записывает в Result.bEvaluateWorldPositionOffset значение true
761 Записывает в Result.Particle.Color значение half4(1,1,1,1)
763 Возвращает Result
```

<a id="sym-924052"></a>

## GetPrimitiveData

Shaders/Private/MaterialTemplate.ush, строка 767 · prototype

```
FPrimitiveSceneData GetPrimitiveData(FMaterialVertexParameters Parameters)
```

[Разбор связанной реализации](symbols-0925.md#sym-924054)

<a id="sym-924053"></a>

## GetPrimitiveData

Shaders/Private/MaterialTemplate.ush, строка 768 · prototype

```
FPrimitiveSceneData GetPrimitiveData(FMaterialPixelParameters Parameters)
```

[Разбор связанной реализации](symbols-0925.md#sym-924055)

<a id="sym-924054"></a>

## GetPrimitiveData

Shaders/Private/MaterialTemplate.ush, строка 770 · function

```
FPrimitiveSceneData GetPrimitiveData(FMaterialVertexParameters Parameters)
```

AST · строки 770–777

```
772 Ветка препроцессора — #if HAS_PRIMITIVE_UNIFORM_BUFFER
773   Возвращает Parameters.SceneData.Primitive
774   Ветка препроцессора — #else
775     Возвращает (FPrimitiveSceneData)0
```

<a id="sym-924055"></a>

## GetPrimitiveData

Shaders/Private/MaterialTemplate.ush, строка 779 · function

```
FPrimitiveSceneData GetPrimitiveData(FMaterialPixelParameters Parameters)
```

AST · строки 779–786

```
781 Ветка препроцессора — #if HAS_PRIMITIVE_UNIFORM_BUFFER
782   Возвращает GetPrimitiveData(Parameters.PrimitiveId)
783   Ветка препроцессора — #else
784     Возвращает (FPrimitiveSceneData)0
```

<a id="sym-924056"></a>

## UnpackUniform_bool

Shaders/Private/MaterialTemplate.ush, строка 789 · function

```
bool UnpackUniform_bool(uint Packed,uint BitOffset)
```

AST · строки 789–792

```
791 Возвращает (bool)((Packed >> BitOffset) & 0x1)
```

<a id="sym-924057"></a>

## UnpackUniform_bool2

Shaders/Private/MaterialTemplate.ush, строка 794 · function

```
bool2 UnpackUniform_bool2(uint Packed,uint BitOffset)
```

AST · строки 794–797

```
796 Возвращает bool2(UnpackUniform_bool(Packed, BitOffset), UnpackUniform_bool(Packed, BitOffset + 1))
```

<a id="sym-924058"></a>

## UnpackUniform_bool3

Shaders/Private/MaterialTemplate.ush, строка 799 · function

```
bool3 UnpackUniform_bool3(uint Packed,uint BitOffset)
```

AST · строки 799–802

```
801 Возвращает bool3(UnpackUniform_bool(Packed, BitOffset), UnpackUniform_bool(Packed, BitOffset + 1), UnpackUniform_bool(Packed, BitOffset + 2))
```

<a id="sym-924059"></a>

## UnpackUniform_bool4

Shaders/Private/MaterialTemplate.ush, строка 804 · function

```
bool4 UnpackUniform_bool4(uint Packed,uint BitOffset)
```

AST · строки 804–807

```
806 Возвращает bool4(UnpackUniform_bool(Packed, BitOffset), UnpackUniform_bool(Packed, BitOffset + 1), UnpackUniform_bool(Packed, BitOffset + 2), UnpackUniform_bool(Packed, BitOffset + 3))
```

<a id="sym-924060"></a>

## GetLocalToWorld3x3

Shaders/Private/MaterialTemplate.ush, строка 812 · function

```
MaterialFloat3x3 GetLocalToWorld3x3(FMaterialVertexParameters Parameters)
```

AST · строки 812–819

```
814 Ветка препроцессора — #if DECAL_PRIMITIVE
815   Возвращает (float3x3)DecalToWorld
816   Ветка препроцессора — #else
817     Возвращает DFToFloat3x3(GetPrimitiveData(Parameters).LocalToWorld)
```

<a id="sym-924061"></a>

## GetPreviousLocalToWorld3x3

Shaders/Private/MaterialTemplate.ush, строка 821 · function

```
MaterialFloat3x3 GetPreviousLocalToWorld3x3(FMaterialVertexParameters Parameters)
```

AST · строки 821–828

```
823 Ветка препроцессора — #if DECAL_PRIMITIVE
824   Возвращает (float3x3)DecalToWorld
825   Ветка препроцессора — #else
826     Возвращает DFToFloat3x3(GetPrimitiveData(Parameters).PreviousLocalToWorld)
```

<a id="sym-924062"></a>

## GetLocalToWorld3x3

Shaders/Private/MaterialTemplate.ush, строка 830 · function

```
MaterialFloat3x3 GetLocalToWorld3x3(FMaterialPixelParameters Parameters)
```

AST · строки 830–837

```
832 Ветка препроцессора — #if DECAL_PRIMITIVE
833   Возвращает (float3x3)DecalToWorld
834   Ветка препроцессора — #else
835     Возвращает DFToFloat3x3(GetPrimitiveData(Parameters).LocalToWorld)
```

<a id="sym-924063"></a>

## GetLocalToWorld3x3

Shaders/Private/MaterialTemplate.ush, строка 839 · function

```
MaterialFloat3x3 GetLocalToWorld3x3()
```

AST · строки 839–842

```
841 Возвращает DFToFloat3x3(GetPrimitiveDataFromUniformBuffer().LocalToWorld)
```

<a id="sym-924064"></a>

## GetWorldToInstanceDF

Shaders/Private/MaterialTemplate.ush, строка 844 · function

```
FDFInverseMatrix GetWorldToInstanceDF(FMaterialVertexParameters Parameters)
```

AST · строки 844–851

```
846 Ветка препроцессора — #if USE_INSTANCING || USE_INSTANCE_CULLING || IS_MESHPARTICLE_FACTORY || IS_NANITE_PASS
847   Возвращает Parameters.InstanceWorldToLocal
848   Ветка препроцессора — #else
849     Возвращает GetPrimitiveData(Parameters).WorldToLocal
```

<a id="sym-924065"></a>

## GetWorldToInstance

Shaders/Private/MaterialTemplate.ush, строка 852 · function

```
FWSInverseMatrix GetWorldToInstance(FMaterialVertexParameters Parameters)
```

AST · строки 852–852

```
852 Возвращает Parameters.LWCData.WorldToInstance
```

<a id="sym-924066"></a>

## GetWorldToInstanceDF

Shaders/Private/MaterialTemplate.ush, строка 854 · function

```
FDFInverseMatrix GetWorldToInstanceDF(FMaterialPixelParameters Parameters)
```

AST · строки 854–861

```
856 Ветка препроцессора — #if HAS_INSTANCE_WORLD_TO_LOCAL_PS
857   Возвращает Parameters.InstanceWorldToLocal
858   Ветка препроцессора — #else
859     Возвращает GetPrimitiveData(Parameters).WorldToLocal
```

<a id="sym-924067"></a>

## GetWorldToInstance

Shaders/Private/MaterialTemplate.ush, строка 862 · function

```
FWSInverseMatrix GetWorldToInstance(FMaterialPixelParameters Parameters)
```

AST · строки 862–862

```
862 Возвращает Parameters.LWCData.WorldToInstance
```

<a id="sym-924068"></a>

## GetInstanceToWorldDF

Shaders/Private/MaterialTemplate.ush, строка 864 · function

```
FDFMatrix GetInstanceToWorldDF(FMaterialVertexParameters Parameters)
```

AST · строки 864–871

```
866 Ветка препроцессора — #if USE_INSTANCING || USE_INSTANCE_CULLING || IS_MESHPARTICLE_FACTORY || IS_NANITE_PASS
867   Возвращает Parameters.InstanceLocalToWorld
868   Ветка препроцессора — #else
869     Возвращает GetPrimitiveData(Parameters).LocalToWorld
```

<a id="sym-924069"></a>

## GetInstanceToWorld

Shaders/Private/MaterialTemplate.ush, строка 872 · function

```
FWSMatrix GetInstanceToWorld(FMaterialVertexParameters Parameters)
```

AST · строки 872–872

```
872 Возвращает Parameters.LWCData.InstanceToWorld
```

<a id="sym-924070"></a>

## GetPrevInstanceToWorldDF

Shaders/Private/MaterialTemplate.ush, строка 874 · function

```
FDFMatrix GetPrevInstanceToWorldDF(FMaterialVertexParameters Parameters)
```

AST · строки 874–881

```
876 Ветка препроцессора — #if USE_INSTANCING || USE_INSTANCE_CULLING || IS_MESHPARTICLE_FACTORY || IS_NANITE_PASS
877   Возвращает Parameters.PrevFrameLocalToWorld
878   Ветка препроцессора — #else
879     Возвращает GetPrimitiveData(Parameters).PreviousLocalToWorld
```

<a id="sym-924071"></a>

## GetPrevInstanceToWorld

Shaders/Private/MaterialTemplate.ush, строка 882 · function

```
FWSMatrix GetPrevInstanceToWorld(FMaterialVertexParameters Parameters)
```

AST · строки 882–882

```
882 Возвращает Parameters.LWCData.PreviousInstanceToWorld
```

<a id="sym-924072"></a>

## GetInstanceToWorldDF

Shaders/Private/MaterialTemplate.ush, строка 885 · function

```
FDFMatrix GetInstanceToWorldDF(FMaterialPixelParameters Parameters)
```

AST · строки 885–892

```
887 Ветка препроцессора — #if HAS_INSTANCE_LOCAL_TO_WORLD_PS
888   Возвращает Parameters.InstanceLocalToWorld
889   Ветка препроцессора — #else
890     Возвращает GetPrimitiveData(Parameters).LocalToWorld
```

<a id="sym-924073"></a>

## GetInstanceToWorld

Shaders/Private/MaterialTemplate.ush, строка 893 · function

```
FWSMatrix GetInstanceToWorld(FMaterialPixelParameters Parameters)
```

AST · строки 893–893

```
893 Возвращает Parameters.LWCData.InstanceToWorld
```

<a id="sym-924074"></a>

## GetPrevInstanceToWorldDF

Shaders/Private/MaterialTemplate.ush, строка 895 · function

```
FDFMatrix GetPrevInstanceToWorldDF(FMaterialPixelParameters Parameters)
```

AST · строки 895–898

```
897 Возвращает GetPrimitiveData(Parameters).PreviousLocalToWorld
```

<a id="sym-924075"></a>

## GetPrevInstanceToWorld

Shaders/Private/MaterialTemplate.ush, строка 899 · function

```
FWSMatrix GetPrevInstanceToWorld(FMaterialPixelParameters Parameters)
```

AST · строки 899–899

```
899 Возвращает Parameters.LWCData.PreviousInstanceToWorld
```

<a id="sym-924076"></a>

## GetPreViewTranslation

Shaders/Private/MaterialTemplate.ush, строка 901 · function

```
FWSVector3 GetPreViewTranslation(FMaterialVertexParameters Parameters)
```

AST · строки 901–904

```
903 Возвращает Parameters.LWCData.PreViewTranslation
```

<a id="sym-924077"></a>

## GetPreViewTranslation

Shaders/Private/MaterialTemplate.ush, строка 906 · function

```
FWSVector3 GetPreViewTranslation(FMaterialPixelParameters Parameters)
```

AST · строки 906–909

```
908 Возвращает Parameters.LWCData.PreViewTranslation
```

<a id="sym-924078"></a>

## GetPrevPreViewTranslation

Shaders/Private/MaterialTemplate.ush, строка 911 · function

```
FWSVector3 GetPrevPreViewTranslation(FMaterialVertexParameters Parameters)
```

AST · строки 911–914

```
913 Возвращает Parameters.LWCData.PrevPreViewTranslation
```

<a id="sym-924079"></a>

## GetPrevPreViewTranslation

Shaders/Private/MaterialTemplate.ush, строка 916 · function

```
FWSVector3 GetPrevPreViewTranslation(FMaterialPixelParameters Parameters)
```

AST · строки 916–919

```
918 Возвращает Parameters.LWCData.PrevPreViewTranslation
```

<a id="sym-924080"></a>

## GetWorldViewOrigin

Shaders/Private/MaterialTemplate.ush, строка 921 · function

```
FWSVector3 GetWorldViewOrigin(FMaterialVertexParameters Parameters)
```

AST · строки 921–924

```
923 Возвращает Parameters.LWCData.WorldViewOrigin
```

<a id="sym-924081"></a>

## GetWorldViewOrigin

Shaders/Private/MaterialTemplate.ush, строка 926 · function

```
FWSVector3 GetWorldViewOrigin(FMaterialPixelParameters Parameters)
```

AST · строки 926–929

```
928 Возвращает Parameters.LWCData.WorldViewOrigin
```

<a id="sym-924082"></a>

## GetPrevWorldViewOrigin

Shaders/Private/MaterialTemplate.ush, строка 931 · function

```
FWSVector3 GetPrevWorldViewOrigin(FMaterialVertexParameters Parameters)
```

AST · строки 931–934

```
933 Возвращает Parameters.LWCData.PrevWorldViewOrigin
```

<a id="sym-924083"></a>

## GetPrevWorldViewOrigin

Shaders/Private/MaterialTemplate.ush, строка 936 · function

```
FWSVector3 GetPrevWorldViewOrigin(FMaterialPixelParameters Parameters)
```

AST · строки 936–939

```
938 Возвращает Parameters.LWCData.PrevWorldViewOrigin
```

<a id="sym-924084"></a>

## GetWorldCameraOrigin

Shaders/Private/MaterialTemplate.ush, строка 941 · function

```
FWSVector3 GetWorldCameraOrigin(FMaterialVertexParameters Parameters)
```

AST · строки 941–944

```
943 Возвращает Parameters.LWCData.WorldCameraOrigin
```

<a id="sym-924085"></a>

## GetWorldCameraOrigin

Shaders/Private/MaterialTemplate.ush, строка 946 · function

```
FWSVector3 GetWorldCameraOrigin(FMaterialPixelParameters Parameters)
```

AST · строки 946–949

```
948 Возвращает Parameters.LWCData.WorldCameraOrigin
```

<a id="sym-924086"></a>

## GetPrevWorldCameraOrigin

Shaders/Private/MaterialTemplate.ush, строка 951 · function

```
FWSVector3 GetPrevWorldCameraOrigin(FMaterialVertexParameters Parameters)
```

AST · строки 951–954

```
953 Возвращает Parameters.LWCData.PrevWorldCameraOrigin
```

<a id="sym-924087"></a>

## GetPrevWorldCameraOrigin

Shaders/Private/MaterialTemplate.ush, строка 956 · function

```
FWSVector3 GetPrevWorldCameraOrigin(FMaterialPixelParameters Parameters)
```

AST · строки 956–959

```
958 Возвращает Parameters.LWCData.PrevWorldCameraOrigin
```

<a id="sym-924088"></a>

## GetTranslatedWorldPosition

Shaders/Private/MaterialTemplate.ush, строка 964 · function

```
float3 GetTranslatedWorldPosition(FMaterialVertexParameters Parameters)
```

AST · строки 964–967

```
966 Возвращает Parameters.WorldPosition
```

<a id="sym-924089"></a>

## GetPrevTranslatedWorldPosition

Shaders/Private/MaterialTemplate.ush, строка 969 · function

```
float3 GetPrevTranslatedWorldPosition(FMaterialVertexParameters Parameters)
```

Возвращает результат GetTranslatedWorldPosition с аргументами Parameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 969–977

```
976 Возвращает GetTranslatedWorldPosition(Parameters)
```

<a id="sym-924090"></a>

## GetWorldPosition

Shaders/Private/MaterialTemplate.ush, строка 979 · function

```
FWSVector3 GetWorldPosition(FMaterialVertexParameters Parameters)
```

AST · строки 979–982

```
981 Возвращает Parameters.LWCData.AbsoluteWorldPosition
```

<a id="sym-924091"></a>

## GetPrevWorldPosition

Shaders/Private/MaterialTemplate.ush, строка 984 · function

```
FWSVector3 GetPrevWorldPosition(FMaterialVertexParameters Parameters)
```

AST · строки 984–987

```
986 Возвращает WSSubtract(GetPrevTranslatedWorldPosition(Parameters), GetPrevPreViewTranslation(Parameters))
```

<a id="sym-924092"></a>

## GetWorldPosition

Shaders/Private/MaterialTemplate.ush, строка 989 · function

```
FWSVector3 GetWorldPosition(FMaterialPixelParameters Parameters)
```

AST · строки 989–992

```
991 Возвращает Parameters.LWCData.AbsoluteWorldPosition
```

<a id="sym-924093"></a>

## GetWorldPosition_NoMaterialOffsets

Shaders/Private/MaterialTemplate.ush, строка 994 · function

```
FWSVector3 GetWorldPosition_NoMaterialOffsets(FMaterialPixelParameters Parameters)
```

AST · строки 994–997

```
996 Возвращает Parameters.LWCData.WorldPosition_NoOffsets
```

<a id="sym-924094"></a>

## GetTranslatedWorldPosition

Shaders/Private/MaterialTemplate.ush, строка 999 · function

```
float3 GetTranslatedWorldPosition(FMaterialPixelParameters Parameters)
```

AST · строки 999–1002

```
1001 Возвращает Parameters.WorldPosition_CamRelative
```

<a id="sym-924095"></a>

## GetTranslatedWorldPosition_NoMaterialOffsets

Shaders/Private/MaterialTemplate.ush, строка 1004 · function

```
float3 GetTranslatedWorldPosition_NoMaterialOffsets(FMaterialPixelParameters Parameters)
```

AST · строки 1004–1007

```
1006 Возвращает Parameters.WorldPosition_NoOffsets_CamRelative
```

<a id="sym-924096"></a>

## GetParticleWorldPosition

Shaders/Private/MaterialTemplate.ush, строка 1009 · function

```
FWSVector3 GetParticleWorldPosition(FMaterialVertexParameters Parameters)
```

AST · строки 1009–1012

```
1011 Возвращает Parameters.LWCData.ParticleWorldPosition
```

<a id="sym-924097"></a>

## GetParticleWorldPosition

Shaders/Private/MaterialTemplate.ush, строка 1014 · function

```
FWSVector3 GetParticleWorldPosition(FMaterialPixelParameters Parameters)
```

AST · строки 1014–1017

```
1016 Возвращает Parameters.LWCData.ParticleWorldPosition
```

<a id="sym-924098"></a>

## GetPrevParticleWorldPosition

Shaders/Private/MaterialTemplate.ush, строка 1019 · function

```
FWSVector3 GetPrevParticleWorldPosition(FMaterialVertexParameters Parameters)
```

AST · строки 1019–1022

```
1021 Возвращает Parameters.LWCData.PrevParticleWorldPosition
```

<a id="sym-924099"></a>

## GetPrevParticleWorldPosition

Shaders/Private/MaterialTemplate.ush, строка 1024 · function

```
FWSVector3 GetPrevParticleWorldPosition(FMaterialPixelParameters Parameters)
```

AST · строки 1024–1027

```
1026 Возвращает Parameters.LWCData.PrevParticleWorldPosition
```

<a id="sym-924100"></a>

## GetPeriodicWorldOrigin

Shaders/Private/MaterialTemplate.ush, строка 1031 · function

```
float3 GetPeriodicWorldOrigin(float3 Scale)
```

AST · строки 1031–1039

```
1034 Объявляет — float3 InvScale = rcp(Scale);
1035 Объявляет — FDFVector3 ScaledPos = DFTwoProduct(ResolvedView.PreViewTranslation.High, InvScale);
1036 Обновляет ScaledPos.Low операцией += с ResolvedView.PreViewTranslation.Low * InvScale
1038 Возвращает DFFracDemote(ScaledPos) * Scale
```

<a id="sym-924101"></a>

## GetPeriodicWorldOrigin_Pow2

Shaders/Private/MaterialTemplate.ush, строка 1041 · function

```
float3 GetPeriodicWorldOrigin_Pow2(float3 Scale)
```

Возвращает результат DFFmodByPow2Demote с аргументами ResolvedView.PreViewTranslation, Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1041–1044

```
1043 Возвращает DFFmodByPow2Demote(ResolvedView.PreViewTranslation, Scale)
```

<a id="sym-924102"></a>

## GetPositionPrimitiveSpace

Shaders/Private/MaterialTemplate.ush, строка 1048 · function

```
float3 GetPositionPrimitiveSpace(FMaterialPixelParameters Parameters)
```

AST · строки 1048–1052

```
1051 Возвращает DFFastMultiplyDemote(Parameters.AbsoluteWorldPosition, GetPrimitiveData(Parameters).WorldToLocal)
```

<a id="sym-924103"></a>

## GetPositionPrimitiveSpace

Shaders/Private/MaterialTemplate.ush, строка 1054 · function

```
float3 GetPositionPrimitiveSpace(FMaterialVertexParameters Parameters)
```

AST · строки 1054–1057

```
1056 Возвращает Parameters.PositionPrimitiveSpace
```

<a id="sym-924104"></a>

## GetPrevPositionPrimitiveSpace

Shaders/Private/MaterialTemplate.ush, строка 1059 · function

```
float3 GetPrevPositionPrimitiveSpace(FMaterialVertexParameters Parameters)
```

AST · строки 1059–1066

```
1065 Возвращает Parameters.PositionPrimitiveSpace
```

<a id="sym-924105"></a>

## GetPositionPrimitiveSpace_NoMaterialOffsets

Shaders/Private/MaterialTemplate.ush, строка 1068 · function

```
float3 GetPositionPrimitiveSpace_NoMaterialOffsets(FMaterialPixelParameters Parameters)
```

AST · строки 1068–1071

```
1070 Возвращает DFFastMultiplyDemote(Parameters.WorldPosition_NoOffsets, GetPrimitiveData(Parameters).WorldToLocal)
```

<a id="sym-924106"></a>

## GetPositionInstanceSpace

Shaders/Private/MaterialTemplate.ush, строка 1073 · function

```
float3 GetPositionInstanceSpace(FMaterialPixelParameters Parameters)
```

AST · строки 1073–1077

```
1076 Возвращает DFFastMultiplyDemote(Parameters.AbsoluteWorldPosition, GetWorldToInstanceDF(Parameters))
```

<a id="sym-924107"></a>

## GetPositionInstanceSpace

Shaders/Private/MaterialTemplate.ush, строка 1079 · function

```
float3 GetPositionInstanceSpace(FMaterialVertexParameters Parameters)
```

AST · строки 1079–1082

```
1081 Возвращает Parameters.PositionInstanceSpace
```

<a id="sym-924108"></a>

## GetPrevPositionInstanceSpace

Shaders/Private/MaterialTemplate.ush, строка 1084 · function

```
float3 GetPrevPositionInstanceSpace(FMaterialVertexParameters Parameters)
```

AST · строки 1084–1091

```
1090 Возвращает Parameters.PositionInstanceSpace
```

<a id="sym-924109"></a>

## GetPositionInstanceSpace_NoMaterialOffsets

Shaders/Private/MaterialTemplate.ush, строка 1093 · function

```
float3 GetPositionInstanceSpace_NoMaterialOffsets(FMaterialPixelParameters Parameters)
```

AST · строки 1093–1096

```
1095 Возвращает DFFastMultiplyDemote(Parameters.WorldPosition_NoOffsets, GetWorldToInstanceDF(Parameters))
```

<a id="sym-924110"></a>

## GetScreenPosition

Shaders/Private/MaterialTemplate.ush, строка 1100 · function

```
float4 GetScreenPosition(FMaterialVertexParameters Parameters)
```

AST · строки 1100–1103

```
1102 Возвращает mul(float4(Parameters.WorldPosition, 1.0f), ResolvedView.TranslatedWorldToClip)
```

<a id="sym-924111"></a>

## GetScreenPosition

Shaders/Private/MaterialTemplate.ush, строка 1105 · function

```
float4 GetScreenPosition(FMaterialPixelParameters Parameters)
```

AST · строки 1105–1108

```
1107 Возвращает Parameters.ScreenPosition
```

<a id="sym-924112"></a>

## GetViewId

Shaders/Private/MaterialTemplate.ush, строка 1110 · function

```
uint GetViewId(FMaterialPixelParameters Parameters)
```

AST · строки 1110–1117

```
1112 Ветка препроцессора — #if MOBILE_MULTI_VIEW
1113   Возвращает Parameters.ViewId
1114   Ветка препроцессора — #else
1115     Возвращает 0
```

<a id="sym-924113"></a>

## GetPixelDepth

Shaders/Private/MaterialTemplate.ush, строка 1120 · function

```
float GetPixelDepth(FMaterialVertexParameters Parameters)
```

AST · строки 1120–1123

```
1122 Возвращает GetScreenPositionDepth(GetScreenPosition(Parameters))
```

<a id="sym-924114"></a>

## GetPixelDepth

Shaders/Private/MaterialTemplate.ush, строка 1125 · function

```
float GetPixelDepth(FMaterialPixelParameters Parameters)
```

AST · строки 1125–1128

```
1127 Возвращает GetScreenPositionDepth(GetScreenPosition(Parameters))
```

<a id="sym-924115"></a>

## GetSceneTextureUV

Shaders/Private/MaterialTemplate.ush, строка 1130 · function

```
float2 GetSceneTextureUV(FMaterialVertexParameters Parameters)
```

AST · строки 1130–1133

```
1132 Возвращает ScreenAlignedPosition(GetScreenPosition(Parameters))
```

<a id="sym-924116"></a>

## GetSceneTextureUV

Shaders/Private/MaterialTemplate.ush, строка 1135 · function

```
float2 GetSceneTextureUV(FMaterialPixelParameters Parameters)
```

Возвращает результат SvPositionToBufferUV с аргументами Parameters.SvPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1135–1138

```
1137 Возвращает SvPositionToBufferUV(Parameters.SvPosition)
```

<a id="sym-924117"></a>

## GetViewportUV

Shaders/Private/MaterialTemplate.ush, строка 1140 · function

```
float2 GetViewportUV(FMaterialVertexParameters Parameters)
```

AST · строки 1140–1147

```
1142 Ветка препроцессора — #if POST_PROCESS_MATERIAL
1143   Возвращает Parameters.WorldPosition.xy
1144   Ветка препроцессора — #else
1145     Возвращает BufferUVToViewportUV(GetSceneTextureUV(Parameters))
```

<a id="sym-924118"></a>

## GetPixelPosition

Shaders/Private/MaterialTemplate.ush, строка 1149 · function

```
float2 GetPixelPosition(FMaterialVertexParameters Parameters)
```

AST · строки 1149–1152

```
1151 Возвращает GetViewportUV(Parameters) * View.ViewSizeAndInvSize.xy
```

<a id="sym-924119"></a>

## GetPixelPosition

Shaders/Private/MaterialTemplate.ush, строка 1156 · function

```
float2 GetPixelPosition(FMaterialPixelParameters Parameters)
```

AST · строки 1156–1159

```
1158 Возвращает Parameters.SvPosition.xy - float2(PostProcessOutput_ViewportMin)
```

<a id="sym-924120"></a>

## GetViewportUV

Shaders/Private/MaterialTemplate.ush, строка 1161 · function

```
float2 GetViewportUV(FMaterialPixelParameters Parameters)
```

AST · строки 1161–1164

```
1163 Возвращает GetPixelPosition(Parameters) * PostProcessOutput_ViewportSizeInverse
```

<a id="sym-924121"></a>

## GetPixelPosition

Shaders/Private/MaterialTemplate.ush, строка 1168 · function

```
float2 GetPixelPosition(FMaterialPixelParameters Parameters)
```

AST · строки 1168–1171

```
1170 Возвращает Parameters.SvPosition.xy - ResolvedView.ViewRectMin.xy
```

<a id="sym-924122"></a>

## GetViewportUV

Shaders/Private/MaterialTemplate.ush, строка 1173 · function

```
float2 GetViewportUV(FMaterialPixelParameters Parameters)
```

Возвращает результат SvPositionToViewportUV с аргументами Parameters.SvPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1173–1176

```
1175 Возвращает SvPositionToViewportUV(Parameters.SvPosition)
```

<a id="sym-924123"></a>

## GetWaterWaveParamIndex

Shaders/Private/MaterialTemplate.ush, строка 1180 · function

```
float GetWaterWaveParamIndex(FMaterialPixelParameters Parameters)
```

AST · строки 1180–1187

```
1182 Ветка препроцессора — #if WATER_MESH_FACTORY
1183   Возвращает (float)Parameters.WaterWaveParamIndex
1184   Ветка препроцессора — #else
1185     Возвращает 0.0f
```

<a id="sym-924124"></a>

## GetWaterWaveParamIndex

Shaders/Private/MaterialTemplate.ush, строка 1189 · function

```
float GetWaterWaveParamIndex(FMaterialVertexParameters Parameters)
```

AST · строки 1189–1196

```
1191 Ветка препроцессора — #if WATER_MESH_FACTORY
1192   Возвращает (float)Parameters.WaterWaveParamIndex
1193   Ветка препроцессора — #else
1194     Возвращает 0.0f
```

<a id="sym-924125"></a>

## PostVolumeUserFlagTest

Shaders/Private/MaterialTemplate.ush, строка 1198 · function

```
float PostVolumeUserFlagTest(float CompareValue)
```

AST · строки 1198–1201

```
1200 Возвращает (((int)1 << (int)CompareValue) & View.PostVolumeUserFlags) ? 1.0 : 0.0
```

<a id="sym-924126"></a>

## IsPostProcessInputSceneTexture

Shaders/Private/MaterialTemplate.ush, строка 1204 · function

```
bool IsPostProcessInputSceneTexture(const uint SceneTextureId)
```

AST · строки 1204–1207

```
1206 Возвращает (SceneTextureId >= PPI_PostProcessInput0 && SceneTextureId <= PPI_PostProcessInput6)
```

<a id="sym-924127"></a>

## GetSceneTextureViewSize

Shaders/Private/MaterialTemplate.ush, строка 1210 · function

```
float4 GetSceneTextureViewSize(const uint SceneTextureId)
```

AST · строки 1210–1233

```
1212 Ветка препроцессора — #if POST_PROCESS_MATERIAL
1213   Если (IsPostProcessInputSceneTexture(SceneTextureId))
1215     Выбор ветви — switch (SceneTextureId)
1217       Ветка PPI_PostProcessInput0
1218         Возвращает float4(PostProcessInput_0_ViewportSize, PostProcessInput_0_ViewportSizeInverse)
1219       Ветка PPI_PostProcessInput1
1220         Возвращает float4(PostProcessInput_1_ViewportSize, PostProcessInput_1_ViewportSizeInverse)
1221       Ветка PPI_PostProcessInput2
1222         Возвращает float4(PostProcessInput_2_ViewportSize, PostProcessInput_2_ViewportSizeInverse)
1223       Ветка PPI_PostProcessInput3
1224         Возвращает float4(PostProcessInput_3_ViewportSize, PostProcessInput_3_ViewportSizeInverse)
1225       Ветка PPI_PostProcessInput4
1226         Возвращает float4(PostProcessInput_4_ViewportSize, PostProcessInput_4_ViewportSizeInverse)
1227       Ветка default
1228         Возвращает float4(0, 0, 0, 0)
1232 Возвращает ResolvedView.ViewSizeAndInvSize
```

<a id="sym-924128"></a>

## GetSceneTextureBufferSize

Shaders/Private/MaterialTemplate.ush, строка 1236 · function

```
float4 GetSceneTextureBufferSize(const uint SceneTextureId)
```

AST · строки 1236–1259

```
1238 Ветка препроцессора — #if POST_PROCESS_MATERIAL
1239   Если (IsPostProcessInputSceneTexture(SceneTextureId))
1241     Выбор ветви — switch (SceneTextureId)
1243       Ветка PPI_PostProcessInput0
1244         Возвращает float4(PostProcessInput_0_Extent, PostProcessInput_0_ExtentInverse)
1245       Ветка PPI_PostProcessInput1
1246         Возвращает float4(PostProcessInput_1_Extent, PostProcessInput_1_ExtentInverse)
1247       Ветка PPI_PostProcessInput2
1248         Возвращает float4(PostProcessInput_2_Extent, PostProcessInput_2_ExtentInverse)
1249       Ветка PPI_PostProcessInput3
1250         Возвращает float4(PostProcessInput_3_Extent, PostProcessInput_3_ExtentInverse)
1251       Ветка PPI_PostProcessInput4
1252         Возвращает float4(PostProcessInput_4_Extent, PostProcessInput_4_ExtentInverse)
1253       Ветка default
1254         Возвращает float4(0, 0, 0, 0)
1258 Возвращает ResolvedView.BufferSizeAndInvSize
```

<a id="sym-924129"></a>

## GetSceneTextureUVMinMax

Shaders/Private/MaterialTemplate.ush, строка 1262 · function

```
float4 GetSceneTextureUVMinMax(const uint SceneTextureId)
```

AST · строки 1262–1286

```
1264 Ветка препроцессора — #if POST_PROCESS_MATERIAL
1265   Если (IsPostProcessInputSceneTexture(SceneTextureId))
1267     Выбор ветви — switch (SceneTextureId)
1269       Ветка PPI_PostProcessInput0
1270         Возвращает float4(PostProcessInput_0_UVViewportBilinearMin, PostProcessInput_0_UVViewportBilinearMax)
1271       Ветка PPI_PostProcessInput1
1272         Возвращает float4(PostProcessInput_1_UVViewportBilinearMin, PostProcessInput_1_UVViewportBilinearMax)
1273       Ветка PPI_PostProcessInput2
1274         Возвращает float4(PostProcessInput_2_UVViewportBilinearMin, PostProcessInput_2_UVViewportBilinearMax)
1275       Ветка PPI_PostProcessInput3
1276         Возвращает float4(PostProcessInput_3_UVViewportBilinearMin, PostProcessInput_3_UVViewportBilinearMax)
1277       Ветка PPI_PostProcessInput4
1278         Возвращает float4(PostProcessInput_4_UVViewportBilinearMin, PostProcessInput_4_UVViewportBilinearMax)
1279       Ветка default
1280         Возвращает float4(0, 0, 1, 1)
1285 Возвращает View.BufferBilinearUVMinMax
```

<a id="sym-924130"></a>

## ViewportUVToSceneTextureUV

Shaders/Private/MaterialTemplate.ush, строка 1289 · function

```
MaterialFloat2 ViewportUVToSceneTextureUV(MaterialFloat2 ViewportUV,const uint SceneTextureId)
```

AST · строки 1289–1313

```
1291 Ветка препроцессора — #if POST_PROCESS_MATERIAL
1292   Если (IsPostProcessInputSceneTexture(SceneTextureId))
1294     Выбор ветви — switch (SceneTextureId)
1296       Ветка PPI_PostProcessInput0
1297         Возвращает ViewportUV * PostProcessInput_0_UVViewportSize + PostProcessInput_0_UVViewportMin
1298       Ветка PPI_PostProcessInput1
1299         Возвращает ViewportUV * PostProcessInput_1_UVViewportSize + PostProcessInput_1_UVViewportMin
1300       Ветка PPI_PostProcessInput2
1301         Возвращает ViewportUV * PostProcessInput_2_UVViewportSize + PostProcessInput_2_UVViewportMin
1302       Ветка PPI_PostProcessInput3
1303         Возвращает ViewportUV * PostProcessInput_3_UVViewportSize + PostProcessInput_3_UVViewportMin
1304       Ветка PPI_PostProcessInput4
1305         Возвращает ViewportUV * PostProcessInput_4_UVViewportSize + PostProcessInput_4_UVViewportMin
1306       Ветка default
1307         Возвращает ViewportUV
1312 Возвращает ViewportUVToBufferUV(ViewportUV)
```

<a id="sym-924131"></a>

## ClampSceneTextureUV

Shaders/Private/MaterialTemplate.ush, строка 1316 · function

```
MaterialFloat2 ClampSceneTextureUV(MaterialFloat2 BufferUV,const uint SceneTextureId)
```

AST · строки 1316–1321

```
1318 Объявляет — float4 MinMax = GetSceneTextureUVMinMax(SceneTextureId);
1320 Возвращает clamp(BufferUV, MinMax.xy, MinMax.zw)
```

<a id="sym-924132"></a>

## GetDefaultSceneTextureUV

Shaders/Private/MaterialTemplate.ush, строка 1324 · function

```
MaterialFloat2 GetDefaultSceneTextureUV(FMaterialVertexParameters Parameters,const uint SceneTextureId)
```

Возвращает результат GetSceneTextureUV с аргументами Parameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1324–1327

```
1326 Возвращает GetSceneTextureUV(Parameters)
```

<a id="sym-924133"></a>

## GetDefaultSceneTextureUV

Shaders/Private/MaterialTemplate.ush, строка 1330 · function

```
MaterialFloat2 GetDefaultSceneTextureUV(FMaterialPixelParameters Parameters,const uint SceneTextureId)
```

AST · строки 1330–1337

```
1332 Ветка препроцессора — #if POST_PROCESS_MATERIAL
1333   Возвращает ViewportUVToSceneTextureUV(GetViewportUV(Parameters), SceneTextureId)
1334   Ветка препроцессора — #else
1335     Возвращает GetSceneTextureUV(Parameters)
```

<a id="sym-924134"></a>

## ComputeDecalUVFromSvPosition

Shaders/Private/MaterialTemplate.ush, строка 1351 · function

```
float2 ComputeDecalUVFromSvPosition(float4 SvPosition)
```

AST · строки 1351–1362

```
1353 Объявляет — half DeviceZ = LookupDeviceZ(SvPositionToBufferUV(SvPosition));
1355 Записывает в SvPosition.z значение DeviceZ
1357 Объявляет — float4 DecalVector = mul(float4(SvPosition.xyz,1), SvPositionToDecal);
1358 Обновляет DecalVector.xyz операцией /= с DecalVector.w
1359 Записывает в DecalVector значение DecalVector * 0.5f + 0.5f
1360 Записывает в DecalVector.xyz значение DecalVector.zyx
1361 Возвращает DecalVector.xy
```

<a id="sym-924135"></a>

## ComputeDecalDDX

Shaders/Private/MaterialTemplate.ush, строка 1364 · function

```
float2 ComputeDecalDDX(FMaterialPixelParameters Parameters)
```

AST · строки 1364–1379

```
1370 Объявляет — float4 ScreenDeltaX = float4(1, 0, 0, 0);
1371 Объявляет — float2 UvDiffX0 = Parameters.TexCoords[0] - ComputeDecalUVFromSvPosition(Parameters.SvPosition - ScreenDeltaX);
1372 Объявляет — float2 UvDiffX1 = ComputeDecalUVFromSvPosition(Parameters.SvPosition + ScreenDeltaX) - Parameters.TexCoords[0];
1378 Возвращает dot(UvDiffX0, UvDiffX0) < dot(UvDiffX1, UvDiffX1) ? UvDiffX0 : UvDiffX1
```

<a id="sym-924136"></a>

## ComputeDecalDDY

Shaders/Private/MaterialTemplate.ush, строка 1381 · function

```
float2 ComputeDecalDDY(FMaterialPixelParameters Parameters)
```

AST · строки 1381–1389

```
1384 Объявляет — float4 ScreenDeltaY = float4(0, 1, 0, 0);
1385 Объявляет — float2 UvDiffY0 = Parameters.TexCoords[0] - ComputeDecalUVFromSvPosition(Parameters.SvPosition - ScreenDeltaY);
1386 Объявляет — float2 UvDiffY1 = ComputeDecalUVFromSvPosition(Parameters.SvPosition + ScreenDeltaY) - Parameters.TexCoords[0];
1388 Возвращает dot(UvDiffY0, UvDiffY0) < dot(UvDiffY1, UvDiffY1) ? UvDiffY0 : UvDiffY1
```

<a id="sym-924137"></a>

## ComputeDecalMipmapLevel

Shaders/Private/MaterialTemplate.ush, строка 1391 · function

```
float ComputeDecalMipmapLevel(FMaterialPixelParameters Parameters,float2 TextureSize)
```

AST · строки 1391–1399

```
1393 Объявляет — float2 UvPixelDiffX = ComputeDecalDDX(Parameters) * TextureSize;
1394 Объявляет — float2 UvPixelDiffY = ComputeDecalDDY(Parameters) * TextureSize;
1397 Объявляет — float MaxDiff = max(dot(UvPixelDiffX, UvPixelDiffX), dot(UvPixelDiffY, UvPixelDiffY));
1398 Возвращает 0.5 * log2(MaxDiff)
```

<a id="sym-924138"></a>

## ComputeDecalDDX

Shaders/Private/MaterialTemplate.ush, строка 1401 · function

```
float2 ComputeDecalDDX(FMaterialPixelParameters Parameters)
```

AST · строки 1401–1404

```
1403 Возвращает 0.0f
```

<a id="sym-924139"></a>

## ComputeDecalDDY

Shaders/Private/MaterialTemplate.ush, строка 1406 · function

```
float2 ComputeDecalDDY(FMaterialPixelParameters Parameters)
```

AST · строки 1406–1409

```
1408 Возвращает 0.0f
```

<a id="sym-924140"></a>

## ComputeDecalMipmapLevel

Shaders/Private/MaterialTemplate.ush, строка 1411 · function

```
float ComputeDecalMipmapLevel(FMaterialPixelParameters Parameters,float2 TextureSize)
```

AST · строки 1411–1414

```
1413 Возвращает 0.0f
```

<a id="sym-924141"></a>

## GetActorWorldPosition

Shaders/Private/MaterialTemplate.ush, строка 1418 · function

```
FWSVector3 GetActorWorldPosition(FMaterialVertexParameters Parameters)
```

AST · строки 1418–1418

```
1418 Возвращает Parameters.LWCData.ActorWorldPosition
```

<a id="sym-924142"></a>

## GetActorWorldPosition

Shaders/Private/MaterialTemplate.ush, строка 1420 · function

```
FWSVector3 GetActorWorldPosition(FMaterialPixelParameters Parameters)
```

AST · строки 1420–1420

```
1420 Возвращает Parameters.LWCData.ActorWorldPosition
```

<a id="sym-924143"></a>

## GetPreviousActorWorldPosition

Shaders/Private/MaterialTemplate.ush, строка 1422 · function

```
FWSVector3 GetPreviousActorWorldPosition(FMaterialVertexParameters Parameters)
```

AST · строки 1422–1426

```
1424 Объявляет — float3 InstanceSpacePos = WSMultiplyDemote(GetActorWorldPosition(Parameters), GetWorldToInstance(Parameters));
1425 Возвращает WSMultiply(InstanceSpacePos, GetPrevInstanceToWorld(Parameters))
```

<a id="sym-924144"></a>

## GetPreviousActorWorldPosition

Shaders/Private/MaterialTemplate.ush, строка 1428 · function

```
FWSVector3 GetPreviousActorWorldPosition(FMaterialPixelParameters Parameters)
```

AST · строки 1428–1432

```
1430 Объявляет — float3 InstanceSpacePos = WSMultiplyDemote(GetActorWorldPosition(Parameters), GetWorldToInstance(Parameters));
1431 Возвращает WSMultiply(InstanceSpacePos, GetPrevInstanceToWorld(Parameters))
```

<a id="sym-924145"></a>

## GetActorTranslatedWorldPosition

Shaders/Private/MaterialTemplate.ush, строка 1434 · function

```
float3 GetActorTranslatedWorldPosition(FMaterialVertexParameters Parameters)
```

AST · строки 1434–1441

```
1436 Ветка препроцессора — #if PRIMITIVE_HAS_TILEOFFSET_DATA && VIEW_HAS_TILEOFFSET_DATA
1437   Возвращает LWCToFloat(LWCAdd(GetPrimitiveData(Parameters).ActorWorldPositionTO, ResolvedView.TileOffset.PreViewTranslation))
1438   Ветка препроцессора — #else
1439     Возвращает DFFastToTranslatedWorld(GetPrimitiveData(Parameters).ActorWorldPosition, ResolvedView.PreViewTranslation)
```

<a id="sym-924146"></a>

## GetActorTranslatedWorldPosition

Shaders/Private/MaterialTemplate.ush, строка 1443 · function

```
float3 GetActorTranslatedWorldPosition(FMaterialPixelParameters Parameters)
```

AST · строки 1443–1450

```
1445 Ветка препроцессора — #if PRIMITIVE_HAS_TILEOFFSET_DATA && VIEW_HAS_TILEOFFSET_DATA
1446   Возвращает LWCToFloat(LWCAdd(GetPrimitiveData(Parameters).ActorWorldPositionTO, ResolvedView.TileOffset.PreViewTranslation))
1447   Ветка препроцессора — #else
1448     Возвращает DFFastToTranslatedWorld(GetPrimitiveData(Parameters).ActorWorldPosition, ResolvedView.PreViewTranslation)
```

<a id="sym-924147"></a>

## GetPreviousActorTranslatedWorldPosition

Shaders/Private/MaterialTemplate.ush, строка 1452 · function

```
float3 GetPreviousActorTranslatedWorldPosition(FMaterialVertexParameters Parameters)
```

AST · строки 1452–1456

```
1454 Объявляет — float3 InstanceToActor = WSMultiplyDemote(GetActorWorldPosition(Parameters), GetWorldToInstance(Parameters));
1455 Возвращает WSSubtractDemote(WSMultiply(InstanceToActor, Parameters.LWCData.PreviousLocalToWorld), WSNegate(GetPreViewTranslation(Parameters)))
```

<a id="sym-924148"></a>

## GetPreviousActorTranslatedWorldPosition

Shaders/Private/MaterialTemplate.ush, строка 1458 · function

```
float3 GetPreviousActorTranslatedWorldPosition(FMaterialPixelParameters Parameters)
```

AST · строки 1458–1462

```
1460 Объявляет — float3 InstanceToActor = WSMultiplyDemote(GetActorWorldPosition(Parameters), GetWorldToInstance(Parameters));
1461 Возвращает WSSubtractDemote(WSMultiply(InstanceToActor, Parameters.LWCData.PreviousLocalToWorld), WSNegate(GetPreViewTranslation(Parameters)))
```

<a id="sym-924149"></a>

## GetObjectOrientation

Shaders/Private/MaterialTemplate.ush, строка 1464 · function

```
float3 GetObjectOrientation(FMaterialVertexParameters Parameters)
```

AST · строки 1464–1471

```
1466 Ветка препроцессора — #if DECAL_PRIMITIVE
1467   Возвращает DecalOrientation.xyz
1468   Ветка препроцессора — #else
1469     Возвращает GetPrimitiveData(Parameters).ObjectOrientation
```

<a id="sym-924150"></a>

## GetObjectOrientation

Shaders/Private/MaterialTemplate.ush, строка 1473 · function

```
float3 GetObjectOrientation(FMaterialPixelParameters Parameters)
```

AST · строки 1473–1480

```
1475 Ветка препроцессора — #if DECAL_PRIMITIVE
1476   Возвращает DecalOrientation.xyz
1477   Ветка препроцессора — #else
1478     Возвращает GetPrimitiveData(Parameters).ObjectOrientation
```

<a id="sym-924151"></a>

## DecalColor

Shaders/Private/MaterialTemplate.ush, строка 1482 · function

```
float4 DecalColor()
```

AST · строки 1482–1489

```
1484 Ветка препроцессора — #if DECAL_PRIMITIVE
1485   Возвращает DecalColorParam
1486   Ветка препроцессора — #else
1487     Возвращает float4(1.0f, 1.0f, 1.0f, 1.0f)
```

<a id="sym-924152"></a>

## DecalLifetimeOpacity

Shaders/Private/MaterialTemplate.ush, строка 1491 · function

```
float DecalLifetimeOpacity()
```

AST · строки 1491–1498

```
1493 Ветка препроцессора — #if DECAL_PRIMITIVE
1494   Возвращает DecalParams.y
1495   Ветка препроцессора — #else
1496     Возвращает 0.0f
```

<a id="sym-924153"></a>

## GetPerInstanceCustomData

Shaders/Private/MaterialTemplate.ush, строка 1501 · function

```
float GetPerInstanceCustomData(FMaterialPixelParameters Parameters,int Index,float DefaultValue)
```

AST с фрагментами · строки 1501–1528

```
1503 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA && USES_PER_INSTANCE_CUSTOM_DATA
1504   Объявляет — const uint FloatIndex = uint(Index);
1505   Ветка препроцессора — #if SHADER_USES_PRIMITIVE_UBO
1507     Возвращает LoadInstanceCustomDataElementUBO(Parameters.PrimitiveId, FloatIndex, DefaultValue)
1508     Ветка препроцессора — #else
1509       Объявляет — BRANCH if (FloatIndex < Parameters.CustomDataCount)
1512       Объявляет — const uint Float4Offset = Parameters.CustomDataOffset + (FloatIndex >> 2u);
1513       Объявляет — const float4 Float4Packed = LoadInstancePayloadDataElement(Float4Offset);
1514       Возвращает Float4Packed[FloatIndex & 0x3u]
1517   Ветка препроцессора — #elif USE_INSTANCING && USES_PER_INSTANCE_CUSTOM_DATA
1518     Объявляет — const uint FloatIndex = uint(Index);
1519     Объявляет — BRANCH if (FloatIndex < InstanceVF.NumCustomDataFloats)
1522     Объявляет — const uint InstanceDataIndex = asuint(Parameters.PerInstanceParams.w);
1523     Объявляет — const uint BufferStartIndex = InstanceDataIndex * InstanceVF.NumCustomDataFloats;
1524     Возвращает InstanceVF.InstanceCustomDataBuffer[BufferStartIndex + FloatIndex]
1527 Возвращает DefaultValue
```

<a id="sym-924154"></a>

## GetPerInstanceCustomData

Shaders/Private/MaterialTemplate.ush, строка 1532 · function

```
float GetPerInstanceCustomData(FMaterialVertexParameters Parameters,int Index,float DefaultValue)
```

AST с фрагментами · строки 1532–1560

```
1534 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA && USES_PER_INSTANCE_CUSTOM_DATA
1535   Объявляет — const uint FloatIndex = uint(Index);
1536   Ветка препроцессора — #if SHADER_USES_PRIMITIVE_UBO
1538     Возвращает LoadInstanceCustomDataElementUBO(Parameters.PrimitiveId, FloatIndex, DefaultValue)
1539     Ветка препроцессора — #else
1540       Объявляет — BRANCH if (FloatIndex < Parameters.CustomDataCount)
1543       Объявляет — const uint Float4Offset = Parameters.CustomDataOffset + (FloatIndex >> 2u);
1544       Объявляет — const float4 Float4Packed = LoadInstancePayloadDataElement(Float4Offset);
1545       Возвращает Float4Packed[FloatIndex & 0x3u]
1548   Ветка препроцессора — #elif USE_INSTANCING && USES_PER_INSTANCE_CUSTOM_DATA
1549     Объявляет — const uint FloatIndex = uint(Index);
1550     Объявляет — BRANCH if (FloatIndex < InstanceVF.NumCustomDataFloats)
1553     Объявляет — const uint InstanceDataIndex = Parameters.InstanceId + Parameters.InstanceOffset;
1554     Объявляет — const uint BufferStartIndex = InstanceDataIndex * InstanceVF.NumCustomDataFloats;
1555     Возвращает InstanceVF.InstanceCustomDataBuffer[BufferStartIndex + FloatIndex]
1559 Возвращает DefaultValue
```

<a id="sym-924155"></a>

## GetPerInstanceCustomData3Vector

Shaders/Private/MaterialTemplate.ush, строка 1564 · function

```
MaterialFloat3 GetPerInstanceCustomData3Vector(FMaterialPixelParameters Parameters,int Index,MaterialFloat3 DefaultValue)
```

AST с фрагментами · строки 1564–1584

```
1566 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA && USES_PER_INSTANCE_CUSTOM_DATA
1567   Возвращает float3(GetPerInstanceCustomData(Parameters, Index + 0, DefaultValue.x), GetPerInstanceCustomData(Parameters, Index + 1, DefaultValue.y), GetPerInstanceCustomData(Parameters, Index + 2, DefaultValue.z))
1571   Ветка препроцессора — #elif USE_INSTANCING && USES_PER_INSTANCE_CUSTOM_DATA
1572     Объявляет — const uint FloatIndex = uint(Index);
1573     Объявляет — BRANCH if (FloatIndex + 2 < InstanceVF.NumCustomDataFloats)
1576     Объявляет — const uint InstanceDataIndex = asuint(Parameters.PerInstanceParams.w);
1577     Объявляет — const uint BufferStartIndex = InstanceDataIndex * InstanceVF.NumCustomDataFloats;
1578     Возвращает float3(InstanceVF.InstanceCustomDataBuffer[BufferStartIndex + FloatIndex], InstanceVF.InstanceCustomDataBuffer[BufferStartIndex + FloatIndex + 1], InstanceVF.InstanceCustomDataBuffer[BufferStartIndex + FloatIndex + 2])
1583 Возвращает DefaultValue
```

<a id="sym-924156"></a>

## GetPerInstanceCustomData3Vector

Shaders/Private/MaterialTemplate.ush, строка 1588 · function

```
MaterialFloat3 GetPerInstanceCustomData3Vector(FMaterialVertexParameters Parameters,int Index,MaterialFloat3 DefaultValue)
```

AST с фрагментами · строки 1588–1609

```
1590 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA && USES_PER_INSTANCE_CUSTOM_DATA
1591   Возвращает float3(GetPerInstanceCustomData(Parameters, Index, DefaultValue.x), GetPerInstanceCustomData(Parameters, Index + 1, DefaultValue.y), GetPerInstanceCustomData(Parameters, Index + 2, DefaultValue.z))
1594   Ветка препроцессора — #elif USE_INSTANCING && USES_PER_INSTANCE_CUSTOM_DATA
1595     Объявляет — const uint FloatIndex = uint(Index);
1596     Объявляет — BRANCH if (FloatIndex + 2 < InstanceVF.NumCustomDataFloats)
1599     Объявляет — const uint InstanceDataIndex = Parameters.InstanceId + Parameters.InstanceOffset;
1601     Объявляет — const uint BufferStartIndex = InstanceDataIndex * InstanceVF.NumCustomDataFloats;
1602     Возвращает float3(InstanceVF.InstanceCustomDataBuffer[BufferStartIndex + FloatIndex], InstanceVF.InstanceCustomDataBuffer[BufferStartIndex + FloatIndex + 1], InstanceVF.InstanceCustomDataBuffer[BufferStartIndex + FloatIndex + 2])
1608 Возвращает DefaultValue
```

<a id="sym-924157"></a>

## TransformTangentVectorToView

Shaders/Private/MaterialTemplate.ush, строка 1612 · function

```
MaterialFloat3 TransformTangentVectorToView(FMaterialPixelParameters Parameters,MaterialFloat3 InTangentVector)
```

AST · строки 1612–1616

```
1615 Возвращает mul(mul(InTangentVector, Parameters.TangentToWorld), (MaterialFloat3x3)ResolvedView.TranslatedWorldToView)
```

<a id="sym-924158"></a>

## GetLocalToWorldDF

Shaders/Private/MaterialTemplate.ush, строка 1619 · function

```
FDFMatrix GetLocalToWorldDF(FMaterialVertexParameters Parameters)
```

AST · строки 1619–1628

```
1621 Ветка препроцессора — #if DECAL_PRIMITIVE
1622   Возвращает MakeDFMatrix(DecalPositionHigh.xyz, DecalToWorld)
1623   Ветка препроцессора — #elif USE_INSTANCING || USE_INSTANCE_CULLING || IS_MESHPARTICLE_FACTORY
1624     Возвращает Parameters.InstanceLocalToWorld
1625     Ветка препроцессора — #else
1626       Возвращает GetPrimitiveData(Parameters).LocalToWorld
```

<a id="sym-924159"></a>

## GetLocalToWorld

Shaders/Private/MaterialTemplate.ush, строка 1630 · function

```
FWSMatrix GetLocalToWorld(FMaterialVertexParameters Parameters)
```

AST · строки 1630–1633

```
1632 Возвращает Parameters.LWCData.LocalToWorld
```

<a id="sym-924160"></a>

## GetLocalToWorldDF

Shaders/Private/MaterialTemplate.ush, строка 1635 · function

```
FDFMatrix GetLocalToWorldDF(FMaterialPixelParameters Parameters)
```

AST · строки 1635–1642

```
1637 Ветка препроцессора — #if DECAL_PRIMITIVE
1638   Возвращает MakeDFMatrix(DecalPositionHigh.xyz, DecalToWorld)
1639   Ветка препроцессора — #else
1640     Возвращает GetPrimitiveData(Parameters).LocalToWorld
```

<a id="sym-924161"></a>

## GetLocalToWorld

Shaders/Private/MaterialTemplate.ush, строка 1644 · function

```
FWSMatrix GetLocalToWorld(FMaterialPixelParameters Parameters)
```

AST · строки 1644–1647

```
1646 Возвращает Parameters.LWCData.LocalToWorld
```

<a id="sym-924162"></a>

## GetPrevLocalToWorldDF

Shaders/Private/MaterialTemplate.ush, строка 1649 · function

```
FDFMatrix GetPrevLocalToWorldDF(FMaterialVertexParameters Parameters)
```

AST · строки 1649–1656

```
1651 Ветка препроцессора — #if USE_INSTANCING || USE_INSTANCE_CULLING || IS_MESHPARTICLE_FACTORY
1652   Возвращает Parameters.PrevFrameLocalToWorld
1653   Ветка препроцессора — #else
1654     Возвращает GetPrimitiveData(Parameters).PreviousLocalToWorld
```

<a id="sym-924163"></a>

## GetPrevLocalToWorld

Shaders/Private/MaterialTemplate.ush, строка 1658 · function

```
FWSMatrix GetPrevLocalToWorld(FMaterialVertexParameters Parameters)
```

AST · строки 1658–1661

```
1660 Возвращает Parameters.LWCData.PreviousLocalToWorld
```

<a id="sym-924164"></a>

## GetPrevLocalToWorldDF

Shaders/Private/MaterialTemplate.ush, строка 1663 · function

```
FDFMatrix GetPrevLocalToWorldDF(FMaterialPixelParameters Parameters)
```

AST · строки 1663–1666

```
1665 Возвращает GetPrimitiveData(Parameters).PreviousLocalToWorld
```

<a id="sym-924165"></a>

## GetPrevLocalToWorld

Shaders/Private/MaterialTemplate.ush, строка 1668 · function

```
FWSMatrix GetPrevLocalToWorld(FMaterialPixelParameters Parameters)
```

AST · строки 1668–1671

```
1670 Возвращает Parameters.LWCData.PreviousLocalToWorld
```

<a id="sym-924166"></a>

## GetWorldToLocalDF

Shaders/Private/MaterialTemplate.ush, строка 1674 · function

```
FDFInverseMatrix GetWorldToLocalDF(FMaterialVertexParameters Parameters)
```

AST · строки 1674–1677

```
1676 Возвращает GetPrimitiveData(Parameters).WorldToLocal
```

<a id="sym-924167"></a>

## GetWorldToLocal

Shaders/Private/MaterialTemplate.ush, строка 1679 · function

```
FWSInverseMatrix GetWorldToLocal(FMaterialVertexParameters Parameters)
```

AST · строки 1679–1682

```
1681 Возвращает Parameters.LWCData.WorldToLocal
```

<a id="sym-924168"></a>

## GetWorldToLocalDF

Shaders/Private/MaterialTemplate.ush, строка 1684 · function

```
FDFInverseMatrix GetWorldToLocalDF(FMaterialPixelParameters Parameters)
```

AST · строки 1684–1687

```
1686 Возвращает GetPrimitiveData(Parameters).WorldToLocal
```

<a id="sym-924169"></a>

## GetWorldToLocal

Shaders/Private/MaterialTemplate.ush, строка 1689 · function

```
FWSInverseMatrix GetWorldToLocal(FMaterialPixelParameters Parameters)
```

AST · строки 1689–1692

```
1691 Возвращает Parameters.LWCData.WorldToLocal
```

<a id="sym-924170"></a>

## GetPrevWorldToLocalDF

Shaders/Private/MaterialTemplate.ush, строка 1694 · function

```
FDFInverseMatrix GetPrevWorldToLocalDF(FMaterialVertexParameters Parameters)
```

AST · строки 1694–1697

```
1696 Возвращает GetPrimitiveData(Parameters).PreviousWorldToLocal
```

<a id="sym-924171"></a>

## GetPrevWorldToLocal

Shaders/Private/MaterialTemplate.ush, строка 1699 · function

```
FWSInverseMatrix GetPrevWorldToLocal(FMaterialVertexParameters Parameters)
```

AST · строки 1699–1702

```
1701 Возвращает Parameters.LWCData.PreviousWorldToLocal
```

<a id="sym-924172"></a>

## GetPrevWorldToLocalDF

Shaders/Private/MaterialTemplate.ush, строка 1704 · function

```
FDFInverseMatrix GetPrevWorldToLocalDF(FMaterialPixelParameters Parameters)
```

AST · строки 1704–1707

```
1706 Возвращает GetPrimitiveData(Parameters).PreviousWorldToLocal
```

<a id="sym-924173"></a>

## GetPrevWorldToLocal

Shaders/Private/MaterialTemplate.ush, строка 1709 · function

```
FWSInverseMatrix GetPrevWorldToLocal(FMaterialPixelParameters Parameters)
```

AST · строки 1709–1712

```
1711 Возвращает Parameters.LWCData.PreviousWorldToLocal
```

<a id="sym-924174"></a>

## TransformLocalVectorToWorld

Shaders/Private/MaterialTemplate.ush, строка 1715 · function

```
MaterialFloat3 TransformLocalVectorToWorld(FMaterialPixelParameters Parameters,MaterialFloat3 InLocalVector)
```

AST · строки 1715–1718

```
1717 Возвращает mul(InLocalVector, GetLocalToWorld3x3(Parameters))
```

<a id="sym-924175"></a>

## TransformLocalVectorToWorld

Shaders/Private/MaterialTemplate.ush, строка 1721 · function

```
MaterialFloat3 TransformLocalVectorToWorld(FMaterialVertexParameters Parameters,MaterialFloat3 InLocalVector)
```

AST · строки 1721–1728

```
1723 Ветка препроцессора — #if USE_INSTANCING || USE_INSTANCE_CULLING || IS_MESHPARTICLE_FACTORY
1724   Возвращает DFMultiplyVector(InLocalVector, Parameters.InstanceLocalToWorld)
1725   Ветка препроцессора — #else
1726     Возвращает mul(InLocalVector, GetLocalToWorld3x3(Parameters))
```

<a id="sym-924176"></a>

## TransformLocalVectorToPrevWorld

Shaders/Private/MaterialTemplate.ush, строка 1731 · function

```
MaterialFloat3 TransformLocalVectorToPrevWorld(FMaterialVertexParameters Parameters,MaterialFloat3 InLocalVector)
```

AST · строки 1731–1738

```
1733 Ветка препроцессора — #if USE_INSTANCING || USE_INSTANCE_CULLING || IS_MESHPARTICLE_FACTORY
1734   Возвращает DFMultiplyVector(InLocalVector, Parameters.PrevFrameLocalToWorld)
1735   Ветка препроцессора — #else
1736     Возвращает mul(InLocalVector, GetPreviousLocalToWorld3x3(Parameters))
```

<a id="sym-924177"></a>

## TransformLocalPositionToWorld

Shaders/Private/MaterialTemplate.ush, строка 1741 · function

```
FWSVector3 TransformLocalPositionToWorld(FMaterialPixelParameters Parameters,float3 InLocalPosition)
```

AST · строки 1741–1744

```
1743 Возвращает WSMultiply(InLocalPosition, GetLocalToWorld(Parameters))
```

<a id="sym-924178"></a>

## TransformLocalPositionToWorld

Shaders/Private/MaterialTemplate.ush, строка 1747 · function

```
FWSVector3 TransformLocalPositionToWorld(FMaterialVertexParameters Parameters,float3 InLocalPosition)
```

AST · строки 1747–1750

```
1749 Возвращает WSMultiply(InLocalPosition, GetLocalToWorld(Parameters))
```

<a id="sym-924179"></a>

## TransformLocalPositionToPrevWorld

Shaders/Private/MaterialTemplate.ush, строка 1753 · function

```
FWSVector3 TransformLocalPositionToPrevWorld(FMaterialVertexParameters Parameters,float3 InLocalPosition)
```

AST · строки 1753–1756

```
1755 Возвращает WSMultiply(InLocalPosition, GetPrevLocalToWorld(Parameters))
```

<a id="sym-924180"></a>

## GetObjectWorldPosition

Shaders/Private/MaterialTemplate.ush, строка 1765 · function

```
FWSVector3 GetObjectWorldPosition(FMaterialPixelParameters Parameters)
```

AST · строки 1765–1778

```
1767 Ветка препроцессора — #if HAS_PRIMITIVE_UNIFORM_BUFFER || DECAL_PRIMITIVE
1768   Возвращает Parameters.LWCData.ObjectWorldPosition
1769   Ветка препроцессора — #elif MATERIAL_DOMAIN_LIGHTFUNCTION && !LIGHT_ATLAS
1774     Возвращает DFToWS(DFFastSubtract(CameraRelativeLightPosition, PrimaryView.PreViewTranslation))
1775     Ветка препроцессора — #else
1776       Возвращает WSPromote(float3(0.0f, 0.0f, 0.0f))
```

<a id="sym-924181"></a>

## GetObjectWorldPosition

Shaders/Private/MaterialTemplate.ush, строка 1781 · function

```
FWSVector3 GetObjectWorldPosition(FMaterialVertexParameters Parameters)
```

AST · строки 1781–1784

```
1783 Возвращает Parameters.LWCData.ObjectWorldPosition
```

<a id="sym-924182"></a>

## GetObjectTranslatedWorldPosition

Shaders/Private/MaterialTemplate.ush, строка 1785 · function

```
float3 GetObjectTranslatedWorldPosition(FMaterialPixelParameters Parameters)
```

AST · строки 1785–1804

```
1787 Ветка препроцессора — #if HAS_PRIMITIVE_UNIFORM_BUFFER || DECAL_PRIMITIVE
1789   Ветка препроцессора — #if PRIMITIVE_HAS_TILEOFFSET_DATA && VIEW_HAS_TILEOFFSET_DATA
1790     Возвращает LWCToFloat(LWCAdd(GetPrimitiveData(Parameters).ObjectWorldPositionTO, ResolvedView.TileOffset.PreViewTranslation))
1791     Ветка препроцессора — #else
1792       Возвращает DFFastToTranslatedWorld(GetPrimitiveData(Parameters).ObjectWorldPosition, ResolvedView.PreViewTranslation)
1795   Ветка препроцессора — #elif MATERIAL_DOMAIN_LIGHTFUNCTION && !LIGHT_ATLAS
1800     Возвращает CameraRelativeLightPosition
1801     Ветка препроцессора — #else
1802       Возвращает float3(0.0f, 0.0f, 0.0f)
```

<a id="sym-924183"></a>

## GetObjectTranslatedWorldPosition

Shaders/Private/MaterialTemplate.ush, строка 1806 · function

```
float3 GetObjectTranslatedWorldPosition(FMaterialVertexParameters Parameters)
```

AST · строки 1806–1813

```
1808 Ветка препроцессора — #if PRIMITIVE_HAS_TILEOFFSET_DATA && VIEW_HAS_TILEOFFSET_DATA
1809   Возвращает LWCToFloat(LWCAdd(GetPrimitiveData(Parameters).ObjectWorldPositionTO, ResolvedView.TileOffset.PreViewTranslation))
1810   Ветка препроцессора — #else
1811     Возвращает DFFastToTranslatedWorld(GetPrimitiveData(Parameters).ObjectWorldPosition, ResolvedView.PreViewTranslation)
```

<a id="sym-924184"></a>

## GetWorldToParticle

Shaders/Private/MaterialTemplate.ush, строка 1815 · function

```
FWSInverseMatrix GetWorldToParticle(FMaterialPixelParameters Parameters)
```

AST · строки 1815–1818

```
1817 Возвращает Parameters.LWCData.WorldToParticle
```

<a id="sym-924185"></a>

## GetWorldToParticle

Shaders/Private/MaterialTemplate.ush, строка 1820 · function

```
FWSInverseMatrix GetWorldToParticle(FMaterialVertexParameters Parameters)
```

AST · строки 1820–1823

```
1822 Возвращает Parameters.LWCData.WorldToParticle
```

<a id="sym-924186"></a>

## GetParticleToWorld

Shaders/Private/MaterialTemplate.ush, строка 1825 · function

```
FWSMatrix GetParticleToWorld(FMaterialPixelParameters Parameters)
```

AST · строки 1825–1828

```
1827 Возвращает Parameters.LWCData.ParticleToWorld
```

<a id="sym-924187"></a>

## GetParticleToWorld

Shaders/Private/MaterialTemplate.ush, строка 1830 · function

```
FWSMatrix GetParticleToWorld(FMaterialVertexParameters Parameters)
```

AST · строки 1830–1833

```
1832 Возвращает Parameters.LWCData.ParticleToWorld
```

<a id="sym-924188"></a>

## MakeMaterialLWCData

Shaders/Private/MaterialTemplate.ush, строка 1835 · function

```
FMaterialLWCData MakeMaterialLWCData(FMaterialVertexParameters Parameters)
```

AST · строки 1835–1917

```
1837 Объявляет — FMaterialLWCData Result = (FMaterialLWCData)0;
1839 Ветка препроцессора — #if VIEW_HAS_TILEOFFSET_DATA && WSVECTOR_IS_TILEOFFSET
1840   Записывает в Result.PreViewTranslation значение ResolvedView.TileOffset.PreViewTranslation
1841   Записывает в Result.PrevPreViewTranslation значение ResolvedView.TileOffset.PrevPreViewTranslation
1842   Записывает в Result.WorldViewOrigin значение ResolvedView.TileOffset.WorldViewOrigin
1843   Записывает в Result.PrevWorldViewOrigin значение ResolvedView.TileOffset.PrevWorldViewOrigin
1844   Записывает в Result.WorldCameraOrigin значение ResolvedView.TileOffset.WorldCameraOrigin
1845   Записывает в Result.PrevWorldCameraOrigin значение ResolvedView.TileOffset.PrevWorldCameraOrigin
1846   Ветка препроцессора — #else
1847     Записывает в Result.PreViewTranslation значение DFToWS(ResolvedView.PreViewTranslation)
1848     Записывает в Result.PrevPreViewTranslation значение DFToWS(ResolvedView.PrevPreViewTranslation)
1849     Записывает в Result.WorldViewOrigin значение DFToWS(ResolvedView.WorldViewOrigin)
1850     Записывает в Result.PrevWorldViewOrigin значение DFToWS(ResolvedView.PrevWorldViewOrigin)
1851     Записывает в Result.WorldCameraOrigin значение DFToWS(ResolvedView.WorldCameraOrigin)
1852     Записывает в Result.PrevWorldCameraOrigin значение DFToWS(ResolvedView.PrevWorldCameraOrigin)
1855 Записывает в Result.AbsoluteWorldPosition значение WSSubtract(Parameters.WorldPosition, Result.PreViewTranslation)
1857 Записывает в Result.InstanceToWorld значение DFToWS(GetInstanceToWorldDF(Parameters))
1858 Записывает в Result.WorldToInstance значение DFToWS(GetWorldToInstanceDF(Parameters))
1859 Записывает в Result.PreviousInstanceToWorld значение DFToWS(GetPrevInstanceToWorldDF(Parameters))
1861 Записывает в Result.LocalToWorld значение DFToWS(GetLocalToWorldDF(Parameters))
1862 Записывает в Result.WorldToLocal значение DFToWS(GetWorldToLocalDF(Parameters))
1863 Записывает в Result.PreviousLocalToWorld значение DFToWS(GetPrevLocalToWorldDF(Parameters))
1864 Записывает в Result.PreviousWorldToLocal значение DFToWS(GetPrevWorldToLocalDF(Parameters))
1866 Ветка препроцессора — #if DECAL_PRIMITIVE
1873   Записывает в Result.ObjectWorldPosition значение DFToWS(MakeDFVector3(DecalPositionHigh.xyz, DecalToWorld[3].xyz))
1874   Записывает в Result.ActorWorldPosition значение Result.ObjectWorldPosition
1876   Ветка препроцессора — #else //DECAL_PRIMITIVE
1878     Ветка препроцессора — #if USE_INSTANCING || USE_INSTANCE_CULLING || IS_MESHPARTICLE_FACTORY
1880       Объявляет — bool bEnableObjectWorldPositionFix = (GetPrimitiveData(Parameters).Flags & PRIMITIVE_SCENE_DATA_FLAG_UNUSED_2) != 0;
1881       Если (bEnableObjectWorldPositionFix)
1883         Ветка препроцессора — #if PRIMITIVE_HAS_TILEOFFSET_DATA && WSVECTOR_IS_TILEOFFSET
1884           Записывает в Result.ObjectWorldPosition значение GetPrimitiveData(Parameters).ObjectWorldPositionTO
1885           Ветка препроцессора — #else
1886             Записывает в Result.ObjectWorldPosition значение DFToWS(GetPrimitiveData(Parameters).ObjectWorldPosition)
1889       Иначе
1891         Ветка препроцессора — #if MATERIAL_LWC_ENABLED
1892           Записывает в Result.ObjectWorldPosition значение WSGetOrigin(DFToWS(Parameters.InstanceLocalToWorld))
1893           Ветка препроцессора — #else //MATERIAL_LWC_ENABLED
1894             Записывает в Result.ObjectWorldPosition значение WSPromote(Parameters.InstanceLocalToWorld.PostTranslation + Parameters.InstanceLocalToWorld.M[3].xyz)
1897       Ветка препроцессора — #elif PRIMITIVE_HAS_TILEOFFSET_DATA && WSVECTOR_IS_TILEOFFSET
1898         Записывает в Result.ObjectWorldPosition значение GetPrimitiveData(Parameters).ObjectWorldPositionTO
1899         Ветка препроцессора — #else
1900           Записывает в Result.ObjectWorldPosition значение DFToWS(GetPrimitiveData(Parameters).ObjectWorldPosition)
1903     Ветка препроцессора — #if PRIMITIVE_HAS_TILEOFFSET_DATA && WSVECTOR_IS_TILEOFFSET
1904       Записывает в Result.ActorWorldPosition значение GetPrimitiveData(Parameters).ActorWorldPositionTO
1905       Ветка препроцессора — #else
1906         Записывает в Result.ActorWorldPosition значение DFToWS(GetPrimitiveData(Parameters).ActorWorldPosition)
1911 Записывает в Result.ParticleToWorld значение DFFastToWS(Parameters.Particle.ParticleToWorld)
1912 Записывает в Result.WorldToParticle значение DFFastToWS(Parameters.Particle.WorldToParticle)
1913 Записывает в Result.ParticleWorldPosition значение WSSubtract(Parameters.Particle.TranslatedWorldPositionAndSize.xyz, Result.PreViewTranslation)
1914 Записывает в Result.PrevParticleWorldPosition значение WSSubtract(Parameters.Particle.PrevTranslatedWorldPositionAndSize.xyz, Result.PrevPreViewTranslation)
1916 Возвращает Result
```

<a id="sym-924189"></a>

## MakeMaterialLWCData

Shaders/Private/MaterialTemplate.ush, строка 1919 · function

```
FMaterialLWCData MakeMaterialLWCData(FMaterialPixelParameters Parameters)
```

AST · строки 1919–1979

```
1921 Объявляет — FMaterialLWCData Result = (FMaterialLWCData)0;
1923 Ветка препроцессора — #if VIEW_HAS_TILEOFFSET_DATA && WSVECTOR_IS_TILEOFFSET
1924   Записывает в Result.PreViewTranslation значение ResolvedView.TileOffset.PreViewTranslation
1925   Записывает в Result.PrevPreViewTranslation значение ResolvedView.TileOffset.PrevPreViewTranslation
1926   Записывает в Result.WorldViewOrigin значение ResolvedView.TileOffset.WorldViewOrigin
1927   Записывает в Result.PrevWorldViewOrigin значение ResolvedView.TileOffset.PrevWorldViewOrigin
1928   Записывает в Result.WorldCameraOrigin значение ResolvedView.TileOffset.WorldCameraOrigin
1929   Записывает в Result.PrevWorldCameraOrigin значение ResolvedView.TileOffset.PrevWorldCameraOrigin
1930   Ветка препроцессора — #else
1931     Записывает в Result.PreViewTranslation значение DFToWS(ResolvedView.PreViewTranslation)
1932     Записывает в Result.PrevPreViewTranslation значение DFToWS(ResolvedView.PrevPreViewTranslation)
1933     Записывает в Result.WorldViewOrigin значение DFToWS(ResolvedView.WorldViewOrigin)
1934     Записывает в Result.PrevWorldViewOrigin значение DFToWS(ResolvedView.PrevWorldViewOrigin)
1935     Записывает в Result.WorldCameraOrigin значение DFToWS(ResolvedView.WorldCameraOrigin)
1936     Записывает в Result.PrevWorldCameraOrigin значение DFToWS(ResolvedView.PrevWorldCameraOrigin)
1939 Записывает в Result.AbsoluteWorldPosition значение WSSubtract(Parameters.WorldPosition_CamRelative, Result.PreViewTranslation)
1940 Записывает в Result.WorldPosition_NoOffsets значение WSSubtract(Parameters.WorldPosition_NoOffsets_CamRelative, Result.PreViewTranslation)
1942 Записывает в Result.InstanceToWorld значение DFToWS(GetInstanceToWorldDF(Parameters))
1943 Записывает в Result.WorldToInstance значение DFFastToWS(GetWorldToInstanceDF(Parameters))
1944 Записывает в Result.PreviousInstanceToWorld значение DFToWS(GetPrevInstanceToWorldDF(Parameters))
1946 Записывает в Result.LocalToWorld значение DFToWS(GetLocalToWorldDF(Parameters))
1947 Записывает в Result.WorldToLocal значение DFFastToWS(GetWorldToLocalDF(Parameters))
1948 Записывает в Result.PreviousLocalToWorld значение DFToWS(GetPrevLocalToWorldDF(Parameters))
1949 Записывает в Result.PreviousWorldToLocal значение DFFastToWS(GetPrevWorldToLocalDF(Parameters))
1951 Ветка препроцессора — #if DECAL_PRIMITIVE
1958   Записывает в Result.ObjectWorldPosition значение DFToWS(MakeDFVector3(DecalPositionHigh.xyz, DecalToWorld[3].xyz))
1959   Записывает в Result.ActorWorldPosition значение Result.ObjectWorldPosition
1961   Ветка препроцессора — #else //DECAL_PRIMITIVE
1963     Ветка препроцессора — #if PRIMITIVE_HAS_TILEOFFSET_DATA && WSVECTOR_IS_TILEOFFSET
1964       Записывает в Result.ObjectWorldPosition значение GetPrimitiveData(Parameters).ObjectWorldPositionTO
1965       Записывает в Result.ActorWorldPosition значение GetPrimitiveData(Parameters).ActorWorldPositionTO
1966       Ветка препроцессора — #else
1967         Записывает в Result.ObjectWorldPosition значение DFToWS(GetPrimitiveData(Parameters).ObjectWorldPosition)
1968         Записывает в Result.ActorWorldPosition значение DFToWS(GetPrimitiveData(Parameters).ActorWorldPosition)
1973 Записывает в Result.ParticleToWorld значение DFFastToWS(Parameters.Particle.ParticleToWorld)
1974 Записывает в Result.WorldToParticle значение DFFastToWS(Parameters.Particle.WorldToParticle)
1975 Записывает в Result.ParticleWorldPosition значение WSSubtract(Parameters.Particle.TranslatedWorldPositionAndSize.xyz, Result.PreViewTranslation)
1976 Записывает в Result.PrevParticleWorldPosition значение WSSubtract(Parameters.Particle.PrevTranslatedWorldPositionAndSize.xyz, Result.PrevPreViewTranslation)
1978 Возвращает Result
```

<a id="sym-924190"></a>

## GetPerInstanceRandom

Shaders/Private/MaterialTemplate.ush, строка 1982 · function

```
float GetPerInstanceRandom(FMaterialVertexParameters Parameters)
```

AST · строки 1982–1985

```
1984 Возвращает Parameters.PerInstanceRandom
```

<a id="sym-924191"></a>

## GetPerInstanceRandom

Shaders/Private/MaterialTemplate.ush, строка 1988 · function

```
float GetPerInstanceRandom(FMaterialPixelParameters Parameters)
```

AST · строки 1988–1991

```
1990 Возвращает Parameters.PerInstanceRandom
```

<a id="sym-924192"></a>

## GetPerInstanceFadeAmount

Shaders/Private/MaterialTemplate.ush, строка 1994 · function

```
float GetPerInstanceFadeAmount(FMaterialPixelParameters Parameters)
```

AST · строки 1994–2001

```
1996 Ветка препроцессора — #if USES_PER_INSTANCE_FADE_AMOUNT && (USE_INSTANCING || USE_INSTANCE_CULLING)
1997   Возвращает float(Parameters.PerInstanceParams.x)
1998   Ветка препроцессора — #else
1999     Возвращает float(1.0)
```

<a id="sym-924193"></a>

## GetPerInstanceFadeAmount

Shaders/Private/MaterialTemplate.ush, строка 2004 · function

```
float GetPerInstanceFadeAmount(FMaterialVertexParameters Parameters)
```

AST · строки 2004–2011

```
2006 Ветка препроцессора — #if USES_PER_INSTANCE_FADE_AMOUNT && (USE_INSTANCING || USE_INSTANCE_CULLING)
2007   Возвращает float(Parameters.PerInstanceParams.x)
2008   Ветка препроцессора — #else
2009     Возвращает float(1.0)
```

<a id="sym-924194"></a>

## GetDistanceCullFade

Shaders/Private/MaterialTemplate.ush, строка 2013 · function

```
MaterialFloat GetDistanceCullFade()
```

AST · строки 2013–2020

```
2015 Ветка препроцессора — #if PIXELSHADER && !IS_NANITE_PASS // Nanite doesn't bind this UB
2016   Возвращает saturate(ResolvedView.RealTime * PrimitiveFade.FadeTimeScaleBias.x + PrimitiveFade.FadeTimeScaleBias.y)
2017   Ветка препроцессора — #else
2018     Возвращает 1.0f
```

<a id="sym-924195"></a>

## GetFontSignedDistanceData

Shaders/Private/MaterialTemplate.ush, строка 2022 · function

```
MaterialFloat4 GetFontSignedDistanceData(FMaterialPixelParameters Parameters)
```

AST · строки 2022–2029

```
2024 Ветка препроцессора — #if SHADER_TYPE == ST_GrayscaleFont || SHADER_TYPE == ST_ColorFont || SHADER_TYPE == ST_SdfFont || SHADER_TYPE == ST_MsdfFont || SHADER_TYPE == ST_Dynamic
2025   Возвращает Parameters.FontSignedDistanceData
2026   Ветка препроцессора — #else
2027     Возвращает float4(0.0f, 0.0f, 0.0f, 0.0f)
```

<a id="sym-924196"></a>

## RotateAboutAxis

Shaders/Private/MaterialTemplate.ush, строка 2032 · function

```
float3 RotateAboutAxis(float4 NormalizedRotationAxisAndAngle,float3 PositionOnAxis,float3 Position)
```

AST · строки 2032–2048

```
2035 Объявляет — float3 ClosestPointOnAxis = PositionOnAxis + NormalizedRotationAxisAndAngle.xyz * dot(NormalizedRotationAxisAndAngle.xyz, Position - PositionOnAxis);
2037 Объявляет — float3 UAxis = Position - ClosestPointOnAxis;
2038 Объявляет — float3 VAxis = cross(NormalizedRotationAxisAndAngle.xyz, UAxis);
2039 Объявляет — float CosAngle;
2040 Объявляет — float SinAngle;
2041 Вызывает sincos(NormalizedRotationAxisAndAngle.w, SinAngle, CosAngle)
2043 Объявляет — float3 R = UAxis * CosAngle + VAxis * SinAngle;
2045 Объявляет — float3 RotatedPosition = ClosestPointOnAxis + R;
2047 Возвращает RotatedPosition - Position
```

<a id="sym-924197"></a>

## RotateAboutAxis

Shaders/Private/MaterialTemplate.ush, строка 2054 · function

```
float3 RotateAboutAxis(float4 NormalizedRotationAxisAndAngle,FWSVector3 PositionOnAxis,FWSVector3 Position)
```

AST · строки 2054–2075

```
2057 Объявляет — FWSVector3 ClosestPointOnAxis = WSAdd(PositionOnAxis, NormalizedRotationAxisAndAngle.xyz * dot(NormalizedRotationAxisAndAngle.xyz, WSSubtractDemote(Position, PositionOnAxis)));
2059 Объявляет — float3 UAxis = WSSubtractDemote(Position, ClosestPointOnAxis);
2060 Объявляет — float3 VAxis = cross(NormalizedRotationAxisAndAngle.xyz, UAxis);
2061 Объявляет — float CosAngle;
2062 Объявляет — float SinAngle;
2063 Вызывает sincos(NormalizedRotationAxisAndAngle.w, SinAngle, CosAngle)
2065 Объявляет — float3 R = UAxis * CosAngle + VAxis * SinAngle;
2074 Возвращает R - UAxis
```

<a id="sym-924198"></a>

## ViewScalarBlueNoise

Shaders/Private/MaterialTemplate.ush, строка 2077 · function

```
float ViewScalarBlueNoise(uint2 InScreenCoord,uint InFrameIndex)
```

Возвращает результат GetBlueNoiseScalar с аргументами View.BlueNoiseScalarTexture, View.BlueNoiseDimensions, View.BlueNoiseModuloMasks, InScreenCoord, InFrameIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2077–2080

```
2079 Возвращает GetBlueNoiseScalar(View.BlueNoiseScalarTexture, View.BlueNoiseDimensions, View.BlueNoiseModuloMasks, InScreenCoord, InFrameIndex)
```

<a id="sym-924199"></a>

## GetDitheredCoverage

Shaders/Private/MaterialTemplate.ush, строка 2082 · function

```
float GetDitheredCoverage(uint2 InScreenCoord,uint InFrameIndex,float InCoverage)
```

Возвращает результат GetBlueNoiseDitheredCoverage с аргументами View.BlueNoiseScalarTexture, View.BlueNoiseDimensions, View.BlueNoiseModuloMasks, InScreenCoord, InFrameIndex, InCoverage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2082–2085

```
2084 Возвращает GetBlueNoiseDitheredCoverage(View.BlueNoiseScalarTexture, View.BlueNoiseDimensions, View.BlueNoiseModuloMasks, InScreenCoord, InFrameIndex, InCoverage)
```

<a id="sym-924200"></a>

## MaterialExpressionDepthOfFieldFunction

Shaders/Private/MaterialTemplate.ush, строка 2088 · function

```
float MaterialExpressionDepthOfFieldFunction(float SceneDepth,int FunctionValueIndex)
```

AST · строки 2088–2110

```
2092 Если (FunctionValueIndex == 0)
2094   Возвращает CalcUnfocusedPercentCustomBound(SceneDepth, 1, 1)
2096 Иначе
2096   Если (FunctionValueIndex == 1)
2098     Возвращает CalcUnfocusedPercentCustomBound(SceneDepth, 1, 0)
2100   Иначе
2100     Если (FunctionValueIndex == 2)
2102       Возвращает CalcUnfocusedPercentCustomBound(SceneDepth, 0, 1)
2104     Иначе
2104       Если (FunctionValueIndex == 3)
2107         Возвращает DepthToCoc(SceneDepth) * 2.0f
2109 Возвращает 0
```

<a id="sym-924201"></a>

## MaterialExpressionBlackBody

Shaders/Private/MaterialTemplate.ush, строка 2113 · function

```
float3 MaterialExpressionBlackBody(float Temp)
```

AST · строки 2113–2131

```
2118 Объявляет — float u = ( 0.860117757f + 1.54118254e-4f * Temp + 1.28641212e-7f * Temp*Temp ) / ( 1.0f + 8.42420235e-4f * Temp + 7.08145163e-7f * Temp*Temp );
2119 Объявляет — float v = ( 0.317398726f + 4.22806245e-5f * Temp + 4.20481691e-8f * Temp*Temp ) / ( 1.0f - 2.89741816e-5f * Temp + 1.61456053e-7f * Temp*Temp );
2121 Объявляет — float x = 3*u / ( 2*u - 8*v + 4 );
2122 Объявляет — float y = 2*v / ( 2*u - 8*v + 4 );
2123 Объявляет — float z = 1 - x - y;
2125 Объявляет — float Y = 1;
2126 Объявляет — float X = Y/y * x;
2127 Объявляет — float Z = Y/y * z;
2130 Возвращает max( 0.0f, XYZ_2_LinearRGB( float3( X, Y, Z ) ) ) * pow( 0.0004 * Temp, 4 )
```

<a id="sym-924202"></a>

## MaterialExpressionGetHairRootUV

Shaders/Private/MaterialTemplate.ush, строка 2133 · function

```
float2 MaterialExpressionGetHairRootUV(FMaterialPixelParameters Parameters)
```

AST · строки 2133–2142

```
2135 Ветка препроцессора — #if HAIR_STRAND_MESH_FACTORY
2136   Возвращает GetHairStrandsRootUV(Parameters.HairControlPointId)
2137   Ветка препроцессора — #elif HAIR_CARD_MESH_FACTORY
2138     Возвращает GetHairCardsRootUV(Parameters.HairPrimitiveUV, Parameters.HairPrimitiveRootUV)
2139     Ветка препроцессора — #else
2140       Возвращает float2(0, 0)
```

<a id="sym-924203"></a>

## MaterialExpressionGetHairUV

Shaders/Private/MaterialTemplate.ush, строка 2144 · function

```
float2 MaterialExpressionGetHairUV(FMaterialPixelParameters Parameters)
```

AST · строки 2144–2153

```
2146 Ветка препроцессора — #if HAIR_STRAND_MESH_FACTORY
2147   Возвращает GetHairStrandsUV(Parameters.HairControlPointId, Parameters.HairPrimitiveUV)
2148   Ветка препроцессора — #elif HAIR_CARD_MESH_FACTORY
2149     Возвращает GetHairCardsUV(Parameters.HairPrimitiveUV)
2150     Ветка препроцессора — #else
2151       Возвращает float2(0,0)
```

<a id="sym-924204"></a>

## MaterialExpressionGetHairDimensions

Shaders/Private/MaterialTemplate.ush, строка 2155 · function

```
float2 MaterialExpressionGetHairDimensions(FMaterialPixelParameters Parameters)
```

AST · строки 2155–2164

```
2157 Ветка препроцессора — #if HAIR_STRAND_MESH_FACTORY
2158   Возвращает GetHairStrandsDimensions(Parameters.HairControlPointId, Parameters.HairPrimitiveUV.x)
2159   Ветка препроцессора — #elif HAIR_CARD_MESH_FACTORY
2160     Возвращает GetHairCardsDimensions(Parameters.HairPrimitiveUV, Parameters.HairPrimitiveLength)
2161     Ветка препроцессора — #else
2162       Возвращает float2(0, 0)
```

<a id="sym-924205"></a>

## MaterialExpressionGetHairSeed

Shaders/Private/MaterialTemplate.ush, строка 2166 · function

```
float MaterialExpressionGetHairSeed(FMaterialPixelParameters Parameters)
```

AST · строки 2166–2175

```
2168 Ветка препроцессора — #if HAIR_STRAND_MESH_FACTORY
2169   Возвращает GetHairStrandsSeed(Parameters.HairControlPointId)
2170   Ветка препроцессора — #elif HAIR_CARD_MESH_FACTORY
2171     Возвращает GetHairCardsSeed(Parameters.HairPrimitiveUV)
2172     Ветка препроцессора — #else
2173       Возвращает 0
```

<a id="sym-924206"></a>

## MaterialExpressionGetHairClumpID

Shaders/Private/MaterialTemplate.ush, строка 2177 · function

```
float3 MaterialExpressionGetHairClumpID(FMaterialPixelParameters Parameters)
```

AST · строки 2177–2186

```
2179 Ветка препроцессора — #if HAIR_STRAND_MESH_FACTORY
2180   Возвращает GetHairStrandsClumpID(Parameters.HairControlPointId)
2181   Ветка препроцессора — #elif HAIR_CARD_MESH_FACTORY
2182     Возвращает GetHairCardsClumpID(Parameters.HairPrimitiveUV)
2183     Ветка препроцессора — #else
2184       Возвращает 0
```

<a id="sym-924207"></a>

## MaterialExpressionGetHairBaseColor

Shaders/Private/MaterialTemplate.ush, строка 2188 · function

```
float3 MaterialExpressionGetHairBaseColor(FMaterialPixelParameters Parameters)
```

AST · строки 2188–2197

```
2190 Ветка препроцессора — #if HAIR_STRAND_MESH_FACTORY
2191   Возвращает GetHairStrandsColor(Parameters.HairControlPointId, Parameters.HairPrimitiveUV.x)
2192   Ветка препроцессора — #elif HAIR_CARD_MESH_FACTORY
2193     Возвращает GetHairCardsColor(Parameters.HairPrimitiveUV, Parameters.HairPrimitiveMaterial.xyz)
2194     Ветка препроцессора — #else
2195       Возвращает float3(0,0,0)
```

<a id="sym-924208"></a>

## MaterialExpressionGetHairRoughness

Shaders/Private/MaterialTemplate.ush, строка 2199 · function

```
float MaterialExpressionGetHairRoughness(FMaterialPixelParameters Parameters)
```

AST · строки 2199–2208

```
2201 Ветка препроцессора — #if HAIR_STRAND_MESH_FACTORY
2202   Возвращает GetHairStrandsRoughness(Parameters.HairControlPointId, Parameters.HairPrimitiveUV.x)
2203   Ветка препроцессора — #elif HAIR_CARD_MESH_FACTORY
2204     Возвращает GetHairCardsRoughness(Parameters.HairPrimitiveUV, Parameters.HairPrimitiveMaterial.w)
2205     Ветка препроцессора — #else
2206       Возвращает 0
```

<a id="sym-924209"></a>

## MaterialExpressionGetHairAO

Shaders/Private/MaterialTemplate.ush, строка 2210 · function

```
float MaterialExpressionGetHairAO(FMaterialPixelParameters Parameters)
```

AST · строки 2210–2219

```
2212 Ветка препроцессора — #if HAIR_STRAND_MESH_FACTORY
2213   Возвращает GetHairStrandsAO(Parameters.HairControlPointId, Parameters.HairPrimitiveUV.x)
2214   Ветка препроцессора — #elif HAIR_CARD_MESH_FACTORY
2215     Возвращает GetHairCardsAO(Parameters.HairPrimitiveUV, 1.0f)
2216     Ветка препроцессора — #else
2217       Возвращает 0
```

<a id="sym-924210"></a>

## MaterialExpressionGetHairDepth

Shaders/Private/MaterialTemplate.ush, строка 2221 · function

```
float MaterialExpressionGetHairDepth(FMaterialVertexParameters Parameters)
```

AST · строки 2221–2224

```
2223 Возвращает 0
```

<a id="sym-924211"></a>

## MaterialExpressionGetHairDepth

Shaders/Private/MaterialTemplate.ush, строка 2226 · function

```
float MaterialExpressionGetHairDepth(FMaterialPixelParameters Parameters)
```

AST · строки 2226–2235

```
2228 Ветка препроцессора — #if HAIR_STRAND_MESH_FACTORY
2229   Возвращает GetHairStrandsDepth()
2230   Ветка препроцессора — #elif HAIR_CARD_MESH_FACTORY
2231     Возвращает GetHairCardsDepth(Parameters.HairPrimitiveUV, Parameters.SvPosition.z)
2232     Ветка препроцессора — #else
2233       Возвращает 0
```

<a id="sym-924212"></a>

## MaterialExpressionGetHairCoverage

Shaders/Private/MaterialTemplate.ush, строка 2237 · function

```
float MaterialExpressionGetHairCoverage(FMaterialPixelParameters Parameters)
```

AST · строки 2237–2246

```
2239 Ветка препроцессора — #if HAIR_STRAND_MESH_FACTORY
2240   Возвращает GetHairStrandsCoverage()
2241   Ветка препроцессора — #elif HAIR_CARD_MESH_FACTORY
2242     Возвращает GetHairCardsCoverage(Parameters.HairPrimitiveUV)
2243     Ветка препроцессора — #else
2244       Возвращает 0
```

<a id="sym-924213"></a>

## MaterialExpressionGetHairTangent

Shaders/Private/MaterialTemplate.ush, строка 2248 · function

```
float3 MaterialExpressionGetHairTangent(FMaterialPixelParameters Parameters,bool bUseTangentSpace)
```

AST · строки 2248–2257

```
2250 Ветка препроцессора — #if HAIR_STRAND_MESH_FACTORY
2251   Возвращает bUseTangentSpace ? float3(0,1,0) : Parameters.TangentToWorld[2]
2252   Ветка препроцессора — #elif HAIR_CARD_MESH_FACTORY
2253     Возвращает GetHairCardsTangent(Parameters.HairPrimitiveUV, Parameters.TangentToWorld, bUseTangentSpace)
2254     Ветка препроцессора — #else
2255       Возвращает 0
```

<a id="sym-924214"></a>

## MaterialExpressionGetAtlasUVs

Shaders/Private/MaterialTemplate.ush, строка 2259 · function

```
float2 MaterialExpressionGetAtlasUVs(FMaterialPixelParameters Parameters)
```

AST · строки 2259–2269

```
2261 Ветка препроцессора — #if HAIR_STRAND_MESH_FACTORY
2262   Возвращает float2(0,0)
2263   Ветка препроцессора — #elif HAIR_CARD_MESH_FACTORY
2264     Возвращает Parameters.HairPrimitiveUV
2265     Ветка препроцессора — #else
2266       Возвращает 0
```

<a id="sym-924215"></a>

## MaterialExpressionGetHairAuxilaryData

Shaders/Private/MaterialTemplate.ush, строка 2271 · function

```
float4 MaterialExpressionGetHairAuxilaryData(FMaterialPixelParameters Parameters)
```

AST · строки 2271–2278

```
2273 Ветка препроцессора — #if HAIR_CARD_MESH_FACTORY
2274   Возвращает GetHairCardsAuxilaryData(Parameters.HairPrimitiveUV)
2275   Ветка препроцессора — #else
2276     Возвращает 0
```

<a id="sym-924216"></a>

## MaterialExpressionGetHairGroupIndex

Shaders/Private/MaterialTemplate.ush, строка 2280 · function

```
float MaterialExpressionGetHairGroupIndex(FMaterialPixelParameters Parameters)
```

AST · строки 2280–2290

```
2282 Ветка препроцессора — #if HAIR_STRAND_MESH_FACTORY
2283   Возвращает GetHairStrandsGroupIndex()
2284   Ветка препроцессора — #elif HAIR_CARD_MESH_FACTORY
2285     Возвращает GetHairCardsGroupIndex(Parameters.HairPrimitiveUV, Parameters.HairPrimitiveGroupIndex)
2286     Ветка препроцессора — #else
2287       Возвращает 0
```

<a id="sym-924217"></a>

## MaterialExpressionGetHairColorFromMelanin

Shaders/Private/MaterialTemplate.ush, строка 2291 · function

```
float3 MaterialExpressionGetHairColorFromMelanin(float Melanin,float Redness,float3 DyeColor)
```

Возвращает результат GetHairColorFromMelanin с аргументами Melanin, Redness, DyeColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2291–2294

```
2293 Возвращает GetHairColorFromMelanin(Melanin, Redness, DyeColor)
```

<a id="sym-924218"></a>

## DEFINE_ATMOSPHERELIGHTVECTOR

Shaders/Private/MaterialTemplate.ush, строка 2298 · function

```
FMaterialPixelParameters DEFINE_ATMOSPHERELIGHTVECTOR(FMaterialVertexParameters)
```

Границы Ctags · строки 2298–2307

```
2302 Ветка препроцессора — #if PROJECT_SUPPORT_SKY_ATMOSPHERE // can be used anywhere, not only in sky material with MATERIAL_SKY_ATMOSPHERE
2303   Возвращает ResolvedView.AtmosphereLightIlluminanceOnGroundPostTransmittance[LightIndex].rgb
2304   Ветка препроцессора — #else
2305     Возвращает float3(0.0f, 0.0f, 0.0f)
```

<a id="sym-924219"></a>

## MaterialExpressionAtmosphericLightColor

Shaders/Private/MaterialTemplate.ush, строка 2309 · function

```
float3 MaterialExpressionAtmosphericLightColor(FMaterialPixelParameters Parameters)
```

Возвращает результат MaterialExpressionSkyAtmosphereLightIlluminanceOnGround с аргументами Parameters, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2309–2312

```
2311 Возвращает MaterialExpressionSkyAtmosphereLightIlluminanceOnGround(Parameters, 0)
```

<a id="sym-924220"></a>

## MaterialExpressionSkyAtmosphereLightIlluminance

Shaders/Private/MaterialTemplate.ush, строка 2314 · function

```
float3 MaterialExpressionSkyAtmosphereLightIlluminance(FMaterialPixelParameters Parameters,float3 TranslatedWorldPosition,uint LightIndex)
```

AST · строки 2314–2328

```
2316 Ветка препроцессора — #if MATERIAL_SKY_ATMOSPHERE && PROJECT_SUPPORT_SKY_ATMOSPHERE
2317   Объявляет — const float3 PlanetCenterToTranslatedWorldPos = (TranslatedWorldPosition - ResolvedView.SkyPlanetTranslatedWorldCenterAndViewHeight.xyz) * CM_TO_SKY_UNIT;
2320   Объявляет — const float3 TransmittanceToLight = GetAtmosphereTransmittance( PlanetCenterToTranslatedWorldPos, ResolvedView.AtmosphereLightDirection[LightIndex].xyz, ResolvedView.SkyAtmosphereBottomRadiusKm, ResolvedView.SkyAtmosphereTopRadiusKm, View.TransmittanceLutTexture, View.TransmittanceLutTextureSampler);
2324   Возвращает ResolvedView.AtmosphereLightIlluminanceOuterSpace[LightIndex].rgb * TransmittanceToLight
2325   Ветка препроцессора — #else
2326     Возвращает float3(0.0f, 0.0f, 0.0f)
```

<a id="sym-924221"></a>

## MaterialExpressionSkyAtmosphereLightIlluminance

Shaders/Private/MaterialTemplate.ush, строка 2330 · function

```
float3 MaterialExpressionSkyAtmosphereLightIlluminance(FMaterialPixelParameters Parameters,FWSVector3 WorldPosition,uint LightIndex)
```

AST · строки 2330–2334

```
2332 Объявляет — const float3 TranslatedWorldPosition = DFFastToTranslatedWorld(WSToDF(WorldPosition), ResolvedView.PreViewTranslation);
2333 Возвращает MaterialExpressionSkyAtmosphereLightIlluminance(Parameters, TranslatedWorldPosition, LightIndex)
```

<a id="sym-924222"></a>

## DEFINE_SKYATMLIGHTDIRECTION

Shaders/Private/MaterialTemplate.ush, строка 2342 · function

```
FMaterialPixelParameters DEFINE_SKYATMLIGHTDIRECTION(FMaterialVertexParameters)
```

Границы Ctags · строки 2342–2367

```
2346 Объявляет — float3 LightDiskLuminance = float3(0.0f, 0.0f, 0.0f);
2347 Ветка препроцессора — #if MATERIAL_SKY_ATMOSPHERE && PROJECT_SUPPORT_SKY_ATMOSPHERE
2348   Если (ResolvedView.RenderingReflectionCaptureMask == 0.0f)
2350     Объявляет — const float3 ViewDir = -Parameters.CameraVector;
2351     Объявляет — float3 PlanetCenterToCameraTranslatedWorld = (ResolvedView.SkyCameraTranslatedWorldOrigin - ResolvedView.SkyPlanetTranslatedWorldCenterAndViewHeight.xyz);
2352     Если (IsOrthoProjection())
2354       Записывает в PlanetCenterToCameraTranslatedWorld значение GetTranslatedWorldCameraPosFromView(Parameters.SvPosition.xy, true) + PlanetCenterToCameraTranslatedWorld
2356     Обновляет PlanetCenterToCameraTranslatedWorld операцией *= с CM_TO_SKY_UNIT
2359     Записывает в LightDiskLuminance значение GetLightDiskLuminance(PlanetCenterToCameraTranslatedWorld, ViewDir, ResolvedView.SkyAtmosphereBottomRadiusKm, ResolvedView.SkyAtmosphereTopRadiusKm, View.TransmittanceLutTexture, View.TransmittanceLutTextureSampler, ResolvedView.AtmosphereLightDirection[LightIndex].xyz, OverrideAtmosphereLightDiscCosHalfApexAngle >= 0.0f ? OverrideAtmosphereLightDiscCosHalfApexAngle : ResolvedView.AtmosphereLightDiscCosHalfApexAngle_PPTrans[LightIndex].x, ResolvedView.AtmosphereLightDiscLuminance[LightIndex].xyz)
2366 Возвращает LightDiskLuminance
```

<a id="sym-924223"></a>

## MaterialExpressionSkyAtmosphereViewLuminance

Shaders/Private/MaterialTemplate.ush, строка 2369 · function

```
float3 MaterialExpressionSkyAtmosphereViewLuminance(FMaterialPixelParameters Parameters,float3 ViewDir)
```

AST · строки 2369–2420

```
2371 Ветка препроцессора — #if MATERIAL_SKY_ATMOSPHERE && PROJECT_SUPPORT_SKY_ATMOSPHERE
2372   Если (ResolvedView.RenderingReflectionCaptureMask == 0.0f && !IsSkyAtmosphereRenderedInMain(ResolvedView.EnvironmentComponentsFlags))
2374     Возвращает float3(0.0f, 0.0f, 0.0f)
2378   Объявляет — float3x3 LocalReferencial = GetSkyViewLutReferential(ResolvedView.SkyViewLutReferential);
2380   Объявляет — float ViewHeight = ResolvedView.SkyPlanetTranslatedWorldCenterAndViewHeight.w;
2381   Если (IsOrthoProjection())
2383     Объявляет — float3 CameraPosition = GetTranslatedWorldCameraPosFromView(Parameters.SvPosition.xy, true);
2384     Обновляет CameraPosition.z операцией += с ViewHeight
2385     Записывает в ViewHeight значение mul(LocalReferencial, CameraPosition).z
2387   Обновляет ViewHeight операцией *= с CM_TO_SKY_UNIT
2390   Объявляет — float3 WorldPosLocal = float3(0.0, 0.0, ViewHeight);
2391   Объявляет — float3 UpVectorLocal = float3(0.0, 0.0, 1.0);
2392   Объявляет — float3 WorldDirLocal = mul(LocalReferencial, ViewDir);
2393   Объявляет — float ViewZenithCosAngle = dot(WorldDirLocal, UpVectorLocal);
2395   Объявляет — float2 Sol = RayIntersectSphere(WorldPosLocal, WorldDirLocal, float4(0.0f, 0.0f, 0.0f, ResolvedView.SkyAtmosphereBottomRadiusKm));
2396   Объявляет — const bool IntersectGround = any(Sol > 0.0f);
2398   Объявляет — float2 SkyViewLutUv;
2399   Вызывает SkyViewLutParamsToUv(IntersectGround, ViewZenithCosAngle, WorldDirLocal, ViewHeight, ResolvedView.SkyAtmosphereBottomRadiusKm, ResolvedView.SkyViewLutSizeAndInvSize, SkyViewLutUv)
2400   Объявляет — float3 SkyAtmosphereViewLuminance = Texture2DSampleLevel(View.SkyViewLutTexture, View.SkyViewLutTextureSampler, SkyViewLutUv, 0.0f).rgb;
2401   Обновляет SkyAtmosphereViewLuminance операцией *= с ResolvedView.SkyAtmosphereSkyLuminanceFactor.rgb
2402   Обновляет SkyAtmosphereViewLuminance операцией *= с ResolvedView.OneOverPreExposure
2404   Если (ResolvedView.RealTimeReflectionCapture == 0.0f)
2406     Записывает в SkyAtmosphereViewLuminance.rgb значение QuantizeFloatColor(SkyAtmosphereViewLuminance.rgb, ResolvedView.SceneColorTextureFormatQuantizationError, Parameters.SvPosition.xy, QUANTIZE_NOISE_INTERLEAVEDGRADIENT)
2409   Ветка препроцессора — #if SUPPORT_PRIMITIVE_ALPHA_HOLDOUT
2410     Если (IsSkyAtmosphereHoldout(View.EnvironmentComponentsFlags) && View.bPrimitiveAlphaHoldoutEnabled)
2412       Записывает в SkyAtmosphereViewLuminance значение 0.0f
2416   Возвращает SkyAtmosphereViewLuminance
2417   Ветка препроцессора — #else
2418     Возвращает float3(0.0f, 0.0f, 0.0f)
```

<a id="sym-924224"></a>

## MaterialExpressionSkyAtmosphereAerialPerspective

Shaders/Private/MaterialTemplate.ush, строка 2422 · function

```
float4 MaterialExpressionSkyAtmosphereAerialPerspective(FMaterialPixelParameters Parameters,float3 TranslatedWorldPosition)
```

AST · строки 2422–2456

```
2424 Ветка препроцессора — #if MATERIAL_SKY_ATMOSPHERE && PROJECT_SUPPORT_SKY_ATMOSPHERE
2425   Объявляет — const float3 SkyTranslatedWorldPosition = TranslatedWorldPosition * CM_TO_SKY_UNIT;
2426   Объявляет — const float3 SkyCameraTranslatedWorldOrigin = ResolvedView.SkyCameraTranslatedWorldOrigin.xyz * CM_TO_SKY_UNIT;
2430   Объявляет — float4 NDCPosition = mul(float4(GetTranslatedWorldPosition(Parameters), 1.0f), ResolvedView.TranslatedWorldToClip);
2432   Объявляет — const float NearFadeOutRangeInvDepthKm = 1.0 / 0.00001f;
2433   Объявляет — float4 AerialPerspective = GetAerialPerspectiveLuminanceTransmittance( ResolvedView.RealTimeReflectionCapture, ResolvedView.SkyAtmosphereCameraAerialPerspectiveVolumeSizeAndInvSize, NDCPosition, SkyTranslatedWorldPosition - SkyCameraTranslatedWorldOrigin, View.CameraAerialPerspectiveVolume, View.CameraAerialPerspectiveVolumeSampler, ResolvedView.SkyAtmosphereCameraAerialPerspectiveVolumeDepthResolutionInv, ResolvedView.SkyAtmosphereCameraAerialPerspectiveVolumeDepthResolution, ResolvedView.SkyAtmosphereAerialPerspectiveStartDepthKm, ResolvedView.SkyAtmosphereCameraAerialPerspectiveVolumeDepthSliceLengthKm, ResolvedView.SkyAtmosphereCameraAerialPerspectiveVolumeDepthSliceLengthKmInv, ResolvedView.OneOverPreExposure, NearFadeOutRangeInvDepthKm);
2445   Ветка препроцессора — #if SUPPORT_PRIMITIVE_ALPHA_HOLDOUT
2446     Если (IsSkyAtmosphereHoldout(View.EnvironmentComponentsFlags) && View.bPrimitiveAlphaHoldoutEnabled)
2448       Записывает в AerialPerspective.rgb значение 0.0f
2452   Возвращает AerialPerspective
2453   Ветка препроцессора — #else
2454     Возвращает float4(0.0f, 0.0f, 0.0f, 1.0f)
```

<a id="sym-924225"></a>

## MaterialExpressionSkyAtmosphereAerialPerspective

Shaders/Private/MaterialTemplate.ush, строка 2458 · function

```
float4 MaterialExpressionSkyAtmosphereAerialPerspective(FMaterialPixelParameters Parameters,FWSVector3 WorldPosition)
```

AST · строки 2458–2462

```
2460 Объявляет — const float3 TranslatedWorldPosition = WSAddDemote(WorldPosition, Parameters.LWCData.PreViewTranslation);
2461 Возвращает MaterialExpressionSkyAtmosphereAerialPerspective(Parameters, TranslatedWorldPosition)
```

<a id="sym-924226"></a>

## MaterialExpressionSkyAtmosphereDistantLightScatteredLuminance

Shaders/Private/MaterialTemplate.ush, строка 2464 · function

```
float3 MaterialExpressionSkyAtmosphereDistantLightScatteredLuminance(FMaterialPixelParameters Parameters)
```

AST · строки 2464–2471

```
2466 Ветка препроцессора — #if MATERIAL_SKY_ATMOSPHERE && PROJECT_SUPPORT_SKY_ATMOSPHERE
2467   Возвращает GetViewDistanceSkyLightColor()
2468   Ветка препроцессора — #else
2469     Возвращает float3(0.0f, 0.0f, 0.0f)
```

<a id="sym-924227"></a>

## MaterialExpressionMainDirectionalLightIlluminance

Shaders/Private/MaterialTemplate.ush, строка 2475 · prototype

```
float3 MaterialExpressionMainDirectionalLightIlluminance()
```

Комментарий исходника

```
Forward declaration for function defined in BasePassCommonFunctions.ush relying on ForwardLightStruct.
This is needed because BasePassCommon.ush is dependent on MaterialTemplate.ush, so it must included after, but those functions needs to know about ForwardLightStruct.
```

<a id="sym-924228"></a>

## MaterialExpressionMainDirectionalLightDirection

Shaders/Private/MaterialTemplate.ush, строка 2476 · prototype

```
float3 MaterialExpressionMainDirectionalLightDirection()
```

Реализация для этой записи пока не установлена.

<a id="sym-924229"></a>

## MaterialExpressionSceneDepthWithoutWater

Shaders/Private/MaterialTemplate.ush, строка 2491 · function

```
float MaterialExpressionSceneDepthWithoutWater(float2 ViewportUV,float FallbackDepth)
```

AST · строки 2491–2532

```
2493 Ветка препроцессора — #if MATERIAL_SHADINGMODEL_SINGLELAYERWATER && !HIT_PROXY_SHADER && !SCENE_TEXTURES_DISABLED && (SINGLE_LAYER_WATER_SHADING_QUALITY != SINGLE_LAYER_WATER_SHADING_QUALITY_MOBILE_WITH_DEPTH_BUFFER)
2495   Ветка препроцессора — #if SHADING_PATH_MOBILE
2496     Ветка препроцессора — #if MOBILE_SINGLELAYERWATER_FALLBACK
2497       Возвращает FallbackDepth
2498       Ветка препроцессора — #else
2499         Объявляет — const float4 SLWBufferBilinearUVMinMax = View.BufferSizeAndInvSize.zwzw * (ResolvedView.ViewRectMinAndSize.xyxy + float4(0.55f, 0.55f, ResolvedView.ViewRectMinAndSize.zw - 0.55f));
2500         Объявляет — const float2 ClampedViewportUV = clamp(ViewportUV, SLWBufferBilinearUVMinMax.xy, SLWBufferBilinearUVMinMax.zw);
2501         Объявляет — float WaterDeviceZ = WaterSampleSceneDepthWithoutWater(MobileBasePass.SceneDepthCopyTexture, MobileBasePass.SceneDepthCopySampler, ClampedViewportUV, View.BufferSizeAndInvSize.xy, View.BufferSizeAndInvSize.zw);
2503     Ветка препроцессора — #else
2504       Объявляет — const float4 SLWRefractionMinMaxUV = GetSingleLayerWaterRefractionUVMinMax(SingleLayerWater.SceneWithoutSingleLayerWaterTextureSize, SingleLayerWater.SceneWithoutSingleLayerWaterInvTextureSize);
2505       Объявляет — const float2 ClampedViewportUV = clamp(ViewportUV, SLWRefractionMinMaxUV.xy, SLWRefractionMinMaxUV.zw);
2506       Объявляет — float WaterDeviceZ = WaterSampleSceneDepthWithoutWater(SingleLayerWater.SceneDepthWithoutSingleLayerWaterTexture, SingleLayerWaterSceneDepthSampler, ClampedViewportUV, SingleLayerWater.SceneWithoutSingleLayerWaterTextureSize, SingleLayerWater.SceneWithoutSingleLayerWaterInvTextureSize);
2509   Возвращает ConvertFromDeviceZ(WaterDeviceZ)
2511   Ветка препроцессора — #elif POST_PROCESS_MATERIAL
2512     Если (bSceneDepthWithoutWaterTextureAvailable)
2514       Объявляет — const float2 ClampedViewportUV = clamp(ViewportUV, SceneWithoutSingleLayerWaterMinMaxUV.xy, SceneWithoutSingleLayerWaterMinMaxUV.zw);
2515       Объявляет — float WaterDeviceZ = WaterSampleSceneDepthWithoutWater(SceneDepthWithoutSingleLayerWaterTexture, SceneDepthWithoutSingleLayerWaterSampler, ClampedViewportUV, SceneWithoutSingleLayerWaterTextureSize, SceneWithoutSingleLayerWaterInvTextureSize);
2517       Возвращает ConvertFromDeviceZ(WaterDeviceZ)
2519     Иначе
2521       Ветка препроцессора — #if SHADING_PATH_DEFERRED
2522         Возвращает CalcSceneDepth(uint2(ViewportUV * View.BufferSizeAndInvSize.xy))
2523         Ветка препроцессора — #elif SHADING_PATH_MOBILE
2524           Возвращает CalcSceneDepth(ViewportUV)
2525           Ветка препроцессора — #else
2526             Возвращает FallbackDepth
2529     Ветка препроцессора — #else
2530       Возвращает FallbackDepth
```

<a id="sym-924230"></a>

## MaterialExpressionCloudSampleAltitude

Shaders/Private/MaterialTemplate.ush, строка 2534 · function

```
float MaterialExpressionCloudSampleAltitude(FMaterialPixelParameters Parameters)
```

AST · строки 2534–2541

```
2536 Ветка препроцессора — #if CLOUD_LAYER_PIXEL_SHADER
2537   Возвращает Parameters.CloudSampleAltitude
2538   Ветка препроцессора — #else
2539     Возвращает 0.0f
```

<a id="sym-924231"></a>

## MaterialExpressionCloudSampleAltitudeInLayer

Shaders/Private/MaterialTemplate.ush, строка 2543 · function

```
float MaterialExpressionCloudSampleAltitudeInLayer(FMaterialPixelParameters Parameters)
```

AST · строки 2543–2550

```
2545 Ветка препроцессора — #if CLOUD_LAYER_PIXEL_SHADER
2546   Возвращает Parameters.CloudSampleAltitudeInLayer
2547   Ветка препроцессора — #else
2548     Возвращает 0.0f
```

<a id="sym-924232"></a>

## MaterialExpressionCloudSampleNormAltitudeInLayer

Shaders/Private/MaterialTemplate.ush, строка 2552 · function

```
float MaterialExpressionCloudSampleNormAltitudeInLayer(FMaterialPixelParameters Parameters)
```

AST · строки 2552–2559

```
2554 Ветка препроцессора — #if CLOUD_LAYER_PIXEL_SHADER
2555   Возвращает Parameters.CloudSampleNormAltitudeInLayer
2556   Ветка препроцессора — #else
2557     Возвращает 0.0f
```

<a id="sym-924233"></a>

## MaterialExpressionVolumeSampleConservativeDensity

Shaders/Private/MaterialTemplate.ush, строка 2561 · function

```
float4 MaterialExpressionVolumeSampleConservativeDensity(FMaterialPixelParameters Parameters)
```

AST · строки 2561–2568

```
2563 Ветка препроцессора — #if CLOUD_LAYER_PIXEL_SHADER
2564   Возвращает Parameters.VolumeSampleConservativeDensity
2565   Ветка препроцессора — #else
2566     Возвращает float4(0.0f, 0.0f, 0.0f, 0.0f)
```

<a id="sym-924234"></a>

## MaterialExpressionVolumeSampleShadowSampleDistance

Shaders/Private/MaterialTemplate.ush, строка 2570 · function

```
float MaterialExpressionVolumeSampleShadowSampleDistance(FMaterialPixelParameters Parameters)
```

AST · строки 2570–2577

```
2572 Ветка препроцессора — #if CLOUD_LAYER_PIXEL_SHADER
2573   Возвращает Parameters.ShadowSampleDistance
2574   Ветка препроцессора — #else
2575     Возвращает 0.0f
```

<a id="sym-924235"></a>

## MaterialExpressionCloudEmptySpaceSkippingSphereCenterWorldPosition

Shaders/Private/MaterialTemplate.ush, строка 2579 · function

```
float3 MaterialExpressionCloudEmptySpaceSkippingSphereCenterWorldPosition(FMaterialPixelParameters Parameters)
```

AST · строки 2579–2586

```
2581 Ветка препроцессора — #if CLOUD_LAYER_PIXEL_SHADER
2582   Возвращает Parameters.CloudEmptySpaceSkippingSphereCenterWorldPosition
2583   Ветка препроцессора — #else
2584     Возвращает 0.0f
```

<a id="sym-924236"></a>

## MaterialExpressionCloudEmptySpaceSkippingSphereRadius

Shaders/Private/MaterialTemplate.ush, строка 2588 · function

```
float MaterialExpressionCloudEmptySpaceSkippingSphereRadius(FMaterialPixelParameters Parameters)
```

AST · строки 2588–2595

```
2590 Ветка препроцессора — #if CLOUD_LAYER_PIXEL_SHADER
2591   Возвращает Parameters.CloudEmptySpaceSkippingSphereRadius
2592   Ветка препроцессора — #else
2593     Возвращает 0.0f
```

<a id="sym-924237"></a>

## GetSkyLightReflectionSupportingBlend

Shaders/Private/MaterialTemplate.ush, строка 2599 · prototype

```
float3 GetSkyLightReflectionSupportingBlend(float3 ReflectionVector,float Roughness,out float OutSkyAverageBrightness)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2608](symbols-0925.md#sym-924239)

<a id="sym-924238"></a>

## GetMobileSkyLightReflection

Shaders/Private/MaterialTemplate.ush, строка 2601 · prototype

```
half3 GetMobileSkyLightReflection(half3 ReflectionVector,half Roughness,half CubemapMaxMip)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2610](symbols-0925.md#sym-924239)

<a id="sym-924239"></a>

## MaterialExpressionSkyLightEnvMapSample

Shaders/Private/MaterialTemplate.ush, строка 2604 · function

```
float3 MaterialExpressionSkyLightEnvMapSample(float3 Direction,float Roughness)
```

AST · строки 2604–2614

```
2606 Ветка препроцессора — #if defined(IS_BASE_PASS) && IS_MOBILE_BASE_PASS==0
2607   Объявляет — float SkyAverageBrightness = 1.0f;
2608   Возвращает GetSkyLightReflectionSupportingBlend(Direction, Roughness, SkyAverageBrightness)
2609   Ветка препроцессора — #elif defined(IS_BASE_PASS) && IS_MOBILE_BASE_PASS==1
2610     Возвращает GetMobileSkyLightReflection(Direction, Roughness, MobileReflectionCapture.Params.y)
2611     Ветка препроцессора — #else
2612       Возвращает 0.0f
```

<a id="sym-924240"></a>

## UnMirror

Shaders/Private/MaterialTemplate.ush, строка 2623 · function

```
MaterialFloat UnMirror(MaterialFloat Coordinate,FMaterialPixelParameters Parameters)
```

AST · строки 2623–2626

```
2625 Возвращает ((Coordinate)*(Parameters.UnMirrored)*0.5+0.5)
```

<a id="sym-924241"></a>

## UnMirrorU

Shaders/Private/MaterialTemplate.ush, строка 2631 · function

```
MaterialFloat2 UnMirrorU(MaterialFloat2 UV,FMaterialPixelParameters Parameters)
```

AST · строки 2631–2634

```
2633 Возвращает MaterialFloat2(UnMirror(UV.x, Parameters), UV.y)
```

<a id="sym-924242"></a>

## UnMirrorV

Shaders/Private/MaterialTemplate.ush, строка 2639 · function

```
MaterialFloat2 UnMirrorV(MaterialFloat2 UV,FMaterialPixelParameters Parameters)
```

AST · строки 2639–2642

```
2641 Возвращает MaterialFloat2(UV.x, UnMirror(UV.y, Parameters))
```

<a id="sym-924243"></a>

## UnMirrorUV

Shaders/Private/MaterialTemplate.ush, строка 2647 · function

```
MaterialFloat2 UnMirrorUV(MaterialFloat2 UV,FMaterialPixelParameters Parameters)
```

AST · строки 2647–2650

```
2649 Возвращает MaterialFloat2(UnMirror(UV.x, Parameters), UnMirror(UV.y, Parameters))
```

<a id="sym-924244"></a>

## GetParticleMacroUV

Shaders/Private/MaterialTemplate.ush, строка 2656 · function

```
MaterialFloat2 GetParticleMacroUV(FMaterialPixelParameters Parameters)
```

AST · строки 2656–2659

```
2658 Возвращает (Parameters.ScreenPosition.xy / Parameters.ScreenPosition.w - Parameters.Particle.MacroUV.xy) * Parameters.Particle.MacroUV.zw + MaterialFloat2(.5, .5)
```

<a id="sym-924245"></a>

## GetMaterialSharedSampler

Shaders/Private/MaterialTemplate.ush, строка 2662 · function

```
SamplerState GetMaterialSharedSampler(SamplerState TextureSampler,SamplerState SharedSampler)
```

AST · строки 2662–2671

```
2664 Ветка препроцессора — #if SUPPORTS_INDEPENDENT_SAMPLERS
2665   Возвращает SharedSampler
2666   Ветка препроцессора — #else
2669     Возвращает TextureSampler
```

<a id="sym-924246"></a>

## ReflectionAboutCustomWorldNormal

Shaders/Private/MaterialTemplate.ush, строка 2674 · function

```
MaterialFloat3 ReflectionAboutCustomWorldNormal(FMaterialPixelParameters Parameters,MaterialFloat3 WorldNormal,bool bNormalizeInputNormal)
```

AST · строки 2674–2682

```
2676 Если (bNormalizeInputNormal)
2678   Записывает в WorldNormal значение normalize(WorldNormal)
2681 Возвращает -Parameters.CameraVector + WorldNormal * dot(WorldNormal, Parameters.CameraVector) * 2.0
```

<a id="sym-924247"></a>

## GetSphericalParticleOpacity

Shaders/Private/MaterialTemplate.ush, строка 2692 · function

```
float GetSphericalParticleOpacity(FMaterialPixelParameters Parameters,float Density)
```

AST с фрагментами · строки 2692–2751

```
2694 Объявляет — float Opacity = 0;
2696 Ветка препроцессора — #if PARTICLE_FACTORY || HAS_PRIMITIVE_UNIFORM_BUFFER
2698   Ветка препроцессора — #if PARTICLE_FACTORY
2700     Объявляет — float3 ParticleTranslatedWorldPosition = Parameters.Particle.TranslatedWorldPositionAndSize.xyz;
2701     Объявляет — float ParticleRadius = max(0.000001f, Parameters.Particle.TranslatedWorldPositionAndSize.w);
2703     Ветка препроцессора — #elif HAS_PRIMITIVE_UNIFORM_BUFFER
2707       Объявляет — float3 ParticleTranslatedWorldPosition = GetObjectTranslatedWorldPosition(Parameters);
2708       Объявляет — float ParticleRadius = max(0.000001f, GetPrimitiveData(Parameters).ObjectRadius);
2713   Объявляет — float RescaledDensity = Density / ParticleRadius;
2716   Объявляет — float DistanceToParticle = length(Parameters.WorldPosition_NoOffsets_CamRelative - ParticleTranslatedWorldPosition);
2718   Объявляет — FLATTEN if (DistanceToParticle < ParticleRadius)
2722   Объявляет — float HemisphericalDistance = sqrt(ParticleRadius * ParticleRadius - DistanceToParticle * DistanceToParticle);
2724   Ветка препроцессора — #if SPHERICAL_OPACITY_FOR_SHADOW_DEPTHS
2726     Объявляет — float DistanceThroughSphere = HemisphericalDistance * 2;
2727     Ветка препроцессора — #else
2729       Объявляет — float NearDistance = Parameters.ScreenPosition.w - HemisphericalDistance;
2730       Объявляет — float FarDistance = Parameters.ScreenPosition.w + HemisphericalDistance;
2732       Объявляет — float SceneDepth = CalcSceneDepth(SvPositionToBufferUV(Parameters.SvPosition));
2733       Записывает в FarDistance значение min(SceneDepth, FarDistance)
2736       Объявляет — float DistanceThroughSphere = FarDistance - NearDistance;
2740   Записывает в Opacity значение saturate(1 - exp2(-RescaledDensity * (1 - DistanceToParticle / ParticleRadius) * DistanceThroughSphere))
2742   Ветка препроцессора — #if !SPHERICAL_OPACITY_FOR_SHADOW_DEPTHS
2744     Записывает в Opacity значение lerp(0, Opacity, saturate((Parameters.ScreenPosition.w - ParticleRadius - ResolvedView.NearPlane) / ParticleRadius))
2750 Возвращает Opacity
```

<a id="sym-924248"></a>

## LWCApplyAddressModeWrap

Shaders/Private/MaterialTemplate.ush, строка 2757 · function

```
float LWCApplyAddressModeWrap(FLWCScalar V)
```

AST · строки 2757–2763

```
2761 Объявляет — const float FracTile = frac(LWCGetTile(V) * UE_LWC_RENDER_TILE_SIZE);
2762 Возвращает FracTile + V.Offset
```

<a id="sym-924249"></a>

## LWCApplyAddressModeMirror

Shaders/Private/MaterialTemplate.ush, строка 2765 · function

```
float LWCApplyAddressModeMirror(FLWCScalar v)
```

Возвращает результат LWCToFloat с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2765–2776

```
2775 Возвращает LWCToFloat(v)
```

<a id="sym-924250"></a>

## LWCApplyAddressModeClamp

Shaders/Private/MaterialTemplate.ush, строка 2778 · function

```
float LWCApplyAddressModeClamp(FLWCScalar v)
```

Возвращает результат LWCToFloat с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2778–2783

```
2782 Возвращает LWCToFloat(v)
```

<a id="sym-924251"></a>

## LWCApplyAddressMode

Shaders/Private/MaterialTemplate.ush, строка 2785 · function

```
float LWCApplyAddressMode(FLWCScalar v,uint AddressMode)
```

AST · строки 2785–2790

```
2787 Если (AddressMode == LWCADDRESSMODE_WRAP)
2787   Возвращает LWCApplyAddressModeWrap(v)
2788 Иначе
2788   Если (AddressMode == LWCADDRESSMODE_MIRROR)
2788     Возвращает LWCApplyAddressModeMirror(v)
2789   Иначе
2789     Возвращает LWCApplyAddressModeClamp(v)
```

<a id="sym-924252"></a>

## LWCApplyAddressMode

Shaders/Private/MaterialTemplate.ush, строка 2791 · function

```
float2 LWCApplyAddressMode(FLWCVector2 UV,uint AddressX,uint AddressY)
```

AST · строки 2791–2794

```
2793 Возвращает float2(LWCApplyAddressMode(LWCGetX(UV), AddressX), LWCApplyAddressMode(LWCGetY(UV), AddressY))
```

<a id="sym-924253"></a>

## LWCApplyAddressMode

Shaders/Private/MaterialTemplate.ush, строка 2795 · function

```
float3 LWCApplyAddressMode(FLWCVector3 UV,uint AddressX,uint AddressY,uint AddressZ)
```

AST · строки 2795–2798

```
2797 Возвращает float3(LWCApplyAddressMode(LWCGetX(UV), AddressX), LWCApplyAddressMode(LWCGetY(UV), AddressY), LWCApplyAddressMode(LWCGetZ(UV), AddressZ))
```

<a id="sym-924254"></a>

## DFApplyAddressModeWrap

Shaders/Private/MaterialTemplate.ush, строка 2801 · function

```
float DFApplyAddressModeWrap(FDFScalar V)
```

AST · строки 2801–2807

```
2805 Объявляет — const float Divisor = 0x1000;
2806 Возвращает DFFmodByPow2Demote(V, Divisor)
```

<a id="sym-924255"></a>

## DFApplyAddressModeMirror

Shaders/Private/MaterialTemplate.ush, строка 2809 · function

```
float DFApplyAddressModeMirror(FDFScalar V)
```

AST · строки 2809–2821

```
2817 Объявляет — float a = DFFracDemote(DFDivideByPow2(V, 2));
2818 Объявляет — float b = 2.0 * a;
2819 Объявляет — float c = 2.0 * (1.0 - a);
2820 Возвращает min(b, c)
```

<a id="sym-924256"></a>

## DFApplyAddressModeClamp

Shaders/Private/MaterialTemplate.ush, строка 2823 · function

```
float DFApplyAddressModeClamp(FDFScalar V)
```

Возвращает результат DFDemote с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2823–2828

```
2827 Возвращает DFDemote(V)
```

<a id="sym-924257"></a>

## DFApplyAddressMode

Shaders/Private/MaterialTemplate.ush, строка 2830 · function

```
float DFApplyAddressMode(FDFScalar v,uint AddressMode)
```

AST · строки 2830–2835

```
2832 Если (AddressMode == LWCADDRESSMODE_WRAP)
2832   Возвращает DFApplyAddressModeWrap(v)
2833 Иначе
2833   Если (AddressMode == LWCADDRESSMODE_MIRROR)
2833     Возвращает DFApplyAddressModeMirror(v)
2834   Иначе
2834     Возвращает DFApplyAddressModeClamp(v)
```

<a id="sym-924258"></a>

## DFApplyAddressMode

Shaders/Private/MaterialTemplate.ush, строка 2836 · function

```
float2 DFApplyAddressMode(FDFVector2 UV,uint AddressX,uint AddressY)
```

AST · строки 2836–2839

```
2838 Возвращает float2(DFApplyAddressMode(DFGetX(UV), AddressX), DFApplyAddressMode(DFGetY(UV), AddressY))
```

<a id="sym-924259"></a>

## DFApplyAddressMode

Shaders/Private/MaterialTemplate.ush, строка 2840 · function

```
float3 DFApplyAddressMode(FDFVector3 UV,uint AddressX,uint AddressY,uint AddressZ)
```

AST · строки 2840–2843

```
2842 Возвращает float3(DFApplyAddressMode(DFGetX(UV), AddressX), DFApplyAddressMode(DFGetY(UV), AddressY), DFApplyAddressMode(DFGetZ(UV), AddressZ))
```

<a id="sym-924260"></a>

## RotateScaleOffsetTexCoords

Shaders/Private/MaterialTemplate.ush, строка 2851 · function

```
float2 RotateScaleOffsetTexCoords(float2 InTexCoords,float4 InRotationScale,float2 InOffset)
```

AST · строки 2851–2854

```
2853 Возвращает float2(dot(InTexCoords, InRotationScale.xy), dot(InTexCoords, InRotationScale.zw)) + InOffset
```

<a id="sym-924261"></a>

## RotateScaleOffsetTexCoords

Shaders/Private/MaterialTemplate.ush, строка 2856 · function

```
FWSVector2 RotateScaleOffsetTexCoords(FWSVector2 InTexCoords,float4 InRotationScale,float2 InOffset)
```

AST · строки 2856–2859

```
2858 Возвращает WSAdd(MakeWSVector(WSDot(InTexCoords, InRotationScale.xy), WSDot(InTexCoords, InRotationScale.zw)), InOffset)
```

<a id="sym-924262"></a>

## GetSpeedTreeVertexOffsetInner

Shaders/Private/MaterialTemplate.ush, строка 2864 · function

```
float3 GetSpeedTreeVertexOffsetInner(FMaterialVertexParameters Parameters,int GeometryType,int WindType,int LODType,float BillboardThreshold,bool bExtraBend,float3 ExtraBend,FSpeedTreeData STData)
```

AST · строки 2864–3029

```
2866 Ветка препроцессора — #if !VF_SUPPORTS_SPEEDTREE_WIND
2867   Возвращает 0
2868   Ветка препроцессора — #else
2869     Ветка препроцессора — #if (NUM_MATERIAL_TEXCOORDS_VERTEX < 6) || IS_MESHPARTICLE_FACTORY
2870       Возвращает float4(0,0,0)
2873     Ветка препроцессора — #if USE_INSTANCING || USE_INSTANCE_CULLING
2874       Объявляет — float3x3 LocalToWorld = DFToFloat3x3(Parameters.InstanceLocalToWorld);
2875       Объявляет — float3 LocalPosition = Parameters.PositionInstanceSpace;
2878       Если (Parameters.PerInstanceParams.y < 1.f)
2880         Возвращает float3(0,0,0)
2882       Ветка препроцессора — #else
2883         Объявляет — float3x3 LocalToWorld = DFToFloat3x3(GetPrimitiveData(Parameters).LocalToWorld);
2884         Объявляет — float3 LocalPosition = WSMultiplyDemote(GetWorldPosition(Parameters), Parameters.LWCData.WorldToLocal);
2887     Объявляет — FWSVector3 TreePos = GetObjectWorldPosition(Parameters);
2890     Объявляет — float LodInterp = 1.0;
2891     Ветка препроцессора — #if !USE_INSTANCING || !USE_DITHERED_LOD_TRANSITION
2892       Если (LODType == SPEEDTREE_LOD_TYPE_SMOOTH)
2894         Объявляет — const float Dist = length(WSSubtractDemote(TreePos, DFToWS(ResolvedView.WorldCameraOrigin)));
2895         Объявляет — const float ScreenMultiple = 0.5 * max(ResolvedView.ViewToClip[0][0], ResolvedView.ViewToClip[1][1]);
2896         Объявляет — const float ScreenRadius = 2.0 * ScreenMultiple * GetPrimitiveData(Parameters).ObjectRadius / max(1.0, Dist);
2897         Записывает в LodInterp значение saturate((ScreenRadius - SpeedTreeLODInfo.x) / SpeedTreeLODInfo.z)
2900     Объявляет — float3 TreePosOffset = WSHackToFloat(WSDivideByPow2(TreePos, 1024));
2903     Объявляет — float TreeScale = length(mul(float3(0,0,1), LocalToWorld));
2910     Объявляет — float3 OriginalPosition = LocalPosition;
2911     Записывает в OriginalPosition значение mul(OriginalPosition, LocalToWorld) / TreeScale
2913     Объявляет — float3 FinalPosition = OriginalPosition;
2915     Если (GeometryType == SPEEDTREE_GEOMETRY_TYPE_BILLBOARD)
2917       Если (BillboardThreshold < 1.0)
2921         Объявляет — float3 LocalView2D = normalize(float3(ResolvedView.ViewForward.xy, 0));
2922         Объявляет — float3 LocalNormal2D = normalize(float3(Parameters.TangentToWorld[2].xy, 0));
2923         Если (dot(LocalView2D, LocalNormal2D) > (-1.0 + BillboardThreshold * 0.25))
2925           Записывает в FinalPosition значение float3(0,0,0)
2929     Иначе
2932       Объявляет — float3 Normal = Parameters.TangentToWorld[2];
2935       Если (GeometryType == SPEEDTREE_GEOMETRY_TYPE_BRANCH || GeometryType == SPEEDTREE_GEOMETRY_TYPE_FROND)
2938         Ветка препроцессора — #if !USE_INSTANCING
2939           Если (LODType == SPEEDTREE_LOD_TYPE_SMOOTH)
2941             Объявляет — float3 LODPos = float3(Parameters.TexCoords[3].x, Parameters.TexCoords[3].y, Parameters.TexCoords[4].x);
2942             Записывает в LODPos значение mul(LODPos, LocalToWorld) / TreeScale
2943             Записывает в FinalPosition значение lerp(LODPos, FinalPosition, LodInterp)
2948         Если (GeometryType == SPEEDTREE_GEOMETRY_TYPE_FROND && WindType == SPEEDTREE_WIND_TYPE_PALM)
2950           Объявляет — float2 TexCoords = Parameters.TexCoords[0];
2951           Объявляет — float4 WindExtra = float4(Parameters.TexCoords[5].x, Parameters.TexCoords[5].y, Parameters.TexCoords[6].x, 0.0);
2952           Записывает в FinalPosition значение RippleFrond(STData, FinalPosition, Normal, TexCoords.x, TexCoords.y, WindExtra.x, WindExtra.y, WindExtra.z)
2957       Если (GeometryType == SPEEDTREE_GEOMETRY_TYPE_FACINGLEAF || (GeometryType == SPEEDTREE_GEOMETRY_TYPE_LEAF && (LODType == SPEEDTREE_LOD_TYPE_SMOOTH || (WindType > SPEEDTREE_WIND_TYPE_FASTEST && WindType != SPEEDTREE_WIND_TYPE_PALM))))
2962         Объявляет — float3 Anchor = float3(Parameters.TexCoords[4].y, Parameters.TexCoords[5].x, Parameters.TexCoords[5].y);
2965         Если (GeometryType == SPEEDTREE_GEOMETRY_TYPE_FACINGLEAF)
2968           Записывает в FinalPosition значение LocalPosition - Anchor
2969           Записывает в FinalPosition значение FinalPosition.x * ResolvedView.ViewRight + FinalPosition.y * ResolvedView.ViewUp + FinalPosition.z * ResolvedView.ViewForward
2974         Записывает в Anchor значение (mul(Anchor, LocalToWorld)) / TreeScale
2976         Если (GeometryType == SPEEDTREE_GEOMETRY_TYPE_LEAF)
2978           Обновляет FinalPosition операцией -= с Anchor
2982         Ветка препроцессора — #if !USE_INSTANCING
2983           Если (LODType == SPEEDTREE_LOD_TYPE_SMOOTH)
2985             Если (GeometryType == SPEEDTREE_GEOMETRY_TYPE_LEAF)
2987               Объявляет — float3 LODPos = float3(Parameters.TexCoords[3].x, Parameters.TexCoords[3].y, Parameters.TexCoords[4].x);
2988               Записывает в LODPos значение mul(LODPos, LocalToWorld) / TreeScale - Anchor
2989               Записывает в FinalPosition значение lerp(LODPos, FinalPosition, LodInterp)
2991             Иначе
2993               Объявляет — float LODScalar = Parameters.TexCoords[3].x;
2994               Обновляет FinalPosition операцией *= с lerp(LODScalar, 1.0, LodInterp)
3000         Если (WindType > SPEEDTREE_WIND_TYPE_FASTEST && WindType != SPEEDTREE_WIND_TYPE_PALM)
3002           Объявляет — float4 WindExtra = float4(Parameters.TexCoords[6].x, Parameters.TexCoords[6].y, Parameters.TexCoords[7].x, Parameters.TexCoords[7].y);
3003           Объявляет — float LeafWindTrigOffset = Anchor.x + Anchor.y;
3004           Записывает в FinalPosition значение LeafWind(STData, WindExtra.w > 0.0, FinalPosition, Normal, WindExtra.x, float3(0,0,0), WindExtra.y, WindExtra.z, LeafWindTrigOffset, WindType)
3008         Обновляет FinalPosition операцией += с Anchor
3011       Если (WindType > SPEEDTREE_WIND_TYPE_FAST)
3014         Объявляет — float2 VertBranchWind = Parameters.TexCoords[2];
3015         Записывает в FinalPosition значение BranchWind(STData, FinalPosition, TreePosOffset, float4(VertBranchWind, 0, 0), WindType)
3020     Объявляет — bool bHasGlobal = (WindType != SPEEDTREE_WIND_TYPE_NONE);
3021     Если (bExtraBend || bHasGlobal)
3023       Записывает в FinalPosition значение GlobalWind(STData, FinalPosition, TreePosOffset, true, bHasGlobal, bExtraBend, ExtraBend)
3027     Возвращает (FinalPosition - OriginalPosition) * TreeScale
```

<a id="sym-924263"></a>

## GetSpeedTreeVertexOffset

Shaders/Private/MaterialTemplate.ush, строка 3032 · function

```
float3 GetSpeedTreeVertexOffset(FMaterialVertexParameters Parameters,int GeometryType,int WindType,int LODType,float BillboardThreshold,bool bUsePreviousFrame,bool bExtraBend,float3 ExtraBend)
```

AST · строки 3032–3039

```
3034 Если (bUsePreviousFrame)
3036   Возвращает GetSpeedTreeVertexOffsetInner(Parameters, GeometryType, WindType, LODType, BillboardThreshold, bExtraBend, ExtraBend, GetPreviousSpeedTreeData())
3038 Возвращает GetSpeedTreeVertexOffsetInner(Parameters, GeometryType, WindType, LODType, BillboardThreshold, bExtraBend, ExtraBend, GetCurrentSpeedTreeData())
```

<a id="sym-924264"></a>

## GetSpeedTreeVertexOffset

Shaders/Private/MaterialTemplate.ush, строка 3041 · function

```
float3 GetSpeedTreeVertexOffset(FMaterialVertexParameters Parameters,int GeometryType,int WindType,int LODType,float BillboardThreshold,bool bExtraBend,float3 ExtraBend)
```

AST · строки 3041–3044

```
3043 Возвращает GetSpeedTreeVertexOffsetInner(Parameters, GeometryType, WindType, LODType, BillboardThreshold, bExtraBend, ExtraBend, GetCurrentSpeedTreeData())
```

<a id="sym-924265"></a>

## GetPrevSpeedTreeVertexOffset

Shaders/Private/MaterialTemplate.ush, строка 3046 · function

```
float3 GetPrevSpeedTreeVertexOffset(FMaterialVertexParameters Parameters,int GeometryType,int WindType,int LODType,float BillboardThreshold,bool bExtraBend,float3 ExtraBend)
```

AST · строки 3046–3049

```
3048 Возвращает GetSpeedTreeVertexOffsetInner(Parameters, GeometryType, WindType, LODType, BillboardThreshold, bExtraBend, ExtraBend, GetPreviousSpeedTreeData())
```

<a id="sym-924266"></a>

## GetLightmapUVs

Shaders/Private/MaterialTemplate.ush, строка 3053 · function

```
MaterialFloat2 GetLightmapUVs(FMaterialPixelParameters Parameters)
```

AST · строки 3053–3060

```
3055 Ветка препроцессора — #if LIGHTMAP_UV_ACCESS
3056   Возвращает Parameters.LightmapUVs
3057   Ветка препроцессора — #else
3058     Возвращает MaterialFloat2(0,0)
```

<a id="sym-924267"></a>

## GetLightmapUVs_DDX

Shaders/Private/MaterialTemplate.ush, строка 3062 · function

```
MaterialFloat2 GetLightmapUVs_DDX(FMaterialPixelParameters Parameters)
```

AST · строки 3062–3069

```
3064 Ветка препроцессора — #if LIGHTMAP_UV_ACCESS
3065   Возвращает Parameters.LightmapUVs_DDX
3066   Ветка препроцессора — #else
3067     Возвращает MaterialFloat2(0, 0)
```

<a id="sym-924268"></a>

## GetLightmapUVs_DDY

Shaders/Private/MaterialTemplate.ush, строка 3071 · function

```
MaterialFloat2 GetLightmapUVs_DDY(FMaterialPixelParameters Parameters)
```

AST · строки 3071–3078

```
3073 Ветка препроцессора — #if LIGHTMAP_UV_ACCESS
3074   Возвращает Parameters.LightmapUVs_DDY
3075   Ветка препроцессора — #else
3076     Возвращает MaterialFloat2(0, 0)
```

<a id="sym-924269"></a>

## MobileSceneTextureLookup

Shaders/Private/MaterialTemplate.ush, строка 3095 · function

```
MaterialFloat4 MobileSceneTextureLookup(inout FMaterialPixelParameters Parameters,int SceneTextureId,float2 UV)
```

AST · строки 3095–3205

```
3097 Ветка препроцессора — #if SCENE_TEXTURES_DISABLED
3099   Выбор ветви — switch(SceneTextureId)
3101     Ветка PPI_SceneDepth
3102     Ветка PPI_CustomDepth
3103       Возвращает ConvertFromDeviceZ(0.0f)
3104     Ветка PPI_MaterialAO
3105     Ветка PPI_CustomStencil
3106       Возвращает 1.0f
3107     Ветка default
3108       Возвращает 0.0f
3110   Ветка препроцессора — #else
3112     Ветка препроцессора — #ifdef POST_PROCESS_PROPAGATE_ALPHA_INPUT
3113       Объявляет — static float PropagatedAlpha = 0.0f;
3116     Объявляет — const float2 PixelPos = UV * View.BufferSizeAndInvSize.xy;
3117     Объявляет — FGBufferData GBuffer = MobileFetchAndDecodeGBuffer(UV, PixelPos, GetViewId(Parameters));
3119     Выбор ветви — switch(SceneTextureId)
3122       Ветка PPI_SceneDepth
3123         Возвращает GBuffer.Depth
3124       Ветка PPI_DiffuseColor
3125         Возвращает MaterialFloat4(GBuffer.DiffuseColor, 0)
3126       Ветка PPI_SpecularColor
3127         Возвращает MaterialFloat4(GBuffer.SpecularColor, 0)
3128       Ветка PPI_SubsurfaceColor
3129         Возвращает IsSubsurfaceModel(GBuffer.ShadingModelID) ? MaterialFloat4( ExtractSubsurfaceColor(GBuffer), GBuffer.CustomData.a ) : GBuffer.CustomData
3130       Ветка PPI_BaseColor
3131         Возвращает MaterialFloat4(GBuffer.BaseColor, 0)
3132       Ветка PPI_Specular
3133         Возвращает GBuffer.Specular
3134       Ветка PPI_Metallic
3135         Возвращает GBuffer.Metallic
3136       Ветка PPI_WorldNormal
3137         Возвращает MaterialFloat4(GBuffer.WorldNormal, 0)
3138       Ветка PPI_SeparateTranslucency
3139         Возвращает MaterialFloat4(1, 1, 1, 1)
3140       Ветка PPI_Opacity
3141         Возвращает GBuffer.CustomData.a
3142       Ветка PPI_Roughness
3143         Возвращает GBuffer.Roughness
3144       Ветка PPI_MaterialAO
3145         Возвращает GBuffer.GBufferAO
3146       Ветка PPI_CustomDepth
3147         Возвращает GBuffer.CustomDepth
3148       Ветка препроцессора — #if POST_PROCESS_MATERIAL
3149         Ветка PPI_PostProcessInput0
3151           Объявляет — MaterialFloat4 Input0 = Texture2DSample(PostProcessInput_0_Texture, PostProcessInput_0_SharedSampler, UV);
3152           Ветка препроцессора — #if POST_PROCESS_MATERIAL_BEFORE_TONEMAP && METAL_ES3_1_PROFILE
3155             Если (bMetalMSAAHDRDecode)
3157               Записывает в Input0.rgb значение Input0.rgb * rcp(Input0.r*(-0.299) + Input0.g*(-0.587) + Input0.b*(-0.114) + 1.0)
3160           Ветка препроцессора — #ifdef POST_PROCESS_PROPAGATE_ALPHA_INPUT
3164             Если (POST_PROCESS_PROPAGATE_ALPHA_INPUT == PPI_PostProcessInput0)
3166               Записывает в PropagatedAlpha значение Input0.a
3169           Возвращает Input0
3172         Операция — #define RETURN_MOBILE_POST_PROCESS_INPUT_SAMPLE(Index) \ return Texture2DSample(PostProcessInput_##Index##_Texture, PostProcessInput_##Index##_SharedSampler, UV)
3175         Ветка PPI_PostProcessInput1
3175           Вызывает RETURN_MOBILE_POST_PROCESS_INPUT_SAMPLE(1)
3176         Ветка PPI_PostProcessInput2
3176           Вызывает RETURN_MOBILE_POST_PROCESS_INPUT_SAMPLE(2)
3177         Ветка PPI_PostProcessInput3
3177           Вызывает RETURN_MOBILE_POST_PROCESS_INPUT_SAMPLE(3)
3178         Ветка PPI_PostProcessInput4
3178           Вызывает RETURN_MOBILE_POST_PROCESS_INPUT_SAMPLE(4)
3181       Ветка PPI_DecalMask
3182         Возвращает 0
3183       Ветка PPI_ShadingModelColor
3184         Возвращает MaterialFloat4(GetShadingModelColor(GBuffer.ShadingModelID), 1)
3185       Ветка PPI_ShadingModelID
3186         Возвращает MaterialFloat4(GBuffer.ShadingModelID, 0, 0, 0)
3187       Ветка PPI_AmbientOcclusion
3188         Возвращает 1
3189       Ветка PPI_CustomStencil
3190         Возвращает GBuffer.CustomStencil
3191       Ветка PPI_StoredBaseColor
3192         Возвращает MaterialFloat4(GBuffer.StoredBaseColor, 0)
3193       Ветка PPI_StoredSpecular
3194         Возвращает MaterialFloat4(GBuffer.StoredSpecular.rrr, 0)
3195       Ветка PPI_WorldTangent
3196         Возвращает MaterialFloat4(GBuffer.WorldTangent, 0)
3197       Ветка препроцессора — #ifdef POST_PROCESS_PROPAGATE_ALPHA_INPUT
3198         Ветка PPI_PropagatedAlpha
3199           Возвращает MaterialFloat4(PropagatedAlpha, 0, 0, 0)
3201       Ветка default
3202         Возвращает MaterialFloat4(0, 0, 0, 0)
```

<a id="sym-924270"></a>

## PostProcessVelocityLookup

Shaders/Private/MaterialTemplate.ush, строка 3213 · function

```
float2 PostProcessVelocityLookup(float Depth,float2 UV)
```

AST · строки 3213–3233

```
3215 Объявляет — float4 EncodedVelocity = Texture2DSampleLevel(SceneTexturesStruct.GBufferVelocityTexture, SceneTexturesStruct_GBufferVelocityTextureSampler, UV, 0);
3217 Объявляет — float2 Velocity;
3218 Если ( EncodedVelocity.x > 0.0 )
3220   Записывает в Velocity значение DecodeVelocityFromTexture(EncodedVelocity).xy
3222 Иначе
3224   Объявляет — float2 ViewportUV = BufferUVToViewportUV(UV);
3225   Объявляет — float2 ScreenPos = ViewportUVToScreenPos(ViewportUV);
3226   Объявляет — float4 ThisClip = float4( ScreenPos, Depth, 1 );
3227   Объявляет — float4 PrevClip = mul( ThisClip, View.ClipToPrevClip );
3228   Объявляет — float2 PrevScreen = PrevClip.xy / PrevClip.w;
3229   Записывает в Velocity значение ScreenPos - PrevScreen
3232 Возвращает Velocity
```

<a id="sym-924271"></a>

## SceneTextureLookup

Shaders/Private/MaterialTemplate.ush, строка 3237 · function

```
float4 SceneTextureLookup(float2 UV,int SceneTextureIndex,bool bFiltered)
```

AST с фрагментами · строки 3237–3425

```
3239 Ветка препроцессора — #if SCENE_TEXTURES_DISABLED
3242   Выбор ветви — switch(SceneTextureIndex)
3244     Ветка PPI_SceneDepth
3245     Ветка PPI_CustomDepth
3246       Возвращает ConvertFromDeviceZ(0.0f)
3247     Ветка PPI_MaterialAO
3248     Ветка PPI_CustomStencil
3249       Возвращает 1.0f
3250     Ветка default
3251       Возвращает 0.0f
3254   Ветка препроцессора — #elif MATERIAL_SHADINGMODEL_SINGLELAYERWATER && !HIT_PROXY_SHADER
3256     Если (SceneTextureIndex == PPI_CustomDepth)
3258       Объявляет — MaterialFloat Depth = ConvertFromDeviceZ(Texture2DSample(SingleLayerWater.CustomDepthTexture, SingleLayerWater.CustomDepthSampler, UV).r);
3259       Возвращает MaterialFloat4(Depth.rrr, 0.f)
3261     Иначе
3261       Если (SceneTextureIndex == PPI_CustomStencil)
3263         Объявляет — MaterialFloat Stencil = SingleLayerWater.CustomStencilTexture.Load(int3(UV * View.BufferSizeAndInvSize.xy, 0))
3263         Операция — STENCIL_COMPONENT_SWIZZLE
3264         Возвращает MaterialFloat4(Stencil, Stencil, Stencil, 0.f)
3267     Ветка препроцессора — #else // SCENE_TEXTURES_DISABLED
3269       Ветка препроцессора — #if MATERIAL_DOMAIN_SURFACE && MATERIALBLENDING_ANY_TRANSLUCENT
3271         Объявляет — const uint2 PixelPos = uint2(UV * View.BufferSizeAndInvSize.xy * View.BufferToSceneTextureScale.xy);
3272         Ветка препроцессора — #else
3273           Объявляет — const uint2 PixelPos = uint2(UV * View.BufferSizeAndInvSize.xy);
3276       Ветка препроцессора — #ifdef POST_PROCESS_PROPAGATE_ALPHA_INPUT
3283         Объявляет — static float PropagatedAlpha = 0.0f;
3298         Операция — #define RETURN_POST_PROCESS_INPUT_SAMPLE(Index) { \ float4 Result = Texture2DSample(PostProcessInput_##Index##_Texture, bFiltered ? PostProcessInput_BilinearSampler : PostProcessInput_##Index##_SharedSampler, UV); \ static bool bFirstRead = true; \ if (bFirstRead && !(POST_PROCESS_USED_SCENE_TEXTURES & (1u << (Index + PPI_PostProcessInput0)) & ~(1u<<PPI_PostProcessInput0)) && POST_PROCESS_PROPAGATE_ALPHA_INPUT == PPI_PostProcessInput##Index) \ { PropagatedAlpha = Result.a; } \ bFirstRead = false; \ return Result; \ }
3307         Ветка препроцессора — #else
3308           Операция — #define RETURN_POST_PROCESS_INPUT_SAMPLE(Index) \ return Texture2DSample(PostProcessInput_##Index##_Texture, bFiltered ? PostProcessInput_BilinearSampler : PostProcessInput_##Index##_SharedSampler, UV)
3313       Выбор ветви — switch (SceneTextureIndex)
3315         Ветка PPI_SceneColor
3315           Возвращает float4(CalcSceneColor(UV), 0)
3316         Ветка PPI_SceneDepth
3316           Возвращает CalcSceneDepth(UV)
3317         Ветка PPI_SeparateTranslucency
3317           Возвращает float4(1, 1, 1, 1)
3318         Ветка PPI_CustomDepth
3318           Возвращает CalcSceneCustomDepth(UV)
3319         Ветка препроцессора — #if POST_PROCESS_MATERIAL
3320           Ветка PPI_PostProcessInput0
3320             Вызывает RETURN_POST_PROCESS_INPUT_SAMPLE(0)
3321           Ветка PPI_PostProcessInput1
3321             Вызывает RETURN_POST_PROCESS_INPUT_SAMPLE(1)
3322           Ветка PPI_PostProcessInput2
3322             Вызывает RETURN_POST_PROCESS_INPUT_SAMPLE(2)
3323           Ветка PPI_PostProcessInput3
3323             Вызывает RETURN_POST_PROCESS_INPUT_SAMPLE(3)
3324           Ветка PPI_PostProcessInput4
3324             Вызывает RETURN_POST_PROCESS_INPUT_SAMPLE(4)
3326         Ветка PPI_DecalMask
3326           Возвращает 0
3327         Ветка PPI_AmbientOcclusion
3327           Возвращает CalcSceneAO(UV)
3328         Ветка PPI_CustomStencil
3328           Возвращает CalcSceneCustomStencil(PixelPos)
3329         Ветка препроцессора — #if POST_PROCESS_MATERIAL
3330           Ветка PPI_Velocity
3330             Возвращает float4(PostProcessVelocityLookup(ConvertToDeviceZ(CalcSceneDepth(UV)), UV), 0, 0)
3332         Ветка препроцессора — #ifdef POST_PROCESS_PROPAGATE_ALPHA_INPUT
3333           Ветка PPI_PropagatedAlpha
3333             Возвращает float4(PropagatedAlpha, 0, 0, 0)
3339       Ветка препроцессора — #if SUBSTRATE_ENABLED && !SHADING_PATH_MOBILE && IS_DBUFFER_DECAL
3343         Выбор ветви — switch (SceneTextureIndex)
3345           Ветка PPI_DiffuseColor
3345             Возвращает 0.0f
3346           Ветка PPI_SpecularColor
3346             Возвращает 0.0f
3347           Ветка PPI_SubsurfaceColor
3347             Возвращает 0.0f
3348           Ветка PPI_BaseColor
3348             Возвращает 0.0f
3349           Ветка PPI_Specular
3349             Возвращает 0.0f
3350           Ветка PPI_Metallic
3350             Возвращает 0.0f
3351           Ветка PPI_WorldNormal
3351             Возвращает GetDBufferReprojectedWorldNormal(UV)
3352           Ветка PPI_Opacity
3352             Возвращает 1.0f
3353           Ветка PPI_Roughness
3353             Возвращает 0.0f
3354           Ветка PPI_MaterialAO
3354             Возвращает 0.0f
3355           Ветка PPI_ShadingModelColor
3355             Возвращает 0.0f
3356           Ветка PPI_ShadingModelID
3356             Возвращает 0.0f
3357           Ветка PPI_StoredBaseColor
3357             Возвращает 0.0f
3358           Ветка PPI_StoredSpecular
3358             Возвращает 0.0f
3359           Ветка PPI_WorldTangent
3359             Возвращает 0.0f
3360           Ветка PPI_Anisotropy
3360             Возвращает 0.0f
3361           Ветка PPI_IsFirstPerson
3361             Возвращает 0.0f
3364         Ветка препроцессора — #elif SUBSTRATE_ENABLED && (SUBSTRATE_GBUFFER_FORMAT==0 || SUBSTRATE_GBUFFER_FORMAT==1) && !SHADING_PATH_MOBILE // Not on mobile that is not using dbuffer decal but the legacy GBuffer blending.
3366           Ветка препроцессора — #if !SUBSTRATE_OPAQUE_DEFERRED || ALLOW_SUBSTRATE_PUBLIC_ACCESS // Prevents opaque material to sample the Gbuffer.
3367             Объявляет — FSubstrateGBuffer SubstrateGBuffer = SubstratePublic_GetSubstrateGBufferFromFirstBSDF(PixelPos, false/*bGetNormalizedNormal*/);
3368             Выбор ветви — switch (SceneTextureIndex)
3371               Ветка PPI_DiffuseColor
3371                 Возвращает float4(SubstrateGBuffer.DiffuseColor, 0)
3372               Ветка PPI_SpecularColor
3372                 Возвращает float4(SubstrateGBuffer.SpecularColor, 0)
3373               Ветка PPI_SubsurfaceColor
3373                 Возвращает float4(SubstrateGBuffer.SubsurfaceColor, 0)
3374               Ветка PPI_BaseColor
3374                 Возвращает float4(SubstrateGBuffer.BaseColor, 0)
3375               Ветка PPI_Specular
3375                 Возвращает SubstrateGBuffer.Specular
3376               Ветка PPI_Metallic
3376                 Возвращает SubstrateGBuffer.Metallic
3377               Ветка PPI_WorldNormal
3377                 Возвращает float4(SubstrateGBuffer.WorldNormal, 0)
3378               Ветка PPI_Opacity
3378                 Возвращает SubstrateGBuffer.Opacity
3379               Ветка PPI_Roughness
3379                 Возвращает SubstrateGBuffer.Roughness
3380               Ветка PPI_MaterialAO
3380                 Возвращает SubstrateGBuffer.MaterialAO
3381               Ветка PPI_ShadingModelColor
3381                 Возвращает float4(SubstrateGBuffer.ShadingModelColor, 1)
3382               Ветка PPI_ShadingModelID
3382                 Возвращает float4(SubstrateGBuffer.ShadingModelID, 0, 0, 0)
3383               Ветка PPI_StoredBaseColor
3383                 Возвращает float4(SubstrateGBuffer.StoredBaseColor, 0)
3384               Ветка PPI_StoredSpecular
3384                 Возвращает float4(SubstrateGBuffer.StoredSpecular.rrr, 0)
3385               Ветка PPI_WorldTangent
3385                 Возвращает float4(SubstrateGBuffer.WorldTangent, 0)
3386               Ветка PPI_Anisotropy
3386                 Возвращает SubstrateGBuffer.Anisotropy
3387               Ветка PPI_IsFirstPerson
3387                 Возвращает SubstrateGBuffer.bIsFirstPerson ? 1.0f : 0.0f
3391           Ветка препроцессора — #else // SUBSTRATE_ENABLED
3393             Объявляет — FScreenSpaceData ScreenSpaceData = GetScreenSpaceData(UV, false/*bGetNormalizedNormal*/);
3394             Выбор ветви — switch (SceneTextureIndex)
3397               Ветка PPI_DiffuseColor
3397                 Возвращает float4(ScreenSpaceData.GBuffer.DiffuseColor, 0)
3398               Ветка PPI_SpecularColor
3398                 Возвращает float4(ScreenSpaceData.GBuffer.SpecularColor, 0)
3399               Ветка PPI_SubsurfaceColor
3399                 Возвращает IsSubsurfaceModel(ScreenSpaceData.GBuffer.ShadingModelID) ? float4(ExtractSubsurfaceColor(ScreenSpaceData.GBuffer), ScreenSpaceData.GBuffer.CustomData.a) : ScreenSpaceData.GBuffer.CustomData
3400               Ветка PPI_BaseColor
3400                 Возвращает float4(ScreenSpaceData.GBuffer.BaseColor, 0)
3401               Ветка PPI_Specular
3401                 Возвращает ScreenSpaceData.GBuffer.Specular
3402               Ветка PPI_Metallic
3402                 Возвращает ScreenSpaceData.GBuffer.Metallic
3403               Ветка препроцессора — #if IS_DBUFFER_DECAL
3404                 Ветка PPI_WorldNormal
3404                   Возвращает GetDBufferReprojectedWorldNormal(UV)
3405                 Ветка препроцессора — #else
3406                   Ветка PPI_WorldNormal
3406                     Возвращает float4(ScreenSpaceData.GBuffer.WorldNormal, 0)
3408               Ветка PPI_Opacity
3408                 Возвращает ScreenSpaceData.GBuffer.CustomData.a
3409               Ветка PPI_Roughness
3409                 Возвращает ScreenSpaceData.GBuffer.Roughness
3410               Ветка PPI_MaterialAO
3410                 Возвращает ScreenSpaceData.GBuffer.GBufferAO
3411               Ветка PPI_ShadingModelColor
3411                 Возвращает float4(GetShadingModelColor(ScreenSpaceData.GBuffer.ShadingModelID), 1)
3412               Ветка PPI_ShadingModelID
3412                 Возвращает float4(ScreenSpaceData.GBuffer.ShadingModelID, 0, 0, 0)
3413               Ветка PPI_StoredBaseColor
3413                 Возвращает float4(ScreenSpaceData.GBuffer.StoredBaseColor, 0)
3414               Ветка PPI_StoredSpecular
3414                 Возвращает float4(ScreenSpaceData.GBuffer.StoredSpecular.rrr, 0)
3415               Ветка PPI_WorldTangent
3415                 Возвращает float4(ScreenSpaceData.GBuffer.WorldTangent, 0)
3416               Ветка PPI_Anisotropy
3416                 Возвращает ScreenSpaceData.GBuffer.Anisotropy
3417               Ветка PPI_IsFirstPerson
3417                 Возвращает IsFirstPerson(ScreenSpaceData.GBuffer) ? 1.0f : 0.0f
3424 Возвращает float4(0, 0, 0, 0)
```

<a id="sym-924272"></a>

## SceneTextureFetchFunc

Shaders/Private/MaterialTemplate.ush, строка 3437 · function

```
float4 SceneTextureFetchFunc(FMaterialPixelParameters Parameters,int SceneTextureIndex,float2 PixelOffset)
```

AST · строки 3437–3449

```
3439 Ветка препроцессора — #if SCENE_TEXTURES_DISABLED || !POST_PROCESS_MATERIAL
3440   Возвращает float4(0,0,0,0)
3441   Ветка препроцессора — #else
3442     Объявляет — float2 UV = ClampSceneTextureUV(GetDefaultSceneTextureUV(Parameters, SceneTextureIndex) + GetSceneTextureBufferSize(SceneTextureIndex).zw * PixelOffset, SceneTextureIndex);
3443     Ветка препроцессора — #if SHADING_PATH_MOBILE
3444       Возвращает MobileSceneTextureLookup(Parameters, SceneTextureIndex, UV)
3445       Ветка препроцессора — #else
3446         Возвращает SceneTextureLookup(UV, SceneTextureIndex, true)
```

<a id="sym-924273"></a>

## SceneTextureFetchFunc

Shaders/Private/MaterialTemplate.ush, строка 3451 · function

```
float4 SceneTextureFetchFunc(FMaterialPixelParameters Parameters,int SceneTextureIndex,float PixelOffsetX,float PixelOffsetY)
```

AST · строки 3451–3454

```
3453 Возвращает SceneTextureFetchFunc(Parameters, SceneTextureIndex, float2(PixelOffsetX, PixelOffsetY))
```

<a id="sym-924274"></a>

## SceneTextureLookupCommon

Shaders/Private/MaterialTemplate.ush, строка 3456 · function

```
float4 SceneTextureLookupCommon(FMaterialPixelParameters Parameters,float2 UV,int SceneTextureIndex,bool bFiltered)
```

AST · строки 3456–3463

```
3458 Ветка препроцессора — #if SHADING_PATH_MOBILE
3459   Возвращает MobileSceneTextureLookup(Parameters, SceneTextureIndex, UV)
3460   Ветка препроцессора — #else
3461     Возвращает SceneTextureLookup(UV, SceneTextureIndex, bFiltered)
```

<a id="sym-924275"></a>

## SceneTextureLookup

Shaders/Private/MaterialTemplate.ush, строка 3466 · function

```
float4 SceneTextureLookup(FMaterialPixelParameters Parameters,float2 UV,int SceneTextureIndex,bool bFiltered)
```

AST · строки 3466–3480

```
3468 Ветка препроцессора — #if SHADING_PATH_MOBILE
3469   Объявляет — float4 Lookup = MobileSceneTextureLookup(Parameters, SceneTextureIndex, UV);
3470   Ветка препроцессора — #else
3471     Объявляет — float4 Lookup = SceneTextureLookup(UV, SceneTextureIndex, bFiltered);
3473 Ветка препроцессора — #if POST_PROCESS_MATERIAL && POST_PROCESS_MATERIAL_BEFORE_TONEMAP && !POST_PROCESS_DISABLE_PRE_EXPOSURE_SCALE
3474   Если (SceneTextureIndex >= PPI_PostProcessInput0 && SceneTextureIndex <= PPI_PostProcessInput6)
3476     Обновляет Lookup.xyz операцией *= с View.OneOverPreExposure
3479 Возвращает Lookup
```

<a id="sym-924276"></a>

## DecodeSceneColorAndAlpharForMaterialNode

Shaders/Private/MaterialTemplate.ush, строка 3486 · function

```
float4 DecodeSceneColorAndAlpharForMaterialNode(float2 ScreenUV)
```

AST · строки 3486–3501

```
3488 Ветка препроцессора — #if !defined(SceneColorCopyTexture)
3490   Возвращает float4(0.0f, 0.0f, 0.0f, 0.0f)
3491   Ветка препроцессора — #else
3492     Объявляет — float4 EncodedSceneColor = Texture2DSample(SceneColorCopyTexture, SceneColorCopySampler, ScreenUV);
3495     Объявляет — float3 SampledColor = pow(EncodedSceneColor.rgb, 4) * 10;
3497     Обновляет SampledColor операцией *= с View.OneOverPreExposure.xxx
3499     Возвращает float4(SampledColor, EncodedSceneColor.a)
```

<a id="sym-924277"></a>

## DecodeSceneColorForMaterialNode

Shaders/Private/MaterialTemplate.ush, строка 3504 · function

```
float3 DecodeSceneColorForMaterialNode(float2 ScreenUV)
```

AST · строки 3504–3507

```
3506 Возвращает DecodeSceneColorAndAlpharForMaterialNode(ScreenUV).rgb
```

<a id="sym-924278"></a>

## MaterialExpressionDBufferTextureLookup

Shaders/Private/MaterialTemplate.ush, строка 3511 · function

```
float4 MaterialExpressionDBufferTextureLookup(FMaterialPixelParameters Parameters,float2 BufferUV,int DBufferTextureIndex)
```

AST · строки 3511–3538

```
3513 Если ((GetPrimitiveData(Parameters).Flags & PRIMITIVE_SCENE_DATA_FLAG_DECAL_RECEIVER) != 0 && View.ShowDecalsMask > 0)
3515   Объявляет — uint2 PixelPos = uint2(BufferUV * View.BufferSizeAndInvSize.xy);
3516   Объявляет — uint ValidDBufferTargetMask = GetDBufferTargetMask(PixelPos) & (1u << DBufferTextureIndex);
3517   Ветка препроцессора — #if SUBSTRATE_ENABLED
3518     Объявляет — const FSubstrateDBuffer DBufferData = SubstrateGetDBufferData(BufferUV, ValidDBufferTargetMask);
3519     Выбор ветви — switch (DBufferTextureIndex)
3522       Ветка 0
3522         Возвращает float4(DBufferData.BaseColor, DBufferData.OneMinusCoverage_BaseColor)
3523       Ветка 1
3523         Возвращает float4(DBufferData.WorldNormal, DBufferData.OneMinusCoverage_WorldNormal)
3524       Ветка 2
3524         Возвращает float4(DBufferData.Roughness, DBufferData.Metallic, DBufferData.Specular, DBufferData.OneMinusCoverage_Roughness)
3526     Ветка препроцессора — #else
3527       Объявляет — FDBufferData DBufferData = GetDBufferData(BufferUV, ValidDBufferTargetMask);
3528       Выбор ветви — switch (DBufferTextureIndex)
3530         Ветка 0
3530           Возвращает float4(DBufferData.PreMulColor, DBufferData.ColorOpacity)
3531         Ветка 1
3531           Возвращает float4(DBufferData.PreMulWorldNormal, DBufferData.NormalOpacity)
3532         Ветка 2
3532           Возвращает float4(DBufferData.PreMulRoughness, DBufferData.PreMulMetallic, DBufferData.PreMulSpecular, DBufferData.RoughnessOpacity)
3537 Возвращает float4(0, 0, 0, 1)
```

<a id="sym-924279"></a>

## GetDefaultPathTracingBufferTextureUV

Shaders/Private/MaterialTemplate.ush, строка 3541 · function

```
MaterialFloat2 GetDefaultPathTracingBufferTextureUV(FMaterialPixelParameters Parameters,const uint PathTracingBufferTextureIndex)
```

AST · строки 3541–3555

```
3543 Объявляет — float2 ViewportUV = GetViewportUV(Parameters);
3544 Ветка препроцессора — #if POST_PROCESS_MATERIAL && SHADING_PATH_DEFERRED && MATERIAL_PATH_TRACING_BUFFER_READ && PATH_TRACING_POST_PROCESS_MATERIAL
3545   Выбор ветви — switch (PathTracingBufferTextureIndex)
3547     Ветка 0
3547       Возвращает ViewportUV * PathTracingPostProcessInput_0_UVViewportSize + PathTracingPostProcessInput_0_UVViewportMin
3548     Ветка 1
3548       Возвращает ViewportUV * PathTracingPostProcessInput_1_UVViewportSize + PathTracingPostProcessInput_1_UVViewportMin
3549     Ветка 2
3549       Возвращает ViewportUV * PathTracingPostProcessInput_2_UVViewportSize + PathTracingPostProcessInput_2_UVViewportMin
3550     Ветка 3
3550       Возвращает ViewportUV * PathTracingPostProcessInput_3_UVViewportSize + PathTracingPostProcessInput_3_UVViewportMin
3551     Ветка 4
3551       Возвращает ViewportUV * PathTracingPostProcessInput_4_UVViewportSize + PathTracingPostProcessInput_4_UVViewportMin
3554 Возвращает ViewportUV
```

<a id="sym-924280"></a>

## MaterialExpressionPathTracingBufferTextureLookup

Shaders/Private/MaterialTemplate.ush, строка 3557 · function

```
float4 MaterialExpressionPathTracingBufferTextureLookup(FMaterialPixelParameters Parameters,float2 BufferUV,int PathTracingBufferTextureIndex)
```

AST · строки 3557–3570

```
3559 Ветка препроцессора — #if POST_PROCESS_MATERIAL && SHADING_PATH_DEFERRED && MATERIAL_PATH_TRACING_BUFFER_READ && PATH_TRACING_POST_PROCESS_MATERIAL
3560   Выбор ветви — switch (PathTracingBufferTextureIndex)
3562     Ветка 0
3562       Возвращает Texture2DSample(PathTracingPostProcessInput_0_Texture, PathTracingPostProcessInput_0_Sampler, BufferUV)
3563     Ветка 1
3563       Возвращает Texture2DSample(PathTracingPostProcessInput_1_Texture, PathTracingPostProcessInput_1_Sampler, BufferUV)
3564     Ветка 2
3564       Возвращает Texture2DSample(PathTracingPostProcessInput_2_Texture, PathTracingPostProcessInput_2_Sampler, BufferUV)
3565     Ветка 3
3565       Возвращает Texture2DSample(PathTracingPostProcessInput_3_Texture, PathTracingPostProcessInput_3_Sampler, BufferUV)
3566     Ветка 4
3566       Возвращает Texture2DSample(PathTracingPostProcessInput_4_Texture, PathTracingPostProcessInput_4_Sampler, BufferUV)
3569 Возвращает float4(1, 0, 0, 1)
```

<a id="sym-924281"></a>

## NeuralTextureOutput

Shaders/Private/MaterialTemplate.ush, строка 3572 · function

```
float4 NeuralTextureOutput(FMaterialPixelParameters Parameters,float2 ViewportUV)
```

AST · строки 3572–3583

```
3574 Ветка препроцессора — #if POST_PROCESS_MATERIAL && SHADING_PATH_DEFERRED && MATERIAL_NEURAL_POST_PROCESS
3576   Объявляет — float2 BufferUV = ViewportUV * PostProcessInput_0_UVViewportSize + PostProcessInput_0_UVViewportMin;
3577   Объявляет — float4 TextureValue = Texture2DSampleLevel(NeuralTexture, PostProcessInput_BilinearSampler, BufferUV, 0);
3578   Возвращает TextureValue
3579   Ветка препроцессора — #else
3580     Возвращает float4(0.0f, 0.0f, 0.0f, 1.0f)
```

<a id="sym-924282"></a>

## NeuralBufferOutput

Shaders/Private/MaterialTemplate.ush, строка 3585 · function

```
float4 NeuralBufferOutput(FMaterialPixelParameters Parameters,float4 BufferIndices)
```

AST · строки 3585–3601

```
3587 Ветка препроцессора — #if POST_PROCESS_MATERIAL && SHADING_PATH_DEFERRED && MATERIAL_NEURAL_POST_PROCESS
3589   Объявляет — float3 TextureValue = 0;
3591   Объявляет — int Batch = (int)BufferIndices.x;
3592   Объявляет — int StartChannel = (int)BufferIndices.y;
3593   Объявляет — float2 BufferWH = BufferIndices.zw;
3595   Вызывает ReadFromNeuralBuffer(Batch, StartChannel, BufferWH, TextureValue)
3597   Возвращает float4(TextureValue, 1.0f)
3598   Ветка препроцессора — #else
3599     Возвращает float4(0.0f, 0.0f, 0.0f, 1.0f)
```

<a id="sym-924283"></a>

## DebugTextureCommon

Shaders/Private/MaterialTemplate.ush, строка 3641 · function

```
SHADER_POP_WARNINGS_STATE MaterialFloat4 DebugTextureCommon(const int Mode,float2 UV,MaterialFloat2 DDX,MaterialFloat2 DDY,MaterialFloat Scale)
```

AST · строки 3641–3670

```
3643 Объявляет — const float DerivScale = View.GeneralPurposeTweak2 * 100.0f;
3644 Если (Mode == 2)
3646   Возвращает MaterialFloat4(UV, 0.0f, 0.0f)
3648 Иначе
3648   Если (Mode == 3)
3650     Возвращает MaterialFloat4(DDX * DerivScale + 0.5f, 0.0f, 0.0f)
3652   Иначе
3652     Если (Mode == 4)
3654       Объявляет — const float2 FiniteDDX = ddx(UV) * Scale;
3655       Возвращает MaterialFloat4(FiniteDDX * DerivScale + 0.5f, 0.0f, 0.0f)
3657     Иначе
3657       Если (Mode == 5)
3659         Возвращает MaterialFloat4(DDY * DerivScale + 0.5f, 0.0f, 0.0f)
3661       Иначе
3661         Если (Mode == 6)
3663           Объявляет — const float2 FiniteDDY = ddy(UV) * Scale;
3664           Возвращает MaterialFloat4(FiniteDDY * DerivScale + 0.5f, 0.0f, 0.0f)
3666         Иначе
3668           Возвращает MaterialFloat4(0.0f, 0.0f, 0.0f, 0.0f)
```

<a id="sym-924284"></a>

## DebugTexture2DSampleGrad

Shaders/Private/MaterialTemplate.ush, строка 3672 · function

```
MaterialFloat4 DebugTexture2DSampleGrad(Texture2D Tex,SamplerState Sampler,float2 UV,MaterialFloat2 DDX,MaterialFloat2 DDY,MaterialFloat Scale)
```

AST · строки 3672–3679

```
3674 Объявляет — const int Mode = round(View.GeneralPurposeTweak);
3675 Если (Mode > 1)
3676   Возвращает DebugTextureCommon(Mode, UV, DDX, DDY, Scale)
3677 Иначе
3678   Возвращает Tex.SampleGrad(Sampler, UV, DDX, DDY)
```

<a id="sym-924285"></a>

## DebugTextureVirtualSample

Shaders/Private/MaterialTemplate.ush, строка 3682 · function

```
MaterialFloat4 DebugTextureVirtualSample(Texture2D Physical,SamplerState PhysicalSampler,VTPageTableResult PageTableResult,uint LayerIndex,VTUniform Uniform,MaterialFloat Scale)
```

AST · строки 3682–3692

```
3687 Объявляет — const int Mode = round(View.GeneralPurposeTweak);
3688 Если (Mode > 1)
3689   Возвращает DebugTextureCommon(Mode, PageTableResult.UV, PageTableResult.dUVdx, PageTableResult.dUVdy, Scale)
3690 Иначе
3691   Возвращает TextureVirtualSample(Physical, PhysicalSampler, PageTableResult, LayerIndex, Uniform)
```

<a id="sym-924286"></a>

## DebugTextureVirtualSampleLevel

Shaders/Private/MaterialTemplate.ush, строка 3693 · function

```
MaterialFloat4 DebugTextureVirtualSampleLevel(Texture2D Physical,SamplerState PhysicalSampler,VTPageTableResult PageTableResult,uint LayerIndex,VTUniform Uniform,MaterialFloat Scale)
```

AST · строки 3693–3703

```
3698 Объявляет — const int Mode = round(View.GeneralPurposeTweak);
3699 Если (Mode > 1)
3700   Возвращает MaterialFloat4(0.0f, 0.0f, 0.0f, 0.0f)
3701 Иначе
3702   Возвращает TextureVirtualSampleLevel(Physical, PhysicalSampler, PageTableResult, LayerIndex, Uniform)
```

<a id="sym-924287"></a>

## GetMaterialNormalRaw

Shaders/Private/MaterialTemplate.ush, строка 3708 · function

```
half3 GetMaterialNormalRaw(FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 3708–3711

```
3710 Возвращает PixelMaterialInputs.Normal
```

<a id="sym-924288"></a>

## GetMaterialNormal

Shaders/Private/MaterialTemplate.ush, строка 3713 · function

```
half3 GetMaterialNormal(FMaterialPixelParameters Parameters,FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 3713–3733

```
3715 Объявляет — half3 RetNormal;
3717 Записывает в RetNormal значение GetMaterialNormalRaw(PixelMaterialInputs)
3719 Ветка препроцессора — #if (USE_EDITOR_SHADERS && !ES3_1_PROFILE) || MOBILE_EMULATION
3722   Объявляет — half3 OverrideNormal = ResolvedView.NormalOverrideParameter.xyz;
3724   Ветка препроцессора — #if !MATERIAL_TANGENTSPACENORMAL
3725     Записывает в OverrideNormal значение Parameters.TangentToWorld[2] * (1 - ResolvedView.NormalOverrideParameter.w)
3728   Записывает в RetNormal значение RetNormal * ResolvedView.NormalOverrideParameter.w + OverrideNormal
3732 Возвращает RetNormal
```

<a id="sym-924289"></a>

## GetMaterialTangentRaw

Shaders/Private/MaterialTemplate.ush, строка 3735 · function

```
half3 GetMaterialTangentRaw(FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 3735–3738

```
3737 Возвращает PixelMaterialInputs.Tangent
```

<a id="sym-924290"></a>

## GetMaterialTangent

Shaders/Private/MaterialTemplate.ush, строка 3740 · function

```
half3 GetMaterialTangent(FPixelMaterialInputs PixelMaterialInputs)
```

Возвращает результат GetMaterialTangentRaw с аргументами PixelMaterialInputs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3740–3743

```
3742 Возвращает GetMaterialTangentRaw(PixelMaterialInputs)
```

<a id="sym-924291"></a>

## GetMaterialEmissiveRaw

Shaders/Private/MaterialTemplate.ush, строка 3745 · function

```
half3 GetMaterialEmissiveRaw(FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 3745–3748

```
3747 Возвращает PixelMaterialInputs.EmissiveColor
```

<a id="sym-924292"></a>

## GetMaterialEmissive

Shaders/Private/MaterialTemplate.ush, строка 3750 · function

```
half3 GetMaterialEmissive(FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 3750–3757

```
3752 Объявляет — half3 EmissiveColor = GetMaterialEmissiveRaw(PixelMaterialInputs);
3753 Ветка препроцессора — #if !MATERIAL_ALLOW_NEGATIVE_EMISSIVECOLOR
3754   Записывает в EmissiveColor значение max(EmissiveColor, 0.0f)
3756 Возвращает EmissiveColor
```

<a id="sym-924293"></a>

## GetMaterialEmissiveForCS

Shaders/Private/MaterialTemplate.ush, строка 3759 · function

```
half3 GetMaterialEmissiveForCS(FMaterialPixelParameters Parameters)
```

AST с фрагментами · строки 3759–3765

```
3761 Объявляет — SHADER_PUSH_WARNINGS_STATE SHADER_DISABLE_WARNINGS %{get_material_emissive_for_cs};
3764 Операция — SHADER_POP_WARNINGS_STATE
```

<a id="sym-924294"></a>

## GetMaterialShadingModel

Shaders/Private/MaterialTemplate.ush, строка 3768 · function

```
uint GetMaterialShadingModel(FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 3768–3771

```
3770 Возвращает PixelMaterialInputs.ShadingModel
```

<a id="sym-924295"></a>

## GetMaterialBaseColorRaw

Shaders/Private/MaterialTemplate.ush, строка 3773 · function

```
half3 GetMaterialBaseColorRaw(FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 3773–3776

```
3775 Возвращает PixelMaterialInputs.BaseColor
```

<a id="sym-924296"></a>

## GetMaterialBaseColor

Shaders/Private/MaterialTemplate.ush, строка 3778 · function

```
half3 GetMaterialBaseColor(FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 3778–3781

```
3780 Возвращает saturate(GetMaterialBaseColorRaw(PixelMaterialInputs))
```

<a id="sym-924297"></a>

## GetMaterialMetallicRaw

Shaders/Private/MaterialTemplate.ush, строка 3783 · function

```
half GetMaterialMetallicRaw(FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 3783–3786

```
3785 Возвращает PixelMaterialInputs.Metallic
```

<a id="sym-924298"></a>

## GetMaterialMetallic

Shaders/Private/MaterialTemplate.ush, строка 3788 · function

```
half GetMaterialMetallic(FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 3788–3791

```
3790 Возвращает saturate(GetMaterialMetallicRaw(PixelMaterialInputs))
```

<a id="sym-924299"></a>

## GetMaterialSpecularRaw

Shaders/Private/MaterialTemplate.ush, строка 3793 · function

```
half GetMaterialSpecularRaw(FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 3793–3796

```
3795 Возвращает PixelMaterialInputs.Specular
```

<a id="sym-924300"></a>

## GetMaterialSpecular

Shaders/Private/MaterialTemplate.ush, строка 3798 · function

```
half GetMaterialSpecular(FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 3798–3801

```
3800 Возвращает saturate(GetMaterialSpecularRaw(PixelMaterialInputs))
```

<a id="sym-924301"></a>

## GetMaterialRoughnessRaw

Shaders/Private/MaterialTemplate.ush, строка 3803 · function

```
half GetMaterialRoughnessRaw(FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 3803–3806

```
3805 Возвращает PixelMaterialInputs.Roughness
```

<a id="sym-924302"></a>

## GetMaterialRoughness

Shaders/Private/MaterialTemplate.ush, строка 3808 · function

```
half GetMaterialRoughness(FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 3808–3823

```
3810 Ветка препроцессора — #if MATERIAL_FULLY_ROUGH
3811   Возвращает 1
3813 Объявляет — half Roughness = saturate(GetMaterialRoughnessRaw(PixelMaterialInputs));
3815 Ветка препроцессора — #if (USE_EDITOR_SHADERS && !ES3_1_PROFILE) || MOBILE_EMULATION
3818   Записывает в Roughness значение Roughness * ResolvedView.RoughnessOverrideParameter.y + ResolvedView.RoughnessOverrideParameter.x
3822 Возвращает Roughness
```

<a id="sym-924303"></a>

## GetMaterialAnisotropyRaw

Shaders/Private/MaterialTemplate.ush, строка 3825 · function

```
half GetMaterialAnisotropyRaw(FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 3825–3828

```
3827 Возвращает PixelMaterialInputs.Anisotropy
```

<a id="sym-924304"></a>

## GetMaterialAnisotropy

Shaders/Private/MaterialTemplate.ush, строка 3830 · function

```
half GetMaterialAnisotropy(FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 3830–3833

```
3832 Возвращает clamp(GetMaterialAnisotropyRaw(PixelMaterialInputs), -1.0f, 1.0f)
```

<a id="sym-924305"></a>

## GetMaterialTranslucencyDirectionalLightingIntensity

Shaders/Private/MaterialTemplate.ush, строка 3838 · function

```
SHADER_PUSH_WARNINGS_STATE SHADER_DISABLE_WARNINGS half GetMaterialTranslucencyDirectionalLightingIntensity()
```

AST с фрагментами · строки 3838–3841

```
3840 Фрагмент с неоднозначным синтаксисом — %{get_material_translucency_directional_lighting_intensity}
3840 Операция — ;
```

<a id="sym-924306"></a>

## GetMaterialTranslucentShadowDensityScale

Shaders/Private/MaterialTemplate.ush, строка 3843 · function

```
half GetMaterialTranslucentShadowDensityScale()
```

AST с фрагментами · строки 3843–3846

```
3845 Фрагмент с неоднозначным синтаксисом — %{get_material_translucent_shadow_density_scale}
3845 Операция — ;
```

<a id="sym-924307"></a>

## GetMaterialTranslucentSelfShadowDensityScale

Shaders/Private/MaterialTemplate.ush, строка 3848 · function

```
half GetMaterialTranslucentSelfShadowDensityScale()
```

AST с фрагментами · строки 3848–3851

```
3850 Фрагмент с неоднозначным синтаксисом — %{get_material_translucent_self_shadow_density_scale}
3850 Операция — ;
```

<a id="sym-924308"></a>

## GetMaterialTranslucentSelfShadowSecondDensityScale

Shaders/Private/MaterialTemplate.ush, строка 3853 · function

```
half GetMaterialTranslucentSelfShadowSecondDensityScale()
```

AST с фрагментами · строки 3853–3856

```
3855 Фрагмент с неоднозначным синтаксисом — %{get_material_translucent_self_shadow_second_density_scale}
3855 Операция — ;
```

<a id="sym-924309"></a>

## GetMaterialTranslucentSelfShadowSecondOpacity

Shaders/Private/MaterialTemplate.ush, строка 3858 · function

```
half GetMaterialTranslucentSelfShadowSecondOpacity()
```

AST с фрагментами · строки 3858–3861

```
3860 Фрагмент с неоднозначным синтаксисом — %{get_material_translucent_self_shadow_second_opacity}
3860 Операция — ;
```

<a id="sym-924310"></a>

## GetMaterialTranslucentBackscatteringExponent

Shaders/Private/MaterialTemplate.ush, строка 3863 · function

```
half GetMaterialTranslucentBackscatteringExponent()
```

AST с фрагментами · строки 3863–3866

```
3865 Фрагмент с неоднозначным синтаксисом — %{get_material_translucent_backscattering_exponent}
3865 Операция — ;
```

<a id="sym-924311"></a>

## GetMaterialTranslucentMultipleScatteringExtinction

Shaders/Private/MaterialTemplate.ush, строка 3868 · function

```
half3 GetMaterialTranslucentMultipleScatteringExtinction()
```

AST с фрагментами · строки 3868–3871

```
3870 Фрагмент с неоднозначным синтаксисом — %{get_material_translucent_multiple_scattering_extinction}
3870 Операция — ;
```

<a id="sym-924312"></a>

## GetMaterialOpacityMaskClipValue

Shaders/Private/MaterialTemplate.ush, строка 3875 · function

```
half GetMaterialOpacityMaskClipValue()
```

AST с фрагментами · строки 3875–3878

```
3877 Фрагмент с неоднозначным синтаксисом — %{get_material_opacity_mask_clip_value}
3877 Операция — ;
```

<a id="sym-924313"></a>

## GetMaterialDisplacement

Shaders/Private/MaterialTemplate.ush, строка 3885 · function

```
SHADER_POP_WARNINGS_STATE float GetMaterialDisplacement(FPixelMaterialInputs PixelMaterialInputs)
```

Возвращает результат saturate с аргументами PixelMaterialInputs.Displacement. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3885–3888

```
3887 Возвращает saturate(PixelMaterialInputs.Displacement)
```

<a id="sym-924314"></a>

## GetMaterialOpacityRaw

Shaders/Private/MaterialTemplate.ush, строка 3894 · function

```
half GetMaterialOpacityRaw(FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 3894–3897

```
3896 Возвращает PixelMaterialInputs.Opacity
```

<a id="sym-924315"></a>

## GetMaterialMaskInputRaw

Shaders/Private/MaterialTemplate.ush, строка 3902 · function

```
half GetMaterialMaskInputRaw(FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 3902–3905

```
3904 Возвращает PixelMaterialInputs.OpacityMask
```

<a id="sym-924316"></a>

## GetMaterialMask

Shaders/Private/MaterialTemplate.ush, строка 3909 · function

```
half GetMaterialMask(FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 3909–3912

```
3911 Возвращает GetMaterialMaskInputRaw(PixelMaterialInputs) - GetMaterialOpacityMaskClipValue()
```

<a id="sym-924317"></a>

## GetMaterialOpacity

Shaders/Private/MaterialTemplate.ush, строка 3916 · function

```
half GetMaterialOpacity(FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 3916–3920

```
3919 Возвращает saturate(GetMaterialOpacityRaw(PixelMaterialInputs))
```

<a id="sym-924318"></a>

## GetMaterialMaskedOpacity

Shaders/Private/MaterialTemplate.ush, строка 3923 · function

```
half GetMaterialMaskedOpacity(FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 3923–3926

```
3925 Возвращает GetMaterialOpacity(PixelMaterialInputs) - GetMaterialOpacityMaskClipValue()
```

<a id="sym-924319"></a>

## IsFirstPerson_FromFlags

Shaders/Private/MaterialTemplate.ush, строка 3929 · function

```
bool IsFirstPerson_FromFlags(uint Flags)
```

AST · строки 3929–3936

```
3931 Ветка препроцессора — #if SUPPORT_FIRST_PERSON_RENDERING
3932   Возвращает (Flags & PRIMITIVE_SCENE_DATA_FLAG_IS_FIRST_PERSON) != 0
3933   Ветка препроцессора — #else
3934     Возвращает false
```

<a id="sym-924320"></a>

## IsFirstPerson

Shaders/Private/MaterialTemplate.ush, строка 3938 · function

```
bool IsFirstPerson(FMaterialVertexParameters Parameters)
```

AST · строки 3938–3941

```
3940 Возвращает IsFirstPerson_FromFlags(GetPrimitiveData(Parameters).Flags)
```

<a id="sym-924321"></a>

## IsFirstPerson

Shaders/Private/MaterialTemplate.ush, строка 3943 · function

```
bool IsFirstPerson(FMaterialPixelParameters Parameters)
```

AST · строки 3943–3946

```
3945 Возвращает IsFirstPerson_FromFlags(GetPrimitiveData(Parameters).Flags)
```

<a id="sym-924322"></a>

## TransformToFirstPerson

Shaders/Private/MaterialTemplate.ush, строка 3948 · function

```
float3 TransformToFirstPerson(float3 TranslatedWorldPosition,float FirstPersonInterpolationAlpha)
```

AST · строки 3948–3957

```
3950 Ветка препроцессора — #if SUPPORT_FIRST_PERSON_RENDERING
3951   Объявляет — const float3 FirstPersonPosition = mul(TranslatedWorldPosition, (float3x3)ResolvedView.FirstPersonTransform);
3952   Объявляет — const float3 InterpolatedPosition = lerp(TranslatedWorldPosition, FirstPersonPosition, FirstPersonInterpolationAlpha);
3953   Возвращает InterpolatedPosition
3954   Ветка препроцессора — #else
3955     Возвращает TranslatedWorldPosition
```

<a id="sym-924323"></a>

## TransformToPreviousFirstPerson

Shaders/Private/MaterialTemplate.ush, строка 3959 · function

```
float3 TransformToPreviousFirstPerson(float3 TranslatedWorldPosition,float FirstPersonInterpolationAlpha)
```

AST · строки 3959–3968

```
3961 Ветка препроцессора — #if SUPPORT_FIRST_PERSON_RENDERING
3962   Объявляет — const float3 FirstPersonPosition = mul(TranslatedWorldPosition, (float3x3)ResolvedView.PrevFirstPersonTransform);
3963   Объявляет — const float3 InterpolatedPosition = lerp(TranslatedWorldPosition, FirstPersonPosition, FirstPersonInterpolationAlpha);
3964   Возвращает InterpolatedPosition
3965   Ветка препроцессора — #else
3966     Возвращает TranslatedWorldPosition
```

<a id="sym-924324"></a>

## GetMaterialFirstPersonInterpolationAlpha

Shaders/Private/MaterialTemplate.ush, строка 3970 · function

```
float GetMaterialFirstPersonInterpolationAlpha(FMaterialVertexParameters Parameters)
```

AST · строки 3970–3977

```
3972 Ветка препроцессора — #if SUPPORT_FIRST_PERSON_RENDERING && HAVE_GetFirstPersonOutput0
3973   Возвращает saturate(GetFirstPersonOutput0(Parameters))
3974   Ветка препроцессора — #else
3975     Возвращает 1.0f
```

<a id="sym-924325"></a>

## GetMaterialPreviousFirstPersonInterpolationAlpha

Shaders/Private/MaterialTemplate.ush, строка 3979 · function

```
float GetMaterialPreviousFirstPersonInterpolationAlpha(FMaterialVertexParameters Parameters)
```

AST · строки 3979–3986

```
3981 Ветка препроцессора — #if SUPPORT_FIRST_PERSON_RENDERING && HAVE_GetFirstPersonOutput0Prev
3982   Возвращает saturate(GetFirstPersonOutput0Prev(Parameters))
3983   Ветка препроцессора — #else
3984     Возвращает 1.0f
```

<a id="sym-924326"></a>

## ApplyMaterialFirstPersonTransform

Shaders/Private/MaterialTemplate.ush, строка 3988 · function

```
void ApplyMaterialFirstPersonTransform(FMaterialVertexParameters Parameters,inout float3 WorldPositionWithWPO)
```

AST · строки 3988–3999

```
3990 Ветка препроцессора — #if SUPPORT_FIRST_PERSON_RENDERING
3991   Вложенное определение — BRANCH
```

<a id="sym-924327"></a>

## ApplyMaterialPreviousFirstPersonTransform

Shaders/Private/MaterialTemplate.ush, строка 4001 · function

```
void ApplyMaterialPreviousFirstPersonTransform(FMaterialVertexParameters Parameters,inout float3 PreviousWorldPositionWithWPO)
```

AST · строки 4001–4012

```
4003 Ветка препроцессора — #if SUPPORT_FIRST_PERSON_RENDERING
4004   Вложенное определение — BRANCH
```

<a id="sym-924328"></a>

## ShouldEnableWorldPositionOffset

Shaders/Private/MaterialTemplate.ush, строка 4014 · function

```
bool ShouldEnableWorldPositionOffset(FMaterialVertexParameters Parameters)
```

AST · строки 4014–4026

```
4016 Ветка препроцессора — #if USES_WORLD_POSITION_OFFSET
4017   Если (!Parameters.bEvaluateWorldPositionOffset || (GetPrimitiveData(Parameters).Flags & PRIMITIVE_SCENE_DATA_FLAG_EVALUATE_WORLD_POSITION_OFFSET) == 0)
4020     Возвращает false
4022   Возвращает true
4023   Ветка препроцессора — #else
4024     Возвращает false
```

<a id="sym-924329"></a>

## ClampWorldPositionOffset

Shaders/Private/MaterialTemplate.ush, строка 4028 · function

```
float3 ClampWorldPositionOffset(FMaterialVertexParameters Parameters,float3 InOffset)
```

AST · строки 4028–4037

```
4030 Ветка препроцессора — #if (FEATURE_LEVEL == FEATURE_LEVEL_ES3_1 && VF_SUPPORTS_PRIMITIVE_SCENE_DATA)
4032   Возвращает InOffset
4033   Ветка препроцессора — #else
4034     Объявляет — const float MaxWPODim = GetPrimitiveData(Parameters).MaxWPOExtent;
4035     Возвращает MaxWPODim <= 0.0f ? InOffset : clamp(InOffset, -MaxWPODim.xxx, MaxWPODim.xxx)
```

<a id="sym-924330"></a>

## GetMaterialWorldPositionOffsetRaw

Shaders/Private/MaterialTemplate.ush, строка 4039 · function

```
float3 GetMaterialWorldPositionOffsetRaw(FMaterialVertexParameters Parameters)
```

AST с фрагментами · строки 4039–4049

```
4041 Ветка препроцессора — #if ENABLE_NEW_HLSL_GENERATOR
4042   Возвращает Parameters.WorldPositionOffset
4043   Ветка препроцессора — #else
4044     Объявляет — SHADER_PUSH_WARNINGS_STATE SHADER_DISABLE_WARNINGS %{get_material_world_position_offset_raw};
4047     Операция — SHADER_POP_WARNINGS_STATE
```

<a id="sym-924331"></a>

## GetMaterialWorldPositionOffset

Shaders/Private/MaterialTemplate.ush, строка 4051 · function

```
float3 GetMaterialWorldPositionOffset(FMaterialVertexParameters Parameters)
```

AST · строки 4051–4059

```
4053 Вложенное определение — BRANCH
4058 Возвращает float3(0, 0, 0)
```

<a id="sym-924332"></a>

## GetMaterialPreviousWorldPositionOffsetRaw

Shaders/Private/MaterialTemplate.ush, строка 4061 · function

```
float3 GetMaterialPreviousWorldPositionOffsetRaw(FMaterialVertexParameters Parameters)
```

AST с фрагментами · строки 4061–4071

```
4063 Ветка препроцессора — #if ENABLE_NEW_HLSL_GENERATOR
4064   Возвращает Parameters.WorldPositionOffset
4065   Ветка препроцессора — #else
4066     Объявляет — SHADER_PUSH_WARNINGS_STATE SHADER_DISABLE_WARNINGS %{get_material_previous_world_position_offset_raw};
4069     Операция — SHADER_POP_WARNINGS_STATE
```

<a id="sym-924333"></a>

## GetMaterialPreviousWorldPositionOffset

Shaders/Private/MaterialTemplate.ush, строка 4073 · function

```
float3 GetMaterialPreviousWorldPositionOffset(FMaterialVertexParameters Parameters)
```

AST · строки 4073–4081

```
4075 Вложенное определение — BRANCH
4080 Возвращает float3(0, 0, 0)
```

<a id="sym-924334"></a>

## GetMaterialTemporalResponsiveness

Shaders/Private/MaterialTemplate.ush, строка 4083 · function

```
float GetMaterialTemporalResponsiveness(FMaterialPixelParameters Parameters)
```

AST · строки 4083–4090

```
4085 Ветка препроцессора — #if HAVE_GetTemporalResponsivenessOutput0 > 0
4086   Возвращает saturate(GetTemporalResponsivenessOutput0(Parameters))
4087   Ветка препроцессора — #else
4088     Возвращает 0
```

<a id="sym-924335"></a>

## GetMaterialMotionVectorWorldOffset

Shaders/Private/MaterialTemplate.ush, строка 4092 · function

```
float3 GetMaterialMotionVectorWorldOffset(FMaterialPixelParameters Parameters)
```

AST · строки 4092–4099

```
4094 Ветка препроцессора — #if HAVE_GetMotionVectorWorldOffsetOutput0 > 0
4095   Возвращает GetMotionVectorWorldOffsetOutput0(Parameters)
4096   Ветка препроцессора — #else
4097     Возвращает float3(0, 0, 0)
```

<a id="sym-924336"></a>

## GetMaterialSubsurfaceDataRaw

Shaders/Private/MaterialTemplate.ush, строка 4102 · function

```
MaterialFloat4 GetMaterialSubsurfaceDataRaw(FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 4102–4105

```
4104 Возвращает PixelMaterialInputs.Subsurface
```

<a id="sym-924337"></a>

## GetMaterialSubsurfaceData

Shaders/Private/MaterialTemplate.ush, строка 4107 · function

```
MaterialFloat4 GetMaterialSubsurfaceData(FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 4107–4112

```
4109 Объявляет — MaterialFloat4 OutSubsurface = GetMaterialSubsurfaceDataRaw(PixelMaterialInputs);
4110 Записывает в OutSubsurface.rgb значение saturate(OutSubsurface.rgb)
4111 Возвращает OutSubsurface
```

<a id="sym-924338"></a>

## GetMaterialCustomData0

Shaders/Private/MaterialTemplate.ush, строка 4117 · function

```
SHADER_PUSH_WARNINGS_STATE SHADER_DISABLE_WARNINGS half GetMaterialCustomData0(FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 4117–4120

```
4119 Возвращает PixelMaterialInputs.CustomData0
```

<a id="sym-924339"></a>

## GetMaterialCustomData1

Shaders/Private/MaterialTemplate.ush, строка 4122 · function

```
half GetMaterialCustomData1(FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 4122–4125

```
4124 Возвращает PixelMaterialInputs.CustomData1
```

<a id="sym-924340"></a>

## GetMaterialAmbientOcclusionRaw

Shaders/Private/MaterialTemplate.ush, строка 4129 · function

```
SHADER_POP_WARNINGS_STATE half GetMaterialAmbientOcclusionRaw(FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 4129–4141

```
4131 Объявляет — half AmbientOcclusion = PixelMaterialInputs.AmbientOcclusion;
4133 Ветка препроцессора — #if (USE_EDITOR_SHADERS && !ES3_1_PROFILE) || MOBILE_EMULATION
4136   Записывает в AmbientOcclusion значение AmbientOcclusion * ResolvedView.AmbientOcclusionOverrideParameter.y + ResolvedView.AmbientOcclusionOverrideParameter.x
4140 Возвращает AmbientOcclusion
```

<a id="sym-924341"></a>

## GetMaterialAmbientOcclusion

Shaders/Private/MaterialTemplate.ush, строка 4143 · function

```
half GetMaterialAmbientOcclusion(FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 4143–4146

```
4145 Возвращает saturate(GetMaterialAmbientOcclusionRaw(PixelMaterialInputs))
```

<a id="sym-924342"></a>

## GetUnlitMaterialRefractionIOR

Shaders/Private/MaterialTemplate.ush, строка 4154 · function

```
float GetUnlitMaterialRefractionIOR(in FMaterialRefractionData RefractionData)
```

AST · строки 4154–4157

```
4156 Возвращает RefractionData.Data.x
```

<a id="sym-924343"></a>

## GetMaterialRefractionIOR

Shaders/Private/MaterialTemplate.ush, строка 4159 · function

```
float GetMaterialRefractionIOR(in FMaterialRefractionData RefractionData)
```

AST · строки 4159–4166

```
4161 Ветка препроцессора — #if REFRACTION_USE_INDEX_OF_REFRACTION
4162   Возвращает RefractionData.Data.x
4163   Ветка препроцессора — #else
4164     Возвращает 1.0f
```

<a id="sym-924344"></a>

## GetMaterialRefractionPixelNormalStrength

Shaders/Private/MaterialTemplate.ush, строка 4168 · function

```
float GetMaterialRefractionPixelNormalStrength(in FMaterialRefractionData RefractionData)
```

AST · строки 4168–4175

```
4170 Ветка препроцессора — #if REFRACTION_USE_PIXEL_NORMAL_OFFSET
4171   Возвращает RefractionData.Data.x
4172   Ветка препроцессора — #else
4173     Возвращает 1.0f
```

<a id="sym-924345"></a>

## GetMaterialRefraction2DOffset

Shaders/Private/MaterialTemplate.ush, строка 4177 · function

```
float2 GetMaterialRefraction2DOffset(in FMaterialRefractionData RefractionData)
```

AST · строки 4177–4184

```
4179 Ветка препроцессора — #if REFRACTION_USE_2D_OFFSET
4180   Возвращает RefractionData.Data.xy
4181   Ветка препроцессора — #else
4182     Возвращает float2(0.0f, 0.0f)
```

<a id="sym-924346"></a>

## GetMaterialRefraction

Shaders/Private/MaterialTemplate.ush, строка 4186 · function

```
FMaterialRefractionData GetMaterialRefraction(FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 4186–4192

```
4188 Объявляет — FMaterialRefractionData Data;
4189 Записывает в Data.Data значение PixelMaterialInputs.Refraction.xy
4190 Записывает в Data.RefractionDepthBias значение PixelMaterialInputs.Refraction.z
4191 Возвращает Data
```

<a id="sym-924347"></a>

## GetMaterialCustomizedUVs

Shaders/Private/MaterialTemplate.ush, строка 4199 · function

```
SHADER_PUSH_WARNINGS_STATE SHADER_DISABLE_WARNINGS void GetMaterialCustomizedUVs(FMaterialVertexParameters Parameters,inout float2 OutTexCoords[NUM_TEX_COORD_INTERPOLATORS])
```

AST с фрагментами · строки 4199–4209

```
4202 Объявляет — UNROLL for (int CoordinateIndex = 0;
4203 Операция — CoordinateIndex < NUM_TEX_COORD_INTERPOLATORS
4203 Фрагмент с неоднозначным синтаксисом — CoordinateIndex++)
4205 Записывает в OutTexCoords[CoordinateIndex] значение 0.0f
4208 Фрагмент с неоднозначным синтаксисом — %
4208 Операция — get_material_customized_u_vs
```

<a id="sym-924348"></a>

## GetCustomInterpolators

Shaders/Private/MaterialTemplate.ush, строка 4211 · function

```
void GetCustomInterpolators(FMaterialVertexParameters Parameters,inout float2 OutTexCoords[NUM_TEX_COORD_INTERPOLATORS])
```

Текст тела в диапазоне Ctags · строки 4211–4214

```
4213 Строка реализации — %{get_custom_interpolators}
```

<a id="sym-924349"></a>

## GetMaterialPixelDepthOffset

Shaders/Private/MaterialTemplate.ush, строка 4220 · function

```
SHADER_POP_WARNINGS_STATE float GetMaterialPixelDepthOffset(FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 4220–4223

```
4222 Возвращает PixelMaterialInputs.PixelDepthOffset
```

<a id="sym-924350"></a>

## TransformTangentNormalToWorld

Shaders/Private/MaterialTemplate.ush, строка 4227 · function

```
float3 TransformTangentNormalToWorld(MaterialFloat3x3 TangentToWorld,float3 TangentNormal)
```

AST · строки 4227–4238

```
4234 Объявляет — float4 ScaledNormal = float4(-TangentNormal.z * DecalToWorldInvScale.x, TangentNormal.y * DecalToWorldInvScale.y, TangentNormal.x * DecalToWorldInvScale.z, 0.f);
4237 Возвращает normalize(mul(ScaledNormal, DecalToWorld).xyz)
```

<a id="sym-924351"></a>

## TransformTangentNormalToWorld

Shaders/Private/MaterialTemplate.ush, строка 4242 · function

```
float3 TransformTangentNormalToWorld(MaterialFloat3x3 TangentToWorld,float3 TangentNormal)
```

AST · строки 4242–4245

```
4244 Возвращает normalize(float3(TransformTangentVectorToWorld(TangentToWorld, TangentNormal)))
```

<a id="sym-924352"></a>

## CalculateAnisotropyTangent

Shaders/Private/MaterialTemplate.ush, строка 4249 · function

```
float3 CalculateAnisotropyTangent(in out FMaterialPixelParameters Parameters,FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 4249–4270

```
4251 Объявляет — float3 Normal = Parameters.WorldNormal;
4253 Ветка препроцессора — #if CLEAR_COAT_BOTTOM_NORMAL && (NUM_MATERIAL_OUTPUTS_CLEARCOATBOTTOMNORMAL > 0)
4254   Записывает в Normal значение ClearCoatBottomNormal0(Parameters)
4255   Ветка препроцессора — #if MATERIAL_TANGENTSPACENORMAL
4256     Записывает в Normal значение TransformTangentVectorToWorld(Parameters.TangentToWorld, Normal)
4260 Объявляет — float3 Tangent = GetMaterialTangent(PixelMaterialInputs);
4262 Ветка препроцессора — #if MATERIAL_TANGENTSPACENORMAL
4263   Записывает в Tangent значение TransformTangentNormalToWorld(Parameters.TangentToWorld, Tangent)
4266 Объявляет — float3 BiTangent = cross(Normal, Tangent);
4267 Записывает в Tangent значение normalize(cross(BiTangent, Normal))
4269 Возвращает Tangent
```

<a id="sym-924353"></a>

## NormalCurvatureToRoughness

Shaders/Private/MaterialTemplate.ush, строка 4272 · function

```
float NormalCurvatureToRoughness(float3 WorldNormal,float3 dNdx,float3 dNdy)
```

AST · строки 4272–4278

```
4274 Объявляет — float x = dot(dNdx, dNdx);
4275 Объявляет — float y = dot(dNdy, dNdy);
4276 Объявляет — float CurvatureApprox = pow(max(x, y), View.NormalCurvatureToRoughnessScaleBias.z);
4277 Возвращает saturate(CurvatureApprox * View.NormalCurvatureToRoughnessScaleBias.x + View.NormalCurvatureToRoughnessScaleBias.y)
```

<a id="sym-924354"></a>

## NormalCurvatureToRoughness

Shaders/Private/MaterialTemplate.ush, строка 4280 · function

```
float NormalCurvatureToRoughness(float3 WorldNormal)
```

AST · строки 4280–4283

```
4282 Возвращает NormalCurvatureToRoughness(WorldNormal, ddx(WorldNormal), ddy(WorldNormal))
```

<a id="sym-924355"></a>

## GetRoughnessFromNormalCurvature

Shaders/Private/MaterialTemplate.ush, строка 4285 · function

```
float GetRoughnessFromNormalCurvature(FMaterialPixelParameters InMaterialParameters)
```

AST · строки 4285–4306

```
4287 Ветка препроцессора — #if MATERIAL_NORMAL_CURVATURE_TO_ROUGHNESS
4290   Ветка препроцессора — #if USE_WORLDVERTEXNORMAL_CENTER_INTERPOLATION
4291     Ветка препроцессора — #if USE_ANALYTIC_DERIVATIVES
4292       Возвращает NormalCurvatureToRoughness(InMaterialParameters.WorldVertexNormal_Center, InMaterialParameters.WorldGeoNormal_DDX, InMaterialParameters.WorldGeoNormal_DDY)
4293       Ветка препроцессора — #else
4294         Возвращает NormalCurvatureToRoughness(InMaterialParameters.WorldVertexNormal_Center)
4296     Ветка препроцессора — #else
4297       Ветка препроцессора — #if USE_ANALYTIC_DERIVATIVES
4298         Возвращает NormalCurvatureToRoughness(InMaterialParameters.TangentToWorld[2].xyz, InMaterialParameters.WorldGeoNormal_DDX, InMaterialParameters.WorldGeoNormal_DDY)
4299         Ветка препроцессора — #else
4300           Возвращает NormalCurvatureToRoughness(InMaterialParameters.TangentToWorld[2].xyz)
4303   Ветка препроцессора — #else
4304     Возвращает 0.f
```

<a id="sym-924356"></a>

## RotateLocalHairTangent

Shaders/Private/MaterialTemplate.ush, строка 4309 · prototype

```
float3 RotateLocalHairTangent(float3 In)
```

Реализация для этой записи пока не установлена.

<a id="sym-924357"></a>

## EvaluateVertexMaterialAttributes

Shaders/Private/MaterialTemplate.ush, строка 4315 · function

```
SHADER_PUSH_WARNINGS_STATE SHADER_DISABLE_WARNINGS void EvaluateVertexMaterialAttributes(inout FMaterialVertexParameters Parameters)
```

Текст тела в диапазоне Ctags · строки 4315–4318

```
4317 Строка реализации — %{evaluate_vertex_material_attributes}
```

<a id="sym-924358"></a>

## EvaluatePrevVertexMaterialAttributes

Shaders/Private/MaterialTemplate.ush, строка 4320 · function

```
void EvaluatePrevVertexMaterialAttributes(inout FMaterialVertexParameters Parameters)
```

Текст тела в диапазоне Ctags · строки 4320–4323

```
4322 Строка реализации — %{evaluate_vertex_material_attributes_prev}
```

<a id="sym-924359"></a>

## CalcPixelMaterialInputs

Shaders/Private/MaterialTemplate.ush, строка 4333 · function

```
SHADER_POP_WARNINGS_STATE void CalcPixelMaterialInputs(in out FMaterialPixelParameters Parameters,in out FPixelMaterialInputs PixelMaterialInputs)
```

AST с фрагментами · строки 4333–4400

```
4335 Фрагмент с неоднозначным синтаксисом — SHADER_PUSH_WARNINGS_STATE SHADER_DISABLE_WARNINGS // Initial calculations (required for Normal) %{calc_pixel_material_inputs_initial_calculations} // The Normal is a special case as it might have its own expressions and also be used to calculate other inputs, so perform the assignment here %{calc_pixel_material_inputs_normal} SHADER_POP_WARNINGS_STATE
4343 Ветка препроцессора — #if TEMPLATE_USES_SUBSTRATE
4344   Записывает в Parameters.SubstratePixelFootprint значение SubstrateGetPixelFootprint(Parameters.WorldPosition_CamRelative, GetRoughnessFromNormalCurvature(Parameters))
4345   Записывает в Parameters.SharedLocalBases значение SubstrateInitialiseSharedLocalBases()
4346   Записывает в Parameters.SubstrateTree значение GetInitialisedSubstrateTree()
4347   Ветка препроцессора — #if SUBSTRATE_USE_FULLYSIMPLIFIED_MATERIAL == 1
4348     Записывает в Parameters.SharedLocalBasesFullySimplified значение SubstrateInitialiseSharedLocalBases()
4349     Записывает в Parameters.SubstrateTreeFullySimplified значение GetInitialisedSubstrateTree()
4354 Объявляет — float3 MaterialNormal = GetMaterialNormal(Parameters, PixelMaterialInputs);
4356 Ветка препроцессора — #if MATERIAL_TANGENTSPACENORMAL
4358   Ветка препроцессора — #if RAYHITGROUPSHADER && HAIR_STRAND_MESH_FACTORY && HAIRSTRANDS_HAS_NORMAL_CONNECTED
4359     Записывает в MaterialNormal значение RotateLocalHairTangent(MaterialNormal)
4362   Ветка препроцессора — #if FEATURE_LEVEL >= FEATURE_LEVEL_SM4
4364     Записывает в MaterialNormal значение normalize(MaterialNormal)
4369   Записывает в Parameters.WorldNormal значение TransformTangentNormalToWorld(Parameters.TangentToWorld, MaterialNormal)
4371   Ветка препроцессора — #else //MATERIAL_TANGENTSPACENORMAL
4373     Записывает в Parameters.WorldNormal значение normalize(MaterialNormal)
4378 Ветка препроцессора — #if (MATERIAL_TANGENTSPACENORMAL || TWO_SIDED_WORLD_SPACE_SINGLELAYERWATER_NORMAL) && !(HAIR_STRAND_MESH_FACTORY || HAIR_CARD_MESH_FACTORY)
4380   Обновляет Parameters.WorldNormal операцией *= с Parameters.TwoSidedSign
4383 Записывает в Parameters.ReflectionVector значение ReflectionAboutCustomWorldNormal(Parameters, Parameters.WorldNormal, false)
4385 Ветка препроцессора — #if !PARTICLE_SPRITE_FACTORY
4386   Записывает в Parameters.Particle.MotionBlurFade значение 1.0f
4389 Фрагмент с неоднозначным синтаксисом — SHADER_PUSH_WARNINGS_STATE SHADER_DISABLE_WARNINGS // Now the rest of the inputs %{calc_pixel_material_inputs_other_inputs} SHADER_POP_WARNINGS_STATE
4395 Ветка препроцессора — #if MATERIAL_USES_ANISOTROPY
4396   Записывает в Parameters.WorldTangent значение CalculateAnisotropyTangent(Parameters, PixelMaterialInputs)
4397   Ветка препроцессора — #else
4398     Записывает в Parameters.WorldTangent значение 0
```

<a id="sym-924360"></a>

## CalcPixelMaterialInputsAnalyticDerivatives

Shaders/Private/MaterialTemplate.ush, строка 4406 · function

```
void CalcPixelMaterialInputsAnalyticDerivatives(in out FMaterialPixelParameters Parameters,in out FPixelMaterialInputs PixelMaterialInputs)
```

AST с фрагментами · строки 4406–4475

```
4408 Фрагмент с неоднозначным синтаксисом — SHADER_PUSH_WARNINGS_STATE SHADER_DISABLE_WARNINGS // Initial calculations (required for Normal) %{calc_pixel_material_inputs_analytic_derivatives_initial} // The Normal is a special case as it might have its own expressions and also be used to calculate other inputs, so perform the assignment here %{calc_pixel_material_inputs_analytic_derivatives_normal} SHADER_POP_WARNINGS_STATE
4416 Ветка препроцессора — #if TEMPLATE_USES_SUBSTRATE
4417   Записывает в Parameters.SubstratePixelFootprint значение SubstrateGetPixelFootprint(Parameters.WorldPosition_CamRelative, GetRoughnessFromNormalCurvature(Parameters))
4418   Записывает в Parameters.SharedLocalBases значение SubstrateInitialiseSharedLocalBases()
4419   Записывает в Parameters.SubstrateTree значение GetInitialisedSubstrateTree()
4420   Ветка препроцессора — #if SUBSTRATE_USE_FULLYSIMPLIFIED_MATERIAL == 1
4421     Записывает в Parameters.SharedLocalBasesFullySimplified значение SubstrateInitialiseSharedLocalBases()
4422     Записывает в Parameters.SubstrateTreeFullySimplified значение GetInitialisedSubstrateTree()
4427 Объявляет — float3 MaterialNormal = GetMaterialNormal(Parameters, PixelMaterialInputs);
4429 Ветка препроцессора — #if MATERIAL_TANGENTSPACENORMAL
4431   Ветка препроцессора — #if RAYHITGROUPSHADER && HAIR_STRAND_MESH_FACTORY && HAIRSTRANDS_HAS_NORMAL_CONNECTED
4432     Записывает в MaterialNormal значение RotateLocalHairTangent(MaterialNormal)
4435   Ветка препроцессора — #if FEATURE_LEVEL >= FEATURE_LEVEL_SM4
4437     Записывает в MaterialNormal значение normalize(MaterialNormal)
4442   Записывает в Parameters.WorldNormal значение TransformTangentNormalToWorld(Parameters.TangentToWorld, MaterialNormal)
4444   Ветка препроцессора — #else //MATERIAL_TANGENTSPACENORMAL
4446     Записывает в Parameters.WorldNormal значение normalize(MaterialNormal)
4451 Ветка препроцессора — #if (MATERIAL_TANGENTSPACENORMAL || TWO_SIDED_WORLD_SPACE_SINGLELAYERWATER_NORMAL) && !(HAIR_STRAND_MESH_FACTORY || HAIR_CARD_MESH_FACTORY)
4453   Обновляет Parameters.WorldNormal операцией *= с Parameters.TwoSidedSign
4456 Записывает в Parameters.ReflectionVector значение ReflectionAboutCustomWorldNormal(Parameters, Parameters.WorldNormal, false)
4458 Ветка препроцессора — #if !PARTICLE_SPRITE_FACTORY
4459   Записывает в Parameters.Particle.MotionBlurFade значение 1.0f
4462 Фрагмент с неоднозначным синтаксисом — SHADER_PUSH_WARNINGS_STATE SHADER_DISABLE_WARNINGS // Now the rest of the inputs %{calc_pixel_material_inputs_analytic_derivatives_other_inputs} SHADER_POP_WARNINGS_STATE
4470 Ветка препроцессора — #if MATERIAL_USES_ANISOTROPY
4471   Записывает в Parameters.WorldTangent значение CalculateAnisotropyTangent(Parameters, PixelMaterialInputs)
4472   Ветка препроцессора — #else
4473     Записывает в Parameters.WorldTangent значение 0
```

<a id="sym-924361"></a>

## ClipLODTransition

Shaders/Private/MaterialTemplate.ush, строка 4483 · function

```
void ClipLODTransition(float2 SvPosition,float DitherFactor)
```

AST · строки 4483–4499

```
4485 Если (abs(DitherFactor) > .001)
4487   Объявляет — float ArgCos = dot(floor(SvPosition.xy), float2(347.83451793, 3343.28371963));
4488   Ветка препроцессора — #if PLATFORM_SUPPORTS_RELAXED_PRECISION
4490     Записывает в ArgCos значение fmod(ArgCos, 10000)
4492   Объявляет — float RandCos = cos(ArgCos);
4493   Объявляет — float RandomVal = frac(RandCos * 1000.0);
4494   Объявляет — half RetVal = (DitherFactor < 0.0) ? (DitherFactor + 1.0 > RandomVal) : (DitherFactor < RandomVal);
4497   Вызывает clip(RetVal - .001)
```

<a id="sym-924362"></a>

## ClipLODTransition

Shaders/Private/MaterialTemplate.ush, строка 4501 · function

```
void ClipLODTransition(FMaterialPixelParameters Parameters,float DitherFactor)
```

Передаёт управление ClipLODTransition с аргументами Parameters.SvPosition.xy, DitherFactor. Сам вызов записан как отдельная инструкция.

AST · строки 4501–4504

```
4503 Вызывает ClipLODTransition(Parameters.SvPosition.xy, DitherFactor)
```

<a id="sym-924363"></a>

## ClipLODTransition

Shaders/Private/MaterialTemplate.ush, строка 4510 · function

```
void ClipLODTransition(FMaterialPixelParameters Parameters)
```

AST · строки 4510–4517

```
4512 Объявляет — float LODFactor = select(PrimitiveDither.LODFactor != 0.0f, PrimitiveDither.LODFactor, Parameters.PerInstanceParams.z);
4513 Если (LODFactor != 0.0)
4515   Вызывает ClipLODTransition(Parameters, LODFactor)
```

<a id="sym-924364"></a>

## ClipLODTransition

Shaders/Private/MaterialTemplate.ush, строка 4519 · function

```
void ClipLODTransition(FMaterialPixelParameters Parameters)
```

AST · строки 4519–4525

```
4521 Если (PrimitiveDither.LODFactor != 0.0)
4523   Вызывает ClipLODTransition(Parameters, PrimitiveDither.LODFactor)
```

<a id="sym-924365"></a>

## ClipLODTransition

Shaders/Private/MaterialTemplate.ush, строка 4526 · function

```
void ClipLODTransition(float2 SvPosition)
```

AST · строки 4526–4532

```
4528 Если (PrimitiveDither.LODFactor != 0.0)
4530   Вызывает ClipLODTransition(SvPosition, PrimitiveDither.LODFactor)
```

<a id="sym-924366"></a>

## ClipLODTransition

Shaders/Private/MaterialTemplate.ush, строка 4534 · function

```
void ClipLODTransition(FMaterialPixelParameters Parameters)
```

AST · строки 4534–4536

```
4535 Пустое тело функции.
```

<a id="sym-924367"></a>

## ClipLODTransition

Shaders/Private/MaterialTemplate.ush, строка 4537 · function

```
void ClipLODTransition(float2 SvPosition)
```

AST · строки 4537–4539

```
4538 Пустое тело функции.
```

<a id="sym-924368"></a>

## GetMaterialClippingShadowDepth

Shaders/Private/MaterialTemplate.ush, строка 4542 · function

```
void GetMaterialClippingShadowDepth(FMaterialPixelParameters Parameters,FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 4542–4552

```
4544 Вызывает ClipLODTransition(Parameters)
4545 Ветка препроцессора — #if MATERIALBLENDING_MASKED
4546   Вызывает clip(GetMaterialMask(PixelMaterialInputs))
4547   Ветка препроцессора — #elif TRANSLUCENT_SHADOW_WITH_MASKED_OPACITY
4548     Вызывает clip(GetMaterialMaskedOpacity(PixelMaterialInputs))
4549     Ветка препроцессора — #elif MATERIALBLENDING_TRANSLUCENT
4550       Вызывает clip(GetMaterialOpacity(PixelMaterialInputs) - 1.0f / 255.0f)
```

<a id="sym-924369"></a>

## DitheredOpacityMaskToOpacity

Shaders/Private/MaterialTemplate.ush, строка 4555 · function

```
float DitheredOpacityMaskToOpacity(float Mask)
```

Возвращает результат saturate с аргументами Mask + 0.5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4555–4565

```
4564 Возвращает saturate(Mask + 0.5)
```

<a id="sym-924370"></a>

## GetDitheredMaterialMask

Shaders/Private/MaterialTemplate.ush, строка 4569 · function

```
float GetDitheredMaterialMask(FPixelMaterialInputs PixelMaterialInputs,uint2 SvPosition,uint FrameIndex)
```

AST · строки 4569–4576

```
4571 Ветка препроцессора — #if MATERIAL_DITHER_OPACITY_MASK
4572   Возвращает GetDitheredCoverage(SvPosition.xy, FrameIndex, GetMaterialMask(PixelMaterialInputs))
4573   Ветка препроцессора — #else
4574     Возвращает GetMaterialMask(PixelMaterialInputs)
```

<a id="sym-924371"></a>

## GetMaterialCoverageAndClipping

Shaders/Private/MaterialTemplate.ush, строка 4579 · function

```
void GetMaterialCoverageAndClipping(FMaterialPixelParameters Parameters,FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 4579–4586

```
4581 Вызывает ClipLODTransition(Parameters)
4583 Ветка препроцессора — #if MATERIALBLENDING_MASKED && !SINGLE_LAYER_WATER_NO_DISCARD
4584   Вызывает clip(GetDitheredMaterialMask(PixelMaterialInputs, Parameters.SvPosition.xy, View.StateFrameIndex))
```

<a id="sym-924372"></a>

## GetMaterialClippingVelocity

Shaders/Private/MaterialTemplate.ush, строка 4590 · function

```
void GetMaterialClippingVelocity(FMaterialPixelParameters Parameters,FPixelMaterialInputs PixelMaterialInputs,bool bIsThinTranslucent,float MaterialOpacity)
```

AST · строки 4590–4598

```
4592 Ветка препроцессора — #if MATERIALBLENDING_TRANSLUCENT || MATERIALBLENDING_ADDITIVE || MATERIALBLENDING_MODULATE || SUBSTRATE_TRANSLUCENT_MATERIAL
4593   Вызывает ClipLODTransition(Parameters)
4594   Вызывает clip(bIsThinTranslucent ? 1.0f : MaterialOpacity - 1.0 / 255.0 - GetMaterialOpacityMaskClipValue())
4595   Ветка препроцессора — #else
4596     Вызывает GetMaterialCoverageAndClipping(Parameters, PixelMaterialInputs)
```

<a id="sym-924373"></a>

## GetDerivativeCoverageFromMask

Shaders/Private/MaterialTemplate.ush, строка 4603 · function

```
uint GetDerivativeCoverageFromMask(float MaterialMask)
```

AST · строки 4603–4615

```
4605 Объявляет — uint Coverage = 0x0;
4606 Если (MaterialMask > 0.010)
4606   Записывает в Coverage значение 0x08
4607 Если (MaterialMask > 0.125)
4607   Записывает в Coverage значение 0x18
4608 Если (MaterialMask > 0.250)
4608   Записывает в Coverage значение 0x19
4609 Если (MaterialMask > 0.375)
4609   Записывает в Coverage значение 0x39
4610 Если (MaterialMask > 0.500)
4610   Записывает в Coverage значение 0x3D
4611 Если (MaterialMask > 0.625)
4611   Записывает в Coverage значение 0x7D
4612 Если (MaterialMask > 0.750)
4612   Записывает в Coverage значение 0x7F
4613 Если (MaterialMask > 0.875)
4613   Записывает в Coverage значение 0xFF
4614 Возвращает Coverage
```

<a id="sym-924374"></a>

## DiscardMaterialWithPixelCoverage

Shaders/Private/MaterialTemplate.ush, строка 4618 · function

```
uint DiscardMaterialWithPixelCoverage(FMaterialPixelParameters MaterialParameters,FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 4618–4634

```
4620 Вызывает ClipLODTransition(MaterialParameters)
4621 Объявляет — float OriginalMask = GetMaterialMaskInputRaw(PixelMaterialInputs);
4622 Объявляет — float MaskClip = GetMaterialOpacityMaskClipValue();
4624 Если (ResolvedView.NumSceneColorMSAASamples > 1)
4626   Объявляет — float Mask = (OriginalMask - MaskClip) / (1.0 - MaskClip);
4627   Объявляет — uint CurrentPixelCoverage = GetDerivativeCoverageFromMask(Mask);
4629   Вызывает clip(float(CurrentPixelCoverage) - 0.5)
4630   Возвращает CurrentPixelCoverage
4632 Вызывает clip(OriginalMask - MaskClip)
4633 Возвращает 0xF
```

<a id="sym-924375"></a>

## GetFloatFacingSign

Shaders/Private/MaterialTemplate.ush, строка 4641 · function

```
half GetFloatFacingSign(FIsFrontFace bIsFrontFace)
```

AST · строки 4641–4651

```
4643 Ветка препроцессора — #if COMPILER_DXC && (COMPILER_VULKAN || COMPILER_GLSL_ES3_1) && (!RAYHITGROUPSHADER) && (!IS_NANITE_PASS)
4647   Возвращает bIsFrontFace ? -1 : +1
4648   Ветка препроцессора — #else
4649     Возвращает bIsFrontFace ? +1 : -1
```

<a id="sym-924376"></a>

## CalcMaterialParametersEx

Shaders/Private/MaterialTemplate.ush, строка 4664 · function

```
void CalcMaterialParametersEx(in out FMaterialPixelParameters Parameters,in out FPixelMaterialInputs PixelMaterialInputs,float4 SvPosition,float4 ScreenPosition,FIsFrontFace bIsFrontFace,float3 TranslatedWorldPosition,float3 TranslatedWorldPositionExcludingShaderOffsets)
```

AST с фрагментами · строки 4664–4744

```
4673 Записывает в Parameters.WorldPosition_CamRelative значение TranslatedWorldPosition
4674 Записывает в Parameters.WorldPosition_NoOffsets_CamRelative значение TranslatedWorldPositionExcludingShaderOffsets
4676 Записывает в Parameters.LWCData значение MakeMaterialLWCData(Parameters)
4678 Ветка препроцессора — #if WSVECTOR_IS_TILEOFFSET
4679   Записывает в Parameters.AbsoluteWorldPosition значение DFMultiplyLHSAndFastTwoSum(Parameters.LWCData.AbsoluteWorldPosition.Tile, UE_LWC_RENDER_TILE_SIZE, Parameters.LWCData.AbsoluteWorldPosition.Offset)
4680   Ветка препроцессора — #elif WSVECTOR_IS_DOUBLEFLOAT
4681     Записывает в Parameters.AbsoluteWorldPosition значение Parameters.LWCData.AbsoluteWorldPosition
4686 Ветка препроцессора — #if USE_WORLD_POSITION_EXCLUDING_SHADER_OFFSETS
4687   Ветка препроцессора — #if WSVECTOR_IS_TILEOFFSET
4688     Записывает в Parameters.WorldPosition_NoOffsets значение DFMultiplyLHSAndFastTwoSum(Parameters.LWCData.WorldPosition_NoOffsets.Tile, UE_LWC_RENDER_TILE_SIZE, Parameters.LWCData.WorldPosition_NoOffsets.Offset)
4689     Ветка препроцессора — #elif WSVECTOR_IS_DOUBLEFLOAT
4690       Записывает в Parameters.WorldPosition_NoOffsets значение Parameters.LWCData.WorldPosition_NoOffsets
4694 Записывает в Parameters.SvPosition значение SvPosition
4695 Записывает в Parameters.ScreenPosition значение ScreenPosition
4696 Записывает в Parameters.ViewBufferUV значение ScreenPositionToBufferUV(ScreenPosition)
4699 Ветка препроцессора — #if RAYHITGROUPSHADER
4700   Записывает в Parameters.CameraVector значение -WorldRayDirection()
4701   Ветка препроцессора — #else
4702     Записывает в Parameters.CameraVector значение select(IsOrthoProjection(ResolvedView), -ResolvedView.ViewForward, normalize(-Parameters.WorldPosition_CamRelative.xyz))
4705 Записывает в Parameters.LightVector значение 0
4707 Ветка препроцессора — #if IS_NANITE_PASS && !IS_NANITE_TRANSLUCENCY
4710   Объявляет — const bool bNaniteIsFrontFace = Parameters.TwoSidedSign > 0.0f;
4713 Записывает в Parameters.TwoSidedSign значение 1.0f
4715 Ветка препроцессора — #if MATERIAL_TWOSIDED && HAS_PRIMITIVE_UNIFORM_BUFFER
4717   Ветка препроцессора — #if !RAYHITGROUPSHADER
4718     Обновляет Parameters.TwoSidedSign операцией *= с ResolvedView.CullingSign * GetPrimitive_DeterminantSign(Parameters.PrimitiveId)
4722 Ветка препроцессора — #if MATERIAL_TWOSIDED || RAYHITGROUPSHADER
4725   Ветка препроцессора — #if IS_NANITE_PASS && !IS_NANITE_TRANSLUCENCY
4726     Обновляет Parameters.TwoSidedSign операцией *= с GetFloatFacingSign(bNaniteIsFrontFace)
4727     Ветка препроцессора — #else
4728       Обновляет Parameters.TwoSidedSign операцией *= с GetFloatFacingSign(bIsFrontFace)
4732 Ветка препроцессора — #if MATERIAL_VIRTUALTEXTURE_FEEDBACK || LIGHTMAP_VT_ENABLED
4733   Вызывает InitializeVirtualTextureFeedback(Parameters.VirtualTextureFeedback)
4736 Ветка препроцессора — #if USE_ANALYTIC_DERIVATIVES
4737   Если (!TEXTURE_SAMPLE_DEBUG || View.GeneralPurposeTweak >= 1.0f)
4738     Вызывает CalcPixelMaterialInputsAnalyticDerivatives(Parameters, PixelMaterialInputs)
4739   Фрагмент с неоднозначным синтаксисом — else
4742 Вызывает CalcPixelMaterialInputs(Parameters, PixelMaterialInputs)
```

<a id="sym-924377"></a>

## CalcMaterialParameters

Shaders/Private/MaterialTemplate.ush, строка 4748 · function

```
void CalcMaterialParameters(in out FMaterialPixelParameters Parameters,in out FPixelMaterialInputs PixelMaterialInputs,float4 SvPosition,FIsFrontFace bIsFrontFace)
```

AST · строки 4748–4758

```
4754 Объявляет — float4 ScreenPosition = SvPositionToResolvedScreenPosition(SvPosition);
4755 Объявляет — float3 TranslatedWorldPosition = SvPositionToResolvedTranslatedWorld(SvPosition);
4757 Вызывает CalcMaterialParametersEx(Parameters, PixelMaterialInputs, SvPosition, ScreenPosition, bIsFrontFace, TranslatedWorldPosition, TranslatedWorldPosition)
```

<a id="sym-924378"></a>

## PostSvPositionToViewSvPosition

Shaders/Private/MaterialTemplate.ush, строка 4762 · function

```
float4 PostSvPositionToViewSvPosition(float2 ViewportUV,float4 PostPassSvPosition)
```

AST · строки 4762–4766

```
4764 Объявляет — float2 PixelPos = (ViewportUV * View.ViewSizeAndInvSize.xy) + View.ViewRectMin.xy;
4765 Возвращает float4(floor(PixelPos)+0.5, PostPassSvPosition.zw)
```

<a id="sym-924379"></a>

## CalcMaterialParametersPost

Shaders/Private/MaterialTemplate.ush, строка 4768 · function

```
void CalcMaterialParametersPost(in out FMaterialPixelParameters Parameters,in out FPixelMaterialInputs PixelMaterialInputs,float4 PostPassSvPosition,float2 ViewportUV,FIsFrontFace bIsFrontFace)
```

AST · строки 4768–4779

```
4775 Объявляет — float4 ViewSvPosition = PostSvPositionToViewSvPosition(ViewportUV, PostPassSvPosition);
4776 Объявляет — float4 ScreenPosition = SvPositionToScreenPosition(ViewSvPosition);
4777 Объявляет — float3 TranslatedWorldPosition = SvPositionToTranslatedWorld(ViewSvPosition);
4778 Вызывает CalcMaterialParametersEx(Parameters, PixelMaterialInputs, PostPassSvPosition, ScreenPosition, bIsFrontFace, TranslatedWorldPosition, TranslatedWorldPosition)
```

<a id="sym-924380"></a>

## AssembleTangentToWorld

Shaders/Private/MaterialTemplate.ush, строка 4782 · function

```
half3x3 AssembleTangentToWorld(half3 TangentToWorld0,half4 TangentToWorld2)
```

AST · строки 4782–4792

```
4789 Объявляет — half3 TangentToWorld1 = cross(TangentToWorld2.xyz,TangentToWorld0) * TangentToWorld2.w;
4791 Возвращает half3x3(TangentToWorld0, TangentToWorld1, TangentToWorld2.xyz)
```

<a id="sym-924381"></a>

## ApplyPixelDepthOffsetToMaterialParameters

Shaders/Private/MaterialTemplate.ush, строка 4839 · function

```
float ApplyPixelDepthOffsetToMaterialParameters(inout FMaterialPixelParameters MaterialParameters,FPixelMaterialInputs PixelMaterialInputs,out float OutDepth)
```

AST · строки 4839–4911

```
4841 Объявляет — float PixelDepthOffset = GetMaterialPixelDepthOffset(PixelMaterialInputs);
4852 Объявляет — float DeviceDepth;
4853 Если (IsOrthoProjection(ResolvedView))
4856   Объявляет — float OriginalDeviceZ = MaterialParameters.SvPosition.z;
4857   Объявляет — float SceneDepth = ConvertFromDeviceZ(OriginalDeviceZ);
4858   Записывает в DeviceDepth значение max(SceneDepth + PixelDepthOffset, SceneDepth)
4860   Записывает в PixelDepthOffset значение SceneDepth - DeviceDepth
4862   Записывает в MaterialParameters.ScreenPosition.z значение ConvertToDeviceZ(SceneDepth + PixelDepthOffset)
4863   Записывает в MaterialParameters.SvPosition.z значение MaterialParameters.ScreenPosition.z
4865   Записывает в DeviceDepth значение ConvertToDeviceZ(DeviceDepth)
4866   Записывает в PixelDepthOffset значение MaterialParameters.SvPosition.z - OriginalDeviceZ
4869   Записывает в MaterialParameters.LWCData.AbsoluteWorldPosition значение WSAdd(MaterialParameters.LWCData.AbsoluteWorldPosition, -MaterialParameters.CameraVector * PixelDepthOffset)
4871 Иначе
4874   Объявляет — const float3 CameraPixelForwardVector = -MaterialParameters.CameraVector;
4876   Ветка препроцессора — #if PIXEL_DEPTH_OFFSET_MODE == PODM_LEGACY
4879     Объявляет — const float3 AbsoluteWorldOffsetVector = CameraPixelForwardVector * max(0.0, PixelDepthOffset);
4881     Ветка препроцессора — #elif PIXEL_DEPTH_OFFSET_MODE == PODM_CAMERAVECTOR
4884       Объявляет — const float PixelDepthOffetForPerspective = PixelDepthOffset * dot(CameraPixelForwardVector, ResolvedView.ViewForward);
4887       Объявляет — const float3 AbsoluteWorldOffsetVector = CameraPixelForwardVector * max(0.0, PixelDepthOffetForPerspective);
4889       Записывает в PixelDepthOffset значение PixelDepthOffetForPerspective
4894   Записывает в DeviceDepth значение min(MaterialParameters.ScreenPosition.z / (MaterialParameters.ScreenPosition.w + PixelDepthOffset), MaterialParameters.SvPosition.z)
4897   Записывает в PixelDepthOffset значение (MaterialParameters.ScreenPosition.z - DeviceDepth * MaterialParameters.ScreenPosition.w) / DeviceDepth
4900   Обновляет MaterialParameters.ScreenPosition.w операцией += с PixelDepthOffset
4901   Записывает в MaterialParameters.SvPosition.w значение MaterialParameters.ScreenPosition.w
4903   Записывает в MaterialParameters.LWCData.AbsoluteWorldPosition значение WSAdd(MaterialParameters.LWCData.AbsoluteWorldPosition, AbsoluteWorldOffsetVector)
4906 Записывает в MaterialParameters.AbsoluteWorldPosition значение WSToDF(MaterialParameters.LWCData.AbsoluteWorldPosition)
4908 Записывает в OutDepth значение INVARIANT(DeviceDepth)
4910 Возвращает PixelDepthOffset
```

<a id="sym-924382"></a>

## GetWorldBentNormalZero

Shaders/Private/MaterialTemplate.ush, строка 4913 · function

```
float3 GetWorldBentNormalZero(in FMaterialPixelParameters MaterialParameters)
```

AST · строки 4913–4924

```
4915 Ветка препроцессора — #if NUM_MATERIAL_OUTPUTS_GETBENTNORMAL > 0
4916   Ветка препроцессора — #if MATERIAL_TANGENTSPACENORMAL
4917     Возвращает normalize(TransformTangentVectorToWorld(MaterialParameters.TangentToWorld, GetBentNormal0(MaterialParameters)))
4918     Ветка препроцессора — #else
4919       Возвращает GetBentNormal0(MaterialParameters)
4921   Ветка препроцессора — #else
4922     Возвращает MaterialParameters.WorldNormal
```

<a id="sym-924383"></a>

## GetEyeNormals

Shaders/Private/MaterialTemplate.ush, строка 4927 · function

```
void GetEyeNormals(float IrisMask,float IrisDistance,in float3 InNormal,in float3 InClearCoatNormal,in float3 InCustomTangent,inout float3 OutIrisNormal,inout float3 OutIrisPlaneNormal)
```

AST · строки 4927–4957

```
4936 Ветка препроцессора — #if IRIS_NORMAL
4937   Ветка препроцессора — #if NUM_MATERIAL_OUTPUTS_CLEARCOATBOTTOMNORMAL > 0 || SUBSTRATE_LEGACY_IRIS_NORMAL > 0
4938     Записывает в OutIrisNormal значение normalize(InClearCoatNormal)
4939     Ветка препроцессора — #else
4940       Записывает в OutIrisNormal значение InNormal
4943   Ветка препроцессора — #if NUM_MATERIAL_OUTPUTS_GETTANGENTOUTPUT > 0 || SUBSTRATE_LEGACY_IRIS_TANGENT > 0
4944     Записывает в OutIrisPlaneNormal значение normalize(InCustomTangent)
4945     Ветка препроцессора — #else
4946       Записывает в OutIrisPlaneNormal значение OutIrisNormal
4948   Ветка препроцессора — #else
4949     Ветка препроцессора — #if NUM_MATERIAL_OUTPUTS_GETTANGENTOUTPUT > 0
4950       Записывает в OutIrisNormal значение normalize(InCustomTangent)
4951       Записывает в OutIrisPlaneNormal значение OutIrisNormal
4952       Ветка препроцессора — #else
4953         Записывает в OutIrisNormal значение InNormal
4954         Записывает в OutIrisPlaneNormal значение InNormal
```

<a id="sym-924384"></a>

## MakeTexture2D

Shaders/Private/MaterialTexture.ush, строка 74 · function

```
FTexture2D MakeTexture2D(Texture2D Texture,SamplerState Sampler,int SamplerType)
```

AST · строки 74–81

```
76 Объявляет — FTexture2D Result;
77 Записывает в Result.Texture значение Texture
78 Записывает в Result.Sampler значение Sampler
79 Записывает в Result.SamplerType значение SamplerType
80 Возвращает Result
```

<a id="sym-924385"></a>

## MakeTexture2DArray

Shaders/Private/MaterialTexture.ush, строка 83 · function

```
FTexture2DArray MakeTexture2DArray(Texture2DArray Texture,SamplerState Sampler,int SamplerType)
```

AST · строки 83–90

```
85 Объявляет — FTexture2DArray Result;
86 Записывает в Result.Texture значение Texture
87 Записывает в Result.Sampler значение Sampler
88 Записывает в Result.SamplerType значение SamplerType
89 Возвращает Result
```

<a id="sym-924386"></a>

## MakeTexture2DArray

Shaders/Private/MaterialTexture.ush, строка 92 · function

```
FTextureCube MakeTexture2DArray(TextureCube Texture,SamplerState Sampler,int SamplerType)
```

AST · строки 92–99

```
94 Объявляет — FTextureCube Result;
95 Записывает в Result.Texture значение Texture
96 Записывает в Result.Sampler значение Sampler
97 Записывает в Result.SamplerType значение SamplerType
98 Возвращает Result
```

<a id="sym-924387"></a>

## MakeTexture2DArray

Shaders/Private/MaterialTexture.ush, строка 101 · function

```
FTextureCubeArray MakeTexture2DArray(TextureCubeArray Texture,SamplerState Sampler,int SamplerType)
```

AST · строки 101–108

```
103 Объявляет — FTextureCubeArray Result;
104 Записывает в Result.Texture значение Texture
105 Записывает в Result.Sampler значение Sampler
106 Записывает в Result.SamplerType значение SamplerType
107 Возвращает Result
```

<a id="sym-924388"></a>

## MakeTexture3D

Shaders/Private/MaterialTexture.ush, строка 110 · function

```
FTexture3D MakeTexture3D(Texture3D Texture,SamplerState Sampler,int SamplerType)
```

AST · строки 110–117

```
112 Объявляет — FTexture3D Result;
113 Записывает в Result.Texture значение Texture
114 Записывает в Result.Sampler значение Sampler
115 Записывает в Result.SamplerType значение SamplerType
116 Возвращает Result
```

<a id="sym-924389"></a>

## MakeTextureExternal

Shaders/Private/MaterialTexture.ush, строка 119 · function

```
FTextureExternal MakeTextureExternal(TextureExternal Texture,SamplerState Sampler,int SamplerType)
```

AST · строки 119–126

```
121 Объявляет — FTextureExternal Result;
122 Записывает в Result.Texture значение Texture
123 Записывает в Result.Sampler значение Sampler
124 Записывает в Result.SamplerType значение SamplerType
125 Возвращает Result
```

<a id="sym-924390"></a>

## ProcessMaterialColorTextureLookup

Shaders/Private/MaterialTexture.ush, строка 144 · function

```
MaterialFloat4 ProcessMaterialColorTextureLookup(MaterialFloat4 TextureValue)
```

AST · строки 144–147

```
146 Возвращает TextureValue
```

<a id="sym-924391"></a>

## ProcessMaterialVirtualColorTextureLookup

Shaders/Private/MaterialTexture.ush, строка 149 · function

```
MaterialFloat4 ProcessMaterialVirtualColorTextureLookup(MaterialFloat4 TextureValue)
```

Возвращает результат ProcessMaterialColorTextureLookup с аргументами TextureValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает ProcessMaterialColorTextureLookup(TextureValue)
```

<a id="sym-924392"></a>

## ProcessMaterialExternalTextureLookup

Shaders/Private/MaterialTexture.ush, строка 154 · function

```
MaterialFloat4 ProcessMaterialExternalTextureLookup(MaterialFloat4 TextureValue)
```

AST · строки 154–161

```
156 Ветка препроцессора — #if COMPILER_GLSL_ES3_1
157   Возвращает MaterialFloat4(pow(TextureValue.rgb, 2.2f), TextureValue.a)
158   Ветка препроцессора — #else
159     Возвращает ProcessMaterialColorTextureLookup(TextureValue)
```

<a id="sym-924393"></a>

## ProcessMaterialLinearColorTextureLookup

Shaders/Private/MaterialTexture.ush, строка 163 · function

```
MaterialFloat4 ProcessMaterialLinearColorTextureLookup(MaterialFloat4 TextureValue)
```

AST · строки 163–166

```
165 Возвращает TextureValue
```

<a id="sym-924394"></a>

## ProcessMaterialGreyscaleTextureLookup

Shaders/Private/MaterialTexture.ush, строка 168 · function

```
MaterialFloat4 ProcessMaterialGreyscaleTextureLookup(MaterialFloat4 TextureValue)
```

AST · строки 168–188

```
173 Объявляет — MaterialFloat GrayValue = TextureValue.r;
174 Ветка препроцессора — #if (COMPILER_GLSL_ES3_1 || VULKAN_PROFILE) // OpenGLES3.1, Vulkan3.1 do not support sRGB sampling from R8
175   Ветка препроцессора — #if MOBILE_EMULATION
176     Если ( ResolvedView.MobilePreviewMode > 0.5f )
179       Записывает в GrayValue значение pow(GrayValue, 1.0f/2.2f)
183   Объявляет — float LinValue = GrayValue;
184   Обновляет LinValue операцией *= с LinValue
185   Возвращает MaterialFloat4(LinValue.rrrr)
187 Возвращает GrayValue.rrrr
```

<a id="sym-924395"></a>

## ProcessMaterialLinearGreyscaleTextureLookup

Shaders/Private/MaterialTexture.ush, строка 190 · function

```
MaterialFloat4 ProcessMaterialLinearGreyscaleTextureLookup(MaterialFloat4 TextureValue)
```

AST · строки 190–196

```
195 Возвращает TextureValue.rrrr
```

<a id="sym-924396"></a>

## ProcessMaterialAlphaTextureLookup

Shaders/Private/MaterialTexture.ush, строка 198 · function

```
MaterialFloat4 ProcessMaterialAlphaTextureLookup(MaterialFloat4 TextureValue)
```

AST · строки 198–204

```
203 Возвращает TextureValue.rrrr
```

<a id="sym-924397"></a>

## ApplyMaterialSamplerType

Shaders/Private/MaterialTexture.ush, строка 206 · function

```
float4 ApplyMaterialSamplerType(float4 Value,int SamplerType)
```

AST · строки 206–235

```
208 Выбор ветви — switch(SamplerType)
210   Ветка SAMPLERTYPE_External
210     Возвращает ProcessMaterialExternalTextureLookup(Value)
211   Ветка SAMPLERTYPE_Color
211     Возвращает ProcessMaterialColorTextureLookup(Value)
212   Ветка SAMPLERTYPE_VirtualColor
212     Возвращает ProcessMaterialVirtualColorTextureLookup(Value)
214   Ветка SAMPLERTYPE_LinearColor
215   Ветка SAMPLERTYPE_VirtualLinearColor
215     Возвращает ProcessMaterialLinearColorTextureLookup(Value)
217   Ветка SAMPLERTYPE_Alpha
218   Ветка SAMPLERTYPE_VirtualAlpha
219   Ветка SAMPLERTYPE_DistanceFieldFont
219     Возвращает ProcessMaterialAlphaTextureLookup(Value)
221   Ветка SAMPLERTYPE_Grayscale
222   Ветка SAMPLERTYPE_VirtualGrayscale
222     Возвращает ProcessMaterialGreyscaleTextureLookup(Value)
224   Ветка SAMPLERTYPE_LinearGrayscale
225   Ветка SAMPLERTYPE_VirtualLinearGrayscale
225     Возвращает ProcessMaterialLinearGreyscaleTextureLookup(Value)
227   Ветка SAMPLERTYPE_Normal
227     Возвращает UnpackNormalMap(Value)
228   Ветка SAMPLERTYPE_VirtualNormal
228     Возвращает UnpackNormalMapVT(Value)
230   Ветка SAMPLERTYPE_Masks
231   Ветка SAMPLERTYPE_VirtualMasks
232   Ветка SAMPLERTYPE_Data
233   Ветка default
233     Возвращает Value
```

<a id="sym-924398"></a>

## ReversedZOrthoMatrix

Shaders/Private/Matrices.ush, строка 8 · function

```
float4x4 ReversedZOrthoMatrix(float Width,float Height,float ZScale,float ZOffset)
```

AST · строки 8–16

```
10 Объявляет — float4x4 O;
11 Записывает в O[0] значение float4((Width) ? (1.0f / Width) : 1.0f, 0.0f, 0.0f, 0.0f)
12 Записывает в O[1] значение float4(0.0f, (Height) ? (1.0f / Height) : 1.f, 0.0f, 0.0f)
13 Записывает в O[2] значение float4(0.0f, 0.0f, -ZScale, 0.0f)
14 Записывает в O[3] значение float4(0.0f, 0.0f, 1.0 - ZOffset * ZScale, 1.0f)
15 Возвращает O
```

<a id="sym-924399"></a>

## ReversedZPerspectiveMatrix

Shaders/Private/Matrices.ush, строка 21 · function

```
float4x4 ReversedZPerspectiveMatrix(float HalfFOV,float Width,float Height,float MinZ,float MaxZ)
```

AST · строки 21–29

```
23 Объявляет — float4x4 O;
24 Записывает в O[0] значение float4(1.0f / tan(HalfFOV), 0.0f, 0.0f, 0.0f)
25 Записывает в O[1] значение float4(0.0f, Width / tan(HalfFOV) / Height, 0.0f, 0.0f)
26 Записывает в O[2] значение float4(0.0f, 0.0f, ((MinZ == MaxZ) ? 0.0f : MinZ / (MinZ - MaxZ)), 1.0f)
27 Записывает в O[3] значение float4(0.0f, 0.0f, ((MinZ == MaxZ) ? MinZ : -MaxZ * MinZ / (MinZ - MaxZ)), 0.0f)
28 Возвращает O
```

<a id="sym-924400"></a>

## LookAtMatrix

Shaders/Private/Matrices.ush, строка 35 · function

```
float4x4 LookAtMatrix(const float3 EyePosition,const float3 LookAtPosition,const float3 UpVector)
```

AST · строки 35–57

```
37 Объявляет — float4x4 O;
39 Объявляет — const float3 ZAxis = normalize(LookAtPosition - EyePosition);
40 Объявляет — const float3 XAxis = normalize(cross(UpVector, ZAxis));
41 Объявляет — const float3 YAxis = cross(ZAxis, XAxis);
43 Цикл — for (uint RowIndex = 0; RowIndex < 3; RowIndex++)
45   Записывает в O[RowIndex][0] значение XAxis[RowIndex]
46   Записывает в O[RowIndex][1] значение YAxis[RowIndex]
47   Записывает в O[RowIndex][2] значение ZAxis[RowIndex]
48   Записывает в O[RowIndex][3] значение 0.0f
51 Записывает в O[3][0] значение dot(-EyePosition, XAxis)
52 Записывает в O[3][1] значение dot(-EyePosition, YAxis)
53 Записывает в O[3][2] значение dot(-EyePosition, ZAxis)
54 Записывает в O[3][3] значение 1.0f
56 Возвращает O
```

<a id="sym-924401"></a>

## Inverse

Shaders/Private/Matrices.ush, строка 59 · function

```
float4x4 Inverse(float4x4 m)
```

AST · строки 59–97

```
61 Объявляет — float n11 = m[0][0], n12 = m[1][0], n13 = m[2][0], n14 = m[3][0];
62 Объявляет — float n21 = m[0][1], n22 = m[1][1], n23 = m[2][1], n24 = m[3][1];
63 Объявляет — float n31 = m[0][2], n32 = m[1][2], n33 = m[2][2], n34 = m[3][2];
64 Объявляет — float n41 = m[0][3], n42 = m[1][3], n43 = m[2][3], n44 = m[3][3];
66 Объявляет — float t11 = n23 * n34 * n42 - n24 * n33 * n42 + n24 * n32 * n43 - n22 * n34 * n43 - n23 * n32 * n44 + n22 * n33 * n44;
67 Объявляет — float t12 = n14 * n33 * n42 - n13 * n34 * n42 - n14 * n32 * n43 + n12 * n34 * n43 + n13 * n32 * n44 - n12 * n33 * n44;
68 Объявляет — float t13 = n13 * n24 * n42 - n14 * n23 * n42 + n14 * n22 * n43 - n12 * n24 * n43 - n13 * n22 * n44 + n12 * n23 * n44;
69 Объявляет — float t14 = n14 * n23 * n32 - n13 * n24 * n32 - n14 * n22 * n33 + n12 * n24 * n33 + n13 * n22 * n34 - n12 * n23 * n34;
71 Объявляет — float det = n11 * t11 + n21 * t12 + n31 * t13 + n41 * t14;
72 Объявляет — float idet = 1.0f / det;
74 Объявляет — float4x4 ret;
76 Записывает в ret[0][0] значение t11 * idet
77 Записывает в ret[0][1] значение (n24 * n33 * n41 - n23 * n34 * n41 - n24 * n31 * n43 + n21 * n34 * n43 + n23 * n31 * n44 - n21 * n33 * n44) * idet
78 Записывает в ret[0][2] значение (n22 * n34 * n41 - n24 * n32 * n41 + n24 * n31 * n42 - n21 * n34 * n42 - n22 * n31 * n44 + n21 * n32 * n44) * idet
79 Записывает в ret[0][3] значение (n23 * n32 * n41 - n22 * n33 * n41 - n23 * n31 * n42 + n21 * n33 * n42 + n22 * n31 * n43 - n21 * n32 * n43) * idet
81 Записывает в ret[1][0] значение t12 * idet
82 Записывает в ret[1][1] значение (n13 * n34 * n41 - n14 * n33 * n41 + n14 * n31 * n43 - n11 * n34 * n43 - n13 * n31 * n44 + n11 * n33 * n44) * idet
83 Записывает в ret[1][2] значение (n14 * n32 * n41 - n12 * n34 * n41 - n14 * n31 * n42 + n11 * n34 * n42 + n12 * n31 * n44 - n11 * n32 * n44) * idet
84 Записывает в ret[1][3] значение (n12 * n33 * n41 - n13 * n32 * n41 + n13 * n31 * n42 - n11 * n33 * n42 - n12 * n31 * n43 + n11 * n32 * n43) * idet
86 Записывает в ret[2][0] значение t13 * idet
87 Записывает в ret[2][1] значение (n14 * n23 * n41 - n13 * n24 * n41 - n14 * n21 * n43 + n11 * n24 * n43 + n13 * n21 * n44 - n11 * n23 * n44) * idet
88 Записывает в ret[2][2] значение (n12 * n24 * n41 - n14 * n22 * n41 + n14 * n21 * n42 - n11 * n24 * n42 - n12 * n21 * n44 + n11 * n22 * n44) * idet
89 Записывает в ret[2][3] значение (n13 * n22 * n41 - n12 * n23 * n41 - n13 * n21 * n42 + n11 * n23 * n42 + n12 * n21 * n43 - n11 * n22 * n43) * idet
91 Записывает в ret[3][0] значение t14 * idet
92 Записывает в ret[3][1] значение (n13 * n24 * n31 - n14 * n23 * n31 + n14 * n21 * n33 - n11 * n24 * n33 - n13 * n21 * n34 + n11 * n23 * n34) * idet
93 Записывает в ret[3][2] значение (n14 * n22 * n31 - n12 * n24 * n31 - n14 * n21 * n32 + n11 * n24 * n32 + n12 * n21 * n34 - n11 * n22 * n34) * idet
94 Записывает в ret[3][3] значение (n12 * n23 * n31 - n13 * n22 * n31 + n13 * n21 * n32 - n11 * n23 * n32 - n12 * n21 * n33 + n11 * n22 * n33) * idet
96 Возвращает ret
```

<a id="sym-924402"></a>

## Inverse

Shaders/Private/Matrices.ush, строка 99 · function

```
float3x3 Inverse(float3x3 m)
```

AST · строки 99–127

```
101 Объявляет — float n11 = m[0][0], n12 = m[1][0], n13 = m[2][0];
102 Объявляет — float n21 = m[0][1], n22 = m[1][1], n23 = m[2][1];
103 Объявляет — float n31 = m[0][2], n32 = m[1][2], n33 = m[2][2];
105 Объявляет — float t11 = n22 * n33 - n23 * n32;
106 Объявляет — float t12 = n13 * n32 - n12 * n33;
107 Объявляет — float t13 = n12 * n23 - n13 * n22;
109 Объявляет — float det = n11 * t11 + n21 * t12 + n31 * t13;
110 Объявляет — float idet = 1.0f / det;
112 Объявляет — float3x3 ret;
114 Записывает в ret[0][0] значение t11 * idet
115 Записывает в ret[0][1] значение (n23 * n31 - n21 * n33) * idet
116 Записывает в ret[0][2] значение (n21 * n32 - n22 * n31) * idet
118 Записывает в ret[1][0] значение t12 * idet
119 Записывает в ret[1][1] значение (n11 * n33 - n13 * n31) * idet
120 Записывает в ret[1][2] значение (n12 * n31 - n11 * n32) * idet
122 Записывает в ret[2][0] значение t13 * idet
123 Записывает в ret[2][1] значение (n13 * n21 - n11 * n23) * idet
124 Записывает в ret[2][2] значение (n11 * n22 - n12 * n21) * idet
126 Возвращает ret
```

<a id="sym-924403"></a>

## ApplyColorProcessingRGB

Shaders/Private/MediaShaders.usf, строка 78 · function

```
float3 ApplyColorProcessingRGB(float3 Color,float4x4 CSMtx,uint EOTF,uint ToneMapMethod=0)
```

AST · строки 78–104

```
81 Выбор ветви — switch(EOTF)
83   Ветка UE_Color_EEncoding_sRGB
83     Записывает в Color значение sRGBToLinear(Color)
83     Выходит из ближайшего цикла или switch — break;
84   Ветка UE_Color_EEncoding_ST2084
84     Записывает в Color значение ST2084ToLinear(Color)
84     Выходит из ближайшего цикла или switch — break;
85   Ветка UE_Color_EEncoding_SLog3
85     Записывает в Color значение SLog3ToLinear(Color)
85     Выходит из ближайшего цикла или switch — break;
86   Ветка UE_Color_EEncoding_HLG
86     Записывает в Color значение HLGToLinear(Color)
86     Выходит из ближайшего цикла или switch — break;
87   Ветка default
87     Выходит из ближайшего цикла или switch — break;
91 Объявляет — float4 Col4 = float4(Color, 1);
92 Записывает в Color.x значение dot(CSMtx[0], Col4)
93 Записывает в Color.y значение dot(CSMtx[1], Col4)
94 Записывает в Color.z значение dot(CSMtx[2], Col4)
96 Выбор ветви — switch(ToneMapMethod)
98   Ветка ToneMapMethod_Hable
98     Записывает в Color значение HableToneMap(Color)
98     Выходит из ближайшего цикла или switch — break;
99   Ветка ToneMapMethod_SimpleReinhard
99     Записывает в Color значение SimpleReinhardToneMap(Color)
99     Выходит из ближайшего цикла или switch — break;
100   Ветка default
100     Выходит из ближайшего цикла или switch — break;
103 Возвращает Color
```

<a id="sym-924404"></a>

## ApplyColorProcessing

Shaders/Private/MediaShaders.usf, строка 107 · function

```
float3 ApplyColorProcessing(float3 YUV,float4x4 YUVMtx,float4x4 CSMtx,uint EOTF,uint ToneMapMethod=0)
```

AST · строки 107–119

```
109 Объявляет — float3 Color;
110 Объявляет — float4 YUV4 = float4(YUV, 1);
111 Записывает в Color.x значение dot(YUVMtx[0], YUV4)
112 Записывает в Color.y значение dot(YUVMtx[1], YUV4)
113 Записывает в Color.z значение dot(YUVMtx[2], YUV4)
116 Записывает в Color значение max(Color, 0.0f)
118 Возвращает ApplyColorProcessingRGB(Color, CSMtx, EOTF, ToneMapMethod)
```

<a id="sym-924405"></a>

## BuildTileMode

Shaders/Private/MegaLights/MegaLights.usf, строка 25 · function

```
uint BuildTileMode(uint TileBitmask,uint InShading,uint InShadingRect,uint InShadingRectTextured)
```

AST · строки 25–41

```
27 Объявляет — uint Out;
28 Записывает в Out значение InShading
29 Если (TileBitmask & MEGALIGHTS_TILE_BITMASK_RECT_LIGHT)
31   Если ((TileBitmask & MEGALIGHTS_TILE_BITMASK_TEXTURED_RECT_LIGHT) && (UseTexturedRectLights != 0))
33     Записывает в Out значение InShadingRectTextured
35   Иначе
37     Записывает в Out значение InShadingRect
40 Возвращает Out
```

<a id="sym-924406"></a>

## GetTileModeFromBitmask

Shaders/Private/MegaLights/MegaLights.usf, строка 43 · function

```
uint GetTileModeFromBitmask(uint TileBitmask)
```

AST · строки 43–65

```
45 Объявляет — uint TileMode = TILE_MODE_EMPTY;
47 Если (TileBitmask & MEGALIGHTS_TILE_BITMASK_COMPLEX_SPECIAL)
49   Записывает в TileMode значение BuildTileMode(TileBitmask, TILE_MODE_COMPLEX_SPECIAL_SHADING, TILE_MODE_COMPLEX_SPECIAL_SHADING_RECT, TILE_MODE_COMPLEX_SPECIAL_SHADING_RECT_TEXTURED)
51 Иначе
51   Если (TileBitmask & MEGALIGHTS_TILE_BITMASK_COMPLEX)
53     Записывает в TileMode значение BuildTileMode(TileBitmask, TILE_MODE_COMPLEX_SHADING, TILE_MODE_COMPLEX_SHADING_RECT, TILE_MODE_COMPLEX_SHADING_RECT_TEXTURED)
55   Иначе
55     Если (TileBitmask & MEGALIGHTS_TILE_BITMASK_SINGLE)
57       Записывает в TileMode значение BuildTileMode(TileBitmask, TILE_MODE_SINGLE_SHADING, TILE_MODE_SINGLE_SHADING_RECT, TILE_MODE_SINGLE_SHADING_RECT_TEXTURED)
59     Иначе
59       Если (TileBitmask & MEGALIGHTS_TILE_BITMASK_SIMPLE)
61         Записывает в TileMode значение BuildTileMode(TileBitmask, TILE_MODE_SIMPLE_SHADING, TILE_MODE_SIMPLE_SHADING_RECT, TILE_MODE_SIMPLE_SHADING_RECT_TEXTURED)
64 Возвращает TileMode
```

<a id="sym-924407"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/MegaLights/MegaLights.usf, строка 126 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-924408"></a>

## InterlockedAdd

Shaders/Private/MegaLights/MegaLights.usf, строка 166 · prototype

```
InterlockedAdd(SharedGroupSum[TileTypeIndex],NumTilesInWave,TileOffset)
```

Вхождение вызова · строки 166–166

```
166 В теле другой функции вызывается InterlockedAdd(SharedGroupSum[TileTypeIndex], NumTilesInWave, TileOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924409"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/MegaLights/MegaLights.usf, строка 172 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-924410"></a>

## InterlockedAdd

Shaders/Private/MegaLights/MegaLights.usf, строка 176 · prototype

```
InterlockedAdd(RWTileAllocator[LinearThreadIndex],SharedGroupSum[LinearThreadIndex],SharedGlobalTileOffset[LinearThreadIndex])
```

Вхождение вызова · строки 176–176

```
176 В теле другой функции вызывается InterlockedAdd(RWTileAllocator[LinearThreadIndex], SharedGroupSum[LinearThreadIndex], SharedGlobalTileOffset[LinearThreadIndex]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924411"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/MegaLights/MegaLights.usf, строка 179 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-924412"></a>

## InternalGetHairVoxelJitter

Shaders/Private/MegaLights/MegaLights.usf, строка 248 · function

```
DEFINE_HAIR_BLUE_NOISE_JITTER_FUNCTION float3 InternalGetHairVoxelJitter(uint2 PixelCoord,uint SampleIndex,uint MaxSampleCount,uint TimeIndex,uint JitterMode)
```

AST · строки 248–253

```
251 Объявляет — float3 RandomSample = GetHairBlueNoiseJitter(PixelCoord, SampleIndex, MaxSampleCount, JitterMode > 1 ? 0 : TimeIndex).xyz;
252 Возвращает JitterMode > 0 ? RandomSample : float3(0,0,0)
```

<a id="sym-924413"></a>

## IsSimpleShadingTileType

Shaders/Private/MegaLights/MegaLights.ush, строка 10 · function

```
bool IsSimpleShadingTileType(uint TileType)
```

AST · строки 10–15

```
12 Возвращает TileType == TILE_MODE_SIMPLE_SHADING || TileType == TILE_MODE_SIMPLE_SHADING_RECT || TileType == TILE_MODE_SIMPLE_SHADING_RECT_TEXTURED
```

<a id="sym-924414"></a>

## IsRectLightTileType

Shaders/Private/MegaLights/MegaLights.ush, строка 17 · function

```
bool IsRectLightTileType(uint TileType)
```

AST с фрагментами · строки 17–32

```
19 Возвращает TileType == TILE_MODE_SIMPLE_SHADING_RECT || TileType == TILE_MODE_COMPLEX_SHADING_RECT || TileType == TILE_MODE_SIMPLE_SHADING_RECT_TEXTURED || TileType == TILE_MODE_COMPLEX_SHADING_RECT_TEXTURED #if SUBSTRATE_ENABLED || TileType == TILE_MODE_SINGLE_SHADING_RECT || TileType == TILE_MODE_SINGLE_SHADING_RECT_TEXTURED #endif #if SUBSTRATE_ENABLED && SUBSTRATE_GBUFFER_FORMAT == 1 || TileType == TILE_MODE_COMPLEX_SPECIAL_SHADING_RECT || TileType == TILE_MODE_COMPLEX_SPECIAL_SHADING_RECT_TEXTURED #endif
```

<a id="sym-924415"></a>

## IsTexturedLightTileType

Shaders/Private/MegaLights/MegaLights.ush, строка 34 · function

```
bool IsTexturedLightTileType(uint TileType)
```

AST с фрагментами · строки 34–45

```
36 Возвращает TileType == TILE_MODE_SIMPLE_SHADING_RECT_TEXTURED || TileType == TILE_MODE_COMPLEX_SHADING_RECT_TEXTURED #if SUBSTRATE_ENABLED || TileType == TILE_MODE_SINGLE_SHADING_RECT_TEXTURED #endif #if SUBSTRATE_ENABLED && SUBSTRATE_GBUFFER_FORMAT == 1 || TileType == TILE_MODE_COMPLEX_SPECIAL_SHADING_RECT_TEXTURED #endif
```

<a id="sym-924416"></a>

## PrintTileTypeString

Shaders/Private/MegaLights/MegaLights.ush, строка 100 · function

```
void PrintTileTypeString(inout FDebugContext Context,uint TileType,FFontColor InColor=FontWhite)
```

AST · строки 100–122

```
102 Выбор ветви — switch (TileType)
104   Ветка TILE_MODE_SIMPLE_SHADING
104     Вызывает Print(Context, TEXT("Simple               "), InColor)
104     Выходит из ближайшего цикла или switch — break;
105   Ветка TILE_MODE_COMPLEX_SHADING
105     Вызывает Print(Context, TEXT("Complex              "), InColor)
105     Выходит из ближайшего цикла или switch — break;
106   Ветка TILE_MODE_SIMPLE_SHADING_RECT
106     Вызывает Print(Context, TEXT("Simple Rect          "), InColor)
106     Выходит из ближайшего цикла или switch — break;
107   Ветка TILE_MODE_COMPLEX_SHADING_RECT
107     Вызывает Print(Context, TEXT("Complex Rect         "), InColor)
107     Выходит из ближайшего цикла или switch — break;
108   Ветка TILE_MODE_SIMPLE_SHADING_RECT_TEXTURED
108     Вызывает Print(Context, TEXT("Simple Textured Rect "), InColor)
108     Выходит из ближайшего цикла или switch — break;
109   Ветка TILE_MODE_COMPLEX_SHADING_RECT_TEXTURED
109     Вызывает Print(Context, TEXT("Complex Textured Rect"), InColor)
109     Выходит из ближайшего цикла или switch — break;
110   Ветка TILE_MODE_EMPTY
110     Вызывает Print(Context, TEXT("Empty                "), InColor)
110     Выходит из ближайшего цикла или switch — break;
111   Ветка препроцессора — #if SUBSTRATE_ENABLED
112     Ветка TILE_MODE_SINGLE_SHADING
112       Вызывает Print(Context, TEXT("Single               "), InColor)
112       Выходит из ближайшего цикла или switch — break;
113     Ветка TILE_MODE_SINGLE_SHADING_RECT
113       Вызывает Print(Context, TEXT("Single Rect          "), InColor)
113       Выходит из ближайшего цикла или switch — break;
114     Ветка TILE_MODE_SINGLE_SHADING_RECT_TEXTURED
114       Вызывает Print(Context, TEXT("Single Textured Rect "), InColor)
114       Выходит из ближайшего цикла или switch — break;
116   Ветка препроцессора — #if SUBSTRATE_ENABLED && SUBSTRATE_GBUFFER_FORMAT == 1
117     Ветка TILE_MODE_COMPLEX_SPECIAL_SHADING
117       Вызывает Print(Context, TEXT("Complex Special      "), InColor)
117       Выходит из ближайшего цикла или switch — break;
118     Ветка TILE_MODE_COMPLEX_SPECIAL_SHADING_RECT
118       Вызывает Print(Context, TEXT("Complex Special Rect "), InColor)
118       Выходит из ближайшего цикла или switch — break;
119     Ветка TILE_MODE_COMPLEX_SPECIAL_SHADING_RECT_TEXTURED
119       Вызывает Print(Context, TEXT("Complex Sp.Text. Rect"), InColor)
119       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-924417"></a>

## GetDebugScreenCoord

Shaders/Private/MegaLights/MegaLights.ush, строка 127 · function

```
int2 GetDebugScreenCoord()
```

AST · строки 127–132

```
129 Объявляет — const int2 CursorPosition = all(DebugCursorPosition >= 0) ? DebugCursorPosition : View.CursorPosition * View.ViewResolutionFraction;
130 Объявляет — const int2 DebugScreenCoord = CursorPosition.x >= 0 ? View.ViewRectMin.xy + CursorPosition : -1;
131 Возвращает DebugScreenCoord
```

<a id="sym-924418"></a>

## GetDownsampleFactor

Shaders/Private/MegaLights/MegaLights.ush, строка 137 · function

```
uint2 GetDownsampleFactor()
```

AST · строки 137–140

```
139 Возвращает select(DownsampleFactor == 1, uint2(1, 1), uint2(2, 2))
```

<a id="sym-924419"></a>

## InitDebugContext

Shaders/Private/MegaLights/MegaLights.ush, строка 142 · function

```
FDebugContext InitDebugContext(uint2 ScreenCoord,bool bDownsampled,float2 StartPos,bool bDebugModeEnabled)
```

AST · строки 142–161

```
144 Объявляет — FDebugContext DebugContext;
146 Ветка препроцессора — #if DEBUG_MODE
147   Объявляет — int2 DebugScreenCoord = GetDebugScreenCoord();
148   Если (bDownsampled)
150     Обновляет DebugScreenCoord операцией /= с GetDownsampleFactor()
152   Записывает в DebugContext значение InitShaderPrintContext(bDebugModeEnabled && all(ScreenCoord == DebugScreenCoord), StartPos)
154   Если (DebugContext.IsDrawLocked())
156     Записывает в DebugContext.bIsActive значение false
160 Возвращает DebugContext
```

<a id="sym-924420"></a>

## InitDebugContext

Shaders/Private/MegaLights/MegaLights.ush, строка 163 · function

```
FDebugContext InitDebugContext(uint2 ScreenCoord,bool bDownsampled,float2 StartPos)
```

Возвращает результат InitDebugContext с аргументами ScreenCoord, bDownsampled, StartPos, /*bDebugModeEnabled*/ true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает InitDebugContext(ScreenCoord, bDownsampled, StartPos, /*bDebugModeEnabled*/ true)
```

<a id="sym-924421"></a>

## InitDebugContext

Shaders/Private/MegaLights/MegaLights.ush, строка 168 · function

```
FDebugContext InitDebugContext(bool bActive,float2 StartPos)
```

AST · строки 168–182

```
170 Объявляет — FDebugContext DebugContext;
172 Ветка препроцессора — #if DEBUG_MODE
173   Записывает в DebugContext значение InitShaderPrintContext(bActive, StartPos)
175   Если (DebugContext.IsDrawLocked())
177     Записывает в DebugContext.bIsActive значение false
181 Возвращает DebugContext
```

<a id="sym-924422"></a>

## PackTile

Shaders/Private/MegaLights/MegaLights.ush, строка 184 · function

```
uint PackTile(uint2 TileCoord)
```

AST · строки 184–187

```
186 Возвращает TileCoord.x | (TileCoord.y << 16)
```

<a id="sym-924423"></a>

## UnpackTile

Shaders/Private/MegaLights/MegaLights.ush, строка 189 · function

```
uint2 UnpackTile(uint PackedTile)
```

Возвращает результат uint2 с аргументами PackedTile & 0xFFFF, PackedTile >> 16. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает uint2(PackedTile & 0xFFFF, PackedTile >> 16)
```

<a id="sym-924424"></a>

## BitFieldSetU32

Shaders/Private/MegaLights/MegaLights.ush, строка 194 · function

```
void BitFieldSetU32(inout uint Packed,uint V,uint Size,uint Offset)
```

AST · строки 194–197

```
196 Обновляет Packed операцией |= с (V & BitFieldMaskU32(Size, 0)) << Offset
```

<a id="sym-924425"></a>

## InitLightSample

Shaders/Private/MegaLights/MegaLights.ush, строка 208 · function

```
FLightSample InitLightSample()
```

AST · строки 208–217

```
210 Объявляет — FLightSample LightSample;
211 Записывает в LightSample.LocalLightIndex значение MAX_LOCAL_LIGHT_INDEX
212 Записывает в LightSample.Weight значение 0.0f
213 Записывает в LightSample.bVisible значение false
214 Записывает в LightSample.bGuidedAsVisible значение false
215 Записывает в LightSample.bCastVolumetricShadow значение true
216 Возвращает LightSample
```

<a id="sym-924426"></a>

## PackLightSample

Shaders/Private/MegaLights/MegaLights.ush, строка 219 · function

```
uint PackLightSample(FLightSample LightSample)
```

AST · строки 219–231

```
221 Объявляет — uint PackedLightSample = 0;
223 Вызывает BitFieldSetU32(PackedLightSample, LightSample.LocalLightIndex, 15, 0)
224 Вызывает BitFieldSetU32(PackedLightSample, LightSample.bCastVolumetricShadow ? 1u : 0u, 1, 15)
226 Обновляет PackedLightSample операцией |= с (f32tof16(LightSample.Weight) & 0x7FFE) << 16
227 Вызывает BitFieldSetU32(PackedLightSample, LightSample.bGuidedAsVisible ? 1u : 0u, 1, 16)
228 Вызывает BitFieldSetU32(PackedLightSample, LightSample.bVisible ? 1u : 0u, 1, 31)
230 Возвращает PackedLightSample
```

<a id="sym-924427"></a>

## UnpackLightSample

Shaders/Private/MegaLights/MegaLights.ush, строка 233 · function

```
FLightSample UnpackLightSample(uint PackedLightSample)
```

AST · строки 233–245

```
235 Объявляет — FLightSample LightSample = InitLightSample();
237 Записывает в LightSample.LocalLightIndex значение BitFieldExtractU32(PackedLightSample, 15, 0)
238 Записывает в LightSample.bCastVolumetricShadow значение BitFieldExtractU32(PackedLightSample, 1, 15) ? true : false
240 Записывает в LightSample.Weight значение f16tof32((PackedLightSample >> 16) & 0x7FFE)
241 Записывает в LightSample.bGuidedAsVisible значение BitFieldExtractU32(PackedLightSample, 1, 16) ? true : false
242 Записывает в LightSample.bVisible значение BitFieldExtractU32(PackedLightSample, 1, 31) ? true : false
244 Возвращает LightSample
```

<a id="sym-924428"></a>

## FLightSampleRay::IsHair

Shaders/Private/MegaLights/MegaLights.ush, строка 262 · function

```
bool FLightSampleRay::IsHair()
```

Результат определяет оператор == для левого операнда RayType и правого операнда LIGHT_SAMPLE_RAY_TYPE_HAIR.

AST · строки 262–265

```
264 Возвращает RayType == LIGHT_SAMPLE_RAY_TYPE_HAIR
```

<a id="sym-924429"></a>

## FLightSampleRay::IsTwoSided

Shaders/Private/MegaLights/MegaLights.ush, строка 267 · function

```
bool FLightSampleRay::IsTwoSided()
```

Результат определяет оператор == для левого операнда RayType и правого операнда LIGHT_SAMPLE_RAY_TYPE_TWO_SIDED.

AST · строки 267–270

```
269 Возвращает RayType == LIGHT_SAMPLE_RAY_TYPE_TWO_SIDED
```

<a id="sym-924430"></a>

## FLightSampleRay::IsTransmission

Shaders/Private/MegaLights/MegaLights.ush, строка 272 · function

```
bool FLightSampleRay::IsTransmission()
```

Результат определяет оператор == для левого операнда RayType и правого операнда LIGHT_SAMPLE_RAY_TYPE_TRANSMISSION.

AST · строки 272–275

```
274 Возвращает RayType == LIGHT_SAMPLE_RAY_TYPE_TRANSMISSION
```

<a id="sym-924431"></a>

## InitLightSampleRay

Shaders/Private/MegaLights/MegaLights.ush, строка 278 · function

```
FLightSampleRay InitLightSampleRay()
```

AST · строки 278–287

```
280 Объявляет — FLightSampleRay LightSampleRay;
281 Записывает в LightSampleRay.UV значение 0.5f
282 Записывает в LightSampleRay.RayDistance значение 0.0f
283 Записывает в LightSampleRay.RayType значение LIGHT_SAMPLE_RAY_TYPE_DEFAULT
284 Записывает в LightSampleRay.bIsFirstPerson значение false
285 Записывает в LightSampleRay.bCompleted значение true
286 Возвращает LightSampleRay
```

<a id="sym-924432"></a>

## PackLightSampleRay

Shaders/Private/MegaLights/MegaLights.ush, строка 289 · function

```
uint PackLightSampleRay(FLightSampleRay LightSampleRay)
```

AST · строки 289–303

```
291 Объявляет — uint Packed = 0;
293 Вызывает BitFieldSetU32(Packed, f32tof16(LightSampleRay.RayDistance), 15, 0)
294 Вызывает BitFieldSetU32(Packed, LightSampleRay.bCompleted ? 1u : 0u, 1, 15)
296 Вызывает BitFieldSetU32(Packed, uint(LightSampleRay.UV.x * 0x3F + 0.5f), 6, 16)
297 Вызывает BitFieldSetU32(Packed, uint(LightSampleRay.UV.y * 0x3F + 0.5f), 6, 22)
298 Вызывает BitFieldSetU32(Packed, LightSampleRay.bIsFirstPerson ? 1u : 0u, 1, 28)
300 Вызывает BitFieldSetU32(Packed, LightSampleRay.RayType, 2, 30)
302 Возвращает Packed
```

<a id="sym-924433"></a>

## UnpackLightSampleRay

Shaders/Private/MegaLights/MegaLights.ush, строка 305 · function

```
FLightSampleRay UnpackLightSampleRay(uint Packed)
```

AST · строки 305–318

```
307 Объявляет — FLightSampleRay LightSampleRay = InitLightSampleRay();
309 Записывает в LightSampleRay.RayDistance значение f16tof32(BitFieldExtractU32(Packed, 15, 0))
310 Записывает в LightSampleRay.bCompleted значение BitFieldExtractU32(Packed, 1, 15) ? true : false
312 Записывает в LightSampleRay.UV.x значение BitFieldExtractU32(Packed, 6, 16) / float(0x3F)
313 Записывает в LightSampleRay.UV.y значение BitFieldExtractU32(Packed, 6, 22) / float(0x3F)
314 Записывает в LightSampleRay.bIsFirstPerson значение BitFieldExtractU32(Packed, 1, 28) && HAS_FIRST_PERSON_GBUFFER_BIT ? true : false
315 Записывает в LightSampleRay.RayType значение BitFieldExtractU32(Packed, 2, 30)
317 Возвращает LightSampleRay
```

<a id="sym-924434"></a>

## InitVolumeLightSampleRay

Shaders/Private/MegaLights/MegaLights.ush, строка 325 · function

```
FVolumeLightSampleRay InitVolumeLightSampleRay()
```

AST · строки 325–330

```
327 Объявляет — FVolumeLightSampleRay VolumeLightSampleRay;
328 Записывает в VolumeLightSampleRay.bCompleted значение true
329 Возвращает VolumeLightSampleRay
```

<a id="sym-924435"></a>

## PackVolumeLightSampleRay

Shaders/Private/MegaLights/MegaLights.ush, строка 332 · function

```
uint PackVolumeLightSampleRay(FVolumeLightSampleRay VolumeLightSampleRay)
```

AST · строки 332–339

```
334 Объявляет — uint Packed = 0;
336 Обновляет Packed операцией |= с VolumeLightSampleRay.bCompleted ? 0x1 : 0
338 Возвращает Packed
```

<a id="sym-924436"></a>

## UnpackVolumeLightSampleRay

Shaders/Private/MegaLights/MegaLights.ush, строка 341 · function

```
FVolumeLightSampleRay UnpackVolumeLightSampleRay(uint Packed)
```

AST · строки 341–348

```
343 Объявляет — FVolumeLightSampleRay VolumeLightSampleRay = InitVolumeLightSampleRay();
345 Записывает в VolumeLightSampleRay.bCompleted значение Packed & 0x1 ? true : false
347 Возвращает VolumeLightSampleRay
```

<a id="sym-924437"></a>

## GetSampleScreenCoordJitter

Shaders/Private/MegaLights/MegaLights.ush, строка 355 · function

```
uint2 GetSampleScreenCoordJitter(uint2 DownsampledScreenCoord)
```

AST · строки 355–372

```
357 Объявляет — uint2 Jitter = 0;
359 Если (DownsampleFactor.x != 1)
361   Если (DownsampleFactor.y != 1)
363     Записывает в Jitter значение GetDownsampleJitter2x2(DownsampledScreenCoord)
365   Иначе
367     Записывает в Jitter значение GetDownsampleJitter2x1(DownsampledScreenCoord)
371 Возвращает Jitter
```

<a id="sym-924438"></a>

## DownsampledScreenCoordToScreenCoord

Shaders/Private/MegaLights/MegaLights.ush, строка 374 · function

```
uint2 DownsampledScreenCoordToScreenCoord(uint2 DownsampledScreenCoord)
```

AST · строки 374–377

```
376 Возвращает DownsampledScreenCoord * GetDownsampleFactor() + GetSampleScreenCoordJitter(DownsampledScreenCoord)
```

<a id="sym-924439"></a>

## DownsampledScreenCoordToScreenUV

Shaders/Private/MegaLights/MegaLights.ush, строка 379 · function

```
float2 DownsampledScreenCoordToScreenUV(uint2 DownsampledScreenCoord)
```

AST · строки 379–384

```
381 Объявляет — uint2 ScreenCoord = DownsampledScreenCoordToScreenCoord(DownsampledScreenCoord);
382 Объявляет — float2 ScreenUV = (ScreenCoord + 0.5f) * View.BufferSizeAndInvSize.zw;
383 Возвращает ScreenUV
```

<a id="sym-924440"></a>

## SampleCoordToDownsampledScreenCoord

Shaders/Private/MegaLights/MegaLights.ush, строка 388 · function

```
uint2 SampleCoordToDownsampledScreenCoord(uint2 SampleCoord)
```

AST · строки 388–392

```
391 Возвращает SampleCoord >> NumSamplesPerPixelDivideShift
```

<a id="sym-924441"></a>

## SampleCoordToDownsampledVolumeCoord

Shaders/Private/MegaLights/MegaLights.ush, строка 396 · function

```
uint3 SampleCoordToDownsampledVolumeCoord(uint3 SampleCoord)
```

AST · строки 396–400

```
399 Возвращает SampleCoord >> NumSamplesPerVoxelDivideShift
```

<a id="sym-924442"></a>

## SampleCoordToScreenCoord

Shaders/Private/MegaLights/MegaLights.ush, строка 402 · function

```
uint2 SampleCoordToScreenCoord(uint2 SampleCoord)
```

AST · строки 402–406

```
404 Объявляет — uint2 DownsampledScreenCoord = SampleCoordToDownsampledScreenCoord(SampleCoord);
405 Возвращает DownsampledScreenCoord * GetDownsampleFactor() + GetSampleScreenCoordJitter(DownsampledScreenCoord)
```

<a id="sym-924443"></a>

## SmoothFalloffMask

Shaders/Private/MegaLights/MegaLights.ush, строка 409 · function

```
float SmoothFalloffMask(float X,float Treshold)
```

AST · строки 409–420

```
411 Объявляет — float Mask = 1.0;
413 Если (X > 0.0)
415   Объявляет — float NormalizedX = Pow4(Treshold / X);
416   Записывает в Mask значение Pow2(saturate(1.0 - NormalizedX))
419 Возвращает Mask
```

<a id="sym-924444"></a>

## GetVolumetricCloudShadowFactor

Shaders/Private/MegaLights/MegaLights.ush, строка 425 · function

```
float GetVolumetricCloudShadowFactor(float3 TranslatedWorldPosition,int ForwardLightIndex,FDeferredLightData LightData)
```

AST · строки 425–435

```
427 Ветка препроцессора — #if USE_CLOUD_TRANSMITTANCE
428   Если (bCloudShadowEnabled && SelectedForwardDirectionalLightIndex == ForwardLightIndex && !LightData.bRadialLight)
430     Объявляет — float UnusedOpticalDepth = 0.0f;
431     Возвращает lerp(1.0f, GetCloudVolumetricShadow(TranslatedWorldPosition, CloudShadowmapTranslatedWorldToLightClipMatrix, CloudShadowmapFarDepthKm, CloudShadowmapTexture, CloudShadowmapSampler, UnusedOpticalDepth), CloudShadowmapStrength)
434 Возвращает 1.0f
```

<a id="sym-924445"></a>

## GetNumTiles

Shaders/Private/MegaLights/MegaLightsDebug.usf, строка 19 · function

```
uint GetNumTiles(uint TileType)
```

AST · строки 19–22

```
21 Возвращает (DebugTileClassificationMode % 2 == 1) ? TileAllocator[TileType] : DownsampledTileAllocator[TileType]
```

<a id="sym-924446"></a>

## GetUnpackedTileData

Shaders/Private/MegaLights/MegaLightsDebug.usf, строка 24 · function

```
uint2 GetUnpackedTileData(uint TileType,uint TileIndex)
```

AST · строки 24–34

```
26 Если (DebugTileClassificationMode % 2 == 1)
28   Возвращает UnpackTile(TileData[TileIndex + TileType * TileDataStride])
30 Иначе
32   Возвращает UnpackTile(DownsampledTileData[TileIndex + TileType * DownsampledTileDataStride])
```

<a id="sym-924447"></a>

## GetTileTypeColor

Shaders/Private/MegaLights/MegaLightsDebug.usf, строка 36 · function

```
float4 GetTileTypeColor(uint TileType)
```

AST · строки 36–82

```
38 Объявляет — float4 Color = ColorMagenta;
40 Выбор ветви — switch (TileType)
42   Ветка TILE_MODE_SIMPLE_SHADING
43   Ветка TILE_MODE_SIMPLE_SHADING_RECT
44   Ветка TILE_MODE_SIMPLE_SHADING_RECT_TEXTURED
45     Записывает в Color значение ColorLightGreen
46     Выходит из ближайшего цикла или switch — break;
48   Ветка TILE_MODE_SINGLE_SHADING
49   Ветка TILE_MODE_SINGLE_SHADING_RECT
50   Ветка TILE_MODE_SINGLE_SHADING_RECT_TEXTURED
51     Записывает в Color значение ColorYellow
52     Выходит из ближайшего цикла или switch — break;
54   Ветка TILE_MODE_COMPLEX_SHADING
55   Ветка TILE_MODE_COMPLEX_SHADING_RECT
56   Ветка TILE_MODE_COMPLEX_SHADING_RECT_TEXTURED
57     Записывает в Color значение ColorLightRed
58     Выходит из ближайшего цикла или switch — break;
60   Ветка TILE_MODE_COMPLEX_SPECIAL_SHADING
61   Ветка TILE_MODE_COMPLEX_SPECIAL_SHADING_RECT
62   Ветка TILE_MODE_COMPLEX_SPECIAL_SHADING_RECT_TEXTURED
63     Записывает в Color значение ColorPurple
64     Выходит из ближайшего цикла или switch — break;
66   Ветка TILE_MODE_EMPTY
67     Записывает в Color значение ColorSilver
68     Выходит из ближайшего цикла или switch — break;
69 Операция — ;
71 Если (IsRectLightTileType(TileType))
73   Записывает в Color значение lerp(Color, ColorRed, 0.2f)
76 Если (IsTexturedLightTileType(TileType))
78   Записывает в Color значение lerp(Color, ColorRed, 0.2f)
81 Возвращает float4(Color.xyz, 0.75f)
```

<a id="sym-924448"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsDebug.usf, строка 102 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 102–102

```
102 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924449"></a>

## PrintTileTypeString

Shaders/Private/MegaLights/MegaLightsDebug.usf, строка 103 · prototype

```
PrintTileTypeString(DebugContext,TileType,Color)
```

Вхождение вызова · строки 103–103

```
103 В теле другой функции вызывается PrintTileTypeString(DebugContext, TileType, Color). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924450"></a>

## Print

Shaders/Private/MegaLights/MegaLightsDebug.usf, строка 105 · prototype

```
Print(DebugContext,GetNumTiles (TileType),FontValue)
```

Вхождение вызова · строки 105–105

```
105 В теле другой функции вызывается Print(DebugContext, GetNumTiles(TileType), FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924451"></a>

## LinearStep

Shaders/Private/MegaLights/MegaLightsDenoiser.ush, строка 7 · function

```
half LinearStep(half Edge0,half Edge1,half X)
```

AST · строки 7–10

```
9 Возвращает saturate((X - Edge0) / (Edge1 - Edge0))
```

<a id="sym-924452"></a>

## ShadingConfidenceToMaxFramesAccumulated

Shaders/Private/MegaLights/MegaLightsDenoiser.ush, строка 12 · function

```
half ShadingConfidenceToMaxFramesAccumulated(half ShadingConfidence,half TemporalMaxFramesAccumulated)
```

AST · строки 12–16

```
14 Объявляет — half MaxConfidenceFrames = ShadingConfidence > 0.0 ? 1.0 / (ShadingConfidence * 0.5) : TemporalMaxFramesAccumulated;
15 Возвращает MaxConfidenceFrames
```

<a id="sym-924453"></a>

## PackNumFramesAccumulated

Shaders/Private/MegaLights/MegaLightsDenoiser.ush, строка 19 · function

```
uint PackNumFramesAccumulated(half X)
```

AST · строки 19–22

```
21 Возвращает X * 8.0 + 0.5
```

<a id="sym-924454"></a>

## UnpackNumFramesAccumulated

Shaders/Private/MegaLights/MegaLightsDenoiser.ush, строка 24 · function

```
half UnpackNumFramesAccumulated(uint X)
```

AST · строки 24–27

```
26 Возвращает X / 8.0
```

<a id="sym-924455"></a>

## GroupActiveAnyAllTrue

Shaders/Private/MegaLights/MegaLightsDenoiserSpatial.usf, строка 52 · function

```
void GroupActiveAnyAllTrue(inout bool bAnyTrue,inout bool bAllTrue)
```

AST · строки 52–80

```
54 Объявляет — bool bWaveFirstLane = true;
56 Ветка препроцессора — #if FEATURE_LEVEL >= FEATURE_LEVEL_SM6 || PLATFORM_SUPPORTS_SM6_0_WAVE_OPERATIONS
57   Записывает в bAnyTrue значение WaveActiveAnyTrue(bAnyTrue)
58   Записывает в bAllTrue значение WaveActiveAllTrue(bAllTrue)
60   Если (WaveGetLaneCount() >= THREADGROUP_SIZE * THREADGROUP_SIZE)
62     Завершает вызов без значения
65   Записывает в bWaveFirstLane значение WaveIsFirstLane()
68 Записывает в SharedGroupDword значение 1
69 Вызывает GroupMemoryBarrierWithGroupSync()
71 Если (bWaveFirstLane)
73   Вызывает InterlockedOr(SharedGroupDword, bAnyTrue ? 2 : 0)
74   Вызывает InterlockedAnd(SharedGroupDword, bAllTrue ? 3 : 2)
76 Вызывает GroupMemoryBarrierWithGroupSync()
78 Записывает в bAnyTrue значение (SharedGroupDword & 0x2) != 0
79 Записывает в bAllTrue значение (SharedGroupDword & 0x1) != 0
```

<a id="sym-924456"></a>

## GetHistoryConfidenceSpatialStdDev

Shaders/Private/MegaLights/MegaLightsDenoiserSpatial.usf, строка 87 · function

```
float2 GetHistoryConfidenceSpatialStdDev(uint2 LocalCoord,inout FDebugContext DebugContext)
```

AST · строки 87–121

```
89 Объявляет — float2 WeightSum = 0.0;
90 Объявляет — float2 SampleSum = 0.0;
91 Объявляет — float2 SampleSqSum = 0.0;
93 Объявляет — const int KernelSize = 2;
94 Цикл — for (int NeighborOffsetY = -KernelSize; NeighborOffsetY <= KernelSize; ++NeighborOffsetY)
96   Цикл — for (int NeighborOffsetX = -KernelSize; NeighborOffsetX <= KernelSize; ++NeighborOffsetX)
98     Объявляет — const bool bCenter = NeighborOffsetX == 0 && NeighborOffsetY == 0;
99     Объявляет — const bool bCorner = abs(NeighborOffsetX) == KernelSize && abs(NeighborOffsetY) == KernelSize;
103     Если (!bCenter && !bCorner)
105       Объявляет — uint2 SharedCoord = LocalCoord + SHARED_TILE_BORDER + int2(NeighborOffsetX, NeighborOffsetY);
106       Объявляет — float2 NeighborSample = SharedHistoryConfidence[SharedCoord.y][SharedCoord.x];
108       Обновляет SampleSum операцией += с NeighborSample
109       Обновляет SampleSqSum операцией += с NeighborSample * NeighborSample
110       Обновляет WeightSum операцией += с float2(1.0, 1.0)
115 Объявляет — float2 M1 = SampleSum / WeightSum;
116 Объявляет — float2 M2 = SampleSqSum / WeightSum;
117 Объявляет — float2 Variance = max(M2 - M1 * M1, 0.0);
118 Объявляет — float2 StdDev = sqrt(Variance);
120 Возвращает StdDev
```

<a id="sym-924457"></a>

## TonemapLighting

Shaders/Private/MegaLights/MegaLightsDenoiserSpatial.usf, строка 123 · function

```
float3 TonemapLighting(float3 Lighting,float DisocclusionFactor)
```

AST · строки 123–127

```
125 Возвращает Lighting
```

<a id="sym-924458"></a>

## InverseTonemapLighting

Shaders/Private/MegaLights/MegaLightsDenoiserSpatial.usf, строка 129 · function

```
float3 InverseTonemapLighting(float3 TonemappedLighting,float DisocclusionFactor)
```

AST · строки 129–133

```
131 Возвращает TonemappedLighting
```

<a id="sym-924459"></a>

## PackLightingMoments

Shaders/Private/MegaLights/MegaLightsDenoiserSpatial.usf, строка 135 · function

```
uint2 PackLightingMoments(float4 Moments)
```

AST · строки 135–141

```
137 Объявляет — uint2 Packed;
138 Записывает в Packed.x значение f32tof16(Moments.x) | (f32tof16(Moments.y) << 16)
139 Записывает в Packed.y значение f32tof16(Moments.z) | (f32tof16(Moments.w) << 16)
140 Возвращает Packed
```

<a id="sym-924460"></a>

## UnpackLightingMoments

Shaders/Private/MegaLights/MegaLightsDenoiserSpatial.usf, строка 143 · function

```
float4 UnpackLightingMoments(uint2 Packed)
```

AST · строки 143–149

```
145 Объявляет — float4 Moments;
146 Записывает в Moments.xy значение float2(f16tof32(Packed.x & 0xFFFF), f16tof32(Packed.x >> 16))
147 Записывает в Moments.zw значение float2(f16tof32(Packed.y & 0xFFFF), f16tof32(Packed.y >> 16))
148 Возвращает Moments
```

<a id="sym-924461"></a>

## GroupActiveAnyAllTrue

Shaders/Private/MegaLights/MegaLightsDenoiserSpatial.usf, строка 278 · prototype

```
GroupActiveAnyAllTrue(bAnyDisocclusion,bAllDisocclusion)
```

Вхождение вызова · строки 278–278

```
278 В теле другой функции вызывается GroupActiveAnyAllTrue(bAnyDisocclusion, bAllDisocclusion). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924462"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/MegaLights/MegaLightsDenoiserSpatial.usf, строка 330 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-924463"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsDenoiserSpatial.usf, строка 424 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 424–424

```
424 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924464"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsDenoiserSpatial.usf, строка 427 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 427–427

```
427 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924465"></a>

## Print

Shaders/Private/MegaLights/MegaLightsDenoiserSpatial.usf, строка 429 · prototype

```
Print(DebugContext,CenterDiffuseStdDev,FontValue)
```

Вхождение вызова · строки 429–429

```
429 В теле другой функции вызывается Print(DebugContext, CenterDiffuseStdDev, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924466"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsDenoiserSpatial.usf, строка 430 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 430–430

```
430 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924467"></a>

## Print

Shaders/Private/MegaLights/MegaLightsDenoiserSpatial.usf, строка 432 · prototype

```
Print(DebugContext,CenterSpecularStdDev,FontValue)
```

Вхождение вызова · строки 432–432

```
432 В теле другой функции вызывается Print(DebugContext, CenterSpecularStdDev, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924468"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsDenoiserSpatial.usf, строка 433 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 433–433

```
433 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924469"></a>

## Print

Shaders/Private/MegaLights/MegaLightsDenoiserSpatial.usf, строка 435 · prototype

```
Print(DebugContext,NumFramesAccumulated,FontValue)
```

Вхождение вызова · строки 435–435

```
435 В теле другой функции вызывается Print(DebugContext, NumFramesAccumulated, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924470"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsDenoiserSpatial.usf, строка 436 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 436–436

```
436 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924471"></a>

## Print

Shaders/Private/MegaLights/MegaLightsDenoiserSpatial.usf, строка 438 · prototype

```
Print(DebugContext,MaxConfidenceFrames,FontValue)
```

Вхождение вызова · строки 438–438

```
438 В теле другой функции вызывается Print(DebugContext, MaxConfidenceFrames, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924472"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsDenoiserSpatial.usf, строка 439 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 439–439

```
439 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924473"></a>

## Print

Shaders/Private/MegaLights/MegaLightsDenoiserSpatial.usf, строка 441 · prototype

```
Print(DebugContext,DisocclusionFactor,FontValue)
```

Вхождение вызова · строки 441–441

```
441 В теле другой функции вызывается Print(DebugContext, DisocclusionFactor, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924474"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsDenoiserSpatial.usf, строка 442 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 442–442

```
442 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924475"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsDenoiserSpatial.usf, строка 445 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 445–445

```
445 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924476"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsDenoiserSpatial.usf, строка 580 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 580–580

```
580 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924477"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsDenoiserSpatial.usf, строка 583 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 583–583

```
583 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924478"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsDenoiserSpatial.usf, строка 586 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 586–586

```
586 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924479"></a>

## AccumulateSeparatedSubsurfaceDiffuse

Shaders/Private/MegaLights/MegaLightsDenoiserSpatial.usf, строка 594 · prototype

```
AccumulateSeparatedSubsurfaceDiffuse(ScreenCoord,AccumulatedSceneColor)
```

Вхождение вызова · строки 594–594

```
594 В теле другой функции вызывается AccumulateSeparatedSubsurfaceDiffuse(ScreenCoord, AccumulatedSceneColor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924480"></a>

## AddTextBackground

Shaders/Private/MegaLights/MegaLightsDenoiserSpatial.usf, строка 616 · prototype

```
AddTextBackground(DebugContext,FontBackground)
```

Вхождение вызова · строки 616–616

```
616 В теле другой функции вызывается AddTextBackground(DebugContext, FontBackground). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924481"></a>

## PackDiffuseAndSpecularWithWeight

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 81 · function

```
PACKED_LIGHTING_TYPE PackDiffuseAndSpecularWithWeight(LIGHTING_TYPE Lighting,half2 Weight)
```

AST · строки 81–94

```
83 Объявляет — PACKED_LIGHTING_TYPE Packed;
85 Ветка препроцессора — #if PLATFORM_SUPPORTS_REAL_TYPES
86   Записывает в Packed значение half4x2(Lighting, Weight)
87   Ветка препроцессора — #else
88     Записывает в Packed.x значение (f32tof16(dpv_hi(Lighting).x) << 16) | f32tof16(dpv_lo(Lighting).x)
89     Записывает в Packed.y значение (f32tof16(dpv_hi(Lighting).y) << 16) | f32tof16(dpv_lo(Lighting).y)
90     Записывает в Packed.z значение (f32tof16(dpv_hi(Lighting).z) << 16) | f32tof16(dpv_lo(Lighting).z)
91     Записывает в Packed.w значение (f32tof16(Weight.y) << 16) | f32tof16(Weight.x)
93 Возвращает Packed
```

<a id="sym-924482"></a>

## UnpackDiffuseAndSpecular

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 96 · function

```
LIGHTING_TYPE UnpackDiffuseAndSpecular(PACKED_LIGHTING_TYPE Packed)
```

AST · строки 96–108

```
98 Объявляет — LIGHTING_TYPE Lighting;
100 Ветка препроцессора — #if PLATFORM_SUPPORTS_REAL_TYPES
101   Записывает в Lighting значение dpv_interleave_registers(dpv_lo(Packed).xyz, dpv_hi(Packed).xyz)
102   Ветка препроцессора — #else
103     Записывает в Lighting[0] значение float2(f16tof32(Packed.x & 0xFFFF), f16tof32(Packed.x >> 16))
104     Записывает в Lighting[1] значение float2(f16tof32(Packed.y & 0xFFFF), f16tof32(Packed.y >> 16))
105     Записывает в Lighting[2] значение float2(f16tof32(Packed.z & 0xFFFF), f16tof32(Packed.z >> 16))
107 Возвращает Lighting
```

<a id="sym-924483"></a>

## UnpackDiffuseAndSpecularWeight

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 110 · function

```
half2 UnpackDiffuseAndSpecularWeight(PACKED_LIGHTING_TYPE Packed)
```

AST · строки 110–120

```
112 Объявляет — half2 Weight;
114 Ветка препроцессора — #if PLATFORM_SUPPORTS_REAL_TYPES
115   Записывает в Weight значение Packed[3]
116   Ветка препроцессора — #else
117     Записывает в Weight значение float2(f16tof32(Packed.w & 0xFFFF), f16tof32(Packed.w >> 16))
119 Возвращает Weight
```

<a id="sym-924484"></a>

## GetNeighborhood

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 123 · function

```
void GetNeighborhood(uint2 LocalCoord,LIGHTING_TYPE CenterSample,inout FNeighborhood Neighborhood,half NeighborhoodClampScale,inout FDebugContext DebugContext)
```

AST · строки 123–174

```
130 Объявляет — half2 WeightSum = half2(1.0, 1.0);
131 Объявляет — LIGHTING_TYPE SampleSum = CenterSample;
132 Объявляет — LIGHTING_TYPE DeltaSqSum = (LIGHTING_TYPE)0;
134 Объявляет — const int KernelSize = 2;
135 Цикл — for (int NeighborOffsetY = -KernelSize; NeighborOffsetY <= KernelSize; ++NeighborOffsetY)
137   Цикл — for (int NeighborOffsetX = -KernelSize; NeighborOffsetX <= KernelSize; ++NeighborOffsetX)
139     Объявляет — const bool bCenter = NeighborOffsetX == 0 && NeighborOffsetY == 0;
140     Объявляет — const bool bCorner = abs(NeighborOffsetX) == KernelSize && abs(NeighborOffsetY) == KernelSize;
144     Если (!bCenter && !bCorner)
146       Объявляет — uint2 SharedCoord = LocalCoord + SHARED_TILE_BORDER + int2(NeighborOffsetX, NeighborOffsetY);
147       Объявляет — PACKED_LIGHTING_TYPE PackedLighting = SharedResolvedLightingYCoCg[SharedCoord.y][SharedCoord.x];
148       Объявляет — LIGHTING_TYPE NeighborSample = UnpackDiffuseAndSpecular(PackedLighting);
150       Объявляет — LIGHTING_TYPE Delta = NeighborSample - CenterSample;
151       Обновляет SampleSum операцией += с NeighborSample
152       Обновляет DeltaSqSum операцией += с Delta * Delta
153       Обновляет WeightSum операцией += с UnpackDiffuseAndSpecularWeight(PackedLighting)
158 Объявляет — LIGHTING_TYPE M1 = dpv_scale(SampleSum, rcp(WeightSum));
159 Объявляет — LIGHTING_TYPE DeltaMean = M1 - CenterSample;
160 Объявляет — LIGHTING_TYPE Variance = dpv_scale(DeltaSqSum, rcp(WeightSum)) - DeltaMean * DeltaMean;
161 Записывает в Variance значение dpv_interleave_registers(max(dpv_lo(Variance), half(0.0)), max(dpv_hi(Variance), half(0.0)))
162 Объявляет — LIGHTING_TYPE StdDev = sqrt(Variance);
164 Записывает в Neighborhood значение (FNeighborhood)0
165 Записывает в Neighborhood.Min значение M1 - NeighborhoodClampScale * StdDev
166 Записывает в Neighborhood.Max значение M1 + NeighborhoodClampScale * StdDev
170 Записывает в Neighborhood.Min значение dpv_min(Neighborhood.Min, CenterSample)
171 Записывает в Neighborhood.Max значение dpv_max(Neighborhood.Max, CenterSample)
173 Записывает в Neighborhood.Extent значение (Neighborhood.Max - Neighborhood.Min) * half(0.5)
```

<a id="sym-924485"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 232 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-924486"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 248 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 248–248

```
248 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924487"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 252 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 252–252

```
252 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924488"></a>

## Print

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 254 · prototype

```
Print(DebugContext,dpv_lo (ResolvedLighting),FontValue)
```

Вхождение вызова · строки 254–254

```
254 В теле другой функции вызывается Print(DebugContext, dpv_lo(ResolvedLighting), FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924489"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 255 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 255–255

```
255 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924490"></a>

## Print

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 257 · prototype

```
Print(DebugContext,dpv_hi (ResolvedLighting),FontValue)
```

Вхождение вызова · строки 257–257

```
257 В теле другой функции вызывается Print(DebugContext, dpv_hi(ResolvedLighting), FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924491"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 310 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 310–310

```
310 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924492"></a>

## Print

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 312 · prototype

```
Print(DebugContext,HistoryWeights,FontValue)
```

Вхождение вызова · строки 312–312

```
312 В теле другой функции вызывается Print(DebugContext, HistoryWeights, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924493"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 313 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 313–313

```
313 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924494"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 471 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 471–471

```
471 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924495"></a>

## Print

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 473 · prototype

```
Print(DebugContext,NeighborhoodClampScale,FontValue)
```

Вхождение вызова · строки 473–473

```
473 В теле другой функции вызывается Print(DebugContext, NeighborhoodClampScale, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924496"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 474 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 474–474

```
474 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924497"></a>

## Print

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 476 · prototype

```
Print(DebugContext,NumFramesAccumulated,FontValue)
```

Вхождение вызова · строки 476–476

```
476 В теле другой функции вызывается Print(DebugContext, NumFramesAccumulated, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924498"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 477 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 477–477

```
477 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924499"></a>

## Print

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 479 · prototype

```
Print(DebugContext,DiffuseVariance,FontValue)
```

Вхождение вызова · строки 479–479

```
479 В теле другой функции вызывается Print(DebugContext, DiffuseVariance, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924500"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 480 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 480–480

```
480 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924501"></a>

## Print

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 482 · prototype

```
Print(DebugContext,SpecularVariance,FontValue)
```

Вхождение вызова · строки 482–482

```
482 В теле другой функции вызывается Print(DebugContext, SpecularVariance, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924502"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 483 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 483–483

```
483 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924503"></a>

## Print

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 485 · prototype

```
Print(DebugContext,DiffuseLighting,FontValue)
```

Вхождение вызова · строки 485–485

```
485 В теле другой функции вызывается Print(DebugContext, DiffuseLighting, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924504"></a>

## Print

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 486 · prototype

```
Print(DebugContext,Luminance (DiffuseLighting),FontValue)
```

Вхождение вызова · строки 486–486

```
486 В теле другой функции вызывается Print(DebugContext, Luminance(DiffuseLighting), FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924505"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 487 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 487–487

```
487 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924506"></a>

## Print

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 489 · prototype

```
Print(DebugContext,SpecularLighting,FontValue)
```

Вхождение вызова · строки 489–489

```
489 В теле другой функции вызывается Print(DebugContext, SpecularLighting, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924507"></a>

## Print

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 490 · prototype

```
Print(DebugContext,Luminance (SpecularLighting),FontValue)
```

Вхождение вызова · строки 490–490

```
490 В теле другой функции вызывается Print(DebugContext, Luminance(SpecularLighting), FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924508"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 491 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 491–491

```
491 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924509"></a>

## Print

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 493 · prototype

```
Print(DebugContext,DiffuseConfidence,FontValue)
```

Вхождение вызова · строки 493–493

```
493 В теле другой функции вызывается Print(DebugContext, DiffuseConfidence, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924510"></a>

## Print

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 494 · prototype

```
Print(DebugContext,SpecularConfidence,FontValue)
```

Вхождение вызова · строки 494–494

```
494 В теле другой функции вызывается Print(DebugContext, SpecularConfidence, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924511"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 504 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 504–504

```
504 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924512"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 516 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 516–516

```
516 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924513"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 554 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 554–554

```
554 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924514"></a>

## AddTextBackground

Shaders/Private/MegaLights/MegaLightsDenoiserTemporal.usf, строка 561 · prototype

```
AddTextBackground(DebugContext,FontBackground)
```

Вхождение вызова · строки 561–561

```
561 В теле другой функции вызывается AddTextBackground(DebugContext, FontBackground). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924515"></a>

## EstimateLocalLight

Shaders/Private/MegaLights/MegaLightsEstimateLight.ush, строка 9 · function

```
float EstimateLocalLight(float DistanceSquared,float LightPower,float LightInvRadius,float LightFalloffExponent)
```

AST · строки 9–31

```
16 Записывает в DistanceSquared значение max(DistanceSquared, 0.01)
18 Объявляет — float NormalizeDistanceSquared = DistanceSquared * Pow2(LightInvRadius);
20 Объявляет — float LightFalloff = 1.0;
21 Если (LightFalloffExponent > 0.0)
23   Записывает в LightFalloff значение pow(1.0 - saturate(NormalizeDistanceSquared), LightFalloffExponent)
25 Иначе
27   Записывает в LightFalloff значение Pow2(saturate(1.0 - Pow2(NormalizeDistanceSquared))) / DistanceSquared
30 Возвращает LightPower * LightFalloff * View.PreExposure / PI
```

<a id="sym-924516"></a>

## ComputeLightPower

Shaders/Private/MegaLights/MegaLightsEstimateLight.ush, строка 33 · function

```
float ComputeLightPower(FDeferredLightData LightData)
```

AST · строки 33–44

```
35 Объявляет — float LightPower = Luminance(LightData.Color);
36 Если (LightData.bRectLight)
39   Обновляет LightPower операцией *= с 2.0 * LightData.SourceRadius * 2.0 * LightData.SourceLength
42 Обновляет LightPower операцией *= с max(LightData.DiffuseScale, LightData.SpecularScale)
43 Возвращает LightPower
```

<a id="sym-924517"></a>

## EstimateLocalLight

Shaders/Private/MegaLights/MegaLightsEstimateLight.ush, строка 46 · function

```
float EstimateLocalLight(FDeferredLightData LightData,float3 TranslatedWorldPosition)
```

AST · строки 46–58

```
48 Объявляет — float3 ToLight = LightData.TranslatedWorldPosition - TranslatedWorldPosition;
49 Объявляет — float DistanceSquared = dot(ToLight, ToLight);
51 Объявляет — float LightPower = ComputeLightPower(LightData);
53 Возвращает EstimateLocalLight( DistanceSquared, LightPower, LightData.InvRadius, LightData.FalloffExponent)
```

<a id="sym-924518"></a>

## AppendVisibleLightHash

Shaders/Private/MegaLights/MegaLightsFilterVisibleLightHash.usf, строка 24 · function

```
void AppendVisibleLightHash(uint2 BaseTileCoord,int2 TileOffset,inout uint VisibleLightHash[VISIBLE_LIGHT_HASH_SIZE],inout uint HiddenLightHash[HIDDEN_LIGHT_HASH_SIZE])
```

AST · строки 24–46

```
30 Объявляет — int2 TileCoord = BaseTileCoord + TileOffset;
32 Если (all(TileCoord >= (int2)VisibleLightHashViewMinInTiles) && all(TileCoord < (int2)(VisibleLightHashViewMinInTiles + VisibleLightHashViewSizeInTiles)))
34   Объявляет — const uint LinearTileCoord = TileCoord.y * VisibleLightHashViewSizeInTiles.x + TileCoord.x;
36   Цикл — for (uint IndexInHash = 0; IndexInHash < VISIBLE_LIGHT_HASH_SIZE; ++IndexInHash)
38     Обновляет VisibleLightHash[IndexInHash] операцией |= с VisibleLightHashBuffer[LinearTileCoord * VISIBLE_LIGHT_HASH_SIZE + IndexInHash]
41   Цикл — for (uint IndexInHash = 0; IndexInHash < HIDDEN_LIGHT_HASH_SIZE; ++IndexInHash)
43     Обновляет HiddenLightHash[IndexInHash] операцией |= с HiddenLightHashBuffer[LinearTileCoord * HIDDEN_LIGHT_HASH_SIZE + IndexInHash]
```

<a id="sym-924519"></a>

## AppendVisibleLightHash

Shaders/Private/MegaLights/MegaLightsFilterVisibleLightHash.usf, строка 99 · function

```
void AppendVisibleLightHash(uint3 BaseVoxelCoord,int3 VoxelOffset,inout uint VisibleLightHash[VISIBLE_LIGHT_HASH_SIZE],inout uint HiddenLightHash[HIDDEN_LIGHT_HASH_SIZE])
```

AST · строки 99–117

```
101 Объявляет — int3 VoxelCoord = BaseVoxelCoord + VoxelOffset;
103 Если (all(VoxelCoord >= 0) && all(VoxelCoord < int3(VolumeVisibleLightHashViewSizeInTiles)))
105   Объявляет — const uint LinearTileCoord = (VoxelCoord.z * VolumeVisibleLightHashViewSizeInTiles.y + VoxelCoord.y) * VolumeVisibleLightHashViewSizeInTiles.x + VoxelCoord.x;
107   Цикл — for (uint IndexInHash = 0; IndexInHash < VISIBLE_LIGHT_HASH_SIZE; ++IndexInHash)
109     Обновляет VisibleLightHash[IndexInHash] операцией |= с VisibleLightHashBuffer[LinearTileCoord * VISIBLE_LIGHT_HASH_SIZE + IndexInHash]
112   Цикл — for (uint IndexInHash = 0; IndexInHash < HIDDEN_LIGHT_HASH_SIZE; ++IndexInHash)
114     Обновляет HiddenLightHash[IndexInHash] операцией |= с HiddenLightHashBuffer[LinearTileCoord * HIDDEN_LIGHT_HASH_SIZE + IndexInHash]
```

<a id="sym-924520"></a>

## RAY_TRACING_ENTRY_RAYGEN_OR_INLINE

Shaders/Private/MegaLights/MegaLightsHardwareRayTracing.usf, строка 60 · function

```
RAY_TRACING_ENTRY_RAYGEN_OR_INLINE(HardwareRayTraceLightSamples)
```

AST с фрагментами · строки 60–381

```
62 Объявляет — uint ThreadIndex = DispatchThreadIndex.x;
63 Объявляет — uint GroupIndex = DispatchThreadIndex.y;
64 Объявляет — uint TraceTexelIndex = GroupIndex * 64 + ThreadIndex;
66 Если (TraceTexelIndex < CompactedTraceTexelAllocator[0])
68   Объявляет — uint2 SampleCoord = UnpackTraceTexel(CompactedTraceTexelData[TraceTexelIndex]);
69   Объявляет — uint2 ScreenCoord = SampleCoordToScreenCoord(SampleCoord);
70   Объявляет — uint2 DownsampledScreenCoord = SampleCoordToDownsampledScreenCoord(SampleCoord);
72   Объявляет — FDebugContext DebugContext = InitDebugContext(DownsampledScreenCoord, /*bDownsampled*/ true, float2(0.05, 0.8));
74   Объявляет — float2 ScreenUV = (ScreenCoord + 0.5f) * View.BufferSizeAndInvSize.zw;
75   Объявляет — float SceneDepth = DownsampledSceneDepth[DownsampledScreenCoord];
76   Объявляет — float3 SceneWorldNormal = normalize(DecodeNormal(DownsampledSceneWorldNormal[DownsampledScreenCoord]));
77   Объявляет — float3 TranslatedWorldPosition = GetTranslatedWorldPositionFromScreenUV(ScreenUV, SceneDepth);
79   Объявляет — FLightSample LightSample = UnpackLightSample(RWLightSamples[SampleCoord]);
80   Объявляет — FLightSampleRay LightSampleRay = UnpackLightSampleRay(RWLightSampleRays[SampleCoord]);
81   Объявляет — FLightSampleTrace LightSampleTrace = GetLightSampleTrace(TranslatedWorldPosition, LightSample.LocalLightIndex, LightSampleRay.UV);
83   Объявляет — const FForwardLightData ForwardLightData = GetForwardLightData(LightSample.LocalLightIndex, 0);
85   Объявляет — const float ClippedNearFieldMaxTraceDistance = ClipAndDitherNearFieldMaxTraceDistance( TranslatedWorldPosition, LightSampleTrace.Direction, ScreenCoord, NearFieldSceneRadius, NearFieldMaxTraceDistance, NearFieldMaxTraceDistanceDitherScale);
93   Объявляет — const bool bTransmissionRay = LightSampleRay.IsTransmission();
94   Объявляет — const bool bFlipNormalBiasDirection = LightSampleRay.IsTwoSided();
96   Объявляет — float MaxTraceDistance = LightSampleTrace.Distance - UnpackLightRayEndBias(ForwardLightData);
99   Если (LightSampleRay.IsHair() && !UnpackCastShadow(ForwardLightData))
101     Записывает в MaxTraceDistance значение min(MaxTraceDistance, HairNonShadowedLightMaxTraceDistance)
104   Объявляет — FRayDesc Ray = (FRayDesc)0;
105   Записывает в Ray.Origin значение TranslatedWorldPosition
106   Записывает в Ray.Direction значение LightSampleTrace.Direction
107   Записывает в Ray.TMin значение max(LightSampleRay.RayDistance - RayTracingPullbackBias, bTransmissionRay ? 0.0f : RayTracingBias)
108   Записывает в Ray.TMax значение max(Ray.TMin, min(MaxTraceDistance, ClippedNearFieldMaxTraceDistance))
110   Если (bTransmissionRay)
113     Записывает в Ray.Origin значение Ray.Origin + LightSampleTrace.Direction * Ray.TMax
114     Записывает в Ray.Direction значение -Ray.Direction
115     Записывает в Ray.TMax значение Ray.TMax - Ray.TMin
116     Записывает в Ray.TMin значение 0.0f
118   Иначе
121     Вызывает ApplyPositionBias(Ray.Origin, Ray.Direction, bFlipNormalBiasDirection ? -SceneWorldNormal : SceneWorldNormal, RayTracingNormalBias)
124   Объявляет — FRayCone RayCone = (FRayCone)0;
125   Объявляет — FRayTracedLightingContext LightingContext = CreateRayTracedLightingContext( RayCone, 0, 0, // dummy coordinate /*CullingMode*/ FORCE_TWO_SIDED ? RAY_FLAG_NONE : (bTransmissionRay ? RAY_FLAG_CULL_BACK_FACING_TRIANGLES : RAY_FLAG_CULL_FRONT_FACING_TRIANGLES), MaxTraversalIterations, MeshSectionVisibilityTest != 0);
133   Записывает в LightingContext.LightingChannelMask значение UnpackLightingChannelMask(ForwardLightData)
136   Записывает в LightingContext.bAcceptFirstHitAndEndSearch значение !bTransmissionRay
138   Ветка препроцессора — #if LUMEN_HARDWARE_INLINE_RAYTRACING
139     Записывает в LightingContext.HitGroupData значение HitGroupData
140     Записывает в LightingContext.RayTracingSceneMetadata значение RayTracingSceneMetadata
141     Записывает в LightingContext.RWInstanceHitCountBuffer значение RWInstanceHitCountBuffer
144   Записывает в LightingContext.InstanceMask значение RAY_TRACING_MASK_OPAQUE_SHADOW
145   Записывает в LightingContext.bIsShadowRay значение true
147   Ветка препроцессора — #if HAS_FIRST_PERSON_GBUFFER_BIT
150     Если (!LightSampleRay.bIsFirstPerson)
153       Обновляет LightingContext.InstanceMask операцией |= с RAY_TRACING_MASK_OPAQUE_FP_WORLD_SPACE
157   Ветка препроцессора — #if DEBUG_MODE
159     Если (DebugContext.bIsActive && DebugVisualizeTraces == DEBUG_VISUALIZE_TRACES_RAYS)
161       Записывает в LightingContext.bForceClosestHitShader значение true
165   Ветка препроцессора — #if SUPPORT_CONTINUATION
167     Записывает в LightingContext.bForceClosestHitShader значение true
170   Ветка препроцессора — #if MEGA_LIGHTS_EVALUATE_MATERIALS
171     Объявляет — FLumenMinimalRayResult TraceResult = (FLumenMinimalRayResult)0;
173     Объявляет — FPackedMaterialClosestHitPayload Payload = (FPackedMaterialClosestHitPayload)0;
174     Вызывает Payload.SetLumenPayload()
175     Вызывает Payload.SetIgnoreTranslucentMaterials()
176     Вызывает Payload.SetMinimalPayloadMode()
177     Вызывает Payload.SetRandom(0.5f)
180     Объявляет — uint RayFlags = LightSampleRay.IsTransmission() ? 0 : RAY_FLAG_SKIP_CLOSEST_HIT_SHADER;
181     Обновляет RayFlags операцией |= с LightingContext.CullingMode
182     Обновляет RayFlags операцией |= с LightingContext.bAcceptFirstHitAndEndSearch ? RAY_FLAG_ACCEPT_FIRST_HIT_AND_END_SEARCH : 0
184     Вызывает TraceLumenShadingRay(TLAS, RayFlags, LightingContext.InstanceMask, RAY_TRACING_SHADER_SLOT_SHADOW, RAY_TRACING_NUM_SHADER_SLOTS, 0, Ray.GetNativeDesc(), Payload)
186     Записывает в TraceResult.bHit значение Payload.IsHit()
187     Если (TraceResult.bHit)
189       Записывает в TraceResult.HitT значение Payload.HitT
191     Ветка препроцессора — #if ENABLE_FAR_FIELD_TRACING
192       Объявляет — else if(Ray.TMax < MaxTraceDistance && !bTransmissionRay)
194       Объявляет — FRayDesc FarFieldRay = Ray;
195       Записывает в FarFieldRay.TMin значение max(Ray.TMax, FarFieldBias)
196       Записывает в FarFieldRay.TMax значение max(FarFieldRay.TMin, min(MaxTraceDistance, FarFieldMaxTraceDistance))
197       Записывает в LightingContext.bIsFarFieldRay значение true
199       Объявляет — FPackedMaterialClosestHitPayload FarFieldPayload = (FPackedMaterialClosestHitPayload)0;
200       Вызывает FarFieldPayload.SetLumenPayload()
201       Вызывает FarFieldPayload.SetIgnoreTranslucentMaterials()
202       Вызывает FarFieldPayload.SetMinimalPayloadMode()
203       Вызывает FarFieldPayload.SetRandom(0.5f)
205       Вызывает TraceLumenShadingRay(FarFieldTLAS, RayFlags, LightingContext.InstanceMask, RAY_TRACING_SHADER_SLOT_SHADOW, RAY_TRACING_NUM_SHADER_SLOTS, 0, FarFieldRay.GetNativeDesc(), FarFieldPayload)
207       Записывает в TraceResult.bHit значение FarFieldPayload.IsHit()
208       Если (TraceResult.bHit)
210         Записывает в TraceResult.HitT значение FarFieldPayload.HitT
215     Ветка препроцессора — #else
216       Объявляет — FLumenMinimalRayResult TraceResult = TraceLumenMinimalRay(TLAS, Ray, LightingContext);
218       Ветка препроцессора — #if ENABLE_FAR_FIELD_TRACING
220         Если (!TraceResult.bHit && Ray.TMax < MaxTraceDistance && !bTransmissionRay)
222           Объявляет — FRayDesc FarFieldRay = Ray;
223           Записывает в FarFieldRay.TMin значение max(Ray.TMax, FarFieldBias)
224           Записывает в FarFieldRay.TMax значение max(FarFieldRay.TMin, min(MaxTraceDistance, FarFieldMaxTraceDistance))
225           Записывает в LightingContext.bIsFarFieldRay значение true
227           Записывает в TraceResult значение TraceLumenMinimalRay(FarFieldTLAS, FarFieldRay, LightingContext)
233   Ветка препроцессора — #if HAIR_VOXEL_TRACES
234     Если (!TraceResult.bHit)
238       Объявляет — FRandomSequence RandSequence = RandomSequenceCreate(uint3(SampleCoord, MegaLightsStateFrameIndex), 0, 1);
239       Объявляет — const float HitT = TraverseHair(ScreenCoord, RandSequence, Ray.Origin, Ray.Direction, Ray.TMax, VirtualVoxel.Raytracing_ShadowOcclusionThreshold);
240       Если (HitT > 0 && HitT < (TraceResult.bHit ? TraceResult.HitT : Ray.TMax))
242         Записывает в TraceResult.HitT значение HitT
243         Записывает в TraceResult.bHit значение true
248   Ветка препроцессора — #if DEBUG_MODE
249     Если (DebugContext.bIsActive && DebugVisualizeTraces == DEBUG_VISUALIZE_TRACES_RAYS)
251       Объявляет — const FForwardLightData ForwardLightData = GetForwardLightData(LightSample.LocalLightIndex, 0);
252       Объявляет — const FDeferredLightData LightData = ConvertToDeferredLight(ForwardLightData);
254       Объявляет — float3 RayStart = Ray.Origin + Ray.Direction * Ray.TMin;
255       Объявляет — float3 RayEnd = Ray.Origin + Ray.Direction * (TraceResult.bHit ? TraceResult.HitT : Ray.TMax);
256       Объявляет — float4 RayColor = float4(LightData.Color.xyz / Luminance(LightData.Color.xyz), 1.0f);
258       Ветка препроцессора — #if MEGA_LIGHTS_EVALUATE_MATERIALS
259         Записывает в RayColor значение ColorRed
262       Если (TraceResult.bHit)
264         Записывает в RayColor.xyz значение 0.0f
267       Вызывает AddLineTWS(DebugContext, RayStart, RayEnd, RayColor)
268       Вызывает AddCrossTWS(DebugContext, RayEnd, 2.0f, RayColor)
271     Если (!DebugContext.IsDrawLocked() && VisualizeRays != 0)
273       Объявляет — float3 RayStart = Ray.Origin + Ray.Direction * Ray.TMin;
274       Объявляет — float3 RayEnd = Ray.Origin + Ray.Direction * (TraceResult.bHit ? TraceResult.HitT : Ray.TMax);
276       Объявляет — const float RayColorV = saturate((TraceResult.NumIterations - (float)VisualizeRaysHeatmapMin) / (VisualizeRaysHeatmapMax - VisualizeRaysHeatmapMin));
277       Объявляет — const float4 RayColor = float4(ColorMapTurbo(RayColorV), 1.0);
279       Если (TraceResult.NumIterations >= VisualizeRaysMinIterations)
281         Вызывает AddLineTWS(RayStart, RayEnd, RayColor)
286   Ветка препроцессора — #if DISTANT_SCREEN_TRACES
287     Если (!TraceResult.bHit)
289       Объявляет — const float ContactShadowLengthScreenScale = GetScreenRayLengthMultiplierForProjectionType(SceneDepth).y;
291       Объявляет — float3 TranslatedDistantRayOrigin = Ray.Origin + Ray.Direction * Ray.TMin;
292       Объявляет — float MaxTraceDistanceForDistantScreenTrace = DistantScreenTraceLength * ContactShadowLengthScreenScale;
295       Объявляет — float2 RaySphereHit = RayIntersectSphere(TranslatedDistantRayOrigin, Ray.Direction, float4(View.TranslatedWorldCameraOrigin, DistantScreenTraceStartDistance));
296       Если (RaySphereHit.x < 0 && RaySphereHit.y > 0)
300         Записывает в RaySphereHit.y значение max((32.f / 31.f) * RaySphereHit.y - (1.f / 31.f) * MaxTraceDistanceForDistantScreenTrace, 0)
302         Обновляет TranslatedDistantRayOrigin операцией += с RaySphereHit.y * Ray.Direction
303         Обновляет MaxTraceDistanceForDistantScreenTrace операцией -= с RaySphereHit.y
306       Если (MaxTraceDistanceForDistantScreenTrace > 0)
308         Объявляет — const float Dither = InterleavedGradientNoise(SampleCoord.xy + 0.5f, View.StateFrameIndexMod8);
309         Объявляет — const bool bHairNoShadowLight = false;
310         Объявляет — const uint NumSteps = 8;
312         Объявляет — float2 HitUV;
313         Объявляет — float HitDistance = CastScreenSpaceShadowRay(TranslatedDistantRayOrigin, Ray.Direction, MaxTraceDistanceForDistantScreenTrace, NumSteps, Dither, DistantScreenTraceSlopeCompareTolerance, bHairNoShadowLight, HitUV);
315         Если ( HitDistance > 0.0 )
317           Записывает в TraceResult.bHit значение true
347   Объявляет — bool bContinueInNextPass = false;
348   Если (SUPPORT_CONTINUATION && TraceResult.bAlphaMasked)
352     Записывает в bContinueInNextPass значение true
355   Если (!bContinueInNextPass)
357     Записывает в LightSampleRay.bCompleted значение true
358     Записывает в LightSampleRay.RayDistance значение LIGHT_SAMPLE_RAY_MAX_DISTANCE
360     Если (TraceResult.bHit)
362       Если (bTransmissionRay)
364         Записывает в LightSampleRay.RayDistance значение Ray.TMax - TraceResult.HitT
366       Иначе
368         Записывает в LightSampleRay.RayDistance значение TraceResult.HitT
372     Если (TraceResult.bHit)
374       Записывает в LightSample.bVisible значение LightSampleRay.IsTransmission() ? true : false
377     Записывает в RWLightSampleRays[SampleCoord] значение PackLightSampleRay(LightSampleRay)
378     Записывает в RWLightSamples[SampleCoord] значение PackLightSample(LightSample)
```

<a id="sym-924521"></a>

## GetLightTargetPDF

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 37 · function

```
FLightTargetPDF GetLightTargetPDF(uint2 ScreenCoord,float3 VolumeCoord,float3 TranslatedWorldPosition,const FMegaLightsMaterial Material,int ForwardLightIndex,FDeferredLightData LightData,FForwardLightData ForwardLightData,float AssumedTransmissionThickness,inout FShaderPrintContext DebugContext)
```

AST · строки 37–103

```
48 Ветка препроцессора — #if IS_VISUALIZING_VOLUME
49   Ветка препроцессора — #if TRANSLUCENCY_LIGHTING_VOLUME
50     Если (!UnpackAffectsTranslucentLighting(ForwardLightData))
52       Возвращает (FLightTargetPDF)0
56   Объявляет — float VolumetricScatteringIntensity = UnpackVolumetricScatteringIntensity(ForwardLightData);
57   Объявляет — float3 CameraVector = GetCameraVectorFromTranslatedWorldPosition(TranslatedWorldPosition);
59   Объявляет — float DistanceBiasSqr;
60   Объявляет — float LightVolumetricSoftFadeDistance;
61   Вызывает GetVolumeDistanceBiasSqrAndSoftFadeDistance( TranslatedWorldPosition, floor(VolumeCoord), frac(VolumeCoord), VolumeInverseSquaredLightDistanceBiasScale, LightSoftFading, DistanceBiasSqr, LightVolumetricSoftFadeDistance)
70   Объявляет — float3 L;
71   Объявляет — float3 LightScattering = GetMegaLightsVolumeLighting( TranslatedWorldPosition, CameraVector, DistanceBiasSqr, LightVolumetricSoftFadeDistance, ForwardLightIndex, LightData, VolumetricScatteringIntensity, IsUnifiedVolume > 0, L);
81   Обновляет LightScattering операцией *= с View.PreExposure
83   Объявляет — FLightTargetPDF Result = (FLightTargetPDF)0;
84   Записывает в Result.Weight значение Luminance(LightScattering)
86   Возвращает Result
87   Ветка препроцессора — #else
88     Объявляет — uint LightLightingChannelMask = UnpackLightingChannelMask(ForwardLightData);
90     Если ((Material.LightingChannelMask & LightLightingChannelMask) == 0)
92       Возвращает (FLightTargetPDF)0
95     Объявляет — float4 LightAttenuation = 1.0f;
96     Если (Material.bHasTransmission)
98       Записывает в LightAttenuation.w значение UnpackUseTransmission(ForwardLightData) ? AssumedTransmissionThickness : 0.0f
101     Возвращает GetLocalLightTargetPDF(ForwardLightIndex, LightData, LightAttenuation, TranslatedWorldPosition, Material, ScreenCoord)
```

<a id="sym-924522"></a>

## GetDirectionalLightTargetPDF

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 105 · function

```
FLightTargetPDF GetDirectionalLightTargetPDF(uint2 ScreenCoord,float3 VolumeCoord,float3 TranslatedWorldPosition,const FMegaLightsMaterial Material,int ForwardLightIndex,FDeferredLightData LightData,FForwardLightData ForwardLightData,float AssumedTransmissionThickness,inout FShaderPrintContext DebugContext)
```

AST · строки 105–120

```
116 Записывает в LightData.bRadialLight значение false
117 Записывает в LightData.bInverseSquared значение false
119 Возвращает GetLightTargetPDF(ScreenCoord, VolumeCoord, TranslatedWorldPosition, Material, ForwardLightIndex, LightData, ForwardLightData, AssumedTransmissionThickness, DebugContext)
```

<a id="sym-924523"></a>

## GetMaxSceneDepthForInvalidPixels

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 122 · function

```
float GetMaxSceneDepthForInvalidPixels()
```

AST · строки 122–146

```
124 Объявляет — FLightGridData LightGridData = GetLightGridData();
125 Объявляет — float LightGridMaxDepth = ComputeDepthFromZSlice(LightGridData.LightGridZParams, LightGridData.CulledGridSize.z);
127 Ветка препроцессора — #if TRANSLUCENCY_LIGHTING_VOLUME
128   Объявляет — float3 VolumeMin = View.TranslucencyLightingVolumeMin[TranslucencyVolumeCascadeIndex].xyz;
129   Объявляет — float3 VolumeSize = rcp(View.TranslucencyLightingVolumeInvSize[TranslucencyVolumeCascadeIndex].xyz);
130   Объявляет — float MaxCornerSceneDepth = 0.0f;
132   Цикл — for (uint Corner = 0; Corner < 8; ++Corner)
134     Объявляет — float3 Offset = float3((Corner & 0x1) != 0 ? 1.0 : 0.0, (Corner & 0x2) != 0 ? 1.0 : 0.0, Offset.z = (Corner & 0x4) != 0 ? 1.0 : 0.0);
135     Объявляет — float3 Pos = VolumeMin + Offset * VolumeSize;
136     Объявляет — float4 ClipPos = mul(float4(Pos, 1), UnjitteredTranslatedWorldToClip);
138     Записывает в MaxCornerSceneDepth значение max(MaxCornerSceneDepth, ClipPos.w)
141   Объявляет — float VolumeMaxDepth = MaxCornerSceneDepth;
142   Ветка препроцессора — #else
143     Объявляет — float VolumeMaxDepth = ComputeMegaLightsDepthFromZSlice(VolumeViewSize.z);
145 Возвращает min(LightGridMaxDepth, VolumeMaxDepth)
```

<a id="sym-924524"></a>

## WriteIsInnerTLVSelectedFeedback

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 152 · function

```
void WriteIsInnerTLVSelectedFeedback(bool bInnerTLVSelected)
```

AST · строки 152–156

```
154 Объявляет — uint Bits = (bInnerTLVSelected ? 0x2 : 0) | 0x1;
155 Вызывает RWGeneralPurposeFeedback.Store(0, Bits)
```

<a id="sym-924525"></a>

## WriteLatchedSceneDepth

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 162 · function

```
void WriteLatchedSceneDepth(float SceneDepth)
```

AST · строки 162–165

```
164 Вызывает RWGeneralPurposeState.Store(0, asuint(SceneDepth))
```

<a id="sym-924526"></a>

## ReadLatchedSceneDepth

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 167 · function

```
float ReadLatchedSceneDepth()
```

AST · строки 167–170

```
169 Возвращает asfloat(RWGeneralPurposeState.Load(0))
```

<a id="sym-924527"></a>

## StoreSortedLightInfoGlobalData

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 176 · function

```
void StoreSortedLightInfoGlobalData(uint NumLights,float LightTargetPDFSum)
```

AST · строки 176–180

```
178 Записывает в RWSortedLightInfo[0] значение NumLights
179 Записывает в RWSortedLightInfo[1] значение asuint(LightTargetPDFSum)
```

<a id="sym-924528"></a>

## LoadSortedLightInfoGlobalData

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 182 · function

```
void LoadSortedLightInfoGlobalData(out uint OutNumLights,out float OutLightTargetPDFSum)
```

AST · строки 182–186

```
184 Записывает в OutNumLights значение SortedLightInfo[0]
185 Записывает в OutLightTargetPDFSum значение asfloat(SortedLightInfo[1])
```

<a id="sym-924529"></a>

## StoreSortedLightInfo

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 188 · function

```
void StoreSortedLightInfo(uint SortedIndex,uint ForwardLightIndex,float LightVisibility,float LightTargetPDF)
```

AST · строки 188–195

```
190 Объявляет — uint Packed0 = (uint(LightVisibility * 255.0f + 0.5f) << 16u) | ForwardLightIndex;
191 Объявляет — uint Packed1 = asuint(LightTargetPDF);
193 Записывает в RWSortedLightInfo[2 + SortedIndex * 2 + 0] значение Packed0
194 Записывает в RWSortedLightInfo[2 + SortedIndex * 2 + 1] значение Packed1
```

<a id="sym-924530"></a>

## LoadSortedLightInfo

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 197 · function

```
void LoadSortedLightInfo(uint SortedIndex,out uint OutForwardLightIndex,out float OutLightVisibility,out float OutLightTargetPDF)
```

AST · строки 197–205

```
199 Объявляет — uint Packed0 = SortedLightInfo[2 + SortedIndex * 2 + 0];
200 Объявляет — uint Packed1 = SortedLightInfo[2 + SortedIndex * 2 + 1];
202 Записывает в OutForwardLightIndex значение BitFieldExtractU32(Packed0, 16, 0)
203 Записывает в OutLightVisibility значение BitFieldExtractU32(Packed0, 8, 16) / 255.0f
204 Записывает в OutLightTargetPDF значение asfloat(Packed1)
```

<a id="sym-924531"></a>

## SortLights

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 227 · function

```
void SortLights(uint GroupThreadIndex,uint NumLights)
```

AST · строки 227–276

```
229 Вызывает GroupMemoryBarrierWithGroupSync()
232 Записывает в NumLights значение THREADGROUP_SIZE * 2
234 Объявляет — uint NumLightsPow2 = NumLights > 1 ? (1u << (firstbithigh(NumLights - 1) + 1)) : NumLights;
235 Объявляет — uint NumLevels = NumLights > 0 ? countbits(NumLightsPow2 - 1) : 0;
236 Объявляет — uint NumActiveThreads = NumLightsPow2 / 2;
238 Цикл — for (uint LevelIndex = 0; LevelIndex < NumLevels; ++LevelIndex)
240   Цикл — for (uint StepIndex = 0; StepIndex <= LevelIndex; ++StepIndex)
242     Если (GroupThreadIndex < NumActiveThreads)
244       Объявляет — uint DistanceToOther = 1u << (LevelIndex - StepIndex);
245       Объявляет — uint MyIndex = GroupThreadIndex / DistanceToOther * (DistanceToOther * 2) + GroupThreadIndex % DistanceToOther;
246       Объявляет — uint OtherIndex = MyIndex + DistanceToOther;
247       Объявляет — bool bAscending = (MyIndex & (1u << (LevelIndex + 1))) != 0;
249       Объявляет — uint MySortKey = SharedLightSortKeys[MyIndex];
250       Объявляет — uint MyLightIndex = SharedLightIndices[MyIndex];
251       Объявляет — uint OtherSortKey = SharedLightSortKeys[OtherIndex];
252       Объявляет — uint OtherLightIndex = SharedLightIndices[OtherIndex];
254       Объявляет — bool bSwap;
255       Если (bAscending)
257         Записывает в bSwap значение MySortKey > OtherSortKey || (MySortKey == OtherSortKey && MyLightIndex < OtherLightIndex)
259       Иначе
261         Записывает в bSwap значение MySortKey < OtherSortKey || (MySortKey == OtherSortKey && MyLightIndex > OtherLightIndex)
264       Если (bSwap)
266         Записывает в SharedLightSortKeys[MyIndex] значение OtherSortKey
267         Записывает в SharedLightIndices[MyIndex] значение OtherLightIndex
268         Записывает в SharedLightSortKeys[OtherIndex] значение MySortKey
269         Записывает в SharedLightIndices[OtherIndex] значение MyLightIndex
273     Вызывает GroupMemoryBarrierWithGroupSync()
```

<a id="sym-924532"></a>

## StoreSortedLightInfo

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 534 · prototype

```
StoreSortedLightInfo(CopyIndex,ForwardLightIndex,LightVisibility,LightTargetPDF)
```

Вхождение вызова · строки 534–534

```
534 В теле другой функции вызывается StoreSortedLightInfo(CopyIndex, ForwardLightIndex, LightVisibility, LightTargetPDF). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924533"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 544 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-924534"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 551 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-924535"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 567 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-924536"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 571 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-924537"></a>

## StoreSortedLightInfoGlobalData

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 578 · prototype

```
StoreSortedLightInfoGlobalData(NumLights,LightTargetPDFSum)
```

Вхождение вызова · строки 578–578

```
578 В теле другой функции вызывается StoreSortedLightInfoGlobalData(NumLights, LightTargetPDFSum). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924538"></a>

## StoreSingleFrozenData

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 587 · function

```
void StoreSingleFrozenData(uint GroupThreadIndex,inout uint Ptr,uint Value)
```

AST · строки 587–594

```
589 Если (GroupThreadIndex == 0)
591   Вызывает RWFrozenLightData.Store(Ptr, Value)
593 Обновляет Ptr операцией += с 4
```

<a id="sym-924539"></a>

## StoreSingleFrozenData

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 596 · function

```
void StoreSingleFrozenData(uint GroupThreadIndex,inout uint Ptr,uint3 Value)
```

AST · строки 596–603

```
598 Если (GroupThreadIndex == 0)
600   Вызывает RWFrozenLightData.Store3(Ptr, Value)
602 Обновляет Ptr операцией += с 12
```

<a id="sym-924540"></a>

## LoadFrozenData

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 605 · function

```
uint LoadFrozenData(inout uint Ptr)
```

AST · строки 605–610

```
607 Объявляет — uint Data = FrozenLightData.Load(Ptr);
608 Обновляет Ptr операцией += с 4
609 Возвращает Data
```

<a id="sym-924541"></a>

## LoadFrozenData3

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 612 · function

```
uint3 LoadFrozenData3(inout uint Ptr)
```

AST · строки 612–617

```
614 Объявляет — uint3 Data = FrozenLightData.Load3(Ptr);
615 Обновляет Ptr операцией += с 12
616 Возвращает Data
```

<a id="sym-924542"></a>

## InitGlobalFrozenData

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 629 · function

```
FGlobalFrozenData InitGlobalFrozenData()
```

AST · строки 629–633

```
631 Объявляет — FGlobalFrozenData Out = (FGlobalFrozenData)0;
632 Возвращает Out
```

<a id="sym-924543"></a>

## StoreGlobalFrozenData

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 636 · function

```
void StoreGlobalFrozenData(uint GroupThreadIndex,inout uint Ptr,FGlobalFrozenData In)
```

AST · строки 636–654

```
641 Вызывает StoreSingleFrozenData(GroupThreadIndex, Ptr, In.NumLights)
642 Вызывает StoreSingleFrozenData(GroupThreadIndex, Ptr, asuint(In.LightTargetPDFSum))
643 Вызывает StoreSingleFrozenData(GroupThreadIndex, Ptr, asuint(In.TranslatedWorldPosition))
644 Вызывает StoreSingleFrozenData(GroupThreadIndex, Ptr, asuint(View.PreViewTranslationLow))
645 Вызывает StoreSingleFrozenData(GroupThreadIndex, Ptr, asuint(View.PreViewTranslationHigh))
646 Цикл — for (uint Corner = 0; Corner < 8; ++Corner)
648   Вызывает StoreSingleFrozenData(GroupThreadIndex, Ptr, asuint(In.VoxelVerts[Corner]))
650 Цикл — for (uint Corner = 0; Corner < 8; ++Corner)
652   Вызывает StoreSingleFrozenData(GroupThreadIndex, Ptr, asuint(In.VolumeVerts[Corner]))
```

<a id="sym-924544"></a>

## LoadGlobalFrozenData

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 656 · function

```
FGlobalFrozenData LoadGlobalFrozenData(inout uint Ptr)
```

AST · строки 656–682

```
658 Объявляет — FGlobalFrozenData Out;
659 Записывает в Out.NumLights значение LoadFrozenData(Ptr)
660 Записывает в Out.LightTargetPDFSum значение asfloat(LoadFrozenData(Ptr))
661 Записывает в Out.TranslatedWorldPosition значение asfloat(LoadFrozenData3(Ptr))
662 Объявляет — float3 FrozenPreViewTranslationLow = asfloat(LoadFrozenData3(Ptr));
663 Объявляет — float3 FrozenPreViewTranslationHigh = asfloat(LoadFrozenData3(Ptr));
665 Объявляет — FDFVector3 FrozenPreVeiwTranslation = MakeDFVector3(FrozenPreViewTranslationHigh, FrozenPreViewTranslationLow);
666 Объявляет — FDFVector3 PreViewTranslation = MakeDFVector3(View.PreViewTranslationHigh, View.PreViewTranslationLow);
667 Записывает в Out.FrozenTranslatedWorldDelta значение DFFastSubtractDemote(PreViewTranslation, FrozenPreVeiwTranslation)
668 Обновляет Out.TranslatedWorldPosition операцией += с Out.FrozenTranslatedWorldDelta
670 Цикл — for (uint Corner = 0; Corner < 8; ++Corner)
672   Записывает в Out.VoxelVerts[Corner] значение asfloat(LoadFrozenData3(Ptr))
673   Обновляет Out.VoxelVerts[Corner] операцией += с Out.FrozenTranslatedWorldDelta
675 Цикл — for (uint Corner = 0; Corner < 8; ++Corner)
677   Записывает в Out.VolumeVerts[Corner] значение asfloat(LoadFrozenData3(Ptr))
678   Обновляет Out.VolumeVerts[Corner] операцией += с Out.FrozenTranslatedWorldDelta
681 Возвращает Out
```

<a id="sym-924545"></a>

## GetLightFrozenDataSizeInBytes

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 694 · function

```
uint GetLightFrozenDataSizeInBytes()
```

AST · строки 694–697

```
696 Возвращает (8 + ForwardLightStruct.LightNameDwords) * 4
```

<a id="sym-924546"></a>

## InitLightFrozenDataExceptName

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 699 · function

```
FLightFrozenDataExceptName InitLightFrozenDataExceptName()
```

AST · строки 699–703

```
701 Объявляет — FLightFrozenDataExceptName Out = (FLightFrozenDataExceptName)0;
702 Возвращает Out
```

<a id="sym-924547"></a>

## StoreLightFrozenDataExceptName

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 705 · function

```
void StoreLightFrozenDataExceptName(uint GroupThreadIndex,inout uint Ptr,FLightFrozenDataExceptName In,bool bValid)
```

AST · строки 705–724

```
711 Если (bValid)
713   Объявляет — uint Packed0 = (In.LightType << 8) | uint(In.LightVisibility * 255.0f);
715   Вызывает StoreSingleFrozenData(GroupThreadIndex, Ptr, Packed0)
716   Вызывает StoreSingleFrozenData(GroupThreadIndex, Ptr, asuint(In.LightTargetPDF))
717   Вызывает StoreSingleFrozenData(GroupThreadIndex, Ptr, asuint(In.LightTWPositionOrDirection))
718   Вызывает StoreSingleFrozenData(GroupThreadIndex, Ptr, asuint(In.LightColor))
720 Иначе
722   Вызывает StoreSingleFrozenData(GroupThreadIndex, Ptr, 0x80000000)
```

<a id="sym-924548"></a>

## LoadLightFrozenDataExceptName

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 726 · function

```
bool LoadLightFrozenDataExceptName(inout uint Ptr,float3 FrozenTranslatedWorldDelta,out FLightFrozenDataExceptName Out)
```

AST · строки 726–745

```
731 Объявляет — uint Packed0 = LoadFrozenData(Ptr);
732 Записывает в Out.LightTargetPDF значение asfloat(LoadFrozenData(Ptr))
733 Записывает в Out.LightTWPositionOrDirection значение asfloat(LoadFrozenData3(Ptr))
734 Записывает в Out.LightColor значение asfloat(LoadFrozenData3(Ptr))
736 Объявляет — bool bValid = (Packed0 & 0x80000000) == 0;
737 Записывает в Out.LightVisibility значение BitFieldExtractU32(Packed0, 8, 0) / 255.0f
738 Записывает в Out.LightType значение BitFieldExtractU32(Packed0, 2, 8)
739 Если (Out.LightType != LIGHT_TYPE_DIRECTIONAL)
741   Обновляет Out.LightTWPositionOrDirection операцией += с FrozenTranslatedWorldDelta
744 Возвращает bValid
```

<a id="sym-924549"></a>

## PrintHeader

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 751 · function

```
void PrintHeader(inout FShaderPrintContext Context,uint GroupThreadIndex,uint2 ScreenCoord,int3 VolumeCoord,uint NumLights,bool bIsVisualizingVolume,bool bUseFrozenLightData)
```

AST · строки 751–789

```
753 Если (!Context.bIsActive)
755   Записывает в Context.Pos.x значение Context.StartPos.x
756   Обновляет Context.Pos.y операцией += с Context.Config.FontSpacing.y * 3.0f
757   Завершает вызов без значения
760 Если (GroupThreadIndex == 0)
762   Если (bUseFrozenLightData)
764     Вызывает Print(Context, TEXT("Displaying frozen data..."))
766   Иначе
766     Если (bIsVisualizingVolume)
768       Вызывает Print(Context, TEXT("VolumeCoord: "))
769       Вызывает Print(Context, VolumeCoord, GetDefaultFontColor(), 5 /*MaxDigit*/)
771     Иначе
773       Вызывает Print(Context, TEXT("ScreenCoord: "))
774       Вызывает Print(Context, ScreenCoord, GetDefaultFontColor(), 6 /*MaxDigit*/)
776   Вызывает Newline(Context)
777   Вызывает Print(Context, TEXT("NumLights: "))
778   Вызывает Print(Context, NumLights)
779   Вызывает Newline(Context)
780   Вызывает Print(Context, TEXT("Ratio | Vis | Type | Name"), FontSilver)
781   Вызывает Newline(Context)
783 Иначе
785   Вызывает Newline(Context)
786   Вызывает Newline(Context)
787   Вызывает Newline(Context)
```

<a id="sym-924550"></a>

## GetLightType

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 791 · function

```
uint GetLightType(FDeferredLightData LightData)
```

AST · строки 791–807

```
793 Объявляет — uint LightType = LIGHT_TYPE_DIRECTIONAL;
794 Если (LightData.bRadialLight)
796   Записывает в LightType значение LIGHT_TYPE_POINT
797   Если (LightData.bSpotLight)
799     Записывает в LightType значение LIGHT_TYPE_SPOT
801   Иначе
801     Если (LightData.bRectLight)
803       Записывает в LightType значение LIGHT_TYPE_RECT
806 Возвращает LightType
```

<a id="sym-924551"></a>

## GetLightTypeText

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 809 · function

```
FShaderPrintText GetLightTypeText(uint LightType)
```

AST · строки 809–828

```
811 Если (LightType == LIGHT_TYPE_DIRECTIONAL)
813   Возвращает TEXT("Dir    ")
815 Иначе
815   Если (LightType == LIGHT_TYPE_POINT)
817     Возвращает TEXT("Point  ")
819   Иначе
819     Если (LightType == LIGHT_TYPE_SPOT)
821       Возвращает TEXT("Spot   ")
823     Иначе
823       Если (LightType == LIGHT_TYPE_RECT)
825         Возвращает TEXT("Rect   ")
827 Возвращает TEXT("Error  ")
```

<a id="sym-924552"></a>

## PrintLightInfoExceptName

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 830 · function

```
uint PrintLightInfoExceptName(inout FShaderPrintContext Context,uint GroupThreadIndex,float WeightRatio,float LightVisibility,uint LightType,FFontColor FontColor)
```

AST · строки 830–849

```
832 Объявляет — const uint WeightRatioSpacing = 8;
833 Объявляет — const uint LightVisibilitySpacing = 6;
834 Объявляет — const uint LightTypeSpacing = 7;
835 Объявляет — const uint BeforeLightNameSpacing = WeightRatioSpacing + LightVisibilitySpacing + LightTypeSpacing;
837 Если (Context.bIsActive && GroupThreadIndex == 0)
839   Вызывает Print(Context, WeightRatio, FontColor, WeightRatioSpacing, 4)
840   Вызывает Print(Context, LightVisibility, FontColor, LightVisibilitySpacing, 2)
841   Вызывает Print(Context, GetLightTypeText(LightType), FontColor)
843 Иначе
845   Обновляет Context.Pos.x операцией += с Context.Config.FontSpacing.x * BeforeLightNameSpacing
848 Возвращает BeforeLightNameSpacing
```

<a id="sym-924553"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 1009 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-924554"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 1021 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-924555"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 1033 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-924556"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 1054 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-924557"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 1058 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-924558"></a>

## AddRectLightSymbol

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 1077 · function

```
void AddRectLightSymbol(inout FShaderPrintContext Context,float3 LightTranslatedWorldPosition,float2 Extent,float4 Color)
```

AST · строки 1077–1096

```
1079 Объявляет — float3 OutterPos0 = LightTranslatedWorldPosition + View.ViewRight * Extent.x + View.ViewUp * Extent.y;
1080 Объявляет — float3 OutterPos1 = LightTranslatedWorldPosition + View.ViewRight * Extent.x - View.ViewUp * Extent.y;
1081 Объявляет — float3 OutterPos2 = LightTranslatedWorldPosition - View.ViewRight * Extent.x - View.ViewUp * Extent.y;
1082 Объявляет — float3 OutterPos3 = LightTranslatedWorldPosition - View.ViewRight * Extent.x + View.ViewUp * Extent.y;
1083 Вызывает AddQuadTWS(Context, OutterPos0, OutterPos1, OutterPos2, OutterPos3, Color)
1085 Объявляет — float2 InnerExtent = Extent * 0.6f;
1086 Объявляет — float3 InnerPos0 = LightTranslatedWorldPosition + View.ViewRight * InnerExtent.x + View.ViewUp * InnerExtent.y;
1087 Объявляет — float3 InnerPos1 = LightTranslatedWorldPosition + View.ViewRight * InnerExtent.x - View.ViewUp * InnerExtent.y;
1088 Объявляет — float3 InnerPos2 = LightTranslatedWorldPosition - View.ViewRight * InnerExtent.x - View.ViewUp * InnerExtent.y;
1089 Объявляет — float3 InnerPos3 = LightTranslatedWorldPosition - View.ViewRight * InnerExtent.x + View.ViewUp * InnerExtent.y;
1090 Вызывает AddQuadTWS(Context, InnerPos0, InnerPos1, InnerPos2, InnerPos3, Color)
1092 Вызывает AddLineTWS(Context, OutterPos0, InnerPos0, Color)
1093 Вызывает AddLineTWS(Context, OutterPos1, InnerPos1, Color)
1094 Вызывает AddLineTWS(Context, OutterPos2, InnerPos2, Color)
1095 Вызывает AddLineTWS(Context, OutterPos3, InnerPos3, Color)
```

<a id="sym-924559"></a>

## AddSpotLightSymbol

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 1098 · function

```
void AddSpotLightSymbol(inout FShaderPrintContext Context,float3 LightTranslatedWorldPosition,float Radius,float4 Color)
```

AST · строки 1098–1125

```
1100 Объявляет — float3 Center = LightTranslatedWorldPosition;
1101 Объявляет — float3 Up = View.ViewUp * Radius;
1102 Объявляет — float3 Right = View.ViewRight * Radius;
1103 Объявляет — float3 Top = Center + Up * 1.0f;
1105 Объявляет — uint SegmentCount = 8;
1106 Объявляет — float Angle = 2.0 / 3.0 * PI;
1107 Объявляет — float CurAngle = PI + (PI - Angle) * 0.5;
1108 Объявляет — float StepAngle = Angle / SegmentCount;
1110 Объявляет — float S, C;
1111 Вызывает sincos(CurAngle, S, C)
1112 Объявляет — float3 P = Center + Right * C + Up * S;
1114 Вызывает AddLineTWS(Context, P, Top, Color)
1115 Цикл — for (uint Segment = 0; Segment < SegmentCount; ++Segment)
1117   Обновляет CurAngle операцией += с StepAngle
1118   Вызывает sincos(CurAngle, S, C)
1119   Объявляет — float3 PrevP = P;
1120   Записывает в P значение Center + Right * C + Up * S
1122   Вызывает AddLineTWS(Context, PrevP, P, Color)
1124 Вызывает AddLineTWS(Context, P, Top, Color)
```

<a id="sym-924560"></a>

## AddCameraFacingStar

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 1127 · function

```
void AddCameraFacingStar(inout FShaderPrintContext Context,float3 TranslatedWorldPosition,float Size,float4 Color)
```

AST · строки 1127–1154

```
1129 Объявляет — uint NumCorners = 5;
1130 Объявляет — float StepAngle = PI / NumCorners;
1131 Объявляет — float CurAngle0 = PI * 0.5;
1132 Объявляет — float CurAngle1 = CurAngle0 + StepAngle;
1133 Объявляет — float OuterRadius = Size;
1134 Объявляет — float InnerRadius = OuterRadius * 0.4;
1136 Цикл — for (uint Index = 0; Index < NumCorners * 2; ++Index)
1138   Объявляет — float S0, C0, S1, C1;
1139   Вызывает sincos(CurAngle0, S0, C0)
1140   Вызывает sincos(CurAngle1, S1, C1)
1142   Объявляет — float R0 = Index % 2 == 0 ? OuterRadius : InnerRadius;
1143   Объявляет — float R1 = Index % 2 == 0 ? InnerRadius : OuterRadius;
1145   Объявляет — float3 V0 = TranslatedWorldPosition + S0 * R0 * View.ViewUp + C0 * R0 * View.ViewRight;
1146   Объявляет — float3 V1 = TranslatedWorldPosition + S1 * R1 * View.ViewUp + C1 * R1 * View.ViewRight;
1147   Объявляет — float3 V2 = TranslatedWorldPosition;
1149   Вызывает AddFilledTriangleTWS(Context, V0, V1, V2, Color)
1151   Обновляет CurAngle0 операцией += с StepAngle
1152   Обновляет CurAngle1 операцией += с StepAngle
```

<a id="sym-924561"></a>

## GetVoxelVertices

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 1156 · function

```
void GetVoxelVertices(int3 VolumeCoord,out float3 OutVerts[8])
```

AST · строки 1156–1168

```
1158 Цикл — for (uint Corner = 0; Corner < 8; ++Corner)
1160   Объявляет — int3 Offset = int3((Corner & 0x1) != 0 ? 1 : 0, (Corner & 0x2) != 0 ? 1 : 0, (Corner & 0x4) != 0 ? 1 : 0);
1161   Объявляет — int3 CornerCoord = VolumeCoord + Offset;
1162   Объявляет — float SceneDepth;
1163   Записывает в OutVerts[Corner] значение ComputeCellTranslatedWorldPosition(CornerCoord, 0.0f, SceneDepth)
1164   Ветка препроцессора — #if TRANSLUCENCY_LIGHTING_VOLUME
1165     Обновляет OutVerts[Corner] операцией -= с 0.5f * View.TranslucencyLightingVolumeInvSize[TranslucencyVolumeCascadeIndex].w
```

<a id="sym-924562"></a>

## GetVolumeVertices

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 1170 · function

```
void GetVolumeVertices(out float3 OutVerts[8])
```

AST · строки 1170–1182

```
1172 Цикл — for (uint Corner = 0; Corner < 8; ++Corner)
1174   Объявляет — int3 Offset = int3((Corner & 0x1) != 0 ? 1 : 0, (Corner & 0x2) != 0 ? 1 : 0, (Corner & 0x4) != 0 ? 1 : 0);
1175   Объявляет — int3 CornerCoord = Offset * VolumeViewSize;
1176   Объявляет — float SceneDepth;
1177   Записывает в OutVerts[Corner] значение ComputeCellTranslatedWorldPosition(CornerCoord, 0.0f, SceneDepth)
1178   Ветка препроцессора — #if TRANSLUCENCY_LIGHTING_VOLUME
1179     Обновляет OutVerts[Corner] операцией -= с 0.5f * View.TranslucencyLightingVolumeInvSize[TranslucencyVolumeCascadeIndex].w
```

<a id="sym-924563"></a>

## AddBoxTWS

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 1184 · function

```
void AddBoxTWS(inout FShaderPrintContext Context,float3 Verts[8],float4 Color)
```

AST · строки 1184–1200

```
1186 Цикл — for (uint Edge = 0; Edge < 4; ++Edge)
1188   Объявляет — float3 V0 = Verts[Edge * 2 + 0];
1189   Объявляет — float3 V1 = Verts[Edge * 2 + 1];
1190   Вызывает AddLineTWS(Context, V0, V1, Color)
1192   Записывает в V0 значение Verts[((Edge & 0x2) << 1) + (Edge & 0x1) + 0]
1193   Записывает в V1 значение Verts[((Edge & 0x2) << 1) + (Edge & 0x1) + 2]
1194   Вызывает AddLineTWS(Context, V0, V1, Color)
1196   Записывает в V0 значение Verts[Edge + 0]
1197   Записывает в V1 значение Verts[Edge + 4]
1198   Вызывает AddLineTWS(Context, V0, V1, Color)
```

<a id="sym-924564"></a>

## int3

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 1261 · prototype

```
GetVoxelVertices (,GlobalFrozenData.VoxelVerts) int3(VolumeCoord)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 137](symbols-0923.md#sym-922323) · [строка 136](symbols-0929.md#sym-928858) · [строка 579](symbols-0931.md#sym-930710) · [строка 216](symbols-0932.md#sym-931223)

<a id="sym-924565"></a>

## WriteIsInnerTLVSelectedFeedback

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 1290 · prototype

```
WriteIsInnerTLVSelectedFeedback(bInnerTLV)
```

Вхождение вызова · строки 1290–1290

```
1290 В теле другой функции вызывается WriteIsInnerTLVSelectedFeedback(bInnerTLV). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924566"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 1441 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-924567"></a>

## Store

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 1461 · prototype

```
RWFrozenLightData. Store(WritePtr,LightNameDword)
```

Реализация для этой записи пока не установлена.

<a id="sym-924568"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 1485 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-924569"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 1493 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-924570"></a>

## AddTextBackground

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 1501 · prototype

```
AddTextBackground(Context,FontBackground)
```

Вхождение вызова · строки 1501–1501

```
1501 В теле другой функции вызывается AddTextBackground(Context, FontBackground). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924571"></a>

## GetLightSamplingCostEstimate

Shaders/Private/MegaLights/MegaLightsLightComplexity.usf, строка 1513 · function

```
float GetLightSamplingCostEstimate(float MaterialCostAdd,uint LightingChannelMask,FDeferredLightData LightData,FForwardLightData ForwardLightData)
```

AST · строки 1513–1535

```
1519 Объявляет — uint LightLightingChannelMask = UnpackLightingChannelMask(ForwardLightData);
1521 Если ((LightingChannelMask & LightLightingChannelMask) == 0)
1523   Возвращает 0.1f
1526 Объявляет — float CostEstimate = 1.0f;
1527 Обновляет CostEstimate операцией += с MaterialCostAdd
1528 Обновляет CostEstimate операцией += с LightData.bRectLight ? 0.25f : 0.0f
1529 Обновляет CostEstimate операцией += с LightData.RectLightData.AtlasData.AtlasMaxLevel < MAX_RECT_ATLAS_MIP ? 0.5f : 0.0f
1530 Обновляет CostEstimate операцией += с LightData.SourceRadius > 0.0f || LightData.SourceLength > 0.0f ? 0.25f : 0.0f
1531 Обновляет CostEstimate операцией += с UseLightFunctionAtlas != 0 && LightData.LightFunctionAtlasLightIndex > 0 ? 0.5f : 0.0f
1532 Обновляет CostEstimate операцией += с UseIESProfiles != 0 && LightData.IESAtlasIndex >= 0 ? 0.5f : 0.0f
1534 Возвращает CostEstimate
```

<a id="sym-924572"></a>

## GetLightFunctionForPowerEstimate

Shaders/Private/MegaLights/MegaLightsLightPowerDelta.usf, строка 18 · function

```
FLightFunctionColor GetLightFunctionForPowerEstimate(FDeferredLightData LightData)
```

AST · строки 18–28

```
20 Объявляет — float2 SampleUV = float2(0.5, 0.5);
21 Объявляет — float3 TranslatedWorldPosition = LightData.bRadialLight ? LightData.TranslatedWorldPosition : View.TranslatedWorldCameraOrigin;
23 Объявляет — FLightFunctionSlotData Slot = GetLightFunctionSlotData(LightData.LightFunctionAtlasLightIndex);
24 Объявляет — FLightFunctionColor LightFunctionColor = SampleLightFunctionSlot(Slot, SampleUV);
25 Записывает в LightFunctionColor значение ApplyLightFunctionFade(TranslatedWorldPosition, Slot, LightFunctionColor)
27 Возвращает LightFunctionColor
```

<a id="sym-924573"></a>

## InitLightTargetPDF

Shaders/Private/MegaLights/MegaLightsLightTargetPDF.ush, строка 15 · function

```
FLightTargetPDF InitLightTargetPDF()
```

AST · строки 15–21

```
17 Объявляет — FLightTargetPDF LightTargetPDF;
18 Записывает в LightTargetPDF.Weight значение 0.0f
19 Записывает в LightTargetPDF.Luminance значение 0.0f
20 Возвращает LightTargetPDF
```

<a id="sym-924574"></a>

## GetLocalLightTargetPDF

Shaders/Private/MegaLights/MegaLightsLightTargetPDF.ush, строка 23 · function

```
FLightTargetPDF GetLocalLightTargetPDF(int ForwardLightIndex,FDeferredLightData LightData,float4 LightAttenuation,float3 TranslatedWorldPosition,FMegaLightsMaterial Material,uint2 ScreenCoord)
```

AST · строки 23–60

```
25 Объявляет — float3 CameraVector = normalize(TranslatedWorldPosition - View.TranslatedWorldCameraOrigin);
27 Объявляет — float Dither = 0.5f;
28 Объявляет — float SurfaceShadow = 1.0f;
29 Объявляет — float AmbientOcclusion = 1.0f;
30 Записывает в LightData.ShadowedBits значение 1
32 Ветка препроцессора — #if INPUT_TYPE == INPUT_TYPE_HAIRSTRANDS || USE_HAIR_COMPLEX_TRANSMITTANCE
33   Если (Material.bNeedsComplexTransmittance)
35     Записывает в LightData.HairTransmittance значение EvaluateDualScattering(Material.DiffuseColor, Material.WorldNormal, Material.Roughness, CameraVector, -LightData.Direction)
39 Объявляет — FDeferredLightingSplit SplitLighting = GetMegaLightsSplitLighting( TranslatedWorldPosition, CameraVector, Material, AmbientOcclusion, ForwardLightIndex, LightData, LightAttenuation, Dither, ScreenCoord, SurfaceShadow);
45 Объявляет — float Lum = SplitLighting.LightingLuminance * View.PreExposure;
47 Если (Lum > MinSampleWeight && LightData.IESAtlasIndex >= 0)
49   Обновляет Lum операцией *= с ComputeLightProfileMultiplier(TranslatedWorldPosition, LightData.TranslatedWorldPosition, -LightData.Direction, LightData.Tangent, LightData.IESAtlasIndex)
52 Объявляет — FLightTargetPDF LightTargetPDF = InitLightTargetPDF();
53 Записывает в LightTargetPDF.Luminance значение Lum
55 Обновляет Lum операцией *= с SmoothFalloffMask(Lum, MinSampleWeight)
58 Записывает в LightTargetPDF.Weight значение log2(Lum + 1.0f)
59 Возвращает LightTargetPDF
```

<a id="sym-924575"></a>

## FMegaLightsMaterial::IsValid

Shaders/Private/MegaLights/MegaLightsMaterial.ush, строка 74 · function

```
bool FMegaLightsMaterial::IsValid()
```

AST · строки 74–77

```
76 Возвращает bIsValid
```

<a id="sym-924576"></a>

## FMegaLightsMaterial::IsSimple

Shaders/Private/MegaLights/MegaLightsMaterial.ush, строка 79 · function

```
bool FMegaLightsMaterial::IsSimple()
```

AST · строки 79–82

```
81 Возвращает bIsSimple
```

<a id="sym-924577"></a>

## FMegaLightsMaterial::IsSingle

Shaders/Private/MegaLights/MegaLightsMaterial.ush, строка 84 · function

```
bool FMegaLightsMaterial::IsSingle()
```

AST · строки 84–87

```
86 Возвращает bIsSingle
```

<a id="sym-924578"></a>

## FMegaLightsMaterial::IsComplexSpecial

Shaders/Private/MegaLights/MegaLightsMaterial.ush, строка 89 · function

```
bool FMegaLightsMaterial::IsComplexSpecial()
```

AST · строки 89–92

```
91 Возвращает bIsComplexSpecial
```

<a id="sym-924579"></a>

## LoadMaterial

Shaders/Private/MegaLights/MegaLightsMaterial.ush, строка 118 · function

```
FMegaLightsMaterial LoadMaterial(float2 ScreenUV,uint2 ScreenCoord,uint SampleIt=0)
```

Границы Ctags · строки 118–173

```
121 Объявляет — const uint3 PixelCoord = uint3(ScreenCoord, 0);
122 Объявляет — const float HairDeviceZ = HairStrands.HairOnlyDepthTexture.Load(PixelCoord).x;
123 Объявляет — const FNodeDesc NodeDesc = DecodeNodeDesc(HairStrands.HairSampleOffset.Load(PixelCoord));
124 Объявляет — const float PixelCoverage = min(HairStrands.HairCoverageTexture.Load(PixelCoord), 1);
126 Объявляет — FMegaLightsMaterial Out = (FMegaLightsMaterial)0;
127 Записывает в Out.DeviceZ значение HairDeviceZ
128 Записывает в Out.Depth значение ConvertFromDeviceZ(HairDeviceZ)
129 Записывает в Out.bIsValid значение HairDeviceZ > 0 && NodeDesc.Count > 0 && PixelCoverage > 0 && SampleIt < NodeDesc.Count
131 Объявляет — const uint TotalNodeCount = HairStrands.HairSampleCount[0];
132 Объявляет — const uint2 Resolution = GetHairSampleResolution(TotalNodeCount);
134 Если (Out.IsValid())
137   Объявляет — const FHairSample Sample = UnpackHairSample(HairStrands.HairSampleData[NodeDesc.Offset + SampleIt]);
138   Объявляет — FGBufferData GBuffer = HairSampleToGBufferData(Sample);
139   Объявляет — const bool bIsLit = GBuffer.ShadingModelID != SHADINGMODELID_UNLIT;
140   Записывает в GBuffer.Roughness значение max(GBuffer.Roughness, View.MinRoughness)
142   Записывает в Out.bIsValid значение bIsLit
143   Записывает в Out.bIsSimple значение false
144   Записывает в Out.bIsSingle значение false
145   Записывает в Out.bIsComplexSpecial значение false
146   Записывает в Out.bIsHair значение true
147   Записывает в Out.bIsTwoSided значение false
148   Записывает в Out.bIsFirstPerson значение false
149   Записывает в Out.bHasTransmission значение false
150   Записывает в Out.bNeedsSeparateSubsurfaceLightAccumulation значение false
151   Записывает в Out.bNeedsComplexTransmittance значение true
152   Записывает в Out.WorldNormal значение GBuffer.WorldNormal
153   Записывает в Out.WorldNormalForPositionBias значение GBuffer.WorldNormal
154   Записывает в Out.Depth значение Sample.Depth
155   Записывает в Out.Depth значение GBuffer.Depth
156   Записывает в Out.Roughness значение GBuffer.Roughness
157   Записывает в Out.DiffuseColor значение GBuffer.DiffuseColor
158   Записывает в Out.SpecularColor значение GBuffer.SpecularColor
159   Записывает в Out.GBuffer значение GBuffer
160   Записывает в Out.bAllowSpatialFilter значение true
162   Записывает в Out.WorldNormalForPositionBias значение ComputeHairNormalForPositionBias(ScreenUV, Out.Depth, Out.WorldNormal)
165   Записывает в Out.MacroGroupId значение Sample.MacroGroupId
166   Записывает в Out.LightingChannelMask значение Sample.LightChannelMask
167   Записывает в Out.Coverage значение saturate(From8bitCoverage(Sample.Coverage8bit))
168   Записывает в Out.GlobalIndex1D значение NodeDesc.Offset + SampleIt
169   Записывает в Out.GlobalIndex2D значение GetHairSampleCoord(Out.GlobalIndex1D, Resolution)
172 Возвращает Out
```

<a id="sym-924580"></a>

## GetDenoisingModulateFactors

Shaders/Private/MegaLights/MegaLightsMaterial.ush, строка 462 · function

```
FDenoisingModulateFactors GetDenoisingModulateFactors(FMegaLightsMaterial Material,float NoV)
```

AST · строки 462–480

```
464 Объявляет — float3 SpecularEnv = EnvBRDF(Material.SpecularColor, Material.Roughness, NoV);
467 Ветка препроцессора — #if 0
468   Если (Material.bIsHair)
470     Объявляет — float3 L = 0;
471     Записывает в SpecularEnv значение EvaluateEnvHair(Material.GBuffer, V, Material.WorldNormal, L /*out*/)
475 Объявляет — FDenoisingModulateFactors Factors;
477 Записывает в Factors.Diffuse значение lerp(0.04f, 1.0f, Material.DiffuseColor)
478 Записывает в Factors.Specular значение lerp(0.02f, 1.0f, SpecularEnv)
479 Возвращает Factors
```

<a id="sym-924581"></a>

## WAVESIZE

Shaders/Private/MegaLights/MegaLightsRayTracing.usf, строка 88 · function

```
WAVESIZE(WAVE_OP_WAVE_SIZE)
```

Границы Ctags с фрагментами · строки 88–211

```
96 Объявляет — const uint LinearThreadIndex = GroupThreadId.y * THREADGROUP_SIZE + GroupThreadId.x;
98 Если (LinearThreadIndex == 0)
98   Операция — 
99 Ветка препроцессора — #if WAVE_OP_WAVE_SIZE > 0
101   Записывает в SharedGroupSum значение 0
103   Ветка препроцессора — #else
105     Записывает в SharedTraceTexelAllocator значение 0
108     Вызывает GroupMemoryBarrierWithGroupSync()
111 Объявляет — const uint2 ThreadOffset = ZOrder2D(LinearThreadIndex, log2(THREADGROUP_SIZE));
112 Объявляет — const uint2 SampleCoord = SampleViewMin + GroupId.xy * THREADGROUP_SIZE + ThreadOffset;
114 Объявляет — bool bTraceValid = false;
115 Объявляет — uint TraceTexelForThisThread = 0;
117 Если (all(SampleCoord < SampleViewMin + SampleViewSize))
119   Ветка препроцессора — #if FAST_CLEAR
120     Объявляет — const uint2 TileCoord = (SampleCoordToDownsampledScreenCoord(SampleCoord) * GetDownsampleFactor()) / TILE_SIZE;
121     Если (!IsFastClearTile(MegaLightsTileBitmask[TileCoord]))
121       Операция — 
124   Объявляет — FLightSampleRay LightSampleRay = UnpackLightSampleRay(LightSampleRays[SampleCoord]);
126   Объявляет — bool bAcceptTrace = !LightSampleRay.bCompleted;
127   Если (CompactForScreenSpaceTraces != 0)
129     Если (UseFirstPersonScreenTraces == 0 && LightSampleRay.bIsFirstPerson)
131       Записывает в bAcceptTrace значение false
134     Если (UseHairScreenTraces == 0 && LightSampleRay.IsHair())
136       Записывает в bAcceptTrace значение false
140     Если (LightSampleRay.IsTwoSided() || LightSampleRay.IsTransmission())
142       Записывает в bAcceptTrace значение false
146   Если (bAcceptTrace)
148     Ветка препроцессора — #if WAVE_OP_WAVE_SIZE > 0
150       Записывает в bTraceValid значение true
151       Записывает в TraceTexelForThisThread значение PackTraceTexel(SampleCoord)
153       Ветка препроцессора — #else
155         Объявляет — uint SharedTexelOffset;
156         Вызывает InterlockedAdd(SharedTraceTexelAllocator, 1, SharedTexelOffset)
157         Записывает в SharedTraceTexels[SharedTexelOffset] значение PackTraceTexel(SampleCoord)
164 Вызывает GroupMemoryBarrierWithGroupSync()
166 Ветка препроцессора — #if WAVE_OP_WAVE_SIZE > 0
168   Объявляет — const uint LastLaneIndex = WaveGetLaneCount() - 1;
169   Объявляет — const uint LaneIndex = WaveGetLaneIndex();
170   Объявляет — const uint OffsetInWave = WavePrefixCountBits(bTraceValid);
171   Объявляет — uint OffsetInGroup = 0;
173   Если (LaneIndex == LastLaneIndex)
176     Объявляет — const uint ThisWaveSum = OffsetInWave + (bTraceValid ? 1 : 0);
177     Вызывает InterlockedAdd(SharedGroupSum, ThisWaveSum, OffsetInGroup)
179   Записывает в OffsetInGroup значение WaveReadLaneAt(OffsetInGroup, LastLaneIndex) + OffsetInWave
181   Вызывает GroupMemoryBarrierWithGroupSync()
184   Если (LinearThreadIndex == 0)
186     Вызывает InterlockedAdd(RWCompactedTraceTexelAllocator[0], SharedGroupSum, SharedGlobalTraceTexelStartOffset)
189   Вызывает GroupMemoryBarrierWithGroupSync()
191   Если (bTraceValid)
193     Записывает в RWCompactedTraceTexelData[SharedGlobalTraceTexelStartOffset + OffsetInGroup] значение TraceTexelForThisThread
196   Ветка препроцессора — #else
198     Если (LinearThreadIndex == 0)
200       Вызывает InterlockedAdd(RWCompactedTraceTexelAllocator[0], SharedTraceTexelAllocator, SharedGlobalTraceTexelStartOffset)
203     Вызывает GroupMemoryBarrierWithGroupSync()
205     Если (LinearThreadIndex < SharedTraceTexelAllocator)
207       Записывает в RWCompactedTraceTexelData[SharedGlobalTraceTexelStartOffset + LinearThreadIndex] значение SharedTraceTexels[LinearThreadIndex]
```

<a id="sym-924582"></a>

## CastShadow

Shaders/Private/MegaLights/MegaLightsRayTracing.usf, строка 227 · function

```
bool CastShadow(uint SceneLightingChannelsMask)
```

AST · строки 227–230

```
229 Возвращает (SceneLightingChannelsMask & (1 << LIGHTING_CHANNELS_TEXTURE_CAST_SHADOWS_BIT)) != 0
```

<a id="sym-924583"></a>

## HasRaytracingRepresentation

Shaders/Private/MegaLights/MegaLightsRayTracing.usf, строка 232 · function

```
bool HasRaytracingRepresentation(uint SceneLightingChannelsMask)
```

AST · строки 232–235

```
234 Возвращает (SceneLightingChannelsMask & (1 << LIGHTING_CHANNELS_TEXTURE_RAY_TRACING_REPRESENTATION_BIT)) != 0
```

<a id="sym-924584"></a>

## ApplyScreenSpaceRayBias

Shaders/Private/MegaLights/MegaLightsRayTracing.usf, строка 263 · prototype

```
ApplyScreenSpaceRayBias(TranslatedWorldPosition,SceneWorldNormal,ScreenUV,SceneDepth)
```

Вхождение вызова · строки 263–263

```
263 В теле другой функции вызывается ApplyScreenSpaceRayBias(TranslatedWorldPosition, SceneWorldNormal, ScreenUV, SceneDepth). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924585"></a>

## AddLineTWS

Shaders/Private/MegaLights/MegaLightsRayTracing.usf, строка 369 · prototype

```
AddLineTWS(DebugContext,RayStart,RayEnd,RayColor,RayColor)
```

Вхождение вызова · строки 369–369

```
369 В теле другой функции вызывается AddLineTWS(DebugContext, RayStart, RayEnd, RayColor, RayColor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924586"></a>

## AddLineTWS

Shaders/Private/MegaLights/MegaLightsRayTracing.usf, строка 449 · prototype

```
AddLineTWS(DebugContext,RayStart,RayEnd,RayColor)
```

Вхождение вызова · строки 449–449

```
449 В теле другой функции вызывается AddLineTWS(DebugContext, RayStart, RayEnd, RayColor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924587"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsRayTracing.usf, строка 476 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 476–476

```
476 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924588"></a>

## Print

Shaders/Private/MegaLights/MegaLightsRayTracing.usf, строка 479 · prototype

```
Print(Context,VSMIndirectArgs[DISPATCH_INDIRECT_UINT_COUNT * 2+0])
```

Вхождение вызова · строки 479–479

```
479 В теле другой функции вызывается Print(Context, VSMIndirectArgs[DISPATCH_INDIRECT_UINT_COUNT * 2 + 0]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924589"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsRayTracing.usf, строка 480 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 480–480

```
480 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924590"></a>

## Print

Shaders/Private/MegaLights/MegaLightsRayTracing.usf, строка 483 · prototype

```
Print(Context,ScreenIndirectArgs[DISPATCH_INDIRECT_UINT_COUNT * 2+0])
```

Вхождение вызова · строки 483–483

```
483 В теле другой функции вызывается Print(Context, ScreenIndirectArgs[DISPATCH_INDIRECT_UINT_COUNT * 2 + 0]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924591"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsRayTracing.usf, строка 484 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 484–484

```
484 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924592"></a>

## Print

Shaders/Private/MegaLights/MegaLightsRayTracing.usf, строка 487 · prototype

```
Print(Context,WorldIndirectArgs[DISPATCH_INDIRECT_UINT_COUNT * 2+0])
```

Вхождение вызова · строки 487–487

```
487 В теле другой функции вызывается Print(Context, WorldIndirectArgs[DISPATCH_INDIRECT_UINT_COUNT * 2 + 0]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924593"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsRayTracing.usf, строка 488 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 488–488

```
488 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924594"></a>

## Print

Shaders/Private/MegaLights/MegaLightsRayTracing.usf, строка 491 · prototype

```
Print(Context,WorldMaterialRetraceIndirectArgs[DISPATCH_INDIRECT_UINT_COUNT * 2+0])
```

Вхождение вызова · строки 491–491

```
491 В теле другой функции вызывается Print(Context, WorldMaterialRetraceIndirectArgs[DISPATCH_INDIRECT_UINT_COUNT * 2 + 0]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924595"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsRayTracing.usf, строка 492 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 492–492

```
492 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924596"></a>

## Print

Shaders/Private/MegaLights/MegaLightsRayTracing.usf, строка 495 · prototype

```
Print(Context,VolumeIndirectArgs[DISPATCH_INDIRECT_UINT_COUNT * 2+0])
```

Вхождение вызова · строки 495–495

```
495 В теле другой функции вызывается Print(Context, VolumeIndirectArgs[DISPATCH_INDIRECT_UINT_COUNT * 2 + 0]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924597"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsRayTracing.usf, строка 496 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 496–496

```
496 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924598"></a>

## Print

Shaders/Private/MegaLights/MegaLightsRayTracing.usf, строка 499 · prototype

```
Print(Context,TranslucencyVolume0IndirectArgs[DISPATCH_INDIRECT_UINT_COUNT * 2+0])
```

Вхождение вызова · строки 499–499

```
499 В теле другой функции вызывается Print(Context, TranslucencyVolume0IndirectArgs[DISPATCH_INDIRECT_UINT_COUNT * 2 + 0]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924599"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsRayTracing.usf, строка 500 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 500–500

```
500 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924600"></a>

## Print

Shaders/Private/MegaLights/MegaLightsRayTracing.usf, строка 503 · prototype

```
Print(Context,TranslucencyVolume1IndirectArgs[DISPATCH_INDIRECT_UINT_COUNT * 2+0])
```

Вхождение вызова · строки 503–503

```
503 В теле другой функции вызывается Print(Context, TranslucencyVolume1IndirectArgs[DISPATCH_INDIRECT_UINT_COUNT * 2 + 0]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924601"></a>

## AddTextBackground

Shaders/Private/MegaLights/MegaLightsRayTracing.usf, строка 505 · prototype

```
AddTextBackground(Context,FontBackground)
```

Вхождение вызова · строки 505–505

```
505 В теле другой функции вызывается AddTextBackground(Context, FontBackground). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924602"></a>

## GenerateShadowRay

Shaders/Private/MegaLights/MegaLightsRayTracing.ush, строка 10 · function

```
bool GenerateShadowRay(FLightShaderParameters LightParameters,bool bSpotLight,bool bRectLight,bool bDirLight,float3 TranslatedWorldPosition,float3 WorldNormal,float2 RandSample,out float3 RayOrigin,out float3 RayDirection,out float RayTMin,out float RayTMax)
```

AST · строки 10–74

```
23 Объявляет — float RayPdf = 0.0;
24 Если (bRectLight)
26   Возвращает GenerateRectLightOcclusionRay( LightParameters, TranslatedWorldPosition, WorldNormal, RandSample, /* out */ RayOrigin, /* out */ RayDirection, /* out */ RayTMin, /* out */ RayTMax, /* out */ RayPdf)
36 Иначе
36   Если (bDirLight)
38     Вызывает GenerateDirectionalLightOcclusionRay( LightParameters, TranslatedWorldPosition, WorldNormal, RandSample, /* out */ RayOrigin, /* out */ RayDirection, /* out */ RayTMin, /* out */ RayTMax)
47     Возвращает true
49   Иначе
52     Если (LightParameters.SourceLength > 0.0)
54       Возвращает GenerateCapsuleLightOcclusionRayWithSolidAngleSampling( LightParameters, TranslatedWorldPosition, WorldNormal, RandSample, /* out */ RayOrigin, /* out */ RayDirection, /* out */ RayTMin, /* out */ RayTMax, /* out */ RayPdf)
64     Возвращает GenerateSphereLightOcclusionRayWithSolidAngleSampling( LightParameters, TranslatedWorldPosition, WorldNormal, RandSample, /* out */ RayOrigin, /* out */ RayDirection, /* out */ RayTMin, /* out */ RayTMax, /* out */ RayPdf)
```

<a id="sym-924603"></a>

## GetLightSampleTrace

Shaders/Private/MegaLights/MegaLightsRayTracing.ush, строка 85 · function

```
FLightSampleTrace GetLightSampleTrace(float3 TranslatedWorldPosition,uint LocalLightIndex,float2 LightSampleUV)
```

AST · строки 85–127

```
87 Объявляет — FLightSampleTrace LightSampleTrace;
88 Записывает в LightSampleTrace.Direction значение 0.0f
89 Записывает в LightSampleTrace.Distance значение 0.0f
91 Если (LocalLightIndex != MAX_LOCAL_LIGHT_INDEX)
93   Объявляет — const FForwardLightData ForwardLightData = GetForwardLightData(LocalLightIndex, 0);
94   Объявляет — const FDeferredLightData LightData = ConvertToDeferredLight(ForwardLightData);
95   Объявляет — const FLightShaderParameters LightParameters = ConvertToLightShaderParameters(LightData);
97   Объявляет — float3 Unused;
98   Объявляет — float Unused2;
100   Объявляет — bool bValid = GenerateShadowRay( LightParameters, LightData.bSpotLight, LightData.bRectLight, !LightData.bRadialLight, TranslatedWorldPosition, float3(0, 0, 0), LightSampleUV, Unused, LightSampleTrace.Direction, Unused2, LightSampleTrace.Distance);
112   Если (!bValid)
120     Объявляет — float3 ToLight = LightParameters.TranslatedWorldPosition - TranslatedWorldPosition;
121     Записывает в LightSampleTrace.Distance значение length(ToLight)
122     Записывает в LightSampleTrace.Direction значение ToLight * rcp(LightSampleTrace.Distance)
126 Возвращает LightSampleTrace
```

<a id="sym-924604"></a>

## PackTraceTexel

Shaders/Private/MegaLights/MegaLightsRayTracing.ush, строка 129 · function

```
uint PackTraceTexel(uint2 SampleCoord)
```

AST · строки 129–134

```
131 Объявляет — uint PackedTraceTexel = SampleCoord.y & 0xFFFF;
132 Обновляет PackedTraceTexel операцией |= с (SampleCoord.x & 0xFFFF) << 16
133 Возвращает PackedTraceTexel
```

<a id="sym-924605"></a>

## UnpackTraceTexel

Shaders/Private/MegaLights/MegaLightsRayTracing.ush, строка 136 · function

```
uint2 UnpackTraceTexel(uint PackedTraceTexel)
```

AST · строки 136–142

```
138 Объявляет — uint2 SampleCoord;
139 Записывает в SampleCoord.x значение PackedTraceTexel >> 16
140 Записывает в SampleCoord.y значение PackedTraceTexel & 0xFFFF
141 Возвращает SampleCoord
```

<a id="sym-924606"></a>

## PackTraceVoxel

Shaders/Private/MegaLights/MegaLightsRayTracing.ush, строка 144 · function

```
uint PackTraceVoxel(uint3 SampleCoord)
```

AST · строки 144–150

```
146 Объявляет — uint PackedTraceVoxel = SampleCoord.z & 0x3FF;
147 Обновляет PackedTraceVoxel операцией |= с (SampleCoord.y & 0x3FF) << 10
148 Обновляет PackedTraceVoxel операцией |= с (SampleCoord.x & 0x3FF) << 20
149 Возвращает PackedTraceVoxel
```

<a id="sym-924607"></a>

## UnpackTraceVoxel

Shaders/Private/MegaLights/MegaLightsRayTracing.ush, строка 152 · function

```
uint3 UnpackTraceVoxel(uint PackedTraceVoxel)
```

AST · строки 152–159

```
154 Объявляет — uint3 SampleCoord;
155 Записывает в SampleCoord.x значение (PackedTraceVoxel >> 20) & 0x3FF
156 Записывает в SampleCoord.y значение (PackedTraceVoxel >> 10) & 0x3FF
157 Записывает в SampleCoord.z значение PackedTraceVoxel & 0x3FF
158 Возвращает SampleCoord
```

<a id="sym-924608"></a>

## GetSampleCoord

Shaders/Private/MegaLights/MegaLightsSampling.usf, строка 105 · function

```
uint2 GetSampleCoord(uint2 DownsampledScreenCoord,uint LightSampleX,uint LightSampleY)
```

AST · строки 105–108

```
107 Возвращает DownsampledScreenCoord * NumSamplesPerPixel + uint2(LightSampleX, LightSampleY)
```

<a id="sym-924609"></a>

## GetSampleCoord

Shaders/Private/MegaLights/MegaLightsSampling.usf, строка 110 · function

```
uint2 GetSampleCoord(uint2 DownsampledScreenCoord,uint LightSampleIndex)
```

Возвращает результат GetSampleCoord с аргументами DownsampledScreenCoord, LightSampleIndex % NUM_SAMPLES_PER_PIXEL_2D_X, LightSampleIndex / NUM_SAMPLES_PER_PIXEL_2D_X. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает GetSampleCoord(DownsampledScreenCoord, LightSampleIndex % NUM_SAMPLES_PER_PIXEL_2D_X, LightSampleIndex / NUM_SAMPLES_PER_PIXEL_2D_X)
```

<a id="sym-924610"></a>

## SampleLight

Shaders/Private/MegaLights/MegaLightsSampling.usf, строка 117 · function

```
void SampleLight(uint2 ScreenCoord,float3 TranslatedWorldPosition,const FMegaLightsMaterial Material,uint VisibleLightHash[VISIBLE_LIGHT_HASH_SIZE],bool bHasValidHistory,uint ForwardLightIndex,FDeferredLightData LightData,FForwardLightData ForwardLightData,uint LightLightingChannelMask,inout FLightSampler LightSampler,inout FDebugContext DebugContext)
```

AST · строки 117–212

```
130 Если ((Material.LightingChannelMask & LightLightingChannelMask) == 0)
132   Завершает вызов без значения
135 Объявляет — const uint LightSceneId = ForwardLightData.LightSceneId;
136 Объявляет — const int PrevForwardLightIndex = ForwardLightData.PrevLocalLightIndex;
138 Если (UseLightFunctionAtlas == 0)
140   Записывает в LightData.LightFunctionAtlasLightIndex значение 0
143 Если (UseIESProfiles == 0)
145   Записывает в LightData.IESAtlasIndex значение -1
148 Если (!IsRectLightTileType(TILE_TYPE))
150   Записывает в LightData.bRectLight значение false
153 Если (!IsTexturedLightTileType(TILE_TYPE))
155   Записывает в LightData.RectLightData.AtlasData.AtlasMaxLevel значение MAX_RECT_ATLAS_MIP
158 Объявляет — float4 LightAttenuation = 1.0f;
159 Если (Material.bHasTransmission)
161   Записывает в LightAttenuation.w значение UnpackUseTransmission(ForwardLightData) ? TransmissionSampleWeight : 0.0f
164 Объявляет — FLightTargetPDF LightTargetPDF = GetLocalLightTargetPDF(ForwardLightIndex, LightData, LightAttenuation, TranslatedWorldPosition, Material, ScreenCoord);
166 Объявляет — bool bWasVisibleInLastFrame = true;
167 Если (bGuideByHistory && LightTargetPDF.Weight > 0.0 && PrevForwardLightIndex >= 0)
169   Записывает в bWasVisibleInLastFrame значение IsLightVisible(VisibleLightHash, PrevForwardLightIndex)
171   Если (!bWasVisibleInLastFrame)
173     Объявляет — float LightPowerHistoryRatio = LightPowerHistoryRatioBuffer[ForwardLightIndex];
174     Объявляет — float PrevWeightEstimate = LightTargetPDF.Luminance * LightPowerHistoryRatio;
178     Записывает в bWasVisibleInLastFrame значение PrevWeightEstimate < MinSampleWeight
182 Ветка препроцессора — #if DEBUG_MODE
183   Если (DebugContext.bIsActive)
185     Вызывает Newline(DebugContext)
186     Вызывает PrintLightType(DebugContext, LightData)
187     Вызывает Print(DebugContext, LightSceneId, Select(LightSceneId == DebugLightId, FontSelected, FontValue), 10, 1)
188     Вызывает Print(DebugContext, ForwardLightIndex, Select(LightSceneId == DebugLightId, FontSelected, FontValue), 10, 1)
189     Вызывает Print(DebugContext, LightTargetPDF.Weight, Select(LightTargetPDF.Weight > 0.0, FontWhite, FontGrey))
190     Вызывает Print(DebugContext, LightData.LightFunctionAtlasLightIndex, Select(LightData.LightFunctionAtlasLightIndex != 0, FontWhite, FontGrey), 10, 1)
191     Вызывает Print(DebugContext, LightData.IESAtlasIndex, Select(LightData.IESAtlasIndex != -1, FontWhite, FontGrey), 10, 1)
192     Вызывает Print(DebugContext, bWasVisibleInLastFrame ? 1u : 0u, Select(LightTargetPDF.Weight > 0.0 && bWasVisibleInLastFrame, FontWhite, FontGrey), 4, 1)
194     Если ((DebugVisualizeLight != 0 && LightTargetPDF.Weight > 0.0 && LightSceneId == DebugLightId) || DebugVisualizeLight == 2)
196       Объявляет — const float4 DebugLightColor = bWasVisibleInLastFrame ? float4(0, 1, 0, 1) : float4(0, 0.5f, 0, 1);
197       Вызывает AddSphereTWS(DebugContext, LightData.TranslatedWorldPosition, 10.0f, DebugLightColor)
198       Вызывает AddLineTWS(DebugContext, TranslatedWorldPosition, LightData.TranslatedWorldPosition, DebugLightColor)
203 Если (LightTargetPDF.Weight > 0.0)
205   Если (!bWasVisibleInLastFrame)
207     Обновляет LightTargetPDF.Weight операцией *= с bHasValidHistory ? LightHiddenPDFWeight : LightHiddenPDFWeightForHistoryMiss
210   Вызывает AddLightSample(LightSampler, LightTargetPDF.Weight, ForwardLightIndex, bWasVisibleInLastFrame, LightData.bRadialLight)
```

<a id="sym-924611"></a>

## SampleLocalLight

Shaders/Private/MegaLights/MegaLightsSampling.usf, строка 214 · function

```
void SampleLocalLight(uint2 ScreenCoord,float3 TranslatedWorldPosition,const FMegaLightsMaterial Material,uint VisibleLightHash[VISIBLE_LIGHT_HASH_SIZE],bool bHasValidHistory,uint LocalLightIndex,inout FLightSampler LightSampler,inout FDebugContext DebugContext)
```

AST · строки 214–243

```
224 Объявляет — const FLocalLightData LocalLightData = GetLocalLightData(LocalLightIndex, 0);
225 Объявляет — FDeferredLightData LightData = ConvertToDeferredLight(LocalLightData);
227 Объявляет — float LightWeightEstimate = EstimateLocalLight(LightData, TranslatedWorldPosition);
228 Если (LightWeightEstimate >= MinSampleWeightEstimate)
230   Вызывает SampleLight( ScreenCoord, TranslatedWorldPosition, Material, VisibleLightHash, bHasValidHistory, LocalLightIndex, LightData, LocalLightData.Internal, UnpackLightingChannelMask(LocalLightData), LightSampler, DebugContext)
```

<a id="sym-924612"></a>

## SampleDirectionalLight

Shaders/Private/MegaLights/MegaLightsSampling.usf, строка 245 · function

```
void SampleDirectionalLight(uint DirectionalLightIndex,uint2 ScreenCoord,float3 TranslatedWorldPosition,const FMegaLightsMaterial Material,uint VisibleLightHash[VISIBLE_LIGHT_HASH_SIZE],bool bHasValidHistory,inout FLightSampler LightSampler,inout FDebugContext DebugContext)
```

AST · строки 245–274

```
255 Объявляет — uint LightIndex = ForwardLightStruct.DirectionalLightIndices[DirectionalLightIndex];
256 Объявляет — FForwardLightData ForwardLightData = GetForwardLightData(LightIndex, 0);
258 Объявляет — FDeferredLightData LightData = ConvertToDeferredLight(ForwardLightData);
259 Записывает в LightData.bRadialLight значение false
260 Записывает в LightData.bInverseSquared значение false
262 Вызывает SampleLight( ScreenCoord, TranslatedWorldPosition, Material, VisibleLightHash, bHasValidHistory, LightIndex, LightData, ForwardLightData, UnpackLightingChannelMask(ForwardLightData), LightSampler, DebugContext)
```

<a id="sym-924613"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsSampling.usf, строка 343 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 343–343

```
343 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924614"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsSampling.usf, строка 347 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 347–347

```
347 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924615"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsSampling.usf, строка 350 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 350–350

```
350 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924616"></a>

## PrintTileTypeString

Shaders/Private/MegaLights/MegaLightsSampling.usf, строка 352 · prototype

```
PrintTileTypeString(DebugContext,TILE_TYPE,Select (IsSimpleShadingTileType (TILE_TYPE),FontGreen,FontRed))
```

Вхождение вызова · строки 352–352

```
352 В теле другой функции вызывается PrintTileTypeString(DebugContext, TILE_TYPE, Select(IsSimpleShadingTileType(TILE_TYPE), FontGreen, FontRed)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924617"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsSampling.usf, строка 353 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 353–353

```
353 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924618"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsSampling.usf, строка 356 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 356–356

```
356 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924619"></a>

## Print

Shaders/Private/MegaLights/MegaLightsSampling.usf, строка 358 · prototype

```
Print(DebugContext,NumLightsInGridCell,FontValue)
```

Вхождение вызова · строки 358–358

```
358 В теле другой функции вызывается Print(DebugContext, NumLightsInGridCell, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924620"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsSampling.usf, строка 359 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 359–359

```
359 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924621"></a>

## Print

Shaders/Private/MegaLights/MegaLightsSampling.usf, строка 361 · prototype

```
Print(DebugContext,GridIndex,FontValue)
```

Вхождение вызова · строки 361–361

```
361 В теле другой функции вызывается Print(DebugContext, GridIndex, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924622"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsSampling.usf, строка 362 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 362–362

```
362 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924623"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsSampling.usf, строка 365 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 365–365

```
365 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924624"></a>

## Print

Shaders/Private/MegaLights/MegaLightsSampling.usf, строка 367 · prototype

```
Print(DebugContext,bHasValidHistory,FontValue)
```

Вхождение вызова · строки 367–367

```
367 В теле другой функции вызывается Print(DebugContext, bHasValidHistory, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924625"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsSampling.usf, строка 368 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 368–368

```
368 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924626"></a>

## InitLightSamplerFromSequence

Shaders/Private/MegaLights/MegaLightsSampling.usf, строка 393 · prototype

```
InitLightSamplerFromSequence(LightSampler,DownsampledScreenCoord,MegaLightsStateFrameIndex)
```

Вхождение вызова · строки 393–393

```
393 В теле другой функции вызывается InitLightSamplerFromSequence(LightSampler, DownsampledScreenCoord, MegaLightsStateFrameIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924627"></a>

## SampleLocalLight

Shaders/Private/MegaLights/MegaLightsSampling.usf, строка 420 · prototype

```
SampleLocalLight(ScreenCoord,TranslatedWorldPosition,Material,VisibleLightHash,bHasValidHistory,LocalLightIndex,LightSampler,DebugContext)
```

Вхождение вызова · строки 420–420

```
420 В теле другой функции вызывается SampleLocalLight(ScreenCoord, TranslatedWorldPosition, Material, VisibleLightHash, bHasValidHistory, LocalLightIndex, LightSampler, DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924628"></a>

## SampleLocalLight

Shaders/Private/MegaLights/MegaLightsSampling.usf, строка 440 · prototype

```
SampleLocalLight(ScreenCoord,TranslatedWorldPosition,Material,VisibleLightHash,bHasValidHistory,LocalLightIndex,LightSampler,DebugContext)
```

Вхождение вызова · строки 440–440

```
440 В теле другой функции вызывается SampleLocalLight(ScreenCoord, TranslatedWorldPosition, Material, VisibleLightHash, bHasValidHistory, LocalLightIndex, LightSampler, DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924629"></a>

## SampleDirectionalLight

Shaders/Private/MegaLights/MegaLightsSampling.usf, строка 448 · prototype

```
SampleDirectionalLight(Index,ScreenCoord,TranslatedWorldPosition,Material,VisibleLightHash,bHasValidHistory,LightSampler,DebugContext)
```

Вхождение вызова · строки 448–448

```
448 В теле другой функции вызывается SampleDirectionalLight(Index, ScreenCoord, TranslatedWorldPosition, Material, VisibleLightHash, bHasValidHistory, LightSampler, DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924630"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsSampling.usf, строка 454 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 454–454

```
454 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924631"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsSampling.usf, строка 458 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 458–458

```
458 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924632"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsSampling.usf, строка 459 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 459–459

```
459 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924633"></a>

## Get1D

Shaders/Private/MegaLights/MegaLightsSampling.usf, строка 491 · prototype

```
RandSequence. Get1D()
```

Комментарий исходника

```
The Get1D() are to skip the first two samples used in the lights selection above, ensuring area light uv sampling is uncorrelated to it.
```

<a id="sym-924634"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsSampling.usf, строка 564 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 564–564

```
564 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924635"></a>

## AddTextBackground

Shaders/Private/MegaLights/MegaLightsSampling.usf, строка 596 · prototype

```
AddTextBackground(DebugContext,FontBackground)
```

Вхождение вызова · строки 596–596

```
596 В теле другой функции вызывается AddTextBackground(DebugContext, FontBackground). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924636"></a>

## InitCandidateLightSample

Shaders/Private/MegaLights/MegaLightsSampling.ush, строка 20 · function

```
FCandidateLightSample InitCandidateLightSample()
```

AST · строки 20–27

```
22 Объявляет — FCandidateLightSample LightSample;
23 Записывает в LightSample.LocalLightIndex значение MAX_LOCAL_LIGHT_INDEX
24 Записывает в LightSample.bLightWasVisible значение true
25 Записывает в LightSample.Weight значение 0.0f
26 Возвращает LightSample
```

<a id="sym-924637"></a>

## PackCandidateLightSample

Shaders/Private/MegaLights/MegaLightsSampling.ush, строка 29 · function

```
uint PackCandidateLightSample(FCandidateLightSample LightSample)
```

AST · строки 29–36

```
32 Объявляет — uint PackedSample = LightSample.LocalLightIndex & 0x7FFF;
33 Обновляет PackedSample операцией |= с (f32tof16(LightSample.Weight) & 0x7FFF) << 16
34 Обновляет PackedSample операцией |= с LightSample.bLightWasVisible ? (1U << 31) : 0U
35 Возвращает PackedSample
```

<a id="sym-924638"></a>

## UnpackCandidateLightSample

Shaders/Private/MegaLights/MegaLightsSampling.ush, строка 38 · function

```
FCandidateLightSample UnpackCandidateLightSample(uint PackedSample)
```

AST · строки 38–45

```
40 Объявляет — FCandidateLightSample LightSample;
41 Записывает в LightSample.LocalLightIndex значение PackedSample & 0xFFFF
42 Записывает в LightSample.bLightWasVisible значение (PackedSample & (1U << 31)) != 0
43 Записывает в LightSample.Weight значение f16tof32((PackedSample >> 16) & 0x7FFF)
44 Возвращает LightSample
```

<a id="sym-924639"></a>

## InitLightSamplerStratified

Shaders/Private/MegaLights/MegaLightsSampling.ush, строка 54 · function

```
FLightSampler InitLightSamplerStratified(float RandomScalar)
```

AST · строки 54–66

```
56 Объявляет — FLightSampler LightSampler;
57 Записывает в LightSampler.WeightSum значение 0.0f
59 Цикл — for (uint LightSampleIndex = 0; LightSampleIndex < NUM_SAMPLES_1D; ++LightSampleIndex)
61   Записывает в LightSampler.PackedSamples[LightSampleIndex] значение PackCandidateLightSample(InitCandidateLightSample())
62   Записывает в LightSampler.LightIndexRandom[LightSampleIndex] значение (RandomScalar + LightSampleIndex) / NUM_SAMPLES_1D
65 Возвращает LightSampler
```

<a id="sym-924640"></a>

## InitLightSamplerFromSequence

Shaders/Private/MegaLights/MegaLightsSampling.ush, строка 68 · function

```
void InitLightSamplerFromSequence(inout FLightSampler LightSampler,uint2 ScreenCoord,uint StateFrameIndex)
```

AST · строки 68–79

```
70 Записывает в LightSampler.WeightSum значение 0.0f
72 Цикл — for (uint LightSampleIndex = 0; LightSampleIndex < NUM_SAMPLES_1D; ++LightSampleIndex)
74   Объявляет — FRandomSequence RandSequence = RandomSequenceCreate(uint3(ScreenCoord, StateFrameIndex), LightSampleIndex, NUM_SAMPLES_1D);
76   Записывает в LightSampler.PackedSamples[LightSampleIndex] значение PackCandidateLightSample(InitCandidateLightSample())
77   Записывает в LightSampler.LightIndexRandom[LightSampleIndex] значение RandSequence.Get1D()
```

<a id="sym-924641"></a>

## AddLightSample

Shaders/Private/MegaLights/MegaLightsSampling.ush, строка 84 · function

```
void AddLightSample(inout FLightSampler LightSampler,float SampleWeight,uint ForwardLightIndex,bool bWasVisibleInLastFrame,bool bRadialLight)
```

AST · строки 84–115

```
87 Если (!bRadialLight && DirectionalLightSampleRatio > 0.0f)
89   Записывает в SampleWeight значение min(SampleWeight, max(LightSampler.WeightSum, DirectionalMinSampleClampingWeight) * DirectionalLightSampleRatio)
92 Объявляет — float Tau = LightSampler.WeightSum / (LightSampler.WeightSum + SampleWeight);
93 Обновляет LightSampler.WeightSum операцией += с SampleWeight
95 Цикл — for (uint LightSampleIndex = 0; LightSampleIndex < NUM_SAMPLES_1D; ++LightSampleIndex)
97   Если (LightSampler.LightIndexRandom[LightSampleIndex] < Tau)
99     Обновляет LightSampler.LightIndexRandom[LightSampleIndex] операцией /= с Tau
101   Иначе
104     Записывает в LightSampler.LightIndexRandom[LightSampleIndex] значение (LightSampler.LightIndexRandom[LightSampleIndex] - Tau) / (1.0f - Tau)
106     Объявляет — FCandidateLightSample LightSample = InitCandidateLightSample();
107     Записывает в LightSample.LocalLightIndex значение ForwardLightIndex
108     Записывает в LightSample.bLightWasVisible значение bWasVisibleInLastFrame
109     Записывает в LightSample.Weight значение SampleWeight
110     Записывает в LightSampler.PackedSamples[LightSampleIndex] значение PackCandidateLightSample(LightSample)
113   Записывает в LightSampler.LightIndexRandom[LightSampleIndex] значение clamp(LightSampler.LightIndexRandom[LightSampleIndex], 0, 0.9999f)
```

<a id="sym-924642"></a>

## PrintLightType

Shaders/Private/MegaLights/MegaLightsSampling.ush, строка 118 · function

```
void PrintLightType(inout FDebugContext DebugContext,FDeferredLightData LightData)
```

AST · строки 118–136

```
120 Если (LightData.bRectLight)
122   Вызывает Print(DebugContext, TEXT("Rct  "), FontValue)
124 Иначе
124   Если (LightData.bSpotLight)
126     Вызывает Print(DebugContext, TEXT("Spt  "), FontValue)
128   Иначе
128     Если (!LightData.bRadialLight)
130       Вызывает Print(DebugContext, TEXT("Dir  "), FontLightGreen)
132     Иначе
134       Вызывает Print(DebugContext, TEXT("Pnt  "), FontValue)
```

<a id="sym-924643"></a>

## IsAreaLight

Shaders/Private/MegaLights/MegaLightsSampling.ush, строка 139 · function

```
bool IsAreaLight(FDeferredLightData LightData)
```

AST · строки 139–142

```
141 Возвращает LightData.SourceRadius > 0.001 || LightData.SourceLength > 0.01f
```

<a id="sym-924644"></a>

## FindNextLocalLightIndex

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 103 · function

```
bool FindNextLocalLightIndex(uint PackedLightSamples[NUM_SAMPLES_PER_PIXEL_1D],inout uint NextLocalLightIndex)
```

AST · строки 103–123

```
105 Объявляет — bool bAnySampleValid = false;
107 Цикл — for (uint SampleIndex = 0; SampleIndex < NUM_SAMPLES_PER_PIXEL_1D; ++SampleIndex)
109   Объявляет — FLightSample LightSample = UnpackLightSample(PackedLightSamples[SampleIndex]);
111   Если (LightSample.LocalLightIndex < MAX_LOCAL_LIGHT_INDEX)
113     Записывает в bAnySampleValid значение true
116   Если (LightSample.bVisible)
118     Записывает в NextLocalLightIndex значение min(NextLocalLightIndex, LightSample.LocalLightIndex)
122 Возвращает bAnySampleValid
```

<a id="sym-924645"></a>

## AccumulateLightSample

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 125 · function

```
void AccumulateLightSample(uint PackedLightSamples[NUM_SAMPLES_PER_PIXEL_1D],uint LocalLightIndex,inout uint NextLocalLightIndex,inout float SampleWeightSum,inout float WeightRatioSum,inout uint ValidSampleMask,inout FDebugContext DebugContext)
```

AST · строки 125–163

```
127 Объявляет — uint NumMergedSamples = 1;
129 Цикл — for (uint SampleIndex = 0; SampleIndex < NUM_SAMPLES_PER_PIXEL_1D; ++SampleIndex)
131   Объявляет — FLightSample LightSample = UnpackLightSample(PackedLightSamples[SampleIndex]);
133   Если (LightSample.LocalLightIndex == LocalLightIndex)
136     Если (LightSample.Weight == 0.0f)
138       Операция — ++NumMergedSamples
140     Иначе
142       Если (LightSample.bVisible)
144         Объявляет — float ShadingWeight = min(LightSample.Weight, LightSample.bGuidedAsVisible ? MaxShadingWeight : MaxShadingWeightForHiddenLight);
145         Обновляет SampleWeightSum операцией += с ShadingWeight * NumMergedSamples
147         Если (LightSample.bGuidedAsVisible)
149           Обновляет WeightRatioSum операцией += с NumMergedSamples / LightSample.Weight
152         Обновляет ValidSampleMask операцией |= с 1u << SampleIndex
153         Записывает в NumMergedSamples значение 1
158   Если (LightSample.bVisible && LightSample.LocalLightIndex > LocalLightIndex)
160     Записывает в NextLocalLightIndex значение min(NextLocalLightIndex, LightSample.LocalLightIndex)
```

<a id="sym-924646"></a>

## IsValidDownsampledCoord

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 165 · function

```
bool IsValidDownsampledCoord(uint2 DownsampledScreenCoord)
```

Возвращает результат all с аргументами DownsampledScreenCoord.xy < DownsampledViewMin + DownsampledViewSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает all(DownsampledScreenCoord.xy < DownsampledViewMin + DownsampledViewSize)
```

<a id="sym-924647"></a>

## GetNormalWeight

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 170 · function

```
float GetNormalWeight(float3 SceneWorldNormal,uint2 DownsampledScreenCoord)
```

AST · строки 170–178

```
172 Объявляет — float3 SampleWorldNormal = normalize(DecodeNormal(DownsampledSceneWorldNormal[DownsampledScreenCoord]));
174 Объявляет — float AngleBetweenNormals = acosFast(saturate(dot(SampleWorldNormal, SceneWorldNormal)));
175 Объявляет — float NormalWeight = 1.0f - saturate(AngleBetweenNormals);
177 Возвращает Pow2(NormalWeight)
```

<a id="sym-924648"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 250 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 250–250

```
250 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924649"></a>

## Print

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 252 · prototype

```
Print(DebugContext,ScreenCoord,FontValue)
```

Вхождение вызова · строки 252–252

```
252 В теле другой функции вызывается Print(DebugContext, ScreenCoord, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924650"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 253 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 253–253

```
253 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924651"></a>

## AccumulateLightSample

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 291 · prototype

```
AccumulateLightSample(PackedLightSamples,LocalLightIndex,NextLocalLightIndex,SampleWeight,WeightRatioSum,ValidSampleMask,DebugContext)
```

Вхождение вызова · строки 291–291

```
291 В теле другой функции вызывается AccumulateLightSample(PackedLightSamples, LocalLightIndex, NextLocalLightIndex, SampleWeight, WeightRatioSum, ValidSampleMask, DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924652"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 324 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 324–324

```
324 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924653"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 494 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 494–494

```
494 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924654"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 497 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 497–497

```
497 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924655"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 532 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 532–532

```
532 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924656"></a>

## Print

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 534 · prototype

```
Print(DebugContext,PrevDiffuseLighting,FontValue)
```

Вхождение вызова · строки 534–534

```
534 В теле другой функции вызывается Print(DebugContext, PrevDiffuseLighting, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924657"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 535 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 535–535

```
535 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924658"></a>

## Print

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 537 · prototype

```
Print(DebugContext,DiffuseLighting,FontValue)
```

Вхождение вызова · строки 537–537

```
537 В теле другой функции вызывается Print(DebugContext, DiffuseLighting, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924659"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 538 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 538–538

```
538 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924660"></a>

## Print

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 540 · prototype

```
Print(DebugContext,PrevSpecularLighting,FontValue)
```

Вхождение вызова · строки 540–540

```
540 В теле другой функции вызывается Print(DebugContext, PrevSpecularLighting, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924661"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 541 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 541–541

```
541 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924662"></a>

## Print

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 543 · prototype

```
Print(DebugContext,SpecularLighting,FontValue)
```

Вхождение вызова · строки 543–543

```
543 В теле другой функции вызывается Print(DebugContext, SpecularLighting, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924663"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 544 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 544–544

```
544 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924664"></a>

## Print

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 546 · prototype

```
Print(DebugContext,BlendFactor,FontValue)
```

Вхождение вызова · строки 546–546

```
546 В теле другой функции вызывается Print(DebugContext, BlendFactor, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924665"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 560 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 560–560

```
560 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924666"></a>

## Print

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 562 · prototype

```
Print(DebugContext,DiffuseLighting,FontValue)
```

Вхождение вызова · строки 562–562

```
562 В теле другой функции вызывается Print(DebugContext, DiffuseLighting, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924667"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 563 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 563–563

```
563 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924668"></a>

## Print

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 565 · prototype

```
Print(DebugContext,SpecularLighting,FontValue)
```

Вхождение вызова · строки 565–565

```
565 В теле другой функции вызывается Print(DebugContext, SpecularLighting, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924669"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 566 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 566–566

```
566 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924670"></a>

## Print

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 568 · prototype

```
Print(DebugContext,WeightRatioSum,FontValue)
```

Вхождение вызова · строки 568–568

```
568 В теле другой функции вызывается Print(DebugContext, WeightRatioSum, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924671"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 570 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 570–570

```
570 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924672"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 573 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 573–573

```
573 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924673"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 576 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 576–576

```
576 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924674"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 579 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 579–579

```
579 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924675"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 582 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 582–582

```
582 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924676"></a>

## AddTextBackground

Shaders/Private/MegaLights/MegaLightsShading.usf, строка 586 · prototype

```
AddTextBackground(DebugContext,FontBackground)
```

Вхождение вызова · строки 586–586

```
586 В теле другой функции вызывается AddTextBackground(DebugContext, FontBackground). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924677"></a>

## GetMegaLightsSplitLighting

Shaders/Private/MegaLights/MegaLightsShading.ush, строка 13 · function

```
FDeferredLightingSplit GetMegaLightsSplitLighting(float3 TranslatedWorldPosition,float3 CameraVector,FMegaLightsMaterial Material,float AmbientOcclusion,int ForwardLightIndex,FDeferredLightData LightData,float4 LightAttenuation,float Dither,uint2 ScreenCoord,inout float SurfaceShadow)
```

Границы Ctags с фрагментами · строки 13–121

```
26 Объявляет — const uint2 PixelCoord = ScreenCoord;
28 Объявляет — FDeferredLightingSplit Out = (FDeferredLightingSplit)0;
29 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1 && SUBSTRATE_LOAD_FROM_MATERIALCONTAINER
30   Объявляет — FSubstrateAddressing SubstrateAddressing = GetSubstratePixelDataByteOffset(PixelCoord, uint2(View.BufferSizeAndInvSize.xy), Substrate.MaxBytesPerPixel);
31   Объявляет — FSubstratePixelHeader SubstratePixelHeader = UnpackSubstrateHeaderIn(Substrate.MaterialTextureArray, SubstrateAddressing, Substrate.TopLayerTexture);
32   Объявляет — const bool bIsValid = SubstratePixelHeader.ClosureCount > 0;
33   Ветка препроцессора — #else
34     Объявляет — const bool bIsValid = Material.IsValid();
37 Вложенное определение — BRANCH
120 Возвращает Out
```

<a id="sym-924678"></a>

## GetTransmittanceDataFromTransmitttanceMask

Shaders/Private/MegaLights/MegaLightsShading.ush, строка 142 · function

```
FHairTransmittanceData GetTransmittanceDataFromTransmitttanceMask(FDeferredLightData LightData,FMegaLightsMaterial Material,FHairTransmittanceMask TransmittanceMask,float3 TranslatedWorldPosition,float3 CameraVector)
```

AST · строки 142–164

```
149 Объявляет — float3 L = LightData.Direction;
150 Если (LightData.bRadialLight)
152   Записывает в L значение normalize(LightData.TranslatedWorldPosition - TranslatedWorldPosition)
154 Объявляет — const float3 V = normalize(-CameraVector);
156 Возвращает GetHairTransmittance( V, L, Material.GBuffer, TransmittanceMask, View.HairScatteringLUTTexture, HairScatteringLUTSampler, View.HairComponents)
```

<a id="sym-924679"></a>

## IsFastClearTile

Shaders/Private/MegaLights/MegaLightsTileClassification.ush, строка 17 · function

```
bool IsFastClearTile(uint TileBitmask)
```

AST · строки 17–20

```
19 Возвращает (TileBitmask & MEGALIGHTS_TILE_BITMASK_FAST_CLEAR_MASK) == 0
```

<a id="sym-924680"></a>

## MarkPageDirectional

Shaders/Private/MegaLights/MegaLightsVSMMarking.usf, строка 50 · prototype

```
MarkPageDirectional(VirtualShadowMapHandle,TranslatedWorldPosition)
```

Вхождение вызова · строки 50–52

```
50 В теле другой функции вызывается MarkPageDirectional( VirtualShadowMapHandle, TranslatedWorldPosition). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924681"></a>

## MarkPageLocal

Shaders/Private/MegaLights/MegaLightsVSMMarking.usf, строка 56 · prototype

```
MarkPageLocal(LightData,VirtualShadowMapHandle,TranslatedWorldPosition,SceneDepth)
```

Вхождение вызова · строки 56–60

```
56 В теле другой функции вызывается MarkPageLocal( LightData, VirtualShadowMapHandle, TranslatedWorldPosition, SceneDepth). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924682"></a>

## IsLightVisible

Shaders/Private/MegaLights/MegaLightsVisibility.ush, строка 9 · function

```
bool IsLightVisible(uint VisibleLightHash[VISIBLE_LIGHT_HASH_SIZE],uint LightIndex)
```

AST · строки 9–25

```
11 Объявляет — const uint LightHash = XXHash32(LightIndex);
13 Объявляет — uint DWORDIndex0 = BitFieldExtractU32(LightHash, 2, 0);
14 Объявляет — uint DWORDIndex1 = BitFieldExtractU32(LightHash, 2, 2);
15 Объявляет — uint BitIndex0 = BitFieldExtractU32(LightHash, 5, 4);
16 Объявляет — uint BitIndex1 = BitFieldExtractU32(LightHash, 5, 9);
18 Объявляет — uint BitMask0 = 1u << BitIndex0;
19 Объявляет — uint BitMask1 = 1u << BitIndex1;
21 Объявляет — bool Test0 = (VisibleLightHash[DWORDIndex0] & BitMask0) != 0;
22 Объявляет — bool Test1 = (VisibleLightHash[DWORDIndex1] & BitMask1) != 0;
24 Возвращает and(Test0, Test1)
```

<a id="sym-924683"></a>

## MarkVisibleLight

Shaders/Private/MegaLights/MegaLightsVisibility.ush, строка 27 · function

```
void MarkVisibleLight(inout uint VisibleLightHash[VISIBLE_LIGHT_HASH_SIZE],uint LightHash)
```

AST · строки 27–39

```
29 Объявляет — uint DWORDIndex0 = BitFieldExtractU32(LightHash, 2, 0);
30 Объявляет — uint DWORDIndex1 = BitFieldExtractU32(LightHash, 2, 2);
31 Объявляет — uint BitIndex0 = BitFieldExtractU32(LightHash, 5, 4);
32 Объявляет — uint BitIndex1 = BitFieldExtractU32(LightHash, 5, 9);
34 Объявляет — uint BitMask0 = 1u << BitIndex0;
35 Объявляет — uint BitMask1 = 1u << BitIndex1;
37 Обновляет VisibleLightHash[DWORDIndex0] операцией |= с BitMask0
38 Обновляет VisibleLightHash[DWORDIndex1] операцией |= с BitMask1
```

<a id="sym-924684"></a>

## IsLightHidden

Shaders/Private/MegaLights/MegaLightsVisibility.ush, строка 41 · function

```
bool IsLightHidden(StructuredBuffer<uint> HiddenLightHashBuffer,uint LinearTileCoord,uint LightIndex)
```

AST · строки 41–57

```
43 Объявляет — const uint LightHash = XXHash32(LightIndex);
45 Объявляет — uint DWORDIndex0 = BitFieldExtractU32(LightHash, 1, 0);
46 Объявляет — uint DWORDIndex1 = BitFieldExtractU32(LightHash, 1, 1);
47 Объявляет — uint BitIndex0 = BitFieldExtractU32(LightHash, 5, 2);
48 Объявляет — uint BitIndex1 = BitFieldExtractU32(LightHash, 5, 7);
50 Объявляет — uint BitMask0 = 1u << BitIndex0;
51 Объявляет — uint BitMask1 = 1u << BitIndex1;
53 Объявляет — bool Test0 = (HiddenLightHashBuffer[LinearTileCoord * HIDDEN_LIGHT_HASH_SIZE + DWORDIndex0] & BitMask0) != 0;
54 Объявляет — bool Test1 = (HiddenLightHashBuffer[LinearTileCoord * HIDDEN_LIGHT_HASH_SIZE + DWORDIndex1] & BitMask1) != 0;
56 Возвращает and(Test0, Test1)
```

<a id="sym-924685"></a>

## MarkHiddenLight

Shaders/Private/MegaLights/MegaLightsVisibility.ush, строка 59 · function

```
void MarkHiddenLight(inout uint HiddenLightHash[HIDDEN_LIGHT_HASH_SIZE],uint LightHash)
```

AST · строки 59–71

```
61 Объявляет — uint DWORDIndex0 = BitFieldExtractU32(LightHash, 1, 0);
62 Объявляет — uint DWORDIndex1 = BitFieldExtractU32(LightHash, 1, 1);
63 Объявляет — uint BitIndex0 = BitFieldExtractU32(LightHash, 5, 2);
64 Объявляет — uint BitIndex1 = BitFieldExtractU32(LightHash, 5, 7);
66 Объявляет — uint BitMask0 = 1u << BitIndex0;
67 Объявляет — uint BitMask1 = 1u << BitIndex1;
69 Обновляет HiddenLightHash[DWORDIndex0] операцией |= с BitMask0
70 Обновляет HiddenLightHash[DWORDIndex1] операцией |= с BitMask1
```

<a id="sym-924686"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/MegaLights/MegaLightsVisibleLightHash.usf, строка 55 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-924687"></a>

## MarkVisibleLight

Shaders/Private/MegaLights/MegaLightsVisibleLightHash.usf, строка 92 · prototype

```
MarkVisibleLight(VisibleLightHash,LightHash)
```

Вхождение вызова · строки 92–92

```
92 В теле другой функции вызывается MarkVisibleLight(VisibleLightHash, LightHash). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924688"></a>

## MarkHiddenLight

Shaders/Private/MegaLights/MegaLightsVisibleLightHash.usf, строка 96 · prototype

```
MarkHiddenLight(HiddenLightHash,LightHash)
```

Вхождение вызова · строки 96–96

```
96 В теле другой функции вызывается MarkHiddenLight(HiddenLightHash, LightHash). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924689"></a>

## InterlockedOr

Shaders/Private/MegaLights/MegaLightsVisibleLightHash.usf, строка 116 · prototype

```
InterlockedOr(SharedVisibleLightHash[LaneIndex],VisibleLightHash[LaneIndex])
```

Вхождение вызова · строки 116–116

```
116 В теле другой функции вызывается InterlockedOr(SharedVisibleLightHash[LaneIndex], VisibleLightHash[LaneIndex]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924690"></a>

## InterlockedOr

Shaders/Private/MegaLights/MegaLightsVisibleLightHash.usf, строка 121 · prototype

```
InterlockedOr(SharedHiddenLightHash[LaneIndex],HiddenLightHash[LaneIndex])
```

Вхождение вызова · строки 121–121

```
121 В теле другой функции вызывается InterlockedOr(SharedHiddenLightHash[LaneIndex], HiddenLightHash[LaneIndex]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924691"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/MegaLights/MegaLightsVisibleLightHash.usf, строка 124 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-924692"></a>

## MarkVisibleLight

Shaders/Private/MegaLights/MegaLightsVisibleLightHash.usf, строка 204 · prototype

```
MarkVisibleLight(VisibleLightHash,LightHash)
```

Вхождение вызова · строки 204–204

```
204 В теле другой функции вызывается MarkVisibleLight(VisibleLightHash, LightHash). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924693"></a>

## MarkHiddenLight

Shaders/Private/MegaLights/MegaLightsVisibleLightHash.usf, строка 208 · prototype

```
MarkHiddenLight(HiddenLightHash,LightHash)
```

Вхождение вызова · строки 208–208

```
208 В теле другой функции вызывается MarkHiddenLight(HiddenLightHash, LightHash). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924694"></a>

## LUMEN_HARDWARE_RAY_TRACING_ENTRY

Shaders/Private/MegaLights/MegaLightsVisualizeHardwareRayTracing.usf, строка 54 · function

```
LUMEN_HARDWARE_RAY_TRACING_ENTRY(MegaLightsVisualizeHardwareRayTracing)
```

AST · строки 54–258

```
56 Объявляет — uint GroupIndex = DispatchThreadIndex.x;
57 Объявляет — uint ThreadIndex = DispatchThreadIndex.y;
59 Объявляет — uint2 TraceTileCoord;
60 Записывает в TraceTileCoord.x значение GroupIndex % DivideAndRoundUp(OutputViewSize.x, 8)
61 Записывает в TraceTileCoord.y значение GroupIndex / DivideAndRoundUp(OutputViewSize.x, 8)
63 Объявляет — uint2 TraceCoord = TraceTileCoord * 8 + uint2(ThreadIndex % 8, ThreadIndex / 8);
64 Объявляет — uint2 OutputScreenCoord = TraceCoord + OutputViewOffset;
66 Если (IsInsideVisualizeRect(TraceCoord, OutputViewSize, OutputViewOffset))
69   Объявляет — float2 ViewportUV = (TraceCoord + 0.5f) / OutputViewSize + float2(0.5, -0.5) * View.TemporalAAJitter.xy;
70   Объявляет — float2 ScreenPosition = float2(2.0f, -2.0f) * ViewportUV + float2(-1.0f, 1.0f);
71   Объявляет — float3 ScreenVector = ScreenVectorFromScreenRect(float4(ScreenPosition, 1, 0));
72   Объявляет — float3 CameraVector = normalize(ScreenVector);
73   Объявляет — float MaxTraceDistance = 1e16;
75   Объявляет — const float ClippedNearFieldMaxTraceDistance = ClipAndDitherNearFieldMaxTraceDistance( PrimaryView.TranslatedWorldCameraOrigin, CameraVector, TraceCoord, NearFieldSceneRadius, NearFieldMaxTraceDistance, NearFieldMaxTraceDistanceDitherScale);
83   Объявляет — FRayDesc Ray = (FRayDesc)0;
84   Записывает в Ray.Origin значение PrimaryView.TranslatedWorldCameraOrigin
85   Записывает в Ray.Direction значение CameraVector
86   Записывает в Ray.TMin значение 0.0
87   Записывает в Ray.TMax значение max(Ray.TMin, min(MaxTraceDistance, ClippedNearFieldMaxTraceDistance))
89   Объявляет — FRayCone RayCone = (FRayCone)0;
90   Объявляет — FRayTracedLightingContext LightingContext = CreateRayTracedLightingContext( RayCone, 0, 0, // dummy coordinate /*CullingMode*/ ForceTwoSided != 0 ? RAY_FLAG_NONE : RAY_FLAG_CULL_BACK_FACING_TRIANGLES, MaxTraversalIterations, MeshSectionVisibilityTest != 0);
98   Ветка препроцессора — #if LUMEN_HARDWARE_INLINE_RAYTRACING
99     Записывает в LightingContext.HitGroupData значение HitGroupData
100     Записывает в LightingContext.RayTracingSceneMetadata значение RayTracingSceneMetadata
101     Записывает в LightingContext.RWInstanceHitCountBuffer значение RWInstanceHitCountBuffer
104   Записывает в LightingContext.InstanceMask значение RAY_TRACING_MASK_OPAQUE_SHADOW
105   Записывает в LightingContext.bIsShadowRay значение true
106   Записывает в LightingContext.bForceClosestHitShader значение true
108   Объявляет — FLumenMinimalRayResult TraceResult = (FLumenMinimalRayResult)0;
110   Ветка препроцессора — #if MEGA_LIGHTS_EVALUATE_MATERIALS
112     Записывает в LightingContext.bForceClosestHitShader значение true
114     Объявляет — FPackedMaterialClosestHitPayload Payload = (FPackedMaterialClosestHitPayload)0;
115     Вызывает Payload.SetLumenPayload()
116     Вызывает Payload.SetIgnoreTranslucentMaterials()
117     Вызывает Payload.SetRandom(0.5)
119     Объявляет — uint RayFlags = LightingContext.CullingMode;
120     Вызывает TraceLumenShadingRay(TLAS, RayFlags, LightingContext.InstanceMask, RAY_TRACING_SHADER_SLOT_MATERIAL, RAY_TRACING_NUM_SHADER_SLOTS, 0, Ray.GetNativeDesc(), Payload)
122     Записывает в TraceResult.bHit значение Payload.IsHit()
123     Если (TraceResult.bHit)
125       Записывает в TraceResult.HitT значение Payload.HitT
126       Записывает в TraceResult.HitNormal значение Payload.GetGeometryNormal()
127       Записывает в TraceResult.SceneInstanceIndex значение Payload.GetSceneInstanceIndex()
130     Если (UseFarField != 0 && !TraceResult.bHit && Ray.TMax < MaxTraceDistance)
132       Объявляет — FRayDesc FarFieldRay = Ray;
133       Записывает в FarFieldRay.TMin значение max(Ray.TMax, FarFieldBias)
134       Записывает в FarFieldRay.TMax значение max(FarFieldRay.TMin, min(MaxTraceDistance, FarFieldMaxTraceDistance))
135       Записывает в LightingContext.bIsFarFieldRay значение true
137       Объявляет — FPackedMaterialClosestHitPayload FarFieldPayload = (FPackedMaterialClosestHitPayload)0;
138       Вызывает FarFieldPayload.SetLumenPayload()
139       Вызывает FarFieldPayload.SetIgnoreTranslucentMaterials()
140       Вызывает FarFieldPayload.SetRandom(0.5)
142       Вызывает TraceLumenShadingRay(FarFieldTLAS, RayFlags, LightingContext.InstanceMask, RAY_TRACING_SHADER_SLOT_MATERIAL, RAY_TRACING_NUM_SHADER_SLOTS, 0, FarFieldRay.GetNativeDesc(), FarFieldPayload)
144       Записывает в TraceResult.bHit значение FarFieldPayload.IsHit()
145       Если (TraceResult.bHit)
147         Записывает в TraceResult.HitT значение FarFieldPayload.HitT
148         Записывает в TraceResult.HitNormal значение FarFieldPayload.GetGeometryNormal()
149         Записывает в TraceResult.SceneInstanceIndex значение FarFieldPayload.GetSceneInstanceIndex()
153     Ветка препроцессора — #else
155       Записывает в TraceResult значение TraceLumenMinimalRay(TLAS, Ray, LightingContext)
157       Если (UseFarField != 0 && !TraceResult.bHit && Ray.TMax < MaxTraceDistance)
159         Объявляет — FRayDesc FarFieldRay = Ray;
160         Записывает в FarFieldRay.TMin значение max(Ray.TMax, FarFieldBias)
161         Записывает в FarFieldRay.TMax значение max(FarFieldRay.TMin, min(MaxTraceDistance, FarFieldMaxTraceDistance))
162         Записывает в LightingContext.bIsFarFieldRay значение true
164         Записывает в TraceResult значение TraceLumenMinimalRay(FarFieldTLAS, FarFieldRay, LightingContext)
169   Ветка препроцессора — #if HAIR_VOXEL_TRACES
173     Объявляет — FRandomSequence RandSequence = RandomSequenceCreate(uint3(TraceCoord, MegaLightsStateFrameIndex), 0, 1);
174     Объявляет — const float HitT = TraverseHair(TraceCoord, RandSequence, Ray.Origin, Ray.Direction, Ray.TMax, VirtualVoxel.Raytracing_ShadowOcclusionThreshold);
175     Если (HitT > 0 && HitT < (TraceResult.bHit ? TraceResult.HitT : Ray.TMax))
177       Записывает в TraceResult.HitT значение HitT
178       Записывает в TraceResult.SceneInstanceIndex значение 0xABCD
179       Записывает в TraceResult.HitNormal значение -CameraVector
180       Записывает в TraceResult.bHit значение true
185   Объявляет — float3 OutputColor = VisualizeTonemap(EvaluateSkyRadiance(Ray.Direction));
187   Если (VisualizeMode == MEGA_LIGHTS_VISUALIZE_SHADOW_CASTERS)
189     Если (TraceResult.bHit)
191       Объявляет — float3 LightDirection = float3(0.707, 0.0, 0.707);
192       Объявляет — float Lighting = 0.5 * dot(LightDirection, TraceResult.HitNormal) + 0.5;
193       Объявляет — const float3 InstanceColor = IntToColor(TraceResult.SceneInstanceIndex + 1);
194       Записывает в OutputColor значение sqrt(InstanceColor * Lighting)
197   Иначе
197     Если (VisualizeMode == MEGA_LIGHTS_VISUALIZE_SHADOW_CASTER_QUALITY)
199       Объявляет — float2 GBufferCoord = clamp(ViewportUV * View.ViewRectMinAndSize.zw, 0, View.ViewRectMinAndSize.zw) + View.ViewRectMinAndSize.xy;
200       Объявляет — float2 GBufferUV = GBufferCoord * View.BufferSizeAndInvSize.zw;
201       Объявляет — FMegaLightsMaterial Material = LoadMaterial(GBufferUV, GBufferCoord);
203       Объявляет — const float DeviceZ = OpaqueOnlyDepthTexture[GBufferCoord].x;
204       Объявляет — const bool bIsSky = DeviceZ <= 1e-8;
205       Записывает в Material.Depth значение ConvertFromDeviceZ(DeviceZ)
207       Если (!bIsSky)
209         Объявляет — float3 LightDirection = float3(0.707, 0.0, 0.707);
210         Объявляет — float Lighting = 0.5 * dot(LightDirection, Material.WorldNormalForPositionBias) + 0.5;
212         Записывает в OutputColor значение sqrt(Luminance(Material.DiffuseColor + 0.3 * Material.SpecularColor) * Lighting * 1.5)
215       Объявляет — const float3 TranslatedWorldPosition = GetTranslatedWorldPositionFromScreenUV(GBufferUV, Material.Depth);
217       Объявляет — float DepthDelta = 0.0;
218       Если (TraceResult.bHit || !bIsSky)
220         Объявляет — const float GBufferRayT = length(TranslatedWorldPosition);
221         Записывает в DepthDelta значение (TraceResult.bHit ? TraceResult.HitT : MaxTraceDistance) - GBufferRayT
225       Объявляет — const float3 V = normalize(-TranslatedWorldPosition);
226       Объявляет — const float NoV = dot(Material.WorldNormalForPositionBias, V);
227       Объявляет — float QualityMissingProxyDistanceThreshold = ShadowCasterQualityMissingProxyDistanceThreshold / max(0.1, NoV);
228       Объявляет — float QualityPoorQualityDistanceThreshold = ShadowCasterQualityPoorQualityDistanceThreshold / max(0.1, NoV);
230       Если (DepthDelta > QualityMissingProxyDistanceThreshold)
234         Объявляет — float ErrorRampDistance = 50.0;
235         Объявляет — float ErrorFactor = saturate((DepthDelta - QualityMissingProxyDistanceThreshold) / ErrorRampDistance);
237         Объявляет — const float3 Orange = float3(1, 0.64, 0);
238         Объявляет — const float3 Red = float3(1, 0, 0);
240         Объявляет — float3 LightDirection = float3(0.707, 0.0, 0.707);
241         Объявляет — float Lighting = 0.4 * dot(LightDirection, Material.WorldNormal) + 0.6;
243         Записывает в OutputColor значение lerp(Orange, Red, ErrorFactor) * Lighting
245       Иначе
245         Если (DepthDelta < 0.0 && abs(DepthDelta) > QualityPoorQualityDistanceThreshold)
249           Объявляет — float3 LightDirection = float3(0.707, 0.0, 0.707);
250           Объявляет — float Lighting = 0.4 * dot(LightDirection, TraceResult.HitNormal) + 0.6;
252           Записывает в OutputColor значение float3(0, 0, 1) * Lighting
256   Записывает в RWSceneColor[OutputScreenCoord] значение OutputColor
```

<a id="sym-924695"></a>

## GetSampleVoxelCoordJitter

Shaders/Private/MegaLights/MegaLightsVolume.ush, строка 15 · function

```
uint3 GetSampleVoxelCoordJitter(uint3 DownsampledVolumeCoord)
```

AST · строки 15–33

```
17 Объявляет — uint3 Jitter = 0;
19 Если (VolumeDownsampleFactorMultShift > 0)
21   Объявляет — uint3 CellIndex = DownsampledVolumeCoord % 2;
22   Объявляет — uint LinearIndex = CellIndex.x + CellIndex.y * 2 + CellIndex.z * 4;
23   Записывает в LinearIndex значение (LinearIndex + MegaLightsStateFrameIndex) % 8
27   Записывает в Jitter.x значение LinearIndex & 0x04 ? 0 : 1
28   Записывает в Jitter.y значение LinearIndex & 0x02 ? 1 : 0
29   Записывает в Jitter.z значение LinearIndex & 0x01 ? 0 : 1
32 Возвращает Jitter
```

<a id="sym-924696"></a>

## DownsampledVolumeCoordToVolumeCoord

Shaders/Private/MegaLights/MegaLightsVolume.ush, строка 35 · function

```
uint3 DownsampledVolumeCoordToVolumeCoord(uint3 DownsampledVolumeCoord)
```

AST · строки 35–38

```
37 Возвращает (DownsampledVolumeCoord << VolumeDownsampleFactorMultShift) + GetSampleVoxelCoordJitter(DownsampledVolumeCoord)
```

<a id="sym-924697"></a>

## VolumeCoordToDownsampledVolumeCoord

Shaders/Private/MegaLights/MegaLightsVolume.ush, строка 40 · function

```
uint3 VolumeCoordToDownsampledVolumeCoord(uint3 VolumeCoord)
```

AST · строки 40–43

```
42 Возвращает VolumeCoord >> VolumeDownsampleFactorMultShift
```

<a id="sym-924698"></a>

## VolumeCoordToNoiseCoord

Shaders/Private/MegaLights/MegaLightsVolume.ush, строка 45 · function

```
uint2 VolumeCoordToNoiseCoord(uint3 VolumeCoord)
```

AST · строки 45–50

```
49 Возвращает VolumeCoord.xy + R2Sequence(VolumeCoord.z) * 128
```

<a id="sym-924699"></a>

## ComputeMegaLightsDepthFromZSlice

Shaders/Private/MegaLights/MegaLightsVolume.ush, строка 56 · function

```
float ComputeMegaLightsDepthFromZSlice(float ZSlice)
```

Возвращает результат ComputeDepthFromZSlice с аргументами MegaLightsVolumeZParams, ZSlice. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает ComputeDepthFromZSlice(MegaLightsVolumeZParams, ZSlice)
```

<a id="sym-924700"></a>

## ComputeMegaLightsZSliceFromDepth

Shaders/Private/MegaLights/MegaLightsVolume.ush, строка 61 · function

```
float ComputeMegaLightsZSliceFromDepth(float SliceDepth)
```

Возвращает результат ComputeZSliceFromDepth с аргументами MegaLightsVolumeZParams, SliceDepth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает ComputeZSliceFromDepth(MegaLightsVolumeZParams, SliceDepth)
```

<a id="sym-924701"></a>

## ComputeMegaLightsNormalizedZSliceFromDepth

Shaders/Private/MegaLights/MegaLightsVolume.ush, строка 66 · function

```
float ComputeMegaLightsNormalizedZSliceFromDepth(float SceneDepth)
```

Возвращает результат ComputeNormalizedZSliceFromDepth с аргументами MegaLightsVolumeZParams, VolumeInvBufferSize.z, SceneDepth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает ComputeNormalizedZSliceFromDepth(MegaLightsVolumeZParams, VolumeInvBufferSize.z, SceneDepth)
```

<a id="sym-924702"></a>

## ComputeCellTranslatedWorldPosition

Shaders/Private/MegaLights/MegaLightsVolume.ush, строка 85 · function

```
float3 ComputeCellTranslatedWorldPosition(uint3 GridCoordinate,float3 CellOffset,out float SceneDepth)
```

AST · строки 85–89

```
87 Записывает в SceneDepth значение 0.0f
88 Возвращает View.TranslucencyLightingVolumeMin[TranslucencyVolumeCascadeIndex].xyz + (GridCoordinate + 0.5f) * View.TranslucencyLightingVolumeInvSize[TranslucencyVolumeCascadeIndex].w
```

<a id="sym-924703"></a>

## ComputeTranslatedWorldPointCellCoord

Shaders/Private/MegaLights/MegaLightsVolume.ush, строка 91 · function

```
float3 ComputeTranslatedWorldPointCellCoord(float3 TranslatedWorldPosition)
```

AST · строки 91–96

```
93 Объявляет — float3 VolumeMin = View.TranslucencyLightingVolumeMin[TranslucencyVolumeCascadeIndex].xyz;
94 Объявляет — float VoxelSize = View.TranslucencyLightingVolumeInvSize[TranslucencyVolumeCascadeIndex].w;
95 Возвращает (TranslatedWorldPosition - VolumeMin) / VoxelSize
```

<a id="sym-924704"></a>

## ComputeCellTranslatedWorldPosition

Shaders/Private/MegaLights/MegaLightsVolume.ush, строка 104 · function

```
float3 ComputeCellTranslatedWorldPosition(uint3 GridCoordinate,float3 CellOffset,out float SceneDepth)
```

AST · строки 104–114

```
106 Объявляет — float2 VolumeUV = (GridCoordinate.xy + CellOffset.xy) / float2(VolumeViewSize.xy);
107 Объявляет — float2 VolumeNDC = (VolumeUV * 2 - 1) * float2(1, -1);
109 Записывает в SceneDepth значение ComputeMegaLightsDepthFromZSlice(max(GridCoordinate.z + CellOffset.z, 0))
111 Объявляет — float TileDeviceZ = ConvertToDeviceZ(SceneDepth);
112 Объявляет — float4 CenterPosition = mul(float4(VolumeNDC, TileDeviceZ, 1), UnjitteredClipToTranslatedWorld);
113 Возвращает CenterPosition.xyz / CenterPosition.w
```

<a id="sym-924705"></a>

## ComputeTranslatedWorldPointCellCoord

Shaders/Private/MegaLights/MegaLightsVolume.ush, строка 116 · function

```
float3 ComputeTranslatedWorldPointCellCoord(float3 TranslatedWorldPosition)
```

AST · строки 116–124

```
118 Объявляет — float4 ClipPos = mul(float4(TranslatedWorldPosition, 1), UnjitteredTranslatedWorldToClip);
119 Обновляет ClipPos.xyz операцией /= с ClipPos.w
120 Объявляет — float SceneDepth = ConvertFromDeviceZ(ClipPos.z);
121 Объявляет — float ZSlice = ComputeMegaLightsZSliceFromDepth(SceneDepth);
122 Объявляет — float2 VolumeUV = ClipPos.xy * float2(0.5, -0.5) + 0.5;
123 Возвращает float3(VolumeUV * VolumeViewSize.xy, ZSlice)
```

<a id="sym-924706"></a>

## GetMegaLightsVolumeLighting

Shaders/Private/MegaLights/MegaLightsVolume.ush, строка 132 · function

```
float3 GetMegaLightsVolumeLighting(float3 TranslatedWorldPosition,float3 CameraVector,float DistanceBiasSqr,float LightVolumetricSoftFadeDistance,int ForwardLightIndex,FDeferredLightData LightData,float VolumetricScatteringIntensity,bool bUnifiedVolumeSampling,out float3 OutL)
```

AST с фрагментами · строки 132–239

```
143 Объявляет — float3 Lighting = 0.0f;
145 Записывает в OutL значение 0.0f
147 Ветка препроцессора — #if !TRANSLUCENCY_LIGHTING_VOLUME
148   Если (VolumetricScatteringIntensity > 0.0f || bUnifiedVolumeSampling)
151     Объявляет — const bool bSoftFadeEnabled = LightSoftFading > 0;
153     Объявляет — float3 L = LightData.Direction;
154     Объявляет — float3 ToLight = L;
155     Объявляет — float LightMask = 1.0f;
157     Ветка препроцессора — #if TRANSLUCENCY_LIGHTING_VOLUME
158       Если (LightData.bRadialLight)
160         Объявляет — float3 LightVector = LightData.TranslatedWorldPosition - TranslatedWorldPosition;
161         Объявляет — float3 NormalizedLightVector = normalize(LightVector);
162         Записывает в TranslatedWorldPosition значение GetTranslatedWorldPositionForLighting(TranslatedWorldPosition, NormalizedLightVector, TranslucencyVolumeCascadeIndex)
166     Если (LightData.bRadialLight)
168       Записывает в LightMask значение GetLocalLightAttenuation(TranslatedWorldPosition, LightData, ToLight, L)
171     Записывает в OutL значение L
173     Объявляет — float Attenuation;
174     Если (LightData.bRectLight)
176       Объявляет — FRect Rect = GetRect(ToLight, LightData);
178       Объявляет — float SoftFade = 1.0f;
179       Ветка препроцессора — #if USE_LIGHT_SOFT_FADING
180         Если (bSoftFadeEnabled)
182           Обновляет SoftFade операцией *= с GetRectLightVolumetricSoftFading(LightData, Rect, LightVolumetricSoftFadeDistance, ToLight)
185       Записывает в Attenuation значение SoftFade * IntegrateLight(Rect)
187     Иначе
189       Объявляет — FCapsuleLight Capsule = GetCapsule(ToLight, LightData);
190       Записывает в Capsule.DistBiasSqr значение DistanceBiasSqr
192       Объявляет — float SoftFade = 1.0f;
193       Ветка препроцессора — #if USE_LIGHT_SOFT_FADING
194         Если (LightData.bSpotLight && bSoftFadeEnabled)
196           Обновляет SoftFade операцией *= с GetSpotLightVolumetricSoftFading(LightData, LightVolumetricSoftFadeDistance, ToLight)
199       Записывает в Attenuation значение SoftFade * IntegrateLight(Capsule, LightData.bInverseSquared)
202     Объявляет — FLightFunctionColor LightFunctionColor = 1.0f;
203     Если (UseLightFunctionAtlas)
205       Записывает в LightFunctionColor значение GetLocalLightFunctionCommon(TranslatedWorldPosition, LightData.LightFunctionAtlasLightIndex)
208     Объявляет — float CloudShadowFactor = GetVolumetricCloudShadowFactor(TranslatedWorldPosition, ForwardLightIndex, LightData);
210     Объявляет — const float CombinedAttenuation = Attenuation * LightMask * CloudShadowFactor;
212     Объявляет — const float TranslucentyLightingScale = 1.0f / PI;
213     Объявляет — const float FogLightingScale = HenyeyGreensteinPhase(VolumePhaseG, dot(L, -CameraVector)) * VolumetricScatteringIntensity;
215     Объявляет — float LightingScale;
217     Если (bUnifiedVolumeSampling)
219       Записывает в LightingScale значение max(FogLightingScale, TranslucentyLightingScale)
221     Иначе
223       Ветка препроцессора — #if TRANSLUCENCY_LIGHTING_VOLUME
224         Записывает в LightingScale значение TranslucentyLightingScale
225         Ветка препроцессора — #else
226           Записывает в LightingScale значение FogLightingScale
230     Если (UseIESProfiles)
232       Обновляет LightingScale операцией *= с ComputeLightProfileMultiplier(TranslatedWorldPosition, LightData.TranslatedWorldPosition, -LightData.Direction, LightData.Tangent, LightData.IESAtlasIndex)
235     Обновляет Lighting операцией += с LightData.Color * LightFunctionColor * CombinedAttenuation * LightingScale
238   Возвращает Lighting
```

<a id="sym-924707"></a>

## ComputeFroxelCullRect

Shaders/Private/MegaLights/MegaLightsVolume.ush, строка 245 · function

```
FScreenRect ComputeFroxelCullRect(uint3 GridCoordinate,float MinTileZ,float MaxTileZ,float FootprintMargin)
```

AST · строки 245–269

```
248 Объявляет — const float2 InvCulledGridSizeF = MegaLightsVolumePixelSize * View.ViewSizeAndInvSize.zw;
249 Объявляет — const float2 TileSize = float2(2.0f, -2.0f) * InvCulledGridSizeF.xy;
250 Объявляет — const float2 UnitPlaneMin = float2(-1.0f, 1.0f);
252 Объявляет — float2 UnitPlaneTileMin = (GridCoordinate.xy - FootprintMargin) * TileSize + UnitPlaneMin;
253 Объявляет — float2 UnitPlaneTileMax = (GridCoordinate.xy + 1 + FootprintMargin) * TileSize + UnitPlaneMin;
255 Объявляет — float MinTileDeviceZ = ConvertToDeviceZ(MinTileZ);
256 Объявляет — float MaxTileDeviceZ = ConvertToDeviceZ(MaxTileZ);
258 Объявляет — float3 CullRectMin;
259 Записывает в CullRectMin.x значение min(UnitPlaneTileMin.x, UnitPlaneTileMax.x)
260 Записывает в CullRectMin.y значение min(UnitPlaneTileMin.y, UnitPlaneTileMax.y)
261 Записывает в CullRectMin.z значение min(MinTileDeviceZ, MaxTileDeviceZ)
263 Объявляет — float3 CullRectMax;
264 Записывает в CullRectMax.x значение max(UnitPlaneTileMin.x, UnitPlaneTileMax.x)
265 Записывает в CullRectMax.y значение max(UnitPlaneTileMin.y, UnitPlaneTileMax.y)
266 Записывает в CullRectMax.z значение max(MinTileDeviceZ, MaxTileDeviceZ)
268 Возвращает GetScreenRect(int4(0, 0, HZBViewSize), CullRectMin, CullRectMax, 4)
```

<a id="sym-924708"></a>

## IsFroxelVisible

Shaders/Private/MegaLights/MegaLightsVolume.ush, строка 271 · function

```
bool IsFroxelVisible(uint3 GridCoordinate,float FootprintMargin)
```

AST · строки 271–284

```
273 Если (UseHZBOcclusionTest != 0)
275   Объявляет — float MinTileZ = ComputeMegaLightsDepthFromZSlice(max(0, GridCoordinate.z + 0 - FootprintMargin));
276   Объявляет — float MaxTileZ = ComputeMegaLightsDepthFromZSlice(min(VolumeViewSize.z, GridCoordinate.z + 1 + FootprintMargin));
278   Объявляет — FScreenRect Rect = ComputeFroxelCullRect(GridCoordinate, MinTileZ, MaxTileZ, FootprintMargin);
280   Возвращает IsVisibleHZB(Rect, true /*bSample4x4*/)
283 Возвращает true
```

<a id="sym-924709"></a>

## GetVolumeDistanceBiasSqrAndSoftFadeDistance

Shaders/Private/MegaLights/MegaLightsVolume.ush, строка 288 · function

```
void GetVolumeDistanceBiasSqrAndSoftFadeDistance(float3 TranslatedWorldPosition,uint3 CellCoord,float3 OffsetInCell,float DistanceBiasScale,float SoftFadeDistanceScale,out float OutDistanceBiasSqr,out float OutLightVolumetricSoftFadeDistance)
```

AST · строки 288–310

```
297 Ветка препроцессора — #if TRANSLUCENCY_LIGHTING_VOLUME
298   Записывает в OutDistanceBiasSqr значение 0.0f
299   Записывает в OutLightVolumetricSoftFadeDistance значение 0.0f
300   Ветка препроцессора — #else
301     Объявляет — float SceneDepth2 = 0.0f;
302     Объявляет — float SceneDepth3 = 0.0f;
303     Объявляет — float CellRadius = length(TranslatedWorldPosition - ComputeCellTranslatedWorldPosition(CellCoord + uint3(1, 1, 1), OffsetInCell, SceneDepth2));
304     Объявляет — float Cell2DRadius = length(TranslatedWorldPosition - ComputeCellTranslatedWorldPosition(CellCoord + uint3(1, 1, 0), OffsetInCell, SceneDepth3));
305     Записывает в OutLightVolumetricSoftFadeDistance значение SoftFadeDistanceScale * Cell2DRadius
307     Записывает в OutDistanceBiasSqr значение max(CellRadius * DistanceBiasScale, 1)
308     Обновляет OutDistanceBiasSqr операцией *= с OutDistanceBiasSqr
```

<a id="sym-924710"></a>

## InitVolumeDebugContext

Shaders/Private/MegaLights/MegaLightsVolume.ush, строка 314 · function

```
FDebugContext InitVolumeDebugContext(uint3 VolumeCoord,bool bDownsampled,float2 StartPos)
```

AST · строки 314–345

```
316 Объявляет — FDebugContext DebugContext;
318 Ветка препроцессора — #if DEBUG_MODE
320   Объявляет — const uint2 DebugScreenCoord = GetDebugScreenCoord();
321   Объявляет — const float2 DebugScreenUV = (DebugScreenCoord + 0.5f) * View.BufferSizeAndInvSize.zw;
322   Объявляет — const float SceneDepth = CalcSceneDepth(DebugScreenUV);
324   Ветка препроцессора — #if TRANSLUCENCY_LIGHTING_VOLUME
325     Объявляет — float3 TranslatedWorldPosition = GetTranslatedWorldPositionFromScreenUV(DebugScreenUV, SceneDepth);
326     Объявляет — int3 DebugVoxelCoord = (TranslatedWorldPosition - View.TranslucencyLightingVolumeMin[TranslucencyVolumeCascadeIndex].xyz) / View.TranslucencyLightingVolumeInvSize[TranslucencyVolumeCascadeIndex].w;
327     Записывает в DebugVoxelCoord значение DebugVoxelCoord >> (bDownsampled ? VolumeDownsampleFactorMultShift : 0)
328     Обновляет DebugVoxelCoord.z операцией += с 1
329     Если (TranslucencyVolumeCascadeIndex != 0)
331       Записывает в DebugVoxelCoord значение -1
333     Ветка препроцессора — #else // !TRANSLUCENCY_LIGHTING_VOLUME
334       Объявляет — int SliceIndex = VolumeDebugSliceIndex >= 0 ? VolumeDebugSliceIndex : ComputeMegaLightsZSliceFromDepth(SceneDepth);
335       Объявляет — int3 DebugVoxelCoord = int3(GetDebugScreenCoord() / MegaLightsVolumePixelSize, SliceIndex);
336       Записывает в DebugVoxelCoord значение DebugVoxelCoord >> (bDownsampled ? VolumeDownsampleFactorMultShift : 0)
337       Обновляет DebugVoxelCoord.z операцией -= с 1
340   Записывает в DebugContext значение InitShaderPrintContext(all(VolumeCoord == DebugVoxelCoord), StartPos)
344 Возвращает DebugContext
```

<a id="sym-924711"></a>

## RAY_TRACING_ENTRY_RAYGEN_OR_INLINE

Shaders/Private/MegaLights/MegaLightsVolumeHardwareRayTracing.usf, строка 39 · function

```
RAY_TRACING_ENTRY_RAYGEN_OR_INLINE(VolumeHardwareRayTraceLightSamples)
```

AST · строки 39–147

```
41 Объявляет — uint ThreadIndex = DispatchThreadIndex.x;
42 Объявляет — uint GroupIndex = DispatchThreadIndex.y;
43 Объявляет — uint TraceTexelIndex = GroupIndex * 64 + ThreadIndex;
45 Если (TraceTexelIndex < CompactedTraceTexelAllocator[0])
47   Объявляет — const uint3 SampleCoord = UnpackTraceVoxel(CompactedTraceTexelData[TraceTexelIndex]);
48   Объявляет — const uint3 DownsampledVolumeCoord = SampleCoordToDownsampledVolumeCoord(SampleCoord);
49   Объявляет — const uint3 VolumeCoord = DownsampledVolumeCoordToVolumeCoord(DownsampledVolumeCoord);
51   Объявляет — FDebugContext DebugContext = InitVolumeDebugContext(DownsampledVolumeCoord, /*bDownsampled*/ true, float2(0.5, 0.5));
53   Объявляет — float SceneDepth;
54   Объявляет — float3 TranslatedWorldPosition = ComputeCellTranslatedWorldPosition(VolumeCoord, VolumeFrameJitterOffset, SceneDepth);
56   Объявляет — FLightSample LightSample = UnpackLightSample(RWVolumeLightSamples[SampleCoord]);
57   Объявляет — const float2 LightSampleUV = BlueNoiseVec2(VolumeCoordToNoiseCoord(SampleCoord), MegaLightsStateFrameIndex);
58   Объявляет — FLightSampleTrace LightSampleTrace = GetLightSampleTrace(TranslatedWorldPosition, LightSample.LocalLightIndex, LightSampleUV);
60   Объявляет — const FForwardLightData ForwardLightData = GetForwardLightData(LightSample.LocalLightIndex, 0);
62   Объявляет — const float ClippedNearFieldMaxTraceDistance = ClipAndDitherNearFieldMaxTraceDistance( TranslatedWorldPosition, LightSampleTrace.Direction, SampleCoord.xy, NearFieldSceneRadius, NearFieldMaxTraceDistance, NearFieldMaxTraceDistanceDitherScale);
70   Объявляет — const float MaxTraceDistance = LightSampleTrace.Distance - UnpackLightRayEndBias(ForwardLightData);
72   Объявляет — FRayDesc Ray = (FRayDesc)0;
73   Записывает в Ray.Origin значение TranslatedWorldPosition
74   Записывает в Ray.Direction значение LightSampleTrace.Direction
75   Записывает в Ray.TMin значение RayTracingBias
76   Записывает в Ray.TMax значение max(Ray.TMin, min(MaxTraceDistance, ClippedNearFieldMaxTraceDistance))
78   Объявляет — FRayCone RayCone = (FRayCone)0;
79   Объявляет — FRayTracedLightingContext LightingContext = CreateRayTracedLightingContext( RayCone, 0, 0, // dummy coordinate /*CullingMode*/ FORCE_TWO_SIDED ? RAY_FLAG_NONE : RAY_FLAG_CULL_FRONT_FACING_TRIANGLES, MaxTraversalIterations, MeshSectionVisibilityTest != 0);
87   Записывает в LightingContext.LightingChannelMask значение UnpackLightingChannelMask(ForwardLightData)
90   Записывает в LightingContext.bAcceptFirstHitAndEndSearch значение true
92   Ветка препроцессора — #if LUMEN_HARDWARE_INLINE_RAYTRACING
93     Записывает в LightingContext.HitGroupData значение HitGroupData
94     Записывает в LightingContext.RayTracingSceneMetadata значение RayTracingSceneMetadata
95     Записывает в LightingContext.RWInstanceHitCountBuffer значение RWInstanceHitCountBuffer
98   Записывает в LightingContext.InstanceMask значение RAY_TRACING_MASK_OPAQUE_SHADOW
99   Записывает в LightingContext.bIsShadowRay значение true
101   Ветка препроцессора — #if DEBUG_MODE
102     Если (DebugContext.bIsActive && DebugVisualizeTraces == DEBUG_VISUALIZE_TRACES_RAYS)
105       Записывает в LightingContext.bForceClosestHitShader значение true
109   Объявляет — FLumenMinimalRayResult TraceResult = TraceLumenMinimalRay(TLAS, Ray, LightingContext);
111   Ветка препроцессора — #if ENABLE_FAR_FIELD_TRACING
113     Если (!TraceResult.bHit && Ray.TMax < MaxTraceDistance)
115       Объявляет — FRayDesc FarFieldRay = Ray;
116       Записывает в FarFieldRay.TMin значение max(Ray.TMax, FarFieldBias)
117       Записывает в FarFieldRay.TMax значение max(FarFieldRay.TMin, min(MaxTraceDistance, FarFieldMaxTraceDistance))
119       Записывает в LightingContext.bIsFarFieldRay значение true
121       Записывает в TraceResult значение TraceLumenMinimalRay(FarFieldTLAS, FarFieldRay, LightingContext)
126   Ветка препроцессора — #if DEBUG_MODE
127     Если (DebugContext.bIsActive && DebugVisualizeTraces == DEBUG_VISUALIZE_TRACES_RAYS)
129       Объявляет — const FForwardLightData ForwardLightData = GetForwardLightData(LightSample.LocalLightIndex, 0);
130       Объявляет — const FDeferredLightData LightData = ConvertToDeferredLight(ForwardLightData);
132       Объявляет — float3 RayStart = Ray.Origin + Ray.Direction * Ray.TMin;
133       Объявляет — float3 RayEnd = Ray.Origin + Ray.Direction * (TraceResult.bHit ? TraceResult.HitT : Ray.TMax);
134       Объявляет — float4 RayColor = float4(LightData.Color.xyz / Luminance(LightData.Color.xyz), 1.0f);
136       Вызывает AddLineTWS(DebugContext, RayStart, RayEnd, RayColor)
137       Вызывает AddCrossTWS(DebugContext, RayEnd, 2.0f, RayColor)
141   Если (TraceResult.bHit)
143     Записывает в LightSample.bVisible значение false
144     Записывает в RWVolumeLightSamples[SampleCoord] значение PackLightSample(LightSample)
```

<a id="sym-924712"></a>

## WAVESIZE

Shaders/Private/MegaLights/MegaLightsVolumeRayTracing.usf, строка 32 · function

```
WAVESIZE(WAVE_OP_WAVE_SIZE)
```

Границы Ctags с фрагментами · строки 32–131

```
40 Объявляет — const uint LinearThreadIndex = GroupThreadId.z * THREADGROUP_SIZE * THREADGROUP_SIZE + GroupThreadId.y * THREADGROUP_SIZE + GroupThreadId.x;
42 Если (LinearThreadIndex == 0)
42   Операция — 
43 Ветка препроцессора — #if WAVE_OP_WAVE_SIZE > 0
45   Записывает в SharedGroupSum значение 0
47   Ветка препроцессора — #else
49     Записывает в SharedTraceTexelAllocator значение 0
52     Вызывает GroupMemoryBarrierWithGroupSync()
58 Объявляет — const uint3 SampleCoord = DispatchThreadId.xyz;
60 Объявляет — bool bTraceValid = false;
61 Объявляет — uint TraceTexelForThisThread = 0;
63 Если (all(SampleCoord < VolumeSampleViewSize))
65   Объявляет — FVolumeLightSampleRay VolumeLightSampleRay = UnpackVolumeLightSampleRay(VolumeLightSampleRays[SampleCoord]);
67   Если (!VolumeLightSampleRay.bCompleted)
69     Ветка препроцессора — #if WAVE_OP_WAVE_SIZE > 0
71       Записывает в bTraceValid значение true
72       Записывает в TraceTexelForThisThread значение PackTraceVoxel(SampleCoord)
74       Ветка препроцессора — #else
76         Объявляет — uint SharedTexelOffset;
77         Вызывает InterlockedAdd(SharedTraceTexelAllocator, 1, SharedTexelOffset)
78         Записывает в SharedTraceTexels[SharedTexelOffset] значение PackTraceVoxel(SampleCoord)
84 Вызывает GroupMemoryBarrierWithGroupSync()
86 Ветка препроцессора — #if WAVE_OP_WAVE_SIZE > 0
88   Объявляет — const uint LastLaneIndex = WaveGetLaneCount() - 1;
89   Объявляет — const uint LaneIndex = WaveGetLaneIndex();
90   Объявляет — const uint OffsetInWave = WavePrefixCountBits(bTraceValid);
91   Объявляет — uint OffsetInGroup = 0;
93   Если (LaneIndex == LastLaneIndex)
96     Объявляет — const uint ThisWaveSum = OffsetInWave + (bTraceValid ? 1 : 0);
97     Вызывает InterlockedAdd(SharedGroupSum, ThisWaveSum, OffsetInGroup)
99   Записывает в OffsetInGroup значение WaveReadLaneAt(OffsetInGroup, LastLaneIndex) + OffsetInWave
101   Вызывает GroupMemoryBarrierWithGroupSync()
104   Если (LinearThreadIndex == 0)
106     Вызывает InterlockedAdd(RWCompactedTraceTexelAllocator[0], SharedGroupSum, SharedGlobalTraceTexelStartOffset)
109   Вызывает GroupMemoryBarrierWithGroupSync()
111   Если (bTraceValid)
113     Записывает в RWCompactedTraceTexelData[SharedGlobalTraceTexelStartOffset + OffsetInGroup] значение TraceTexelForThisThread
116   Ветка препроцессора — #else
118     Если (LinearThreadIndex == 0)
120       Вызывает InterlockedAdd(RWCompactedTraceTexelAllocator[0], SharedTraceTexelAllocator, SharedGlobalTraceTexelStartOffset)
123     Вызывает GroupMemoryBarrierWithGroupSync()
125     Если (LinearThreadIndex < SharedTraceTexelAllocator)
127       Записывает в RWCompactedTraceTexelData[SharedGlobalTraceTexelStartOffset + LinearThreadIndex] значение SharedTraceTexels[LinearThreadIndex]
```

<a id="sym-924713"></a>

## AddLineTWS

Shaders/Private/MegaLights/MegaLightsVolumeRayTracing.usf, строка 191 · prototype

```
AddLineTWS(DebugContext,RayStart,RayEnd,RayColor)
```

Вхождение вызова · строки 191–191

```
191 В теле другой функции вызывается AddLineTWS(DebugContext, RayStart, RayEnd, RayColor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924714"></a>

## GetSampleCoord

Shaders/Private/MegaLights/MegaLightsVolumeSampling.usf, строка 39 · function

```
uint3 GetSampleCoord(uint3 DownsampledVolumeCoord,uint LightSampleIndex)
```

AST · строки 39–42

```
41 Возвращает DownsampledVolumeCoord * NumSamplesPerVoxel + uint3(LightSampleIndex % NUM_SAMPLES_PER_VOXEL_3D_X, LightSampleIndex / NUM_SAMPLES_PER_VOXEL_3D_X, 0)
```

<a id="sym-924715"></a>

## SampleLight

Shaders/Private/MegaLights/MegaLightsVolumeSampling.usf, строка 44 · function

```
void SampleLight(float3 TranslatedWorldPosition,float3 CameraVector,float DistanceBiasSqr,float LightVolumetricSoftFadeDistance,uint VisibleLightHash[VISIBLE_LIGHT_HASH_SIZE],bool bHasValidHistory,uint ForwardLightIndex,uint LightSceneId,FDeferredLightData LightData,float VolumetricScatteringIntensity,int PrevForwardLightIndex,inout FLightSampler LightSampler,inout FDebugContext DebugContext)
```

AST · строки 44–110

```
59 Объявляет — float3 L;
60 Объявляет — float3 LightScattering = GetMegaLightsVolumeLighting(TranslatedWorldPosition, CameraVector, DistanceBiasSqr, LightVolumetricSoftFadeDistance, ForwardLightIndex, LightData, VolumetricScatteringIntensity, IsUnifiedVolume > 0, L) * View.PreExposure;
61 Объявляет — float SampleLuminance = Luminance(LightScattering);
62 Объявляет — float SampleWeight = SampleLuminance;
64 Обновляет SampleWeight операцией *= с SmoothFalloffMask(SampleWeight, VolumeMinSampleWeight)
66 Объявляет — bool bWasVisibleInLastFrame = true;
67 Если (bGuideByHistory && SampleWeight > 0.0 && PrevForwardLightIndex >= 0)
69   Записывает в bWasVisibleInLastFrame значение IsLightVisible(VisibleLightHash, PrevForwardLightIndex)
71   Если (!bWasVisibleInLastFrame)
73     Объявляет — float LightPowerHistoryRatio = LightPowerHistoryRatioBuffer[ForwardLightIndex];
74     Объявляет — float PrevWeightEstimate = SampleLuminance * LightPowerHistoryRatio;
78     Записывает в bWasVisibleInLastFrame значение PrevWeightEstimate < VolumeMinSampleWeight
82 Ветка препроцессора — #if DEBUG_MODE
83   Если (DebugContext.bIsActive)
85     Вызывает Newline(DebugContext)
86     Вызывает PrintLightType(DebugContext, LightData)
87     Вызывает Print(DebugContext, LightSceneId, Select(LightSceneId == DebugLightId, FontSelected, FontValue), 10, 1)
88     Вызывает Print(DebugContext, ForwardLightIndex, Select(LightSceneId == DebugLightId, FontSelected, FontValue), 10, 1)
89     Вызывает Print(DebugContext, SampleWeight, Select(SampleWeight > 0.0, FontWhite, FontGrey))
90     Вызывает Print(DebugContext, bWasVisibleInLastFrame ? 1u : 0u, Select(SampleWeight > 0.0 && bWasVisibleInLastFrame, FontWhite, FontGrey))
92     Если ((DebugVisualizeLight != 0 && LightSceneId == DebugLightId) || DebugVisualizeLight == 2)
94       Объявляет — const float4 DebugLightColor = bWasVisibleInLastFrame ? float4(0, 1, 0, 1) : float4(0, 0.5f, 0, 1);
95       Вызывает AddSphereTWS(DebugContext, LightData.TranslatedWorldPosition, 10.0f, DebugLightColor)
96       Вызывает AddLineTWS(DebugContext, TranslatedWorldPosition, LightData.TranslatedWorldPosition, DebugLightColor)
101 Если (SampleWeight > 0.0)
103   Если (!bWasVisibleInLastFrame)
105     Обновляет SampleWeight операцией *= с bHasValidHistory ? LightHiddenPDFWeight : LightHiddenPDFWeightForHistoryMiss
108   Вызывает AddLightSample(LightSampler, SampleWeight, ForwardLightIndex, bWasVisibleInLastFrame, LightData.bRadialLight)
```

<a id="sym-924716"></a>

## SampleLocalLight

Shaders/Private/MegaLights/MegaLightsVolumeSampling.usf, строка 112 · function

```
void SampleLocalLight(float3 TranslatedWorldPosition,float3 CameraVector,float DistanceBiasSqr,float LightVolumetricSoftFadeDistance,uint VisibleLightHash[VISIBLE_LIGHT_HASH_SIZE],bool bHasValidHistory,uint LocalLightIndex,inout FLightSampler LightSampler,inout FDebugContext DebugContext)
```

AST · строки 112–146

```
123 Объявляет — const FLocalLightData LocalLightData = GetLocalLightData(LocalLightIndex, 0);
124 Вызывает checkSlow(UnpackIsHandledByMegaLights(LocalLightData))
126 Ветка препроцессора — #if TRANSLUCENCY_LIGHTING_VOLUME
127   Если (!UnpackAffectsTranslucentLighting(LocalLightData))
129     Завершает вызов без значения
133 Объявляет — const FDeferredLightData LightData = ConvertToDeferredLight(LocalLightData);
135 Объявляет — float LightWeightEstimate = EstimateLocalLight(LightData, TranslatedWorldPosition);
136 Если (LightWeightEstimate >= MinSampleWeightEstimate)
138   Объявляет — const float VolumetricScatteringIntensity = UnpackVolumetricScatteringIntensity(LocalLightData);
140   Вызывает SampleLight( TranslatedWorldPosition, CameraVector, DistanceBiasSqr, LightVolumetricSoftFadeDistance, VisibleLightHash, bHasValidHistory, LocalLightIndex, LocalLightData.Internal.LightSceneId, LightData, VolumetricScatteringIntensity, LocalLightData.Internal.PrevLocalLightIndex, LightSampler, DebugContext)
```

<a id="sym-924717"></a>

## SampleDirectionalLight

Shaders/Private/MegaLights/MegaLightsVolumeSampling.usf, строка 148 · function

```
void SampleDirectionalLight(uint DirectionalLightIndex,float3 TranslatedWorldPosition,float3 CameraVector,float DistanceBiasSqr,float LightVolumetricSoftFadeDistance,uint VisibleLightHash[VISIBLE_LIGHT_HASH_SIZE],bool bHasValidHistory,inout FLightSampler LightSampler,inout FDebugContext DebugContext)
```

AST · строки 148–181

```
159 Объявляет — uint LightIndex = ForwardLightStruct.DirectionalLightIndices[DirectionalLightIndex];
160 Объявляет — FForwardLightData ForwardLightData = GetForwardLightData(LightIndex, 0);
161 Вызывает checkSlow(UnpackIsHandledByMegaLights(ForwardLightData))
163 Ветка препроцессора — #if TRANSLUCENCY_LIGHTING_VOLUME
164   Если (!UnpackAffectsTranslucentLighting(ForwardLightData))
166     Завершает вызов без значения
170 Объявляет — FDeferredLightData LightData = ConvertToDeferredLight(ForwardLightData);
171 Записывает в LightData.bRadialLight значение false
172 Записывает в LightData.bInverseSquared значение false
174 Объявляет — const float VolumetricScatteringIntensity = UnpackVolumetricScatteringIntensity(ForwardLightData);
176 Вызывает SampleLight( TranslatedWorldPosition, CameraVector, DistanceBiasSqr, LightVolumetricSoftFadeDistance, VisibleLightHash, bHasValidHistory, LightIndex, ForwardLightData.LightSceneId, LightData, VolumetricScatteringIntensity, ForwardLightData.PrevLocalLightIndex, LightSampler, DebugContext)
```

<a id="sym-924718"></a>

## GetVolumeDistanceBiasSqrAndSoftFadeDistance

Shaders/Private/MegaLights/MegaLightsVolumeSampling.usf, строка 210 · prototype

```
GetVolumeDistanceBiasSqrAndSoftFadeDistance(TranslatedWorldPosition,VolumeCoord,VolumeFrameJitterOffset,VolumeInverseSquaredLightDistanceBiasScale,LightSoftFading,DistanceBiasSqr,LightVolumetricSoftFadeDistance)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 61](symbols-0925.md#sym-924521)

<a id="sym-924719"></a>

## InitLightSamplerFromSequence

Shaders/Private/MegaLights/MegaLightsVolumeSampling.usf, строка 264 · prototype

```
InitLightSamplerFromSequence(LightSampler,VolumeCoordToNoiseCoord (DownsampledVolumeCoord),MegaLightsStateFrameIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-924720"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsVolumeSampling.usf, строка 286 · prototype

```
Newline(DebugContext)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1957](symbols-0921.md#sym-920633) · [строка 241](symbols-0921.md#sym-920777) · [строка 1096](symbols-0921.md#sym-920888) · [строка 1144](symbols-0921.md#sym-920890)

<a id="sym-924721"></a>

## Print

Shaders/Private/MegaLights/MegaLightsVolumeSampling.usf, строка 288 · prototype

```
Print(DebugContext,DownsampledVolumeCoord,FontValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-924722"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsVolumeSampling.usf, строка 289 · prototype

```
Newline(DebugContext)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1957](symbols-0921.md#sym-920633) · [строка 241](symbols-0921.md#sym-920777) · [строка 1096](symbols-0921.md#sym-920888) · [строка 1144](symbols-0921.md#sym-920890)

<a id="sym-924723"></a>

## Print

Shaders/Private/MegaLights/MegaLightsVolumeSampling.usf, строка 291 · prototype

```
Print(DebugContext,TranslatedWorldPosition,FontValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-924724"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsVolumeSampling.usf, строка 292 · prototype

```
Newline(DebugContext)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1957](symbols-0921.md#sym-920633) · [строка 241](symbols-0921.md#sym-920777) · [строка 1096](symbols-0921.md#sym-920888) · [строка 1144](symbols-0921.md#sym-920890)

<a id="sym-924725"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsVolumeSampling.usf, строка 295 · prototype

```
Newline(DebugContext)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1957](symbols-0921.md#sym-920633) · [строка 241](symbols-0921.md#sym-920777) · [строка 1096](symbols-0921.md#sym-920888) · [строка 1144](symbols-0921.md#sym-920890)

<a id="sym-924726"></a>

## Print

Shaders/Private/MegaLights/MegaLightsVolumeSampling.usf, строка 297 · prototype

```
Print(DebugContext,VolumeCoordToNoiseCoord (DownsampledVolumeCoord),FontValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-924727"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsVolumeSampling.usf, строка 298 · prototype

```
Newline(DebugContext)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1957](symbols-0921.md#sym-920633) · [строка 241](symbols-0921.md#sym-920777) · [строка 1096](symbols-0921.md#sym-920888) · [строка 1144](symbols-0921.md#sym-920890)

<a id="sym-924728"></a>

## Print

Shaders/Private/MegaLights/MegaLightsVolumeSampling.usf, строка 300 · prototype

```
Print(DebugContext,NumLightsInGridCell,FontValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-924729"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsVolumeSampling.usf, строка 301 · prototype

```
Newline(DebugContext)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1957](symbols-0921.md#sym-920633) · [строка 241](symbols-0921.md#sym-920777) · [строка 1096](symbols-0921.md#sym-920888) · [строка 1144](symbols-0921.md#sym-920890)

<a id="sym-924730"></a>

## Print

Shaders/Private/MegaLights/MegaLightsVolumeSampling.usf, строка 303 · prototype

```
Print(DebugContext,bHasValidHistory,FontValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-924731"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsVolumeSampling.usf, строка 307 · prototype

```
Newline(DebugContext)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1957](symbols-0921.md#sym-920633) · [строка 241](symbols-0921.md#sym-920777) · [строка 1096](symbols-0921.md#sym-920888) · [строка 1144](symbols-0921.md#sym-920890)

<a id="sym-924732"></a>

## SampleLocalLight

Shaders/Private/MegaLights/MegaLightsVolumeSampling.usf, строка 330 · prototype

```
SampleLocalLight(TranslatedWorldPosition,CameraVector,DistanceBiasSqr,LightVolumetricSoftFadeDistance,VisibleLightHash,bHasValidHistory,LocalLightIndex,LightSampler,DebugContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-924733"></a>

## SampleLocalLight

Shaders/Private/MegaLights/MegaLightsVolumeSampling.usf, строка 348 · prototype

```
SampleLocalLight(TranslatedWorldPosition,CameraVector,DistanceBiasSqr,LightVolumetricSoftFadeDistance,VisibleLightHash,bHasValidHistory,LocalLightIndex,LightSampler,DebugContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-924734"></a>

## SampleDirectionalLight

Shaders/Private/MegaLights/MegaLightsVolumeSampling.usf, строка 356 · prototype

```
SampleDirectionalLight(Index,TranslatedWorldPosition,CameraVector,DistanceBiasSqr,LightVolumetricSoftFadeDistance,VisibleLightHash,bHasValidHistory,LightSampler,DebugContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-924735"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsVolumeSampling.usf, строка 362 · prototype

```
Newline(DebugContext)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1957](symbols-0921.md#sym-920633) · [строка 241](symbols-0921.md#sym-920777) · [строка 1096](symbols-0921.md#sym-920888) · [строка 1144](symbols-0921.md#sym-920890)

<a id="sym-924736"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsVolumeSampling.usf, строка 365 · prototype

```
Newline(DebugContext)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1957](symbols-0921.md#sym-920633) · [строка 241](symbols-0921.md#sym-920777) · [строка 1096](symbols-0921.md#sym-920888) · [строка 1144](symbols-0921.md#sym-920890)

<a id="sym-924737"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsVolumeSampling.usf, строка 456 · prototype

```
Newline(DebugContext)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1957](symbols-0921.md#sym-920633) · [строка 241](symbols-0921.md#sym-920777) · [строка 1096](symbols-0921.md#sym-920888) · [строка 1144](symbols-0921.md#sym-920890)

<a id="sym-924738"></a>

## AddTextBackground

Shaders/Private/MegaLights/MegaLightsVolumeSampling.usf, строка 482 · prototype

```
AddTextBackground(DebugContext,FontBackground)
```

Реализация для этой записи пока не установлена.

<a id="sym-924739"></a>

## LoadPackedLightSamples

Shaders/Private/MegaLights/MegaLightsVolumeShading.usf, строка 36 · function

```
void LoadPackedLightSamples(inout uint PackedLightSamples[NUM_SAMPLES_PER_VOXEL_1D],int3 DownsampledVolumeCoord)
```

AST · строки 36–47

```
38 Записывает в DownsampledVolumeCoord значение clamp(DownsampledVolumeCoord, int3(0, 0, 0), int3(DownsampledVolumeViewSize - 1))
40 Цикл — for (uint SampleIndex = 0; SampleIndex < NUM_SAMPLES_PER_VOXEL_1D; ++SampleIndex)
42   Объявляет — uint3 LightSampleCoord = DownsampledVolumeCoord * uint3(NUM_SAMPLES_PER_VOXEL_3D_X, NUM_SAMPLES_PER_VOXEL_3D_Y, NUM_SAMPLES_PER_VOXEL_3D_Z) + uint3(SampleIndex % NUM_SAMPLES_PER_VOXEL_3D_X, SampleIndex / NUM_SAMPLES_PER_VOXEL_3D_X, 0);
45   Записывает в PackedLightSamples[SampleIndex] значение VolumeLightSamples[LightSampleCoord]
```

<a id="sym-924740"></a>

## AccumulateLightSample

Shaders/Private/MegaLights/MegaLightsVolumeShading.usf, строка 49 · function

```
void AccumulateLightSample(uint PackedLightSamples[NUM_SAMPLES_PER_VOXEL_1D],inout uint NextLocalLightIndex)
```

AST · строки 49–68

```
51 Цикл — for (uint SampleIndex = 0; SampleIndex < NUM_SAMPLES_PER_VOXEL_1D; ++SampleIndex)
53   Объявляет — FLightSample LightSample = UnpackLightSample(PackedLightSamples[SampleIndex]);
55   Ветка препроцессора — #if !TRANSLUCENCY_LIGHTING_VOLUME
57     Если (!LightSample.bCastVolumetricShadow)
59       Записывает в LightSample.bVisible значение true
63   Если (LightSample.bVisible)
65     Записывает в NextLocalLightIndex значение min(NextLocalLightIndex, LightSample.LocalLightIndex)
```

<a id="sym-924741"></a>

## AccumulateLightSample

Shaders/Private/MegaLights/MegaLightsVolumeShading.usf, строка 70 · function

```
void AccumulateLightSample(uint PackedLightSamples[NUM_SAMPLES_PER_VOXEL_1D],uint LocalLightIndex,float UpsampleWeight,inout uint NextLocalLightIndex,inout float SampleWeightSum)
```

AST · строки 70–110

```
72 Объявляет — uint NumMergedSamples = 1;
74 Цикл — for (uint SampleIndex = 0; SampleIndex < NUM_SAMPLES_PER_VOXEL_1D; ++SampleIndex)
76   Объявляет — FLightSample LightSample = UnpackLightSample(PackedLightSamples[SampleIndex]);
78   Ветка препроцессора — #if !TRANSLUCENCY_LIGHTING_VOLUME
80     Если (!LightSample.bCastVolumetricShadow)
82       Записывает в LightSample.bVisible значение true
86   Если (LightSample.LocalLightIndex == LocalLightIndex)
89     Если (LightSample.Weight == 0.0f)
91       Операция — ++NumMergedSamples
93     Иначе
95       Если (LightSample.bVisible)
97         Объявляет — float ShadingWeight = min(LightSample.Weight, LightSample.bGuidedAsVisible ? MaxShadingWeight : MaxShadingWeightForHiddenLight);
98         Обновляет SampleWeightSum операцией += с ShadingWeight * UpsampleWeight * NumMergedSamples
100         Записывает в NumMergedSamples значение 1
105   Если (LightSample.bVisible && LightSample.LocalLightIndex > LocalLightIndex)
107     Записывает в NextLocalLightIndex значение min(NextLocalLightIndex, LightSample.LocalLightIndex)
```

<a id="sym-924742"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsVolumeShading.usf, строка 146 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 146–146

```
146 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924743"></a>

## Print

Shaders/Private/MegaLights/MegaLightsVolumeShading.usf, строка 148 · prototype

```
Print(DebugContext,VolumeCoord,FontValue)
```

Вхождение вызова · строки 148–148

```
148 В теле другой функции вызывается Print(DebugContext, VolumeCoord, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924744"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsVolumeShading.usf, строка 149 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 149–149

```
149 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924745"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsVolumeShading.usf, строка 152 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 152–152

```
152 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924746"></a>

## Print

Shaders/Private/MegaLights/MegaLightsVolumeShading.usf, строка 154 · prototype

```
Print(DebugContext,TranslatedWorldPosition,FontValue)
```

Вхождение вызова · строки 154–154

```
154 В теле другой функции вызывается Print(DebugContext, TranslatedWorldPosition, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924747"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsVolumeShading.usf, строка 234 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 234–234

```
234 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924748"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsVolumeShading.usf, строка 237 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 237–237

```
237 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924749"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsVolumeShading.usf, строка 247 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 247–247

```
247 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924750"></a>

## LoadPackedLightSamples

Shaders/Private/MegaLights/MegaLightsVolumeShading.usf, строка 259 · prototype

```
LoadPackedLightSamples(PackedLightSamples0,VolumeCoord)
```

Вхождение вызова · строки 259–259

```
259 В теле другой функции вызывается LoadPackedLightSamples(PackedLightSamples0, VolumeCoord). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924751"></a>

## AccumulateLightSample

Shaders/Private/MegaLights/MegaLightsVolumeShading.usf, строка 263 · prototype

```
AccumulateLightSample(PackedLightSamples0,NextLocalLightIndex)
```

Вхождение вызова · строки 263–263

```
263 В теле другой функции вызывается AccumulateLightSample(PackedLightSamples0, NextLocalLightIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924752"></a>

## AccumulateLightSample

Shaders/Private/MegaLights/MegaLightsVolumeShading.usf, строка 265 · prototype

```
AccumulateLightSample(PackedLightSamples1,NextLocalLightIndex)
```

Вхождение вызова · строки 265–265

```
265 В теле другой функции вызывается AccumulateLightSample(PackedLightSamples1, NextLocalLightIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924753"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsVolumeShading.usf, строка 299 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 299–299

```
299 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924754"></a>

## Print

Shaders/Private/MegaLights/MegaLightsVolumeShading.usf, строка 301 · prototype

```
Print(DebugContext,SampleWeight,FontValue)
```

Вхождение вызова · строки 301–301

```
301 В теле другой функции вызывается Print(DebugContext, SampleWeight, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924755"></a>

## AccumulateSHLighting

Shaders/Private/MegaLights/MegaLightsVolumeShading.usf, строка 319 · prototype

```
AccumulateSHLighting(L,DiffuseLighting * SampleWeight,DirectionalLightContribution,LightAmbient,LightDirectional)
```

Вхождение вызова · строки 319–319

```
319 В теле другой функции вызывается AccumulateSHLighting(L, DiffuseLighting * SampleWeight, DirectionalLightContribution, LightAmbient, LightDirectional). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924756"></a>

## Print

Shaders/Private/MegaLights/MegaLightsVolumeShading.usf, строка 324 · prototype

```
Print(DebugContext,DiffuseLighting,FontValue)
```

Вхождение вызова · строки 324–324

```
324 В теле другой функции вызывается Print(DebugContext, DiffuseLighting, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924757"></a>

## Newline

Shaders/Private/MegaLights/MegaLightsVolumeShading.usf, строка 335 · prototype

```
Newline(DebugContext)
```

Вхождение вызова · строки 335–335

```
335 В теле другой функции вызывается Newline(DebugContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924758"></a>

## Print

Shaders/Private/MegaLights/MegaLightsVolumeShading.usf, строка 337 · prototype

```
Print(DebugContext,LightScattering,FontValue)
```

Вхождение вызова · строки 337–337

```
337 В теле другой функции вызывается Print(DebugContext, LightScattering, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924759"></a>

## AddTextBackground

Shaders/Private/MegaLights/MegaLightsVolumeShading.usf, строка 338 · prototype

```
AddTextBackground(DebugContext,FontBackground)
```

Вхождение вызова · строки 338–338

```
338 В теле другой функции вызывается AddTextBackground(DebugContext, FontBackground). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924760"></a>

## checkSlow

Shaders/Private/MegaLights/MegaLightsVolumeShading.usf, строка 379 · prototype

```
checkSlow(UnpackIsHandledByMegaLights (ForwardLightData))
```

[Одноимённые определения макроса](macros.md#macro-2276)

Употребления имени в той же области · [строка 22](symbols-0919.md#sym-918383) · [строка 79](symbols-0919.md#sym-918390) · [строка 19](symbols-0921.md#sym-920035) · [строка 29](symbols-0921.md#sym-920036)

<a id="sym-924761"></a>

## StereoSetupVF

Shaders/Private/MeshDecals.usf, строка 84 · prototype

```
StereoSetupVF(Input,StereoOutput)
```

[Одноимённые определения макроса](macros.md#macro-1854)

Употребления имени в той же области · [строка 44](symbols-0925.md#sym-924829)

<a id="sym-924762"></a>

## FPixelShaderInOut_MainPS

Shaders/Private/MeshDecals.usf, строка 120 · function

```
void FPixelShaderInOut_MainPS(FVertexFactoryInterpolantsVSToPS FactoryInterpolants,FMeshDecalInterpolants MeshDecalInterpolants,inout FPixelShaderIn In,inout FPixelShaderOut Out,uint EyeIndex)
```

AST · строки 120–249

```
129 Объявляет — FMaterialPixelParameters MaterialParameters = GetMaterialPixelParameters(FactoryInterpolants, In.SvPosition);
131 Объявляет — FPixelMaterialInputs PixelMaterialInputs;
132 Ветка препроцессора — #if USE_WORLD_POSITION_EXCLUDING_SHADER_OFFSETS
134   Объявляет — float4 ScreenPosition = SvPositionToResolvedScreenPosition(In.SvPosition);
135   Объявляет — float3 TranslatedWorldPosition = SvPositionToResolvedTranslatedWorld(In.SvPosition);
136   Вызывает CalcMaterialParametersEx(MaterialParameters, PixelMaterialInputs, In.SvPosition, ScreenPosition, In.bIsFrontFace, TranslatedWorldPosition, MeshDecalInterpolants.PixelPositionExcludingWPO)
138   Ветка препроцессора — #else
140     Объявляет — float4 ScreenPosition = SvPositionToResolvedScreenPosition(In.SvPosition);
141     Объявляет — float3 TranslatedWorldPosition = SvPositionToResolvedTranslatedWorld(In.SvPosition);
142     Вызывает CalcMaterialParametersEx(MaterialParameters, PixelMaterialInputs, In.SvPosition, ScreenPosition, In.bIsFrontFace, TranslatedWorldPosition, TranslatedWorldPosition)
146 Ветка препроцессора — #if SUBSTRATE_ENABLED && TEMPLATE_USES_SUBSTRATE
147   Объявляет — FSubstratePixelHeader SubstrateHeader = MaterialParameters.GetFrontSubstrateHeader();
148   Объявляет — const float MaterialAO = GetMaterialAmbientOcclusion(PixelMaterialInputs);
149   Записывает в SubstrateHeader.IrradianceAO.MaterialAO значение MaterialAO
151   Ветка препроцессора — #if MOBILE_SUBSTRATE_USES_BLENDABLE_GBUFFER
152     Объявляет — float3 EmissiveColor = 0.0f.xxx;
153     Объявляет — float Opacity = 0.0f;
154     Объявляет — FGBufferData DBufferData;
155     Если (SubstrateHeader.SubstrateTree.BSDFCount > 0)
157       Объявляет — const FSubstrateIntegrationSettings Settings = InitSubstrateIntegrationSettings(false /*bForceFullyRough*/, false /*bRoughDiffuseEnabled*/, 0, false/*bRoughnessTracking*/);
158       Объявляет — const float3 SurfaceWorldNormal = MaterialParameters.TangentToWorld[2].xyz;
159       Объявляет — const float3 V = MaterialParameters.CameraVector;
160       Объявляет — FExportResult Export = SubstrateMaterialExportOut( Settings, SubstrateHeader, PixelMaterialInputs.GetFrontSubstrateData(), V, SurfaceWorldNormal, MaterialParameters.WorldPosition_CamRelative, 0.0f /*MobileShadingPathCurvature*/);
170       Объявляет — float CoverageOverBackground = Export.Coverage;
171       Ветка препроцессора — #if SUBSTRATE_USE_PREMULTALPHA_OVERRIDE // AlphaComposite - Premultiplied alpha blending
172         Записывает в CoverageOverBackground значение GetMaterialOpacity(PixelMaterialInputs)
174       Записывает в Opacity значение CoverageOverBackground
175       Записывает в EmissiveColor значение Export.EmissiveLuminance
177       Объявляет — FGBufferData DBufferData = (FGBufferData)0;
178       Записывает в DBufferData.WorldNormal значение Export.WorldNormal
179       Записывает в DBufferData.BaseColor значение Export.BaseColor
180       Записывает в DBufferData.Metallic значение Export.Metallic
181       Записывает в DBufferData.Specular значение Export.Specular
182       Записывает в DBufferData.Roughness значение Export.Roughness
183       Записывает в DBufferData.CustomData значение 0
184       Записывает в DBufferData.IndirectIrradiance значение 0
185       Записывает в DBufferData.PrecomputedShadowFactors значение 1
186       Записывает в DBufferData.GBufferAO значение MaterialAO
187       Записывает в DBufferData.ShadingModelID значение Export.ShadingModelID
188       Записывает в DBufferData.SelectiveOutputMask значение 0
189       Записывает в DBufferData.PerObjectGBufferData значение 1
190       Записывает в DBufferData.DiffuseIndirectSampleOcclusion значение 0
191       Записывает в DBufferData.Velocity значение 0
193       Вызывает DecalCommonOutput(In, Out, EmissiveColor, Opacity, DBufferData)
195     Ветка препроцессора — #else
196       Объявляет — float Coverage = 0.0;
197       Если (SubstrateHeader.SubstrateTree.BSDFCount > 0)
199         Объявляет — const float3 V = MaterialParameters.CameraVector;
202         Объявляет — const FSubstrateIntegrationSettings Settings = InitSubstrateIntegrationSettings(false /*bForceFullyRough*/, false /*bRoughDiffuseEnabled*/, 0, false/*bRoughnessTracking*/);
203         Вызывает SubstrateHeader.SubstrateUpdateTree(V, Settings)
206         Объявляет — float CoverageOverBackground = SubstrateHeader.SubstrateTree.BSDFs[0].Coverage;
207         Ветка препроцессора — #if SUBSTRATE_USE_PREMULTALPHA_OVERRIDE // AlphaComposite - Premultiplied alpha blending
208           Записывает в CoverageOverBackground значение GetMaterialOpacity(PixelMaterialInputs)
211         Объявляет — const FSubstrateDBuffer DBuffer = DecalCommonOutput(Out, SubstrateHeader, SubstrateHeader.SubstrateTree.BSDFs[0], 1.0f /*CoverageWeight*/, CoverageOverBackground);
212         Записывает в Coverage значение DBuffer.Coverage
214       Объявляет — const float Opacity = Coverage;
217   Ветка препроцессора — #else // SUBSTRATE_ENABLED
219     Объявляет — float3 Color = GetMaterialEmissive(PixelMaterialInputs);
221     Объявляет — float Opacity = GetMaterialOpacity(PixelMaterialInputs);
223     Объявляет — FGBufferData GBufferData = (FGBufferData)0;
224     Записывает в GBufferData.WorldNormal значение MaterialParameters.WorldNormal
225     Записывает в GBufferData.BaseColor значение GetMaterialBaseColor(PixelMaterialInputs)
226     Записывает в GBufferData.Metallic значение GetMaterialMetallic(PixelMaterialInputs)
227     Записывает в GBufferData.Specular значение GetMaterialSpecular(PixelMaterialInputs)
228     Записывает в GBufferData.Roughness значение GetMaterialRoughness(PixelMaterialInputs)
229     Записывает в GBufferData.CustomData значение 0
230     Записывает в GBufferData.IndirectIrradiance значение 0
231     Записывает в GBufferData.PrecomputedShadowFactors значение 1
232     Записывает в GBufferData.GBufferAO значение GetMaterialAmbientOcclusion(PixelMaterialInputs)
233     Записывает в GBufferData.ShadingModelID значение SHADINGMODELID_DEFAULT_LIT
234     Записывает в GBufferData.SelectiveOutputMask значение 0
235     Записывает в GBufferData.PerObjectGBufferData значение 1
236     Записывает в GBufferData.DiffuseIndirectSampleOcclusion значение 0
237     Записывает в GBufferData.Velocity значение 0
239     Вызывает DecalCommonOutput(In, Out, Color, Opacity, GBufferData)
242 Ветка препроцессора — #if MATERIAL_VIRTUALTEXTURE_FEEDBACK
243   Вызывает FinalizeVirtualTextureFeedback( MaterialParameters.VirtualTextureFeedback, MaterialParameters.SvPosition, View.VTFeedbackBuffer )
```

<a id="sym-924763"></a>

## FPixelShaderInOut_MainPS

Shaders/Private/MeshDecals.usf, строка 251 · function

```
void FPixelShaderInOut_MainPS(FVertexFactoryInterpolantsVSToPS FactoryInterpolants,FMeshDecalInterpolants MeshDecalInterpolants,inout FPixelShaderIn In,inout FPixelShaderOut Out)
```

AST · строки 251–264

```
259 Ветка препроцессора — #if NEED_MESH_DECAL_INTERPOLATORS
260   Вызывает FPixelShaderInOut_MainPS(FactoryInterpolants, MeshDecalInterpolants, In, Out, 0)
261   Ветка препроцессора — #else
262     Вызывает FPixelShaderInOut_MainPS(FactoryInterpolants, In, Out, 0)
```

<a id="sym-924764"></a>

## DistanceToNearestSurfaceForObject

Shaders/Private/MeshDistanceFieldCommon.ush, строка 9 · function

```
float DistanceToNearestSurfaceForObject(FDFObjectData DFObjectData,FDFVector3 WorldPosition,float MaxDistance)
```

AST с фрагментами · строки 9–32

```
11 Объявляет — const float3 VolumePosition = DFMultiplyAffineDemote(WorldPosition, DFObjectData.WorldToVolume);
13 Объявляет — const float3 ClampedVolumePosition = clamp(VolumePosition, -DFObjectData.VolumePositionExtent, DFObjectData.VolumePositionExtent);
15 Объявляет — const float3 ToBox = (abs(VolumePosition) - DFObjectData.VolumePositionExtent) * DFObjectData.VolumeToWorldScale;
16 Объявляет — const float DistanceToBoxOutside = length(max(0.0f, ToBox));
17 Объявляет — const float DistanceToBoxInside = min(0.0f, max3(ToBox.x, ToBox.y, ToBox.z));
18 Объявляет — const float DistanceToBox = DistanceToBoxOutside + DistanceToBoxInside;
20 Объявляет — float DistanceToOccluder = MaxDistance;
22 Объявляет — BRANCH if (DistanceToBox < MaxDistance)
25 Записывает в DistanceToOccluder значение DistanceToMeshSurfaceStandalone(ClampedVolumePosition, DFObjectData) * DFObjectData.VolumeScale + max(0.0f, DistanceToBox)
28 Записывает в DistanceToOccluder значение max(DistanceToOccluder, DistanceToBox)
31 Возвращает DistanceToOccluder
```

<a id="sym-924765"></a>

## DistanceToNearestSurfaceForObject

Shaders/Private/MeshDistanceFieldCommon.ush, строка 34 · function

```
float DistanceToNearestSurfaceForObject(uint ObjectIndex,FDFVector3 WorldPosition,float MaxDistance)
```

AST · строки 34–38

```
36 Объявляет — FDFObjectData DFObjectData = LoadDFObjectData(ObjectIndex);
37 Возвращает DistanceToNearestSurfaceForObject(DFObjectData, WorldPosition, MaxDistance)
```

<a id="sym-924766"></a>

## SCREEN_PASS_TEXTURE_VIEWPORT

Shaders/Private/MeshEdges.usf, строка 20 · prototype

```
SCREEN_PASS_TEXTURE_VIEWPORT(Wireframe)
```

[Одноимённые определения макроса](macros.md#macro-1765)

<a id="sym-924767"></a>

## SCREEN_PASS_TEXTURE_VIEWPORT

Shaders/Private/MeshEdges.usf, строка 24 · prototype

```
SCREEN_PASS_TEXTURE_VIEWPORT(Depth)
```

[Одноимённые определения макроса](macros.md#macro-1765)

<a id="sym-924768"></a>

## SCREEN_PASS_TEXTURE_VIEWPORT

Shaders/Private/MeshEdges.usf, строка 28 · prototype

```
SCREEN_PASS_TEXTURE_VIEWPORT(Output)
```

[Одноимённые определения макроса](macros.md#macro-1765)

<a id="sym-924769"></a>

## IsCloser

Shaders/Private/MeshEdges.usf, строка 34 · function

```
bool IsCloser(float A,float B)
```

AST · строки 34–37

```
36 Возвращает (A > B)
```

<a id="sym-924770"></a>

## GetMeshPaintTextureDescriptor

Shaders/Private/MeshPaintTextureCommon.ush, строка 7 · function

```
uint2 GetMeshPaintTextureDescriptor(FPrimitiveSceneData PrimitiveData)
```

AST · строки 7–10

```
9 Возвращает PrimitiveData.MeshPaintTextureDescriptor
```

<a id="sym-924771"></a>

## GetMeshPaintTextureCoordinateIndex

Shaders/Private/MeshPaintTextureCommon.ush, строка 12 · function

```
uint GetMeshPaintTextureCoordinateIndex(FPrimitiveSceneData PrimitiveData)
```

AST · строки 12–15

```
14 Возвращает GetMeshPaintTextureDescriptor(PrimitiveData).y >> 30
```

<a id="sym-924772"></a>

## GetMeshPaintTextureDescriptorIsValid

Shaders/Private/MeshPaintTextureCommon.ush, строка 17 · function

```
bool GetMeshPaintTextureDescriptorIsValid(FPrimitiveSceneData PrimitiveData)
```

AST · строки 17–20

```
19 Возвращает GetMeshPaintTextureDescriptor(PrimitiveData).x != 0
```

<a id="sym-924773"></a>

## FVertexFactoryInput::VF_MOBILE_MULTI_VIEW_DECLARE_INPUT_BLOCK

Shaders/Private/MeshParticleVertexFactory.ush, строка 92 · prototype

```
VF_INSTANCED_STEREO_DECLARE_INPUT_BLOCK () FVertexFactoryInput::VF_MOBILE_MULTI_VIEW_DECLARE_INPUT_BLOCK()
```

[Одноимённые определения макроса](macros.md#macro-2017)

<a id="sym-924774"></a>

## GetPrimitiveData

Shaders/Private/MeshParticleVertexFactory.ush, строка 185 · function

```
FPrimitiveSceneData GetPrimitiveData(FVertexFactoryIntermediates Intermediates)
```

AST · строки 185–188

```
187 Возвращает Intermediates.SceneData.Primitive
```

<a id="sym-924775"></a>

## GetParticleTransform

Shaders/Private/MeshParticleVertexFactory.ush, строка 190 · function

```
FLWCMatrix GetParticleTransform(FVertexFactoryInput Input)
```

AST · строки 190–214

```
193 Ветка препроцессора — #if PARTICLE_MESH_INSTANCED
194   Объявляет — float4x4 Transform4x4 = float4x4(Input.Transform1, Input.Transform2, Input.Transform3, float4(0, 0, 0, 1));
195   Ветка препроцессора — #else
196     Объявляет — float4x4 Transform4x4 = float4x4(Transform1, Transform2, Transform3, float4(0, 0, 0, 1));
198 Записывает в Transform4x4 значение transpose(Transform4x4)
200 Объявляет — FLWCMatrix FinalMat;
201 Если ( MeshParticleVF.bUseLocalSpace )
203   Объявляет — float3 LWCTile = LWCGetTile(LWCGetOrigin(DFToTileOffset(GetPrimitiveDataFromUniformBuffer().LocalToWorld)));
204   Записывает в FinalMat значение MakeLWCMatrix(LWCTile, Transform4x4)
206 Иначе
208   Записывает в FinalMat значение LWCPromote(Transform4x4)
209   Объявляет — FLWCVector3 LWCTileOffset = MakeLWCVector3(MeshParticleVF.LWCTile, 0);
210   Вызывает LWCSetOrigin(FinalMat, LWCAdd(LWCGetOrigin(FinalMat), LWCTileOffset))
213 Возвращает FinalMat
```

<a id="sym-924776"></a>

## GetParticlePrevTransform

Shaders/Private/MeshParticleVertexFactory.ush, строка 217 · function

```
FLWCMatrix GetParticlePrevTransform(FVertexFactoryInput Input)
```

AST · строки 217–252

```
219 Ветка препроцессора — #if PARTICLE_MESH_INSTANCED
220   Объявляет — uint TransformBaseIdx = GetInstanceId(Input.InstanceId) * 3;
222   Объявляет — float4x4 PrevTransform4x4 = float4x4( PrevTransformBuffer[TransformBaseIdx + 0], PrevTransformBuffer[TransformBaseIdx + 1], PrevTransformBuffer[TransformBaseIdx + 2], float4(0, 0, 0, 1) );
228   Ветка препроцессора — #else
229     Объявляет — float4x4 PrevTransform4x4 = float4x4( PrevTransform0, PrevTransform1, PrevTransform2, float4(0, 0, 0, 1) );
237 Записывает в PrevTransform4x4 значение transpose(PrevTransform4x4)
239 Объявляет — FLWCMatrix FinalMat;
240 Если ( MeshParticleVF.bUseLocalSpace )
242   Объявляет — float3 LWCTile = LWCGetTile(LWCGetOrigin(DFFastToTileOffset(GetPrimitiveDataFromUniformBuffer().PreviousLocalToWorld)));
243   Записывает в FinalMat значение MakeLWCMatrix(LWCTile, PrevTransform4x4)
245 Иначе
247   Записывает в FinalMat значение LWCPromote(PrevTransform4x4)
248   Объявляет — FLWCVector3 LWCTileOffset = MakeLWCVector3(MeshParticleVF.LWCTile, 0);
249   Вызывает LWCSetOrigin(FinalMat, LWCAdd(LWCGetOrigin(FinalMat), LWCTileOffset))
251 Возвращает FinalMat
```

<a id="sym-924777"></a>

## GetParticleInverseTransform

Shaders/Private/MeshParticleVertexFactory.ush, строка 255 · function

```
FLWCInverseMatrix GetParticleInverseTransform(FVertexFactoryInput Input)
```

AST · строки 255–284

```
258 Ветка препроцессора — #if PARTICLE_MESH_INSTANCED
259   Объявляет — float4x4 Transform = transpose(float4x4(Input.Transform1, Input.Transform2, Input.Transform3, float4(0, 0, 0, 1)));
260   Ветка препроцессора — #else
261     Объявляет — float4x4 Transform = transpose(float4x4(Transform1, Transform2, Transform3, float4(0, 0, 0, 1)));
264 Объявляет — float3 Scale2;
265 Записывает в Scale2.x значение length2(Transform[0].xyz)
266 Записывает в Scale2.y значение length2(Transform[1].xyz)
267 Записывает в Scale2.z значение length2(Transform[2].xyz)
269 Объявляет — float3 InvNonUniformScale = rsqrt(Scale2);
271 Объявляет — float4x4 WorldToLocal = 0;
272 Записывает в WorldToLocal[0].xyz значение Transform[0].xyz * Pow2(InvNonUniformScale.x)
273 Записывает в WorldToLocal[1].xyz значение Transform[1].xyz * Pow2(InvNonUniformScale.y)
274 Записывает в WorldToLocal[2].xyz значение Transform[2].xyz * Pow2(InvNonUniformScale.z)
275 Записывает в WorldToLocal[3].w значение 1.0f
276 Записывает в WorldToLocal значение transpose(WorldToLocal)
278 Объявляет — FLWCVector3 LWCTileOffset = MakeLWCVector3(MeshParticleVF.LWCTile, 0);
279 Объявляет — FLWCVector3 Translation = LWCPromote(mul(float4(-Transform[3].xyz, 0.0f), WorldToLocal).xyz);
280 Записывает в Translation значение LWCAdd(Translation, LWCTileOffset)
281 Записывает в WorldToLocal[3].xyz значение Translation.Offset
283 Возвращает MakeLWCInverseMatrix(LWCGetTile(Translation), WorldToLocal)
```

<a id="sym-924778"></a>

## GetMaterialPixelParameters

Shaders/Private/MeshParticleVertexFactory.ush, строка 287 · function

```
FMaterialPixelParameters GetMaterialPixelParameters(FVertexFactoryInterpolantsVSToPS Interpolants,float4 SvPosition)
```

AST с фрагментами · строки 287–379

```
290 Объявляет — FMaterialPixelParameters Result = MakeInitializedMaterialPixelParameters();
292 Ветка препроцессора — #if USE_PARTICLE_SUBUVS
293   Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS
294     Объявляет — UNROLL for( int CoordinateIndex = 0;
295     Операция — CoordinateIndex < NUM_MATERIAL_TEXCOORDS
295     Фрагмент с неоднозначным синтаксисом — CoordinateIndex++ )
297     Записывает в Result.TexCoords[CoordinateIndex] значение Interpolants.SubUV0AndTexCoord0.zw
300   Записывает в Result.Particle.SubUVCoords[0] значение Interpolants.SubUV0AndTexCoord0.xy
301   Записывает в Result.Particle.SubUVCoords[1] значение Interpolants.SubUV1AndLerp.xy
302   Записывает в Result.Particle.SubUVLerp значение Interpolants.SubUV1AndLerp.z
303   Ветка препроцессора — #elif NUM_TEX_COORD_INTERPOLATORS
304     Объявляет — UNROLL for (int CoordinateIndex = 0;
305     Операция — CoordinateIndex < NUM_TEX_COORD_INTERPOLATORS / 2
305     Фрагмент с неоднозначным синтаксисом — ++CoordinateIndex)
307     Записывает в Result.TexCoords[CoordinateIndex * 2] значение Interpolants.TexCoords[CoordinateIndex].xy
308     Записывает в Result.TexCoords[CoordinateIndex * 2 + 1] значение Interpolants.TexCoords[CoordinateIndex].wz
310     Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS & 1
311       Записывает в Result.TexCoords[NUM_TEX_COORD_INTERPOLATORS - 1] значение Interpolants.TexCoords[NUM_TEX_COORD_INTERPOLATORS / 2].xy
315 Объявляет — half3 TangentToWorld0 = Interpolants.TangentToWorld0.xyz;
316 Объявляет — half4 TangentToWorld2 = Interpolants.TangentToWorld2;
317 Записывает в Result.UnMirrored значение TangentToWorld2.w
319 Ветка препроцессора — #if INTERPOLATE_VERTEX_COLOR
320   Записывает в Result.VertexColor значение Interpolants.VertexColor
321   Ветка препроцессора — #else
322     Записывает в Result.VertexColor значение 0
325 Ветка препроцессора — #if NEEDS_PARTICLE_COLOR
326   Записывает в Result.Particle.Color значение Interpolants.ParticleColor
329 Ветка препроцессора — #if USE_DYNAMIC_PARAMETERS
330   Записывает в Result.Particle.DynamicParameter значение Interpolants.DynamicParameter
331   Ветка препроцессора — #else
332     Записывает в Result.Particle.DynamicParameter значение float4(1,1,1,1)
335 Ветка препроцессора — #if USE_PARTICLE_POSITION
336   Записывает в Result.Particle.TranslatedWorldPositionAndSize.xyz значение Interpolants.ParticleTranslatedWorldPosition.xyz
337   Записывает в Result.Particle.TranslatedWorldPositionAndSize.w значение 1
338   Записывает в Result.Particle.PrevTranslatedWorldPositionAndSize значение Result.Particle.TranslatedWorldPositionAndSize
341 Ветка препроцессора — #if USE_PARTICLE_VELOCITY
342   Записывает в Result.Particle.Velocity значение Interpolants.ParticleVelocity
344 Ветка препроцессора — #if USE_PARTICLE_TIME
345   Записывает в Result.Particle.RelativeTime значение Interpolants.ParticleTime
348 Ветка препроцессора — #if USE_PARTICLE_LOCAL_TO_WORLD
350   Объявляет — FLWCMatrix ParticleToWorld = LWCPromote(transpose(float4x4(Interpolants.ParticleToWorld[0], Interpolants.ParticleToWorld[1], Interpolants.ParticleToWorld[2], float4(0.0f, 0.0f, 0.0f, 1.0f))));
351   Ветка препроцессора — #if NEEDS_PARTICLE_LOCAL_TO_WORLD
352     Записывает в Result.Particle.ParticleToWorld значение DFFromTileOffset(ParticleToWorld)
354   Ветка препроцессора — #if NEEDS_INSTANCE_LOCAL_TO_WORLD_PS
355     Записывает в Result.InstanceLocalToWorld значение DFFromTileOffset(ParticleToWorld)
359 Ветка препроцессора — #if USE_PARTICLE_WORLD_TO_LOCAL
361   Объявляет — FLWCInverseMatrix WorldToParticle = LWCPromoteInverse(transpose(float4x4(Interpolants.WorldToParticle[0], Interpolants.WorldToParticle[1], Interpolants.WorldToParticle[2], float4(0.0f, 0.0f, 0.0f, 1.0f))));
362   Ветка препроцессора — #if NEEDS_PARTICLE_WORLD_TO_LOCAL
363     Записывает в Result.Particle.WorldToParticle значение DFFromTileOffset(WorldToParticle)
365   Ветка препроцессора — #if NEEDS_INSTANCE_WORLD_TO_LOCAL_PS
366     Записывает в Result.InstanceWorldToLocal значение DFFromTileOffset(WorldToParticle)
370 Записывает в Result.Particle.MotionBlurFade значение 1.0f
371 Записывает в Result.TangentToWorld значение AssembleTangentToWorld( TangentToWorld0, TangentToWorld2 )
372 Записывает в Result.TwoSidedSign значение 1
374 Ветка препроцессора — #if USE_WORLDVERTEXNORMAL_CENTER_INTERPOLATION
375   Записывает в Result.WorldVertexNormal_Center значение Interpolants.TangentToWorld2_Center.xyz
378 Возвращает Result
```

<a id="sym-924779"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Shaders/Private/MeshParticleVertexFactory.ush, строка 381 · prototype

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

[Разбор связанной реализации](symbols-0925.md#sym-924794)

<a id="sym-924780"></a>

## VertexFactoryGetInstanceSpacePosition

Shaders/Private/MeshParticleVertexFactory.ush, строка 382 · prototype

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

[Разбор связанной реализации](symbols-0925.md#sym-924787)

<a id="sym-924781"></a>

## GetMaterialVertexParameters

Shaders/Private/MeshParticleVertexFactory.ush, строка 385 · function

```
FMaterialVertexParameters GetMaterialVertexParameters(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 WorldPosition,float3x3 TangentToLocal,bool bIsPreviousFrame=false)
```

AST · строки 385–451

```
392 Объявляет — FMaterialVertexParameters Result = MakeInitializedMaterialVertexParameters();
393 Записывает в Result.SceneData значение Intermediates.SceneData
395 Записывает в Result.WorldPosition значение WorldPosition
396 Если (bIsPreviousFrame)
398   Записывает в Result.PositionInstanceSpace значение VertexFactoryGetPreviousInstanceSpacePosition(Input, Intermediates)
400 Иначе
402   Записывает в Result.PositionInstanceSpace значение VertexFactoryGetInstanceSpacePosition(Input, Intermediates)
404 Записывает в Result.PositionPrimitiveSpace значение Result.PositionInstanceSpace
406 Записывает в Result.VertexColor значение Intermediates.VertexColor
407 Записывает в Result.PreSkinnedPosition значение Input.Position.xyz
408 Записывает в Result.PreSkinnedNormal значение TangentBias(Input.TangentZ.xyz)
410 Записывает в Result.Particle.TranslatedWorldPositionAndSize.xyz значение Intermediates.ParticleTranslatedWorldPosition.xyz
411 Записывает в Result.Particle.TranslatedWorldPositionAndSize.w значение 1
412 Записывает в Result.Particle.PrevTranslatedWorldPositionAndSize значение Result.Particle.TranslatedWorldPositionAndSize
413 Записывает в Result.Particle.Velocity значение Intermediates.ParticleVelocity
414 Записывает в Result.Particle.RelativeTime значение Intermediates.RelativeTime
416 Ветка препроцессора — #if USE_DYNAMIC_PARAMETERS
417   Записывает в Result.Particle.DynamicParameter значение Intermediates.DynamicParameter
420 Объявляет — FLWCMatrix ParticleTransform = GetParticleTransform(Input);
421 Записывает в Result.InstanceLocalToWorld значение DFFromTileOffset(ParticleTransform)
422 Записывает в Result.InstanceWorldToLocal значение DFFromTileOffset(GetParticleInverseTransform(Input))
424 Записывает в Result.Particle.Color значение Intermediates.ParticleColor
425 Записывает в Result.Particle.ParticleToWorld значение Result.InstanceLocalToWorld
426 Записывает в Result.Particle.WorldToParticle значение Result.InstanceWorldToLocal
428 Записывает в Result.TangentToWorld значение mul(TangentToLocal, LWCToFloat3x3(ParticleTransform))
430 Ветка препроцессора — #if USE_PREVIOUS_TRANSFORM
431   Записывает в Result.PrevFrameLocalToWorld значение DFFromTileOffset(GetParticlePrevTransform(Input))
432   Ветка препроцессора — #else
433     Записывает в Result.PrevFrameLocalToWorld значение Result.InstanceLocalToWorld
436 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX
437   Цикл — for(int CoordinateIndex = 0; CoordinateIndex < NUM_MATERIAL_TEXCOORDS_VERTEX; CoordinateIndex++)
439     Записывает в Result.TexCoords[CoordinateIndex] значение Intermediates.TexCoords[CoordinateIndex]
443 Записывает в Result.LWCData значение MakeMaterialLWCData(Result)
445 Ветка препроцессора — #if ENABLE_NEW_HLSL_GENERATOR
447   Вызывает EvaluateVertexMaterialAttributes(Result)
450 Возвращает Result
```

<a id="sym-924782"></a>

## CalcWorldPosition

Shaders/Private/MeshParticleVertexFactory.ush, строка 453 · function

```
float4 CalcWorldPosition(FVertexFactoryInput Input)
```

AST · строки 453–458

```
455 Объявляет — FLWCMatrix Transform = GetParticleTransform(Input);
456 Объявляет — float3 WorldPosition = LWCToFloat(LWCAdd(LWCMultiply(Input.Position.xyz, Transform), ResolvedView.TileOffset.PreViewTranslation));
457 Возвращает float4(WorldPosition, Input.Position.w)
```

<a id="sym-924783"></a>

## CalcPrevWorldPosition

Shaders/Private/MeshParticleVertexFactory.ush, строка 460 · function

```
float4 CalcPrevWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST с фрагментами · строки 460–476

```
462 Ветка препроцессора — #if USE_PREVIOUS_TRANSFORM
463   Если (MeshParticleVF.PrevTransformAvailable > 0)
465     Объявляет — FLWCMatrix PrevTransform = GetParticlePrevTransform(Input);
466     Объявляет — float3 PrevWorldPosition = LWCToFloat(LWCAdd(LWCMultiply(Input.Position.xyz, PrevTransform), ResolvedView.TileOffset.PrevPreViewTranslation));
467     Возвращает float4(PrevWorldPosition, Input.Position.w)
469   Фрагмент с неоднозначным синтаксисом — else
472 Объявляет — float4 Position = CalcWorldPosition(Input);
473 Обновляет Position.xyz операцией -= с Intermediates.ParticleVelocity.xyz * Intermediates.ParticleVelocity.w * MeshParticleVF.UseVelocityForMotionBlur
474 Возвращает Position
```

<a id="sym-924784"></a>

## GetVertexFactoryIntermediates

Shaders/Private/MeshParticleVertexFactory.ush, строка 478 · function

```
FVertexFactoryIntermediates GetVertexFactoryIntermediates(FVertexFactoryInput Input)
```

AST с фрагментами · строки 478–542

```
480 Объявляет — FVertexFactoryIntermediates Intermediates = (FVertexFactoryIntermediates)0;
481 Записывает в Intermediates.SceneData значение VF_GPUSCENE_GET_INTERMEDIATES(Input)
483 Записывает в Intermediates.VertexColor значение Input.VertexColor
483 Операция — FCOLOR_COMPONENT_SWIZZLE
486 Объявляет — FLWCMatrix LocalToWorldMat = GetParticleTransform(Input);
488 Записывает в Intermediates.ParticleToWorld значение LocalToWorldMat
489 Записывает в Intermediates.WorldToParticle значение GetParticleInverseTransform(Input)
491 Объявляет — FLWCVector3 ParticleWorldPosition = LWCGetOrigin(LocalToWorldMat);
492 Записывает в Intermediates.ParticleTranslatedWorldPosition значение LWCToFloat(LWCAdd(ParticleWorldPosition, ResolvedView.TileOffset.PreViewTranslation))
494 Ветка препроцессора — #if PARTICLE_MESH_INSTANCED
495   Записывает в Intermediates.ParticleColor значение Input.ParticleColor
496   Ветка препроцессора — #else
497     Записывает в Intermediates.ParticleColor значение ParticleColor
500 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX
501   Записывает в Intermediates.TexCoords[0] значение Input.TexCoords0
502   Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 1
503     Записывает в Intermediates.TexCoords[1] значение Input.TexCoords1
505   Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 2
506     Записывает в Intermediates.TexCoords[2] значение Input.TexCoords2
508   Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 3
509     Записывает в Intermediates.TexCoords[3] значение Input.TexCoords3
513 Ветка препроцессора — #if USE_PARTICLE_SUBUVS
514   Ветка препроцессора — #if PARTICLE_MESH_INSTANCED
515     Записывает в Intermediates.SubUVCoords.xy значение (float2( Input.SubUVParams.x, Input.SubUVParams.y ) + Input.TexCoords0.xy) * MeshParticleVF.SubImageSize.xy
516     Записывает в Intermediates.SubUVCoords.zw значение (float2( Input.SubUVParams.z, Input.SubUVParams.w ) + Input.TexCoords0.xy) * MeshParticleVF.SubImageSize.xy
517     Записывает в Intermediates.SubUVLerp значение Input.SubUVLerpAndRelTime.x
518     Ветка препроцессора — #else
519       Записывает в Intermediates.SubUVCoords.xy значение (float2( SubUVParams.x, SubUVParams.y ) + Input.TexCoords0.xy) * MeshParticleVF.SubImageSize.xy
520       Записывает в Intermediates.SubUVCoords.zw значение (float2( SubUVParams.z, SubUVParams.w ) + Input.TexCoords0.xy) * MeshParticleVF.SubImageSize.xy
521       Записывает в Intermediates.SubUVLerp значение SubUVLerp.x
525 Ветка препроцессора — #if USE_DYNAMIC_PARAMETERS
526   Ветка препроцессора — #if PARTICLE_MESH_INSTANCED
527     Записывает в Intermediates.DynamicParameter значение Input.DynamicParameter
528     Ветка препроцессора — #else
529       Записывает в Intermediates.DynamicParameter значение DynamicParameter
533 Ветка препроцессора — #if PARTICLE_MESH_INSTANCED
534   Записывает в Intermediates.ParticleVelocity значение Input.ParticleVelocity
535   Записывает в Intermediates.RelativeTime значение Input.SubUVLerpAndRelTime.y
536   Ветка препроцессора — #else
537     Записывает в Intermediates.ParticleVelocity значение ParticleDirection
538     Записывает в Intermediates.RelativeTime значение RelativeTime
541 Возвращает Intermediates
```

<a id="sym-924785"></a>

## VertexFactoryGetTangentToLocal

Shaders/Private/MeshParticleVertexFactory.ush, строка 551 · function

```
float3x3 VertexFactoryGetTangentToLocal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 551–571

```
553 Объявляет — float3x3 Result=0;
554 Объявляет — float3 TangentX = TangentBias(Input.TangentX);
555 Объявляет — float4 TangentZ = TangentBias(Input.TangentZ);
558 Записывает в Result[0] значение TangentX
560 Записывает в Result[2] значение TangentZ.xyz
564 Записывает в Result[1] значение cross(Result[2], Result[0]) * TangentZ.w
568 Записывает в Result[0] значение cross(Result[1], Result[2]) * TangentZ.w
570 Возвращает Result
```

<a id="sym-924786"></a>

## VertexFactoryGetWorldPosition

Shaders/Private/MeshParticleVertexFactory.ush, строка 574 · function

```
float4 VertexFactoryGetWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Возвращает результат CalcWorldPosition с аргументами Input. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 574–577

```
576 Возвращает CalcWorldPosition(Input)
```

<a id="sym-924787"></a>

## VertexFactoryGetInstanceSpacePosition

Shaders/Private/MeshParticleVertexFactory.ush, строка 579 · function

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 579–582

```
581 Возвращает Input.Position.xyz
```

<a id="sym-924788"></a>

## VertexFactoryGetWorldNormal

Shaders/Private/MeshParticleVertexFactory.ush, строка 584 · function

```
float3 VertexFactoryGetWorldNormal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Возвращает результат TangentBias с аргументами Input.TangentZ.xyz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 584–587

```
586 Возвращает TangentBias(Input.TangentZ.xyz)
```

<a id="sym-924789"></a>

## VertexFactoryGetRasterizedWorldPosition

Shaders/Private/MeshParticleVertexFactory.ush, строка 589 · function

```
float4 VertexFactoryGetRasterizedWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float4 InWorldPosition)
```

AST · строки 589–592

```
591 Возвращает InWorldPosition
```

<a id="sym-924790"></a>

## VertexFactoryGetPositionForVertexLighting

Shaders/Private/MeshParticleVertexFactory.ush, строка 594 · function

```
float3 VertexFactoryGetPositionForVertexLighting(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 TranslatedWorldPosition)
```

AST · строки 594–597

```
596 Возвращает TranslatedWorldPosition
```

<a id="sym-924791"></a>

## CalcTangentToWorld

Shaders/Private/MeshParticleVertexFactory.ush, строка 599 · function

```
void CalcTangentToWorld(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,out float3 TangentToWorld0,out float4 TangentToWorld2)
```

AST · строки 599–609

```
601 Объявляет — float3x3 TangentToLocal = VertexFactoryGetTangentToLocal(Input, Intermediates);
603 Объявляет — FLWCMatrix Transform = GetParticleTransform(Input);
604 Объявляет — float3x3 TangentToWorld = mul(TangentToLocal, LWCToFloat3x3(Transform));
607 Записывает в TangentToWorld0 значение normalize(TangentToWorld[0])
608 Записывает в TangentToWorld2 значение float4(normalize(TangentToWorld[2]), TangentBias(Input.TangentZ.w) * GetPrimitive_DeterminantSign_FromFlags(Primitive.Flags))
```

<a id="sym-924792"></a>

## VertexFactoryGetInterpolantsVSToPS

Shaders/Private/MeshParticleVertexFactory.ush, строка 611 · function

```
FVertexFactoryInterpolantsVSToPS VertexFactoryGetInterpolantsVSToPS(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FMaterialVertexParameters VertexParameters)
```

AST с фрагментами · строки 611–694

```
613 Объявляет — FVertexFactoryInterpolantsVSToPS Interpolants;
615 Ветка препроцессора — #if USE_PARTICLE_SUBUVS
616   Записывает в Interpolants.SubUV0AndTexCoord0.xy значение Intermediates.SubUVCoords.xy
617   Записывает в Interpolants.SubUV1AndLerp.xy значение Intermediates.SubUVCoords.zw
618   Записывает в Interpolants.SubUV1AndLerp.zw значение Intermediates.SubUVLerp.xx
620   Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS
621     Объявляет — float2 CustomizedUVs[NUM_MATERIAL_TEXCOORDS];
622     Вызывает GetMaterialCustomizedUVs(VertexParameters, CustomizedUVs)
623     Записывает в Interpolants.SubUV0AndTexCoord0.zw значение CustomizedUVs[0]
624     Ветка препроцессора — #else
625       Записывает в Interpolants.SubUV0AndTexCoord0.zw значение 0
627   Ветка препроцессора — #elif NUM_TEX_COORD_INTERPOLATORS
629     Записывает в Interpolants.TexCoords[(NUM_TEX_COORD_INTERPOLATORS + 1) / 2 - 1] значение 0
631     Объявляет — float2 CustomizedUVs[NUM_TEX_COORD_INTERPOLATORS];
632     Вызывает GetMaterialCustomizedUVs(VertexParameters, CustomizedUVs)
633     Вызывает GetCustomInterpolators(VertexParameters, CustomizedUVs)
635     Объявляет — UNROLL for (int CoordinateIndex = 0;
636     Операция — CoordinateIndex < NUM_TEX_COORD_INTERPOLATORS / 2
636     Фрагмент с неоднозначным синтаксисом — ++CoordinateIndex)
640     Записывает в Interpolants.TexCoords[CoordinateIndex].xy значение CustomizedUVs[CoordinateIndex * 2]
641     Записывает в Interpolants.TexCoords[CoordinateIndex].wz значение CustomizedUVs[CoordinateIndex * 2 + 1]
643     Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS & 1
644       Записывает в Interpolants.TexCoords[NUM_TEX_COORD_INTERPOLATORS / 2].xy значение CustomizedUVs[NUM_TEX_COORD_INTERPOLATORS - 1]
649 Записывает в Interpolants.TangentToWorld0.w значение 0
650 Вызывает CalcTangentToWorld(Input, Intermediates, Interpolants.TangentToWorld0.xyz, Interpolants.TangentToWorld2)
651 Ветка препроцессора — #if USE_WORLDVERTEXNORMAL_CENTER_INTERPOLATION
652   Записывает в Interpolants.TangentToWorld2_Center значение Interpolants.TangentToWorld2
655 Ветка препроцессора — #if INTERPOLATE_VERTEX_COLOR
656   Записывает в Interpolants.VertexColor значение Intermediates.VertexColor
659 Ветка препроцессора — #if NEEDS_PARTICLE_COLOR
660   Записывает в Interpolants.ParticleColor значение Intermediates.ParticleColor
663 Ветка препроцессора — #if USE_DYNAMIC_PARAMETERS
664   Записывает в Interpolants.DynamicParameter значение Intermediates.DynamicParameter
667 Ветка препроцессора — #if USE_PARTICLE_POSITION
668   Записывает в Interpolants.ParticleTranslatedWorldPosition значение Intermediates.ParticleTranslatedWorldPosition
670 Ветка препроцессора — #if USE_PARTICLE_VELOCITY
671   Записывает в Interpolants.ParticleVelocity значение Intermediates.ParticleVelocity
673 Ветка препроцессора — #if USE_PARTICLE_TIME
674   Записывает в Interpolants.ParticleTime значение Intermediates.RelativeTime
677 Ветка препроцессора — #if USE_PARTICLE_LOCAL_TO_WORLD
679   Объявляет — float4x4 ParticleToWorldT = transpose(LWCHackToFloat(Intermediates.ParticleToWorld));
680   Записывает в Interpolants.ParticleToWorld[0] значение ParticleToWorldT[0]
681   Записывает в Interpolants.ParticleToWorld[1] значение ParticleToWorldT[1]
682   Записывает в Interpolants.ParticleToWorld[2] значение ParticleToWorldT[2]
685 Ветка препроцессора — #if USE_PARTICLE_WORLD_TO_LOCAL
687   Объявляет — float4x4 WorldToParticleT = transpose(LWCHackToFloat(Intermediates.WorldToParticle));
688   Записывает в Interpolants.WorldToParticle[0] значение WorldToParticleT[0]
689   Записывает в Interpolants.WorldToParticle[1] значение WorldToParticleT[1]
690   Записывает в Interpolants.WorldToParticle[2] значение WorldToParticleT[2]
693 Возвращает Interpolants
```

<a id="sym-924793"></a>

## VertexFactoryGetPreviousWorldPosition

Shaders/Private/MeshParticleVertexFactory.ush, строка 697 · function

```
float4 VertexFactoryGetPreviousWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Возвращает результат CalcPrevWorldPosition с аргументами Input, Intermediates. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 697–700

```
699 Возвращает CalcPrevWorldPosition(Input, Intermediates)
```

<a id="sym-924794"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Shaders/Private/MeshParticleVertexFactory.ush, строка 703 · function

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 703–706

```
705 Возвращает Input.Position.xyz
```

<a id="sym-924795"></a>

## VertexFactoryGetRayTracingTextureCoordinate

Shaders/Private/MeshParticleVertexFactory.ush, строка 714 · function

```
float2 VertexFactoryGetRayTracingTextureCoordinate(FVertexFactoryRayTracingInterpolants Interpolants)
```

AST · строки 714–721

```
716 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS
717   Возвращает Interpolants.InterpolantsVSToPS.TexCoords[0].xy
718   Ветка препроцессора — #else // #if NUM_MATERIAL_TEXCOORDS
719     Возвращает float2(0,0)
```

<a id="sym-924796"></a>

## VertexFactoryAssignInterpolants

Shaders/Private/MeshParticleVertexFactory.ush, строка 723 · function

```
FVertexFactoryInterpolantsVSToPS VertexFactoryAssignInterpolants(FVertexFactoryRayTracingInterpolants Input)
```

AST · строки 723–726

```
725 Возвращает Input.InterpolantsVSToPS
```

<a id="sym-924797"></a>

## VertexFactoryGetRayTracingInterpolants

Shaders/Private/MeshParticleVertexFactory.ush, строка 728 · function

```
FVertexFactoryRayTracingInterpolants VertexFactoryGetRayTracingInterpolants(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FMaterialVertexParameters VertexParameters)
```

AST · строки 728–733

```
730 Объявляет — FVertexFactoryRayTracingInterpolants Interpolants;
731 Записывает в Interpolants.InterpolantsVSToPS значение VertexFactoryGetInterpolantsVSToPS(Input, Intermediates, VertexParameters)
732 Возвращает Interpolants
```

<a id="sym-924798"></a>

## VertexFactoryInterpolate

Shaders/Private/MeshParticleVertexFactory.ush, строка 735 · function

```
FVertexFactoryRayTracingInterpolants VertexFactoryInterpolate(FVertexFactoryRayTracingInterpolants a,float aInterp,FVertexFactoryRayTracingInterpolants b,float bInterp)
```

AST · строки 735–763

```
737 Объявляет — FVertexFactoryRayTracingInterpolants O;
742 Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TangentToWorld0.xyz)
743 Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TangentToWorld2)
744 Ветка препроцессора — #if INTERPOLATE_VERTEX_COLOR
745   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.VertexColor)
748 Ветка препроцессора — #if NEEDS_PARTICLE_COLOR
749   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.ParticleColor)
752 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
753   Цикл — for (int i = 0; i < (NUM_TEX_COORD_INTERPOLATORS + 1) / 2; ++i)
755     Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TexCoords[i])
758 Ветка препроцессора — #if USE_DYNAMIC_PARAMETERS
759   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.DynamicParameter)
762 Возвращает O
```

<a id="sym-924799"></a>

## VertexFactoryGetTranslatedPrimitiveVolumeBounds

Shaders/Private/MeshParticleVertexFactory.ush, строка 766 · function

```
float4 VertexFactoryGetTranslatedPrimitiveVolumeBounds(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 766–769

```
768 Возвращает 0
```

<a id="sym-924800"></a>

## VertexFactoryGetPrimitiveId

Shaders/Private/MeshParticleVertexFactory.ush, строка 771 · function

```
uint VertexFactoryGetPrimitiveId(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 771–774

```
773 Возвращает 0
```

<a id="sym-924801"></a>

## SampleMiniFont

Shaders/Private/MiniFontCommon.ush, строка 60 · function

```
float SampleMiniFont(int InAsciiCode,uint2 Position)
```

AST · строки 60–65

```
63 Объявляет — const uint TextureCode = clamp(InAsciiCode, 32, 127) - 32;
64 Возвращает MiniFontTexture.Load(int3(TextureCode * NATIVE_CHARACTER_RES + Position.x, Position.y, 0)).r
```

<a id="sym-924802"></a>

## PrintCharacter

Shaders/Private/MiniFontCommon.ush, строка 69 · function

```
void PrintCharacter(int2 PixelPos,inout float3 OutColor,float3 FontColor,inout int2 LeftTop,int CharacterID)
```

AST с фрагментами · строки 69–85

```
71 Объявляет — uint2 Rel = (uint2)(PixelPos - LeftTop);
74 Объявляет — FLATTEN if (Rel.x < (NATIVE_CHARACTER_RES + 1) && Rel.y < (NATIVE_CHARACTER_RES + 1))
76 Записывает в OutColor значение lerp(OutColor, float3(0.0, 0.0, 0.0), SampleMiniFont(CharacterID, Rel - uint2(1, 1)))
79 Объявляет — FLATTEN if (Rel.x < (NATIVE_CHARACTER_RES) && Rel.y < (NATIVE_CHARACTER_RES))
81 Записывает в OutColor значение lerp(OutColor, FontColor, SampleMiniFont(CharacterID, Rel))
84 Обновляет LeftTop.x операцией += с NATIVE_CHARACTER_RES
```

<a id="sym-924803"></a>

## ExtractDigitFromFloat

Shaders/Private/MiniFontCommon.ush, строка 89 · function

```
uint ExtractDigitFromFloat(float Number,float DigitValue)
```

AST · строки 89–93

```
91 Объявляет — uint Temp = (uint)(Number / DigitValue);
92 Возвращает (Temp % 10) + _0_
```

<a id="sym-924804"></a>

## PrintFloat

Shaders/Private/MiniFontCommon.ush, строка 98 · function

```
void PrintFloat(int2 PixelPos,inout float3 OutColor,float3 FontColor,int2 LeftTop,float Number)
```

AST · строки 98–112

```
100 Объявляет — int2 Cursor = LeftTop;
103 Вызывает PrintCharacter(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(Number, 100))
104 Вызывает PrintCharacter(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(Number, 10))
105 Вызывает PrintCharacter(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(Number, 1))
107 Вызывает PrintCharacter(PixelPos, OutColor, FontColor, Cursor, _DOT_)
109 Вызывает PrintCharacter(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(Number, 0.1))
110 Вызывает PrintCharacter(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(Number, 0.01))
111 Вызывает PrintCharacter(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(Number, 0.001))
```

<a id="sym-924805"></a>

## PrintFloatNoFraction

Shaders/Private/MiniFontCommon.ush, строка 117 · function

```
void PrintFloatNoFraction(int2 PixelPos,inout float3 OutColor,float3 FontColor,int2 LeftTop,float Number)
```

AST · строки 117–127

```
119 Объявляет — int2 Cursor = LeftTop;
122 Вызывает PrintCharacter(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(Number, 10000))
123 Вызывает PrintCharacter(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(Number, 1000))
124 Вызывает PrintCharacter(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(Number, 100))
125 Вызывает PrintCharacter(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(Number, 10))
126 Вызывает PrintCharacter(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(Number, 1))
```

<a id="sym-924806"></a>

## PrintFloatNoFractionLarge

Shaders/Private/MiniFontCommon.ush, строка 128 · function

```
void PrintFloatNoFractionLarge(int2 PixelPos,inout float3 OutColor,float3 FontColor,int2 LeftTop,float Number)
```

AST · строки 128–139

```
130 Объявляет — int2 Cursor = LeftTop;
133 Вызывает PrintCharacter(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(Number, 100000))
134 Вызывает PrintCharacter(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(Number, 10000))
135 Вызывает PrintCharacter(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(Number, 1000))
136 Вызывает PrintCharacter(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(Number, 100))
137 Вызывает PrintCharacter(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(Number, 10))
138 Вызывает PrintCharacter(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(Number, 1))
```

<a id="sym-924807"></a>

## PrintFloatNoFraction

Shaders/Private/MiniFontCommon.ush, строка 140 · function

```
void PrintFloatNoFraction(int2 PixelPos,inout float3 OutColor,float3 FontColor,int2 LeftTop,float Number,uint DigitCount)
```

AST · строки 140–154

```
142 Объявляет — int2 Cursor = LeftTop;
144 Объявляет — uint DigitValue = 1;
145 Цикл — for (uint i = 0; i < DigitCount-1; ++i)
147   Обновляет DigitValue операцией *= с 10
149 Цикл — for (uint j = 0; j < DigitCount; ++j)
151   Вызывает PrintCharacter(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(Number, DigitValue))
152   Обновляет DigitValue операцией /= с 10
```

<a id="sym-924808"></a>

## PrintSmallFloat

Shaders/Private/MiniFontCommon.ush, строка 159 · function

```
void PrintSmallFloat(int2 PixelPos,inout float3 OutColor,float3 FontColor,int2 LeftTop,float Number)
```

AST с фрагментами · строки 159–175

```
161 Записывает в Number значение abs(Number) + 0.05
162 Объявляет — int2 Cursor = LeftTop;
165 Объявляет — FLATTEN if (Number >= 10)
168 Вызывает PrintCharacter(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(Number, 10))
170 Вызывает PrintCharacter(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(Number, 1))
172 Вызывает PrintCharacter(PixelPos, OutColor, FontColor, Cursor, _DOT_)
174 Вызывает PrintCharacter(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(Number, 0.1))
```

<a id="sym-924809"></a>

## PrintSmallUint

Shaders/Private/MiniFontCommon.ush, строка 177 · function

```
void PrintSmallUint(int2 PixelPos,inout float3 OutColor,float3 FontColor,int2 LeftTop,uint Number)
```

AST с фрагментами · строки 177–189

```
179 Объявляет — int2 Cursor = LeftTop;
180 Объявляет — float FloatNumber = float(Number) + 0.05;
183 Объявляет — FLATTEN if (Number >= 10)
186 Вызывает PrintCharacter(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(FloatNumber, 10))
188 Вызывает PrintCharacter(PixelPos, OutColor, FontColor, Cursor, ExtractDigitFromFloat(FloatNumber, 1))
```

<a id="sym-924810"></a>

## FrameBufferBlendOp

Shaders/Private/MobileBasePassPixelShader.usf, строка 154 · function

```
half3 FrameBufferBlendOp(half4 Source)
```

AST · строки 154–177

```
156 Объявляет — half4 Dest = half4 (0,0,0,0);
158 Ветка препроцессора — #if MATERIALBLENDING_SOLID
159   Возвращает Source.rgb
160   Ветка препроцессора — #elif MATERIALBLENDING_MASKED
161     Возвращает Source.rgb
164     Ветка препроцессора — #elif MATERIALBLENDING_ALPHACOMPOSITE
165       Возвращает Source.rgb + (Dest.rgb*(1.0 - Source.a))
168       Ветка препроцессора — #elif MATERIALBLENDING_ALPHAHOLDOUT
169         Возвращает (Dest.rgb*(1.0 - Source.a))
170         Ветка препроцессора — #elif MATERIALBLENDING_TRANSLUCENT
171           Возвращает (Source.rgb*Source.a) + (Dest.rgb*(1.0 - Source.a))
172           Ветка препроцессора — #elif MATERIALBLENDING_ADDITIVE
173             Возвращает Source.rgb + Dest.rgb
174             Ветка препроцессора — #elif MATERIALBLENDING_MODULATE
175               Возвращает Source.rgb * Dest.rgb
```

<a id="sym-924811"></a>

## ApplyPixelDepthOffsetForMobileBasePass

Shaders/Private/MobileBasePassPixelShader.usf, строка 191 · function

```
void ApplyPixelDepthOffsetForMobileBasePass(inout FMaterialPixelParameters MaterialParameters,FPixelMaterialInputs PixelMaterialInputs,out float OutDepth)
```

AST · строки 191–194

```
193 Объявляет — float PixelDepthOffset = ApplyPixelDepthOffsetToMaterialParameters(MaterialParameters, PixelMaterialInputs, OutDepth);
```

<a id="sym-924812"></a>

## GetSkyLighting

Shaders/Private/MobileBasePassPixelShader.usf, строка 204 · function

```
void GetSkyLighting(half3 SkyLightColor,half3 WorldNormal,bool bEvaluateBackface,out half3 OutSkyDiffuseLighting,out half3 OutSkySubsurfaceLighting,out half3 OutWaterDiffuseIndirectLuminance)
```

AST · строки 204–227

```
206 Записывает в OutSkyDiffuseLighting значение 0
207 Записывает в OutSkySubsurfaceLighting значение 0
208 Записывает в OutWaterDiffuseIndirectLuminance значение 0
210 Ветка препроцессора — #if ENABLE_SKY_LIGHT
212   Объявляет — half3 SkyDiffuse = GetSkySHDiffuseSimple(WorldNormal);
213   Записывает в OutSkyDiffuseLighting значение SkyDiffuse * SkyLightColor
215   Ветка препроцессора — #if MATERIAL_SHADINGMODEL_SINGLELAYERWATER
216     Обновляет OutWaterDiffuseIndirectLuminance операцией += с OutSkyDiffuseLighting
219   Ветка препроцессора — #if SHADINGMODEL_REQUIRES_BACKFACE_LIGHTING
220     Если (bEvaluateBackface)
222       Записывает в OutSkySubsurfaceLighting значение GetSkySHDiffuseSimple(-WorldNormal) * SkyLightColor
```

<a id="sym-924813"></a>

## GetPrecomputedIndirectLightingAndSkyLight

Shaders/Private/MobileBasePassPixelShader.usf, строка 229 · function

```
void GetPrecomputedIndirectLightingAndSkyLight(VTPageTableResult LightmapVTPageTableResult,FVertexFactoryInterpolantsVSToPS Interpolants,bool bEvaluateBackface,half3 DiffuseDir,half3 SkyLightColor,out half3 OutDiffuseIndirectLighting,out half3 OutSubsurfaceIndirectLighting,out half OutIndirectIrradiance,out half3 OutWaterDiffuseIndirectLuminance)
```

AST · строки 229–300

```
232 Записывает в OutIndirectIrradiance значение 0
233 Записывает в OutDiffuseIndirectLighting значение 0
234 Записывает в OutSubsurfaceIndirectLighting значение 0
237 Ветка препроцессора — #if LQ_TEXTURE_LIGHTMAP
238   Объявляет — float2 LightmapUV0, LightmapUV1;
239   Объявляет — uint LightmapDataIndex;
240   Вызывает GetLightMapCoordinates(Interpolants, LightmapUV0, LightmapUV1, LightmapDataIndex)
242   Вызывает GetLightMapColorLQ(LightmapVTPageTableResult, LightmapUV0, LightmapUV1, LightmapDataIndex, DiffuseDir, bEvaluateBackface, OutDiffuseIndirectLighting, OutSubsurfaceIndirectLighting)
243   Ветка препроцессора — #elif CACHED_POINT_INDIRECT_LIGHTING
244     Ветка препроцессора — #if MATERIALBLENDING_MASKED || MATERIALBLENDING_SOLID
246       Объявляет — FThreeBandSHVectorRGB PointIndirectLighting;
247       Записывает в PointIndirectLighting.R.V0 значение IndirectLightingCache.IndirectLightingSHCoefficients0[0]
248       Записывает в PointIndirectLighting.R.V1 значение IndirectLightingCache.IndirectLightingSHCoefficients1[0]
249       Записывает в PointIndirectLighting.R.V2 значение IndirectLightingCache.IndirectLightingSHCoefficients2[0]
251       Записывает в PointIndirectLighting.G.V0 значение IndirectLightingCache.IndirectLightingSHCoefficients0[1]
252       Записывает в PointIndirectLighting.G.V1 значение IndirectLightingCache.IndirectLightingSHCoefficients1[1]
253       Записывает в PointIndirectLighting.G.V2 значение IndirectLightingCache.IndirectLightingSHCoefficients2[1]
255       Записывает в PointIndirectLighting.B.V0 значение IndirectLightingCache.IndirectLightingSHCoefficients0[2]
256       Записывает в PointIndirectLighting.B.V1 значение IndirectLightingCache.IndirectLightingSHCoefficients1[2]
257       Записывает в PointIndirectLighting.B.V2 значение IndirectLightingCache.IndirectLightingSHCoefficients2[2]
259       Объявляет — FThreeBandSHVector DiffuseTransferSH = CalcDiffuseTransferSH3(DiffuseDir, 1);
262       Обновляет OutDiffuseIndirectLighting операцией += с max(half3(0, 0, 0), DotSH3(PointIndirectLighting, DiffuseTransferSH))
264       Ветка препроцессора — #if SHADINGMODEL_REQUIRES_BACKFACE_LIGHTING
265         Если (bEvaluateBackface)
267           Объявляет — FThreeBandSHVector SubsurfaceTransferSH = CalcDiffuseTransferSH3(-DiffuseDir, 1);
268           Обновляет OutSubsurfaceIndirectLighting операцией += с max(half3(0, 0, 0), DotSH3(PointIndirectLighting, SubsurfaceTransferSH))
271       Ветка препроцессора — #else
275         Обновляет OutDiffuseIndirectLighting операцией += с IndirectLightingCache.IndirectLightingSHSingleCoefficient.rgb
277         Ветка препроцессора — #if SHADINGMODEL_REQUIRES_BACKFACE_LIGHTING
278           Если (bEvaluateBackface)
280             Обновляет OutSubsurfaceIndirectLighting операцией += с IndirectLightingCache.IndirectLightingSHSingleCoefficient.rgb
287 Обновляет OutDiffuseIndirectLighting операцией *= с View.PrecomputedIndirectLightingColorScale
288 Обновляет OutSubsurfaceIndirectLighting операцией *= с View.PrecomputedIndirectLightingColorScale
290 Объявляет — half3 SkyDiffuseLighting;
291 Объявляет — half3 SkySubsurfaceLighting;
292 Вызывает GetSkyLighting(SkyLightColor, DiffuseDir, bEvaluateBackface, SkyDiffuseLighting, SkySubsurfaceLighting, OutWaterDiffuseIndirectLuminance)
294 Обновляет OutDiffuseIndirectLighting операцией += с SkyDiffuseLighting
295 Обновляет OutSubsurfaceIndirectLighting операцией += с SkySubsurfaceLighting
297 Ветка препроцессора — #if LQ_TEXTURE_LIGHTMAP || CACHED_POINT_INDIRECT_LIGHTING
298   Записывает в OutIndirectIrradiance значение Luminance(OutDiffuseIndirectLighting)
```

<a id="sym-924814"></a>

## StereoSetupPS

Shaders/Private/MobileBasePassPixelShader.usf, строка 354 · prototype

```
StereoSetupPS(StereoInput)
```

Вхождение вызова · строки 354–354

```
354 В теле другой функции вызывается StereoSetupPS(StereoInput). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924815"></a>

## VertexFactoryUnpackInterpolants

Shaders/Private/MobileBasePassPixelShader.usf, строка 363 · prototype

```
VertexFactoryUnpackInterpolants(Interpolants,PackedInterpolants)
```

Вхождение вызова · строки 363–363

```
363 В теле другой функции вызывается VertexFactoryUnpackInterpolants(Interpolants, PackedInterpolants). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924816"></a>

## CalcMaterialParametersEx

Shaders/Private/MobileBasePassPixelShader.usf, строка 378 · prototype

```
CalcMaterialParametersEx(MaterialParameters,PixelMaterialInputs,SvPosition,ScreenPosition,bIsFrontFace,WorldPosition,WorldPositionExcludingWPO)
```

Вхождение вызова · строки 378–378

```
378 В теле другой функции вызывается CalcMaterialParametersEx(MaterialParameters, PixelMaterialInputs, SvPosition, ScreenPosition, bIsFrontFace, WorldPosition, WorldPositionExcludingWPO). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924817"></a>

## ApplyPixelDepthOffsetForMobileBasePass

Shaders/Private/MobileBasePassPixelShader.usf, строка 388 · prototype

```
ApplyPixelDepthOffsetForMobileBasePass(MaterialParameters,PixelMaterialInputs,OutDepth)
```

Вхождение вызова · строки 388–388

```
388 В теле другой функции вызывается ApplyPixelDepthOffsetForMobileBasePass(MaterialParameters, PixelMaterialInputs, OutDepth). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924818"></a>

## GetMaterialCoverageAndClipping

Shaders/Private/MobileBasePassPixelShader.usf, строка 393 · prototype

```
GetMaterialCoverageAndClipping(MaterialParameters,PixelMaterialInputs)
```

Употребления имени в той же области · [строка 997](symbols-0919.md#sym-918371) · [строка 4596](symbols-0925.md#sym-924372) · [строка 203](symbols-0929.md#sym-928815)

Комментарий исходника

```
Clip if the blend mode requires it.
```

<a id="sym-924819"></a>

## GetPrimitiveData

Shaders/Private/MobileBasePassPixelShader.usf, строка 459 · prototype

```
SubstratePixelHeader.SetCastContactShadow (.Flags & PRIMITIVE_SCENE_DATA_FLAG_HAS_CAST_CONTACT_SHADOW) GetPrimitiveData(MaterialParameters)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 849](symbols-0925.md#sym-924064) · [строка 859](symbols-0925.md#sym-924066) · [строка 869](symbols-0925.md#sym-924068) · [строка 879](symbols-0925.md#sym-924070)

<a id="sym-924820"></a>

## GetPrimitiveData

Shaders/Private/MobileBasePassPixelShader.usf, строка 460 · prototype

```
SubstratePixelHeader.SetDynamicIndirectShadowCasterRepresentation (.Flags & PRIMITIVE_SCENE_DATA_FLAG_HAS_CAPSULE_REPRESENTATION) GetPrimitiveData(MaterialParameters)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 849](symbols-0925.md#sym-924064) · [строка 859](symbols-0925.md#sym-924066) · [строка 869](symbols-0925.md#sym-924068) · [строка 879](symbols-0925.md#sym-924070)

<a id="sym-924821"></a>

## SetMaterialMode

Shaders/Private/MobileBasePassPixelShader.usf, строка 465 · prototype

```
SubstratePixelHeader. SetMaterialMode(HEADER_MATERIALMODE_SLWATER)
```

Реализация для этой записи пока не установлена.

<a id="sym-924822"></a>

## SubstrateSanitizeBSDF

Shaders/Private/MobileBasePassPixelShader.usf, строка 469 · prototype

```
SubstratePixelHeader.SubstrateTree.BSDFs[0]. SubstrateSanitizeBSDF()
```

Комментарий исходника

```
Override GBuffer data with Substrate SLW water BSDF to run forward shadfing code.
SUBSTRATE_TODO: run the shading through a Substrate path? (by adding a special BSDF?)
```

<a id="sym-924823"></a>

## ApplyDBufferData

Shaders/Private/MobileBasePassPixelShader.usf, строка 498 · prototype

```
ApplyDBufferData(SubstrateBufferData,SubstratePixelHeader,SubstrateData)
```

Вхождение вызова · строки 498–498

```
498 В теле другой функции вызывается ApplyDBufferData(SubstrateBufferData, SubstratePixelHeader, SubstrateData). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924824"></a>

## GetLightMapCoordinates

Shaders/Private/MobileBasePassPixelShader.usf, строка 612 · prototype

```
GetLightMapCoordinates(Interpolants,LightmapUV0,LightmapUV1,LightmapDataIndex)
```

Вхождение вызова · строки 612–612

```
612 В теле другой функции вызывается GetLightMapCoordinates(Interpolants, LightmapUV0, LightmapUV1, LightmapDataIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924825"></a>

## SetHasPrecShadowMask

Shaders/Private/MobileBasePassPixelShader.usf, строка 637 · prototype

```
SubstratePixelHeader. SetHasPrecShadowMask(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-924826"></a>

## SetZeroPrecShadowMask

Shaders/Private/MobileBasePassPixelShader.usf, строка 638 · prototype

```
SubstratePixelHeader. SetZeroPrecShadowMask(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-924827"></a>

## MobileEncodeGBuffer

Shaders/Private/MobileBasePassPixelShader.usf, строка 877 · prototype

```
MobileEncodeGBuffer(GBuffer,OutGBufferA,OutGBufferB,OutGBufferC,OutGBufferD)
```

Вхождение вызова · строки 877–877

```
877 В теле другой функции вызывается MobileEncodeGBuffer(GBuffer, OutGBufferA, OutGBufferB, OutGBufferC, OutGBufferD). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924828"></a>

## MobileEncodeGBuffer

Shaders/Private/MobileBasePassPixelShader.usf, строка 1063 · prototype

```
MobileEncodeGBuffer(GBuffer,OutGBufferA,OutGBufferB,OutGBufferC,OutGBufferD)
```

Вхождение вызова · строки 1063–1063

```
1063 В теле другой функции вызывается MobileEncodeGBuffer(GBuffer, OutGBufferA, OutGBufferB, OutGBufferC, OutGBufferD). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924829"></a>

## Main

Shaders/Private/MobileBasePassVertexShader.usf, строка 39 · function

```
void Main(FVertexFactoryInput Input,out FMobileShadingBasePassVSOutput Output)
```

AST с фрагментами · строки 39–145

```
44 Вызывает StereoSetupVF(Input, Output.StereoOutput)
45 Объявляет — const uint EyeIndex = GetEyeIndexFromVF(Input);
47 Ветка препроцессора — #if PACK_INTERPOLANTS
48   Объявляет — float4 PackedInterps[NUM_VF_PACKED_INTERPOLANTS];
49   Объявляет — UNROLL for(int i = 0;
50   Операция — i < NUM_VF_PACKED_INTERPOLANTS
50   Фрагмент с неоднозначным синтаксисом — ++i)
52   Записывает в PackedInterps[i] значение 0
56 Объявляет — FVertexFactoryIntermediates VFIntermediates = GetVertexFactoryIntermediates(Input);
57 Объявляет — float4 WorldPositionExcludingWPO = VertexFactoryGetWorldPosition(Input, VFIntermediates);
58 Объявляет — float4 WorldPosition = WorldPositionExcludingWPO;
60 Объявляет — half3x3 TangentToLocal = VertexFactoryGetTangentToLocal(Input, VFIntermediates);
61 Объявляет — FMaterialVertexParameters VertexParameters = GetMaterialVertexParameters(Input, VFIntermediates, WorldPosition.xyz, TangentToLocal);
63 Объявляет — float3 WorldPositionOffset = GetMaterialWorldPositionOffset(VertexParameters);
65 Обновляет WorldPosition.xyz операцией += с WorldPositionOffset
67 Вызывает ApplyMaterialFirstPersonTransform(VertexParameters, WorldPosition.xyz)
69 Объявляет — float4 RasterizedWorldPosition = VertexFactoryGetRasterizedWorldPosition(Input, VFIntermediates, WorldPosition);
70 Записывает в Output.Position значение INVARIANT(mul(RasterizedWorldPosition, ResolvedView.TranslatedWorldToClip))
71 Записывает в Output.BasePassInterpolants.PixelPosition значение WorldPosition
73 Ветка препроцессора — #if USE_WORLD_POSITION_EXCLUDING_SHADER_OFFSETS
74   Записывает в Output.BasePassInterpolants.PixelPositionExcludingWPO значение WorldPositionExcludingWPO.xyz
77 Ветка препроцессора — #if USE_GLOBAL_CLIP_PLANE
78   Записывает в Output.BasePassInterpolants.OutClipDistance значение dot(ResolvedView.GlobalClippingPlane, float4(WorldPosition.xyz, 1))
81 Ветка препроцессора — #if USE_VERTEX_FOG
83   Объявляет — half4 VertexFog = float4(0, 0, 0, 1);
84   Если (ResolvedView.RealTimeReflectionCapture == 0.0f)
88     Объявляет — float3 WorldPositionRelativeToCamera = WorldPosition.xyz - ResolvedView.TranslatedWorldCameraOrigin;
89     Если (MATERIAL_IS_SKY)
92       Записывает в WorldPositionRelativeToCamera значение normalize(WorldPosition.xyz - ResolvedView.TranslatedWorldCameraOrigin) * ConvertFromDeviceZ(max(1.0e-38, FarDepthValue))
95     Записывает в VertexFog значение CalculateHeightFog(WorldPositionRelativeToCamera, EyeIndex, ResolvedView)
98   Ветка препроцессора — #if PROJECT_SUPPORT_SKY_ATMOSPHERE && MATERIAL_IS_SKY==0 // Do not apply aerial perpsective on sky materials
99     Если (ResolvedView.SkyAtmosphereApplyCameraAerialPerspectiveVolume > 0.0f)
102       Записывает в VertexFog значение GetAerialPerspectiveLuminanceTransmittanceWithFogOver( ResolvedView.RealTimeReflectionCapture, ResolvedView.SkyAtmosphereCameraAerialPerspectiveVolumeSizeAndInvSize, Output.Position, (WorldPosition.xyz - ResolvedView.TranslatedWorldCameraOrigin) * CM_TO_SKY_UNIT, View.CameraAerialPerspectiveVolume, View.CameraAerialPerspectiveVolumeSampler, ResolvedView.SkyAtmosphereCameraAerialPerspectiveVolumeDepthResolutionInv, ResolvedView.SkyAtmosphereCameraAerialPerspectiveVolumeDepthResolution, ResolvedView.SkyAtmosphereAerialPerspectiveStartDepthKm, ResolvedView.SkyAtmosphereCameraAerialPerspectiveVolumeDepthSliceLengthKm, ResolvedView.SkyAtmosphereCameraAerialPerspectiveVolumeDepthSliceLengthKmInv, ResolvedView.OneOverPreExposure, VertexFog)
116   Ветка препроцессора — #if LOCAL_FOG_VOLUME_ON_TRANSLUCENT
117     Объявляет — float4 VertexClipSpacePosition = mul(float4(WorldPosition.xyz, 1), ResolvedView.TranslatedWorldToClip);
118     Объявляет — float2 SvPosition = (VertexClipSpacePosition.xy / VertexClipSpacePosition.w * float2(.5f, -.5f) + .5f) * ResolvedView.ViewSizeAndInvSize.xy;
119     Объявляет — uint2 TilePos = clamp(uint2(SvPosition.xy / float(LFVTilePixelSize)), uint2(0, 0), LFVTileDataResolution - 1);
120     Объявляет — const bool bPlatformSupportsVolumetricFogOntranslucent = false;
121     Объявляет — float4 LFVContribution = GetLFVContribution(ResolvedView, TilePos, WorldPosition.xyz, bPlatformSupportsVolumetricFogOntranslucent);
122     Записывает в VertexFog значение float4(LFVContribution.rgb + VertexFog.rgb * LFVContribution.a, LFVContribution.a * VertexFog.a)
125   Ветка препроцессора — #if PACK_INTERPOLANTS
126     Записывает в PackedInterps[0] значение VertexFog
127     Ветка препроцессора — #else
128       Записывает в Output.BasePassInterpolants.VertexFog значение VertexFog
132 Ветка препроцессора — #if LANDSCAPE_BUG_WORKAROUND
133   Записывает в Output.BasePassInterpolants.DummyInterp значение 0
138 Записывает в Output.FactoryInterpolants значение VertexFactoryGetInterpolants(Input, VFIntermediates, VertexParameters)
140 Записывает в Output.BasePassInterpolants.PixelPosition.w значение Output.Position.w
142 Ветка препроцессора — #if PACK_INTERPOLANTS
143   Вызывает VertexFactoryPackInterpolants(Output.FactoryInterpolants, PackedInterps)
```

<a id="sym-924830"></a>

## ComputeLightFunctionMultiplier

Shaders/Private/MobileDeferredShading.usf, строка 55 · function

```
half ComputeLightFunctionMultiplier(float3 TranslatedWorldPosition)
```

AST · строки 55–74

```
57 Ветка препроцессора — #if USE_LIGHT_FUNCTION
58   Объявляет — float4 LightVector = mul(float4(TranslatedWorldPosition, 1.0), TranslatedWorldToLight);
59   Обновляет LightVector.xyz операцией /= с LightVector.w
61   Объявляет — half3 LightFunction = GetLightFunctionColor(LightVector.xyz, TranslatedWorldPosition);
62   Объявляет — half GreyScale = dot(LightFunction, .3333f);
64   Объявляет — float ViewDistance = length(PrimaryView.TranslatedWorldCameraOrigin - TranslatedWorldPosition);
65   Объявляет — half DistanceFadeAlpha = saturate((LightFunctionParameters2.x - ViewDistance) / (LightFunctionParameters2.x * .2f));
67   Записывает в GreyScale значение lerp(LightFunctionParameters2.y, GreyScale, DistanceFadeAlpha)
69   Записывает в GreyScale значение lerp(LightFunctionParameters2.y, GreyScale, LightFunctionParameters.y)
70   Возвращает GreyScale
71   Ветка препроцессора — #else
72     Возвращает 1.0
```

<a id="sym-924831"></a>

## SkyLightDiffuseMobile

Shaders/Private/MobileDeferredShading.usf, строка 76 · function

```
half3 SkyLightDiffuseMobile(FGBufferData GBuffer,half3 DiffuseColor,half3 V,inout half IndirectIrradiance)
```

AST · строки 76–118

```
78 Объявляет — half3 Lighting = 0;
79 Объявляет — half3 SkyDiffuseLookUpNormal = GBuffer.WorldNormal;
81 Если (GBuffer.ShadingModelID == SHADINGMODELID_TWOSIDED_FOLIAGE)
83   Объявляет — half3 SubsurfaceLookup = GetSkySHDiffuseSimple(-GBuffer.WorldNormal) * View.SkyLightColor.rgb;
84   Объявляет — half3 SubsurfaceColor = ExtractSubsurfaceColor(GBuffer);
85   Обновляет Lighting операцией += с SubsurfaceLookup * SubsurfaceColor
88 Если (GBuffer.ShadingModelID == SHADINGMODELID_SUBSURFACE || GBuffer.ShadingModelID == SHADINGMODELID_PREINTEGRATED_SKIN)
90   Объявляет — half3 SubsurfaceColor = ExtractSubsurfaceColor(GBuffer);
92   Обновляет DiffuseColor операцией += с SubsurfaceColor
95 Если (GBuffer.ShadingModelID == SHADINGMODELID_HAIR)
97   Объявляет — const half3 N = GBuffer.WorldNormal;
98   Записывает в DiffuseColor значение EvaluateEnvHair(GBuffer, V, N, SkyDiffuseLookUpNormal)
101 Если (GBuffer.ShadingModelID == SHADINGMODELID_CLOTH)
103   Объявляет — half3 ClothFuzz = ExtractSubsurfaceColor(GBuffer);
104   Обновляет DiffuseColor операцией += с ClothFuzz * GBuffer.CustomData.a
108 Объявляет — half3 DiffuseLookup = GetSkySHDiffuseSimple(SkyDiffuseLookUpNormal) * View.SkyLightColor.rgb;
111 Обновляет Lighting операцией += с DiffuseLookup * DiffuseColor * GBuffer.GBufferAO
113 Ветка препроцессора — #if ALLOW_STATIC_LIGHTING
114   Обновляет IndirectIrradiance операцией += с Luminance(DiffuseLookup)
117 Возвращает Lighting
```

<a id="sym-924832"></a>

## ReflectionEnvironmentSkyLighting

Shaders/Private/MobileDeferredShading.usf, строка 120 · function

```
void ReflectionEnvironmentSkyLighting(FGBufferData GBuffer,half4 SvPosition,half3 CameraVector,float3 TranslatedWorldPosition,half3 ReflectionVector,uint GridIndex,half GatheredAmbientOcclusion,inout FLightAccumulator DirectLighting)
```

AST с фрагментами · строки 120–175

```
130 Объявляет — half IndirectIrradiance = GBuffer.IndirectIrradiance;
133 Объявляет — half DiffuseAlpha = AccumulateReflection(GBuffer , SvPosition , CameraVector , TranslatedWorldPosition , ReflectionVector , IndirectIrradiance , GridIndex , DirectLighting);
143 Ветка препроцессора — #if ENABLE_SKY_LIGHT
144   Объявляет — BRANCH if (DiffuseAlpha > 0.0f)
147   Объявляет — half3 N = GBuffer.WorldNormal;
148   Объявляет — half3 V = -CameraVector;
149   Объявляет — half NoV = saturate(abs(dot(N, V)) + 1e-5);
150   Ветка препроцессора — #if APPLY_SKY_SHADOWING
151     Объявляет — half3 BentNormal = GBuffer.WorldNormal;
152     Объявляет — const float2 BentNormalUV = (SvPosition.xy - View.ViewRectMin.xy) * View.BufferSizeAndInvSize.zw;
153     Записывает в BentNormal значение UpsampleDFAO(BentNormalUV, GBuffer.Depth, GBuffer.WorldNormal)
156   Объявляет — half3 DiffuseColor = GBuffer.DiffuseColor;
157   Объявляет — half3 SpecularColor = GBuffer.SpecularColor;
158   Вызывает RemapClearCoatDiffuseAndSpecularColor(GBuffer, NoV, DiffuseColor, SpecularColor)
159   Ветка препроцессора — #if APPLY_SKY_SHADOWING
161     Объявляет — const float2 BufferUV = SvPosition * View.BufferSizeAndInvSize.zw;
162     Объявляет — float2 ScreenPosition = SvPositionToScreenPosition(SvPosition).xy;
164     Объявляет — half3 SkyLighting = SkyLightDiffuse(GBuffer, GatheredAmbientOcclusion, BufferUV, ScreenPosition, BentNormal, DiffuseColor);
165     Ветка препроцессора — #else
166       Объявляет — half3 SkyLighting = SkyLightDiffuseMobile(GBuffer, DiffuseColor, V, IndirectIrradiance);
169   Обновляет SkyLighting операцией *= с DiffuseAlpha
171   Объявляет — const bool bNeedsSeparateSubsurfaceLightAccumulation = UseSubsurfaceProfile(GBuffer.ShadingModelID);
172   Вызывает LightAccumulator_Add(DirectLighting, SkyLighting, SkyLighting, 1.0f, bNeedsSeparateSubsurfaceLightAccumulation)
```

<a id="sym-924833"></a>

## AccumulateDirectionalLighting

Shaders/Private/MobileDeferredShading.usf, строка 227 · prototype

```
AccumulateDirectionalLighting(GBuffer,TranslatedWorldPosition,CameraVector,ScreenPosition,DynamicShadowFactors,Dither,DirectionalLightShadow,DirectLighting)
```

Вхождение вызова · строки 227–227

```
227 В теле другой функции вызывается AccumulateDirectionalLighting(GBuffer, TranslatedWorldPosition, CameraVector, ScreenPosition, DynamicShadowFactors, Dither, DirectionalLightShadow, DirectLighting). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924834"></a>

## ReflectionEnvironmentSkyLighting

Shaders/Private/MobileDeferredShading.usf, строка 244 · prototype

```
ReflectionEnvironmentSkyLighting(GBuffer,SvPosition,CameraVector,TranslatedWorldPosition,ReflectionVector,GridIndex,GatheredAmbientOcclusion,DirectLighting)
```

Комментарий исходника

```
If we have a single directional light, apply relfection and sky contrubution here
```

<a id="sym-924835"></a>

## InitDeferredLightFromLightParameters

Shaders/Private/MobileDeferredShading.usf, строка 271 · function

```
FDeferredLightData InitDeferredLightFromLightParameters(FLightShaderParameters In,uint InLightType)
```

AST · строки 271–310

```
273 Объявляет — FDeferredLightData Out = (FDeferredLightData)0;
274 Записывает в Out.TranslatedWorldPosition значение In.TranslatedWorldPosition
275 Записывает в Out.InvRadius значение In.InvRadius
276 Записывает в Out.Color значение In.Color
277 Записывает в Out.FalloffExponent значение In.FalloffExponent
278 Записывает в Out.Direction значение In.Direction
279 Записывает в Out.Tangent значение In.Tangent
280 Записывает в Out.SpotAngles значение In.SpotAngles
281 Записывает в Out.SpecularScale значение In.SpecularScale
282 Записывает в Out.DiffuseScale значение In.DiffuseScale
283 Записывает в Out.SourceRadius значение In.SourceRadius
284 Записывает в Out.SoftSourceRadius значение In.SoftSourceRadius
285 Записывает в Out.SourceLength значение In.SourceLength
287 Записывает в Out.RectLightData.BarnCosAngle значение In.RectLightBarnCosAngle
288 Записывает в Out.RectLightData.BarnLength значение In.RectLightBarnLength
289 Записывает в Out.RectLightData.AtlasData.AtlasUVOffset значение In.RectLightAtlasUVOffset
290 Записывает в Out.RectLightData.AtlasData.AtlasUVScale значение In.RectLightAtlasUVScale
291 Записывает в Out.RectLightData.AtlasData.AtlasMaxLevel значение In.RectLightAtlasMaxLevel
293 Записывает в Out.IESAtlasIndex значение In.IESAtlasIndex
294 Записывает в Out.LightFunctionAtlasLightIndex значение In.LightFunctionAtlasLightIndex
295 Записывает в Out.bAffectsTranslucentLighting значение In.bAffectsTranslucentLighting
297 Записывает в Out.bInverseSquared значение In.FalloffExponent == 0
298 Записывает в Out.bRadialLight значение true
299 Записывает в Out.bSpotLight значение InLightType == LIGHT_TYPE_SPOT
300 Записывает в Out.bRectLight значение InLightType == LIGHT_TYPE_RECT
301 Записывает в Out.HairTransmittance значение InitHairTransmittanceData()
302 Записывает в Out.ShadowedBits значение ShadowedBits
304 Вызывает MobileOverrideDeferredLightParameters(Out)
306 Ветка препроцессора — #if SUPPORT_SPOTLIGHTS_SHADOW
307   Записывает в Out.ShadowMapChannelMask значение 1.f
309 Возвращает Out
```

<a id="sym-924836"></a>

## ReflectionEnvironmentSkyLighting

Shaders/Private/MobileDeferredShading.usf, строка 467 · prototype

```
ReflectionEnvironmentSkyLighting(GBuffer,SvPosition,CameraVector,TranslatedWorldPosition,ReflectionVector,GridIndex,GatheredAmbientOcclusion,DirectLighting)
```

Вхождение вызова · строки 467–467

```
467 В теле другой функции вызывается ReflectionEnvironmentSkyLighting(GBuffer, SvPosition, CameraVector, TranslatedWorldPosition, ReflectionVector, GridIndex, GatheredAmbientOcclusion, DirectLighting). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924837"></a>

## StereoSetupVS

Shaders/Private/MobileFog.usf, строка 35 · prototype

```
StereoSetupVS(StereoInput,StereoOutput)
```

Вхождение вызова · строки 35–35

```
35 В теле другой функции вызывается StereoSetupVS(StereoInput, StereoOutput). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924838"></a>

## StereoSetupPS

Shaders/Private/MobileFog.usf, строка 53 · prototype

```
StereoSetupPS(StereoInput)
```

Вхождение вызова · строки 53–53

```
53 В теле другой функции вызывается StereoSetupPS(StereoInput). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924839"></a>

## D_GGX_Mobile

Shaders/Private/MobileGGX.ush, строка 25 · function

```
half D_GGX_Mobile(half Roughness,float NoH)
```

AST · строки 25–35

```
28 Объявляет — float OneMinusNoHSqr = 1.0 - NoH * NoH;
29 Объявляет — half a = Roughness * Roughness;
30 Объявляет — half n = NoH * a;
31 Объявляет — half p = a / (OneMinusNoHSqr + n * n);
32 Объявляет — half d = (1.0 / PI) * p * p;
34 Возвращает min(d, 2048.0)
```

<a id="sym-924840"></a>

## SafeGetOutColor

Shaders/Private/MobileLightingCommon.ush, строка 67 · function

```
half3 SafeGetOutColor(half3 OutColor)
```

AST · строки 67–75

```
73 Записывает в OutColor значение min(OutColor, Max111110BitsFloat3 * 0.5f)
74 Возвращает OutColor
```

<a id="sym-924841"></a>

## LightAccumulator_Add

Shaders/Private/MobileLightingCommon.ush, строка 77 · function

```
FLightAccumulator LightAccumulator_Add(FLightAccumulator A,FLightAccumulator B)
```

AST · строки 77–87

```
79 Объявляет — FLightAccumulator Sum = (FLightAccumulator)0;
80 Записывает в Sum.TotalLight значение A.TotalLight + B.TotalLight
81 Записывает в Sum.ScatterableLightLuma значение A.ScatterableLightLuma + B.ScatterableLightLuma
82 Записывает в Sum.ScatterableLight значение A.ScatterableLight + B.ScatterableLight
83 Записывает в Sum.EstimatedCost значение A.EstimatedCost + B.EstimatedCost
84 Записывает в Sum.TotalLightDiffuse значение A.TotalLightDiffuse + B.TotalLightDiffuse
85 Записывает в Sum.TotalLightSpecular значение A.TotalLightSpecular + B.TotalLightSpecular
86 Возвращает Sum
```

<a id="sym-924842"></a>

## ApplyPrecomputedShadowMask

Shaders/Private/MobileLightingCommon.ush, строка 93 · function

```
half ApplyPrecomputedShadowMask(half ShadowMap,half Shadow)
```

AST · строки 93–100

```
95 Ветка препроцессора — #if ALLOW_STATIC_LIGHTING
96   Возвращает min(ShadowMap, Shadow)
97   Ветка препроцессора — #else
98     Возвращает ShadowMap
```

<a id="sym-924843"></a>

## IsCSMEnabled

Shaders/Private/MobileLightingCommon.ush, строка 106 · function

```
bool IsCSMEnabled()
```

AST · строки 106–113

```
108 Ветка препроцессора — #if MOBILE_USE_CSM_BRANCH
109   Возвращает UseCSM != 0u
110   Ветка препроцессора — #else
111     Возвращает true
```

<a id="sym-924844"></a>

## MobileShadowPCF

Shaders/Private/MobileLightingCommon.ush, строка 115 · function

```
half MobileShadowPCF(float2 ShadowUVs,FPCFSamplerSettings Settings)
```

AST · строки 115–130

```
117 Ветка препроцессора — #if MOBILE_SHADOW_QUALITY == 0
118   Объявляет — half ShadowMap = ManualNoFiltering(ShadowUVs, Settings);
119   Ветка препроцессора — #elif MOBILE_SHADOW_QUALITY == 1
120     Объявляет — half ShadowMap = Manual1x1PCF(ShadowUVs, Settings);
121     Ветка препроцессора — #elif MOBILE_SHADOW_QUALITY == 2
122       Объявляет — half ShadowMap = Manual3x3PCF(ShadowUVs, Settings);
123       Ветка препроцессора — #elif MOBILE_SHADOW_QUALITY == 3
124         Объявляет — half ShadowMap = Manual5x5PCF(ShadowUVs, Settings);
125         Ветка препроцессора — #else
126           Операция — #error Unsupported MOBILE_SHADOW_QUALITY value.
129 Возвращает ShadowMap
```

<a id="sym-924845"></a>

## GetDefaultDirectionalShadowSettings

Shaders/Private/MobileLightingCommon.ush, строка 149 · function

```
FDirectionalShadowSettings GetDefaultDirectionalShadowSettings()
```

AST · строки 149–155

```
151 Объявляет — FDirectionalShadowSettings DirectionalShadowSettings;
152 Записывает в DirectionalShadowSettings.bSubsurface значение false
153 Записывает в DirectionalShadowSettings.DensityMulConstant значение 0.0f
154 Возвращает DirectionalShadowSettings
```

<a id="sym-924846"></a>

## MobileDirectionalLightCSM

Shaders/Private/MobileLightingCommon.ush, строка 157 · function

```
half MobileDirectionalLightCSM(float2 ScreenPosition,float SceneDepth,inout float ShadowPositionZ,FDirectionalShadowSettings DirectionalShadowSettings)
```

AST · строки 157–209

```
159 Объявляет — half ShadowMap = 1;
160 Ветка препроцессора — #if ENABLE_MOBILE_CSM
161   Записывает в ShadowPositionZ значение 0
162   Объявляет — FPCFSamplerSettings Settings;
163   Записывает в Settings.ShadowDepthTexture значение MobileDirectionalLight.DirectionalLightShadowTexture
164   Записывает в Settings.ShadowDepthTextureSampler значение MobileDirectionalLight.DirectionalLightShadowSampler
165   Записывает в Settings.TransitionScale значение MobileDirectionalLight.DirectionalLightDirectionAndShadowTransition.w
166   Записывает в Settings.ShadowBufferSize значение MobileDirectionalLight.DirectionalLightShadowSize
167   Записывает в Settings.bSubsurface значение DirectionalShadowSettings.bSubsurface
168   Записывает в Settings.bTreatMaxDepthUnshadowed значение false
169   Записывает в Settings.ProjectionDepthBiasParameters значение 0
171   Объявляет — float4 Count = float4(SceneDepth.xxxx >= MobileDirectionalLight.DirectionalLightShadowDistances);
172   Объявляет — uint CascadeIndex = uint(Count.x + Count.y + Count.z + Count.w);
174   Если (CascadeIndex < MobileDirectionalLight.DirectionalLightNumCascades)
176     Объявляет — float4 ShadowPosition = float4(0, 0, 0, 0);
177     Ветка препроцессора — #if MOBILE_MULTI_VIEW
178       Записывает в ShadowPosition значение mul(float4(ScreenPosition.x, ScreenPosition.y, SceneDepth, 1), ResolvedView.MobileMultiviewShadowTransform)
179       Записывает в ShadowPosition значение mul(ShadowPosition, MobileDirectionalLight.DirectionalLightScreenToShadow[CascadeIndex])
180       Ветка препроцессора — #else
181         Записывает в ShadowPosition значение mul(float4(ScreenPosition.x, ScreenPosition.y, SceneDepth, 1), MobileDirectionalLight.DirectionalLightScreenToShadow[CascadeIndex])
183     Записывает в ShadowPositionZ значение ShadowPosition.z
186     Если (ShadowPosition.z > 0)
188       Записывает в Settings.DensityMulConstant значение DirectionalShadowSettings.DensityMulConstant * MobileDirectionalLight.DirectionalLightShadowDepthRange[CascadeIndex]
194       Объявляет — float ShadowZ = 1.0f - ShadowPosition.z;
195       Объявляет — float LightSpacePixelDepthForOpaque = min(ShadowZ, 0.99999f);
196       Записывает в Settings.SceneDepth значение LightSpacePixelDepthForOpaque
198       Записывает в ShadowMap значение MobileShadowPCF(ShadowPosition.xy, Settings)
200       Ветка препроцессора — #if FADE_CSM
201         Объявляет — float Fade = saturate(SceneDepth * MobileDirectionalLight.DirectionalLightDistanceFadeMADAndSpecularScale.x + MobileDirectionalLight.DirectionalLightDistanceFadeMADAndSpecularScale.y);
203         Записывает в ShadowMap значение lerp(ShadowMap, 1.0, Fade * Fade)
208 Возвращает ShadowMap
```

<a id="sym-924847"></a>

## GetTranslucencyLightingVector

Shaders/Private/MobileLightingCommon.ush, строка 221 · function

```
FTranslucencyLightingVector GetTranslucencyLightingVector(FDeferredLightData LightData,float3 TranslatedWorldPosition)
```

AST · строки 221–245

```
223 Объявляет — FTranslucencyLightingVector Out;
225 Объявляет — float Attenuation = 1.0f;
226 Объявляет — float3 L = LightData.Direction;
227 Объявляет — float3 NormalizedLightVector = L;
228 Если (LightData.bRadialLight)
230   Записывает в Attenuation значение GetLocalLightAttenuation(TranslatedWorldPosition, LightData, L, NormalizedLightVector)
233 Объявляет — float3 Lighting = LightData.Color / PI * Attenuation;
234 Объявляет — FTwoBandSHVectorRGB SHLighting = MulSH(SHBasisFunction(NormalizedLightVector), Lighting);
236 Записывает в Out.AmbientLightingVector значение float4(SHLighting.R.V.x, SHLighting.G.V.x, SHLighting.B.V.x, 1.0f)
238 Объявляет — float3 LuminanceWeights = LuminanceFactors();
239 Объявляет — float3 Coefficient0 = float3(SHLighting.R.V.y, SHLighting.G.V.y, SHLighting.B.V.y);
240 Объявляет — float3 Coefficient1 = float3(SHLighting.R.V.z, SHLighting.G.V.z, SHLighting.B.V.z);
241 Объявляет — float3 Coefficient2 = float3(SHLighting.R.V.w, SHLighting.G.V.w, SHLighting.B.V.w);
242 Записывает в Out.DirectionalLightingVector значение float3(dot(Coefficient0, LuminanceWeights), dot(Coefficient1, LuminanceWeights), dot(Coefficient2, LuminanceWeights))
244 Возвращает Out
```

<a id="sym-924848"></a>

## GetTranslucencySHLighting

Shaders/Private/MobileLightingCommon.ush, строка 249 · function

```
FLightAccumulator GetTranslucencySHLighting(FGBufferData GBuffer,FDeferredLightData LightData,float3 TranslatedWorldPosition)
```

AST · строки 249–269

```
251 Объявляет — float4 VolumeLighting;
252 Объявляет — float3 InterpolatedLighting = 0;
254 Объявляет — FTranslucencyLightingVector LightingVector = GetTranslucencyLightingVector(LightData, TranslatedWorldPosition);
256 Ветка препроцессора — #if TRANSLUCENCY_LIGHTING_VOLUMETRIC_PERVERTEX_DIRECTIONAL || TRANSLUCENCY_LIGHTING_VOLUMETRIC_DIRECTIONAL || TRANSLUCENCY_LIGHTING_SURFACE_LIGHTINGVOLUME
258   Вызывает GetVolumeLightingDirectional(LightingVector.AmbientLightingVector, LightingVector.DirectionalLightingVector, GBuffer.WorldNormal, GBuffer.DiffuseColor, GetMaterialTranslucencyDirectionalLightingIntensity(), InterpolatedLighting, VolumeLighting)
260   Ветка препроцессора — #elif TRANSLUCENCY_LIGHTING_VOLUMETRIC_PERVERTEX_NONDIRECTIONAL || TRANSLUCENCY_LIGHTING_VOLUMETRIC_NONDIRECTIONAL
262     Вызывает GetVolumeLightingNonDirectional(LightingVector.AmbientLightingVector, GBuffer.DiffuseColor, InterpolatedLighting, VolumeLighting)
266 Объявляет — FLightAccumulator LightAccumulator = (FLightAccumulator)0;
267 Вызывает LightAccumulator_AddSplit(LightAccumulator, InterpolatedLighting, 0.0f, InterpolatedLighting, 1.0f, false)
268 Возвращает LightAccumulator
```

<a id="sym-924849"></a>

## SampleScreenSpaceShadowMask

Shaders/Private/MobileLightingCommon.ush, строка 276 · function

```
half4 SampleScreenSpaceShadowMask(float2 BufferUV,uint EyeIndex)
```

AST · строки 276–286

```
278 Ветка препроцессора — #if ENABLE_SHADOWMASKTEXTURE
279   Ветка препроцессора — #if MOBILE_MULTI_VIEW
280     Возвращает Texture2DArraySample(MobileBasePass.ScreenSpaceShadowMaskTextureArray, MobileBasePass.ScreenSpaceShadowMaskSampler, float3(BufferUV, EyeIndex))
281     Ветка препроцессора — #else
282       Возвращает Texture2DSample(MobileBasePass.ScreenSpaceShadowMaskTexture, MobileBasePass.ScreenSpaceShadowMaskSampler, BufferUV)
285 Возвращает 1.0
```

<a id="sym-924850"></a>

## GetDirectionalLightData

Shaders/Private/MobileLightingCommon.ush, строка 288 · function

```
FDeferredLightData GetDirectionalLightData(float4 ScreenPosition,inout half OutDynamicShadowing,FDirectionalShadowSettings DirectionalShadowSettings)
```

AST · строки 288–317

```
290 Объявляет — float ShadowPositionZ = 0;
291 Объявляет — half ShadowMap = MobileDirectionalLightCSM(ScreenPosition.xy, ScreenPosition.w, ShadowPositionZ, DirectionalShadowSettings);
292 Записывает в OutDynamicShadowing значение 1.0f
294 Ветка препроцессора — #if !MOBILE_DEFERRED_SHADING && DIRECTIONAL_LIGHT_CSM
296   Если (IsCSMEnabled())
298     Записывает в OutDynamicShadowing значение ShadowMap
300   Ветка препроцессора — #elif MOBILE_DEFERRED_SHADING
301     Записывает в OutDynamicShadowing значение ShadowMap
304 Объявляет — FDeferredLightData LightData = (FDeferredLightData)0;
305 Записывает в LightData.Color значение MobileDirectionalLight.DirectionalLightColor.rgb
306 Записывает в LightData.FalloffExponent значение 0
307 Записывает в LightData.Direction значение MobileDirectionalLight.DirectionalLightDirectionAndShadowTransition.xyz
308 Записывает в LightData.bRadialLight значение false
309 Записывает в LightData.SpecularScale значение MobileDirectionalLight.DirectionalLightDistanceFadeMADAndSpecularScale.z
310 Записывает в LightData.DiffuseScale значение MobileDirectionalLight.DirectionalLightDistanceFadeMADAndSpecularScale.w
312 Записывает в LightData.ShadowedBits значение MobileDirectionalLight.ShadowedBits
313 Записывает в LightData.HairTransmittance значение InitHairTransmittanceData()
314 Записывает в LightData.ShadowMapChannelMask значение UnpackShadowMapChannelMask(MobileDirectionalLight.DirectionalLightShadowMapChannelMask)
316 Возвращает LightData
```

<a id="sym-924851"></a>

## AccumulateDirectionalLighting

Shaders/Private/MobileLightingCommon.ush, строка 319 · function

```
void AccumulateDirectionalLighting(FGBufferData GBuffer,float3 TranslatedWorldPosition,half3 CameraVector,float4 ScreenPosition,in half4 DynamicShadowFactors,in float Dither,inout float OutDirectionalLightShadow,inout FLightAccumulator DirectLighting)
```

AST · строки 319–359

```
321 Объявляет — FDirectionalShadowSettings DirectionalShadowSettings = GetDefaultDirectionalShadowSettings();
322 Ветка препроцессора — #if MOBILE_SHADINGMODEL_SUPPORT && SUBSTRATE_ENABLED
323   Если (GBuffer.ShadingModelID == SHADINGMODELID_SUBSTRATE_TOON)
325     Записывает в DirectionalShadowSettings.bSubsurface значение true
327     Объявляет — float ToonProfileId = 0.0f;
328     Объявляет — float2 PatternUVs = 0.0f;
329     Вызывает UnpackToonCustomData(PackRGBA8(GBuffer.CustomData), PatternUVs, ToonProfileId)
332     Объявляет — FToonProfileShadowSettings ToonProfileShadowSettings = GetToonProfileShadowSettings(ToonProfileId);
333     Записывает в DirectionalShadowSettings.DensityMulConstant значение ToonProfileShadowSettings.ShadowExtinctionCoefficientInInvCentimeter
337 Объявляет — half DynamicShadowing = 1.0f;
338 Объявляет — FDeferredLightData LightData = GetDirectionalLightData(ScreenPosition, DynamicShadowing, DirectionalShadowSettings);
340 Ветка препроцессора — #if ENABLE_SHADOWMASKTEXTURE
341   Объявляет — half4 PreviewShadowMapChannelMask = half4(1.0f, 0.0f, 0.0f, 0.0f);
342   Записывает в DynamicShadowFactors значение DecodeLightAttenuation(DynamicShadowFactors)
343   Ветка препроцессора — #if ALLOW_STATIC_LIGHTING
344     Записывает в PreviewShadowMapChannelMask значение UnpackShadowMapChannelMask(MobileDirectionalLight.DirectionalLightShadowMapChannelMask >> 4)
345     Записывает в DynamicShadowing значение dot(PreviewShadowMapChannelMask, DynamicShadowFactors)
346     Ветка препроцессора — #else
347       Записывает в DynamicShadowing значение DynamicShadowFactors.r
351 Объявляет — half4 LightAttenuation = half4(1, 1, DynamicShadowing, DynamicShadowing);
353 Ветка препроцессора — #if TRANSLUCENCY_SH_LIGHTING
354   Объявляет — FLightAccumulator NewLighting = GetTranslucencySHLighting(GBuffer, LightData, TranslatedWorldPosition);
355   Ветка препроцессора — #else
356     Объявляет — FLightAccumulator NewLighting = AccumulateDynamicLighting(TranslatedWorldPosition, CameraVector, GBuffer, 1, LightData, LightAttenuation, Dither, uint2(0, 0), OutDirectionalLightShadow);
358 Записывает в DirectLighting значение LightAccumulator_Add(DirectLighting, NewLighting)
```

<a id="sym-924852"></a>

## GetMobileSkyLightReflection

Shaders/Private/MobileLightingCommon.ush, строка 367 · function

```
half3 GetMobileSkyLightReflection(half3 ReflectionVector,half Roughness,half CubemapMaxMip)
```

AST · строки 367–380

```
369 Объявляет — half AbsoluteSpecularMip = ComputeReflectionCaptureMipFromRoughness(Roughness, CubemapMaxMip);
370 Объявляет — half4 Reflection = MobileReflectionCapture.Texture.SampleLevel(MobileReflectionCapture.TextureSampler, ReflectionVector, AbsoluteSpecularMip);
371 Ветка препроцессора — #if FORWARD_SHADING_FORCES_SKYLIGHT_CUBEMAPS_BLENDING
372   Объявляет — float BlendFraction = MobileReflectionCapture.Params.w;
373   Если (BlendFraction > 0.0f)
375     Объявляет — half4 ReflectionBlend = MobileReflectionCapture.TextureBlend.SampleLevel(MobileReflectionCapture.TextureBlendSampler, ReflectionVector, AbsoluteSpecularMip);
376     Записывает в Reflection значение lerp(Reflection, ReflectionBlend, BlendFraction.xxxx)
379 Возвращает Reflection.rgb * ResolvedView.SkyLightColor.rgb
```

<a id="sym-924853"></a>

## GetImageBasedReflectionLighting_Mobile

Shaders/Private/MobileLightingCommon.ush, строка 384 · function

```
half3 GetImageBasedReflectionLighting_Mobile(half3 ReflectionVector,float3 TranslatedWorldPosition,half Roughness,half IndirectIrradiance,half CompositeAlpha,uint GridIndex,half3 NormalVector,out half4 OutDiffuseIBL)
```

AST с фрагментами · строки 384–467

```
397 Объявляет — half3 SpecularIBL = (half3)0.0f;
398 Ветка препроцессора — #if DIFFUSE_FROM_CAPTURE
399   Записывает в OutDiffuseIBL значение half4(0.0, 0.0, 0.0, 1.0)
402 Ветка препроцессора — #if ENABLE_CLUSTERED_REFLECTION
403   Объявляет — FCulledReflectionCapturesGridHeader CulledReflectionCapturesGridHeader = GetCulledReflectionCapturesGridHeader(GridIndex);
405   Записывает в SpecularIBL значение CompositeReflectionCapturesAndSkylightTWS( CompositeAlpha, TranslatedWorldPosition, ReflectionVector,//RayDirection, Roughness, IndirectIrradiance, 1.0f, 0.0f, CulledReflectionCapturesGridHeader.NumReflectionCaptures, CulledReflectionCapturesGridHeader.DataStartIndex, 0, true #if DIFFUSE_FROM_CAPTURE , NormalVector, OutDiffuseIBL #endif )
422   Ветка препроцессора — #elif MOBILE_DEFERRED_LIGHTING
425     Объявляет — bool bNormalize = ReflectionStruct.SkyLightParameters.z < 1;
426     Объявляет — float SkyAverageBrightness = 1.0f;
427     Записывает в SpecularIBL значение GetSkyLightReflection(ReflectionVector, Roughness, SkyAverageBrightness)
429     Если (bNormalize)
431       Ветка препроцессора — #if ALLOW_STATIC_LIGHTING
432         Обновляет SpecularIBL операцией *= с ComputeMixingWeight(IndirectIrradiance, SkyAverageBrightness, Roughness)
436     Обновляет SpecularIBL операцией *= с CompositeAlpha
437     Ветка препроцессора — #elif IS_MOBILE_BASE_PASS || IS_DECAL
439       Объявляет — bool UsingSkyReflection = MobileReflectionCapture.Params.y > 0.0f;
441       Объявляет — bool bNormalize = !UsingSkyReflection || MobileReflectionCapture.Params.z < 1;
442       Если (UsingSkyReflection)
445         Записывает в SpecularIBL значение GetMobileSkyLightReflection(ReflectionVector, Roughness, MobileReflectionCapture.Params.y)
447       Иначе
449         Объявляет — half AbsoluteSpecularMip = ComputeReflectionCaptureMipFromRoughness(Roughness, ResolvedView.ReflectionCubemapMaxMip);
450         Записывает в SpecularIBL значение MobileReflectionCapture.Texture.SampleLevel(MobileReflectionCapture.TextureSampler, ReflectionVector, AbsoluteSpecularMip).rgb
452         Объявляет — half ReflectionCaptureBrightness = MobileReflectionCapture.Params.w;
453         Записывает в SpecularIBL значение SpecularIBL * ReflectionCaptureBrightness
456       Если (bNormalize)
458         Ветка препроцессора — #if ALLOW_STATIC_LIGHTING
459           Обновляет SpecularIBL операцией *= с ComputeMixingWeight(IndirectIrradiance, MobileReflectionCapture.Params.x, Roughness)
463       Обновляет SpecularIBL операцией *= с CompositeAlpha
466 Возвращает SpecularIBL
```

<a id="sym-924854"></a>

## GetPlanarReflectionbasedReflectionLighting_Mobile

Shaders/Private/MobileLightingCommon.ush, строка 470 · function

```
half3 GetPlanarReflectionbasedReflectionLighting_Mobile(float3 TranslatedWorldPosition,half3 WorldNormal,half Roughness,half3 InSpecularIBL)
```

AST с фрагментами · строки 470–483

```
472 Объявляет — half3 Out = InSpecularIBL;
473 Ветка препроцессора — #if ENABLE_PLANAR_REFLECTION || MATERIAL_PLANAR_FORWARD_REFLECTIONS
474   Объявляет — BRANCH if (abs(dot(PlanarReflectionStruct.ReflectionPlane.xyz, 1)) > .0001f)
477   Объявляет — half4 PlanarReflection = GetPlanarReflection(TranslatedWorldPosition, WorldNormal, Roughness);
479   Записывает в Out значение lerp(InSpecularIBL, PlanarReflection.rgb, PlanarReflection.a)
482 Возвращает Out
```

<a id="sym-924855"></a>

## GetImageBasedReflectionSpecular

Shaders/Private/MobileLightingCommon.ush, строка 486 · function

```
float3 GetImageBasedReflectionSpecular(half3 SpecularDirection,half Roughness,float3 TranslatedWorldPosition,half3 WorldNormal,half SpecularOcclusion,half IndirectIrradiance,uint GridIndex)
```

AST с фрагментами · строки 486–518

```
495 Объявляет — half3 Out = 0;
498 Объявляет — half4 DiffuseIBL = half4(0.0, 0.0, 0.0, 1.0);
499 Записывает в Out значение GetImageBasedReflectionLighting_Mobile( SpecularDirection, TranslatedWorldPosition, Roughness, IndirectIrradiance, SpecularOcclusion, GridIndex #if DIFFUSE_FROM_CAPTURE , WorldNormal , DiffuseIBL #endif )
515 Записывает в Out значение GetPlanarReflectionbasedReflectionLighting_Mobile(TranslatedWorldPosition, WorldNormal, Roughness, Out)
517 Возвращает Out
```

<a id="sym-924856"></a>

## AccumulateReflection

Shaders/Private/MobileLightingCommon.ush, строка 522 · function

```
half AccumulateReflection(FGBufferData GBuffer,half4 SvPosition,half3 CameraVector,float3 TranslatedWorldPosition,half3 ReflectionVector,half IndirectIrradiance,uint GridIndex,inout FLightAccumulator DirectLighting)
```

AST с фрагментами · строки 522–627

```
532 Объявляет — half3 SpecularIBLLighting = (half3)0.0f;
534 Объявляет — half3 N = GBuffer.WorldNormal;
535 Объявляет — half3 V = -CameraVector;
536 Объявляет — half NoV = saturate(abs(dot(N, V)) + 1e-5);
538 Объявляет — half3 TopLayerR = ReflectionVector;
539 Объявляет — half SpecularOcclusion = GBuffer.GBufferAO;
542 Записывает в ReflectionVector значение GetOffSpecularPeakReflectionDir(N, ReflectionVector, GBuffer.Roughness)
543 Объявляет — half RoughnessSq = GBuffer.Roughness * GBuffer.Roughness;
544 Записывает в SpecularOcclusion значение GetSpecularOcclusion(NoV, RoughnessSq, SpecularOcclusion)
547 Объявляет — half4 DiffuseIBL = half4(0.0, 0.0, 0.0, 1.0);
548 Объявляет — half3 SpecularIBL = GetImageBasedReflectionLighting_Mobile(ReflectionVector , TranslatedWorldPosition , GBuffer.Roughness , IndirectIrradiance , SpecularOcclusion , GridIndex #if DIFFUSE_FROM_CAPTURE , GBuffer.WorldNormal , DiffuseIBL #endif );
561 Ветка препроцессора — #if MOBILE_USE_SSR
562   Объявляет — half4 SSR = 0;
563   Если (MobileSSR(GBuffer, SvPosition, TranslatedWorldPosition, ReflectionVector, SSR))
565     Записывает в SpecularIBL.rgb значение SpecularIBL.rgb * (1 - SSR.a) + SSR.rgb
570 Записывает в SpecularIBL значение GetPlanarReflectionbasedReflectionLighting_Mobile(TranslatedWorldPosition, GBuffer.WorldNormal, GBuffer.Roughness, SpecularIBL)
572 Объявляет — half3 DiffuseColor = GBuffer.DiffuseColor;
573 Объявляет — half3 SpecularColor = GBuffer.SpecularColor;
575 Если (GBuffer.ShadingModelID == SHADINGMODELID_CLEAR_COAT)
577   Объявляет — const half ClearCoat = GBuffer.CustomData.x;
578   Объявляет — const half ClearCoatRoughness = GBuffer.CustomData.y;
580   Вызывает RemapClearCoatDiffuseAndSpecularColor(GBuffer, NoV, DiffuseColor, SpecularColor)
582   Объявляет — half F = GetEnvBRDF(0.04, ClearCoatRoughness, NoV).x;
583   Обновляет F операцией *= с ClearCoat
584   Объявляет — half LayerAttenuation = (1 - F);
587   Ветка препроцессора — #if MOBILE_USE_PREINTEGRATED_GF
588     Объявляет — half2 AB = PreIntegratedGF.SampleLevel(PreIntegratedGFSampler, float2(NoV, GBuffer.Roughness), 0).rg;
589     Ветка препроцессора — #else
590       Объявляет — half2 AB = EnvBRDFApproxLazarov(GBuffer.Roughness, NoV);
592   Обновляет SpecularIBLLighting операцией += с SpecularIBL * LayerAttenuation * (SpecularColor * AB.x + AB.y * saturate(50 * SpecularColor.g) * (1 - ClearCoat))
595   Ветка препроцессора — #if DIFFUSE_FROM_CAPTURE
596     Объявляет — half4 IgnoredSecondaryDiffuseIBL = 0;
598   Записывает в SpecularIBL значение GetImageBasedReflectionLighting_Mobile(TopLayerR , TranslatedWorldPosition , ClearCoatRoughness , IndirectIrradiance , F * SpecularOcclusion , GridIndex #if DIFFUSE_FROM_CAPTURE , GBuffer.WorldNormal , IgnoredSecondaryDiffuseIBL #endif )
609   Обновляет SpecularIBLLighting операцией += с SpecularIBL
611 Иначе
611   Если (GBuffer.ShadingModelID == SHADINGMODELID_HAIR)
615   Иначе
617     Обновляет SpecularIBLLighting операцией += с SpecularIBL * GetEnvBRDF(SpecularColor, GBuffer.Roughness, NoV)
620 Ветка препроцессора — #if DIFFUSE_FROM_CAPTURE
621   Обновляет DiffuseIBL.xyz операцией *= с DiffuseColor * GBuffer.GBufferAO
624 Вызывает LightAccumulator_AddSplit(DirectLighting, DiffuseIBL.xyz, SpecularIBLLighting, 0.0f, 1.0f, false)
626 Возвращает DiffuseIBL.w
```

<a id="sym-924857"></a>

## AccumulateLightGridLocalLighting

Shaders/Private/MobileLightingCommon.ush, строка 637 · function

```
void AccumulateLightGridLocalLighting(const FCulledLightsGridHeader InLightGridHeader,FGBufferData GBuffer,float3 TranslatedWorldPosition,half3 CameraVector,uint EyeIndex,uint FirstNonSimpleLightIndex,half4 DynamicShadowFactors,uint LightingChannelMask,inout FLightAccumulator DirectLighting)
```

AST с фрагментами · строки 637–714

```
651 Объявляет — const uint NumLightsInGridCell = min(InLightGridHeader.NumLights, GetMaxLightsPerCell());
653 Объявляет — LOOP for (uint GridLightListIndex = FirstNonSimpleLightIndex;
654 Операция — GridLightListIndex < NumLightsInGridCell
654 Фрагмент с неоднозначным синтаксисом — GridLightListIndex++)
656 Объявляет — const FLocalLightData LocalLight = GetLocalLightDataFromGrid(InLightGridHeader.DataStartIndex + GridLightListIndex, EyeIndex);
658 Ветка препроцессора — #if MOBILE_DEFERRED_LIGHTING
661   Если (!UnpackIsClusteredDeferredSupported(LocalLight))
663     Выходит из ближайшего цикла или switch — break;
669 Если (!IsLightVisible(LocalLight, TranslatedWorldPosition))
671   Переходит к следующей итерации — continue;
674 Объявляет — uint LightSceneInfoExtraDataPacked = UnpackLightSceneInfoExtraDataPacked(LocalLight);
676 Ветка препроцессора — #if !MOBILE_DEFERRED_LIGHTING
678   Если ((UnpackLightingChannelMask(LocalLight) & LightingChannelMask) == 0)
680     Переходит к следующей итерации — continue;
685 Объявляет — uint LightType = UnpackLightType(LightSceneInfoExtraDataPacked);
687 Объявляет — half DynamicShadowing = 1.0f;
688 Ветка препроцессора — #if ENABLE_SHADOWMASKTEXTURE
689   Если (LightType == LIGHT_TYPE_SPOT || LightType == LIGHT_TYPE_POINT)
691     Объявляет — half4 PreviewShadowMapChannelMask = UnpackShadowMapChannelMask(LightSceneInfoExtraDataPacked >> 4);
692     Записывает в DynamicShadowing значение dot(PreviewShadowMapChannelMask, DynamicShadowFactors)
696 Объявляет — FDeferredLightData LightData = ConvertToDeferredLight(LocalLight);
698 Если (LightType == LIGHT_TYPE_SPOT || LightType == LIGHT_TYPE_POINT)
700   Объявляет — half Attenuation = ComputeLightProfileMultiplier(TranslatedWorldPosition, LightData.TranslatedWorldPosition, -LightData.Direction, LightData.Tangent, LightData.IESAtlasIndex);
701   Обновляет LightData.Color операцией *= с Attenuation
704 Объявляет — half4 LightAttenuation = half4(1, 1, DynamicShadowing, DynamicShadowing);
706 Объявляет — float SurfaceShadow = 0;
707 Ветка препроцессора — #if TRANSLUCENCY_SH_LIGHTING
708   Объявляет — FLightAccumulator NewLighting = GetTranslucencySHLighting(GBuffer, LightData, TranslatedWorldPosition);
709   Ветка препроцессора — #else
710     Объявляет — FLightAccumulator NewLighting = AccumulateDynamicLighting(TranslatedWorldPosition, CameraVector, GBuffer, 1, LightData, LightAttenuation, 0, uint2(0, 0), SurfaceShadow);
712 Записывает в DirectLighting значение LightAccumulator_Add(DirectLighting, NewLighting)
```

<a id="sym-924858"></a>

## ForwardDecalLighting

Shaders/Private/MobileLightingCommon.ush, строка 721 · function

```
half3 ForwardDecalLighting(float3 TranslatedWorldPosition,float2 ScreenPosition,float SceneDepth,half3 CameraVector,half3 VertexNormal,half3 ReflectionVector,half3 WorldNormal,half Specular,half3 BaseColor,half Metallic,half Roughness,half3 EmissiveColor,half Opacity)
```

AST · строки 721–760

```
736 Объявляет — FDirectionalShadowSettings DirectionalShadowSettings = GetDefaultDirectionalShadowSettings();
737 Объявляет — float ShadowPositionZ = 0;
738 Объявляет — half ShadowMap = MobileDirectionalLightCSM(ScreenPosition.xy, SceneDepth, ShadowPositionZ, DirectionalShadowSettings);
739 Объявляет — half3 DirectionalLightDirection = MobileDirectionalLight.DirectionalLightDirectionAndShadowTransition.xyz;
740 Объявляет — half NoL = saturate(dot(half3(WorldNormal), DirectionalLightDirection));
742 Объявляет — half3 SpecularColor = ComputeF0(Specular, BaseColor, Metallic);
743 Объявляет — half3 DiffuseColor = BaseColor - BaseColor * Metallic;
745 Объявляет — half3 OutColor = EmissiveColor;
746 Обновляет OutColor операцией += с MobileDirectionalLight.DirectionalLightColor.rgb * NoL * SimpleShading(DiffuseColor, SpecularColor, max(Roughness, .04f), DirectionalLightDirection, -CameraVector, WorldNormal) * ShadowMap
748 Объявляет — half3 SkyDiffuse = GetSkySHDiffuseSimple(WorldNormal) * ResolvedView.SkyLightColor.rgb;
749 Обновляет OutColor операцией += с DiffuseColor * SkyDiffuse
751 Объявляет — half3 SpecularIBL = GetImageBasedReflectionSpecular(ReflectionVector, Roughness, TranslatedWorldPosition, WorldNormal, 1.0, Luminance(SkyDiffuse), 0);
752 Объявляет — half NoV = saturate(abs(dot(WorldNormal, -CameraVector)) + 1e-5);
753 Обновляет OutColor операцией += с SpecularIBL * EnvBRDFApprox(SpecularColor, Roughness, NoV)
755 Ветка препроцессора — #if MATERIALBLENDING_MODULATE
756   Обновляет OutColor операцией *= с Opacity
759 Возвращает OutColor
```

<a id="sym-924859"></a>

## MobileSSR

Shaders/Private/MobileSSR.ush, строка 29 · function

```
bool MobileSSR(FGBufferData GBuffer,float4 SvPosition,float3 TranslatedWorldPosition,half3 ReflectionVector,out half4 SSR)
```

AST с фрагментами · строки 29–58

```
31 Объявляет — BRANCH if(View.CameraCut == 0 && SSRData_Intensity > 0.0 && GBuffer.Roughness <= SSRData_MaxRoughness && GBuffer.ShadingModelID != 0)
33 Объявляет — float StepOffset = InterleavedGradientNoise(SvPosition.xy, SSRData.NoiseIndex);
34 Обновляет StepOffset операцией -= с 0.5
35 Объявляет — float3 HitUVz;
36 Объявляет — float Level = 0;
37 Объявляет — bool bHit = RayCast(SSRData.HZBTexture, SSRData.HZBSampler, TranslatedWorldPosition, ReflectionVector, GBuffer.Roughness, GBuffer.Depth, MOBILE_SSR_STEPS, StepOffset, SSRData.HZBUvFactorAndInvFactor, /*bDebugPrint=*/false, HitUVz, Level);
40 Вложенное определение — BRANCH if(bHit)
56 Записывает в SSR значение 0
57 Возвращает false
```

<a id="sym-924860"></a>

## GetTangentBasis

Shaders/Private/MonteCarlo.ush, строка 13 · function

```
float3x3 GetTangentBasis(float3 TangentZ)
```

AST · строки 13–23

```
15 Объявляет — const float Sign = TangentZ.z >= 0 ? 1 : -1;
16 Объявляет — const float a = -rcp( Sign + TangentZ.z );
17 Объявляет — const float b = TangentZ.x * TangentZ.y * a;
19 Объявляет — float3 TangentX = { 1 + Sign * a * Pow2( TangentZ.x ), Sign * b, -Sign * TangentZ.x };
20 Объявляет — float3 TangentY = { b, Sign + a * Pow2( TangentZ.y ), -TangentZ.y };
22 Возвращает float3x3( TangentX, TangentY, TangentZ )
```

<a id="sym-924861"></a>

## GetTangentBasisFrisvad

Shaders/Private/MonteCarlo.ush, строка 27 · function

```
float3x3 GetTangentBasisFrisvad(float3 TangentZ)
```

AST · строки 27–46

```
29 Объявляет — float3 TangentX;
30 Объявляет — float3 TangentY;
32 Если (TangentZ.z < -0.9999999f)
34   Записывает в TangentX значение float3(0, -1, 0)
35   Записывает в TangentY значение float3(-1, 0, 0)
37 Иначе
39   Объявляет — float A = 1.0f / (1.0f + TangentZ.z);
40   Объявляет — float B = -TangentZ.x * TangentZ.y * A;
41   Записывает в TangentX значение float3(1.0f - TangentZ.x * TangentZ.x * A, B, -TangentZ.x)
42   Записывает в TangentY значение float3(B, 1.0f - TangentZ.y * TangentZ.y * A, -TangentZ.y)
45 Возвращает float3x3( TangentX, TangentY, TangentZ )
```

<a id="sym-924862"></a>

## TangentToWorld

Shaders/Private/MonteCarlo.ush, строка 48 · function

```
float3 TangentToWorld(float3 Vec,float3 TangentZ)
```

AST · строки 48–51

```
50 Возвращает mul( Vec, GetTangentBasis( TangentZ ) )
```

<a id="sym-924863"></a>

## WorldToTangent

Shaders/Private/MonteCarlo.ush, строка 53 · function

```
float3 WorldToTangent(float3 Vec,float3 TangentZ)
```

AST · строки 53–56

```
55 Возвращает mul(GetTangentBasis(TangentZ), Vec)
```

<a id="sym-924864"></a>

## Hammersley

Shaders/Private/MonteCarlo.ush, строка 58 · function

```
float2 Hammersley(uint Index,uint NumSamples,uint2 Random)
```

AST · строки 58–63

```
60 Объявляет — float E1 = frac( (float)Index / NumSamples + float( Random.x & 0xffff ) / (1<<16) );
61 Объявляет — float E2 = float( reversebits(Index) ^ Random.y ) * 2.3283064365386963e-10;
62 Возвращает float2( E1, E2 )
```

<a id="sym-924865"></a>

## Hammersley16

Shaders/Private/MonteCarlo.ush, строка 65 · function

```
float2 Hammersley16(uint Index,uint NumSamples,uint2 Random)
```

AST · строки 65–70

```
67 Объявляет — float E1 = frac( (float)Index / NumSamples + float( Random.x ) * (1.0 / 65536.0) );
68 Объявляет — float E2 = float( ( reversebits(Index) >> 16 ) ^ Random.y ) * (1.0 / 65536.0);
69 Возвращает float2( E1, E2 )
```

<a id="sym-924866"></a>

## R2Sequence

Shaders/Private/MonteCarlo.ush, строка 73 · function

```
float2 R2Sequence(uint Index)
```

AST · строки 73–78

```
75 Объявляет — const float Phi = 1.324717957244746;
76 Объявляет — const float2 a = float2( 1.0 / Phi, 1.0 / Pow2(Phi) );
77 Возвращает frac( a * Index )
```

<a id="sym-924867"></a>

## JitteredR2

Shaders/Private/MonteCarlo.ush, строка 82 · function

```
float2 JitteredR2(uint Index,uint NumSamples,float2 Jitter,float JitterAmount=0.5)
```

AST · строки 82–90

```
84 Объявляет — const float Phi = 1.324717957244746;
85 Объявляет — const float2 a = float2( 1.0 / Phi, 1.0 / Pow2(Phi) );
86 Объявляет — const float d0 = 0.76;
87 Объявляет — const float i0 = 0.7;
89 Возвращает frac( a * float(Index) + ( JitterAmount * 0.5 * d0 * sqrt(PI) * rsqrt( float(NumSamples) ) ) * Jitter )
```

<a id="sym-924868"></a>

## JitteredR2

Shaders/Private/MonteCarlo.ush, строка 93 · function

```
float2 JitteredR2(uint Index,float2 Jitter,float JitterAmount=0.5)
```

AST · строки 93–101

```
95 Объявляет — const float Phi = 1.324717957244746;
96 Объявляет — const float2 a = float2( 1.0 / Phi, 1.0 / Pow2(Phi) );
97 Объявляет — const float d0 = 0.76;
98 Объявляет — const float i0 = 0.7;
100 Возвращает frac( a * Index + ( JitterAmount * 0.25 * d0 * sqrt(PI) * rsqrt( Index - i0 ) ) * Jitter )
```

<a id="sym-924869"></a>

## UniformSampleDisk

Shaders/Private/MonteCarlo.ush, строка 106 · function

```
float2 UniformSampleDisk(float2 E)
```

AST · строки 106–111

```
108 Объявляет — float Theta = 2 * PI * E.x;
109 Объявляет — float Radius = sqrt( E.y );
110 Возвращает Radius * float2( cos( Theta ), sin( Theta ) )
```

<a id="sym-924870"></a>

## ConcentricDiskSamplingHelper

Shaders/Private/MonteCarlo.ush, строка 114 · function

```
float3 ConcentricDiskSamplingHelper(float2 E)
```

AST · строки 114–129

```
117 Объявляет — float2 p = 2 * E - 0.99999994;
118 Объявляет — float2 a = abs(p);
119 Объявляет — float Lo = min(a.x, a.y);
120 Объявляет — float Hi = max(a.x, a.y);
121 Объявляет — float Epsilon = 5.42101086243e-20;
122 Объявляет — float Phi = (PI / 4) * (Lo / (Hi + Epsilon) + 2 * float(a.y >= a.x));
123 Объявляет — float Radius = Hi;
125 Объявляет — const uint SignMask = 0x80000000;
126 Объявляет — float2 Disk = asfloat((asuint(float2(cos(Phi), sin(Phi))) & ~SignMask) | (asuint(p) & SignMask));
128 Возвращает float3(Disk, Radius)
```

<a id="sym-924871"></a>

## UniformSampleDiskConcentric

Shaders/Private/MonteCarlo.ush, строка 131 · function

```
float2 UniformSampleDiskConcentric(float2 E)
```

AST · строки 131–135

```
133 Объявляет — float3 Result = ConcentricDiskSamplingHelper(E);
134 Возвращает Result.xy * Result.z
```

<a id="sym-924872"></a>

## UniformSampleDiskConcentricApprox

Shaders/Private/MonteCarlo.ush, строка 139 · function

```
float2 UniformSampleDiskConcentricApprox(float2 E)
```

AST · строки 139–153

```
141 Объявляет — float2 sf = E * sqrt(2.0) - sqrt(0.5);
142 Объявляет — float2 sq = sf*sf;
143 Объявляет — float root = sqrt(2.0*max(sq.x, sq.y) - min(sq.x, sq.y));
144 Если (sq.x > sq.y)
146   Записывает в sf.x значение sf.x > 0 ? root : -root
148 Иначе
150   Записывает в sf.y значение sf.y > 0 ? root : -root
152 Возвращает sf
```

<a id="sym-924873"></a>

## EquiAreaSphericalMapping

Shaders/Private/MonteCarlo.ush, строка 159 · function

```
float3 EquiAreaSphericalMapping(float2 UV)
```

AST · строки 159–173

```
161 Записывает в UV значение 2 * UV - 1
162 Объявляет — float D = 1 - (abs(UV.x) + abs(UV.y));
163 Объявляет — float R = 1 - abs(D);
166 Объявляет — float Phi = R == 0 ? 0 : (PI / 4) * ((abs(UV.y) - abs(UV.x)) / R + 1);
167 Объявляет — float F = R * sqrt(2 - R * R);
168 Возвращает float3( F * sign(UV.x) * abs(cos(Phi)), F * sign(UV.y) * abs(sin(Phi)), sign(D) * (1 - R * R) )
```

<a id="sym-924874"></a>

## InverseEquiAreaSphericalMapping

Shaders/Private/MonteCarlo.ush, строка 178 · function

```
float2 InverseEquiAreaSphericalMapping(float3 Direction)
```

AST · строки 178–210

```
181 Записывает в Direction значение normalize(Direction)
183 Объявляет — float3 AbsDir = abs(Direction);
184 Объявляет — float R = sqrt(1 - AbsDir.z);
185 Объявляет — float Epsilon = 5.42101086243e-20;
186 Объявляет — float x = min(AbsDir.x, AbsDir.y) / (max(AbsDir.x, AbsDir.y) + Epsilon);
189 Объявляет — const float t1 = 0.406758566246788489601959989e-5f;
190 Объявляет — const float t2 = 0.636226545274016134946890922156f;
191 Объявляет — const float t3 = 0.61572017898280213493197203466e-2f;
192 Объявляет — const float t4 = -0.247333733281268944196501420480f;
193 Объявляет — const float t5 = 0.881770664775316294736387951347e-1f;
194 Объявляет — const float t6 = 0.419038818029165735901852432784e-1f;
195 Объявляет — const float t7 = -0.251390972343483509333252996350e-1f;
198 Объявляет — float Phi = t6 + t7 * x;
199 Записывает в Phi значение t5 + Phi * x
200 Записывает в Phi значение t4 + Phi * x
201 Записывает в Phi значение t3 + Phi * x
202 Записывает в Phi значение t2 + Phi * x
203 Записывает в Phi значение t1 + Phi * x
205 Записывает в Phi значение (AbsDir.x < AbsDir.y) ? 1 - Phi : Phi
206 Объявляет — float2 UV = float2(R - Phi * R, Phi * R);
207 Записывает в UV значение (Direction.z < 0) ? 1 - UV.yx : UV
208 Записывает в UV значение asfloat(asuint(UV) ^ (asuint(Direction.xy) & 0x80000000u))
209 Возвращает UV * 0.5 + 0.5
```

<a id="sym-924875"></a>

## UniformSampleSphere

Shaders/Private/MonteCarlo.ush, строка 214 · function

```
float4 UniformSampleSphere(float2 E)
```

AST · строки 214–228

```
216 Объявляет — float Phi = 2 * PI * E.x;
217 Объявляет — float CosTheta = 1 - 2 * E.y;
218 Объявляет — float SinTheta = sqrt( 1 - CosTheta * CosTheta );
220 Объявляет — float3 H;
221 Записывает в H.x значение SinTheta * cos( Phi )
222 Записывает в H.y значение SinTheta * sin( Phi )
223 Записывает в H.z значение CosTheta
225 Объявляет — float PDF = 1.0 / (4 * PI);
227 Возвращает float4( H, PDF )
```

<a id="sym-924876"></a>

## UniformSampleHemisphere

Shaders/Private/MonteCarlo.ush, строка 231 · function

```
float4 UniformSampleHemisphere(float2 E)
```

AST · строки 231–245

```
233 Объявляет — float Phi = 2 * PI * E.x;
234 Объявляет — float CosTheta = E.y;
235 Объявляет — float SinTheta = sqrt( 1 - CosTheta * CosTheta );
237 Объявляет — float3 H;
238 Записывает в H.x значение SinTheta * cos( Phi )
239 Записывает в H.y значение SinTheta * sin( Phi )
240 Записывает в H.z значение CosTheta
242 Объявляет — float PDF = 1.0 / (2 * PI);
244 Возвращает float4( H, PDF )
```

<a id="sym-924877"></a>

## CosineSampleHemisphere

Shaders/Private/MonteCarlo.ush, строка 248 · function

```
float4 CosineSampleHemisphere(float2 E)
```

AST · строки 248–262

```
250 Объявляет — float Phi = 2 * PI * E.x;
251 Объявляет — float CosTheta = sqrt(E.y);
252 Объявляет — float SinTheta = sqrt(1 - CosTheta * CosTheta);
254 Объявляет — float3 H;
255 Записывает в H.x значение SinTheta * cos(Phi)
256 Записывает в H.y значение SinTheta * sin(Phi)
257 Записывает в H.z значение CosTheta
259 Объявляет — float PDF = CosTheta * (1.0 / PI);
261 Возвращает float4(H, PDF)
```

<a id="sym-924878"></a>

## CosineSampleHemisphereWorld

Shaders/Private/MonteCarlo.ush, строка 266 · function

```
float4 CosineSampleHemisphereWorld(float2 E,float3 N)
```

AST · строки 266–282

```
268 Объявляет — float Phi = 2 * PI * E.x;
269 Объявляет — float CosTheta = 1 - 2 * E.y;
270 Объявляет — float SinTheta = sqrt( 1 - CosTheta * CosTheta );
272 Объявляет — float3 U;
273 Записывает в U.x значение SinTheta * cos( Phi )
274 Записывает в U.y значение SinTheta * sin( Phi )
275 Записывает в U.z значение CosTheta
277 Объявляет — float3 V = normalize(U + N);
279 Объявляет — float PDF = saturate(dot(V, N)) * (1.0 / PI);
281 Возвращает float4( V, PDF )
```

<a id="sym-924879"></a>

## CosineSampleHemisphereConcentric

Shaders/Private/MonteCarlo.ush, строка 286 · function

```
float4 CosineSampleHemisphereConcentric(float2 E)
```

AST · строки 286–292

```
288 Объявляет — float3 Result = ConcentricDiskSamplingHelper(E);
289 Объявляет — float SinTheta = Result.z;
290 Объявляет — float CosTheta = sqrt(1 - SinTheta * SinTheta);
291 Возвращает float4(Result.xy * SinTheta, CosTheta, CosTheta * (1.0 / PI))
```

<a id="sym-924880"></a>

## CosineSampleHemisphere

Shaders/Private/MonteCarlo.ush, строка 295 · function

```
float4 CosineSampleHemisphere(float2 E,float3 N)
```

AST · строки 295–303

```
297 Объявляет — float3 H = UniformSampleSphere( E ).xyz;
298 Записывает в H значение normalize( N + H )
300 Объявляет — float PDF = dot(H, N) * (1.0 / PI);
302 Возвращает float4( H, PDF )
```

<a id="sym-924881"></a>

## UniformSampleCone

Shaders/Private/MonteCarlo.ush, строка 305 · function

```
float4 UniformSampleCone(float2 E,float CosThetaMax)
```

AST · строки 305–319

```
307 Объявляет — float Phi = 2 * PI * E.x;
308 Объявляет — float CosTheta = lerp( CosThetaMax, 1, E.y );
309 Объявляет — float SinTheta = sqrt( 1 - CosTheta * CosTheta );
311 Объявляет — float3 L;
312 Записывает в L.x значение SinTheta * cos( Phi )
313 Записывает в L.y значение SinTheta * sin( Phi )
314 Записывает в L.z значение CosTheta
316 Объявляет — float PDF = 1.0 / ( 2 * PI * (1 - CosThetaMax) );
318 Возвращает float4( L, PDF )
```

<a id="sym-924882"></a>

## UniformSampleConeRobust

Shaders/Private/MonteCarlo.ush, строка 324 · function

```
float4 UniformSampleConeRobust(float2 E,float SinThetaMax2)
```

AST · строки 324–342

```
326 Объявляет — float Phi = 2 * PI * E.x;
330 Объявляет — float OneMinusCosThetaMax = SinThetaMax2 < 0.01 ? SinThetaMax2 * (0.5 + 0.125 * SinThetaMax2) : 1 - sqrt(1 - SinThetaMax2);
332 Объявляет — float CosTheta = 1 - OneMinusCosThetaMax * E.y;
333 Объявляет — float SinTheta = sqrt(1 - CosTheta * CosTheta);
335 Объявляет — float3 L;
336 Записывает в L.x значение SinTheta * cos(Phi)
337 Записывает в L.y значение SinTheta * sin(Phi)
338 Записывает в L.z значение CosTheta
339 Объявляет — float PDF = 1.0 / (2 * PI * OneMinusCosThetaMax);
341 Возвращает float4(L, PDF)
```

<a id="sym-924883"></a>

## UniformConeSolidAngle

Shaders/Private/MonteCarlo.ush, строка 344 · function

```
float UniformConeSolidAngle(float SinThetaMax2)
```

AST · строки 344–348

```
346 Объявляет — float OneMinusCosThetaMax = SinThetaMax2 < 0.01 ? SinThetaMax2 * (0.5 + 0.125 * SinThetaMax2) : 1 - sqrt(1 - SinThetaMax2);
347 Возвращает 2 * PI * OneMinusCosThetaMax
```

<a id="sym-924884"></a>

## UniformSampleConeConcentricRobust

Shaders/Private/MonteCarlo.ush, строка 351 · function

```
float4 UniformSampleConeConcentricRobust(float2 E,float SinThetaMax2)
```

AST · строки 351–365

```
356 Объявляет — float OneMinusCosThetaMax = SinThetaMax2 < 0.01 ? SinThetaMax2 * (0.5 + 0.125 * SinThetaMax2) : 1 - sqrt(1 - SinThetaMax2);
357 Объявляет — float3 Result = ConcentricDiskSamplingHelper(E);
358 Объявляет — float SinTheta = Result.z * sqrt(SinThetaMax2);
359 Объявляет — float CosTheta = sqrt(1 - SinTheta * SinTheta);
361 Объявляет — float3 L = float3(Result.xy * SinTheta, CosTheta);
362 Объявляет — float PDF = 1.0 / (2 * PI * OneMinusCosThetaMax);
364 Возвращает float4(L, PDF)
```

<a id="sym-924885"></a>

## ImportanceSampleGGX

Shaders/Private/MonteCarlo.ush, строка 368 · function

```
float4 ImportanceSampleGGX(float2 E,float a2)
```

AST · строки 368–384

```
370 Объявляет — float Phi = 2 * PI * E.x;
371 Объявляет — float CosTheta = sqrt( (1 - E.y) / ( 1 + (a2 - 1) * E.y ) );
372 Объявляет — float SinTheta = sqrt( 1 - CosTheta * CosTheta );
374 Объявляет — float3 H;
375 Записывает в H.x значение SinTheta * cos( Phi )
376 Записывает в H.y значение SinTheta * sin( Phi )
377 Записывает в H.z значение CosTheta
379 Объявляет — float d = ( CosTheta * a2 - CosTheta ) * CosTheta + 1;
380 Объявляет — float D = a2 / ( PI*d*d );
381 Объявляет — float PDF = D * CosTheta;
383 Возвращает float4( H, PDF )
```

<a id="sym-924886"></a>

## VisibleGGXPDF

Shaders/Private/MonteCarlo.ush, строка 395 · function

```
float VisibleGGXPDF(float3 V,float3 H,float a2,bool bLimitVDNFToReflection=true)
```

AST · строки 395–414

```
397 Объявляет — float NoV = V.z;
398 Объявляет — float NoH = H.z;
399 Объявляет — float VoH = dot(V, H);
401 Объявляет — float d = (NoH * a2 - NoH) * NoH + 1;
402 Объявляет — float D = a2 / (PI*d*d);
403 Объявляет — float k = 1.0;
404 Ветка препроцессора — #if GGX_BOUNDED_VNDF_SAMPLING
405   Если (bLimitVDNFToReflection)
407     Объявляет — float s = 1.0f + length(V.xy);
408     Объявляет — float s2 = s * s;
409     Записывает в k значение (s2 - a2 * s2) / (s2 + a2 * V.z * V.z)
412 Объявляет — float PDF = 2 * VoH * D / (k * NoV + sqrt(NoV * (NoV - NoV * a2) + a2));
413 Возвращает PDF
```

<a id="sym-924887"></a>

## VisibleGGXPDF_aniso

Shaders/Private/MonteCarlo.ush, строка 416 · function

```
float VisibleGGXPDF_aniso(float3 V,float3 H,float2 Alpha,bool bLimitVDNFToReflection=true)
```

AST · строки 416–438

```
418 Объявляет — float NoV = V.z;
419 Объявляет — float NoH = H.z;
420 Объявляет — float VoH = dot(V, H);
421 Объявляет — float a2 = Alpha.x * Alpha.y;
422 Объявляет — float3 Hs = float3(Alpha.y * H.x, Alpha.x * H.y, a2 * NoH);
423 Объявляет — float S = dot(Hs, Hs);
424 Объявляет — float D = (1.0f / PI) * a2 * Square(a2 / S);
425 Объявляет — float LenV = length(float3(V.x * Alpha.x, V.y * Alpha.y, NoV));
426 Объявляет — float k = 1.0;
427 Ветка препроцессора — #if GGX_BOUNDED_VNDF_SAMPLING
428   Если (bLimitVDNFToReflection)
430     Объявляет — float a = saturate(min(Alpha.x, Alpha.y));
431     Объявляет — float s = 1.0f + length(V.xy);
432     Объявляет — float ka2 = a * a, s2 = s * s;
433     Записывает в k значение (s2 - ka2 * s2) / (s2 + ka2 * V.z * V.z)
436 Объявляет — float Pdf = (2 * D * VoH) / (k * NoV + LenV);
437 Возвращает Pdf
```

<a id="sym-924888"></a>

## ImportanceSampleVisibleGGX

Shaders/Private/MonteCarlo.ush, строка 442 · function

```
float4 ImportanceSampleVisibleGGX(float2 E,float2 Alpha,float3 V,bool bLimitVDNFToReflection=true)
```

AST · строки 442–472

```
445 Объявляет — float3 Vh = normalize(float3(Alpha * V.xy, V.z));
449 Объявляет — float Phi = (2 * PI) * E.x;
450 Объявляет — float k = 1.0;
451 Ветка препроцессора — #if GGX_BOUNDED_VNDF_SAMPLING
452   Если (bLimitVDNFToReflection)
456     Объявляет — float a = saturate(min(Alpha.x, Alpha.y));
457     Объявляет — float s = 1.0 + length(V.xy);
458     Объявляет — float a2 = a * a, s2 = s * s;
459     Записывает в k значение (s2 - a2 * s2) / (s2 + a2 * V.z * V.z)
462 Объявляет — float Z = lerp(1.0, -k * Vh.z, E.y);
463 Объявляет — float SinTheta = sqrt(saturate(1 - Z * Z));
464 Объявляет — float X = SinTheta * cos(Phi);
465 Объявляет — float Y = SinTheta * sin(Phi);
466 Объявляет — float3 H = float3(X, Y, Z) + Vh;
469 Записывает в H значение normalize(float3(Alpha * H.xy, max(0.0, H.z)))
471 Возвращает float4(H, VisibleGGXPDF_aniso(V, H, Alpha, bLimitVDNFToReflection))
```

<a id="sym-924889"></a>

## MISWeightBalanced

Shaders/Private/MonteCarlo.ush, строка 476 · function

```
float MISWeightBalanced(float Pdf,float OtherPdf)
```

AST · строки 476–498

```
494 Объявляет — float X = min(Pdf, OtherPdf) / max(Pdf, OtherPdf);
495 Объявляет — float Y = Pdf == OtherPdf ? 1.0 : X;
496 Объявляет — float M = rcp(1.0 + Y);
497 Возвращает Pdf > OtherPdf ? M : 1.0 - M
```

<a id="sym-924890"></a>

## MISWeightPower

Shaders/Private/MonteCarlo.ush, строка 502 · function

```
float MISWeightPower(float Pdf,float OtherPdf)
```

AST · строки 502–512

```
508 Объявляет — float X = min(Pdf, OtherPdf) / max(Pdf, OtherPdf);
509 Объявляет — float Y = Pdf == OtherPdf ? 1.0 : X;
510 Объявляет — float M = rcp(1.0 + Y * Y);
511 Возвращает Pdf > OtherPdf ? M : 1.0 - M
```

<a id="sym-924891"></a>

## AddLobeWithMIS

Shaders/Private/MonteCarlo.ush, строка 519 · function

```
void AddLobeWithMIS(inout float3 Weight,inout float Pdf,float3 LobeWeight,float LobePdf,float LobeProb)
```

AST · строки 519–529

```
521 Объявляет — const float MinLobeProb = 1.1754943508e-38;
522 Если (LobeProb > MinLobeProb)
524   Обновляет LobePdf операцией *= с LobeProb
525   Обновляет LobeWeight операцией *= с rcp(LobeProb)
526   Записывает в Weight значение lerp(Weight, LobeWeight, MISWeightBalanced(LobePdf, Pdf))
527   Обновляет Pdf операцией += с LobePdf
```

<a id="sym-924892"></a>

## RescaleRandomNumber

Shaders/Private/MonteCarlo.ush, строка 533 · function

```
float RescaleRandomNumber(float RandVal,float LowerBound,float UpperBound)
```

AST · строки 533–537

```
535 Объявляет — const float OneMinusEpsilon = 0.99999994;
536 Возвращает min((RandVal - LowerBound) / (UpperBound - LowerBound), OneMinusEpsilon)
```

<a id="sym-924893"></a>

## RayPDFToReflectionRayPDF

Shaders/Private/MonteCarlo.ush, строка 542 · function

```
float RayPDFToReflectionRayPDF(float VoH,float RayPDF)
```

AST · строки 542–547

```
544 Объявляет — float ReflectPDF = RayPDF / (4.0 * saturate(VoH));
546 Возвращает ReflectPDF
```

<a id="sym-924894"></a>

## LoadLocalData

Shaders/Private/MorphTargets.usf, строка 35 · function

```
void LoadLocalData(uint GroupIndex)
```

AST · строки 35–49

```
37 Если (GroupIndex < GMorphTargetDispatchBatchSize / 4)
39   Объявляет — uint GroupSharedIndex = GroupIndex * 4;
40   Объявляет — uint4 Offset = MorphTargetGroupOffsets[GroupIndex];
42   Цикл — for (int i = 0; i < 4; ++i)
44     Записывает в LocalGroupOffsets[GroupSharedIndex + i] значение Offset[i]
48 Вызывает GroupMemoryBarrierWithGroupSync()
```

<a id="sym-924895"></a>

## GroupIndexToMorphTargetLocalIndex

Shaders/Private/MorphTargets.usf, строка 51 · function

```
uint GroupIndexToMorphTargetLocalIndex(uint GroupThreadIndex)
```

AST с фрагментами · строки 51–64

```
53 Объявляет — uint Idx = 0;
54 Объявляет — uint Width = GMorphTargetDispatchBatchSize >> 1;
56 Объявляет — UNROLL while (Width > 0)
59 Обновляет Idx операцией += с (GroupThreadIndex >= LocalGroupOffsets[Idx + Width]) ? Width : 0
60 Записывает в Width значение Width >> 1
63 Возвращает Idx
```

<a id="sym-924896"></a>

## GetBatchHeader

Shaders/Private/MorphTargets.usf, строка 81 · function

```
FBatchHeader GetBatchHeader(uint BatchIndex)
```

AST · строки 81–110

```
83 Объявляет — const uint BaseAddress = BatchIndex * (NUM_BATCH_HEADER_DWORDS * 4);
84 Объявляет — uint4 Data0 = MorphDataBuffer.Load4(BaseAddress);
85 Объявляет — uint2 Data1 = MorphDataBuffer.Load2(BaseAddress + 16);
87 Объявляет — FBatchHeader Header = (FBatchHeader)0;
88 Записывает в Header.DataOffset значение Data0.x
89 Записывает в Header.IndexBits значение BitFieldExtractU32(Data0.y, 5, 0)
90 Записывает в Header.PositionBits.x значение BitFieldExtractU32(Data0.y, 5, 5)
91 Записывает в Header.PositionBits.y значение BitFieldExtractU32(Data0.y, 5, 10)
92 Записывает в Header.PositionBits.z значение BitFieldExtractU32(Data0.y, 5, 15)
93 Записывает в Header.bTangents значение BitFieldExtractU32(Data0.y, 1, 20)
94 Записывает в Header.NumElements значение Data0.y >> 21
96 Записывает в Header.IndexMin значение Data0.z
97 Записывает в Header.PositionMin значение int3(Data0.w, Data1)
99 Если (Header.bTangents)
102   Объявляет — uint4 Data2 = MorphDataBuffer.Load4(BaseAddress + 24);
103   Записывает в Header.TangentZBits.x значение BitFieldExtractU32(Data2.x, 5, 0)
104   Записывает в Header.TangentZBits.y значение BitFieldExtractU32(Data2.x, 5, 5)
105   Записывает в Header.TangentZBits.z значение BitFieldExtractU32(Data2.x, 5, 10)
106   Записывает в Header.TangentZMin значение int3(Data2.yzw)
109 Возвращает Header
```

<a id="sym-924897"></a>

## LoadLocalData

Shaders/Private/MorphTargets.usf, строка 115 · prototype

```
LoadLocalData(GroupThreadIndex)
```

Вхождение вызова · строки 115–115

```
115 В теле другой функции вызывается LoadLocalData(GroupThreadIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924898"></a>

## MortonCode2

Shaders/Private/MortonCode.ush, строка 9 · function

```
uint MortonCode2(uint x)
```

AST · строки 9–17

```
11 Обновляет x операцией &= с 0x0000ffff
12 Записывает в x значение (x ^ (x << 8)) & 0x00ff00ff
13 Записывает в x значение (x ^ (x << 4)) & 0x0f0f0f0f
14 Записывает в x значение (x ^ (x << 2)) & 0x33333333
15 Записывает в x значение (x ^ (x << 1)) & 0x55555555
16 Возвращает x
```

<a id="sym-924899"></a>

## MortonEncode

Shaders/Private/MortonCode.ush, строка 20 · function

```
uint MortonEncode(uint2 Pixel)
```

AST · строки 20–24

```
22 Объявляет — uint Morton = MortonCode2(Pixel.x) | (MortonCode2(Pixel.y) << 1);
23 Возвращает Morton
```

<a id="sym-924900"></a>

## ReverseMortonCode2

Shaders/Private/MortonCode.ush, строка 26 · function

```
uint ReverseMortonCode2(uint x)
```

AST · строки 26–34

```
28 Обновляет x операцией &= с 0x55555555
29 Записывает в x значение (x ^ (x >> 1)) & 0x33333333
30 Записывает в x значение (x ^ (x >> 2)) & 0x0f0f0f0f
31 Записывает в x значение (x ^ (x >> 4)) & 0x00ff00ff
32 Записывает в x значение (x ^ (x >> 8)) & 0x0000ffff
33 Возвращает x
```

<a id="sym-924901"></a>

## MortonDecode

Shaders/Private/MortonCode.ush, строка 37 · function

```
uint2 MortonDecode(uint Morton)
```

AST · строки 37–41

```
39 Объявляет — uint2 Pixel = uint2(ReverseMortonCode2(Morton), ReverseMortonCode2(Morton >> 1));
40 Возвращает Pixel
```

<a id="sym-924902"></a>

## MortonCode3

Shaders/Private/MortonCode.ush, строка 43 · function

```
uint MortonCode3(uint x)
```

AST · строки 43–51

```
45 Обновляет x операцией &= с 0x000003ff
46 Записывает в x значение (x ^ (x << 16)) & 0xff0000ff
47 Записывает в x значение (x ^ (x << 8)) & 0x0300f00f
48 Записывает в x значение (x ^ (x << 4)) & 0x030c30c3
49 Записывает в x значение (x ^ (x << 2)) & 0x09249249
50 Возвращает x
```

<a id="sym-924903"></a>

## ReverseMortonCode3

Shaders/Private/MortonCode.ush, строка 53 · function

```
uint ReverseMortonCode3(uint x)
```

AST · строки 53–61

```
55 Обновляет x операцией &= с 0x09249249
56 Записывает в x значение (x ^ (x >> 2)) & 0x030c30c3
57 Записывает в x значение (x ^ (x >> 4)) & 0x0300f00f
58 Записывает в x значение (x ^ (x >> 8)) & 0xff0000ff
59 Записывает в x значение (x ^ (x >> 16)) & 0x000003ff
60 Возвращает x
```

<a id="sym-924904"></a>

## SCREEN_PASS_TEXTURE_VIEWPORT

Shaders/Private/MotionBlur/MotionBlurApply.usf, строка 84 · prototype

```
Color SCREEN_PASS_TEXTURE_VIEWPORT(Velocity)
```

[Одноимённые определения макроса](macros.md#macro-1765)

<a id="sym-924905"></a>

## NormalizeAccumulator

Shaders/Private/MotionBlur/MotionBlurApply.usf, строка 160 · function

```
float NormalizeAccumulator(float Accumulator,mb_half AccumulatorWeight)
```

AST · строки 160–163

```
162 Возвращает -min(-Accumulator * rcp(AccumulatorWeight), mb_half(0.0))
```

<a id="sym-924906"></a>

## NormalizeAccumulator

Shaders/Private/MotionBlur/MotionBlurApply.usf, строка 165 · function

```
float4 NormalizeAccumulator(float4 Accumulator,float AccumulatorWeight)
```

AST · строки 165–168

```
167 Возвращает -min(-Accumulator * rcp(AccumulatorWeight), float(0.0))
```

<a id="sym-924907"></a>

## NormalizeAccumulator

Shaders/Private/MotionBlur/MotionBlurApply.usf, строка 172 · function

```
mb_half NormalizeAccumulator(mb_half Accumulator,mb_half AccumulatorWeight)
```

AST · строки 172–175

```
174 Возвращает -min(-Accumulator * rcp(AccumulatorWeight), mb_half(0.0))
```

<a id="sym-924908"></a>

## NormalizeAccumulator

Shaders/Private/MotionBlur/MotionBlurApply.usf, строка 177 · function

```
mb_half4 NormalizeAccumulator(mb_half4 Accumulator,mb_half AccumulatorWeight)
```

AST · строки 177–180

```
179 Возвращает -min(-Accumulator * rcp(AccumulatorWeight), mb_half(0.0))
```

<a id="sym-924909"></a>

## NormalizeAccumulatorWithHoleFill

Shaders/Private/MotionBlur/MotionBlurApply.usf, строка 184 · function

```
void NormalizeAccumulatorWithHoleFill(mb_half4 Color,mb_half ColorWeight,mb_half HoleFillWeight,mb_half DepthAware,mb_half4 HoleFillingColor,mb_half InvSampleCount,out mb_half4 ColorOutput,out mb_half OpacityOutput,out bool bValidColorOutput)
```

AST · строки 184–201

```
195 Записывает в OpacityOutput значение min(saturate(ColorWeight * InvSampleCount * mb_half(2)), (DepthAware * InvSampleCount * mb_half(2)))
197 Объявляет — mb_half4 FinalAccumulator = Color + HoleFillWeight * HoleFillingColor;
199 Записывает в ColorOutput значение NormalizeAccumulator(FinalAccumulator, ColorWeight + HoleFillWeight)
200 Записывает в bValidColorOutput значение (ColorWeight + HoleFillWeight) > mb_half(0.0)
```

<a id="sym-924910"></a>

## ComputeSampleHoleFillWeight

Shaders/Private/MotionBlur/MotionBlurApply.usf, строка 205 · function

```
mb_half ComputeSampleHoleFillWeight(mb_half CenterDepth,mb_half SampleDepth,mb_half DepthScale)
```

AST · строки 205–208

```
207 Возвращает saturate(DepthScale * (SampleDepth - CenterDepth))
```

<a id="sym-924911"></a>

## ComputeSampleConvolutionWeight

Shaders/Private/MotionBlur/MotionBlurApply.usf, строка 211 · function

```
mb_half ComputeSampleConvolutionWeight(mb_half SampleDepth,mb_half SampleSpreadLength,mb_half SampleVelocityAngle,mb_half OffsetLength,mb_half BlurAngle,mb_half PixelToSampleScale)
```

AST · строки 211–226

```
216 Объявляет — mb_half SpreadWeights = saturate(PixelToSampleScale * SampleSpreadLength - max(OffsetLength - mb_half(1), mb_half(0)));
219 Ветка препроцессора — #if CONFIG_MAX_RANGE_SIZE > 1
220   Объявляет — mb_half DirectionWeights = saturate(mb_half(1.0) - max(GetPolarRelativeAngle(SampleVelocityAngle, BlurAngle) - mb_half(0.1), mb_half(0.0)) * mb_half(4.0));
221   Ветка препроцессора — #else
222     Объявляет — mb_half DirectionWeights = mb_half(1.0);
225 Возвращает SpreadWeights * DirectionWeights
```

<a id="sym-924912"></a>

## ComputeCenterOrSampleWeight

Shaders/Private/MotionBlur/MotionBlurApply.usf, строка 229 · function

```
mb_half ComputeCenterOrSampleWeight(mb_half CenterDepth,mb_half CenterSpreadLength,mb_half CenterVelocityAngle,mb_half SampleDepth,mb_half SampleSpreadLength,mb_half SampleVelocityAngle,mb_half OffsetLength,mb_half BlurAngle,mb_half PixelToSampleScale,mb_half DepthScale)
```

AST · строки 229–249

```
235 Объявляет — mb_half CenterWeight = saturate(0.5 + DepthScale * (SampleDepth - CenterDepth));
238 Объявляет — mb_half SampleWeight = saturate(0.5 - DepthScale * (SampleDepth - CenterDepth));
240 Объявляет — mb_half CenterConvolutionWeight = ComputeSampleConvolutionWeight( CenterDepth, CenterSpreadLength, CenterVelocityAngle, OffsetLength, BlurAngle, PixelToSampleScale);
244 Объявляет — mb_half SampleConvolutionWeight = ComputeSampleConvolutionWeight( SampleDepth, SampleSpreadLength, SampleVelocityAngle, OffsetLength, BlurAngle, PixelToSampleScale);
248 Возвращает CenterWeight * CenterConvolutionWeight + SampleWeight * SampleConvolutionWeight
```

<a id="sym-924913"></a>

## GetVelocityLengthPixels

Shaders/Private/MotionBlur/MotionBlurApply.usf, строка 252 · function

```
mb_half GetVelocityLengthPixels(mb_half2 EncodedVelocity)
```

AST · строки 252–256

```
255 Возвращает EncodedVelocity.x
```

<a id="sym-924914"></a>

## ApplyLensDistortionOnTranslucencyUV

Shaders/Private/MotionBlur/MotionBlurApply.usf, строка 258 · function

```
float2 ApplyLensDistortionOnTranslucencyUV(float2 SeparateTranslucencyUV)
```

AST · строки 258–264

```
260 Объявляет — float2 DistortedViewportUV = ApplyScreenTransform(SeparateTranslucencyUV, SeparateTranslucencyUVToViewportUV);
261 Объявляет — float2 UndistortedViewportUV = ApplyLensDistortionOnViewportUV(UndistortingDisplacementTexture, UndistortingDisplacementSampler, DistortedViewportUV);
263 Возвращает ApplyScreenTransform(UndistortedViewportUV, ViewportUVToSeparateTranslucencyUV)
```

<a id="sym-924915"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/MotionBlur/MotionBlurApply.usf, строка 361 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-924916"></a>

## InterlockedMax

Shaders/Private/MotionBlur/MotionBlurApply.usf, строка 363 · prototype

```
InterlockedMax(SharedSampleCount,RecommendedSampleCount)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 222](symbols-0919.md#sym-918530) · [строка 465](symbols-0920.md#sym-919423) · [строка 121](symbols-0921.md#sym-920356) · [строка 845](symbols-0922.md#sym-921327)

<a id="sym-924917"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/MotionBlur/MotionBlurApply.usf, строка 366 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-924918"></a>

## NormalizeAccumulatorWithHoleFill

Shaders/Private/MotionBlur/MotionBlurApply.usf, строка 660 · prototype

```
NormalizeAccumulatorWithHoleFill(DirectionalColor[0],DirectionalColorWeight[0],HoleFillWeightAccum[0],DepthAwareWeight[0],NormalizedHoleFillColor0,InvDirectionSampleCount,NormalizedColor0,Opacity0,bValidColorOutput0)
```

Реализация для этой записи пока не установлена.

<a id="sym-924919"></a>

## NormalizeAccumulatorWithHoleFill

Shaders/Private/MotionBlur/MotionBlurApply.usf, строка 675 · prototype

```
NormalizeAccumulatorWithHoleFill(DirectionalColor[1],DirectionalColorWeight[1],HoleFillWeightAccum[1],DepthAwareWeight[1],NormalizedHoleFillColor1,InvDirectionSampleCount,NormalizedColor1,Opacity1,bValidColorOutput1)
```

Реализация для этой записи пока не установлена.

<a id="sym-924920"></a>

## MinMaxLength

Shaders/Private/MotionBlur/MotionBlurCommon.ush, строка 111 · function

```
float4 MinMaxLength(float4 v0,float4 v1)
```

AST · строки 111–116

```
113 Объявляет — float2 Min = dot(v0.xy, v0.xy) < dot(v1.xy, v1.xy) ? v0.xy : v1.xy;
114 Объявляет — float2 Max = dot(v0.zw, v0.zw) > dot(v1.zw, v1.zw) ? v0.zw : v1.zw;
115 Возвращает float4(Min, Max)
```

<a id="sym-924921"></a>

## MinMaxLengthPolar

Shaders/Private/MotionBlur/MotionBlurCommon.ush, строка 118 · function

```
float4 MinMaxLengthPolar(float4 v0,float4 v1)
```

AST · строки 118–123

```
120 Объявляет — float2 Min = v0.x < v1.x ? v0.xy : v1.xy;
121 Объявляет — float2 Max = v0.z > v1.z ? v0.zw : v1.zw;
122 Возвращает float4(Min, Max)
```

<a id="sym-924922"></a>

## CartesianToPolar

Shaders/Private/MotionBlur/MotionBlurCommon.ush, строка 125 · function

```
float2 CartesianToPolar(float2 Velocity)
```

AST · строки 125–130

```
127 Объявляет — float Length = length(Velocity);
128 Объявляет — float Angle = Length > 0.0 ? atan2Fast(Velocity.y, Velocity.x) : 0.0;
129 Возвращает float2(Length, Angle)
```

<a id="sym-924923"></a>

## PolarToCartesian

Shaders/Private/MotionBlur/MotionBlurCommon.ush, строка 132 · function

```
float2 PolarToCartesian(float2 Velocity)
```

AST · строки 132–138

```
134 Объявляет — float Length = Velocity.x;
135 Объявляет — float Angle = Velocity.y;
136 Вызывает sincos(Angle, Velocity.y, Velocity.x)
137 Возвращает Velocity * Length
```

<a id="sym-924924"></a>

## GetPolarRelativeAngle

Shaders/Private/MotionBlur/MotionBlurCommon.ush, строка 140 · function

```
float GetPolarRelativeAngle(float V0,float V1)
```

AST · строки 140–150

```
142 Объявляет — float AbsDiff = abs(V0 - V1);
144 Если (AbsDiff > PI)
146   Записывает в AbsDiff значение 2.0 * PI - AbsDiff
149 Возвращает AbsDiff
```

<a id="sym-924925"></a>

## GetMaxPolarvelocity

Shaders/Private/MotionBlur/MotionBlurCommon.ush, строка 152 · function

```
float2 GetMaxPolarvelocity(float2 V0,float2 V1)
```

AST · строки 152–155

```
154 Возвращает V0.x > V1.x ? V0 : V1
```

<a id="sym-924926"></a>

## GetMinPolarvelocity

Shaders/Private/MotionBlur/MotionBlurCommon.ush, строка 157 · function

```
float2 GetMinPolarvelocity(float2 V0,float2 V1)
```

AST · строки 157–160

```
159 Возвращает V0.x > V1.x ? V1 : V0
```

<a id="sym-924927"></a>

## GetMaxPolarvelocity

Shaders/Private/MotionBlur/MotionBlurCommon.ush, строка 162 · function

```
float2 GetMaxPolarvelocity(float2 V0,float2 V1,float2 V2)
```

AST · строки 162–165

```
164 Возвращает GetMaxPolarvelocity(GetMaxPolarvelocity(V0, V1), V2)
```

<a id="sym-924928"></a>

## SetupPolarVelocityRange

Shaders/Private/MotionBlur/MotionBlurCommon.ush, строка 176 · function

```
FVelocityRange SetupPolarVelocityRange(float2 PolarVelocity)
```

AST · строки 176–187

```
178 Объявляет — FVelocityRange V;
179 Записывает в V.Max[0] значение PolarVelocity
181 Ветка препроцессора — #if CONFIG_MAX_RANGE_SIZE > 1
182   Записывает в V.Max[1] значение 0.0
185 Записывает в V.Min значение PolarVelocity
186 Возвращает V
```

<a id="sym-924929"></a>

## ReducePolarVelocityRange

Shaders/Private/MotionBlur/MotionBlurCommon.ush, строка 189 · function

```
FVelocityRange ReducePolarVelocityRange(FVelocityRange V0,FVelocityRange V1)
```

AST · строки 189–208

```
191 Объявляет — FVelocityRange V;
192 Записывает в V.Max[0] значение GetMaxPolarvelocity(V0.Max[0], V1.Max[0])
194 Ветка препроцессора — #if CONFIG_MAX_RANGE_SIZE > 1
195   Если (GetPolarRelativeAngle(V0.Max[0].y, V1.Max[0].y) < ((PI / 180) * 5.0) || 0)
197     Записывает в V.Max[1] значение GetMaxPolarvelocity(V0.Max[1], V1.Max[1])
199   Иначе
201     Записывает в V.Max[1] значение GetMaxPolarvelocity(GetMinPolarvelocity(V0.Max[0], V1.Max[0]), V0.Max[1], V1.Max[1])
205 Записывает в V.Min значение GetMinPolarvelocity(V0.Min, V1.Min)
207 Возвращает V
```

<a id="sym-924930"></a>

## CartesianToPolar

Shaders/Private/MotionBlur/MotionBlurCommon.ush, строка 210 · function

```
FVelocityRange CartesianToPolar(FVelocityRange CartesianRange)
```

AST · строки 210–219

```
212 Объявляет — FVelocityRange PolarRange;
213 Записывает в PolarRange.Max[0] значение CartesianToPolar(CartesianRange.Max[0])
214 Ветка препроцессора — #if CONFIG_MAX_RANGE_SIZE > 1
215   Записывает в PolarRange.Max[1] значение CartesianToPolar(CartesianRange.Max[1])
217 Записывает в PolarRange.Min значение CartesianToPolar(CartesianRange.Min)
218 Возвращает PolarRange
```

<a id="sym-924931"></a>

## PolarToCartesian

Shaders/Private/MotionBlur/MotionBlurCommon.ush, строка 221 · function

```
FVelocityRange PolarToCartesian(FVelocityRange PolarRange)
```

AST · строки 221–230

```
223 Объявляет — FVelocityRange CartesianRange;
224 Записывает в CartesianRange.Max[0] значение PolarToCartesian(PolarRange.Max[0])
225 Ветка препроцессора — #if CONFIG_MAX_RANGE_SIZE > 1
226   Записывает в CartesianRange.Max[1] значение PolarToCartesian(PolarRange.Max[1])
228 Записывает в CartesianRange.Min значение PolarToCartesian(PolarRange.Min)
229 Возвращает CartesianRange
```

<a id="sym-924932"></a>

## StoreVelocityRange

Shaders/Private/MotionBlur/MotionBlurCommon.ush, строка 232 · function

```
void StoreVelocityRange(RWTexture2DArray<float4> VelocityFlatTextureArray,uint2 PixelCoord,FVelocityRange CartesianRange)
```

AST · строки 232–241

```
237 Записывает в VelocityFlatTextureArray[uint3(PixelCoord, 0)] значение float4(CartesianRange.Min, CartesianRange.Max[0])
238 Ветка препроцессора — #if CONFIG_MAX_RANGE_SIZE > 1
239   Записывает в VelocityFlatTextureArray[uint3(PixelCoord, 1)] значение float4(CartesianRange.Max[1], 0.0, 0.0)
```

<a id="sym-924933"></a>

## DecodeVelocityRange

Shaders/Private/MotionBlur/MotionBlurCommon.ush, строка 243 · function

```
FVelocityRange DecodeVelocityRange(float4 Raw0,float4 Raw1)
```

AST · строки 243–254

```
247 Объявляет — FVelocityRange CartesianRange;
248 Записывает в CartesianRange.Max[0] значение Raw0.zw
249 Ветка препроцессора — #if CONFIG_MAX_RANGE_SIZE > 1
250   Записывает в CartesianRange.Max[1] значение Raw1.xy
252 Записывает в CartesianRange.Min значение Raw0.xy
253 Возвращает CartesianRange
```

<a id="sym-924934"></a>

## LoadVelocityRange

Shaders/Private/MotionBlur/MotionBlurCommon.ush, строка 256 · function

```
FVelocityRange LoadVelocityRange(Texture2D<float4> VelocityFlatTexture_0,Texture2D<float4> VelocityTileTexture_1,uint2 PixelCoord)
```

AST · строки 256–265

```
261 Объявляет — float4 Raw0 = VelocityFlatTexture_0[PixelCoord];
262 Объявляет — float4 Raw1 = VelocityTileTexture_1[PixelCoord];
264 Возвращает DecodeVelocityRange(Raw0, Raw1)
```

<a id="sym-924935"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/MotionBlur/MotionBlurFilterTileClassify.usf, строка 132 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-924936"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/MotionBlur/MotionBlurFilterTileClassify.usf, строка 141 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-924937"></a>

## InterlockedAdd

Shaders/Private/MotionBlur/MotionBlurFilterTileClassify.usf, строка 147 · prototype

```
InterlockedAdd(TileListsSizeOutput[GroupThreadIndex],SharedTileCount[GroupThreadIndex],GlobalGroupAllocation)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 464](symbols-0919.md#sym-918531) · [строка 754](symbols-0919.md#sym-918536) · [строка 269](symbols-0920.md#sym-919421) · [строка 20](symbols-0921.md#sym-920023)

<a id="sym-924938"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/MotionBlur/MotionBlurFilterTileClassify.usf, строка 152 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-924939"></a>

## SCREEN_PASS_TEXTURE_VIEWPORT

Shaders/Private/MotionBlur/MotionBlurTileGather.usf, строка 10 · prototype

```
SCREEN_PASS_TEXTURE_VIEWPORT(VelocityTile)
```

[Одноимённые определения макроса](macros.md#macro-1765)

<a id="sym-924940"></a>

## StoreVelocityRange

Shaders/Private/MotionBlur/MotionBlurTileGather.usf, строка 89 · prototype

```
StoreVelocityRange(OutVelocityTileArray,PixelPos,PolarToCartesian (VelocityPolarRange))
```

Вхождение вызова · строки 89–89

```
89 В теле другой функции вызывается StoreVelocityRange(OutVelocityTileArray, PixelPos, PolarToCartesian(VelocityPolarRange)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924941"></a>

## SCREEN_PASS_TEXTURE_VIEWPORT

Shaders/Private/MotionBlur/MotionBlurTileScatter.usf, строка 16 · prototype

```
SCREEN_PASS_TEXTURE_VIEWPORT(VelocityTile)
```

[Одноимённые определения макроса](macros.md#macro-1765)

<a id="sym-924942"></a>

## SCREEN_PASS_TEXTURE_VIEWPORT

Shaders/Private/MotionBlur/MotionBlurVelocityFlatten.usf, строка 28 · prototype

```
SCREEN_PASS_TEXTURE_VIEWPORT(Velocity)
```

[Одноимённые определения макроса](macros.md#macro-1765)

<a id="sym-924943"></a>

## GetCameraMotionVelocity

Shaders/Private/MotionBlur/MotionBlurVelocityFlatten.usf, строка 48 · function

```
float2 GetCameraMotionVelocity(uint2 DispatchThreadId,float Depth,float4x4 ClipToPrevClip)
```

AST · строки 48–57

```
51 Объявляет — float2 ViewportUV = ((float2)DispatchThreadId.xy + 0.5) / Velocity_ViewportSize;
52 Объявляет — float2 ScreenPos = 2 * float2(ViewportUV.x, 1 - ViewportUV.y) - 1;
53 Объявляет — float4 ThisClip = float4(ScreenPos, Depth, 1);
54 Объявляет — float4 PrevClip = mul(ThisClip, ClipToPrevClip);
55 Объявляет — float2 PrevScreen = PrevClip.xy / PrevClip.w;
56 Возвращает AdjustClipToPrevClipForProjectionType(ScreenPos - PrevScreen, Depth)
```

<a id="sym-924944"></a>

## PreprocessVelocityForMotionBlur

Shaders/Private/MotionBlur/MotionBlurVelocityFlatten.usf, строка 59 · function

```
float2 PreprocessVelocityForMotionBlur(uint2 DispatchThreadId,float DeviceZ,float2 Velocity,float2 CameraMotionVelocity)
```

AST · строки 59–74

```
61 Вложенное определение — FLATTEN
67 Вложенное определение — BRANCH
73 Возвращает Velocity
```

<a id="sym-924945"></a>

## ReduceVelocityFlattenTile

Shaders/Private/MotionBlur/MotionBlurVelocityFlatten.usf, строка 148 · prototype

```
ReduceVelocityFlattenTile(GroupIndex,Velocity,VelocityPolarRange,VelocityPolar)
```

Вхождение вызова · строки 148–148

```
148 В теле другой функции вызывается ReduceVelocityFlattenTile(GroupIndex, Velocity, /* out */ VelocityPolarRange, /* out */ VelocityPolar). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924946"></a>

## StoreVelocityRange

Shaders/Private/MotionBlur/MotionBlurVelocityFlatten.usf, строка 159 · prototype

```
StoreVelocityRange(OutVelocityTileArray,OutputPos,PolarToCartesian (VelocityPolarRange))
```

Вхождение вызова · строки 159–159

```
159 В теле другой функции вызывается StoreVelocityRange(OutVelocityTileArray, OutputPos, PolarToCartesian(VelocityPolarRange)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-924947"></a>

## WritePolarVelocityRangeToLDS

Shaders/Private/MotionBlur/MotionBlurVelocityFlatten.ush, строка 25 · function

```
void WritePolarVelocityRangeToLDS(uint LDSSlotId,FVelocityRange V)
```

AST · строки 25–32

```
27 Записывает в SharedArray0[LDSSlotId] значение float4(V.Max[0], V.Min)
29 Ветка препроцессора — #if CONFIG_MAX_RANGE_SIZE > 1
30   Записывает в SharedArray1[LDSSlotId] значение V.Max[1]
```

<a id="sym-924948"></a>

## ReadPolarVelocityRangeFromLDS

Shaders/Private/MotionBlur/MotionBlurVelocityFlatten.ush, строка 34 · function

```
FVelocityRange ReadPolarVelocityRangeFromLDS(uint LDSSlotId)
```

AST · строки 34–43

```
36 Объявляет — FVelocityRange V;
37 Записывает в V.Max[0] значение SharedArray0[LDSSlotId].xy
38 Ветка препроцессора — #if CONFIG_MAX_RANGE_SIZE > 1
39   Записывает в V.Max[1] значение SharedArray1[LDSSlotId].xy
41 Записывает в V.Min значение SharedArray0[LDSSlotId].zw
42 Возвращает V
```

<a id="sym-924949"></a>

## VelocityFlattenStep

Shaders/Private/MotionBlur/MotionBlurVelocityFlatten.ush, строка 45 · function

```
void VelocityFlattenStep(uint GroupIndex,const uint GroupSize,inout FVelocityRange V)
```

AST · строки 45–65

```
47 Если (GroupIndex < GroupSize)
49   Объявляет — FVelocityRange V1 = ReadPolarVelocityRangeFromLDS(GroupIndex + GroupSize);
56   Записывает в V значение ReducePolarVelocityRange(V, V1)
63   Вызывает WritePolarVelocityRangeToLDS(GroupIndex, V)
```

<a id="sym-924950"></a>

## ReduceVelocityFlattenTile

Shaders/Private/MotionBlur/MotionBlurVelocityFlatten.ush, строка 67 · function

```
void ReduceVelocityFlattenTile(uint GroupIndex,float2 Velocity,out FVelocityRange OutVelocityPolarRange,out float2 VelocityPolar)
```

AST · строки 67–135

```
69 Обновляет Velocity операцией *= с VelocityScale
71 Записывает в VelocityPolar значение CartesianToPolar(Velocity)
74 Если (any(isnan(VelocityPolar)))
76   Записывает в VelocityPolar значение float2(0.0f, 0.0f)
80 Записывает в VelocityPolar.x значение min(VelocityPolar.x, VelocityMax)
82 Объявляет — FVelocityRange VelocityPolarRange = SetupPolarVelocityRange(VelocityPolar);
84 Вызывает WritePolarVelocityRangeToLDS(GroupIndex, VelocityPolarRange)
86 Вызывает GroupMemoryBarrierWithGroupSync()
88 Ветка препроцессора — #if VELOCITY_FLATTEN_THREAD_COUNT > 512
89   Вызывает VelocityFlattenStep(GroupIndex, /* GroupSize = */ 512, /* inout */ VelocityPolarRange)
90   Вызывает GroupMemoryBarrierWithGroupSync()
92 Ветка препроцессора — #if VELOCITY_FLATTEN_THREAD_COUNT > 256
93   Вызывает VelocityFlattenStep(GroupIndex, /* GroupSize = */ 256, /* inout */ VelocityPolarRange)
94   Вызывает GroupMemoryBarrierWithGroupSync()
96 Ветка препроцессора — #if VELOCITY_FLATTEN_THREAD_COUNT > 128
97   Вызывает VelocityFlattenStep(GroupIndex, /* GroupSize = */ 128, /* inout */ VelocityPolarRange)
98   Вызывает GroupMemoryBarrierWithGroupSync()
100 Ветка препроцессора — #if VELOCITY_FLATTEN_THREAD_COUNT > 64
101   Вызывает VelocityFlattenStep(GroupIndex, /* GroupSize = */ 64, /* inout */ VelocityPolarRange)
102   Вызывает GroupMemoryBarrierWithGroupSync()
105 Ветка препроцессора — #if FEATURE_LEVEL >= FEATURE_LEVEL_SM6 || PLATFORM_SUPPORTS_SM6_0_WAVE_OPERATIONS
106   Объявляет — const uint LaneCount = WaveGetLaneCount();
107   Ветка препроцессора — #else
109     Объявляет — const uint LaneCount = 0u;
112 Вызывает VelocityFlattenStep(GroupIndex, /* GroupSize = */ 32, /* inout */ VelocityPolarRange)
113 Если (LaneCount < 32)
115   Вызывает GroupMemoryBarrierWithGroupSync()
118 Вызывает VelocityFlattenStep(GroupIndex, /* GroupSize = */ 16, /* inout */ VelocityPolarRange)
119 Если (LaneCount < 16)
121   Вызывает GroupMemoryBarrierWithGroupSync()
124 Вызывает VelocityFlattenStep(GroupIndex, /* GroupSize = */ 8, /* inout */ VelocityPolarRange)
125 Если (LaneCount < 8)
127   Вызывает GroupMemoryBarrierWithGroupSync()
130 Вызывает VelocityFlattenStep(GroupIndex, /* GroupSize = */ 4, /* inout */ VelocityPolarRange)
131 Вызывает VelocityFlattenStep(GroupIndex, /* GroupSize = */ 2, /* inout */ VelocityPolarRange)
132 Вызывает VelocityFlattenStep(GroupIndex, /* GroupSize = */ 1, /* inout */ VelocityPolarRange)
134 Записывает в OutVelocityPolarRange значение VelocityPolarRange
```

<a id="sym-924951"></a>

## EncodeVelocityFlatten

Shaders/Private/MotionBlur/MotionBlurVelocityFlatten.ush, строка 137 · function

```
float3 EncodeVelocityFlatten(float2 VelocityPolar,float DeviceZ)
```

AST · строки 137–145

```
140 Объявляет — float2 EncodedPolarVelocity;
141 Записывает в EncodedPolarVelocity.x значение VelocityPolar.x
142 Записывает в EncodedPolarVelocity.y значение VelocityPolar.y * (0.5 / PI) + 0.5
144 Возвращает float3(EncodedPolarVelocity, ConvertFromDeviceZ(DeviceZ)).xyz
```

<a id="sym-924952"></a>

## SCREEN_PASS_TEXTURE_VIEWPORT

Shaders/Private/MotionBlur/MotionBlurVisualize.usf, строка 24 · prototype

```
SCREEN_PASS_TEXTURE_VIEWPORT(Velocity)
```

[Одноимённые определения макроса](macros.md#macro-1765)

<a id="sym-924953"></a>

## OverrideWithTestChart

Shaders/Private/MotionBlur/MotionBlurVisualize.usf, строка 61 · function

```
void OverrideWithTestChart(float2 ScreenPos,inout float2 ObjectVelocity,inout float2 BackgroundVelocity,inout float4 Color,inout float AvgObject)
```

AST · строки 61–115

```
63 Ветка препроцессора — #if MOTIONBLUR_TESTCHART == 1
65   Объявляет — float2 PixelPos = ScreenPos * Velocity_ScreenPosToViewportScale.xy + Velocity_ScreenPosToViewportBias - 25;
66   Объявляет — float3 BackgroundColor = lerp(0.0, 0.3f, PseudoRandom(PixelPos));
67   Объявляет — float3 ForegroundColor = lerp(float3(1, 0, 0), float3(1, 1, 0), PseudoRandom(PixelPos));
69   Объявляет — int2 tile = (int2)floor(PixelPos / 12.0f);
70   Объявляет — int2 experiment = (int2)floor(tile / 5.0f);
72   Если (experiment.x >= 0 && experiment.y >= 0 && experiment.x < 10 && experiment.y < 5)
74     Объявляет — int2 localtile = uint2(tile) % 5;
76     Объявляет — bool bForeground = localtile.x == 2 && localtile.y == 2;
78     Записывает в Color.rgb значение bForeground ? ForegroundColor : BackgroundColor
81     Записывает в Color.a значение bForeground ? 100.0f : 1000.0f
83     Объявляет — bool bLeftSide = experiment.x < 5;
85     Если (!bLeftSide)
87       Обновляет experiment.x операцией -= с 5
90     Объявляет — float ForegroundAngle = (experiment.x - 1) * (6.283f / 12);
91     Объявляет — float BackgroundAngle = (experiment.y - 1) * (6.283f / 12) + 3.1415f/2;
94     Объявляет — float ForegroundR = pow(experiment.x / 5.0f, 2);
95     Объявляет — float BackgroundR = pow(experiment.y / 5.0f, 2);
97     Объявляет — float2 ForegroundXY = ForegroundR * float2(sin(ForegroundAngle), cos(ForegroundAngle));
98     Объявляет — float2 BackgroundXY = BackgroundR * float2(sin(BackgroundAngle), cos(BackgroundAngle));
100     Записывает в BackgroundVelocity.xy значение BackgroundXY
102     Если (bLeftSide)
104       Записывает в ObjectVelocity.xy значение ForegroundXY
105       Записывает в AvgObject значение bForeground
107     Иначе
109       Записывает в ObjectVelocity.xy значение bForeground ? ForegroundXY : BackgroundXY
110       Записывает в AvgObject значение 1.0f
```

<a id="sym-924954"></a>

## PeriodicWorldPosition

Shaders/Private/MotionBlur/MotionBlurVisualize.usf, строка 118 · function

```
float3 PeriodicWorldPosition(float3 TranslatedWorldPosition,float Scale)
```

AST · строки 118–122

```
120 Объявляет — float3 Offset = -DFFmodByPow2Demote(PrimaryView.PreViewTranslation, Scale);
121 Возвращает (TranslatedWorldPosition + Offset) / Scale
```

<a id="sym-924955"></a>

## Compute3DCheckerBoard

Shaders/Private/MotionBlur/MotionBlurVisualize.usf, строка 126 · function

```
float Compute3DCheckerBoard(float3 Pos)
```

AST · строки 126–130

```
128 Объявляет — float3 TiledWorldPos = frac(Pos) > 0.5f;
129 Возвращает (float)((uint)dot(float3(1,1,1), TiledWorldPos) % 2)
```

<a id="sym-924956"></a>

## SCREEN_PASS_TEXTURE_VIEWPORT

Shaders/Private/MotionBlur/VisualizeMotionVectors.usf, строка 21 · prototype

```
Color SCREEN_PASS_TEXTURE_VIEWPORT(Velocity)
```

[Одноимённые определения макроса](macros.md#macro-1765)

<a id="sym-924957"></a>

## ComputeStaticVelocity

Shaders/Private/MotionBlur/VisualizeMotionVectors.usf, строка 38 · function

```
float2 ComputeStaticVelocity(float2 ScreenPos,float DeviceZ)
```

AST · строки 38–46

```
40 Объявляет — float3 PosN = float3(ScreenPos, DeviceZ);
42 Объявляет — float4 ThisClip = float4(PosN, 1);
43 Объявляет — float4 PrevClip = mul( ThisClip, View.ClipToPrevClip );
44 Объявляет — float2 PrevScreen = PrevClip.xy / PrevClip.w;
45 Возвращает AdjustClipToPrevClipForProjectionType(PosN.xy - PrevScreen, DeviceZ)
```

<a id="sym-924958"></a>

## FNaniteTangentBasis::DeriveTangentY

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 38 · function

```
float3 FNaniteTangentBasis::DeriveTangentY()
```

AST · строки 38–42

```
41 Возвращает cross(TangentZ, TangentXAndSign.xyz) * TangentXAndSign.w
```

<a id="sym-924959"></a>

## FNaniteTangentBasis::RecalculateTangentX

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 44 · function

```
void FNaniteTangentBasis::RecalculateTangentX()
```

AST · строки 44–50

```
48 Объявляет — const float3 TangentY = DeriveTangentY();
49 Записывает в TangentXAndSign.xyz значение cross(TangentY, TangentZ) * TangentXAndSign.w
```

<a id="sym-924960"></a>

## FNaniteTangentBasis::Normalize

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 52 · function

```
void FNaniteTangentBasis::Normalize()
```

AST · строки 52–56

```
54 Записывает в TangentXAndSign.xyz значение normalize(TangentXAndSign.xyz)
55 Записывает в TangentZ значение normalize(TangentZ)
```

<a id="sym-924961"></a>

## MakeTangentBasis

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 59 · function

```
FNaniteTangentBasis MakeTangentBasis(FNaniteRawAttributeData RawAttributeData)
```

AST · строки 59–65

```
61 Объявляет — FNaniteTangentBasis TangentBasis;
62 Записывает в TangentBasis.TangentXAndSign значение RawAttributeData.TangentXAndSign
63 Записывает в TangentBasis.TangentZ значение RawAttributeData.TangentZ
64 Возвращает TangentBasis
```

<a id="sym-924962"></a>

## WaveReadLaneAt

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 68 · function

```
FNaniteTangentBasis WaveReadLaneAt(FNaniteTangentBasis In,uint SrcIndex)
```

AST · строки 68–74

```
70 Объявляет — FNaniteTangentBasis Out;
71 Записывает в Out.TangentXAndSign значение WaveReadLaneAt(In.TangentXAndSign, SrcIndex)
72 Записывает в Out.TangentZ значение WaveReadLaneAt(In.TangentZ, SrcIndex)
73 Возвращает Out
```

<a id="sym-924963"></a>

## WaveReadLaneAt

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 77 · function

```
FNaniteRawAttributeData WaveReadLaneAt(FNaniteRawAttributeData In,uint SrcIndex)
```

AST с фрагментами · строки 77–90

```
79 Объявляет — FNaniteRawAttributeData Out;
80 Записывает в Out.TangentXAndSign значение WaveReadLaneAt(In.TangentXAndSign, SrcIndex)
81 Записывает в Out.TangentZ значение WaveReadLaneAt(In.TangentZ, SrcIndex)
82 Записывает в Out.CurveRadius значение WaveReadLaneAt(In.CurveRadius, SrcIndex)
83 Записывает в Out.Color значение WaveReadLaneAt(In.Color, SrcIndex)
84 Объявляет — UNROLL for (uint i = 0;
85 Операция — i < NANITE_MAX_UVS
85 Фрагмент с неоднозначным синтаксисом — ++i)
87 Записывает в Out.TexCoords[i] значение WaveReadLaneAt(In.TexCoords[i], SrcIndex)
89 Возвращает Out
```

<a id="sym-924964"></a>

## UnpackUVHeader

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 109 · function

```
FUVHeader UnpackUVHeader(uint2 Data)
```

AST · строки 109–122

```
111 Объявляет — FUVHeader Range;
113 Записывает в Range.NumBits.x значение BitFieldExtractU32(Data.x, 5, 0)
114 Записывает в Range.Min.x значение Data.x >> 5
116 Записывает в Range.NumBits.y значение BitFieldExtractU32(Data.y, 5, 0)
117 Записывает в Range.Min.y значение Data.y >> 5
119 Записывает в Range.NumMantissaBits значение NANITE_UV_FLOAT_NUM_MANTISSA_BITS
121 Возвращает Range
```

<a id="sym-924965"></a>

## GetUVHeader

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 124 · function

```
FUVHeader GetUVHeader(ByteAddressBuffer InputBuffer,uint StartOffset,uint Index)
```

AST · строки 124–128

```
126 Объявляет — uint2 Data = InputBuffer.Load2(StartOffset + Index * SIZEOF_PACKED_UV_HEADER);
127 Возвращает UnpackUVHeader(Data)
```

<a id="sym-924966"></a>

## GetUVHeader

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 130 · function

```
FUVHeader GetUVHeader(RWByteAddressBuffer InputBuffer,uint StartOffset,uint Index)
```

AST · строки 130–134

```
132 Объявляет — uint2 Data = InputBuffer.Load2(StartOffset + Index * SIZEOF_PACKED_UV_HEADER);
133 Возвращает UnpackUVHeader(Data)
```

<a id="sym-924967"></a>

## GetBoneInfluenceHeader

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 136 · function

```
FBoneInfluenceHeader GetBoneInfluenceHeader(FCluster Cluster)
```

AST · строки 136–146

```
138 Объявляет — const uint2 Data = ClusterPageData.Load2(Cluster.PageBaseAddress + Cluster.DecodeInfoOffset + Cluster.NumUVs * SIZEOF_PACKED_UV_HEADER);
140 Объявляет — FBoneInfluenceHeader Header;
141 Записывает в Header.DataAddress значение Cluster.PageBaseAddress + BitFieldExtractU32(Data.x, 22, 0)
142 Записывает в Header.NumVertexBoneInfluences значение BitFieldExtractU32(Data.x, 10, 22)
143 Записывает в Header.NumVertexBoneIndexBits значение BitFieldExtractU32(Data.y, 6, 0)
144 Записывает в Header.NumVertexBoneWeightBits значение BitFieldExtractU32(Data.y, 5, 6)
145 Возвращает Header
```

<a id="sym-924968"></a>

## DecodeUVFloat

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 148 · function

```
float DecodeUVFloat(uint EncodedValue,uint NumMantissaBits)
```

AST · строки 148–158

```
150 Объявляет — const uint ExponentAndMantissaMask = BitFieldMaskU32(NANITE_UV_FLOAT_NUM_EXPONENT_BITS + NumMantissaBits, 0);
151 Объявляет — const bool bNeg = (EncodedValue <= ExponentAndMantissaMask);
152 Объявляет — const uint ExponentAndMantissa = (bNeg ? ~EncodedValue : EncodedValue) & ExponentAndMantissaMask;
154 Объявляет — float Result = asfloat(0x3F000000u + (ExponentAndMantissa << (23 - NumMantissaBits)));
155 Записывает в Result значение min(Result * 2.0f - 1.0f, Result)
157 Возвращает bNeg ? -Result : Result
```

<a id="sym-924969"></a>

## UnpackTexCoord

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 160 · function

```
float2 UnpackTexCoord(uint2 Packed,FUVHeader UVHeader)
```

AST · строки 160–166

```
162 Объявляет — const uint2 GlobalUV = UVHeader.Min + Packed;
164 Возвращает float2( DecodeUVFloat(GlobalUV.x, UVHeader.NumMantissaBits), DecodeUVFloat(GlobalUV.y, UVHeader.NumMantissaBits))
```

<a id="sym-924970"></a>

## UnpackNormal

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 168 · function

```
float3 UnpackNormal(uint Packed,uint Bits)
```

AST · строки 168–176

```
170 Объявляет — uint Mask = BitFieldMaskU32(Bits, 0);
171 Объявляет — float2 F = uint2(BitFieldExtractU32(Packed, Bits, 0), BitFieldExtractU32(Packed, Bits, Bits)) * (2.0f / Mask) - 1.0f;
172 Объявляет — float3 N = float3(F.xy, 1.0 - abs(F.x) - abs(F.y));
173 Объявляет — float T = saturate(-N.z);
174 Обновляет N.xy операцией += с select(N.xy >= 0.0, -T, T)
175 Возвращает normalize(N)
```

<a id="sym-924971"></a>

## CalculateMaxAttributeBits

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 178 · function

```
uint CalculateMaxAttributeBits(uint NumTexCoordInterpolators,bool bCompileTimeCouldBeCurve)
```

AST · строки 178–192

```
180 Объявляет — uint Size = 0u;
181 Обновляет Size операцией += с 2u * NANITE_MAX_NORMAL_QUANTIZATION_BITS
182 Обновляет Size операцией += с 1u + NANITE_MAX_TANGENT_QUANTIZATION_BITS
183 Ветка препроцессора — #if NANITE_CURVE_DATA
184   Если (bCompileTimeCouldBeCurve)
186     Обновляет Size операцией += с 1u * NANITE_MAX_CURVE_RADIUS_QUANTIZATION_BITS
189 Обновляет Size операцией += с 4u * NANITE_MAX_COLOR_QUANTIZATION_BITS
190 Обновляет Size операцией += с NumTexCoordInterpolators * (2u * NANITE_MAX_TEXCOORD_COMPONENT_BITS)
191 Возвращает Size
```

<a id="sym-924972"></a>

## DecodeMaterialRange

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 194 · function

```
void DecodeMaterialRange(uint EncodedRange,out uint TriStart,out uint TriLength,out uint MaterialIndex)
```

AST · строки 194–204

```
201 Записывает в TriStart значение BitFieldExtractU32(EncodedRange, 8, 0)
202 Записывает в TriLength значение BitFieldExtractU32(EncodedRange, 8, 8)
203 Записывает в MaterialIndex значение BitFieldExtractU32(EncodedRange, 6, 16)
```

<a id="sym-924973"></a>

## IsMaterialFastPath

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 206 · function

```
bool IsMaterialFastPath(FCluster InCluster)
```

AST · строки 206–209

```
208 Возвращает (InCluster.Material0Length > 0)
```

<a id="sym-924974"></a>

## GetMaterialCount

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 211 · function

```
uint GetMaterialCount(FCluster InCluster)
```

AST · строки 211–222

```
213 Если (IsMaterialFastPath(InCluster))
215   Объявляет — const uint Material2Length = InCluster.MaterialTotalLength - InCluster.Material0Length - InCluster.Material1Length;
216   Возвращает 1 + (InCluster.Material1Length > 0) + (Material2Length > 0)
218 Иначе
220   Возвращает InCluster.MaterialTableLength
```

<a id="sym-924975"></a>

## GetRelativeMaterialIndex

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 224 · function

```
uint GetRelativeMaterialIndex(FCluster InCluster,uint InTriIndex)
```

AST с фрагментами · строки 224–266

```
226 Объявляет — uint MaterialIndex = 0xFFFFFFFF;
228 Вложенное определение — BRANCH
244 Операция — else { uint TableOffset = InCluster.PageBaseAddress + InCluster.MaterialTableOffset * 4
247 Объявляет — LOOP for (uint TableEntry = 0;
247 Операция — TableEntry < InCluster.MaterialTableLength
247 Фрагмент с неоднозначным синтаксисом — ++TableEntry)
249 Объявляет — uint EncodedRange = ClusterPageData.Load(TableOffset);
250 Обновляет TableOffset операцией += с 4
252 Объявляет — uint TriStart;
253 Объявляет — uint TriLength;
254 Объявляет — uint TriMaterialIndex;
255 Вызывает DecodeMaterialRange(EncodedRange, TriStart, TriLength, TriMaterialIndex)
257 Если (InTriIndex >= TriStart && InTriIndex < (TriStart + TriLength))
259   Записывает в MaterialIndex значение TriMaterialIndex
260   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-924976"></a>

## UnpackNaniteMaterialPrimitiveData

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 278 · function

```
FNaniteMaterialPrimitiveData UnpackNaniteMaterialPrimitiveData(uint4 Data)
```

AST · строки 278–289

```
280 Объявляет — FNaniteMaterialPrimitiveData Output;
281 Записывает в Output.MaterialBufferOffset значение Data.x
282 Записывает в Output.MaterialMaxIndex значение BitFieldExtractU32(Data.y, 8u, 0u)
283 Записывает в Output.MeshPassMask значение BitFieldExtractU32(Data.y, 8u, 8u)
284 Записывает в Output.bHasUVDensities значение BitFieldExtractU32(Data.y, 1u, 16u)
285 Записывает в Output.HitProxyBufferOffset значение Data.z
286 Записывает в Output.OverlayColor значение float4(UnpackToUint4(Data.w, 8)) * (1.0f / 255.0f)
288 Возвращает Output
```

<a id="sym-924977"></a>

## LoadNaniteMaterialPrimitiveData

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 291 · function

```
FNaniteMaterialPrimitiveData LoadNaniteMaterialPrimitiveData(uint InPrimitiveIndex)
```

AST с фрагментами · строки 291–310

```
293 Объявляет — const uint ElementStride = Scene.NaniteMaterials.PrimitiveMaterialElementStride;
294 Объявляет — const uint Offset = InPrimitiveIndex * ElementStride;
295 Объявляет — uint4 Data = (uint4)0xFFFFFFFFu;
297 Ветка препроцессора — #if USE_EDITOR_SHADERS
299   Если (ElementStride / 4u >= 4u)
301     Записывает в Data значение Scene.NaniteMaterials.PrimitiveMaterialData.Load4(Offset)
303   Фрагмент с неоднозначным синтаксисом — else
306 Вызывает checkSlow(ElementStride / 4u >= 2u)
307 Записывает в Data.xy значение Scene.NaniteMaterials.PrimitiveMaterialData.Load2(InPrimitiveIndex * 2u * 4u)
309 Возвращает UnpackNaniteMaterialPrimitiveData(Data)
```

<a id="sym-924978"></a>

## UnpackMaterialSlot

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 321 · function

```
FNaniteMaterialSlot UnpackMaterialSlot(uint4 Data)
```

AST · строки 321–330

```
323 Объявляет — FNaniteMaterialSlot Output;
324 Записывает в Output.TriangleShadingBin значение Data.x & 0xFFFFu
325 Записывает в Output.VoxelShadingBin значение Data.x >> 16u
326 Записывает в Output.RasterBin значение Data.y & 0xFFFFu
327 Записывает в Output.FallbackRasterBin значение Data.y >> 16u
328 Записывает в Output.CurveShadingBin значение Data.z & 0xFFFFu
329 Возвращает Output
```

<a id="sym-924979"></a>

## LoadMaterialSlot

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 332 · function

```
FNaniteMaterialSlot LoadMaterialSlot(uint Offset)
```

AST · строки 332–336

```
334 Объявляет — uint4 Data = Scene.NaniteMaterials.MaterialData.Load4(Offset);
335 Возвращает UnpackMaterialSlot(Data)
```

<a id="sym-924980"></a>

## LoadMaterialUVDensities

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 338 · function

```
float4 LoadMaterialUVDensities(uint Offset)
```

AST · строки 338–345

```
340 Если (Offset == 0xFFFFFFFFu)
342   Возвращает (float4)1.0f
344 Возвращает asfloat(Scene.NaniteMaterials.MaterialData.Load4(Offset))
```

<a id="sym-924981"></a>

## GetMaterialSlotOffset

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 347 · function

```
uint GetMaterialSlotOffset(uint InRelativeMaterialIndex,uint InPrimitiveIndex,uint InMeshPassIndex)
```

AST · строки 347–364

```
349 Объявляет — FNaniteMaterialPrimitiveData PrimitiveData = LoadNaniteMaterialPrimitiveData(InPrimitiveIndex);
350 Объявляет — const uint DwordsPerMaterialSlot = 4u;
351 Объявляет — const uint MeshPassBit = (1u << InMeshPassIndex);
352 Объявляет — const uint MaterialCount = PrimitiveData.MaterialMaxIndex + 1;
353 Объявляет — const uint MeshPassSlotsOffset = MaterialCount * countbits(PrimitiveData.MeshPassMask & (MeshPassBit - 1u));
355 Вызывает checkSlow(PrimitiveData.MaterialBufferOffset != 0xFFFFFFFFu)
356 Вызывает checkSlow((MeshPassBit & PrimitiveData.MeshPassMask) != 0)
358 Записывает в InRelativeMaterialIndex значение min(InRelativeMaterialIndex, PrimitiveData.MaterialMaxIndex)
360 Возвращает 4 * ( PrimitiveData.MaterialBufferOffset + DwordsPerMaterialSlot * (MeshPassSlotsOffset + InRelativeMaterialIndex) )
```

<a id="sym-924982"></a>

## GetMaterialUVDensitiesOffset

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 366 · function

```
uint GetMaterialUVDensitiesOffset(uint InRelativeMaterialIndex,uint InPrimitiveIndex)
```

AST · строки 366–389

```
368 Объявляет — FNaniteMaterialPrimitiveData PrimitiveData = LoadNaniteMaterialPrimitiveData(InPrimitiveIndex);
370 Вызывает checkSlow(PrimitiveData.MaterialBufferOffset != 0xFFFFFFFFu)
372 Если (!PrimitiveData.bHasUVDensities)
374   Возвращает 0xFFFFFFFFu
377 Объявляет — const uint DwordsPerMaterialSlot = 4u;
378 Объявляет — const uint DwordsPerUVDensities = 4u;
379 Объявляет — const uint MaterialCount = PrimitiveData.MaterialMaxIndex + 1;
380 Объявляет — const uint FirstUVDensitiesOffset = MaterialCount * countbits(PrimitiveData.MeshPassMask) * DwordsPerMaterialSlot;
382 Записывает в InRelativeMaterialIndex значение min(InRelativeMaterialIndex, PrimitiveData.MaterialMaxIndex)
384 Возвращает 4 * ( PrimitiveData.MaterialBufferOffset + FirstUVDensitiesOffset + (InRelativeMaterialIndex * DwordsPerUVDensities) )
```

<a id="sym-924983"></a>

## LoadMaterialSlot

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 391 · function

```
FNaniteMaterialSlot LoadMaterialSlot(uint InRelativeMaterialIndex,uint InPrimitiveIndex,uint InMeshPassIndex)
```

AST · строки 391–394

```
393 Возвращает LoadMaterialSlot(GetMaterialSlotOffset(InRelativeMaterialIndex, InPrimitiveIndex, InMeshPassIndex))
```

<a id="sym-924984"></a>

## LoadMaterialUVDensities

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 396 · function

```
float4 LoadMaterialUVDensities(uint InRelativeMaterialIndex,uint InPrimitiveIndex)
```

AST · строки 396–399

```
398 Возвращает LoadMaterialUVDensities(GetMaterialUVDensitiesOffset(InRelativeMaterialIndex, InPrimitiveIndex))
```

<a id="sym-924985"></a>

## GetMaterialShadingBinFromIndex

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 401 · function

```
uint GetMaterialShadingBinFromIndex(uint InRelativeMaterialIndex,uint InPrimitiveIndex,uint InMeshPassIndex,bool bVoxel,bool bCurve)
```

AST · строки 401–410

```
408 Объявляет — FNaniteMaterialSlot MaterialSlot = LoadMaterialSlot(InRelativeMaterialIndex, InPrimitiveIndex, InMeshPassIndex);
409 Возвращает (bVoxel && MaterialSlot.VoxelShadingBin != 0xFFFFu) ? MaterialSlot.VoxelShadingBin : ((bCurve && MaterialSlot.CurveShadingBin != 0xFFFFu) ? MaterialSlot.CurveShadingBin : MaterialSlot.TriangleShadingBin)
```

<a id="sym-924986"></a>

## RemapRasterBin

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 412 · function

```
uint RemapRasterBin(uint InBinIndex,uint InRenderFlags,FNaniteMaterialFlags MaterialFlags,bool bVoxel,bool bCurve,bool bIsDeforming)
```

AST · строки 412–443

```
414 Если (InBinIndex == NANITE_INVALID_RASTER_BIN)
416   Возвращает NANITE_INVALID_RASTER_BIN
420 Объявляет — const bool bFixedFunctionBin = (InBinIndex & NANITE_FIXED_FUNCTION_BIN_MASK) == InBinIndex;
422 Объявляет — const bool bDisableProgrammable = (InRenderFlags & NANITE_RENDER_FLAG_DISABLE_PROGRAMMABLE) != 0;
423 Объявляет — const bool bShadowPass = (InRenderFlags & NANITE_RENDER_FLAG_IS_SHADOW_PASS) != 0;
425 Если (bVoxel || bCurve || bFixedFunctionBin || bDisableProgrammable)
428   Объявляет — const bool bTwoSided = !bCurve && !bVoxel && MaterialFlags.bTwoSided;
429   Объявляет — const bool bSplineMesh = !bCurve && !bVoxel && MaterialFlags.bSplineMesh;
430   Объявляет — const bool bCastShadow = select(bShadowPass, MaterialFlags.bCastShadow, false);
431   Объявляет — const bool bSkinningActive = MaterialFlags.bSkinnedMesh && bIsDeforming;
433   Записывает в InBinIndex значение NANITE_FIXED_FUNCTION_BIN
434   Обновляет InBinIndex операцией |= с select(bTwoSided, NANITE_FIXED_FUNCTION_BIN_TWOSIDED, 0x0u)
435   Обновляет InBinIndex операцией |= с select(bSplineMesh, NANITE_FIXED_FUNCTION_BIN_SPLINE, 0x0u)
436   Обновляет InBinIndex операцией |= с select(bSkinningActive, NANITE_FIXED_FUNCTION_BIN_SKINNED, 0x0u)
437   Обновляет InBinIndex операцией |= с select(bCastShadow, NANITE_FIXED_FUNCTION_BIN_CAST_SHADOW, 0x0u)
438   Обновляет InBinIndex операцией |= с select(bVoxel, NANITE_FIXED_FUNCTION_BIN_VOXEL, 0x0u)
439   Обновляет InBinIndex операцией |= с select(bCurve, NANITE_FIXED_FUNCTION_BIN_CURVE, 0x0u)
442 Возвращает InBinIndex
```

<a id="sym-924987"></a>

## TranslateRasterBin

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 445 · function

```
uint TranslateRasterBin(uint RasterBin,uint InRegularRasterBinCount)
```

AST · строки 445–452

```
447 Если (RasterBin != NANITE_INVALID_RASTER_BIN && RasterBin >= InRegularRasterBinCount)
449   Записывает в RasterBin значение (NANITE_INVALID_RASTER_BIN - 1) - (RasterBin - InRegularRasterBinCount)
451 Возвращает RasterBin
```

<a id="sym-924988"></a>

## GetRasterBinMaterialFlags

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 455 · function

```
FNaniteMaterialFlags GetRasterBinMaterialFlags(TRasterBinMetaBufferType RasterBinMeta,uint BinIndex)
```

AST · строки 455–463

```
457 Объявляет — FNaniteMaterialFlags Flags = (FNaniteMaterialFlags)0;
458 Если (BinIndex != NANITE_INVALID_RASTER_BIN)
460   Записывает в Flags значение UnpackNaniteMaterialFlags(RasterBinMeta[BinIndex].MaterialFlags)
462 Возвращает Flags
```

<a id="sym-924989"></a>

## GetMaterialRasterBinAndFlagsFromIndex

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 466 · function

```
uint GetMaterialRasterBinAndFlagsFromIndex(TRasterBinMetaBufferType RasterBinMeta,FNaniteView NaniteView,uint InRelativeMaterialIndex,uint InPrimitiveIndex,uint InMeshPassIndex,uint InRegularRasterBinCount,bool bFallbackRasterBin,inout FNaniteMaterialFlags MaterialFlags)
```

AST · строки 466–492

```
476 Объявляет — const FNaniteMaterialSlot MaterialSlot = LoadMaterialSlot(InRelativeMaterialIndex, InPrimitiveIndex, InMeshPassIndex);
477 Объявляет — uint RasterBin = TranslateRasterBin(MaterialSlot.RasterBin, InRegularRasterBinCount);
478 Записывает в MaterialFlags значение GetRasterBinMaterialFlags(RasterBinMeta, RasterBin)
480 Если ((NaniteView.Flags & NANITE_VIEW_FLAG_FORCE_DISPLACEMENT_FALLBACK) != 0)
482   Обновляет bFallbackRasterBin операцией |= с MaterialFlags.bDisplacement
485 Если (bFallbackRasterBin && MaterialSlot.FallbackRasterBin != NANITE_INVALID_RASTER_BIN)
487   Записывает в RasterBin значение TranslateRasterBin(MaterialSlot.FallbackRasterBin, InRegularRasterBinCount)
488   Записывает в MaterialFlags значение GetRasterBinMaterialFlags(RasterBinMeta, RasterBin)
491 Возвращает RasterBin
```

<a id="sym-924990"></a>

## GetMaterialUVDensities

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 494 · function

```
float4 GetMaterialUVDensities(FCluster InCluster,uint InPrimitiveIndex,uint InTriIndex)
```

AST · строки 494–501

```
499 Объявляет — const uint RelativeMaterialIndex = GetRelativeMaterialIndex(InCluster, InTriIndex);
500 Возвращает LoadMaterialUVDensities(RelativeMaterialIndex, InPrimitiveIndex)
```

<a id="sym-924991"></a>

## GetMaterialShadingBin

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 503 · function

```
uint GetMaterialShadingBin(FCluster InCluster,uint InPrimitiveIndex,uint InMeshPassIndex,uint InTriIndex)
```

AST · строки 503–511

```
509 Объявляет — const uint RelativeMaterialIndex = GetRelativeMaterialIndex(InCluster, InTriIndex);
510 Возвращает GetMaterialShadingBinFromIndex(RelativeMaterialIndex, InPrimitiveIndex, InMeshPassIndex, InCluster.bVoxel, InCluster.bCurve)
```

<a id="sym-924992"></a>

## GetMaterialRasterBinAndFlags

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 514 · function

```
uint GetMaterialRasterBinAndFlags(TRasterBinMetaBufferType RasterBinMeta,FNaniteView NaniteView,FCluster InCluster,uint InPrimitiveIndex,uint InMeshPassIndex,uint InTriIndex,uint InRegularSlotCount,bool bFallbackRasterBin,out FNaniteMaterialFlags MaterialFlags)
```

AST · строки 514–535

```
525 Возвращает GetMaterialRasterBinAndFlagsFromIndex( RasterBinMeta, NaniteView, GetRelativeMaterialIndex(InCluster, InTriIndex), InPrimitiveIndex, InMeshPassIndex, InRegularSlotCount, bFallbackRasterBin, MaterialFlags )
```

<a id="sym-924993"></a>

## LoadMaterialHitProxyId

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 537 · function

```
uint LoadMaterialHitProxyId(uint InPrimitiveIndex,uint InMaterialIndex,ByteAddressBuffer InMaterialHitProxyTable)
```

AST · строки 537–548

```
539 Объявляет — FNaniteMaterialPrimitiveData PrimitiveData = LoadNaniteMaterialPrimitiveData(InPrimitiveIndex);
540 Объявляет — const uint InvisibleHitProxyID = uint(-2);
541 Объявляет — uint HitProxyID = InvisibleHitProxyID;
542 Если (PrimitiveData.HitProxyBufferOffset != 0xFFFFFFFFu)
544   Объявляет — const uint OffsetDwords = PrimitiveData.HitProxyBufferOffset + min(InMaterialIndex, PrimitiveData.MaterialMaxIndex);
545   Записывает в HitProxyID значение InMaterialHitProxyTable.Load(OffsetDwords * 4)
547 Возвращает HitProxyID
```

<a id="sym-924994"></a>

## GetMaterialHitProxyId

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 550 · function

```
uint GetMaterialHitProxyId(FCluster InCluster,uint InPrimitiveIndex,uint InTriIndex,ByteAddressBuffer InMaterialHitProxyTable)
```

AST · строки 550–559

```
556 Объявляет — const uint RelativeMaterialIndex = GetRelativeMaterialIndex(InCluster, InTriIndex);
557 Объявляет — const uint MaterialHitProxyId = LoadMaterialHitProxyId(InPrimitiveIndex, RelativeMaterialIndex, InMaterialHitProxyTable);
558 Возвращает MaterialHitProxyId
```

<a id="sym-924995"></a>

## LoadNaniteMaterialOverlayColor

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 561 · function

```
float4 LoadNaniteMaterialOverlayColor(uint InPrimitiveIndex)
```

AST · строки 561–565

```
563 Объявляет — FNaniteMaterialPrimitiveData PrimitiveData = LoadNaniteMaterialPrimitiveData(InPrimitiveIndex);
564 Возвращает PrimitiveData.OverlayColor
```

<a id="sym-924996"></a>

## UnpackTangentX

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 567 · function

```
float3 UnpackTangentX(float3 TangentZ,uint TangentAngleBits,uint NumTangentBits)
```

AST · строки 567–581

```
569 Объявляет — const bool bSwapXZ = (abs(TangentZ.z) > abs(TangentZ.x));
570 Если (bSwapXZ)
570   Записывает в TangentZ.xz значение TangentZ.zx
572 Объявляет — const float3 TangentRefX = float3(-TangentZ.y, TangentZ.x, 0.0f);
573 Объявляет — const float3 TangentRefY = cross(TangentZ, TangentRefX);
575 Объявляет — const float Scale = rsqrt(dot(TangentRefX.xy, TangentRefX.xy));
577 Объявляет — const float TangentAngle = float(TangentAngleBits) * ((2.0f * PI) / (1u << NumTangentBits));
578 Объявляет — float3 TangentX = TangentRefX * (cos(TangentAngle) * Scale) + TangentRefY * (sin(TangentAngle) * Scale);
579 Если (bSwapXZ)
579   Записывает в TangentX.xz значение TangentX.zx
580 Возвращает TangentX
```

<a id="sym-924997"></a>

## DecodeVertexBoneInfluence

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 583 · function

```
void DecodeVertexBoneInfluence(FBoneInfluenceHeader BoneInfluenceHeader,uint VertIndex,uint InfluenceIndex,inout uint OutBoneIndex,inout float OutBoneWeight)
```

AST · строки 583–603

```
585 Если (InfluenceIndex >= BoneInfluenceHeader.NumVertexBoneInfluences)
587   Записывает в OutBoneIndex значение 0
588   Записывает в OutBoneWeight значение 0.0f
589   Завершает вызов без значения
592 Объявляет — const uint BitsPerInfluence = (BoneInfluenceHeader.NumVertexBoneIndexBits + BoneInfluenceHeader.NumVertexBoneWeightBits);
594 Объявляет — const uint BitOffset = (VertIndex * BoneInfluenceHeader.NumVertexBoneInfluences + InfluenceIndex) * BitsPerInfluence;
595 Объявляет — FBitStreamReaderState BoneDataStream = BitStreamReader_Create_Aligned(BoneInfluenceHeader.DataAddress, BitOffset, 32);
597 Объявляет — const float WeightScale = 1.0f / ((1u << BoneInfluenceHeader.NumVertexBoneWeightBits) - 1u);
599 Записывает в OutBoneIndex значение BitStreamReader_Read_RO(ClusterPageData, BoneDataStream, BoneInfluenceHeader.NumVertexBoneIndexBits, NANITE_MAX_BONE_INDEX_BITS)
600 Записывает в OutBoneWeight значение (float)BitStreamReader_Read_RO(ClusterPageData, BoneDataStream, BoneInfluenceHeader.NumVertexBoneWeightBits, NANITE_MAX_BLEND_WEIGHT_BITS) * WeightScale
602 Записывает в OutBoneWeight значение BoneInfluenceHeader.NumVertexBoneWeightBits ? OutBoneWeight : 1.0f
```

<a id="sym-924998"></a>

## DecodeClusterBoneInfluence

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 606 · function

```
FClusterBoneInfluence DecodeClusterBoneInfluence(FCluster Cluster,uint InfluenceIndex)
```

AST · строки 606–609

```
608 Возвращает ClusterPageData.Load<FClusterBoneInfluence>(Cluster.ClusterBoneInfluenceAddress + InfluenceIndex * Cluster.ClusterBoneInfluenceStride)
```

<a id="sym-924999"></a>

## DecodeBoneInfluence

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 612 · function

```
FBoneInfluence DecodeBoneInfluence(uint PackedBoneInfluence)
```

AST · строки 612–618

```
614 Объявляет — FBoneInfluence Influence;
615 Записывает в Influence.BoneIndex значение PackedBoneInfluence >> 8
616 Записывает в Influence.Weight значение (PackedBoneInfluence & 0xFFu) * (1.0f / 255.0f)
617 Возвращает Influence
```

<a id="sym-925000"></a>

## DecodeVoxelBoneInfluence

Shaders/Private/Nanite/NaniteAttributeDecode.ush, строка 620 · function

```
FBoneInfluence DecodeVoxelBoneInfluence(FCluster Cluster,uint InfluenceIndex)
```

AST · строки 620–624

```
622 Объявляет — const uint PackedBoneInfluence = ClusterPageData.Load(Cluster.ClusterBoneInfluenceAddress + InfluenceIndex * Cluster.ClusterBoneInfluenceStride);
623 Возвращает DecodeBoneInfluence(PackedBoneInfluence)
```

