# Записи 922001–923000

[По модулям](README.md) · [Предыдущий том](symbols-0922.md) · [Следующий том](symbols-0924.md)

<a id="sym-922001"></a>

## GetPrimitiveData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 83 · function

```
FPrimitiveSceneData GetPrimitiveData(FMaterialVertexParameters Parameters)
```

Возвращает результат GetPrimitiveData с аргументами Parameters, LocalToWorld, WorldToLocal, LocalBoundsOrigin, LocalBoundsExtent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает GetPrimitiveData(Parameters, LocalToWorld, WorldToLocal, LocalBoundsOrigin, LocalBoundsExtent)
```

<a id="sym-922002"></a>

## GetPrimitiveData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 88 · function

```
FPrimitiveSceneData GetPrimitiveData(FMaterialPixelParameters Parameters)
```

Возвращает результат GetPrimitiveData с аргументами Parameters, LocalToWorld, WorldToLocal, LocalBoundsOrigin, LocalBoundsExtent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает GetPrimitiveData(Parameters, LocalToWorld, WorldToLocal, LocalBoundsOrigin, LocalBoundsExtent)
```

<a id="sym-922003"></a>

## GetLocalToWorld

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 93 · function

```
float4x4 GetLocalToWorld()
```

AST · строки 93–96

```
95 Возвращает LocalToWorld
```

<a id="sym-922004"></a>

## GetWorldToLocal

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 98 · function

```
float4x4 GetWorldToLocal()
```

AST · строки 98–101

```
100 Возвращает WorldToLocal
```

<a id="sym-922005"></a>

## GetLocalBoundsOrigin

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 103 · function

```
float3 GetLocalBoundsOrigin()
```

AST · строки 103–106

```
105 Возвращает LocalBoundsOrigin
```

<a id="sym-922006"></a>

## GetLocalBoundsExtent

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 108 · function

```
float3 GetLocalBoundsExtent()
```

AST · строки 108–111

```
110 Возвращает LocalBoundsExtent
```

<a id="sym-922007"></a>

## GetVolumeResolution

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 113 · function

```
int3 GetVolumeResolution()
```

AST · строки 113–116

```
115 Возвращает VoxelResolution
```

<a id="sym-922008"></a>

## GetShadowStepSize

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 118 · function

```
float GetShadowStepSize()
```

AST · строки 118–121

```
120 Возвращает ShadowStepSize
```

<a id="sym-922009"></a>

## GetShadowStepFactor

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 123 · function

```
float GetShadowStepFactor()
```

AST · строки 123–126

```
125 Возвращает ShadowStepFactor
```

<a id="sym-922010"></a>

## GetStepSize

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 128 · function

```
float GetStepSize()
```

Возвращает результат GetShadowStepSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает GetShadowStepSize()
```

<a id="sym-922011"></a>

## GetStepFactor

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 133 · function

```
float GetStepFactor()
```

Возвращает результат GetShadowStepFactor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает GetShadowStepFactor()
```

<a id="sym-922012"></a>

## GetMaxTraceDistance

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 138 · function

```
float GetMaxTraceDistance()
```

AST · строки 138–141

```
140 Возвращает MaxTraceDistance
```

<a id="sym-922013"></a>

## GetMaxShadowTraceDistance

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 143 · function

```
float GetMaxShadowTraceDistance()
```

AST · строки 143–146

```
145 Возвращает MaxShadowTraceDistance
```

<a id="sym-922014"></a>

## GetStochasticFilteringMode

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 148 · function

```
int GetStochasticFilteringMode()
```

AST · строки 148–151

```
150 Возвращает StochasticFilteringMode
```

<a id="sym-922015"></a>

## EvalAmbientOcclusion

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 153 · function

```
float EvalAmbientOcclusion(float3 WorldPosition)
```

AST · строки 153–156

```
155 Возвращает 0.0
```

<a id="sym-922016"></a>

## GetIndirectInscatteringFactor

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 158 · function

```
float GetIndirectInscatteringFactor()
```

AST · строки 158–161

```
160 Возвращает 0.0
```

<a id="sym-922017"></a>

## CreateVolumeSampleContext

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 169 · function

```
FVolumeSampleContext CreateVolumeSampleContext(float3 LocalPosition,float3 WorldPosition,float3 WorldPosition_DDX,float3 WorldPosition_DDY,float MipLevel)
```

AST · строки 169–198

```
177 Записывает в ResolvedView значение ResolveView()
179 Объявляет — FVolumeSampleContext VolumeSampleContext;
180 Записывает в VolumeSampleContext.MaterialParameters значение MakeInitializedMaterialPixelParameters()
181 Записывает в VolumeSampleContext.MaterialParameters.LWCData значение MakeMaterialLWCData(VolumeSampleContext.MaterialParameters)
183 Записывает в VolumeSampleContext.MaterialParameters.AbsoluteWorldPosition значение DFPromote(WorldPosition)
184 Записывает в VolumeSampleContext.MaterialParameters.LWCData.AbsoluteWorldPosition значение WSPromote(WorldPosition)
186 Записывает в VolumeSampleContext.MaterialParameters.LWCData.LocalToWorld значение WSPromote(GetLocalToWorld())
187 Записывает в VolumeSampleContext.MaterialParameters.LWCData.WorldToLocal значение WSPromoteInverse(GetWorldToLocal())
189 Ветка препроцессора — #if USE_ANALYTIC_DERIVATIVES
190   Записывает в VolumeSampleContext.MaterialParameters.WorldPosition_DDX значение WorldPosition_DDX
191   Записывает в VolumeSampleContext.MaterialParameters.WorldPosition_DDY значение WorldPosition_DDY
192   Вызывает CalcPixelMaterialInputsAnalyticDerivatives(VolumeSampleContext.MaterialParameters, VolumeSampleContext.PixelMaterialInputs)
193   Ветка препроцессора — #else
194     Вызывает CalcPixelMaterialInputs(VolumeSampleContext.MaterialParameters, VolumeSampleContext.PixelMaterialInputs)
197 Возвращает VolumeSampleContext
```

<a id="sym-922018"></a>

## CreateVolumeSampleContext

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 200 · function

```
FVolumeSampleContext CreateVolumeSampleContext(float3 LocalPosition,float3 WorldPosition,float MipLevel)
```

AST · строки 200–212

```
202 Объявляет — float3 WorldPosition_DDX = 0.0;
203 Объявляет — float3 WorldPosition_DDY = 0.0;
205 Возвращает CreateVolumeSampleContext( LocalPosition, WorldPosition, WorldPosition_DDX, WorldPosition_DDY, MipLevel )
```

<a id="sym-922019"></a>

## CreateVolumeSampleContext

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 214 · function

```
FVolumeSampleContext CreateVolumeSampleContext(float3 LocalPosition,float3 WorldPosition,float3 FilterWidth,float MipLevel,float Rand,int StochasticFilteringMode)
```

AST · строки 214–236

```
221 Если (StochasticFilteringMode == STOCHASTIC_FILTERING_CONSTANT)
223   Записывает в LocalPosition значение StochasticFilteringConstant(LocalPosition, Rand)
225 Иначе
225   Если (StochasticFilteringMode == STOCHASTIC_FILTERING_TRILINEAR)
227     Записывает в LocalPosition значение StochasticFilteringTrilinear(LocalPosition, Rand)
229   Иначе
229     Если (StochasticFilteringMode == STOCHASTIC_FILTERING_TRICUBIC)
231       Записывает в LocalPosition значение StochasticFilteringTricubic(LocalPosition, Rand)
234 Записывает в WorldPosition значение mul(float4(LocalPosition, 1.0), GetLocalToWorld()).xyz
235 Возвращает CreateVolumeSampleContext(LocalPosition, WorldPosition, MipLevel)
```

<a id="sym-922020"></a>

## SampleExtinction

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 238 · function

```
float3 SampleExtinction(inout FVolumeSampleContext Context)
```

AST · строки 238–242

```
240 Объявляет — float3 Extinction = SampleExtinctionCoefficients(Context.PixelMaterialInputs);
241 Возвращает Extinction
```

<a id="sym-922021"></a>

## SampleEmission

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 244 · function

```
float3 SampleEmission(inout FVolumeSampleContext Context)
```

AST · строки 244–248

```
246 Объявляет — float3 Emission = SampleEmissive(Context.PixelMaterialInputs);
247 Возвращает Emission
```

<a id="sym-922022"></a>

## SampleAlbedo

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 250 · function

```
float3 SampleAlbedo(inout FVolumeSampleContext Context)
```

AST · строки 250–254

```
252 Объявляет — float3 Albedo = SampleAlbedo(Context.PixelMaterialInputs);
253 Возвращает Albedo
```

<a id="sym-922023"></a>

## GetLinearIndex

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 256 · function

```
uint GetLinearIndex(uint Face,uint2 PixelCoord)
```

AST · строки 256–260

```
258 Объявляет — uint LinearIndex = Face * ShadowResolution.x * ShadowResolution.y + PixelCoord.y * ShadowResolution.x + PixelCoord.x;
259 Возвращает LinearIndex
```

<a id="sym-922024"></a>

## GetTexture2DIndex

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 262 · function

```
uint2 GetTexture2DIndex(uint Face,uint2 PixelCoord)
```

AST · строки 262–266

```
264 Объявляет — int2 Texture2DIndex = uint2(Face * ShadowResolution.x + PixelCoord.x, PixelCoord.y);
265 Возвращает Texture2DIndex
```

<a id="sym-922025"></a>

## UseInscatteringVolume

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 269 · function

```
bool UseInscatteringVolume()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 269–272

```
271 Возвращает true
```

<a id="sym-922026"></a>

## GetIndirectLightingMode

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 278 · function

```
int GetIndirectLightingMode()
```

AST · строки 278–281

```
280 Возвращает INDIRECT_LIGHTING_MODE_OFF
```

<a id="sym-922027"></a>

## IsOfflineRender

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 283 · function

```
bool IsOfflineRender()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 283–286

```
285 Возвращает false
```

<a id="sym-922028"></a>

## ShouldApplyHeightFog

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 288 · function

```
int ShouldApplyHeightFog()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 288–291

```
290 Возвращает false
```

<a id="sym-922029"></a>

## ShouldApplyVolumetricFog

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 293 · function

```
int ShouldApplyVolumetricFog()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 293–296

```
295 Возвращает false
```

<a id="sym-922030"></a>

## GetFogInscatteringMode

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 302 · function

```
int GetFogInscatteringMode()
```

AST · строки 302–305

```
304 Возвращает FOG_INSCATTERING_MODE_OFF
```

<a id="sym-922031"></a>

## FindSampleIndexWithLowestError

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 309 · function

```
int FindSampleIndexWithLowestError(int PixelIndex)
```

AST · строки 309–340

```
314 Объявляет — int LowestErrorIndex = 0;
315 Объявляет — float LowestError = 1.0e6;
316 Цикл — for (int Index = 1; Index < MaxSampleCount - 1; ++Index)
318   Объявляет — int PrevIndex = AVSM_GetLinkedListPrevPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + Index]);
319   Объявляет — int NextIndex = AVSM_GetLinkedListNextPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + Index]);
321   Объявляет — FAVSMSampleData Data[3] = { AVSM_GetLinkedListSampleData(RWVolumetricShadowLinkedListBuffer[PixelIndex + PrevIndex]), AVSM_GetLinkedListSampleData(RWVolumetricShadowLinkedListBuffer[PixelIndex + Index]), AVSM_GetLinkedListSampleData(RWVolumetricShadowLinkedListBuffer[PixelIndex + NextIndex]) };
327   Объявляет — float Error = abs( (Data[2].X - Data[0].X) * (Data[2].Tau - Data[1].Tau) - (Data[2].X - Data[1].X) * (Data[2].Tau - Data[0].Tau) );
332   Если (Error < LowestError)
334     Записывает в LowestError значение Error
335     Записывает в LowestErrorIndex значение Index
339 Возвращает LowestErrorIndex
```

<a id="sym-922032"></a>

## AddSample

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 342 · function

```
void AddSample(FAVSMSampleData SampleData,int PixelIndex,inout int PrevSampleIndex,inout int SampleIndex)
```

AST · строки 342–350

```
344 Вызывает AVSM_SetLinkedListSampleData(RWVolumetricShadowLinkedListBuffer[PixelIndex + SampleIndex], SampleData)
345 Вызывает AVSM_SetLinkedListPrevPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + SampleIndex], PrevSampleIndex)
346 Вызывает AVSM_SetLinkedListNextPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + SampleIndex], SampleIndex + 1)
348 Записывает в PrevSampleIndex значение SampleIndex
349 Записывает в SampleIndex значение SampleIndex + 1
```

<a id="sym-922033"></a>

## ReplaceSample

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 352 · function

```
void ReplaceSample(int PixelIndex,int SampleIndex,FAVSMSampleData SampleData,int PrevPtrIndex,int NextPtrIndex)
```

AST · строки 352–377

```
362 Объявляет — int PrevIndex = AVSM_GetLinkedListPrevPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + SampleIndex]);
363 Объявляет — int NextIndex = AVSM_GetLinkedListNextPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + SampleIndex]);
365 Вызывает AVSM_SetLinkedListNextPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + PrevIndex], NextIndex)
366 Вызывает AVSM_SetLinkedListPrevPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + NextIndex], PrevIndex)
370 Вызывает AVSM_SetLinkedListSampleData(RWVolumetricShadowLinkedListBuffer[PixelIndex + SampleIndex], SampleData)
371 Вызывает AVSM_SetLinkedListPrevPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + SampleIndex], PrevPtrIndex)
372 Вызывает AVSM_SetLinkedListNextPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + SampleIndex], NextPtrIndex)
375 Вызывает AVSM_SetLinkedListPrevPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + NextPtrIndex], SampleIndex)
376 Вызывает AVSM_SetLinkedListNextPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + PrevPtrIndex], SampleIndex)
```

<a id="sym-922034"></a>

## AddOrReplaceSample

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 379 · function

```
void AddOrReplaceSample(FAVSMSampleData Data,int PixelIndex,inout int PrevSampleIndex,inout int SampleIndex)
```

AST · строки 379–416

```
382 Если (SampleIndex < MaxSampleCount - 1)
384   Вызывает AddSample(Data, PixelIndex, PrevSampleIndex, SampleIndex)
387 Иначе
389   Ветка препроцессора — #if USE_AVSM_COMPRESSION
391     Вызывает AVSM_SetLinkedListSampleData(RWVolumetricShadowLinkedListBuffer[PixelIndex + MaxSampleCount - 1], Data)
392     Вызывает AVSM_SetLinkedListNextPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + PrevSampleIndex], MaxSampleCount - 1)
393     Вызывает AVSM_SetLinkedListPrevPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + MaxSampleCount - 1], PrevSampleIndex)
395     Объявляет — int LowestErrorIndex = FindSampleIndexWithLowestError(PixelIndex);
396     Если (LowestErrorIndex > 0)
398       Если (LowestErrorIndex == PrevSampleIndex)
400         Вызывает AVSM_SetLinkedListSampleData(RWVolumetricShadowLinkedListBuffer[PixelIndex + PrevSampleIndex], Data)
402       Иначе
404         Вызывает ReplaceSample(PixelIndex, LowestErrorIndex, Data, PrevSampleIndex, MaxSampleCount - 1)
407       Записывает в PrevSampleIndex значение LowestErrorIndex
409     Ветка препроцессора — #else
410       Вызывает AVSM_SetLinkedListSampleData(RWVolumetricShadowLinkedListBuffer[PixelIndex + MaxSampleCount - 1], Data)
411       Вызывает AVSM_SetLinkedListPrevPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + MaxSampleCount - 1], PrevSampleIndex)
413       Записывает в PrevSampleIndex значение MaxSampleCount - 1
```

<a id="sym-922035"></a>

## RayMarchTransmittance

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 420 · function

```
float3 RayMarchTransmittance(inout FRayMarchingContext RayMarchingContext,int PixelIndex,inout FBeerShadowMapData BeerShadowMapData)
```

AST · строки 420–532

```
426 Объявляет — float3 LocalBoundsMin = LocalBoundsOrigin - LocalBoundsExtent;
427 Объявляет — float3 LocalBoundsMax = LocalBoundsOrigin + LocalBoundsExtent;
429 Объявляет — float3 Transmittance = 1;
430 Вызывает InitializeBeerShadowMapData(1.0, GetMaxTraceDistance())
432 Объявляет — uint StepCount = CalcStepCount(RayMarchingContext);
434 Объявляет — float3 ExpectedExtinction = 0.0;
435 Объявляет — float3 ExpectedTransmittance = 1.0;
436 Объявляет — int PrevElementIndex = AVSM_NULL_PTR;
437 Объявляет — int ElementIndex = 0;
439 Объявляет — float StepSize = RayMarchingContext.StepSize;
440 Объявляет — float JitterSize = StepSize * RayMarchingContext.Jitter;
442 Объявляет — float LocalHitT = RayMarchingContext.LocalRayTMin;
443 Объявляет — float WorldHitT = LocalHitT * RayMarchingContext.LocalToWorldScale;
444 Объявляет — float LastWorldHitT = WorldHitT;
445 Цикл — for (uint StepIndex = 0; StepIndex < StepCount; ++StepIndex)
447   Записывает в LocalHitT значение min(RayMarchingContext.LocalRayTMin + StepSize * (RayMarchingContext.Jitter + StepIndex), RayMarchingContext.LocalRayTMax)
448   Если (StepIndex == StepCount - 1)
450     Объявляет — float UnjitteredLocalHitT = LocalHitT - JitterSize;
451     Записывает в StepSize значение RayMarchingContext.LocalRayTMax - UnjitteredLocalHitT
454   Записывает в WorldHitT значение LocalHitT * RayMarchingContext.LocalToWorldScale
455   Объявляет — float3 LocalPosition = RayMarchingContext.LocalRayOrigin + RayMarchingContext.LocalRayDirection * LocalHitT;
456   Объявляет — float3 WorldPosition = RayMarchingContext.WorldRayOrigin + RayMarchingContext.WorldRayDirection * WorldHitT;
458   Объявляет — FVolumeSampleContext SampleContext = CreateVolumeSampleContext(LocalPosition, WorldPosition, RayMarchingContext.MipLevel);
459   Объявляет — float3 Extinction = SampleExtinction(SampleContext);
460   Обновляет Transmittance операцией *= с exp(-Extinction * StepSize)
462   Если (any(Extinction > 0.0))
464     Записывает в LastWorldHitT значение WorldHitT
465     Объявляет — bool bFirstEntry = (ElementIndex == 0);
467     Ветка препроцессора — #if SHADOW_MAP_TYPE == SHADOW_MAP_TYPE_BEER
468       Если (bFirstEntry)
470         Записывает в BeerShadowMapData.T[0] значение WorldHitT
471         Записывает в BeerShadowMapData.Tau[0] значение Luminance(Transmittance)
472         Записывает в ElementIndex значение 1
474       Ветка препроцессора — #else // SHADOW_MAP_TYPE == SHADOW_MAP_TYPE_AVSM
475         Если (bFirstEntry)
477           Объявляет — FAVSMSampleData SampleData = AVSM_CreateSampleData(WorldHitT, Transmittance);
478           Вызывает AddSample(SampleData, PixelIndex, PrevElementIndex, ElementIndex)
481           Записывает в ExpectedExtinction значение Extinction
482           Записывает в ExpectedTransmittance значение Transmittance
484         Иначе
487           Обновляет ExpectedTransmittance операцией *= с exp(-ExpectedExtinction * StepSize)
488           Объявляет — float AbsoluteError = length(Transmittance - ExpectedTransmittance);
489           Объявляет — float RelativeError = length((Transmittance - ExpectedTransmittance) / ExpectedTransmittance);
490           Если ((AbsoluteError > AbsoluteErrorThreshold) && (RelativeError > RelativeErrorThreshold))
492             Объявляет — FAVSMSampleData SampleData = AVSM_CreateSampleData(WorldHitT, Transmittance);
493             Вызывает AddOrReplaceSample(SampleData, PixelIndex, PrevElementIndex, ElementIndex)
496             Записывает в ExpectedExtinction значение Extinction
497             Записывает в ExpectedTransmittance значение Transmittance
504   Объявляет — float Epsilon = 1.0e-7;
505   Если (all(Transmittance < Epsilon))
507     Записывает в Transmittance значение 0.0
508     Выходит из ближайшего цикла или switch — break;
512 Ветка препроцессора — #if SHADOW_TYPE == SHADOW_TYPE_AVSM
514   Если (PrevElementIndex != AVSM_NULL_PTR)
516     Вызывает AVSM_SetLinkedListNextPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + PrevElementIndex], ElementIndex)
521   Вызывает AVSM_SetLinkedListSampleData(RWVolumetricShadowLinkedListBuffer[PixelIndex + ElementIndex], AVSM_CreateSampleData(LastWorldHitT, Transmittance))
522   Вызывает AVSM_SetLinkedListPrevPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + ElementIndex], PrevElementIndex)
523   Вызывает AVSM_SetLinkedListNextPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + ElementIndex], AVSM_NULL_PTR)
526 Ветка препроцессора — #if SHADOW_MAP_TYPE == SHADOW_MAP_TYPE_BEER
527   Записывает в BeerShadowMapData.T[1] значение LastWorldHitT
528   Записывает в BeerShadowMapData.Tau[1] значение saturate(Luminance(Transmittance))
531 Возвращает Transmittance
```

<a id="sym-922036"></a>

## AVSM_SetLinkedListPrevPtr

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 633 · prototype

```
AVSM_SetLinkedListPrevPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex],AVSM_NULL_PTR)
```

Вхождение вызова · строки 633–633

```
633 В теле другой функции вызывается AVSM_SetLinkedListPrevPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex], AVSM_NULL_PTR). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922037"></a>

## AVSM_SetLinkedListNextPtr

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingShadows.usf, строка 634 · prototype

```
AVSM_SetLinkedListNextPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex],AVSM_NULL_PTR)
```

Вхождение вызова · строки 634–634

```
634 В теле другой функции вызывается AVSM_SetLinkedListNextPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex], AVSM_NULL_PTR). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922038"></a>

## GetPrimitiveData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingUtils.ush, строка 6 · function

```
FPrimitiveSceneData GetPrimitiveData(uint PrimitiveId,float4x4 LocalToWorld,float4x4 WorldToLocal,float3 LocalBoundsOrigin,float3 LocalBoundsExtent)
```

AST · строки 6–23

```
14 Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveData(PrimitiveId);
17 Записывает в PrimitiveData.LocalToWorld значение DFPromote(LocalToWorld)
18 Записывает в PrimitiveData.WorldToLocal значение DFPromoteInverse(WorldToLocal)
19 Записывает в PrimitiveData.LocalObjectBoundsMin значение LocalBoundsOrigin - LocalBoundsExtent
20 Записывает в PrimitiveData.LocalObjectBoundsMax значение LocalBoundsOrigin + LocalBoundsExtent
22 Возвращает PrimitiveData
```

<a id="sym-922039"></a>

## GetPrimitiveData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingUtils.ush, строка 25 · function

```
FPrimitiveSceneData GetPrimitiveData(FMaterialVertexParameters Parameters,float4x4 LocalToWorld,float4x4 WorldToLocal,float3 LocalBoundsOrigin,float3 LocalBoundsExtent)
```

Возвращает результат GetPrimitiveData с аргументами Parameters.PrimitiveId, LocalToWorld, WorldToLocal, LocalBoundsOrigin, LocalBoundsExtent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает GetPrimitiveData(Parameters.PrimitiveId, LocalToWorld, WorldToLocal, LocalBoundsOrigin, LocalBoundsExtent)
```

<a id="sym-922040"></a>

## GetPrimitiveData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingUtils.ush, строка 30 · function

```
FPrimitiveSceneData GetPrimitiveData(FMaterialPixelParameters Parameters,float4x4 LocalToWorld,float4x4 WorldToLocal,float3 LocalBoundsOrigin,float3 LocalBoundsExtent)
```

Возвращает результат GetPrimitiveData с аргументами Parameters.PrimitiveId, LocalToWorld, WorldToLocal, LocalBoundsOrigin, LocalBoundsExtent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает GetPrimitiveData(Parameters.PrimitiveId, LocalToWorld, WorldToLocal, LocalBoundsOrigin, LocalBoundsExtent)
```

<a id="sym-922041"></a>

## SampleExtinctionCoefficients

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingUtils.ush, строка 36 · function

```
float3 SampleExtinctionCoefficients(in FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 36–48

```
38 Объявляет — float3 Extinction = 0.0f;
39 Ветка препроцессора — #if TEMPLATE_USES_SUBSTRATE
40   Объявляет — FSubstrateBSDF BSDF = PixelMaterialInputs.FrontMaterial.InlinedBSDF;
41   Записывает в Extinction значение VOLUMETRICFOGCLOUD_EXTINCTION(BSDF).rgb
42   Ветка препроцессора — #else
43     Ветка препроцессора — #if !MATERIAL_SHADINGMODEL_UNLIT
44       Записывает в Extinction значение GetMaterialSubsurfaceDataRaw(PixelMaterialInputs).rgb
47 Возвращает clamp(Extinction, 0.0f, 65000.0f)
```

<a id="sym-922042"></a>

## SampleEmissive

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingUtils.ush, строка 50 · function

```
float3 SampleEmissive(in FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 50–60

```
52 Объявляет — float3 EmissiveColor = 0.0f;
53 Ветка препроцессора — #if TEMPLATE_USES_SUBSTRATE
54   Объявляет — FSubstrateBSDF BSDF = PixelMaterialInputs.FrontMaterial.InlinedBSDF;
55   Записывает в EmissiveColor значение BSDF_GETEMISSIVE(BSDF)
56   Ветка препроцессора — #else
57     Записывает в EmissiveColor значение GetMaterialEmissiveRaw(PixelMaterialInputs)
59 Возвращает clamp(EmissiveColor, 0.0f, 65000.0f)
```

<a id="sym-922043"></a>

## SampleAlbedo

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesLiveShadingUtils.ush, строка 62 · function

```
float3 SampleAlbedo(in FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 62–74

```
64 Объявляет — float3 Albedo = 0.0f;
65 Ветка препроцессора — #if TEMPLATE_USES_SUBSTRATE
66   Объявляет — FSubstrateBSDF BSDF = PixelMaterialInputs.FrontMaterial.InlinedBSDF;
67   Записывает в Albedo значение VOLUMETRICFOGCLOUD_ALBEDO(BSDF)
68   Ветка препроцессора — #else
69     Ветка препроцессора — #if !MATERIAL_SHADINGMODEL_UNLIT
70       Записывает в Albedo значение GetMaterialBaseColor(PixelMaterialInputs)
73 Возвращает saturate(Albedo) * View.DiffuseOverrideParameter.w + View.DiffuseOverrideParameter.xyz
```

<a id="sym-922044"></a>

## GetPrimitiveData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 41 · function

```
FPrimitiveSceneData GetPrimitiveData(FMaterialVertexParameters Parameters)
```

Возвращает результат GetPrimitiveData с аргументами Parameters, LocalToWorld, WorldToLocal, LocalBoundsOrigin, LocalBoundsExtent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает GetPrimitiveData(Parameters, LocalToWorld, WorldToLocal, LocalBoundsOrigin, LocalBoundsExtent)
```

<a id="sym-922045"></a>

## GetPrimitiveData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 46 · function

```
FPrimitiveSceneData GetPrimitiveData(FMaterialPixelParameters Parameters)
```

Возвращает результат GetPrimitiveData с аргументами Parameters, LocalToWorld, WorldToLocal, LocalBoundsOrigin, LocalBoundsExtent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает GetPrimitiveData(Parameters, LocalToWorld, WorldToLocal, LocalBoundsOrigin, LocalBoundsExtent)
```

<a id="sym-922046"></a>

## VoxelIndex2D

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 51 · function

```
uint2 VoxelIndex2D(uint3 VoxelIndex)
```

Возвращает результат uint2 с аргументами VoxelIndex.y * VolumeResolution.x + VoxelIndex.x, VoxelIndex.z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает uint2(VoxelIndex.y * VolumeResolution.x + VoxelIndex.x, VoxelIndex.z)
```

<a id="sym-922047"></a>

## CalcPixelMaterialInputs

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 95 · prototype

```
CalcPixelMaterialInputs(MaterialParameters,PixelMaterialInputs)
```

Вхождение вызова · строки 95–95

```
95 В теле другой функции вызывается CalcPixelMaterialInputs(MaterialParameters, PixelMaterialInputs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922048"></a>

## CalcVoxelBounds

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 126 · function

```
void CalcVoxelBounds(float3 VoxelIndex,inout float3 VoxelBoundsMin,inout float3 VoxelBoundsMax)
```

AST · строки 126–131

```
128 Объявляет — float3 TopLevelGridWorldBoundsExtent = TopLevelGridWorldBoundsMax - TopLevelGridWorldBoundsMin;
129 Записывает в VoxelBoundsMin значение TopLevelGridWorldBoundsMin + TopLevelGridWorldBoundsExtent * (VoxelIndex / TopLevelGridResolution)
130 Записывает в VoxelBoundsMax значение TopLevelGridWorldBoundsMin + TopLevelGridWorldBoundsExtent * ((VoxelIndex + 1) / TopLevelGridResolution)
```

<a id="sym-922049"></a>

## GetVoxelCenter

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 133 · function

```
float3 GetVoxelCenter(float3 VoxelIndex,inout float3 VoxelBoundsMin,inout float3 VoxelBoundsMax)
```

AST · строки 133–137

```
135 Объявляет — float3 TopLevelGridWorldBoundsExtent = TopLevelGridWorldBoundsMax - TopLevelGridWorldBoundsMin;
136 Возвращает TopLevelGridWorldBoundsMin + TopLevelGridWorldBoundsExtent * ((VoxelIndex + 0.5) / TopLevelGridResolution)
```

<a id="sym-922050"></a>

## PrimitiveIntersectsVoxel

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 139 · function

```
bool PrimitiveIntersectsVoxel(float3 VoxelBoundsMin,float3 VoxelBoundsMax)
```

AST · строки 139–147

```
141 Если (any(PrimitiveWorldBoundsMin > VoxelBoundsMax) || any(VoxelBoundsMin > PrimitiveWorldBoundsMax))
143   Возвращает false
146 Возвращает true
```

<a id="sym-922051"></a>

## WorldPositionIntersectsPrimitive

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 149 · function

```
bool WorldPositionIntersectsPrimitive(float3 WorldPosition)
```

AST · строки 149–152

```
151 Возвращает all(WorldPosition >= PrimitiveWorldBoundsMin) && all(WorldPosition <= PrimitiveWorldBoundsMax)
```

<a id="sym-922052"></a>

## LocalPositionIntersectsPrimitive

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 154 · function

```
bool LocalPositionIntersectsPrimitive(float3 LocalPosition)
```

AST · строки 154–159

```
156 Объявляет — float3 LocalMinPosition = LocalBoundsOrigin - LocalBoundsExtent;
157 Объявляет — float3 LocalMaxPosition = LocalBoundsOrigin + LocalBoundsExtent;
158 Возвращает all(LocalPosition >= LocalMinPosition) && all(LocalPosition <= LocalMaxPosition)
```

<a id="sym-922053"></a>

## GetZeroThreshold

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 194 · function

```
float GetZeroThreshold()
```

AST · строки 194–197

```
196 Возвращает 1.0e-6
```

<a id="sym-922054"></a>

## CalcSampleVariance

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 199 · function

```
float CalcSampleVariance(float3 MeanValue,float3 SampleValue)
```

AST · строки 199–203

```
201 Объявляет — float3 SampleVariance = MeanValue - SampleValue;
202 Возвращает dot(SampleVariance, SampleVariance)
```

<a id="sym-922055"></a>

## CalcZeroCrossing

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 205 · function

```
float CalcZeroCrossing(float3 SampleValue)
```

AST · строки 205–209

```
207 Объявляет — float EmptyVoxelThreshold = 1.0e-5;
208 Возвращает all(SampleValue < EmptyVoxelThreshold) ? 1.0 : 0.0
```

<a id="sym-922056"></a>

## CalcVoxelBounds

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 255 · prototype

```
CalcVoxelBounds(TopLevelGridVoxelIndex,TopLevelGridVoxelWorldBoundsMin,TopLevelGridVoxelWorldBoundsMax)
```

Вхождение вызова · строки 255–255

```
255 В теле другой функции вызывается CalcVoxelBounds(TopLevelGridVoxelIndex, TopLevelGridVoxelWorldBoundsMin, TopLevelGridVoxelWorldBoundsMax). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922057"></a>

## CalcPixelMaterialInputs

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 319 · prototype

```
CalcPixelMaterialInputs(MaterialParameters,PixelMaterialInputs)
```

Вхождение вызова · строки 319–319

```
319 В теле другой функции вызывается CalcPixelMaterialInputs(MaterialParameters, PixelMaterialInputs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922058"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 341 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-922059"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 349 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-922060"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 365 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-922061"></a>

## AllMemoryBarrierWithGroupSync

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 385 · prototype

```
AllMemoryBarrierWithGroupSync()
```

Вхождение вызова · строки 385–385

```
385 В теле другой функции вызывается AllMemoryBarrierWithGroupSync(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922062"></a>

## InterlockedAdd

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 397 · prototype

```
InterlockedAdd(RWBottomLevelGridAllocatorBuffer[0],GSAllocatedVoxelCount,BottomLevelIndex)
```

Вхождение вызова · строки 397–397

```
397 В теле другой функции вызывается InterlockedAdd(RWBottomLevelGridAllocatorBuffer[0], GSAllocatedVoxelCount, BottomLevelIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922063"></a>

## InterlockedExchange

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 404 · prototype

```
InterlockedExchange(RWBottomLevelGridAllocatorBuffer[0],BottomLevelGridBufferSize,Dummy)
```

Вхождение вызова · строки 404–404

```
404 В теле другой функции вызывается InterlockedExchange(RWBottomLevelGridAllocatorBuffer[0], BottomLevelGridBufferSize, Dummy). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922064"></a>

## SetBottomLevelIndex

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 413 · prototype

```
SetBottomLevelIndex(AllocatedGridData,BottomLevelIndex)
```

Вхождение вызова · строки 413–413

```
413 В теле другой функции вызывается SetBottomLevelIndex(AllocatedGridData, BottomLevelIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922065"></a>

## SetBottomLevelVoxelResolution

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 414 · prototype

```
SetBottomLevelVoxelResolution(AllocatedGridData,GSAllocatedVoxelResolution)
```

Вхождение вызова · строки 414–414

```
414 В теле другой функции вызывается SetBottomLevelVoxelResolution(AllocatedGridData, GSAllocatedVoxelResolution). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922066"></a>

## AllMemoryBarrierWithGroupSync

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 429 · prototype

```
AllMemoryBarrierWithGroupSync()
```

Вхождение вызова · строки 429–429

```
429 В теле другой функции вызывается AllMemoryBarrierWithGroupSync(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922067"></a>

## SetExtinction

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 446 · prototype

```
SetExtinction(RWExtinctionGridBuffer[BottomLevelVoxelLinearIndex],Extinction)
```

Вхождение вызова · строки 446–446

```
446 В теле другой функции вызывается SetExtinction(RWExtinctionGridBuffer[BottomLevelVoxelLinearIndex], Extinction). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922068"></a>

## SetEmission

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 447 · prototype

```
SetEmission(RWEmissionGridBuffer[BottomLevelVoxelLinearIndex],Emission)
```

Вхождение вызова · строки 447–447

```
447 В теле другой функции вызывается SetEmission(RWEmissionGridBuffer[BottomLevelVoxelLinearIndex], Emission). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922069"></a>

## SetAlbedo

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 448 · prototype

```
SetAlbedo(RWScatteringGridBuffer[BottomLevelVoxelLinearIndex],Albedo)
```

Вхождение вызова · строки 448–448

```
448 В теле другой функции вызывается SetAlbedo(RWScatteringGridBuffer[BottomLevelVoxelLinearIndex], Albedo). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922070"></a>

## CalcPixelMaterialInputs

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 539 · prototype

```
CalcPixelMaterialInputs(MaterialParameters,PixelMaterialInputs)
```

Вхождение вызова · строки 539–539

```
539 В теле другой функции вызывается CalcPixelMaterialInputs(MaterialParameters, PixelMaterialInputs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922071"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 554 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-922072"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 562 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-922073"></a>

## AllMemoryBarrierWithGroupSync

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 569 · prototype

```
AllMemoryBarrierWithGroupSync()
```

Вхождение вызова · строки 569–569

```
569 В теле другой функции вызывается AllMemoryBarrierWithGroupSync(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922074"></a>

## InterlockedAdd

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 578 · prototype

```
InterlockedAdd(RWBottomLevelGridAllocatorBuffer[0],GSAllocatedVoxelCount,BottomLevelIndex)
```

Вхождение вызова · строки 578–578

```
578 В теле другой функции вызывается InterlockedAdd(RWBottomLevelGridAllocatorBuffer[0], GSAllocatedVoxelCount, BottomLevelIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922075"></a>

## InterlockedExchange

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 585 · prototype

```
InterlockedExchange(RWBottomLevelGridAllocatorBuffer[0],BottomLevelGridBufferSize,Dummy)
```

Вхождение вызова · строки 585–585

```
585 В теле другой функции вызывается InterlockedExchange(RWBottomLevelGridAllocatorBuffer[0], BottomLevelGridBufferSize, Dummy). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922076"></a>

## SetBottomLevelIndex

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 594 · prototype

```
SetBottomLevelIndex(AllocatedGridData,BottomLevelIndex)
```

Вхождение вызова · строки 594–594

```
594 В теле другой функции вызывается SetBottomLevelIndex(AllocatedGridData, BottomLevelIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922077"></a>

## SetBottomLevelVoxelResolution

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 595 · prototype

```
SetBottomLevelVoxelResolution(AllocatedGridData,AllocatedVoxelResolution)
```

Вхождение вызова · строки 595–595

```
595 В теле другой функции вызывается SetBottomLevelVoxelResolution(AllocatedGridData, AllocatedVoxelResolution). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922078"></a>

## AllMemoryBarrierWithGroupSync

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 605 · prototype

```
AllMemoryBarrierWithGroupSync()
```

Вхождение вызова · строки 605–605

```
605 В теле другой функции вызывается AllMemoryBarrierWithGroupSync(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922079"></a>

## SetExtinction

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 621 · prototype

```
SetExtinction(RWExtinctionGridBuffer[BottomLevelVoxelLinearIndex],Extinction)
```

Вхождение вызова · строки 621–621

```
621 В теле другой функции вызывается SetExtinction(RWExtinctionGridBuffer[BottomLevelVoxelLinearIndex], Extinction). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922080"></a>

## SetEmission

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 622 · prototype

```
SetEmission(RWEmissionGridBuffer[BottomLevelVoxelLinearIndex],Emission)
```

Вхождение вызова · строки 622–622

```
622 В теле другой функции вызывается SetEmission(RWEmissionGridBuffer[BottomLevelVoxelLinearIndex], Emission). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922081"></a>

## SetAlbedo

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesMaterialBakingPipeline.usf, строка 623 · prototype

```
SetAlbedo(RWScatteringGridBuffer[BottomLevelVoxelLinearIndex],Albedo)
```

Вхождение вызова · строки 623–623

```
623 В теле другой функции вызывается SetAlbedo(RWScatteringGridBuffer[BottomLevelVoxelLinearIndex], Albedo). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922082"></a>

## GetLocalLightAttenuation

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingPipeline.usf, строка 178 · prototype

```
GetLocalLightAttenuation(TranslatedWorldPosition,LightData,ToLight,L)
```

Вхождение вызова · строки 178–178

```
178 В теле другой функции вызывается GetLocalLightAttenuation(TranslatedWorldPosition, LightData, ToLight, L). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922083"></a>

## GetDownsampledResolution

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingPipeline.usf, строка 202 · function

```
int2 GetDownsampledResolution(int2 Resolution,int Factor)
```

AST · строки 202–205

```
204 Возвращает (Resolution + Factor - 1) / Factor
```

<a id="sym-922084"></a>

## GetScaledViewRect

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingPipeline.usf, строка 207 · function

```
int2 GetScaledViewRect()
```

AST · строки 207–210

```
209 Возвращает GetDownsampledResolution(View.ViewSizeAndInvSize.xy, GetDownsampleFactor())
```

<a id="sym-922085"></a>

## RayMarchSingleScattering

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingPipeline.usf, строка 288 · prototype

```
RayMarchSingleScattering(RayMarchingContext,LightData,GetLightType (),StepCount,ScatterHitT,Radiance,Transmittance)
```

Вхождение вызова · строки 288–296

```
288 В теле другой функции вызывается RayMarchSingleScattering( RayMarchingContext, LightData, GetLightType(), StepCount, ScatterHitT, Radiance, Transmittance ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922086"></a>

## GetLocalToWorld

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUniformBufferUtils.ush, строка 11 · function

```
float4x4 GetLocalToWorld()
```

AST · строки 11–14

```
13 Возвращает PreshadingUniformBuffer.LocalToWorld
```

<a id="sym-922087"></a>

## GetWorldToLocal

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUniformBufferUtils.ush, строка 16 · function

```
float4x4 GetWorldToLocal()
```

AST · строки 16–19

```
18 Возвращает PreshadingUniformBuffer.WorldToLocal
```

<a id="sym-922088"></a>

## GetLocalBoundsOrigin

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUniformBufferUtils.ush, строка 21 · function

```
float3 GetLocalBoundsOrigin()
```

AST · строки 21–24

```
23 Возвращает PreshadingUniformBuffer.LocalBoundsOrigin
```

<a id="sym-922089"></a>

## GetLocalBoundsExtent

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUniformBufferUtils.ush, строка 26 · function

```
float3 GetLocalBoundsExtent()
```

AST · строки 26–29

```
28 Возвращает PreshadingUniformBuffer.LocalBoundsExtent
```

<a id="sym-922090"></a>

## SampleExtinction

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUniformBufferUtils.ush, строка 31 · function

```
float3 SampleExtinction(inout FVolumeSampleContext Context)
```

AST · строки 31–40

```
33 Объявляет — float3 Extinction = Texture3DSampleLevel( PreshadingUniformBuffer.ExtinctionTexture, PreshadingUniformBuffer.TextureSampler, Context.UVW, Context.MipLevel).rgb;
39 Возвращает Extinction
```

<a id="sym-922091"></a>

## SampleEmission

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUniformBufferUtils.ush, строка 42 · function

```
float3 SampleEmission(inout FVolumeSampleContext Context)
```

AST · строки 42–51

```
44 Объявляет — float3 Emission = Texture3DSampleLevel( PreshadingUniformBuffer.EmissionTexture, PreshadingUniformBuffer.TextureSampler, Context.UVW, Context.MipLevel).xyz;
50 Возвращает Emission
```

<a id="sym-922092"></a>

## SampleAlbedo

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUniformBufferUtils.ush, строка 53 · function

```
float3 SampleAlbedo(inout FVolumeSampleContext Context)
```

AST · строки 53–62

```
55 Объявляет — float3 Albedo = Texture3DSampleLevel( PreshadingUniformBuffer.AlbedoTexture, PreshadingUniformBuffer.TextureSampler, Context.UVW, Context.MipLevel).xyz;
61 Возвращает Albedo
```

<a id="sym-922093"></a>

## CreateVolumeSampleContext

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUniformBufferUtils.ush, строка 64 · function

```
FVolumeSampleContext CreateVolumeSampleContext(float3 LocalPosition,float3 WorldPosition,float3 WorldPosition_DDX,float3 WorldPosition_DDY,float MipLevel)
```

AST · строки 64–80

```
72 Объявляет — float3 LocalBoundsMin = GetLocalBoundsOrigin() - GetLocalBoundsExtent();
73 Объявляет — float3 LocalBoundsMax = GetLocalBoundsOrigin() + GetLocalBoundsExtent();
75 Объявляет — FVolumeSampleContext VolumeSampleContext;
76 Записывает в VolumeSampleContext.UVW значение (LocalPosition - LocalBoundsMin) / (LocalBoundsMax - LocalBoundsMin)
77 Записывает в VolumeSampleContext.MipLevel значение MipLevel
79 Возвращает VolumeSampleContext
```

<a id="sym-922094"></a>

## CreateVolumeSampleContext

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUniformBufferUtils.ush, строка 82 · function

```
FVolumeSampleContext CreateVolumeSampleContext(float3 LocalPosition,float3 WorldPosition,float MipLevel)
```

AST · строки 82–94

```
84 Объявляет — float3 WorldPosition_DDX = 0.0;
85 Объявляет — float3 WorldPosition_DDY = 0.0;
87 Возвращает CreateVolumeSampleContext( LocalPosition, WorldPosition, WorldPosition_DDX, WorldPosition_DDY, MipLevel )
```

<a id="sym-922095"></a>

## CreateVolumeSampleContext

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUniformBufferUtils.ush, строка 96 · function

```
FVolumeSampleContext CreateVolumeSampleContext(float3 LocalPosition,float3 WorldPosition,float3 FilterWidth,float MipLevel,float Rand,int SamplingMethod)
```

AST · строки 96–118

```
103 Если (SamplingMethod == STOCHASTIC_FILTERING_CONSTANT)
105   Записывает в LocalPosition значение StochasticFilteringConstant(LocalPosition, Rand)
107 Иначе
107   Если (SamplingMethod == STOCHASTIC_FILTERING_TRILINEAR)
109     Записывает в LocalPosition значение StochasticFilteringTrilinear(LocalPosition, Rand)
111   Иначе
111     Если (SamplingMethod == STOCHASTIC_FILTERING_TRICUBIC)
113       Записывает в LocalPosition значение StochasticFilteringTricubic(LocalPosition, Rand)
116 Записывает в WorldPosition значение mul(float4(LocalPosition, 1.0), GetLocalToWorld()).xyz
117 Возвращает CreateVolumeSampleContext(LocalPosition, WorldPosition, MipLevel)
```

<a id="sym-922096"></a>

## ShouldApplyEmissionAndTransmittance

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUtils.ush, строка 6 · function

```
bool ShouldApplyEmissionAndTransmittance()
```

Результат определяет оператор != для левого операнда bApplyEmissionAndTransmittance и правого операнда 0.

AST · строки 6–9

```
8 Возвращает bApplyEmissionAndTransmittance != 0
```

<a id="sym-922097"></a>

## ShouldApplyDirectLighting

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUtils.ush, строка 12 · function

```
bool ShouldApplyDirectLighting()
```

Результат определяет оператор != для левого операнда bApplyDirectLighting и правого операнда 0.

AST · строки 12–15

```
14 Возвращает bApplyDirectLighting != 0
```

<a id="sym-922098"></a>

## GetLightType

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUtils.ush, строка 18 · function

```
int GetLightType()
```

AST · строки 18–21

```
20 Возвращает LightType
```

<a id="sym-922099"></a>

## GetVirtualShadowMapId

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUtils.ush, строка 24 · function

```
uint GetVirtualShadowMapId()
```

AST · строки 24–27

```
26 Возвращает VirtualShadowMapId
```

<a id="sym-922100"></a>

## GetMipLevel

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUtils.ush, строка 30 · function

```
int GetMipLevel()
```

AST · строки 30–33

```
32 Возвращает MipLevel
```

<a id="sym-922101"></a>

## GetMaxStepCount

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUtils.ush, строка 36 · function

```
int GetMaxStepCount()
```

AST · строки 36–39

```
38 Возвращает MaxStepCount
```

<a id="sym-922102"></a>

## ShouldJitter

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUtils.ush, строка 42 · function

```
bool ShouldJitter()
```

AST · строки 42–45

```
44 Возвращает bJitter
```

<a id="sym-922103"></a>

## GetVolumetricScatteringIntensity

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUtils.ush, строка 48 · function

```
float GetVolumetricScatteringIntensity()
```

AST · строки 48–51

```
50 Возвращает VolumetricScatteringIntensity
```

<a id="sym-922104"></a>

## GetMaxStepSize

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUtils.ush, строка 54 · function

```
float GetMaxStepSize()
```

AST · строки 54–57

```
56 Возвращает MaxStepSize
```

<a id="sym-922105"></a>

## GetGroupCount

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUtils.ush, строка 60 · function

```
int3 GetGroupCount()
```

AST · строки 60–63

```
62 Возвращает GroupCount
```

<a id="sym-922106"></a>

## GetDownsampleFactor

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUtils.ush, строка 66 · function

```
int GetDownsampleFactor()
```

AST · строки 66–69

```
68 Возвращает DownsampleFactor
```

<a id="sym-922107"></a>

## GetMaxTraceDistance

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUtils.ush, строка 72 · function

```
float GetMaxTraceDistance()
```

AST · строки 72–75

```
74 Возвращает MaxTraceDistance
```

<a id="sym-922108"></a>

## GetMaxShadowTraceDistance

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUtils.ush, строка 78 · function

```
float GetMaxShadowTraceDistance()
```

AST · строки 78–81

```
80 Возвращает MaxShadowTraceDistance
```

<a id="sym-922109"></a>

## GetStepSize

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUtils.ush, строка 84 · function

```
float GetStepSize()
```

AST · строки 84–87

```
86 Возвращает StepSize
```

<a id="sym-922110"></a>

## GetStepFactor

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUtils.ush, строка 91 · function

```
float GetStepFactor()
```

AST · строки 91–95

```
94 Возвращает StepFactor
```

<a id="sym-922111"></a>

## GetShadowStepSize

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUtils.ush, строка 98 · function

```
float GetShadowStepSize()
```

AST · строки 98–102

```
101 Возвращает ShadowStepSize
```

<a id="sym-922112"></a>

## GetShadowStepFactor

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUtils.ush, строка 105 · function

```
float GetShadowStepFactor()
```

AST · строки 105–109

```
108 Возвращает ShadowStepFactor
```

<a id="sym-922113"></a>

## GetStochasticFilteringMode

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUtils.ush, строка 112 · function

```
int GetStochasticFilteringMode()
```

AST · строки 112–115

```
114 Возвращает STOCHASTIC_FILTERING_TRILINEAR
```

<a id="sym-922114"></a>

## ShouldApplyShadowTransmittance

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUtils.ush, строка 117 · function

```
int ShouldApplyShadowTransmittance()
```

AST · строки 117–121

```
119 Объявляет — int bShouldApplyShadowTransmittance = 1;
120 Возвращает bShouldApplyShadowTransmittance
```

<a id="sym-922115"></a>

## ShouldApplyHeightFog

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUtils.ush, строка 124 · function

```
int ShouldApplyHeightFog()
```

AST · строки 124–128

```
126 Объявляет — int bApplyHeightFog = 1;
127 Возвращает bApplyHeightFog
```

<a id="sym-922116"></a>

## ShouldApplyVolumetricFog

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUtils.ush, строка 131 · function

```
int ShouldApplyVolumetricFog()
```

AST · строки 131–135

```
133 Объявляет — int bApplyVolumetricFog = 1;
134 Возвращает bApplyVolumetricFog
```

<a id="sym-922117"></a>

## GetIndirectInscatteringFactor

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUtils.ush, строка 138 · function

```
float GetIndirectInscatteringFactor()
```

AST · строки 138–142

```
140 Объявляет — float IndirectInscatteringFactor = 1.0;
141 Возвращает IndirectInscatteringFactor
```

<a id="sym-922118"></a>

## EvalAmbientOcclusion

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUtils.ush, строка 145 · function

```
float EvalAmbientOcclusion(float3 WorldPosition)
```

AST · строки 145–148

```
147 Возвращает 1.0
```

<a id="sym-922119"></a>

## UseInscatteringVolume

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUtils.ush, строка 151 · function

```
bool UseInscatteringVolume()
```

AST · строки 151–155

```
153 Объявляет — bool bUseInscatteringVolume = true;
154 Возвращает bUseInscatteringVolume
```

<a id="sym-922120"></a>

## GetIndirectLightingMode

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUtils.ush, строка 161 · function

```
int GetIndirectLightingMode()
```

AST · строки 161–164

```
163 Возвращает INDIRECT_LIGHTING_MODE_OFF
```

<a id="sym-922121"></a>

## ShouldWriteVelocity

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUtils.ush, строка 166 · function

```
bool ShouldWriteVelocity()
```

AST · строки 166–170

```
168 Объявляет — bool bShouldWriteVelocity = false;
169 Возвращает bShouldWriteVelocity
```

<a id="sym-922122"></a>

## IsOfflineRender

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUtils.ush, строка 172 · function

```
bool IsOfflineRender()
```

AST · строки 172–176

```
174 Объявляет — bool bIsOfflineRender = false;
175 Возвращает bIsOfflineRender
```

<a id="sym-922123"></a>

## GetFogInscatteringMode

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUtils.ush, строка 182 · function

```
int GetFogInscatteringMode()
```

AST · строки 182–185

```
184 Возвращает FOG_INSCATTERING_MODE_LINEAR_APPROX
```

<a id="sym-922124"></a>

## GetVolumeResolution

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesPreshadingUtils.ush, строка 187 · function

```
uint3 GetVolumeResolution()
```

AST · строки 187–190

```
189 Возвращает PreshadingUniformBuffer.VolumeResolution
```

<a id="sym-922125"></a>

## CreateRayMarchingContext

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesRayMarchingTypes.ush, строка 41 · function

```
FRayMarchingContext CreateRayMarchingContext(float3 LocalRayOrigin,float3 LocalRayDirection,float3 LocalRayDirection_DDX,float3 LocalRayDirection_DDY,float LocalRayTMin,float LocalRayTMax,float3 WorldRayOrigin,float3 WorldRayDirection,float3 WorldRayDirection_DDX,float3 WorldRayDirection_DDY,float Jitter,float StepSize,uint MaxStepCount,int bApplyEmissionAndTransmittance,int bApplyDirectLighting,int bApplyShadowTransmittance)
```

AST · строки 41–96

```
64 Объявляет — FRayMarchingContext Context = (FRayMarchingContext)0;
67 Записывает в Context.LocalRayOrigin значение LocalRayOrigin
68 Записывает в Context.LocalRayDirection значение LocalRayDirection
69 Записывает в Context.LocalRayTMin значение LocalRayTMin
70 Записывает в Context.LocalRayTMax значение LocalRayTMax
72 Записывает в Context.WorldRayOrigin значение WorldRayOrigin
73 Записывает в Context.WorldRayDirection значение WorldRayDirection
74 Ветка препроцессора — #if USE_ANALYTIC_DERIVATIVES
75   Записывает в Context.WorldRayDirection_DDX значение WorldRayDirection_DDX
76   Записывает в Context.WorldRayDirection_DDY значение WorldRayDirection_DDY
79 Записывает в Context.Jitter значение Jitter
80 Записывает в Context.StepSize значение StepSize
81 Записывает в Context.MaxStepCount значение MaxStepCount
83 Записывает в Context.bApplyEmissionAndTransmittance значение bApplyEmissionAndTransmittance
84 Записывает в Context.bApplyDirectLighting значение bApplyDirectLighting
85 Записывает в Context.bApplyShadowTransmittance значение bApplyShadowTransmittance
88 Объявляет — float3 LocalRayHit = LocalRayOrigin + LocalRayDirection * LocalRayTMax;
89 Объявляет — float3 WorldRayHit = mul(float4(LocalRayHit, 1.0), GetLocalToWorld()).xyz;
90 Объявляет — float WorldRayTMax = length(WorldRayHit - WorldRayOrigin);
91 Записывает в Context.LocalToWorldScale значение WorldRayTMax / LocalRayTMax
93 Записывает в Context.MipLevel значение 0.0f
95 Возвращает Context
```

<a id="sym-922126"></a>

## CreateRayMarchingContext

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesRayMarchingTypes.ush, строка 98 · function

```
FRayMarchingContext CreateRayMarchingContext(float3 LocalRayOrigin,float3 LocalRayDirection,float LocalRayTMin,float LocalRayTMax,float3 WorldRayOrigin,float3 WorldRayDirection,float Jitter,float StepSize,uint MaxStepCount,int bApplyEmissionAndTransmittance,int bApplyDirectLighting,int bApplyShadowTransmittance)
```

AST · строки 98–144

```
117 Объявляет — float3 LocalRayDirection_DDX = 0.0;
118 Объявляет — float3 LocalRayDirection_DDY = 0.0;
119 Объявляет — float3 WorldRayDirection_DDX = 0.0;
120 Объявляет — float3 WorldRayDirection_DDY = 0.0;
122 Возвращает CreateRayMarchingContext( // Local-space LocalRayOrigin, LocalRayDirection, LocalRayDirection_DDX, LocalRayDirection_DDY, LocalRayTMin, LocalRayTMax, // World-space WorldRayOrigin, WorldRayDirection, WorldRayDirection_DDX, WorldRayDirection_DDY, // Ray-step attributes Jitter, StepSize, MaxStepCount, // Lighting bApplyEmissionAndTransmittance, bApplyDirectLighting, bApplyShadowTransmittance )
```

<a id="sym-922127"></a>

## CalcStepSize

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesRayMarchingTypes.ush, строка 146 · function

```
float CalcStepSize(float3 LocalRayDirection,float LocalStepSize,float LocalStepFactor)
```

AST · строки 146–157

```
148 Если (LocalStepSize <= 0.0f)
151   Объявляет — float3 VoxelSize = GetLocalBoundsExtent() / float3(GetVolumeResolution());
152   Объявляет — float3 tValues = abs(VoxelSize / LocalRayDirection);
153   Объявляет — float VoxelStepSize = min(tValues.x, min(tValues.y, tValues.z));
154   Записывает в LocalStepSize значение VoxelStepSize * LocalStepFactor
156 Возвращает max(LocalStepSize, 0.01f)
```

<a id="sym-922128"></a>

## CalcStepSize

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesRayMarchingTypes.ush, строка 159 · function

```
float CalcStepSize(float3 LocalRayDirection)
```

AST · строки 159–164

```
161 Объявляет — float LocalStepSize = GetStepSize();
162 Объявляет — float LocalStepFactor = GetStepFactor();
163 Возвращает CalcStepSize(LocalRayDirection, LocalStepSize, LocalStepFactor)
```

<a id="sym-922129"></a>

## CalcShadowStepSize

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesRayMarchingTypes.ush, строка 166 · function

```
float CalcShadowStepSize(float3 LocalRayDirection)
```

AST · строки 166–171

```
168 Объявляет — float LocalStepSize = GetShadowStepSize();
169 Объявляет — float LocalStepFactor = GetShadowStepFactor();
170 Возвращает CalcStepSize(LocalRayDirection, LocalStepSize, LocalStepFactor)
```

<a id="sym-922130"></a>

## RecalculateStepSize

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesRayMarchingTypes.ush, строка 173 · function

```
float RecalculateStepSize(inout FRayMarchingContext Context)
```

AST · строки 173–181

```
176 Объявляет — float DiagonalLength = length(2.0 * GetLocalBoundsExtent());
177 Объявляет — uint MaxStepCount = max(DiagonalLength / Context.StepSize, 1);
179 Объявляет — float StepSize = (MaxStepCount > Context.MaxStepCount) ? DiagonalLength / Context.MaxStepCount : Context.StepSize;
180 Возвращает StepSize
```

<a id="sym-922131"></a>

## CalcStepCount

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesRayMarchingTypes.ush, строка 183 · function

```
uint CalcStepCount(inout FRayMarchingContext Context)
```

AST · строки 183–190

```
185 Записывает в Context.StepSize значение RecalculateStepSize(Context)
187 Объявляет — float HitSpan = length(Context.LocalRayTMax - Context.LocalRayTMin);
188 Объявляет — uint StepCount = max(ceil(HitSpan / Context.StepSize), 1);
189 Возвращает StepCount
```

<a id="sym-922132"></a>

## GetWorldVoxelSizeOfLightingCache

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesRayMarchingUtils.ush, строка 42 · function

```
float3 GetWorldVoxelSizeOfLightingCache()
```

AST · строки 42–54

```
44 Объявляет — float3 WorldVoxelSize = 0;
45 Объявляет — float3 LightingCacheResolutionAsFloat3 = GetLightingCacheResolution();
46 Если (all(LightingCacheResolutionAsFloat3 > 0))
48   Объявляет — float3 VolumeBounds = 2.0f * GetLocalBoundsExtent();
49   Объявляет — float3 VoxelSize = VolumeBounds * rcp(LightingCacheResolutionAsFloat3);
50   Записывает в WorldVoxelSize значение mul(float4(VoxelSize, 0), GetLocalToWorld()).xyz
53 Возвращает WorldVoxelSize
```

<a id="sym-922133"></a>

## CalcShadowBias

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesRayMarchingUtils.ush, строка 56 · function

```
float CalcShadowBias()
```

AST · строки 56–69

```
58 Объявляет — float WorldShadowBias = 0.0f;
59 Объявляет — float3 LightingCacheResolutionAsFloat3 = GetLightingCacheResolution();
60 Если (all(LightingCacheResolutionAsFloat3 > 0))
62   Объявляет — float3 VolumeBounds = 2.0f * GetLocalBoundsExtent();
63   Объявляет — float3 VoxelSize = VolumeBounds * rcp(LightingCacheResolutionAsFloat3);
64   Объявляет — float3 WorldVoxelSize = mul(float4(VoxelSize, 0), GetLocalToWorld()).xyz;
65   Объявляет — float VoxelDiagonal = length(WorldVoxelSize);
66   Записывает в WorldShadowBias значение VoxelDiagonal * GetLightingCacheVoxelBias()
68 Возвращает WorldShadowBias
```

<a id="sym-922134"></a>

## ComputeHardSurfaceShadowFactor

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesRayMarchingUtils.ush, строка 71 · function

```
float ComputeHardSurfaceShadowFactor(float3 TranslatedWorldPosition,FDeferredLightData LightData,uint LightType)
```

AST · строки 71–114

```
77 Объявляет — float HardSurfaceShadowFactor = 1.0;
79 Ветка препроцессора — #if HARD_SURFACE_SHADOWING
81   Если (LightType == LIGHT_TYPE_DIRECTIONAL)
83     Объявляет — float SceneDepth = dot(TranslatedWorldPosition - PrimaryView.TranslatedWorldCameraOrigin, View.ViewForward);
84     Объявляет — bool bShadowingFromValidUVArea = false;
85     Объявляет — float ShadowFactor = ComputeDirectionalLightDynamicShadowing(TranslatedWorldPosition, SceneDepth, bShadowingFromValidUVArea);
87     Если (bShadowingFromValidUVArea)
89       Обновляет HardSurfaceShadowFactor операцией *= с ShadowFactor
92   Иначе
94     Объявляет — bool bShadowingFromValidUVArea = false;
95     Объявляет — float ShadowFactor = ComputeVolumeShadowing(TranslatedWorldPosition, LightData.bRadialLight && !LightData.bSpotLight, LightData.bSpotLight, bShadowingFromValidUVArea);
97     Если (bShadowingFromValidUVArea)
99       Обновляет HardSurfaceShadowFactor операцией *= с ShadowFactor
103   Ветка препроцессора — #if VIRTUAL_SHADOW_MAP
104     Если (GetVirtualShadowMapId() != INDEX_NONE)
106       Объявляет — FVirtualShadowMapSampleResult VirtualShadowMapSample = SampleVirtualShadowMapTranslatedWorld(GetVirtualShadowMapId(), TranslatedWorldPosition);
107       Обновляет HardSurfaceShadowFactor операцией *= с VirtualShadowMapSample.ShadowFactor
113 Возвращает HardSurfaceShadowFactor
```

<a id="sym-922135"></a>

## RayMarchTransmittance

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesRayMarchingUtils.ush, строка 116 · function

```
void RayMarchTransmittance(inout FRayMarchingContext RayMarchingContext,uint StepCount,inout float3 Transmittance)
```

AST · строки 116–148

```
122 Цикл — for (uint StepIndex = 0; StepIndex < StepCount; ++StepIndex)
124   Объявляет — float LocalHitT = RayMarchingContext.LocalRayTMin + RayMarchingContext.StepSize * (RayMarchingContext.Jitter + StepIndex);
125   Объявляет — float3 LocalPosition = RayMarchingContext.LocalRayOrigin + RayMarchingContext.LocalRayDirection * LocalHitT;
126   Объявляет — float3 WorldPosition = RayMarchingContext.WorldRayOrigin + RayMarchingContext.WorldRayDirection * LocalHitT * RayMarchingContext.LocalToWorldScale;
127   Ветка препроцессора — #if USE_ANALYTIC_DERIVATIVES
128     Объявляет — float3 WorldPosition_DDX = RayMarchingContext.WorldRayOrigin + RayMarchingContext.WorldRayDirection_DDX * LocalHitT * RayMarchingContext.LocalToWorldScale;
129     Объявляет — float3 WorldPosition_DDY = RayMarchingContext.WorldRayOrigin + RayMarchingContext.WorldRayDirection_DDY * LocalHitT * RayMarchingContext.LocalToWorldScale;
130     Обновляет WorldPosition_DDX операцией -= с WorldPosition
131     Обновляет WorldPosition_DDY операцией -= с WorldPosition
132     Ветка препроцессора — #else
133       Объявляет — float3 WorldPosition_DDX = 0.0;
134       Объявляет — float3 WorldPosition_DDY = 0.0;
137   Объявляет — FVolumeSampleContext SampleContext = CreateVolumeSampleContext(LocalPosition, WorldPosition, WorldPosition_DDX, WorldPosition_DDY, RayMarchingContext.MipLevel);
138   Объявляет — float3 Extinction = SampleExtinction(SampleContext);
139   Обновляет Transmittance операцией *= с exp(-Extinction * RayMarchingContext.StepSize)
141   Объявляет — float Epsilon = 1.0e-7;
142   Если (all(Transmittance < Epsilon))
144     Записывает в Transmittance значение 0.0
145     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-922136"></a>

## ComputeTransmittance

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesRayMarchingUtils.ush, строка 150 · function

```
float3 ComputeTransmittance(inout FRayMarchingContext RayMarchingContext)
```

AST · строки 150–182

```
154 Ветка препроцессора — #if CUSTOM_TRANSMITTANCE_FUNCTION
155   Объявляет — float WorldRayTMin = RayMarchingContext.LocalRayTMin * RayMarchingContext.LocalToWorldScale;
156   Объявляет — float WorldRayTMax = RayMarchingContext.LocalRayTMax * RayMarchingContext.LocalToWorldScale;
157   Возвращает TransmittanceFunction(RayMarchingContext.WorldRayOrigin, RayMarchingContext.WorldRayDirection, WorldRayTMin, WorldRayTMax)
158   Ветка препроцессора — #elif HARDWARE_RAY_TRACING
160     Возвращает ComputeTransmittanceHardwareRayTracing(RayMarchingContext.WorldRayOrigin, RayMarchingContext.WorldRayDirection, RayMarchingContext.LocalRayTMin, RayMarchingContext.LocalRayTMax)
161     Ветка препроцессора — #else // HARDWARE_RAY_TRACING
163       Объявляет — float3 Transmittance = 1.0;
165       Объявляет — float3 LocalBoundsMin = GetLocalBoundsOrigin() - GetLocalBoundsExtent();
166       Объявляет — float3 LocalBoundsMax = GetLocalBoundsOrigin() + GetLocalBoundsExtent();
167       Объявляет — float2 HitT = IntersectAABB(RayMarchingContext.LocalRayOrigin, RayMarchingContext.LocalRayDirection, RayMarchingContext.LocalRayTMin, RayMarchingContext.LocalRayTMax, LocalBoundsMin, LocalBoundsMax);
170       Объявляет — float HitSpan = HitT.y - HitT.x;
171       Если (HitSpan > 0.0)
173         Записывает в RayMarchingContext.LocalRayTMin значение HitT.x
174         Записывает в RayMarchingContext.LocalRayTMax значение HitT.y
175         Объявляет — uint StepCount = CalcStepCount(RayMarchingContext);
177         Вызывает RayMarchTransmittance(RayMarchingContext, StepCount, Transmittance)
180       Возвращает Transmittance
```

<a id="sym-922137"></a>

## ComputeTransmittance

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesRayMarchingUtils.ush, строка 184 · function

```
float3 ComputeTransmittance(float3 WorldRayOrigin,float3 ToLight,uint MaxStepCount)
```

AST с фрагментами · строки 184–253

```
190 Объявляет — float3 Transmittance = 1.0;
192 Ветка препроцессора — #if DIM_USE_TRANSMITTANCE_VOLUME
193   Объявляет — float3 LocalRayOrigin = mul(float4(WorldRayOrigin, 1.0), GetWorldToLocal()).xyz;
194   Объявляет — float3 LocalBoundsMin = GetLocalBoundsOrigin() - GetLocalBoundsExtent();
195   Объявляет — float3 TransmittanceUVW = saturate((LocalRayOrigin - LocalBoundsMin) / (2.0 * GetLocalBoundsExtent()));
196   Объявляет — float MipLevel = 0;
198   Записывает в Transmittance значение SampleLightingCache(TransmittanceUVW, MipLevel)
200   Ветка препроцессора — #else
201     Ветка препроцессора — #if DIM_USE_ADAPTIVE_VOLUMETRIC_SHADOW_MAP
202       Если (!AVSM.bIsEmpty)
204         Объявляет — float3 TranslatedWorldPosition = DFFastAddDemote(WorldRayOrigin, PrimaryView.PreViewTranslation);
205         Объявляет — float3 LightTranslatedWorldPosition = TranslatedWorldPosition + ToLight;
206         Записывает в Transmittance значение AVSM_SampleTransmittance(TranslatedWorldPosition, LightTranslatedWorldPosition)
208       Иначе
208         Если (!BeerShadowMap.bIsEmpty)
210           Объявляет — float3 TranslatedWorldPosition = DFFastAddDemote(WorldRayOrigin, PrimaryView.PreViewTranslation);
211           Объявляет — float3 LightTranslatedWorldPosition = TranslatedWorldPosition + ToLight;
212           Записывает в Transmittance значение BeerShadowMap_SampleTransmittance(TranslatedWorldPosition, LightTranslatedWorldPosition)
214       Фрагмент с неоднозначным синтаксисом — else
217     Объявляет — float3 WorldRayEnd = WorldRayOrigin + ToLight;
218     Объявляет — float3 WorldRayDirection = normalize(ToLight);
220     Объявляет — float3 LocalRayOrigin = mul(float4(WorldRayOrigin, 1.0), GetWorldToLocal()).xyz;
221     Объявляет — float3 LocalRayEnd = mul(float4(WorldRayEnd, 1.0), GetWorldToLocal()).xyz;
222     Объявляет — float3 LocalRayDirection = LocalRayEnd - LocalRayOrigin;
223     Объявляет — float LocalRayTMin = 0.0;
224     Объявляет — float LocalRayTMax = length(LocalRayDirection);
225     Обновляет LocalRayDirection операцией /= с LocalRayTMax
227     Объявляет — float ShadowBias = 0.5;
228     Объявляет — float ShadowStepSize = CalcShadowStepSize(LocalRayDirection);
229     Объявляет — int bApplyEmissionAndTransmittance = 0;
230     Объявляет — int bApplyDirectLighting = 0;
231     Объявляет — int bApplyShadowTransmittance = 0;
233     Объявляет — FRayMarchingContext ShadowRayMarchingContext = CreateRayMarchingContext( LocalRayOrigin, LocalRayDirection, LocalRayTMin, LocalRayTMax, WorldRayOrigin, WorldRayDirection, ShadowBias, ShadowStepSize, MaxStepCount, bApplyEmissionAndTransmittance, bApplyDirectLighting, bApplyShadowTransmittance //RayMarchingContext.MaxShadowTraceDistance );
249     Записывает в Transmittance значение ComputeTransmittance(ShadowRayMarchingContext)
252 Возвращает Transmittance
```

<a id="sym-922138"></a>

## ComputeIndirectInscattering

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesRayMarchingUtils.ush, строка 255 · function

```
float3 ComputeIndirectInscattering(float3 WorldPosition,float3 WorldRayDirection)
```

AST · строки 255–271

```
260 Объявляет — FTwoBandSHVectorRGB TranslucencyGISH = GetTranslucencyGIVolumeLighting(DFPromote(WorldPosition), PrimaryView.WorldToClip, true);
262 Объявляет — FTwoBandSHVector RotatedHGZonalHarmonic;
263 Объявляет — float3 CameraVector = -WorldRayDirection;
264 Объявляет — float PhaseG = 0.0;
265 Записывает в RotatedHGZonalHarmonic.V значение float4(1.0f, CameraVector.y, CameraVector.z, CameraVector.x) * float4(1.0f, PhaseG, PhaseG, PhaseG)
266 Объявляет — float3 IndirectInscattering = max(DotSH(TranslucencyGISH, RotatedHGZonalHarmonic), 0) / PI;
267 Обновляет IndirectInscattering операцией *= с GetIndirectInscatteringFactor()
270 Возвращает IndirectInscattering * EvalAmbientOcclusion(WorldPosition)
```

<a id="sym-922139"></a>

## ComputeInscattering

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesRayMarchingUtils.ush, строка 273 · function

```
float3 ComputeInscattering(float3 WorldPosition,FDeferredLightData LightData,uint LightType,uint MaxStepCount,float WorldShadowBias,bool bApplyShadowTransmittance)
```

AST · строки 273–322

```
282 Объявляет — float3 L = LightData.Direction;
284 Объявляет — float3 ToLight = L * 10000;
286 Объявляет — float LightAttenuation = 1.0;
287 Объявляет — float3 TranslatedWorldPosition = DFFastToTranslatedWorld(WorldPosition, PrimaryView.PreViewTranslation);
288 Если (LightType != LIGHT_TYPE_DIRECTIONAL)
290   Записывает в LightAttenuation значение GetLocalLightAttenuation(TranslatedWorldPosition, LightData, ToLight, L)
291   Если (LightData.bRectLight)
293     Объявляет — FRect Rect = GetRect(ToLight, LightData);
294     Обновляет LightAttenuation операцией *= с IntegrateLight(Rect)
296   Иначе
298     Объявляет — FCapsuleLight Capsule = GetCapsule(ToLight, LightData);
299     Записывает в Capsule.DistBiasSqr значение 0
300     Обновляет LightAttenuation операцией *= с IntegrateLight(Capsule, LightData.bInverseSquared)
304 Объявляет — float HardSurfaceShadowFactor = ComputeHardSurfaceShadowFactor(TranslatedWorldPosition, LightData, LightType);
305 Объявляет — float3 Inscattering = LightData.Color * LightAttenuation * HardSurfaceShadowFactor;
306 Если (any(Inscattering > 0.0) && bApplyShadowTransmittance)
308   Объявляет — float3 BiasedWorldPosition = WorldPosition + L * WorldShadowBias;
309   Обновляет Inscattering операцией *= с ComputeTransmittance(BiasedWorldPosition, ToLight, MaxStepCount)
312 Если (GetIndirectLightingMode() == INDIRECT_LIGHTING_MODE_LIGHTING_CACHE)
314   Объявляет — float3 WorldRayDirection = normalize(WorldPosition - PrimaryView.TranslatedWorldCameraOrigin);
315   Объявляет — float3 IndirectInscattering = ComputeIndirectInscattering(WorldPosition, WorldRayDirection);
317   Объявляет — float IsotropicPhaseRcp = 4.0 * PI;
318   Обновляет Inscattering операцией += с IndirectInscattering * IsotropicPhaseRcp
321 Возвращает Inscattering
```

<a id="sym-922140"></a>

## RayMarchEmissionAbsorption

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesRayMarchingUtils.ush, строка 324 · function

```
void RayMarchEmissionAbsorption(inout FRayMarchingContext RayMarchingContext,uint StepCount,inout float3 Radiance,inout float3 Transmittance)
```

AST · строки 324–355

```
331 Цикл — for (uint StepIndex = 0; StepIndex < StepCount; ++StepIndex)
333   Объявляет — float LocalHitT = RayMarchingContext.LocalRayTMin + RayMarchingContext.StepSize * (RayMarchingContext.Jitter + StepIndex);
334   Объявляет — float3 LocalPosition = RayMarchingContext.LocalRayOrigin + RayMarchingContext.LocalRayDirection * LocalHitT;
335   Объявляет — float3 WorldPosition = RayMarchingContext.WorldRayOrigin + RayMarchingContext.WorldRayDirection * LocalHitT * RayMarchingContext.LocalToWorldScale;
336   Ветка препроцессора — #if USE_ANALYTIC_DERIVATIVES
337     Объявляет — float3 WorldPosition_DDX = RayMarchingContext.WorldRayOrigin + RayMarchingContext.WorldRayDirection_DDX * LocalHitT * RayMarchingContext.LocalToWorldScale;
338     Объявляет — float3 WorldPosition_DDY = RayMarchingContext.WorldRayOrigin + RayMarchingContext.WorldRayDirection_DDY * LocalHitT * RayMarchingContext.LocalToWorldScale;
339     Обновляет WorldPosition_DDX операцией -= с WorldPosition
340     Обновляет WorldPosition_DDY операцией -= с WorldPosition
341     Ветка препроцессора — #else
342       Объявляет — float3 WorldPosition_DDX = 0.0;
343       Объявляет — float3 WorldPosition_DDY = 0.0;
346   Объявляет — FVolumeSampleContext SampleContext = CreateVolumeSampleContext(LocalPosition, WorldPosition, WorldPosition_DDX, WorldPosition_DDY, RayMarchingContext.MipLevel);
347   Объявляет — float3 Extinction = SampleExtinction(SampleContext);
349   Объявляет — float3 Emission = SampleEmission(SampleContext);
350   Обновляет Radiance операцией += с Emission * RayMarchingContext.StepSize * Transmittance
353   Обновляет Transmittance операцией *= с exp(-Extinction * RayMarchingContext.StepSize)
```

<a id="sym-922141"></a>

## RayMarchSingleScattering

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesRayMarchingUtils.ush, строка 357 · function

```
void RayMarchSingleScattering(inout FRayMarchingContext RayMarchingContext,inout FAVSM_Sampler4 TransmittanceSampler,FDeferredLightData LightData,uint LightType,uint StepCount,inout float LocalScatterTMin,inout float3 Radiance,inout float3 Transmittance)
```

AST с фрагментами · строки 357–597

```
370 Записывает в LocalScatterTMin значение RayMarchingContext.LocalRayTMax
372 Объявляет — float3 FogRadiance = 0;
373 Объявляет — float3 PrevTransmittance = Transmittance;
374 Объявляет — float4 PrevCombinedFog = 0;
375 Объявляет — float WorldFogHitT[] = { RayMarchingContext.LocalRayTMin * RayMarchingContext.LocalToWorldScale, RayMarchingContext.LocalRayTMax * RayMarchingContext.LocalToWorldScale };
380 Объявляет — float4 FogHitRadiance[] = { float4(0.0, 0.0, 0.0, 0.0), float4(0.0, 0.0, 0.0, 0.0) };
385 Если (GetFogInscatteringMode() == FOG_INSCATTERING_MODE_LINEAR_APPROX)
387   Объявляет — UNROLL for (int i = 0;
388   Операция — i < 2
388   Фрагмент с неоднозначным синтаксисом — ++i)
390   Объявляет — float3 CameraRelative_WorldPosition = RayMarchingContext.WorldRayDirection * WorldFogHitT[i];
391   Объявляет — float4 HeightFog = float4(0, 0, 0, 1);
392   Если (ShouldApplyHeightFog())
394     Записывает в HeightFog значение CalculateHeightFog(CameraRelative_WorldPosition)
397   Объявляет — float4 CombinedFog = HeightFog;
398   Если (ShouldApplyVolumetricFog() && FogStruct.ApplyVolumetricFog > 0)
400     Объявляет — float3 WorldPosition = CameraRelative_WorldPosition + RayMarchingContext.WorldRayOrigin;
401     Объявляет — const uint EyeIndex = 0;
402     Объявляет — float3 VolumeUV = ComputeVolumeUV_DEPRECATED(WorldPosition, DFHackToFloat(PrimaryView.WorldToClip));
403     Записывает в CombinedFog значение CombineVolumetricFog(HeightFog, VolumeUV, EyeIndex, WorldFogHitT[i])
406   Записывает в FogHitRadiance[i] значение CombinedFog
410 Объявляет — float WorldShadowBias = CalcShadowBias();
412 Объявляет — float StepSize = RayMarchingContext.StepSize;
413 Объявляет — float JitterSize = StepSize * RayMarchingContext.Jitter;
415 Объявляет — float RandomSample = RayMarchingContext.Jitter;
417 Объявляет — bool bFirstScatterEvent = true;
419 Цикл — for (uint StepIndex = 0; StepIndex < StepCount; ++StepIndex)
422   Объявляет — float LocalHitT = RayMarchingContext.LocalRayTMin + RayMarchingContext.StepSize * (RayMarchingContext.Jitter + StepIndex);
423   Если (StepIndex == StepCount - 1)
425     Объявляет — float UnjitteredLocalHitT = LocalHitT - JitterSize;
426     Записывает в StepSize значение RayMarchingContext.LocalRayTMax - UnjitteredLocalHitT
429   Объявляет — float WorldHitT = LocalHitT * RayMarchingContext.LocalToWorldScale;
430   Объявляет — float3 LocalPosition = RayMarchingContext.LocalRayOrigin + RayMarchingContext.LocalRayDirection * LocalHitT;
431   Объявляет — float3 WorldPosition = RayMarchingContext.WorldRayOrigin + RayMarchingContext.WorldRayDirection * WorldHitT;
433   Объявляет — FVolumeSampleContext SampleContext;
434   Если (IsOfflineRender())
436     Объявляет — float3 FilterWidth = 1.0;
437     Объявляет — float Rand = RayMarchingContext.RandSequence.Get1D();
438     Объявляет — int StochasticFilteringMode = GetStochasticFilteringMode();
439     Записывает в SampleContext значение CreateVolumeSampleContext(LocalPosition, WorldPosition, FilterWidth, RayMarchingContext.MipLevel, Rand, StochasticFilteringMode)
441   Иначе
443     Ветка препроцессора — #if USE_ANALYTIC_DERIVATIVES
444       Объявляет — float3 WorldPosition_DDX = RayMarchingContext.WorldRayOrigin + RayMarchingContext.WorldRayDirection_DDX * WorldHitT;
445       Объявляет — float3 WorldPosition_DDY = RayMarchingContext.WorldRayOrigin + RayMarchingContext.WorldRayDirection_DDY * WorldHitT;
446       Обновляет WorldPosition_DDX операцией -= с WorldPosition
447       Обновляет WorldPosition_DDY операцией -= с WorldPosition
448       Ветка препроцессора — #else
449         Объявляет — float3 WorldPosition_DDX = 0.0;
450         Объявляет — float3 WorldPosition_DDY = 0.0;
453     Записывает в SampleContext значение CreateVolumeSampleContext(LocalPosition, WorldPosition, WorldPosition_DDX, WorldPosition_DDY, RayMarchingContext.MipLevel)
456   Если (RayMarchingContext.bApplyEmissionAndTransmittance)
458     Объявляет — float3 Emission = SampleEmission(SampleContext);
459     Обновляет Radiance операцией += с Emission * StepSize * Transmittance
461     Если (GetIndirectLightingMode() == INDIRECT_LIGHTING_MODE_SINGLE_SCATTERING)
463       Объявляет — float3 IndirectInscattering = ComputeIndirectInscattering(WorldPosition, RayMarchingContext.WorldRayDirection);
464       Объявляет — float3 Extinction = SampleExtinction(SampleContext);
465       Объявляет — float3 Albedo = SampleAlbedo(SampleContext);
466       Объявляет — float3 ScatteringCoefficient = Albedo * Extinction;
468       Обновляет Radiance операцией += с IndirectInscattering * ScatteringCoefficient * Transmittance * StepSize
472   Объявляет — float3 Extinction = SampleExtinction(SampleContext);
473   Если (RayMarchingContext.bApplyDirectLighting && (any(Extinction > 0)))
475     Объявляет — float3 RadianceSample = 0;
478     Объявляет — float3 Albedo = SampleAlbedo(SampleContext);
479     Если (any(Albedo > 0.0))
481       Ветка препроцессора — #if DIM_USE_INSCATTERING_VOLUME
482         Объявляет — float3 LocalShadowRayOrigin = mul(float4(WorldPosition, 1.0), GetWorldToLocal()).xyz;
483         Объявляет — float3 LocalBoundsMin = GetLocalBoundsOrigin() - GetLocalBoundsExtent();
484         Объявляет — float3 TransmittanceUVW = saturate((LocalShadowRayOrigin - LocalBoundsMin) / (2.0 * GetLocalBoundsExtent()));
485         Объявляет — float MipLevel = 0;
487         Объявляет — float3 Inscattering = SampleLightingCache(TransmittanceUVW, MipLevel) * View.OneOverPreExposure;
488         Ветка препроцессора — #else
489           Объявляет — float3 Inscattering = ComputeInscattering(WorldPosition, LightData, LightType, RayMarchingContext.MaxStepCount, WorldShadowBias, RayMarchingContext.bApplyShadowTransmittance);
492       Объявляет — float3 ScatteringCoefficient = Albedo * Extinction;
493       Объявляет — float IsotropicPhase = 1.0 / (4.0 * PI);
494       Записывает в RadianceSample значение Inscattering * ScatteringCoefficient * IsotropicPhase * Transmittance * StepSize
496     Ветка препроцессора — #if 0
498       Если (any(Transmittance < RandomSample))
500         Записывает в LocalScatterTMin значение min(LocalHitT, LocalScatterTMin)
503     Если (GetFogInscatteringMode() == FOG_INSCATTERING_MODE_REFERENCE)
505       Объявляет — float WorldRayT = LocalHitT * RayMarchingContext.LocalToWorldScale;
506       Объявляет — float3 CameraRelative_WorldPosition = RayMarchingContext.WorldRayDirection * WorldRayT;
507       Объявляет — float4 HeightFog = float4(0, 0, 0, 1);
508       Если (ShouldApplyHeightFog())
510         Записывает в HeightFog значение CalculateHeightFog(CameraRelative_WorldPosition)
513       Объявляет — float4 CombinedFog = HeightFog;
514       Если (ShouldApplyVolumetricFog() && FogStruct.ApplyVolumetricFog > 0)
516         Объявляет — float3 WorldPosition = CameraRelative_WorldPosition + RayMarchingContext.WorldRayOrigin;
517         Объявляет — const uint EyeIndex = 0;
518         Объявляет — float3 VolumeUV = ComputeVolumeUV_DEPRECATED(WorldPosition, DFHackToFloat(PrimaryView.WorldToClip));
519         Записывает в CombinedFog значение CombineVolumetricFog(HeightFog, VolumeUV, EyeIndex, WorldRayT)
523       Обновляет RadianceSample операцией *= с CombinedFog.a
526       Объявляет — float3 DeltaTransmittance = clamp(Transmittance / PrevTransmittance, 0.0, 1.0);
527       Объявляет — float3 DeltaFogRadiance = CombinedFog.rgb - PrevCombinedFog.rgb;
528       Обновляет FogRadiance операцией += с DeltaFogRadiance * DeltaTransmittance
530       Записывает в PrevCombinedFog значение CombinedFog
532     Иначе
532       Если (GetFogInscatteringMode() == FOG_INSCATTERING_MODE_LINEAR_APPROX)
534         Объявляет — float WorldRayT = LocalHitT * RayMarchingContext.LocalToWorldScale;
535         Объявляет — float Weight = saturate((WorldRayT - WorldFogHitT[0]) / (WorldFogHitT[1] - WorldFogHitT[0]));
536         Объявляет — float4 CombinedFog = lerp(FogHitRadiance[0], FogHitRadiance[1], Weight);
539         Обновляет RadianceSample операцией *= с CombinedFog.a
542         Объявляет — float3 DeltaTransmittance = clamp(Transmittance / PrevTransmittance, 0.0, 1.0);
543         Объявляет — float3 DeltaFogRadiance = CombinedFog.rgb - PrevCombinedFog.rgb;
544         Обновляет FogRadiance операцией += с DeltaFogRadiance * DeltaTransmittance
546         Записывает в PrevCombinedFog значение CombinedFog
550     Обновляет Radiance операцией += с RadianceSample
553   Ветка препроцессора — #if USE_CAMERA_AVSM
555     Записывает в Transmittance значение AVSM_Sampler4_Eval(TransmittanceSampler, WorldHitT)
556     Ветка препроцессора — #else
557       Если (any(Extinction > 0.0))
561         Записывает в RayMarchingContext.LocalScatterT1 значение RayMarchingContext.LocalRayTMax
562         Если (bFirstScatterEvent)
564           Записывает в RayMarchingContext.LocalScatterT0 значение LocalScatterTMin = LocalHitT
565           Записывает в RayMarchingContext.Transmittance0 значение Transmittance
566           Записывает в bFirstScatterEvent значение false
571       Обновляет Transmittance операцией *= с exp(-Extinction * StepSize)
574   Объявляет — float Epsilon = 1.0e-7;
575   Если (all(Transmittance < Epsilon))
577     Записывает в Transmittance значение 0.0
578     Выходит из ближайшего цикла или switch — break;
581   Обновляет LocalHitT операцией += с StepSize
584 Если (GetFogInscatteringMode() != FOG_INSCATTERING_MODE_OFF)
590   Объявляет — float3 FogAlpha = clamp(PrevTransmittance - Transmittance, 0.0, 1.0);
595   Обновляет Radiance операцией += с FogRadiance.rgb * FogAlpha
```

<a id="sym-922142"></a>

## RayMarchSingleScatteringReferenceFastPath

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesRayMarchingUtils.ush, строка 599 · function

```
void RayMarchSingleScatteringReferenceFastPath(inout FRayMarchingContext RayMarchingContext,inout FAVSM_Sampler4 TransmittanceSampler,uint StepCount,inout float3 Radiance,inout float3 Transmittance)
```

AST · строки 599–692

```
609 Цикл — for (uint StepIndex = 0; StepIndex < StepCount; ++StepIndex)
611   Объявляет — float StepSize = RayMarchingContext.StepSize;
612   Объявляет — float LocalHitT = RayMarchingContext.LocalRayTMin + RayMarchingContext.StepSize * (RayMarchingContext.Jitter + StepIndex);
613   Объявляет — float WorldHitT = LocalHitT * RayMarchingContext.LocalToWorldScale;
614   Объявляет — float3 LocalPosition = RayMarchingContext.LocalRayOrigin + RayMarchingContext.LocalRayDirection * LocalHitT;
615   Объявляет — float3 WorldPosition = RayMarchingContext.WorldRayOrigin + RayMarchingContext.WorldRayDirection * WorldHitT;
616   Ветка препроцессора — #if USE_ANALYTIC_DERIVATIVES
617     Объявляет — float3 WorldPosition_DDX = RayMarchingContext.WorldRayOrigin + RayMarchingContext.WorldRayDirection_DDX * WorldHitT;
618     Объявляет — float3 WorldPosition_DDY = RayMarchingContext.WorldRayOrigin + RayMarchingContext.WorldRayDirection_DDY * WorldHitT;
619     Обновляет WorldPosition_DDX операцией -= с WorldPosition
620     Обновляет WorldPosition_DDY операцией -= с WorldPosition
621     Ветка препроцессора — #else
622       Объявляет — float3 WorldPosition_DDX = 0.0;
623       Объявляет — float3 WorldPosition_DDY = 0.0;
626   Объявляет — FVolumeSampleContext SampleContext = CreateVolumeSampleContext(LocalPosition, WorldPosition, WorldPosition_DDX, WorldPosition_DDY, RayMarchingContext.MipLevel);
629   Если (RayMarchingContext.bApplyEmissionAndTransmittance)
631     Объявляет — float3 Emission = SampleEmission(SampleContext);
632     Обновляет Radiance операцией += с Emission * StepSize * Transmittance
634     Ветка препроцессора — #if DIM_USE_LUMEN_GI
635       Объявляет — FTwoBandSHVectorRGB TranslucencyGISH = GetTranslucencyGIVolumeLighting(DFPromote(WorldPosition), PrimaryView.WorldToClip, true);
637       Объявляет — FTwoBandSHVector RotatedHGZonalHarmonic;
638       Объявляет — float3 CameraVector = normalize(RayMarchingContext.WorldRayDirection);
639       Объявляет — float PhaseG = 0.0;
640       Записывает в RotatedHGZonalHarmonic.V значение float4(1.0f, CameraVector.y, CameraVector.z, CameraVector.x) * float4(1.0f, PhaseG, PhaseG, PhaseG)
641       Объявляет — float3 IndirectInscattering = max(DotSH(TranslucencyGISH, RotatedHGZonalHarmonic), 0) / PI;
642       Обновляет IndirectInscattering операцией *= с GetIndirectInscatteringFactor()
644       Объявляет — float3 Extinction = SampleExtinction(SampleContext);
645       Объявляет — float3 Albedo = SampleAlbedo(SampleContext);
646       Объявляет — float3 ScatteringCoefficient = Albedo * Extinction;
647       Объявляет — float AmbientOcclusion = EvalAmbientOcclusion(WorldPosition);
650       Обновляет Radiance операцией += с IndirectInscattering * AmbientOcclusion * ScatteringCoefficient * Transmittance * StepSize
655   Объявляет — float3 Extinction = SampleExtinction(SampleContext);
656   Если (RayMarchingContext.bApplyDirectLighting && (any(Extinction > 0)))
658     Объявляет — float3 RadianceSample = 0;
661     Объявляет — float3 Albedo = SampleAlbedo(SampleContext);
662     Если (any(Albedo > 0.0))
665       Объявляет — float3 LocalBoundsMin = GetLocalBoundsOrigin() - GetLocalBoundsExtent();
666       Объявляет — float3 UVW = saturate((LocalPosition - LocalBoundsMin) / (2.0 * GetLocalBoundsExtent()));
667       Объявляет — float3 Inscattering = SampleLightingCache(UVW, 0) * View.OneOverPreExposure;
670       Объявляет — float3 ScatteringCoefficient = Albedo * Extinction;
671       Объявляет — float IsotropicPhase = 1.0 / (4.0 * PI);
672       Записывает в RadianceSample значение Inscattering * ScatteringCoefficient * IsotropicPhase * Transmittance * StepSize
675     Обновляет Radiance операцией += с RadianceSample
679   Ветка препроцессора — #if USE_CAMERA_AVSM
680     Записывает в Transmittance значение AVSM_Sampler4_Eval(TransmittanceSampler, WorldHitT)
681     Ветка препроцессора — #else
682       Обновляет Transmittance операцией *= с exp(-Extinction * StepSize)
685   Объявляет — float Epsilon = 1.0e-7;
686   Если (all(Transmittance < Epsilon))
688     Записывает в Transmittance значение 0.0
689     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-922143"></a>

## GetDownsampledResolution

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesShadowMask.usf, строка 43 · function

```
int2 GetDownsampledResolution(int2 Resolution,int Factor)
```

AST · строки 43–46

```
45 Возвращает (Resolution + Factor - 1) / Factor
```

<a id="sym-922144"></a>

## GetScaledViewRect

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesShadowMask.usf, строка 48 · function

```
int2 GetScaledViewRect()
```

Возвращает результат GetDownsampledResolution с аргументами View.ViewSizeAndInvSize.xy, DownsampleFactor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает GetDownsampledResolution(View.ViewSizeAndInvSize.xy, DownsampleFactor)
```

<a id="sym-922145"></a>

## SampleTransmittance

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesShadowMask.usf, строка 53 · function

```
float SampleTransmittance(float3 TranslatedWorldPosition,float3 LightTranslatedWorldPosition)
```

AST · строки 53–63

```
58 Ветка препроцессора — #if SHADOW_TYPE == SHADOW_TYPE_VOLUMETRIC_SHADOW_MAP
59   Возвращает AVSM_SampleTransmittance(TranslatedWorldPosition, LightTranslatedWorldPosition)
60   Ветка препроцессора — #else
61     Возвращает BeerShadowMap_SampleTransmittance(TranslatedWorldPosition, LightTranslatedWorldPosition)
```

<a id="sym-922146"></a>

## InterlockedAdd

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesSparseVoxelPipeline.usf, строка 104 · prototype

```
InterlockedAdd(RWNumVoxelsBuffer[0],ValidCount,EntryIndex)
```

Вхождение вызова · строки 104–104

```
104 В теле другой функции вызывается InterlockedAdd(RWNumVoxelsBuffer[0], ValidCount, EntryIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922147"></a>

## GetLocalToWorld

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesSparseVoxelUniformBufferUtils.ush, строка 5 · function

```
float4x4 GetLocalToWorld()
```

AST · строки 5–8

```
7 Возвращает SparseVoxelUniformBuffer.LocalToWorld
```

<a id="sym-922148"></a>

## GetWorldToLocal

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesSparseVoxelUniformBufferUtils.ush, строка 10 · function

```
float4x4 GetWorldToLocal()
```

AST · строки 10–13

```
12 Возвращает SparseVoxelUniformBuffer.WorldToLocal
```

<a id="sym-922149"></a>

## GetLocalBoundsOrigin

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesSparseVoxelUniformBufferUtils.ush, строка 15 · function

```
float3 GetLocalBoundsOrigin()
```

AST · строки 15–18

```
17 Возвращает SparseVoxelUniformBuffer.LocalBoundsOrigin
```

<a id="sym-922150"></a>

## GetLocalBoundsExtent

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesSparseVoxelUniformBufferUtils.ush, строка 20 · function

```
float3 GetLocalBoundsExtent()
```

AST · строки 20–23

```
22 Возвращает SparseVoxelUniformBuffer.LocalBoundsExtent
```

<a id="sym-922151"></a>

## GetMaxTraceDistance

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesSparseVoxelUniformBufferUtils.ush, строка 25 · function

```
float GetMaxTraceDistance()
```

AST · строки 25–28

```
27 Возвращает SparseVoxelUniformBuffer.MaxTraceDistance
```

<a id="sym-922152"></a>

## GetMaxShadowTraceDistance

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesSparseVoxelUniformBufferUtils.ush, строка 30 · function

```
float GetMaxShadowTraceDistance()
```

AST · строки 30–33

```
32 Возвращает SparseVoxelUniformBuffer.MaxShadowTraceDistance
```

<a id="sym-922153"></a>

## GetStepSize

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesSparseVoxelUniformBufferUtils.ush, строка 35 · function

```
float GetStepSize()
```

AST · строки 35–38

```
37 Возвращает SparseVoxelUniformBuffer.StepSize
```

<a id="sym-922154"></a>

## GetStepFactor

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesSparseVoxelUniformBufferUtils.ush, строка 40 · function

```
float GetStepFactor()
```

AST · строки 40–43

```
42 Возвращает SparseVoxelUniformBuffer.StepFactor
```

<a id="sym-922155"></a>

## GetShadowStepSize

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesSparseVoxelUniformBufferUtils.ush, строка 45 · function

```
float GetShadowStepSize()
```

AST · строки 45–48

```
47 Возвращает SparseVoxelUniformBuffer.ShadowStepSize
```

<a id="sym-922156"></a>

## GetShadowStepFactor

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesSparseVoxelUniformBufferUtils.ush, строка 50 · function

```
float GetShadowStepFactor()
```

AST · строки 50–53

```
52 Возвращает SparseVoxelUniformBuffer.ShadowStepFactor
```

<a id="sym-922157"></a>

## GetStochasticFilteringMode

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesSparseVoxelUniformBufferUtils.ush, строка 55 · function

```
int GetStochasticFilteringMode()
```

AST · строки 55–58

```
57 Возвращает STOCHASTIC_FILTERING_TRILINEAR
```

<a id="sym-922158"></a>

## ShouldApplyHeightFog

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesSparseVoxelUniformBufferUtils.ush, строка 60 · function

```
int ShouldApplyHeightFog()
```

AST · строки 60–63

```
62 Возвращает SparseVoxelUniformBuffer.bApplyHeightFog
```

<a id="sym-922159"></a>

## ShouldApplyVolumetricFog

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesSparseVoxelUniformBufferUtils.ush, строка 65 · function

```
int ShouldApplyVolumetricFog()
```

AST · строки 65–68

```
67 Возвращает SparseVoxelUniformBuffer.bApplyVolumetricFog
```

<a id="sym-922160"></a>

## GetIndirectInscatteringFactor

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesSparseVoxelUniformBufferUtils.ush, строка 70 · function

```
float GetIndirectInscatteringFactor()
```

AST · строки 70–73

```
72 Возвращает SparseVoxelUniformBuffer.IndirectInscatteringFactor
```

<a id="sym-922161"></a>

## GetVolumeResolution

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesSparseVoxelUniformBufferUtils.ush, строка 75 · function

```
uint3 GetVolumeResolution()
```

AST · строки 75–78

```
77 Возвращает SparseVoxelUniformBuffer.VolumeResolution
```

<a id="sym-922162"></a>

## GetNumVoxels

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesSparseVoxelUniformBufferUtils.ush, строка 80 · function

```
uint GetNumVoxels()
```

Возвращает результат индексирования SparseVoxelUniformBuffer.NumVoxelsBuffer значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа SparseVoxelUniformBuffer.NumVoxelsBuffer.

AST · строки 80–83

```
82 Возвращает SparseVoxelUniformBuffer.NumVoxelsBuffer[0]
```

<a id="sym-922163"></a>

## GetVoxelDataPacked

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesSparseVoxelUniformBufferUtils.ush, строка 85 · function

```
FVoxelDataPacked GetVoxelDataPacked(uint VoxelIndex)
```

Возвращает результат индексирования SparseVoxelUniformBuffer.VoxelBuffer значением VoxelIndex. Проверка допустимости индекса внутри оператора [] зависит от типа SparseVoxelUniformBuffer.VoxelBuffer.

AST · строки 85–88

```
87 Возвращает SparseVoxelUniformBuffer.VoxelBuffer[VoxelIndex]
```

<a id="sym-922164"></a>

## CreateVolumeSampleContext

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesSparseVoxelUniformBufferUtils.ush, строка 96 · function

```
FVolumeSampleContext CreateVolumeSampleContext(float3 LocalPosition,float3 WorldPosition,float3 WorldPosition_DDX,float3 WorldPosition_DDY,float MipLevel)
```

AST · строки 96–112

```
104 Объявляет — float3 LocalBoundsMin = GetLocalBoundsOrigin() - GetLocalBoundsExtent();
105 Объявляет — float3 LocalBoundsMax = GetLocalBoundsOrigin() + GetLocalBoundsExtent();
107 Объявляет — FVolumeSampleContext VolumeSampleContext;
108 Записывает в VolumeSampleContext.UVW значение (LocalPosition - LocalBoundsMin) / (LocalBoundsMax - LocalBoundsMin)
109 Записывает в VolumeSampleContext.MipLevel значение MipLevel
111 Возвращает VolumeSampleContext
```

<a id="sym-922165"></a>

## CreateVolumeSampleContext

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesSparseVoxelUniformBufferUtils.ush, строка 114 · function

```
FVolumeSampleContext CreateVolumeSampleContext(float3 LocalPosition,float3 WorldPosition,float MipLevel)
```

AST · строки 114–126

```
116 Объявляет — float3 WorldPosition_DDX = 0.0;
117 Объявляет — float3 WorldPosition_DDY = 0.0;
119 Возвращает CreateVolumeSampleContext( LocalPosition, WorldPosition, WorldPosition_DDX, WorldPosition_DDY, MipLevel )
```

<a id="sym-922166"></a>

## CreateVolumeSampleContext

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesSparseVoxelUniformBufferUtils.ush, строка 128 · function

```
FVolumeSampleContext CreateVolumeSampleContext(float3 LocalPosition,float3 WorldPosition,float3 FilterWidth,float MipLevel,float Rand,int SamplingMethod)
```

AST · строки 128–150

```
135 Если (SamplingMethod == STOCHASTIC_FILTERING_CONSTANT)
137   Записывает в LocalPosition значение StochasticFilteringConstant(LocalPosition, Rand)
139 Иначе
139   Если (SamplingMethod == STOCHASTIC_FILTERING_TRILINEAR)
141     Записывает в LocalPosition значение StochasticFilteringTrilinear(LocalPosition, Rand)
143   Иначе
143     Если (SamplingMethod == STOCHASTIC_FILTERING_TRICUBIC)
145       Записывает в LocalPosition значение StochasticFilteringTricubic(LocalPosition, Rand)
148 Записывает в WorldPosition значение mul(float4(LocalPosition, 1.0), GetLocalToWorld()).xyz
149 Возвращает CreateVolumeSampleContext(LocalPosition, WorldPosition, MipLevel)
```

<a id="sym-922167"></a>

## SampleExtinction

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesSparseVoxelUniformBufferUtils.ush, строка 152 · function

```
float3 SampleExtinction(inout FVolumeSampleContext Context)
```

AST · строки 152–161

```
154 Объявляет — float3 Extinction = Texture3DSampleLevel( SparseVoxelUniformBuffer.ExtinctionTexture, SparseVoxelUniformBuffer.TextureSampler, Context.UVW, Context.MipLevel).rgb;
160 Возвращает Extinction
```

<a id="sym-922168"></a>

## SampleEmission

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesSparseVoxelUniformBufferUtils.ush, строка 163 · function

```
float3 SampleEmission(inout FVolumeSampleContext Context)
```

AST · строки 163–172

```
165 Объявляет — float3 Emission = Texture3DSampleLevel( SparseVoxelUniformBuffer.EmissionTexture, SparseVoxelUniformBuffer.TextureSampler, Context.UVW, Context.MipLevel).xyz;
171 Возвращает Emission
```

<a id="sym-922169"></a>

## SampleAlbedo

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesSparseVoxelUniformBufferUtils.ush, строка 174 · function

```
float3 SampleAlbedo(inout FVolumeSampleContext Context)
```

AST · строки 174–183

```
176 Объявляет — float3 Albedo = Texture3DSampleLevel( SparseVoxelUniformBuffer.AlbedoTexture, SparseVoxelUniformBuffer.TextureSampler, Context.UVW, Context.MipLevel).xyz;
182 Возвращает Albedo
```

<a id="sym-922170"></a>

## EncodeVoxelData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesSparseVoxelUtils.ush, строка 17 · function

```
FVoxelDataPacked EncodeVoxelData(uint3 VoxelIndex,uint MipLevel,uint3 VolumeResolutionAtMipLevel)
```

AST · строки 17–29

```
19 Объявляет — FVoxelDataPacked VoxelDataPacked = (FVoxelDataPacked)0;
22 Записывает в VoxelDataPacked.LinearIndex значение VoxelIndex.z * VolumeResolutionAtMipLevel.x * VolumeResolutionAtMipLevel.y + VoxelIndex.y * VolumeResolutionAtMipLevel.x + VoxelIndex.x
26 Записывает в VoxelDataPacked.MipLevel значение MipLevel
28 Возвращает VoxelDataPacked
```

<a id="sym-922171"></a>

## DecodeVoxelData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesSparseVoxelUtils.ush, строка 31 · function

```
FVoxelData DecodeVoxelData(FVoxelDataPacked VoxelDataPacked,uint3 VolumeResolutionAtMip0)
```

AST · строки 31–43

```
33 Объявляет — FVoxelData VoxelData;
34 Записывает в VoxelData.MipLevel значение VoxelDataPacked.MipLevel
37 Объявляет — uint3 VolumeRes = VolumeResolutionAtMip0 >> VoxelData.MipLevel;
38 Записывает в VoxelData.VoxelIndex.x значение (VoxelDataPacked.LinearIndex % (VolumeRes.x * VolumeRes.y)) % VolumeRes.x
39 Записывает в VoxelData.VoxelIndex.y значение (VoxelDataPacked.LinearIndex % (VolumeRes.x * VolumeRes.y)) / VolumeRes.x
40 Записывает в VoxelData.VoxelIndex.z значение VoxelDataPacked.LinearIndex / (VolumeRes.x * VolumeRes.y)
42 Возвращает VoxelData
```

<a id="sym-922172"></a>

## CreateEmptyVoxelData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesSparseVoxelUtils.ush, строка 45 · function

```
FVoxelData CreateEmptyVoxelData()
```

AST · строки 45–51

```
47 Объявляет — FVoxelData VoxelData;
48 Записывает в VoxelData.VoxelIndex значение 0
49 Записывает в VoxelData.MipLevel значение INVALID_VOXEL
50 Возвращает VoxelData
```

<a id="sym-922173"></a>

## IsVoxelDataValid

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesSparseVoxelUtils.ush, строка 53 · function

```
bool IsVoxelDataValid(FVoxelData VoxelData)
```

Результат определяет оператор != для левого операнда VoxelData.MipLevel и правого операнда INVALID_VOXEL.

AST · строки 53–56

```
55 Возвращает VoxelData.MipLevel != INVALID_VOXEL
```

<a id="sym-922174"></a>

## IsVoxelDataEqual

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesSparseVoxelUtils.ush, строка 58 · function

```
bool IsVoxelDataEqual(FVoxelData LHS,FVoxelData RHS)
```

AST · строки 58–64

```
60 Возвращает LHS.VoxelIndex.x == RHS.VoxelIndex.x && LHS.VoxelIndex.y == RHS.VoxelIndex.y && LHS.VoxelIndex.z == RHS.VoxelIndex.z && LHS.MipLevel == RHS.MipLevel
```

<a id="sym-922175"></a>

## GetVoxelBoundingBox

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesSparseVoxelUtils.ush, строка 72 · function

```
FBox GetVoxelBoundingBox(FVoxelData VoxelData,int3 VolumeResolution,float3 ObjectBoundsMin,float3 ObjectBoundsMax)
```

AST · строки 72–89

```
74 Объявляет — float3 MipResolution = float3( VolumeResolution.x >> VoxelData.MipLevel, VolumeResolution.y >> VoxelData.MipLevel, VolumeResolution.z >> VoxelData.MipLevel );
80 Объявляет — float3 UVW0 = VoxelData.VoxelIndex / MipResolution;
81 Объявляет — float3 UVW1 = (VoxelData.VoxelIndex + 1) / MipResolution;
82 Объявляет — float3 ObjectBoundsExtent = ObjectBoundsMax - ObjectBoundsMin;
84 Объявляет — FBox Box;
85 Объявляет — const float Epsilon = 0.0001;
86 Записывает в Box.Min значение ObjectBoundsMin + ObjectBoundsExtent * UVW0 - Epsilon
87 Записывает в Box.Max значение ObjectBoundsMin + ObjectBoundsExtent * UVW1 + Epsilon
88 Возвращает Box
```

<a id="sym-922176"></a>

## WeightedReservoir

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesStochasticFiltering.ush, строка 5 · function

```
int3 WeightedReservoir(int i,int j,float Prob,int3 Index,inout float Rand)
```

AST · строки 5–18

```
7 Если (Rand < Prob)
9   Записывает в Index[i] значение j
10   Обновляет Rand операцией /= с Prob
12 Иначе
14   Записывает в Rand значение (Rand - Prob) / (1.0 - Prob)
17 Возвращает Index
```

<a id="sym-922177"></a>

## StochasticFilteringConstant

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesStochasticFiltering.ush, строка 25 · function

```
int3 StochasticFilteringConstant(float3 Position,inout float Rand)
```

AST · строки 25–28

```
27 Возвращает Position
```

<a id="sym-922178"></a>

## StochasticFilteringTrilinear

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesStochasticFiltering.ush, строка 30 · function

```
int3 StochasticFilteringTrilinear(float3 Position,inout float Rand)
```

AST · строки 30–43

```
32 Объявляет — int3 PositionInt = floor(Position);
33 Объявляет — float3 Delta = Position - PositionInt;
35 Объявляет — int3 Index = 0;
36 Цикл — for (int i = 0; i < 3; ++i)
38   Объявляет — float Prob = Delta[i];
39   Записывает в Index значение WeightedReservoir(i, 1, Prob, Index, Rand)
42 Возвращает PositionInt + Index
```

<a id="sym-922179"></a>

## StochasticFilteringTricubic

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesStochasticFiltering.ush, строка 45 · function

```
int3 StochasticFilteringTricubic(float3 Position,inout float Rand)
```

AST · строки 45–73

```
47 Объявляет — int3 PositionInt = floor(Position);
48 Объявляет — float3 Delta = Position - PositionInt;
50 Объявляет — int3 Index = 0;
51 Цикл — for (int i = 0; i < 3; ++i)
53   Объявляет — float t = Delta[i];
54   Объявляет — float t2 = t * t;
56   Объявляет — float4 Weights = float4( (1.0 / 6.0) * (-t*t2 + 3*t2 - 3*t + 1), (1.0 / 6.0) * (3*t*t2 - 6*t2 + 4), (1.0 / 6.0) * (-3*t*t2 + 3*t2 + 3*t + 1), (1.0 / 6.0) * t*t2 );
63   Объявляет — float Sum = Weights[0];
64   Цикл — for (int j = 0; j < 3; ++j)
66     Обновляет Sum операцией += с Weights[j + 1]
67     Объявляет — float Prob = Weights[j + 1] / Sum;
68     Записывает в Index значение WeightedReservoir(i, j + 1, Prob, Index, Rand)
72 Возвращает PositionInt - 1 + Index
```

<a id="sym-922180"></a>

## IntersectAABB

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesTracingUtils.ush, строка 8 · function

```
float2 IntersectAABB(float3 RayOrigin,float3 RayDirection,float RayTMin,float RayTMax,float3 BoxMin,float3 BoxMax)
```

AST · строки 8–27

```
10 Объявляет — float3 InvRayDir = 1.0 / RayDirection;
12 Объявляет — float3 FirstPlaneIntersections = (BoxMin - RayOrigin) * InvRayDir;
14 Объявляет — float3 SecondPlaneIntersections = (BoxMax - RayOrigin) * InvRayDir;
16 Объявляет — float3 ClosestPlaneIntersections = min(FirstPlaneIntersections, SecondPlaneIntersections);
18 Объявляет — float3 FurthestPlaneIntersections = max(FirstPlaneIntersections, SecondPlaneIntersections);
20 Объявляет — float2 BoxIntersections;
22 Записывает в BoxIntersections.x значение max(ClosestPlaneIntersections.x, max(ClosestPlaneIntersections.y, ClosestPlaneIntersections.z))
24 Записывает в BoxIntersections.y значение min(FurthestPlaneIntersections.x, min(FurthestPlaneIntersections.y, FurthestPlaneIntersections.z))
26 Возвращает float2(max(BoxIntersections.x, RayTMin), min(BoxIntersections.y, RayTMax))
```

<a id="sym-922181"></a>

## Calculate3DVelocityAtWorldPos

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesTracingUtils.ush, строка 29 · function

```
float3 Calculate3DVelocityAtWorldPos(float3 WorldRayOrigin,float3 WorldRayDirection,float WorldHitT)
```

AST · строки 29–42

```
31 Объявляет — float3 WorldPos = WorldRayOrigin + WorldRayDirection * WorldHitT;
32 Объявляет — float3 TranslatedWorldPos = DFHackToFloat(DFFastAdd(WorldPos, PrimaryView.PreViewTranslation));
33 Объявляет — float4 ClipPos = mul(float4(TranslatedWorldPos, 1), View.TranslatedWorldToClip);
34 Обновляет ClipPos операцией /= с ClipPos.w
36 Объявляет — float3 PreViewTranslationOffset = DFFastLocalSubtractDemote(PrimaryView.PreViewTranslation, PrimaryView.PrevPreViewTranslation);
37 Объявляет — float3 PrevTranslatedWorldPos = mul(float4(GetScreenPositionForProjectionType(ClipPos.xy, WorldHitT), WorldHitT, 1), View.PrevScreenToTranslatedWorld).xyz + PreViewTranslationOffset;
38 Объявляет — float4 PrevClipPos = mul(float4(PrevTranslatedWorldPos, 1), View.TranslatedWorldToClip);
39 Обновляет PrevClipPos операцией /= с PrevClipPos.w
41 Возвращает Calculate3DVelocity(ClipPos, PrevClipPos)
```

<a id="sym-922182"></a>

## GetLightingCacheResolution

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesTransmittanceVolumeUtils.ush, строка 14 · function

```
uint3 GetLightingCacheResolution()
```

AST · строки 14–17

```
16 Возвращает LightingCacheResolution
```

<a id="sym-922183"></a>

## GetLightingCacheVoxelBias

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesTransmittanceVolumeUtils.ush, строка 19 · function

```
float GetLightingCacheVoxelBias()
```

AST · строки 19–22

```
21 Возвращает LightingCacheVoxelBias
```

<a id="sym-922184"></a>

## SampleLightingCache

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesTransmittanceVolumeUtils.ush, строка 24 · function

```
float3 SampleLightingCache(float3 UVW,float MipLevel)
```

AST · строки 24–33

```
26 Объявляет — float3 Transmittance = Texture3DSampleLevel( LightingCacheTexture, View.SharedTrilinearClampedSampler, UVW, MipLevel).xyz;
32 Возвращает Transmittance
```

<a id="sym-922185"></a>

## GetAdaptiveVolumetricShadowMap

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVisualizeCascades.usf, строка 31 · function

```
FAdaptiveVolumetricShadowMap GetAdaptiveVolumetricShadowMap()
```

AST · строки 31–55

```
33 Объявляет — FAdaptiveVolumetricShadowMap ShadowMap;
34 Цикл — for (int i = 0; i < 6; ++i)
36   Записывает в ShadowMap.TranslatedWorldToShadow[i] значение AVSM.TranslatedWorldToShadow[i]
37   Записывает в ShadowMap.TranslatedWorldOrigin[i] значение AVSM.TranslatedWorldOrigin[i].xyz
38   Записывает в ShadowMap.TranslatedWorldPlane[i] значение AVSM.TranslatedWorldPlane[i]
39   Записывает в ShadowMap.SplitDepths[i] значение AVSM.SplitDepths[i]
42 Записывает в ShadowMap.Resolution значение AVSM.Resolution
43 Записывает в ShadowMap.DownsampleFactor значение AVSM.DownsampleFactor
44 Записывает в ShadowMap.NumShadowMatrices значение AVSM.NumShadowMatrices
45 Записывает в ShadowMap.MaxSampleCount значение AVSM.MaxSampleCount
46 Записывает в ShadowMap.bIsEmpty значение AVSM.bIsEmpty
47 Записывает в ShadowMap.bIsDirectionalLight значение AVSM.bIsDirectionalLight
49 Записывает в ShadowMap.IndirectionBuffer значение AVSM.IndirectionBuffer
50 Записывает в ShadowMap.SampleBuffer значение AVSM.SampleBuffer
52 Записывает в ShadowMap.RadianceTexture значение AVSM.RadianceTexture
53 Записывает в ShadowMap.TextureSampler значение AVSM.TextureSampler
54 Возвращает ShadowMap
```

<a id="sym-922186"></a>

## GetDownsampledResolution

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVisualizeCascades.usf, строка 57 · function

```
int2 GetDownsampledResolution(int2 Resolution,int Factor)
```

AST · строки 57–60

```
59 Возвращает (Resolution + Factor - 1) / Factor
```

<a id="sym-922187"></a>

## GetScaledViewRect

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVisualizeCascades.usf, строка 62 · function

```
int2 GetScaledViewRect()
```

Возвращает результат GetDownsampledResolution с аргументами View.ViewSizeAndInvSize.xy, DownsampleFactor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает GetDownsampledResolution(View.ViewSizeAndInvSize.xy, DownsampleFactor)
```

<a id="sym-922188"></a>

## FaceToColor

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVisualizeCascades.usf, строка 67 · function

```
float3 FaceToColor(int Face)
```

AST · строки 67–84

```
69 Если (Face == 3)
71   Возвращает float3(0, 1, 0)
73 Иначе
73   Если (Face == 2)
75     Возвращает float3(0, 1, 1)
77   Иначе
77     Если (Face == 1)
79       Возвращает float3(0, 0, 1)
83 Возвращает float3(1, 0, 1)
```

<a id="sym-922189"></a>

## GetMaxTraceDistance

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVisualizeCascades.usf, строка 86 · function

```
float GetMaxTraceDistance()
```

AST · строки 86–90

```
89 Возвращает 100000.0f
```

<a id="sym-922190"></a>

## CalcVoxelBounds

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridPipeline.usf, строка 50 · function

```
void CalcVoxelBounds(float3 VoxelIndex,float3 GridResolution,float3 WorldBoundsMin,float3 WorldBoundsMax,inout float3 VoxelBoundsMin,inout float3 VoxelBoundsMax)
```

AST · строки 50–56

```
53 Объявляет — float3 WorldBoundsExtent = WorldBoundsMax - WorldBoundsMin;
54 Записывает в VoxelBoundsMin значение WorldBoundsMin + WorldBoundsExtent * (VoxelIndex / GridResolution)
55 Записывает в VoxelBoundsMax значение WorldBoundsMin + WorldBoundsExtent * ((VoxelIndex + 1) / GridResolution)
```

<a id="sym-922191"></a>

## CalcTopLevelVoxelBounds

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridPipeline.usf, строка 58 · function

```
void CalcTopLevelVoxelBounds(float3 VoxelIndex,inout float3 VoxelBoundsMin,inout float3 VoxelBoundsMax)
```

Передаёт управление CalcVoxelBounds с аргументами VoxelIndex, TopLevelGridResolution, TopLevelGridWorldBoundsMin, TopLevelGridWorldBoundsMax, VoxelBoundsMin, VoxelBoundsMax. Сам вызов записан как отдельная инструкция.

AST · строки 58–62

```
60 Вызывает CalcVoxelBounds(VoxelIndex, TopLevelGridResolution, TopLevelGridWorldBoundsMin, TopLevelGridWorldBoundsMax, VoxelBoundsMin, VoxelBoundsMax)
```

<a id="sym-922192"></a>

## GetVoxelCenter

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridPipeline.usf, строка 64 · function

```
float3 GetVoxelCenter(float3 VoxelIndex,inout float3 VoxelBoundsMin,inout float3 VoxelBoundsMax)
```

AST · строки 64–68

```
66 Объявляет — float3 TopLevelGridWorldBoundsExtent = TopLevelGridWorldBoundsMax - TopLevelGridWorldBoundsMin;
67 Возвращает TopLevelGridWorldBoundsMin + TopLevelGridWorldBoundsExtent * ((VoxelIndex + 0.5) / TopLevelGridResolution)
```

<a id="sym-922193"></a>

## PrimitiveIntersectsVoxel

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridPipeline.usf, строка 70 · function

```
bool PrimitiveIntersectsVoxel(float3 VoxelBoundsMin,float3 VoxelBoundsMax)
```

AST · строки 70–78

```
72 Если (any(PrimitiveWorldBoundsMin > VoxelBoundsMax) || any(VoxelBoundsMin > PrimitiveWorldBoundsMax))
74   Возвращает false
77 Возвращает true
```

<a id="sym-922194"></a>

## CreatePlane

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridPipeline.usf, строка 81 · function

```
float4 CreatePlane(float3 P_000,float3 P_100,float3 P_010)
```

AST · строки 81–93

```
87 Объявляет — float3 X = P_100 - P_000;
88 Объявляет — float3 Y = P_010 - P_000;
90 Объявляет — float3 N = normalize(cross(X, Y));
91 Объявляет — float d = -dot(N, P_000);
92 Возвращает float4(N, d)
```

<a id="sym-922195"></a>

## CalcSignedDistance

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridPipeline.usf, строка 95 · function

```
float CalcSignedDistance(float3 P,float4 Plane)
```

AST · строки 95–98

```
97 Возвращает dot(P, Plane.xyz) + Plane.w
```

<a id="sym-922196"></a>

## BoxIntersectsFrustum

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridPipeline.usf, строка 100 · function

```
bool BoxIntersectsFrustum(float3 BoxOrigin,float3 BoxExtent,float4 Planes[5])
```

AST · строки 100–114

```
102 Цикл — for (int i = 0; i < 5; ++i)
104   Объявляет — float Distance = CalcSignedDistance(BoxOrigin, Planes[i]);
105   Объявляет — float ProjectedExtent = dot(BoxExtent, abs(Planes[i].xyz));
107   Если (Distance > ProjectedExtent)
109     Возвращает false
113 Возвращает true
```

<a id="sym-922197"></a>

## BoxIntersectsViewFrustum

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridPipeline.usf, строка 116 · function

```
bool BoxIntersectsViewFrustum(float3 BoxOrigin,float3 BoxExtent)
```

AST · строки 116–152

```
118 Объявляет — float Epsilon = 1.0e-6;
119 Объявляет — float NearDepth = 1.0;
120 Объявляет — float FarDepth = Epsilon;
122 Объявляет — FDFVector3 BoxWorldOrigin = DFPromote(BoxOrigin);
123 Объявляет — float3 BoxTranslatedWorldOrigin = DFFastToTranslatedWorld(BoxWorldOrigin, PrimaryView.PreViewTranslation);
126 Объявляет — float4 Viewport = float4(0.0, 0.0, View.ViewSizeAndInvSize.xy);
127 Объявляет — float3 W_000 = SvPositionToTranslatedWorld(float4(Viewport.xw, NearDepth, 1));
128 Объявляет — float3 W_100 = SvPositionToTranslatedWorld(float4(Viewport.zw, NearDepth, 1));
129 Объявляет — float3 W_010 = SvPositionToTranslatedWorld(float4(Viewport.xy, NearDepth, 1));
130 Объявляет — float3 W_110 = SvPositionToTranslatedWorld(float4(Viewport.zy, NearDepth, 1));
131 Объявляет — float3 W_001 = SvPositionToTranslatedWorld(float4(Viewport.xw, FarDepth, 1));
132 Объявляет — float3 W_101 = SvPositionToTranslatedWorld(float4(Viewport.zw, FarDepth, 1));
133 Объявляет — float3 W_011 = SvPositionToTranslatedWorld(float4(Viewport.xy, FarDepth, 1));
134 Объявляет — float3 W_111 = SvPositionToTranslatedWorld(float4(Viewport.zy, FarDepth, 1));
136 Объявляет — float4 Planes[5] = { // Front CreatePlane(W_000, W_010, W_100), // Back //CreatePlane(W_101, W_001, W_111), // +X CreatePlane(W_100, W_110, W_101), // +Y CreatePlane(W_010, W_011, W_110), // -X CreatePlane(W_000, W_001, W_010), // -Y CreatePlane(W_000, W_100, W_001) };
151 Возвращает BoxIntersectsFrustum(BoxTranslatedWorldOrigin, BoxExtent, Planes)
```

<a id="sym-922198"></a>

## CalcTopLevelVoxelBounds

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridPipeline.usf, строка 169 · prototype

```
CalcTopLevelVoxelBounds(VoxelIndex,VoxelBoundsMin,VoxelBoundsMax)
```

Вхождение вызова · строки 169–169

```
169 В теле другой функции вызывается CalcTopLevelVoxelBounds(VoxelIndex, VoxelBoundsMin, VoxelBoundsMax). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922199"></a>

## SetVoxelSize

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridPipeline.usf, строка 206 · prototype

```
SetVoxelSize(TopLevelGridData,VoxelSize)
```

Вхождение вызова · строки 206–206

```
206 В теле другой функции вызывается SetVoxelSize(TopLevelGridData, VoxelSize). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922200"></a>

## NextPowerOfTwo

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridPipeline.usf, строка 212 · function

```
int3 NextPowerOfTwo(int3 Value)
```

AST · строки 212–223

```
214 Обновляет Value операцией -= с 1
215 Обновляет Value операцией |= с Value >> 1
216 Обновляет Value операцией |= с Value >> 2
217 Обновляет Value операцией |= с Value >> 4
218 Обновляет Value операцией |= с Value >> 8
219 Обновляет Value операцией |= с Value >> 16
220 Обновляет Value операцией += с 1
222 Возвращает Value
```

<a id="sym-922201"></a>

## CalcTopLevelVoxelBounds

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridPipeline.usf, строка 253 · prototype

```
CalcTopLevelVoxelBounds(VoxelIndex,VoxelBoundsMin,VoxelBoundsMax)
```

Вхождение вызова · строки 253–253

```
253 В теле другой функции вызывается CalcTopLevelVoxelBounds(VoxelIndex, VoxelBoundsMin, VoxelBoundsMax). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922202"></a>

## InterlockedAdd

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridPipeline.usf, строка 277 · prototype

```
InterlockedAdd(RWIndirectionGridAllocatorBuffer[0],IndirectionVoxelCount,IndirectionGridIndex)
```

Вхождение вызова · строки 277–277

```
277 В теле другой функции вызывается InterlockedAdd(RWIndirectionGridAllocatorBuffer[0], IndirectionVoxelCount, IndirectionGridIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922203"></a>

## InterlockedExchange

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridPipeline.usf, строка 283 · prototype

```
InterlockedExchange(RWIndirectionGridAllocatorBuffer[0],IndirectionGridBufferSize,Dummy)
```

Вхождение вызова · строки 283–283

```
283 В теле другой функции вызывается InterlockedExchange(RWIndirectionGridAllocatorBuffer[0], IndirectionGridBufferSize, Dummy). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922204"></a>

## SetBottomLevelIndex

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridPipeline.usf, строка 292 · prototype

```
SetBottomLevelIndex(TopLevelGridData,IndirectionGridIndex)
```

Вхождение вызова · строки 292–292

```
292 В теле другой функции вызывается SetBottomLevelIndex(TopLevelGridData, IndirectionGridIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922205"></a>

## SetBottomLevelVoxelResolution

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridPipeline.usf, строка 293 · prototype

```
SetBottomLevelVoxelResolution(TopLevelGridData,IndirectionGridResolution)
```

Вхождение вызова · строки 293–293

```
293 В теле другой функции вызывается SetBottomLevelVoxelResolution(TopLevelGridData, IndirectionGridResolution). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922206"></a>

## SetBottomLevelIndex

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridPipeline.usf, строка 307 · prototype

```
SetBottomLevelIndex(TopLevelGridData,BottomLevelIndex)
```

Вхождение вызова · строки 307–307

```
307 В теле другой функции вызывается SetBottomLevelIndex(TopLevelGridData, BottomLevelIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922207"></a>

## SetBottomLevelVoxelResolution

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridPipeline.usf, строка 308 · prototype

```
SetBottomLevelVoxelResolution(TopLevelGridData,VoxelResolution)
```

Вхождение вызова · строки 308–308

```
308 В теле другой функции вызывается SetBottomLevelVoxelResolution(TopLevelGridData, VoxelResolution). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922208"></a>

## InterlockedAdd

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridPipeline.usf, строка 358 · prototype

```
InterlockedAdd(RWRasterTileAllocatorBuffer[0],RasterTileCount,RasterTileOffset)
```

Вхождение вызова · строки 358–358

```
358 В теле другой функции вызывается InterlockedAdd(RWRasterTileAllocatorBuffer[0], RasterTileCount, RasterTileOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922209"></a>

## InterlockedExchange

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridPipeline.usf, строка 374 · prototype

```
InterlockedExchange(RWRasterTileAllocatorBuffer[0],MaxNumRasterTiles,Dummy)
```

Вхождение вызова · строки 374–374

```
374 В теле другой функции вызывается InterlockedExchange(RWRasterTileAllocatorBuffer[0], MaxNumRasterTiles, Dummy). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922210"></a>

## GetGroupCountWrapped

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridPipeline.usf, строка 384 · function

```
uint3 GetGroupCountWrapped(uint TargetGroupCount)
```

AST · строки 384–402

```
386 Объявляет — const uint WrappedGroupStride = 128;
388 Объявляет — uint3 GroupCount = uint3(TargetGroupCount, 1, 1);
390 Если (GroupCount.x > MaxDispatchThreadGroupsPerDimension.x)
392   Записывает в GroupCount.y значение (GroupCount.x + WrappedGroupStride - 1) / WrappedGroupStride
393   Записывает в GroupCount.x значение WrappedGroupStride
395 Если (GroupCount.y > MaxDispatchThreadGroupsPerDimension.y)
397   Записывает в GroupCount.z значение (GroupCount.y + WrappedGroupStride - 1) / WrappedGroupStride
398   Записывает в GroupCount.y значение WrappedGroupStride
401 Возвращает GroupCount
```

<a id="sym-922211"></a>

## SetRasterizeBottomLevelGridIndirectArgs

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridPipeline.usf, строка 405 · function

```
[numthreads (1,1,1)]void SetRasterizeBottomLevelGridIndirectArgs()
```

AST · строки 405–411

```
407 Объявляет — uint3 GroupCount = GetGroupCountWrapped(RasterTileAllocatorBuffer[0]);
408 Записывает в RWRasterizeBottomLevelGridIndirectArgsBuffer[0] значение GroupCount.x
409 Записывает в RWRasterizeBottomLevelGridIndirectArgsBuffer[1] значение GroupCount.y
410 Записывает в RWRasterizeBottomLevelGridIndirectArgsBuffer[2] значение GroupCount.z
```

<a id="sym-922212"></a>

## UpdateMajorantData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridPipeline.usf, строка 486 · prototype

```
UpdateMajorantData(MajorantData,Extinction)
```

Вхождение вызова · строки 486–486

```
486 В теле другой функции вызывается UpdateMajorantData(MajorantData, Extinction). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922213"></a>

## UpdateMajorantData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridPipeline.usf, строка 495 · prototype

```
UpdateMajorantData(MajorantData,Extinction)
```

Вхождение вызова · строки 495–495

```
495 В теле другой функции вызывается UpdateMajorantData(MajorantData, Extinction). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922214"></a>

## SetMajorantData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridPipeline.usf, строка 500 · prototype

```
SetMajorantData(RWMajorantVoxelGridBuffer[LinearIndex],MajorantData)
```

Вхождение вызова · строки 500–500

```
500 В теле другой функции вызывается SetMajorantData(RWMajorantVoxelGridBuffer[LinearIndex], MajorantData). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922215"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridPipeline.usf, строка 533 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-922216"></a>

## SetMajorantData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridPipeline.usf, строка 543 · prototype

```
SetMajorantData(RWOutputBuffer[LinearOuputIndex],MajorantData)
```

Вхождение вызова · строки 543–543

```
543 В теле другой функции вызывается SetMajorantData(RWOutputBuffer[LinearOuputIndex], MajorantData). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922217"></a>

## CopyMaximumIntoMajorantVoxelGridCS

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridPipeline.usf, строка 548 · function

```
[numthreads (1,1,1)]void CopyMaximumIntoMajorantVoxelGridCS()
```

AST · строки 548–551

```
550 Вызывает SetMajorantData(RWMajorantVoxelGridBuffer[0], GetMajorantData(InputBuffer[0]))
```

<a id="sym-922218"></a>

## CreateTrackingResult

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridRendering.usf, строка 79 · function

```
FTrackingResult CreateTrackingResult(float Distance)
```

AST · строки 79–90

```
81 Объявляет — FTrackingResult Result = (FTrackingResult)0;
83 Записывает в Result.Radiance значение 0
84 Записывает в Result.Throughput значение 1
85 Записывает в Result.Pdf значение 0
86 Записывает в Result.Distance значение Distance
87 Записывает в Result.bIsScattering значение false
89 Возвращает Result
```

<a id="sym-922219"></a>

## ConcatenateTrackingResult

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridRendering.usf, строка 93 · function

```
FTrackingResult ConcatenateTrackingResult(FTrackingResult lhs,FTrackingResult rhs)
```

AST · строки 93–103

```
95 Объявляет — FTrackingResult Result;
97 Записывает в Result.Radiance значение rhs.Radiance * lhs.Throughput
98 Записывает в Result.Throughput значение lhs.Throughput * rhs.Throughput
99 Записывает в Result.Pdf значение lhs.Pdf * rhs.Pdf
100 Записывает в Result.Distance значение lhs.Distance + rhs.Distance
101 Записывает в Result.bIsScattering значение rhs.bIsScattering
102 Возвращает Result
```

<a id="sym-922220"></a>

## AddTrackingResult

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridRendering.usf, строка 105 · function

```
FTrackingResult AddTrackingResult(FTrackingResult lhs,FTrackingResult rhs)
```

AST · строки 105–113

```
107 Объявляет — FTrackingResult Sum;
108 Записывает в Sum.Radiance значение lhs.Radiance + rhs.Radiance
109 Записывает в Sum.Throughput значение lhs.Throughput + rhs.Throughput
110 Записывает в Sum.Pdf значение lhs.Pdf + rhs.Pdf
111 Записывает в Sum.Distance значение lhs.Distance + rhs.Distance
112 Возвращает Sum
```

<a id="sym-922221"></a>

## DivideTrackingResult

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridRendering.usf, строка 115 · function

```
FTrackingResult DivideTrackingResult(FTrackingResult Value,int SPP)
```

AST · строки 115–123

```
117 Объявляет — FTrackingResult Quotient;
118 Записывает в Quotient.Radiance значение Value.Radiance / SPP
119 Записывает в Quotient.Throughput значение Value.Throughput / SPP
120 Записывает в Quotient.Pdf значение Value.Pdf / SPP
121 Записывает в Quotient.Distance значение Value.Distance / SPP
122 Возвращает Quotient
```

<a id="sym-922222"></a>

## GetTranslatedWorldPos

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridRendering.usf, строка 125 · function

```
float3 GetTranslatedWorldPos(float3 WorldPos)
```

AST · строки 125–129

```
127 Объявляет — float3 TranslatedWorldPos = DFFastToTranslatedWorld(WorldPos, PrimaryView.PreViewTranslation);
128 Возвращает TranslatedWorldPos
```

<a id="sym-922223"></a>

## EvalMajorant

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridRendering.usf, строка 131 · function

```
FMajorantData EvalMajorant(float3 TranslatedWorldPos)
```

AST · строки 131–148

```
133 Объявляет — FMajorantData MajorantData = CreateMajorantData();
135 Объявляет — float3 TranslatedWorldBoundsMin = GetTranslatedWorldPos(OrthoGridUniformBuffer.TopLevelGridWorldBoundsMin);
136 Объявляет — float3 TranslatedWorldBoundsMax = GetTranslatedWorldPos(OrthoGridUniformBuffer.TopLevelGridWorldBoundsMax);
137 Объявляет — float3 TranslatedWorldBoundsExtent = TranslatedWorldBoundsMax - TranslatedWorldBoundsMin;
138 Объявляет — float3 GridUV = (TranslatedWorldPos - TranslatedWorldBoundsMin) / TranslatedWorldBoundsExtent;
139 Если (all(GridUV >= 0.0) && all(GridUV <= 1.0))
141   Объявляет — float3 TopLevelVoxelPos = GridUV * OrthoGridUniformBuffer.TopLevelGridResolution;
142   Объявляет — uint LinearTopLevelVoxelPos = GetLinearIndex(TopLevelVoxelPos, OrthoGridUniformBuffer.TopLevelGridResolution);
144   Вызывает UpdateMajorantData(MajorantData, GetMajorantData(OrthoGridUniformBuffer.MajorantGridBuffer[LinearTopLevelVoxelPos]))
147 Возвращает MajorantData
```

<a id="sym-922224"></a>

## CalcStepSizeLocal

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridRendering.usf, строка 150 · function

```
float CalcStepSizeLocal(float3 WorldDirection)
```

AST · строки 150–163

```
152 Объявляет — float3 TranslatedWorldBoundsMin = GetTranslatedWorldPos(OrthoGridUniformBuffer.TopLevelGridWorldBoundsMin);
153 Объявляет — float3 TranslatedWorldBoundsMax = GetTranslatedWorldPos(OrthoGridUniformBuffer.TopLevelGridWorldBoundsMax);
154 Объявляет — float3 TranslatedWorldBoundsExtent = TranslatedWorldBoundsMax - TranslatedWorldBoundsMin;
155 Объявляет — float3 BottomLevelVoxelResolution = OrthoGridUniformBuffer.TopLevelGridResolution * 4;
157 Обновляет BottomLevelVoxelResolution операцией *= с 4
159 Объявляет — float3 VoxelSize = TranslatedWorldBoundsExtent / BottomLevelVoxelResolution;
160 Объявляет — float3 VoxelHitT = VoxelSize / abs(WorldDirection);
161 Объявляет — float StepSize = min(VoxelHitT.x, min(VoxelHitT.y, VoxelHitT.z));
162 Возвращает StepSize
```

<a id="sym-922225"></a>

## SampleBasedMarch

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridRendering.usf, строка 165 · function

```
FTrackingResult SampleBasedMarch(float3 WorldRayOrigin,float3 WorldRayDirection,float TMin,float TMax,float WorldStepSize)
```

AST · строки 165–188

```
167 Объявляет — FTrackingResult Result = CreateTrackingResult(TMin);
169 Объявляет — float HitT = TMin;
170 Объявляет — const float Epsilon = 1.0e-4;
171 Цикл с условием — while (HitT < TMax && any(Result.Throughput > Epsilon))
173   Объявляет — float3 WorldPosition = WorldRayOrigin + WorldRayDirection * HitT;
175   Объявляет — int LinearVoxelPos = -1;
176   Объявляет — float3 Extinction = EvalExtinctionOutOfFrustum(WorldPosition, LinearVoxelPos);
177   Если (any(Extinction > 0))
179     Обновляет Result.Radiance операцией += с GetEmission(OrthoGridUniformBuffer.EmissionGridBuffer[LinearVoxelPos]) * Result.Throughput
181   Обновляет Result.Throughput операцией *= с exp(-Extinction * WorldStepSize)
183   Обновляет HitT операцией += с WorldStepSize
185 Записывает в Result.Distance значение HitT
187 Возвращает Result
```

<a id="sym-922226"></a>

## SampleBasedMajorantMarch

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridRendering.usf, строка 190 · function

```
FTrackingResult SampleBasedMajorantMarch(float3 WorldRayOrigin,float3 WorldRayDirection,float TMin,float TMax,float WorldStepSize)
```

AST · строки 190–211

```
192 Объявляет — FTrackingResult Result = (FTrackingResult)0;
193 Записывает в Result.Throughput значение 1.0
195 Объявляет — float HitT = TMin;
196 Объявляет — const float Epsilon = 1.0e-3;
197 Цикл с условием — while (HitT < TMax && any(Result.Throughput > Epsilon))
199   Объявляет — float3 WorldPosition = WorldRayOrigin + WorldRayDirection * HitT;
201   Объявляет — FMajorantData MajorantData = EvalMajorant(WorldPosition);
202   Объявляет — float3 Extinction = MajorantData.Majorant;
203   Обновляет Result.Throughput операцией *= с exp(-Extinction * WorldStepSize)
205   Обновляет HitT операцией += с WorldStepSize
207 Записывает в Result.Distance значение HitT
208 Записывает в Result.Pdf значение Result.Throughput.x
210 Возвращает Result
```

<a id="sym-922227"></a>

## SampleBasedMaxMajorantMarch

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridRendering.usf, строка 213 · function

```
FTrackingResult SampleBasedMaxMajorantMarch(float3 WorldRayOrigin,float3 WorldRayDirection,float TMin,float TMax,float WorldStepSize)
```

AST · строки 213–234

```
215 Объявляет — FTrackingResult Result = (FTrackingResult)0;
216 Записывает в Result.Throughput значение 1.0
218 Объявляет — float HitT = TMin;
219 Объявляет — const float Epsilon = 1.0e-3;
220 Цикл с условием — while (HitT < TMax && any(Result.Throughput > Epsilon))
222   Объявляет — float3 WorldPosition = WorldRayOrigin + WorldRayDirection * HitT;
224   Объявляет — FMajorantData MajorantData = GetMajorantData(OrthoGridUniformBuffer.MajorantGridBuffer[0]);
225   Объявляет — float3 Extinction = MajorantData.Majorant;
226   Обновляет Result.Throughput операцией *= с exp(-Extinction * WorldStepSize)
228   Обновляет HitT операцией += с WorldStepSize
230 Записывает в Result.Distance значение HitT
231 Записывает в Result.Pdf значение Result.Throughput.x
233 Возвращает Result
```

<a id="sym-922228"></a>

## MaxComponent

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridRendering.usf, строка 236 · function

```
float MaxComponent(float3 Value)
```

AST · строки 236–239

```
238 Возвращает max(Value.x, max(Value.y, Value.z))
```

<a id="sym-922229"></a>

## DeltaTracking

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridRendering.usf, строка 241 · function

```
FTrackingResult DeltaTracking(float3 WorldRayOrigin,float3 WorldRayDirection,float TMin,float TMax,float SigmaBar,inout FRandomSequence RandSequence)
```

AST · строки 241–275

```
243 Объявляет — FTrackingResult Result = CreateTrackingResult(TMin);
245 Объявляет — float HitT = 0;
246 Цикл с условием — while (Result.Distance < TMax)
249   Объявляет — float RandValue = RandSequence.Get1D();
250   Записывает в HitT значение -log(1 - RandValue) / SigmaBar
251   Обновляет Result.Distance операцией += с HitT
254   Если (Result.Distance < TMax)
256     Объявляет — float3 WorldPosition = WorldRayOrigin + WorldRayDirection * Result.Distance;
257     Объявляет — int LinearVoxelPos = -1;
258     Объявляет — float3 Extinction = EvalExtinctionOutOfFrustum(WorldPosition, LinearVoxelPos);
259     Объявляет — float SigmaT = Luminance(Extinction);
262     Объявляет — float AcceptanceProbability = min(SigmaT / SigmaBar, 1);
263     Если (RandSequence.Get1D() < AcceptanceProbability)
265       Записывает в Result.Throughput значение 0
266       Записывает в Result.Radiance значение GetEmission(OrthoGridUniformBuffer.EmissionGridBuffer[LinearVoxelPos]) / Luminance(SigmaT)
267       Выходит из ближайшего цикла или switch — break;
271 Записывает в Result.Distance значение min(Result.Distance, TMax)
272 Записывает в Result.Pdf значение SigmaBar * exp(-SigmaBar * (Result.Distance - TMin))
274 Возвращает Result
```

<a id="sym-922230"></a>

## SpectralWeightedDeltaTracking

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridRendering.usf, строка 277 · function

```
FTrackingResult SpectralWeightedDeltaTracking(float3 WorldRayOrigin,float3 WorldRayDirection,float TMin,float TMax,float SigmaBar,int CollisionMode,inout FRandomSequence RandSequence)
```

AST · строки 277–364

```
279 Объявляет — FTrackingResult Result = CreateTrackingResult(TMin);
281 Объявляет — float HitT = 0;
282 Объявляет — const float Epsilon = 1.0e-4;
283 Цикл с условием — while (Result.Distance < TMax && all(Result.Throughput > Epsilon))
286   Объявляет — float RandValue = RandSequence.Get1D();
287   Записывает в HitT значение -log(1 - RandValue) / SigmaBar
288   Обновляет Result.Distance операцией += с HitT
290   Если (Result.Distance < TMax)
292     Объявляет — float3 WorldPosition = WorldRayOrigin + WorldRayDirection * Result.Distance;
293     Объявляет — int LinearVoxelPos = -1;
294     Объявляет — float3 Extinction = EvalExtinctionOutOfFrustum(WorldPosition, LinearVoxelPos);
297     Объявляет — float3 Albedo = GetAlbedo(OrthoGridUniformBuffer.ScatteringGridBuffer[LinearVoxelPos]) / Extinction;
298     Объявляет — float3 SpectralAbsorptionCollisionWeight = Extinction * (1 - Albedo) / SigmaBar;
299     Объявляет — float3 SpectralScatteringCollisionWeight = Extinction * Albedo / SigmaBar;
300     Объявляет — float3 SpectralNullCollisionWeight = 1.0 - Extinction / SigmaBar;
303     Объявляет — float AbsorptionProbability = 0;
304     Объявляет — float ScatteringProbability = 0;
305     Объявляет — float NullCollisionProbability = 0;
306     Если (CollisionMode == COLLISION_MODE_MAX_COMPONENT)
308       Записывает в AbsorptionProbability значение MaxComponent(SpectralAbsorptionCollisionWeight)
309       Записывает в ScatteringProbability значение MaxComponent(SpectralScatteringCollisionWeight)
310       Записывает в NullCollisionProbability значение MaxComponent(SpectralNullCollisionWeight)
312     Иначе
312       Если (CollisionMode == COLLISION_MODE_AVG_COMPONENT)
314         Записывает в AbsorptionProbability значение dot(SpectralAbsorptionCollisionWeight, Result.Throughput)
315         Записывает в ScatteringProbability значение dot(SpectralScatteringCollisionWeight, Result.Throughput)
316         Записывает в NullCollisionProbability значение dot(SpectralNullCollisionWeight, Result.Throughput)
318       Иначе
318         Если (CollisionMode == COLLISION_MODE_RATIO_TRACKING)
320           Записывает в AbsorptionProbability значение 0
321           Записывает в ScatteringProbability значение 0
322           Записывает в NullCollisionProbability значение 1
326     Объявляет — float3 CollisionCdf = float3(AbsorptionProbability, AbsorptionProbability + ScatteringProbability, AbsorptionProbability + ScatteringProbability + NullCollisionProbability );
330     Объявляет — float CollisionSample = RandSequence.Get1D() * CollisionCdf.z;
333     Обновляет AbsorptionProbability операцией *= с rcp(CollisionCdf.z)
334     Обновляет ScatteringProbability операцией *= с rcp(CollisionCdf.z)
335     Обновляет NullCollisionProbability операцией *= с rcp(CollisionCdf.z)
338     Если (CollisionSample < CollisionCdf.x)
340       Обновляет Result.Throughput операцией *= с SpectralAbsorptionCollisionWeight / AbsorptionProbability
341       Записывает в Result.Radiance значение GetEmission(OrthoGridUniformBuffer.EmissionGridBuffer[LinearVoxelPos]) * Result.Throughput
342       Записывает в Result.Throughput значение 0
343       Выходит из ближайшего цикла или switch — break;
346     Иначе
346       Если (CollisionSample < CollisionCdf.y)
349         Обновляет Result.Throughput операцией *= с SpectralScatteringCollisionWeight / ScatteringProbability
350         Записывает в Result.bIsScattering значение true
351         Выходит из ближайшего цикла или switch — break;
354       Иначе
356         Обновляет Result.Throughput операцией *= с SpectralNullCollisionWeight / NullCollisionProbability
360 Записывает в Result.Distance значение min(Result.Distance, TMax)
361 Записывает в Result.Pdf значение SigmaBar * exp(-SigmaBar * (Result.Distance - TMin))
363 Возвращает Result
```

<a id="sym-922231"></a>

## RatioTracking

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridRendering.usf, строка 366 · function

```
FTrackingResult RatioTracking(float3 WorldRayOrigin,float3 WorldRayDirection,float TMin,float TMax,float SigmaBar,inout FRandomSequence RandSequence)
```

AST · строки 366–399

```
368 Объявляет — FTrackingResult Result = CreateTrackingResult(TMin);
370 Объявляет — const float Epsilon = 1.0e-5;
371 Объявляет — float HitT = 0;
372 Цикл с условием — while (Result.Distance < TMax && all(Result.Throughput > Epsilon))
375   Объявляет — float RandValue = RandSequence.Get1D();
376   Записывает в HitT значение -log(1 - RandValue) / SigmaBar
377   Обновляет Result.Distance операцией += с HitT
380   Если (Result.Distance < TMax)
382     Объявляет — float3 WorldPosition = WorldRayOrigin + WorldRayDirection * Result.Distance;
383     Объявляет — int LinearVoxelPos = -1;
384     Объявляет — float3 Extinction = EvalExtinctionOutOfFrustum(WorldPosition, LinearVoxelPos);
385     Объявляет — float SigmaT = Luminance(Extinction);
387     Объявляет — float AcceptanceProbability = min(SigmaT / SigmaBar, 1);
388     Если (RandSequence.Get1D() < AcceptanceProbability)
392     Обновляет Result.Throughput операцией *= с (1 - AcceptanceProbability)
395 Записывает в Result.Distance значение min(Result.Distance, TMax)
396 Записывает в Result.Pdf значение SigmaBar * exp(-SigmaBar * (Result.Distance - TMin))
398 Возвращает Result
```

<a id="sym-922232"></a>

## SpectralRatioTracking

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridRendering.usf, строка 401 · function

```
FTrackingResult SpectralRatioTracking(float3 WorldRayOrigin,float3 WorldRayDirection,float TMin,float TMax,float SigmaBar,inout FRandomSequence RandSequence)
```

AST · строки 401–443

```
403 Объявляет — FTrackingResult Result = CreateTrackingResult(TMin);
405 Объявляет — const float Epsilon = 1.0e-5;
406 Объявляет — float HitT = 0;
407 Цикл с условием — while (Result.Distance < TMax && all(Result.Throughput > Epsilon))
410   Объявляет — float RandValue = RandSequence.Get1D();
411   Записывает в HitT значение -log(1 - RandValue) / SigmaBar
412   Обновляет Result.Distance операцией += с HitT
415   Если (Result.Distance < TMax)
417     Объявляет — float3 WorldPosition = WorldRayOrigin + WorldRayDirection * Result.Distance;
418     Объявляет — int LinearVoxelPos = -1;
419     Объявляет — float3 Extinction = EvalExtinctionOutOfFrustum(WorldPosition, LinearVoxelPos);
422     Объявляет — float3 SpectralCdf = float3(Extinction.x, Extinction.x + Extinction.y, Extinction.x + Extinction.y + Extinction.z);
423     Объявляет — float RandSpectra = RandSequence.Get1D() * SpectralCdf.z;
424     Объявляет — float SigmaT = (RandSpectra < SpectralCdf.x) ? Extinction.x : ((RandSpectra < SpectralCdf.y) ? Extinction.y : Extinction.z);
426     Если (SigmaT > 0)
428       Объявляет — float3 SpectralWeight = Extinction / SigmaT;
429       Объявляет — float AcceptanceProbability = min(SigmaT / SigmaBar, 1);
430       Объявляет — float3 SpectralAcceptanceProbability = min(SpectralWeight * SigmaT / SigmaBar, 1);
431       Если (RandSequence.Get1D() < AcceptanceProbability)
435       Обновляет Result.Throughput операцией *= с (1 - SpectralAcceptanceProbability)
439 Записывает в Result.Distance значение min(Result.Distance, TMax)
440 Записывает в Result.Pdf значение SigmaBar * exp(-SigmaBar * (Result.Distance - TMin))
442 Возвращает Result
```

<a id="sym-922233"></a>

## DDABasedMajorantMarch

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridRendering.usf, строка 445 · function

```
FTrackingResult DDABasedMajorantMarch(float3 WorldRayOrigin,float3 Direction,float TMin,float TMax,int DistanceSamplingMethod,int CollisionSamplingMethod,inout FRandomSequence RandSequence)
```

AST · строки 445–558

```
447 Объявляет — FTrackingResult TrackingResult = CreateTrackingResult(TMin);
449 Объявляет — float3 WorldRayBegin = WorldRayOrigin + Direction * TMin;
450 Объявляет — float3 WorldRayEnd = WorldRayOrigin + Direction * TMax;
451 Объявляет — float WorldRayTMax = length(WorldRayEnd - WorldRayBegin);
454 Объявляет — float3 WorldBoundsMin = OrthoGridUniformBuffer.TopLevelGridWorldBoundsMin;
455 Объявляет — float3 WorldBoundsMax = OrthoGridUniformBuffer.TopLevelGridWorldBoundsMax;
456 Объявляет — float3 TopLevelGridWorldBoundsExtent = WorldBoundsMax - WorldBoundsMin;
457 Объявляет — float3 VoxelRayBegin = (WorldRayBegin - WorldBoundsMin) / TopLevelGridWorldBoundsExtent * OrthoGridUniformBuffer.TopLevelGridResolution;
458 Объявляет — float3 VoxelRayEnd = (WorldRayEnd - WorldBoundsMin) / TopLevelGridWorldBoundsExtent * OrthoGridUniformBuffer.TopLevelGridResolution;
459 Объявляет — float3 VoxelRayDirection = VoxelRayEnd - VoxelRayBegin;
460 Объявляет — float VoxelRayTMin = 0.0;
461 Объявляет — float VoxelRayTMax = length(VoxelRayDirection);
462 Обновляет VoxelRayDirection операцией /= с VoxelRayTMax
464 Объявляет — float VoxelToWorldScale = WorldRayTMax / VoxelRayTMax;
467 Объявляет — float3 VoxelRayDirectionInv = 1.0 / VoxelRayDirection;
469 Объявляет — float VoxelRayMarchT = VoxelRayTMin;
470 Объявляет — float3 VoxelRayMarchPos = VoxelRayBegin;
472 Объявляет — float3 VoxelBoundsPos;
473 Записывает в VoxelBoundsPos.x значение sign(VoxelRayDirection.x) > 0 ? floor(VoxelRayMarchPos.x) + 1 : ceil(VoxelRayMarchPos.x) - 1
474 Записывает в VoxelBoundsPos.y значение sign(VoxelRayDirection.y) > 0 ? floor(VoxelRayMarchPos.y) + 1 : ceil(VoxelRayMarchPos.y) - 1
475 Записывает в VoxelBoundsPos.z значение sign(VoxelRayDirection.z) > 0 ? floor(VoxelRayMarchPos.z) + 1 : ceil(VoxelRayMarchPos.z) - 1
477 Объявляет — float3 VoxelBoundsHitT = (VoxelBoundsPos - VoxelRayMarchPos) * VoxelRayDirectionInv;
480 Объявляет — float Epsilon = 1.0e-4;
481 Если (VoxelBoundsHitT.x <= Epsilon)
481   Обновляет VoxelBoundsHitT.x операцией += с abs(VoxelRayDirectionInv.x)
482 Если (VoxelBoundsHitT.y <= Epsilon)
482   Обновляет VoxelBoundsHitT.y операцией += с abs(VoxelRayDirectionInv.y)
483 Если (VoxelBoundsHitT.z <= Epsilon)
483   Обновляет VoxelBoundsHitT.z операцией += с abs(VoxelRayDirectionInv.z)
485 Цикл с условием — while ((VoxelRayMarchT < VoxelRayTMax) && any(TrackingResult.Throughput > Epsilon) && !TrackingResult.bIsScattering)
487   Объявляет — float VoxelRayMarchDeltaT = 0.0;
488   Если (VoxelBoundsHitT.x < VoxelBoundsHitT.y)
490     Если (VoxelBoundsHitT.x < VoxelBoundsHitT.z)
492       Записывает в VoxelRayMarchDeltaT значение VoxelBoundsHitT.x - VoxelRayMarchT
493       Обновляет VoxelBoundsHitT.x операцией += с abs(VoxelRayDirectionInv.x)
495     Иначе
497       Записывает в VoxelRayMarchDeltaT значение VoxelBoundsHitT.z - VoxelRayMarchT
498       Обновляет VoxelBoundsHitT.z операцией += с abs(VoxelRayDirectionInv.z)
501   Иначе
503     Если (VoxelBoundsHitT.y < VoxelBoundsHitT.z)
505       Записывает в VoxelRayMarchDeltaT значение VoxelBoundsHitT.y - VoxelRayMarchT
506       Обновляет VoxelBoundsHitT.y операцией += с abs(VoxelRayDirectionInv.y)
508     Иначе
510       Записывает в VoxelRayMarchDeltaT значение VoxelBoundsHitT.z - VoxelRayMarchT
511       Обновляет VoxelBoundsHitT.z операцией += с abs(VoxelRayDirectionInv.z)
516   Если (VoxelRayMarchT + VoxelRayMarchDeltaT > VoxelRayTMax)
518     Записывает в VoxelRayMarchDeltaT значение VoxelRayTMax - VoxelRayMarchT
522   Объявляет — float3 VoxelEndPos = VoxelRayMarchPos + VoxelRayDirection * VoxelRayMarchDeltaT;
523   Объявляет — float3 VoxelSamplePos = (VoxelRayMarchPos + VoxelEndPos) * 0.5;
524   Объявляет — uint VoxelSampleLinearPos = GetLinearIndex(VoxelSamplePos, OrthoGridUniformBuffer.TopLevelGridResolution);
525   Объявляет — FMajorantData MajorantData = GetMajorantData(OrthoGridUniformBuffer.MajorantGridBuffer[VoxelSampleLinearPos]);
527   Объявляет — float3 TranslatedWorldPos = WorldRayBegin + Direction * VoxelRayMarchT * VoxelToWorldScale;
528   Если (DistanceSamplingMethod == DEBUG_MODE_SAMPLE_BASED_MARCHING)
530     Объявляет — float StepSize = CalcStepSizeLocal(Direction);
531     Объявляет — FTrackingResult Sample = SampleBasedMarch(TranslatedWorldPos, Direction, 0.0, VoxelRayMarchDeltaT * VoxelToWorldScale, StepSize);
532     Записывает в TrackingResult значение ConcatenateTrackingResult(TrackingResult, Sample)
534   Иначе
534     Если (DistanceSamplingMethod == DEBUG_MODE_TRACKING_BASED_SPECTRAL_RATIO_TRACKING)
536       Объявляет — FTrackingResult Sample = SpectralRatioTracking(TranslatedWorldPos, Direction, 0.0, VoxelRayMarchDeltaT * VoxelToWorldScale, MajorantData.Majorant, RandSequence);
537       Записывает в TrackingResult значение ConcatenateTrackingResult(TrackingResult, Sample)
539     Иначе
539       Если (DistanceSamplingMethod == DEBUG_MODE_TRACKING_BASED_DELTA_TRACKING)
542         Объявляет — FTrackingResult Sample = DeltaTracking(TranslatedWorldPos, Direction, 0.0, VoxelRayMarchDeltaT * VoxelToWorldScale, MajorantData.Majorant, RandSequence);
543         Записывает в TrackingResult значение ConcatenateTrackingResult(TrackingResult, Sample)
545       Иначе
547         Объявляет — FTrackingResult Sample = CreateTrackingResult(0);
548         Обновляет Sample.Distance операцией += с VoxelRayMarchDeltaT * VoxelToWorldScale
549         Обновляет Sample.Throughput операцией *= с exp(-MajorantData.Majorant * Sample.Distance)
550         Записывает в TrackingResult значение ConcatenateTrackingResult(TrackingResult, Sample)
553   Обновляет VoxelRayMarchT операцией += с VoxelRayMarchDeltaT
554   Записывает в VoxelRayMarchPos значение VoxelEndPos
557 Возвращает TrackingResult
```

<a id="sym-922234"></a>

## EvalExtinctionOutOfFrustum

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridRenderingUtils.ush, строка 6 · function

```
float3 EvalExtinctionOutOfFrustum(float3 WorldPos,inout int LinearBottomLevelVoxelPos)
```

AST · строки 6–65

```
8 Объявляет — float3 Extinction = 0;
10 Объявляет — float3 WorldBoundsMin = OrthoGridUniformBuffer.TopLevelGridWorldBoundsMin;
11 Объявляет — float3 WorldBoundsMax = OrthoGridUniformBuffer.TopLevelGridWorldBoundsMax;
12 Объявляет — float3 WorldBoundsExtent = WorldBoundsMax - WorldBoundsMin;
13 Объявляет — float3 GridUV = (WorldPos - WorldBoundsMin) / WorldBoundsExtent;
14 Если (all(GridUV >= 0.0) && all(GridUV <= 1.0))
16   Объявляет — float3 TopLevelVoxelPos = GridUV * OrthoGridUniformBuffer.TopLevelGridResolution;
17   Объявляет — uint LinearTopLevelVoxelPos = GetLinearIndex(TopLevelVoxelPos, OrthoGridUniformBuffer.TopLevelGridResolution);
19   Если (OrthoGridUniformBuffer.bEnableIndirectionGrid)
21     Объявляет — FTopLevelGridData TopLevelGridData = OrthoGridUniformBuffer.TopLevelGridBuffer[LinearTopLevelVoxelPos];
22     Если (IsBottomLevelAllocated(TopLevelGridData))
24       Объявляет — uint IndirectionGridIndex = GetBottomLevelIndex(TopLevelGridData);
25       Объявляет — uint3 IndirectionGridVoxelResolution = GetBottomLevelVoxelResolution(TopLevelGridData);
28       Объявляет — float3 IndirectionGridVoxelPos = frac(TopLevelVoxelPos) * IndirectionGridVoxelResolution;
29       Объявляет — int3 IndirectionGridVoxelPosAsInt = clamp(IndirectionGridVoxelPos, 0, IndirectionGridVoxelResolution - 1);
30       Объявляет — FTopLevelGridData IndirectionData = OrthoGridUniformBuffer.IndirectionGridBuffer[IndirectionGridIndex + MortonEncode3(IndirectionGridVoxelPosAsInt)];
31       Если (IsBottomLevelAllocated(IndirectionData))
33         Объявляет — uint BottomLevelIndex = GetBottomLevelIndex(IndirectionData);
34         Объявляет — uint3 BottomLevelVoxelResolution = GetBottomLevelVoxelResolution(IndirectionData);
37         Объявляет — float3 BottomLevelVoxelPos = frac(IndirectionGridVoxelPos) * BottomLevelVoxelResolution;
38         Объявляет — int3 BottomLevelVoxelPosAsInt = clamp(BottomLevelVoxelPos, 0, BottomLevelVoxelResolution - 1);
39         Записывает в LinearBottomLevelVoxelPos значение BottomLevelIndex + MortonEncode3(BottomLevelVoxelPosAsInt)
40         Записывает в Extinction значение GetExtinction(OrthoGridUniformBuffer.ExtinctionGridBuffer[LinearBottomLevelVoxelPos])
45   Иначе
47     Объявляет — FTopLevelGridData TopLevelData = OrthoGridUniformBuffer.TopLevelGridBuffer[LinearTopLevelVoxelPos];
48     Если (IsBottomLevelAllocated(TopLevelData))
50       Объявляет — uint BottomLevelIndex = GetBottomLevelIndex(OrthoGridUniformBuffer.TopLevelGridBuffer[LinearTopLevelVoxelPos]);
51       Объявляет — uint3 BottomLevelVoxelResolution = GetBottomLevelVoxelResolution(OrthoGridUniformBuffer.TopLevelGridBuffer[LinearTopLevelVoxelPos]);
54       Объявляет — float3 BottomLevelVoxelPos = frac(TopLevelVoxelPos) * BottomLevelVoxelResolution;
55       Объявляет — int3 BottomLevelVoxelPosAsInt = clamp(BottomLevelVoxelPos, 0, BottomLevelVoxelResolution - 1);
56       Записывает в LinearBottomLevelVoxelPos значение BottomLevelIndex + MortonEncode3(BottomLevelVoxelPosAsInt)
58       Записывает в Extinction значение GetExtinction(OrthoGridUniformBuffer.ExtinctionGridBuffer[LinearBottomLevelVoxelPos])
64 Возвращает Extinction
```

<a id="sym-922235"></a>

## EvalExtinctionInFrustum

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridRenderingUtils.ush, строка 67 · function

```
float3 EvalExtinctionInFrustum(float3 WorldPos,inout bool bInFrustum)
```

AST · строки 67–97

```
69 Объявляет — float3 Extinction = 0;
72 Объявляет — float3 ViewPos = mul(float4(WorldPos, 1), FrustumGridUniformBuffer.WorldToView).xyz;
74 Объявляет — int3 VoxelDimensions = FrustumGridUniformBuffer.VoxelDimensions;
75 Объявляет — float NearPlaneDepth = FrustumGridUniformBuffer.NearPlaneDepth;
76 Объявляет — float FarPlaneDepth = FrustumGridUniformBuffer.FarPlaneDepth;
77 Объявляет — float TanHalfFOV = FrustumGridUniformBuffer.TanHalfFOV;
78 Объявляет — float3 VoxelPos = ViewToVoxel(ViewPos, VoxelDimensions, NearPlaneDepth, FarPlaneDepth, TanHalfFOV);
80 Записывает в bInFrustum значение all(VoxelPos > 0) && all(VoxelPos < FrustumGridUniformBuffer.TopLevelFroxelGridResolution)
81 Если (bInFrustum)
83   Объявляет — uint LinearTopLevelVoxelPos = GetLinearIndex(VoxelPos, FrustumGridUniformBuffer.TopLevelFroxelGridResolution);
84   Объявляет — FTopLevelGridData TopLevelGridData = FrustumGridUniformBuffer.TopLevelFroxelGridBuffer[LinearTopLevelVoxelPos];
85   Если (IsBottomLevelAllocated(TopLevelGridData))
87     Объявляет — uint BottomLevelIndex = GetBottomLevelIndex(TopLevelGridData);
88     Объявляет — uint3 BottomLevelVoxelResolution = GetBottomLevelVoxelResolution(TopLevelGridData);
90     Объявляет — float3 BottomLevelVoxelPos = frac(VoxelPos) * BottomLevelVoxelResolution;
91     Объявляет — uint LinearBottomLevelVoxelPos = BottomLevelIndex + MortonEncode3(uint3(BottomLevelVoxelPos));
92     Записывает в Extinction значение GetExtinction(FrustumGridUniformBuffer.ExtinctionFroxelGridBuffer[LinearBottomLevelVoxelPos])
96 Возвращает Extinction
```

<a id="sym-922236"></a>

## EvalExtinction

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridRenderingUtils.ush, строка 99 · function

```
float3 EvalExtinction(float3 WorldPos)
```

AST · строки 99–109

```
101 Объявляет — bool bInFrustum = false;
102 Объявляет — float3 Extinction = EvalExtinctionInFrustum(WorldPos, bInFrustum);
103 Если (!bInFrustum)
105   Объявляет — int LinearVoxelPos;
106   Записывает в Extinction значение EvalExtinctionOutOfFrustum(WorldPos, LinearVoxelPos)
108 Возвращает Extinction
```

<a id="sym-922237"></a>

## EvalAlbedoOutOfFrustum

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridRenderingUtils.ush, строка 111 · function

```
float3 EvalAlbedoOutOfFrustum(float3 WorldPos,inout int LinearBottomLevelVoxelPos)
```

AST · строки 111–170

```
113 Объявляет — float3 Albedo = 0;
115 Объявляет — float3 WorldBoundsMin = OrthoGridUniformBuffer.TopLevelGridWorldBoundsMin;
116 Объявляет — float3 WorldBoundsMax = OrthoGridUniformBuffer.TopLevelGridWorldBoundsMax;
117 Объявляет — float3 WorldBoundsExtent = WorldBoundsMax - WorldBoundsMin;
118 Объявляет — float3 GridUV = (WorldPos - WorldBoundsMin) / WorldBoundsExtent;
119 Если (all(GridUV >= 0.0) && all(GridUV <= 1.0))
121   Объявляет — float3 TopLevelVoxelPos = GridUV * OrthoGridUniformBuffer.TopLevelGridResolution;
122   Объявляет — uint LinearTopLevelVoxelPos = GetLinearIndex(TopLevelVoxelPos, OrthoGridUniformBuffer.TopLevelGridResolution);
124   Если (OrthoGridUniformBuffer.bEnableIndirectionGrid)
126     Объявляет — FTopLevelGridData TopLevelGridData = OrthoGridUniformBuffer.TopLevelGridBuffer[LinearTopLevelVoxelPos];
127     Если (IsBottomLevelAllocated(TopLevelGridData))
129       Объявляет — uint IndirectionGridIndex = GetBottomLevelIndex(TopLevelGridData);
130       Объявляет — uint3 IndirectionGridVoxelResolution = GetBottomLevelVoxelResolution(TopLevelGridData);
133       Объявляет — float3 IndirectionGridVoxelPos = frac(TopLevelVoxelPos) * IndirectionGridVoxelResolution;
134       Объявляет — int3 IndirectionGridVoxelPosAsInt = clamp(IndirectionGridVoxelPos, 0, IndirectionGridVoxelResolution - 1);
135       Объявляет — FTopLevelGridData IndirectionData = OrthoGridUniformBuffer.IndirectionGridBuffer[IndirectionGridIndex + MortonEncode3(IndirectionGridVoxelPosAsInt)];
136       Если (IsBottomLevelAllocated(IndirectionData))
138         Объявляет — uint BottomLevelIndex = GetBottomLevelIndex(IndirectionData);
139         Объявляет — uint3 BottomLevelVoxelResolution = GetBottomLevelVoxelResolution(IndirectionData);
142         Объявляет — float3 BottomLevelVoxelPos = frac(IndirectionGridVoxelPos) * BottomLevelVoxelResolution;
143         Объявляет — int3 BottomLevelVoxelPosAsInt = clamp(BottomLevelVoxelPos, 0, BottomLevelVoxelResolution - 1);
144         Записывает в LinearBottomLevelVoxelPos значение BottomLevelIndex + MortonEncode3(BottomLevelVoxelPosAsInt)
145         Записывает в Albedo значение GetAlbedo(OrthoGridUniformBuffer.ScatteringGridBuffer[LinearBottomLevelVoxelPos])
150   Иначе
152     Объявляет — FTopLevelGridData TopLevelData = OrthoGridUniformBuffer.TopLevelGridBuffer[LinearTopLevelVoxelPos];
153     Если (IsBottomLevelAllocated(TopLevelData))
155       Объявляет — uint BottomLevelIndex = GetBottomLevelIndex(OrthoGridUniformBuffer.TopLevelGridBuffer[LinearTopLevelVoxelPos]);
156       Объявляет — uint3 BottomLevelVoxelResolution = GetBottomLevelVoxelResolution(OrthoGridUniformBuffer.TopLevelGridBuffer[LinearTopLevelVoxelPos]);
159       Объявляет — float3 BottomLevelVoxelPos = frac(TopLevelVoxelPos) * BottomLevelVoxelResolution;
160       Объявляет — int3 BottomLevelVoxelPosAsInt = clamp(BottomLevelVoxelPos, 0, BottomLevelVoxelResolution - 1);
161       Записывает в LinearBottomLevelVoxelPos значение BottomLevelIndex + MortonEncode3(BottomLevelVoxelPosAsInt)
163       Записывает в Albedo значение GetAlbedo(OrthoGridUniformBuffer.ScatteringGridBuffer[LinearBottomLevelVoxelPos])
169 Возвращает Albedo
```

<a id="sym-922238"></a>

## EvalAlbedoInFrustum

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridRenderingUtils.ush, строка 172 · function

```
float3 EvalAlbedoInFrustum(float3 WorldPos,inout bool bInFrustum)
```

AST · строки 172–202

```
174 Объявляет — float3 Albedo = 0;
177 Объявляет — float3 ViewPos = mul(float4(WorldPos, 1), FrustumGridUniformBuffer.WorldToView).xyz;
179 Объявляет — int3 VoxelDimensions = FrustumGridUniformBuffer.VoxelDimensions;
180 Объявляет — float NearPlaneDepth = FrustumGridUniformBuffer.NearPlaneDepth;
181 Объявляет — float FarPlaneDepth = FrustumGridUniformBuffer.FarPlaneDepth;
182 Объявляет — float TanHalfFOV = FrustumGridUniformBuffer.TanHalfFOV;
183 Объявляет — float3 VoxelPos = ViewToVoxel(ViewPos, VoxelDimensions, NearPlaneDepth, FarPlaneDepth, TanHalfFOV);
185 Записывает в bInFrustum значение all(VoxelPos > 0) && all(VoxelPos < FrustumGridUniformBuffer.TopLevelFroxelGridResolution)
186 Если (bInFrustum)
188   Объявляет — uint LinearTopLevelVoxelPos = GetLinearIndex(VoxelPos, FrustumGridUniformBuffer.TopLevelFroxelGridResolution);
189   Объявляет — FTopLevelGridData TopLevelGridData = FrustumGridUniformBuffer.TopLevelFroxelGridBuffer[LinearTopLevelVoxelPos];
190   Если (IsBottomLevelAllocated(TopLevelGridData))
192     Объявляет — uint BottomLevelIndex = GetBottomLevelIndex(TopLevelGridData);
193     Объявляет — uint3 BottomLevelVoxelResolution = GetBottomLevelVoxelResolution(TopLevelGridData);
195     Объявляет — float3 BottomLevelVoxelPos = frac(VoxelPos) * BottomLevelVoxelResolution;
196     Объявляет — uint LinearBottomLevelVoxelPos = BottomLevelIndex + MortonEncode3(uint3(BottomLevelVoxelPos));
197     Записывает в Albedo значение GetAlbedo(FrustumGridUniformBuffer.ScatteringFroxelGridBuffer[LinearBottomLevelVoxelPos])
201 Возвращает Albedo
```

<a id="sym-922239"></a>

## EvalAlbedo

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridRenderingUtils.ush, строка 204 · function

```
float3 EvalAlbedo(float3 WorldPos)
```

AST · строки 204–214

```
206 Объявляет — bool bInFrustum = false;
207 Объявляет — float3 Albedo = EvalAlbedoInFrustum(WorldPos, bInFrustum);
208 Если (!bInFrustum)
210   Объявляет — int LinearVoxelPos;
211   Записывает в Albedo значение EvalAlbedoOutOfFrustum(WorldPos, LinearVoxelPos)
213 Возвращает Albedo
```

<a id="sym-922240"></a>

## EvalEmissionOutOfFrustum

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridRenderingUtils.ush, строка 216 · function

```
float3 EvalEmissionOutOfFrustum(float3 WorldPos,inout int LinearBottomLevelVoxelPos)
```

AST · строки 216–273

```
218 Объявляет — float3 Emission = 0;
220 Объявляет — float3 WorldBoundsMin = OrthoGridUniformBuffer.TopLevelGridWorldBoundsMin;
221 Объявляет — float3 WorldBoundsMax = OrthoGridUniformBuffer.TopLevelGridWorldBoundsMax;
222 Объявляет — float3 WorldBoundsExtent = WorldBoundsMax - WorldBoundsMin;
223 Объявляет — float3 GridUV = (WorldPos - WorldBoundsMin) / WorldBoundsExtent;
224 Если (all(GridUV >= 0.0) && all(GridUV <= 1.0))
226   Объявляет — float3 TopLevelVoxelPos = GridUV * OrthoGridUniformBuffer.TopLevelGridResolution;
227   Объявляет — uint LinearTopLevelVoxelPos = GetLinearIndex(TopLevelVoxelPos, OrthoGridUniformBuffer.TopLevelGridResolution);
229   Если (OrthoGridUniformBuffer.bEnableIndirectionGrid)
231     Объявляет — FTopLevelGridData TopLevelGridData = OrthoGridUniformBuffer.TopLevelGridBuffer[LinearTopLevelVoxelPos];
232     Если (IsBottomLevelAllocated(TopLevelGridData))
234       Объявляет — uint IndirectionGridIndex = GetBottomLevelIndex(TopLevelGridData);
235       Объявляет — uint3 IndirectionGridVoxelResolution = GetBottomLevelVoxelResolution(TopLevelGridData);
238       Объявляет — float3 IndirectionGridVoxelPos = frac(TopLevelVoxelPos) * IndirectionGridVoxelResolution;
239       Объявляет — int3 IndirectionGridVoxelPosAsInt = clamp(IndirectionGridVoxelPos, 0, IndirectionGridVoxelResolution - 1);
240       Объявляет — FTopLevelGridData IndirectionData = OrthoGridUniformBuffer.IndirectionGridBuffer[IndirectionGridIndex + MortonEncode3(IndirectionGridVoxelPosAsInt)];
241       Если (IsBottomLevelAllocated(IndirectionData))
243         Объявляет — uint BottomLevelIndex = GetBottomLevelIndex(IndirectionData);
244         Объявляет — uint3 BottomLevelVoxelResolution = GetBottomLevelVoxelResolution(IndirectionData);
247         Объявляет — float3 BottomLevelVoxelPos = frac(IndirectionGridVoxelPos) * BottomLevelVoxelResolution;
248         Объявляет — int3 BottomLevelVoxelPosAsInt = clamp(BottomLevelVoxelPos, 0, BottomLevelVoxelResolution - 1);
249         Записывает в LinearBottomLevelVoxelPos значение BottomLevelIndex + MortonEncode3(BottomLevelVoxelPosAsInt)
250         Записывает в Emission значение GetEmission(OrthoGridUniformBuffer.EmissionGridBuffer[LinearBottomLevelVoxelPos])
254   Иначе
256     Объявляет — FTopLevelGridData TopLevelData = OrthoGridUniformBuffer.TopLevelGridBuffer[LinearTopLevelVoxelPos];
257     Если (IsBottomLevelAllocated(TopLevelData))
259       Объявляет — uint BottomLevelIndex = GetBottomLevelIndex(OrthoGridUniformBuffer.TopLevelGridBuffer[LinearTopLevelVoxelPos]);
260       Объявляет — uint3 BottomLevelVoxelResolution = GetBottomLevelVoxelResolution(OrthoGridUniformBuffer.TopLevelGridBuffer[LinearTopLevelVoxelPos]);
263       Объявляет — float3 BottomLevelVoxelPos = frac(TopLevelVoxelPos) * BottomLevelVoxelResolution;
264       Объявляет — int3 BottomLevelVoxelPosAsInt = clamp(BottomLevelVoxelPos, 0, BottomLevelVoxelResolution - 1);
265       Записывает в LinearBottomLevelVoxelPos значение BottomLevelIndex + MortonEncode3(BottomLevelVoxelPosAsInt)
267       Записывает в Emission значение GetEmission(OrthoGridUniformBuffer.EmissionGridBuffer[LinearBottomLevelVoxelPos])
272 Возвращает Emission
```

<a id="sym-922241"></a>

## EvalEmissionInFrustum

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridRenderingUtils.ush, строка 275 · function

```
float3 EvalEmissionInFrustum(float3 WorldPos,inout bool bInFrustum)
```

AST · строки 275–305

```
277 Объявляет — float3 Emission = 0;
280 Объявляет — float3 ViewPos = mul(float4(WorldPos, 1), FrustumGridUniformBuffer.WorldToView).xyz;
282 Объявляет — int3 VoxelDimensions = FrustumGridUniformBuffer.VoxelDimensions;
283 Объявляет — float NearPlaneDepth = FrustumGridUniformBuffer.NearPlaneDepth;
284 Объявляет — float FarPlaneDepth = FrustumGridUniformBuffer.FarPlaneDepth;
285 Объявляет — float TanHalfFOV = FrustumGridUniformBuffer.TanHalfFOV;
286 Объявляет — float3 VoxelPos = ViewToVoxel(ViewPos, VoxelDimensions, NearPlaneDepth, FarPlaneDepth, TanHalfFOV);
288 Записывает в bInFrustum значение all(VoxelPos > 0) && all(VoxelPos < FrustumGridUniformBuffer.TopLevelFroxelGridResolution)
289 Если (bInFrustum)
291   Объявляет — uint LinearTopLevelVoxelPos = GetLinearIndex(VoxelPos, FrustumGridUniformBuffer.TopLevelFroxelGridResolution);
292   Объявляет — FTopLevelGridData TopLevelGridData = FrustumGridUniformBuffer.TopLevelFroxelGridBuffer[LinearTopLevelVoxelPos];
293   Если (IsBottomLevelAllocated(TopLevelGridData))
295     Объявляет — uint BottomLevelIndex = GetBottomLevelIndex(TopLevelGridData);
296     Объявляет — uint3 BottomLevelVoxelResolution = GetBottomLevelVoxelResolution(TopLevelGridData);
298     Объявляет — float3 BottomLevelVoxelPos = frac(VoxelPos) * BottomLevelVoxelResolution;
299     Объявляет — uint LinearBottomLevelVoxelPos = BottomLevelIndex + MortonEncode3(uint3(BottomLevelVoxelPos));
300     Записывает в Emission значение GetEmission(FrustumGridUniformBuffer.EmissionFroxelGridBuffer[LinearBottomLevelVoxelPos])
304 Возвращает Emission
```

<a id="sym-922242"></a>

## EvalEmission

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridRenderingUtils.ush, строка 307 · function

```
float3 EvalEmission(float3 WorldPos)
```

AST · строки 307–317

```
309 Объявляет — bool bInFrustum = false;
310 Объявляет — float3 Emission = EvalEmissionInFrustum(WorldPos, bInFrustum);
311 Если (!bInFrustum)
313   Объявляет — int LinearVoxelPos;
314   Записывает в Emission значение EvalEmissionOutOfFrustum(WorldPos, LinearVoxelPos)
316 Возвращает Emission
```

<a id="sym-922243"></a>

## IdentityMatrix

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 54 · function

```
float4x4 IdentityMatrix()
```

Возвращает результат float4x4 с аргументами  1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–61

```
56 Возвращает float4x4( 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1)
```

<a id="sym-922244"></a>

## GetLocalToWorld

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 63 · function

```
float4x4 GetLocalToWorld()
```

Возвращает результат IdentityMatrix без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает IdentityMatrix()
```

<a id="sym-922245"></a>

## GetWorldToLocal

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 68 · function

```
float4x4 GetWorldToLocal()
```

Возвращает результат IdentityMatrix без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает IdentityMatrix()
```

<a id="sym-922246"></a>

## GetLocalBoundsMin

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 73 · function

```
float3 GetLocalBoundsMin()
```

AST · строки 73–85

```
75 Объявляет — float3 LocalBoundsMin = 0;
76 Если (OrthoGridUniformBuffer.bUseOrthoGrid)
78   Записывает в LocalBoundsMin значение OrthoGridUniformBuffer.TopLevelGridWorldBoundsMin
80 Иначе
80   Если (FrustumGridUniformBuffer.bUseFrustumGrid)
82     Записывает в LocalBoundsMin значение FrustumGridUniformBuffer.TopLevelGridWorldBoundsMin
84 Возвращает LocalBoundsMin
```

<a id="sym-922247"></a>

## GetLocalBoundsMax

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 87 · function

```
float3 GetLocalBoundsMax()
```

AST · строки 87–99

```
89 Объявляет — float3 LocalBoundsMax = 0;
90 Если (OrthoGridUniformBuffer.bUseOrthoGrid)
92   Записывает в LocalBoundsMax значение OrthoGridUniformBuffer.TopLevelGridWorldBoundsMax
94 Иначе
94   Если (FrustumGridUniformBuffer.bUseFrustumGrid)
96     Записывает в LocalBoundsMax значение FrustumGridUniformBuffer.TopLevelGridWorldBoundsMax
98 Возвращает LocalBoundsMax
```

<a id="sym-922248"></a>

## GetLocalBoundsOrigin

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 101 · function

```
float3 GetLocalBoundsOrigin()
```

AST · строки 101–104

```
103 Возвращает (GetLocalBoundsMin() + GetLocalBoundsMax()) / 2.0
```

<a id="sym-922249"></a>

## GetLocalBoundsExtent

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 106 · function

```
float3 GetLocalBoundsExtent()
```

AST · строки 106–109

```
108 Возвращает (GetLocalBoundsMax() - GetLocalBoundsMin()) / 2.0
```

<a id="sym-922250"></a>

## GetMaxTraceDistance

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 111 · function

```
float GetMaxTraceDistance()
```

AST · строки 111–114

```
113 Возвращает 30000
```

<a id="sym-922251"></a>

## GetMaxShadowTraceDistance

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 116 · function

```
float GetMaxShadowTraceDistance()
```

AST · строки 116–119

```
118 Возвращает 30000
```

<a id="sym-922252"></a>

## GetStepSize

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 121 · function

```
float GetStepSize()
```

AST · строки 121–124

```
123 Возвращает 1.0
```

<a id="sym-922253"></a>

## GetStepFactor

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 126 · function

```
float GetStepFactor()
```

AST · строки 126–129

```
128 Возвращает 1.0
```

<a id="sym-922254"></a>

## GetShadowStepSize

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 131 · function

```
float GetShadowStepSize()
```

AST · строки 131–134

```
133 Возвращает ShadowStepSize
```

<a id="sym-922255"></a>

## GetShadowStepFactor

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 136 · function

```
float GetShadowStepFactor()
```

AST · строки 136–139

```
138 Возвращает 1.0
```

<a id="sym-922256"></a>

## GetStochasticFilteringMode

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 141 · function

```
int GetStochasticFilteringMode()
```

AST · строки 141–144

```
143 Возвращает StochasticFilteringMode
```

<a id="sym-922257"></a>

## EvalAmbientOcclusion

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 146 · function

```
float EvalAmbientOcclusion(float3 WorldPosition)
```

AST · строки 146–149

```
148 Возвращает 1.0
```

<a id="sym-922258"></a>

## GetIndirectInscatteringFactor

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 151 · function

```
float GetIndirectInscatteringFactor()
```

AST · строки 151–154

```
153 Возвращает 1.0
```

<a id="sym-922259"></a>

## GetVolumeResolution

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 156 · function

```
uint3 GetVolumeResolution()
```

AST · строки 156–159

```
158 Возвращает OrthoGridUniformBuffer.TopLevelGridResolution
```

<a id="sym-922260"></a>

## GetNumVoxels

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 161 · function

```
uint GetNumVoxels()
```

AST · строки 161–164

```
163 Возвращает GetVolumeResolution().x * GetVolumeResolution().y * GetVolumeResolution().z
```

<a id="sym-922261"></a>

## CreateVolumeSampleContext

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 166 · function

```
FVolumeSampleContext CreateVolumeSampleContext(float3 LocalPosition,float3 WorldPosition,float3 FilterWidth,float MipLevel,float Rand,int StochasticFilteringMode)
```

AST · строки 166–190

```
168 Объявляет — float3 WorldPosition_DDX = mul(float4(LocalPosition + float3(1.0, 0.0, 0.0), 1.0), GetLocalToWorld()).xyz;
169 Объявляет — float3 WorldPosition_DDY = mul(float4(LocalPosition + float3(0.0, 1.0, 0.0), 1.0), GetLocalToWorld()).xyz;
170 Объявляет — float3 WorldPosition_DDZ = mul(float4(LocalPosition + float3(0.0, 0.0, 1.0), 1.0), GetLocalToWorld()).xyz;
172 Если (StochasticFilteringMode == STOCHASTIC_FILTERING_CONSTANT)
174   Записывает в LocalPosition значение StochasticFilteringConstant(LocalPosition, Rand)
176 Иначе
176   Если (StochasticFilteringMode == STOCHASTIC_FILTERING_TRILINEAR)
178     Записывает в LocalPosition значение StochasticFilteringTrilinear(LocalPosition, Rand)
180   Иначе
180     Если (StochasticFilteringMode == STOCHASTIC_FILTERING_TRICUBIC)
182       Записывает в LocalPosition значение StochasticFilteringTricubic(LocalPosition, Rand)
185 Объявляет — float3 WorldPosition2 = mul(float4(LocalPosition, 1.0), GetLocalToWorld()).xyz;
187 Объявляет — FVolumeSampleContext VolumeSampleContext;
188 Записывает в VolumeSampleContext.WorldPosition значение WorldPosition2
189 Возвращает VolumeSampleContext
```

<a id="sym-922262"></a>

## CreateVolumeSampleContext

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 192 · function

```
FVolumeSampleContext CreateVolumeSampleContext(float3 LocalPosition,float3 WorldPosition,float3 WorldPosition_DDX,float3 WorldPosition_DDY,float MipLevel)
```

AST · строки 192–204

```
200 Объявляет — FVolumeSampleContext VolumeSampleContext;
201 Записывает в VolumeSampleContext.WorldPosition значение WorldPosition
203 Возвращает VolumeSampleContext
```

<a id="sym-922263"></a>

## CreateVolumeSampleContext

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 206 · function

```
FVolumeSampleContext CreateVolumeSampleContext(float3 LocalPosition,float3 WorldPosition,float MipLevel)
```

AST · строки 206–218

```
208 Объявляет — float3 WorldPosition_DDX = 0;
209 Объявляет — float3 WorldPosition_DDY = 0;
211 Возвращает CreateVolumeSampleContext( LocalPosition, WorldPosition, WorldPosition_DDX, WorldPosition_DDY, MipLevel )
```

<a id="sym-922264"></a>

## SampleExtinction

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 220 · function

```
float3 SampleExtinction(inout FVolumeSampleContext Context)
```

Возвращает результат EvalExtinction с аргументами Context.WorldPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает EvalExtinction(Context.WorldPosition)
```

<a id="sym-922265"></a>

## SampleEmission

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 225 · function

```
float3 SampleEmission(inout FVolumeSampleContext Context)
```

Возвращает результат EvalEmission с аргументами Context.WorldPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает EvalEmission(Context.WorldPosition)
```

<a id="sym-922266"></a>

## SampleAlbedo

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 230 · function

```
float3 SampleAlbedo(inout FVolumeSampleContext Context)
```

AST · строки 230–242

```
232 Объявляет — float3 Albedo = 0;
234 Объявляет — float3 Extinction = EvalExtinction(Context.WorldPosition);
235 Если (any(Extinction > 0))
237   Объявляет — float3 Scattering = EvalAlbedo(Context.WorldPosition);
238   Записывает в Albedo значение Scattering / Extinction
241 Возвращает Albedo
```

<a id="sym-922267"></a>

## UseInscatteringVolume

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 253 · function

```
bool UseInscatteringVolume()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 253–256

```
255 Возвращает true
```

<a id="sym-922268"></a>

## GetIndirectLightingMode

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 262 · function

```
int GetIndirectLightingMode()
```

AST · строки 262–265

```
264 Возвращает INDIRECT_LIGHTING_MODE_OFF
```

<a id="sym-922269"></a>

## IsOfflineRender

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 267 · function

```
bool IsOfflineRender()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 267–270

```
269 Возвращает false
```

<a id="sym-922270"></a>

## GetFogInscatteringMode

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 276 · function

```
int GetFogInscatteringMode()
```

AST · строки 276–279

```
278 Возвращает FOG_INSCATTERING_MODE_LINEAR_APPROX
```

<a id="sym-922271"></a>

## ShouldApplyHeightFog

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 281 · function

```
int ShouldApplyHeightFog()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 281–284

```
283 Возвращает false
```

<a id="sym-922272"></a>

## ShouldApplyVolumetricFog

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 286 · function

```
int ShouldApplyVolumetricFog()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 286–289

```
288 Возвращает false
```

<a id="sym-922273"></a>

## GetLinearIndex

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 302 · function

```
uint GetLinearIndex(uint Face,uint2 PixelCoord)
```

AST · строки 302–306

```
304 Объявляет — uint LinearIndex = Face * ShadowResolution.x * ShadowResolution.y + PixelCoord.y * ShadowResolution.x + PixelCoord.x;
305 Возвращает LinearIndex
```

<a id="sym-922274"></a>

## AVSM_SetLinkedListSampleData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 327 · prototype

```
AVSM_SetLinkedListSampleData(RWVolumetricShadowLinkedListBuffer[PixelIndex],AVSM_CreateSampleData (Depth,Transmittance))
```

Вхождение вызова · строки 327–327

```
327 В теле другой функции вызывается AVSM_SetLinkedListSampleData(RWVolumetricShadowLinkedListBuffer[PixelIndex], AVSM_CreateSampleData(Depth, Transmittance)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922275"></a>

## AVSM_SetLinkedListPrevPtr

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 328 · prototype

```
AVSM_SetLinkedListPrevPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex],AVSM_NULL_PTR)
```

Вхождение вызова · строки 328–328

```
328 В теле другой функции вызывается AVSM_SetLinkedListPrevPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex], AVSM_NULL_PTR). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922276"></a>

## AVSM_SetLinkedListNextPtr

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 329 · prototype

```
AVSM_SetLinkedListNextPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex],AVSM_NULL_PTR)
```

Вхождение вызова · строки 329–329

```
329 В теле другой функции вызывается AVSM_SetLinkedListNextPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex], AVSM_NULL_PTR). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922277"></a>

## FindSampleIndexWithLowestError

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 344 · function

```
uint FindSampleIndexWithLowestError(uint PixelIndex)
```

AST · строки 344–375

```
349 Объявляет — uint LowestErrorIndex = 0;
350 Объявляет — float LowestError = 1.0e6;
351 Цикл — for (uint Index = 1; Index < MaxSampleCount - 1; ++Index)
353   Объявляет — uint PrevIndex = AVSM_GetLinkedListPrevPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + Index]);
354   Объявляет — uint NextIndex = AVSM_GetLinkedListNextPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + Index]);
356   Объявляет — FAVSMSampleData Data[3] = { AVSM_GetLinkedListSampleData(RWVolumetricShadowLinkedListBuffer[PixelIndex + PrevIndex]), AVSM_GetLinkedListSampleData(RWVolumetricShadowLinkedListBuffer[PixelIndex + Index]), AVSM_GetLinkedListSampleData(RWVolumetricShadowLinkedListBuffer[PixelIndex + NextIndex]) };
362   Объявляет — float Error = abs( (Data[2].X - Data[0].X) * (Data[2].Tau - Data[1].Tau) - (Data[2].X - Data[1].X) * (Data[2].Tau - Data[0].Tau) );
367   Если (Error < LowestError)
369     Записывает в LowestError значение Error
370     Записывает в LowestErrorIndex значение Index
374 Возвращает LowestErrorIndex
```

<a id="sym-922278"></a>

## AddSample

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 377 · function

```
void AddSample(FAVSMSampleData Data,int PixelIndex,inout int PrevSampleIndex,inout int SampleIndex)
```

AST · строки 377–385

```
379 Вызывает AVSM_SetLinkedListSampleData(RWVolumetricShadowLinkedListBuffer[PixelIndex + SampleIndex], Data)
380 Вызывает AVSM_SetLinkedListPrevPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + SampleIndex], PrevSampleIndex)
381 Вызывает AVSM_SetLinkedListNextPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + SampleIndex], SampleIndex + 1)
383 Записывает в PrevSampleIndex значение SampleIndex
384 Записывает в SampleIndex значение SampleIndex + 1
```

<a id="sym-922279"></a>

## ReplaceSample

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 387 · function

```
void ReplaceSample(int PixelIndex,int SampleIndex,FAVSMSampleData SampleData,int PrevPtrIndex,int NextPtrIndex)
```

AST · строки 387–412

```
397 Объявляет — int PrevIndex = AVSM_GetLinkedListPrevPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + SampleIndex]);
398 Объявляет — int NextIndex = AVSM_GetLinkedListNextPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + SampleIndex]);
400 Вызывает AVSM_SetLinkedListNextPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + PrevIndex], NextIndex)
401 Вызывает AVSM_SetLinkedListPrevPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + NextIndex], PrevIndex)
405 Вызывает AVSM_SetLinkedListSampleData(RWVolumetricShadowLinkedListBuffer[PixelIndex + SampleIndex], SampleData)
406 Вызывает AVSM_SetLinkedListPrevPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + SampleIndex], PrevPtrIndex)
407 Вызывает AVSM_SetLinkedListNextPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + SampleIndex], NextPtrIndex)
410 Вызывает AVSM_SetLinkedListNextPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + PrevPtrIndex], SampleIndex)
411 Вызывает AVSM_SetLinkedListPrevPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + NextPtrIndex], SampleIndex)
```

<a id="sym-922280"></a>

## AddOrReplaceSample

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 414 · function

```
void AddOrReplaceSample(FAVSMSampleData Data,int PixelIndex,inout int PrevSampleIndex,inout int SampleIndex)
```

AST · строки 414–451

```
417 Если (SampleIndex < MaxSampleCount - 1)
419   Вызывает AddSample(Data, PixelIndex, PrevSampleIndex, SampleIndex)
422 Иначе
424   Ветка препроцессора — #if USE_AVSM_COMPRESSION
426     Вызывает AVSM_SetLinkedListSampleData(RWVolumetricShadowLinkedListBuffer[PixelIndex + MaxSampleCount - 1], Data)
427     Вызывает AVSM_SetLinkedListNextPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + PrevSampleIndex], MaxSampleCount - 1)
428     Вызывает AVSM_SetLinkedListPrevPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + MaxSampleCount - 1], PrevSampleIndex)
430     Объявляет — int LowestErrorIndex = FindSampleIndexWithLowestError(PixelIndex);
431     Если (LowestErrorIndex > 0)
433       Если (LowestErrorIndex == PrevSampleIndex)
435         Вызывает AVSM_SetLinkedListSampleData(RWVolumetricShadowLinkedListBuffer[PixelIndex + PrevSampleIndex], Data)
437       Иначе
439         Вызывает ReplaceSample(PixelIndex, LowestErrorIndex, Data, PrevSampleIndex, MaxSampleCount - 1)
442       Записывает в PrevSampleIndex значение LowestErrorIndex
444     Ветка препроцессора — #else
445       Вызывает AVSM_SetLinkedListSampleData(RWVolumetricShadowLinkedListBuffer[PixelIndex + MaxSampleCount - 1], Data)
446       Вызывает AVSM_SetLinkedListPrevPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + MaxSampleCount - 1], PrevSampleIndex)
448       Записывает в PrevSampleIndex значение MaxSampleCount - 1
```

<a id="sym-922281"></a>

## AddSample

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 557 · prototype

```
AddSample(SampleData,PixelIndex,PrevElementIndex,ElementIndex)
```

Вхождение вызова · строки 557–557

```
557 В теле другой функции вызывается AddSample(SampleData, PixelIndex, PrevElementIndex, ElementIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922282"></a>

## AddOrReplaceSample

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 573 · prototype

```
AddOrReplaceSample(SampleData,PixelIndex,PrevElementIndex,ElementIndex)
```

Вхождение вызова · строки 573–573

```
573 В теле другой функции вызывается AddOrReplaceSample(SampleData, PixelIndex, PrevElementIndex, ElementIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922283"></a>

## AVSM_SetLinkedListNextPtr

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 593 · prototype

```
AVSM_SetLinkedListNextPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex+PrevElementIndex],ElementIndex)
```

Вхождение вызова · строки 593–593

```
593 В теле другой функции вызывается AVSM_SetLinkedListNextPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + PrevElementIndex], ElementIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922284"></a>

## AVSM_SetLinkedListPrevPtr

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 598 · prototype

```
AVSM_SetLinkedListPrevPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex+ElementIndex],PrevElementIndex)
```

Вхождение вызова · строки 598–598

```
598 В теле другой функции вызывается AVSM_SetLinkedListPrevPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + ElementIndex], PrevElementIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922285"></a>

## AVSM_SetLinkedListNextPtr

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 599 · prototype

```
AVSM_SetLinkedListNextPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex+ElementIndex],AVSM_NULL_PTR)
```

Вхождение вызова · строки 599–599

```
599 В теле другой функции вызывается AVSM_SetLinkedListNextPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + ElementIndex], AVSM_NULL_PTR). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922286"></a>

## AVSM_SetLinkedListPrevPtr

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 604 · prototype

```
AVSM_SetLinkedListPrevPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex],AVSM_NULL_PTR)
```

Вхождение вызова · строки 604–604

```
604 В теле другой функции вызывается AVSM_SetLinkedListPrevPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex], AVSM_NULL_PTR). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922287"></a>

## AVSM_SetLinkedListNextPtr

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 605 · prototype

```
AVSM_SetLinkedListNextPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex],AVSM_NULL_PTR)
```

Вхождение вызова · строки 605–605

```
605 В теле другой функции вызывается AVSM_SetLinkedListNextPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex], AVSM_NULL_PTR). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922288"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 689 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-922289"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 698 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-922290"></a>

## InterlockedAdd

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 705 · prototype

```
InterlockedAdd(RWVolumetricShadowIndirectionAllocatorBuffer[0],TotalSampleCount,GSWarpOffset)
```

Вхождение вызова · строки 705–705

```
705 В теле другой функции вызывается InterlockedAdd(RWVolumetricShadowIndirectionAllocatorBuffer[0], TotalSampleCount, GSWarpOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922291"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 707 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-922292"></a>

## AddOrReplaceSample

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 810 · prototype

```
AddOrReplaceSample(DataToInsert,PixelIndex,PrevSampleIndex,SampleIndex)
```

Вхождение вызова · строки 810–810

```
810 В теле другой функции вызывается AddOrReplaceSample(DataToInsert, PixelIndex, PrevSampleIndex, SampleIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922293"></a>

## AddOrReplaceSample

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 820 · prototype

```
AddOrReplaceSample(DataToInsert,PixelIndex,PrevSampleIndex,SampleIndex)
```

Вхождение вызова · строки 820–820

```
820 В теле другой функции вызывается AddOrReplaceSample(DataToInsert, PixelIndex, PrevSampleIndex, SampleIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922294"></a>

## AddOrReplaceSample

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 830 · prototype

```
AddOrReplaceSample(DataToInsert,PixelIndex,PrevSampleIndex,SampleIndex)
```

Вхождение вызова · строки 830–830

```
830 В теле другой функции вызывается AddOrReplaceSample(DataToInsert, PixelIndex, PrevSampleIndex, SampleIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922295"></a>

## AVSM_SetLinkedListNextPtr

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 836 · prototype

```
AVSM_SetLinkedListNextPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex+PrevSampleIndex],AVSM_NULL_PTR)
```

Вхождение вызова · строки 836–836

```
836 В теле другой функции вызывается AVSM_SetLinkedListNextPtr(RWVolumetricShadowLinkedListBuffer[PixelIndex + PrevSampleIndex], AVSM_NULL_PTR). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922296"></a>

## PackBeerShadowMapData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 852 · function

```
float4 PackBeerShadowMapData(FBeerShadowMapData Data)
```

AST · строки 852–860

```
854 Объявляет — float4 PackedData;
855 Записывает в PackedData.r значение Data.T[0]
856 Записывает в PackedData.g значение Data.T[1]
857 Записывает в PackedData.b значение Data.Tau[0]
858 Записывает в PackedData.a значение Data.Tau[1]
859 Возвращает PackedData
```

<a id="sym-922297"></a>

## UnpackBeerShadowMapData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 862 · function

```
FBeerShadowMapData UnpackBeerShadowMapData(float4 PackedData)
```

AST · строки 862–870

```
864 Объявляет — FBeerShadowMapData Data;
865 Записывает в Data.T[0] значение PackedData.r
866 Записывает в Data.T[1] значение PackedData.g
867 Записывает в Data.Tau[0] значение PackedData.b
868 Записывает в Data.Tau[1] значение PackedData.a
869 Возвращает Data
```

<a id="sym-922298"></a>

## InterlockedAdd

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 897 · prototype

```
InterlockedAdd(RWVolumetricShadowIndirectionAllocatorBuffer[0],SampleCountPerTile,GSWarpOffset)
```

Вхождение вызова · строки 897–897

```
897 В теле другой функции вызывается InterlockedAdd(RWVolumetricShadowIndirectionAllocatorBuffer[0], SampleCountPerTile, GSWarpOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922299"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridShadows.usf, строка 899 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-922300"></a>

## MarchBottomLevelVoxelGrid

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridTraversal.ush, строка 8 · function

```
void MarchBottomLevelVoxelGrid(float3 VoxelRayOrigin,float3 VoxelRayDirection,float VoxelRayTMin,float VoxelRayTMax,float WorldRayHitSpan,float3 TopLevelVoxelStartPos,float3 TopLevelVoxelEndPos,FTopLevelGridData TopLevelGridData,StructuredBuffer<FScalarGridData> ExtinctionGridBuffer,inout float3 Transmittance)
```

AST · строки 8–98

```
21 Объявляет — uint BottomLevelVoxelIndex = GetBottomLevelIndex(TopLevelGridData);
22 Объявляет — int3 BottomLevelVoxelResolution = GetBottomLevelVoxelResolution(TopLevelGridData);
23 Объявляет — float TopLevelVoxelRayLength = length(TopLevelVoxelEndPos - TopLevelVoxelStartPos);
26 Объявляет — float3 MinTopLevelVoxelPos = floor((TopLevelVoxelStartPos + TopLevelVoxelEndPos) * 0.5);
27 Объявляет — float3 LocalRayOrigin = (TopLevelVoxelStartPos - MinTopLevelVoxelPos) * BottomLevelVoxelResolution;
28 Объявляет — float3 LocalRayEnd = (TopLevelVoxelEndPos - MinTopLevelVoxelPos) * BottomLevelVoxelResolution;
30 Объявляет — float3 LocalRayDirection = LocalRayEnd - LocalRayOrigin;
31 Объявляет — float LocalRayLength = length(LocalRayDirection);
32 Обновляет LocalRayDirection операцией /= с LocalRayLength
33 Объявляет — float3 LocalRayDirectionInv = 1.0 / LocalRayDirection;
35 Объявляет — float LocalRayMarchT = 0.0;
36 Объявляет — float3 LocalRayMarchPos = LocalRayOrigin;
38 Объявляет — float3 LocalBoundsPos;
39 Записывает в LocalBoundsPos.x значение sign(LocalRayDirection.x) > 0 ? floor(LocalRayMarchPos.x) + 1 : ceil(LocalRayMarchPos.x) - 1
40 Записывает в LocalBoundsPos.y значение sign(LocalRayDirection.y) > 0 ? floor(LocalRayMarchPos.y) + 1 : ceil(LocalRayMarchPos.y) - 1
41 Записывает в LocalBoundsPos.z значение sign(LocalRayDirection.z) > 0 ? floor(LocalRayMarchPos.z) + 1 : ceil(LocalRayMarchPos.z) - 1
43 Объявляет — float3 LocalBoundsHitT = (LocalBoundsPos - LocalRayMarchPos) * LocalRayDirectionInv;
46 Объявляет — float Epsilon = 1.0e-4;
47 Если (LocalBoundsHitT.x <= Epsilon)
47   Обновляет LocalBoundsHitT.x операцией += с abs(LocalRayDirectionInv.x)
48 Если (LocalBoundsHitT.y <= Epsilon)
48   Обновляет LocalBoundsHitT.y операцией += с abs(LocalRayDirectionInv.y)
49 Если (LocalBoundsHitT.z <= Epsilon)
49   Обновляет LocalBoundsHitT.z операцией += с abs(LocalRayDirectionInv.z)
51 Объявляет — float3 OpacityThreshold = 1.0e-4;
52 Цикл с условием — while ((LocalRayMarchT < LocalRayLength) && all(Transmittance > OpacityThreshold))
54   Объявляет — float LocalRayMarchDeltaT = 0.0;
55   Если (LocalBoundsHitT.x < LocalBoundsHitT.y)
57     Если (LocalBoundsHitT.x < LocalBoundsHitT.z)
59       Записывает в LocalRayMarchDeltaT значение LocalBoundsHitT.x - LocalRayMarchT
60       Обновляет LocalBoundsHitT.x операцией += с abs(LocalRayDirectionInv.x)
62     Иначе
64       Записывает в LocalRayMarchDeltaT значение LocalBoundsHitT.z - LocalRayMarchT
65       Обновляет LocalBoundsHitT.z операцией += с abs(LocalRayDirectionInv.z)
68   Иначе
70     Если (LocalBoundsHitT.y < LocalBoundsHitT.z)
72       Записывает в LocalRayMarchDeltaT значение LocalBoundsHitT.y - LocalRayMarchT
73       Обновляет LocalBoundsHitT.y операцией += с abs(LocalRayDirectionInv.y)
75     Иначе
77       Записывает в LocalRayMarchDeltaT значение LocalBoundsHitT.z - LocalRayMarchT
78       Обновляет LocalBoundsHitT.z операцией += с abs(LocalRayDirectionInv.z)
83   Если (LocalRayMarchT + LocalRayMarchDeltaT > LocalRayLength)
85     Записывает в LocalRayMarchDeltaT значение LocalRayLength - LocalRayMarchT
87   Объявляет — float3 LocalEndPos = LocalRayMarchPos + LocalRayDirection * LocalRayMarchDeltaT;
88   Объявляет — float3 LocalSamplePos = clamp((LocalRayMarchPos + LocalEndPos) * 0.5, 0.0, BottomLevelVoxelResolution - 1.0);
89   Объявляет — uint LocalSampleLinearPos = BottomLevelVoxelIndex + MortonEncode3(LocalSamplePos);
91   Объявляет — float3 Extinction = GetExtinction(ExtinctionGridBuffer[LocalSampleLinearPos]);
92   Объявляет — float WorldRayMarchDeltaT = max((LocalRayMarchDeltaT / LocalRayLength) * TopLevelVoxelRayLength * WorldRayHitSpan / VoxelRayTMax, 0.0);
93   Обновляет Transmittance операцией *= с saturate(exp(-Extinction * WorldRayMarchDeltaT))
95   Обновляет LocalRayMarchT операцией += с LocalRayMarchDeltaT
96   Записывает в LocalRayMarchPos значение LocalEndPos
```

<a id="sym-922301"></a>

## MarchIndirectionOrthoVoxelGrid

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridTraversal.ush, строка 100 · function

```
void MarchIndirectionOrthoVoxelGrid(float3 VoxelRayOrigin,float3 VoxelRayDirection,float VoxelRayTMin,float VoxelRayTMax,float WorldRayHitSpan,float3 TopLevelVoxelStartPos,float3 TopLevelVoxelEndPos,FTopLevelGridData TopLevelGridData,StructuredBuffer<FTopLevelGridData> IndirectionGridBuffer,StructuredBuffer<FScalarGridData> ExtinctionGridBuffer,inout float3 Transmittance)
```

AST · строки 100–206

```
114 Объявляет — uint BottomLevelVoxelIndex = GetBottomLevelIndex(TopLevelGridData);
115 Объявляет — int3 BottomLevelVoxelResolution = GetBottomLevelVoxelResolution(TopLevelGridData);
116 Объявляет — float TopLevelVoxelRayLength = length(TopLevelVoxelEndPos - TopLevelVoxelStartPos);
119 Объявляет — float3 MinTopLevelVoxelPos = floor((TopLevelVoxelStartPos + TopLevelVoxelEndPos) * 0.5);
120 Объявляет — float3 LocalRayOrigin = (TopLevelVoxelStartPos - MinTopLevelVoxelPos) * BottomLevelVoxelResolution;
121 Объявляет — float3 LocalRayEnd = (TopLevelVoxelEndPos - MinTopLevelVoxelPos) * BottomLevelVoxelResolution;
123 Объявляет — float3 LocalRayDirection = LocalRayEnd - LocalRayOrigin;
124 Объявляет — float LocalRayLength = length(LocalRayDirection);
125 Обновляет LocalRayDirection операцией /= с LocalRayLength
126 Объявляет — float3 LocalRayDirectionInv = 1.0 / LocalRayDirection;
128 Объявляет — float LocalRayMarchT = 0.0;
129 Объявляет — float3 LocalRayMarchPos = LocalRayOrigin;
131 Объявляет — float3 LocalBoundsPos;
132 Записывает в LocalBoundsPos.x значение sign(LocalRayDirection.x) > 0 ? floor(LocalRayMarchPos.x) + 1 : ceil(LocalRayMarchPos.x) - 1
133 Записывает в LocalBoundsPos.y значение sign(LocalRayDirection.y) > 0 ? floor(LocalRayMarchPos.y) + 1 : ceil(LocalRayMarchPos.y) - 1
134 Записывает в LocalBoundsPos.z значение sign(LocalRayDirection.z) > 0 ? floor(LocalRayMarchPos.z) + 1 : ceil(LocalRayMarchPos.z) - 1
136 Объявляет — float3 LocalBoundsHitT = (LocalBoundsPos - LocalRayMarchPos) * LocalRayDirectionInv;
139 Объявляет — float Epsilon = 1.0e-4;
140 Если (LocalBoundsHitT.x <= Epsilon)
140   Обновляет LocalBoundsHitT.x операцией += с abs(LocalRayDirectionInv.x)
141 Если (LocalBoundsHitT.y <= Epsilon)
141   Обновляет LocalBoundsHitT.y операцией += с abs(LocalRayDirectionInv.y)
142 Если (LocalBoundsHitT.z <= Epsilon)
142   Обновляет LocalBoundsHitT.z операцией += с abs(LocalRayDirectionInv.z)
144 Объявляет — float3 OpacityThreshold = 1.0e-4;
145 Цикл с условием — while ((LocalRayMarchT < LocalRayLength) && all(Transmittance > OpacityThreshold))
147   Объявляет — float LocalRayMarchDeltaT = 0.0;
148   Если (LocalBoundsHitT.x < LocalBoundsHitT.y)
150     Если (LocalBoundsHitT.x < LocalBoundsHitT.z)
152       Записывает в LocalRayMarchDeltaT значение LocalBoundsHitT.x - LocalRayMarchT
153       Обновляет LocalBoundsHitT.x операцией += с abs(LocalRayDirectionInv.x)
155     Иначе
157       Записывает в LocalRayMarchDeltaT значение LocalBoundsHitT.z - LocalRayMarchT
158       Обновляет LocalBoundsHitT.z операцией += с abs(LocalRayDirectionInv.z)
161   Иначе
163     Если (LocalBoundsHitT.y < LocalBoundsHitT.z)
165       Записывает в LocalRayMarchDeltaT значение LocalBoundsHitT.y - LocalRayMarchT
166       Обновляет LocalBoundsHitT.y операцией += с abs(LocalRayDirectionInv.y)
168     Иначе
170       Записывает в LocalRayMarchDeltaT значение LocalBoundsHitT.z - LocalRayMarchT
171       Обновляет LocalBoundsHitT.z операцией += с abs(LocalRayDirectionInv.z)
176   Если (LocalRayMarchT + LocalRayMarchDeltaT > LocalRayLength)
178     Записывает в LocalRayMarchDeltaT значение LocalRayLength - LocalRayMarchT
181   Объявляет — float3 LocalEndPos = LocalRayMarchPos + LocalRayDirection * LocalRayMarchDeltaT;
182   Объявляет — float3 LocalSamplePos = clamp((LocalRayMarchPos + LocalEndPos) * 0.5, 0.0, BottomLevelVoxelResolution - 1.0);
183   Объявляет — uint LocalSampleLinearPos = BottomLevelVoxelIndex + MortonEncode3(LocalSamplePos);
184   Объявляет — float LocalScaleFactor = TopLevelVoxelRayLength / LocalRayLength;
186   Объявляет — FTopLevelGridData IndirectionData = IndirectionGridBuffer[LocalSampleLinearPos];
187   Если (IsBottomLevelAllocated(IndirectionData))
189     Вызывает MarchBottomLevelVoxelGrid( LocalRayOrigin, LocalRayDirection, VoxelRayTMin, VoxelRayTMax, WorldRayHitSpan * LocalScaleFactor, LocalRayMarchPos, LocalEndPos, IndirectionData, ExtinctionGridBuffer, Transmittance )
203   Обновляет LocalRayMarchT операцией += с LocalRayMarchDeltaT
204   Записывает в LocalRayMarchPos значение LocalEndPos
```

<a id="sym-922302"></a>

## MarchTopLevelOrthoVoxelGrid

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridTraversal.ush, строка 208 · function

```
void MarchTopLevelOrthoVoxelGrid(float3 VoxelRayOrigin,float3 VoxelRayDirection,float VoxelRayTMin,float VoxelRayTMax,float WorldRayHitSpan,bool bEnableIndirectionGrid,int3 TopLevelGridResolution,StructuredBuffer<FTopLevelGridData> TopLevelGridBuffer,StructuredBuffer<FTopLevelGridData> IndirectionGridBuffer,StructuredBuffer<FScalarGridData> ExtinctionGridBuffer,inout float3 Transmittance)
```

AST · строки 208–328

```
222 Объявляет — float3 VoxelRayDirectionInv = 1.0 / VoxelRayDirection;
225 Объявляет — float VoxelRayMarchT = VoxelRayTMin;
226 Объявляет — float3 VoxelRayMarchPos = VoxelRayOrigin;
228 Объявляет — float3 VoxelBoundsPos;
229 Записывает в VoxelBoundsPos.x значение sign(VoxelRayDirection.x) > 0 ? floor(VoxelRayMarchPos.x) + 1 : ceil(VoxelRayMarchPos.x) - 1
230 Записывает в VoxelBoundsPos.y значение sign(VoxelRayDirection.y) > 0 ? floor(VoxelRayMarchPos.y) + 1 : ceil(VoxelRayMarchPos.y) - 1
231 Записывает в VoxelBoundsPos.z значение sign(VoxelRayDirection.z) > 0 ? floor(VoxelRayMarchPos.z) + 1 : ceil(VoxelRayMarchPos.z) - 1
233 Объявляет — float3 VoxelBoundsHitT = (VoxelBoundsPos - VoxelRayMarchPos) * VoxelRayDirectionInv;
236 Объявляет — float Epsilon = 1.0e-4;
237 Если (VoxelBoundsHitT.x <= Epsilon)
237   Обновляет VoxelBoundsHitT.x операцией += с abs(VoxelRayDirectionInv.x)
238 Если (VoxelBoundsHitT.y <= Epsilon)
238   Обновляет VoxelBoundsHitT.y операцией += с abs(VoxelRayDirectionInv.y)
239 Если (VoxelBoundsHitT.z <= Epsilon)
239   Обновляет VoxelBoundsHitT.z операцией += с abs(VoxelRayDirectionInv.z)
241 Объявляет — float3 OpacityThreshold = 1.0e-4;
242 Цикл с условием — while ((VoxelRayMarchT < VoxelRayTMax) && all(Transmittance > OpacityThreshold))
244   Объявляет — float VoxelRayMarchDeltaT = 0.0;
245   Если (VoxelBoundsHitT.x < VoxelBoundsHitT.y)
247     Если (VoxelBoundsHitT.x < VoxelBoundsHitT.z)
249       Записывает в VoxelRayMarchDeltaT значение VoxelBoundsHitT.x - VoxelRayMarchT
250       Обновляет VoxelBoundsHitT.x операцией += с abs(VoxelRayDirectionInv.x)
252     Иначе
254       Записывает в VoxelRayMarchDeltaT значение VoxelBoundsHitT.z - VoxelRayMarchT
255       Обновляет VoxelBoundsHitT.z операцией += с abs(VoxelRayDirectionInv.z)
258   Иначе
260     Если (VoxelBoundsHitT.y < VoxelBoundsHitT.z)
262       Записывает в VoxelRayMarchDeltaT значение VoxelBoundsHitT.y - VoxelRayMarchT
263       Обновляет VoxelBoundsHitT.y операцией += с abs(VoxelRayDirectionInv.y)
265     Иначе
267       Записывает в VoxelRayMarchDeltaT значение VoxelBoundsHitT.z - VoxelRayMarchT
268       Обновляет VoxelBoundsHitT.z операцией += с abs(VoxelRayDirectionInv.z)
273   Если (VoxelRayMarchT + VoxelRayMarchDeltaT > VoxelRayTMax)
275     Записывает в VoxelRayMarchDeltaT значение VoxelRayTMax - VoxelRayMarchT
279   Объявляет — float3 VoxelEndPos = VoxelRayMarchPos + VoxelRayDirection * VoxelRayMarchDeltaT;
280   Объявляет — float3 VoxelSamplePos = (VoxelRayMarchPos + VoxelEndPos) * 0.5;
281   Объявляет — uint VoxelSampleLinearPos = GetLinearIndex(VoxelSamplePos, TopLevelGridResolution);
283   Объявляет — int3 BottomLevelVoxelResolution = GetBottomLevelVoxelResolution(TopLevelGridBuffer[VoxelSampleLinearPos]);
284   Если (IsBottomLevelAllocated(TopLevelGridBuffer[VoxelSampleLinearPos]))
286     Если (bEnableIndirectionGrid)
288       Вызывает MarchIndirectionOrthoVoxelGrid( VoxelRayOrigin, VoxelRayDirection, VoxelRayTMin, VoxelRayTMax, WorldRayHitSpan, VoxelRayMarchPos, VoxelEndPos, TopLevelGridBuffer[VoxelSampleLinearPos], IndirectionGridBuffer, ExtinctionGridBuffer, Transmittance )
302     Иначе
302       Если (all(BottomLevelVoxelResolution > 1))
304         Вызывает MarchBottomLevelVoxelGrid( VoxelRayOrigin, VoxelRayDirection, VoxelRayTMin, VoxelRayTMax, WorldRayHitSpan, VoxelRayMarchPos, VoxelEndPos, TopLevelGridBuffer[VoxelSampleLinearPos], ExtinctionGridBuffer, Transmittance )
317       Иначе
319         Объявляет — float3 Extinction = GetExtinction(TopLevelGridBuffer[VoxelSampleLinearPos], ExtinctionGridBuffer);
320         Объявляет — float WorldRayMarchDeltaT = max(VoxelRayMarchDeltaT * WorldRayHitSpan / VoxelRayTMax, 0.0);
321         Обновляет Transmittance операцией *= с saturate(exp(-Extinction * WorldRayMarchDeltaT))
325   Обновляет VoxelRayMarchT операцией += с VoxelRayMarchDeltaT
326   Записывает в VoxelRayMarchPos значение VoxelEndPos
```

<a id="sym-922303"></a>

## TraceOrthoVoxelGrid

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridTraversal.ush, строка 330 · function

```
float3 TraceOrthoVoxelGrid(float3 Origin,float3 Direction,float TMin,float TMax)
```

AST · строки 330–373

```
332 Объявляет — float3 Transmittance = 1.0;
335 Объявляет — float3 WorldBoundsMin = OrthoGridUniformBuffer.TopLevelGridWorldBoundsMin;
336 Объявляет — float3 WorldBoundsMax = OrthoGridUniformBuffer.TopLevelGridWorldBoundsMax;
338 Объявляет — float3 WorldRayOrigin = DFHackToFloat(DFFastSubtract(Origin, PrimaryView.PreViewTranslation));
339 Объявляет — float2 ClipHitT = IntersectAABB(WorldRayOrigin, Direction, TMin, TMax, WorldBoundsMin, WorldBoundsMax);
340 Если (ClipHitT.x > ClipHitT.y)
342   Возвращает Transmittance
345 Объявляет — float3 WorldRayBegin = WorldRayOrigin + Direction * ClipHitT.x;
346 Объявляет — float3 WorldRayEnd = WorldRayOrigin + Direction * ClipHitT.y;
347 Объявляет — float WorldRayLength = ClipHitT.y - ClipHitT.x;
350 Объявляет — float3 WorldBoundsExtent = WorldBoundsMax - WorldBoundsMin;
351 Объявляет — float3 VoxelRayBegin = (WorldRayBegin - WorldBoundsMin) / WorldBoundsExtent * OrthoGridUniformBuffer.TopLevelGridResolution;
352 Объявляет — float3 VoxelRayEnd = (WorldRayEnd - WorldBoundsMin) / WorldBoundsExtent * OrthoGridUniformBuffer.TopLevelGridResolution;
353 Объявляет — float3 VoxelRayDirection = VoxelRayEnd - VoxelRayBegin;
354 Объявляет — float VoxelRayTMin = 0.0;
355 Объявляет — float VoxelRayTMax = length(VoxelRayDirection);
356 Обновляет VoxelRayDirection операцией /= с VoxelRayTMax
358 Вызывает MarchTopLevelOrthoVoxelGrid( VoxelRayBegin, VoxelRayDirection, VoxelRayTMin, VoxelRayTMax, WorldRayLength, OrthoGridUniformBuffer.bEnableIndirectionGrid, OrthoGridUniformBuffer.TopLevelGridResolution, OrthoGridUniformBuffer.TopLevelGridBuffer, OrthoGridUniformBuffer.IndirectionGridBuffer, OrthoGridUniformBuffer.ExtinctionGridBuffer, Transmittance )
372 Возвращает Transmittance
```

<a id="sym-922304"></a>

## MarchTopLevelFrustumVoxelGrid

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridTraversal.ush, строка 375 · function

```
void MarchTopLevelFrustumVoxelGrid(float3 VoxelRayOrigin,float3 VoxelRayDirection,float VoxelRayTMin,float VoxelRayTMax,float WorldRayHitSpan,int3 TopLevelGridResolution,StructuredBuffer<FTopLevelGridData> TopLevelGridBuffer,StructuredBuffer<FScalarGridData> ExtinctionGridBuffer,inout float3 Transmittance)
```

AST · строки 375–477

```
387 Объявляет — float3 VoxelRayDirectionInv = 1.0 / VoxelRayDirection;
390 Объявляет — float VoxelRayMarchT = VoxelRayTMin;
391 Объявляет — float3 VoxelRayMarchPos = VoxelRayOrigin;
393 Объявляет — float3 VoxelBoundsPos;
394 Записывает в VoxelBoundsPos.x значение sign(VoxelRayDirection.x) > 0 ? floor(VoxelRayMarchPos.x) + 1 : ceil(VoxelRayMarchPos.x) - 1
395 Записывает в VoxelBoundsPos.y значение sign(VoxelRayDirection.y) > 0 ? floor(VoxelRayMarchPos.y) + 1 : ceil(VoxelRayMarchPos.y) - 1
396 Записывает в VoxelBoundsPos.z значение sign(VoxelRayDirection.z) > 0 ? floor(VoxelRayMarchPos.z) + 1 : ceil(VoxelRayMarchPos.z) - 1
398 Объявляет — float3 VoxelBoundsHitT = (VoxelBoundsPos - VoxelRayMarchPos) * VoxelRayDirectionInv;
401 Объявляет — float Epsilon = 1.0e-4;
402 Если (VoxelBoundsHitT.x <= Epsilon)
402   Обновляет VoxelBoundsHitT.x операцией += с abs(VoxelRayDirectionInv.x)
403 Если (VoxelBoundsHitT.y <= Epsilon)
403   Обновляет VoxelBoundsHitT.y операцией += с abs(VoxelRayDirectionInv.y)
404 Если (VoxelBoundsHitT.z <= Epsilon)
404   Обновляет VoxelBoundsHitT.z операцией += с abs(VoxelRayDirectionInv.z)
406 Объявляет — float3 OpacityThreshold = 1.0e-4;
407 Цикл с условием — while ((VoxelRayMarchT < VoxelRayTMax) && all(Transmittance > OpacityThreshold))
409   Объявляет — float VoxelRayMarchDeltaT = 0.0;
410   Если (VoxelBoundsHitT.x < VoxelBoundsHitT.y)
412     Если (VoxelBoundsHitT.x < VoxelBoundsHitT.z)
414       Записывает в VoxelRayMarchDeltaT значение VoxelBoundsHitT.x - VoxelRayMarchT
415       Обновляет VoxelBoundsHitT.x операцией += с abs(VoxelRayDirectionInv.x)
417     Иначе
419       Записывает в VoxelRayMarchDeltaT значение VoxelBoundsHitT.z - VoxelRayMarchT
420       Обновляет VoxelBoundsHitT.z операцией += с abs(VoxelRayDirectionInv.z)
423   Иначе
425     Если (VoxelBoundsHitT.y < VoxelBoundsHitT.z)
427       Записывает в VoxelRayMarchDeltaT значение VoxelBoundsHitT.y - VoxelRayMarchT
428       Обновляет VoxelBoundsHitT.y операцией += с abs(VoxelRayDirectionInv.y)
430     Иначе
432       Записывает в VoxelRayMarchDeltaT значение VoxelBoundsHitT.z - VoxelRayMarchT
433       Обновляет VoxelBoundsHitT.z операцией += с abs(VoxelRayDirectionInv.z)
438   Если (VoxelRayMarchT + VoxelRayMarchDeltaT > VoxelRayTMax)
440     Записывает в VoxelRayMarchDeltaT значение VoxelRayTMax - VoxelRayMarchT
444   Объявляет — float3 VoxelEndPos = VoxelRayMarchPos + VoxelRayDirection * VoxelRayMarchDeltaT;
445   Объявляет — float3 VoxelSamplePos = (VoxelRayMarchPos + VoxelEndPos) * 0.5;
446   Объявляет — uint VoxelSampleLinearPos = GetLinearIndex(VoxelSamplePos, TopLevelGridResolution);
448   Объявляет — int3 BottomLevelVoxelResolution = GetBottomLevelVoxelResolution(TopLevelGridBuffer[VoxelSampleLinearPos]);
449   Если (IsBottomLevelAllocated(TopLevelGridBuffer[VoxelSampleLinearPos]))
451     Если (all(BottomLevelVoxelResolution > 1))
453       Вызывает MarchBottomLevelVoxelGrid( VoxelRayOrigin, VoxelRayDirection, VoxelRayTMin, VoxelRayTMax, WorldRayHitSpan, VoxelRayMarchPos, VoxelEndPos, TopLevelGridBuffer[VoxelSampleLinearPos], ExtinctionGridBuffer, Transmittance )
466     Иначе
468       Объявляет — float3 Extinction = GetExtinction(TopLevelGridBuffer[VoxelSampleLinearPos], ExtinctionGridBuffer);
469       Объявляет — float WorldRayMarchDeltaT = max(VoxelRayMarchDeltaT * WorldRayHitSpan / VoxelRayTMax, 0.0);
470       Обновляет Transmittance операцией *= с saturate(exp(-Extinction * WorldRayMarchDeltaT))
474   Обновляет VoxelRayMarchT операцией += с VoxelRayMarchDeltaT
475   Записывает в VoxelRayMarchPos значение VoxelEndPos
```

<a id="sym-922305"></a>

## TraceFrustumVoxelGrid

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridTraversal.ush, строка 479 · function

```
float3 TraceFrustumVoxelGrid(float3 Origin,float3 Direction,inout float TMin,inout float TMax)
```

AST · строки 479–530

```
481 Объявляет — float3 Transmittance = 1.0;
483 Объявляет — float3 WorldRayOrigin = DFHackToFloat(DFFastSubtract(Origin, PrimaryView.PreViewTranslation));
484 Объявляет — float3 ViewRayOrigin = mul(float4(WorldRayOrigin, 1), FrustumGridUniformBuffer.WorldToView).xyz;
485 Объявляет — float3 ViewRayDirection = mul(float4(WorldRayOrigin + Direction, 1), FrustumGridUniformBuffer.WorldToView).xyz;
486 Обновляет ViewRayDirection операцией -= с ViewRayOrigin
488 Объявляет — int3 VoxelDimensions = FrustumGridUniformBuffer.VoxelDimensions;
489 Объявляет — float NearPlaneDepth = FrustumGridUniformBuffer.NearPlaneDepth;
490 Объявляет — float FarPlaneDepth = FrustumGridUniformBuffer.FarPlaneDepth;
491 Объявляет — float TanHalfFOV = FrustumGridUniformBuffer.TanHalfFOV;
492 Объявляет — float3 VoxelRayOrigin = ViewToVoxel(ViewRayOrigin, VoxelDimensions, NearPlaneDepth, FarPlaneDepth, TanHalfFOV);
493 Объявляет — float3 VoxelRayDirection = ViewToVoxel(ViewRayOrigin + ViewRayDirection, VoxelDimensions, NearPlaneDepth, FarPlaneDepth, TanHalfFOV);
494 Обновляет VoxelRayDirection операцией -= с VoxelRayOrigin
495 Объявляет — float UnitWorldToVoxelScale = length(VoxelRayDirection);
496 Обновляет VoxelRayDirection операцией /= с UnitWorldToVoxelScale
499 Объявляет — float VoxelRayTMin = TMin * UnitWorldToVoxelScale;
500 Объявляет — float VoxelRayTMax = (TMax == POSITIVE_INFINITY) ? POSITIVE_INFINITY : TMax * UnitWorldToVoxelScale;
501 Объявляет — float2 ClipHitT = IntersectAABB(VoxelRayOrigin, VoxelRayDirection, VoxelRayTMin, VoxelRayTMax, 0, VoxelDimensions);
502 Если (ClipHitT.x > ClipHitT.y)
504   Записывает в TMin значение TMax = 0
505   Возвращает Transmittance
508 Обновляет VoxelRayOrigin операцией += с VoxelRayDirection * ClipHitT.x
509 Записывает в VoxelRayTMin значение 0.0
510 Записывает в VoxelRayTMax значение ClipHitT.y - ClipHitT.x
512 Объявляет — float UnitVoxelToWorldScale = 1.0 / UnitWorldToVoxelScale;
513 Объявляет — float WorldRayLength = VoxelRayTMax * UnitVoxelToWorldScale;
515 Вызывает MarchTopLevelFrustumVoxelGrid( VoxelRayOrigin, VoxelRayDirection, VoxelRayTMin, VoxelRayTMax, WorldRayLength, FrustumGridUniformBuffer.TopLevelFroxelGridResolution, FrustumGridUniformBuffer.TopLevelFroxelGridBuffer, FrustumGridUniformBuffer.ExtinctionFroxelGridBuffer, Transmittance )
527 Записывает в TMin значение ClipHitT.x * UnitVoxelToWorldScale
528 Записывает в TMax значение ClipHitT.y * UnitVoxelToWorldScale
529 Возвращает Transmittance
```

<a id="sym-922306"></a>

## CreateMajorantData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 14 · function

```
FMajorantData CreateMajorantData()
```

AST · строки 14–19

```
16 Объявляет — FMajorantData MajorantData;
17 Записывает в MajorantData.Majorant значение 0.0
18 Возвращает MajorantData
```

<a id="sym-922307"></a>

## UpdateMajorantData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 21 · function

```
void UpdateMajorantData(inout FMajorantData MajorantData,float3 Value)
```

AST · строки 21–25

```
23 Объявляет — float MaxValue = max(Value.x, max(Value.y, Value.z));
24 Записывает в MajorantData.Majorant значение max(MajorantData.Majorant, MaxValue)
```

<a id="sym-922308"></a>

## CreateMajorantData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 27 · function

```
FMajorantData CreateMajorantData(float3 Majorant)
```

AST · строки 27–32

```
29 Объявляет — FMajorantData MajorantData = CreateMajorantData();
30 Вызывает UpdateMajorantData(MajorantData, Majorant)
31 Возвращает MajorantData
```

<a id="sym-922309"></a>

## UpdateMajorantData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 35 · function

```
void UpdateMajorantData(inout FMajorantData MajorantData,FMajorantData Value)
```

AST · строки 35–38

```
37 Записывает в MajorantData.Majorant значение max(MajorantData.Majorant, Value.Majorant)
```

<a id="sym-922310"></a>

## MergeMajorantData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 41 · function

```
void MergeMajorantData(inout FMajorantData MajorantData,FMajorantData OverlappingMajorant)
```

AST · строки 41–44

```
43 Обновляет MajorantData.Majorant операцией += с OverlappingMajorant.Majorant
```

<a id="sym-922311"></a>

## GetMajorantData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 46 · function

```
FMajorantData GetMajorantData(FScalarGridData MajorantGridData)
```

AST · строки 46–51

```
48 Объявляет — FMajorantData Data;
49 Записывает в Data.Majorant значение asfloat(MajorantGridData.PackedData[1])
50 Возвращает Data
```

<a id="sym-922312"></a>

## SetMajorantData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 53 · function

```
void SetMajorantData(inout FScalarGridData MajorantGridData,FMajorantData MajorantData)
```

AST · строки 53–56

```
55 Записывает в MajorantGridData.PackedData[1] значение asuint(MajorantData.Majorant)
```

<a id="sym-922313"></a>

## GetExtinction

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 58 · function

```
float3 GetExtinction(FScalarGridData ExtinctionGridData)
```

AST · строки 58–65

```
60 Объявляет — float3 Extinction = 0.0;
61 Записывает в Extinction.x значение f16tof32(ExtinctionGridData.PackedData[0])
62 Записывает в Extinction.y значение f16tof32(ExtinctionGridData.PackedData[0] >> 16)
63 Записывает в Extinction.z значение f16tof32(ExtinctionGridData.PackedData[1])
64 Возвращает Extinction
```

<a id="sym-922314"></a>

## SetExtinction

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 67 · function

```
void SetExtinction(inout FScalarGridData ExtinctionGridData,float3 Extinction)
```

AST · строки 67–71

```
69 Записывает в ExtinctionGridData.PackedData[0] значение f32tof16(Extinction.x) | (f32tof16(Extinction.y) << 16)
70 Записывает в ExtinctionGridData.PackedData[1] значение f32tof16(Extinction.z) | (ExtinctionGridData.PackedData[1] & 0xFFFF0000)
```

<a id="sym-922315"></a>

## GetEmission

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 73 · function

```
float3 GetEmission(FVectorGridData EmissionGridData)
```

AST · строки 73–80

```
75 Объявляет — float3 Emission = 0.0;
76 Записывает в Emission.x значение f16tof32(EmissionGridData.PackedData[0])
77 Записывает в Emission.y значение f16tof32(EmissionGridData.PackedData[0] >> 16)
78 Записывает в Emission.z значение f16tof32(EmissionGridData.PackedData[1])
79 Возвращает Emission
```

<a id="sym-922316"></a>

## SetEmission

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 82 · function

```
void SetEmission(inout FVectorGridData EmissionGridData,float3 Emission)
```

AST · строки 82–86

```
84 Записывает в EmissionGridData.PackedData[0] значение f32tof16(Emission.x) | (f32tof16(Emission.y) << 16)
85 Записывает в EmissionGridData.PackedData[1] значение f32tof16(Emission.z) | (EmissionGridData.PackedData[1] & 0xFFFF0000)
```

<a id="sym-922317"></a>

## GetAlbedo

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 88 · function

```
float3 GetAlbedo(FVectorGridData AlbedoGridData)
```

AST · строки 88–95

```
90 Объявляет — float3 Albedo = 0.0;
91 Записывает в Albedo.x значение f16tof32(AlbedoGridData.PackedData[0])
92 Записывает в Albedo.y значение f16tof32(AlbedoGridData.PackedData[0] >> 16)
93 Записывает в Albedo.z значение f16tof32(AlbedoGridData.PackedData[1])
94 Возвращает Albedo
```

<a id="sym-922318"></a>

## SetAlbedo

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 97 · function

```
void SetAlbedo(inout FVectorGridData AlbedoGridData,float3 Albedo)
```

AST · строки 97–101

```
99 Записывает в AlbedoGridData.PackedData[0] значение f32tof16(Albedo.x) | (f32tof16(Albedo.y) << 16)
100 Записывает в AlbedoGridData.PackedData[1] значение f32tof16(Albedo.z) | (AlbedoGridData.PackedData[1] & 0xFFFF0000)
```

<a id="sym-922319"></a>

## CreateTopLevelGridData

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 103 · function

```
FTopLevelGridData CreateTopLevelGridData(uint PackedData)
```

AST · строки 103–108

```
105 Объявляет — FTopLevelGridData TopLevelGridData;
106 Записывает в TopLevelGridData.PackedData[0] значение PackedData
107 Возвращает TopLevelGridData
```

<a id="sym-922320"></a>

## MortonEncode3

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 110 · function

```
uint MortonEncode3(uint3 Voxel)
```

AST · строки 110–113

```
112 Возвращает MortonCode3(Voxel.x) | MortonCode3(Voxel.y) << 1 | MortonCode3(Voxel.z) << 2
```

<a id="sym-922321"></a>

## MortonDecode3

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 115 · function

```
uint3 MortonDecode3(uint Morton)
```

AST · строки 115–119

```
117 Объявляет — uint3 Voxel = uint3(ReverseMortonCode3(Morton), ReverseMortonCode3(Morton >> 1), ReverseMortonCode3(Morton >> 2));
118 Возвращает Voxel
```

<a id="sym-922322"></a>

## GetLinearIndex

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 121 · function

```
int GetLinearIndex(uint3 VoxelIndex,int3 TopLevelGridResolution)
```

AST · строки 121–129

```
123 Объявляет — int SliceSize = TopLevelGridResolution.x * TopLevelGridResolution.y;
125 Возвращает VoxelIndex.z * SliceSize + VoxelIndex.y * TopLevelGridResolution.x + VoxelIndex.x
```

<a id="sym-922323"></a>

## GetVoxelIndex

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 131 · function

```
int3 GetVoxelIndex(int LinearIndex,int3 TopLevelGridResolution)
```

AST · строки 131–142

```
133 Объявляет — int SliceSize = TopLevelGridResolution.x * TopLevelGridResolution.y;
134 Объявляет — int SliceIndex = LinearIndex / SliceSize;
135 Объявляет — int SliceRemainder = LinearIndex - SliceIndex * SliceSize;
137 Возвращает int3( SliceRemainder % TopLevelGridResolution.x, SliceRemainder / TopLevelGridResolution.x, SliceIndex )
```

<a id="sym-922324"></a>

## GetBottomLevelIndex

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 144 · function

```
uint GetBottomLevelIndex(FTopLevelGridData TopLevelGridData)
```

AST · строки 144–148

```
147 Возвращает TopLevelGridData.PackedData[0] >> 3
```

<a id="sym-922325"></a>

## SetBottomLevelIndex

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 150 · function

```
void SetBottomLevelIndex(inout FTopLevelGridData TopLevelGridData,uint BottomLevelIndex)
```

AST · строки 150–155

```
152 Объявляет — uint Index = BottomLevelIndex;
153 Объявляет — uint ResolutionExponent = TopLevelGridData.PackedData[0] & 0x7;
154 Записывает в TopLevelGridData.PackedData[0] значение (Index << 3) | ResolutionExponent
```

<a id="sym-922326"></a>

## IsBottomLevelAllocated

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 157 · function

```
bool IsBottomLevelAllocated(FTopLevelGridData TopLevelGridData)
```

AST · строки 157–160

```
159 Возвращает GetBottomLevelIndex(TopLevelGridData) != EMPTY_VOXEL_INDEX
```

<a id="sym-922327"></a>

## IsBottomLevelEmpty

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 162 · function

```
bool IsBottomLevelEmpty(FTopLevelGridData TopLevelGridData)
```

AST · строки 162–166

```
164 Объявляет — uint ResolutionExponent = TopLevelGridData.PackedData[0] & 0x7;
165 Возвращает (ResolutionExponent == 0u)
```

<a id="sym-922328"></a>

## GetBottomLevelVoxelResolution

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 168 · function

```
int3 GetBottomLevelVoxelResolution(FTopLevelGridData TopLevelGridData)
```

AST · строки 168–174

```
170 Объявляет — uint ResolutionExponent = TopLevelGridData.PackedData[0] & 0x7;
171 Объявляет — int3 Resolution = ResolutionExponent;
173 Возвращает Resolution
```

<a id="sym-922329"></a>

## SetBottomLevelVoxelResolution

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 176 · function

```
void SetBottomLevelVoxelResolution(inout FTopLevelGridData TopLevelGridData,int3 BottomLevelVoxelResolution)
```

AST · строки 176–181

```
178 Объявляет — uint Index = GetBottomLevelIndex(TopLevelGridData);
179 Объявляет — uint ResolutionExponent = BottomLevelVoxelResolution.x & 0x7;
180 Записывает в TopLevelGridData.PackedData[0] значение (Index << 3) | ResolutionExponent
```

<a id="sym-922330"></a>

## GetVoxelSize

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 183 · function

```
float GetVoxelSize(FTopLevelGridData TopLevelGridData)
```

Возвращает результат asfloat с аргументами TopLevelGridData.PackedData[0]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает asfloat(TopLevelGridData.PackedData[0])
```

<a id="sym-922331"></a>

## SetVoxelSize

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 188 · function

```
void SetVoxelSize(inout FTopLevelGridData TopLevelGridData,float VoxelSize)
```

AST · строки 188–191

```
190 Записывает в TopLevelGridData.PackedData[0] значение asint(VoxelSize)
```

<a id="sym-922332"></a>

## GetExtinction

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 194 · function

```
float3 GetExtinction(FTopLevelGridData TopLevelGridData,StructuredBuffer<FScalarGridData> ExtinctionGridBuffer)
```

AST · строки 194–198

```
196 Объявляет — float3 Extinction = GetExtinction(ExtinctionGridBuffer[GetBottomLevelIndex(TopLevelGridData)]);
197 Возвращает Extinction
```

<a id="sym-922333"></a>

## GetExtinction

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 200 · function

```
float3 GetExtinction(FTopLevelGridData TopLevelGridData,StructuredBuffer<FTopLevelGridData> IndirectionGridBuffer,StructuredBuffer<FScalarGridData> ExtinctionGridBuffer)
```

AST · строки 200–206

```
202 Объявляет — uint IndirectionIndex = GetBottomLevelIndex(TopLevelGridData);
203 Объявляет — uint BottomLevelIndex = GetBottomLevelIndex(IndirectionGridBuffer[IndirectionIndex]);
204 Объявляет — float3 Extinction = GetExtinction(ExtinctionGridBuffer[BottomLevelIndex]);
205 Возвращает Extinction
```

<a id="sym-922334"></a>

## GetEmission

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 208 · function

```
float3 GetEmission(FTopLevelGridData TopLevelGridData,StructuredBuffer<FVectorGridData> EmissionGridBuffer)
```

AST · строки 208–212

```
210 Объявляет — float3 Emission = GetEmission(EmissionGridBuffer[GetBottomLevelIndex(TopLevelGridData)]);
211 Возвращает Emission
```

<a id="sym-922335"></a>

## GetEmission

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 214 · function

```
float3 GetEmission(FTopLevelGridData TopLevelGridData,StructuredBuffer<FTopLevelGridData> IndirectionGridBuffer,StructuredBuffer<FVectorGridData> EmissionGridBuffer)
```

AST · строки 214–220

```
216 Объявляет — uint IndirectionIndex = GetBottomLevelIndex(TopLevelGridData);
217 Объявляет — uint BottomLevelIndex = GetBottomLevelIndex(IndirectionGridBuffer[IndirectionIndex]);
218 Объявляет — float3 Emission = GetEmission(EmissionGridBuffer[BottomLevelIndex]);
219 Возвращает Emission
```

<a id="sym-922336"></a>

## GetAlbedo

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 222 · function

```
float3 GetAlbedo(FTopLevelGridData TopLevelGridData,StructuredBuffer<FVectorGridData> ScatteringGridBuffer)
```

AST · строки 222–226

```
224 Объявляет — float3 Albedo = GetAlbedo(ScatteringGridBuffer[GetBottomLevelIndex(TopLevelGridData)]);
225 Возвращает Albedo
```

<a id="sym-922337"></a>

## GetAlbedo

Shaders/Private/HeterogeneousVolumes/HeterogeneousVolumesVoxelGridUtils.ush, строка 228 · function

```
float3 GetAlbedo(FTopLevelGridData TopLevelGridData,StructuredBuffer<FTopLevelGridData> IndirectionGridBuffer,StructuredBuffer<FVectorGridData> ScatteringGridBuffer)
```

AST · строки 228–234

```
230 Объявляет — uint IndirectionIndex = GetBottomLevelIndex(TopLevelGridData);
231 Объявляет — uint BottomLevelIndex = GetBottomLevelIndex(IndirectionGridBuffer[IndirectionIndex]);
232 Объявляет — float3 Albedo = GetAlbedo(ScatteringGridBuffer[BottomLevelIndex]);
233 Возвращает Albedo
```

<a id="sym-922338"></a>

## SCREEN_PASS_TEXTURE_VIEWPORT

Shaders/Private/Histogram.usf, строка 32 · prototype

```
SCREEN_PASS_TEXTURE_VIEWPORT(Input)
```

[Одноимённые определения макроса](macros.md#macro-1765)

<a id="sym-922339"></a>

## PackTwoFloatsToUINT64

Shaders/Private/Histogram.usf, строка 97 · function

```
uint64_t PackTwoFloatsToUINT64(float f0,float f1)
```

AST · строки 97–102

```
99 Объявляет — uint64_t a = (uint64_t)(f0 * float( 1<<19 ));
100 Объявляет — uint64_t b = (uint64_t)(f1 * float( 1<<19 ));
101 Возвращает ( (a<<32) | b)
```

<a id="sym-922340"></a>

## SplitUpperAndLowerUINT64IntoTwoUINT64

Shaders/Private/Histogram.usf, строка 103 · function

```
void SplitUpperAndLowerUINT64IntoTwoUINT64(uint64_t v,out uint64_t l0,out uint64_t l1)
```

AST · строки 103–107

```
105 Записывает в l0 значение (v>>32)
106 Записывает в l1 значение v&0xffffffff
```

<a id="sym-922341"></a>

## PackFloatToUINT32

Shaders/Private/Histogram.usf, строка 110 · function

```
uint PackFloatToUINT32(float v)
```

AST · строки 110–113

```
112 Возвращает (uint)(v*float( 1<<19 ))
```

<a id="sym-922342"></a>

## UnpackUINT32ToFloat

Shaders/Private/Histogram.usf, строка 114 · function

```
float UnpackUINT32ToFloat(uint v)
```

AST · строки 114–118

```
116 Объявляет — float fv = (float)(v);
117 Возвращает fv * (1.0f/float(1<<19))
```

<a id="sym-922343"></a>

## Unpack2UINT32ToFloat

Shaders/Private/Histogram.usf, строка 119 · function

```
float Unpack2UINT32ToFloat(uint hi,uint low)
```

AST · строки 119–125

```
121 Объявляет — float flow = float(low) * (1.0f/float(1<<19));
123 Объявляет — float fhigh = float(hi) * float(1<<(32-19));
124 Возвращает fhigh + flow
```

<a id="sym-922344"></a>

## SingleUINT64ToFloat

Shaders/Private/Histogram.usf, строка 128 · function

```
float SingleUINT64ToFloat(uint64_t v)
```

AST · строки 128–132

```
130 Объявляет — float fv = (float)(v);
131 Возвращает fv * (1.0f/float(1<<19))
```

<a id="sym-922345"></a>

## ClearLDS

Shaders/Private/Histogram.usf, строка 137 · function

```
void ClearLDS(uint GroupThreadId)
```

AST с фрагментами · строки 137–152

```
139 Объявляет — UNROLL for (uint t = 0 ;
140 Операция — t < HISTOGRAMS_PER_THREAD
140 Фрагмент с неоднозначным синтаксисом — ++t)
142 Объявляет — uint index = GroupThreadId * HISTOGRAMS_PER_THREAD + t;
143 Если (index < HISTOGRAM_SIZE)
145   Ветка препроцессора — #if DO_64BIT_ATOMICS
146     Записывает в PerThreadGroupHistogramLDS64[index] значение 0
147     Ветка препроцессора — #else
148       Записывает в PerThreadGroupHistogramLDS32[index] значение 0
```

<a id="sym-922346"></a>

## CalculateBucketsAndWeights

Shaders/Private/Histogram.usf, строка 156 · function

```
void CalculateBucketsAndWeights(in float LuminanceVal,out float Weight0,out float Weight1,out uint Bucket0,out uint Bucket1)
```

AST · строки 156–182

```
158 Объявляет — float LogLuminance = ComputeHistogramPositionFromLuminance(LuminanceVal);
160 Объявляет — float fBucket = saturate(LogLuminance) * (HISTOGRAM_SIZE-1);
163 Записывает в Bucket0 значение (uint)(fBucket)
164 Записывает в Bucket1 значение Bucket0 + 1
166 Записывает в Bucket0 значение min(Bucket0, uint(HISTOGRAM_SIZE - 1))
167 Записывает в Bucket1 значение min(Bucket1, uint(HISTOGRAM_SIZE - 1))
170 Записывает в Weight1 значение frac(fBucket)
171 Записывает в Weight0 значение 1.0f - Weight1
177 Если (Bucket0 == 0)
179   Обновляет Weight0 операцией *= с EyeAdaptation_BlackHistogramBucketInfluence
```

<a id="sym-922347"></a>

## ScatterWeightsToLDS

Shaders/Private/Histogram.usf, строка 187 · function

```
void ScatterWeightsToLDS(uint Bucket0,uint Bucket1,float Weight0,float Weight1,float ScreenWeight,uint GroupThreadId)
```

AST с фрагментами · строки 187–226

```
189 Ветка препроцессора — #if DO_64BIT_ATOMICS
193   Объявляет — uint64_t w64 = PackTwoFloatsToUINT64(Weight0*ScreenWeight, Weight1 * ScreenWeight);
195   Вызывает InterlockedAdd(PerThreadGroupHistogramLDS64[Bucket0], w64)
196   Ветка препроцессора — #else
197     Ветка препроцессора — #if COMPILER_SUPPORTS_WAVE_VOTE
199       Объявляет — uint w;
204       Записывает в w значение PackFloatToUINT32(Weight0*ScreenWeight)
205       Объявляет — uint LaneCountPerWave = WaveGetActiveLaneIndexLast() + 1;
207       Объявляет — bool AreAllLanesTheSame = WaveActiveAllTrue((ToScalarMemory(w) == w) && (ToScalarMemory(Bucket0) == Bucket0) );
208       Вложенное определение — BRANCH
218       Операция — else
222     Вызывает InterlockedAdd(PerThreadGroupHistogramLDS32[Bucket0], PackFloatToUINT32(Weight0*ScreenWeight))
223     Вызывает InterlockedAdd(PerThreadGroupHistogramLDS32[Bucket1], PackFloatToUINT32(Weight1*ScreenWeight))
```

<a id="sym-922348"></a>

## InterlockedAddToTexture

Shaders/Private/Histogram.usf, строка 234 · function

```
void InterlockedAddToTexture(uint index,GatherType V)
```

AST · строки 234–237

```
236 Вызывает InterlockedAdd(HistogramScatter64Output[uint2(index,0)],V)
```

<a id="sym-922349"></a>

## InterlockedAddToTexture

Shaders/Private/Histogram.usf, строка 240 · function

```
void InterlockedAddToTexture(uint index,GatherType V)
```

AST с фрагментами · строки 240–249

```
242 Объявляет — uint OldV;
243 Вызывает InterlockedAdd(HistogramScatter32Output[uint2(index*2 + 0 , 0)], V, OldV)
244 Объявляет — BRANCH if (0xffffffff - V < OldV) // if 0xffffffff < OldV + V then it overflowed
247 Вызывает InterlockedAdd(HistogramScatter32Output[uint2(index*2 + 1, 0)], 1)
```

<a id="sym-922350"></a>

## GatherWeightsFromLDSToTempTexture_Helper

Shaders/Private/Histogram.usf, строка 257 · function

```
void GatherWeightsFromLDSToTempTexture_Helper(uint GroupThreadId)
```

AST с фрагментами · строки 257–277

```
259 Объявляет — GatherType Weight0=0;
260 Объявляет — uint Bucket0 = GroupThreadId;
261 Ветка препроцессора — #if DO_64BIT_ATOMICS
263   Объявляет — GatherType Weight1=0;
264   Вызывает SplitUpperAndLowerUINT64IntoTwoUINT64(PerThreadGroupHistogramLDS64[Bucket0], Weight0,Weight1)
265   Объявляет — uint Bucket1 = min(Bucket0 + 1, uint(HISTOGRAM_SIZE - 1));
266   Объявляет — BRANCH if (GroupThreadId < THREADGROUP_SIZEX) //dont need this if wavesize is 64 is histogram size.
269   Вызывает InterlockedAddToTexture(Bucket1, Weight1)
271   Ветка препроцессора — #else
272     Записывает в Weight0 значение PerThreadGroupHistogramLDS32[Bucket0]
275 Вызывает InterlockedAddToTexture( Bucket0, Weight0 )
```

<a id="sym-922351"></a>

## GatherWeightsFromLDSToTempTexture

Shaders/Private/Histogram.usf, строка 279 · function

```
void GatherWeightsFromLDSToTempTexture(uint GroupThreadId)
```

AST с фрагментами · строки 279–291

```
281 Объявляет — UNROLL for (uint t = 0 ;
282 Операция — t < HISTOGRAMS_PER_THREAD
282 Фрагмент с неоднозначным синтаксисом — ++t)
284 Объявляет — uint index = GroupThreadId * HISTOGRAMS_PER_THREAD + t;
285 Если (index < HISTOGRAM_SIZE)
287   Вызывает GatherWeightsFromLDSToTempTexture_Helper(index)
```

<a id="sym-922352"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Histogram.usf, строка 304 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-922353"></a>

## CalculateBucketsAndWeights

Shaders/Private/Histogram.usf, строка 345 · prototype

```
CalculateBucketsAndWeights(LuminanceVal,Weight0,Weight1,Bucket0,Bucket1)
```

Вхождение вызова · строки 345–345

```
345 В теле другой функции вызывается CalculateBucketsAndWeights(LuminanceVal, Weight0, Weight1, Bucket0, Bucket1). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922354"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Histogram.usf, строка 354 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-922355"></a>

## StereoSetupPS

Shaders/Private/HitProxyPixelShader.usf, строка 35 · prototype

```
StereoSetupPS(StereoInput)
```

Вхождение вызова · строки 35–35

```
35 В теле другой функции вызывается StereoSetupPS(StereoInput). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922356"></a>

## CalcMaterialParametersEx

Shaders/Private/HitProxyPixelShader.usf, строка 43 · prototype

```
CalcMaterialParametersEx(MaterialParameters,PixelMaterialInputs,SvPosition,ScreenPosition,bIsFrontFace,TranslatedWorldPosition,PixelPositionExcludingWPO)
```

Вхождение вызова · строки 43–43

```
43 В теле другой функции вызывается CalcMaterialParametersEx(MaterialParameters, PixelMaterialInputs, SvPosition, ScreenPosition, bIsFrontFace, TranslatedWorldPosition, PixelPositionExcludingWPO). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922357"></a>

## CalcMaterialParameters

Shaders/Private/HitProxyPixelShader.usf, строка 45 · prototype

```
CalcMaterialParameters(MaterialParameters,PixelMaterialInputs,SvPosition,bIsFrontFace)
```

Вхождение вызова · строки 45–45

```
45 В теле другой функции вызывается CalcMaterialParameters(MaterialParameters, PixelMaterialInputs, SvPosition, bIsFrontFace). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922358"></a>

## ApplyPixelDepthOffsetToMaterialParameters

Shaders/Private/HitProxyPixelShader.usf, строка 49 · prototype

```
ApplyPixelDepthOffsetToMaterialParameters(MaterialParameters,PixelMaterialInputs,OutDepth)
```

Вхождение вызова · строки 49–49

```
49 В теле другой функции вызывается ApplyPixelDepthOffsetToMaterialParameters(MaterialParameters, PixelMaterialInputs, OutDepth). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922359"></a>

## GetMaterialCoverageAndClipping

Shaders/Private/HitProxyPixelShader.usf, строка 52 · prototype

```
GetMaterialCoverageAndClipping(MaterialParameters,PixelMaterialInputs)
```

Вхождение вызова · строки 52–52

```
52 В теле другой функции вызывается GetMaterialCoverageAndClipping(MaterialParameters, PixelMaterialInputs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922360"></a>

## VertexFactoryGetVertexFetchParameter

Shaders/Private/HitProxyVertexShader.usf, строка 23 · function

```
int VertexFactoryGetVertexFetchParameter(int ParameterIndex)
```

AST · строки 23–26

```
25 Возвращает 0
```

<a id="sym-922361"></a>

## PackRayInformationToGlobalRayId

Shaders/Private/HybridIndirectLighting.ush, строка 38 · function

```
uint PackRayInformationToGlobalRayId(uint2 TracingPixelCoord,uint PixelRayIndex)
```

AST · строки 38–42

```
40 Объявляет — uint GlobalRayIndex = ((TracingPixelCoord.x << 0) | (TracingPixelCoord.y << 13) | (PixelRayIndex << 26));
41 Возвращает GlobalRayIndex
```

<a id="sym-922362"></a>

## UnpackRayInformationFromGlobalRayId

Shaders/Private/HybridIndirectLighting.ush, строка 45 · function

```
void UnpackRayInformationFromGlobalRayId(uint GlobalRayIndex,out uint2 TracingPixelCoord,out uint PixelRayIndex)
```

AST · строки 45–50

```
47 Записывает в TracingPixelCoord.x значение (GlobalRayIndex >> 0) & 0x1FFF
48 Записывает в TracingPixelCoord.y значение (GlobalRayIndex >> 13) & 0x1FFF
49 Записывает в PixelRayIndex значение (GlobalRayIndex >> 26) & 0x7
```

<a id="sym-922363"></a>

## GetRayStorageCoords

Shaders/Private/HybridIndirectLighting.ush, строка 52 · function

```
uint2 GetRayStorageCoords(uint2 TracingPixelCoord,uint PixelRayIndex)
```

AST · строки 52–58

```
54 Объявляет — uint2 PixelRayVector = uint2(PixelRayIndex & PixelRayIndexAbscissMask, PixelRayIndex >> PixelRayIndexOrdinateShift);
57 Возвращает TracingPixelCoord * RayStoragePerPixelVector + PixelRayVector
```

<a id="sym-922364"></a>

## TracingPixelCoordToSceneBufferUV

Shaders/Private/HybridIndirectLighting.ush, строка 60 · function

```
float2 TracingPixelCoordToSceneBufferUV(uint2 TracingPixelCoord)
```

AST · строки 60–64

```
63 Возвращает (TracingPixelCoord * DownscaleFactor + View.ViewRectMin.xy + 0.5) * View.BufferSizeAndInvSize.zw
```

<a id="sym-922365"></a>

## GetOccupancyColor

Shaders/Private/IESAtlas.usf, строка 110 · function

```
FFontColor GetOccupancyColor(float In)
```

AST · строки 110–114

```
112 Объявляет — float3 Color = lerp(float3(0, 1, 0), float3(1, 0, 0), saturate(In));
113 Возвращает InitFontColor(Color)
```

<a id="sym-922366"></a>

## IsInSlot

Shaders/Private/IESAtlas.usf, строка 116 · function

```
bool IsInSlot(float2 Coord,float2 MinRect,float2 MaxRect)
```

AST · строки 116–119

```
118 Возвращает all(Coord >= MinRect) && all(Coord <= MaxRect)
```

<a id="sym-922367"></a>

## IsOnBorder

Shaders/Private/IESAtlas.usf, строка 121 · function

```
bool IsOnBorder(float2 Coord,float2 MinRect,float2 MaxRect,float BorderSize)
```

AST · строки 121–126

```
123 Объявляет — const bool bIsWithin = IsInSlot(Coord, MinRect, MaxRect);
124 Объявляет — const bool bIsOnBorder = any(Coord - MinRect <= BorderSize) || any(MaxRect - Coord <= BorderSize);
125 Возвращает bIsWithin && bIsOnBorder
```

<a id="sym-922368"></a>

## Newline

Shaders/Private/IESAtlas.usf, строка 140 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 140–140

```
140 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922369"></a>

## Newline

Shaders/Private/IESAtlas.usf, строка 146 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 146–146

```
146 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922370"></a>

## Newline

Shaders/Private/IESAtlas.usf, строка 153 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 153–153

```
153 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922371"></a>

## Print

Shaders/Private/IESAtlas.usf, строка 156 · prototype

```
Print(Context,ValidSlotCount,FontOrange)
```

Вхождение вызова · строки 156–156

```
156 В теле другой функции вызывается Print(Context, ValidSlotCount, FontOrange). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922372"></a>

## Newline

Shaders/Private/IESAtlas.usf, строка 157 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 157–157

```
157 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922373"></a>

## Newline

Shaders/Private/IESAtlas.usf, строка 168 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 168–168

```
168 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922374"></a>

## Newline

Shaders/Private/IESAtlas.usf, строка 180 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 180–180

```
180 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922375"></a>

## Newline

Shaders/Private/IESAtlas.usf, строка 185 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 185–185

```
185 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922376"></a>

## ComputeLightProfileMultiplier

Shaders/Private/IESLightProfilesCommon.ush, строка 28 · function

```
float ComputeLightProfileMultiplier(float3 WorldPosition,float3 LightPosition,float3 LightDirection,float3 LightTangent,float InIESAtlasIndex)
```

AST с фрагментами · строки 28–63

```
30 Объявляет — float Out = 1.0f;
31 Ветка препроцессора — #if USE_IES_PROFILE && !VISUALIZE_LIGHT_CULLING
33   Ветка препроцессора — #if !defined(USE_IES_STANDALONE_TEXTURE) || !USE_IES_STANDALONE_TEXTURE
34     Если (InIESAtlasIndex >= 0)
34       Операция — 
37   Объявляет — float3 LightBitangent = normalize( cross( LightTangent, LightDirection ) );
39   Объявляет — float4x4 LightTransform = float4x4( float4(LightDirection.xyz, 0), float4(LightBitangent.xyz, 0), float4(LightTangent.xyz, 0), float4(0, 0, 0, 1) );
40   Объявляет — float4x4 InvLightTransform = transpose(LightTransform);
42   Объявляет — float3 ToLight = normalize(LightPosition - WorldPosition);
43   Объявляет — float3 LocalToLight = mul(float4(ToLight.xyz, 0), InvLightTransform).xyz;
46   Объявляет — float DotProd = dot(ToLight, LightDirection);
48   Объявляет — float Angle = asin(DotProd);
50   Объявляет — float NormAngle = Angle / PI + 0.5f;
52   Объявляет — float TangentAngle = atan2( -LocalToLight.z, -LocalToLight.y );
53   Объявляет — float NormTangentAngle = TangentAngle / (PI * 2.f) + 0.5f;
55   Ветка препроцессора — #if defined(USE_IES_STANDALONE_TEXTURE) && USE_IES_STANDALONE_TEXTURE == 1
56     Записывает в Out значение Texture2DSampleLevel(IESTexture, IESTextureSampler, float2(NormAngle, NormTangentAngle), 0).r
57     Ветка препроцессора — #else
58       Записывает в Out значение View.IESAtlasTexture.SampleLevel(IESAtlasSampler, float3(NormAngle, NormTangentAngle, InIESAtlasIndex), 0)
62 Возвращает Out
```

<a id="sym-922377"></a>

## WriteDataUBO

Shaders/Private/InstanceCulling/BuildInstanceDrawCommands.usf, строка 80 · function

```
void WriteDataUBO(RWStructuredBuffer<float4> Output,uint Offset,uint InstanceId,FPrimitiveSceneData PrimitiveData,FInstanceSceneData InstanceData,uint MeshLODIndex)
```

AST · строки 80–87

```
82 Ветка препроцессора — #if SINGLE_INSTANCE_MODE
83   Вызывает WritePrimitiveDataUBO(Output, Offset, PrimitiveData, MeshLODIndex)
84   Ветка препроцессора — #else
85     Вызывает WriteInstanceDataUBO(Output, Offset, InstanceId, InstanceData)
```

<a id="sym-922378"></a>

## WriteInstance

Shaders/Private/InstanceCulling/BuildInstanceDrawCommands.usf, строка 90 · function

```
void WriteInstance(uint Offset,uint InstanceId,FPrimitiveSceneData PrimitiveData,FInstanceSceneData InstanceData,uint ViewIdIndex,uint CullingFlags,uint MeshLODIndex)
```

AST · строки 90–101

```
92 Вызывает checkSlow(InstanceId < GetSceneData().MaxAllocatedInstanceId)
94 Ветка препроцессора — #if PLATFORM_USES_PRIMITIVE_UBO
95   Вызывает WriteDataUBO(InstanceIdsBufferOutMobile, Offset, InstanceId, PrimitiveData, InstanceData, MeshLODIndex)
96   Ветка препроцессора — #else
97     Объявляет — uint PackedId = PackInstanceCullingOutput(InstanceId, ViewIdIndex, CullingFlags);
98     Вызывает checkStructuredBufferAccessSlow(InstanceIdsBufferOut, Offset)
99     Записывает в InstanceIdsBufferOut[Offset] значение PackedId
```

<a id="sym-922379"></a>

## WriteInstanceForCompaction

Shaders/Private/InstanceCulling/BuildInstanceDrawCommands.usf, строка 103 · function

```
void WriteInstanceForCompaction(uint Offset,bool bVisible,uint InstanceId,FInstanceSceneData InstanceData,uint ViewIdIndex,uint CullingFlags)
```

AST · строки 103–110

```
105 Вызывает checkSlow(InstanceId < GetSceneData().MaxAllocatedInstanceId)
107 Объявляет — uint PackedId = bVisible ? PackInstanceCullingOutput(InstanceId, ViewIdIndex, CullingFlags) : 0xFFFFFFFFU;
108 Вызывает checkStructuredBufferAccessSlow(CompactInstanceIdsBufferOut, Offset)
109 Записывает в CompactInstanceIdsBufferOut[Offset] значение PackedId
```

<a id="sym-922380"></a>

## RoundUpF16

Shaders/Private/InstanceCulling/BuildInstanceDrawCommands.usf, строка 112 · function

```
float RoundUpF16(float DeviceZ)
```

AST · строки 112–115

```
114 Возвращает f16tof32(f32tof16(DeviceZ) + 1)
```

<a id="sym-922381"></a>

## IsInstanceVisible

Shaders/Private/InstanceCulling/BuildInstanceDrawCommands.usf, строка 117 · function

```
bool IsInstanceVisible(FPrimitiveSceneData PrimitiveData,FInstanceSceneData InstanceData,uint InstanceId,uint ViewIdIndex,bool bAllowOcclusionCulling,bool bDrawOnlySelected,FDrawCommandDesc DrawCommandDesc,inout uint CullingFlags)
```

AST с фрагментами · строки 117–235

```
119 Записывает в CullingFlags значение INSTANCE_CULLING_FLAGS_DEFAULT
121 Ветка препроцессора — #if CULL_INSTANCES
123   Если (!InstanceData.ValidInstance)
125     Возвращает false
128   Ветка препроцессора — #if USE_EDITOR_SHADERS
129     Объявляет — bool bHasPerInstanceEditorData = (InstanceData.Flags & INSTANCE_SCENE_DATA_FLAG_HAS_EDITOR_DATA) != 0u;
130     Если (bDrawOnlySelected && bHasPerInstanceEditorData && !InstanceData.EditorData.bIsSelected)
132       Возвращает false
138   Если (dot(InstanceData.LocalBoundsExtent, InstanceData.LocalBoundsExtent) <= 0.0f)
140     Возвращает true
142   Ветка препроцессора — #elif ALLOW_WPO_DISABLE
144     Если ((PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_WPO_DISABLE_DISTANCE) == 0)
146       Возвращает true
150 Ветка препроцессора — #if CULL_INSTANCES || ALLOW_WPO_DISABLE
152   Вызывает checkStructuredBufferAccessSlow(ViewIds, ViewIdIndex)
154   Объявляет — float3 LocalBoundsCenter = InstanceData.LocalBoundsCenter;
155   Объявляет — float3 LocalBoundsExtent = InstanceData.LocalBoundsExtent;
156   Вызывает LoadDynamicMeshBounds(DrawCommandDesc.DynamicMeshBoundsIndex, LocalBoundsCenter, LocalBoundsExtent)
158   Объявляет — uint ViewDataIndex = ViewIds[ViewIdIndex];
160   Если (ViewDataIndex < NumCullingViews)
162     Объявляет — FNaniteView NaniteView = GetNaniteView(ViewDataIndex);
163     Объявляет — FInstanceDynamicData DynamicData = CalculateInstanceDynamicData(NaniteView, InstanceData, true);
165     Объявляет — FBoxCull Cull;
166     Вызывает Cull.Init( NaniteView, LocalBoundsCenter, LocalBoundsExtent, InstanceData.NonUniformScale, DynamicData.LocalToTranslatedWorld, DynamicData.PrevLocalToTranslatedWorld )
174     Ветка препроцессора — #if !CULL_INSTANCES
175       Записывает в Cull.bDistanceCull значение false
176       Записывает в Cull.bSkipDrawDistance значение true
177       Записывает в Cull.bSkipCullGlobalClipPlane значение true
180     Ветка препроцессора — #if ALLOW_WPO_DISABLE
181       Обновляет Cull.bSkipWPODisableDistance операцией |= с DrawCommandDesc.bMaterialAlwaysEvaluatesWorldPositionOffset
182       Ветка препроцессора — #else
183         Записывает в Cull.bSkipWPODisableDistance значение true
186     Вызывает Cull.Distance( PrimitiveData )
187     Если (!Cull.bEnableWPO)
189       Обновляет CullingFlags операцией &= с ~INSTANCE_CULLING_FLAG_EVALUATE_WPO
192     Ветка препроцессора — #if CULL_INSTANCES
193       Вызывает Cull.ScreenSize(DrawCommandDesc.MinScreenSize, DrawCommandDesc.MaxScreenSize)
195       Вызывает Cull.GlobalClipPlane()
197       Объявляет — BRANCH if( Cull.bIsVisible )
200       Вызывает Cull.Frustum()
203       Ветка препроцессора — #if OCCLUSION_CULL_INSTANCES
204         Объявляет — BRANCH if (Cull.bIsVisible && bAllowOcclusionCulling)
207         Объявляет — const bool bPrevIsOrtho = IsOrthoProjection(NaniteView.PrevViewToClip);
208         Объявляет — FFrustumCullData PrevCull = BoxCullFrustum(LocalBoundsCenter, LocalBoundsExtent, DynamicData.PrevLocalToTranslatedWorld, NaniteView.PrevTranslatedWorldToClip, NaniteView.PrevViewToClip, bPrevIsOrtho, Cull.bNearClip, true);
209         Объявляет — BRANCH if (PrevCull.bIsVisible && !PrevCull.bCrossesNearPlane)
212         Объявляет — FScreenRect PrevRect = GetScreenRect( NaniteView.HZBTestViewRect, PrevCull, 4 );
214         Записывает в PrevRect.Depth значение RoundUpF16(PrevRect.Depth)
215         Записывает в Cull.bIsVisible значение IsVisibleHZB( PrevRect, true )
218         Объявляет — BRANCH if (NaniteView.InstanceOcclusionQueryMask && Cull.bIsVisible)
221         Если ((InstanceOcclusionQueryBuffer[InstanceId] & NaniteView.InstanceOcclusionQueryMask) == 0)
223           Записывает в Cull.bIsVisible значение false
230     Возвращает Cull.bIsVisible
234 Возвращает true
```

<a id="sym-922382"></a>

## InterlockedAdd

Shaders/Private/InstanceCulling/BuildInstanceDrawCommands.usf, строка 363 · prototype

```
InterlockedAdd(CompactionBlockCounts[CompactionData.BlockOffset+BlockIndex],NumVisibleInstances)
```

Вхождение вызова · строки 363–363

```
363 В теле другой функции вызывается InterlockedAdd(CompactionBlockCounts[CompactionData.BlockOffset + BlockIndex], NumVisibleInstances). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922383"></a>

## GetCompactionBlockCount

Shaders/Private/InstanceCulling/InstanceCompactionCommon.ush, строка 10 · function

```
uint GetCompactionBlockCount(uint NumInstances)
```

AST · строки 10–13

```
12 Возвращает ((NumInstances - 1U) / COMPACTION_BLOCK_NUM_INSTANCES) + 1U
```

<a id="sym-922384"></a>

## GetCompactionBlockIndexFromInstanceIndex

Shaders/Private/InstanceCulling/InstanceCompactionCommon.ush, строка 16 · function

```
uint GetCompactionBlockIndexFromInstanceIndex(uint InstanceIndex)
```

AST · строки 16–19

```
18 Возвращает InstanceIndex / COMPACTION_BLOCK_NUM_INSTANCES
```

<a id="sym-922385"></a>

## UnpackDrawCommandCompactionData

Shaders/Private/InstanceCulling/InstanceCompactionCommon.ush, строка 46 · function

```
FDrawCommandCompactionData UnpackDrawCommandCompactionData(FPackedDrawCommandCompactionData Data)
```

AST · строки 46–57

```
48 Объявляет — FDrawCommandCompactionData Output;
49 Записывает в Output.NumViews значение Data.NumInstances_NumViews & 0xFFU
50 Записывает в Output.NumInstances значение Data.NumInstances_NumViews >> 8
51 Записывает в Output.BlockOffset значение Data.BlockOffset
52 Записывает в Output.IndirectArgIndex значение Data.IndirectArgIndex
53 Записывает в Output.SrcInstanceIdOffset значение Data.SrcInstanceIdOffset
54 Записывает в Output.DestInstanceIdOffset значение Data.DestInstanceIdOffset
56 Возвращает Output
```

<a id="sym-922386"></a>

## UnpackDrawCommandDesc

Shaders/Private/InstanceCulling/InstanceCullingCommon.ush, строка 26 · function

```
FDrawCommandDesc UnpackDrawCommandDesc(uint2 PackedData)
```

AST · строки 26–36

```
28 Объявляет — FDrawCommandDesc Desc;
29 Записывает в Desc.bMaterialUsesWorldPositionOffset значение (PackedData.x & 1U) != 0
30 Записывает в Desc.bMaterialAlwaysEvaluatesWorldPositionOffset значение ((PackedData.x >> 1U) & 1U) != 0
31 Записывает в Desc.MeshLODIndex значение (PackedData.x >> 2U) & 0xFU
32 Записывает в Desc.MinScreenSize значение (float)((PackedData.x >> 6U) & 0x1FFFU) / (float)(1 << 10)
33 Записывает в Desc.MaxScreenSize значение (float)((PackedData.x >> 19U) & 0x1FFFU) / (float)(1 << 10)
34 Записывает в Desc.DynamicMeshBoundsIndex значение int(PackedData.y)
35 Возвращает Desc
```

<a id="sym-922387"></a>

## GetItemDataOffset

Shaders/Private/InstanceCulling/InstanceCullingCommon.ush, строка 72 · function

```
uint GetItemDataOffset(FContextBatchInfo BatchInfo,uint BatchProcessingMode)
```

AST · строки 72–79

```
74 Ветка препроцессора — #if BATCH_PROCESSING_MODE_NUM > 2
75   Операция — #error Make sure FContextBatchInfo::ItemDataOffset is up to date with BATCH_PROCESSING_MODE_NUM
76   Ветка препроцессора — #else
77     Возвращает (BatchProcessingMode == 0U) ? BatchInfo.ItemDataOffset0 : BatchInfo.ItemDataOffset1
```

<a id="sym-922388"></a>

## LoadBatchInfo

Shaders/Private/InstanceCulling/InstanceCullingCommon.ush, строка 84 · function

```
FContextBatchInfo LoadBatchInfo(uint GroupIndex)
```

AST · строки 84–101

```
86 Объявляет — FContextBatchInfoPacked ContextBatchInfoPacked = BatchInfos[BatchInds[GroupIndex]];
87 Объявляет — FContextBatchInfo ContextBatchInfo;
88 Записывает в ContextBatchInfo.IndirectArgOffset значение ContextBatchInfoPacked.IndirectArgOffset
89 Записывает в ContextBatchInfo.InstanceDataWriteOffset значение ContextBatchInfoPacked.InstanceDataWriteOffset
90 Записывает в ContextBatchInfo.PayloadOffset значение ContextBatchInfoPacked.PayloadOffset
91 Записывает в ContextBatchInfo.CompactionDataOffset значение ContextBatchInfoPacked.CompactionDataOffset
92 Записывает в ContextBatchInfo.ViewIdsOffset значение ContextBatchInfoPacked.ViewIdsOffset
93 Записывает в ContextBatchInfo.NumViewIds значение ContextBatchInfoPacked.NumViewIds_Flags >> INSTANCE_CULLING_FLAGS_BITS
94 Записывает в ContextBatchInfo.bAllowOcclusionCulling значение (ContextBatchInfoPacked.NumViewIds_Flags & INSTANCE_CULLING_FLAGS_ALLOW_OCCLUSION_CULLING) != 0u
95 Записывает в ContextBatchInfo.bDrawOnlySelected значение (ContextBatchInfoPacked.NumViewIds_Flags & INSTANCE_CULLING_FLAGS_DRAW_ONLY_SELECTED) != 0u
96 Записывает в ContextBatchInfo.DynamicInstanceIdOffset значение ContextBatchInfoPacked.DynamicInstanceIdOffset
97 Записывает в ContextBatchInfo.DynamicInstanceIdMax значение ContextBatchInfoPacked.DynamicInstanceIdMax
98 Записывает в ContextBatchInfo.ItemDataOffset0 значение ContextBatchInfoPacked.ItemDataOffset0
99 Записывает в ContextBatchInfo.ItemDataOffset1 значение ContextBatchInfoPacked.ItemDataOffset1
100 Возвращает ContextBatchInfo
```

<a id="sym-922389"></a>

## IsExtendedInstanceCullingPayload

Shaders/Private/InstanceCulling/InstanceCullingCommon.ush, строка 126 · function

```
bool IsExtendedInstanceCullingPayload(uint WorkItemPayload)
```

AST · строки 126–129

```
128 Возвращает (WorkItemPayload & INSTANCE_CULLING_PRESERVE_INSTANCE_ORDER_BIT_MASK) != 0U
```

<a id="sym-922390"></a>

## IsDynamicInstanceDataOffset

Shaders/Private/InstanceCulling/InstanceCullingCommon.ush, строка 131 · function

```
bool IsDynamicInstanceDataOffset(uint WorkItemPayload)
```

AST · строки 131–134

```
133 Возвращает (WorkItemPayload & INSTANCE_CULLING_DYNAMIC_INSTANCE_DATA_OFFSET_BIT_MASK) != 0U
```

<a id="sym-922391"></a>

## UnpackInstanceCullingPayload

Shaders/Private/InstanceCulling/InstanceCullingCommon.ush, строка 136 · function

```
FInstanceCullingPayload UnpackInstanceCullingPayload(FPackedInstanceCullingPayload Payload)
```

AST · строки 136–146

```
138 Объявляет — FInstanceCullingPayload Output;
139 Записывает в Output.bDynamicInstanceDataOffset значение (Payload.bDynamicInstanceDataOffset_IndirectArgIndex >> 31U) != 0U
140 Записывает в Output.IndirectArgIndex значение Payload.bDynamicInstanceDataOffset_IndirectArgIndex & 0x7FFFFFFFU
141 Записывает в Output.InstanceDataOffset значение Payload.InstanceDataOffset
142 Записывает в Output.RunInstanceOffset значение Payload.RunInstanceOffset
143 Записывает в Output.CompactionDataIndex значение Payload.CompactionDataIndex
145 Возвращает Output
```

<a id="sym-922392"></a>

## LoadInstanceCullingPayload

Shaders/Private/InstanceCulling/InstanceCullingCommon.ush, строка 158 · function

```
FInstanceCullingPayload LoadInstanceCullingPayload(uint WorkItemPayload,FContextBatchInfo BatchInfo)
```

AST · строки 158–184

```
160 Объявляет — FInstanceCullingPayload Output;
162 Записывает в Output.bDynamicInstanceDataOffset значение IsDynamicInstanceDataOffset(WorkItemPayload)
164 Ветка препроцессора — #if ENABLE_EXTENDED_INSTANCE_CULLING_PAYLOADS
165   Вложенное определение — BRANCH
173   Ветка препроцессора — #else
175     Вызывает checkSlow(!IsExtendedInstanceCullingPayload(WorkItemPayload))
178 Записывает в Output.IndirectArgIndex значение BatchInfo.IndirectArgOffset + (WorkItemPayload >> INSTANCE_CULLING_PAYLOAD_NUM_COMMON_BITS)
179 Записывает в Output.InstanceDataOffset значение 0xFFFFFFFFU
180 Записывает в Output.RunInstanceOffset значение 0xFFFFFFFFU
181 Записывает в Output.CompactionDataIndex значение 0xFFFFFFFFU
183 Возвращает Output
```

<a id="sym-922393"></a>

## UnpackBatch

Shaders/Private/InstanceCulling/InstanceCullingLoadBalancer.ush, строка 46 · function

```
FInstanceBatch UnpackBatch(FPackedInstanceBatch PackedBatch,uint ItemDataOffset)
```

AST · строки 46–53

```
48 Объявляет — FInstanceBatch Result;
49 Записывает в Result.FirstItem значение ItemDataOffset + (PackedBatch.FirstItem_NumItems >> NUM_INSTANCES_ITEM_BITS)
50 Записывает в Result.NumItems значение PackedBatch.FirstItem_NumItems & NUM_INSTANCES_ITEM_MASK
52 Возвращает Result
```

<a id="sym-922394"></a>

## UnpackItem

Shaders/Private/InstanceCulling/InstanceCullingLoadBalancer.ush, строка 63 · function

```
FInstanceBatchItem UnpackItem(FPackedInstanceBatchItem PackedItem)
```

AST · строки 63–73

```
65 Объявляет — FInstanceBatchItem Result;
67 Записывает в Result.InstanceDataOffset значение PackedItem.InstanceDataOffset_NumInstances >> NUM_INSTANCES_ITEM_BITS
68 Записывает в Result.NumInstances значение PackedItem.InstanceDataOffset_NumInstances & NUM_INSTANCES_ITEM_MASK
69 Записывает в Result.Payload значение PackedItem.Payload_BatchPrefixOffset >> PREFIX_BITS
70 Записывает в Result.BatchPrefixOffset значение PackedItem.Payload_BatchPrefixOffset & PREFIX_BIT_MASK
72 Возвращает Result
```

<a id="sym-922395"></a>

## PrefixMaxStep

Shaders/Private/InstanceCulling/InstanceCullingLoadBalancer.ush, строка 84 · function

```
void PrefixMaxStep(uint ElementIndex,uint StepSize,inout uint CurrentValue)
```

AST · строки 84–97

```
86 Если (ElementIndex >= StepSize)
88   Записывает в CurrentValue значение max(CurrentValue, ItemIndex[ElementIndex - StepSize])
90 Вызывает GroupMemoryBarrierWithGroupSync()
92 Если (ElementIndex >= StepSize)
94   Записывает в ItemIndex[ElementIndex] значение CurrentValue
96 Вызывает GroupMemoryBarrierWithGroupSync()
```

<a id="sym-922396"></a>

## PrefixMaxLastStep

Shaders/Private/InstanceCulling/InstanceCullingLoadBalancer.ush, строка 99 · function

```
uint PrefixMaxLastStep(uint ElementIndex,inout uint CurrentValue)
```

AST · строки 99–113

```
101 Вызывает GroupMemoryBarrierWithGroupSync()
103 Объявляет — uint StepSize = NUM_THREADS_PER_GROUP / 2U;
105 Если (ElementIndex >= StepSize)
107   Объявляет — uint NewValue = max(CurrentValue, ItemIndex[ElementIndex - StepSize]);
108   Записывает в CurrentValue значение NewValue
112 Возвращает CurrentValue
```

<a id="sym-922397"></a>

## PrefixMax

Shaders/Private/InstanceCulling/InstanceCullingLoadBalancer.ush, строка 115 · function

```
uint PrefixMax(uint ElementIndex)
```

AST · строки 115–145

```
117 Вызывает GroupMemoryBarrierWithGroupSync()
119 Объявляет — uint CurrentValue = ItemIndex[ElementIndex];
120 Вызывает GroupMemoryBarrierWithGroupSync()
127 Вызывает PrefixMaxStep(ElementIndex, 1U, CurrentValue)
128 Вызывает PrefixMaxStep(ElementIndex, 2U, CurrentValue)
129 Вызывает PrefixMaxStep(ElementIndex, 4U, CurrentValue)
130 Вызывает PrefixMaxStep(ElementIndex, 8U, CurrentValue)
131 Ветка препроцессора — #if NUM_THREADS_PER_GROUP > 32u
132   Вызывает PrefixMaxStep(ElementIndex, 16U, CurrentValue)
134 Ветка препроцессора — #if NUM_THREADS_PER_GROUP > 64u
135   Вызывает PrefixMaxStep(ElementIndex, 32U, CurrentValue)
137 Ветка препроцессора — #if NUM_THREADS_PER_GROUP > 128u
138   Вызывает PrefixMaxStep(ElementIndex, 64U, CurrentValue)
140 Ветка препроцессора — #if NUM_THREADS_PER_GROUP > 256u
141   Вызывает PrefixMaxStep(ElementIndex, 128U, CurrentValue)
144 Возвращает PrefixMaxLastStep(ElementIndex, CurrentValue)
```

<a id="sym-922398"></a>

## InstanceCullingLoadBalancer_Setup

Shaders/Private/InstanceCulling/InstanceCullingLoadBalancer.ush, строка 164 · function

```
FInstanceWorkSetup InstanceCullingLoadBalancer_Setup(uint3 GroupId,uint GroupThreadIndex,uint ItemDataOffset,bool bSupportMultipleBatches=false)
```

AST · строки 164–260

```
166 Объявляет — FInstanceWorkSetup Setup = (FInstanceWorkSetup)0;
168 Объявляет — uint BatchIndex = GetUnWrappedDispatchGroupId(GroupId);
170 Если (bSupportMultipleBatches)
172   Записывает в Setup.GroupIndexPerBatch значение BatchIndex % NumGroupsPerBatch
173   Записывает в BatchIndex значение BatchIndex / NumGroupsPerBatch
176 Если (BatchIndex >= NumBatches)
178   Возвращает Setup
182 Объявляет — FInstanceBatch GroupBatch = UnpackBatch(BatchBuffer[BatchIndex], ItemDataOffset);
184 Ветка препроцессора — #if LOAD_BALANCER_SINGLE_INSTANCE_MODE
186   Если (GroupBatch.NumItems > GroupThreadIndex)
188     Записывает в Setup.Item значение UnpackItem(ItemBuffer[GroupBatch.FirstItem + GroupThreadIndex])
189     Записывает в Setup.bValid значение true
191   Ветка препроцессора — #else
194     Если (GroupBatch.NumItems == NUM_THREADS_PER_GROUP)
196       Вызывает checkSlow(UnpackItem(ItemBuffer[GroupBatch.FirstItem + GroupThreadIndex]).BatchPrefixOffset == GroupThreadIndex)
198       Записывает в Setup.Item значение UnpackItem(ItemBuffer[GroupBatch.FirstItem + GroupThreadIndex])
199       Записывает в Setup.bValid значение true
201       Возвращает Setup
205     Ветка препроцессора — #if USE_WAVE_BIT_PREFIX_WORK_DISTRIBUTION
206       Записывает в WorkBoundary[GroupThreadIndex] значение 0
207       Ветка препроцессора — #else
208         Записывает в ItemIndex[GroupThreadIndex] значение 0U
211     Вызывает GroupMemoryBarrierWithGroupSync()
213     Если (GroupThreadIndex < GroupBatch.NumItems)
215       Объявляет — FInstanceBatchItem WorkItem = UnpackItem(ItemBuffer[GroupBatch.FirstItem + GroupThreadIndex]);
216       Ветка препроцессора — #if USE_WAVE_BIT_PREFIX_WORK_DISTRIBUTION
218         Записывает в WorkBoundary[(WorkItem.BatchPrefixOffset + WorkItem.NumInstances) - 1U] значение 1
219         Ветка препроцессора — #else
220           Записывает в ItemIndex[WorkItem.BatchPrefixOffset] значение GroupThreadIndex
222       Записывает в Items[GroupThreadIndex] значение WorkItem
224     Вызывает GroupMemoryBarrierWithGroupSync()
225     Объявляет — uint WorkItemIndex = 0U;
226     Если (GroupBatch.NumItems < 4U)
229       Цикл — for (int Index = int(GroupBatch.NumItems) - 1; Index >= 0; --Index)
232         Объявляет — FInstanceBatchItem WorkItem = Items[Index];
233         Если (GroupThreadIndex >= WorkItem.BatchPrefixOffset)
235           Записывает в WorkItemIndex значение uint(Index)
236           Выходит из ближайшего цикла или switch — break;
240     Иначе
242       Ветка препроцессора — #if USE_WAVE_BIT_PREFIX_WORK_DISTRIBUTION
244         Объявляет — bool bIsBoundary = WorkBoundary[GroupThreadIndex];
245         Записывает в WorkItemIndex значение WavePrefixCountBits(bIsBoundary)
246         Ветка препроцессора — #else
248           Записывает в WorkItemIndex значение PrefixMax(GroupThreadIndex)
252     Записывает в Setup.WorkItemIndex значение WorkItemIndex
253     Записывает в Setup.Item значение Items[WorkItemIndex]
255     Записывает в Setup.LocalItemIndex значение int(GroupThreadIndex - Setup.Item.BatchPrefixOffset)
256     Записывает в Setup.bValid значение Setup.LocalItemIndex >= 0 && Setup.LocalItemIndex < int(Setup.Item.NumInstances)
259 Возвращает Setup
```

<a id="sym-922399"></a>

## InstanceCullingLoadBalancer_GetNumBatches

Shaders/Private/InstanceCulling/InstanceCullingLoadBalancer.ush, строка 263 · function

```
uint InstanceCullingLoadBalancer_GetNumBatches()
```

AST · строки 263–266

```
265 Возвращает NumBatches
```

<a id="sym-922400"></a>

## GetInstanceDataAndVisibility

Shaders/Private/InstanceCulling/InstanceCullingOcclusionQuery.usf, строка 47 · function

```
EInstanceVisibilityStatus GetInstanceDataAndVisibility(uint InstanceId,out FInstanceSceneData OutInstanceData)
```

AST · строки 47–123

```
49 Объявляет — const FInstanceSceneData InstanceData = GetInstanceSceneData(InstanceId);
51 Записывает в OutInstanceData значение InstanceData
53 Если (!InstanceData.ValidInstance)
55   Возвращает IVS_Hidden
58 Объявляет — const FPrimitiveSceneData PrimitiveData = GetPrimitiveData(InstanceData.PrimitiveId);
60 Если ((PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_INSTANCE_CULLING_OCCLUSION_QUERIES) == 0u)
63   Возвращает IVS_Incompatible
66 Объявляет — float3 BoxOrigin = InstanceData.LocalBoundsCenter;
67 Объявляет — float3 BoxExtent = InstanceData.LocalBoundsExtent + OcclusionSlop;
69 Объявляет — const bool bIsOrtho = IsOrthoProjection(ResolvedView.ViewToClip);
71 Объявляет — float4x4 LocalToTranslatedWorld = DFMultiplyAffineTranslationDemote(InstanceData.LocalToWorld, ResolvedView.PreViewTranslation);
73 Объявляет — FFrustumCullData Cull = BoxCullFrustum( BoxOrigin.xyz, BoxExtent.xyz, LocalToTranslatedWorld, ResolvedView.TranslatedWorldToClip, ResolvedView.ViewToClip, bIsOrtho, true /* near clip */, false /* skip culling */ );
82 Если (Cull.bCrossesNearPlane)
85   Возвращает IVS_Visible
88 Если (!Cull.bIsVisible)
95   Возвращает IVS_Visible
98 Объявляет — int4 HZBViewRect = int4(0, 0, HZBViewSize.x, HZBViewSize.y);
99 Объявляет — FScreenRect Rect = GetScreenRect(HZBViewRect, Cull, HZB_DESIRED_FOOTPRINT_PIXELS);
101 Если (any(Rect.Pixels == HZBViewRect))
110   Возвращает IVS_Visible
113 Если (IsVisibleHZB(Rect, true /*bSample4x4*/))
116   Возвращает IVS_PossiblyVisible
118 Иначе
121   Возвращает IVS_Hidden
```

<a id="sym-922401"></a>

## LoadInstanceId

Shaders/Private/InstanceCulling/InstanceCullingOcclusionQuery.usf, строка 136 · function

```
bool LoadInstanceId(uint3 GroupId,uint GroupThreadIndex,uint DispatchThreadId,inout uint InstanceId)
```

AST · строки 136–151

```
138 Ветка препроцессора — #if USE_LOAD_BALANCER
140   Объявляет — uint DynamicInstanceIdOffset = 0;
141   Объявляет — uint DynamicInstanceIdMax = 0;
142   Объявляет — FInstanceCullingSetup InstanceCullingSetup = LoadInstanceCullingSetup(GroupId, GroupThreadIndex, DynamicInstanceIdOffset, DynamicInstanceIdMax, 0);
143   Записывает в InstanceId значение InstanceCullingSetup.InstanceId
144   Возвращает InstanceCullingSetup.bValid && !InstanceCullingSetup.bIsDynamic
145   Ветка препроцессора — #else
146     Объявляет — const bool bValidInvocation = DispatchThreadId < NumInstances;
147     Объявляет — uint ClampedThreadId = min(DispatchThreadId, NumInstances - 1);
148     Записывает в InstanceId значение InstanceIdBuffer[ClampedThreadId]
149     Возвращает bValidInvocation
```

<a id="sym-922402"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/InstanceCulling/InstanceCullingOcclusionQuery.usf, строка 166 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-922403"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/InstanceCulling/InstanceCullingOcclusionQuery.usf, строка 213 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-922404"></a>

## InterlockedAdd

Shaders/Private/InstanceCulling/InstanceCullingOcclusionQuery.usf, строка 218 · prototype

```
InterlockedAdd(OutIndirectArgsBuffer[1],GroupNumVisibleInstances,GroupOutputBaseIndex)
```

Употребления имени в той же области · [строка 464](symbols-0919.md#sym-918531) · [строка 754](symbols-0919.md#sym-918536) · [строка 269](symbols-0920.md#sym-919421) · [строка 20](symbols-0921.md#sym-920023)

Комментарий исходника

```
One thread per group atomically adds to InstanceCount
```

<a id="sym-922405"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/InstanceCulling/InstanceCullingOcclusionQuery.usf, строка 221 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-922406"></a>

## GetInstanceDataAndVisibility

Shaders/Private/InstanceCulling/InstanceCullingOcclusionQuery.usf, строка 242 · prototype

```
GetInstanceDataAndVisibility(InstanceId,InstanceData)
```

Вхождение вызова · строки 242–242

```
242 В теле другой функции вызывается GetInstanceDataAndVisibility(InstanceId, /*out*/ InstanceData). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922407"></a>

## LoadInstanceCullingSetup

Shaders/Private/InstanceCulling/InstanceCullingSetup.ush, строка 21 · function

```
FInstanceCullingSetup LoadInstanceCullingSetup(uint3 GroupId,uint GroupThreadIndex,uint InDynamicInstanceIdOffset,uint InDynamicInstanceIdMax,uint ItemDataOffset)
```

AST · строки 21–43

```
23 Объявляет — FInstanceCullingSetup Result = (FInstanceCullingSetup)0;
25 Записывает в Result.InstanceWorkSetup значение InstanceCullingLoadBalancer_Setup(GroupId, GroupThreadIndex, ItemDataOffset)
27 Если (!Result.InstanceWorkSetup.bValid)
29   Возвращает Result
32 Записывает в Result.bValid значение true
33 Записывает в Result.InstanceId значение Result.InstanceWorkSetup.Item.InstanceDataOffset + uint(Result.InstanceWorkSetup.LocalItemIndex)
35 Если (IsDynamicInstanceDataOffset(Result.InstanceWorkSetup.Item.Payload))
37   Обновляет Result.InstanceId операцией += с InDynamicInstanceIdOffset
38   Вызывает checkSlow(Result.InstanceId < InDynamicInstanceIdMax || (InDynamicInstanceIdOffset == 0 && InDynamicInstanceIdMax == 0))
39   Записывает в Result.bIsDynamic значение true
42 Возвращает Result
```

<a id="sym-922408"></a>

## FinalizeViewState

Shaders/Private/InstancedStereo.ush, строка 26 · function

```
void FinalizeViewState(inout ViewState InOutView)
```

AST · строки 26–48

```
28 Записывает в InOutView.WorldToClip значение MakeDFInverseMatrix(InOutView.ViewOriginHigh, InOutView.RelativeWorldToClip)
29 Записывает в InOutView.ClipToWorld значение MakeDFMatrix(InOutView.ViewOriginHigh, InOutView.ClipToRelativeWorld)
30 Записывает в InOutView.ScreenToWorld значение MakeDFMatrix(InOutView.ViewOriginHigh, InOutView.ScreenToRelativeWorld)
31 Записывает в InOutView.PrevClipToWorld значение MakeDFMatrix(InOutView.ViewOriginHigh, InOutView.PrevClipToRelativeWorld)
33 Записывает в InOutView.WorldCameraOrigin значение MakeDFVector3(InOutView.ViewOriginHigh, InOutView.ViewOriginLow)
34 Записывает в InOutView.WorldViewOrigin значение MakeDFVector3(InOutView.WorldViewOriginHigh, InOutView.WorldViewOriginLow)
35 Записывает в InOutView.PrevWorldCameraOrigin значение MakeDFVector3(InOutView.PrevWorldCameraOriginHigh, InOutView.PrevWorldCameraOriginLow)
36 Записывает в InOutView.PrevWorldViewOrigin значение MakeDFVector3(InOutView.PrevWorldViewOriginHigh, InOutView.PrevWorldViewOriginLow)
37 Записывает в InOutView.PreViewTranslation значение MakeDFVector3(InOutView.PreViewTranslationHigh, InOutView.PreViewTranslationLow)
38 Записывает в InOutView.PrevPreViewTranslation значение MakeDFVector3(InOutView.PrevPreViewTranslationHigh, InOutView.PrevPreViewTranslationLow)
40 Ветка препроцессора — #if VIEW_HAS_TILEOFFSET_DATA
41   Записывает в InOutView.TileOffset.WorldCameraOrigin значение MakeLWCVector3(InOutView.ViewTilePosition, InOutView.RelativeWorldCameraOriginTO)
42   Записывает в InOutView.TileOffset.WorldViewOrigin значение MakeLWCVector3(InOutView.ViewTilePosition, InOutView.RelativeWorldViewOriginTO)
43   Записывает в InOutView.TileOffset.PrevWorldCameraOrigin значение MakeLWCVector3(InOutView.ViewTilePosition, InOutView.PrevRelativeWorldCameraOriginTO)
44   Записывает в InOutView.TileOffset.PrevWorldViewOrigin значение MakeLWCVector3(InOutView.ViewTilePosition, InOutView.PrevRelativeWorldViewOriginTO)
45   Записывает в InOutView.TileOffset.PreViewTranslation значение MakeLWCVector3(-InOutView.ViewTilePosition, InOutView.RelativePreViewTranslationTO)
46   Записывает в InOutView.TileOffset.PrevPreViewTranslation значение MakeLWCVector3(-InOutView.ViewTilePosition, InOutView.RelativePrevPreViewTranslationTO)
```

<a id="sym-922409"></a>

## ResolveView

Shaders/Private/InstancedStereo.ush, строка 54 · function

```
ViewState ResolveView()
```

Возвращает результат GetPrimaryView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает GetPrimaryView()
```

<a id="sym-922410"></a>

## ResolveView

Shaders/Private/InstancedStereo.ush, строка 60 · function

```
ViewState ResolveView(uint ViewIndex)
```

Возвращает результат GetInstancedView с аргументами ViewIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает GetInstancedView(ViewIndex)
```

<a id="sym-922411"></a>

## IsInstancedStereo

Shaders/Private/InstancedStereo.ush, строка 71 · function

```
bool IsInstancedStereo()
```

AST · строки 71–78

```
73 Ветка препроцессора — #if INSTANCED_STEREO
74   Возвращает (uint)InstancedView.StereoPassIndex[1] > 0
75   Ветка препроцессора — #else
76     Возвращает false
```

<a id="sym-922412"></a>

## GetEyeIndex

Shaders/Private/InstancedStereo.ush, строка 80 · function

```
uint GetEyeIndex(uint InstanceId)
```

AST · строки 80–87

```
82 Ветка препроцессора — #if INSTANCED_STEREO
83   Возвращает IsInstancedStereo() ? InstanceId & 1 : 0
84   Ветка препроцессора — #else
85     Возвращает 0
```

<a id="sym-922413"></a>

## GetInstanceId

Shaders/Private/InstancedStereo.ush, строка 89 · function

```
uint GetInstanceId(uint InstanceId)
```

AST · строки 89–96

```
91 Ветка препроцессора — #if INSTANCED_STEREO
92   Возвращает IsInstancedStereo() ? InstanceId / 2 : InstanceId
93   Ветка препроцессора — #else
94     Возвращает InstanceId
```

<a id="sym-922414"></a>

## StereoSetupVS

Shaders/Private/InstancedStereo.ush, строка 134 · function

```
void StereoSetupVS(const uint EyeIndex,out FStereoVSOutput Output)
```

AST · строки 134–145

```
136 Ветка препроцессора — #if INSTANCED_STEREO
137   Записывает в Output.TargetIndex значение EyeIndex
138   Записывает в Output.StereoInterpolants.EyeIndex значение EyeIndex
139   Записывает в ResolvedView значение ResolveView(EyeIndex)
140   Ветка препроцессора — #elif MOBILE_MULTI_VIEW
141     Записывает в ResolvedView значение ResolveView(EyeIndex)
142     Ветка препроцессора — #else
143       Записывает в ResolvedView значение ResolveView()
```

<a id="sym-922415"></a>

## StereoSetupVS

Shaders/Private/InstancedStereo.ush, строка 147 · function

```
void StereoSetupVS(FStereoVSInput StereoInput,out FStereoVSOutput Output)
```

AST · строки 147–156

```
149 Ветка препроцессора — #if INSTANCED_STEREO
150   Вызывает StereoSetupVS(GetEyeIndex(StereoInput.InstanceId), Output)
151   Ветка препроцессора — #elif MOBILE_MULTI_VIEW
152     Вызывает StereoSetupVS(StereoInput.ViewId, Output)
153     Ветка препроцессора — #else
154       Вызывает StereoSetupVS(0, Output)
```

<a id="sym-922416"></a>

## ScreenPassStereoOutputSetupVS

Shaders/Private/InstancedStereo.ush, строка 158 · function

```
void ScreenPassStereoOutputSetupVS(FStereoVSInput StereoInput,out FStereoVSOutput Output)
```

AST · строки 158–165

```
161 Ветка препроцессора — #if INSTANCED_STEREO
162   Записывает в Output.StereoInterpolants.EyeIndex значение StereoInput.InstanceId
163   Записывает в Output.TargetIndex значение StereoInput.InstanceId
```

<a id="sym-922417"></a>

## StereoSetupPS

Shaders/Private/InstancedStereo.ush, строка 167 · function

```
void StereoSetupPS(FStereoPSInput StereoInput)
```

AST · строки 167–176

```
169 Ветка препроцессора — #if INSTANCED_STEREO
170   Записывает в ResolvedView значение ResolveView(StereoInput.StereoInterpolants.EyeIndex)
171   Ветка препроцессора — #elif MOBILE_MULTI_VIEW
172     Записывает в ResolvedView значение ResolveView(StereoInput.ViewId)
173     Ветка препроцессора — #else
174       Записывает в ResolvedView значение ResolveView()
```

<a id="sym-922418"></a>

## StereoSetupCS

Shaders/Private/InstancedStereo.ush, строка 178 · function

```
void StereoSetupCS(uint EyeIndex=0)
```

AST · строки 178–185

```
180 Ветка препроцессора — #if INSTANCED_STEREO || MOBILE_MULTI_VIEW
181   Записывает в ResolvedView значение ResolveView(EyeIndex)
182   Ветка препроцессора — #else
183     Записывает в ResolvedView значение ResolveView()
```

<a id="sym-922419"></a>

## GetEyeIndex

Shaders/Private/InstancedStereo.ush, строка 187 · function

```
uint GetEyeIndex(FStereoPSInput StereoInput)
```

AST · строки 187–196

```
189 Ветка препроцессора — #if INSTANCED_STEREO
190   Возвращает StereoInput.StereoInterpolants.EyeIndex
191   Ветка препроцессора — #elif MOBILE_MULTI_VIEW
192     Возвращает StereoInput.ViewId
193     Ветка препроцессора — #else
194       Возвращает 0
```

<a id="sym-922420"></a>

## IntegerFromTrits

Shaders/Private/IntegerSequenceEncoding.ush, строка 60 · function

```
uint IntegerFromTrits(uint Trits0,uint Trits1,uint Trits2,uint Trits3,uint Trits4)
```

AST · строки 60–64

```
62 Объявляет — uint Index = Trits4 * 81u + Trits3 * 27u + Trits2 * 9u + Trits1 * 3u + Trits0;
63 Возвращает AstcParameters.TritsToInteger[Index]
```

<a id="sym-922421"></a>

## IntegerFromQuints

Shaders/Private/IntegerSequenceEncoding.ush, строка 66 · function

```
uint IntegerFromQuints(uint Quint0,uint Quint1,uint Quint2)
```

AST · строки 66–70

```
68 Объявляет — uint Index = Quint2 * 25u + Quint1 * 5u + Quint0;
69 Возвращает AstcParameters.QuintsToInteger[Index]
```

<a id="sym-922422"></a>

## GetBitTritQuantCounts

Shaders/Private/IntegerSequenceEncoding.ush, строка 72 · function

```
void GetBitTritQuantCounts(uint Range,out uint BitCount,out uint TritCount,out uint QuintCount)
```

AST · строки 72–77

```
74 Записывает в BitCount значение BitTritQuantCounts[Range][0]
75 Записывает в TritCount значение BitTritQuantCounts[Range][1]
76 Записывает в QuintCount значение BitTritQuantCounts[Range][2]
```

<a id="sym-922423"></a>

## ExtractLeastSignificantBits

Shaders/Private/IntegerSequenceEncoding.ush, строка 79 · function

```
void ExtractLeastSignificantBits(uint NumBits,uint Num,out uint RemainingBits,out uint OutLSBits)
```

AST · строки 79–84

```
81 Объявляет — uint BitsMask = (1u << NumBits) - 1u;
82 Записывает в OutLSBits значение Num & BitsMask
83 Записывает в RemainingBits значение (Num >> NumBits) & 0xFFu
```

<a id="sym-922424"></a>

## EncodeTrits

Shaders/Private/IntegerSequenceEncoding.ush, строка 87 · function

```
void EncodeTrits(uint NumBits,uint Num0,uint Num1,uint Num2,uint Num3,uint Num4,inout uint4 OutBuffer,inout uint BufferOffset)
```

AST · строки 87–135

```
89 Объявляет — uint TritBits0, TritBits1, TritBits2, TritBits3, TritBits4;
90 Объявляет — uint LSBits0, LSBits1, LSBits2, LSBits3, LSBits4;
92 Вызывает ExtractLeastSignificantBits(NumBits, Num0, TritBits0, LSBits0)
93 Вызывает ExtractLeastSignificantBits(NumBits, Num1, TritBits1, LSBits1)
94 Вызывает ExtractLeastSignificantBits(NumBits, Num2, TritBits2, LSBits2)
95 Вызывает ExtractLeastSignificantBits(NumBits, Num3, TritBits3, LSBits3)
96 Вызывает ExtractLeastSignificantBits(NumBits, Num4, TritBits4, LSBits4)
99 Объявляет — uint TritPack = IntegerFromTrits(TritBits0, TritBits1, TritBits2, TritBits3, TritBits4);
101 Объявляет — const uint TritLayout[5][3] = { // Offset Mask, NumBits { 0u, 3u, 2u }, { 2u, 3u, 2u }, { 4u, 1u, 1u }, { 5u, 3u, 2u }, { 7u, 1u, 1u }, };
111 Объявляет — uint TritPacks[5] = { (TritPack >> TritLayout[0][0]) & TritLayout[0][1], (TritPack >> TritLayout[1][0]) & TritLayout[1][1], (TritPack >> TritLayout[2][0]) & TritLayout[2][1], (TritPack >> TritLayout[3][0]) & TritLayout[3][1], (TritPack >> TritLayout[4][0]) & TritLayout[4][1] };
121 Вызывает WriteBits(OutBuffer, BufferOffset, LSBits0, NumBits)
122 Вызывает WriteBits(OutBuffer, BufferOffset, TritPacks[0], TritLayout[0][2])
124 Вызывает WriteBits(OutBuffer, BufferOffset, LSBits1, NumBits)
125 Вызывает WriteBits(OutBuffer, BufferOffset, TritPacks[1], TritLayout[1][2])
127 Вызывает WriteBits(OutBuffer, BufferOffset, LSBits2, NumBits)
128 Вызывает WriteBits(OutBuffer, BufferOffset, TritPacks[2], TritLayout[2][2])
130 Вызывает WriteBits(OutBuffer, BufferOffset, LSBits3, NumBits)
131 Вызывает WriteBits(OutBuffer, BufferOffset, TritPacks[3], TritLayout[3][2])
133 Вызывает WriteBits(OutBuffer, BufferOffset, LSBits4, NumBits)
134 Вызывает WriteBits(OutBuffer, BufferOffset, TritPacks[4], TritLayout[4][2])
```

<a id="sym-922425"></a>

## EncodeQuints

Shaders/Private/IntegerSequenceEncoding.ush, строка 138 · function

```
void EncodeQuints(uint NumBits,uint Num0,uint Num1,uint Num2,inout uint4 OutBuffer,inout uint BufferOffset)
```

AST · строки 138–174

```
140 Объявляет — uint QuintBits0, QuintBits1, QuintBits2;
141 Объявляет — uint LSBits0, LSBits1, LSBits2;
143 Вызывает ExtractLeastSignificantBits(NumBits, Num0, QuintBits0, LSBits0)
144 Вызывает ExtractLeastSignificantBits(NumBits, Num1, QuintBits1, LSBits1)
145 Вызывает ExtractLeastSignificantBits(NumBits, Num2, QuintBits2, LSBits2)
148 Объявляет — uint QuintPack = IntegerFromQuints(QuintBits0, QuintBits1, QuintBits2);
150 Объявляет — const uint QuintLayout[3][3] = { // Offset Mask, NumBits { 0u, 7u, 3u }, { 3u, 3u, 2u }, { 5u, 3u, 2u }, };
158 Объявляет — uint QuintPacks[3] = { (QuintPack >> QuintLayout[0][0]) & QuintLayout[0][1], (QuintPack >> QuintLayout[1][0]) & QuintLayout[1][1], (QuintPack >> QuintLayout[2][0]) & QuintLayout[2][1] };
166 Вызывает WriteBits(OutBuffer, BufferOffset, LSBits0, NumBits)
167 Вызывает WriteBits(OutBuffer, BufferOffset, QuintPacks[0], QuintLayout[0][2])
169 Вызывает WriteBits(OutBuffer, BufferOffset, LSBits1, NumBits)
170 Вызывает WriteBits(OutBuffer, BufferOffset, QuintPacks[1], QuintLayout[1][2])
172 Вызывает WriteBits(OutBuffer, BufferOffset, LSBits2, NumBits)
173 Вызывает WriteBits(OutBuffer, BufferOffset, QuintPacks[2], QuintLayout[2][2])
```

<a id="sym-922426"></a>

## EncodeEndpointsQuant

Shaders/Private/IntegerSequenceEncoding.ush, строка 180 · function

```
void EncodeEndpointsQuant(uint Method,uint Numbers[8],inout uint4 OutBuffer,inout uint BufferOffset)
```

AST с фрагментами · строки 180–220

```
182 Объявляет — const uint EncodeCount = 8u;
184 Объявляет — uint BitCount;
184 Объявляет — uint TritCount;
184 Объявляет — uint QuintCount;
185 Вызывает GetBitTritQuantCounts(Method, BitCount, TritCount, QuintCount)
187 Объявляет — uint InitialBufferOffset = BufferOffset;
188 Если (TritCount == 1u)
190   Вызывает EncodeTrits(BitCount, Numbers[0], Numbers[1], Numbers[2], Numbers[3], Numbers[4], OutBuffer, BufferOffset)
191   Вызывает EncodeTrits(BitCount, Numbers[5], Numbers[6], Numbers[7], 0, 0, OutBuffer, BufferOffset)
194   Объявляет — uint FullTritBlockSize = 8u + 5u * BitCount;
195   Объявляет — uint FullBlockSize = FullTritBlockSize * EncodeCount;
196   Объявляет — uint TruncatedOffset = (FullBlockSize + 4u) / 5u;
197   Записывает в BufferOffset значение InitialBufferOffset + TruncatedOffset
200 Иначе
200   Если (QuintCount == 1u)
202     Вызывает EncodeQuints(BitCount, Numbers[0], Numbers[1], Numbers[2], OutBuffer, BufferOffset)
203     Вызывает EncodeQuints(BitCount, Numbers[3], Numbers[4], Numbers[5], OutBuffer, BufferOffset)
204     Вызывает EncodeQuints(BitCount, Numbers[6], Numbers[7], 0, OutBuffer, BufferOffset)
207     Объявляет — uint FullQuintBlockSize = 7u + 3u * BitCount;
208     Объявляет — uint FullBlockSize = FullQuintBlockSize * EncodeCount;
209     Объявляет — uint TruncatedOffset = (FullBlockSize + 2u) / 3u;
210     Записывает в BufferOffset значение InitialBufferOffset + TruncatedOffset
212   Иначе
214     Фрагмент с неоднозначным синтаксисом — [unroll]
215     Цикл — for(uint Index = 0; Index < EncodeCount; ++Index)
217       Вызывает WriteBits(OutBuffer, BufferOffset, Numbers[Index], BitCount)
```

<a id="sym-922427"></a>

## EncodeEndpointsQuant6

Shaders/Private/IntegerSequenceEncoding.ush, строка 222 · function

```
void EncodeEndpointsQuant6(uint Method,uint Numbers[6],inout uint4 OutBuffer,inout uint BufferOffset)
```

AST с фрагментами · строки 222–261

```
224 Объявляет — const uint EncodeCount = 6u;
226 Объявляет — uint BitCount;
226 Объявляет — uint TritCount;
226 Объявляет — uint QuintCount;
227 Вызывает GetBitTritQuantCounts(Method, BitCount, TritCount, QuintCount)
229 Объявляет — uint InitialBufferOffset = BufferOffset;
230 Если (TritCount == 1u)
232   Вызывает EncodeTrits(BitCount, Numbers[0], Numbers[1], Numbers[2], Numbers[3], Numbers[4], OutBuffer, BufferOffset)
233   Вызывает EncodeTrits(BitCount, Numbers[5], 0, 0, 0, 0, OutBuffer, BufferOffset)
236   Объявляет — uint FullTritBlockSize = 8u + 5u * BitCount;
237   Объявляет — uint FullBlockSize = FullTritBlockSize * EncodeCount;
238   Объявляет — uint TruncatedOffset = (FullBlockSize + 4u) / 5u;
239   Записывает в BufferOffset значение InitialBufferOffset + TruncatedOffset
242 Иначе
242   Если (QuintCount == 1u)
244     Вызывает EncodeQuints(BitCount, Numbers[0], Numbers[1], Numbers[2], OutBuffer, BufferOffset)
245     Вызывает EncodeQuints(BitCount, Numbers[3], Numbers[4], Numbers[5], OutBuffer, BufferOffset)
248     Объявляет — uint FullQuintBlockSize = 7u + 3u * BitCount;
249     Объявляет — uint FullBlockSize = FullQuintBlockSize * EncodeCount;
250     Объявляет — uint TruncatedOffset = (FullBlockSize + 2u) / 3u;
251     Записывает в BufferOffset значение InitialBufferOffset + TruncatedOffset
253   Иначе
255     Фрагмент с неоднозначным синтаксисом — [unroll]
256     Цикл — for(uint Index = 0; Index < EncodeCount; ++Index)
258       Вызывает WriteBits(OutBuffer, BufferOffset, Numbers[Index], BitCount)
```

<a id="sym-922428"></a>

## EncodeWeightsQuant16

Shaders/Private/IntegerSequenceEncoding.ush, строка 266 · function

```
void EncodeWeightsQuant16(uint Method,uint Numbers[16],inout uint4 OutBuffer,inout uint BufferOffset)
```

AST с фрагментами · строки 266–308

```
268 Объявляет — const uint EncodeCount = 16u;
270 Объявляет — uint BitCount;
270 Объявляет — uint TritCount;
270 Объявляет — uint QuintCount;
271 Вызывает GetBitTritQuantCounts(Method, BitCount, TritCount, QuintCount)
273 Объявляет — uint InitialBufferOffset = BufferOffset;
274 Если (TritCount == 1u)
276   Вызывает EncodeTrits(BitCount, Numbers[0], Numbers[1], Numbers[2], Numbers[3], Numbers[4], OutBuffer, BufferOffset)
277   Вызывает EncodeTrits(BitCount, Numbers[5], Numbers[6], Numbers[7], Numbers[8], Numbers[9], OutBuffer, BufferOffset)
278   Вызывает EncodeTrits(BitCount, Numbers[10], Numbers[11], Numbers[12], Numbers[13], Numbers[14], OutBuffer, BufferOffset)
279   Вызывает EncodeTrits(BitCount, Numbers[15], 0, 0, 0, 0, OutBuffer, BufferOffset)
282   Объявляет — uint FullTritBlockSize = 8u + 5u * BitCount;
283   Объявляет — uint FullBlockSize = FullTritBlockSize * EncodeCount;
284   Объявляет — uint TruncatedOffset = (FullBlockSize + 4u) / 5u;
285   Записывает в BufferOffset значение InitialBufferOffset + TruncatedOffset
288 Иначе
288   Если (QuintCount == 1u)
290     Вызывает EncodeQuints(BitCount, Numbers[0], Numbers[1], Numbers[2], OutBuffer, BufferOffset)
291     Вызывает EncodeQuints(BitCount, Numbers[3], Numbers[4], Numbers[5], OutBuffer, BufferOffset)
292     Вызывает EncodeQuints(BitCount, Numbers[6], Numbers[7], 0, OutBuffer, BufferOffset)
295     Объявляет — uint FullQuintBlockSize = 7u + 3u * BitCount;
296     Объявляет — uint FullBlockSize = FullQuintBlockSize * EncodeCount;
297     Объявляет — uint TruncatedOffset = (FullBlockSize + 2u) / 3u;
298     Записывает в BufferOffset значение InitialBufferOffset + TruncatedOffset
300   Иначе
302     Фрагмент с неоднозначным синтаксисом — [unroll]
303     Цикл — for(uint Index = 0; Index < EncodeCount; ++Index)
305       Вызывает WriteBits(OutBuffer, BufferOffset, Numbers[Index], BitCount)
```

<a id="sym-922429"></a>

## EncodeWeightsQuant36

Shaders/Private/IntegerSequenceEncoding.ush, строка 310 · function

```
void EncodeWeightsQuant36(uint Method,uint Numbers[36],inout uint4 OutBuffer,inout uint BufferOffset)
```

AST с фрагментами · строки 310–364

```
312 Объявляет — const uint EncodeCount = 36u;
314 Объявляет — uint BitCount;
314 Объявляет — uint TritCount;
314 Объявляет — uint QuintCount;
315 Вызывает GetBitTritQuantCounts(Method, BitCount, TritCount, QuintCount)
317 Объявляет — uint InitialBufferOffset = BufferOffset;
318 Если (TritCount == 1u)
320   Вызывает EncodeTrits(BitCount, Numbers[0], Numbers[1], Numbers[2], Numbers[3], Numbers[4], OutBuffer, BufferOffset)
321   Вызывает EncodeTrits(BitCount, Numbers[5], Numbers[6], Numbers[7], Numbers[8], Numbers[9], OutBuffer, BufferOffset)
322   Вызывает EncodeTrits(BitCount, Numbers[10], Numbers[11], Numbers[12], Numbers[13], Numbers[14], OutBuffer, BufferOffset)
323   Вызывает EncodeTrits(BitCount, Numbers[15], Numbers[16], Numbers[17], Numbers[18], Numbers[19], OutBuffer, BufferOffset)
324   Вызывает EncodeTrits(BitCount, Numbers[20], Numbers[21], Numbers[22], Numbers[23], Numbers[24], OutBuffer, BufferOffset)
325   Вызывает EncodeTrits(BitCount, Numbers[25], Numbers[26], Numbers[27], Numbers[28], Numbers[29], OutBuffer, BufferOffset)
326   Вызывает EncodeTrits(BitCount, Numbers[30], Numbers[31], Numbers[32], Numbers[33], Numbers[34], OutBuffer, BufferOffset)
327   Вызывает EncodeTrits(BitCount, Numbers[35], 0, 0, 0, 0, OutBuffer, BufferOffset)
330   Объявляет — uint FullTritBlockSize = 8u + 5u * BitCount;
331   Объявляет — uint FullBlockSize = FullTritBlockSize * EncodeCount;
332   Объявляет — uint TruncatedOffset = (FullBlockSize + 4u) / 5u;
333   Записывает в BufferOffset значение InitialBufferOffset + TruncatedOffset
335 Иначе
335   Если (QuintCount == 1u)
337     Вызывает EncodeQuints(BitCount, Numbers[0], Numbers[1], Numbers[2], OutBuffer, BufferOffset)
338     Вызывает EncodeQuints(BitCount, Numbers[3], Numbers[4], Numbers[5], OutBuffer, BufferOffset)
339     Вызывает EncodeQuints(BitCount, Numbers[6], Numbers[7], Numbers[8], OutBuffer, BufferOffset)
340     Вызывает EncodeQuints(BitCount, Numbers[9], Numbers[10], Numbers[11], OutBuffer, BufferOffset)
341     Вызывает EncodeQuints(BitCount, Numbers[12], Numbers[13], Numbers[14], OutBuffer, BufferOffset)
342     Вызывает EncodeQuints(BitCount, Numbers[15], Numbers[16], Numbers[17], OutBuffer, BufferOffset)
343     Вызывает EncodeQuints(BitCount, Numbers[18], Numbers[19], Numbers[20], OutBuffer, BufferOffset)
344     Вызывает EncodeQuints(BitCount, Numbers[21], Numbers[22], Numbers[23], OutBuffer, BufferOffset)
345     Вызывает EncodeQuints(BitCount, Numbers[24], Numbers[25], Numbers[26], OutBuffer, BufferOffset)
346     Вызывает EncodeQuints(BitCount, Numbers[27], Numbers[28], Numbers[29], OutBuffer, BufferOffset)
347     Вызывает EncodeQuints(BitCount, Numbers[30], Numbers[31], Numbers[32], OutBuffer, BufferOffset)
348     Вызывает EncodeQuints(BitCount, Numbers[33], Numbers[34], Numbers[35], OutBuffer, BufferOffset)
351     Объявляет — uint FullQuintBlockSize = 7u + 3u * BitCount;
352     Объявляет — uint FullBlockSize = FullQuintBlockSize * EncodeCount;
353     Объявляет — uint TruncatedOffset = (FullBlockSize + 2u) / 3u;
354     Записывает в BufferOffset значение InitialBufferOffset + TruncatedOffset
356   Иначе
358     Фрагмент с неоднозначным синтаксисом — [unroll]
359     Цикл — for(uint Index = 0; Index < EncodeCount; ++Index)
361       Вызывает WriteBits(OutBuffer, BufferOffset, Numbers[Index], BitCount)
```

<a id="sym-922430"></a>

## SphereIntersectCone

Shaders/Private/IntersectionUtils.ush, строка 5 · function

```
bool SphereIntersectCone(float4 SphereCenterAndRadius,float3 ConeVertex,float3 ConeAxis,float ConeAngleCos,float ConeAngleSin)
```

AST · строки 5–29

```
7 Объявляет — float3 U = ConeVertex - (SphereCenterAndRadius.w / ConeAngleSin) * ConeAxis;
8 Объявляет — float3 D = SphereCenterAndRadius.xyz - U;
9 Объявляет — float DSizeSq = dot(D, D);
10 Объявляет — float E = dot(ConeAxis, D);
12 Если (E > 0 && E * E >= DSizeSq * ConeAngleCos * ConeAngleCos)
14   Записывает в D значение SphereCenterAndRadius.xyz - ConeVertex
15   Записывает в DSizeSq значение dot(D, D)
16   Записывает в E значение -dot(ConeAxis, D)
18   Если (E > 0 && E * E >= DSizeSq * ConeAngleSin * ConeAngleSin)
20     Возвращает DSizeSq <= SphereCenterAndRadius.w * SphereCenterAndRadius.w
22   Иначе
24     Возвращает true
28 Возвращает false
```

<a id="sym-922431"></a>

## SphereIntersectConeWithMaxDistance

Shaders/Private/IntersectionUtils.ush, строка 31 · function

```
bool SphereIntersectConeWithMaxDistance(float4 SphereCenterAndRadius,float3 ConeVertex,float3 ConeAxis,float ConeAngleCos,float ConeAngleSin,float MaxDistanceAlongAxis)
```

AST · строки 31–42

```
33 Если (SphereIntersectCone(SphereCenterAndRadius, ConeVertex, ConeAxis, ConeAngleCos, ConeAngleSin))
35   Объявляет — float ConeAxisDistance = dot(SphereCenterAndRadius.xyz - ConeVertex, ConeAxis);
36   Объявляет — float ConeAxisDistanceMax = ConeAxisDistance - SphereCenterAndRadius.w;
38   Возвращает ConeAxisDistanceMax < MaxDistanceAlongAxis
41 Возвращает false
```

<a id="sym-922432"></a>

## SphereIntersectConeWithDepthRanges

Shaders/Private/IntersectionUtils.ush, строка 44 · function

```
bool SphereIntersectConeWithDepthRanges(float4 SphereCenterAndRadius,float3 ConeVertex,float3 ConeAxis,float ConeAngleCos,float ConeAngleSin,float4 ConeAxisDepthRanges)
```

AST · строки 44–59

```
46 Если (SphereIntersectCone(SphereCenterAndRadius, ConeVertex, ConeAxis, ConeAngleCos, ConeAngleSin))
48   Объявляет — float ConeAxisDistance = dot(SphereCenterAndRadius.xyz - ConeVertex, ConeAxis);
49   Объявляет — float2 ConeAxisDistanceMinMax = float2(ConeAxisDistance + SphereCenterAndRadius.w, ConeAxisDistance - SphereCenterAndRadius.w);
51   Если ((ConeAxisDistanceMinMax.x > ConeAxisDepthRanges.x && ConeAxisDistanceMinMax.y < ConeAxisDepthRanges.y) || (ConeAxisDistanceMinMax.x > ConeAxisDepthRanges.z && ConeAxisDistanceMinMax.y < ConeAxisDepthRanges.w))
54     Возвращает true
58 Возвращает false
```

<a id="sym-922433"></a>

## SphereIntersectSphere

Shaders/Private/IntersectionUtils.ush, строка 61 · function

```
bool SphereIntersectSphere(float4 SphereCenterAndRadius,float4 OtherSphereCenterAndRadius)
```

AST · строки 61–66

```
63 Объявляет — float CombinedRadii = SphereCenterAndRadius.w + OtherSphereCenterAndRadius.w;
64 Объявляет — float3 VectorBetweenCenters = SphereCenterAndRadius.xyz - OtherSphereCenterAndRadius.xyz;
65 Возвращает dot(VectorBetweenCenters, VectorBetweenCenters) < CombinedRadii * CombinedRadii
```

<a id="sym-922434"></a>

## CheckOverlap

Shaders/Private/IntersectionUtils.ush, строка 70 · function

```
bool CheckOverlap(float2 Ta,float2 Tb)
```

AST · строки 70–72

```
71 Возвращает max(Ta.x, Tb.x) < min(Ta.y, Tb.y)
```

<a id="sym-922435"></a>

## RayOverlapsAABB

Shaders/Private/IntersectionUtils.ush, строка 74 · function

```
bool RayOverlapsAABB(float3 O,float3 D,float TMax,float3 Lo,float3 Hi)
```

AST · строки 74–81

```
76 Объявляет — float3 InvRayDir = rcp(D);
77 Объявляет — float3 T0 = (Lo - O) * InvRayDir;
78 Объявляет — float3 T1 = (Hi - O) * InvRayDir;
79 Объявляет — float3 TNear = min(T0, T1), TFar = max(T0, T1);
80 Возвращает max(max(TNear.x, TNear.y), max(TNear.z, 0.0)) <= min(min(TFar.x, TFar.y), min(TFar.z, TMax))
```

<a id="sym-922436"></a>

## RayInfiniteConeVolumeOverlap

Shaders/Private/IntersectionUtils.ush, строка 85 · function

```
float2 RayInfiniteConeVolumeOverlap(float3 RayOrigin,float3 RayDirection,float3 Apex,float3 Axis,float CosTheta)
```

AST · строки 85–132

```
91 Объявляет — const float3 ba = Axis * CosTheta;
92 Объявляет — const float3 oa = RayOrigin - Apex;
93 Объявляет — const float3 rd = RayDirection;
95 Объявляет — const float m0 = dot(ba, ba);
96 Объявляет — const float m1 = dot(oa, ba);
97 Объявляет — const float m3 = dot(rd, ba);
99 Объявляет — const float m4 = dot(rd, oa);
100 Объявляет — const float m5 = dot(oa, oa);
102 Объявляет — const float k2 = m0 * m0 - m3 * m3;
103 Объявляет — const float k1 = m0 * m0 * m4 - m1 * m3;
104 Объявляет — const float k0 = m0 * m0 * m5 - m1 * m1;
106 Объявляет — const float h = k1 * k1 - k2 * k0;
107 Если (h > 0)
109   Объявляет — const float s = sign(k2);
110   Объявляет — const float2 t = (-k1 + float2(-s, s) * sqrt(h)) / k2;
111   Объявляет — const float2 y = m1 + t * m3;
114   Объявляет — const int c = ((y.x > 0) ? 1 : 0) + (y.y > 0 ? 2 : 0);
115   Если (c == 1)
118     Возвращает float2(0.0, t.x)
120   Если (c == 2)
123     Возвращает float2(t.y, POSITIVE_INFINITY)
125   Если (c == 3)
128     Возвращает t
131 Возвращает -1.0
```

<a id="sym-922437"></a>

## RaySphereOverlap

Shaders/Private/IntersectionUtils.ush, строка 134 · function

```
float2 RaySphereOverlap(float3 Ro,float3 Rd,float3 Center,float Radius,float TMin,float TMax)
```

AST · строки 134–145

```
136 Объявляет — float3 oc = Ro - Center;
137 Объявляет — float b = dot(oc, Rd);
138 Объявляет — float h = Radius * Radius - length2(oc - b * Rd);
139 Если (h > 0)
141   Объявляет — float2 t = -b + float2(-1, +1) * sqrt(h);
142   Возвращает float2(max(t.x, TMin), min(t.y, TMax))
144 Возвращает -1.0
```

<a id="sym-922438"></a>

## AABBOverlapsCurvedCone

Shaders/Private/IntersectionUtils.ush, строка 150 · function

```
bool AABBOverlapsCurvedCone(float3 Lo,float3 Hi,float3 Apex,float3 Axis,float CosTheta,float Radius,bool bUseApproxTest)
```

AST · строки 150–199

```
152 Если (bUseApproxTest)
156   Объявляет — float3 Tip = Apex + Axis * Radius;
157   Объявляет — float3 LightBoundLo = min(Apex, Tip);
158   Объявляет — float3 LightBoundHi = max(Apex, Tip);
161   Объявляет — float SinTheta2 = 1 - CosTheta * CosTheta;
162   Объявляет — float3 Disc = sqrt(saturate(SinTheta2 * (1.0 - Axis * Axis)));
163   Записывает в LightBoundLo значение min(LightBoundLo, Apex + Radius * (Axis * CosTheta - Disc))
164   Записывает в LightBoundHi значение max(LightBoundHi, Apex + Radius * (Axis * CosTheta + Disc))
166   Объявляет — float3 F = select(abs(Axis) > CosTheta, Apex + Radius * sign(Axis), Apex);
167   Записывает в LightBoundLo значение min(LightBoundLo, F)
168   Записывает в LightBoundHi значение max(LightBoundHi, F)
171   Возвращает all(max(Lo, LightBoundLo) < min(Hi, LightBoundHi))
173 Иначе
175   Возвращает // Does the Apex line inside the AABB? all((Lo <= Apex) & (Apex <= Hi)) || // Does the central axis of the cone pass overlap the AABB? RayOverlapsAABB(Apex, Axis, Radius, Lo, Hi) || // Test each of the 12 AABB edges against cone -- if any of them overlap, we can stop // NOTE: this looks expensive, but there is a huge amount of simplification and common terms between each of these calls // NOTE: This is a volumetric test, so edges entirely _inside_ the cone, will pass the test // Check X edges CheckOverlap(RayInfiniteConeVolumeOverlap(float3(Lo.x, Lo.y, Lo.z), float3(1, 0, 0), Apex, Axis, CosTheta), RaySphereOverlap(float3(Lo.x, Lo.y, Lo.z), float3(1, 0, 0), Apex, Radius, 0, Hi.x - Lo.x)) || CheckOverlap(RayInfiniteConeVolumeOverlap(float3(Lo.x, Lo.y, Hi.z), float3(1, 0, 0), Apex, Axis, CosTheta), RaySphereOverlap(float3(Lo.x, Lo.y, Hi.z), float3(1, 0, 0), Apex, Radius, 0, Hi.x - Lo.x)) || CheckOverlap(RayInfiniteConeVolumeOverlap(float3(Lo.x, Hi.y, Lo.z), float3(1, 0, 0), Apex, Axis, CosTheta), RaySphereOverlap(float3(Lo.x, Hi.y, Lo.z), float3(1, 0, 0), Apex, Radius, 0, Hi.x - Lo.x)) || CheckOverlap(RayInfiniteConeVolumeOverlap(float3(Lo.x, Hi.y, Hi.z), float3(1, 0, 0), Apex, Axis, CosTheta), RaySphereOverlap(float3(Lo.x, Hi.y, Hi.z), float3(1, 0, 0), Apex, Radius, 0, Hi.x - Lo.x)) || // Check Y edges CheckOverlap(RayInfiniteConeVolumeOverlap(float3(Lo.x, Lo.y, Lo.z), float3(0, 1, 0), Apex, Axis, CosTheta), RaySphereOverlap(float3(Lo.x, Lo.y, Lo.z), float3(0, 1, 0), Apex, Radius, 0, Hi.y - Lo.y)) || CheckOverlap(RayInfiniteConeVolumeOverlap(float3(Lo.x, Lo.y, Hi.z), float3(0, 1, 0), Apex, Axis, CosTheta), RaySphereOverlap(float3(Lo.x, Lo.y, Hi.z), float3(0, 1, 0), Apex, Radius, 0, Hi.y - Lo.y)) || CheckOverlap(RayInfiniteConeVolumeOverlap(float3(Hi.x, Lo.y, Lo.z), float3(0, 1, 0), Apex, Axis, CosTheta), RaySphereOverlap(float3(Hi.x, Lo.y, Lo.z), float3(0, 1, 0), Apex, Radius, 0, Hi.y - Lo.y)) || CheckOverlap(RayInfiniteConeVolumeOverlap(float3(Hi.x, Lo.y, Hi.z), float3(0, 1, 0), Apex, Axis, CosTheta), RaySphereOverlap(float3(Hi.x, Lo.y, Hi.z), float3(0, 1, 0), Apex, Radius, 0, Hi.y - Lo.y)) || // Check Z edges CheckOverlap(RayInfiniteConeVolumeOverlap(float3(Lo.x, Lo.y, Lo.z), float3(0, 0, 1), Apex, Axis, CosTheta), RaySphereOverlap(float3(Lo.x, Lo.y, Lo.z), float3(0, 0, 1), Apex, Radius, 0, Hi.z - Lo.z)) || CheckOverlap(RayInfiniteConeVolumeOverlap(float3(Lo.x, Hi.y, Lo.z), float3(0, 0, 1), Apex, Axis, CosTheta), RaySphereOverlap(float3(Lo.x, Hi.y, Lo.z), float3(0, 0, 1), Apex, Radius, 0, Hi.z - Lo.z)) || CheckOverlap(RayInfiniteConeVolumeOverlap(float3(Hi.x, Lo.y, Lo.z), float3(0, 0, 1), Apex, Axis, CosTheta), RaySphereOverlap(float3(Hi.x, Lo.y, Lo.z), float3(0, 0, 1), Apex, Radius, 0, Hi.z - Lo.z)) || CheckOverlap(RayInfiniteConeVolumeOverlap(float3(Hi.x, Hi.y, Lo.z), float3(0, 0, 1), Apex, Axis, CosTheta), RaySphereOverlap(float3(Hi.x, Hi.y, Lo.z), float3(0, 0, 1), Apex, Radius, 0, Hi.z - Lo.z))
```

<a id="sym-922439"></a>

## AABBOverlapsSphere

Shaders/Private/IntersectionUtils.ush, строка 202 · function

```
bool AABBOverlapsSphere(float3 Lo,float3 Hi,float3 Center,float Radius)
```

AST · строки 202–206

```
205 Возвращает length2(max(Lo - Center, 0) + max(Center - Hi, 0)) < Radius * Radius
```

<a id="sym-922440"></a>

## IsBoxBehindPlane

Shaders/Private/IntersectionUtils.ush, строка 210 · function

```
bool IsBoxBehindPlane(float3 Lo,float3 Hi,float3 Normal,float3 Center)
```

AST · строки 210–213

```
212 Возвращает dot(select(Normal > 0, Hi, Lo) - Center, Normal) < 0
```

<a id="sym-922441"></a>

## AABBOverlapsRectLightFrustum

Shaders/Private/IntersectionUtils.ush, строка 219 · function

```
bool AABBOverlapsRectLightFrustum(float3 Lo,float3 Hi,float3 Center,float3 Normal,float3 Tangent,float HalfWidth,float HalfHeight,float Radius,float BarnCos,float BarnLen,bool bImprovedFrustumTest)
```

AST · строки 219–262

```
221 Объявляет — const float3 dPdv = Tangent;
222 Объявляет — const float3 dPdu = cross(Normal, dPdv);
223 Объявляет — const float BarnSin = sqrt(1 - BarnCos * BarnCos);
225 Объявляет — float3 BoundingPlane = float3( 2 * HalfWidth + BarnLen * BarnSin, 2 * HalfHeight + BarnLen * BarnSin, BarnLen * BarnCos );
231 Если (IsBoxBehindPlane(Lo, Hi, BoundingPlane.x * Normal + BoundingPlane.z * dPdu, Center - dPdu * HalfWidth) || IsBoxBehindPlane(Lo, Hi, BoundingPlane.x * Normal - BoundingPlane.z * dPdu, Center + dPdu * HalfWidth) || IsBoxBehindPlane(Lo, Hi, BoundingPlane.y * Normal + BoundingPlane.z * dPdv, Center - dPdv * HalfHeight) || IsBoxBehindPlane(Lo, Hi, BoundingPlane.y * Normal - BoundingPlane.z * dPdv, Center + dPdv * HalfHeight))
236   Возвращает false
239 Если (!bImprovedFrustumTest)
241   Возвращает true
248 Записывает в BoundingPlane значение normalize(BoundingPlane)
249 Обновляет BoundingPlane.xy операцией *= с Radius * rcp(BoundingPlane.z)
251 Объявляет — const float3 C00 = Center - HalfWidth * dPdu - HalfHeight * dPdv, F00 = C00 - BoundingPlane.x * dPdu - BoundingPlane.y * dPdv + Radius * Normal;
252 Объявляет — const float3 C01 = Center + HalfWidth * dPdu + HalfHeight * dPdv, F01 = C01 - BoundingPlane.x * dPdu + BoundingPlane.y * dPdv + Radius * Normal;
253 Объявляет — const float3 C10 = Center - HalfWidth * dPdu - HalfHeight * dPdv, F10 = C10 + BoundingPlane.x * dPdu - BoundingPlane.y * dPdv + Radius * Normal;
254 Объявляет — const float3 C11 = Center + HalfWidth * dPdu + HalfHeight * dPdv, F11 = C11 + BoundingPlane.x * dPdu + BoundingPlane.y * dPdv + Radius * Normal;
256 Если (any(max(max(max(C00, F00), max(C01, F01)), max(max(C10, F10), max(C11, F11))) < Lo) || any(min(min(min(C00, F00), min(C01, F01)), min(min(C10, F10), min(C11, F11))) > Hi))
259   Возвращает false
261 Возвращает true
```

<a id="sym-922442"></a>

## LWCNormalizeTile

Shaders/Private/LWCOperations.ush, строка 5 · function

```
FLWCType LWCNormalizeTile(FLWCType V)
```

AST · строки 5–9

```
7 Объявляет — FFloatType IntTile = floor(V.Tile + (V.Offset * UE_LWC_RENDER_TILE_SIZE_RCP + 0.5f));
8 Возвращает LWCConstructor(IntTile, (V.Tile - IntTile) * UE_LWC_RENDER_TILE_SIZE + V.Offset)
```

<a id="sym-922443"></a>

## LWCMakeIntTile

Shaders/Private/LWCOperations.ush, строка 12 · function

```
FLWCType LWCMakeIntTile(FLWCType V)
```

AST · строки 12–16

```
14 Объявляет — FFloatType IntTile = floor(V.Tile);
15 Возвращает LWCConstructor(IntTile, (V.Tile - IntTile) * UE_LWC_RENDER_TILE_SIZE + V.Offset)
```

<a id="sym-922444"></a>

## LWCSqrtUnscaled

Shaders/Private/LWCOperations.ush, строка 18 · function

```
FFloatType LWCSqrtUnscaled(FLWCType V)
```

AST · строки 18–18

```
18 Возвращает sqrt(V.Offset * UE_LWC_RENDER_TILE_SIZE_RCP + LWCGetTile(V))
```

<a id="sym-922445"></a>

## LWCRsqrtUnscaled

Shaders/Private/LWCOperations.ush, строка 19 · function

```
FFloatType LWCRsqrtUnscaled(FLWCType V)
```

AST · строки 19–19

```
19 Возвращает rsqrt(V.Offset * UE_LWC_RENDER_TILE_SIZE_RCP + LWCGetTile(V))
```

<a id="sym-922446"></a>

## LWCRcpUnscaled

Shaders/Private/LWCOperations.ush, строка 20 · function

```
FFloatType LWCRcpUnscaled(FLWCType V)
```

AST · строки 20–20

```
20 Возвращает rcp(V.Offset * UE_LWC_RENDER_TILE_SIZE_RCP + LWCGetTile(V))
```

<a id="sym-922447"></a>

## LWCSqrtScaled

Shaders/Private/LWCOperations.ush, строка 21 · function

```
FFloatType LWCSqrtScaled(FLWCType V,float Scale)
```

AST · строки 21–21

```
21 Возвращает LWCSqrtUnscaled(V) * Scale
```

<a id="sym-922448"></a>

## LWCRsqrtScaled

Shaders/Private/LWCOperations.ush, строка 22 · function

```
FFloatType LWCRsqrtScaled(FLWCType V,float Scale)
```

AST · строки 22–22

```
22 Возвращает LWCRsqrtUnscaled(V) * Scale
```

<a id="sym-922449"></a>

## LWCRcpScaled

Shaders/Private/LWCOperations.ush, строка 23 · function

```
FFloatType LWCRcpScaled(FLWCType V,float Scale)
```

AST · строки 23–23

```
23 Возвращает LWCRcpUnscaled(V) * Scale
```

<a id="sym-922450"></a>

## LWCSqrt

Shaders/Private/LWCOperations.ush, строка 24 · function

```
FFloatType LWCSqrt(FLWCType V)
```

Возвращает результат LWCSqrtScaled с аргументами V, UE_LWC_RENDER_TILE_SIZE_SQRT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает LWCSqrtScaled(V, UE_LWC_RENDER_TILE_SIZE_SQRT)
```

<a id="sym-922451"></a>

## LWCRsqrt

Shaders/Private/LWCOperations.ush, строка 25 · function

```
FFloatType LWCRsqrt(FLWCType V)
```

Возвращает результат LWCRsqrtScaled с аргументами V, UE_LWC_RENDER_TILE_SIZE_RSQRT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает LWCRsqrtScaled(V, UE_LWC_RENDER_TILE_SIZE_RSQRT)
```

<a id="sym-922452"></a>

## LWCRcp

Shaders/Private/LWCOperations.ush, строка 26 · function

```
FFloatType LWCRcp(FLWCType V)
```

Возвращает результат LWCRcpScaled с аргументами V, UE_LWC_RENDER_TILE_SIZE_RCP. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает LWCRcpScaled(V, UE_LWC_RENDER_TILE_SIZE_RCP)
```

<a id="sym-922453"></a>

## LWCDdx

Shaders/Private/LWCOperations.ush, строка 45 · function

```
LWCDdx(FLWCType V)
```

AST · строки 45–45

```
45 Возвращает (FFloatType)0
```

<a id="sym-922454"></a>

## LWCDdy

Shaders/Private/LWCOperations.ush, строка 46 · function

```
FFloatType LWCDdy(FLWCType V)
```

AST · строки 46–46

```
46 Возвращает (FFloatType)0
```

<a id="sym-922455"></a>

## LWCAdd

Shaders/Private/LWCOperations.ush, строка 52 · function

```
FLWCType LWCAdd(FLWCType Lhs,FLWCType Rhs)
```

AST · строки 52–52

```
52 Возвращает LWCConstructor(LWCGetTile(Lhs) + LWCGetTile(Rhs), Lhs.Offset + Rhs.Offset)
```

<a id="sym-922456"></a>

## LWCAdd

Shaders/Private/LWCOperations.ush, строка 53 · function

```
FLWCType LWCAdd(FFloatType Lhs,FLWCType Rhs)
```

AST · строки 53–53

```
53 Возвращает LWCConstructor(LWCGetTile(Rhs), Lhs + Rhs.Offset)
```

<a id="sym-922457"></a>

## LWCAdd

Shaders/Private/LWCOperations.ush, строка 54 · function

```
FLWCType LWCAdd(FLWCType Lhs,FFloatType Rhs)
```

AST · строки 54–54

```
54 Возвращает LWCConstructor(LWCGetTile(Lhs), Lhs.Offset + Rhs)
```

<a id="sym-922458"></a>

## LWCSubtract

Shaders/Private/LWCOperations.ush, строка 56 · function

```
FLWCType LWCSubtract(FLWCType Lhs,FLWCType Rhs)
```

AST · строки 56–56

```
56 Возвращает LWCConstructor(LWCGetTile(Lhs) - LWCGetTile(Rhs), Lhs.Offset - Rhs.Offset)
```

<a id="sym-922459"></a>

## LWCSubtract

Shaders/Private/LWCOperations.ush, строка 57 · function

```
FLWCType LWCSubtract(FFloatType Lhs,FLWCType Rhs)
```

AST · строки 57–57

```
57 Возвращает LWCConstructor(-LWCGetTile(Rhs), Lhs - Rhs.Offset)
```

<a id="sym-922460"></a>

## LWCSubtract

Shaders/Private/LWCOperations.ush, строка 58 · function

```
FLWCType LWCSubtract(FLWCType Lhs,FFloatType Rhs)
```

AST · строки 58–58

```
58 Возвращает LWCConstructor(LWCGetTile(Lhs), Lhs.Offset - Rhs)
```

<a id="sym-922461"></a>

## LWCEquals

Shaders/Private/LWCOperations.ush, строка 60 · function

```
FBoolType LWCEquals(FLWCType Lhs,FLWCType Rhs)
```

AST · строки 60–63

```
62 Возвращает (LWCGetTile(Lhs) - LWCGetTile(Rhs)) * UE_LWC_RENDER_TILE_SIZE == Rhs.Offset - Lhs.Offset
```

<a id="sym-922462"></a>

## LWCEquals

Shaders/Private/LWCOperations.ush, строка 64 · function

```
FBoolType LWCEquals(FFloatType Lhs,FLWCType Rhs)
```

AST · строки 64–67

```
66 Возвращает -LWCGetTile(Rhs) * UE_LWC_RENDER_TILE_SIZE == Rhs.Offset - Lhs
```

<a id="sym-922463"></a>

## LWCEquals

Shaders/Private/LWCOperations.ush, строка 68 · function

```
FBoolType LWCEquals(FLWCType Lhs,FFloatType Rhs)
```

AST · строки 68–71

```
70 Возвращает LWCGetTile(Lhs) * UE_LWC_RENDER_TILE_SIZE == Rhs - Lhs.Offset
```

<a id="sym-922464"></a>

## LWCEqualsApprox

Shaders/Private/LWCOperations.ush, строка 72 · function

```
FBoolType LWCEqualsApprox(FLWCType Lhs,FLWCType Rhs,float Threshold)
```

AST · строки 72–75

```
74 Возвращает abs((LWCGetTile(Lhs) - LWCGetTile(Rhs)) * UE_LWC_RENDER_TILE_SIZE + (Lhs.Offset - Rhs.Offset)) < (FFloatType)Threshold
```

<a id="sym-922465"></a>

## LWCEqualsApprox

Shaders/Private/LWCOperations.ush, строка 76 · function

```
FBoolType LWCEqualsApprox(FFloatType Lhs,FLWCType Rhs,float Threshold)
```

AST · строки 76–79

```
78 Возвращает abs(-LWCGetTile(Rhs) * UE_LWC_RENDER_TILE_SIZE + (Lhs - Rhs.Offset)) < (FFloatType)Threshold
```

<a id="sym-922466"></a>

## LWCEqualsApprox

Shaders/Private/LWCOperations.ush, строка 80 · function

```
FBoolType LWCEqualsApprox(FLWCType Lhs,FFloatType Rhs,float Threshold)
```

AST · строки 80–83

```
82 Возвращает abs(LWCGetTile(Lhs) * UE_LWC_RENDER_TILE_SIZE + (Lhs.Offset - Rhs)) < (FFloatType)Threshold
```

<a id="sym-922467"></a>

## LWCNotEquals

Shaders/Private/LWCOperations.ush, строка 86 · function

```
FBoolType LWCNotEquals(FLWCType Lhs,FLWCType Rhs)
```

AST · строки 86–89

```
88 Возвращает (LWCGetTile(Lhs) - LWCGetTile(Rhs)) * UE_LWC_RENDER_TILE_SIZE != Rhs.Offset - Lhs.Offset
```

<a id="sym-922468"></a>

## LWCSelect

Shaders/Private/LWCOperations.ush, строка 91 · function

```
FLWCType LWCSelect(FBoolType S,FLWCType Lhs,FLWCType Rhs)
```

AST · строки 91–91

```
91 Возвращает LWCConstructor(select(S, LWCGetTile(Lhs), LWCGetTile(Rhs)), select(S, Lhs.Offset, Rhs.Offset))
```

<a id="sym-922469"></a>

## LWCSelect

Shaders/Private/LWCOperations.ush, строка 92 · function

```
FLWCType LWCSelect(FBoolType S,FFloatType Lhs,FLWCType Rhs)
```

AST · строки 92–92

```
92 Возвращает LWCConstructor(select(S, (FFloatType)0, LWCGetTile(Rhs)), select(S, Lhs, Rhs.Offset))
```

<a id="sym-922470"></a>

## LWCSelect

Shaders/Private/LWCOperations.ush, строка 93 · function

```
FLWCType LWCSelect(FBoolType S,FLWCType Lhs,FFloatType Rhs)
```

AST · строки 93–93

```
93 Возвращает LWCConstructor(select(S, LWCGetTile(Lhs), (FFloatType)0), select(S, Lhs.Offset, Rhs))
```

<a id="sym-922471"></a>

## LWCNegate

Shaders/Private/LWCOperations.ush, строка 95 · function

```
FLWCType LWCNegate(FLWCType V)
```

AST · строки 95–95

```
95 Возвращает LWCConstructor(-LWCGetTile(V), -V.Offset)
```

<a id="sym-922472"></a>

## LWCFrac

Shaders/Private/LWCOperations.ush, строка 97 · function

```
FFloatType LWCFrac(FLWCType V)
```

AST · строки 97–101

```
99 Объявляет — FFloatType FracTile = frac(LWCGetTile(V) * UE_LWC_RENDER_TILE_SIZE);
100 Возвращает frac(FracTile + V.Offset)
```

<a id="sym-922473"></a>

## LWCFloor

Shaders/Private/LWCOperations.ush, строка 103 · function

```
FLWCType LWCFloor(FLWCType V)
```

AST · строки 103–103

```
103 Объявляет — FLWCType VN = LWCMakeIntTile(V);
103 Возвращает LWCConstructor(LWCGetTile(VN), floor(VN.Offset))
```

<a id="sym-922474"></a>

## LWCCeil

Shaders/Private/LWCOperations.ush, строка 104 · function

```
FLWCType LWCCeil(FLWCType V)
```

AST · строки 104–104

```
104 Объявляет — FLWCType VN = LWCMakeIntTile(V);
104 Возвращает LWCConstructor(LWCGetTile(VN), ceil(VN.Offset))
```

<a id="sym-922475"></a>

## LWCRound

Shaders/Private/LWCOperations.ush, строка 105 · function

```
FLWCType LWCRound(FLWCType V)
```

AST · строки 105–105

```
105 Объявляет — FLWCType VN = LWCMakeIntTile(V);
105 Возвращает LWCConstructor(LWCGetTile(VN), round(VN.Offset))
```

<a id="sym-922476"></a>

## LWCTrunc

Shaders/Private/LWCOperations.ush, строка 106 · function

```
FLWCType LWCTrunc(FLWCType V)
```

AST · строки 106–106

```
106 Объявляет — FLWCType VN = LWCMakeIntTile(V);
106 Возвращает LWCConstructor(LWCGetTile(VN), trunc(VN.Offset))
```

<a id="sym-922477"></a>

## LWCSign

Shaders/Private/LWCOperations.ush, строка 109 · function

```
FFloatType LWCSign(FLWCType V)
```

AST · строки 109–109

```
109 Возвращает FFloatType(sign(LWCToFloat(V)))
```

<a id="sym-922478"></a>

## LWCSaturate

Shaders/Private/LWCOperations.ush, строка 110 · function

```
FFloatType LWCSaturate(FLWCType V)
```

AST · строки 110–110

```
110 Возвращает saturate(LWCToFloat(V))
```

<a id="sym-922479"></a>

## LWCClampScalar

Shaders/Private/LWCOperations.ush, строка 111 · function

```
FFloatType LWCClampScalar(FLWCType V,float Low,float High)
```

AST · строки 111–111

```
111 Возвращает clamp(LWCToFloat(V), Low, High)
```

<a id="sym-922480"></a>

## LWCMultiply

Shaders/Private/LWCOperations.ush, строка 113 · function

```
FLWCType LWCMultiply(FLWCType Lhs,FLWCType Rhs)
```

AST · строки 113–116

```
115 Возвращает LWCConstructor(LWCGetTile(Lhs) * (LWCGetTile(Rhs) * UE_LWC_RENDER_TILE_SIZE + Rhs.Offset) + LWCGetTile(Rhs) * Lhs.Offset, Lhs.Offset * Rhs.Offset)
```

<a id="sym-922481"></a>

## LWCMultiply

Shaders/Private/LWCOperations.ush, строка 117 · function

```
FLWCType LWCMultiply(FFloatType Lhs,FLWCType Rhs)
```

AST · строки 117–117

```
117 Возвращает LWCConstructor(LWCGetTile(Rhs) * Lhs, Lhs * Rhs.Offset)
```

<a id="sym-922482"></a>

## LWCMultiply

Shaders/Private/LWCOperations.ush, строка 118 · function

```
FLWCType LWCMultiply(FLWCType Lhs,FFloatType Rhs)
```

AST · строки 118–118

```
118 Возвращает LWCConstructor(LWCGetTile(Lhs) * Rhs, Lhs.Offset * Rhs)
```

<a id="sym-922483"></a>

## LWCDivide

Shaders/Private/LWCOperations.ush, строка 120 · function

```
FLWCType LWCDivide(FLWCType Lhs,FLWCType Rhs)
```

AST · строки 120–120

```
120 Возвращает LWCMultiply(Lhs, LWCRcp(Rhs))
```

<a id="sym-922484"></a>

## LWCDivide

Shaders/Private/LWCOperations.ush, строка 121 · function

```
FLWCType LWCDivide(FLWCType Lhs,FFloatType Rhs)
```

AST · строки 121–121

```
121 Возвращает LWCMultiply(Lhs, rcp(Rhs))
```

<a id="sym-922485"></a>

## LWCDivide

Shaders/Private/LWCOperations.ush, строка 122 · function

```
FLWCType LWCDivide(FFloatType Lhs,FLWCType Rhs)
```

AST · строки 122–122

```
122 Возвращает LWCConstructor((FFloatType)0, Lhs * LWCRcp(Rhs))
```

<a id="sym-922486"></a>

## LWCLerp

Shaders/Private/LWCOperations.ush, строка 125 · function

```
FLWCType LWCLerp(FLWCType Lhs,FLWCType Rhs,FFloatType S)
```

AST · строки 125–128

```
127 Возвращает LWCConstructor(lerp(LWCGetTile(Lhs), LWCGetTile(Rhs), S), lerp(Lhs.Offset, Rhs.Offset, S))
```

<a id="sym-922487"></a>

## LWCModulo

Shaders/Private/LWCOperations.ush, строка 130 · function

```
FFloatType LWCModulo(FLWCType Lhs,FFloatType Rhs)
```

AST · строки 130–133

```
132 Возвращает LWCToFloat(LWCSubtract(Lhs, LWCMultiply(LWCTrunc(LWCDivide(Lhs, Rhs)), Rhs)))
```

<a id="sym-922488"></a>

## LWCFmod

Shaders/Private/LWCOperations.ush, строка 135 · function

```
FFloatType LWCFmod(FLWCType Lhs,FFloatType Rhs)
```

AST · строки 135–140

```
137 Возвращает LWCToFloat(LWCSubtract(Lhs, LWCMultiply(LWCTrunc(LWCDivide(Lhs, Rhs)), Rhs)))
```

<a id="sym-922489"></a>

## LWCFmodFloor

Shaders/Private/LWCOperations.ush, строка 141 · function

```
FFloatType LWCFmodFloor(FLWCType Lhs,FFloatType Rhs)
```

AST · строки 141–146

```
143 Возвращает LWCToFloat(LWCSubtract(Lhs, LWCMultiply(LWCFloor(LWCDivide(Lhs, Rhs)), Rhs)))
```

<a id="sym-922490"></a>

## LWCFmodFloorPI

Shaders/Private/LWCOperations.ush, строка 147 · function

```
FFloatType LWCFmodFloorPI(FLWCType V)
```

Возвращает результат LWCFmodFloor с аргументами V, PI. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–151

```
149 Возвращает LWCFmodFloor(V, PI)
```

<a id="sym-922491"></a>

## LWCFmodFloor2PI

Shaders/Private/LWCOperations.ush, строка 152 · function

```
FFloatType LWCFmodFloor2PI(FLWCType V)
```

Возвращает результат LWCFmodFloor с аргументами V, 2.0f * PI. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–156

```
154 Возвращает LWCFmodFloor(V, 2.0f * PI)
```

<a id="sym-922492"></a>

## LWCSin

Shaders/Private/LWCOperations.ush, строка 158 · function

```
FFloatType LWCSin(FLWCType V)
```

AST · строки 158–158

```
158 Возвращает sin(LWCFmodFloor2PI(V))
```

<a id="sym-922493"></a>

## LWCCos

Shaders/Private/LWCOperations.ush, строка 159 · function

```
FFloatType LWCCos(FLWCType V)
```

AST · строки 159–159

```
159 Возвращает cos(LWCFmodFloor2PI(V))
```

<a id="sym-922494"></a>

## LWCTan

Shaders/Private/LWCOperations.ush, строка 160 · function

```
FFloatType LWCTan(FLWCType V)
```

AST · строки 160–160

```
160 Возвращает tan(LWCFmodFloorPI(V))
```

<a id="sym-922495"></a>

## LWCASin

Shaders/Private/LWCOperations.ush, строка 161 · function

```
FFloatType LWCASin(FLWCType V)
```

AST · строки 161–161

```
161 Возвращает asin(LWCClampScalar(V, -1.0f, 1.0f))
```

<a id="sym-922496"></a>

## LWCACos

Shaders/Private/LWCOperations.ush, строка 162 · function

```
FFloatType LWCACos(FLWCType V)
```

AST · строки 162–162

```
162 Возвращает acos(LWCClampScalar(V, -1.0f, 1.0f))
```

<a id="sym-922497"></a>

## LWCATan

Shaders/Private/LWCOperations.ush, строка 163 · function

```
FFloatType LWCATan(FLWCType V)
```

AST · строки 163–163

```
163 Возвращает atan(LWCClampScalar(V, -0.5f*PI, 0.5f*PI))
```

<a id="sym-922498"></a>

## LWCSmoothStep

Shaders/Private/LWCOperations.ush, строка 165 · function

```
FFloatType LWCSmoothStep(FLWCType Lhs,FLWCType Rhs,FLWCType S)
```

AST · строки 165–169

```
167 Объявляет — FFloatType t = LWCSaturate(LWCDivide(LWCSubtract(S, Lhs), LWCSubtract(Rhs, Lhs)));
168 Возвращает t*t*(3.0f - (2.0f*t))
```

<a id="sym-922499"></a>

## LWCMin

Shaders/Private/LWCOperations.ush, строка 171 · function

```
FLWCType LWCMin(FLWCType Lhs,FLWCType Rhs)
```

AST · строки 171–171

```
171 Возвращает LWCSelect(LWCLess(Lhs, Rhs), Lhs, Rhs)
```

<a id="sym-922500"></a>

## LWCMin

Shaders/Private/LWCOperations.ush, строка 172 · function

```
FLWCType LWCMin(FFloatType Lhs,FLWCType Rhs)
```

AST · строки 172–172

```
172 Возвращает LWCSelect(LWCLess(Lhs, Rhs), Lhs, Rhs)
```

<a id="sym-922501"></a>

## LWCMin

Shaders/Private/LWCOperations.ush, строка 173 · function

```
FLWCType LWCMin(FLWCType Lhs,FFloatType Rhs)
```

AST · строки 173–173

```
173 Возвращает LWCSelect(LWCLess(Lhs, Rhs), Lhs, Rhs)
```

<a id="sym-922502"></a>

## LWCMax

Shaders/Private/LWCOperations.ush, строка 174 · function

```
FLWCType LWCMax(FLWCType Lhs,FLWCType Rhs)
```

AST · строки 174–174

```
174 Возвращает LWCSelect(LWCGreater(Lhs, Rhs), Lhs, Rhs)
```

<a id="sym-922503"></a>

## LWCMax

Shaders/Private/LWCOperations.ush, строка 175 · function

```
FLWCType LWCMax(FFloatType Lhs,FLWCType Rhs)
```

AST · строки 175–175

```
175 Возвращает LWCSelect(LWCGreater(Lhs, Rhs), Lhs, Rhs)
```

<a id="sym-922504"></a>

## LWCMax

Shaders/Private/LWCOperations.ush, строка 176 · function

```
FLWCType LWCMax(FLWCType Lhs,FFloatType Rhs)
```

AST · строки 176–176

```
176 Возвращает LWCSelect(LWCGreater(Lhs, Rhs), Lhs, Rhs)
```

<a id="sym-922505"></a>

## LWCClamp

Shaders/Private/LWCOperations.ush, строка 179 · function

```
FLWCType LWCClamp(FLWCType X,FLWCType A,FLWCType B)
```

AST · строки 179–182

```
181 Возвращает LWCMin(LWCMax(X, A), B)
```

<a id="sym-922506"></a>

## LWCAbs

Shaders/Private/LWCOperations.ush, строка 184 · function

```
FLWCType LWCAbs(FLWCType V)
```

AST · строки 184–184

```
184 Возвращает LWCSelect(LWCLess(V, (FFloatType)0), LWCNegate(V), V)
```

<a id="sym-922507"></a>

## LWCStep

Shaders/Private/LWCOperations.ush, строка 186 · function

```
FFloatType LWCStep(FLWCType Lhs,FLWCType Rhs)
```

AST · строки 186–186

```
186 Возвращает select(LWCGreaterEqual(Rhs, Lhs), (FFloatType)1.0f, (FFloatType)0.0f)
```

<a id="sym-922508"></a>

## LWCStep

Shaders/Private/LWCOperations.ush, строка 187 · function

```
FFloatType LWCStep(FLWCType Lhs,FFloatType Rhs)
```

AST · строки 187–187

```
187 Возвращает select(LWCGreaterEqual(Rhs, Lhs), (FFloatType)1.0f, (FFloatType)0.0f)
```

<a id="sym-922509"></a>

## LWCStep

Shaders/Private/LWCOperations.ush, строка 188 · function

```
FFloatType LWCStep(FFloatType Lhs,FLWCType Rhs)
```

AST · строки 188–188

```
188 Возвращает select(LWCGreaterEqual(Rhs, Lhs), (FFloatType)1.0f, (FFloatType)0.0f)
```

<a id="sym-922510"></a>

## LWCSquareScaled

Shaders/Private/LWCOperations.ush, строка 191 · function

```
FLWCType LWCSquareScaled(FLWCType V)
```

AST · строки 191–195

```
193 Объявляет — FFloatType OffsetScaled = V.Offset * UE_LWC_RENDER_TILE_SIZE_RCP;
194 Возвращает LWCConstructor(LWCGetTile(V) * (LWCGetTile(V) + OffsetScaled * 2.0f), V.Offset * OffsetScaled)
```

<a id="sym-922511"></a>

## PackHeight

Shaders/Private/Landscape/LandscapeCommon.ush, строка 27 · function

```
float2 PackHeight(float InHeight)
```

AST · строки 27–31

```
29 Объявляет — uint PackedHeight = (uint) clamp(round(InHeight), 0.0f, 65535.0f);
30 Возвращает float2((float)(PackedHeight >> 8) / 255.0, (float)(PackedHeight & 0xFF) / 255.0)
```

<a id="sym-922512"></a>

## UnpackHeight

Shaders/Private/Landscape/LandscapeCommon.ush, строка 33 · function

```
float UnpackHeight(float2 InPackedHeight)
```

AST · строки 33–41

```
40 Возвращает (InPackedHeight.r * 256 + InPackedHeight.g) * 255
```

<a id="sym-922513"></a>

## PackHeightAlpha

Shaders/Private/Landscape/LandscapeCommon.ush, строка 44 · function

```
float2 PackHeightAlpha(float InAlpha,uint InAlphaFlags)
```

AST · строки 44–49

```
46 Объявляет — uint PackedAlpha = (uint)clamp(InAlpha * 65535.0f, 0.0f, 65535.0f);
47 Объявляет — uint PackedFlags = InAlphaFlags & 0x3;
48 Возвращает float2((float)(PackedAlpha >> 8) / 255.0f, (float)((PackedAlpha & 0xFC) | PackedFlags) / 255.0)
```

<a id="sym-922514"></a>

## UnpackHeightAlpha

Shaders/Private/Landscape/LandscapeCommon.ush, строка 51 · function

```
void UnpackHeightAlpha(float2 InPackedAlpha,out float OutAlpha,out uint OutFlags)
```

AST · строки 51–59

```
53 Объявляет — uint AlphaWithFlags = ((uint)round(InPackedAlpha.r * 255.0f) << 8) | (uint)round(InPackedAlpha.g * 255.0f);
55 Объявляет — uint ExtractedAlpha = (AlphaWithFlags >> 2);
56 Записывает в OutAlpha значение (float)ExtractedAlpha / (float)((1 << 14) - 1)
58 Записывает в OutFlags значение AlphaWithFlags & 0x3
```

<a id="sym-922515"></a>

## PackWeight

Shaders/Private/Landscape/LandscapeCommon.ush, строка 63 · function

```
float2 PackWeight(float InWeight)
```

AST · строки 63–67

```
65 Объявляет — uint PackedWeight = (uint) clamp(round(InWeight * 65535.0f), 0.0f, 65535.0f);
66 Возвращает float2((float)(PackedWeight >> 8) / 255.0f, (float)(PackedWeight & 0xFF) / 255.0f)
```

<a id="sym-922516"></a>

## UnpackWeight

Shaders/Private/Landscape/LandscapeCommon.ush, строка 69 · function

```
float UnpackWeight(float2 InPackedWeight)
```

AST · строки 69–72

```
71 Возвращает ((InPackedWeight.r * 256 + InPackedWeight.g) * 255) / 65535.0f
```

<a id="sym-922517"></a>

## PackWeightAlpha

Shaders/Private/Landscape/LandscapeCommon.ush, строка 75 · function

```
float2 PackWeightAlpha(float InAlpha,uint InAlphaFlags)
```

AST · строки 75–80

```
77 Объявляет — uint PackedAlpha = (uint)clamp(InAlpha * 65535.0f, 0.0f, 65535.0f);
78 Объявляет — uint PackedFlags = InAlphaFlags & 0x3;
79 Возвращает float2((float)(PackedAlpha >> 8) / 255.0, (float)((PackedAlpha & 0xFC) | PackedFlags) / 255.0)
```

<a id="sym-922518"></a>

## UnpackWeightAlpha

Shaders/Private/Landscape/LandscapeCommon.ush, строка 82 · function

```
void UnpackWeightAlpha(float2 InPackedAlpha,out float OutAlpha,out uint OutFlags)
```

AST · строки 82–90

```
84 Объявляет — uint AlphaWithFlags = ((uint)round(InPackedAlpha.r * 255.0f) << 8) | (uint)round(InPackedAlpha.g * 255.0f);
86 Объявляет — uint ExtractedAlpha = (AlphaWithFlags >> 2);
87 Записывает в OutAlpha значение (float)ExtractedAlpha / (float)((1 << 14) - 1)
89 Записывает в OutFlags значение AlphaWithFlags & 0x3
```

<a id="sym-922519"></a>

## ComputeNullableTriangleNormal

Shaders/Private/Landscape/LandscapeCommon.ush, строка 96 · function

```
float3 ComputeNullableTriangleNormal(float4 InPoint0,float4 InPoint1,float4 InPoint2)
```

AST · строки 96–100

```
98 Объявляет — float3 Normal = normalize(cross(InPoint0.xyz - InPoint1.xyz, InPoint1.xyz - InPoint2.xyz));
99 Возвращает Normal * InPoint0.w * InPoint1.w * InPoint2.w
```

<a id="sym-922520"></a>

## ExtractAlpha

Shaders/Private/Landscape/LandscapeEditLayersHeightmaps.usf, строка 60 · function

```
float ExtractAlpha(float2 InPackedAlpha)
```

AST · строки 60–65

```
62 Объявляет — int AlphaWithFlags = ((int) round(InPackedAlpha.r * 255.0f) << 8) | (int) round(InPackedAlpha.g * 255.0f);
63 Объявляет — int Alpha = AlphaWithFlags & 0xFFFC;
64 Возвращает float(Alpha) / 65532.0f
```

<a id="sym-922521"></a>

## ScaleHeight

Shaders/Private/Landscape/LandscapeEditLayersHeightmaps.usf, строка 69 · function

```
float ScaleHeight(float InHeight)
```

AST · строки 69–72

```
71 Возвращает (InHeight - LANDSCAPE_MID_VALUE) * InLandscapeGridScale.z * TERRAIN_ZSCALE
```

<a id="sym-922522"></a>

## ExtractAndScaleHeight

Shaders/Private/Landscape/LandscapeEditLayersHeightmaps.usf, строка 74 · function

```
float ExtractAndScaleHeight(float2 InPackedHeight)
```

AST · строки 74–77

```
76 Возвращает ScaleHeight(UnpackHeight(InPackedHeight))
```

<a id="sym-922523"></a>

## UnscaleHeight

Shaders/Private/Landscape/LandscapeEditLayersHeightmaps.usf, строка 79 · function

```
float UnscaleHeight(float InScaledHeight)
```

AST · строки 79–82

```
81 Возвращает (InScaledHeight / InLandscapeGridScale.z / TERRAIN_ZSCALE) + LANDSCAPE_MID_VALUE
```

<a id="sym-922524"></a>

## ExtractSampleInfo

Shaders/Private/Landscape/LandscapeEditLayersHeightmaps.usf, строка 84 · function

```
float4 ExtractSampleInfo(int2 InTextureCoordinates,float2 InPackedHeight)
```

AST · строки 84–91

```
87 Объявляет — int bIsValidSample = (int)(all(InTextureCoordinates >= 0) && all(InTextureCoordinates < (int2)InTextureSize.xy));
88 Объявляет — uint ComponentId = asuint(InComponentIdTexture.Load(int3(InTextureCoordinates, 0)).x);
89 Обновляет bIsValidSample операцией &= с (ComponentId != INDEX_NONE)
90 Возвращает float4((InTextureCoordinates + 0.5f) * InLandscapeGridScale.xy, ExtractAndScaleHeight(InPackedHeight), bIsValidSample)
```

<a id="sym-922525"></a>

## FOREACH_SOURCETEXTURE

Shaders/Private/Landscape/LandscapeEditLayersUtils.usf, строка 104 · prototype

```
FOREACH_SOURCETEXTURE(DECLARE_SOURCE_TEXTURE)
```

[Одноимённые определения макроса](macros.md#macro-557)

<a id="sym-922526"></a>

## GetSourceTextureColor

Shaders/Private/Landscape/LandscapeEditLayersUtils.usf, строка 142 · function

```
float4 GetSourceTextureColor(uint SourceTextureIndex,float2 SourceUV)
```

AST · строки 142–156

```
147 Вложенное определение — BRANCH
```

<a id="sym-922527"></a>

## IsPremultipliedAlphaWeightBlendedTargetLayer

Shaders/Private/Landscape/LandscapeEditLayersWeightmaps.usf, строка 105 · function

```
bool IsPremultipliedAlphaWeightBlendedTargetLayer(FMergeEditLayerTargetLayerInfo InTargetLayerInfo)
```

AST · строки 105–112

```
107 Возвращает (InTargetLayerInfo.Flags & EWEIGHTMAPTARGETLAYERFLAGS_ISPREMULTIPLIEDALPHAWEIGHTBLENDED) // For the visibility layer, deactivate weight blending altogether : && ((InTargetLayerInfo.Flags & EWEIGHTMAPTARGETLAYERFLAGS_ISVISIBILITYLAYER) == 0) // Some layers are absent from the batch, they should be skipped from blending too : && ((InTargetLayerInfo.Flags & EWEIGHTMAPTARGETLAYERFLAGS_SKIP) == 0)
```

<a id="sym-922528"></a>

## IsWeightBlendedTargetLayer

Shaders/Private/Landscape/LandscapeEditLayersWeightmaps.usf, строка 116 · function

```
bool IsWeightBlendedTargetLayer(FFinalWeightBlendingTargetLayerInfo InTargetLayerInfo)
```

AST · строки 116–123

```
118 Возвращает (InTargetLayerInfo.Flags & EWEIGHTMAPTARGETLAYERFLAGS_ISWEIGHTBLENDED) // For the visibility layer, deactivate weight blending altogether : && ((InTargetLayerInfo.Flags & EWEIGHTMAPTARGETLAYERFLAGS_ISVISIBILITYLAYER) == 0) // Some layers are absent from the batch, they should be skipped from blending too : && ((InTargetLayerInfo.Flags & EWEIGHTMAPTARGETLAYERFLAGS_SKIP) == 0)
```

<a id="sym-922529"></a>

## PerformPremultipliedAlphaBlending

Shaders/Private/Landscape/LandscapeEditLayersWeightmaps.usf, строка 131 · function

```
float PerformPremultipliedAlphaBlending(float InPreviousLayersWeight,float InCurrentLayerWeight,float InPremultipliedAlphaBlendGroupWeightSum)
```

AST · строки 131–138

```
133 Возвращает // Previous layers contribution, balanced with the relative weight of other blended target layers InPreviousLayersWeight * (1.0f - min(InPremultipliedAlphaBlendGroupWeightSum, 1.0f)) // Current layer contribution, balanced with the relative weight of other blended target layers + InEditLayerAlpha * InCurrentLayerWeight / max(InPremultipliedAlphaBlendGroupWeightSum, 1.0f)
```

<a id="sym-922530"></a>

## check

Shaders/Private/Landscape/LandscapeEditLayersWeightmaps.usf, строка 214 · prototype

```
check(false)
```

Вхождение вызова · строки 214–214

```
214 В теле другой функции вызывается check(false). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922531"></a>

## check

Shaders/Private/Landscape/LandscapeEditLayersWeightmaps.usf, строка 292 · prototype

```
check(false)
```

Вхождение вызова · строки 292–292

```
292 В теле другой функции вызывается check(false). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922532"></a>

## check

Shaders/Private/Landscape/LandscapeEditLayersWeightmaps.usf, строка 298 · prototype

```
check(false)
```

Вхождение вызова · строки 298–298

```
298 В теле другой функции вызывается check(false). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922533"></a>

## check

Shaders/Private/Landscape/LandscapeEditLayersWeightmaps.usf, строка 344 · prototype

```
check(false)
```

Вхождение вызова · строки 344–344

```
344 В теле другой функции вызывается check(false). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922534"></a>

## VSMain

Shaders/Private/LandscapeGrassWeight.usf, строка 22 · function

```
void VSMain(FVertexFactoryInput Input,out FLandscapeGrassWeightInterpolantsVSToPS Output)
```

AST · строки 22–52

```
27 Записывает в ResolvedView значение ResolveView()
29 Объявляет — FVertexFactoryIntermediates VFIntermediates = GetVertexFactoryIntermediates(Input);
30 Объявляет — float4 WorldPosition = VertexFactoryGetWorldPosition(Input, VFIntermediates);
31 Объявляет — half3x3 TangentToLocal = VertexFactoryGetTangentToLocal(Input, VFIntermediates);
33 Объявляет — FMaterialVertexParameters VertexParameters = GetMaterialVertexParameters(Input, VFIntermediates, WorldPosition.xyz, TangentToLocal);
39 Объявляет — float3 WPO = GetMaterialWorldPositionOffset(VertexParameters);
40 Записывает в WPO значение DFMultiplyVector(WPO, VertexFactoryGetWorldToLocal(VFIntermediates)) * float3(0, 0, 1)
41 Записывает в WPO значение DFMultiplyVector(WPO, VertexFactoryGetLocalToWorld(VFIntermediates))
42 Обновляет WorldPosition.xyz операцией += с WPO
43 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
44   Объявляет — FDFVector3 AbsoluteWorldPosition = DFFastSubtract(WorldPosition.xyz, ResolvedView.PreViewTranslation);
45   Записывает в Output.LocalPosZ значение DFMultiplyAffineDemote(AbsoluteWorldPosition, VertexFactoryGetWorldToLocal(VFIntermediates)).z
47 Записывает в Output.FactoryInterpolants значение VertexFactoryGetInterpolantsVSToPS(Input, VFIntermediates, VertexParameters)
49 Объявляет — float4 RasterizedWorldPosition = VertexFactoryGetRasterizedWorldPosition(Input, VFIntermediates, WorldPosition);
50 Записывает в Output.PositionPreOffset значение mul(RasterizedWorldPosition, ResolvedView.TranslatedWorldToClip)
51 Записывает в Output.Position значение Output.PositionPreOffset + float4(RenderOffset, 0, 0)
```

<a id="sym-922535"></a>

## FourBitsMaskToChannelMask

Shaders/Private/LandscapeGrassWeight.usf, строка 60 · function

```
float4 FourBitsMaskToChannelMask(uint FourBitsMask)
```

AST · строки 60–67

```
62 Возвращает float4( (FourBitsMask >> 0) & 1u, (FourBitsMask >> 1) & 1u, (FourBitsMask >> 2) & 1u, (FourBitsMask >> 3) & 1u)
```

<a id="sym-922536"></a>

## GrassWeightIndexToFourBitsMask

Shaders/Private/LandscapeGrassWeight.usf, строка 71 · function

```
uint GrassWeightIndexToFourBitsMask(uint GrassWeightIndex)
```

AST · строки 71–74

```
73 Возвращает (PerGrassWeightChannelMask[GrassWeightIndex / 8] >> ((GrassWeightIndex % 8) * 4)) & 0xf
```

<a id="sym-922537"></a>

## CalcMaterialParameters

Shaders/Private/LandscapeGrassWeight.usf, строка 93 · prototype

```
CalcMaterialParameters(MaterialParameters,PixelMaterialInputs,SvPositionPreOffset,bIsFrontFace)
```

Вхождение вызова · строки 93–93

```
93 В теле другой функции вызывается CalcMaterialParameters(MaterialParameters, PixelMaterialInputs, SvPositionPreOffset, bIsFrontFace). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922538"></a>

## VSMain

Shaders/Private/LandscapePhysicalMaterial.usf, строка 20 · function

```
void VSMain(FVertexFactoryInput Input,out FLandscapeGrassWeightInterpolantsVSToPS Output)
```

AST · строки 20–35

```
25 Записывает в ResolvedView значение ResolveView()
27 Объявляет — FVertexFactoryIntermediates VFIntermediates = GetVertexFactoryIntermediates(Input);
28 Объявляет — float4 WorldPosition = VertexFactoryGetWorldPosition(Input, VFIntermediates);
29 Объявляет — float4 RasterizedWorldPosition = VertexFactoryGetRasterizedWorldPosition(Input, VFIntermediates, WorldPosition);
30 Записывает в Output.Position значение mul(RasterizedWorldPosition, ResolvedView.TranslatedWorldToClip)
32 Объявляет — half3x3 TangentToLocal = VertexFactoryGetTangentToLocal(Input, VFIntermediates);
33 Объявляет — FMaterialVertexParameters VertexParameters = GetMaterialVertexParameters(Input, VFIntermediates, WorldPosition.xyz, TangentToLocal);
34 Записывает в Output.FactoryInterpolants значение VertexFactoryGetInterpolantsVSToPS(Input, VFIntermediates, VertexParameters)
```

<a id="sym-922539"></a>

## UpdateDominantMaterial

Shaders/Private/LandscapePhysicalMaterial.usf, строка 39 · function

```
float2 UpdateDominantMaterial(in float Index,in float Contribution,in float2 DominantMaterial)
```

AST · строки 39–47

```
41 Если (Contribution > DominantMaterial.y)
43   Записывает в DominantMaterial.x значение Index + 1
44   Записывает в DominantMaterial.y значение Contribution
46 Возвращает DominantMaterial
```

<a id="sym-922540"></a>

## CalcMaterialParameters

Shaders/Private/LandscapePhysicalMaterial.usf, строка 62 · prototype

```
CalcMaterialParameters(MaterialParameters,PixelMaterialInputs,SvPosition,bIsFrontFace)
```

Вхождение вызова · строки 62–62

```
62 В теле другой функции вызывается CalcMaterialParameters(MaterialParameters, PixelMaterialInputs, SvPosition, bIsFrontFace). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922541"></a>

## GetComponentLinearIndex

Shaders/Private/LandscapeVertexFactory.ush, строка 20 · function

```
int GetComponentLinearIndex()
```

AST · строки 20–28

```
22 Ветка препроцессора — #if FIXED_GRID
24   Возвращает 0
25   Ветка препроцессора — #else
26     Возвращает (LandscapeParameters.ComponentBaseY - LandscapeContinuousLODParameters.Min.y) * LandscapeContinuousLODParameters.Size.x + (LandscapeParameters.ComponentBaseX - LandscapeContinuousLODParameters.Min.x)
```

<a id="sym-922542"></a>

## GetViewLODData

Shaders/Private/LandscapeVertexFactory.ush, строка 30 · function

```
float GetViewLODData(uint ComponentIndex)
```

AST · строки 30–39

```
32 Ветка препроцессора — #if FIXED_GRID
34   Возвращает 0
35   Ветка препроцессора — #else
36     Объявляет — const int AbsoluteSectionLODIndex = View.LandscapeIndirection[LandscapeContinuousLODParameters.LandscapeIndex] + ComponentIndex;
37     Возвращает View.LandscapePerComponentData[AbsoluteSectionLODIndex]
```

<a id="sym-922543"></a>

## GetSectionLod

Shaders/Private/LandscapeVertexFactory.ush, строка 42 · function

```
float GetSectionLod(uint ComponentIndex)
```

AST · строки 42–55

```
44 Ветка препроцессора — #if FIXED_GRID
46   Возвращает LandscapeFixedGrid.LodValues.x
47   Ветка препроцессора — #else
48     Ветка препроцессора — #if RAYTRACING_DYNAMIC_GEOMETRY_CONVERTER
49       Объявляет — int LODBias = LandscapeParameters.RayTracingLODBias;
50       Ветка препроцессора — #else
51         Объявляет — int LODBias = View.FarShadowStaticMeshLODBias;
53     Возвращает min(GetViewLODData(ComponentIndex) + LODBias, LandscapeParameters.LastLOD)
```

<a id="sym-922544"></a>

## GetLodValues

Shaders/Private/LandscapeVertexFactory.ush, строка 63 · function

```
float4 GetLodValues(uint ComponentIndex)
```

AST · строки 63–74

```
65 Ветка препроцессора — #if FIXED_GRID
67   Возвращает LandscapeFixedGrid.LodValues
68   Ветка препроцессора — #else
70     Объявляет — uint Lod = (uint)floor(GetSectionLod(ComponentIndex));
71     Объявляет — float LodSubSectionSizeQuads = (float)((LandscapeParameters.SubsectionSizeVerts >> Lod) - 1);
72     Возвращает float4(Lod, 0, LodSubSectionSizeQuads, rcp(LodSubSectionSizeQuads))
```

<a id="sym-922545"></a>

## GetRayTracingSectionVertCountForLOD

Shaders/Private/LandscapeVertexFactory.ush, строка 76 · function

```
uint GetRayTracingSectionVertCountForLOD(uint ComponentIndex)
```

AST · строки 76–80

```
78 Объявляет — uint Lod = (uint)floor(GetSectionLod(ComponentIndex));
79 Возвращает ((LandscapeParameters.RayTracingSectionSizeVerts >> Lod) + 1)
```

<a id="sym-922546"></a>

## GetLodBias

Shaders/Private/LandscapeVertexFactory.ush, строка 86 · function

```
float GetLodBias(uint ComponentIndex)
```

AST · строки 86–94

```
88 Ветка препроцессора — #if FIXED_GRID
90   Возвращает 0
91   Ветка препроцессора — #else
92     Возвращает LandscapeContinuousLODParameters.SectionLODBias[ComponentIndex]
```

<a id="sym-922547"></a>

## GetNeighborSectionLodFromOffset

Shaders/Private/LandscapeVertexFactory.ush, строка 98 · function

```
float GetNeighborSectionLodFromOffset(int2 NeighborOffset,float CenterLOD)
```

AST · строки 98–118

```
100 Ветка препроцессора — #if FIXED_GRID
102   Возвращает LandscapeFixedGrid.LodValues.x
103   Ветка препроцессора — #else // !FIXED_GRID
105     Объявляет — int2 NeighborPos = NeighborOffset + int2(LandscapeParameters.ComponentBaseX, LandscapeParameters.ComponentBaseY);
106     Записывает в NeighborPos значение max(LandscapeContinuousLODParameters.Min , NeighborPos)
107     Записывает в NeighborPos значение min(LandscapeContinuousLODParameters.Min + LandscapeContinuousLODParameters.Size - int2(1, 1), NeighborPos)
110     Объявляет — uint NeighborComponentIndex = (NeighborPos.y - LandscapeContinuousLODParameters.Min.y) * LandscapeContinuousLODParameters.Size.x + (NeighborPos.x - LandscapeContinuousLODParameters.Min.x);
111     Объявляет — float NeighborLOD = GetSectionLod(NeighborComponentIndex);
114     Объявляет — float EdgeLOD = max(CenterLOD, NeighborLOD);
116     Возвращает EdgeLOD
```

<a id="sym-922548"></a>

## CalcLOD

Shaders/Private/LandscapeVertexFactory.ush, строка 121 · function

```
float CalcLOD(uint ComponentIndex,float2 xyLocalToSubsection,float2 Subsection)
```

AST · строки 121–150

```
123 Ветка препроцессора — #if FIXED_GRID
125   Возвращает LandscapeFixedGrid.LodValues.x
126   Ветка препроцессора — #else
127     Объявляет — float2 xy = (xyLocalToSubsection + Subsection) / LandscapeParameters.NumSubsections;
130     Объявляет — float2 Delta = xy * 2 - 1;
131     Объявляет — float2 AbsDelta = abs(Delta);
132     Объявляет — float LB = max(AbsDelta.x, AbsDelta.y);
135     Объявляет — float k = LandscapeParameters.InvLODBlendRange;
136     Записывает в LB значение saturate(1 - (1-LB) * k)
139     Объявляет — int2 NeighborOffset = (AbsDelta.x > AbsDelta.y) ? int2(sign(Delta.x), 0) : int2(0, sign(Delta.y));
142     Объявляет — float CenterLod = GetSectionLod(ComponentIndex);
143     Объявляет — float NeighborLod = GetNeighborSectionLodFromOffset(NeighborOffset, CenterLod);
146     Объявляет — float LODCalculated = (1-LB) * CenterLod + LB * NeighborLod;
148     Возвращает LODCalculated
```

<a id="sym-922549"></a>

## LoadVertexFactoryInputForHGS

Shaders/Private/LandscapeVertexFactory.ush, строка 177 · function

```
FVertexFactoryInput LoadVertexFactoryInputForHGS(uint TriangleIndex,int VertexIndex)
```

AST · строки 177–211

```
179 Объявляет — FVertexFactoryInput Input;
181 Объявляет — uint RTSectionSizeVertsCurrentLOD = GetRayTracingSectionVertCountForLOD(GetComponentLinearIndex());
182 Объявляет — uint RTSectionSizeQuadsCurrentLOD = RTSectionSizeVertsCurrentLOD - 1;
183 Объявляет — uint NumRayTracingSections = LandscapeParameters.NumRayTracingSections;
185 Объявляет — float RTSectionSizeScaler = (RTSectionSizeQuadsCurrentLOD - 1.0f / NumRayTracingSections) / RTSectionSizeQuadsCurrentLOD ;
187 Ветка препроцессора — #if 1
188   Объявляет — FTriangleBaseAttributes Tri = LoadTriangleBaseAttributes(TriangleIndex);
189   Объявляет — uint VertexId = Tri.Indices[VertexIndex];
190   Ветка препроцессора — #else
191     Объявляет — uint QuadId = TriangleIndex / 2;
192     Объявляет — uint QuadX = QuadId % RTSectionSizeQuadsCurrentLOD;
193     Объявляет — uint QuadY = QuadId / RTSectionSizeQuadsCurrentLOD;
194     Объявляет — uint i00 = (QuadX + 0) + (QuadY + 0) * RTSectionSizeVertsCurrentLOD;
195     Объявляет — uint i10 = (QuadX + 1) + (QuadY + 0) * RTSectionSizeVertsCurrentLOD;
196     Объявляет — uint i11 = (QuadX + 1) + (QuadY + 1) * RTSectionSizeVertsCurrentLOD;
197     Объявляет — uint i01 = (QuadX + 0) + (QuadY + 1) * RTSectionSizeVertsCurrentLOD;
198     Объявляет — uint Indices[6] = {i00, i11, i10, i00, i01, i10};
199     Объявляет — uint VertexId = Indices[TriangleIndex % 2 * 3 + VertexIndex];
203 Вызывает VF_GPUSCENE_SET_INPUT_FOR_RT(Input, GetInstanceUserData(), 0U)
205 Записывает в Input.Position.x значение (VertexId % RTSectionSizeVertsCurrentLOD + LandscapeMVF.RayTracingSectionXY.x * RTSectionSizeQuadsCurrentLOD) * RTSectionSizeScaler
206 Записывает в Input.Position.y значение (VertexId / RTSectionSizeVertsCurrentLOD + LandscapeMVF.RayTracingSectionXY.y * RTSectionSizeQuadsCurrentLOD) * RTSectionSizeScaler
207 Записывает в Input.Position.z значение LandscapeMVF.SubXY.x
208 Записывает в Input.Position.w значение LandscapeMVF.SubXY.y
210 Возвращает Input
```

<a id="sym-922550"></a>

## LoadVertexFactoryInputForDynamicUpdate

Shaders/Private/LandscapeVertexFactory.ush, строка 215 · function

```
FVertexFactoryInput LoadVertexFactoryInputForDynamicUpdate(uint TriangleIndex,int VertexIndex,uint PrimitiveId,uint DrawInstanceId)
```

AST · строки 215–236

```
217 Объявляет — FVertexFactoryInput Input = (FVertexFactoryInput)0;
219 Объявляет — uint RTSectionSizeVertsCurrentLOD = GetRayTracingSectionVertCountForLOD(GetComponentLinearIndex());
220 Объявляет — uint RTSectionSizeQuadsCurrentLOD = RTSectionSizeVertsCurrentLOD - 1;
221 Объявляет — uint NumRayTracingSections = LandscapeParameters.NumRayTracingSections;
223 Объявляет — float RTSectionSizeScaler = (RTSectionSizeQuadsCurrentLOD - 1.0f / NumRayTracingSections) / RTSectionSizeQuadsCurrentLOD ;
225 Объявляет — uint VertexId = TriangleIndex * 3 + VertexIndex;
227 Записывает в Input.Position.x значение (VertexId % RTSectionSizeVertsCurrentLOD + LandscapeMVF.RayTracingSectionXY.x * RTSectionSizeQuadsCurrentLOD) * RTSectionSizeScaler
228 Записывает в Input.Position.y значение (VertexId / RTSectionSizeVertsCurrentLOD + LandscapeMVF.RayTracingSectionXY.y * RTSectionSizeQuadsCurrentLOD) * RTSectionSizeScaler
229 Записывает в Input.Position.z значение LandscapeMVF.SubXY.x
230 Записывает в Input.Position.w значение LandscapeMVF.SubXY.y
232 Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveData(PrimitiveId);
233 Вызывает VF_GPUSCENE_SET_INPUT_FOR_RT(Input, PrimitiveData.InstanceSceneDataOffset + DrawInstanceId, DrawInstanceId)
235 Возвращает Input
```

<a id="sym-922551"></a>

## GetNumRayTracingDynamicMeshVerticesIndirect

Shaders/Private/LandscapeVertexFactory.ush, строка 238 · function

```
uint GetNumRayTracingDynamicMeshVerticesIndirect()
```

AST · строки 238–241

```
240 Возвращает 0
```

<a id="sym-922552"></a>

## GetUV

Shaders/Private/LandscapeVertexFactory.ush, строка 265 · function

```
float2 GetUV(FVertexFactoryInterpolantsVSToPS Interpolants,int UVIndex)
```

AST · строки 265–268

```
267 Возвращает 0
```

<a id="sym-922553"></a>

## VertexFactoryGetRayTracingTextureCoordinate

Shaders/Private/LandscapeVertexFactory.ush, строка 296 · function

```
float2 VertexFactoryGetRayTracingTextureCoordinate(FVertexFactoryRayTracingInterpolants Interpolants)
```

AST · строки 296–299

```
298 Возвращает Interpolants.InterpolantsVSToPS.WeightHeightMapTexCoord.zw
```

<a id="sym-922554"></a>

## VertexFactoryAssignInterpolants

Shaders/Private/LandscapeVertexFactory.ush, строка 302 · function

```
FVertexFactoryInterpolantsVSToPS VertexFactoryAssignInterpolants(FVertexFactoryRayTracingInterpolants Input)
```

AST · строки 302–305

```
304 Возвращает Input.InterpolantsVSToPS
```

<a id="sym-922555"></a>

## GetPrimitiveData

Shaders/Private/LandscapeVertexFactory.ush, строка 319 · function

```
FPrimitiveSceneData GetPrimitiveData(FVertexFactoryIntermediates Intermediates)
```

AST · строки 319–322

```
321 Возвращает Intermediates.SceneData.Primitive
```

<a id="sym-922556"></a>

## GetInstanceData

Shaders/Private/LandscapeVertexFactory.ush, строка 324 · function

```
FInstanceSceneData GetInstanceData(FVertexFactoryIntermediates Intermediates)
```

AST · строки 324–327

```
326 Возвращает Intermediates.SceneData.InstanceData
```

<a id="sym-922557"></a>

## GetLocalPosition

Shaders/Private/LandscapeVertexFactory.ush, строка 329 · function

```
float3 GetLocalPosition(FVertexFactoryIntermediates Intermediates)
```

AST · строки 329–332

```
331 Возвращает Intermediates.LocalPosition+float3(Intermediates.InputPosition.zw * LandscapeParameters.SubsectionOffsetParams.ww,0)
```

<a id="sym-922558"></a>

## VertexFactoryGetWorldPosition

Shaders/Private/LandscapeVertexFactory.ush, строка 334 · function

```
float4 VertexFactoryGetWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 334–338

```
336 Объявляет — FDFMatrix LocalToWorld = GetInstanceData(Intermediates).LocalToWorld;
337 Возвращает TransformLocalToTranslatedWorld(GetLocalPosition(Intermediates), LocalToWorld)
```

<a id="sym-922559"></a>

## VertexFactoryGetInstanceSpacePosition

Shaders/Private/LandscapeVertexFactory.ush, строка 340 · function

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Возвращает результат GetLocalPosition с аргументами Intermediates. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–343

```
342 Возвращает GetLocalPosition(Intermediates)
```

<a id="sym-922560"></a>

## VertexFactoryGetWorldNormal

Shaders/Private/LandscapeVertexFactory.ush, строка 345 · function

```
float3 VertexFactoryGetWorldNormal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 345–348

```
347 Возвращает Intermediates.WorldNormal
```

<a id="sym-922561"></a>

## VertexFactoryGetPreviousWorldPosition

Shaders/Private/LandscapeVertexFactory.ush, строка 350 · function

```
float4 VertexFactoryGetPreviousWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 350–356

```
353 Объявляет — float3 LocalPosition = GetLocalPosition(Intermediates);
354 Объявляет — FDFMatrix LocalToWorld = GetInstanceData(Intermediates).LocalToWorld;
355 Возвращает TransformPreviousLocalPositionToTranslatedWorld(LocalPosition, LocalToWorld)
```

<a id="sym-922562"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Shaders/Private/LandscapeVertexFactory.ush, строка 359 · function

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Возвращает результат GetLocalPosition с аргументами Intermediates. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–362

```
361 Возвращает GetLocalPosition(Intermediates)
```

<a id="sym-922563"></a>

## GetLandscapeTexCoords

Shaders/Private/LandscapeVertexFactory.ush, строка 365 · function

```
FLandscapeTexCoords GetLandscapeTexCoords(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 365–379

```
367 Объявляет — FLandscapeTexCoords Result;
369 Записывает в Result.LayerTexCoord.xy значение Intermediates.LocalPosition.xy + LandscapeParameters.SubsectionSizeVertsLayerUVPan.zw + Intermediates.InputPosition.zw * LandscapeParameters.SubsectionOffsetParams.ww
371 Записывает в Result.WeightMapTexCoord значение Intermediates.LocalPosition.xy * LandscapeParameters.WeightmapUVScaleBias.xy + LandscapeParameters.WeightmapUVScaleBias.zw + Intermediates.InputPosition.zw * LandscapeParameters.SubsectionOffsetParams.zz
372 Записывает в Result.HeightMapTexCoord значение Intermediates.LocalPosition.xy * LandscapeParameters.HeightmapUVScaleBias.xy + LandscapeParameters.HeightmapUVScaleBias.zw + 0.5*LandscapeParameters.HeightmapUVScaleBias.xy + Intermediates.InputPosition.zw * LandscapeParameters.SubsectionOffsetParams.xy
374 Ветка препроцессора — #if NEEDS_LIGHTMAP_COORDINATE
375   Записывает в Result.LightMapCoordinate значение (Intermediates.LocalPosition.xy * LandscapeParameters.LandscapeLightmapScaleBias.xy + LandscapeParameters.LandscapeLightmapScaleBias.wz + Intermediates.InputPosition.zw * LandscapeParameters.LightmapSubsectionOffsetParams.xy)
378 Возвращает Result
```

<a id="sym-922564"></a>

## CalcTangentBasisFromWorldNormal

Shaders/Private/LandscapeVertexFactory.ush, строка 381 · function

```
float3x3 CalcTangentBasisFromWorldNormal(float3 Normal)
```

AST · строки 381–389

```
383 Объявляет — float3 LocalTangentX = normalize(float3(Normal.z, 0.0f, -Normal.x));
384 Объявляет — float3 LocalTangentY = cross(Normal, LocalTangentX);
386 Объявляет — float3x3 LocalToTangent = float3x3(LocalTangentX,LocalTangentY,Normal);
388 Возвращает LocalToTangent
```

<a id="sym-922565"></a>

## VertexFactoryGetPerPixelTangentBasis

Shaders/Private/LandscapeVertexFactory.ush, строка 392 · function

```
float3x3 VertexFactoryGetPerPixelTangentBasis(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 392–403

```
394 Объявляет — float3x3 Result;
395 Ветка препроцессора — #if PIXELSHADER || RAYHITGROUPSHADER || COMPUTESHADER
396   Объявляет — float4 SampleValue = Texture2DSample(LandscapeParameters.NormalmapTexture, LandscapeParameters.NormalmapTextureSampler, Interpolants.WeightHeightMapTexCoord.zw);
397   Объявляет — float2 SampleNormal = float2(SampleValue.b, SampleValue.a) * float2(2.0,2.0) - float2(1.0,1.0);
398   Объявляет — float3 WorldNormal = float3( SampleNormal, sqrt(max(1.0-dot(SampleNormal,SampleNormal),0.0)) );
400   Записывает в Result значение CalcTangentBasisFromWorldNormal(WorldNormal)
402 Возвращает Result
```

<a id="sym-922566"></a>

## HasVertexFactoryPerPixelHeight

Shaders/Private/LandscapeVertexFactory.ush, строка 412 · function

```
bool HasVertexFactoryPerPixelHeight()
```

Результат определяет оператор != для левого операнда LandscapeParameters.VirtualTexturePerPixelHeight и правого операнда 0.

AST · строки 412–415

```
414 Возвращает LandscapeParameters.VirtualTexturePerPixelHeight != 0
```

<a id="sym-922567"></a>

## GetVertexFactoryPerPixelHeight

Shaders/Private/LandscapeVertexFactory.ush, строка 417 · function

```
float GetVertexFactoryPerPixelHeight(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 417–465

```
419 Объявляет — float2 UV = Interpolants.WeightHeightMapTexCoord.zw;
421 Ветка препроцессора — #if PER_PIXEL_HEIGHTMAP_HQ
422   Если (LandscapeParameters.VirtualTexturePerPixelHeight > 1)
425     Объявляет — float2 TextureSize = LandscapeParameters.HeightmapTextureSize.xy;
426     Объявляет — float2 dUVdx = ddx(UV * TextureSize);
427     Объявляет — float2 dUVdy = ddy(UV * TextureSize);
428     Объявляет — float T = max(dot(dUVdx, dUVdx), dot(dUVdy, dUVdy));
429     Если (T < 0.125f)
432       Объявляет — float2 PixelCoord = UV * TextureSize - 0.5f;
433       Объявляет — float2 FloorPixelCoord = floor(PixelCoord);
434       Объявляет — float2 SubPixelPos = PixelCoord - FloorPixelCoord;
436       Объявляет — float B1 = min(SubPixelPos.x, SubPixelPos.y);
437       Объявляет — float B2 = abs(SubPixelPos.y - SubPixelPos.x);
438       Объявляет — float B0 = 1.0f - B1 - B2;
441       Объявляет — bool bLowerTriangle = (SubPixelPos.x > SubPixelPos.y);
443       Объявляет — float2 InvTextureSize = LandscapeParameters.HeightmapTextureSize.zw;
444       Объявляет — float2 BaseUV = (FloorPixelCoord + 0.5f) * InvTextureSize;
445       Объявляет — float2 UV1 = InvTextureSize;
446       Объявляет — float2 UV2 = bLowerTriangle ? float2(InvTextureSize.x, 0) : float2(0, InvTextureSize.y);
448       Объявляет — float2 S0 = LandscapeParameters.HeightmapTexture.SampleLevel(LandscapeParameters.HeightmapTextureSampler, BaseUV, 0).xy;
449       Объявляет — float2 S1 = LandscapeParameters.HeightmapTexture.SampleLevel(LandscapeParameters.HeightmapTextureSampler, BaseUV + UV1, 0).xy;
450       Объявляет — float2 S2 = LandscapeParameters.HeightmapTexture.SampleLevel(LandscapeParameters.HeightmapTextureSampler, BaseUV + UV2, 0).xy;
452       Объявляет — float H0 = DecodePackedHeight(S0);
453       Объявляет — float H1 = DecodePackedHeight(S1);
454       Объявляет — float H2 = DecodePackedHeight(S2);
456       Возвращает B0 * H0 + B1 * H1 + B2 * H2
463 Объявляет — float4 SampleValue = LandscapeParameters.NormalmapTexture.Sample(LandscapeParameters.NormalmapTextureSampler, UV);
464 Возвращает DecodePackedHeight(SampleValue.xy)
```

<a id="sym-922568"></a>

## GetMaterialPixelParameters

Shaders/Private/LandscapeVertexFactory.ush, строка 468 · function

```
FMaterialPixelParameters GetMaterialPixelParameters(FVertexFactoryInterpolantsVSToPS Interpolants,float4 SvPosition)
```

AST · строки 468–531

```
471 Объявляет — FMaterialPixelParameters Result = MakeInitializedMaterialPixelParameters();
473 Ветка препроцессора — #if NEEDS_LIGHTMAP_COORDINATE
474   Ветка препроцессора — #if FEATURE_LEVEL == FEATURE_LEVEL_ES3_1
476     Объявляет — float2 LightmapUVs = float2(0, 0);
477     Ветка препроцессора — #else
478       Объявляет — float2 LightmapUVs = Interpolants.LightMapCoordinate.xy;
480   Ветка препроцессора — #else
481     Объявляет — float2 LightmapUVs = float2(0, 0);
484 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS // XY layer
485   Записывает в Result.TexCoords[0] значение Interpolants.LayerTexCoord.xy
486   Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS > 1 // VS calcualted TexCoord 1, default is XZ layer
487     Записывает в Result.TexCoords[1] значение Interpolants.TransformedTexCoords.xy
488     Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS > 2 // VS calcualted TexCoord 2, default is YZ layer
489       Записывает в Result.TexCoords[2] значение Interpolants.TransformedTexCoords.zw
490       Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS > 3 // Weightmap
491         Записывает в Result.TexCoords[3] значение Interpolants.WeightHeightMapTexCoord.xy
492         Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS > 4 // Lightmap
493           Ветка препроцессора — #if NEEDS_LIGHTMAP_COORDINATE
494             Записывает в Result.TexCoords[4] значение LightmapUVs
495             Ветка препроцессора — #else
496               Записывает в Result.TexCoords[4] значение float2(0,0)
498           Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS > 5 // Height map
499             Записывает в Result.TexCoords[5] значение Interpolants.WeightHeightMapTexCoord.zw
500             Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS > 6
501               Цикл — for (uint CoordinateIndex = 6; CoordinateIndex < NUM_MATERIAL_TEXCOORDS; CoordinateIndex++)
503                 Записывает в Result.TexCoords[CoordinateIndex] значение float2(0,0)
514 Объявляет — float3x3 TangentToLocal = VertexFactoryGetPerPixelTangentBasis(Interpolants);
515 Записывает в Result.TangentToWorld значение mul(TangentToLocal, (float3x3)LandscapeParameters.LocalToWorldNoScaling)
516 Записывает в Result.UnMirrored значение 1
518 Записывает в Result.VertexColor значение 1
520 Ветка препроцессора — #if LIGHTMAP_UV_ACCESS
521   Записывает в Result.LightmapUVs значение LightmapUVs
524 Записывает в Result.TwoSidedSign значение 1
526 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
527   Записывает в Result.PrimitiveId значение Interpolants.PrimitiveId
530 Возвращает Result
```

<a id="sym-922569"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Shaders/Private/LandscapeVertexFactory.ush, строка 533 · prototype

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

[Разбор связанной реализации](symbols-0923.md#sym-922562)

<a id="sym-922570"></a>

## VertexFactoryGetInstanceSpacePosition

Shaders/Private/LandscapeVertexFactory.ush, строка 534 · prototype

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

[Разбор связанной реализации](symbols-0923.md#sym-922559)

<a id="sym-922571"></a>

## GetMaterialVertexParameters

Shaders/Private/LandscapeVertexFactory.ush, строка 537 · function

```
FMaterialVertexParameters GetMaterialVertexParameters(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 WorldPosition,float3x3 TangentToLocal,bool bIsPreviousFrame=false)
```

AST с фрагментами · строки 537–606

```
544 Объявляет — FMaterialVertexParameters Result = MakeInitializedMaterialVertexParameters();
545 Записывает в Result.SceneData значение Intermediates.SceneData
547 Записывает в Result.WorldPosition значение WorldPosition
548 Если (bIsPreviousFrame)
550   Записывает в Result.PositionInstanceSpace значение VertexFactoryGetPreviousInstanceSpacePosition(Input, Intermediates)
552 Иначе
554   Записывает в Result.PositionInstanceSpace значение VertexFactoryGetInstanceSpacePosition(Input, Intermediates)
556 Записывает в Result.PositionPrimitiveSpace значение Result.PositionInstanceSpace
558 Записывает в Result.VertexColor значение float4(1,1,1,1)
559 Записывает в Result.TangentToWorld значение mul(TangentToLocal, (float3x3)LandscapeParameters.LocalToWorldNoScaling)
560 Записывает в Result.PreSkinnedPosition значение Intermediates.LocalPosition.xyz
561 Записывает в Result.PreSkinnedNormal значение TangentToLocal[2].xyz
564 Записывает в Result.PrevFrameLocalToWorld значение GetInstanceData(Intermediates).LocalToWorld
566 Объявляет — FLandscapeTexCoords LandscapeTexCoords = GetLandscapeTexCoords(Input, Intermediates);
568 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX // XY layer
569   Записывает в Result.TexCoords[0] значение LandscapeTexCoords.LayerTexCoord.xy
570   Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 1 // XZ layer
571     Записывает в Result.TexCoords[1] значение float2(LandscapeTexCoords.LayerTexCoord.x, Intermediates.LocalPosition.z)
572     Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 2 // YZ layer
573       Записывает в Result.TexCoords[2] значение float2(LandscapeTexCoords.LayerTexCoord.y, Intermediates.LocalPosition.z)
574       Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 3 // Weightmap
575         Записывает в Result.TexCoords[3] значение LandscapeTexCoords.WeightMapTexCoord
576         Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 4 // Lightmap
577           Ветка препроцессора — #if NEEDS_LIGHTMAP_COORDINATE
578             Записывает в Result.TexCoords[4] значение LandscapeTexCoords.LightMapCoordinate.xy
579             Ветка препроцессора — #else
580               Записывает в Result.TexCoords[4] значение float2(0,0)
582           Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 5 // Height map
583             Записывает в Result.TexCoords[5] значение LandscapeTexCoords.HeightMapTexCoord
584             Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 6
585               Объявляет — UNROLL for (uint CoordinateIndex = 6;
586               Операция — CoordinateIndex < NUM_MATERIAL_TEXCOORDS_VERTEX
586               Фрагмент с неоднозначным синтаксисом — CoordinateIndex++)
588               Записывает в Result.TexCoords[CoordinateIndex] значение float2(0,0)
598 Записывает в Result.LWCData значение MakeMaterialLWCData(Result)
600 Ветка препроцессора — #if ENABLE_NEW_HLSL_GENERATOR
602   Вызывает EvaluateVertexMaterialAttributes(Result)
605 Возвращает Result
```

<a id="sym-922572"></a>

## GetLightMapCoordinates

Shaders/Private/LandscapeVertexFactory.ush, строка 609 · function

```
void GetLightMapCoordinates(FVertexFactoryInterpolantsVSToPS Interpolants,out float2 LightmapUV0,out float2 LightmapUV1,out uint LightmapDataIndex)
```

AST · строки 609–624

```
611 Ветка препроцессора — #if FEATURE_LEVEL == FEATURE_LEVEL_ES3_1
612   Записывает в LightmapUV0 значение Interpolants.LightMapCoordinate[0]
613   Записывает в LightmapUV1 значение Interpolants.LightMapCoordinate[1]
614   Ветка препроцессора — #else
615     Записывает в LightmapUV0 значение Interpolants.LightMapCoordinate * float2( 1, 0.5 )
616     Записывает в LightmapUV1 значение LightmapUV0 + float2( 0, 0.5 )
619 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
620   Записывает в LightmapDataIndex значение GetPrimitiveData(Interpolants.PrimitiveId).LightmapDataIndex
621   Ветка препроцессора — #else
622     Записывает в LightmapDataIndex значение 0
```

<a id="sym-922573"></a>

## GetShadowMapCoordinate

Shaders/Private/LandscapeVertexFactory.ush, строка 626 · function

```
void GetShadowMapCoordinate(FVertexFactoryInterpolantsVSToPS Interpolants,out float2 ShadowMapCoordinate,out uint LightmapDataIndex)
```

AST · строки 626–636

```
628 Записывает в ShadowMapCoordinate значение Interpolants.ShadowMapCoordinate
630 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
631   Записывает в LightmapDataIndex значение GetPrimitiveData(Interpolants.PrimitiveId).LightmapDataIndex
632   Ветка препроцессора — #else
633     Записывает в LightmapDataIndex значение 0
```

<a id="sym-922574"></a>

## GetVertexFactoryIntermediates

Shaders/Private/LandscapeVertexFactory.ush, строка 639 · function

```
FVertexFactoryIntermediates GetVertexFactoryIntermediates(FVertexFactoryInput Input)
```

AST · строки 639–688

```
641 Объявляет — FVertexFactoryIntermediates Intermediates;
642 Записывает в Intermediates.SceneData значение VF_GPUSCENE_GET_INTERMEDIATES(Input)
643 Записывает в Intermediates.ComponentIndex значение GetComponentLinearIndex()
644 Записывает в Intermediates.LodValues значение GetLodValues(Intermediates.ComponentIndex)
645 Записывает в Intermediates.LodBias значение GetLodBias(Intermediates.ComponentIndex)
646 Записывает в Intermediates.InputPosition значение Input.Position
648 Ветка препроцессора — #if LANDSCAPE_TILE
649   Записывает в Intermediates.InputPosition значение Intermediates.InputPosition + Input.TileData
650   Записывает в Intermediates.InputPosition.xy значение min(Intermediates.InputPosition.xy, float2(Intermediates.LodValues.z, Intermediates.LodValues.z))
653 Объявляет — float2 xy = Intermediates.InputPosition.xy * Intermediates.LodValues.w;
655 Объявляет — float LODCalculated = CalcLOD(Intermediates.ComponentIndex, xy, Intermediates.InputPosition.zw);
656 Объявляет — float LodValue = floor(LODCalculated);
657 Объявляет — float MorphAlpha = LODCalculated - LodValue;
660 Объявляет — float2 ActualLODCoordsInt = floor(Intermediates.InputPosition.xy * pow(2, -(LodValue - Intermediates.LodValues.x)));
661 Объявляет — float InvLODScaleFactor = pow(2, -LodValue);
664 Объявляет — float2 CoordTranslate = float2( LandscapeParameters.SubsectionSizeVertsLayerUVPan.x * InvLODScaleFactor - 1, max(LandscapeParameters.SubsectionSizeVertsLayerUVPan.x * 0.5f * InvLODScaleFactor, 2) - 1 ) * LandscapeParameters.SubsectionSizeVertsLayerUVPan.y;
665 Объявляет — float2 InputPositionLODAdjusted = ActualLODCoordsInt / CoordTranslate.x;
668 Объявляет — float2 NextLODCoordsInt = floor(ActualLODCoordsInt * 0.5);
669 Объявляет — float2 InputPositionNextLOD = NextLODCoordsInt / CoordTranslate.y;
672 Объявляет — float2 SampleCoords = InputPositionLODAdjusted * LandscapeParameters.HeightmapUVScaleBias.xy + LandscapeParameters.HeightmapUVScaleBias.zw + 0.5*LandscapeParameters.HeightmapUVScaleBias.xy + Intermediates.InputPosition.zw * LandscapeParameters.SubsectionOffsetParams.xy;
673 Объявляет — float4 SampleValue = Texture2DSampleLevel(LandscapeParameters.HeightmapTexture, LandscapeParameters.HeightmapTextureSampler, SampleCoords, LodValue-Intermediates.LodBias);
674 Объявляет — float Height = DecodePackedHeight(SampleValue.xy);
676 Объявляет — float2 SampleCoordsNextLOD = InputPositionNextLOD * LandscapeParameters.HeightmapUVScaleBias.xy + LandscapeParameters.HeightmapUVScaleBias.zw + 0.5*LandscapeParameters.HeightmapUVScaleBias.xy + Intermediates.InputPosition.zw * LandscapeParameters.SubsectionOffsetParams.xy;
677 Объявляет — float4 SampleValueNextLOD = Texture2DSampleLevel(LandscapeParameters.HeightmapTexture, LandscapeParameters.HeightmapTextureSampler, SampleCoordsNextLOD, LodValue+1-Intermediates.LodBias);
678 Объявляет — float HeightNextLOD = DecodePackedHeight(SampleValueNextLOD.xy);
680 Записывает в Intermediates.LocalPosition значение lerp( float3(InputPositionLODAdjusted, Height), float3(InputPositionNextLOD, HeightNextLOD), MorphAlpha )
682 Объявляет — float2 Normal = float2(SampleValue.b, SampleValue.a);
683 Объявляет — float2 NormalNextLOD = float2(SampleValueNextLOD.b, SampleValueNextLOD.a);
684 Объявляет — float2 InterpNormal = lerp( Normal, NormalNextLOD, MorphAlpha ) * float2(2.0,2.0) - float2(1.0,1.0);
685 Записывает в Intermediates.WorldNormal значение float3( InterpNormal, sqrt(max(1.0-dot(InterpNormal,InterpNormal),0.0)) )
687 Возвращает Intermediates
```

<a id="sym-922575"></a>

## VertexFactoryGetTangentToLocal

Shaders/Private/LandscapeVertexFactory.ush, строка 698 · function

```
float3x3 VertexFactoryGetTangentToLocal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 698–702

```
700 Объявляет — float3x3 Result = CalcTangentBasisFromWorldNormal(Intermediates.WorldNormal);
701 Возвращает Result
```

<a id="sym-922576"></a>

## VertexFactoryGetRasterizedWorldPosition

Shaders/Private/LandscapeVertexFactory.ush, строка 704 · function

```
float4 VertexFactoryGetRasterizedWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float4 InWorldPosition)
```

AST · строки 704–707

```
706 Возвращает InWorldPosition
```

<a id="sym-922577"></a>

## VertexFactoryGetPositionForVertexLighting

Shaders/Private/LandscapeVertexFactory.ush, строка 709 · function

```
float3 VertexFactoryGetPositionForVertexLighting(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 TranslatedWorldPosition)
```

AST · строки 709–712

```
711 Возвращает TranslatedWorldPosition
```

<a id="sym-922578"></a>

## VertexFactoryGetInterpolantsVSToPS

Shaders/Private/LandscapeVertexFactory.ush, строка 714 · function

```
FVertexFactoryInterpolantsVSToPS VertexFactoryGetInterpolantsVSToPS(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FMaterialVertexParameters VertexParameters)
```

AST · строки 714–773

```
716 Объявляет — FVertexFactoryInterpolantsVSToPS Interpolants;
718 Записывает в Interpolants значение (FVertexFactoryInterpolantsVSToPS)0
719 Объявляет — FLandscapeTexCoords LandscapeTexCoords = GetLandscapeTexCoords(Input, Intermediates);
721 Записывает в Interpolants.LayerTexCoord значение LandscapeTexCoords.LayerTexCoord
722 Записывает в Interpolants.WeightHeightMapTexCoord.xy значение LandscapeTexCoords.WeightMapTexCoord
723 Записывает в Interpolants.WeightHeightMapTexCoord.zw значение LandscapeTexCoords.HeightMapTexCoord
726 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
727   Объявляет — float2 CustomizedUVs[NUM_TEX_COORD_INTERPOLATORS];
728   Вызывает GetMaterialCustomizedUVs(VertexParameters, CustomizedUVs)
733 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS
734   Записывает в Interpolants.LayerTexCoord.xy значение CustomizedUVs[0]
735   Записывает в Interpolants.TransformedTexCoords значение 0
737   Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS > 1
738     Записывает в Interpolants.TransformedTexCoords.xy значение CustomizedUVs[1]
739     Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS > 2
740       Записывает в Interpolants.TransformedTexCoords.zw значение CustomizedUVs[2]
745 Ветка препроцессора — #if NEEDS_LIGHTMAP_COORDINATE
746   Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
747     Объявляет — const uint LightmapDataIndex = GetPrimitiveData(Intermediates).LightmapDataIndex;
748     Ветка препроцессора — #else
749       Объявляет — const uint LightmapDataIndex = 0;
752   Ветка препроцессора — #if FEATURE_LEVEL == FEATURE_LEVEL_ES3_1
753     Записывает в Interpolants.LightMapCoordinate[0] значение LandscapeTexCoords.LightMapCoordinate * VF_GPUSCENE_GET_LIGHTMAP_UV_SCALE_BIAS(Input, LightmapDataIndex).xy + VF_GPUSCENE_GET_LIGHTMAP_UV_SCALE_BIAS(Input, LightmapDataIndex).zw
754     Обновляет Interpolants.LightMapCoordinate[0].y операцией *= с 0.5
755     Записывает в Interpolants.LightMapCoordinate[1] значение Interpolants.LightMapCoordinate[0].xy
756     Обновляет Interpolants.LightMapCoordinate[1].y операцией += с 0.5
757     Ветка препроцессора — #else
758       Записывает в Interpolants.LightMapCoordinate значение LandscapeTexCoords.LightMapCoordinate * VF_GPUSCENE_GET_LIGHTMAP_UV_SCALE_BIAS(Input, LightmapDataIndex).xy + VF_GPUSCENE_GET_LIGHTMAP_UV_SCALE_BIAS(Input, LightmapDataIndex).zw
761   Ветка препроцессора — #if STATICLIGHTING_TEXTUREMASK
762     Записывает в Interpolants.ShadowMapCoordinate значение LandscapeTexCoords.LightMapCoordinate * VF_GPUSCENE_GET_SHADOWMAP_UV_SCALE_BIAS(Input, LightmapDataIndex).xy + VF_GPUSCENE_GET_SHADOWMAP_UV_SCALE_BIAS(Input, LightmapDataIndex).zw
763     Ветка препроцессора — #else
764       Записывает в Interpolants.ShadowMapCoordinate значение 0
768 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
769   Записывает в Interpolants.PrimitiveId значение Intermediates.SceneData.PrimitiveId
772 Возвращает Interpolants
```

<a id="sym-922579"></a>

## VertexFactoryGetRayTracingInterpolants

Shaders/Private/LandscapeVertexFactory.ush, строка 775 · function

```
FVertexFactoryRayTracingInterpolants VertexFactoryGetRayTracingInterpolants(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FMaterialVertexParameters VertexParameters)
```

AST · строки 775–794

```
777 Объявляет — FVertexFactoryRayTracingInterpolants Interpolants;
779 Записывает в Interpolants.InterpolantsVSToPS значение VertexFactoryGetInterpolantsVSToPS(Input, Intermediates, VertexParameters)
781 Ветка препроцессора — #if NEEDS_VERTEX_FACTORY_INTERPOLATION
783   Объявляет — float3x3 TangentToLocal = CalcTangentBasisFromWorldNormal(Intermediates.WorldNormal);
784   Объявляет — float3x3 TangentToWorld = mul(TangentToLocal, (float3x3)LandscapeParameters.LocalToWorldNoScaling);
786   Записывает в Interpolants.TangentToWorld0 значение TangentToWorld[0]
787   Записывает в Interpolants.TangentToWorld2 значение float4(TangentToWorld[2], 1)
789   Объявляет — float2 xy = Intermediates.InputPosition.xy * Intermediates.LodValues.w;
790   Записывает в Interpolants.CalculatedLOD значение CalcLOD(Intermediates.ComponentIndex, xy, Intermediates.InputPosition.zw)
793 Возвращает Interpolants
```

<a id="sym-922580"></a>

## VertexFactoryInterpolate

Shaders/Private/LandscapeVertexFactory.ush, строка 796 · function

```
FVertexFactoryRayTracingInterpolants VertexFactoryInterpolate(FVertexFactoryRayTracingInterpolants a,float aInterp,FVertexFactoryRayTracingInterpolants b,float bInterp)
```

AST · строки 796–819

```
798 Объявляет — FVertexFactoryRayTracingInterpolants O;
800 Ветка препроцессора — #if NEEDS_LIGHTMAP_COORDINATE && FEATURE_LEVEL > FEATURE_LEVEL_ES3_1
801   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.LightMapCoordinate)
804 Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.LayerTexCoord)
805 Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.WeightHeightMapTexCoord)
806 Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TransformedTexCoords)
808 Ветка препроцессора — #if NEEDS_VERTEX_FACTORY_INTERPOLATION
809   Вызывает INTERPOLATE_MEMBER(TangentToWorld0)
810   Вызывает INTERPOLATE_MEMBER(TangentToWorld2)
811   Вызывает INTERPOLATE_MEMBER(CalculatedLOD)
814 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
815   Записывает в O.InterpolantsVSToPS.PrimitiveId значение a.InterpolantsVSToPS.PrimitiveId
818 Возвращает O
```

<a id="sym-922581"></a>

## VertexFactoryPackInterpolants

Shaders/Private/LandscapeVertexFactory.ush, строка 822 · function

```
void VertexFactoryPackInterpolants(inout FVertexFactoryInterpolantsVSToPS Interpolants,float4 PackedInterpolants[NUM_VF_PACKED_INTERPOLANTS])
```

AST · строки 822–826

```
824 Записывает в Interpolants.TransformedTexCoord0.zw значение PackedInterpolants[0].xy
825 Записывает в Interpolants.TransformedTexCoord1.zw значение PackedInterpolants[0].zw
```

<a id="sym-922582"></a>

## VertexFactoryUnpackInterpolants

Shaders/Private/LandscapeVertexFactory.ush, строка 828 · function

```
void VertexFactoryUnpackInterpolants(FVertexFactoryInterpolantsVSToPS Interpolants,out float4 PackedInterpolants[NUM_VF_PACKED_INTERPOLANTS])
```

AST с фрагментами · строки 828–839

```
830 Записывает в PackedInterpolants[0].xy значение Interpolants.TransformedTexCoord0.zw
831 Записывает в PackedInterpolants[0].zw значение Interpolants.TransformedTexCoord1.zw
832 Ветка препроцессора — #if NUM_VF_PACKED_INTERPOLANTS > 1
833   Объявляет — UNROLL for (int i = 1;
834   Операция — i < NUM_VF_PACKED_INTERPOLANTS
834   Фрагмент с неоднозначным синтаксисом — ++i)
836   Записывает в PackedInterpolants[i] значение 0
```

<a id="sym-922583"></a>

## VertexFactoryGetTranslatedPrimitiveVolumeBounds

Shaders/Private/LandscapeVertexFactory.ush, строка 842 · function

```
float4 VertexFactoryGetTranslatedPrimitiveVolumeBounds(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 842–845

```
844 Возвращает 0
```

<a id="sym-922584"></a>

## VertexFactoryGetPrimitiveId

Shaders/Private/LandscapeVertexFactory.ush, строка 847 · function

```
uint VertexFactoryGetPrimitiveId(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 847–854

```
849 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
850   Возвращает Interpolants.PrimitiveId
851   Ветка препроцессора — #else // VF_USE_PRIMITIVE_SCENE_DATA
852     Возвращает 0
```

<a id="sym-922585"></a>

## VertexFactoryGetNonNaniteVirtualShadowMapConstantDepthBias

Shaders/Private/LandscapeVertexFactory.ush, строка 859 · function

```
float VertexFactoryGetNonNaniteVirtualShadowMapConstantDepthBias()
```

AST · строки 859–862

```
861 Возвращает LandscapeParameters.NonNaniteVirtualShadowMapConstantDepthBias
```

<a id="sym-922586"></a>

## LWCGetTileOffset

Shaders/Private/LargeWorldCoordinates.ush, строка 94 · function

```
float LWCGetTileOffset(FLWCScalar V)
```

AST · строки 94–94

```
94 Возвращает LWCGetTile(V) * UE_LWC_RENDER_TILE_SIZE
```

<a id="sym-922587"></a>

## LWCGetTileOffset

Shaders/Private/LargeWorldCoordinates.ush, строка 95 · function

```
float2 LWCGetTileOffset(FLWCVector2 V)
```

AST · строки 95–95

```
95 Возвращает LWCGetTile(V) * UE_LWC_RENDER_TILE_SIZE
```

<a id="sym-922588"></a>

## LWCGetTileOffset

Shaders/Private/LargeWorldCoordinates.ush, строка 96 · function

```
float3 LWCGetTileOffset(FLWCVector3 V)
```

AST · строки 96–96

```
96 Возвращает LWCGetTile(V) * UE_LWC_RENDER_TILE_SIZE
```

<a id="sym-922589"></a>

## LWCGetTileOffset

Shaders/Private/LargeWorldCoordinates.ush, строка 97 · function

```
float4 LWCGetTileOffset(FLWCVector4 V)
```

AST · строки 97–97

```
97 Возвращает LWCGetTile(V) * UE_LWC_RENDER_TILE_SIZE
```

<a id="sym-922590"></a>

## LWCGetTileOffset

Shaders/Private/LargeWorldCoordinates.ush, строка 98 · function

```
float3 LWCGetTileOffset(FLWCMatrix V)
```

AST · строки 98–98

```
98 Возвращает LWCGetTile(V) * UE_LWC_RENDER_TILE_SIZE
```

<a id="sym-922591"></a>

## LWCGetTileOffset

Shaders/Private/LargeWorldCoordinates.ush, строка 99 · function

```
float3 LWCGetTileOffset(FLWCInverseMatrix V)
```

AST · строки 99–99

```
99 Возвращает LWCGetTile(V) * UE_LWC_RENDER_TILE_SIZE
```

<a id="sym-922592"></a>

## MakeLWCScalar

Shaders/Private/LargeWorldCoordinates.ush, строка 101 · function

```
FLWCScalar MakeLWCScalar(float Tile,float Offset)
```

AST · строки 101–110

```
103 Объявляет — FLWCScalar Result;
104 Вызывает LWCSetTile(Result, Tile)
105 Записывает в Result.Offset значение Offset
106 Ветка препроцессора — #if !COMPILER_SUPPORTS_HLSL2021
107   Записывает в Result.Dummy значение 0
109 Возвращает Result
```

<a id="sym-922593"></a>

## MakeLWCVector2

Shaders/Private/LargeWorldCoordinates.ush, строка 112 · function

```
FLWCVector2 MakeLWCVector2(float2 Tile,float2 Offset)
```

AST · строки 112–121

```
114 Объявляет — FLWCVector2 Result;
115 Вызывает LWCSetTile(Result, Tile)
116 Записывает в Result.Offset значение Offset
117 Ветка препроцессора — #if !COMPILER_SUPPORTS_HLSL2021
118   Записывает в Result.Dummy значение 0
120 Возвращает Result
```

<a id="sym-922594"></a>

## MakeLWCVector3

Shaders/Private/LargeWorldCoordinates.ush, строка 123 · function

```
FLWCVector3 MakeLWCVector3(float3 Tile,float3 Offset)
```

AST · строки 123–132

```
125 Объявляет — FLWCVector3 Result;
126 Вызывает LWCSetTile(Result, Tile)
127 Записывает в Result.Offset значение Offset
128 Ветка препроцессора — #if !COMPILER_SUPPORTS_HLSL2021
129   Записывает в Result.Dummy значение 0
131 Возвращает Result
```

<a id="sym-922595"></a>

## MakeLWCVector4

Shaders/Private/LargeWorldCoordinates.ush, строка 134 · function

```
FLWCVector4 MakeLWCVector4(float4 Tile,float4 Offset)
```

AST · строки 134–143

```
136 Объявляет — FLWCVector4 Result;
137 Вызывает LWCSetTile(Result, Tile)
138 Записывает в Result.Offset значение Offset
139 Ветка препроцессора — #if !COMPILER_SUPPORTS_HLSL2021
140   Записывает в Result.Dummy значение 0
142 Возвращает Result
```

<a id="sym-922596"></a>

## MakeLWCVector4

Shaders/Private/LargeWorldCoordinates.ush, строка 145 · function

```
FLWCVector4 MakeLWCVector4(float3 Tile,float4 Offset)
```

AST · строки 145–148

```
147 Возвращает MakeLWCVector4(float4(Tile, 0), Offset)
```

<a id="sym-922597"></a>

## MakeLWCVector4

Shaders/Private/LargeWorldCoordinates.ush, строка 150 · function

```
FLWCVector4 MakeLWCVector4(FLWCVector3 XYZ,float W)
```

AST · строки 150–153

```
152 Возвращает MakeLWCVector4(LWCGetTile(XYZ), float4(XYZ.Offset, W))
```

<a id="sym-922598"></a>

## MakeLWCVector

Shaders/Private/LargeWorldCoordinates.ush, строка 155 · function

```
FLWCScalar MakeLWCVector(FLWCScalar X)
```

AST · строки 155–155

```
155 Возвращает X
```

<a id="sym-922599"></a>

## MakeLWCVector

Shaders/Private/LargeWorldCoordinates.ush, строка 157 · function

```
FLWCVector2 MakeLWCVector(FLWCScalar X,FLWCScalar Y)
```

AST · строки 157–157

```
157 Возвращает MakeLWCVector2(float2(LWCGetTile(X), LWCGetTile(Y)), float2(X.Offset, Y.Offset))
```

<a id="sym-922600"></a>

## MakeLWCVector

Shaders/Private/LargeWorldCoordinates.ush, строка 159 · function

```
FLWCVector3 MakeLWCVector(FLWCScalar X,FLWCScalar Y,FLWCScalar Z)
```

AST · строки 159–159

```
159 Возвращает MakeLWCVector3(float3(LWCGetTile(X), LWCGetTile(Y), LWCGetTile(Z)), float3(X.Offset, Y.Offset, Z.Offset))
```

<a id="sym-922601"></a>

## MakeLWCVector

Shaders/Private/LargeWorldCoordinates.ush, строка 160 · function

```
FLWCVector3 MakeLWCVector(FLWCScalar X,FLWCVector2 YZ)
```

AST · строки 160–160

```
160 Возвращает MakeLWCVector3(float3(LWCGetTile(X), LWCGetTile(YZ)), float3(X.Offset, YZ.Offset))
```

<a id="sym-922602"></a>

## MakeLWCVector

Shaders/Private/LargeWorldCoordinates.ush, строка 161 · function

```
FLWCVector3 MakeLWCVector(FLWCVector2 XY,FLWCScalar Z)
```

AST · строки 161–161

```
161 Возвращает MakeLWCVector3(float3(LWCGetTile(XY), LWCGetTile(Z)), float3(XY.Offset, Z.Offset))
```

<a id="sym-922603"></a>

## MakeLWCVector

Shaders/Private/LargeWorldCoordinates.ush, строка 163 · function

```
FLWCVector4 MakeLWCVector(FLWCScalar X,FLWCScalar Y,FLWCScalar Z,FLWCScalar W)
```

AST · строки 163–163

```
163 Возвращает MakeLWCVector4(float4(LWCGetTile(X), LWCGetTile(Y), LWCGetTile(Z), LWCGetTile(W)), float4(X.Offset, Y.Offset, Z.Offset, W.Offset))
```

<a id="sym-922604"></a>

## MakeLWCVector

Shaders/Private/LargeWorldCoordinates.ush, строка 164 · function

```
FLWCVector4 MakeLWCVector(FLWCScalar X,FLWCScalar Y,FLWCVector2 ZW)
```

AST · строки 164–164

```
164 Возвращает MakeLWCVector4(float4(LWCGetTile(X), LWCGetTile(Y), LWCGetTile(ZW)), float4(X.Offset, Y.Offset, ZW.Offset))
```

<a id="sym-922605"></a>

## MakeLWCVector

Shaders/Private/LargeWorldCoordinates.ush, строка 165 · function

```
FLWCVector4 MakeLWCVector(FLWCScalar X,FLWCVector2 YZ,FLWCScalar W)
```

AST · строки 165–165

```
165 Возвращает MakeLWCVector4(float4(LWCGetTile(X), LWCGetTile(YZ), LWCGetTile(W)), float4(X.Offset, YZ.Offset, W.Offset))
```

<a id="sym-922606"></a>

## MakeLWCVector

Shaders/Private/LargeWorldCoordinates.ush, строка 166 · function

```
FLWCVector4 MakeLWCVector(FLWCVector2 XY,FLWCScalar Z,FLWCScalar W)
```

AST · строки 166–166

```
166 Возвращает MakeLWCVector4(float4(LWCGetTile(XY), LWCGetTile(Z), LWCGetTile(W)), float4(XY.Offset, Z.Offset, W.Offset))
```

<a id="sym-922607"></a>

## MakeLWCVector

Shaders/Private/LargeWorldCoordinates.ush, строка 167 · function

```
FLWCVector4 MakeLWCVector(FLWCVector2 XY,FLWCVector2 ZW)
```

AST · строки 167–167

```
167 Возвращает MakeLWCVector4(float4(LWCGetTile(XY), LWCGetTile(ZW)), float4(XY.Offset, ZW.Offset))
```

<a id="sym-922608"></a>

## MakeLWCVector

Shaders/Private/LargeWorldCoordinates.ush, строка 168 · function

```
FLWCVector4 MakeLWCVector(FLWCScalar X,FLWCVector3 YZW)
```

AST · строки 168–168

```
168 Возвращает MakeLWCVector4(float4(LWCGetTile(X), LWCGetTile(YZW)), float4(X.Offset, YZW.Offset))
```

<a id="sym-922609"></a>

## MakeLWCVector

Shaders/Private/LargeWorldCoordinates.ush, строка 169 · function

```
FLWCVector4 MakeLWCVector(FLWCVector3 XYZ,FLWCScalar W)
```

AST · строки 169–169

```
169 Возвращает MakeLWCVector4(float4(LWCGetTile(XYZ), LWCGetTile(W)), float4(XYZ.Offset, W.Offset))
```

<a id="sym-922610"></a>

## MakeLWCMatrix

Shaders/Private/LargeWorldCoordinates.ush, строка 171 · function

```
FLWCMatrix MakeLWCMatrix(float3 Tile,float4x4 InMatrix)
```

AST · строки 171–180

```
173 Объявляет — FLWCMatrix Result;
174 Вызывает LWCSetTile(Result, Tile)
175 Записывает в Result.M значение InMatrix
176 Ветка препроцессора — #if !COMPILER_SUPPORTS_HLSL2021
177   Записывает в Result.Dummy значение 0
179 Возвращает Result
```

<a id="sym-922611"></a>

## MakeLWCMatrix4x3

Shaders/Private/LargeWorldCoordinates.ush, строка 182 · function

```
FLWCMatrix MakeLWCMatrix4x3(float3 Tile,float4x4 InMatrix)
```

AST · строки 182–191

```
184 Объявляет — FLWCMatrix Result;
185 Вызывает LWCSetTile(Result, Tile)
186 Записывает в Result.M значение Make4x3Matrix(InMatrix)
187 Ветка препроцессора — #if !COMPILER_SUPPORTS_HLSL2021
188   Записывает в Result.Dummy значение 0
190 Возвращает Result
```

<a id="sym-922612"></a>

## MakeLWCInverseMatrix

Shaders/Private/LargeWorldCoordinates.ush, строка 193 · function

```
FLWCInverseMatrix MakeLWCInverseMatrix(float3 Tile,float4x4 InMatrix)
```

AST · строки 193–202

```
195 Объявляет — FLWCInverseMatrix Result;
196 Вызывает LWCSetTile(Result, -Tile)
197 Записывает в Result.M значение InMatrix
198 Ветка препроцессора — #if !COMPILER_SUPPORTS_HLSL2021
199   Записывает в Result.Dummy значение 0
201 Возвращает Result
```

<a id="sym-922613"></a>

## MakeLWCInverseMatrix4x3

Shaders/Private/LargeWorldCoordinates.ush, строка 204 · function

```
FLWCInverseMatrix MakeLWCInverseMatrix4x3(float3 Tile,float4x4 InMatrix)
```

AST · строки 204–213

```
206 Объявляет — FLWCInverseMatrix Result;
207 Вызывает LWCSetTile(Result, -Tile)
208 Записывает в Result.M значение Make4x3Matrix(InMatrix)
209 Ветка препроцессора — #if !COMPILER_SUPPORTS_HLSL2021
210   Записывает в Result.Dummy значение 0
212 Возвращает Result
```

<a id="sym-922614"></a>

## LWCGetComponent

Shaders/Private/LargeWorldCoordinates.ush, строка 217 · function

```
FLWCScalar LWCGetComponent(FLWCScalar V,int C)
```

AST · строки 217–217

```
217 Возвращает V
```

<a id="sym-922615"></a>

## LWCGetComponent

Shaders/Private/LargeWorldCoordinates.ush, строка 218 · function

```
FLWCScalar LWCGetComponent(FLWCVector2 V,int C)
```

AST · строки 218–218

```
218 Возвращает MakeLWCScalar(LWCGetTile(V)[C], V.Offset[C])
```

<a id="sym-922616"></a>

## LWCGetComponent

Shaders/Private/LargeWorldCoordinates.ush, строка 219 · function

```
FLWCScalar LWCGetComponent(FLWCVector3 V,int C)
```

AST · строки 219–219

```
219 Возвращает MakeLWCScalar(LWCGetTile(V)[C], V.Offset[C])
```

<a id="sym-922617"></a>

## LWCGetComponent

Shaders/Private/LargeWorldCoordinates.ush, строка 220 · function

```
FLWCScalar LWCGetComponent(FLWCVector4 V,int C)
```

AST · строки 220–220

```
220 Возвращает MakeLWCScalar(LWCGetTile(V)[C], V.Offset[C])
```

<a id="sym-922618"></a>

## LWCSwizzle

Shaders/Private/LargeWorldCoordinates.ush, строка 227 · function

```
FLWCScalar LWCSwizzle(FLWCScalar V,int C0)
```

AST · строки 227–227

```
227 Возвращает V
```

<a id="sym-922619"></a>

## LWCSwizzle

Shaders/Private/LargeWorldCoordinates.ush, строка 228 · function

```
FLWCScalar LWCSwizzle(FLWCVector2 V,int C0)
```

Возвращает результат LWCGetComponent с аргументами V, C0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–228

```
228 Возвращает LWCGetComponent(V, C0)
```

<a id="sym-922620"></a>

## LWCSwizzle

Shaders/Private/LargeWorldCoordinates.ush, строка 229 · function

```
FLWCScalar LWCSwizzle(FLWCVector3 V,int C0)
```

Возвращает результат LWCGetComponent с аргументами V, C0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–229

```
229 Возвращает LWCGetComponent(V, C0)
```

<a id="sym-922621"></a>

## LWCSwizzle

Shaders/Private/LargeWorldCoordinates.ush, строка 230 · function

```
FLWCScalar LWCSwizzle(FLWCVector4 V,int C0)
```

Возвращает результат LWCGetComponent с аргументами V, C0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–230

```
230 Возвращает LWCGetComponent(V, C0)
```

<a id="sym-922622"></a>

## LWCSwizzle

Shaders/Private/LargeWorldCoordinates.ush, строка 232 · function

```
FLWCVector2 LWCSwizzle(FLWCScalar V,int C0,int C1)
```

Возвращает результат MakeLWCVector с аргументами V, V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–232

```
232 Возвращает MakeLWCVector(V, V)
```

<a id="sym-922623"></a>

## LWCSwizzle

Shaders/Private/LargeWorldCoordinates.ush, строка 233 · function

```
FLWCVector2 LWCSwizzle(FLWCVector2 V,int C0,int C1)
```

AST · строки 233–233

```
233 Возвращает MakeLWCVector(LWCGetComponent(V, C0), LWCGetComponent(V, C1))
```

<a id="sym-922624"></a>

## LWCSwizzle

Shaders/Private/LargeWorldCoordinates.ush, строка 234 · function

```
FLWCVector2 LWCSwizzle(FLWCVector3 V,int C0,int C1)
```

AST · строки 234–234

```
234 Возвращает MakeLWCVector(LWCGetComponent(V, C0), LWCGetComponent(V, C1))
```

<a id="sym-922625"></a>

## LWCSwizzle

Shaders/Private/LargeWorldCoordinates.ush, строка 235 · function

```
FLWCVector2 LWCSwizzle(FLWCVector4 V,int C0,int C1)
```

AST · строки 235–235

```
235 Возвращает MakeLWCVector(LWCGetComponent(V, C0), LWCGetComponent(V, C1))
```

<a id="sym-922626"></a>

## LWCSwizzle

Shaders/Private/LargeWorldCoordinates.ush, строка 237 · function

```
FLWCVector3 LWCSwizzle(FLWCScalar V,int C0,int C1,int C2)
```

Возвращает результат MakeLWCVector с аргументами V, V, V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–237

```
237 Возвращает MakeLWCVector(V, V, V)
```

<a id="sym-922627"></a>

## LWCSwizzle

Shaders/Private/LargeWorldCoordinates.ush, строка 238 · function

```
FLWCVector3 LWCSwizzle(FLWCVector2 V,int C0,int C1,int C2)
```

AST · строки 238–238

```
238 Возвращает MakeLWCVector(LWCGetComponent(V, C0), LWCGetComponent(V, C1), LWCGetComponent(V, C2))
```

<a id="sym-922628"></a>

## LWCSwizzle

Shaders/Private/LargeWorldCoordinates.ush, строка 239 · function

```
FLWCVector3 LWCSwizzle(FLWCVector3 V,int C0,int C1,int C2)
```

AST · строки 239–239

```
239 Возвращает MakeLWCVector(LWCGetComponent(V, C0), LWCGetComponent(V, C1), LWCGetComponent(V, C2))
```

<a id="sym-922629"></a>

## LWCSwizzle

Shaders/Private/LargeWorldCoordinates.ush, строка 240 · function

```
FLWCVector3 LWCSwizzle(FLWCVector4 V,int C0,int C1,int C2)
```

AST · строки 240–240

```
240 Возвращает MakeLWCVector(LWCGetComponent(V, C0), LWCGetComponent(V, C1), LWCGetComponent(V, C2))
```

<a id="sym-922630"></a>

## LWCSwizzle

Shaders/Private/LargeWorldCoordinates.ush, строка 242 · function

```
FLWCVector4 LWCSwizzle(FLWCScalar V,int C0,int C1,int C2,int C3)
```

Возвращает результат MakeLWCVector с аргументами V, V, V, V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–242

```
242 Возвращает MakeLWCVector(V, V, V, V)
```

<a id="sym-922631"></a>

## LWCSwizzle

Shaders/Private/LargeWorldCoordinates.ush, строка 243 · function

```
FLWCVector4 LWCSwizzle(FLWCVector2 V,int C0,int C1,int C2,int C3)
```

AST · строки 243–243

```
243 Возвращает MakeLWCVector(LWCGetComponent(V, C0), LWCGetComponent(V, C1), LWCGetComponent(V, C2), LWCGetComponent(V, C3))
```

<a id="sym-922632"></a>

## LWCSwizzle

Shaders/Private/LargeWorldCoordinates.ush, строка 244 · function

```
FLWCVector4 LWCSwizzle(FLWCVector3 V,int C0,int C1,int C2,int C3)
```

AST · строки 244–244

```
244 Возвращает MakeLWCVector(LWCGetComponent(V, C0), LWCGetComponent(V, C1), LWCGetComponent(V, C2), LWCGetComponent(V, C3))
```

<a id="sym-922633"></a>

## LWCSwizzle

Shaders/Private/LargeWorldCoordinates.ush, строка 245 · function

```
FLWCVector4 LWCSwizzle(FLWCVector4 V,int C0,int C1,int C2,int C3)
```

AST · строки 245–245

```
245 Возвращает MakeLWCVector(LWCGetComponent(V, C0), LWCGetComponent(V, C1), LWCGetComponent(V, C2), LWCGetComponent(V, C3))
```

<a id="sym-922634"></a>

## LWCToFloat

Shaders/Private/LargeWorldCoordinates.ush, строка 247 · function

```
float LWCToFloat(FLWCScalar Value)
```

AST · строки 247–247

```
247 Возвращает LWCGetTileOffset(Value) + Value.Offset
```

<a id="sym-922635"></a>

## LWCToFloat

Shaders/Private/LargeWorldCoordinates.ush, строка 248 · function

```
float2 LWCToFloat(FLWCVector2 Value)
```

AST · строки 248–248

```
248 Возвращает LWCGetTileOffset(Value) + Value.Offset
```

<a id="sym-922636"></a>

## LWCToFloat

Shaders/Private/LargeWorldCoordinates.ush, строка 249 · function

```
float3 LWCToFloat(FLWCVector3 Value)
```

AST · строки 249–249

```
249 Возвращает LWCGetTileOffset(Value) + Value.Offset
```

<a id="sym-922637"></a>

## LWCToFloat

Shaders/Private/LargeWorldCoordinates.ush, строка 250 · function

```
float4 LWCToFloat(FLWCVector4 Value)
```

AST · строки 250–250

```
250 Возвращает LWCGetTileOffset(Value) + Value.Offset
```

<a id="sym-922638"></a>

## LWCToFloat

Shaders/Private/LargeWorldCoordinates.ush, строка 252 · function

```
float4x4 LWCToFloat(FLWCMatrix Value)
```

AST · строки 252–257

```
254 Объявляет — float4x4 Result = Value.M;
255 Записывает в Result[3].xyz значение LWCGetTileOffset(Value) + Result[3].xyz
256 Возвращает Result
```

<a id="sym-922639"></a>

## LWCToFloat

Shaders/Private/LargeWorldCoordinates.ush, строка 259 · function

```
float4x4 LWCToFloat(FLWCInverseMatrix Value)
```

AST · строки 259–263

```
261 Объявляет — float4x4 TileOffset = MakeTranslationMatrix(LWCGetTileOffset(Value));
262 Возвращает mul(TileOffset, Value.M)
```

<a id="sym-922640"></a>

## LWCToFloat3x3

Shaders/Private/LargeWorldCoordinates.ush, строка 265 · function

```
float3x3 LWCToFloat3x3(FLWCMatrix Value)
```

AST · строки 265–268

```
267 Возвращает (float3x3)Value.M
```

<a id="sym-922641"></a>

## LWCToFloat3x3

Shaders/Private/LargeWorldCoordinates.ush, строка 270 · function

```
float3x3 LWCToFloat3x3(FLWCInverseMatrix Value)
```

AST · строки 270–273

```
272 Возвращает (float3x3)Value.M
```

<a id="sym-922642"></a>

## LWCToFloat

Shaders/Private/LargeWorldCoordinates.ush, строка 276 · function

```
float LWCToFloat(float Value)
```

AST · строки 276–276

```
276 Возвращает Value
```

<a id="sym-922643"></a>

## LWCToFloat

Shaders/Private/LargeWorldCoordinates.ush, строка 277 · function

```
float2 LWCToFloat(float2 Value)
```

AST · строки 277–277

```
277 Возвращает Value
```

<a id="sym-922644"></a>

## LWCToFloat

Shaders/Private/LargeWorldCoordinates.ush, строка 278 · function

```
float3 LWCToFloat(float3 Value)
```

AST · строки 278–278

```
278 Возвращает Value
```

<a id="sym-922645"></a>

## LWCToFloat

Shaders/Private/LargeWorldCoordinates.ush, строка 279 · function

```
float4 LWCToFloat(float4 Value)
```

AST · строки 279–279

```
279 Возвращает Value
```

<a id="sym-922646"></a>

## LWCToFloat

Shaders/Private/LargeWorldCoordinates.ush, строка 280 · function

```
float4x4 LWCToFloat(float4x4 Value)
```

AST · строки 280–280

```
280 Возвращает Value
```

<a id="sym-922647"></a>

## LWCPromote

Shaders/Private/LargeWorldCoordinates.ush, строка 283 · function

```
FLWCScalar LWCPromote(FLWCScalar Value)
```

AST · строки 283–283

```
283 Возвращает Value
```

<a id="sym-922648"></a>

## LWCPromote

Shaders/Private/LargeWorldCoordinates.ush, строка 284 · function

```
FLWCVector2 LWCPromote(FLWCVector2 Value)
```

AST · строки 284–284

```
284 Возвращает Value
```

<a id="sym-922649"></a>

## LWCPromote

Shaders/Private/LargeWorldCoordinates.ush, строка 285 · function

```
FLWCVector3 LWCPromote(FLWCVector3 Value)
```

AST · строки 285–285

```
285 Возвращает Value
```

<a id="sym-922650"></a>

## LWCPromote

Shaders/Private/LargeWorldCoordinates.ush, строка 286 · function

```
FLWCVector4 LWCPromote(FLWCVector4 Value)
```

AST · строки 286–286

```
286 Возвращает Value
```

<a id="sym-922651"></a>

## LWCPromote

Shaders/Private/LargeWorldCoordinates.ush, строка 287 · function

```
FLWCMatrix LWCPromote(FLWCMatrix Value)
```

AST · строки 287–287

```
287 Возвращает Value
```

<a id="sym-922652"></a>

## LWCPromote

Shaders/Private/LargeWorldCoordinates.ush, строка 288 · function

```
FLWCInverseMatrix LWCPromote(FLWCInverseMatrix Value)
```

AST · строки 288–288

```
288 Возвращает Value
```

<a id="sym-922653"></a>

## LWCPromote

Shaders/Private/LargeWorldCoordinates.ush, строка 290 · function

```
FLWCScalar LWCPromote(float Value)
```

Возвращает результат MakeLWCScalar с аргументами 0, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–290

```
290 Возвращает MakeLWCScalar(0, Value)
```

<a id="sym-922654"></a>

## LWCPromote

Shaders/Private/LargeWorldCoordinates.ush, строка 291 · function

```
FLWCVector2 LWCPromote(float2 Value)
```

AST · строки 291–291

```
291 Возвращает MakeLWCVector2((float2)0, Value)
```

<a id="sym-922655"></a>

## LWCPromote

Shaders/Private/LargeWorldCoordinates.ush, строка 292 · function

```
FLWCVector3 LWCPromote(float3 Value)
```

AST · строки 292–292

```
292 Возвращает MakeLWCVector3((float3)0, Value)
```

<a id="sym-922656"></a>

## LWCPromote

Shaders/Private/LargeWorldCoordinates.ush, строка 293 · function

```
FLWCVector4 LWCPromote(float4 Value)
```

AST · строки 293–293

```
293 Возвращает MakeLWCVector4((float4)0, Value)
```

<a id="sym-922657"></a>

## LWCPromote

Shaders/Private/LargeWorldCoordinates.ush, строка 294 · function

```
FLWCMatrix LWCPromote(float4x4 Value)
```

AST · строки 294–294

```
294 Возвращает MakeLWCMatrix((float3)0, Value)
```

<a id="sym-922658"></a>

## LWCPromoteInverse

Shaders/Private/LargeWorldCoordinates.ush, строка 295 · function

```
FLWCInverseMatrix LWCPromoteInverse(float4x4 Value)
```

AST · строки 295–295

```
295 Возвращает MakeLWCInverseMatrix((float3)0, Value)
```

<a id="sym-922659"></a>

## LWCMultiply

Shaders/Private/LargeWorldCoordinates.ush, строка 297 · function

```
FLWCVector3 LWCMultiply(float3 Position,FLWCMatrix InMatrix)
```

AST · строки 297–302

```
300 Объявляет — float3 Offset = (Position.xxx * InMatrix.M[0].xyz + Position.yyy * InMatrix.M[1].xyz + Position.zzz * InMatrix.M[2].xyz) + InMatrix.M[3].xyz;
301 Возвращает MakeLWCVector3(LWCGetTile(InMatrix), Offset)
```

<a id="sym-922660"></a>

## LWCMultiply

Shaders/Private/LargeWorldCoordinates.ush, строка 304 · function

```
FLWCVector4 LWCMultiply(float4 Position,FLWCMatrix InMatrix)
```

AST · строки 304–308

```
306 Объявляет — float4 Offset = mul(Position, InMatrix.M);
307 Возвращает MakeLWCVector4(LWCGetTile(InMatrix), Offset)
```

<a id="sym-922661"></a>

## LWCMultiply

Shaders/Private/LargeWorldCoordinates.ush, строка 310 · function

```
float3 LWCMultiply(FLWCVector3 Position,FLWCInverseMatrix InMatrix)
```

AST · строки 310–314

```
312 Объявляет — float3 LocalPosition = LWCToFloat(MakeLWCVector3(LWCGetTile(Position) + LWCGetTile(InMatrix), Position.Offset));
313 Возвращает (LocalPosition.xxx * InMatrix.M[0].xyz + LocalPosition.yyy * InMatrix.M[1].xyz + LocalPosition.zzz * InMatrix.M[2].xyz) + InMatrix.M[3].xyz
```

<a id="sym-922662"></a>

## LWCMultiply

Shaders/Private/LargeWorldCoordinates.ush, строка 316 · function

```
float4 LWCMultiply(FLWCVector4 Position,FLWCInverseMatrix InMatrix)
```

AST · строки 316–320

```
318 Объявляет — float4 LocalPosition = LWCToFloat(MakeLWCVector4(LWCGetTile(Position) + float4(LWCGetTile(InMatrix), 0), Position.Offset));
319 Возвращает mul(LocalPosition, InMatrix.M)
```

<a id="sym-922663"></a>

## LWCMultiplyVector

Shaders/Private/LargeWorldCoordinates.ush, строка 322 · function

```
float3 LWCMultiplyVector(float3 Vector,FLWCMatrix InMatrix)
```

AST · строки 322–325

```
324 Возвращает mul(Vector, (float3x3)InMatrix.M)
```

<a id="sym-922664"></a>

## LWCMultiplyVector

Shaders/Private/LargeWorldCoordinates.ush, строка 327 · function

```
float3 LWCMultiplyVector(float3 Vector,FLWCInverseMatrix InMatrix)
```

AST · строки 327–330

```
329 Возвращает mul(Vector, (float3x3)InMatrix.M)
```

<a id="sym-922665"></a>

## LWCMultiply

Shaders/Private/LargeWorldCoordinates.ush, строка 332 · function

```
FLWCMatrix LWCMultiply(float4x4 Lhs,FLWCMatrix Rhs)
```

AST · строки 332–336

```
334 Объявляет — float4x4 ResultMatrix = mul(Lhs, Rhs.M);
335 Возвращает MakeLWCMatrix(LWCGetTile(Rhs), ResultMatrix)
```

<a id="sym-922666"></a>

## LWCMultiply

Shaders/Private/LargeWorldCoordinates.ush, строка 338 · function

```
FLWCInverseMatrix LWCMultiply(FLWCInverseMatrix Lhs,float4x4 Rhs)
```

AST · строки 338–342

```
340 Объявляет — float4x4 ResultMatrix = mul(Lhs.M, Rhs);
341 Возвращает MakeLWCInverseMatrix(-LWCGetTile(Lhs), ResultMatrix)
```

<a id="sym-922667"></a>

## LWCMultiply

Shaders/Private/LargeWorldCoordinates.ush, строка 344 · function

```
float4x4 LWCMultiply(FLWCMatrix Lhs,FLWCInverseMatrix Rhs)
```

AST · строки 344–351

```
347 Объявляет — float4x4 Result = Lhs.M;
348 Записывает в Result значение mul(Result, MakeTranslationMatrix((LWCGetTile(Lhs) + LWCGetTile(Rhs)) * UE_LWC_RENDER_TILE_SIZE))
349 Записывает в Result значение mul(Result, Rhs.M)
350 Возвращает Result
```

<a id="sym-922668"></a>

## LWCMultiplyTranslation

Shaders/Private/LargeWorldCoordinates.ush, строка 353 · function

```
float4x4 LWCMultiplyTranslation(FLWCMatrix Lhs,FLWCVector3 Rhs)
```

AST · строки 353–359

```
355 Объявляет — float4x4 Result = Lhs.M;
356 Обновляет Result[3].xyz операцией += с (LWCGetTile(Lhs) + LWCGetTile(Rhs)) * UE_LWC_RENDER_TILE_SIZE
357 Обновляет Result[3].xyz операцией += с Rhs.Offset
358 Возвращает Result
```

<a id="sym-922669"></a>

## LWCMultiplyTranslation

Shaders/Private/LargeWorldCoordinates.ush, строка 361 · function

```
FLWCMatrix LWCMultiplyTranslation(float4x4 Lhs,FLWCVector3 Rhs)
```

AST · строки 361–366

```
363 Объявляет — FLWCMatrix Result = MakeLWCMatrix(LWCGetTile(Rhs), Lhs);
364 Обновляет Result.M[3].xyz операцией += с Rhs.Offset
365 Возвращает Result
```

<a id="sym-922670"></a>

## LWCMultiplyTranslation

Shaders/Private/LargeWorldCoordinates.ush, строка 368 · function

```
float4x4 LWCMultiplyTranslation(FLWCVector3 Lhs,FLWCInverseMatrix Rhs)
```

AST · строки 368–372

```
370 Объявляет — float3 Offset = (LWCGetTile(Lhs) + LWCGetTile(Rhs)) * UE_LWC_RENDER_TILE_SIZE + Lhs.Offset;
371 Возвращает mul(MakeTranslationMatrix(Offset), Rhs.M)
```

<a id="sym-922671"></a>

## LWCMultiplyTranslation

Shaders/Private/LargeWorldCoordinates.ush, строка 374 · function

```
FLWCInverseMatrix LWCMultiplyTranslation(FLWCVector3 Lhs,float4x4 Rhs)
```

AST · строки 374–379

```
376 Объявляет — FLWCInverseMatrix Result = MakeLWCInverseMatrix(-LWCGetTile(Lhs), Rhs);
377 Записывает в Result.M значение mul(MakeTranslationMatrix(Lhs.Offset), Result.M)
378 Возвращает Result
```

<a id="sym-922672"></a>

## LWCGetOrigin

Shaders/Private/LargeWorldCoordinates.ush, строка 381 · function

```
FLWCVector3 LWCGetOrigin(FLWCMatrix InMatrix)
```

AST · строки 381–384

```
383 Возвращает MakeLWCVector3(LWCGetTile(InMatrix), InMatrix.M[3].xyz)
```

<a id="sym-922673"></a>

## LWCSetOrigin

Shaders/Private/LargeWorldCoordinates.ush, строка 386 · function

```
void LWCSetOrigin(inout FLWCMatrix InOutMatrix,FLWCVector3 Origin)
```

AST · строки 386–390

```
388 Вызывает LWCSetTile(InOutMatrix, LWCGetTile(Origin))
389 Записывает в InOutMatrix.M[3].xyz значение Origin.Offset
```

<a id="sym-922674"></a>

## LWCMakeRelativeToTile

Shaders/Private/LargeWorldCoordinates.ush, строка 433 · function

```
FLWCScalar LWCMakeRelativeToTile(FLWCScalar V,float NewTile)
```

AST · строки 433–433

```
433 Возвращает MakeLWCScalar(NewTile, LWCToFloat(LWCSubtract(V, MakeLWCScalar(NewTile, (float)0.0f))))
```

<a id="sym-922675"></a>

## LWCMakeRelativeToTile

Shaders/Private/LargeWorldCoordinates.ush, строка 434 · function

```
FLWCVector2 LWCMakeRelativeToTile(FLWCVector2 V,float2 NewTile)
```

AST · строки 434–434

```
434 Возвращает MakeLWCVector2(NewTile, LWCToFloat(LWCSubtract(V, MakeLWCVector2(NewTile, (float2)0.0f))))
```

<a id="sym-922676"></a>

## LWCMakeRelativeToTile

Shaders/Private/LargeWorldCoordinates.ush, строка 435 · function

```
FLWCVector3 LWCMakeRelativeToTile(FLWCVector3 V,float3 NewTile)
```

AST · строки 435–435

```
435 Возвращает MakeLWCVector3(NewTile, LWCToFloat(LWCSubtract(V, MakeLWCVector3(NewTile, (float3)0.0f))))
```

<a id="sym-922677"></a>

## LWCMakeRelativeToTile

Shaders/Private/LargeWorldCoordinates.ush, строка 436 · function

```
FLWCVector4 LWCMakeRelativeToTile(FLWCVector4 V,float4 NewTile)
```

AST · строки 436–436

```
436 Возвращает MakeLWCVector4(NewTile, LWCToFloat(LWCSubtract(V, MakeLWCVector4(NewTile, (float4)0.0f))))
```

<a id="sym-922678"></a>

## LWCMakeRelativeToTile

Shaders/Private/LargeWorldCoordinates.ush, строка 437 · function

```
FLWCMatrix LWCMakeRelativeToTile(FLWCMatrix M,float3 NewTile)
```

AST · строки 437–441

```
439 Вызывает LWCSetOrigin(M, LWCMakeRelativeToTile(LWCGetOrigin(M), NewTile))
440 Возвращает M
```

<a id="sym-922679"></a>

## LWCVectorSum

Shaders/Private/LargeWorldCoordinates.ush, строка 443 · function

```
FLWCScalar LWCVectorSum(FLWCScalar V)
```

AST · строки 443–443

```
443 Возвращает V
```

<a id="sym-922680"></a>

## LWCVectorSum

Shaders/Private/LargeWorldCoordinates.ush, строка 444 · function

```
FLWCScalar LWCVectorSum(FLWCVector2 V)
```

AST · строки 444–444

```
444 Возвращает LWCAdd(LWCGetX(V), LWCGetY(V))
```

<a id="sym-922681"></a>

## LWCVectorSum

Shaders/Private/LargeWorldCoordinates.ush, строка 445 · function

```
FLWCScalar LWCVectorSum(FLWCVector3 V)
```

AST · строки 445–445

```
445 Возвращает LWCAdd(LWCAdd(LWCGetX(V), LWCGetY(V)), LWCGetZ(V))
```

<a id="sym-922682"></a>

## LWCVectorSum

Shaders/Private/LargeWorldCoordinates.ush, строка 446 · function

```
FLWCScalar LWCVectorSum(FLWCVector4 V)
```

AST · строки 446–446

```
446 Возвращает LWCAdd(LWCAdd(LWCAdd(LWCGetX(V), LWCGetY(V)), LWCGetZ(V)), LWCGetW(V))
```

<a id="sym-922683"></a>

## LWCDot

Shaders/Private/LargeWorldCoordinates.ush, строка 448 · function

```
FLWCScalar LWCDot(FLWCScalar Lhs,FLWCScalar Rhs)
```

Возвращает результат LWCMultiply с аргументами Lhs, Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–448

```
448 Возвращает LWCMultiply(Lhs, Rhs)
```

<a id="sym-922684"></a>

## LWCDot

Shaders/Private/LargeWorldCoordinates.ush, строка 449 · function

```
FLWCScalar LWCDot(FLWCScalar Lhs,float Rhs)
```

Возвращает результат LWCMultiply с аргументами Lhs, Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 449–449

```
449 Возвращает LWCMultiply(Lhs, Rhs)
```

<a id="sym-922685"></a>

## LWCDot

Shaders/Private/LargeWorldCoordinates.ush, строка 450 · function

```
FLWCScalar LWCDot(FLWCVector2 Lhs,FLWCVector2 Rhs)
```

AST · строки 450–450

```
450 Возвращает LWCVectorSum(LWCMultiply(Lhs, Rhs))
```

<a id="sym-922686"></a>

## LWCDot

Shaders/Private/LargeWorldCoordinates.ush, строка 451 · function

```
FLWCScalar LWCDot(FLWCVector2 Lhs,float2 Rhs)
```

AST · строки 451–451

```
451 Возвращает LWCVectorSum(LWCMultiply(Lhs, Rhs))
```

<a id="sym-922687"></a>

## LWCDot

Shaders/Private/LargeWorldCoordinates.ush, строка 452 · function

```
FLWCScalar LWCDot(FLWCVector3 Lhs,FLWCVector3 Rhs)
```

AST · строки 452–452

```
452 Возвращает LWCVectorSum(LWCMultiply(Lhs, Rhs))
```

<a id="sym-922688"></a>

## LWCDot

Shaders/Private/LargeWorldCoordinates.ush, строка 453 · function

```
FLWCScalar LWCDot(FLWCVector3 Lhs,float3 Rhs)
```

AST · строки 453–453

```
453 Возвращает LWCVectorSum(LWCMultiply(Lhs, Rhs))
```

<a id="sym-922689"></a>

## LWCDot

Shaders/Private/LargeWorldCoordinates.ush, строка 454 · function

```
FLWCScalar LWCDot(FLWCVector4 Lhs,FLWCVector4 Rhs)
```

AST · строки 454–454

```
454 Возвращает LWCVectorSum(LWCMultiply(Lhs, Rhs))
```

<a id="sym-922690"></a>

## LWCDot

Shaders/Private/LargeWorldCoordinates.ush, строка 455 · function

```
FLWCScalar LWCDot(FLWCVector4 Lhs,float4 Rhs)
```

AST · строки 455–455

```
455 Возвращает LWCVectorSum(LWCMultiply(Lhs, Rhs))
```

<a id="sym-922691"></a>

## LWCLength2Scaled

Shaders/Private/LargeWorldCoordinates.ush, строка 458 · function

```
FLWCScalar LWCLength2Scaled(FLWCScalar V)
```

Возвращает результат LWCSquareScaled с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 458–461

```
460 Возвращает LWCSquareScaled(V)
```

<a id="sym-922692"></a>

## LWCLength2Scaled

Shaders/Private/LargeWorldCoordinates.ush, строка 463 · function

```
FLWCScalar LWCLength2Scaled(FLWCVector2 V)
```

AST · строки 463–468

```
465 Объявляет — FLWCScalar X2 = LWCSquareScaled(LWCGetX(V));
466 Объявляет — FLWCScalar Y2 = LWCSquareScaled(LWCGetY(V));
467 Возвращает LWCAdd(X2, Y2)
```

<a id="sym-922693"></a>

## LWCLength2Scaled

Shaders/Private/LargeWorldCoordinates.ush, строка 470 · function

```
FLWCScalar LWCLength2Scaled(FLWCVector3 V)
```

AST · строки 470–476

```
472 Объявляет — FLWCScalar X2 = LWCSquareScaled(LWCGetX(V));
473 Объявляет — FLWCScalar Y2 = LWCSquareScaled(LWCGetY(V));
474 Объявляет — FLWCScalar Z2 = LWCSquareScaled(LWCGetZ(V));
475 Возвращает LWCAdd(LWCAdd(X2, Y2), Z2)
```

<a id="sym-922694"></a>

## LWCLength2Scaled

Shaders/Private/LargeWorldCoordinates.ush, строка 478 · function

```
FLWCScalar LWCLength2Scaled(FLWCVector4 V)
```

AST · строки 478–485

```
480 Объявляет — FLWCScalar X2 = LWCSquareScaled(LWCGetX(V));
481 Объявляет — FLWCScalar Y2 = LWCSquareScaled(LWCGetY(V));
482 Объявляет — FLWCScalar Z2 = LWCSquareScaled(LWCGetZ(V));
483 Объявляет — FLWCScalar W2 = LWCSquareScaled(LWCGetW(V));
484 Возвращает LWCAdd(LWCAdd(LWCAdd(X2, Y2), Z2), W2)
```

<a id="sym-922695"></a>

## LWCLength

Shaders/Private/LargeWorldCoordinates.ush, строка 489 · function

```
FLWCScalar LWCLength(FLWCScalar V)
```

AST · строки 489–489

```
489 Возвращает MakeLWCScalar(LWCSqrtUnscaled(LWCLength2Scaled(V)), 0.0f)
```

<a id="sym-922696"></a>

## LWCLength

Shaders/Private/LargeWorldCoordinates.ush, строка 490 · function

```
FLWCScalar LWCLength(FLWCVector2 V)
```

AST · строки 490–490

```
490 Возвращает MakeLWCScalar(LWCSqrtUnscaled(LWCLength2Scaled(V)), 0.0f)
```

<a id="sym-922697"></a>

## LWCLength

Shaders/Private/LargeWorldCoordinates.ush, строка 491 · function

```
FLWCScalar LWCLength(FLWCVector3 V)
```

AST · строки 491–491

```
491 Возвращает MakeLWCScalar(LWCSqrtUnscaled(LWCLength2Scaled(V)), 0.0f)
```

<a id="sym-922698"></a>

## LWCLength

Shaders/Private/LargeWorldCoordinates.ush, строка 492 · function

```
FLWCScalar LWCLength(FLWCVector4 V)
```

AST · строки 492–492

```
492 Возвращает MakeLWCScalar(LWCSqrtUnscaled(LWCLength2Scaled(V)), 0.0f)
```

<a id="sym-922699"></a>

## LWCRcpLength

Shaders/Private/LargeWorldCoordinates.ush, строка 494 · function

```
float LWCRcpLength(FLWCScalar V)
```

AST · строки 494–494

```
494 Возвращает LWCRsqrtScaled(LWCLength2Scaled(V), UE_LWC_RENDER_TILE_SIZE_RCP)
```

<a id="sym-922700"></a>

## LWCRcpLength

Shaders/Private/LargeWorldCoordinates.ush, строка 495 · function

```
float LWCRcpLength(FLWCVector2 V)
```

AST · строки 495–495

```
495 Возвращает LWCRsqrtScaled(LWCLength2Scaled(V), UE_LWC_RENDER_TILE_SIZE_RCP)
```

<a id="sym-922701"></a>

## LWCRcpLength

Shaders/Private/LargeWorldCoordinates.ush, строка 496 · function

```
float LWCRcpLength(FLWCVector3 V)
```

AST · строки 496–496

```
496 Возвращает LWCRsqrtScaled(LWCLength2Scaled(V), UE_LWC_RENDER_TILE_SIZE_RCP)
```

<a id="sym-922702"></a>

## LWCRcpLength

Shaders/Private/LargeWorldCoordinates.ush, строка 497 · function

```
float LWCRcpLength(FLWCVector4 V)
```

AST · строки 497–497

```
497 Возвращает LWCRsqrtScaled(LWCLength2Scaled(V), UE_LWC_RENDER_TILE_SIZE_RCP)
```

<a id="sym-922703"></a>

## LWCNormalize

Shaders/Private/LargeWorldCoordinates.ush, строка 499 · function

```
float LWCNormalize(FLWCScalar V)
```

AST · строки 499–499

```
499 Возвращает 1.0f
```

<a id="sym-922704"></a>

## LWCNormalize

Shaders/Private/LargeWorldCoordinates.ush, строка 500 · function

```
float2 LWCNormalize(FLWCVector2 V)
```

AST · строки 500–500

```
500 Возвращает LWCToFloat(LWCMultiply(V, LWCRcpLength(V)))
```

<a id="sym-922705"></a>

## LWCNormalize

Shaders/Private/LargeWorldCoordinates.ush, строка 501 · function

```
float3 LWCNormalize(FLWCVector3 V)
```

AST · строки 501–501

```
501 Возвращает LWCToFloat(LWCMultiply(V, LWCRcpLength(V)))
```

<a id="sym-922706"></a>

## LWCNormalize

Shaders/Private/LargeWorldCoordinates.ush, строка 502 · function

```
float4 LWCNormalize(FLWCVector4 V)
```

AST · строки 502–502

```
502 Возвращает LWCToFloat(LWCMultiply(V, LWCRcpLength(V)))
```

<a id="sym-922707"></a>

## LWCDistance

Shaders/Private/LargeWorldCoordinates.ush, строка 505 · function

```
FLWCScalar LWCDistance(FLWCScalar A,FLWCScalar B)
```

AST · строки 505–505

```
505 Возвращает LWCAbs(LWCSubtract(A, B))
```

<a id="sym-922708"></a>

## LWCDistance

Shaders/Private/LargeWorldCoordinates.ush, строка 506 · function

```
FLWCScalar LWCDistance(FLWCVector2 A,FLWCVector2 B)
```

AST · строки 506–506

```
506 Возвращает LWCLength(LWCSubtract(A, B))
```

<a id="sym-922709"></a>

## LWCDistance

Shaders/Private/LargeWorldCoordinates.ush, строка 507 · function

```
FLWCScalar LWCDistance(FLWCVector3 A,FLWCVector3 B)
```

AST · строки 507–507

```
507 Возвращает LWCLength(LWCSubtract(A, B))
```

<a id="sym-922710"></a>

## LWCDistance

Shaders/Private/LargeWorldCoordinates.ush, строка 508 · function

```
FLWCScalar LWCDistance(FLWCVector4 A,FLWCVector4 B)
```

AST · строки 508–508

```
508 Возвращает LWCLength(LWCSubtract(A, B))
```

<a id="sym-922711"></a>

## LWCHackToFloat

Shaders/Private/LargeWorldCoordinates.ush, строка 514 · function

```
float3 LWCHackToFloat(FLWCVector3 v)
```

AST · строки 514–514

```
514 Возвращает (float3)0.0f
```

<a id="sym-922712"></a>

## LWCHackToFloat

Shaders/Private/LargeWorldCoordinates.ush, строка 515 · function

```
float4 LWCHackToFloat(FLWCVector4 v)
```

AST · строки 515–515

```
515 Возвращает (float4)0.0f
```

<a id="sym-922713"></a>

## LWCHackToFloat

Shaders/Private/LargeWorldCoordinates.ush, строка 516 · function

```
float4x4 LWCHackToFloat(FLWCMatrix v)
```

AST · строки 516–516

```
516 Возвращает (float4x4)0.0f
```

<a id="sym-922714"></a>

## LWCHackToFloat

Shaders/Private/LargeWorldCoordinates.ush, строка 517 · function

```
float4x4 LWCHackToFloat(FLWCInverseMatrix v)
```

AST · строки 517–517

```
517 Возвращает (float4x4)0.0f
```

<a id="sym-922715"></a>

## DEFINE_DF_TO_TILEOFFSET_OPERATOR

Shaders/Private/LargeWorldCoordinates.ush, строка 555 · function

```
DEFINE_DF_TO_TILEOFFSET_OPERATOR(FDFScalar,FLWCScalar,MakeLWCScalar,float)
```

Границы Ctags · строки 555–573

```
568 Объявляет — FLWCVector3 PosHigh = DFToTileOffset(MakeDFVector3(In.PostTranslation, 0));
570 Объявляет — float4x4 M = MultiplyTranslation(In.M, PosHigh.Offset);
571 Объявляет — float3 Tile = PosHigh.Tile;
572 Возвращает MakeLWCMatrix(Tile, M)
```

<a id="sym-922716"></a>

## DFFastToTileOffset

Shaders/Private/LargeWorldCoordinates.ush, строка 575 · function

```
FLWCMatrix DFFastToTileOffset(FDFMatrix In)
```

AST · строки 575–584

```
577 Ветка препроцессора — #if UE_DF_NO_FAST_MATH
578   Возвращает DFToTileOffset(In)
579   Ветка препроцессора — #else
580     Объявляет — float4x4 M = In.M;
581     Объявляет — float3 Tile = In.PostTranslation / UE_LWC_RENDER_TILE_SIZE;
582     Возвращает MakeLWCMatrix(Tile, M)
```

<a id="sym-922717"></a>

## DFToTileOffset

Shaders/Private/LargeWorldCoordinates.ush, строка 586 · function

```
FLWCInverseMatrix DFToTileOffset(FDFInverseMatrix In)
```

AST · строки 586–592

```
588 Объявляет — FLWCVector3 PosHigh = DFToTileOffset(MakeDFVector3(In.PreTranslation, 0));
589 Объявляет — float4x4 M = MultiplyTranslation(-PosHigh.Offset, In.M);
590 Объявляет — float3 Tile = PosHigh.Tile;
591 Возвращает MakeLWCInverseMatrix(Tile, M)
```

<a id="sym-922718"></a>

## DFFastToTileOffset

Shaders/Private/LargeWorldCoordinates.ush, строка 594 · function

```
FLWCInverseMatrix DFFastToTileOffset(FDFInverseMatrix In)
```

AST · строки 594–603

```
596 Ветка препроцессора — #if UE_DF_NO_FAST_MATH
597   Возвращает DFToTileOffset(In)
598   Ветка препроцессора — #else
599     Объявляет — float4x4 M = In.M;
600     Объявляет — float3 Tile = In.PreTranslation / UE_LWC_RENDER_TILE_SIZE;
601     Возвращает MakeLWCInverseMatrix(Tile, M)
```

<a id="sym-922719"></a>

## DFFromTileOffset

Shaders/Private/LargeWorldCoordinates.ush, строка 607 · function

```
FDFScalar DFFromTileOffset(FLWCScalar In)
```

AST · строки 607–611

```
609 Объявляет — float TileOffset = In.Tile * UE_LWC_RENDER_TILE_SIZE;
610 Возвращает DFFastTwoSum(TileOffset, In.Offset)
```

<a id="sym-922720"></a>

## DFFromTileOffset

Shaders/Private/LargeWorldCoordinates.ush, строка 613 · function

```
FDFVector2 DFFromTileOffset(FLWCVector2 In)
```

AST · строки 613–617

```
615 Объявляет — float2 TileOffset = In.Tile * UE_LWC_RENDER_TILE_SIZE;
616 Возвращает DFFastTwoSum(TileOffset, In.Offset)
```

<a id="sym-922721"></a>

## DFFromTileOffset

Shaders/Private/LargeWorldCoordinates.ush, строка 619 · function

```
FDFVector3 DFFromTileOffset(FLWCVector3 In)
```

AST · строки 619–623

```
621 Объявляет — float3 TileOffset = In.Tile * UE_LWC_RENDER_TILE_SIZE;
622 Возвращает DFFastTwoSum(TileOffset, In.Offset)
```

<a id="sym-922722"></a>

## DFFromTileOffset

Shaders/Private/LargeWorldCoordinates.ush, строка 625 · function

```
FDFVector4 DFFromTileOffset(FLWCVector4 In)
```

AST · строки 625–629

```
627 Объявляет — float4 TileOffset = In.Tile * UE_LWC_RENDER_TILE_SIZE;
628 Возвращает DFFastTwoSum(TileOffset, In.Offset)
```

<a id="sym-922723"></a>

## DFFromTileOffset

Shaders/Private/LargeWorldCoordinates.ush, строка 631 · function

```
FDFMatrix DFFromTileOffset(FLWCMatrix In)
```

AST · строки 631–636

```
633 Объявляет — float4x4 M = In.M;
634 Объявляет — float3 PostTranslation = In.Tile * UE_LWC_RENDER_TILE_SIZE;
635 Возвращает MakeDFMatrix(PostTranslation, M)
```

<a id="sym-922724"></a>

## DFFromTileOffset

Shaders/Private/LargeWorldCoordinates.ush, строка 638 · function

```
FDFInverseMatrix DFFromTileOffset(FLWCInverseMatrix In)
```

AST · строки 638–643

```
640 Объявляет — float4x4 M = In.M;
641 Объявляет — float3 PreTranslation = -In.Tile * UE_LWC_RENDER_TILE_SIZE;
642 Возвращает MakeDFInverseMatrix(PreTranslation, M)
```

<a id="sym-922725"></a>

## LWCToFloat

Shaders/Private/LargeWorldCoordinates.ush, строка 648 · function

```
float LWCToFloat(FDFScalar Value)
```

Возвращает результат DFDemote с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 648–648

```
648 Возвращает DFDemote(Value)
```

<a id="sym-922726"></a>

## LWCToFloat

Shaders/Private/LargeWorldCoordinates.ush, строка 649 · function

```
float2 LWCToFloat(FDFVector2 Value)
```

Возвращает результат DFDemote с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 649–649

```
649 Возвращает DFDemote(Value)
```

<a id="sym-922727"></a>

## LWCToFloat

Shaders/Private/LargeWorldCoordinates.ush, строка 650 · function

```
float3 LWCToFloat(FDFVector3 Value)
```

Возвращает результат DFDemote с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 650–650

```
650 Возвращает DFDemote(Value)
```

<a id="sym-922728"></a>

## LWCToFloat

Shaders/Private/LargeWorldCoordinates.ush, строка 651 · function

```
float4 LWCToFloat(FDFVector4 Value)
```

Возвращает результат DFDemote с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 651–651

```
651 Возвращает DFDemote(Value)
```

<a id="sym-922729"></a>

## LWCToFloat

Shaders/Private/LargeWorldCoordinates.ush, строка 652 · function

```
float4x4 LWCToFloat(FDFMatrix Value)
```

Возвращает результат DFDemote с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 652–652

```
652 Возвращает DFDemote(Value)
```

<a id="sym-922730"></a>

## LWCToFloat

Shaders/Private/LargeWorldCoordinates.ush, строка 653 · function

```
float4x4 LWCToFloat(FDFInverseMatrix Value)
```

Возвращает результат DFDemote с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 653–653

```
653 Возвращает DFDemote(Value)
```

<a id="sym-922731"></a>

## WaveReadLaneAt

Shaders/Private/LargeWorldCoordinates.ush, строка 656 · function

```
FLWCMatrix WaveReadLaneAt(FLWCMatrix In,uint SrcIndex)
```

AST · строки 656–665

```
658 Объявляет — FLWCMatrix Result;
659 Записывает в Result.M[0] значение WaveReadLaneAt(In.M[0], SrcIndex)
660 Записывает в Result.M[1] значение WaveReadLaneAt(In.M[1], SrcIndex)
661 Записывает в Result.M[2] значение WaveReadLaneAt(In.M[2], SrcIndex)
662 Записывает в Result.M[3] значение WaveReadLaneAt(In.M[3], SrcIndex)
663 Записывает в Result.Tile значение WaveReadLaneAt(In.Tile, SrcIndex)
664 Возвращает Result
```

<a id="sym-922732"></a>

## WaveReadLaneAt

Shaders/Private/LargeWorldCoordinates.ush, строка 667 · function

```
FLWCInverseMatrix WaveReadLaneAt(FLWCInverseMatrix In,uint SrcIndex)
```

AST · строки 667–676

```
669 Объявляет — FLWCInverseMatrix Result;
670 Записывает в Result.M[0] значение WaveReadLaneAt(In.M[0], SrcIndex)
671 Записывает в Result.M[1] значение WaveReadLaneAt(In.M[1], SrcIndex)
672 Записывает в Result.M[2] значение WaveReadLaneAt(In.M[2], SrcIndex)
673 Записывает в Result.M[3] значение WaveReadLaneAt(In.M[3], SrcIndex)
674 Записывает в Result.Tile значение WaveReadLaneAt(In.Tile, SrcIndex)
675 Возвращает Result
```

<a id="sym-922733"></a>

## ApplyLensDistortionOnViewportUV

Shaders/Private/LensDistortion.ush, строка 8 · function

```
float2 ApplyLensDistortionOnViewportUV(Texture2D<float2> DisplacementTexture,SamplerState DisplacementSampler,float2 DestViewportUV)
```

AST · строки 8–11

```
10 Возвращает DestViewportUV + DisplacementTexture.SampleLevel(DisplacementSampler, DestViewportUV, 0)
```

<a id="sym-922734"></a>

## ApplyLensDistortionOnScreenPos

Shaders/Private/LensDistortion.ush, строка 13 · function

```
float2 ApplyLensDistortionOnScreenPos(Texture2D<float2> DisplacementTexture,SamplerState DisplacementSampler,float2 DestScreenPos)
```

AST · строки 13–18

```
15 Объявляет — float2 DestViewportUV = ScreenPosToViewportUV(DestScreenPos);
17 Возвращает DestScreenPos + DisplacementTexture.SampleLevel(DisplacementSampler, DestViewportUV, 0) * float2(2, -2)
```

<a id="sym-922735"></a>

## ApplyLensDistortionOnViewportUV

Shaders/Private/LensDistortion.ush, строка 22 · function

```
float2 ApplyLensDistortionOnViewportUV(Texture2D<float2> DisplacementTexture,float2 DestViewportUV)
```

Возвращает результат ApplyLensDistortionOnViewportUV с аргументами DisplacementTexture, GlobalBilinearClampedSampler, DestViewportUV. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает ApplyLensDistortionOnViewportUV(DisplacementTexture, GlobalBilinearClampedSampler, DestViewportUV)
```

<a id="sym-922736"></a>

## ApplyLensDistortionOnScreenPos

Shaders/Private/LensDistortion.ush, строка 27 · function

```
float2 ApplyLensDistortionOnScreenPos(Texture2D<float2> DisplacementTexture,float2 DestScreenPos)
```

Возвращает результат ApplyLensDistortionOnScreenPos с аргументами DisplacementTexture, GlobalBilinearClampedSampler, DestScreenPos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает ApplyLensDistortionOnScreenPos(DisplacementTexture, GlobalBilinearClampedSampler, DestScreenPos)
```

<a id="sym-922737"></a>

## LightAccumulator_AddSplit

Shaders/Private/LightAccumulator.ush, строка 58 · function

```
void LightAccumulator_AddSplit(inout FLightAccumulator In,float3 DiffuseTotalLight,float3 SpecularTotalLight,float3 ScatterableLight,float3 CommonMultiplier,const bool bNeedsSeparateSubsurfaceLightAccumulation)
```

AST · строки 58–83

```
61 Обновляет In.TotalLight операцией += с (DiffuseTotalLight + SpecularTotalLight) * CommonMultiplier
62 Обновляет In.TotalLightLuminance операцией += с Luminance((DiffuseTotalLight + SpecularTotalLight) * CommonMultiplier)
65 Если (bNeedsSeparateSubsurfaceLightAccumulation)
67   Если (SUBSURFACE_CHANNEL_MODE == 1)
69     Если (View.bCheckerboardSubsurfaceProfileRendering == 0)
71       Обновляет In.ScatterableLightLuma операцией += с Luminance(ScatterableLight * CommonMultiplier)
74   Иначе
74     Если (SUBSURFACE_CHANNEL_MODE == 2)
77       Обновляет In.ScatterableLight операцией += с ScatterableLight * CommonMultiplier
81 Обновляет In.TotalLightDiffuse операцией += с DiffuseTotalLight * CommonMultiplier
82 Обновляет In.TotalLightSpecular операцией += с SpecularTotalLight * CommonMultiplier
```

<a id="sym-922738"></a>

## LightAccumulator_Add

Shaders/Private/LightAccumulator.ush, строка 85 · function

```
void LightAccumulator_Add(inout FLightAccumulator In,float3 TotalLight,float3 ScatterableLight,float3 CommonMultiplier,const bool bNeedsSeparateSubsurfaceLightAccumulation)
```

Передаёт управление LightAccumulator_AddSplit с аргументами In, TotalLight, 0.0f, ScatterableLight, CommonMultiplier, bNeedsSeparateSubsurfaceLightAccumulation. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает LightAccumulator_AddSplit(In, TotalLight, 0.0f, ScatterableLight, CommonMultiplier, bNeedsSeparateSubsurfaceLightAccumulation)
```

<a id="sym-922739"></a>

## ConvertEstimatedCostToColor

Shaders/Private/LightAccumulator.ush, строка 90 · function

```
float4 ConvertEstimatedCostToColor(float EstimatedCost)
```

AST · строки 90–93

```
92 Возвращает 0.1f * float4(1.0f, 0.25f, 0.075f, 0) * EstimatedCost
```

<a id="sym-922740"></a>

## LightAccumulator_GetResult

Shaders/Private/LightAccumulator.ush, строка 98 · function

```
float4 LightAccumulator_GetResult(FLightAccumulator In)
```

AST · строки 98–137

```
100 Объявляет — float4 Ret;
102 Если (VISUALIZE_LIGHT_CULLING == 1)
105   Записывает в Ret значение ConvertEstimatedCostToColor(In.EstimatedCost)
107 Иначе
109   Записывает в Ret значение float4(In.TotalLight, 0)
111   Если (SUBSURFACE_CHANNEL_MODE == 1 )
121     Если (View.bCheckerboardSubsurfaceProfileRendering == 0 && View.bSubsurfacePostprocessEnabled)
124       Записывает в Ret.a значение In.ScatterableLightLuma
127   Иначе
127     Если (SUBSURFACE_CHANNEL_MODE == 2)
131       Записывает в Ret.a значение Luminance(In.ScatterableLight)
136 Возвращает Ret
```

<a id="sym-922741"></a>

## LightAccumulator_GetResultSplit

Shaders/Private/LightAccumulator.ush, строка 140 · function

```
FDeferredLightingSplit LightAccumulator_GetResultSplit(FLightAccumulator In)
```

AST · строки 140–179

```
142 Объявляет — float4 RetDiffuse;
143 Объявляет — float4 RetSpecular;
145 Если (VISUALIZE_LIGHT_CULLING == 1)
148   Записывает в RetDiffuse значение ConvertEstimatedCostToColor(In.EstimatedCost)
149   Записывает в RetSpecular значение RetDiffuse
151 Иначе
153   Записывает в RetDiffuse значение float4(In.TotalLightDiffuse, 0)
154   Записывает в RetSpecular значение float4(In.TotalLightSpecular, 0)
156   Если (SUBSURFACE_CHANNEL_MODE == 1 )
158     Если (View.bCheckerboardSubsurfaceProfileRendering == 0 && View.bSubsurfacePostprocessEnabled)
161       Записывает в RetDiffuse.a значение In.ScatterableLightLuma
164   Иначе
164     Если (SUBSURFACE_CHANNEL_MODE == 2)
168       Записывает в RetDiffuse.a значение Luminance(In.ScatterableLight)
173 Объявляет — FDeferredLightingSplit Ret;
174 Записывает в Ret.DiffuseLighting значение RetDiffuse
175 Записывает в Ret.SpecularLighting значение RetSpecular
176 Записывает в Ret.LightingLuminance значение In.TotalLightLuminance
178 Возвращает Ret
```

<a id="sym-922742"></a>

## GetInitialisedSubstrateDeferredLighting

Shaders/Private/LightAccumulator.ush, строка 205 · function

```
FSubstrateDeferredLighting GetInitialisedSubstrateDeferredLighting()
```

AST · строки 205–209

```
207 Объявляет — FSubstrateDeferredLighting Result = (FSubstrateDeferredLighting)0;
208 Возвращает Result
```

<a id="sym-922743"></a>

## AccumulateSubstrateDeferredLighting

Shaders/Private/LightAccumulator.ush, строка 211 · function

```
void AccumulateSubstrateDeferredLighting(inout FSubstrateDeferredLighting SubstrateLighting,FLightAccumulator In,bool bDiffuseIsSubsurface,bool bIsToplayer)
```

AST · строки 211–233

```
213 Объявляет — FDeferredLightingSplit DiffSpec = LightAccumulator_GetResultSplit(In);
215 Ветка препроцессора — #if SUBSTRATE_OPAQUE_ROUGH_REFRACTION_ENABLED
216   Если (bIsToplayer)
218     Обновляет SubstrateLighting.SceneColor операцией += с DiffSpec.SpecularLighting + (bDiffuseIsSubsurface ? 0 : DiffSpec.DiffuseLighting)
219     Обновляет SubstrateLighting.OpaqueRoughRefractionSceneColor операцией += с 0.0
220     Обновляет SubstrateLighting.SubSurfaceSceneColor операцией += с (bDiffuseIsSubsurface ? DiffSpec.DiffuseLighting : 0).rgb
222   Иначе
224     Обновляет SubstrateLighting.SceneColor операцией += с 0.0
225     Обновляет SubstrateLighting.OpaqueRoughRefractionSceneColor операцией += с (DiffSpec.SpecularLighting +(bDiffuseIsSubsurface ? 0 : DiffSpec.DiffuseLighting)).rgb
226     Обновляет SubstrateLighting.SubSurfaceSceneColor операцией += с (bDiffuseIsSubsurface ? DiffSpec.DiffuseLighting : 0).rgb
228   Ветка препроцессора — #else
229     Обновляет SubstrateLighting.SceneColor операцией += с DiffSpec.DiffuseLighting + DiffSpec.SpecularLighting
232 Обновляет SubstrateLighting.EstimatedCost операцией += с In.EstimatedCost
```

<a id="sym-922744"></a>

## InitRectTexture

Shaders/Private/LightData.ush, строка 31 · function

```
FRectTexture InitRectTexture()
```

AST · строки 31–38

```
33 Объявляет — FRectTexture Out;
34 Записывает в Out.AtlasUVOffset значение 0
35 Записывает в Out.AtlasUVScale значение 0
36 Записывает в Out.AtlasMaxLevel значение MAX_RECT_ATLAS_MIP
37 Возвращает Out
```

<a id="sym-922745"></a>

## UnpackRectLightData

Shaders/Private/LightData.ush, строка 47 · function

```
FRectLightData UnpackRectLightData(uint In0,uint In1,uint In2)
```

AST · строки 47–56

```
49 Объявляет — FRectLightData Out;
50 Записывает в Out.AtlasData.AtlasUVOffset значение half2(f16tof32(In0 & 0xFFFF), f16tof32(In0 >> 16))
51 Записывает в Out.AtlasData.AtlasUVScale значение half2(f16tof32(In1 & 0xFFFF), f16tof32(In1 >> 16))
52 Записывает в Out.BarnLength значение f16tof32(In2 & 0xFFFF)
53 Записывает в Out.BarnCosAngle значение UnpackUnorm10(In2 >> 16)
54 Записывает в Out.AtlasData.AtlasMaxLevel значение half(In2 >> 26)
55 Возвращает Out
```

<a id="sym-922746"></a>

## UnpackLightTranslatedWorldPosition

Shaders/Private/LightData.ush, строка 208 · function

```
float3 UnpackLightTranslatedWorldPosition(FForwardLightData In)
```

AST · строки 208–211

```
210 Возвращает In.LightPositionAndInvRadius.xyz
```

<a id="sym-922747"></a>

## UnpackLightTranslatedWorldPosition

Shaders/Private/LightData.ush, строка 213 · function

```
float3 UnpackLightTranslatedWorldPosition(FLocalLightData In)
```

Возвращает результат UnpackLightTranslatedWorldPosition с аргументами In.Internal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает UnpackLightTranslatedWorldPosition(In.Internal)
```

<a id="sym-922748"></a>

## UnpackLightInvRadius

Shaders/Private/LightData.ush, строка 218 · function

```
float UnpackLightInvRadius(FForwardLightData In)
```

AST · строки 218–221

```
220 Возвращает In.LightPositionAndInvRadius.w
```

<a id="sym-922749"></a>

## UnpackLightInvRadius

Shaders/Private/LightData.ush, строка 223 · function

```
float UnpackLightInvRadius(FLocalLightData In)
```

Возвращает результат UnpackLightInvRadius с аргументами In.Internal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает UnpackLightInvRadius(In.Internal)
```

<a id="sym-922750"></a>

## UnpackLightDirection

Shaders/Private/LightData.ush, строка 228 · function

```
float3 UnpackLightDirection(FForwardLightData In)
```

AST · строки 228–231

```
230 Возвращает In.LightDirectionAndSceneInfoExtraDataPacked.xyz
```

<a id="sym-922751"></a>

## UnpackLightDirection

Shaders/Private/LightData.ush, строка 233 · function

```
float3 UnpackLightDirection(FLocalLightData In)
```

Возвращает результат UnpackLightDirection с аргументами In.Internal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает UnpackLightDirection(In.Internal)
```

<a id="sym-922752"></a>

## UnpackLightSceneInfoExtraDataPacked

Shaders/Private/LightData.ush, строка 238 · function

```
uint UnpackLightSceneInfoExtraDataPacked(FForwardLightData In)
```

Возвращает результат asuint с аргументами In.LightDirectionAndSceneInfoExtraDataPacked.w. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает asuint(In.LightDirectionAndSceneInfoExtraDataPacked.w)
```

<a id="sym-922753"></a>

## UnpackLightSceneInfoExtraDataPacked

Shaders/Private/LightData.ush, строка 243 · function

```
uint UnpackLightSceneInfoExtraDataPacked(FLocalLightData In)
```

Возвращает результат UnpackLightSceneInfoExtraDataPacked с аргументами In.Internal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–246

```
245 Возвращает UnpackLightSceneInfoExtraDataPacked(In.Internal)
```

<a id="sym-922754"></a>

## UnpackLightColor

Shaders/Private/LightData.ush, строка 248 · function

```
float3 UnpackLightColor(float2 In)
```

AST · строки 248–255

```
250 Объявляет — float3 Dir = float3( ((asuint(In.y) >> 0) & 0x3FF), ((asuint(In.y) >> 10) & 0x3FF), ((asuint(In.y) >> 20) & 0x3FF));
254 Возвращает In.x * Dir
```

<a id="sym-922755"></a>

## UnpackLightColor

Shaders/Private/LightData.ush, строка 257 · function

```
float3 UnpackLightColor(FForwardLightData In)
```

Возвращает результат UnpackLightColor с аргументами In.LightColorAndIdAndFalloffExponentAndRayEndBias.xy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–260

```
259 Возвращает UnpackLightColor(In.LightColorAndIdAndFalloffExponentAndRayEndBias.xy)
```

<a id="sym-922756"></a>

## UnpackLightColor

Shaders/Private/LightData.ush, строка 262 · function

```
float3 UnpackLightColor(FLocalLightData In)
```

Возвращает результат UnpackLightColor с аргументами In.Internal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает UnpackLightColor(In.Internal)
```

<a id="sym-922757"></a>

## UnpackLightFalloffExponent

Shaders/Private/LightData.ush, строка 267 · function

```
float UnpackLightFalloffExponent(FForwardLightData In)
```

AST · строки 267–270

```
269 Возвращает f16tof32(asuint(In.LightColorAndIdAndFalloffExponentAndRayEndBias.w) & 0xFFFF)
```

<a id="sym-922758"></a>

## UnpackLightFalloffExponent

Shaders/Private/LightData.ush, строка 272 · function

```
float UnpackLightFalloffExponent(FLocalLightData In)
```

Возвращает результат UnpackLightFalloffExponent с аргументами In.Internal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–275

```
274 Возвращает UnpackLightFalloffExponent(In.Internal)
```

<a id="sym-922759"></a>

## UnpackLightRayEndBias

Shaders/Private/LightData.ush, строка 277 · function

```
float UnpackLightRayEndBias(FForwardLightData In)
```

AST · строки 277–280

```
279 Возвращает f16tof32(asuint(In.LightColorAndIdAndFalloffExponentAndRayEndBias.w) >> 16)
```

<a id="sym-922760"></a>

## UnpackLightRayEndBias

Shaders/Private/LightData.ush, строка 282 · function

```
float UnpackLightRayEndBias(FLocalLightData In)
```

Возвращает результат UnpackLightRayEndBias с аргументами In.Internal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–285

```
284 Возвращает UnpackLightRayEndBias(In.Internal)
```

<a id="sym-922761"></a>

## UnpackShadowMapChannelMask

Shaders/Private/LightData.ush, строка 287 · function

```
float4 UnpackShadowMapChannelMask(uint In)
```

AST · строки 287–291

```
290 Возвращает float4((In & 0x1), (In & 0x2) >> 1, (In & 0x4) >> 2, (In & 0x8) >> 3)
```

<a id="sym-922762"></a>

## UnpackLightingChannelMask

Shaders/Private/LightData.ush, строка 293 · function

```
uint UnpackLightingChannelMask(uint InLightSceneInfoExtraDataPacked)
```

AST · строки 293–296

```
295 Возвращает (InLightSceneInfoExtraDataPacked >> LIGHT_EXTRA_DATA_BIT_OFFSET_LIGHTING_CHANNEL_MASK) & LIGHTING_CHANNEL_MASK
```

<a id="sym-922763"></a>

## UnpackLightingChannelMask

Shaders/Private/LightData.ush, строка 298 · function

```
uint UnpackLightingChannelMask(FForwardLightData In)
```

AST · строки 298–302

```
300 Объявляет — const uint LightSceneInfoExtraDataPacked = asuint(In.LightDirectionAndSceneInfoExtraDataPacked.w);
301 Возвращает UnpackLightingChannelMask(LightSceneInfoExtraDataPacked)
```

<a id="sym-922764"></a>

## UnpackLightingChannelMask

Shaders/Private/LightData.ush, строка 304 · function

```
uint UnpackLightingChannelMask(FLocalLightData In)
```

Возвращает результат UnpackLightingChannelMask с аргументами In.Internal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает UnpackLightingChannelMask(In.Internal)
```

<a id="sym-922765"></a>

## UnpackLightType

Shaders/Private/LightData.ush, строка 309 · function

```
uint UnpackLightType(uint InLightSceneInfoExtraDataPacked)
```

AST · строки 309–312

```
311 Возвращает (InLightSceneInfoExtraDataPacked >> LIGHT_EXTRA_DATA_BIT_OFFSET_LIGHT_TYPE) & 0x3
```

<a id="sym-922766"></a>

## UnpackCastShadow

Shaders/Private/LightData.ush, строка 314 · function

```
bool UnpackCastShadow(uint InLightSceneInfoExtraDataPacked)
```

AST · строки 314–317

```
316 Возвращает ((InLightSceneInfoExtraDataPacked >> LIGHT_EXTRA_DATA_BIT_OFFSET_CAST_SHADOW) & 0x1) != 0
```

<a id="sym-922767"></a>

## UnpackCastShadow

Shaders/Private/LightData.ush, строка 319 · function

```
bool UnpackCastShadow(FForwardLightData In)
```

AST · строки 319–323

```
321 Объявляет — const uint LightSceneInfoExtraDataPacked = asuint(In.LightDirectionAndSceneInfoExtraDataPacked.w);
322 Возвращает UnpackCastShadow(LightSceneInfoExtraDataPacked)
```

<a id="sym-922768"></a>

## UnpackCastShadow

Shaders/Private/LightData.ush, строка 325 · function

```
bool UnpackCastShadow(FLocalLightData In)
```

Возвращает результат UnpackCastShadow с аргументами In.Internal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–328

```
327 Возвращает UnpackCastShadow(In.Internal)
```

<a id="sym-922769"></a>

## UnpackCastVolumetricShadow

Shaders/Private/LightData.ush, строка 330 · function

```
bool UnpackCastVolumetricShadow(uint InLightSceneInfoExtraDataPacked)
```

AST · строки 330–333

```
332 Возвращает ((InLightSceneInfoExtraDataPacked >> LIGHT_EXTRA_DATA_BIT_OFFSET_CAST_VOLUMETRIC_SHADOWS) & 0x1) != 0
```

<a id="sym-922770"></a>

## UnpackCastVolumetricShadow

Shaders/Private/LightData.ush, строка 335 · function

```
bool UnpackCastVolumetricShadow(FForwardLightData In)
```

AST · строки 335–339

```
337 Объявляет — const uint LightSceneInfoExtraDataPacked = asuint(In.LightDirectionAndSceneInfoExtraDataPacked.w);
338 Возвращает UnpackCastVolumetricShadow(LightSceneInfoExtraDataPacked)
```

<a id="sym-922771"></a>

## UnpackCastVolumetricShadow

Shaders/Private/LightData.ush, строка 341 · function

```
bool UnpackCastVolumetricShadow(FLocalLightData In)
```

Возвращает результат UnpackCastVolumetricShadow с аргументами In.Internal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–344

```
343 Возвращает UnpackCastVolumetricShadow(In.Internal)
```

<a id="sym-922772"></a>

## UnpackUseTransmission

Shaders/Private/LightData.ush, строка 346 · function

```
bool UnpackUseTransmission(uint InLightSceneInfoExtraDataPacked)
```

AST · строки 346–349

```
348 Возвращает ((InLightSceneInfoExtraDataPacked >> LIGHT_EXTRA_DATA_BIT_OFFSET_USE_TRANSMISSION) & 0x1) != 0
```

<a id="sym-922773"></a>

## UnpackUseTransmission

Shaders/Private/LightData.ush, строка 351 · function

```
bool UnpackUseTransmission(FForwardLightData In)
```

AST · строки 351–355

```
353 Объявляет — const uint LightSceneInfoExtraDataPacked = asuint(In.LightDirectionAndSceneInfoExtraDataPacked.w);
354 Возвращает UnpackUseTransmission(LightSceneInfoExtraDataPacked)
```

<a id="sym-922774"></a>

## UnpackHasLightFunction

Shaders/Private/LightData.ush, строка 357 · function

```
bool UnpackHasLightFunction(uint InLightSceneInfoExtraDataPacked)
```

AST · строки 357–360

```
359 Возвращает ((InLightSceneInfoExtraDataPacked >> LIGHT_EXTRA_DATA_BIT_OFFSET_HAS_LIGHT_FUNCTION) & 0x1) != 0
```

<a id="sym-922775"></a>

## UnpackHasLightFunction

Shaders/Private/LightData.ush, строка 362 · function

```
bool UnpackHasLightFunction(FForwardLightData In)
```

AST · строки 362–366

```
364 Объявляет — const uint LightSceneInfoExtraDataPacked = asuint(In.LightDirectionAndSceneInfoExtraDataPacked.w);
365 Возвращает UnpackHasLightFunction(LightSceneInfoExtraDataPacked)
```

<a id="sym-922776"></a>

## UnpackHasLightFunction

Shaders/Private/LightData.ush, строка 368 · function

```
bool UnpackHasLightFunction(FLocalLightData In)
```

Возвращает результат UnpackHasLightFunction с аргументами In.Internal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–371

```
370 Возвращает UnpackHasLightFunction(In.Internal)
```

<a id="sym-922777"></a>

## UnpackLightFunctionAtlasIndex

Shaders/Private/LightData.ush, строка 373 · function

```
uint UnpackLightFunctionAtlasIndex(uint InLightSceneInfoExtraDataPacked)
```

AST · строки 373–376

```
375 Возвращает ((InLightSceneInfoExtraDataPacked >> LIGHT_EXTRA_DATA_BIT_OFFSET_LIGHT_FUNCTION_ATLAS_LIGHT_INDEX) & 0xFF)
```

<a id="sym-922778"></a>

## UnpackLightFunctionAtlasIndex

Shaders/Private/LightData.ush, строка 378 · function

```
uint UnpackLightFunctionAtlasIndex(FForwardLightData In)
```

AST · строки 378–382

```
380 Объявляет — const uint LightSceneInfoExtraDataPacked = asuint(In.LightDirectionAndSceneInfoExtraDataPacked.w);
381 Возвращает UnpackLightFunctionAtlasIndex(LightSceneInfoExtraDataPacked)
```

<a id="sym-922779"></a>

## UnpackLightFunctionAtlasIndex

Shaders/Private/LightData.ush, строка 384 · function

```
uint UnpackLightFunctionAtlasIndex(FLocalLightData In)
```

Возвращает результат UnpackLightFunctionAtlasIndex с аргументами In.Internal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–387

```
386 Возвращает UnpackLightFunctionAtlasIndex(In.Internal)
```

<a id="sym-922780"></a>

## UnpackAffectsTranslucentLighting

Shaders/Private/LightData.ush, строка 389 · function

```
bool UnpackAffectsTranslucentLighting(uint InLightSceneInfoExtraDataPacked)
```

AST · строки 389–392

```
391 Возвращает ((InLightSceneInfoExtraDataPacked >> LIGHT_EXTRA_DATA_BIT_OFFSET_AFFECT_TRANSLUCENT_LIGHTING) & 0x1) != 0
```

<a id="sym-922781"></a>

## UnpackAffectsTranslucentLighting

Shaders/Private/LightData.ush, строка 394 · function

```
bool UnpackAffectsTranslucentLighting(FForwardLightData In)
```

AST · строки 394–398

```
396 Объявляет — const uint LightSceneInfoExtraDataPacked = asuint(In.LightDirectionAndSceneInfoExtraDataPacked.w);
397 Возвращает UnpackAffectsTranslucentLighting(LightSceneInfoExtraDataPacked)
```

<a id="sym-922782"></a>

## UnpackAffectsTranslucentLighting

Shaders/Private/LightData.ush, строка 400 · function

```
bool UnpackAffectsTranslucentLighting(FLocalLightData In)
```

Возвращает результат UnpackAffectsTranslucentLighting с аргументами In.Internal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–403

```
402 Возвращает UnpackAffectsTranslucentLighting(In.Internal)
```

<a id="sym-922783"></a>

## UnpackIsHandledByMegaLights

Shaders/Private/LightData.ush, строка 405 · function

```
uint UnpackIsHandledByMegaLights(uint InLightSceneInfoExtraDataPacked)
```

AST · строки 405–408

```
407 Возвращает ((InLightSceneInfoExtraDataPacked >> LIGHT_EXTRA_DATA_BIT_OFFSET_MEGA_LIGHT) & 0x1)
```

<a id="sym-922784"></a>

## UnpackIsHandledByMegaLights

Shaders/Private/LightData.ush, строка 410 · function

```
uint UnpackIsHandledByMegaLights(FForwardLightData In)
```

AST · строки 410–414

```
412 Объявляет — const uint LightSceneInfoExtraDataPacked = asuint(In.LightDirectionAndSceneInfoExtraDataPacked.w);
413 Возвращает UnpackIsHandledByMegaLights(LightSceneInfoExtraDataPacked)
```

<a id="sym-922785"></a>

## UnpackIsHandledByMegaLights

Shaders/Private/LightData.ush, строка 416 · function

```
uint UnpackIsHandledByMegaLights(FLocalLightData In)
```

Возвращает результат UnpackIsHandledByMegaLights с аргументами In.Internal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 416–419

```
418 Возвращает UnpackIsHandledByMegaLights(In.Internal)
```

<a id="sym-922786"></a>

## UnpackIsClusteredDeferredSupported

Shaders/Private/LightData.ush, строка 421 · function

```
uint UnpackIsClusteredDeferredSupported(uint InLightSceneInfoExtraDataPacked)
```

AST · строки 421–424

```
423 Возвращает ((InLightSceneInfoExtraDataPacked >> LIGHT_EXTRA_DATA_BIT_OFFSET_CLUSTERED_DEFERRED_SUPPORTED) & 0x1)
```

<a id="sym-922787"></a>

## UnpackIsClusteredDeferredSupported

Shaders/Private/LightData.ush, строка 426 · function

```
uint UnpackIsClusteredDeferredSupported(FForwardLightData In)
```

AST · строки 426–430

```
428 Объявляет — const uint LightSceneInfoExtraDataPacked = asuint(In.LightDirectionAndSceneInfoExtraDataPacked.w);
429 Возвращает UnpackIsClusteredDeferredSupported(LightSceneInfoExtraDataPacked)
```

<a id="sym-922788"></a>

## UnpackIsClusteredDeferredSupported

Shaders/Private/LightData.ush, строка 432 · function

```
uint UnpackIsClusteredDeferredSupported(FLocalLightData In)
```

Возвращает результат UnpackIsClusteredDeferredSupported с аргументами In.Internal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–435

```
434 Возвращает UnpackIsClusteredDeferredSupported(In.Internal)
```

<a id="sym-922789"></a>

## UnpackVolumetricScatteringIntensity

Shaders/Private/LightData.ush, строка 437 · function

```
float UnpackVolumetricScatteringIntensity(FForwardLightData In)
```

AST · строки 437–440

```
439 Возвращает f16tof32(asuint(In.SpotAnglesAndSourceRadiusPacked.w) >> 16)
```

<a id="sym-922790"></a>

## UnpackVolumetricScatteringIntensity

Shaders/Private/LightData.ush, строка 442 · function

```
float UnpackVolumetricScatteringIntensity(FLocalLightData In)
```

Возвращает результат UnpackVolumetricScatteringIntensity с аргументами In.Internal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 442–445

```
444 Возвращает UnpackVolumetricScatteringIntensity(In.Internal)
```

<a id="sym-922791"></a>

## UnpackLightSourceRadius

Shaders/Private/LightData.ush, строка 447 · function

```
float UnpackLightSourceRadius(FForwardLightData In)
```

AST · строки 447–450

```
449 Возвращает f16tof32(asuint(In.SpotAnglesAndSourceRadiusPacked.z) & 0xFFFF)
```

<a id="sym-922792"></a>

## UnpackLightSourceRadius

Shaders/Private/LightData.ush, строка 452 · function

```
float UnpackLightSourceRadius(FLocalLightData In)
```

Возвращает результат UnpackLightSourceRadius с аргументами In.Internal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–455

```
454 Возвращает UnpackLightSourceRadius(In.Internal)
```

<a id="sym-922793"></a>

## UnpackLightSoftSourceRadius

Shaders/Private/LightData.ush, строка 457 · function

```
float UnpackLightSoftSourceRadius(FForwardLightData In)
```

AST · строки 457–460

```
459 Возвращает f16tof32(asuint(In.SpotAnglesAndSourceRadiusPacked.z) >> 16)
```

<a id="sym-922794"></a>

## UnpackLightSoftSourceRadius

Shaders/Private/LightData.ush, строка 462 · function

```
float UnpackLightSoftSourceRadius(FLocalLightData In)
```

Возвращает результат UnpackLightSoftSourceRadius с аргументами In.Internal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 462–465

```
464 Возвращает UnpackLightSoftSourceRadius(In.Internal)
```

<a id="sym-922795"></a>

## UnpackLightSourceLength

Shaders/Private/LightData.ush, строка 467 · function

```
float UnpackLightSourceLength(FForwardLightData In)
```

AST · строки 467–470

```
469 Возвращает f16tof32(asuint(In.SpotAnglesAndSourceRadiusPacked.w))
```

<a id="sym-922796"></a>

## UnpackLightSourceLength

Shaders/Private/LightData.ush, строка 472 · function

```
float UnpackLightSourceLength(FLocalLightData In)
```

Возвращает результат UnpackLightSourceLength с аргументами In.Internal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 472–475

```
474 Возвращает UnpackLightSourceLength(In.Internal)
```

<a id="sym-922797"></a>

## GetLightSourceRadius

Shaders/Private/LightData.ush, строка 477 · function

```
float GetLightSourceRadius(FForwardLightData In)
```

Возвращает результат UnpackLightSourceRadius с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–480

```
479 Возвращает UnpackLightSourceRadius(In)
```

<a id="sym-922798"></a>

## GetLightSourceRadius

Shaders/Private/LightData.ush, строка 482 · function

```
float GetLightSourceRadius(FLocalLightData In)
```

Возвращает результат GetLightSourceRadius с аргументами In.Internal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–485

```
484 Возвращает GetLightSourceRadius(In.Internal)
```

<a id="sym-922799"></a>

## GetLightSpotAngles

Shaders/Private/LightData.ush, строка 487 · function

```
float2 GetLightSpotAngles(FForwardLightData In)
```

AST · строки 487–490

```
489 Возвращает In.SpotAnglesAndSourceRadiusPacked.xy
```

<a id="sym-922800"></a>

## GetLightSpotAngles

Shaders/Private/LightData.ush, строка 492 · function

```
float2 GetLightSpotAngles(FLocalLightData In)
```

Возвращает результат GetLightSpotAngles с аргументами In.Internal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–495

```
494 Возвращает GetLightSpotAngles(In.Internal)
```

<a id="sym-922801"></a>

## UnpackLightSpecularScale

Shaders/Private/LightData.ush, строка 497 · function

```
float UnpackLightSpecularScale(FForwardLightData In)
```

AST · строки 497–502

```
499 Объявляет — float SpecularScale = UnpackUnorm10(asuint(In.LightTangentAndIESDataAndSpecularScale.w));
500 Объявляет — bool bRcpEncoded = (asuint(In.LightTangentAndIESDataAndSpecularScale.w) & 0x40000000) != 0;
501 Возвращает bRcpEncoded ? rcp(SpecularScale) : SpecularScale
```

<a id="sym-922802"></a>

## UnpackLightSpecularScale

Shaders/Private/LightData.ush, строка 504 · function

```
float UnpackLightSpecularScale(FLocalLightData In)
```

Возвращает результат UnpackLightSpecularScale с аргументами In.Internal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 504–507

```
506 Возвращает UnpackLightSpecularScale(In.Internal)
```

<a id="sym-922803"></a>

## UnpackLightDiffuseScale

Shaders/Private/LightData.ush, строка 509 · function

```
float UnpackLightDiffuseScale(FForwardLightData In)
```

AST · строки 509–514

```
511 Объявляет — float DiffuseScale = UnpackUnorm10(asuint(In.LightTangentAndIESDataAndSpecularScale.w)>>10);
512 Объявляет — bool bRcpEncoded = (asuint(In.LightTangentAndIESDataAndSpecularScale.w) & 0x80000000) != 0;
513 Возвращает bRcpEncoded ? rcp(DiffuseScale) : DiffuseScale
```

<a id="sym-922804"></a>

## UnpackLightDiffuseScale

Shaders/Private/LightData.ush, строка 516 · function

```
float UnpackLightDiffuseScale(FLocalLightData In)
```

Возвращает результат UnpackLightDiffuseScale с аргументами In.Internal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 516–519

```
518 Возвращает UnpackLightDiffuseScale(In.Internal)
```

<a id="sym-922805"></a>

## UnpackLightIESAtlasIndex

Shaders/Private/LightData.ush, строка 521 · function

```
float UnpackLightIESAtlasIndex(FForwardLightData In)
```

AST · строки 521–525

```
524 Возвращает int(BitFieldExtractU32(asuint(In.LightTangentAndIESDataAndSpecularScale.w), 10, 20)) - 1
```

<a id="sym-922806"></a>

## UnpackLightIESAtlasIndex

Shaders/Private/LightData.ush, строка 527 · function

```
float UnpackLightIESAtlasIndex(FLocalLightData In)
```

Возвращает результат UnpackLightIESAtlasIndex с аргументами In.Internal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–530

```
529 Возвращает UnpackLightIESAtlasIndex(In.Internal)
```

<a id="sym-922807"></a>

## ConvertToRectTexture

Shaders/Private/LightData.ush, строка 535 · function

```
FRectTexture ConvertToRectTexture(FDeferredLightData In)
```

AST · строки 535–542

```
537 Объявляет — FRectTexture Output;
538 Записывает в Output.AtlasUVOffset значение In.RectLightData.AtlasData.AtlasUVOffset
539 Записывает в Output.AtlasUVScale значение In.RectLightData.AtlasData.AtlasUVScale
540 Записывает в Output.AtlasMaxLevel значение In.RectLightData.AtlasData.AtlasMaxLevel
541 Возвращает Output
```

<a id="sym-922808"></a>

## MobileOverrideDeferredLightParameters

Shaders/Private/LightData.ush, строка 544 · function

```
void MobileOverrideDeferredLightParameters(inout FDeferredLightData Out)
```

AST · строки 544–566

```
546 Ветка препроцессора — #if SHADING_PATH_MOBILE
547   Ветка препроцессора — #if RECT_LIGHT_AS_SPOTLIGHT && !MOBILE_DEFERRED_LIGHTING
549     Записывает в Out.bSpotLight значение Out.bSpotLight || Out.bRectLight
550     Записывает в Out.bRectLight значение false
553   Ветка препроцессора — #if !MOBILE_SHADING_PATH_SUPPORT_CAPSULE_LIGHT
554     Записывает в Out.SpecularScale значение 1.0
555     Записывает в Out.DiffuseScale значение 1.0
557     Если (!Out.bRectLight)
559       Записывает в Out.Tangent значение 0
560       Записывает в Out.SourceRadius значение 0
561       Записывает в Out.SourceLength значение 0
562       Записывает в Out.SoftSourceRadius значение 0
```

<a id="sym-922809"></a>

## MobileOverrideDeferredLightParameters

Shaders/Private/LightData.ush, строка 568 · function

```
void MobileOverrideDeferredLightParameters(inout FLightShaderParameters Out)
```

AST · строки 568–578

```
570 Ветка препроцессора — #if SHADING_PATH_MOBILE && !MOBILE_SHADING_PATH_SUPPORT_CAPSULE_LIGHT
571   Записывает в Out.Tangent значение 0
572   Записывает в Out.SourceRadius значение 0
573   Записывает в Out.SourceLength значение 0
574   Записывает в Out.SoftSourceRadius значение 0
575   Записывает в Out.SpecularScale значение 1.0
576   Записывает в Out.DiffuseScale значение 1.0
```

<a id="sym-922810"></a>

## ConvertToDeferredLight

Shaders/Private/LightData.ush, строка 581 · function

```
FDeferredLightData ConvertToDeferredLight(const FForwardLightData In,float InSpecularScale,inout half4 OutPreviewShadowMapChannelMask,inout uint OutLightingChannelMask)
```

AST · строки 581–633

```
587 Объявляет — FDeferredLightData Out = (FDeferredLightData)0;
589 Объявляет — const uint LightSceneInfoExtraDataPacked = asuint(In.LightDirectionAndSceneInfoExtraDataPacked.w);
590 Объявляет — const uint LightType = UnpackLightType(LightSceneInfoExtraDataPacked);
592 Записывает в Out.TranslatedWorldPosition значение In.LightPositionAndInvRadius.xyz
593 Записывает в Out.InvRadius значение In.LightPositionAndInvRadius.w
594 Записывает в Out.Color значение UnpackLightColor(In)
595 Записывает в Out.FalloffExponent значение UnpackLightFalloffExponent(In)
596 Записывает в Out.Direction значение In.LightDirectionAndSceneInfoExtraDataPacked.xyz
597 Записывает в Out.SpotAngles значение GetLightSpotAngles(In)
598 Записывает в Out.SourceRadius значение UnpackLightSourceRadius(In)
599 Записывает в Out.SourceLength значение UnpackLightSourceLength(In)
600 Записывает в Out.Tangent значение In.LightTangentAndIESDataAndSpecularScale.xyz
601 Записывает в Out.SoftSourceRadius значение UnpackLightSoftSourceRadius(In)
602 Записывает в Out.bInverseSquared значение Out.FalloffExponent == 0 && (LightType != LIGHT_TYPE_DIRECTIONAL)
603 Записывает в Out.SpecularScale значение UnpackLightSpecularScale(In) * InSpecularScale
604 Записывает в Out.DiffuseScale значение UnpackLightDiffuseScale(In)
605 Записывает в Out.bRadialLight значение LightType != LIGHT_TYPE_DIRECTIONAL
606 Записывает в Out.bSpotLight значение LightType == LIGHT_TYPE_SPOT
607 Записывает в Out.bRectLight значение LightType == LIGHT_TYPE_RECT
608 Записывает в Out.HairTransmittance значение InitHairTransmittanceData()
609 Записывает в Out.RectLightData значение UnpackRectLightData( asuint(In.RectData.x), asuint(In.RectData.y), asuint(In.RectData.z))
613 Записывает в Out.IESAtlasIndex значение UnpackLightIESAtlasIndex(In)
614 Записывает в Out.LightFunctionAtlasLightIndex значение UnpackLightFunctionAtlasIndex(In)
616 Записывает в Out.bAffectsTranslucentLighting значение UnpackAffectsTranslucentLighting(In)
625 Записывает в Out.ShadowedBits значение (LightSceneInfoExtraDataPacked & 0xFF) != 0 ? 1 : 0
626 Записывает в Out.ShadowMapChannelMask значение UnpackShadowMapChannelMask(LightSceneInfoExtraDataPacked)
627 Записывает в OutPreviewShadowMapChannelMask значение UnpackShadowMapChannelMask(LightSceneInfoExtraDataPacked >> 4)
628 Записывает в OutLightingChannelMask значение UnpackLightingChannelMask(LightSceneInfoExtraDataPacked)
630 Вызывает MobileOverrideDeferredLightParameters(Out)
632 Возвращает Out
```

<a id="sym-922811"></a>

## ConvertToDeferredLight

Shaders/Private/LightData.ush, строка 635 · function

```
FDeferredLightData ConvertToDeferredLight(const FLocalLightData In,float InSpecularScale,inout half4 OutPreviewShadowMapChannelMask,inout uint OutLightingChannelMask)
```

AST · строки 635–646

```
641 Объявляет — FDeferredLightData DeferredLightData = ConvertToDeferredLight(In.Internal, InSpecularScale, OutPreviewShadowMapChannelMask, OutLightingChannelMask);
642 Записывает в DeferredLightData.bRadialLight значение true
643 Записывает в DeferredLightData.bInverseSquared значение DeferredLightData.FalloffExponent == 0
645 Возвращает DeferredLightData
```

<a id="sym-922812"></a>

## ConvertToDeferredLight

Shaders/Private/LightData.ush, строка 648 · function

```
FDeferredLightData ConvertToDeferredLight(const FForwardLightData In)
```

AST · строки 648–653

```
650 Объявляет — half4 OutPreviewShadowMapChannelMask = 0;
651 Объявляет — uint OutLightingChannelMask = LIGHTING_CHANNEL_MASK;
652 Возвращает ConvertToDeferredLight(In, 1.0f, OutPreviewShadowMapChannelMask, OutLightingChannelMask)
```

<a id="sym-922813"></a>

## ConvertToDeferredLight

Shaders/Private/LightData.ush, строка 655 · function

```
FDeferredLightData ConvertToDeferredLight(const FLocalLightData In)
```

AST · строки 655–660

```
657 Объявляет — half4 OutPreviewShadowMapChannelMask = 0;
658 Объявляет — uint OutLightingChannelMask = LIGHTING_CHANNEL_MASK;
659 Возвращает ConvertToDeferredLight(In, 1.0f, OutPreviewShadowMapChannelMask, OutLightingChannelMask)
```

<a id="sym-922814"></a>

## ConvertToLightShaderParameters

Shaders/Private/LightData.ush, строка 662 · function

```
FLightShaderParameters ConvertToLightShaderParameters(FDeferredLightData In)
```

AST · строки 662–683

```
664 Объявляет — FLightShaderParameters Out;
665 Записывает в Out.TranslatedWorldPosition значение In.TranslatedWorldPosition
666 Записывает в Out.InvRadius значение In.InvRadius
667 Записывает в Out.Color значение In.Color
668 Записывает в Out.FalloffExponent значение In.FalloffExponent
669 Записывает в Out.Direction значение In.Direction
670 Записывает в Out.Tangent значение In.Tangent
671 Записывает в Out.SpotAngles значение In.SpotAngles
672 Записывает в Out.SpecularScale значение 1
673 Записывает в Out.DiffuseScale значение 1
674 Записывает в Out.SourceRadius значение In.SourceRadius
675 Записывает в Out.SoftSourceRadius значение In.SoftSourceRadius
676 Записывает в Out.SourceLength значение In.SourceLength
677 Записывает в Out.RectLightBarnCosAngle значение In.RectLightData.BarnCosAngle
678 Записывает в Out.RectLightBarnLength значение In.RectLightData.BarnLength
679 Записывает в Out.RectLightAtlasUVOffset значение In.RectLightData.AtlasData.AtlasUVOffset
680 Записывает в Out.RectLightAtlasUVScale значение In.RectLightData.AtlasData.AtlasUVScale
681 Записывает в Out.RectLightAtlasMaxLevel значение In.RectLightData.AtlasData.AtlasMaxLevel
682 Возвращает Out
```

<a id="sym-922815"></a>

## ConvertFromForward

Shaders/Private/LightData.ush, строка 685 · function

```
FLightShaderParameters ConvertFromForward(const FForwardLightData In)
```

AST · строки 685–719

```
687 Объявляет — FLightShaderParameters Out = (FLightShaderParameters)0;
688 Записывает в Out.TranslatedWorldPosition значение In.LightPositionAndInvRadius.xyz
689 Записывает в Out.InvRadius значение In.LightPositionAndInvRadius.w
690 Записывает в Out.Color значение UnpackLightColor(In)
691 Записывает в Out.FalloffExponent значение UnpackLightFalloffExponent(In)
692 Записывает в Out.Direction значение In.LightDirectionAndSceneInfoExtraDataPacked.xyz
693 Записывает в Out.Tangent значение In.LightTangentAndIESDataAndSpecularScale.xyz
694 Записывает в Out.SpotAngles значение GetLightSpotAngles(In)
695 Записывает в Out.SpecularScale значение UnpackLightSpecularScale(In)
696 Записывает в Out.DiffuseScale значение UnpackLightDiffuseScale(In)
697 Записывает в Out.IESAtlasIndex значение UnpackLightIESAtlasIndex(In)
698 Записывает в Out.SourceRadius значение UnpackLightSourceRadius(In)
699 Записывает в Out.SoftSourceRadius значение UnpackLightSoftSourceRadius(In)
700 Записывает в Out.SourceLength значение UnpackLightSourceLength(In)
702 Записывает в Out.LightFunctionAtlasLightIndex значение UnpackLightFunctionAtlasIndex(In)
704 Записывает в Out.bAffectsTranslucentLighting значение UnpackAffectsTranslucentLighting(In)
706 Объявляет — const FRectLightData RectLightData = UnpackRectLightData( asuint(In.RectData.x), asuint(In.RectData.y), asuint(In.RectData.z));
710 Записывает в Out.RectLightBarnCosAngle значение RectLightData.BarnCosAngle
711 Записывает в Out.RectLightBarnLength значение RectLightData.BarnLength
712 Записывает в Out.RectLightAtlasUVOffset значение RectLightData.AtlasData.AtlasUVOffset
713 Записывает в Out.RectLightAtlasUVScale значение RectLightData.AtlasData.AtlasUVScale
714 Записывает в Out.RectLightAtlasMaxLevel значение RectLightData.AtlasData.AtlasMaxLevel
716 Вызывает MobileOverrideDeferredLightParameters(Out)
718 Возвращает Out
```

<a id="sym-922816"></a>

## ConvertFromLocal

Shaders/Private/LightData.ush, строка 721 · function

```
FLightShaderParameters ConvertFromLocal(const FLocalLightData In)
```

Возвращает результат ConvertFromForward с аргументами In.Internal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 721–724

```
723 Возвращает ConvertFromForward(In.Internal)
```

<a id="sym-922817"></a>

## ConvertToDeferredLight

Shaders/Private/LightData.ush, строка 727 · function

```
FDeferredLightData ConvertToDeferredLight(FDirectionalLightData In,float InSpecularScale,inout half4 OutPreviewShadowMapChannelMask,inout uint OutLightingChannelMask)
```

AST · строки 727–761

```
733 Объявляет — FDeferredLightData Out = (FDeferredLightData)0;
734 Записывает в Out.Color значение In.DirectionalLightColor
735 Записывает в Out.FalloffExponent значение 0
736 Записывает в Out.Direction значение In.DirectionalLightDirection
737 Записывает в Out.DistanceFadeMAD значение In.DirectionalLightDistanceFadeMAD
738 Записывает в Out.bRadialLight значение false
739 Записывает в Out.SpecularScale значение In.DirectionalLightSpecularScale * InSpecularScale
740 Записывает в Out.DiffuseScale значение In.DirectionalLightDiffuseScale
741 Записывает в Out.ShadowedBits значение (In.DirectionalLightSceneInfoExtraDataPacked & 0xFF) != 0 ? 1 : 0
742 Записывает в Out.HairTransmittance значение InitHairTransmittanceData()
743 Записывает в Out.SourceRadius значение In.DirectionalLightSourceRadius
744 Записывает в Out.SoftSourceRadius значение In.DirectionalLightSoftSourceRadius
745 Записывает в Out.IESAtlasIndex значение -1
746 Записывает в Out.LightFunctionAtlasLightIndex значение In.LightFunctionAtlasLightIndex
747 Записывает в Out.bAffectsTranslucentLighting значение In.bAffectsTranslucentLighting
756 Записывает в Out.ShadowMapChannelMask значение UnpackShadowMapChannelMask(In.DirectionalLightSceneInfoExtraDataPacked)
757 Записывает в OutPreviewShadowMapChannelMask значение UnpackShadowMapChannelMask(In.DirectionalLightSceneInfoExtraDataPacked >> 4)
758 Записывает в OutLightingChannelMask значение UnpackLightingChannelMask(In.DirectionalLightSceneInfoExtraDataPacked)
760 Возвращает Out
```

<a id="sym-922818"></a>

## ConvertToDeferredLight

Shaders/Private/LightData.ush, строка 764 · function

```
FDeferredLightData ConvertToDeferredLight(FLightSceneData In,FLightViewData InViewData)
```

AST · строки 764–809

```
766 Объявляет — FDeferredLightData Out = (FDeferredLightData)0;
768 Объявляет — const uint LightType = UnpackLightType(InViewData.LightSceneInfoExtraDataPacked);
770 Записывает в Out.TranslatedWorldPosition значение InViewData.TranslatedWorldPosition
771 Записывает в Out.InvRadius значение In.InvRadius
772 Записывает в Out.Color значение InViewData.Color
773 Записывает в Out.FalloffExponent значение In.FalloffExponent
774 Записывает в Out.Direction значение In.Direction
775 Записывает в Out.SpotAngles значение In.SpotAngles
776 Записывает в Out.SourceRadius значение In.SourceRadius
777 Записывает в Out.SourceLength значение In.SourceLength
778 Записывает в Out.Tangent значение In.Tangent
779 Записывает в Out.SoftSourceRadius значение In.SoftSourceRadius
780 Записывает в Out.bInverseSquared значение In.FalloffExponent == 0 && (LightType != LIGHT_TYPE_DIRECTIONAL)
781 Записывает в Out.SpecularScale значение In.SpecularScale
782 Записывает в Out.DiffuseScale значение In.DiffuseScale
783 Записывает в Out.bRadialLight значение LightType != LIGHT_TYPE_DIRECTIONAL
784 Записывает в Out.bSpotLight значение LightType == LIGHT_TYPE_SPOT
785 Записывает в Out.bRectLight значение LightType == LIGHT_TYPE_RECT
786 Записывает в Out.HairTransmittance значение InitHairTransmittanceData()
788 Записывает в Out.RectLightData.BarnCosAngle значение In.RectLightBarnCosAngle
789 Записывает в Out.RectLightData.BarnLength значение In.RectLightBarnLength
790 Записывает в Out.RectLightData.AtlasData.AtlasMaxLevel значение InViewData.RectLightAtlasMaxLevel
791 Записывает в Out.RectLightData.AtlasData.AtlasUVOffset значение InViewData.RectLightAtlasUVOffset
792 Записывает в Out.RectLightData.AtlasData.AtlasUVScale значение InViewData.RectLightAtlasUVScale
794 Записывает в Out.IESAtlasIndex значение InViewData.IESAtlasIndex
795 Записывает в Out.LightFunctionAtlasLightIndex значение UnpackLightFunctionAtlasIndex(InViewData.LightSceneInfoExtraDataPacked)
797 Записывает в Out.bAffectsTranslucentLighting значение UnpackAffectsTranslucentLighting(InViewData.LightSceneInfoExtraDataPacked)
806 Записывает в Out.ShadowedBits значение (InViewData.LightSceneInfoExtraDataPacked & 0xFF) != 0 ? 1 : 0
807 Записывает в Out.ShadowMapChannelMask значение UnpackShadowMapChannelMask(InViewData.LightSceneInfoExtraDataPacked)
808 Возвращает Out
```

<a id="sym-922819"></a>

## ConvertToLightShaderParameters

Shaders/Private/LightData.ush, строка 812 · function

```
FLightShaderParameters ConvertToLightShaderParameters(FLightSceneData In,FLightViewData InViewData)
```

AST · строки 812–833

```
814 Объявляет — FLightShaderParameters Out;
815 Записывает в Out.TranslatedWorldPosition значение DFFastAddDemote(In.WorldPosition, PrimaryView.PreViewTranslation)
816 Записывает в Out.InvRadius значение In.InvRadius
817 Записывает в Out.Color значение InViewData.Color
818 Записывает в Out.FalloffExponent значение In.FalloffExponent
819 Записывает в Out.Direction значение In.Direction
820 Записывает в Out.Tangent значение In.Tangent
821 Записывает в Out.SpotAngles значение In.SpotAngles
822 Записывает в Out.SpecularScale значение 1.0f
823 Записывает в Out.DiffuseScale значение In.DiffuseScale
824 Записывает в Out.SourceRadius значение In.SourceRadius
825 Записывает в Out.SoftSourceRadius значение In.SoftSourceRadius
826 Записывает в Out.SourceLength значение In.SourceLength
827 Записывает в Out.RectLightBarnCosAngle значение In.RectLightBarnCosAngle
828 Записывает в Out.RectLightBarnLength значение In.RectLightBarnLength
829 Записывает в Out.RectLightAtlasUVOffset значение InViewData.RectLightAtlasUVOffset
830 Записывает в Out.RectLightAtlasUVScale значение InViewData.RectLightAtlasUVScale
831 Записывает в Out.RectLightAtlasMaxLevel значение InViewData.RectLightAtlasMaxLevel
832 Возвращает Out
```

<a id="sym-922820"></a>

## ConvertToSimpleLight

Shaders/Private/LightData.ush, строка 836 · function

```
FSimpleDeferredLightData ConvertToSimpleLight(FLocalLightData In)
```

AST · строки 836–845

```
838 Объявляет — FSimpleDeferredLightData Out = (FSimpleDeferredLightData)0;
839 Записывает в Out.TranslatedWorldPosition значение In.Internal.LightPositionAndInvRadius.xyz
840 Записывает в Out.InvRadius значение In.Internal.LightPositionAndInvRadius.w
841 Записывает в Out.Color значение UnpackLightColor(In)
842 Записывает в Out.FalloffExponent значение UnpackLightFalloffExponent(In)
843 Записывает в Out.bInverseSquared значение Out.FalloffExponent == 0
844 Возвращает Out
```

<a id="sym-922821"></a>

## IsLightVisible

Shaders/Private/LightData.ush, строка 851 · function

```
bool IsLightVisible(FForwardLightData InLight,float3 TranslatedWorldPosition)
```

AST · строки 851–855

```
853 Объявляет — float InvLightRadiusSq = InLight.LightPositionAndInvRadius.w * InLight.LightPositionAndInvRadius.w;
854 Возвращает length2(TranslatedWorldPosition - InLight.LightPositionAndInvRadius.xyz) * InvLightRadiusSq <= 1.0f
```

<a id="sym-922822"></a>

## IsLightVisible

Shaders/Private/LightData.ush, строка 857 · function

```
bool IsLightVisible(FLocalLightData InLight,float3 TranslatedWorldPosition)
```

Возвращает результат IsLightVisible с аргументами InLight.Internal, TranslatedWorldPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 857–860

```
859 Возвращает IsLightVisible(InLight.Internal, TranslatedWorldPosition)
```

<a id="sym-922823"></a>

## InitDeferredLightFromUniforms

Shaders/Private/LightDataUniforms.ush, строка 9 · function

```
FDeferredLightData InitDeferredLightFromUniforms(uint InLightType)
```

AST · строки 9–51

```
11 Объявляет — const bool bIsRadial = InLightType != LIGHT_TYPE_DIRECTIONAL;
13 Объявляет — FDeferredLightData Out;
14 Записывает в Out.TranslatedWorldPosition значение GetDeferredLightTranslatedWorldPosition()
15 Записывает в Out.InvRadius значение DeferredLightUniforms.InvRadius
16 Записывает в Out.Color значение DeferredLightUniforms.Color
17 Записывает в Out.FalloffExponent значение DeferredLightUniforms.FalloffExponent
18 Записывает в Out.Direction значение DeferredLightUniforms.Direction
19 Записывает в Out.Tangent значение DeferredLightUniforms.Tangent
20 Записывает в Out.SpotAngles значение DeferredLightUniforms.SpotAngles
21 Записывает в Out.SourceRadius значение DeferredLightUniforms.SourceRadius
22 Записывает в Out.SourceLength значение bIsRadial ? DeferredLightUniforms.SourceLength : 0
23 Записывает в Out.SoftSourceRadius значение DeferredLightUniforms.SoftSourceRadius
24 Записывает в Out.SpecularScale значение DeferredLightUniforms.SpecularScale
25 Записывает в Out.DiffuseScale значение DeferredLightUniforms.DiffuseScale
26 Записывает в Out.ContactShadowLength значение abs(DeferredLightUniforms.ContactShadowLength)
27 Записывает в Out.ContactShadowLengthInWS значение DeferredLightUniforms.ContactShadowLength < 0.0f
28 Записывает в Out.ContactShadowCastingIntensity значение DeferredLightUniforms.ContactShadowCastingIntensity
29 Записывает в Out.ContactShadowNonCastingIntensity значение DeferredLightUniforms.ContactShadowNonCastingIntensity
30 Записывает в Out.DistanceFadeMAD значение DeferredLightUniforms.DistanceFadeMAD
31 Записывает в Out.ShadowMapChannelMask значение DeferredLightUniforms.ShadowMapChannelMask
32 Записывает в Out.ShadowedBits значение DeferredLightUniforms.ShadowedBits
33 Записывает в Out.bInverseSquared значение bIsRadial && DeferredLightUniforms.FalloffExponent == 0
34 Записывает в Out.bRadialLight значение bIsRadial
35 Записывает в Out.bSpotLight значение InLightType == LIGHT_TYPE_SPOT
36 Записывает в Out.bRectLight значение InLightType == LIGHT_TYPE_RECT
38 Записывает в Out.RectLightData.BarnCosAngle значение DeferredLightUniforms.RectLightBarnCosAngle
39 Записывает в Out.RectLightData.BarnLength значение DeferredLightUniforms.RectLightBarnLength
40 Записывает в Out.RectLightData.AtlasData.AtlasMaxLevel значение DeferredLightUniforms.RectLightAtlasMaxLevel
41 Записывает в Out.RectLightData.AtlasData.AtlasUVOffset значение DeferredLightUniforms.RectLightAtlasUVOffset
42 Записывает в Out.RectLightData.AtlasData.AtlasUVScale значение DeferredLightUniforms.RectLightAtlasUVScale
44 Записывает в Out.IESAtlasIndex значение DeferredLightUniforms.IESAtlasIndex
45 Записывает в Out.LightFunctionAtlasLightIndex значение DeferredLightUniforms.LightFunctionAtlasLightIndex
47 Записывает в Out.bAffectsTranslucentLighting значение DeferredLightUniforms.bAffectsTranslucentLighting
49 Записывает в Out.HairTransmittance значение InitHairTransmittanceData()
50 Возвращает Out
```

<a id="sym-922824"></a>

## InitDeferredLightFromUniforms

Shaders/Private/LightDataUniforms.ush, строка 53 · function

```
FDeferredLightData InitDeferredLightFromUniforms()
```

AST · строки 53–59

```
55 Объявляет — uint LightType = LIGHT_TYPE_POINT;
56 Если (DeferredLightUniforms.SpotAngles.x > -2.0f)
56   Записывает в LightType значение LIGHT_TYPE_SPOT
57 Если (DeferredLightUniforms.RectLightBarnLength > -2.0f)
57   Записывает в LightType значение LIGHT_TYPE_RECT
58 Возвращает InitDeferredLightFromUniforms(LightType)
```

<a id="sym-922825"></a>

## SetupLightDataForStandardDeferred_Mobile

Shaders/Private/LightDataUniforms.ush, строка 62 · function

```
FDeferredLightData SetupLightDataForStandardDeferred_Mobile(uint InLightType)
```

AST · строки 62–82

```
64 Объявляет — FDeferredLightData Out = (FDeferredLightData)0;
65 Записывает в Out.TranslatedWorldPosition значение GetDeferredLightTranslatedWorldPosition()
66 Записывает в Out.InvRadius значение DeferredLightUniforms.InvRadius
67 Записывает в Out.Color значение DeferredLightUniforms.Color
68 Записывает в Out.FalloffExponent значение DeferredLightUniforms.FalloffExponent
69 Записывает в Out.Direction значение DeferredLightUniforms.Direction
70 Записывает в Out.SpotAngles значение DeferredLightUniforms.SpotAngles
71 Записывает в Out.SpecularScale значение DeferredLightUniforms.SpecularScale
72 Записывает в Out.DiffuseScale значение DeferredLightUniforms.DiffuseScale
73 Записывает в Out.ShadowMapChannelMask значение DeferredLightUniforms.ShadowMapChannelMask
74 Записывает в Out.ShadowedBits значение DeferredLightUniforms.ShadowedBits
75 Записывает в Out.bInverseSquared значение DeferredLightUniforms.FalloffExponent == 0
76 Записывает в Out.bRadialLight значение true
77 Записывает в Out.bSpotLight значение InLightType == LIGHT_TYPE_SPOT
78 Записывает в Out.bRectLight значение false
79 Записывает в Out.HairTransmittance значение InitHairTransmittanceData()
81 Возвращает Out
```

<a id="sym-922826"></a>

## IsDeferredSpotlight

Shaders/Private/LightDataUniforms.ush, строка 84 · function

```
bool IsDeferredSpotlight()
```

Результат определяет оператор > для левого операнда DeferredLightUniforms.SpotAngles.x и правого операнда -2.0f.

AST · строки 84–87

```
86 Возвращает DeferredLightUniforms.SpotAngles.x > -2.0f
```

<a id="sym-922827"></a>

## GetLightFunctionSlotData

Shaders/Private/LightFunctionAtlas/LightFunctionAtlasCommon.usf, строка 42 · function

```
FLightFunctionSlotData GetLightFunctionSlotData(uint LightFunctionAtlasLightIndex)
```

AST · строки 42–64

```
44 Объявляет — FLightFunctionSlotData Out;
46 Объявляет — const uint BaseBufferIndex = LightFunctionAtlasLightIndex * 5;
48 Объявляет — const float4 LightFunctionLightDataParameters = LightFunctionAtlas.LightInfoDataBuffer[BaseBufferIndex + 0];
49 Объявляет — const uint PackedLightInfoDataParams0 = asuint(LightFunctionLightDataParameters.y);
50 Объявляет — const uint PackedLightInfoDataParams1 = asuint(LightFunctionLightDataParameters.z);
52 Записывает в Out.LightType значение PackedLightInfoDataParams0 & 0xFF
53 Записывает в Out.DisabledBrightness значение f16tof32((PackedLightInfoDataParams0 >> 8) & 0xFFFF)
54 Записывает в Out.FadeDistance значение LightFunctionLightDataParameters.x
55 Записывает в Out.TanOuterAngle значение LightFunctionLightDataParameters.w
56 Записывает в Out.MinUV значение float2(((PackedLightInfoDataParams1) & 0xFFFF) * rcp(65536.0f), ((PackedLightInfoDataParams1 >> 16) & 0xFFFF) * rcp(65536.0f))
57 Записывает в Out.TranslatedWorldToLight значение float4x4( LightFunctionAtlas.LightInfoDataBuffer[BaseBufferIndex + 1], LightFunctionAtlas.LightInfoDataBuffer[BaseBufferIndex + 2], LightFunctionAtlas.LightInfoDataBuffer[BaseBufferIndex + 3], LightFunctionAtlas.LightInfoDataBuffer[BaseBufferIndex + 4])
63 Возвращает Out
```

<a id="sym-922828"></a>

## SampleLightFunctionSlot

Shaders/Private/LightFunctionAtlas/LightFunctionAtlasCommon.usf, строка 66 · function

```
FLightFunctionColor SampleLightFunctionSlot(FLightFunctionSlotData Slot,float2 LightFunctionUV)
```

AST · строки 66–78

```
69 Объявляет — float2 AtlasUV = Slot.MinUV + saturate(LightFunctionUV) * LightFunctionAtlas.Slot_UVSize.xx;
71 Ветка препроцессора — #if COLORED_LIGHT_FUNCTION_ATLAS
72   Объявляет — FLightFunctionColor LightFunctionColor = Texture2DSampleLevel(LightFunctionAtlas.LightFunctionAtlasTexture, LightFunctionAtlasSampler, AtlasUV, 0).rgb;
73   Ветка препроцессора — #else
74     Объявляет — FLightFunctionColor LightFunctionColor = Texture2DSampleLevel(LightFunctionAtlas.LightFunctionAtlasTexture, LightFunctionAtlasSampler, AtlasUV, 0).x;
77 Возвращает LightFunctionColor * LightFunctionColor
```

<a id="sym-922829"></a>

## ApplyLightFunctionFade

Shaders/Private/LightFunctionAtlas/LightFunctionAtlasCommon.usf, строка 80 · function

```
FLightFunctionColor ApplyLightFunctionFade(float3 TranslatedWorldPosition,FLightFunctionSlotData Slot,FLightFunctionColor LightFunctionColor)
```

AST · строки 80–92

```
83 Объявляет — float ViewDistance = GetDistanceToCameraFromViewVector(PrimaryView.TranslatedWorldCameraOrigin - TranslatedWorldPosition);
84 Объявляет — float DistanceFadeAlpha = saturate((Slot.FadeDistance - ViewDistance) / (Slot.FadeDistance * .2f));
86 Записывает в LightFunctionColor значение lerp(Slot.DisabledBrightness, LightFunctionColor, DistanceFadeAlpha)
88 Объявляет — const float ShadowFadeFraction = 1.0f;
89 Записывает в LightFunctionColor значение LightFunctionColor
91 Возвращает LightFunctionColor
```

<a id="sym-922830"></a>

## GetLocalLightFunctionCommon

Shaders/Private/LightFunctionAtlas/LightFunctionAtlasCommon.usf, строка 94 · function

```
FLightFunctionColor GetLocalLightFunctionCommon(float3 TranslatedWorldPosition,uint LightFunctionAtlasLightIndex)
```

AST · строки 94–150

```
96 Если (LightFunctionAtlasLightIndex == 0)
99   Возвращает 1.0f
102 Объявляет — FLightFunctionSlotData Slot = GetLightFunctionSlotData(LightFunctionAtlasLightIndex);
104 Объявляет — float4 HomogeneousShadowPosition = mul(float4(TranslatedWorldPosition, 1), Slot.TranslatedWorldToLight);
105 Объявляет — float3 LightVector = HomogeneousShadowPosition.zyx / HomogeneousShadowPosition.w;
106 Объявляет — float2 LightFunctionUV = LightVector.xy;
108 Выбор ветви — switch (Slot.LightType)
111   Ветка LIGHT_TYPE_SPOT
113     Записывает в LightFunctionUV значение LightVector.xy / (LightVector.z * Slot.TanOuterAngle) * .5f + .5f
114     Выходит из ближайшего цикла или switch — break;
117   Ветка LIGHT_TYPE_POINT
119     Объявляет — float3 UnitLightVector = normalize(LightVector);
122     Записывает в LightFunctionUV значение float2((atan2(UnitLightVector.y, UnitLightVector.x) + PI) / (2 * PI), acos(UnitLightVector.z) / PI)
123     Выходит из ближайшего цикла или switch — break;
126   Ветка LIGHT_TYPE_RECT
128     Если (Slot.TanOuterAngle > 0.0f)
130       Записывает в LightFunctionUV значение LightVector.xy / (LightVector.z * Slot.TanOuterAngle) * .5f + .5f
132     Выходит из ближайшего цикла или switch — break;
136   Ветка default
139     Выходит из ближайшего цикла или switch — break;
144 Записывает в LightFunctionUV значение frac(LightFunctionUV)
146 Объявляет — FLightFunctionColor LightFunctionColor = SampleLightFunctionSlot(Slot, LightFunctionUV);
147 Записывает в LightFunctionColor значение ApplyLightFunctionFade(TranslatedWorldPosition, Slot, LightFunctionColor)
149 Возвращает LightFunctionColor
```

<a id="sym-922831"></a>

## sincos

Shaders/Private/LightFunctionAtlas/LightFunctionAtlasRender.usf, строка 45 · prototype

```
sincos(Theta,SinTheta,CosTheta)
```

Вхождение вызова · строки 45–45

```
45 В теле другой функции вызывается sincos(Theta, SinTheta, CosTheta). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922832"></a>

## sincos

Shaders/Private/LightFunctionAtlas/LightFunctionAtlasRender.usf, строка 46 · prototype

```
sincos(Phi,SinPhi,CosPhi)
```

Вхождение вызова · строки 46–46

```
46 В теле другой функции вызывается sincos(Phi, SinPhi, CosPhi). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922833"></a>

## GetLightFunctionColor

Shaders/Private/LightFunctionCommon.ush, строка 25 · function

```
float3 GetLightFunctionColor(float3 LightVector,float3 TranslatedWorldSpace,in out FMaterialPixelParameters MaterialParameters,float2 UVs)
```

AST · строки 25–97

```
32 Ветка препроцессора — #if LIGHT_FUNCTION_ATLAS
35   Объявляет — float2 LightFunctionUVs = UVs;
37   Ветка препроцессора — #else // LIGHT_FUNCTION_ATLAS
40     Записывает в LightVector.xyz значение LightVector.zyx
43     Объявляет — float2 LightFunctionUVs = LightVector.xy;
45     Если (LightFunctionParameters.z > 0)
49       Записывает в LightFunctionUVs значение LightVector.xy / (LightVector.z * LightFunctionParameters.x) * .5f + .5f
51     Иначе
51       Если (LightFunctionParameters.w > 0)
53         Объявляет — float3 UnitLightVector = normalize(LightVector);
56         Записывает в LightFunctionUVs значение float2((atan2(UnitLightVector.y, UnitLightVector.x) + PI) / (2 * PI), acos(UnitLightVector.z) / PI)
61 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS
62   Цикл — for(int CoordinateIndex = 0;CoordinateIndex < NUM_MATERIAL_TEXCOORDS;CoordinateIndex++)
64     Записывает в MaterialParameters.TexCoords[CoordinateIndex] значение LightFunctionUVs
67 Записывает в MaterialParameters.VertexColor значение 1
68 Записывает в MaterialParameters.CameraVector значение LightVector.xyz
69 Записывает в MaterialParameters.ReflectionVector значение LightVector.xyz
70 Записывает в MaterialParameters.LightVector значение LightVector.xyz
71 Записывает в MaterialParameters.AbsoluteWorldPosition значение DFFastSubtract(TranslatedWorldSpace, PrimaryView.PreViewTranslation)
72 Записывает в MaterialParameters.WorldPosition_CamRelative значение MaterialParameters.WorldPosition_NoOffsets_CamRelative = TranslatedWorldSpace
73 Записывает в MaterialParameters.ScreenPosition значение mul(float4(TranslatedWorldSpace, 1.0f), PrimaryView.TranslatedWorldToClip)
74 Записывает в MaterialParameters.LWCData значение MakeMaterialLWCData(MaterialParameters)
76 Объявляет — FPixelMaterialInputs PixelMaterialInputs;
77 Вызывает CalcPixelMaterialInputs(MaterialParameters, PixelMaterialInputs)
79 Ветка препроцессора — #if SUBSTRATE_ENABLED && TEMPLATE_USES_SUBSTRATE
82   Объявляет — FSubstratePixelHeader SubstratePixelHeader = MaterialParameters.GetFrontSubstrateHeader();
83   Объявляет — FSubstrateBSDF UnlitBSDF = SubstratePixelHeader.SubstrateTree.BSDFs[0];
84   Вызывает UnlitBSDF.SubstrateSanitizeBSDF()
86   Возвращает SubstrateGetBSDFEmissive(UnlitBSDF)
88   Ветка препроцессора — #else // SUBSTRATE_ENABLED
90     Ветка препроцессора — #if COMPUTESHADER
91       Возвращает GetMaterialEmissiveForCS(MaterialParameters)
92       Ветка препроцессора — #else
93         Возвращает GetMaterialEmissive(PixelMaterialInputs)
```

<a id="sym-922834"></a>

## GetLightFunctionColor

Shaders/Private/LightFunctionCommon.ush, строка 99 · function

```
float3 GetLightFunctionColor(float3 LightVector,float3 TranslatedWorldSpace,float2 UVs)
```

AST с фрагментами · строки 99–111

```
105 Объявляет — FMaterialPixelParameters MaterialParameters = MakeInitializedMaterialPixelParameters();
106 Возвращает GetLightFunctionColor(LightVector, TranslatedWorldSpace, MaterialParameters #if LIGHT_FUNCTION_ATLAS , UVs #endif )
```

<a id="sym-922835"></a>

## GetCulledLightDataGrid

Shaders/Private/LightGridCommon.ush, строка 15 · function

```
uint GetCulledLightDataGrid(uint GridIndex)
```

AST · строки 15–22

```
17 Ветка препроцессора — #if LIGHT_GRID_USES_16BIT_BUFFERS
18   Возвращает ForwardLightStruct.CulledLightDataGrid16Bit[GridIndex]
19   Ветка препроцессора — #else
20     Возвращает ForwardLightStruct.CulledLightDataGrid32Bit[GridIndex]
```

<a id="sym-922836"></a>

## GetLightGridData

Shaders/Private/LightGridCommon.ush, строка 31 · function

```
FLightGridData GetLightGridData()
```

AST · строки 31–38

```
33 Объявляет — FLightGridData Result;
34 Записывает в Result.LightGridPixelSizeShift значение ForwardLightStruct.LightGridPixelSizeShift
35 Записывает в Result.LightGridZParams значение ForwardLightStruct.LightGridZParams
36 Записывает в Result.CulledGridSize значение ForwardLightStruct.CulledGridSize
37 Возвращает Result
```

<a id="sym-922837"></a>

## ComputeLightGridCellCoordinate

Shaders/Private/LightGridCommon.ush, строка 40 · function

```
uint3 ComputeLightGridCellCoordinate(uint2 PixelPos,float SceneDepth)
```

AST · строки 40–46

```
42 Объявляет — const FLightGridData GridData = GetLightGridData();
43 Объявляет — uint ZSlice = (uint)(max(0, log2(SceneDepth * GridData.LightGridZParams.x + GridData.LightGridZParams.y) * GridData.LightGridZParams.z));
44 Записывает в ZSlice значение min(ZSlice, (uint)(GridData.CulledGridSize.z - 1))
45 Возвращает uint3(PixelPos >> GridData.LightGridPixelSizeShift, ZSlice)
```

<a id="sym-922838"></a>

## ComputeLightGridCellIndex

Shaders/Private/LightGridCommon.ush, строка 48 · function

```
uint ComputeLightGridCellIndex(uint3 GridCoordinate,uint EyeIndex)
```

AST · строки 48–56

```
50 Объявляет — const FLightGridData GridData = GetLightGridData();
51 Объявляет — uint Index = (GridCoordinate.z * GridData.CulledGridSize.y + GridCoordinate.y) * GridData.CulledGridSize.x + GridCoordinate.x;
52 Ветка препроцессора — #if (INSTANCED_STEREO || MOBILE_MULTI_VIEW)
53   Обновляет Index операцией += с (EyeIndex == 0) ? 0 : ForwardLightStruct.CulledBufferOffsetISR
55 Возвращает Index
```

<a id="sym-922839"></a>

## ComputeLightGridCellIndex

Shaders/Private/LightGridCommon.ush, строка 58 · function

```
uint ComputeLightGridCellIndex(uint2 PixelPos,float SceneDepth,uint EyeIndex)
```

AST · строки 58–61

```
60 Возвращает ComputeLightGridCellIndex(ComputeLightGridCellCoordinate(PixelPos, SceneDepth), EyeIndex)
```

<a id="sym-922840"></a>

## GetNumLocalLights

Shaders/Private/LightGridCommon.ush, строка 71 · function

```
uint GetNumLocalLights()
```

AST · строки 71–74

```
73 Возвращает ForwardLightStruct.NumLocalLights
```

<a id="sym-922841"></a>

## GetMaxLightsPerCell

Shaders/Private/LightGridCommon.ush, строка 76 · function

```
uint GetMaxLightsPerCell()
```

AST · строки 76–79

```
78 Возвращает ForwardLightStruct.MaxCulledLightsPerCell
```

<a id="sym-922842"></a>

## PackCulledLightsGridHeader0

Shaders/Private/LightGridCommon.ush, строка 81 · function

```
uint PackCulledLightsGridHeader0(uint NumVisibleLights,uint NumVisibleMegaLights)
```

AST · строки 81–84

```
83 Возвращает (NumVisibleMegaLights << 16) | (NumVisibleLights & 0xFFFF)
```

<a id="sym-922843"></a>

## PackCulledLightsGridHeader1

Shaders/Private/LightGridCommon.ush, строка 86 · function

```
uint PackCulledLightsGridHeader1(uint CulledLightDataStart,bool bHasRectLight,bool bHasTexturedLight)
```

AST · строки 86–89

```
88 Возвращает (bHasTexturedLight ? 0x80000000 : 0) | (bHasRectLight ? 0x40000000 : 0) | (CulledLightDataStart & 0x3FFFFFFF)
```

<a id="sym-922844"></a>

## UnpackCulledLightsGridHeader0

Shaders/Private/LightGridCommon.ush, строка 91 · function

```
void UnpackCulledLightsGridHeader0(uint PackedData0,out uint NumVisibleLights,out uint NumVisibleMegaLights)
```

AST · строки 91–95

```
93 Записывает в NumVisibleLights значение PackedData0 & 0xFFFF
94 Записывает в NumVisibleMegaLights значение (PackedData0 >> 16) & 0xFFFF
```

<a id="sym-922845"></a>

## UnpackCulledLightsGridHeader1

Shaders/Private/LightGridCommon.ush, строка 97 · function

```
void UnpackCulledLightsGridHeader1(uint PackedData1,out uint CulledLightDataStart,out bool bHasRectLight,out bool bHasTexturedLight)
```

AST · строки 97–102

```
99 Записывает в CulledLightDataStart значение (PackedData1 & 0x3FFFFFFF)
100 Записывает в bHasRectLight значение (PackedData1 & 0x40000000) != 0
101 Записывает в bHasTexturedLight значение (PackedData1 & 0x80000000) != 0
```

<a id="sym-922846"></a>

## GetCulledLightsGridHeader

Shaders/Private/LightGridCommon.ush, строка 114 · function

```
FCulledLightsGridHeader GetCulledLightsGridHeader(uint GridIndex)
```

AST · строки 114–129

```
116 Объявляет — FCulledLightsGridHeader Result;
118 Объявляет — const uint PackedData0 = ForwardLightStruct.NumCulledLightsGrid[GridIndex * NUM_CULLED_LIGHTS_GRID_STRIDE + 0];
119 Вызывает UnpackCulledLightsGridHeader0(PackedData0, Result.NumLights, Result.NumMegaLights)
120 Записывает в Result.NumLights значение min(Result.NumLights, ForwardLightStruct.NumLocalLights)
121 Записывает в Result.NumMegaLights значение min(Result.NumMegaLights, ForwardLightStruct.NumLocalLights)
123 Объявляет — const uint PackedData1 = ForwardLightStruct.NumCulledLightsGrid[GridIndex * NUM_CULLED_LIGHTS_GRID_STRIDE + 1];
124 Вызывает UnpackCulledLightsGridHeader1(PackedData1, Result.DataStartIndex, Result.bHasRectLight, Result.bHasTexturedLight)
126 Записывает в Result.MegaLightsDataStartIndex значение Result.DataStartIndex + Result.NumLights - Result.NumMegaLights
128 Возвращает Result
```

<a id="sym-922847"></a>

## GetCulledReflectionCapturesGridHeader

Shaders/Private/LightGridCommon.ush, строка 137 · function

```
FCulledReflectionCapturesGridHeader GetCulledReflectionCapturesGridHeader(uint GridIndex)
```

AST · строки 137–144

```
139 Объявляет — FCulledReflectionCapturesGridHeader Result;
140 Объявляет — const uint NumCulledEntryIndex = (ForwardLightStruct.NumGridCells + GridIndex) * NUM_CULLED_LIGHTS_GRID_STRIDE;
141 Записывает в Result.NumReflectionCaptures значение min(ForwardLightStruct.NumCulledLightsGrid[NumCulledEntryIndex + 0], ForwardLightStruct.NumReflectionCaptures)
142 Записывает в Result.DataStartIndex значение ForwardLightStruct.NumCulledLightsGrid[NumCulledEntryIndex + 1]
143 Возвращает Result
```

<a id="sym-922848"></a>

## GetDirectionalLightData

Shaders/Private/LightGridCommon.ush, строка 146 · function

```
FDirectionalLightData GetDirectionalLightData()
```

AST · строки 146–162

```
148 Объявляет — FDirectionalLightData Result;
149 Записывает в Result.HasDirectionalLight значение ForwardLightStruct.HasDirectionalLight
150 Записывает в Result.DirectionalLightSceneInfoExtraDataPacked значение ForwardLightStruct.DirectionalLightSceneInfoExtraDataPacked
151 Записывает в Result.DirectionalLightDistanceFadeMAD значение ForwardLightStruct.DirectionalLightDistanceFadeMAD
152 Записывает в Result.DirectionalLightColor значение ForwardLightStruct.DirectionalLightColor
153 Записывает в Result.DirectionalLightDirection значение ForwardLightStruct.DirectionalLightDirection
154 Записывает в Result.DirectionalLightSourceRadius значение ForwardLightStruct.DirectionalLightSourceRadius
155 Записывает в Result.DirectionalLightSoftSourceRadius значение ForwardLightStruct.DirectionalLightSoftSourceRadius
156 Записывает в Result.DirectionalLightSpecularScale значение ForwardLightStruct.DirectionalLightSpecularScale
157 Записывает в Result.DirectionalLightDiffuseScale значение ForwardLightStruct.DirectionalLightDiffuseScale
158 Записывает в Result.LightFunctionAtlasLightIndex значение ForwardLightStruct.DirectionalLightLightFunctionAtlasLightIndex
159 Записывает в Result.bAffectsTranslucentLighting значение ForwardLightStruct.DirectionalLightAffectsTranslucentLighting
160 Записывает в Result.bHandledByMegaLights значение ForwardLightStruct.DirectionalLightHandledByMegaLights
161 Возвращает Result
```

<a id="sym-922849"></a>

## GetForwardLightData_Internal

Shaders/Private/LightGridCommon.ush, строка 164 · function

```
FForwardLightData GetForwardLightData_Internal(uint LightIndex,uint EyeIndex,float4 InData0,float4 InData1,float4 InData2,float4 InData3,float4 InData4,float4 InData5)
```

AST · строки 164–189

```
168 Объявляет — FForwardLightData Out = (FForwardLightData)0;
170 Записывает в Out.LightPositionAndInvRadius значение InData0
171 Записывает в Out.LightColorAndIdAndFalloffExponentAndRayEndBias значение InData1
172 Записывает в Out.LightDirectionAndSceneInfoExtraDataPacked значение InData2
173 Записывает в Out.SpotAnglesAndSourceRadiusPacked значение InData3
174 Записывает в Out.LightTangentAndIESDataAndSpecularScale значение InData4
175 Записывает в Out.RectData значение InData5.xyz
177 Записывает в Out.VirtualShadowMapId значение int(asuint(InData5.w) >> 16U) - 1
178 Записывает в Out.PrevLocalLightIndex значение int(asuint(InData5.w) & 0xFFFF) - 1
179 Записывает в Out.LightSceneId значение int(Out.LightColorAndIdAndFalloffExponentAndRayEndBias.z)
181 Ветка препроцессора — #if (INSTANCED_STEREO || MOBILE_MULTI_VIEW)
182   Если (EyeIndex != 0)
184     Обновляет Out.LightPositionAndInvRadius.xyz операцией += с ForwardLightStruct.PreViewTranslationOffsetISR.xyz
188 Возвращает Out
```

<a id="sym-922850"></a>

## GetForwardLightData

Shaders/Private/LightGridCommon.ush, строка 191 · function

```
FForwardLightData GetForwardLightData(uint LightIndex,uint EyeIndex)
```

AST · строки 191–203

```
193 Объявляет — const uint LightBaseIndex = LightIndex * FORWARD_LIGHT_DATA_STRIDE;
195 Возвращает GetForwardLightData_Internal( LightIndex, EyeIndex, ForwardLightStruct.ForwardLightBuffer[LightBaseIndex + 0], ForwardLightStruct.ForwardLightBuffer[LightBaseIndex + 1], ForwardLightStruct.ForwardLightBuffer[LightBaseIndex + 2], ForwardLightStruct.ForwardLightBuffer[LightBaseIndex + 3], ForwardLightStruct.ForwardLightBuffer[LightBaseIndex + 4], ForwardLightStruct.ForwardLightBuffer[LightBaseIndex + 5])
```

<a id="sym-922851"></a>

## GetLocalLightData

Shaders/Private/LightGridCommon.ush, строка 205 · function

```
FLocalLightData GetLocalLightData(uint LightIndex,uint EyeIndex)
```

AST · строки 205–210

```
207 Объявляет — FLocalLightData Out = (FLocalLightData)0;
208 Записывает в Out.Internal значение GetForwardLightData(LightIndex, EyeIndex)
209 Возвращает Out
```

<a id="sym-922852"></a>

## GetForwardLightDataFromGrid

Shaders/Private/LightGridCommon.ush, строка 212 · function

```
FForwardLightData GetForwardLightDataFromGrid(uint GridIndex,uint EyeIndex)
```

AST · строки 212–216

```
214 Объявляет — uint LocalLightIndex = GetCulledLightDataGrid(GridIndex);
215 Возвращает GetForwardLightData(LocalLightIndex, EyeIndex)
```

<a id="sym-922853"></a>

## GetLocalLightDataFromGrid

Shaders/Private/LightGridCommon.ush, строка 218 · function

```
FLocalLightData GetLocalLightDataFromGrid(uint GridIndex,uint EyeIndex)
```

AST · строки 218–222

```
220 Объявляет — uint LocalLightIndex = GetCulledLightDataGrid(GridIndex);
221 Возвращает GetLocalLightData(LocalLightIndex, EyeIndex)
```

<a id="sym-922854"></a>

## GetLightViewData

Shaders/Private/LightGridCommon.ush, строка 224 · function

```
FLightViewData GetLightViewData(int LightId,uint EyeIndex)
```

AST · строки 224–237

```
226 Объявляет — FLightViewData Out = (FLightViewData)0;
227 Записывает в Out значение ForwardLightStruct.LightViewData[LightId]
229 Ветка препроцессора — #if (INSTANCED_STEREO || MOBILE_MULTI_VIEW)
230   Если (EyeIndex != 0)
232     Обновляет Out.TranslatedWorldPosition.xyz операцией += с ForwardLightStruct.PreViewTranslationOffsetISR.xyz
236 Возвращает Out
```

<a id="sym-922855"></a>

## InitializePackedShadowMask

Shaders/Private/LightGridCommon.ush, строка 243 · function

```
uint4 InitializePackedShadowMask()
```

AST · строки 243–246

```
245 Возвращает uint(0U).xxxx
```

<a id="sym-922856"></a>

## GetPackedShadowMaskMaxLightCount

Shaders/Private/LightGridCommon.ush, строка 248 · function

```
uint GetPackedShadowMaskMaxLightCount()
```

AST · строки 248–251

```
250 Возвращает VirtualShadowMap.PackedShadowMaskMaxLightCount
```

<a id="sym-922857"></a>

## PackShadowMask

Shaders/Private/LightGridCommon.ush, строка 253 · function

```
void PackShadowMask(inout uint4 InOutShadowMask,float InShadowFactor,uint InLightIndex)
```

AST · строки 253–262

```
255 Объявляет — uint Value = uint(round((InShadowFactor) * 15.0f)) & 15U;
256 Объявляет — uint Dword = InLightIndex / 8;
258 Обновляет InOutShadowMask.x операцией ^= с (Dword == 0U) ? (Value << ((InLightIndex ) * 4U)) : 0U
259 Обновляет InOutShadowMask.y операцией ^= с (Dword == 1U) ? (Value << ((InLightIndex - 8U) * 4U)) : 0U
260 Обновляет InOutShadowMask.z операцией ^= с (Dword == 2U) ? (Value << ((InLightIndex - 16U) * 4U)) : 0U
261 Обновляет InOutShadowMask.w операцией ^= с (Dword == 3U) ? (Value << ((InLightIndex - 24U) * 4U)) : 0U
```

<a id="sym-922858"></a>

## UnpackShadowMask

Shaders/Private/LightGridCommon.ush, строка 264 · function

```
float UnpackShadowMask(uint4 InShadowMask,uint InLightIndex)
```

AST · строки 264–269

```
266 Объявляет — uint Dword = InLightIndex / 8;
267 Объявляет — uint MaskBits = (InShadowMask[Dword] >> (InLightIndex - Dword*8U) * 4U) & 15U;
268 Возвращает (float(MaskBits) / 15.0f)
```

<a id="sym-922859"></a>

## UnpackShadowMask

Shaders/Private/LightGridCommon.ush, строка 272 · function

```
float UnpackShadowMask(uint4 InShadowMask,uint InLightIndex,float Dither)
```

AST · строки 272–280

```
274 Объявляет — float ShadowFactor = UnpackShadowMask(InShadowMask, InLightIndex);
275 Если (ShadowFactor > 0.0f && ShadowFactor < 1.0f)
277   Записывает в ShadowFactor значение saturate(ShadowFactor + (Dither - 0.5f) * (1.0f / 16.0f))
279 Возвращает ShadowFactor
```

<a id="sym-922860"></a>

## UE_DECL

Shaders/Private/LightGridInjection.usf, строка 62 · prototype

```
UE_DECL(APPLY_INDIRECTION)
```

[Одноимённые определения макроса](macros.md#macro-1917)

<a id="sym-922861"></a>

## UE_DECL

Shaders/Private/LightGridInjection.usf, строка 65 · prototype

```
UE_DECL(USE_PARENT_LIGHT_GRID)
```

[Одноимённые определения макроса](macros.md#macro-1917)

Комментарий исходника

```
All params used with USE_PARENT_LIGHT_GRID
```

<a id="sym-922862"></a>

## UE_DECL

Shaders/Private/LightGridInjection.usf, строка 83 · prototype

```
UE_DECL(REFINE_RECTLIGHT_BOUNDS)
```

[Одноимённые определения макроса](macros.md#macro-1917)

<a id="sym-922863"></a>

## UE_DECL

Shaders/Private/LightGridInjection.usf, строка 85 · prototype

```
UE_DECL(USE_LINKED_CULL_LIST)
```

[Одноимённые определения макроса](macros.md#macro-1917)

<a id="sym-922864"></a>

## UE_DECL

Shaders/Private/LightGridInjection.usf, строка 87 · prototype

```
UE_DECL(USE_HZB_CULL)
```

[Одноимённые определения макроса](macros.md#macro-1917)

<a id="sym-922865"></a>

## ComputeCellNearViewDepthFromZSlice

Shaders/Private/LightGridInjection.usf, строка 91 · function

```
float ComputeCellNearViewDepthFromZSlice(uint ZSlice,uint ZSliceScale)
```

AST · строки 91–113

```
93 Объявляет — float SliceDepth = ComputeDepthFromZSlice(LightGridZParams, ZSlice * ZSliceScale);
95 Если (ZSlice == (uint)CulledGridSize.z)
101   Записывает в SliceDepth значение 2000000.0f
104 Если (ZSlice == 0)
109   Записывает в SliceDepth значение View.NearPlane
112 Возвращает SliceDepth
```

<a id="sym-922866"></a>

## ComputeCellCullRect

Shaders/Private/LightGridInjection.usf, строка 116 · function

```
FScreenRect ComputeCellCullRect(uint3 GridCoordinate,float MinTileZ,float MaxTileZ,float MarginPixels)
```

AST · строки 116–143

```
118 Объявляет — const float2 TileSize = (1u << LightGridPixelSizeShift);
119 Объявляет — const float2 TileMin = (GridCoordinate.xy + 0) * TileSize - MarginPixels;
120 Объявляет — const float2 TileMax = (GridCoordinate.xy + 1) * TileSize + MarginPixels;
123 Объявляет — const float2 UnitPlaneScale = float2(2.0f, -2.0f) * View.ViewSizeAndInvSize.zw;
124 Объявляет — const float2 UnitPlaneBias = float2(-1.0f, 1.0f);
126 Объявляет — float2 UnitPlaneTileMin = TileMin * UnitPlaneScale + UnitPlaneBias;
127 Объявляет — float2 UnitPlaneTileMax = TileMax * UnitPlaneScale + UnitPlaneBias;
129 Объявляет — float MinTileDeviceZ = ConvertToDeviceZ(MinTileZ);
130 Объявляет — float MaxTileDeviceZ = ConvertToDeviceZ(MaxTileZ);
132 Объявляет — float3 CullRectMin;
133 Записывает в CullRectMin.x значение min(UnitPlaneTileMin.x, UnitPlaneTileMax.x)
134 Записывает в CullRectMin.y значение min(UnitPlaneTileMin.y, UnitPlaneTileMax.y)
135 Записывает в CullRectMin.z значение min(MinTileDeviceZ, MaxTileDeviceZ)
137 Объявляет — float3 CullRectMax;
138 Записывает в CullRectMax.x значение max(UnitPlaneTileMin.x, UnitPlaneTileMax.x)
139 Записывает в CullRectMax.y значение max(UnitPlaneTileMin.y, UnitPlaneTileMax.y)
140 Записывает в CullRectMax.z значение max(MinTileDeviceZ, MaxTileDeviceZ)
142 Возвращает GetScreenRect(int4(0, 0, HZBViewSize), CullRectMin, CullRectMax, 4)
```

<a id="sym-922867"></a>

## ComputeCellBounds

Shaders/Private/LightGridInjection.usf, строка 153 · function

```
FCellBounds ComputeCellBounds(uint3 GridCoordinate,float MinTileZ,float MaxTileZ)
```

AST · строки 153–207

```
156 Объявляет — const float2 InvCulledGridSizeF = (1u << LightGridPixelSizeShift) * View.ViewSizeAndInvSize.zw;
157 Объявляет — const float2 TileSize = float2(2.0f, -2.0f) * InvCulledGridSizeF.xy;
158 Объявляет — const float2 UnitPlaneMin = float2(-1.0f, 1.0f);
160 Объявляет — float2 UnitPlaneTileMin = GridCoordinate.xy * TileSize + UnitPlaneMin;
161 Объявляет — float2 UnitPlaneTileMax = (GridCoordinate.xy + 1) * TileSize + UnitPlaneMin;
163 Объявляет — float MinTileDeviceZ = ConvertToDeviceZ(MinTileZ);
164 Объявляет — float4 MinDepthCorner0 = mul(float4(UnitPlaneTileMin.x, UnitPlaneTileMin.y, MinTileDeviceZ, 1), View.ClipToView);
165 Объявляет — float4 MinDepthCorner1 = mul(float4(UnitPlaneTileMax.x, UnitPlaneTileMax.y, MinTileDeviceZ, 1), View.ClipToView);
166 Объявляет — float4 MinDepthCorner2 = mul(float4(UnitPlaneTileMin.x, UnitPlaneTileMax.y, MinTileDeviceZ, 1), View.ClipToView);
167 Объявляет — float4 MinDepthCorner3 = mul(float4(UnitPlaneTileMax.x, UnitPlaneTileMin.y, MinTileDeviceZ, 1), View.ClipToView);
169 Объявляет — float MaxTileDeviceZ = ConvertToDeviceZ(MaxTileZ);
170 Объявляет — float4 MaxDepthCorner0 = mul(float4(UnitPlaneTileMin.x, UnitPlaneTileMin.y, MaxTileDeviceZ, 1), View.ClipToView);
171 Объявляет — float4 MaxDepthCorner1 = mul(float4(UnitPlaneTileMax.x, UnitPlaneTileMax.y, MaxTileDeviceZ, 1), View.ClipToView);
172 Объявляет — float4 MaxDepthCorner2 = mul(float4(UnitPlaneTileMin.x, UnitPlaneTileMax.y, MaxTileDeviceZ, 1), View.ClipToView);
173 Объявляет — float4 MaxDepthCorner3 = mul(float4(UnitPlaneTileMax.x, UnitPlaneTileMin.y, MaxTileDeviceZ, 1), View.ClipToView);
175 Объявляет — float2 ViewMinDepthCorner0 = MinDepthCorner0.xy / MinDepthCorner0.w;
176 Объявляет — float2 ViewMinDepthCorner1 = MinDepthCorner1.xy / MinDepthCorner1.w;
177 Объявляет — float2 ViewMinDepthCorner2 = MinDepthCorner2.xy / MinDepthCorner2.w;
178 Объявляет — float2 ViewMinDepthCorner3 = MinDepthCorner3.xy / MinDepthCorner3.w;
179 Объявляет — float2 ViewMaxDepthCorner0 = MaxDepthCorner0.xy / MaxDepthCorner0.w;
180 Объявляет — float2 ViewMaxDepthCorner1 = MaxDepthCorner1.xy / MaxDepthCorner1.w;
181 Объявляет — float2 ViewMaxDepthCorner2 = MaxDepthCorner2.xy / MaxDepthCorner2.w;
182 Объявляет — float2 ViewMaxDepthCorner3 = MaxDepthCorner3.xy / MaxDepthCorner3.w;
184 Объявляет — FCellBounds CellBounds;
187 Записывает в CellBounds.ViewAabbMin.xy значение min(ViewMinDepthCorner0, ViewMinDepthCorner1)
188 Записывает в CellBounds.ViewAabbMin.xy значение min(CellBounds.ViewAabbMin.xy, ViewMinDepthCorner2)
189 Записывает в CellBounds.ViewAabbMin.xy значение min(CellBounds.ViewAabbMin.xy, ViewMinDepthCorner3)
190 Записывает в CellBounds.ViewAabbMin.xy значение min(CellBounds.ViewAabbMin.xy, ViewMaxDepthCorner0)
191 Записывает в CellBounds.ViewAabbMin.xy значение min(CellBounds.ViewAabbMin.xy, ViewMaxDepthCorner1)
192 Записывает в CellBounds.ViewAabbMin.xy значение min(CellBounds.ViewAabbMin.xy, ViewMaxDepthCorner2)
193 Записывает в CellBounds.ViewAabbMin.xy значение min(CellBounds.ViewAabbMin.xy, ViewMaxDepthCorner3)
194 Записывает в CellBounds.ViewAabbMax.xy значение max(ViewMinDepthCorner0, ViewMinDepthCorner1)
195 Записывает в CellBounds.ViewAabbMax.xy значение max(CellBounds.ViewAabbMax.xy, ViewMinDepthCorner2)
196 Записывает в CellBounds.ViewAabbMax.xy значение max(CellBounds.ViewAabbMax.xy, ViewMinDepthCorner3)
197 Записывает в CellBounds.ViewAabbMax.xy значение max(CellBounds.ViewAabbMax.xy, ViewMaxDepthCorner0)
198 Записывает в CellBounds.ViewAabbMax.xy значение max(CellBounds.ViewAabbMax.xy, ViewMaxDepthCorner1)
199 Записывает в CellBounds.ViewAabbMax.xy значение max(CellBounds.ViewAabbMax.xy, ViewMaxDepthCorner2)
200 Записывает в CellBounds.ViewAabbMax.xy значение max(CellBounds.ViewAabbMax.xy, ViewMaxDepthCorner3)
201 Записывает в CellBounds.ViewAabbMin.z значение MinTileZ
202 Записывает в CellBounds.ViewAabbMax.z значение MaxTileZ
203 Записывает в CellBounds.ViewCenter значение .5f * (CellBounds.ViewAabbMin + CellBounds.ViewAabbMax)
204 Записывает в CellBounds.ViewExtent значение CellBounds.ViewAabbMax - CellBounds.ViewCenter
206 Возвращает CellBounds
```

<a id="sym-922868"></a>

## IntersectConeWithSphere

Shaders/Private/LightGridInjection.usf, строка 209 · function

```
bool IntersectConeWithSphere(float3 ConeVertex,float3 ConeAxis,float ConeRadius,float2 CosSinAngle,float4 SphereToTest)
```

AST · строки 209–220

```
211 Объявляет — float3 ConeVertexToSphereCenter = SphereToTest.xyz - ConeVertex;
212 Объявляет — float ConeVertexToSphereCenterLengthSq = dot(ConeVertexToSphereCenter, ConeVertexToSphereCenter);
213 Объявляет — float SphereProjectedOntoConeAxis = dot(ConeVertexToSphereCenter, -ConeAxis);
214 Объявляет — float DistanceToClosestPoint = CosSinAngle.x * sqrt(ConeVertexToSphereCenterLengthSq - SphereProjectedOntoConeAxis * SphereProjectedOntoConeAxis) - SphereProjectedOntoConeAxis * CosSinAngle.y;
216 Объявляет — bool bSphereTooFarFromCone = DistanceToClosestPoint > SphereToTest.w;
217 Объявляет — bool bSpherePastConeEnd = SphereProjectedOntoConeAxis > SphereToTest.w + ConeRadius;
218 Объявляет — bool bSphereBehindVertex = SphereProjectedOntoConeAxis < -SphereToTest.w;
219 Возвращает !(bSphereTooFarFromCone || bSpherePastConeEnd || bSphereBehindVertex)
```

<a id="sym-922869"></a>

## IsAabbInFrontOfPlane

Shaders/Private/LightGridInjection.usf, строка 225 · function

```
bool IsAabbInFrontOfPlane(float3 Center,float3 Extents,float4 Plane)
```

AST · строки 225–230

```
227 Объявляет — float Dist = dot(float4(Center, 1.0), Plane);
228 Объявляет — float Radius = dot(Extents, abs(Plane.xyz));
229 Возвращает Dist > Radius
```

<a id="sym-922870"></a>

## IsAabbOutsideInfiniteAcuteConeApprox

Shaders/Private/LightGridInjection.usf, строка 239 · function

```
bool IsAabbOutsideInfiniteAcuteConeApprox(float3 ConeVertex,float3 ConeAxis,float TanConeAngle,float3 AabbCentre,float3 AabbExt)
```

AST · строки 239–250

```
242 Объявляет — float3 D = AabbCentre - ConeVertex;
245 Объявляет — float3 M = -normalize(cross(cross(D, ConeAxis), ConeAxis));
246 Объявляет — float3 N = -TanConeAngle * ConeAxis + M;
247 Объявляет — float4 Plane = float4(N, 0.0);
249 Возвращает IsAabbInFrontOfPlane(D, AabbExt, Plane)
```

<a id="sym-922871"></a>

## OverlapsLight

Shaders/Private/LightGridInjection.usf, строка 252 · function

```
bool OverlapsLight(uint LocalLightIndex,FCellBounds CellBounds,out bool bIsRectLight,out bool bIsTexturedLight)
```

AST · строки 252–333

```
254 Вызывает checkSlow(LocalLightIndex < NumLocalLights)
256 Объявляет — float4 LightPositionAndRadius = LightViewSpacePositionAndRadius[LocalLightIndex];
257 Объявляет — float3 ViewSpaceLightPosition = LightPositionAndRadius.xyz;
258 Объявляет — float LightRadius = LightPositionAndRadius.w;
259 Объявляет — float BoxDistanceSq = ComputeSquaredDistanceFromBoxToPoint(CellBounds.ViewCenter, CellBounds.ViewExtent, ViewSpaceLightPosition);
260 Если (BoxDistanceSq < LightRadius * LightRadius)
262   Объявляет — float4 ViewSpaceDirAndPreprocAngle = LightViewSpaceDirAndPreprocAngle[LocalLightIndex];
263   Записывает в bIsRectLight значение asuint(ViewSpaceDirAndPreprocAngle.w) & 0x1
264   Объявляет — bool bUseTightRectLightCulling = asuint(ViewSpaceDirAndPreprocAngle.w) & 0x2;
265   Записывает в bIsTexturedLight значение asuint(ViewSpaceDirAndPreprocAngle.w) & 0x4
267   Объявляет — bool bPassEstimatedWeightTest = true;
269   Если (LocalLightIndex >= MegaLightsSupportedStartIndex)
271     Объявляет — const float4 LightWeightEstimate = LightViewSpaceWeightEstimate[LocalLightIndex];
272     Объявляет — const float LightPower = LightWeightEstimate.x;
273     Объявляет — const float LightFalloffExponent = LightWeightEstimate.y;
275     Объявляет — float EstimatedWeight = EstimateLocalLight( BoxDistanceSq, LightPower, 1.0f / LightRadius, LightFalloffExponent);
281     Записывает в bPassEstimatedWeightTest значение EstimatedWeight > MinSampleWeightEstimate
284   Объявляет — bool bPassSpotLightTest = true;
285   Объявляет — bool bPassRectLightTest = true;
287   Если (bPassEstimatedWeightTest)
289     Ветка препроцессора — #if REFINE_SPOTLIGHT_BOUNDS
291       Объявляет — float TanConeAngle = asfloat(asuint(ViewSpaceDirAndPreprocAngle.w) & 0xFFFFFFF8);
294       Если (TanConeAngle > 0.0f)
296         Объявляет — float3 ViewSpaceLightDirection = -ViewSpaceDirAndPreprocAngle.xyz;
297         Записывает в bPassSpotLightTest значение !IsAabbOutsideInfiniteAcuteConeApprox(ViewSpaceLightPosition, ViewSpaceLightDirection, TanConeAngle, CellBounds.ViewCenter, CellBounds.ViewExtent)
302     Если (UE_EVAL(REFINE_RECTLIGHT_BOUNDS))
304       Если (bIsRectLight)
306         Объявляет — float3 D = CellBounds.ViewCenter - ViewSpaceLightPosition;
307         Объявляет — float4 Plane = float4(ViewSpaceDirAndPreprocAngle.xyz, 0.0);
309         Записывает в bPassRectLightTest значение !IsAabbInFrontOfPlane(D, CellBounds.ViewExtent, Plane)
311         Если (bPassRectLightTest && bUseTightRectLightCulling)
313           Цикл — for (uint PlaneIndex = 0; PlaneIndex < NUM_PLANES_PER_RECT_LIGHT; PlaneIndex++)
315             Если (IsAabbInFrontOfPlane(CellBounds.ViewCenter, CellBounds.ViewExtent, LightViewSpaceRectPlanes[LocalLightIndex * NUM_PLANES_PER_RECT_LIGHT + PlaneIndex]))
317               Записывает в bPassRectLightTest значение false
325   Возвращает bPassEstimatedWeightTest && bPassSpotLightTest && bPassRectLightTest
329 Записывает в bIsRectLight значение false
330 Записывает в bIsTexturedLight значение false
332 Возвращает false
```

<a id="sym-922872"></a>

## OverlapsReflectionCapture

Shaders/Private/LightGridInjection.usf, строка 335 · function

```
bool OverlapsReflectionCapture(uint ReflectionCaptureIndex,FCellBounds CellBounds)
```

AST · строки 335–347

```
337 Вызывает checkSlow(ReflectionCaptureIndex < NumReflectionCaptures)
339 Объявляет — FDFVector3 CaptureWorldPosition = MakeDFVector3(GetReflectionPositionAndRadius(ReflectionCaptureIndex).xyz, GetReflectionPositionLow(ReflectionCaptureIndex).xyz);
340 Объявляет — float3 CaptureTranslatedWorldPosition = DFFastAddDemote(CaptureWorldPosition, PrimaryView.PreViewTranslation);
341 Объявляет — float3 ViewSpaceCapturePosition = mul(float4(CaptureTranslatedWorldPosition, 1), View.TranslatedWorldToView).xyz;
342 Объявляет — float CaptureRadius = GetReflectionPositionAndRadius(ReflectionCaptureIndex).w;
344 Объявляет — float BoxDistanceSq = ComputeSquaredDistanceFromBoxToPoint(CellBounds.ViewCenter, CellBounds.ViewExtent, ViewSpaceCapturePosition);
346 Возвращает (BoxDistanceSq < CaptureRadius * CaptureRadius)
```

<a id="sym-922873"></a>

## OutputReversedLinkedList

Shaders/Private/LightGridInjection.usf, строка 349 · function

```
void OutputReversedLinkedList(uint LinkOffset,uint NumPrimitives,uint CulledLightDataStart,bool bApplyIndirection)
```

AST · строки 349–367

```
351 Объявляет — uint CurrentIndex = 0;
353 Цикл с условием — while (LinkOffset != 0xFFFFFFFF && CurrentIndex < NumPrimitives)
356   Объявляет — uint PrimitiveIndex = RWCulledLightLinks[LinkOffset * LIGHT_LINK_STRIDE + 0];
358   Если (bApplyIndirection)
360     Записывает в PrimitiveIndex значение IndirectionIndices[PrimitiveIndex]
363   Записывает в RWCulledLightDataGrid[CulledLightDataStart + NumPrimitives - CurrentIndex - 1] значение PrimitiveIndex
364   Операция — CurrentIndex++
365   Записывает в LinkOffset значение RWCulledLightLinks[LinkOffset * LIGHT_LINK_STRIDE + 1]
```

<a id="sym-922874"></a>

## GetPrimitiveIndex

Shaders/Private/LightGridInjection.usf, строка 375 · function

```
uint GetPrimitiveIndex(FArrayView ArrayView,uint Index)
```

AST · строки 375–386

```
377 Вызывает checkSlow(Index < ArrayView.Num)
378 Если (UE_EVAL(USE_PARENT_LIGHT_GRID))
380   Возвращает ParentCulledLightDataGrid[ArrayView.Offset + Index]
382 Иначе
384   Возвращает ArrayView.Offset + Index
```

<a id="sym-922875"></a>

## InitLocalLightArrayView

Shaders/Private/LightGridInjection.usf, строка 388 · function

```
FArrayView InitLocalLightArrayView(uint ParentGridIndex)
```

AST · строки 388–408

```
390 Объявляет — FArrayView ArrayView;
392 Если (UE_EVAL(USE_PARENT_LIGHT_GRID))
394   Объявляет — uint Unused_NumVisibleMegaLights;
395   Вызывает UnpackCulledLightsGridHeader0(ParentNumCulledLightsGrid[ParentGridIndex * 2 + 0], ArrayView.Num, Unused_NumVisibleMegaLights)
397   Объявляет — bool bHasRectLights_Unused;
398   Объявляет — bool bHasTexturedLights_Unused;
399   Вызывает UnpackCulledLightsGridHeader1(ParentNumCulledLightsGrid[ParentGridIndex * 2 + 1], ArrayView.Offset, bHasRectLights_Unused, bHasTexturedLights_Unused)
401 Иначе
403   Записывает в ArrayView.Num значение NumLocalLights
404   Записывает в ArrayView.Offset значение 0
407 Возвращает ArrayView
```

<a id="sym-922876"></a>

## InitReflectionCaptureArrayView

Shaders/Private/LightGridInjection.usf, строка 410 · function

```
FArrayView InitReflectionCaptureArrayView(uint ParentGridIndex)
```

AST · строки 410–426

```
412 Объявляет — FArrayView ArrayView;
414 Если (UE_EVAL(USE_PARENT_LIGHT_GRID))
416   Записывает в ArrayView.Num значение ParentNumCulledLightsGrid[(NumParentGridCells + ParentGridIndex) * NUM_CULLED_LIGHTS_GRID_STRIDE + 0]
417   Записывает в ArrayView.Offset значение ParentNumCulledLightsGrid[(NumParentGridCells + ParentGridIndex) * NUM_CULLED_LIGHTS_GRID_STRIDE + 1]
419 Иначе
421   Записывает в ArrayView.Num значение NumReflectionCaptures
422   Записывает в ArrayView.Offset значение 0
425 Возвращает ArrayView
```

<a id="sym-922877"></a>

## CullLights_SingleThread

Shaders/Private/LightGridInjection.usf, строка 428 · function

```
void CullLights_SingleThread(uint GridIndex,FCellBounds CellBounds,uint ParentGridIndex)
```

AST с фрагментами · строки 428–518

```
430 Объявляет — uint NumVisibleLights = 0;
431 Объявляет — uint NumVisibleMegaLights = 0;
432 Объявляет — uint bHasRectLights = false;
433 Объявляет — uint bHasTexturedLights = false;
435 Объявляет — uint LinkOffset = 0xFFFFFFFF;
437 Объявляет — FArrayView LocalLightArrayView = InitLocalLightArrayView(ParentGridIndex);
439 Объявляет — LOOP for (uint Index = 0;
440 Операция — Index < LocalLightArrayView.Num
440 Фрагмент с неоднозначным синтаксисом — ++Index)
442 Объявляет — uint LocalLightIndex = GetPrimitiveIndex(LocalLightArrayView, Index);
444 Объявляет — bool bIsRectLight;
445 Объявляет — bool bIsTexturedLight;
446 Объявляет — bool bOverlapsLight = OverlapsLight(LocalLightIndex, CellBounds, bIsRectLight, bIsTexturedLight);
448 Если (bOverlapsLight)
450   Обновляет bHasRectLights операцией |= с bIsRectLight
451   Обновляет bHasTexturedLights операцией |= с bIsTexturedLight
453   Если (UE_EVAL(USE_LINKED_CULL_LIST))
455     Объявляет — uint NextLink;
456     Вызывает WaveInterlockedAddScalar_(RWCulledLightLinkAllocator[0], 1U, NextLink)
458     Если (NextLink < NumAvailableLinks)
460       Записывает в RWCulledLightLinks[NextLink * LIGHT_LINK_STRIDE + 0] значение LocalLightIndex
461       Записывает в RWCulledLightLinks[NextLink * LIGHT_LINK_STRIDE + 1] значение LinkOffset
463       Записывает в LinkOffset значение NextLink
465       Операция — ++NumVisibleLights
466       Если (LocalLightIndex >= MegaLightsSupportedStartIndex)
468         Операция — ++NumVisibleMegaLights
472   Иначе
474     Если (NumVisibleLights < MaxCulledLightsPerCell)
476       Объявляет — uint PrimitiveIndex = LocalLightIndex;
478       Если (UE_EVAL(APPLY_INDIRECTION))
480         Записывает в PrimitiveIndex значение IndirectionIndices[PrimitiveIndex]
483       Записывает в RWCulledLightDataGrid[GridIndex * MaxCulledLightsPerCell + NumVisibleLights] значение PrimitiveIndex
485       Операция — ++NumVisibleLights
486       Если (LocalLightIndex >= MegaLightsSupportedStartIndex)
488         Операция — ++NumVisibleMegaLights
495 Объявляет — uint CulledLightDataStart;
496 Если (UE_EVAL(USE_LINKED_CULL_LIST))
498   Ветка препроцессора — #if FEATURE_LEVEL == FEATURE_LEVEL_ES3_1
501     Вызывает InterlockedAdd(RWCulledLightDataAllocator[0], NumVisibleLights, CulledLightDataStart)
502     Ветка препроцессора — #else
503       Вызывает WaveInterlockedAdd_(RWCulledLightDataAllocator[0], NumVisibleLights, CulledLightDataStart)
506   Обновляет CulledLightDataStart операцией += с ViewCulledDataOffset
509   Вызывает OutputReversedLinkedList(LinkOffset, NumVisibleLights, CulledLightDataStart, UE_EVAL(APPLY_INDIRECTION))
511 Иначе
513   Записывает в CulledLightDataStart значение GridIndex * MaxCulledLightsPerCell
516 Записывает в RWNumCulledLightsGrid[GridIndex * NUM_CULLED_LIGHTS_GRID_STRIDE + 0] значение PackCulledLightsGridHeader0(NumVisibleLights, NumVisibleMegaLights)
517 Записывает в RWNumCulledLightsGrid[GridIndex * NUM_CULLED_LIGHTS_GRID_STRIDE + 1] значение PackCulledLightsGridHeader1(CulledLightDataStart, bHasRectLights, bHasTexturedLights)
```

<a id="sym-922878"></a>

## CullReflectionCaptures_SingleThread

Shaders/Private/LightGridInjection.usf, строка 519 · function

```
void CullReflectionCaptures_SingleThread(uint GridIndex,FCellBounds CellBounds,uint ParentGridIndex)
```

AST с фрагментами · строки 519–580

```
521 Объявляет — uint NumVisibleCaptures = 0;
523 Объявляет — uint LinkOffset = 0xFFFFFFFF;
525 Объявляет — FArrayView ReflectionCaptureArrayView = InitReflectionCaptureArrayView(ParentGridIndex);
527 Объявляет — LOOP for (uint Index = 0;
528 Операция — Index < ReflectionCaptureArrayView.Num
528 Фрагмент с неоднозначным синтаксисом — ++Index)
530 Объявляет — uint ReflectionCaptureIndex = GetPrimitiveIndex(ReflectionCaptureArrayView, Index);
532 Объявляет — bool bOverlapsReflectionCapture = OverlapsReflectionCapture(ReflectionCaptureIndex, CellBounds);
534 Если (bOverlapsReflectionCapture)
536   Если (UE_EVAL(USE_LINKED_CULL_LIST))
538     Объявляет — uint NextLink;
539     Вызывает WaveInterlockedAddScalar_(RWCulledLightLinkAllocator[0], 1U, NextLink)
541     Если (NextLink < NumAvailableLinks)
543       Записывает в RWCulledLightLinks[NextLink * LIGHT_LINK_STRIDE + 0] значение ReflectionCaptureIndex
544       Записывает в RWCulledLightLinks[NextLink * LIGHT_LINK_STRIDE + 1] значение LinkOffset
546       Записывает в LinkOffset значение NextLink
548       Операция — ++NumVisibleCaptures
551   Иначе
553     Если (NumVisibleCaptures < MaxCulledLightsPerCell)
555       Записывает в RWCulledLightDataGrid[(NumGridCells + GridIndex) * MaxCulledLightsPerCell + NumVisibleCaptures] значение ReflectionCaptureIndex
557       Операция — ++NumVisibleCaptures
563 Объявляет — uint CulledReflectionCaptureDataStart;
564 Если (UE_EVAL(USE_LINKED_CULL_LIST))
566   Вызывает WaveInterlockedAdd_(RWCulledLightDataAllocator[0], NumVisibleCaptures, CulledReflectionCaptureDataStart)
568   Обновляет CulledReflectionCaptureDataStart операцией += с ViewCulledDataOffset
571   Вызывает OutputReversedLinkedList(LinkOffset, NumVisibleCaptures, CulledReflectionCaptureDataStart, false)
573 Иначе
575   Записывает в CulledReflectionCaptureDataStart значение (NumGridCells + GridIndex) * MaxCulledLightsPerCell
578 Записывает в RWNumCulledLightsGrid[(NumGridCells + GridIndex) * NUM_CULLED_LIGHTS_GRID_STRIDE + 0] значение NumVisibleCaptures
579 Записывает в RWNumCulledLightsGrid[(NumGridCells + GridIndex) * NUM_CULLED_LIGHTS_GRID_STRIDE + 1] значение CulledReflectionCaptureDataStart
```

<a id="sym-922879"></a>

## InitCellWriter

Shaders/Private/LightGridInjection.usf, строка 596 · function

```
FCellWriter InitCellWriter()
```

AST · строки 596–602

```
598 Объявляет — FCellWriter CellWriter;
599 Записывает в CellWriter.LinkOffset значение LIGHT_GRID_CELL_WRITER_MAX_LINK_OFFSET
601 Возвращает CellWriter
```

<a id="sym-922880"></a>

## AddToCell

Shaders/Private/LightGridInjection.usf, строка 604 · function

```
bool AddToCell(inout FCellWriter CellWriter,uint PrimitiveIndex,uint IndexInCell)
```

AST · строки 604–637

```
606 Ветка препроцессора — #if USE_LDS
608   Если (IndexInCell < MAX_LDS_ITEMS)
610     Записывает в CellLDSItems[IndexInCell] значение PrimitiveIndex
611     Возвращает true
616 Объявляет — uint NextLink;
617 Вызывает WaveInterlockedAddScalar_(RWCulledLightLinkAllocator[0], 1U, NextLink)
619 Если (NextLink < NumAvailableLinks)
621   Вызывает checkSlow(PrimitiveIndex <= LIGHT_GRID_CELL_WRITER_MAX_LINK_OFFSET)
622   Вызывает checkSlow(IndexInCell <= 0xFFFF)
623   Вызывает checkSlow(CellWriter.LinkOffset <= LIGHT_GRID_CELL_WRITER_MAX_LINK_OFFSET)
625   Объявляет — uint IndexInCellL8 = (IndexInCell & 0xFF);
626   Объявляет — uint IndexInCellH8 = ((IndexInCell >> 8) & 0xFF);
628   Записывает в RWCulledLightLinks[NextLink * LIGHT_LINK_STRIDE + 0] значение (IndexInCellL8 << 24) | (PrimitiveIndex & LIGHT_GRID_CELL_WRITER_MAX_LINK_OFFSET)
629   Записывает в RWCulledLightLinks[NextLink * LIGHT_LINK_STRIDE + 1] значение (IndexInCellH8 << 24) | (CellWriter.LinkOffset & LIGHT_GRID_CELL_WRITER_MAX_LINK_OFFSET)
631   Записывает в CellWriter.LinkOffset значение NextLink
633   Возвращает true
636 Возвращает false
```

<a id="sym-922881"></a>

## OutputCell

Shaders/Private/LightGridInjection.usf, строка 639 · function

```
void OutputCell(FCellWriter CellWriter,uint NumPrimitives,uint CulledLightDataStart,uint ThreadIndex,bool bApplyIndirection)
```

AST с фрагментами · строки 639–677

```
641 Ветка препроцессора — #if USE_LDS
643   Объявляет — LOOP for (uint OutIndex = ThreadIndex;
644   Операция — OutIndex < NumPrimitives
644   Фрагмент с неоднозначным синтаксисом — OutIndex += THREADGROUP_SIZE)
646   Объявляет — uint PrimitiveIndex = CellLDSItems[OutIndex];
648   Если (bApplyIndirection)
650     Записывает в PrimitiveIndex значение IndirectionIndices[PrimitiveIndex]
653   Записывает в RWCulledLightDataGrid[CulledLightDataStart + OutIndex] значение PrimitiveIndex
659 Цикл с условием — while (CellWriter.LinkOffset < LIGHT_GRID_CELL_WRITER_MAX_LINK_OFFSET)
661   Объявляет — const uint PackedData0 = RWCulledLightLinks[CellWriter.LinkOffset * LIGHT_LINK_STRIDE + 0];
662   Объявляет — const uint PackedData1 = RWCulledLightLinks[CellWriter.LinkOffset * LIGHT_LINK_STRIDE + 1];
663   Объявляет — uint PrimitiveIndex = (PackedData0 & 0xFFFFFF);
664   Объявляет — const uint LinkOffset = (PackedData1 & 0xFFFFFF);
665   Объявляет — const uint IndexInCellL8 = (PackedData0 >> 24) & 0xFF;
666   Объявляет — const uint IndexInCellH8 = (PackedData1 >> 24) & 0xFF;
667   Объявляет — const uint IndexInCell = (IndexInCellH8 << 8) | IndexInCellL8;
669   Если (UE_EVAL(APPLY_INDIRECTION))
671     Записывает в PrimitiveIndex значение IndirectionIndices[PrimitiveIndex]
674   Записывает в RWCulledLightDataGrid[CulledLightDataStart + IndexInCell] значение PrimitiveIndex
675   Записывает в CellWriter.LinkOffset значение LinkOffset
```

<a id="sym-922882"></a>

## UE_DECL

Shaders/Private/LightGridInjection.usf, строка 688 · prototype

```
UE_DECL(USE_THREAD_GROUP_PER_CELL)
```

[Одноимённые определения макроса](macros.md#macro-1917)

<a id="sym-922883"></a>

## CullLights_ThreadGroup

Shaders/Private/LightGridInjection.usf, строка 690 · function

```
void CullLights_ThreadGroup(uint ThreadIndex,uint GridIndex,FCellBounds CellBounds,uint ParentGridIndex)
```

AST с фрагментами · строки 690–777

```
692 Если (ThreadIndex == 0)
694   Записывает в OutOffset значение 0
695   Записывает в bCellHasRectLights значение 0
696   Записывает в bCellHasTexturedLights значение 0
697   Записывает в CellNumVisibleLights значение 0
698   Записывает в CellNumVisibleMegaLights значение 0
701 Вызывает GroupMemoryBarrierWithGroupSync()
703 Объявляет — uint NumVisibleLights = 0;
704 Объявляет — uint NumVisibleMegaLights = 0;
705 Объявляет — uint bHasRectLights = false;
706 Объявляет — uint bHasTexturedLights = false;
708 Объявляет — FCellWriter CellWriter = InitCellWriter();
710 Объявляет — FArrayView LocalLightArrayView = InitLocalLightArrayView(ParentGridIndex);
712 Объявляет — LOOP for (uint GroupBaseIndex = 0;
713 Операция — GroupBaseIndex < LocalLightArrayView.Num
713 Фрагмент с неоднозначным синтаксисом — GroupBaseIndex += THREADGROUP_SIZE)
715 Объявляет — const uint Index = GroupBaseIndex + ThreadIndex;
716 Объявляет — const uint LocalLightIndex = Index < LocalLightArrayView.Num ? GetPrimitiveIndex(LocalLightArrayView, Index) : 0xFFFFFFFF;
718 Объявляет — bool bIsRectLight;
719 Объявляет — bool bIsTexturedLight;
720 Объявляет — bool bOverlapsLight = LocalLightIndex < NumLocalLights;
721 Если (bOverlapsLight)
723   Записывает в bOverlapsLight значение OverlapsLight(LocalLightIndex, CellBounds, bIsRectLight, bIsTexturedLight)
727 Объявляет — uint GroupCount;
728 Объявляет — uint Offset = ThreadGroupPrefixSum(bOverlapsLight ? 1u : 0u, ThreadIndex, GroupCount);
730 Объявляет — uint IndexInCell = OutOffset + Offset;
733 Вызывает GroupMemoryBarrierWithGroupSync()
735 Если (ThreadIndex == 0)
737   Обновляет OutOffset операцией += с GroupCount
740 Если (bOverlapsLight)
742   Обновляет bHasRectLights операцией |= с bIsRectLight
743   Обновляет bHasTexturedLights операцией |= с bIsTexturedLight
745   Если (AddToCell(CellWriter, LocalLightIndex, IndexInCell))
747     Операция — ++NumVisibleLights
748     Если (LocalLightIndex >= MegaLightsSupportedStartIndex)
750       Операция — ++NumVisibleMegaLights
756 Вызывает InterlockedOr(bCellHasRectLights, bHasRectLights ? 1 : 0)
757 Вызывает InterlockedOr(bCellHasTexturedLights, bHasTexturedLights ? 1 : 0)
758 Вызывает InterlockedAdd(CellNumVisibleLights, NumVisibleLights)
759 Вызывает InterlockedAdd(CellNumVisibleMegaLights, NumVisibleMegaLights)
761 Вызывает GroupMemoryBarrierWithGroupSync()
763 Если (ThreadIndex == 0)
765   Вызывает InterlockedAdd(RWCulledLightDataAllocator[0], CellNumVisibleLights, CulledLightDataStart)
768 Вызывает GroupMemoryBarrierWithGroupSync()
770 Вызывает OutputCell(CellWriter, CellNumVisibleLights, CulledLightDataStart, ThreadIndex, UE_EVAL(APPLY_INDIRECTION))
772 Если (ThreadIndex == 0)
774   Записывает в RWNumCulledLightsGrid[GridIndex * NUM_CULLED_LIGHTS_GRID_STRIDE + 0] значение PackCulledLightsGridHeader0(CellNumVisibleLights, CellNumVisibleMegaLights)
775   Записывает в RWNumCulledLightsGrid[GridIndex * NUM_CULLED_LIGHTS_GRID_STRIDE + 1] значение PackCulledLightsGridHeader1(CulledLightDataStart + ViewCulledDataOffset, bCellHasRectLights, bCellHasTexturedLights)
```

<a id="sym-922884"></a>

## CullReflectionCaptures_ThreadGroup

Shaders/Private/LightGridInjection.usf, строка 779 · function

```
void CullReflectionCaptures_ThreadGroup(uint ThreadIndex,uint GridIndex,FCellBounds CellBounds,uint ParentGridIndex)
```

AST с фрагментами · строки 779–848

```
781 Если (ThreadIndex == 0)
783   Записывает в OutOffset значение 0
784   Записывает в CellNumVisibleReflectionCaptures значение 0
787 Вызывает GroupMemoryBarrierWithGroupSync()
789 Объявляет — uint NumVisibleCaptures = 0;
791 Объявляет — FCellWriter CellWriter = InitCellWriter();
793 Объявляет — FArrayView ReflectionCaptureArrayView = InitReflectionCaptureArrayView(ParentGridIndex);
795 Объявляет — LOOP for (uint GroupBaseIndex = 0;
796 Операция — GroupBaseIndex < ReflectionCaptureArrayView.Num
796 Фрагмент с неоднозначным синтаксисом — GroupBaseIndex += THREADGROUP_SIZE)
798 Объявляет — const uint Index = GroupBaseIndex + ThreadIndex;
799 Объявляет — const uint ReflectionCaptureIndex = Index < ReflectionCaptureArrayView.Num ? GetPrimitiveIndex(ReflectionCaptureArrayView, Index) : 0xFFFFFFFF;
801 Объявляет — bool bOverlapsReflectionCapture = ReflectionCaptureIndex < NumReflectionCaptures;
802 Если (bOverlapsReflectionCapture)
804   Записывает в bOverlapsReflectionCapture значение OverlapsReflectionCapture(ReflectionCaptureIndex, CellBounds)
808 Объявляет — uint GroupCount;
809 Объявляет — uint Offset = ThreadGroupPrefixSum(bOverlapsReflectionCapture ? 1u : 0u, ThreadIndex, GroupCount);
811 Объявляет — uint IndexInCell = OutOffset + Offset;
814 Вызывает GroupMemoryBarrierWithGroupSync()
816 Если (ThreadIndex == 0)
818   Обновляет OutOffset операцией += с GroupCount
821 Если (bOverlapsReflectionCapture)
823   Если (AddToCell(CellWriter, ReflectionCaptureIndex, IndexInCell))
825     Операция — ++NumVisibleCaptures
830 Вызывает InterlockedAdd(CellNumVisibleReflectionCaptures, NumVisibleCaptures)
832 Вызывает GroupMemoryBarrierWithGroupSync()
834 Если (ThreadIndex == 0)
836   Вызывает InterlockedAdd(RWCulledLightDataAllocator[0], CellNumVisibleReflectionCaptures, CulledLightDataStart)
839 Вызывает GroupMemoryBarrierWithGroupSync()
841 Вызывает OutputCell(CellWriter, CellNumVisibleReflectionCaptures, CulledLightDataStart, ThreadIndex, false)
843 Если (ThreadIndex == 0)
845   Записывает в RWNumCulledLightsGrid[(NumGridCells + GridIndex) * NUM_CULLED_LIGHTS_GRID_STRIDE + 0] значение CellNumVisibleReflectionCaptures
846   Записывает в RWNumCulledLightsGrid[(NumGridCells + GridIndex) * NUM_CULLED_LIGHTS_GRID_STRIDE + 1] значение CulledLightDataStart + ViewCulledDataOffset
```

<a id="sym-922885"></a>

## CullLights_ThreadGroup

Shaders/Private/LightGridInjection.usf, строка 923 · prototype

```
CullLights_ThreadGroup(ThreadIndex,GridIndex,CellBounds,ParentGridIndex)
```

Вхождение вызова · строки 923–923

```
923 В теле другой функции вызывается CullLights_ThreadGroup(ThreadIndex, GridIndex, CellBounds, ParentGridIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922886"></a>

## CullReflectionCaptures_ThreadGroup

Shaders/Private/LightGridInjection.usf, строка 924 · prototype

```
CullReflectionCaptures_ThreadGroup(ThreadIndex,GridIndex,CellBounds,ParentGridIndex)
```

Вхождение вызова · строки 924–924

```
924 В теле другой функции вызывается CullReflectionCaptures_ThreadGroup(ThreadIndex, GridIndex, CellBounds, ParentGridIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922887"></a>

## CullLights_SingleThread

Shaders/Private/LightGridInjection.usf, строка 928 · prototype

```
CullLights_SingleThread(GridIndex,CellBounds,ParentGridIndex)
```

Вхождение вызова · строки 928–928

```
928 В теле другой функции вызывается CullLights_SingleThread(GridIndex, CellBounds, ParentGridIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922888"></a>

## CullReflectionCaptures_SingleThread

Shaders/Private/LightGridInjection.usf, строка 929 · prototype

```
CullReflectionCaptures_SingleThread(GridIndex,CellBounds,ParentGridIndex)
```

Вхождение вызова · строки 929–929

```
929 В теле другой функции вызывается CullReflectionCaptures_SingleThread(GridIndex, CellBounds, ParentGridIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922889"></a>

## Newline

Shaders/Private/LightGridInjection.usf, строка 1005 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1005–1005

```
1005 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922890"></a>

## Newline

Shaders/Private/LightGridInjection.usf, строка 1009 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1009–1009

```
1009 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922891"></a>

## Newline

Shaders/Private/LightGridInjection.usf, строка 1011 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1011–1011

```
1011 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922892"></a>

## Newline

Shaders/Private/LightGridInjection.usf, строка 1013 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1013–1013

```
1013 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922893"></a>

## FeedbackStatusCS

Shaders/Private/LightGridInjection.usf, строка 1075 · function

```
[numthreads (1,1,1)]void FeedbackStatusCS()
```

AST · строки 1075–1089

```
1077 Объявляет — uint NumAllocatedEntries = CulledLightDataAllocatorBuffer[0];
1078 Объявляет — uint NumAllocatedLinks = CulledLightLinkAllocatorBuffer[0];
1080 Объявляет — FGPUMessageWriter Mw = GPUMessageBegin(StatusMessageId, 4U);
1084 Вызывает GPUMessageWriteItem(Mw, max(NumAllocatedEntries, NumAllocatedLinks))
1085 Вызывает GPUMessageWriteItem(Mw, NumCulledLightDataEntries)
1087 Вызывает GPUMessageWriteItem(Mw, NumAllocatedLinks)
1088 Вызывает GPUMessageWriteItem(Mw, NumAvailableLinks)
```

<a id="sym-922894"></a>

## CalcMaterialParameters

Shaders/Private/LightMapDensityShader.usf, строка 112 · prototype

```
CalcMaterialParameters(MaterialParameters,PixelMaterialInputs,SvPosition,bIsFrontFace)
```

Вхождение вызова · строки 112–112

```
112 В теле другой функции вызывается CalcMaterialParameters(MaterialParameters, PixelMaterialInputs, SvPosition, bIsFrontFace). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922895"></a>

## GetMaterialCoverageAndClipping

Shaders/Private/LightMapDensityShader.usf, строка 113 · prototype

```
GetMaterialCoverageAndClipping(MaterialParameters,PixelMaterialInputs)
```

Вхождение вызова · строки 113–113

```
113 В теле другой функции вызывается GetMaterialCoverageAndClipping(MaterialParameters, PixelMaterialInputs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922896"></a>

## GetLightMapCoordinates

Shaders/Private/LightMapDensityShader.usf, строка 118 · prototype

```
GetLightMapCoordinates(FactoryInterpolants,LightMapUV,LightMapUV1,LightmapDataIndex)
```

Вхождение вызова · строки 118–118

```
118 В теле другой функции вызывается GetLightMapCoordinates(FactoryInterpolants,LightMapUV,LightMapUV1,LightmapDataIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-922897"></a>

## GetRectLightDimensions

Shaders/Private/LightShaderParameters.ush, строка 8 · function

```
float2 GetRectLightDimensions(FLightShaderParameters In)
```

AST · строки 8–11

```
10 Возвращает 2.0 * float2(In.SourceRadius, In.SourceLength)
```

<a id="sym-922898"></a>

## GetRectLightTangents

Shaders/Private/LightShaderParameters.ush, строка 14 · function

```
void GetRectLightTangents(FLightShaderParameters In,out float3 Tangent,out float3 BiTangent)
```

AST · строки 14–18

```
16 Записывает в Tangent значение cross(In.Tangent, In.Direction)
17 Записывает в BiTangent значение In.Tangent
```

<a id="sym-922899"></a>

## GetRootLightShaderParameters

Shaders/Private/LightShaderParameters.ush, строка 43 · function

```
FLightShaderParameters GetRootLightShaderParameters()
```

AST · строки 43–68

```
46 Объявляет — FLightShaderParameters Out;
47 Записывает в Out.TranslatedWorldPosition значение Light_TranslatedWorldPosition
48 Записывает в Out.InvRadius значение Light_InvRadius
49 Записывает в Out.Color значение Light_Color
50 Записывает в Out.FalloffExponent значение Light_FalloffExponent
51 Записывает в Out.Direction значение Light_Direction
52 Записывает в Out.Tangent значение Light_Tangent
53 Записывает в Out.SpotAngles значение Light_SpotAngles
54 Записывает в Out.SpecularScale значение Light_SpecularScale
55 Записывает в Out.DiffuseScale значение Light_DiffuseScale
56 Записывает в Out.SourceRadius значение Light_SourceRadius
57 Записывает в Out.SoftSourceRadius значение Light_SoftSourceRadius
58 Записывает в Out.SourceLength значение Light_SourceLength
59 Записывает в Out.RectLightBarnCosAngle значение Light_RectLightBarnCosAngle
60 Записывает в Out.RectLightBarnLength значение Light_RectLightBarnLength
61 Записывает в Out.RectLightAtlasUVOffset значение Light_RectLightAtlasUVOffset
62 Записывает в Out.RectLightAtlasUVScale значение Light_RectLightAtlasUVScale
63 Записывает в Out.RectLightAtlasMaxLevel значение Light_RectLightAtlasMaxLevel
64 Записывает в Out.IESAtlasIndex значение Light_IESAtlasIndex
65 Записывает в Out.LightFunctionAtlasLightIndex значение Light_LightFunctionAtlasLightIndex
66 Записывает в Out.bAffectsTranslucentLighting значение Light_bAffectsTranslucentLighting
67 Возвращает Out
```

<a id="sym-922900"></a>

## ScaleLightmapUV

Shaders/Private/LightmapCommon.ush, строка 22 · function

```
float2 ScaleLightmapUV(float2 UV,float2 Scale)
```

AST · строки 22–25

```
24 Возвращает UV * Scale
```

<a id="sym-922901"></a>

## ScaleLightmapUV

Shaders/Private/LightmapCommon.ush, строка 27 · function

```
FloatDeriv2 ScaleLightmapUV(FloatDeriv2 UV,float2 Scale)
```

AST · строки 27–33

```
29 Обновляет UV.Value операцией *= с Scale
30 Обновляет UV.Ddx операцией *= с Scale
31 Обновляет UV.Ddy операцией *= с Scale
32 Возвращает UV
```

<a id="sym-922902"></a>

## LightmapGetVTSampleInfo

Shaders/Private/LightmapCommon.ush, строка 51 · function

```
VTPageTableResult LightmapGetVTSampleInfo(float2 UV,uint LightmapDataIndex,float2 SvPositionXY)
```

AST · строки 51–58

```
53 Записывает в UV значение ScaleLightmapUV(UV, float2(1.0f, 2.0f))
55 Возвращает TextureLoadVirtualPageTable(LightmapResourceCluster.LightmapVirtualTexturePageTable0, LightmapResourceCluster.LightmapVirtualTexturePageTable1, VTPageTableUniform_Unpack(GetLightmapData(LightmapDataIndex).LightmapVTPackedPageTableUniform[0], GetLightmapData(LightmapDataIndex).LightmapVTPackedPageTableUniform[1]), UV, LIGHTMAP_VTADDRESSMODE, LIGHTMAP_VTADDRESSMODE, 0, SvPositionXY)
```

<a id="sym-922903"></a>

## LightmapGetVTSampleInfo

Shaders/Private/LightmapCommon.ush, строка 60 · function

```
VTPageTableResult LightmapGetVTSampleInfo(FloatDeriv2 UV,uint LightmapDataIndex,float2 SvPositionXY)
```

AST · строки 60–67

```
62 Записывает в UV значение ScaleLightmapUV(UV, float2(1.0f, 2.0f))
64 Возвращает TextureLoadVirtualPageTableGrad(LightmapResourceCluster.LightmapVirtualTexturePageTable0, LightmapResourceCluster.LightmapVirtualTexturePageTable1, VTPageTableUniform_Unpack(GetLightmapData(LightmapDataIndex).LightmapVTPackedPageTableUniform[0], GetLightmapData(LightmapDataIndex).LightmapVTPackedPageTableUniform[1]), UV.Value, LIGHTMAP_VTADDRESSMODE, LIGHTMAP_VTADDRESSMODE, UV.Ddx, UV.Ddy, SvPositionXY)
```

<a id="sym-922904"></a>

## SampleLightmapVT

Shaders/Private/LightmapCommon.ush, строка 69 · function

```
half4 SampleLightmapVT(VTPageTableResult LightmapVTPageTableResult,uint LayerIndex,uint LightmapDataIndex,Texture2D CacheTexture,SamplerState CacheSampler)
```

AST · строки 69–75

```
71 Возвращает TextureVirtualSample( CacheTexture, CacheSampler, LightmapVTPageTableResult, LayerIndex, VTUniform_Unpack(GetLightmapData(LightmapDataIndex).LightmapVTPackedUniform[LayerIndex]))
```

<a id="sym-922905"></a>

## GetLightMapColorLQ

Shaders/Private/LightmapCommon.ush, строка 78 · function

```
void GetLightMapColorLQ(VTPageTableResult LightmapVTPageTableResult,LightmapUVType LightmapUV0,LightmapUVType LightmapUV1,uint LightmapDataIndex,half3 WorldNormal,bool bEvaluateBackface,out half3 OutDiffuseLighting,out half3 OutSubsurfaceLighting)
```

AST · строки 78–130

```
80 Записывает в OutSubsurfaceLighting значение 0
82 Ветка препроцессора — #if LIGHTMAP_VT_ENABLED
83   Объявляет — half4 Lightmap0 = SampleLightmapVT(LightmapVTPageTableResult, 0u, LightmapDataIndex, LightmapResourceCluster.VTLightMapTexture, LightmapResourceCluster.LightMapSampler);
84   Объявляет — half4 Lightmap1 = SampleLightmapVT(LightmapVTPageTableResult, 1u, LightmapDataIndex, LightmapResourceCluster.VTLightMapTexture_1, LightmapResourceCluster.LightMapSampler_1);
85   Ветка препроцессора — #else
86     Объявляет — half4 Lightmap0 = Texture2DSample( LightmapResourceCluster.LightMapTexture, LightmapResourceCluster.LightMapSampler, LightmapUV0 );
87     Объявляет — half4 Lightmap1 = Texture2DSample( LightmapResourceCluster.LightMapTexture, LightmapResourceCluster.LightMapSampler, LightmapUV1 );
91 Объявляет — half3 LogRGB = Lightmap0.rgb * GetLightmapData(LightmapDataIndex).LightMapScale[0].xyz + GetLightmapData(LightmapDataIndex).LightMapAdd[0].xyz;
93 Объявляет — half LogL = Luminance( LogRGB );
96 Объявляет — const half LogBlackPoint = 0.00390625;
97 Объявляет — half L = exp2( LogL * 16 - 8 ) - LogBlackPoint;
99 Ветка препроцессора — #if USE_LM_DIRECTIONALITY
101   Объявляет — float4 SH = Lightmap1 * GetLightmapData(LightmapDataIndex).LightMapScale[1] + GetLightmapData(LightmapDataIndex).LightMapAdd[1];
104   Объявляет — half Directionality = max( 0.0, dot( SH, float4(WorldNormal.yzx, 1) ) );
106   Ветка препроцессора — #if SHADINGMODEL_REQUIRES_BACKFACE_LIGHTING
107     Если (bEvaluateBackface)
109       Объявляет — half SubsurfaceDirectionality = max(0.0, dot(SH, float4(-WorldNormal.yzx, 1)));
110       Объявляет — half SubsurfaceLuma = L * SubsurfaceDirectionality;
111       Записывает в OutSubsurfaceLighting значение LogRGB * (SubsurfaceLuma / LogL)
114   Ветка препроцессора — #else
115     Объявляет — half Directionality = 0.6;
117     Ветка препроцессора — #if SHADINGMODEL_REQUIRES_BACKFACE_LIGHTING
118       Если (bEvaluateBackface)
120         Объявляет — half SubsurfaceLuma = L * Directionality;
121         Записывает в OutSubsurfaceLighting значение LogRGB * (SubsurfaceLuma / LogL)
126 Объявляет — half Luma = L * Directionality;
127 Объявляет — half3 Color = LogRGB * (Luma / max(0.00001f, LogL));
129 Записывает в OutDiffuseLighting значение Color
```

<a id="sym-922906"></a>

## GetLightMapColorHQ

Shaders/Private/LightmapCommon.ush, строка 132 · function

```
void GetLightMapColorHQ(VTPageTableResult LightmapVTPageTableResult,LightmapUVType LightmapUV0,LightmapUVType LightmapUV1,uint LightmapDataIndex,half3 WorldNormal,float2 SvPositionXY,bool bEvaluateBackface,out half3 OutDiffuseLighting,out half3 OutSubsurfaceLighting)
```

AST · строки 132–190

```
134 Записывает в OutSubsurfaceLighting значение 0
136 Объявляет — half4 Lightmap0;
137 Объявляет — half4 Lightmap1;
138 Ветка препроцессора — #if LIGHTMAP_VT_ENABLED
139   Записывает в Lightmap0 значение SampleLightmapVT( LightmapVTPageTableResult, 0u, LightmapDataIndex, LightmapResourceCluster.VTLightMapTexture, LightmapResourceCluster.LightMapSampler)
140   Записывает в Lightmap1 значение SampleLightmapVT( LightmapVTPageTableResult, 1u, LightmapDataIndex, LightmapResourceCluster.VTLightMapTexture_1, LightmapResourceCluster.LightMapSampler)
141   Ветка препроцессора — #else
142     Записывает в Lightmap0 значение Texture2DSample( LightmapResourceCluster.LightMapTexture, LightmapResourceCluster.LightMapSampler, LightmapUV0 )
143     Записывает в Lightmap1 значение Texture2DSample( LightmapResourceCluster.LightMapTexture, LightmapResourceCluster.LightMapSampler, LightmapUV1 )
146 Объявляет — half LogL = Lightmap0.w;
149 Обновляет LogL операцией += с Lightmap1.w * (1.0 / 255) - (0.5 / 255)
152 Записывает в LogL значение LogL * GetLightmapData(LightmapDataIndex).LightMapScale[0].w + GetLightmapData(LightmapDataIndex).LightMapAdd[0].w
155 Объявляет — half3 UVW = Lightmap0.rgb * Lightmap0.rgb * GetLightmapData(LightmapDataIndex).LightMapScale[0].rgb + GetLightmapData(LightmapDataIndex).LightMapAdd[0].rgb;
158 Объявляет — const half LogBlackPoint = 0.01858136;
159 Объявляет — half L = exp2( LogL ) - LogBlackPoint;
161 Ветка препроцессора — #if USE_LM_DIRECTIONALITY
163   Объявляет — float4 SH = Lightmap1 * GetLightmapData(LightmapDataIndex).LightMapScale[1] + GetLightmapData(LightmapDataIndex).LightMapAdd[1];
166   Объявляет — half Directionality = max( 0.0, dot( SH, float4(WorldNormal.yzx, 1) ) );
168   Ветка препроцессора — #if SHADINGMODEL_REQUIRES_BACKFACE_LIGHTING
169     Если (bEvaluateBackface)
171       Объявляет — half SubsurfaceDirectionality = max(0.0, dot(SH, float4(-WorldNormal.yzx, 1)));
172       Записывает в OutSubsurfaceLighting значение L * SubsurfaceDirectionality * UVW
175   Ветка препроцессора — #else
176     Объявляет — half Directionality = 0.6;
178     Ветка препроцессора — #if SHADINGMODEL_REQUIRES_BACKFACE_LIGHTING
179       Если (bEvaluateBackface)
181         Записывает в OutSubsurfaceLighting значение L * Directionality * UVW
186 Объявляет — half Luma = L * Directionality;
187 Объявляет — half3 Color = Luma * UVW;
189 Записывает в OutDiffuseLighting значение Color
```

<a id="sym-922907"></a>

## GetSkyBentNormalAndOcclusion

Shaders/Private/LightmapCommon.ush, строка 198 · function

```
float4 GetSkyBentNormalAndOcclusion(VTPageTableResult LightmapVTPageTableResult,LightmapUVType LightmapUV,uint LightmapDataIndex,float2 SvPositionXY)
```

AST · строки 198–212

```
200 Объявляет — float4 TextureValue;
201 Ветка препроцессора — #if LIGHTMAP_VT_ENABLED
202   Записывает в TextureValue значение SampleLightmapVT( LightmapVTPageTableResult, 3u, LightmapDataIndex, LightmapResourceCluster.VTSkyOcclusionTexture, LIGHTMAP_SHARED_SAMPLER(SkyOcclusionSampler))
203   Ветка препроцессора — #else
204     Записывает в TextureValue значение Texture2DSample( LightmapResourceCluster.SkyOcclusionTexture, LIGHTMAP_SHARED_SAMPLER(SkyOcclusionSampler), LightmapUV )
208 Записывает в TextureValue.rgb значение TextureValue.rgb * 2 - 1
210 Записывает в TextureValue.a значение TextureValue.a * TextureValue.a
211 Возвращает TextureValue
```

<a id="sym-922908"></a>

## GetAOMaterialMask

Shaders/Private/LightmapCommon.ush, строка 214 · function

```
float GetAOMaterialMask(VTPageTableResult LightmapVTPageTableResult,LightmapUVType LightmapUV,uint LightmapDataIndex,float2 SvPositionXY)
```

AST · строки 214–225

```
216 Объявляет — float TextureValue;
217 Ветка препроцессора — #if LIGHTMAP_VT_ENABLED
218   Записывает в TextureValue значение SampleLightmapVT( LightmapVTPageTableResult, 4u, LightmapDataIndex, LightmapResourceCluster.VTAOMaterialMaskTexture, LIGHTMAP_SHARED_SAMPLER(AOMaterialMaskSampler)).x
219   Ветка препроцессора — #else
220     Записывает в TextureValue значение Texture2DSample( LightmapResourceCluster.AOMaterialMaskTexture, LIGHTMAP_SHARED_SAMPLER(AOMaterialMaskSampler), LightmapUV ).x
224 Возвращает TextureValue * TextureValue
```

<a id="sym-922909"></a>

## GetPrecomputedShadowMasks

Shaders/Private/LightmapCommon.ush, строка 230 · function

```
half4 GetPrecomputedShadowMasks(VTPageTableResult LightmapVTPageTableResult,FVertexFactoryInterpolantsVSToPS Interpolants,FMaterialPixelParameters MaterialParameters,float3 VolumetricLightmapBrickTextureUVs)
```

AST с фрагментами · строки 230–291

```
233 Ветка препроцессора — #if STATICLIGHTING_TEXTUREMASK && STATICLIGHTING_SIGNEDDISTANCEFIELD
236   Объявляет — LightmapUVType ShadowMapCoordinate;
237   Объявляет — uint LightmapDataIndex;
238   Вызывает GetShadowMapCoordinate(Interpolants, ShadowMapCoordinate, LightmapDataIndex)
241   Объявляет — half4 DistanceField;
242   Ветка препроцессора — #if LIGHTMAP_VT_ENABLED
243     Записывает в DistanceField значение SampleLightmapVT( LightmapVTPageTableResult, 2u, LightmapDataIndex, LightmapResourceCluster.VTStaticShadowTexture, LIGHTMAP_SHARED_SAMPLER(StaticShadowTextureSampler))
244     Ветка препроцессора — #else
245       Записывает в DistanceField значение Texture2DSample(LightmapResourceCluster.StaticShadowTexture, LIGHTMAP_SHARED_SAMPLER(StaticShadowTextureSampler), ShadowMapCoordinate)
248   Объявляет — float4 InvUniformPenumbraSizes = GetLightmapData(LightmapDataIndex).InvUniformPenumbraSizes;
249   Объявляет — float4 DistanceFieldBias = -.5f * InvUniformPenumbraSizes + .5f;
252   Объявляет — half4 ShadowFactors = saturate(DistanceField * InvUniformPenumbraSizes + DistanceFieldBias);
253   Возвращает GetLightmapData(LightmapDataIndex).StaticShadowMapMasks * ShadowFactors * ShadowFactors
255   Ветка препроцессора — #elif HQ_TEXTURE_LIGHTMAP || LQ_TEXTURE_LIGHTMAP
259     Возвращает 0
261     Ветка препроцессора — #elif ALLOW_STATIC_LIGHTING
263       Объявляет — float DirectionalLightShadowing = 1.0f;
265       Ветка препроцессора — #if CACHED_POINT_INDIRECT_LIGHTING || CACHED_VOLUME_INDIRECT_LIGHTING
266         Если ((GetPrimitiveData(MaterialParameters).Flags & PRIMITIVE_SCENE_DATA_FLAG_USE_SINGLE_SAMPLE_SHADOW_SL) != 0 && View.IndirectLightingCacheShowFlag > 0.0f)
268           Записывает в DirectionalLightShadowing значение IndirectLightingCache.DirectionalLightShadowing
272       Объявляет — BRANCH if ((GetPrimitiveData(MaterialParameters).Flags & PRIMITIVE_SCENE_DATA_FLAG_USE_VOLUMETRIC_LM_SHADOW_SL) != 0)
275       Ветка препроцессора — #if !PRECOMPUTED_IRRADIANCE_VOLUME_LIGHTING
277         Записывает в VolumetricLightmapBrickTextureUVs значение ComputeVolumetricLightmapBrickTextureUVs(WSHackToFloat(GetWorldPosition(MaterialParameters)))
280       Записывает в DirectionalLightShadowing значение GetVolumetricLightmapDirectionalLightShadowing(VolumetricLightmapBrickTextureUVs)
284       Возвращает half4(DirectionalLightShadowing, 1, 1, 1)
286       Ветка препроцессора — #else
288         Возвращает half4(1, 1, 1, 1)
```

<a id="sym-922910"></a>

## GetPrimaryPrecomputedShadowMask

Shaders/Private/LightmapCommon.ush, строка 294 · function

```
half4 GetPrimaryPrecomputedShadowMask(VTPageTableResult LightmapVTPageTableResult,FVertexFactoryInterpolantsVSToPS Interpolants,FMaterialPixelParameters MaterialParameters)
```

AST · строки 294–328

```
296 Ветка препроцессора — #if STATICLIGHTING_TEXTUREMASK && STATICLIGHTING_SIGNEDDISTANCEFIELD
298   Объявляет — LightmapUVType ShadowMapCoordinate;
299   Объявляет — uint LightmapDataIndex;
300   Вызывает GetShadowMapCoordinate(Interpolants, ShadowMapCoordinate, LightmapDataIndex)
303   Ветка препроцессора — #if LIGHTMAP_VT_ENABLED
304     Объявляет — half4 DistanceField = SampleLightmapVT(LightmapVTPageTableResult, 2u, LightmapDataIndex, LightmapResourceCluster.VTStaticShadowTexture, LightmapResourceCluster.StaticShadowTextureSampler);
305     Ветка препроцессора — #else
306       Объявляет — half4 DistanceField = Texture2DSample(LightmapResourceCluster.StaticShadowTexture, LightmapResourceCluster.StaticShadowTextureSampler, ShadowMapCoordinate);
308   Объявляет — float4 InvUniformPenumbraSizes = GetLightmapData(LightmapDataIndex).InvUniformPenumbraSizes;
309   Объявляет — float4 DistanceFieldBias = -.5f * InvUniformPenumbraSizes + .5f;
311   Объявляет — half4 ShadowFactor = saturate( DistanceField * InvUniformPenumbraSizes + DistanceFieldBias );
312   Возвращает GetLightmapData(LightmapDataIndex).StaticShadowMapMasks * ShadowFactor * ShadowFactor
313   Ветка препроцессора — #elif HQ_TEXTURE_LIGHTMAP || LQ_TEXTURE_LIGHTMAP
316     Возвращает 0.0f
317     Ветка препроцессора — #else
318       Ветка препроцессора — #if CACHED_POINT_INDIRECT_LIGHTING || CACHED_VOLUME_INDIRECT_LIGHTING
320         Если ((GetPrimitiveData(MaterialParameters).Flags & PRIMITIVE_SCENE_DATA_FLAG_USE_SINGLE_SAMPLE_SHADOW_SL) != 0 && ResolvedView.IndirectLightingCacheShowFlag > 0.0f)
322           Возвращает half4(IndirectLightingCache.DirectionalLightShadowing, 1, 1, 1)
327 Возвращает 1.0f
```

<a id="sym-922911"></a>

## GetLightmapDataFromUniformBuffer

Shaders/Private/LightmapData.ush, строка 26 · function

```
FLightmapSceneData GetLightmapDataFromUniformBuffer()
```

AST с фрагментами · строки 26–45

```
28 Объявляет — FLightmapSceneData LightmapData;
29 Записывает в LightmapData.StaticShadowMapMasks значение PrecomputedLightingBuffer.StaticShadowMapMasks
30 Записывает в LightmapData.InvUniformPenumbraSizes значение PrecomputedLightingBuffer.InvUniformPenumbraSizes
31 Записывает в LightmapData.LightMapCoordinateScaleBias значение PrecomputedLightingBuffer.LightMapCoordinateScaleBias
32 Записывает в LightmapData.ShadowMapCoordinateScaleBias значение PrecomputedLightingBuffer.ShadowMapCoordinateScaleBias
33 Записывает в LightmapData.LightMapScale[0] значение PrecomputedLightingBuffer.LightMapScale[0]
34 Записывает в LightmapData.LightMapScale[1] значение PrecomputedLightingBuffer.LightMapScale[1]
35 Записывает в LightmapData.LightMapAdd[0] значение PrecomputedLightingBuffer.LightMapAdd[0]
36 Записывает в LightmapData.LightMapAdd[1] значение PrecomputedLightingBuffer.LightMapAdd[1]
37 Записывает в LightmapData.LightmapVTPackedPageTableUniform[0] значение PrecomputedLightingBuffer.LightmapVTPackedPageTableUniform[0]
38 Записывает в LightmapData.LightmapVTPackedPageTableUniform[1] значение PrecomputedLightingBuffer.LightmapVTPackedPageTableUniform[1]
39 Объявляет — UNROLL for (uint i = 0u;
40 Операция — i < 5u
40 Фрагмент с неоднозначным синтаксисом — ++i)
42 Записывает в LightmapData.LightmapVTPackedUniform[i] значение PrecomputedLightingBuffer.LightmapVTPackedUniform[i]
44 Возвращает LightmapData
```

<a id="sym-922912"></a>

## LoadLightmapDataElement

Shaders/Private/LightmapData.ush, строка 56 · function

```
float4 LoadLightmapDataElement(uint Index)
```

AST · строки 56–65

```
58 Ветка препроцессора — #if USE_GLOBAL_GPU_LIGHTMAP_DATA
59   Вызывает checkStructuredBufferAccessSlow(GPUSceneLightmapData, Index)
60   Возвращает GPUSceneLightmapData[Index]
61   Ветка препроцессора — #else
62     Вызывает checkStructuredBufferAccessSlow(Scene.GPUScene.GPUSceneLightmapData, Index)
63     Возвращает Scene.GPUScene.GPUSceneLightmapData[Index]
```

<a id="sym-922913"></a>

## GetLightmapData

Shaders/Private/LightmapData.ush, строка 68 · function

```
FLightmapSceneData GetLightmapData(uint LightmapDataIndex)
```

AST с фрагментами · строки 68–92

```
70 Объявляет — FLightmapSceneData LightmapData;
74 Объявляет — uint LightmapDataBaseOffset = LightmapDataIndex * LIGHTMAP_SCENE_DATA_STRIDE;
75 Записывает в LightmapData.StaticShadowMapMasks значение LoadLightmapDataElement(LightmapDataBaseOffset + 0)
76 Записывает в LightmapData.InvUniformPenumbraSizes значение LoadLightmapDataElement(LightmapDataBaseOffset + 1)
77 Записывает в LightmapData.LightMapCoordinateScaleBias значение LoadLightmapDataElement(LightmapDataBaseOffset + 2)
78 Записывает в LightmapData.ShadowMapCoordinateScaleBias значение LoadLightmapDataElement(LightmapDataBaseOffset + 3)
79 Записывает в LightmapData.LightMapScale[0] значение LoadLightmapDataElement(LightmapDataBaseOffset + 4)
80 Записывает в LightmapData.LightMapScale[1] значение LoadLightmapDataElement(LightmapDataBaseOffset + 5)
81 Записывает в LightmapData.LightMapAdd[0] значение LoadLightmapDataElement(LightmapDataBaseOffset + 6)
82 Записывает в LightmapData.LightMapAdd[1] значение LoadLightmapDataElement(LightmapDataBaseOffset + 7)
83 Записывает в LightmapData.LightmapVTPackedPageTableUniform[0] значение asuint(LoadLightmapDataElement(LightmapDataBaseOffset + 8))
84 Записывает в LightmapData.LightmapVTPackedPageTableUniform[1] значение asuint(LoadLightmapDataElement(LightmapDataBaseOffset + 9))
85 Объявляет — UNROLL for (uint i = 0u;
86 Операция — i < 5u
86 Фрагмент с неоднозначным синтаксисом — ++i)
88 Записывает в LightmapData.LightmapVTPackedUniform[i] значение asuint(LoadLightmapDataElement(LightmapDataBaseOffset + 10 + i))
91 Возвращает LightmapData
```

<a id="sym-922914"></a>

## GetLightmapData

Shaders/Private/LightmapData.ush, строка 94 · function

```
FLightmapSceneData GetLightmapData(uint LightmapDataIndex,uint DrawInstanceId)
```

AST · строки 94–108

```
96 Ветка препроцессора — #if SHADER_USES_PRIMITIVE_UBO
97   Ветка препроцессора — #if USE_INSTANCE_CULLING
98     Возвращает GetLightmapDataFromUniformBuffer()
99     Ветка препроцессора — #else
100       Объявляет — FLightmapSceneData LightmapData = (FLightmapSceneData)0;
101       Записывает в LightmapData.LightMapCoordinateScaleBias значение LoadPrimitiveDataElementUBO(DrawInstanceId, 0u)
102       Записывает в LightmapData.ShadowMapCoordinateScaleBias значение LoadPrimitiveDataElementUBO(DrawInstanceId, 1u)
103       Возвращает LightmapData
105   Ветка препроцессора — #else
106     Возвращает GetLightmapData(LightmapDataIndex)
```

<a id="sym-922915"></a>

## GetLightmapData

Shaders/Private/LightmapData.ush, строка 113 · function

```
FLightmapSceneData GetLightmapData(uint LightmapDataIndex)
```

Возвращает результат GetLightmapDataFromUniformBuffer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает GetLightmapDataFromUniformBuffer()
```

<a id="sym-922916"></a>

## GetLocalFogVolumeGPUInstanceData

Shaders/Private/LocalFogVolumes/LocalFogVolumeCommon.ush, строка 85 · function

```
FLocalFogVolumeGPUInstanceData GetLocalFogVolumeGPUInstanceData(uint Index)
```

AST · строки 85–136

```
87 Объявляет — FLocalFogVolumeGPUInstanceData Data;
88 Объявляет — uint Offset = Index * 3;
90 Объявляет — float4 Data0 = LFVInsts[Offset + 0];
91 Объявляет — float4 Data1 = LFVInsts[Offset + 1];
92 Объявляет — float4 Data2 = LFVInsts[Offset + 2];
96 Записывает в Data.TranslatedWorlPos значение Data0.xyz
97 Записывает в Data.UniformScale значение Data0.w
98 Записывает в Data.UniformScaleInv значение 1.0f / Data.UniformScale
101 Объявляет — float3 XVec;
102 Объявляет — float3 YVec;
103 Записывает в XVec.xy значение UnpackFloat2FromUInt(asuint(Data1.x))
104 Объявляет — float2 Temp = UnpackFloat2FromUInt(asuint(Data1.y));
105 Записывает в XVec.z значение Temp.x
106 Записывает в YVec.x значение Temp.y
107 Записывает в YVec.yz значение UnpackFloat2FromUInt(asuint(Data1.z))
109 Объявляет — float3 ZVec = cross(XVec, YVec);
111 Записывает в Data.PreTranslatedInvTransform значение float3x3(float3(XVec * Data.UniformScaleInv), float3(YVec * Data.UniformScaleInv), float3(ZVec * Data.UniformScaleInv))
112 Записывает в Data.StartDistance значение Data1.w
115 Объявляет — float3 Data2X = UnpackR11G11B10F(asuint(Data2.x));
116 Записывает в Data.RadialFogExtinction значение Data2X.x
117 Записывает в Data.HeightFogExtinction значение Data2X.y
118 Записывает в Data.HeightFogFalloff значение Data2X.z
120 Объявляет — uint PackEmissiveData = asuint(Data2.y);
121 Если (PackEmissiveData > 0)
123   Записывает в Data.Emissive значение UnpackR11G11B10F(PackEmissiveData)
125 Иначе
127   Записывает в Data.Emissive значение 0.0f.xxx
130 Объявляет — float4 Data2Z = UnpackRGBA8(asuint(Data2.z));
131 Записывает в Data.Albedo значение Data2Z.rgb
132 Записывает в Data.PhaseG значение Data2Z.a
133 Записывает в Data.HeightFogOffset значение Data2.w
135 Возвращает Data
```

<a id="sym-922917"></a>

## LFVUnpackTile

Shaders/Private/LocalFogVolumes/LocalFogVolumeCommon.ush, строка 143 · function

```
uint2 LFVUnpackTile(uint In)
```

Возвращает результат uint2 с аргументами In & 0xFFFF, In >> 16. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает uint2(In & 0xFFFF, In >> 16)
```

<a id="sym-922918"></a>

## LFVPackTile

Shaders/Private/LocalFogVolumes/LocalFogVolumeCommon.ush, строка 148 · function

```
uint LFVPackTile(uint2 TileCoord)
```

AST · строки 148–155

```
150 Ветка препроцессора — #if COMPILER_SUPPORTS_PACK_INTRINSICS
151   Возвращает PackUInt2ToUInt(TileCoord.x, TileCoord.y)
152   Ветка препроцессора — #else
153     Возвращает TileCoord.x | (TileCoord.y << 16)
```

<a id="sym-922919"></a>

## LocalFogVolumeEvaluateAnalyticalIntegral

Shaders/Private/LocalFogVolumes/LocalFogVolumeCommon.ush, строка 168 · function

```
FFogData LocalFogVolumeEvaluateAnalyticalIntegral(FLocalFogVolumeGPUInstanceData FogInstance,float3 RayStartU,float3 RayDirU,float RayLengthU)
```

AST · строки 168–293

```
170 Объявляет — FFogData FogData;
172 Объявляет — float RadialOpticalDepth = 0.0f;
173 Объявляет — float HeightOpticalDepth = 0.0f;
175 Если (FogInstance.RadialFogExtinction > 0.0f)
181   Объявляет — float3 SphereCenter = 0.0f;
182   Объявляет — float3 VolumeCenterToRayO = (RayStartU - SphereCenter);
184   Объявляет — float b = dot(RayDirU, VolumeCenterToRayO);
185   Объявляет — float c = dot(VolumeCenterToRayO, VolumeCenterToRayO) - 1.0f;
186   Объявляет — float h = b * b - c;
188   Если (h >= 0.0)
190     Записывает в h значение sqrt(h)
191     Объявляет — float Length0 = -b - h;
192     Объявляет — float Length1 = -b + h;
194     Записывает в Length0 значение max(Length0, 0.0)
195     Записывает в Length1 значение max(Length1, 0.0)
196     Записывает в Length1 значение min(Length1, RayLengthU)
199     Объявляет — const float Length0Sqr = Length0 * Length0;
200     Объявляет — const float Length1Sqr = Length1 * Length1;
201     Объявляет — float Integral0 = -(c * Length0 + b * Length0Sqr + Length0Sqr * Length0 / 3.0f);
202     Объявляет — float Integral1 = -(c * Length1 + b * Length1Sqr + Length1Sqr * Length1 / 3.0f);
203     Записывает в RadialOpticalDepth значение max(0.0, FogInstance.RadialFogExtinction * (Integral1 - Integral0) * (3.0f / 4.0f))
207 Если (FogInstance.HeightFogExtinction > 0.0f)
213   Объявляет — float StartHeight = RayStartU.z - FogInstance.HeightFogOffset;
216   Объявляет — const float SafeDirThreshold = 0.0001;
217   Объявляет — const float SignRayDirUZ = RayDirU.z >= 0.0f ? 1.0f : -1.0f;
218   Объявляет — const float SafeRayDirUZ = (abs(RayDirU.z) < SafeDirThreshold) ? SafeDirThreshold * SignRayDirUZ : RayDirU.z;
220   Ветка препроцессора — #if 0
222     Записывает в HeightOpticalDepth значение (FogInstance.HeightFogExtinction / FogInstance.HeightFogFalloff) * exp(-StartHeight * FogInstance.HeightFogFalloff) * (1.0 - exp(-SafeRayDirUZ * RayLengthU * FogInstance.HeightFogFalloff)) / SafeRayDirUZ
223     Ветка препроцессора — #elif 1
228       Объявляет — float Factor0 = StartHeight * FogInstance.HeightFogFalloff;
229       Объявляет — float Factor1 = SafeRayDirUZ * RayLengthU * FogInstance.HeightFogFalloff;
230       Записывает в Factor0 значение max(-80.0f, Factor0)
232       Обновляет HeightOpticalDepth операцией += с (FogInstance.HeightFogExtinction / (FogInstance.HeightFogFalloff * SafeRayDirUZ)) * (exp(-Factor0) - exp(-(Factor0 + Factor1)))
267 Ветка препроцессора — #if 1
271   Объявляет — float TR = exp(-RadialOpticalDepth);
272   Объявляет — float TH = exp(-HeightOpticalDepth);
273   Объявляет — float T = 1 - (1 - TR) * (1 - TH);
274   Объявляет — float OpticalDepth = -log(T);
277   Объявляет — float Transmittance = exp(-OpticalDepth * FogInstance.UniformScale * CENTIMETER_TO_METER);
278   Ветка препроцессора — #else
280     Объявляет — const float CommonFactor = FogInstance.UniformScale * CENTIMETER_TO_METER;
281     Объявляет — float TR = exp(-RadialOpticalDepth);
282     Объявляет — float TH = exp(-HeightOpticalDepth);
283     Объявляет — float Transmittance = 1 - (1 - TR) * (1 - TH);
287 Записывает в FogData.Coverage значение (1.0 - Transmittance)
290 Записывает в FogData.IntegratedLuminanceFactor значение FogData.Coverage
292 Возвращает FogData
```

<a id="sym-922920"></a>

## LocalFogVolumeEvaluateInScattering

Shaders/Private/LocalFogVolumes/LocalFogVolumeCommon.ush, строка 300 · function

```
float3 LocalFogVolumeEvaluateInScattering(in FLocalFogVolumeGPUInstanceData FogInstance,in FFogData FogData,in float3 RayDirWorld)
```

AST · строки 300–327

```
302 Объявляет — half3 InScattering = 0.0f;
307 Обновляет InScattering операцией += с LFVDirectionalLightColor * HenyeyGreensteinPhase(-FogInstance.PhaseG, dot(RayDirWorld, LFVDirectionalLightDirection))
310 Если (View.SkyLightVolumetricScatteringIntensity > 0)
312   Объявляет — float3 SkyLighting = View.SkyLightColor.rgb * GetSkySHDiffuseSimple(RayDirWorld * -FogInstance.PhaseG);
314   Объявляет — const float SkyVisibility = 1.0f;
315   Обновляет InScattering операцией += с (SkyVisibility * View.SkyLightVolumetricScatteringIntensity) * SkyLighting
319 Обновляет InScattering операцией *= с FogInstance.Albedo
323 Обновляет InScattering операцией += с FogInstance.Emissive
326 Возвращает InScattering * FogData.IntegratedLuminanceFactor
```

<a id="sym-922921"></a>

## GetLFVInstanceContribution

Shaders/Private/LocalFogVolumes/LocalFogVolumeCommon.ush, строка 335 · function

```
float4 GetLFVInstanceContribution(in uint InstanceIndex,in float3 CamRayTranslatedWorldOrigin,in float3 CamRayTranslatedWorldDir,in float3 DepthBufferTranslatedWorldPos,in bool bPlatformSupportsVolumetricFogOntranslucent)
```

AST · строки 335–389

```
342 Объявляет — FLocalFogVolumeGPUInstanceData FogInstance = GetLocalFogVolumeGPUInstanceData(InstanceIndex);
344 Объявляет — float3 LuminanceColor = float3(0.0f, 0.0f, 0.0f);
345 Объявляет — float Transmittance = 1.0f;
348 Объявляет — float3 DepthBufferPosU = mul(DepthBufferTranslatedWorldPos - FogInstance.TranslatedWorlPos, FogInstance.PreTranslatedInvTransform);
349 Объявляет — float3 RayPosU = mul(CamRayTranslatedWorldOrigin - FogInstance.TranslatedWorlPos, FogInstance.PreTranslatedInvTransform);
350 Объявляет — float3 RayDirU = mul(CamRayTranslatedWorldDir, FogInstance.PreTranslatedInvTransform);
351 Записывает в RayDirU.xyz значение normalize(RayDirU)
353 Объявляет — float2 TsU = RayIntersectSphere(RayPosU, RayDirU, float4(0.0, 0.0, 0.0, 1.0));
356 Объявляет — const float LFVStartDistance = max(LFVGlobalStartDistance, FogInstance.StartDistance);
357 Записывает в TsU значение max(LFVStartDistance * FogInstance.UniformScaleInv, TsU)
360 Объявляет — float3 ViewToDepthVector = DepthBufferPosU - RayPosU;
361 Объявляет — float ViewToDepthVectorSqrLength = dot(ViewToDepthVector, ViewToDepthVector);
362 Объявляет — float LengthDepthBufferU = sqrt(ViewToDepthVectorSqrLength);
363 Записывает в TsU значение min(TsU, LengthDepthBufferU)
365 Если (any(TsU > 0.0))
368   Если (LFVRenderInVolumetricFog && bPlatformSupportsVolumetricFogOntranslucent)
371     Объявляет — float CosAngle = dot(CamRayTranslatedWorldDir, View.ViewForward);
372     Объявляет — float InvCosAngle = (CosAngle > 0.0001) ? rcp(CosAngle) : 0;
373     Объявляет — float ExcludeDistance = View.VolumetricFogMaxDistance * InvCosAngle * FogInstance.UniformScaleInv;
374     Записывает в TsU значение max(TsU, ExcludeDistance)
377   Объявляет — float RayTracedLengthU = max(0.0, abs(TsU.y - TsU.x));
379   Если (RayTracedLengthU > 0.0)
381     Объявляет — FFogData FogData = LocalFogVolumeEvaluateAnalyticalIntegral(FogInstance, RayPosU + RayDirU * TsU.x, RayDirU, RayTracedLengthU);
383     Записывает в LuminanceColor значение LocalFogVolumeEvaluateInScattering(FogInstance, FogData, CamRayTranslatedWorldDir)
384     Записывает в Transmittance значение 1.0 - FogData.Coverage
388 Возвращает float4(LuminanceColor, Transmittance)
```

<a id="sym-922922"></a>

## GetLFVContribution

Shaders/Private/LocalFogVolumes/LocalFogVolumeCommon.ush, строка 395 · function

```
float4 GetLFVContribution(in ViewState ResolvedView,in uint2 TilePos,in float3 DepthBufferTranslatedWorldPos,in bool bPlatformSupportsVolumetricFogOntranslucent,inout uint OutLFVCount)
```

AST · строки 395–425

```
402 Объявляет — const float3 CamRayTranslatedWorldOrigin= ResolvedView.TranslatedWorldCameraOrigin;
403 Объявляет — const float3 CamRayWorldDir = normalize(DepthBufferTranslatedWorldPos - CamRayTranslatedWorldOrigin);
405 Записывает в OutLFVCount значение LFVTileDataTex[uint3(TilePos, 0)]
407 Объявляет — float3 LFVLuminanceColor = 0.0;
408 Объявляет — float LFVTransmittance = 1.0;
409 Цикл — for (int LFVIndex = 0; LFVIndex < OutLFVCount; ++LFVIndex)
411   Объявляет — uint InstanceIndex = LFVTileDataTex[uint3(TilePos, 1 + LFVIndex)];
413   Объявляет — float4 InstanceContribution = GetLFVInstanceContribution( InstanceIndex, CamRayTranslatedWorldOrigin, CamRayWorldDir, DepthBufferTranslatedWorldPos, bPlatformSupportsVolumetricFogOntranslucent);
420   Записывает в LFVLuminanceColor значение LFVLuminanceColor * InstanceContribution.a + InstanceContribution.rgb
421   Записывает в LFVTransmittance значение LFVTransmittance * InstanceContribution.a
424 Возвращает float4(LFVLuminanceColor, LFVTransmittance)
```

<a id="sym-922923"></a>

## GetLFVContribution

Shaders/Private/LocalFogVolumes/LocalFogVolumeCommon.ush, строка 427 · function

```
float4 GetLFVContribution(in ViewState ResolvedView,in uint2 TilePos,in float3 TranslatedWorldPosition,in bool bPlatformSupportsVolumetricFogOntranslucent=true)
```

AST · строки 427–435

```
433 Объявляет — uint OutLFVCount = 0;
434 Возвращает GetLFVContribution(ResolvedView, TilePos, TranslatedWorldPosition, bPlatformSupportsVolumetricFogOntranslucent, OutLFVCount)
```

<a id="sym-922924"></a>

## VertexFactoryGetVertexFetchParameter

Shaders/Private/LocalVertexFactory.ush, строка 39 · function

```
int VertexFactoryGetVertexFetchParameter(int ParameterIndex)
```

Возвращает результат индексирования LocalVF.VertexFetch_Parameters значением ParameterIndex. Проверка допустимости индекса внутри оператора [] зависит от типа LocalVF.VertexFetch_Parameters.

AST · строки 39–42

```
41 Возвращает LocalVF.VertexFetch_Parameters[ParameterIndex]
```

<a id="sym-922925"></a>

## FVertexFactoryInput::VF_MOBILE_MULTI_VIEW_DECLARE_INPUT_BLOCK

Shaders/Private/LocalVertexFactory.ush, строка 118 · prototype

```
VF_INSTANCED_STEREO_DECLARE_INPUT_BLOCK () FVertexFactoryInput::VF_MOBILE_MULTI_VIEW_DECLARE_INPUT_BLOCK()
```

[Одноимённые определения макроса](macros.md#macro-2017)

<a id="sym-922926"></a>

## IsGPUSkinPassThrough

Shaders/Private/LocalVertexFactory.ush, строка 131 · function

```
bool IsGPUSkinPassThrough()
```

AST · строки 131–138

```
133 Ветка препроцессора — #if SUPPORT_GPUSKIN_PASSTHROUGH
134   Возвращает LocalVF.bIsGPUSkinPassThrough
135   Ветка препроцессора — #else
136     Возвращает false
```

<a id="sym-922927"></a>

## GetNumRayTracingDynamicMeshVerticesIndirect

Shaders/Private/LocalVertexFactory.ush, строка 141 · function

```
uint GetNumRayTracingDynamicMeshVerticesIndirect()
```

AST · строки 141–144

```
143 Возвращает 0
```

<a id="sym-922928"></a>

## LoadVertexFactoryInputForHGS

Shaders/Private/LocalVertexFactory.ush, строка 149 · function

```
FVertexFactoryInput LoadVertexFactoryInputForHGS(uint TriangleIndex,int VertexIndex)
```

AST · строки 149–170

```
151 Объявляет — FVertexFactoryInput Input = (FVertexFactoryInput)0;
153 Объявляет — FTriangleBaseAttributes Tri = LoadTriangleBaseAttributes(TriangleIndex);
155 Записывает в Input.VertexId значение Tri.Indices[VertexIndex]
156 Записывает в Input.Position значение float4(Tri.LocalPositions[VertexIndex], 1.0f)
157 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
158   Объявляет — const uint GPUSceneInstanceId = GetInstanceUserData();
159   Объявляет — const FInstanceSceneData InstanceSceneData = GetInstanceSceneData(GPUSceneInstanceId);
160   Вызывает VF_GPUSCENE_SET_INPUT_FOR_RT(Input, GPUSceneInstanceId, InstanceSceneData.RelativeId)
162   Ветка препроцессора — #if USE_INSTANCING
163     Записывает в Input.InstanceId значение InstanceSceneData.RelativeId
165   Ветка препроцессора — #else
166     Операция — #error "HGS requires GPU Scene support"
169 Возвращает Input
```

<a id="sym-922929"></a>

## LoadVertexFactoryInputForDynamicUpdate

Shaders/Private/LocalVertexFactory.ush, строка 176 · function

```
FVertexFactoryInput LoadVertexFactoryInputForDynamicUpdate(uint TriangleIndex,int VertexIndex,uint PrimitiveId,uint DrawInstanceId)
```

AST · строки 176–209

```
178 Объявляет — FVertexFactoryInput Input = (FVertexFactoryInput)0;
180 Если (IsGPUSkinPassThrough())
186   Записывает в Input.VertexId значение TriangleIndex * 3 + VertexIndex
187   Объявляет — uint VertexOffset = LocalVF.VertexFetch_Parameters[VF_VertexOffset] + Input.VertexId;
188   Записывает в Input.Position.x значение GPUSkinPassThroughVFLooseParameters.PositionBuffer[VertexOffset * 3 + 0]
189   Записывает в Input.Position.y значение GPUSkinPassThroughVFLooseParameters.PositionBuffer[VertexOffset * 3 + 1]
190   Записывает в Input.Position.z значение GPUSkinPassThroughVFLooseParameters.PositionBuffer[VertexOffset * 3 + 2]
192 Иначе
194   Записывает в Input.VertexId значение TriangleIndex * 3 + VertexIndex
195   Объявляет — uint VertexOffset = LocalVF.VertexFetch_Parameters[VF_VertexOffset] + Input.VertexId * 3;
196   Записывает в Input.Position.x значение LocalVF.VertexFetch_PositionBuffer[VertexOffset + 0]
197   Записывает в Input.Position.y значение LocalVF.VertexFetch_PositionBuffer[VertexOffset + 1]
198   Записывает в Input.Position.z значение LocalVF.VertexFetch_PositionBuffer[VertexOffset + 2]
201 Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveData(PrimitiveId);
202 Вызывает VF_GPUSCENE_SET_INPUT_FOR_RT(Input, PrimitiveData.InstanceSceneDataOffset + DrawInstanceId, DrawInstanceId)
204 Ветка препроцессора — #if USE_SPLINEDEFORM
205   Записывает в Input.Position.w значение 1.0
208 Возвращает Input
```

<a id="sym-922930"></a>

## FPositionOnlyVertexFactoryInput::VF_MOBILE_MULTI_VIEW_DECLARE_INPUT_BLOCK

Shaders/Private/LocalVertexFactory.ush, строка 237 · prototype

```
VF_INSTANCED_STEREO_DECLARE_INPUT_BLOCK () FPositionOnlyVertexFactoryInput::VF_MOBILE_MULTI_VIEW_DECLARE_INPUT_BLOCK()
```

[Одноимённые определения макроса](macros.md#macro-2017)

<a id="sym-922931"></a>

## FPositionAndNormalOnlyVertexFactoryInput::VF_MOBILE_MULTI_VIEW_DECLARE_INPUT_BLOCK

Shaders/Private/LocalVertexFactory.ush, строка 269 · prototype

```
VF_INSTANCED_STEREO_DECLARE_INPUT_BLOCK () FPositionAndNormalOnlyVertexFactoryInput::VF_MOBILE_MULTI_VIEW_DECLARE_INPUT_BLOCK()
```

[Одноимённые определения макроса](macros.md#macro-2017)

<a id="sym-922932"></a>

## GetPrimitiveData

Shaders/Private/LocalVertexFactory.ush, строка 332 · function

```
FPrimitiveSceneData GetPrimitiveData(FVertexFactoryIntermediatesCommon Intermediates)
```

AST · строки 332–335

```
334 Возвращает Intermediates.SceneData.Primitive
```

<a id="sym-922933"></a>

## GetPrimitiveData

Shaders/Private/LocalVertexFactory.ush, строка 337 · function

```
FPrimitiveSceneData GetPrimitiveData(FVertexFactoryIntermediates Intermediates)
```

Возвращает результат GetPrimitiveData с аргументами Intermediates.Common. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–340

```
339 Возвращает GetPrimitiveData(Intermediates.Common)
```

<a id="sym-922934"></a>

## GetInstanceData

Shaders/Private/LocalVertexFactory.ush, строка 342 · function

```
FInstanceSceneData GetInstanceData(FVertexFactoryIntermediatesCommon Intermediates)
```

AST · строки 342–345

```
344 Возвращает Intermediates.SceneData.InstanceData
```

<a id="sym-922935"></a>

## GetInstanceData

Shaders/Private/LocalVertexFactory.ush, строка 347 · function

```
FInstanceSceneData GetInstanceData(FVertexFactoryIntermediates Intermediates)
```

Возвращает результат GetInstanceData с аргументами Intermediates.Common. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–350

```
349 Возвращает GetInstanceData(Intermediates.Common)
```

<a id="sym-922936"></a>

## GetSplineMeshParams

Shaders/Private/LocalVertexFactory.ush, строка 356 · function

```
FSplineMeshShaderParams GetSplineMeshParams(FInstanceSceneData InstanceData)
```

Возвращает результат SplineMeshLoadParamsFromInstancePayload с аргументами InstanceData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает SplineMeshLoadParamsFromInstancePayload(InstanceData)
```

<a id="sym-922937"></a>

## GetSplineMeshParams

Shaders/Private/LocalVertexFactory.ush, строка 364 · function

```
FSplineMeshShaderParams GetSplineMeshParams(FInstanceSceneData InstanceData)
```

Возвращает результат UnpackSplineMeshParams с аргументами SplineMeshVFPrimitiveShaderParameters.SplineParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 364–367

```
366 Возвращает UnpackSplineMeshParams(SplineMeshVFPrimitiveShaderParameters.SplineParams)
```

<a id="sym-922938"></a>

## MakeInstanceInput

Shaders/Private/LocalVertexFactory.ush, строка 373 · function

```
FVertexFactoryInstanceInput MakeInstanceInput(float4 Transform1,float4 Transform2,float4 Transform3,float4 Origin)
```

AST · строки 373–382

```
375 Объявляет — FVertexFactoryInstanceInput Result;
376 Записывает в Result.Transform1 значение Transform1
377 Записывает в Result.Transform2 значение Transform2
378 Записывает в Result.Transform3 значение Transform3
379 Записывает в Result.Origin значение Origin
381 Возвращает Result
```

<a id="sym-922939"></a>

## InitInstanceInput

Shaders/Private/LocalVertexFactory.ush, строка 384 · function

```
FVertexFactoryInstanceInput InitInstanceInput()
```

AST · строки 384–392

```
386 Возвращает MakeInstanceInput( float4(1, 0, 0, 0), float4(0, 1, 0, 0), float4(0, 0, 1, 0), float4(0, 0, 0, 0) )
```

<a id="sym-922940"></a>

## ManualFetchInstanceInput

Shaders/Private/LocalVertexFactory.ush, строка 398 · function

```
FVertexFactoryInstanceInput ManualFetchInstanceInput(uint InstanceId)
```

AST · строки 398–407

```
400 Объявляет — FVertexFactoryInstanceInput Result = (FVertexFactoryInstanceInput)0;
401 Записывает в Result.Transform1 значение InstanceVF.VertexFetch_InstanceTransformBuffer[3 * (InstanceId + InstanceOffset) + 0]
402 Записывает в Result.Transform2 значение InstanceVF.VertexFetch_InstanceTransformBuffer[3 * (InstanceId + InstanceOffset) + 1]
403 Записывает в Result.Transform3 значение InstanceVF.VertexFetch_InstanceTransformBuffer[3 * (InstanceId + InstanceOffset) + 2]
404 Записывает в Result.Origin значение InstanceVF.VertexFetch_InstanceOriginBuffer[(InstanceId + InstanceOffset)]
406 Возвращает Result
```

<a id="sym-922941"></a>

## GetInstanceTransform

Shaders/Private/LocalVertexFactory.ush, строка 421 · function

```
float4x4 GetInstanceTransform(FVertexFactoryInstanceInput InstanceInput)
```

AST · строки 421–429

```
423 Возвращает float4x4( float4(InstanceInput.Transform1.xyz, 0.0f), float4(InstanceInput.Transform2.xyz, 0.0f), float4(InstanceInput.Transform3.xyz, 0.0f), float4(InstanceInput.Origin.xyz, 1.0f) )
```

<a id="sym-922942"></a>

## GetInstanceTransform

Shaders/Private/LocalVertexFactory.ush, строка 431 · function

```
float4x4 GetInstanceTransform(FVertexFactoryIntermediatesCommon Intermediates)
```

Возвращает результат GetInstanceTransform с аргументами Intermediates.InstanceInput. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 431–434

```
433 Возвращает GetInstanceTransform(Intermediates.InstanceInput)
```

<a id="sym-922943"></a>

## GetInstanceTransform

Shaders/Private/LocalVertexFactory.ush, строка 436 · function

```
float4x4 GetInstanceTransform(FVertexFactoryIntermediates Intermediates)
```

Возвращает результат GetInstanceTransform с аргументами Intermediates.Common. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–439

```
438 Возвращает GetInstanceTransform(Intermediates.Common)
```

<a id="sym-922944"></a>

## GetInstancePrevTransform

Shaders/Private/LocalVertexFactory.ush, строка 441 · function

```
float4x4 GetInstancePrevTransform(FVertexFactoryIntermediates Intermediates)
```

Возвращает результат GetInstanceTransform с аргументами Intermediates. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 441–445

```
444 Возвращает GetInstanceTransform(Intermediates)
```

<a id="sym-922945"></a>

## GetInstanceTransform

Shaders/Private/LocalVertexFactory.ush, строка 447 · function

```
float4x4 GetInstanceTransform(FPositionOnlyVertexFactoryInput Input)
```

AST · строки 447–450

```
449 Возвращает GetInstanceTransform(LOCALVF_GET_INSTANCE_INPUT(Input))
```

<a id="sym-922946"></a>

## GetInstanceTransform

Shaders/Private/LocalVertexFactory.ush, строка 452 · function

```
float4x4 GetInstanceTransform(FPositionAndNormalOnlyVertexFactoryInput Input)
```

AST · строки 452–455

```
454 Возвращает GetInstanceTransform(LOCALVF_GET_INSTANCE_INPUT(Input))
```

<a id="sym-922947"></a>

## GetInstanceToLocal3x3

Shaders/Private/LocalVertexFactory.ush, строка 457 · function

```
half3x3 GetInstanceToLocal3x3(FVertexFactoryIntermediates Intermediates)
```

AST · строки 457–460

```
459 Возвращает (half3x3)GetInstanceTransform(Intermediates)
```

<a id="sym-922948"></a>

## GetInstanceShadowMapBias

Shaders/Private/LocalVertexFactory.ush, строка 462 · function

```
float2 GetInstanceShadowMapBias(FVertexFactoryIntermediates Intermediates)
```

AST · строки 462–465

```
464 Возвращает Intermediates.InstanceLightMapAndShadowMapUVBias.zw
```

<a id="sym-922949"></a>

## GetInstanceLightMapBias

Shaders/Private/LocalVertexFactory.ush, строка 467 · function

```
float2 GetInstanceLightMapBias(FVertexFactoryIntermediates Intermediates)
```

AST · строки 467–470

```
469 Возвращает Intermediates.InstanceLightMapAndShadowMapUVBias.xy
```

<a id="sym-922950"></a>

## GetInstanceSelected

Shaders/Private/LocalVertexFactory.ush, строка 472 · function

```
float GetInstanceSelected(FVertexFactoryIntermediates Intermediates)
```

AST · строки 472–475

```
474 Возвращает trunc(Intermediates.Common.InstanceInput.Transform1.w * (1.0 / 256.0))
```

<a id="sym-922951"></a>

## GetInstanceRandom

Shaders/Private/LocalVertexFactory.ush, строка 477 · function

```
float GetInstanceRandom(FVertexFactoryIntermediates Intermediates)
```

AST · строки 477–480

```
479 Возвращает Intermediates.Common.InstanceInput.Origin.w
```

<a id="sym-922952"></a>

## GetInstanceOrigin

Shaders/Private/LocalVertexFactory.ush, строка 482 · function

```
float3 GetInstanceOrigin(FVertexFactoryIntermediates Intermediates)
```

AST · строки 482–486

```
484 Объявляет — float3 Offset = mul(InstancingOffset.xyz, GetInstanceToLocal3x3(Intermediates));
485 Возвращает Intermediates.Common.InstanceInput.Origin.xyz + Offset
```

<a id="sym-922953"></a>

## GetMaterialPixelParameters

Shaders/Private/LocalVertexFactory.ush, строка 496 · function

```
FMaterialPixelParameters GetMaterialPixelParameters(FVertexFactoryInterpolantsVSToPS Interpolants,float4 SvPosition)
```

AST с фрагментами · строки 496–598

```
499 Объявляет — FMaterialPixelParameters Result = MakeInitializedMaterialPixelParameters();
501 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
502   Объявляет — UNROLL for( int CoordinateIndex = 0;
503   Операция — CoordinateIndex < NUM_TEX_COORD_INTERPOLATORS
503   Фрагмент с неоднозначным синтаксисом — CoordinateIndex++ )
505   Записывает в Result.TexCoords[CoordinateIndex] значение GetUV(Interpolants, CoordinateIndex)
509 Ветка препроцессора — #if USE_PARTICLE_SUBUVS
511   Записывает в Result.Particle.SubUVCoords[0] значение GetUV(Interpolants, 0)
512   Записывает в Result.Particle.SubUVCoords[1] значение GetUV(Interpolants, 0)
515 Объявляет — half3 TangentToWorld0 = GetTangentToWorld0(Interpolants).xyz;
516 Объявляет — half4 TangentToWorld2 = GetTangentToWorld2(Interpolants);
517 Записывает в Result.UnMirrored значение TangentToWorld2.w
519 Записывает в Result.VertexColor значение GetColor(Interpolants)
521 Ветка препроцессора — #if USE_INSTANCING || USE_INSTANCE_CULLING
522   Ветка препроцессора — #if NEEDS_PER_INSTANCE_PARAMS
523     Записывает в Result.PerInstanceParams значение Interpolants.PerInstanceParams
524     Ветка препроцессора — #else
525       Записывает в Result.PerInstanceParams значение float4(1, 1, 0, 0)
529 Записывает в Result.TangentToWorld значение AssembleTangentToWorld( TangentToWorld0, TangentToWorld2 )
530 Ветка препроцессора — #if USE_WORLDVERTEXNORMAL_CENTER_INTERPOLATION
531   Записывает в Result.WorldVertexNormal_Center значение Interpolants.TangentToWorld2_Center.xyz
534 Ветка препроцессора — #if LIGHTMAP_UV_ACCESS
535   Ветка препроцессора — #if NEEDS_LIGHTMAP_COORDINATE
536     Ветка препроцессора — #if (ES3_1_PROFILE)
538       Записывает в Result.LightmapUVs значение float2(0, 0)
539       Ветка препроцессора — #else
540         Записывает в Result.LightmapUVs значение Interpolants.LightMapCoordinate.xy
545 Записывает в Result.TwoSidedSign значение 1
547 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
548   Объявляет — FInstanceSceneData InstanceData = GetInstanceSceneData(Interpolants.InstanceId);
549   Записывает в Result.PrimitiveId значение InstanceData.PrimitiveId
551   Ветка препроцессора — #if USES_PER_INSTANCE_CUSTOM_DATA
552     Записывает в Result.CustomDataOffset значение InstanceData.CustomDataOffset
553     Записывает в Result.CustomDataCount значение InstanceData.CustomDataCount
555   Записывает в Result.PerInstanceRandom значение InstanceData.RandomID
556   Ветка препроцессора — #else
557     Записывает в Result.PrimitiveId значение 0
560 Ветка препроцессора — #if LOCAL_VF_INTERPOLATE_CUSTOM_DATA_OFFSET
561   Записывает в Result.CustomDataOffset значение Interpolants.CustomDataOffset
562   Записывает в Result.CustomDataCount значение Interpolants.CustomDataCount
565 Ветка препроцессора — #if LOCAL_VF_INTERPOLATE_PER_INSTANCE_RANDOM
566   Записывает в Result.PerInstanceRandom значение Interpolants.PerInstanceRandom
569 Ветка препроцессора — #if LOCAL_VF_INTERPOLATE_INSTANCE_TRANSFORMS
570   Ветка препроцессора — #if HAS_INSTANCE_LOCAL_TO_WORLD_PS
571     Записывает в Result.InstanceLocalToWorld значение GetInstanceLocalToWorld(Interpolants)
573   Ветка препроцессора — #if HAS_INSTANCE_WORLD_TO_LOCAL_PS
574     Записывает в Result.InstanceWorldToLocal значение GetInstanceWorldToLocal(Interpolants)
576   Ветка препроцессора — #else
577     Ветка препроцессора — #if HAS_INSTANCE_LOCAL_TO_WORLD_PS
578       Записывает в Result.InstanceLocalToWorld значение InstanceData.LocalToWorld
580     Ветка препроцессора — #if HAS_INSTANCE_WORLD_TO_LOCAL_PS
581       Записывает в Result.InstanceWorldToLocal значение InstanceData.WorldToLocal
585 Ветка препроцессора — #if NEEDS_PARTICLE_LOCAL_TO_WORLD || NEEDS_PARTICLE_WORLD_TO_LOCAL
586   Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveData(Result.PrimitiveId);
589 Ветка препроцессора — #if NEEDS_PARTICLE_LOCAL_TO_WORLD
590   Записывает в Result.Particle.ParticleToWorld значение PrimitiveData.LocalToWorld
593 Ветка препроцессора — #if NEEDS_PARTICLE_WORLD_TO_LOCAL
594   Записывает в Result.Particle.WorldToParticle значение PrimitiveData.WorldToLocal
597 Возвращает Result
```

<a id="sym-922954"></a>

## CalcTangentToWorldNoScale

Shaders/Private/LocalVertexFactory.ush, строка 600 · function

```
half3x3 CalcTangentToWorldNoScale(FVertexFactoryIntermediates Intermediates,half3x3 TangentToLocal)
```

AST · строки 600–608

```
602 Объявляет — half3x3 LocalToWorld = DFToFloat3x3(GetInstanceData(Intermediates).LocalToWorld);
603 Объявляет — half3 InvScale = GetInstanceData(Intermediates).InvNonUniformScale;
604 Обновляет LocalToWorld[0] операцией *= с InvScale.x
605 Обновляет LocalToWorld[1] операцией *= с InvScale.y
606 Обновляет LocalToWorld[2] операцией *= с InvScale.z
607 Возвращает mul(TangentToLocal, LocalToWorld)
```

<a id="sym-922955"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Shaders/Private/LocalVertexFactory.ush, строка 610 · prototype

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

[Разбор связанной реализации](symbols-0923.md#sym-922974)

<a id="sym-922956"></a>

## VertexFactoryGetInstanceSpacePosition

Shaders/Private/LocalVertexFactory.ush, строка 611 · prototype

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

[Разбор связанной реализации](symbols-0923.md#sym-922966)

<a id="sym-922957"></a>

## GetMaterialVertexParameters

Shaders/Private/LocalVertexFactory.ush, строка 614 · function

```
FMaterialVertexParameters GetMaterialVertexParameters(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 WorldPosition,half3x3 TangentToLocal,bool bIsPreviousFrame=false)
```

AST с фрагментами · строки 614–775

```
621 Объявляет — FMaterialVertexParameters Result = MakeInitializedMaterialVertexParameters();
622 Записывает в Result.SceneData значение Intermediates.Common.SceneData
624 Записывает в Result.PrimitiveId значение Intermediates.Common.SceneData.PrimitiveId
626 Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveData(Intermediates);
627 Объявляет — FInstanceSceneData InstanceData = GetInstanceData(Intermediates);
629 Записывает в Result.WorldPosition значение WorldPosition
630 Если (bIsPreviousFrame)
632   Записывает в Result.PositionInstanceSpace значение VertexFactoryGetPreviousInstanceSpacePosition(Input, Intermediates)
634 Иначе
636   Записывает в Result.PositionInstanceSpace значение VertexFactoryGetInstanceSpacePosition(Input, Intermediates)
639 Ветка препроцессора — #if USE_INSTANCING
640   Объявляет — float4x4 InstanceToPrimitive = GetInstanceTransform(Intermediates);
641   Если (bIsPreviousFrame)
643     Записывает в Result.PositionPrimitiveSpace значение mul(float4(WorldPosition, 1), DFFastToTranslatedWorld(PrimitiveData.PreviousWorldToLocal, ResolvedView.PrevPreViewTranslation)).xyz
645   Иначе
647     Записывает в Result.PositionPrimitiveSpace значение mul(float4(Result.PositionInstanceSpace, 1), InstanceToPrimitive).xyz
650   Записывает в Result.InstanceLocalToWorld значение DFMultiply(InstanceToPrimitive, PrimitiveData.LocalToWorld)
651   Ветка препроцессора — #if NEEDS_PER_INSTANCE_PARAMS
652     Записывает в Result.PerInstanceParams значение Intermediates.PerInstanceParams
654   Записывает в Result.InstanceId значение GetInstanceId(GetInstanceIdFromVF(Input))
655   Записывает в Result.InstanceOffset значение InstanceOffset
656   Записывает в Result.PrevFrameLocalToWorld значение DFMultiply(GetInstancePrevTransform(Intermediates), PrimitiveData.PreviousLocalToWorld)
657   Записывает в Result.PerInstanceRandom значение GetInstanceRandom(Intermediates)
661   Объявляет — float3 Scale2;
662   Записывает в Scale2.x значение length2(InstanceToPrimitive[0].xyz)
663   Записывает в Scale2.y значение length2(InstanceToPrimitive[1].xyz)
664   Записывает в Scale2.z значение length2(InstanceToPrimitive[2].xyz)
666   Объявляет — float3 InvNonUniformScale = rsqrt(Scale2);
668   Объявляет — float4x4 LocalToInstance = InstanceToPrimitive;
669   Обновляет LocalToInstance[0].xyz операцией *= с Pow2(InvNonUniformScale.x)
670   Обновляет LocalToInstance[1].xyz операцией *= с Pow2(InvNonUniformScale.y)
671   Обновляет LocalToInstance[2].xyz операцией *= с Pow2(InvNonUniformScale.z)
672   Записывает в LocalToInstance[3].xyz значение 0.0f
673   Записывает в LocalToInstance значение transpose(LocalToInstance)
674   Записывает в LocalToInstance[3].xyz значение mul(float4(-InstanceToPrimitive[3].xyz, 0.0f), LocalToInstance).xyz
676   Записывает в Result.InstanceWorldToLocal значение DFMultiply(PrimitiveData.WorldToLocal, LocalToInstance)
678   Ветка препроцессора — #else
679     Записывает в Result.PrevFrameLocalToWorld значение InstanceData.PrevLocalToWorld
680     Ветка препроцессора — #if USE_INSTANCE_CULLING
681       Если (bIsPreviousFrame)
683         Записывает в Result.PositionPrimitiveSpace значение mul(float4(WorldPosition, 1), DFFastToTranslatedWorld(PrimitiveData.PreviousWorldToLocal, ResolvedView.PrevPreViewTranslation)).xyz
685       Иначе
687         Записывает в Result.PositionPrimitiveSpace значение mul(float4(WorldPosition, 1), DFFastToTranslatedWorld(PrimitiveData.WorldToLocal, ResolvedView.PreViewTranslation)).xyz
689       Записывает в Result.InstanceLocalToWorld значение InstanceData.LocalToWorld
690       Записывает в Result.InstanceWorldToLocal значение InstanceData.WorldToLocal
691       Ветка препроцессора — #if NEEDS_PER_INSTANCE_PARAMS
692         Записывает в Result.PerInstanceParams значение Intermediates.PerInstanceParams
694       Ветка препроцессора — #else
695         Записывает в Result.PositionPrimitiveSpace значение Result.PositionInstanceSpace
697     Ветка препроцессора — #if USES_PER_INSTANCE_CUSTOM_DATA && VF_USE_PRIMITIVE_SCENE_DATA
698       Записывает в Result.CustomDataOffset значение InstanceData.CustomDataOffset
699       Записывает в Result.CustomDataCount значение InstanceData.CustomDataCount
701     Записывает в Result.PerInstanceRandom значение InstanceData.RandomID
704 Записывает в Result.VertexColor значение Intermediates.Color
707 Записывает в Result.TangentToWorld значение Intermediates.TangentToWorld
709 Записывает в Result.bEvaluateWorldPositionOffset значение Intermediates.bEvaluateWorldPositionOffset
711 Записывает в Result.PreSkinnedPosition значение Intermediates.PreSkinPosition.xyz
712 Ветка препроцессора — #if SUPPORT_GPUSKIN_PASSTHROUGH
713   Если (IsGPUSkinPassThrough())
715     Записывает в Result.PreSkinnedNormal значение GPUSkinPassThroughVFLooseParameters.PreSkinnedTangentBuffer[Input.VertexId * 2 + 1].xyz
717   Фрагмент с неоднозначным синтаксисом — else
720 Записывает в Result.PreSkinnedNormal значение TangentToLocal[2]
723 Объявляет — const uint NumFetchTexCoords = LocalVF.VertexFetch_Parameters[VF_NumTexcoords_Index];
724 Ветка препроцессора — #if MANUAL_VERTEX_FETCH && NUM_MATERIAL_TEXCOORDS_VERTEX
725   Объявляет — UNROLL for (uint CoordinateIndex = 0;
726   Операция — CoordinateIndex < NUM_MATERIAL_TEXCOORDS_VERTEX
726   Фрагмент с неоднозначным синтаксисом — CoordinateIndex++)
729   Объявляет — uint ClampedCoordinateIndex = min(CoordinateIndex, NumFetchTexCoords-1);
730   Записывает в Result.TexCoords[CoordinateIndex] значение LocalVF.VertexFetch_TexCoordBuffer[NumFetchTexCoords * (LocalVF.VertexFetch_Parameters[VF_VertexOffset] + Input.VertexId) + ClampedCoordinateIndex]
732   Ветка препроцессора — #elif NUM_MATERIAL_TEXCOORDS_VERTEX
733     Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 0
734       Записывает в Result.TexCoords[0] значение Input.TexCoords0.xy
736     Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 1
737       Записывает в Result.TexCoords[1] значение NumFetchTexCoords > 1 ? Input.TexCoords0.zw : Result.TexCoords[0]
739     Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 2
740       Записывает в Result.TexCoords[2] значение NumFetchTexCoords > 2 ? Input.TexCoords1.xy : Result.TexCoords[1]
742     Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 3
743       Записывает в Result.TexCoords[3] значение NumFetchTexCoords > 3 ? Input.TexCoords1.zw : Result.TexCoords[2]
745     Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 4
746       Записывает в Result.TexCoords[4] значение NumFetchTexCoords > 4 ? Input.TexCoords2.xy : Result.TexCoords[3]
748     Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 5
749       Записывает в Result.TexCoords[5] значение NumFetchTexCoords > 5 ? Input.TexCoords2.zw : Result.TexCoords[4]
751     Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 6
752       Записывает в Result.TexCoords[6] значение NumFetchTexCoords > 6 ? Input.TexCoords3.xy : Result.TexCoords[5]
754     Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 7
755       Записывает в Result.TexCoords[7] значение NumFetchTexCoords > 7 ? Input.TexCoords3.zw : Result.TexCoords[6]
759 Ветка препроцессора — #if NEEDS_PARTICLE_LOCAL_TO_WORLD
760   Записывает в Result.Particle.ParticleToWorld значение PrimitiveData.LocalToWorld
763 Ветка препроцессора — #if NEEDS_PARTICLE_WORLD_TO_LOCAL
764   Записывает в Result.Particle.WorldToParticle значение PrimitiveData.WorldToLocal
767 Записывает в Result.LWCData значение MakeMaterialLWCData(Result)
769 Ветка препроцессора — #if ENABLE_NEW_HLSL_GENERATOR
771   Вызывает EvaluateVertexMaterialAttributes(Result)
774 Возвращает Result
```

<a id="sym-922958"></a>

## CalcPositionInstanceSpace

Shaders/Private/LocalVertexFactory.ush, строка 777 · function

```
float4 CalcPositionInstanceSpace(FVertexFactoryIntermediatesCommon Intermediates,float4 Position)
```

AST · строки 777–786

```
779 Ветка препроцессора — #if USE_SPLINEDEFORM && !RAYHITGROUPSHADER
782   Возвращает float4(SplineMeshDeformLocalPos(Intermediates.SplineMeshParams, Position.xyz), 1)
783   Ветка препроцессора — #else
784     Возвращает Position
```

<a id="sym-922959"></a>

## CalcPositionPrimitiveSpace

Shaders/Private/LocalVertexFactory.ush, строка 788 · function

```
float4 CalcPositionPrimitiveSpace(FVertexFactoryIntermediatesCommon Intermediates,float4 Position)
```

AST · строки 788–795

```
790 Ветка препроцессора — #if USE_INSTANCING
791   Возвращает mul(CalcPositionInstanceSpace(Intermediates, Position), GetInstanceTransform(Intermediates))
792   Ветка препроцессора — #else
793     Возвращает CalcPositionInstanceSpace(Intermediates, Position)
```

<a id="sym-922960"></a>

## CalcTangentToLocal

Shaders/Private/LocalVertexFactory.ush, строка 797 · function

```
half3x3 CalcTangentToLocal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,inout float TangentSign)
```

AST · строки 797–848

```
799 Ветка препроцессора — #if MANUAL_VERTEX_FETCH
800   Объявляет — half3 TangentInputX = LocalVF.VertexFetch_PackedTangentsBuffer[2 * (LocalVF.VertexFetch_Parameters[VF_VertexOffset] + Input.VertexId) + 0].xyz;
801   Объявляет — half4 TangentInputZ = LocalVF.VertexFetch_PackedTangentsBuffer[2 * (LocalVF.VertexFetch_Parameters[VF_VertexOffset] + Input.VertexId) + 1].xyzw;
802   Ветка препроцессора — #else
803     Объявляет — half3 TangentInputX = Input.TangentX;
804     Объявляет — half4 TangentInputZ = Input.TangentZ;
807 Объявляет — half3 TangentX = TangentInputX;
808 Объявляет — half4 TangentZ = TangentInputZ;
809 Если (!IsGPUSkinPassThrough())
811   Записывает в TangentX значение TangentBias(TangentInputX)
812   Записывает в TangentZ значение TangentBias(TangentInputZ)
815 Записывает в TangentSign значение TangentZ.w
817 Ветка препроцессора — #if USE_SPLINEDEFORM
819   Ветка препроцессора — #if RAYHITGROUPSHADER
822     Объявляет — uint VertexOffset = LocalVF.VertexFetch_Parameters[VF_VertexOffset] + Input.VertexId * 3;
823     Объявляет — float3 SliceInputPos = 0;
824     Записывает в SliceInputPos.x значение LocalVF.VertexFetch_PositionBuffer[VertexOffset + 0]
825     Записывает в SliceInputPos.y значение LocalVF.VertexFetch_PositionBuffer[VertexOffset + 1]
826     Записывает в SliceInputPos.z значение LocalVF.VertexFetch_PositionBuffer[VertexOffset + 2]
827     Ветка препроцессора — #else
828       Объявляет — float3 SliceInputPos = Input.Position.xyz;
830   Объявляет — half3x3 SliceRot = SplineMeshCalcSliceRotFromLocalPos(Intermediates.Common.SplineMeshParams, SliceInputPos.xyz);
832   Записывает в TangentX значение mul(TangentX, SliceRot)
833   Записывает в TangentZ.xyz значение mul(TangentZ.xyz, SliceRot)
837 Объявляет — half3 TangentY = cross(TangentZ.xyz, TangentX) * TangentZ.w;
842 Объявляет — half3x3 Result;
843 Записывает в Result[0] значение cross(TangentY, TangentZ.xyz) * TangentZ.w
844 Записывает в Result[1] значение TangentY
845 Записывает в Result[2] значение TangentZ.xyz
847 Возвращает Result
```

<a id="sym-922961"></a>

## CalcTangentToWorld

Shaders/Private/LocalVertexFactory.ush, строка 850 · function

```
half3x3 CalcTangentToWorld(FVertexFactoryIntermediates Intermediates,half3x3 TangentToLocal)
```

AST · строки 850–863

```
852 Ветка препроцессора — #if USE_INSTANCING
853   Объявляет — half3x3 InstanceToWorld = mul(GetInstanceToLocal3x3(Intermediates), DFToFloat3x3(GetInstanceData(Intermediates).LocalToWorld));
855   Записывает в InstanceToWorld[0] значение normalize(InstanceToWorld[0])
856   Записывает в InstanceToWorld[1] значение normalize(InstanceToWorld[1])
857   Записывает в InstanceToWorld[2] значение normalize(InstanceToWorld[2])
858   Объявляет — half3x3 TangentToWorld = mul(TangentToLocal, InstanceToWorld);
859   Ветка препроцессора — #else
860     Объявляет — half3x3 TangentToWorld = CalcTangentToWorldNoScale(Intermediates, TangentToLocal);
862 Возвращает TangentToWorld
```

<a id="sym-922962"></a>

## GetVertexFactoryCommonIntermediates

Shaders/Private/LocalVertexFactory.ush, строка 865 · function

```
FVertexFactoryIntermediatesCommon GetVertexFactoryCommonIntermediates(FSceneDataIntermediates SceneData,FVertexFactoryInstanceInput InstanceInput)
```

AST · строки 865–879

```
867 Объявляет — FVertexFactoryIntermediatesCommon Intermediates = (FVertexFactoryIntermediatesCommon)0;
868 Записывает в Intermediates.SceneData значение SceneData
870 Ветка препроцессора — #if USE_INSTANCING
871   Записывает в Intermediates.InstanceInput значение InstanceInput
874 Ветка препроцессора — #if USE_SPLINEDEFORM
875   Записывает в Intermediates.SplineMeshParams значение GetSplineMeshParams(GetInstanceData(Intermediates))
878 Возвращает Intermediates
```

<a id="sym-922963"></a>

## GetVertexFactoryIntermediates

Shaders/Private/LocalVertexFactory.ush, строка 883 · function

```
FVertexFactoryIntermediates GetVertexFactoryIntermediates(FVertexFactoryInput Input)
```

AST с фрагментами · строки 883–1050

```
885 Объявляет — FVertexFactoryIntermediates Intermediates = (FVertexFactoryIntermediates)0;
886 Записывает в Intermediates.Common значение LOCALVF_GET_COMMON_INTERMEDIATES(Input)
888 Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveData(Intermediates);
889 Объявляет — FInstanceSceneData InstanceData = GetInstanceData(Intermediates);
891 Ветка препроцессора — #if USES_WORLD_POSITION_OFFSET
892   Ветка препроцессора — #if ALWAYS_EVALUATE_WORLD_POSITION_OFFSET
893     Записывает в Intermediates.bEvaluateWorldPositionOffset значение true
894     Ветка препроцессора — #else
896       Записывает в Intermediates.bEvaluateWorldPositionOffset значение (Intermediates.Common.SceneData.CullingFlags & INSTANCE_CULLING_FLAG_EVALUATE_WPO) != 0
900 Записывает в Intermediates.IsVisible значение 1.0f
902 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
904   Записывает в Intermediates.PrimitiveLocalInstanceIndex значение Intermediates.Common.SceneData.InstanceId - PrimitiveData.InstanceSceneDataOffset
906   Ветка препроцессора — #if USE_INSTANCE_CULLING
908     Ветка препроцессора — #if USE_EDITOR_SHADERS
909       Записывает в Intermediates.HitProxyId значение float4(InstanceData.EditorData.HitProxyId, 0.0f)
910       Ветка препроцессора — #else // !USE_EDITOR_SHADERS
911         Записывает в Intermediates.HitProxyId значение float4(0.0f, 0.0f, 0.0f, 0.0f)
914     Записывает в Intermediates.PerInstanceParams значение float4(1.0f, Intermediates.IsVisible, 0.0f, 0.0f)
915     Ветка препроцессора — #if NEEDS_PER_INSTANCE_PARAMS
917       Объявляет — float3 InstanceTranslatedLocation = TransformLocalToTranslatedWorld(InstanceData.LocalBoundsCenter, InstanceData.LocalToWorld).xyz;
918       Ветка препроцессора — #if USES_PER_INSTANCE_FADE_AMOUNT
919         Ветка препроцессора — #if IS_INSTANCED_STATIC_MESH_VF
921           Записывает в Intermediates.PerInstanceParams.x значение 1.0 - saturate((length(InstanceTranslatedLocation) - InstancedVFLooseParameters.InstancingFadeOutParams.x) * InstancedVFLooseParameters.InstancingFadeOutParams.y)
922           Ветка препроцессора — #else
923             Записывает в Intermediates.PerInstanceParams.x значение 1.0 - saturate((length(InstanceTranslatedLocation) - PrimitiveData.InstancingFadeOutParams.x) * PrimitiveData.InstancingFadeOutParams.y)
926       Ветка препроцессора — #if USE_DITHERED_LOD_TRANSITION
928         Ветка препроцессора — #if !IS_INSTANCED_STATIC_MESH_VF
930           Операция — #define InstancedVFLooseParameters LocalVF
932         Если (InstancedVFLooseParameters.InstancingViewZCompareOne.w != 0.0f)
934           Объявляет — float RandomLOD = InstancedVFLooseParameters.InstancingViewZCompareZero.w * InstanceData.RandomID;
935           Объявляет — float ViewZZero = length(InstanceTranslatedLocation - InstancedVFLooseParameters.InstancingTranslatedWorldViewOriginZero.xyz) + RandomLOD;
936           Объявляет — float ViewZOne = length(InstanceTranslatedLocation - InstancedVFLooseParameters.InstancingTranslatedWorldViewOriginOne.xyz) + RandomLOD;
937           Записывает в Intermediates.PerInstanceParams.z значение dot(float3(ViewZZero.xxx > InstancedVFLooseParameters.InstancingViewZCompareZero.xyz), InstancedVFLooseParameters.InstancingViewZConstant.xyz) * InstancedVFLooseParameters.InstancingTranslatedWorldViewOriginZero.w + dot(float3(ViewZOne.xxx > InstancedVFLooseParameters.InstancingViewZCompareOne.xyz), InstancedVFLooseParameters.InstancingViewZConstant.xyz) * InstancedVFLooseParameters.InstancingTranslatedWorldViewOriginOne.w
940           Обновляет Intermediates.PerInstanceParams.y операцией *= с abs(Intermediates.PerInstanceParams.z) < .999
941           Записывает в Intermediates.IsVisible значение Intermediates.PerInstanceParams.y
943         Ветка препроцессора — #else
944           Записывает в Intermediates.PerInstanceParams.z значение 0
948       Если (Intermediates.IsVisible == 0.0f)
950         Записывает в Intermediates.bEvaluateWorldPositionOffset значение false
958 Ветка препроцессора — #if MANUAL_VERTEX_FETCH
959   Записывает в Intermediates.Color значение LocalVF.VertexFetch_ColorComponentsBuffer[(LocalVF.VertexFetch_Parameters[VF_VertexOffset] + Input.VertexId) & LocalVF.VertexFetch_Parameters[VF_ColorIndexMask_Index]]
959   Операция — FMANUALFETCH_COLOR_COMPONENT_SWIZZLE
960   Ветка препроцессора — #else
961     Записывает в Intermediates.Color значение Input.Color
961     Операция — FCOLOR_COMPONENT_SWIZZLE
964 Ветка препроцессора — #if USE_INSTANCING && MANUAL_VERTEX_FETCH
965   Объявляет — uint InstanceId = GetInstanceIdFromVF(Input);
966   Записывает в Intermediates.InstanceLightMapAndShadowMapUVBias значение InstanceVF.VertexFetch_InstanceLightmapBuffer[(InstanceId + InstanceOffset)]
967   Ветка препроцессора — #elif USE_INSTANCING
968     Записывает в Intermediates.InstanceLightMapAndShadowMapUVBias значение Input.InstanceLightMapAndShadowMapUVBias
971 Объявляет — float TangentSign = 1.0;
972 Записывает в Intermediates.TangentToLocal значение CalcTangentToLocal(Input, Intermediates, TangentSign)
973 Записывает в Intermediates.TangentToWorld значение CalcTangentToWorld(Intermediates, Intermediates.TangentToLocal)
974 Записывает в Intermediates.TangentToWorldSign значение TangentSign * GetInstanceData(Intermediates).DeterminantSign
976 Ветка препроцессора — #if USE_INSTANCING
978   Объявляет — float3 InstanceTranslatedLocation = TransformLocalToTranslatedWorld(GetInstanceOrigin(Intermediates), PrimitiveData.LocalToWorld).xyz;
979   Объявляет — float InstanceViewDistance = length(InstanceTranslatedLocation);
980   Ветка препроцессора — #if NEEDS_PER_INSTANCE_PARAMS
983     Записывает в Intermediates.PerInstanceParams.x значение 1.0 - saturate((InstanceViewDistance - InstancedVFLooseParameters.InstancingFadeOutParams.x) * InstancedVFLooseParameters.InstancingFadeOutParams.y)
985     Ветка препроцессора — #if USE_DITHERED_LOD_TRANSITION
986       Объявляет — float RandomLOD = InstancedVFLooseParameters.InstancingViewZCompareZero.w * InstanceData.RandomID;
987       Объявляет — float ViewZZero = length(InstanceTranslatedLocation - InstancedVFLooseParameters.InstancingTranslatedWorldViewOriginZero.xyz) + RandomLOD;
988       Объявляет — float ViewZOne = length(InstanceTranslatedLocation - InstancedVFLooseParameters.InstancingTranslatedWorldViewOriginOne.xyz) + RandomLOD;
989       Записывает в Intermediates.PerInstanceParams.z значение dot(float3(ViewZZero.xxx > InstancedVFLooseParameters.InstancingViewZCompareZero.xyz), InstancedVFLooseParameters.InstancingViewZConstant.xyz) * InstancedVFLooseParameters.InstancingTranslatedWorldViewOriginZero.w + dot(float3(ViewZOne.xxx > InstancedVFLooseParameters.InstancingViewZCompareOne.xyz), InstancedVFLooseParameters.InstancingViewZConstant.xyz) * InstancedVFLooseParameters.InstancingTranslatedWorldViewOriginOne.w
992       Обновляет Intermediates.PerInstanceParams.y операцией *= с abs(Intermediates.PerInstanceParams.z) < .999
993       Ветка препроцессора — #else
994         Записывает в Intermediates.PerInstanceParams.z значение 0
997     Ветка препроцессора — #if USES_PER_INSTANCE_CUSTOM_DATA
999       Записывает в Intermediates.PerInstanceParams.w значение asfloat(GetInstanceId(GetInstanceIdFromVF(Input)) + InstanceOffset)
1003     Если (Intermediates.PerInstanceParams.y == 0.0f)
1005       Записывает в Intermediates.bEvaluateWorldPositionOffset значение false
1007     Ветка препроцессора — #else
1008       Записывает в Intermediates.PerInstanceParams значение float4(1.f,Intermediates.IsVisible,0.f,0.f)
1011   Объявляет — const float InstanceViewDistSq = Square(InstanceViewDistance);
1012   Ветка препроцессора — #else
1014     Объявляет — const float InstanceViewDistSq = length2(DFFastToTranslatedWorld(PrimitiveData.ObjectWorldPosition, ResolvedView.PreViewTranslation));
1017 Ветка препроцессора — #if !USE_INSTANCE_CULLING && USES_WORLD_POSITION_OFFSET && !ALWAYS_EVALUATE_WORLD_POSITION_OFFSET && (FEATURE_LEVEL > FEATURE_LEVEL_ES3_1)
1019   Если (Intermediates.bEvaluateWorldPositionOffset)
1021     Объявляет — const bool bPrimEvalWPO = (PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_EVALUATE_WORLD_POSITION_OFFSET) != 0;
1022     Объявляет — const bool bWPODisableDistance = (PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_WPO_DISABLE_DISTANCE) != 0;
1024     Если (!bPrimEvalWPO || (bWPODisableDistance && InstanceViewDistSq >= PrimitiveData.InstanceWPODisableDistanceSquared))
1026       Записывает в Intermediates.bEvaluateWorldPositionOffset значение false
1031 Если (IsGPUSkinPassThrough())
1033   Ветка препроцессора — #if SUPPORT_GPUSKIN_PASSTHROUGH
1034     Ветка препроцессора — #if MANUAL_VERTEX_FETCH
1035       Объявляет — uint PreSkinVertexOffset = LocalVF.PreSkinBaseVertexIndex + Input.VertexId * 3;
1036       Записывает в Intermediates.PreSkinPosition.x значение LocalVF.VertexFetch_PreSkinPositionBuffer[PreSkinVertexOffset + 0]
1037       Записывает в Intermediates.PreSkinPosition.y значение LocalVF.VertexFetch_PreSkinPositionBuffer[PreSkinVertexOffset + 1]
1038       Записывает в Intermediates.PreSkinPosition.z значение LocalVF.VertexFetch_PreSkinPositionBuffer[PreSkinVertexOffset + 2]
1039       Ветка препроцессора — #else
1040         Записывает в Intermediates.PreSkinPosition значение Input.PreSkinPosition.xyz
1044 Иначе
1046   Записывает в Intermediates.PreSkinPosition значение Input.Position.xyz
1049 Возвращает Intermediates
```

<a id="sym-922964"></a>

## VertexFactoryGetTangentToLocal

Shaders/Private/LocalVertexFactory.ush, строка 1059 · function

```
half3x3 VertexFactoryGetTangentToLocal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 1059–1062

```
1061 Возвращает Intermediates.TangentToLocal
```

<a id="sym-922965"></a>

## VertexFactoryGetWorldPosition

Shaders/Private/LocalVertexFactory.ush, строка 1065 · function

```
float4 VertexFactoryGetWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 1065–1072

```
1067 Объявляет — FDFMatrix LocalToWorld = GetInstanceData(Intermediates).LocalToWorld;
1070 Объявляет — float4 WorldPos = TransformLocalToTranslatedWorld(CalcPositionPrimitiveSpace(Intermediates.Common, Input.Position).xyz, LocalToWorld);
1071 Возвращает WorldPos * Intermediates.IsVisible
```

<a id="sym-922966"></a>

## VertexFactoryGetInstanceSpacePosition

Shaders/Private/LocalVertexFactory.ush, строка 1075 · function

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 1075–1078

```
1077 Возвращает CalcPositionInstanceSpace(Intermediates.Common, Input.Position).xyz
```

<a id="sym-922967"></a>

## VertexFactoryGetRasterizedWorldPosition

Shaders/Private/LocalVertexFactory.ush, строка 1080 · function

```
float4 VertexFactoryGetRasterizedWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float4 InWorldPosition)
```

AST · строки 1080–1083

```
1082 Возвращает InWorldPosition
```

<a id="sym-922968"></a>

## VertexFactoryGetPositionForVertexLighting

Shaders/Private/LocalVertexFactory.ush, строка 1085 · function

```
float3 VertexFactoryGetPositionForVertexLighting(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 TranslatedWorldPosition)
```

AST · строки 1085–1088

```
1087 Возвращает TranslatedWorldPosition
```

<a id="sym-922969"></a>

## VertexFactoryGetInterpolantsVSToPS

Shaders/Private/LocalVertexFactory.ush, строка 1090 · function

```
FVertexFactoryInterpolantsVSToPS VertexFactoryGetInterpolantsVSToPS(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FMaterialVertexParameters VertexParameters)
```

AST с фрагментами · строки 1090–1190

```
1092 Объявляет — FVertexFactoryInterpolantsVSToPS Interpolants;
1096 Записывает в Interpolants значение (FVertexFactoryInterpolantsVSToPS)0
1098 Объявляет — FInstanceSceneData InstanceData = GetInstanceData(Intermediates);
1100 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
1101   Объявляет — float2 CustomizedUVs[NUM_TEX_COORD_INTERPOLATORS];
1102   Вызывает GetMaterialCustomizedUVs(VertexParameters, CustomizedUVs)
1103   Вызывает GetCustomInterpolators(VertexParameters, CustomizedUVs)
1105   Объявляет — UNROLL for (int CoordinateIndex = 0;
1106   Операция — CoordinateIndex < NUM_TEX_COORD_INTERPOLATORS
1106   Фрагмент с неоднозначным синтаксисом — CoordinateIndex++)
1108   Вызывает SetUV(Interpolants, CoordinateIndex, CustomizedUVs[CoordinateIndex])
1111   Ветка препроцессора — #elif NUM_MATERIAL_TEXCOORDS_VERTEX == 0 && USE_PARTICLE_SUBUVS
1112     Ветка препроцессора — #if MANUAL_VERTEX_FETCH
1113       Вызывает SetUV(Interpolants, 0, LocalVF.VertexFetch_TexCoordBuffer[LocalVF.VertexFetch_Parameters[VF_NumTexcoords_Index] * (LocalVF.VertexFetch_Parameters[VF_VertexOffset] + Input.VertexId)])
1114       Ветка препроцессора — #else
1115         Вызывает SetUV(Interpolants, 0, Input.TexCoords0)
1119 Ветка препроцессора — #if NEEDS_LIGHTMAP_COORDINATE
1120   Объявляет — float2 LightMapCoordinate = 0;
1121   Объявляет — float2 ShadowMapCoordinate = 0;
1122   Ветка препроцессора — #if MANUAL_VERTEX_FETCH
1123     Объявляет — float2 LightMapCoordinateInput = LocalVF.VertexFetch_TexCoordBuffer[LocalVF.VertexFetch_Parameters[VF_NumTexcoords_Index] * (LocalVF.VertexFetch_Parameters[VF_VertexOffset] + Input.VertexId) + LocalVF.VertexFetch_Parameters[FV_LightMapIndex_Index]];
1124     Ветка препроцессора — #else
1125       Объявляет — float2 LightMapCoordinateInput = Input.LightMapCoordinate;
1128   Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveData(Intermediates);
1130   Объявляет — const bool bHasPerInstanceCoordinateScaleBias = (InstanceData.Flags & INSTANCE_SCENE_DATA_FLAG_HAS_LIGHTSHADOW_UV_BIAS);
1132   Объявляет — uint LightmapDataIndex = PrimitiveData.LightmapDataIndex + LocalVF.LODLightmapDataIndex;
1133   Объявляет — uint LightmapUVIndex = PrimitiveData.LightmapUVIndex;
1134   Объявляет — float4 LightMapCoordinateScaleBias = VF_GPUSCENE_GET_LIGHTMAP_UV_SCALE_BIAS(Input, LightmapDataIndex);
1135   Ветка препроцессора — #if USE_INSTANCE_CULLING
1136     Объявляет — const float2 InstanceLightMapScaleBias = CondMask(bHasPerInstanceCoordinateScaleBias, InstanceData.LightMapAndShadowMapUVBias.xy, LightMapCoordinateScaleBias.zw);
1137     Записывает в LightMapCoordinate значение LightMapCoordinateInput * LightMapCoordinateScaleBias.xy + InstanceLightMapScaleBias
1138     Ветка препроцессора — #elif USE_INSTANCING
1139       Записывает в LightMapCoordinate значение LightMapCoordinateInput * LightMapCoordinateScaleBias.xy + GetInstanceLightMapBias(Intermediates)
1140       Ветка препроцессора — #else
1141         Записывает в LightMapCoordinate значение LightMapCoordinateInput * LightMapCoordinateScaleBias.xy + LightMapCoordinateScaleBias.zw
1143   Ветка препроцессора — #if STATICLIGHTING_TEXTUREMASK
1144     Объявляет — float4 ShadowMapCoordinateScaleBias = VF_GPUSCENE_GET_SHADOWMAP_UV_SCALE_BIAS(Input, LightmapDataIndex);
1146     Ветка препроцессора — #if USE_INSTANCE_CULLING
1147       Объявляет — const float2 InstanceShadowMapScaleBias = CondMask(bHasPerInstanceCoordinateScaleBias, InstanceData.LightMapAndShadowMapUVBias.zw, ShadowMapCoordinateScaleBias.zw);
1148       Записывает в ShadowMapCoordinate значение LightMapCoordinateInput * ShadowMapCoordinateScaleBias.xy + InstanceShadowMapScaleBias
1149       Ветка препроцессора — #elif USE_INSTANCING
1150         Записывает в ShadowMapCoordinate значение LightMapCoordinateInput * ShadowMapCoordinateScaleBias.xy + GetInstanceShadowMapBias(Intermediates)
1151         Ветка препроцессора — #else
1152           Записывает в ShadowMapCoordinate значение LightMapCoordinateInput * ShadowMapCoordinateScaleBias.xy + ShadowMapCoordinateScaleBias.zw
1156   Вызывает SetLightMapCoordinate(Interpolants, LightMapCoordinate, ShadowMapCoordinate)
1157   Вызывает SetLightmapDataIndex(Interpolants, LightmapDataIndex)
1160 Вызывает SetTangents(Interpolants, Intermediates.TangentToWorld[0], Intermediates.TangentToWorld[2], Intermediates.TangentToWorldSign)
1161 Вызывает SetColor(Interpolants, Intermediates.Color)
1163 Ветка препроцессора — #if NEEDS_PER_INSTANCE_PARAMS
1164   Записывает в Interpolants.PerInstanceParams значение Intermediates.PerInstanceParams
1167 Ветка препроцессора — #if LOCAL_VF_INTERPOLATE_CUSTOM_DATA_OFFSET
1168   Записывает в Interpolants.CustomDataOffset значение InstanceData.CustomDataOffset
1169   Записывает в Interpolants.CustomDataCount значение InstanceData.CustomDataCount
1172 Ветка препроцессора — #if LOCAL_VF_INTERPOLATE_PER_INSTANCE_RANDOM
1173   Ветка препроцессора — #if USE_INSTANCING
1174     Записывает в Interpolants.PerInstanceRandom значение GetInstanceRandom(Intermediates)
1175     Ветка препроцессора — #else
1176       Записывает в Interpolants.PerInstanceRandom значение InstanceData.RandomID
1180 Вызывает SetSceneData(Interpolants, Intermediates.Common.SceneData)
1181 Ветка препроцессора — #if LOCAL_VF_INTERPOLATE_INSTANCE_TRANSFORMS
1182   Ветка препроцессора — #if HAS_INSTANCE_LOCAL_TO_WORLD_PS
1183     Вызывает SetInstanceLocalToWorld(Interpolants, VertexParameters.InstanceLocalToWorld)
1185   Ветка препроцессора — #if HAS_INSTANCE_WORLD_TO_LOCAL_PS
1186     Вызывает SetInstanceWorldToLocal(Interpolants, VertexParameters.InstanceWorldToLocal)
1189 Возвращает Interpolants
```

<a id="sym-922970"></a>

## VertexFactoryGetWorldPosition

Shaders/Private/LocalVertexFactory.ush, строка 1193 · function

```
float4 VertexFactoryGetWorldPosition(FPositionOnlyVertexFactoryInput Input)
```

AST · строки 1193–1199

```
1195 Объявляет — FVertexFactoryIntermediatesCommon Intermediates = LOCALVF_GET_COMMON_INTERMEDIATES(Input);
1196 Объявляет — FDFMatrix LocalToWorld = GetInstanceData(Intermediates).LocalToWorld;
1198 Возвращает TransformLocalToTranslatedWorld(CalcPositionPrimitiveSpace(Intermediates, Input.Position).xyz, LocalToWorld)
```

<a id="sym-922971"></a>

## VertexFactoryGetWorldPosition

Shaders/Private/LocalVertexFactory.ush, строка 1202 · function

```
float4 VertexFactoryGetWorldPosition(FPositionAndNormalOnlyVertexFactoryInput Input)
```

AST · строки 1202–1208

```
1204 Объявляет — FVertexFactoryIntermediatesCommon Intermediates = LOCALVF_GET_COMMON_INTERMEDIATES(Input);
1205 Объявляет — FDFMatrix LocalToWorld = GetInstanceData(Intermediates).LocalToWorld;
1207 Возвращает TransformLocalToTranslatedWorld(CalcPositionPrimitiveSpace(Intermediates, Input.Position).xyz, LocalToWorld)
```

<a id="sym-922972"></a>

## VertexFactoryGetWorldNormal

Shaders/Private/LocalVertexFactory.ush, строка 1210 · function

```
float3 VertexFactoryGetWorldNormal(FPositionAndNormalOnlyVertexFactoryInput Input)
```

AST · строки 1210–1223

```
1212 Объявляет — FVertexFactoryIntermediatesCommon Intermediates = LOCALVF_GET_COMMON_INTERMEDIATES(Input);
1213 Объявляет — FDFMatrix LocalToWorld = GetInstanceData(Intermediates).LocalToWorld;
1214 Объявляет — float3 InvScale = GetInstanceData(Intermediates).InvNonUniformScale;
1215 Объявляет — float3 Normal = Input.Normal.xyz;
1217 Ветка препроцессора — #if USE_INSTANCING
1218   Объявляет — const float3 InstanceTransformedNormal = mul(float4(Normal, 0), GetInstanceTransform(Input)).xyz;
1219   Возвращает RotateLocalToWorld(InstanceTransformedNormal, LocalToWorld, InvScale)
1220   Ветка препроцессора — #else
1221     Возвращает RotateLocalToWorld(Normal, LocalToWorld, InvScale)
```

<a id="sym-922973"></a>

## VertexFactoryGetWorldNormal

Shaders/Private/LocalVertexFactory.ush, строка 1225 · function

```
float3 VertexFactoryGetWorldNormal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Возвращает результат индексирования Intermediates.TangentToWorld значением 2. Проверка допустимости индекса внутри оператора [] зависит от типа Intermediates.TangentToWorld.

AST · строки 1225–1228

```
1227 Возвращает Intermediates.TangentToWorld[2]
```

<a id="sym-922974"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Shaders/Private/LocalVertexFactory.ush, строка 1231 · function

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST с фрагментами · строки 1231–1259

```
1233 Объявляет — float4 PrevLocalPosition = Input.Position;
1235 Ветка препроцессора — #if SUPPORT_GPUSKIN_PASSTHROUGH
1236   Если (IsGPUSkinPassThrough())
1239     Если (ResolvedView.FrameCounter == GPUSkinPassThroughVFLooseParameters.FrameNumber && ResolvedView.WorldIsPaused == 0)
1241       Объявляет — uint Offset = Input.VertexId * 3;
1242       Объявляет — float3 PreviousPos;
1243       Записывает в PreviousPos.x значение GPUSkinPassThroughVFLooseParameters.PreviousPositionBuffer[Offset + 0]
1244       Записывает в PreviousPos.y значение GPUSkinPassThroughVFLooseParameters.PreviousPositionBuffer[Offset + 1]
1245       Записывает в PreviousPos.z значение GPUSkinPassThroughVFLooseParameters.PreviousPositionBuffer[Offset + 2]
1246       Записывает в PrevLocalPosition значение float4(PreviousPos, 1)
1249   Фрагмент с неоднозначным синтаксисом — else
1252 Ветка препроцессора — #if USE_SPLINEDEFORM && !RAYHITGROUPSHADER
1254   Записывает в PrevLocalPosition значение float4(SplineMeshDeformLocalPos(Intermediates.Common.SplineMeshParams, Input.Position.xyz), Input.Position.w)
1258 Возвращает PrevLocalPosition.xyz
```

<a id="sym-922975"></a>

## VertexFactoryGetPreviousWorldPosition

Shaders/Private/LocalVertexFactory.ush, строка 1262 · function

```
float4 VertexFactoryGetPreviousWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 1262–1278

```
1264 Объявляет — float4 PrevLocalPosition = float4(VertexFactoryGetPreviousInstanceSpacePosition(Input, Intermediates), 1);
1265 Ветка препроцессора — #if USE_INSTANCING
1266   Объявляет — float4x4 InstanceTransform = GetInstancePrevTransform(Intermediates);
1267   Записывает в PrevLocalPosition значение mul(Input.Position, InstanceTransform)
1269 Объявляет — FDFMatrix PreviousLocalToWorld = GetInstanceData(Intermediates).PrevLocalToWorld;
1271 Ветка препроцессора — #if defined(IS_VELOCITY_SHADER) && STEREO_MOTION_VECTORS
1272   Объявляет — FLWCMatrix CurrentLocalToWorld = GetInstanceData(Intermediates).LocalToWorld;
1273   Если (!IsSmoothRotation(PreviousLocalToWorld.M._11_21_31, PreviousLocalToWorld.M._12_22_32, CurrentLocalToWorld.M._11_21_31, CurrentLocalToWorld.M._12_22_32))
1274     Записывает в PreviousLocalToWorld значение CurrentLocalToWorld
1277 Возвращает TransformPreviousLocalPositionToTranslatedWorld(PrevLocalPosition.xyz, PreviousLocalToWorld)
```

<a id="sym-922976"></a>

## VertexFactoryGetRayTracingTextureCoordinate

Shaders/Private/LocalVertexFactory.ush, строка 1286 · function

```
float2 VertexFactoryGetRayTracingTextureCoordinate(FVertexFactoryRayTracingInterpolants Interpolants)
```

AST · строки 1286–1293

```
1288 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS
1289   Возвращает Interpolants.InterpolantsVSToPS.TexCoords[0].xy
1290   Ветка препроцессора — #else // #if NUM_MATERIAL_TEXCOORDS
1291     Возвращает float2(0,0)
```

<a id="sym-922977"></a>

## VertexFactoryAssignInterpolants

Shaders/Private/LocalVertexFactory.ush, строка 1295 · function

```
FVertexFactoryInterpolantsVSToPS VertexFactoryAssignInterpolants(FVertexFactoryRayTracingInterpolants Input)
```

AST · строки 1295–1298

```
1297 Возвращает Input.InterpolantsVSToPS
```

<a id="sym-922978"></a>

## VertexFactoryGetRayTracingInterpolants

Shaders/Private/LocalVertexFactory.ush, строка 1300 · function

```
FVertexFactoryRayTracingInterpolants VertexFactoryGetRayTracingInterpolants(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FMaterialVertexParameters VertexParameters)
```

AST · строки 1300–1305

```
1302 Объявляет — FVertexFactoryRayTracingInterpolants Interpolants;
1303 Записывает в Interpolants.InterpolantsVSToPS значение VertexFactoryGetInterpolantsVSToPS(Input, Intermediates, VertexParameters)
1304 Возвращает Interpolants
```

<a id="sym-922979"></a>

## VertexFactoryInterpolate

Shaders/Private/LocalVertexFactory.ush, строка 1307 · function

```
FVertexFactoryRayTracingInterpolants VertexFactoryInterpolate(FVertexFactoryRayTracingInterpolants a,float aInterp,FVertexFactoryRayTracingInterpolants b,float bInterp)
```

AST с фрагментами · строки 1307–1369

```
1312 Объявляет — FVertexFactoryRayTracingInterpolants O = (FVertexFactoryRayTracingInterpolants)0;
1314 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
1315   Записывает в O.InterpolantsVSToPS.InstanceId значение a.InterpolantsVSToPS.InstanceId
1318 Ветка препроцессора — #if LOCAL_VF_INTERPOLATE_LIGHTMAP_DATA_INDEX
1319   Записывает в O.InterpolantsVSToPS.LightmapDataIndex значение a.InterpolantsVSToPS.LightmapDataIndex
1322 Ветка препроцессора — #if LOCAL_VF_INTERPOLATE_CUSTOM_DATA_OFFSET
1323   Записывает в O.InterpolantsVSToPS.CustomDataOffset значение a.InterpolantsVSToPS.CustomDataOffset
1324   Записывает в O.InterpolantsVSToPS.CustomDataCount значение a.InterpolantsVSToPS.CustomDataCount
1327 Ветка препроцессора — #if LOCAL_VF_INTERPOLATE_PER_INSTANCE_RANDOM
1328   Записывает в O.InterpolantsVSToPS.PerInstanceRandom значение a.InterpolantsVSToPS.PerInstanceRandom
1331 Ветка препроцессора — #if LOCAL_VF_INTERPOLATE_INSTANCE_TRANSFORMS
1332   Ветка препроцессора — #if HAS_INSTANCE_LOCAL_TO_WORLD_PS
1333     Записывает в O.InterpolantsVSToPS.InstanceLocalToWorld значение a.InterpolantsVSToPS.InstanceLocalToWorld
1336   Ветка препроцессора — #if HAS_INSTANCE_WORLD_TO_LOCAL_PS
1337     Записывает в O.InterpolantsVSToPS.InstanceWorldToLocal значение a.InterpolantsVSToPS.InstanceWorldToLocal
1345 Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TangentToWorld0.xyz)
1346 Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TangentToWorld2)
1347 Ветка препроцессора — #if INTERPOLATE_VERTEX_COLOR
1348   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.Color)
1350 Ветка препроцессора — #if NEEDS_PER_INSTANCE_PARAMS
1351   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.PerInstanceParams)
1354 Ветка препроцессора — #if NEEDS_LIGHTMAP_COORDINATE
1355   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.LightMapCoordinate)
1358 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
1359   Объявляет — UNROLL for(int tc = 0;
1360   Операция — tc < (NUM_TEX_COORD_INTERPOLATORS+1)/2
1360   Фрагмент с неоднозначным синтаксисом — ++tc)
1362   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TexCoords[tc])
1364   Ветка препроцессора — #elif USE_PARTICLE_SUBUVS
1365     Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TexCoords[0])
1368 Возвращает O
```

<a id="sym-922980"></a>

## VertexFactoryGetTranslatedPrimitiveVolumeBounds

Shaders/Private/LocalVertexFactory.ush, строка 1372 · function

```
float4 VertexFactoryGetTranslatedPrimitiveVolumeBounds(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 1372–1376

```
1374 Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveData(GetPrimitiveId(Interpolants));
1375 Возвращает float4(DFFastToTranslatedWorld(PrimitiveData.ObjectWorldPosition, ResolvedView.PreViewTranslation), PrimitiveData.ObjectRadius)
```

<a id="sym-922981"></a>

## VertexFactoryGetPrimitiveId

Shaders/Private/LocalVertexFactory.ush, строка 1378 · function

```
uint VertexFactoryGetPrimitiveId(FVertexFactoryInterpolantsVSToPS Interpolants)
```

Возвращает результат GetPrimitiveId с аргументами Interpolants. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1378–1381

```
1380 Возвращает GetPrimitiveId(Interpolants)
```

<a id="sym-922982"></a>

## GetSceneDataIntermediates

Shaders/Private/LocalVertexFactory.ush, строка 1383 · function

```
FSceneDataIntermediates GetSceneDataIntermediates(FVertexFactoryIntermediates Intermediates)
```

AST · строки 1383–1386

```
1385 Возвращает Intermediates.Common.SceneData
```

<a id="sym-922983"></a>

## GetUV

Shaders/Private/LocalVertexFactoryCommon.ush, строка 81 · function

```
float2 GetUV(FVertexFactoryInterpolantsVSToPS Interpolants,int UVIndex)
```

AST · строки 81–85

```
83 Объявляет — float4 UVVector = Interpolants.TexCoords[UVIndex / 2];
84 Возвращает UVIndex % 2 ? UVVector.zw : UVVector.xy
```

<a id="sym-922984"></a>

## SetUV

Shaders/Private/LocalVertexFactoryCommon.ush, строка 87 · function

```
void SetUV(inout FVertexFactoryInterpolantsVSToPS Interpolants,int UVIndex,float2 InValue)
```

AST с фрагментами · строки 87–98

```
89 Объявляет — FLATTEN if (UVIndex % 2)
92 Записывает в Interpolants.TexCoords[UVIndex / 2].zw значение InValue
94 Операция — else { Interpolants.TexCoords[UVIndex / 2].xy = InValue; }
```

<a id="sym-922985"></a>

## GetColor

Shaders/Private/LocalVertexFactoryCommon.ush, строка 101 · function

```
float4 GetColor(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 101–108

```
103 Ветка препроцессора — #if INTERPOLATE_VERTEX_COLOR
104   Возвращает Interpolants.Color
105   Ветка препроцессора — #else
106     Возвращает 0
```

<a id="sym-922986"></a>

## SetColor

Shaders/Private/LocalVertexFactoryCommon.ush, строка 110 · function

```
void SetColor(inout FVertexFactoryInterpolantsVSToPS Interpolants,float4 InValue)
```

AST · строки 110–115

```
112 Ветка препроцессора — #if INTERPOLATE_VERTEX_COLOR
113   Записывает в Interpolants.Color значение InValue
```

<a id="sym-922987"></a>

## GetLightMapCoordinates

Shaders/Private/LocalVertexFactoryCommon.ush, строка 118 · function

```
void GetLightMapCoordinates(FVertexFactoryInterpolantsVSToPS Interpolants,out float2 LightmapUV0,out float2 LightmapUV1,out uint LightmapDataIndex)
```

AST · строки 118–128

```
120 Записывает в LightmapUV0 значение Interpolants.LightMapCoordinate.xy * float2( 1, 0.5 )
121 Записывает в LightmapUV1 значение LightmapUV0 + float2( 0, 0.5 )
123 Ветка препроцессора — #if LOCAL_VF_INTERPOLATE_LIGHTMAP_DATA_INDEX
124   Записывает в LightmapDataIndex значение Interpolants.LightmapDataIndex
125   Ветка препроцессора — #else
126     Записывает в LightmapDataIndex значение 0
```

<a id="sym-922988"></a>

## GetShadowMapCoordinate

Shaders/Private/LocalVertexFactoryCommon.ush, строка 130 · function

```
void GetShadowMapCoordinate(FVertexFactoryInterpolantsVSToPS Interpolants,out float2 ShadowMapCoordinate,out uint LightmapDataIndex)
```

AST · строки 130–138

```
132 Ветка препроцессора — #if LOCAL_VF_INTERPOLATE_LIGHTMAP_DATA_INDEX
133   Записывает в LightmapDataIndex значение Interpolants.LightmapDataIndex
134   Ветка препроцессора — #else
135     Записывает в LightmapDataIndex значение 0
137 Записывает в ShadowMapCoordinate значение Interpolants.LightMapCoordinate.zw
```

<a id="sym-922989"></a>

## SetLightMapCoordinate

Shaders/Private/LocalVertexFactoryCommon.ush, строка 140 · function

```
void SetLightMapCoordinate(inout FVertexFactoryInterpolantsVSToPS Interpolants,float2 InLightMapCoordinate,float2 InShadowMapCoordinate)
```

AST · строки 140–144

```
142 Записывает в Interpolants.LightMapCoordinate.xy значение InLightMapCoordinate
143 Записывает в Interpolants.LightMapCoordinate.zw значение InShadowMapCoordinate
```

<a id="sym-922990"></a>

## GetTangentToWorld2

Shaders/Private/LocalVertexFactoryCommon.ush, строка 147 · function

```
float4 GetTangentToWorld2(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 147–150

```
149 Возвращает Interpolants.TangentToWorld2
```

<a id="sym-922991"></a>

## GetTangentToWorld0

Shaders/Private/LocalVertexFactoryCommon.ush, строка 152 · function

```
float4 GetTangentToWorld0(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 152–155

```
154 Возвращает Interpolants.TangentToWorld0
```

<a id="sym-922992"></a>

## SetTangents

Shaders/Private/LocalVertexFactoryCommon.ush, строка 157 · function

```
void SetTangents(inout FVertexFactoryInterpolantsVSToPS Interpolants,float3 InTangentToWorld0,float3 InTangentToWorld2,float InTangentToWorldSign)
```

AST · строки 157–164

```
159 Записывает в Interpolants.TangentToWorld0 значение float4(InTangentToWorld0,0)
160 Записывает в Interpolants.TangentToWorld2 значение float4(InTangentToWorld2,InTangentToWorldSign)
161 Ветка препроцессора — #if USE_WORLDVERTEXNORMAL_CENTER_INTERPOLATION
162   Записывает в Interpolants.TangentToWorld2_Center значение Interpolants.TangentToWorld2
```

<a id="sym-922993"></a>

## GetPrimitiveId

Shaders/Private/LocalVertexFactoryCommon.ush, строка 166 · function

```
uint GetPrimitiveId(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 166–179

```
168 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
169   Ветка препроцессора — #if SHADER_USES_PRIMITIVE_UBO
171     Возвращает Interpolants.InstanceId
172     Ветка препроцессора — #else
173       Объявляет — FInstanceSceneData InstanceData = GetInstanceSceneData(Interpolants.InstanceId);
174       Возвращает InstanceData.PrimitiveId
176   Ветка препроцессора — #else
177     Возвращает 0
```

<a id="sym-922994"></a>

## SetSceneData

Shaders/Private/LocalVertexFactoryCommon.ush, строка 181 · function

```
void SetSceneData(inout FVertexFactoryInterpolantsVSToPS Interpolants,FSceneDataIntermediates SceneData)
```

AST · строки 181–191

```
183 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
184   Ветка препроцессора — #if SHADER_USES_PRIMITIVE_UBO
186     Записывает в Interpolants.InstanceId значение SceneData.PrimitiveId
187     Ветка препроцессора — #else
188       Записывает в Interpolants.InstanceId значение SceneData.InstanceId
```

<a id="sym-922995"></a>

## SetLightmapDataIndex

Shaders/Private/LocalVertexFactoryCommon.ush, строка 193 · function

```
void SetLightmapDataIndex(inout FVertexFactoryInterpolantsVSToPS Interpolants,uint LightmapDataIndex)
```

AST · строки 193–198

```
195 Ветка препроцессора — #if LOCAL_VF_INTERPOLATE_LIGHTMAP_DATA_INDEX
196   Записывает в Interpolants.LightmapDataIndex значение LightmapDataIndex
```

<a id="sym-922996"></a>

## SetInstanceLocalToWorld

Shaders/Private/LocalVertexFactoryCommon.ush, строка 201 · function

```
void SetInstanceLocalToWorld(inout FVertexFactoryInterpolantsVSToPS Interpolants,FDFMatrix InstanceLocalToWorld)
```

AST · строки 201–208

```
203 Объявляет — float4x4 InstanceLocalToTranslatedWorld = DFFastToTranslatedWorld(InstanceLocalToWorld, ResolvedView.PrevPreViewTranslation);
204 Объявляет — float4x4 InstanceLocalToTranslatedWorldT = transpose(InstanceLocalToTranslatedWorld);
205 Записывает в Interpolants.InstanceLocalToWorld[0] значение InstanceLocalToTranslatedWorldT[0]
206 Записывает в Interpolants.InstanceLocalToWorld[1] значение InstanceLocalToTranslatedWorldT[1]
207 Записывает в Interpolants.InstanceLocalToWorld[2] значение InstanceLocalToTranslatedWorldT[2]
```

<a id="sym-922997"></a>

## GetInstanceLocalToWorld

Shaders/Private/LocalVertexFactoryCommon.ush, строка 210 · function

```
FDFMatrix GetInstanceLocalToWorld(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 210–214

```
212 Объявляет — float4x4 InstanceLocalToTranslatedWorld = transpose(float4x4(Interpolants.InstanceLocalToWorld[0], Interpolants.InstanceLocalToWorld[1], Interpolants.InstanceLocalToWorld[2], float4(0.0f, 0.0f, 0.0f, 1.0f)));
213 Возвращает DFMultiplyAffineTranslation(InstanceLocalToTranslatedWorld, DFNegate(ResolvedView.PrevPreViewTranslation))
```

<a id="sym-922998"></a>

## SetInstanceWorldToLocal

Shaders/Private/LocalVertexFactoryCommon.ush, строка 219 · function

```
void SetInstanceWorldToLocal(inout FVertexFactoryInterpolantsVSToPS Interpolants,FDFInverseMatrix InstanceWorldToLocal)
```

AST · строки 219–226

```
221 Объявляет — float4x4 InstanceTranslatedWorldToLocal = DFFastToTranslatedWorld(InstanceWorldToLocal, ResolvedView.PrevPreViewTranslation);
222 Объявляет — float4x4 InstanceTranslatedWorldToLocalT = transpose(InstanceTranslatedWorldToLocal);
223 Записывает в Interpolants.InstanceWorldToLocal[0] значение InstanceTranslatedWorldToLocalT[0]
224 Записывает в Interpolants.InstanceWorldToLocal[1] значение InstanceTranslatedWorldToLocalT[1]
225 Записывает в Interpolants.InstanceWorldToLocal[2] значение InstanceTranslatedWorldToLocalT[2]
```

<a id="sym-922999"></a>

## GetInstanceWorldToLocal

Shaders/Private/LocalVertexFactoryCommon.ush, строка 228 · function

```
FDFInverseMatrix GetInstanceWorldToLocal(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 228–232

```
230 Объявляет — float4x4 InstanceTranslatedWorldToLocal = transpose(float4x4(Interpolants.InstanceWorldToLocal[0], Interpolants.InstanceWorldToLocal[1], Interpolants.InstanceWorldToLocal[2], float4(0.0f, 0.0f, 0.0f, 1.0f)));
231 Возвращает DFMultiplyTranslationAffine(ResolvedView.PrevPreViewTranslation, InstanceTranslatedWorldToLocal)
```

<a id="sym-923000"></a>

## EncodeLumenDiffuseLighting

Shaders/Private/Lumen/LumenBufferEncoding.ush, строка 13 · function

```
void EncodeLumenDiffuseLighting(FTwoBandSHVectorRGB SH,out float4 Vector0,out float4 Vector1)
```

AST · строки 13–37

```
16 Записывает в Vector0 значение float4(SH.R.V.x, SH.G.V.x, SH.B.V.x, 0)
19 Объявляет — float3 LuminanceWeights = LuminanceFactors();
21 Объявляет — float3 Coefficient0 = float3(SH.R.V.y, SH.G.V.y, SH.B.V.y);
22 Объявляет — float3 Coefficient1 = float3(SH.R.V.z, SH.G.V.z, SH.B.V.z);
23 Объявляет — float3 Coefficient2 = float3(SH.R.V.w, SH.G.V.w, SH.B.V.w);
25 Объявляет — float3 DirectionalCoefficients = float3(dot(Coefficient0, LuminanceWeights), dot(Coefficient1, LuminanceWeights), dot(Coefficient2, LuminanceWeights));
26 Объявляет — float MaxAmbientComponent = max(Vector0.x, max(Vector0.y, Vector0.z));
29 Объявляет — float4 NormalizationScale0 = float4( 0.282095f / 0.488603f, 0.282095f / 0.488603f, 0.282095f / 0.488603f, 0.282095f / 1.092548f);
35 Объявляет — float3 NormalizedDirectionalCoefficients = DirectionalCoefficients * (NormalizationScale0.xyz / max(MaxAmbientComponent, .0001f));
36 Записывает в Vector1 значение float4(saturate(NormalizedDirectionalCoefficients * .5f + .5f), 0)
```

