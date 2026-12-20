# Записи 928001–929000

[По модулям](README.md) · [Предыдущий том](symbols-0928.md) · [Следующий том](symbols-0930.md)

<a id="sym-928001"></a>

## SMAAResolvePS

Shaders/Private/SMAA/SMAA.ush, строка 1335 · function

```
float4 SMAAResolvePS(float2 texcoord,SMAATexture2D (currentColorTex),SMAATexture2D (previousColorTex),SMAATexture2D (velocityTex))
```

AST · строки 1335–1365

```
1342 Ветка препроцессора — #if SMAA_REPROJECTION
1345   Объявляет — float2 velocity = -SMAA_DECODE_VELOCITY(SMAASamplePoint(velocityTex, texcoord).rg);
1348   Объявляет — float4 current = SMAASamplePoint(currentColorTex, texcoord);
1351   Объявляет — float4 previous = SMAASamplePoint(previousColorTex, texcoord + velocity);
1354   Объявляет — float delta = abs(current.a * current.a - previous.a * previous.a) / 5.0;
1355   Объявляет — float weight = 0.5 * saturate(1.0 - sqrt(delta) * SMAA_REPROJECTION_WEIGHT_SCALE);
1358   Возвращает lerp(current, previous, weight)
1359   Ветка препроцессора — #else
1361     Объявляет — float4 current = SMAASamplePoint(currentColorTex, texcoord);
1362     Объявляет — float4 previous = SMAASamplePoint(previousColorTex, texcoord);
1363     Возвращает lerp(current, previous, 0.5)
```

<a id="sym-928002"></a>

## SMAASeparatePS

Shaders/Private/SMAA/SMAA.ush, строка 1371 · function

```
void SMAASeparatePS(float4 position,float2 texcoord,out float4 target0,out float4 target1,SMAATexture2DMS2 (colorTexMS))
```

AST · строки 1371–1379

```
1376 Объявляет — int2 pos = int2(position.xy);
1377 Записывает в target0 значение SMAALoad(colorTexMS, pos, 0)
1378 Записывает в target1 значение SMAALoad(colorTexMS, pos, 1)
```

<a id="sym-928003"></a>

## StereoSetupVS

Shaders/Private/SMAA/SMAABlendingWeightCalculationShader.usf, строка 29 · prototype

```
StereoSetupVS(StereoInput,StereoOutput)
```

Вхождение вызова · строки 29–29

```
29 В теле другой функции вызывается StereoSetupVS(StereoInput, StereoOutput). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928004"></a>

## SCREEN_PASS_TEXTURE_VIEWPORT

Shaders/Private/SMAA/SMAACommon.ush, строка 6 · prototype

```
SCREEN_PASS_TEXTURE_VIEWPORT(Input)
```

[Одноимённые определения макроса](macros.md#macro-1765)

<a id="sym-928005"></a>

## StereoSetupVS

Shaders/Private/SMAA/SMAADebugVisualization.usf, строка 35 · prototype

```
StereoSetupVS(StereoInput,StereoOutput)
```

Вхождение вызова · строки 35–35

```
35 В теле другой функции вызывается StereoSetupVS(StereoInput, StereoOutput). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928006"></a>

## StereoSetupVS

Shaders/Private/SMAA/SMAAEdgeDetectionShader.usf, строка 27 · prototype

```
StereoSetupVS(StereoInput,StereoOutput)
```

Вхождение вызова · строки 27–27

```
27 В теле другой функции вызывается StereoSetupVS(StereoInput, StereoOutput). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928007"></a>

## StereoSetupVS

Shaders/Private/SMAA/SMAANeighborhoodBlendingShader.usf, строка 31 · prototype

```
StereoSetupVS(StereoInput,StereoOutput)
```

Вхождение вызова · строки 31–31

```
31 В теле другой функции вызывается StereoSetupVS(StereoInput, StereoOutput). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928008"></a>

## GetSourceSubsurfaceProfileTexture

Shaders/Private/SSProfilePreIntegratedMobile.usf, строка 16 · function

```
float4 GetSourceSubsurfaceProfileTexture(uint InSampleIndex,uint InSubsurfaceProfileInt)
```

Возвращает результат GetSubsurfaceProfileTexture с аргументами SourceSSProfilesTexture, SourceSSProfilesSampler, SourceSSProfilesTextureSizeAndInvSize, InSampleIndex, InSubsurfaceProfileInt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает GetSubsurfaceProfileTexture(SourceSSProfilesTexture, SourceSSProfilesSampler, SourceSSProfilesTextureSizeAndInvSize, InSampleIndex, InSubsurfaceProfileInt)
```

<a id="sym-928009"></a>

## IsSubsurfaceProfileUseBurley

Shaders/Private/SSProfilePreIntegratedMobile.usf, строка 21 · function

```
bool IsSubsurfaceProfileUseBurley()
```

AST · строки 21–27

```
24 Объявляет — float Type = GetSourceSubsurfaceProfileTexture(SSSS_BOUNDARY_COLOR_BLEED_OFFSET, SourceSubsurfaceProfileInt).a;
26 Возвращает abs(Type - SSS_TYPE_BURLEY) < 0.01f
```

<a id="sym-928010"></a>

## BurleyUnit

Shaders/Private/SSProfilePreIntegratedMobile.usf, строка 29 · function

```
float3 BurleyUnit(float Angle,float3 Sharpness)
```

Возвращает результат exp с аргументами Sharpness * Angle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает exp(Sharpness * Angle)
```

<a id="sym-928011"></a>

## IntegralCosineWithExponent

Shaders/Private/SSProfilePreIntegratedMobile.usf, строка 35 · function

```
float3 IntegralCosineWithExponent(float Angle,float SinAngle,float CosAngle,float3 Sharpness)
```

AST · строки 35–38

```
37 Возвращает (SinAngle + Sharpness * CosAngle) * BurleyUnit(Angle, Sharpness) / (1 + Sharpness * Sharpness)
```

<a id="sym-928012"></a>

## IntegralSineWithExponent

Shaders/Private/SSProfilePreIntegratedMobile.usf, строка 41 · function

```
float3 IntegralSineWithExponent(float Angle,float SinAngle,float CosAngle,float3 Sharpness)
```

AST · строки 41–44

```
43 Возвращает (-CosAngle + Sharpness * SinAngle) * BurleyUnit(Angle, Sharpness) / (1 + Sharpness * Sharpness)
```

<a id="sym-928013"></a>

## ApproximationRingIntegralOfBurleyDiffusion

Shaders/Private/SSProfilePreIntegratedMobile.usf, строка 47 · function

```
float3 ApproximationRingIntegralOfBurleyDiffusion(float Angle,float SinAngle,float CosAngle,float Theta,float CosTheta,float SinTheta,float3 BurleyA,float3 BurleyB)
```

AST · строки 47–51

```
49 Возвращает CosTheta * (IntegralCosineWithExponent(Angle, SinAngle, CosAngle, BurleyA) + IntegralCosineWithExponent(Angle, SinAngle, CosAngle, BurleyB)) -SinTheta * (IntegralSineWithExponent(Angle, SinAngle, CosAngle, BurleyA) + IntegralSineWithExponent(Angle, SinAngle, CosAngle, BurleyB))
```

<a id="sym-928014"></a>

## IntegralBurleyUnit

Shaders/Private/SSProfilePreIntegratedMobile.usf, строка 53 · function

```
float3 IntegralBurleyUnit(float Angle,float3 Sharpness)
```

AST · строки 53–56

```
55 Возвращает (1 / Sharpness) * BurleyUnit(Angle, Sharpness)
```

<a id="sym-928015"></a>

## IntegralBurleyDiffusion

Shaders/Private/SSProfilePreIntegratedMobile.usf, строка 58 · function

```
float3 IntegralBurleyDiffusion(float Angle,float3 BurleyA,float3 BurleyB)
```

AST · строки 58–61

```
60 Возвращает IntegralBurleyUnit(Angle, BurleyA) + IntegralBurleyUnit(Angle, BurleyB)
```

<a id="sym-928016"></a>

## GetIrradianceFromBurleyDiffusionOnRing

Shaders/Private/SSProfilePreIntegratedMobile.usf, строка 63 · function

```
float4 GetIrradianceFromBurleyDiffusionOnRing(float4 SurfaceAlbedo,float4 DiffuseMeanFreePath,float Curvature,float Theta,float CosTheta,float SinTheta)
```

AST · строки 63–113

```
65 Объявляет — const float HalfPI = PI * 0.5f;
67 Объявляет — float3 S3D = GetScalingFactor3D(SurfaceAlbedo.xyz);
73 Объявляет — float3 BurleyA = (-1.0f * S3D / (DiffuseMeanFreePath.xyz * Curvature)) * 2.0f / PI;
75 Объявляет — float3 BurleyB = BurleyA / 3.0f;
78 Объявляет — float3 IntegralOnRing = 2 * (IntegralBurleyDiffusion(PI, BurleyA, BurleyB) - IntegralBurleyDiffusion(0.0f, BurleyA, BurleyB));
80 Объявляет — float3 IntegralOnNegativeAngle, IntegralOnPositiveAngle, BurleyDiffuse;
81 Если (Theta <= HalfPI)
84   Объявляет — float AngleStart = -(HalfPI + Theta);
85   Записывает в IntegralOnNegativeAngle значение ApproximationRingIntegralOfBurleyDiffusion(0.0f, 0.0f, 1.0f, Theta, CosTheta, SinTheta, -BurleyA, -BurleyB) - ApproximationRingIntegralOfBurleyDiffusion(AngleStart, sin(AngleStart), cos(AngleStart), Theta, CosTheta, SinTheta, -BurleyA, -BurleyB)
88   Объявляет — float AngleEnd = HalfPI - Theta;
89   Записывает в IntegralOnPositiveAngle значение ApproximationRingIntegralOfBurleyDiffusion(AngleEnd, sin(AngleEnd), cos(AngleEnd), Theta, CosTheta, SinTheta, BurleyA, BurleyB) - ApproximationRingIntegralOfBurleyDiffusion(0.0f, 0.0f, 1.0f, Theta, CosTheta, SinTheta, BurleyA, BurleyB)
92 Иначе
95   Объявляет — float AngleEnd = HalfPI - Theta;
96   Записывает в IntegralOnNegativeAngle значение ApproximationRingIntegralOfBurleyDiffusion(AngleEnd, sin(AngleEnd), cos(AngleEnd), Theta, CosTheta, SinTheta, -BurleyA, -BurleyB) - ApproximationRingIntegralOfBurleyDiffusion(-PI, 0.0f, -1.0f, Theta, CosTheta, SinTheta, -BurleyA, -BurleyB)
99   Объявляет — float AngleStart = HalfPI * 3 - Theta;
100   Записывает в IntegralOnPositiveAngle значение ApproximationRingIntegralOfBurleyDiffusion(PI, 0.0f, -1.0f, Theta, CosTheta, SinTheta, BurleyA, BurleyB) - ApproximationRingIntegralOfBurleyDiffusion(AngleStart, sin(AngleStart), cos(AngleStart), Theta, CosTheta, SinTheta, BurleyA, BurleyB)
104 Записывает в BurleyDiffuse значение (IntegralOnNegativeAngle + IntegralOnPositiveAngle) / IntegralOnRing
112 Возвращает float4(BurleyDiffuse, 1.0f)
```

<a id="sym-928017"></a>

## CompressN

Shaders/Private/SSRT/SSRTDiffuseIndirect.usf, строка 151 · function

```
uint CompressN(float3 N)
```

AST · строки 151–156

```
154 Объявляет — uint3 K = uint3(saturate(N * 0.5 + 0.5) * 255.0);
155 Возвращает uint(K.x << 0 | K.y << 8 | K.z << 16)
```

<a id="sym-928018"></a>

## DecompressN

Shaders/Private/SSRT/SSRTDiffuseIndirect.usf, строка 158 · function

```
float3 DecompressN(uint EncodedN)
```

AST · строки 158–166

```
160 Объявляет — uint3 K;
161 Записывает в K.x значение (EncodedN >> 0) & 0xFF
162 Записывает в K.y значение (EncodedN >> 8) & 0xFF
163 Записывает в K.z значение (EncodedN >> 16) & 0xFF
165 Возвращает float3(K) * (2.0 / 255.0) - 1.0
```

<a id="sym-928019"></a>

## DecodeGroupPixelOffset

Shaders/Private/SSRT/SSRTDiffuseIndirect.usf, строка 168 · function

```
uint2 DecodeGroupPixelOffset(uint GroupPixelId)
```

AST · строки 168–171

```
170 Возвращает uint2(GroupPixelId % TILE_PIXEL_SIZE_X, (GroupPixelId >> TILE_PIXEL_SIZE_X_LOG) % TILE_PIXEL_SIZE_Y)
```

<a id="sym-928020"></a>

## EncodeGroupPixelOffset

Shaders/Private/SSRT/SSRTDiffuseIndirect.usf, строка 173 · function

```
uint EncodeGroupPixelOffset(uint2 GroupPixelOffset)
```

AST · строки 173–176

```
175 Возвращает GroupPixelOffset.x | (GroupPixelOffset.y << TILE_PIXEL_SIZE_X_LOG)
```

<a id="sym-928021"></a>

## ComputePixelPosition

Shaders/Private/SSRT/SSRTDiffuseIndirect.usf, строка 178 · function

```
uint2 ComputePixelPosition(uint2 GroupId,uint2 GroupPixelOffset)
```

AST · строки 178–181

```
180 Возвращает GroupId * uint2(TILE_PIXEL_SIZE_X, TILE_PIXEL_SIZE_Y) + GroupPixelOffset
```

<a id="sym-928022"></a>

## UpdateLane2DCoordinateInformations

Shaders/Private/SSRT/SSRTDiffuseIndirect.usf, строка 183 · function

```
void UpdateLane2DCoordinateInformations(uint2 PixelPosition,inout float2 BufferUV,inout float2 ScreenPos,inout float2 FullResPixelPosition)
```

AST · строки 183–194

```
189 Записывает в FullResPixelPosition значение PixelPosition * PixelPositionToFullResPixel + FullResPixelOffset
192 Записывает в BufferUV значение FullResPixelPosition * View.BufferSizeAndInvSize.zw
193 Записывает в ScreenPos значение ViewportUVToScreenPos(FullResPixelPosition * View.ViewSizeAndInvSize.zw)
```

<a id="sym-928023"></a>

## ComputeTranslatedWorldPositions

Shaders/Private/SSRT/SSRTDiffuseIndirect.usf, строка 196 · function

```
float3 ComputeTranslatedWorldPositions(float2 ScreenPos,float SceneDepth)
```

AST · строки 196–199

```
198 Возвращает mul(float4(GetScreenPositionForProjectionType(ScreenPos, SceneDepth), SceneDepth, 1), View.ScreenToTranslatedWorld).xyz
```

<a id="sym-928024"></a>

## ComputePixelPosition

Shaders/Private/SSRT/SSRTDiffuseIndirect.usf, строка 201 · function

```
uint2 ComputePixelPosition(float3 TranslatedWorldPosition)
```

AST · строки 201–207

```
203 Объявляет — float4 ClipPosition = mul(float4(TranslatedWorldPosition, 1), View.TranslatedWorldToClip);
204 Объявляет — float2 ScreenPos = ClipPosition.xy * rcp(ClipPosition.w);
205 Объявляет — float2 ViewportUV = ScreenPosToViewportUV(ScreenPos);
206 Возвращает uint2(ViewportUV * View.ViewSizeAndInvSize.xy)
```

<a id="sym-928025"></a>

## ComputeSceneDepth

Shaders/Private/SSRT/SSRTDiffuseIndirect.usf, строка 209 · function

```
float ComputeSceneDepth(float3 TranslatedWorldPosition)
```

AST · строки 209–213

```
212 Возвращает mul(float4(TranslatedWorldPosition, 1.0), View.TranslatedWorldToView).z
```

<a id="sym-928026"></a>

## ComputeRandomSeed

Shaders/Private/SSRT/SSRTDiffuseIndirect.usf, строка 215 · function

```
uint2 ComputeRandomSeed(uint2 PixelPosition)
```

AST · строки 215–218

```
217 Возвращает Rand3DPCG16(int3(PixelPosition, View.StateFrameIndexMod8)).xy
```

<a id="sym-928027"></a>

## ComputeL

Shaders/Private/SSRT/SSRTDiffuseIndirect.usf, строка 220 · function

```
float3 ComputeL(float3 N,float2 E)
```

AST · строки 220–229

```
222 Объявляет — float3x3 TangentBasis = GetTangentBasis(N);
223 Ветка препроцессора — #if 1
224   Объявляет — float3 TangentL = CosineSampleHemisphereConcentric(E).xyz;
225   Ветка препроцессора — #else
226     Объявляет — float3 TangentL = CosineSampleHemisphere(E).xyz;
228 Возвращает mul(TangentL, TangentBasis)
```

<a id="sym-928028"></a>

## UpdateLane2DCoordinateInformations

Shaders/Private/SSRT/SSRTDiffuseIndirect.usf, строка 263 · prototype

```
UpdateLane2DCoordinateInformations(PixelPosition,BufferUV,ScreenPos,FullResPixelPosition)
```

Вхождение вызова · строки 263–263

```
263 В теле другой функции вызывается UpdateLane2DCoordinateInformations(PixelPosition, /* out */ BufferUV, /* out */ ScreenPos, /* out */ FullResPixelPosition). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928029"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/SSRT/SSRTDiffuseIndirect.usf, строка 309 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-928030"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/SSRT/SSRTDiffuseIndirect.usf, строка 347 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-928031"></a>

## UpdateLane2DCoordinateInformations

Shaders/Private/SSRT/SSRTDiffuseIndirect.usf, строка 391 · prototype

```
UpdateLane2DCoordinateInformations(PixelPosition,BufferUV,ScreenPos,FullResPixelPosition)
```

Вхождение вызова · строки 391–391

```
391 В теле другой функции вызывается UpdateLane2DCoordinateInformations(PixelPosition, /* out */ BufferUV, /* out */ ScreenPos, /* out */ FullResPixelPosition). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928032"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/SSRT/SSRTDiffuseIndirect.usf, строка 534 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-928033"></a>

## ComputeTranslatedWorldPosition

Shaders/Private/SSRT/SSRTPrevFrameReduction.usf, строка 60 · function

```
float3 ComputeTranslatedWorldPosition(float2 ScreenPosition,float WorldDepth,bool bIsPrevFrame)
```

AST · строки 60–71

```
62 Объявляет — float4 ClipPosition = float4(GetScreenPositionForProjectionType(ScreenPosition, WorldDepth), WorldDepth, 1);
64 Если (bIsPrevFrame)
66   Объявляет — float3 PreViewTranslationOffset = DFFastLocalSubtractDemote(PrimaryView.PreViewTranslation, PrimaryView.PrevPreViewTranslation);
67   Возвращает mul(ClipPosition, View.PrevScreenToTranslatedWorld).xyz + PreViewTranslationOffset
70 Возвращает mul(ClipPosition, View.ScreenToTranslatedWorld).xyz
```

<a id="sym-928034"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/SSRT/SSRTPrevFrameReduction.usf, строка 245 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-928035"></a>

## PrintSample

Shaders/Private/SSRT/SSRTRayCast.ush, строка 30 · function

```
void PrintSample(float4 InHZBUvFactorAndInvFactor,float2 HZBUV,float4 DebugColor)
```

AST · строки 30–40

```
35 Обновляет HZBUV.xy операцией *= с InHZBUvFactorAndInvFactor.zw
37 Объявляет — uint2 Position = HZBUV.xy * View.ViewSizeAndInvSize.xy;
39 Записывает в ScreenSpaceRayTracingDebugOutput[Position] значение DebugColor
```

<a id="sym-928036"></a>

## GetStepScreenFactorToClipAtScreenEdge

Shaders/Private/SSRT/SSRTRayCast.ush, строка 46 · function

```
float GetStepScreenFactorToClipAtScreenEdge(float2 RayStartScreen,float2 RayStepScreen)
```

AST · строки 46–56

```
49 Объявляет — const float RayStepScreenInvFactor = 0.5 * length(RayStepScreen);
50 Объявляет — const float2 S = 1 - max(abs(RayStepScreen + RayStartScreen * RayStepScreenInvFactor) - RayStepScreenInvFactor, 0.0f) / abs(RayStepScreen);
53 Объявляет — const float RayStepFactor = min(S.x, S.y) / RayStepScreenInvFactor;
55 Возвращает RayStepFactor
```

<a id="sym-928037"></a>

## InitScreenSpaceRayFromWorldSpace

Shaders/Private/SSRT/SSRTRayCast.ush, строка 69 · function

```
FSSRTRay InitScreenSpaceRayFromWorldSpace(float3 RayOriginTranslatedWorld,float3 WorldRayDirection,float WorldTMax,float SceneDepth,float SlopeCompareToleranceScale,const bool bExtendRayToScreenBorder,out bool bRayWasClipped,const float WorldTMaxClamp=1000000)
```

AST · строки 69–121

```
79 Записывает в WorldTMax значение min(WorldTMax, WorldTMaxClamp)
81 Объявляет — float3 ViewRayDirection = mul(float4(WorldRayDirection, 0.0), View.TranslatedWorldToView).xyz;
83 Объявляет — float RayEndWorldDistance = ViewRayDirection.z < 0.0 ? min(-0.95 * SceneDepth / ViewRayDirection.z, WorldTMax) : WorldTMax;
85 Объявляет — float3 RayEndWorld = RayOriginTranslatedWorld + WorldRayDirection * RayEndWorldDistance;
87 Объявляет — float4 RayStartClip = mul(float4(RayOriginTranslatedWorld, 1.0), View.TranslatedWorldToClip);
88 Объявляет — float4 RayEndClip = mul(float4(RayEndWorld, 1.0), View.TranslatedWorldToClip);
90 Объявляет — float3 RayStartScreen = RayStartClip.xyz * rcp(RayStartClip.w);
91 Объявляет — float3 RayEndScreen = RayEndClip.xyz * rcp(RayEndClip.w);
93 Объявляет — float4 RayDepthClip = RayStartClip + mul(float4(0, 0, RayEndWorldDistance, 0), View.ViewToClip);
94 Объявляет — float3 RayDepthScreen = RayDepthClip.xyz * rcp(RayDepthClip.w);
96 Объявляет — FSSRTRay Ray;
97 Записывает в Ray.RayStartScreen значение RayStartScreen
98 Записывает в Ray.RayStepScreen значение RayEndScreen - RayStartScreen
100 Объявляет — float ClipToScreenFactor = GetStepScreenFactorToClipAtScreenEdge(RayStartScreen.xy, Ray.RayStepScreen.xy);
101 Если (!bExtendRayToScreenBorder)
103   Записывает в bRayWasClipped значение ClipToScreenFactor < 1.0 || RayEndWorldDistance != WorldTMax
104   Записывает в ClipToScreenFactor значение min(ClipToScreenFactor, 1.0)
106 Иначе
108   Записывает в bRayWasClipped значение true
111 Обновляет Ray.RayStepScreen операцией *= с ClipToScreenFactor
112 Если (IsOrthoProjection())
114   Записывает в Ray.CompareTolerance значение max(0, (RayStartScreen.z - RayDepthScreen.z) * SlopeCompareToleranceScale)
116 Иначе
118   Записывает в Ray.CompareTolerance значение max(abs(Ray.RayStepScreen.z), (RayStartScreen.z - RayDepthScreen.z) * SlopeCompareToleranceScale)
120 Возвращает Ray
```

<a id="sym-928038"></a>

## ApplyProjMatrix

Shaders/Private/SSRT/SSRTRayCast.ush, строка 123 · function

```
float4 ApplyProjMatrix(float4 V)
```

AST · строки 123–129

```
125 Возвращает float4( V.xy * float2(View.ViewToClip[0][0],View.ViewToClip[1][1]), V.z * View.ViewToClip[2][2] + V.w * View.ViewToClip[3][2], V.z)
```

<a id="sym-928039"></a>

## InitScreenSpaceRay

Shaders/Private/SSRT/SSRTRayCast.ush, строка 133 · function

```
FSSRTRay InitScreenSpaceRay(float2 ScreenPos,float DeviceZ,float3 ViewRayDirection)
```

AST · строки 133–168

```
138 Объявляет — float3 RayStartScreen = float3(ScreenPos, DeviceZ);
144 Объявляет — float4 RayEndClip = ApplyProjMatrix(float4(ViewRayDirection, 0)) + float4(RayStartScreen, 1);
146 Объявляет — float3 RayEndScreen = RayEndClip.xyz * rcp(RayEndClip.w);
152 Объявляет — float3 RayDepthScreen = 0.5 * (RayStartScreen + mul(float4(0, 0, 1, 0), View.ViewToClip).xyz);
154 Объявляет — FSSRTRay Ray;
155 Записывает в Ray.RayStartScreen значение RayStartScreen
156 Записывает в Ray.RayStepScreen значение RayEndScreen - RayStartScreen
158 Обновляет Ray.RayStepScreen операцией *= с GetStepScreenFactorToClipAtScreenEdge(RayStartScreen.xy, Ray.RayStepScreen.xy)
161 Ветка препроцессора — #if IS_SSGI_SHADER
162   Записывает в Ray.CompareTolerance значение max(abs(Ray.RayStepScreen.z), (RayStartScreen.z - RayDepthScreen.z) * 2)
163   Ветка препроцессора — #else
164     Записывает в Ray.CompareTolerance значение max(abs(Ray.RayStepScreen.z), (RayStartScreen.z - RayDepthScreen.z) * 4)
167 Возвращает Ray
```

<a id="sym-928040"></a>

## CreateDefaultCastSettings

Shaders/Private/SSRT/SSRTRayCast.ush, строка 193 · function

```
FSSRTCastingSettings CreateDefaultCastSettings()
```

AST · строки 193–200

```
195 Объявляет — FSSRTCastingSettings Settings;
196 Записывает в Settings.bUseTileInfo значение false
197 Записывает в Settings.bStopWhenUncertain значение false
198 Записывает в Settings.TileInfos значение (FSSRTTileInfos)0
199 Возвращает Settings
```

<a id="sym-928041"></a>

## ComputeRayDirectionId

Shaders/Private/SSRT/SSRTRayCast.ush, строка 202 · function

```
uint ComputeRayDirectionId(FSSRTRay Ray)
```

AST с фрагментами · строки 202–252

```
204 Объявляет — float2 RayStepPixel = Ray.RayStepScreen.xy * View.ViewSizeAndInvSize.xy;
207 Записывает в RayStepPixel.y значение -RayStepPixel.y
210 Объявляет — float RayDirection = atan2(-RayStepPixel.y, -RayStepPixel.x) + PI;
212 Объявляет — uint DirectionId;
213 Ветка препроцессора — #if SSRT_DIRECTIONALITY_DIVISION == 8
214   Объявляет — FLATTEN if (RayDirection < (0.5 * 2 * PI / SSRT_DIRECTIONALITY_DIVISION) || RayDirection >(7.5 * 2 * PI / SSRT_DIRECTIONALITY_DIVISION))
217   Записывает в DirectionId значение 0
219   Объявляет — else if (RayDirection < (1.5 * 2 * PI / SSRT_DIRECTIONALITY_DIVISION))
221   Записывает в DirectionId значение 1
223   Объявляет — else if (RayDirection < (2.5 * 2 * PI / SSRT_DIRECTIONALITY_DIVISION))
225   Записывает в DirectionId значение 2
227   Объявляет — else if (RayDirection < (3.5 * 2 * PI / SSRT_DIRECTIONALITY_DIVISION))
229   Записывает в DirectionId значение 3
231   Объявляет — else if (RayDirection < (4.5 * 2 * PI / SSRT_DIRECTIONALITY_DIVISION))
233   Записывает в DirectionId значение 4
235   Объявляет — else if (RayDirection < (5.5 * 2 * PI / SSRT_DIRECTIONALITY_DIVISION))
237   Записывает в DirectionId значение 5
239   Объявляет — else if (RayDirection < (6.5 * 2 * PI / SSRT_DIRECTIONALITY_DIVISION))
241   Записывает в DirectionId значение 6
243   Операция — else { DirectionId = 7; }
247   Ветка препроцессора — #else
248     Операция — #error Need to update this code.
251 Возвращает DirectionId
```

<a id="sym-928042"></a>

## CastScreenSpaceRay

Shaders/Private/SSRT/SSRTRayCast.ush, строка 255 · function

```
void CastScreenSpaceRay(Texture2D Texture,SamplerState Sampler,float StartMipLevel,FSSRTCastingSettings CastSettings,FSSRTRay Ray,float Roughness,uint NumSteps,float StepOffset,float4 InHZBUvFactorAndInvFactor,bool bDebugPrint,out float3 DebugOutput,out float3 OutHitUVz,out float Level,out bool bFoundHit,out bool bUncertain)
```

AST с фрагментами · строки 255–627

```
270 Записывает в DebugOutput значение 0
272 Объявляет — const float3 RayStartScreen = Ray.RayStartScreen;
273 Объявляет — const float3 RayStepScreen = Ray.RayStepScreen;
275 Объявляет — float3 RayStartUVz = float3( (RayStartScreen.xy * float2( 0.5, -0.5 ) + 0.5) * InHZBUvFactorAndInvFactor.xy, RayStartScreen.z );
276 Объявляет — float3 RayStepUVz = float3( RayStepScreen.xy * float2( 0.5, -0.5 ) * InHZBUvFactorAndInvFactor.xy, RayStepScreen.z );
278 Объявляет — const float Step = 1.0 / NumSteps;
279 Объявляет — float CompareTolerance = Ray.CompareTolerance * Step;
281 Объявляет — float LastDiff = 0;
282 Записывает в Level значение StartMipLevel
286 Обновляет RayStepUVz операцией *= с Step
287 Объявляет — float3 RayUVz = RayStartUVz + RayStepUVz * StepOffset;
288 Ветка препроцессора — #if IS_SSGI_SHADER && SSGI_TRACE_CONE
289   Записывает в RayUVz значение RayStartUVz
292 Ветка препроцессора — #if DEBUG_SSRT
294   Если (bDebugPrint)
295     Вызывает PrintSample(InHZBUvFactorAndInvFactor, RayStartUVz.xy, float4(1, 0, 0, 1))
299 Объявляет — float4 MultipleSampleDepthDiff;
300 Объявляет — bool4 bMultipleSampleHit;
302 Ветка препроцессора — #if IS_SSGI_SHADER && SSGI_TRACE_CONE
303   Объявляет — const float ConeAngle = PI / 4;
304   Объявляет — const float d = 1;
305   Объявляет — const float r = d * sin(0.5 * ConeAngle);
306   Объявляет — const float Exp = 1.6;
307   Объявляет — const float ExpLog2 = log2(Exp);
308   Объявляет — const float MaxPower = exp2(log2(Exp) * (NumSteps + 1.0)) - 0.9;
316 Объявляет — uint MaxIteration = NumSteps;
317 Если (CastSettings.bUseTileInfo)
319   Объявляет — uint DirectionId = ComputeRayDirectionId(Ray);
321   Объявляет — float DirectionAndle = float(DirectionId) * (2 * PI * rcp(float(SSRT_DIRECTIONALITY_DIVISION)));
323   Объявляет — float2 RayPixelDirection = float2(cos(DirectionAndle), sin(DirectionAndle));
327   Объявляет — float2 cr = ScreenPosToViewportUV(RayStartScreen.xy) * View.ViewSizeAndInvSize.xy;
328   Объявляет — float2 cre = ScreenPosToViewportUV(RayStartScreen.xy + RayStepScreen.xy) * View.ViewSizeAndInvSize.xy;
331   Объявляет — float xr = dot(cr, RayPixelDirection) * View.ViewSizeAndInvSize.z;
332   Объявляет — float xre = dot(cre, RayPixelDirection) * View.ViewSizeAndInvSize.z;
333   Объявляет — float dr = RayStartScreen.z;
334   Объявляет — float ar = RayStepScreen.z * View.ViewSizeAndInvSize.x / dot(RayStepScreen.xy * float2(0.5, -0.5) * View.ViewSizeAndInvSize.xy, RayPixelDirection);
336   Объявляет — float2 cc = CastSettings.TileInfos.Coord * SSRT_TILE_RES_DIVISOR + SSRT_TILE_RES_DIVISOR / 2;
337   Объявляет — float2 c0 = cc - sign(RayPixelDirection) * float(SSRT_TILE_RES_DIVISOR / 2);
338   Объявляет — float2 c1 = cc + sign(RayPixelDirection) * float(SSRT_TILE_RES_DIVISOR / 2);
339   Объявляет — float x0 = dot(c0, RayPixelDirection) * View.ViewSizeAndInvSize.z;
340   Объявляет — float x1 = dot(c1, RayPixelDirection) * View.ViewSizeAndInvSize.z;
343   Объявляет — float af = CastSettings.TileInfos.Directionality[DirectionId];
344   Объявляет — float df = CastSettings.TileInfos.ClosestDeviceZ;
345   Объявляет — float xf = af > 0.0 ? x0 : x1;
348   Объявляет — uint UsefulMaxIteration;
350   Объявляет — float adiff = ar - af;
353   Объявляет — FLATTEN if (ar > af)
356   Объявляет — float x = (df - dr + xr * ar - xf * af) / adiff;
359   Объявляет — float UseFulPercent = saturate((x - xr) / (xre - xr));
361   Записывает в UsefulMaxIteration значение clamp(uint(NumSteps * UseFulPercent), 0, NumSteps)
363   Операция — else { UsefulMaxIteration = NumSteps
370 Ветка препроцессора — #if COMPILER_SUPPORTS_WAVE_MINMAX && 0
371   Записывает в MaxIteration значение ToScalarMemory(WaveActiveMax(UsefulMaxIteration))
372   Ветка препроцессора — #else
373     Записывает в MaxIteration значение UsefulMaxIteration
376 Записывает в DebugOutput.x значение float(MaxIteration) / float(NumSteps)
```

<a id="sym-928043"></a>

## RayCast

Shaders/Private/SSRT/SSRTRayCast.ush, строка 630 · function

```
bool RayCast(Texture2D Texture,SamplerState Sampler,float3 RayOriginTranslatedWorld,float3 RayDirection,float Roughness,float SceneDepth,uint NumSteps,float StepOffset,float4 InHZBUvFactorAndInvFactor,bool bDebugPrint,out float3 OutHitUVz,out float Level)
```

AST · строки 630–672

```
640 Ветка препроцессора — #if IS_SSGI_SHADER
641   Объявляет — float SlopeCompareToleranceScale = 2.0f;
642   Ветка препроцессора — #else
643     Объявляет — float SlopeCompareToleranceScale = 4.0f;
646 Объявляет — bool bRayWasClipped;
647 Объявляет — FSSRTRay Ray = InitScreenSpaceRayFromWorldSpace( RayOriginTranslatedWorld, RayDirection, /* WorldTMax = */ SceneDepth, /* SceneDepth = */ SceneDepth, /* SlopeCompareToleranceScale = */ SlopeCompareToleranceScale, /* bExtendRayToScreenBorder = */ true, /* out */ bRayWasClipped);
655 Объявляет — bool bHit;
656 Объявляет — bool bUncertain;
657 Объявляет — float3 DebugOutput;
658 Вызывает CastScreenSpaceRay( Texture, Sampler, /* StartMipLevel = */ 1.0, CreateDefaultCastSettings(), Ray, Roughness, NumSteps, StepOffset, InHZBUvFactorAndInvFactor, bDebugPrint, /* out */ DebugOutput, /* out */ OutHitUVz, /* out */ Level, /* out */ bHit, /* out */ bUncertain)
671 Возвращает bHit
```

<a id="sym-928044"></a>

## ComputeHitVignetteFromScreenPos

Shaders/Private/SSRT/SSRTRayCast.ush, строка 674 · function

```
float ComputeHitVignetteFromScreenPos(float2 ScreenPos)
```

AST · строки 674–681

```
676 Объявляет — float2 Vignette = saturate(abs(ScreenPos) * 5 - 4);
680 Возвращает SafeSaturate(1.0 - dot(Vignette, Vignette))
```

<a id="sym-928045"></a>

## ReprojectHit

Shaders/Private/SSRT/SSRTRayCast.ush, строка 683 · function

```
void ReprojectHit(float4 PrevScreenPositionScaleBias,float3 HitUVz,out float2 OutPrevUV,out float OutVignette)
```

AST · строки 683–694

```
686 Объявляет — float2 ThisScreen = (HitUVz.xy - View.ScreenPositionScaleBias.wz) / View.ScreenPositionScaleBias.xy;
687 Объявляет — float4 ThisClip = float4( ThisScreen, HitUVz.z, 1 );
688 Объявляет — float4 PrevClip = mul( ThisClip, View.ClipToPrevClip );
689 Объявляет — float2 PrevScreen = PrevClip.xy / PrevClip.w;
690 Объявляет — float2 PrevUV = PrevScreen.xy * PrevScreenPositionScaleBias.xy + PrevScreenPositionScaleBias.zw;
692 Записывает в OutVignette значение min(ComputeHitVignetteFromScreenPos(ThisScreen), ComputeHitVignetteFromScreenPos(PrevScreen))
693 Записывает в OutPrevUV значение PrevUV
```

<a id="sym-928046"></a>

## ReprojectHit

Shaders/Private/SSRT/SSRTRayCast.ush, строка 696 · function

```
void ReprojectHit(float4 PrevScreenPositionScaleBias,Texture2D Texture,SamplerState Sampler,float3 HitUVz,out float2 OutPrevUV,out float OutVignette)
```

AST · строки 696–714

```
699 Объявляет — float2 ThisScreen = (HitUVz.xy - View.ScreenPositionScaleBias.wz) / View.ScreenPositionScaleBias.xy;
700 Объявляет — float4 ThisClip = float4( ThisScreen, HitUVz.z, 1 );
701 Объявляет — float4 PrevClip = mul( ThisClip, View.ClipToPrevClip );
702 Объявляет — float2 PrevScreen = PrevClip.xy / PrevClip.w;
704 Объявляет — float4 EncodedVelocity = Texture.SampleLevel(Sampler, HitUVz.xy, 0);
705 Если ( EncodedVelocity.x > 0.0 )
707   Записывает в PrevScreen значение ThisClip.xy - DecodeVelocityFromTexture(EncodedVelocity).xy
710 Объявляет — float2 PrevUV = PrevScreen.xy * PrevScreenPositionScaleBias.xy + PrevScreenPositionScaleBias.zw;
712 Записывает в OutVignette значение min(ComputeHitVignetteFromScreenPos(ThisScreen), ComputeHitVignetteFromScreenPos(PrevScreen))
713 Записывает в OutPrevUV значение PrevUV
```

<a id="sym-928047"></a>

## ComputeRayHitSqrDistance

Shaders/Private/SSRT/SSRTRayCast.ush, строка 716 · function

```
float ComputeRayHitSqrDistance(float3 OriginTranslatedWorld,float3 HitUVz)
```

AST · строки 716–725

```
719 Объявляет — float2 HitScreenPos = (HitUVz.xy - View.ScreenPositionScaleBias.wz) / View.ScreenPositionScaleBias.xy;
720 Объявляет — float HitSceneDepth = ConvertFromDeviceZ(HitUVz.z);
722 Объявляет — float3 HitTranslatedWorld = mul(float4(GetScreenPositionForProjectionType(HitScreenPos, HitSceneDepth), HitSceneDepth, 1), View.ScreenToTranslatedWorld).xyz;
724 Возвращает length2(OriginTranslatedWorld - HitTranslatedWorld)
```

<a id="sym-928048"></a>

## SampleScreenColor

Shaders/Private/SSRT/SSRTRayCast.ush, строка 727 · function

```
float4 SampleScreenColor(Texture2D Texture,SamplerState Sampler,float2 UV)
```

AST · строки 727–737

```
729 Объявляет — float4 OutColor;
731 Записывает в OutColor.rgb значение Texture.SampleLevel( Sampler, UV, 0 ).rgb
733 Записывает в OutColor.rgb значение -min(-OutColor.rgb, 0.0)
734 Записывает в OutColor.a значение 1
736 Возвращает OutColor
```

<a id="sym-928049"></a>

## SampleHCBLevel

Shaders/Private/SSRT/SSRTRayCast.ush, строка 739 · function

```
float4 SampleHCBLevel(Texture2D Texture,SamplerState Sampler,float2 UV,float Level,float4 InHZBUvFactorAndInvFactor)
```

AST · строки 739–749

```
741 Объявляет — float4 OutColor;
743 Записывает в OutColor.rgb значение Texture.SampleLevel( Sampler, UV * InHZBUvFactorAndInvFactor.xy, Level ).rgb
745 Записывает в OutColor.rgb значение -min(-OutColor.rgb, 0.0)
746 Записывает в OutColor.a значение 1
748 Возвращает OutColor
```

<a id="sym-928050"></a>

## GetRoughness

Shaders/Private/SSRT/SSRTReflections.usf, строка 29 · function

```
float GetRoughness(const in FGBufferData GBuffer)
```

AST с фрагментами · строки 29–43

```
31 Объявляет — float Roughness = GBuffer.Roughness;
33 Объявляет — BRANCH if( GBuffer.ShadingModelID == SHADINGMODELID_CLEAR_COAT )
36 Объявляет — const float ClearCoat = GBuffer.CustomData.x;
37 Объявляет — const float ClearCoatRoughness = GBuffer.CustomData.y;
39 Записывает в Roughness значение lerp( Roughness, ClearCoatRoughness, ClearCoat )
42 Возвращает Roughness
```

<a id="sym-928051"></a>

## GetRoughnessFade

Shaders/Private/SSRT/SSRTReflections.usf, строка 45 · function

```
float GetRoughnessFade(in float Roughness)
```

Возвращает результат min с аргументами Roughness * SSRParams.y + 2, 1.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–49

```
48 Возвращает min(Roughness * SSRParams.y + 2, 1.0)
```

<a id="sym-928052"></a>

## ScreenSpaceReflections

Shaders/Private/SSRT/SSRTReflections.usf, строка 105 · function

```
void ScreenSpaceReflections(float4 SvPosition,out float4 OutColor,out float4 OutClosestHitDistance)
```

AST с фрагментами · строки 105–416

```
113 Объявляет — float2 UV = SvPosition.xy * View.BufferSizeAndInvSize.zw;
114 Объявляет — float2 ScreenPos = ViewportUVToScreenPos((SvPosition.xy - View.ViewRectMin.xy) * View.ViewSizeAndInvSize.zw);
115 Объявляет — uint2 PixelPos = (uint2)SvPosition.xy;
117 Объявляет — bool bDebugPrint = all(PixelPos == uint2(View.ViewSizeAndInvSize.xy) / 2);
119 Записывает в OutColor значение 0
121 Ветка препроцессора — #if SSR_OUTPUT_FOR_DENOISER
122   Записывает в OutClosestHitDistance значение -2.0
125 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1
127   Объявляет — uint2 PixelCoord = SvPosition.xy;
129   Объявляет — float3 N = 0;
130   Объявляет — float Roughness = 0.0;
131   Объявляет — bool bValidMaterial = false;
133   Объявляет — const FSubstrateTopLayerData TopLayerData = SubstrateUnpackTopLayerData(Substrate.TopLayerTexture.Load(uint3(PixelCoord, 0)));
136   Записывает в N значение TopLayerData.WorldNormal
137   Записывает в Roughness значение TopLayerData.Roughness
138   Записывает в bValidMaterial значение ShouldReflectOnlyWater ? IsSingleLayerWaterMaterial(TopLayerData) : IsSubstrateMaterial(TopLayerData)
140   Объявляет — float DeviceZ = SampleDeviceZFromSceneTextures(UV);
141   Объявляет — float SceneDepth = ConvertFromDeviceZ(DeviceZ);
143   Объявляет — const float3 PositionTranslatedWorld = mul(float4(GetScreenPositionForProjectionType(ScreenPos, SceneDepth), SceneDepth, 1), View.ScreenToTranslatedWorld).xyz;
144   Объявляет — const float3 V = -GetCameraVectorFromTranslatedWorldPosition(PositionTranslatedWorld);
149   Ветка препроцессора — #else // SUBSTRATE_GBUFFER_FORMAT==1
151     Объявляет — FGBufferData GBuffer = GetGBufferDataFromSceneTextures(UV);
153     Объявляет — float3 N = GBuffer.WorldNormal;
154     Объявляет — const float SceneDepth = GBuffer.Depth;
155     Объявляет — const float3 PositionTranslatedWorld = mul(float4(GetScreenPositionForProjectionType(ScreenPos, SceneDepth), SceneDepth, 1), View.ScreenToTranslatedWorld).xyz;
156     Объявляет — const float3 V = -GetCameraVectorFromTranslatedWorldPosition(PositionTranslatedWorld);
158     Ветка препроцессора — #if SUPPORTS_ANISOTROPIC_MATERIALS
162       Объявляет — const float ClearCoat = GBuffer.CustomData.x;
163       Объявляет — const float AnisotropyBlendValue = GBuffer.ShadingModelID == SHADINGMODELID_CLEAR_COAT ? ClearCoat : 0.0f;
164       Объявляет — const float SSRAnisotropy = lerp(GBuffer.Anisotropy, 0.0f, AnisotropyBlendValue);
165       Вызывает ModifyGGXAnisotropicNormalRoughness(GBuffer.WorldTangent, SSRAnisotropy, GBuffer.Roughness, N, V)
168     Объявляет — float Roughness = GetRoughness(GBuffer);
169     Объявляет — const bool bValidMaterial = GBuffer.ShadingModelID != 0;
173 Объявляет — float RoughnessFade = GetRoughnessFade(Roughness);
176 Объявляет — BRANCH if( RoughnessFade <= 0.0 || !bValidMaterial)
178 Завершает вызов без значения
181 Ветка препроцессора — #if SSR_QUALITY == 0
184   Объявляет — float PatternMask = ((PixelPos.x / 4 + PixelPos.y / 4) % 2);
186   Записывает в OutColor значение lerp(float4(1, 0, 0, 1), float4(1, 1 ,0, 1), PatternMask) * 0.2f
187   Завершает вызов без значения
188   Ветка препроцессора — #else
190     Объявляет — float a = Roughness * Roughness;
191     Объявляет — float a2 = a * a;
193     Объявляет — float NoV = saturate( dot( N, V ) );
194     Объявляет — float G_SmithV = 2 * NoV / (NoV + sqrt(NoV * (NoV - NoV * a2) + a2));
196     Объявляет — float ClosestHitDistanceSqr = INFINITE_FLOAT;
198     Ветка препроцессора — #if SSR_QUALITY == 1
199       Объявляет — uint NumSteps = 8;
200       Объявляет — uint NumRays = 1;
201       Объявляет — bool bGlossy = false;
202       Ветка препроцессора — #elif SSR_QUALITY == 2
203         Объявляет — uint NumSteps = 16;
204         Объявляет — uint NumRays = 1;
205         Ветка препроцессора — #if SSR_OUTPUT_FOR_DENOISER
206           Объявляет — bool bGlossy = true;
207           Ветка препроцессора — #else
208             Объявляет — bool bGlossy = false;
210         Ветка препроцессора — #elif SSR_QUALITY == 3
211           Объявляет — uint NumSteps = 8;
212           Объявляет — uint NumRays = 4;
213           Объявляет — bool bGlossy = true;
214           Ветка препроцессора — #else // SSR_QUALITY == 4
215             Объявляет — uint NumSteps = 12;
216             Объявляет — uint NumRays = 12;
217             Объявляет — bool bGlossy = true;
220     Если ( NumRays > 1 )
222       Объявляет — float2 Noise;
223       Записывает в Noise.x значение InterleavedGradientNoise( SvPosition.xy, View.StateFrameIndexMod8 )
224       Записывает в Noise.y значение InterleavedGradientNoise( SvPosition.xy, View.StateFrameIndexMod8 * 117 )
227       Объявляет — uint2 Random = Rand3DPCG16( int3( PixelPos, View.StateFrameIndexMod8 ) ).xy;
229       Объявляет — float3x3 TangentBasis = GetTangentBasis( N );
230       Объявляет — float3 TangentV = mul( TangentBasis, V );
232       Объявляет — float Count = 0;
234       Если ( Roughness < 0.1 )
236         Записывает в NumSteps значение min( NumSteps * NumRays, 24u )
237         Записывает в NumRays значение 1
241       Объявляет — LOOP for( uint i = 0;
241       Операция — i < NumRays
241       Фрагмент с неоднозначным синтаксисом — i++ )
243       Объявляет — float StepOffset = Noise.x;
244       Ветка препроцессора — #if 0 // TODO
245         Обновляет StepOffset операцией -= с 0.9
246         Ветка препроцессора — #else
247           Обновляет StepOffset операцией -= с 0.5
250       Объявляет — float2 E = Hammersley16( i, NumRays, Random );
252       Ветка препроцессора — #if 1
253         Объявляет — float3 H = mul(ImportanceSampleVisibleGGX(E, a, TangentV ).xyz, TangentBasis );
254         Объявляет — float3 L = 2 * dot( V, H ) * H - V;
255         Ветка препроцессора — #elif 0
256           Объявляет — float3 H = mul( ImportanceSampleGGX( E, a2 ).xyz, TangentBasis );
257           Объявляет — float3 L = 2 * dot( V, H ) * H - V;
258           Ветка препроцессора — #elif 0
259             Объявляет — float3 L = CosineSampleHemisphere( E, N ).xyz;
260             Ветка препроцессора — #elif 0
261               Объявляет — float3 L = CosineSampleHemisphere( E ).xyz;
262               Записывает в L значение mul( L, TangentBasis )
263               Ветка препроцессора — #else
264                 Объявляет — float3 L;
265                 Записывает в L.xy значение UniformSampleDiskConcentric( E )
266                 Записывает в L.z значение sqrt( 1 - dot( L.xy, L.xy ) )
267                 Записывает в L значение mul( L, TangentBasis )
268                 Объявляет — float3 H = normalize(V + L);
272       Ветка препроцессора — #if 0
273         Объявляет — float NoL = saturate( dot(N, L) );
274         Объявляет — float NoH = saturate( dot(N, H) );
275         Объявляет — float VoH = saturate( dot(V, H) );
277         Объявляет — float D = D_GGX( a2, NoH );
278         Объявляет — float G_SmithL = 2 * NoL / (NoL + sqrt(NoL * (NoL - NoL * a2) + a2));
279         Объявляет — float Vis = Vis_Smith( a2, NoV, NoL );
280         Объявляет — float3 F = F_Schlick( GBuffer.SpecularColor, VoH );
283       Объявляет — float3 HitUVz;
284       Объявляет — float Level = 0;
286       Если ( Roughness < 0.1 )
288         Записывает в L значение reflect(-V, N)
291       Объявляет — bool bHit = RayCast( HZBTexture, HZBSampler, PositionTranslatedWorld, L, Roughness, SceneDepth, NumSteps, StepOffset, HZBUvFactorAndInvFactor, bDebugPrint, HitUVz, Level );
301       Ветка препроцессора — #if 0 // Backface check
302         Если ( bHit )
304           Объявляет — float3 SampleNormal = GetGBufferData( HitUVz.xy ).WorldNormal;
305           Записывает в bHit значение dot( SampleNormal, L ) < 0
310       Вложенное определение — BRANCH if( bHit )
343       Обновляет OutColor операцией /= с max( NumRays, 0.0001 )
344       Обновляет OutColor.rgb операцией *= с rcp( 1 - Luminance(OutColor.rgb) )
346     Иначе
348       Объявляет — float StepOffset = InterleavedGradientNoise(SvPosition.xy, View.StateFrameIndexMod8);
349       Ветка препроцессора — #if 0 // TODO
350         Обновляет StepOffset операцией -= с 0.9
351         Ветка препроцессора — #else
352           Обновляет StepOffset операцией -= с 0.5
355       Объявляет — float3 L;
356       Если (bGlossy)
358         Объявляет — float2 E = Rand1SPPDenoiserInput(PixelPos);
360         Ветка препроцессора — #if SSR_OUTPUT_FOR_DENOISER
362           Обновляет E.y операцией *= с 1 - GGX_IMPORTANT_SAMPLE_BIAS
366         Объявляет — float3x3 TangentBasis = GetTangentBasis( N );
367         Объявляет — float3 TangentV = mul( TangentBasis, V );
369         Объявляет — float3 H = mul(ImportanceSampleVisibleGGX(E, a, TangentV ).xyz, TangentBasis );
370         Записывает в L значение 2 * dot( V, H ) * H - V
372       Иначе
374         Записывает в L значение reflect( -V, N )
377       Объявляет — float3 HitUVz;
378       Объявляет — float Level = 0;
379       Объявляет — bool bHit = RayCast( HZBTexture, HZBSampler, PositionTranslatedWorld, L, Roughness, SceneDepth, NumSteps, StepOffset, HZBUvFactorAndInvFactor, bDebugPrint, HitUVz, Level );
389       Вложенное определение — BRANCH if( bHit )
401     Обновляет OutColor операцией *= с RoughnessFade
402     Обновляет OutColor операцией *= с SSRParams.r
404     Обновляет OutColor.rgb операцией *= с PrevSceneColorPreExposureCorrection
407     Ветка препроцессора — #if SSR_OUTPUT_FOR_DENOISER
409       Записывает в OutClosestHitDistance значение ComputeDenoiserConfusionFactor( ClosestHitDistanceSqr > 0, length(View.TranslatedWorldCameraOrigin - PositionTranslatedWorld), sqrt(ClosestHitDistanceSqr))
```

<a id="sym-928053"></a>

## ScreenSpaceReflections

Shaders/Private/SSRT/SSRTReflections.usf, строка 426 · prototype

```
ScreenSpaceReflections(SvPosition,OutColor,OutClosestHitDistance)
```

Вхождение вызова · строки 426–430

```
426 В теле другой функции вызывается ScreenSpaceReflections(SvPosition, OutColor #if SSR_OUTPUT_FOR_DENOISER ,OutClosestHitDistance #endif ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928054"></a>

## ScreenSpaceReflections

Shaders/Private/SSRT/SSRTReflections.usf, строка 452 · prototype

```
ScreenSpaceReflections(SvPosition,OutColor,OutClosestHitDistance)
```

Вхождение вызова · строки 452–456

```
452 В теле другой функции вызывается ScreenSpaceReflections(SvPosition, OutColor #if SSR_OUTPUT_FOR_DENOISER ,OutClosestHitDistance #endif ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928055"></a>

## ScreenSpaceReflections

Shaders/Private/SSRT/SSRTReflections.usf, строка 474 · prototype

```
ScreenSpaceReflections(SvPosition,OutColor,OutClosestHitDistance)
```

Вхождение вызова · строки 474–478

```
474 В теле другой функции вызывается ScreenSpaceReflections(SvPosition, OutColor #if SSR_OUTPUT_FOR_DENOISER , OutClosestHitDistance #endif ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928056"></a>

## LoadTileInfos

Shaders/Private/SSRT/SSRTTileClassificationBuffer.ush, строка 16 · function

```
FSSRTTileInfos LoadTileInfos(uint2 TileCoord)
```

AST · строки 16–23

```
18 Объявляет — uint TileIndex = TileCoord.x + TileCoord.y * TileBufferExtent.x;
20 Объявляет — FSSRTTileInfos TileInfos = TileClassificationBuffer[TileIndex];
21 Записывает в TileInfos.Coord значение TileCoord
22 Возвращает TileInfos
```

<a id="sym-928057"></a>

## TestRayEarlyReturn

Shaders/Private/SSRT/SSRTTileClassificationBuffer.ush, строка 27 · function

```
bool TestRayEarlyReturn(FSSRTTileInfos TileInfos,FSSRTRay Ray)
```

AST · строки 27–39

```
29 Объявляет — float2 RayStepPixel = Ray.RayStepScreen.xy * View.ViewSizeAndInvSize.xy;
31 Объявляет — float DeltaU = length(RayStepPixel) * (0.5 * View.ViewSizeAndInvSize.z);
32 Объявляет — float DeltaZ = Ray.RayStepScreen.z;
33 Объявляет — float RayTheta = atan2(DeltaU, -DeltaZ);
35 Объявляет — uint DirectionId =ComputeRayDirectionId(Ray);
36 Объявляет — bool bEarlyReturn = RayTheta > TileInfos.Directionality[DirectionId];
38 Возвращает bEarlyReturn
```

<a id="sym-928058"></a>

## EncodeFloatRGBA

Shaders/Private/SceneCapturePixelShader.usf, строка 23 · function

```
float4 EncodeFloatRGBA(float v)
```

AST · строки 23–29

```
25 Объявляет — float4 Enc = float4(1.0, 255.0, 65025.0, 16581375.0) * v;
26 Записывает в Enc значение frac(Enc)
27 Обновляет Enc операцией -= с Enc.yzww * 1.0/255.0
28 Возвращает Enc
```

<a id="sym-928059"></a>

## GetCellBlockData

Shaders/Private/SceneCulling/SceneCulling.ush, строка 39 · function

```
FCellBlockData GetCellBlockData(uint BlockId)
```

Возвращает результат индексирования InstanceHierarchyCellBlockData значением BlockId. Проверка допустимости индекса внутри оператора [] зависит от типа InstanceHierarchyCellBlockData.

AST · строки 39–42

```
41 Возвращает InstanceHierarchyCellBlockData[BlockId]
```

<a id="sym-928060"></a>

## UnpackCellHeader

Shaders/Private/SceneCulling/SceneCulling.ush, строка 46 · function

```
FCellHeader UnpackCellHeader(FPackedCellHeader Packed)
```

AST · строки 46–63

```
48 Объявляет — uint4 Bits = uint4(Packed.Packed0, Packed.Packed1, 0u, 0u);
49 Объявляет — FCellHeader Result;
50 Объявляет — uint Offset = 0u;
51 Записывает в Result.NumDynamicChunks значение ReadBits(Bits, Offset, INSTANCE_HIERARCHY_CELL_HEADER_COUNT_BITS)
52 Записывает в Result.NumStaticChunks значение ReadBits(Bits, Offset, INSTANCE_HIERARCHY_CELL_HEADER_COUNT_BITS)
53 Записывает в Result.ItemChunksOffset значение ReadBits(Bits, Offset, INSTANCE_HIERARCHY_CELL_HEADER_OFFSET_BITS)
55 Записывает в Result.bIsValid значение Result.NumDynamicChunks != 0u
56 Если (Result.bIsValid)
58   Обновляет Result.NumDynamicChunks операцией -= с 1u
60 Записывает в Result.NumItemChunks значение Result.NumDynamicChunks + Result.NumStaticChunks
62 Возвращает Result
```

<a id="sym-928061"></a>

## GetCellHeader

Shaders/Private/SceneCulling/SceneCulling.ush, строка 65 · function

```
FCellHeader GetCellHeader(uint CellId)
```

Возвращает результат UnpackCellHeader с аргументами InstanceHierarchyCellHeaders[CellId]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает UnpackCellHeader(InstanceHierarchyCellHeaders[CellId])
```

<a id="sym-928062"></a>

## CellIndexToBlockId

Shaders/Private/SceneCulling/SceneCulling.ush, строка 71 · function

```
uint CellIndexToBlockId(uint CellIndex)
```

AST · строки 71–74

```
73 Возвращает CellIndex >> NumCellsPerBlockLog2
```

<a id="sym-928063"></a>

## IsChunkUsed

Shaders/Private/SceneCulling/SceneCulling.ush, строка 79 · function

```
uint IsChunkUsed(uint ChunkId)
```

AST · строки 79–82

```
81 Возвращает (UsedChunkIdMask[ChunkId / 32u] & (1u << (ChunkId % 32u))) != 0u
```

<a id="sym-928064"></a>

## LoadPackedExplicitChunkBounds

Shaders/Private/SceneCulling/SceneCulling.ush, строка 88 · function

```
FPackedChunkAttributes LoadPackedExplicitChunkBounds(uint ChunkId)
```

AST · строки 88–97

```
90 Объявляет — FPackedChunkAttributes Result;
91 Объявляет — uint ReadOffset = ChunkId * SIZEOF_PACKED_CHUNK_ATTRIBUTES;
92 Вызывает LoadAndIncrementOffset(Result.Aabb, ExplicitChunkBounds, ReadOffset)
93 Вызывает LoadAndIncrementOffset(Result.InstanceDrawDistanceMinMaxSquared, ExplicitChunkBounds, ReadOffset)
94 Вызывает LoadAndIncrementOffset(Result.MinAnimationMinScreenSize, ExplicitChunkBounds, ReadOffset)
96 Возвращает Result
```

<a id="sym-928065"></a>

## UnpackAabb

Shaders/Private/SceneCulling/SceneCulling.ush, строка 105 · function

```
FAabb UnpackAabb(uint2 Packed,uint BitsPerElement,float SizeScale=1.0f)
```

AST · строки 105–111

```
107 Объявляет — FAabb Aabb;
108 Записывает в Aabb.Min значение UnpackToFloat3(Packed.x, BitsPerElement) * SizeScale
109 Записывает в Aabb.Max значение UnpackToFloat3(Packed.y, BitsPerElement) * SizeScale
110 Возвращает Aabb
```

<a id="sym-928066"></a>

## UnpackInstanceChunkAttributes

Shaders/Private/SceneCulling/SceneCulling.ush, строка 126 · function

```
FInstanceChunkAttributes UnpackInstanceChunkAttributes(FPackedChunkAttributes Packed,float AabbSizeScale=1.0f,float RadiusScale=1.0f)
```

AST · строки 126–136

```
128 Объявляет — FInstanceChunkAttributes Result;
129 Записывает в Result.Aabb значение UnpackAabb(Packed.Aabb, SCENE_CULL_EXPLICIT_BOUNDS_BITS_PER_ELEMENT, AabbSizeScale)
130 Записывает в Result.InstanceDrawDistanceMinMaxSquared значение Packed.InstanceDrawDistanceMinMaxSquared
131 Записывает в Result.MinAnimationMinScreenSize значение Packed.MinAnimationMinScreenSize
132 Записывает в Result.MaxInstanceRadius значение BitFieldExtractFloat(Packed.Aabb.y, 8u, 24u) * RadiusScale
134 Записывает в Result.AnyFlags значение Packed.Aabb.x >> 24u
135 Возвращает Result
```

<a id="sym-928067"></a>

## LoadInstanceChunkAttributes

Shaders/Private/SceneCulling/SceneCulling.ush, строка 139 · function

```
FInstanceChunkAttributes LoadInstanceChunkAttributes(uint ChunkId,float AabbSizeScale=1.0f,float RadiusScale=1.0f)
```

AST · строки 139–142

```
141 Возвращает UnpackInstanceChunkAttributes(LoadPackedExplicitChunkBounds(ChunkId), AabbSizeScale, RadiusScale)
```

<a id="sym-928068"></a>

## GetSceneHiearchyCellData

Shaders/Private/SceneCulling/SceneCulling.ush, строка 145 · function

```
FSceneHiearchyCellData GetSceneHiearchyCellData(uint CellId)
```

AST · строки 145–164

```
147 Объявляет — FSceneHiearchyCellData CellData;
148 Записывает в CellData.BlockId значение CellIndexToBlockId(CellId)
151 Записывает в CellData.LocalCellCoord.x значение CellId & LocalCellCoordMask
152 Записывает в CellData.LocalCellCoord.y значение (CellId >> CellBlockDimLog2) & LocalCellCoordMask
153 Записывает в CellData.LocalCellCoord.z значение (CellId >> (CellBlockDimLog2 * 2u)) & LocalCellCoordMask
155 Записывает в CellData.BlockData значение GetCellBlockData(CellData.BlockId)
156 Объявляет — const float LevelCellSize = CellData.BlockData.LevelCellSize;
158 Записывает в CellData.MaxInstanceRadius значение LevelCellSize * 0.5f
160 Записывает в CellData.LocalBoundsCenter значение float3(CellData.LocalCellCoord) * LevelCellSize + (LevelCellSize * 0.5f).xxx
162 Записывает в CellData.LocalBoundsExtent значение LevelCellSize
163 Возвращает CellData
```

<a id="sym-928069"></a>

## UnpackChunkInstanceCount

Shaders/Private/SceneCulling/SceneCulling.ush, строка 166 · function

```
uint UnpackChunkInstanceCount(uint PackedItemChunkDesc,inout bool bOutIsRLEPackedChunk)
```

AST · строки 166–171

```
168 Записывает в bOutIsRLEPackedChunk значение (PackedItemChunkDesc & INSTANCE_HIERARCHY_ITEM_CHUNK_COMPRESSED_FLAG) != 0u
169 Объявляет — uint NumInstances = bOutIsRLEPackedChunk ? 64u : (PackedItemChunkDesc >> INSTANCE_HIERARCHY_ITEM_CHUNK_COUNT_SHIFT);
170 Возвращает NumInstances
```

<a id="sym-928070"></a>

## UnpackChunkInstanceId

Shaders/Private/SceneCulling/SceneCulling.ush, строка 173 · function

```
uint UnpackChunkInstanceId(bool bIsRLEPackedChunk,uint PackedItemChunkDesc,uint GroupThreadIndex)
```

AST · строки 173–185

```
175 Если (bIsRLEPackedChunk)
177   Объявляет — uint InstanceDataOffset = PackedItemChunkDesc & INSTANCE_HIERARCHY_ITEM_CHUNK_COMPRESSED_PAYLOAD_MASK;
178   Возвращает InstanceDataOffset + GroupThreadIndex
180 Иначе
182   Объявляет — uint ChunkId = PackedItemChunkDesc & INSTANCE_HIERARCHY_ITEM_CHUNK_ID_MASK;
183   Возвращает InstanceIds[ChunkId * INSTANCE_HIERARCHY_MAX_CHUNK_SIZE + GroupThreadIndex]
```

<a id="sym-928071"></a>

## TransformAABB

Shaders/Private/SceneCulling/SceneCullingBuildExplicitBounds.usf, строка 15 · function

```
FAabb TransformAABB(float4x4 Transform,float3 Center,float3 Extent)
```

AST · строки 15–27

```
17 Объявляет — float3 NewCenter = mul(float4(Center, 1.0f), Transform).xyz;
19 Объявляет — float3 NewExtent = abs(Extent.xxx * Transform[0].xyz) + abs(Extent.yyy * Transform[1].xyz) + abs(Extent.zzz * Transform[2].xyz);
23 Объявляет — FAabb Result;
24 Записывает в Result.Min значение NewCenter - NewExtent
25 Записывает в Result.Max значение NewCenter + NewExtent
26 Возвращает Result
```

<a id="sym-928072"></a>

## PackNormToUint2

Shaders/Private/SceneCulling/SceneCullingBuildExplicitBounds.usf, строка 31 · function

```
uint2 PackNormToUint2(FAabb NormAabb,uint BitsPerElement)
```

AST · строки 31–41

```
33 Вызывает checkSlow(all(NormAabb.Min >= 0.0f) && all(NormAabb.Min <= 1.0f))
34 Вызывает checkSlow(all(NormAabb.Max >= 0.0f) && all(NormAabb.Max <= 1.0f))
36 Объявляет — uint2 Result = { PackNormToUintFloor(NormAabb.Min, BitsPerElement), PackNormToUintCeil(NormAabb.Max, BitsPerElement) };
40 Возвращает Result
```

<a id="sym-928073"></a>

## PackNormToUint2

Shaders/Private/SceneCulling/SceneCullingBuildExplicitBounds.usf, строка 45 · function

```
FPackedChunkAttributes PackNormToUint2(FInstanceChunkAttributes InstanceCellAttributes)
```

AST · строки 45–56

```
47 Объявляет — FPackedChunkAttributes Result;
48 Записывает в Result.Aabb значение PackNormToUint2(InstanceCellAttributes.Aabb, SCENE_CULL_EXPLICIT_BOUNDS_BITS_PER_ELEMENT)
49 Обновляет Result.Aabb.x операцией |= с InstanceCellAttributes.AnyFlags << 24u
50 Обновляет Result.Aabb.y операцией |= с PackNormToUintCeil(InstanceCellAttributes.MaxInstanceRadius, 8u) << 24u
52 Записывает в Result.InstanceDrawDistanceMinMaxSquared значение InstanceCellAttributes.InstanceDrawDistanceMinMaxSquared
53 Записывает в Result.MinAnimationMinScreenSize значение InstanceCellAttributes.MinAnimationMinScreenSize
55 Возвращает Result
```

<a id="sym-928074"></a>

## ThreadGroupReduce

Shaders/Private/SceneCulling/SceneCullingBuildExplicitBounds.usf, строка 58 · function

```
FInstanceChunkAttributes ThreadGroupReduce(FInstanceChunkAttributes InstanceCellAttributes,uint GroupThreadIndex)
```

AST · строки 58–88

```
60 Объявляет — FInstanceChunkAttributes Result;
61 Вызывает GroupMemoryBarrierWithGroupSync()
62 Записывает в Result.Aabb.Min.x значение ThreadGroupReduceMin(InstanceCellAttributes.Aabb.Min.x, GroupThreadIndex)
63 Вызывает GroupMemoryBarrierWithGroupSync()
64 Записывает в Result.Aabb.Max.x значение ThreadGroupReduceMax(InstanceCellAttributes.Aabb.Max.x, GroupThreadIndex)
66 Вызывает GroupMemoryBarrierWithGroupSync()
67 Записывает в Result.Aabb.Min.y значение ThreadGroupReduceMin(InstanceCellAttributes.Aabb.Min.y, GroupThreadIndex)
68 Вызывает GroupMemoryBarrierWithGroupSync()
69 Записывает в Result.Aabb.Max.y значение ThreadGroupReduceMax(InstanceCellAttributes.Aabb.Max.y, GroupThreadIndex)
71 Вызывает GroupMemoryBarrierWithGroupSync()
72 Записывает в Result.Aabb.Min.z значение ThreadGroupReduceMin(InstanceCellAttributes.Aabb.Min.z, GroupThreadIndex)
73 Вызывает GroupMemoryBarrierWithGroupSync()
74 Записывает в Result.Aabb.Max.z значение ThreadGroupReduceMax(InstanceCellAttributes.Aabb.Max.z, GroupThreadIndex)
75 Вызывает GroupMemoryBarrierWithGroupSync()
77 Записывает в Result.InstanceDrawDistanceMinMaxSquared.x значение ThreadGroupReduceMin(InstanceCellAttributes.InstanceDrawDistanceMinMaxSquared.x, GroupThreadIndex)
78 Вызывает GroupMemoryBarrierWithGroupSync()
79 Записывает в Result.InstanceDrawDistanceMinMaxSquared.y значение ThreadGroupReduceMax(InstanceCellAttributes.InstanceDrawDistanceMinMaxSquared.y, GroupThreadIndex)
80 Вызывает GroupMemoryBarrierWithGroupSync()
81 Записывает в Result.AnyFlags значение ThreadGroupReduceOr(InstanceCellAttributes.AnyFlags, GroupThreadIndex)
82 Вызывает GroupMemoryBarrierWithGroupSync()
83 Записывает в Result.MaxInstanceRadius значение ThreadGroupReduceMax(InstanceCellAttributes.MaxInstanceRadius, GroupThreadIndex)
84 Вызывает GroupMemoryBarrierWithGroupSync()
85 Записывает в Result.MinAnimationMinScreenSize значение ThreadGroupReduceMin(InstanceCellAttributes.MinAnimationMinScreenSize, GroupThreadIndex)
86 Вызывает GroupMemoryBarrierWithGroupSync()
87 Возвращает Result
```

<a id="sym-928075"></a>

## ProcessInstance

Shaders/Private/SceneCulling/SceneCullingBuildExplicitBounds.usf, строка 90 · function

```
void ProcessInstance(uint InstanceId,FDFVector3 WorldToBlockRelativeTranslation,inout FInstanceChunkAttributes InOutAttributes)
```

AST · строки 90–132

```
92 Объявляет — uint PrimitiveId = 0u;
93 Объявляет — uint InstanceFlags = 0u;
94 Вызывает LoadInstancePrimitiveIdAndFlags(InstanceId, PrimitiveId, InstanceFlags)
96 Если (PrimitiveId != INVALID_PRIMITIVE_ID)
98   Объявляет — FInstanceSceneData InstanceData = GetInstanceSceneDataUnchecked(InstanceId);
99   Объявляет — float4x4 LocalToBlockRelativeWorld = DFFastMultiplyAffineTranslationDemote(InstanceData.LocalToWorld, WorldToBlockRelativeTranslation);
100   Объявляет — FAabb RelBounds = TransformAABB(LocalToBlockRelativeWorld, InstanceData.LocalBoundsCenter, InstanceData.LocalBoundsExtent);
101   Записывает в InOutAttributes.Aabb.Min значение min(InOutAttributes.Aabb.Min, RelBounds.Min)
102   Записывает в InOutAttributes.Aabb.Max значение max(InOutAttributes.Aabb.Max, RelBounds.Max)
103   Записывает в InOutAttributes.MaxInstanceRadius значение max(InOutAttributes.MaxInstanceRadius, length(RelBounds.Max - RelBounds.Min))
105   Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveData(InstanceData.PrimitiveId);
106   Объявляет — const bool bDrawDistance = (PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_INSTANCE_DRAW_DISTANCE_CULL) != 0u;
107   Если (bDrawDistance)
109     Записывает в InOutAttributes.InstanceDrawDistanceMinMaxSquared.x значение min(InOutAttributes.InstanceDrawDistanceMinMaxSquared.x, PrimitiveData.InstanceDrawDistanceMinMaxSquared.x)
110     Записывает в InOutAttributes.InstanceDrawDistanceMinMaxSquared.y значение max(InOutAttributes.InstanceDrawDistanceMinMaxSquared.y, PrimitiveData.InstanceDrawDistanceMinMaxSquared.y)
112   Иначе
114     Записывает в InOutAttributes.InstanceDrawDistanceMinMaxSquared.x значение 0.0f
115     Записывает в InOutAttributes.InstanceDrawDistanceMinMaxSquared.y значение POSITIVE_INFINITY
117   Если ((PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_CAST_SHADOWS) != 0u)
119     Обновляет InOutAttributes.AnyFlags операцией |= с PCAF_ANY_CAST_SHADOW
121   Если ((PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_SKINNED_MESH) != 0u)
123     Обновляет InOutAttributes.AnyFlags операцией |= с PCAF_ANY_SKINNED_MESH
125     Записывает в InOutAttributes.MinAnimationMinScreenSize значение min(InOutAttributes.MinAnimationMinScreenSize, PrimitiveData.AnimationMinScreenSize)
127   Если ((PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_RAYTRACING_FAR_FIELD) != 0u)
129     Обновляет InOutAttributes.AnyFlags операцией |= с PCAF_ANY_RAYTRACING_FAR_FIELD
```

<a id="sym-928076"></a>

## StorePackedExplicitChunkBounds

Shaders/Private/SceneCulling/SceneCullingBuildExplicitBounds.usf, строка 141 · function

```
void StorePackedExplicitChunkBounds(uint ChunkId,FPackedChunkAttributes PackedChunkAttributes)
```

AST · строки 141–147

```
143 Объявляет — uint WriteOffset = ChunkId * SIZEOF_PACKED_CHUNK_ATTRIBUTES;
144 Вызывает StoreAndIncrementOffset(PackedChunkAttributes.Aabb, OutExplicitChunkBoundsBuffer, WriteOffset)
145 Вызывает StoreAndIncrementOffset(PackedChunkAttributes.InstanceDrawDistanceMinMaxSquared, OutExplicitChunkBoundsBuffer, WriteOffset)
146 Вызывает StoreAndIncrementOffset(PackedChunkAttributes.MinAnimationMinScreenSize, OutExplicitChunkBoundsBuffer, WriteOffset)
```

<a id="sym-928077"></a>

## ProcessInstance

Shaders/Private/SceneCulling/SceneCullingBuildExplicitBounds.usf, строка 182 · prototype

```
ProcessInstance(InstanceId,WorldToBlockRelativeTranslation,Attribs)
```

Вхождение вызова · строки 182–182

```
182 В теле другой функции вызывается ProcessInstance(InstanceId, WorldToBlockRelativeTranslation, Attribs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928078"></a>

## StorePackedExplicitChunkBounds

Shaders/Private/SceneCulling/SceneCullingBuildExplicitBounds.usf, строка 203 · prototype

```
StorePackedExplicitChunkBounds(ChunkId,PackNormToUint2 (CellRelativeNorm))
```

Вхождение вызова · строки 203–203

```
203 В теле другой функции вызывается StorePackedExplicitChunkBounds(ChunkId, PackNormToUint2(CellRelativeNorm)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928079"></a>

## Print

Shaders/Private/SceneCulling/SceneCullingDebugRender.usf, строка 53 · prototype

```
Print(PrintContext,FirstLevel)
```

Вхождение вызова · строки 53–53

```
53 В теле другой функции вызывается Print(PrintContext, FirstLevel). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928080"></a>

## Newline

Shaders/Private/SceneCulling/SceneCullingDebugRender.usf, строка 54 · prototype

```
Newline(PrintContext)
```

Вхождение вызова · строки 54–54

```
54 В теле другой функции вызывается Newline(PrintContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928081"></a>

## Print

Shaders/Private/SceneCulling/SceneCullingDebugRender.usf, строка 57 · prototype

```
Print(PrintContext,CellId)
```

Вхождение вызова · строки 57–57

```
57 В теле другой функции вызывается Print(PrintContext, CellId). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928082"></a>

## PrintSymbol

Shaders/Private/SceneCulling/SceneCullingDebugRender.usf, строка 62 · prototype

```
PrintSymbol(PrintContext,_SPC_)
```

Вхождение вызова · строки 62–62

```
62 В теле другой функции вызывается PrintSymbol(PrintContext, _SPC_). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928083"></a>

## Newline

Shaders/Private/SceneCulling/SceneCullingDebugRender.usf, строка 64 · prototype

```
Newline(PrintContext)
```

Вхождение вызова · строки 64–64

```
64 В теле другой функции вызывается Newline(PrintContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928084"></a>

## UnpackColorRGB24

Shaders/Private/SceneData.ush, строка 129 · function

```
float3 UnpackColorRGB24(float PackedColorFloat)
```

AST · строки 129–138

```
131 Объявляет — uint PackedColor = asuint(PackedColorFloat);
132 Возвращает float3 ( float((PackedColor >> 24u) & 0xFF), float((PackedColor >> 16u) & 0xFF), float((PackedColor >> 8u) & 0xFF) ) * (1.0f / 255.0f)
```

<a id="sym-928085"></a>

## GetPrimitiveDataFromUniformBuffer

Shaders/Private/SceneData.ush, строка 141 · function

```
FPrimitiveSceneData GetPrimitiveDataFromUniformBuffer()
```

AST с фрагментами · строки 141–215

```
143 Объявляет — FPrimitiveSceneData PrimitiveData;
145 Записывает в PrimitiveData.Flags значение Primitive.Flags
146 Записывает в PrimitiveData.VisibilityFlags значение Primitive.VisibilityFlags
147 Записывает в PrimitiveData.InstanceSceneDataOffset значение Primitive.InstanceSceneDataOffset
148 Записывает в PrimitiveData.NumInstanceSceneDataEntries значение Primitive.NumInstanceSceneDataEntries
149 Записывает в PrimitiveData.SingleCaptureIndex значение Primitive.SingleCaptureIndex
150 Записывает в PrimitiveData.PositionHigh значение Primitive.PositionHigh
151 Записывает в PrimitiveData.PrimitiveComponentId значение Primitive.PrimitiveComponentId
153 Записывает в PrimitiveData.LocalToWorld значение MakeDFMatrix4x3(Primitive.PositionHigh, Primitive.LocalToRelativeWorld)
154 Записывает в PrimitiveData.WorldToLocal значение MakeDFInverseMatrix4x3(Primitive.PositionHigh, Primitive.RelativeWorldToLocal)
155 Записывает в PrimitiveData.PreviousLocalToWorld значение MakeDFMatrix4x3(Primitive.PositionHigh, Primitive.PreviousLocalToRelativeWorld)
156 Записывает в PrimitiveData.PreviousWorldToLocal значение MakeDFInverseMatrix4x3(Primitive.PositionHigh, Primitive.PreviousRelativeWorldToLocal)
158 Записывает в PrimitiveData.WorldToPreviousWorld значение Primitive.WorldToPreviousWorld
159 Записывает в PrimitiveData.InvNonUniformScale значение Primitive.InvNonUniformScale
160 Записывает в PrimitiveData.ObjectBoundsX значение Primitive.ObjectBoundsX
161 Записывает в PrimitiveData.ObjectRadius значение Primitive.ObjectWorldPositionHighAndRadius.w
162 Ветка препроцессора — #if PRIMITIVE_HAS_TILEOFFSET_DATA
163   Записывает в PrimitiveData.ObjectWorldPositionTO значение MakeLWCVector3(Primitive.ObjectWorldPositionHighAndRadius.xyz, Primitive.ObjectWorldPositionLow.xyz)
164   Записывает в PrimitiveData.ActorWorldPositionTO значение MakeLWCVector3(Primitive.ActorWorldPositionHigh.xyz, Primitive.ActorWorldPositionLow.xyz)
165   Записывает в PrimitiveData.ObjectWorldPosition значение DFFromTileOffset(PrimitiveData.ObjectWorldPositionTO)
166   Записывает в PrimitiveData.ActorWorldPosition значение DFFromTileOffset(PrimitiveData.ActorWorldPositionTO)
167   Ветка препроцессора — #else
168     Записывает в PrimitiveData.ObjectWorldPosition значение MakeDFVector3(Primitive.ObjectWorldPositionHighAndRadius.xyz, Primitive.ObjectWorldPositionLow.xyz)
169     Записывает в PrimitiveData.ActorWorldPosition значение MakeDFVector3(Primitive.ActorWorldPositionHigh.xyz, Primitive.ActorWorldPositionLow.xyz)
171 Записывает в PrimitiveData.LightmapUVIndex значение Primitive.LightmapUVIndex
172 Записывает в PrimitiveData.ObjectOrientation значение Primitive.ObjectOrientation
173 Записывает в PrimitiveData.LightmapDataIndex значение Primitive.LightmapDataIndex
174 Записывает в PrimitiveData.NonUniformScale значение Primitive.NonUniformScale
175 Записывает в PrimitiveData.PreSkinnedLocalBoundsMin значение Primitive.PreSkinnedLocalBoundsMin
176 Записывает в PrimitiveData.NaniteResourceID значение Primitive.NaniteResourceID
177 Записывает в PrimitiveData.PreSkinnedLocalBoundsMax значение Primitive.PreSkinnedLocalBoundsMax
178 Записывает в PrimitiveData.NaniteHierarchyOffset значение Primitive.NaniteHierarchyOffset
179 Записывает в PrimitiveData.NaniteAssemblyTransformOffset значение Primitive.NaniteAssemblyTransformOffset
180 Записывает в PrimitiveData.NaniteAssemblyTransformCount значение Primitive.NaniteAssemblyTransformCount
181 Записывает в PrimitiveData.LocalObjectBoundsMin значение Primitive.LocalObjectBoundsMin
182 Записывает в PrimitiveData.ObjectBoundsY значение Primitive.ObjectBoundsY
183 Записывает в PrimitiveData.LocalObjectBoundsMax значение Primitive.LocalObjectBoundsMax
184 Записывает в PrimitiveData.ObjectBoundsZ значение Primitive.ObjectBoundsZ
185 Записывает в PrimitiveData.InstancePayloadDataOffset значение Primitive.InstancePayloadDataOffset
186 Записывает в PrimitiveData.InstancePayloadDataStride значение Primitive.InstancePayloadDataStride
187 Записывает в PrimitiveData.InstancePayloadExtensionSize значение Primitive.InstancePayloadExtensionSize
188 Записывает в PrimitiveData.InstanceLocalBoundsCenter значение Primitive.InstanceLocalBoundsCenter
189 Записывает в PrimitiveData.InstanceLocalBoundsExtent значение Primitive.InstanceLocalBoundsExtent
190 Записывает в PrimitiveData.WireframeColor значение UnpackColorRGB24(Primitive.WireframeAndPrimitiveColor.x)
191 Записывает в PrimitiveData.PrimitiveColor значение UnpackColorRGB24(Primitive.WireframeAndPrimitiveColor.y)
192 Записывает в PrimitiveData.PackedNaniteFlags значение Primitive.PackedNaniteFlags
193 Записывает в PrimitiveData.InstanceDrawDistanceMinMaxSquared значение Primitive.InstanceDrawDistanceMinMaxSquared
194 Записывает в PrimitiveData.InstanceWPODisableDistanceSquared значение Primitive.InstanceWPODisableDistanceSquared
195 Записывает в PrimitiveData.PersistentPrimitiveIndex значение Primitive.PersistentPrimitiveIndex
196 Записывает в PrimitiveData.NaniteRayTracingDataOffset значение Primitive.NaniteRayTracingDataOffset
197 Записывает в PrimitiveData.MaxWPOExtent значение Primitive.MaxWPOExtent
198 Записывает в PrimitiveData.MinMaterialDisplacement значение Primitive.MinMaterialDisplacement
199 Записывает в PrimitiveData.MaxMaterialDisplacement значение Primitive.MaxMaterialDisplacement
200 Записывает в PrimitiveData.CustomStencilValueAndMask значение Primitive.CustomStencilValueAndMask
201 Записывает в PrimitiveData.PixelProgrammableDistanceSquared значение Primitive.PixelProgrammableDistanceSquared
202 Записывает в PrimitiveData.MaterialDisplacementFadeOutSize значение Primitive.MaterialDisplacementFadeOutSize
203 Записывает в PrimitiveData.MeshPaintTextureDescriptor значение Primitive.MeshPaintTextureDescriptor
204 Записывает в PrimitiveData.MaterialCacheDescriptor значение Primitive.MaterialCacheDescriptor
205 Записывает в PrimitiveData.AnimationMinScreenSize значение Primitive.AnimationMinScreenSize
206 Записывает в PrimitiveData.InstancingFadeOutParams значение Primitive.InstancingFadeOutParams
208 Объявляет — UNROLL for (uint DataIndex = 0;
209 Операция — DataIndex < NUM_CUSTOM_PRIMITIVE_DATA
209 Фрагмент с неоднозначным синтаксисом — ++DataIndex)
211 Записывает в PrimitiveData.CustomPrimitiveData[DataIndex] значение Primitive.CustomPrimitiveData[DataIndex]
214 Возвращает PrimitiveData
```

<a id="sym-928086"></a>

## WaveReadLaneAt

Shaders/Private/SceneData.ush, строка 264 · function

```
FInstanceSceneData WaveReadLaneAt(FInstanceSceneData In,uint SrcIndex)
```

AST · строки 264–306

```
266 Объявляет — FInstanceSceneData Result;
268 Записывает в Result.InstanceId значение WaveReadLaneAt(In.InstanceId, SrcIndex)
269 Записывает в Result.LocalToWorld значение WaveReadLaneAt(In.LocalToWorld, SrcIndex)
270 Записывает в Result.PrevLocalToWorld значение WaveReadLaneAt(In.PrevLocalToWorld, SrcIndex)
271 Записывает в Result.WorldToLocal значение WaveReadLaneAt(In.WorldToLocal, SrcIndex)
272 Записывает в Result.NonUniformScale значение WaveReadLaneAt(In.NonUniformScale, SrcIndex)
273 Записывает в Result.InvNonUniformScale значение WaveReadLaneAt(In.InvNonUniformScale, SrcIndex)
274 Записывает в Result.DeterminantSign значение WaveReadLaneAt(In.DeterminantSign, SrcIndex)
275 Записывает в Result.LocalBoundsCenter значение WaveReadLaneAt(In.LocalBoundsCenter, SrcIndex)
276 Записывает в Result.PrimitiveId значение WaveReadLaneAt(In.PrimitiveId, SrcIndex)
277 Записывает в Result.RelativeId значение WaveReadLaneAt(In.RelativeId, SrcIndex)
278 Записывает в Result.PayloadDataOffset значение WaveReadLaneAt(In.PayloadDataOffset, SrcIndex)
279 Записывает в Result.PayloadExtensionOffset значение WaveReadLaneAt(In.PayloadExtensionOffset, SrcIndex)
280 Записывает в Result.PayloadExtensionSize значение WaveReadLaneAt(In.PayloadExtensionSize, SrcIndex)
281 Записывает в Result.LocalBoundsExtent значение WaveReadLaneAt(In.LocalBoundsExtent, SrcIndex)
282 Записывает в Result.LocalBoundsCenter значение WaveReadLaneAt(In.LocalBoundsCenter, SrcIndex)
283 Записывает в Result.PrimitiveId значение WaveReadLaneAt(In.PrimitiveId, SrcIndex)
284 Записывает в Result.RelativeId значение WaveReadLaneAt(In.RelativeId, SrcIndex)
285 Записывает в Result.PayloadDataOffset значение WaveReadLaneAt(In.PayloadDataOffset, SrcIndex)
286 Записывает в Result.PayloadExtensionOffset значение WaveReadLaneAt(In.PayloadExtensionOffset, SrcIndex)
287 Записывает в Result.PayloadExtensionSize значение WaveReadLaneAt(In.PayloadExtensionSize, SrcIndex)
288 Записывает в Result.LocalBoundsExtent значение WaveReadLaneAt(In.LocalBoundsExtent, SrcIndex)
289 Записывает в Result.LastUpdateSceneFrameNumber значение WaveReadLaneAt(In.LastUpdateSceneFrameNumber, SrcIndex)
290 Записывает в Result.NaniteRuntimeResourceID значение WaveReadLaneAt(In.NaniteRuntimeResourceID, SrcIndex)
291 Записывает в Result.NaniteHierarchyOffset значение WaveReadLaneAt(In.NaniteHierarchyOffset, SrcIndex)
292 Записывает в Result.SkinningData значение WaveReadLaneAt(In.SkinningData, SrcIndex)
293 Записывает в Result.RandomID значение WaveReadLaneAt(In.RandomID, SrcIndex)
294 Ветка препроцессора — #if ENABLE_PER_INSTANCE_CUSTOM_DATA
295   Записывает в Result.CustomDataOffset значение WaveReadLaneAt(In.CustomDataOffset, SrcIndex)
296   Записывает в Result.CustomDataCount значение WaveReadLaneAt(In.CustomDataCount, SrcIndex)
298 Записывает в Result.LightMapAndShadowMapUVBias значение WaveReadLaneAt(In.LightMapAndShadowMapUVBias, SrcIndex)
299 Записывает в Result.ValidInstance значение WaveReadLaneAt(In.ValidInstance, SrcIndex)
300 Записывает в Result.Flags значение WaveReadLaneAt(In.Flags, SrcIndex)
301 Ветка препроцессора — #if USE_EDITOR_SHADERS
305 Возвращает Result
```

<a id="sym-928087"></a>

## LoadPrimitivePrimitiveSceneDataElement

Shaders/Private/SceneData.ush, строка 322 · function

```
float4 LoadPrimitivePrimitiveSceneDataElement(uint PrimitiveIndex,uint ItemIndex)
```

AST · строки 322–344

```
324 Объявляет — uint TargetIdx = PrimitiveIndex + ItemIndex;
326 Ветка препроцессора — #if SHADER_USES_PRIMITIVE_UBO
327   Возвращает 0
328   Ветка препроцессора — #elif USE_GLOBAL_GPU_SCENE_DATA
329     Вызывает checkStructuredBufferAccessSlow(GPUScenePrimitiveSceneData, TargetIdx)
330     Возвращает GPUScenePrimitiveSceneData[TargetIdx]
331     Ветка препроцессора — #elif USE_GPU_SCENE_DATA_RW
332       Ветка препроцессора — #if ENABLE_SCENE_DATA_DX11_UB_ERROR_WORKAROUND
333         Вызывает checkStructuredBufferAccessSlow(GPUScenePrimitiveSceneDataRW, TargetIdx)
334         Возвращает GPUScenePrimitiveSceneDataRW[TargetIdx]
335         Ветка препроцессора — #else
336           Вызывает checkStructuredBufferAccessSlow(GPUSceneWriter.GPUScenePrimitiveSceneDataRW, TargetIdx)
337           Возвращает GPUSceneWriter.GPUScenePrimitiveSceneDataRW[TargetIdx]
340       Ветка препроцессора — #else
341         Вызывает checkStructuredBufferAccessSlow(Scene.GPUScene.GPUScenePrimitiveSceneData, TargetIdx)
342         Возвращает Scene.GPUScene.GPUScenePrimitiveSceneData[TargetIdx]
```

<a id="sym-928088"></a>

## GetPrimitiveData

Shaders/Private/SceneData.ush, строка 351 · function

```
FPrimitiveSceneData GetPrimitiveData(uint PrimitiveId)
```

AST с фрагментами · строки 351–486

```
353 Ветка препроцессора — #if SHADER_USES_PRIMITIVE_UBO
354   Ветка препроцессора — #if USE_INSTANCE_CULLING
355     Возвращает GetPrimitiveDataFromUniformBuffer()
356     Ветка препроцессора — #else
357       Возвращает LoadPrimitiveDataUBO(PrimitiveId)
359   Ветка препроцессора — #elif (VERTEXSHADER && !PLATFORM_SUPPORTS_VERTEX_SHADER_SRVS)
362     Возвращает (FPrimitiveSceneData)0
363     Ветка препроцессора — #else
364       Объявляет — FPrimitiveSceneData PrimitiveData = (FPrimitiveSceneData)0;
367       Записывает в PrimitiveData.PersistentPrimitiveIndex значение PrimitiveId
371       Объявляет — uint PrimitiveIndex = PrimitiveId * PRIMITIVE_SCENE_DATA_STRIDE;
373       Объявляет — float3 PositionHigh = LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 1).xyz;
375       Объявляет — const float4x4 LocalToWorld = transpose(float4x4( LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 2), LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 3), LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 4), float4(0, 0, 0, 1) ));
382       Объявляет — const float4x4 PreviousLocalToWorld = transpose(float4x4( LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 8), LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 9), LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 10), float4(0, 0, 0, 1) ));
389       Объявляет — const float4x4 WorldToLocal = transpose(float4x4( LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 5), LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 6), LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 7), float4(0, 0, 0, 1) ));
396       Объявляет — const float4x4 PreviousWorldToLocal = transpose(float4x4( LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 11), LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 12), LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 13), float4(0, 0, 0, 1) ));
403       Объявляет — const float4x4 WorldToPreviousWorld = transpose(float4x4( LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 14), LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 15), LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 16), float4(0, 0, 0, 1) ));
410       Объявляет — float4 ObjectWorldPositionHighAndRadius = LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 18);
411       Объявляет — float4 ObjectWorldPositionLow = LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 19);
413       Объявляет — float4 ActorWorldPositionHigh = LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 20);
414       Объявляет — float4 ActorWorldPositionLow = LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 21);
416       Записывает в PrimitiveData.Flags значение asuint(LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 0).x)
417       Записывает в PrimitiveData.InstanceSceneDataOffset значение asuint(LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 0).y)
418       Записывает в PrimitiveData.NumInstanceSceneDataEntries значение asuint(LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 0).z)
419       Записывает в PrimitiveData.SingleCaptureIndex значение asuint(LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 0).w) & 0xFFFFu
420       Записывает в PrimitiveData.VisibilityFlags значение asuint(LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 0).w) >> 16u
421       Записывает в PrimitiveData.PositionHigh значение PositionHigh
422       Записывает в PrimitiveData.PrimitiveComponentId значение asuint(LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 1).w)
423       Записывает в PrimitiveData.LocalToWorld значение MakeDFMatrix4x3(PositionHigh, LocalToWorld)
424       Записывает в PrimitiveData.WorldToLocal значение MakeDFInverseMatrix4x3(PositionHigh, WorldToLocal)
425       Записывает в PrimitiveData.PreviousLocalToWorld значение MakeDFMatrix4x3(PositionHigh, PreviousLocalToWorld)
426       Записывает в PrimitiveData.PreviousWorldToLocal значение MakeDFInverseMatrix4x3(PositionHigh, PreviousWorldToLocal)
427       Записывает в PrimitiveData.WorldToPreviousWorld значение WorldToPreviousWorld
428       Записывает в PrimitiveData.InvNonUniformScale значение LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 17).xyz
429       Записывает в PrimitiveData.ObjectBoundsX значение LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 17).w
430       Записывает в PrimitiveData.ObjectRadius значение ObjectWorldPositionHighAndRadius.w
431       Ветка препроцессора — #if PRIMITIVE_HAS_TILEOFFSET_DATA
432         Записывает в PrimitiveData.ObjectWorldPositionTO значение MakeLWCVector3(ObjectWorldPositionHighAndRadius.xyz, ObjectWorldPositionLow.xyz)
433         Записывает в PrimitiveData.ActorWorldPositionTO значение MakeLWCVector3(ActorWorldPositionHigh.xyz, ActorWorldPositionLow.xyz)
434         Записывает в PrimitiveData.ObjectWorldPosition значение DFFromTileOffset(PrimitiveData.ObjectWorldPositionTO)
435         Записывает в PrimitiveData.ActorWorldPosition значение DFFromTileOffset(PrimitiveData.ActorWorldPositionTO)
436         Ветка препроцессора — #else
437           Записывает в PrimitiveData.ObjectWorldPosition значение MakeDFVector3(ObjectWorldPositionHighAndRadius.xyz, ObjectWorldPositionLow.xyz)
438           Записывает в PrimitiveData.ActorWorldPosition значение MakeDFVector3(ActorWorldPositionHigh.xyz, ActorWorldPositionLow.xyz)
440       Записывает в PrimitiveData.MinMaterialDisplacement значение LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 19).w
441       Записывает в PrimitiveData.MaxMaterialDisplacement значение LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 20).w
442       Записывает в PrimitiveData.LightmapUVIndex значение asuint(LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 21).w)
443       Записывает в PrimitiveData.ObjectOrientation значение LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 22).xyz
444       Записывает в PrimitiveData.LightmapDataIndex значение asuint(LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 22).w)
445       Записывает в PrimitiveData.NonUniformScale значение LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 23)
446       Записывает в PrimitiveData.PreSkinnedLocalBoundsMin значение LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 24).xyz
447       Записывает в PrimitiveData.NaniteResourceID значение asuint(LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 24).w)
448       Записывает в PrimitiveData.PreSkinnedLocalBoundsMax значение LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 25).xyz
449       Записывает в PrimitiveData.NaniteHierarchyOffset значение asuint(LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 25).w)
450       Записывает в PrimitiveData.LocalObjectBoundsMin значение LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 26).xyz
451       Записывает в PrimitiveData.ObjectBoundsY значение LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 26).w
452       Записывает в PrimitiveData.LocalObjectBoundsMax значение LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 27).xyz
453       Записывает в PrimitiveData.ObjectBoundsZ значение LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 27).w
454       Записывает в PrimitiveData.InstanceLocalBoundsCenter значение LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 28).xyz
455       Записывает в PrimitiveData.InstancePayloadDataOffset значение asuint(LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 28).w)
456       Записывает в PrimitiveData.InstanceLocalBoundsExtent значение LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 29).xyz
457       Записывает в PrimitiveData.InstancePayloadDataStride значение asuint(LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 29).w) & 0x00FFFFFFu
458       Записывает в PrimitiveData.InstancePayloadExtensionSize значение asuint(LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 29).w) >> 24
459       Записывает в PrimitiveData.WireframeColor значение UnpackColorRGB24(LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 30).x)
460       Записывает в PrimitiveData.PrimitiveColor значение UnpackColorRGB24(LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 30).y)
461       Записывает в PrimitiveData.PackedNaniteFlags значение asuint(LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 30).z)
463       Записывает в PrimitiveData.InstanceDrawDistanceMinMaxSquared значение LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 31).xy
464       Записывает в PrimitiveData.InstanceWPODisableDistanceSquared значение LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 31).z
465       Записывает в PrimitiveData.NaniteRayTracingDataOffset значение asuint(LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 31).w)
466       Записывает в PrimitiveData.MaxWPOExtent значение LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 32).x
467       Записывает в PrimitiveData.CustomStencilValueAndMask значение asuint(LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 32).y)
468       Записывает в PrimitiveData.PixelProgrammableDistanceSquared значение LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 32).z
469       Записывает в PrimitiveData.MaterialDisplacementFadeOutSize значение LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 32).w
470       Записывает в PrimitiveData.MeshPaintTextureDescriptor значение asuint(LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 33).xy)
471       Записывает в PrimitiveData.NaniteAssemblyTransformOffset значение asuint(LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 33).z)
472       Записывает в PrimitiveData.NaniteAssemblyTransformCount значение asuint(LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 33).w)
473       Записывает в PrimitiveData.MaterialCacheDescriptor значение asuint(LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 34).x)
474       Записывает в PrimitiveData.AnimationMinScreenSize значение LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 34).y
475       Записывает в PrimitiveData.InstancingFadeOutParams значение LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 34).zw
479       Объявляет — UNROLL for (uint DataIndex = 0;
480       Операция — DataIndex < NUM_CUSTOM_PRIMITIVE_DATA
480       Фрагмент с неоднозначным синтаксисом — ++DataIndex)
482       Записывает в PrimitiveData.CustomPrimitiveData[DataIndex] значение LoadPrimitivePrimitiveSceneDataElement(PrimitiveIndex, 35 + DataIndex)
484       Возвращает PrimitiveData
```

<a id="sym-928089"></a>

## GetPrimitiveData

Shaders/Private/SceneData.ush, строка 490 · function

```
FPrimitiveSceneData GetPrimitiveData(uint PrimitiveId)
```

Возвращает результат GetPrimitiveDataFromUniformBuffer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–493

```
492 Возвращает GetPrimitiveDataFromUniformBuffer()
```

<a id="sym-928090"></a>

## GetPrimitive_DeterminantSign_FromFlags

Shaders/Private/SceneData.ush, строка 497 · function

```
float GetPrimitive_DeterminantSign_FromFlags(uint Flags)
```

Возвращает результат CondMask с аргументами Flags & PRIMITIVE_SCENE_DATA_FLAG_DETERMINANT_SIGN, -1.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 497–500

```
499 Возвращает CondMask(Flags & PRIMITIVE_SCENE_DATA_FLAG_DETERMINANT_SIGN, -1.0f, 1.0f)
```

<a id="sym-928091"></a>

## GetPrimitive_DeterminantSign

Shaders/Private/SceneData.ush, строка 502 · function

```
float GetPrimitive_DeterminantSign(uint PrimitiveId)
```

AST · строки 502–505

```
504 Возвращает GetPrimitive_DeterminantSign_FromFlags(GetPrimitiveData(PrimitiveId).Flags)
```

<a id="sym-928092"></a>

## GetPrimitive_DeterminantSign

Shaders/Private/SceneData.ush, строка 508 · function

```
float GetPrimitive_DeterminantSign(FPrimitiveSceneData Primitive)
```

Возвращает результат GetPrimitive_DeterminantSign_FromFlags с аргументами Primitive.Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 508–511

```
510 Возвращает GetPrimitive_DeterminantSign_FromFlags(Primitive.Flags)
```

<a id="sym-928093"></a>

## GetPrimitive_PerObjectGBufferData_FromFlags

Shaders/Private/SceneData.ush, строка 514 · function

```
float GetPrimitive_PerObjectGBufferData_FromFlags(uint Flags)
```

AST · строки 514–519

```
516 Объявляет — const float CapsuleRepresentation = CondMask(Flags & PRIMITIVE_SCENE_DATA_FLAG_HAS_CAPSULE_REPRESENTATION, 1.0f, 0.0f);
517 Объявляет — const float CastContactShadow = CondMask(Flags & PRIMITIVE_SCENE_DATA_FLAG_HAS_CAST_CONTACT_SHADOW, 1.0f, 0.0f);
518 Возвращает (2.0f * CapsuleRepresentation + CastContactShadow) / 3.0f
```

<a id="sym-928094"></a>

## GetPrimitive_PerObjectGBufferData

Shaders/Private/SceneData.ush, строка 521 · function

```
float GetPrimitive_PerObjectGBufferData(uint PrimitiveId)
```

AST · строки 521–524

```
523 Возвращает GetPrimitive_PerObjectGBufferData_FromFlags(GetPrimitiveData(PrimitiveId).Flags)
```

<a id="sym-928095"></a>

## GetPrimitive_PerObjectGBufferData

Shaders/Private/SceneData.ush, строка 527 · function

```
float GetPrimitive_PerObjectGBufferData(FPrimitiveSceneData Primitive)
```

Возвращает результат GetPrimitive_PerObjectGBufferData_FromFlags с аргументами Primitive.Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–530

```
529 Возвращает GetPrimitive_PerObjectGBufferData_FromFlags(Primitive.Flags)
```

<a id="sym-928096"></a>

## GetPrimitive_LightingChannelMask_FromFlags

Shaders/Private/SceneData.ush, строка 533 · function

```
uint GetPrimitive_LightingChannelMask_FromFlags(uint Flags)
```

AST · строки 533–539

```
535 Объявляет — const uint Channel0 = CondMask(Flags & PRIMITIVE_SCENE_DATA_FLAG_LIGHTING_CHANNEL_0, 1u, 0u);
536 Объявляет — const uint Channel1 = CondMask(Flags & PRIMITIVE_SCENE_DATA_FLAG_LIGHTING_CHANNEL_1, 1u, 0u);
537 Объявляет — const uint Channel2 = CondMask(Flags & PRIMITIVE_SCENE_DATA_FLAG_LIGHTING_CHANNEL_2, 1u, 0u);
538 Возвращает (Channel0 | (Channel1 << 1u) | (Channel2 << 2u))
```

<a id="sym-928097"></a>

## GetPrimitive_LightingChannelMask

Shaders/Private/SceneData.ush, строка 541 · function

```
uint GetPrimitive_LightingChannelMask(uint PrimitiveId)
```

AST · строки 541–544

```
543 Возвращает GetPrimitive_LightingChannelMask_FromFlags(GetPrimitiveData(PrimitiveId).Flags)
```

<a id="sym-928098"></a>

## GetPrimitive_LightingChannelMask

Shaders/Private/SceneData.ush, строка 547 · function

```
uint GetPrimitive_LightingChannelMask(FPrimitiveSceneData Primitive)
```

Возвращает результат GetPrimitive_LightingChannelMask_FromFlags с аргументами Primitive.Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 547–550

```
549 Возвращает GetPrimitive_LightingChannelMask_FromFlags(Primitive.Flags)
```

<a id="sym-928099"></a>

## UnpackHitProxyId

Shaders/Private/SceneData.ush, строка 553 · function

```
float3 UnpackHitProxyId(uint HitProxyPacked)
```

AST · строки 553–562

```
556 Возвращает float3 ( float((HitProxyPacked ) & 0xFF), float((HitProxyPacked >> 8u) & 0xFF), float((HitProxyPacked >> 16u) & 0xFF) ) * (1.0f / 255.0f)
```

<a id="sym-928100"></a>

## GetSceneData

Shaders/Private/SceneData.ush, строка 619 · function

```
FSceneData GetSceneData()
```

AST · строки 619–660

```
621 Объявляет — FSceneData SceneData;
622 Ветка препроцессора — #if USE_GLOBAL_GPU_SCENE_DATA
623   Записывает в SceneData.FrameNumber значение GPUSceneFrameNumber
624   Записывает в SceneData.InstanceDataTileSizeLog2 значение GPUSceneInstanceDataTileSizeLog2
625   Записывает в SceneData.InstanceDataTileSizeMask значение GPUSceneInstanceDataTileSizeMask
626   Записывает в SceneData.InstanceDataTileStride значение GPUSceneInstanceDataTileStride
627   Записывает в SceneData.MaxPersistentPrimitiveIndex значение GPUSceneMaxPersistentPrimitiveIndex
628   Записывает в SceneData.MaxAllocatedInstanceId значение GPUSceneMaxAllocatedInstanceId
629   Записывает в SceneData.NumLightmapDataItems значение GPUSceneNumLightmapDataItems
630   Ветка препроцессора — #elif USE_GPU_SCENE_DATA_RW
632     Ветка препроцессора — #if ENABLE_SCENE_DATA_DX11_UB_ERROR_WORKAROUND
633       Записывает в SceneData.FrameNumber значение GPUSceneFrameNumber
634       Записывает в SceneData.InstanceDataTileSizeLog2 значение GPUSceneInstanceDataTileSizeLog2
635       Записывает в SceneData.InstanceDataTileSizeMask значение GPUSceneInstanceDataTileSizeMask
636       Записывает в SceneData.InstanceDataTileStride значение GPUSceneInstanceDataTileStride
637       Записывает в SceneData.MaxPersistentPrimitiveIndex значение GPUSceneMaxPersistentPrimitiveIndex
638       Записывает в SceneData.MaxAllocatedInstanceId значение GPUSceneMaxAllocatedInstanceId
639       Записывает в SceneData.NumLightmapDataItems значение GPUSceneNumLightmapDataItems
640       Ветка препроцессора — #else
641         Записывает в SceneData.FrameNumber значение GPUSceneWriter.GPUSceneFrameNumber
642         Записывает в SceneData.InstanceDataTileSizeLog2 значение GPUSceneWriter.InstanceDataTileSizeLog2
643         Записывает в SceneData.InstanceDataTileSizeMask значение GPUSceneWriter.InstanceDataTileSizeMask
644         Записывает в SceneData.InstanceDataTileStride значение GPUSceneWriter.InstanceDataTileStride
645         Записывает в SceneData.MaxPersistentPrimitiveIndex значение GPUSceneWriter.GPUSceneMaxPersistentPrimitiveIndex
646         Записывает в SceneData.MaxAllocatedInstanceId значение GPUSceneWriter.GPUSceneMaxAllocatedInstanceId
647         Записывает в SceneData.NumLightmapDataItems значение GPUSceneWriter.GPUSceneNumLightmapDataItems
650     Ветка препроцессора — #else
651       Записывает в SceneData.FrameNumber значение Scene.GPUScene.GPUSceneFrameNumber
652       Записывает в SceneData.InstanceDataTileSizeLog2 значение Scene.GPUScene.GPUSceneInstanceDataTileSizeLog2
653       Записывает в SceneData.InstanceDataTileSizeMask значение Scene.GPUScene.GPUSceneInstanceDataTileSizeMask
654       Записывает в SceneData.InstanceDataTileStride значение Scene.GPUScene.GPUSceneInstanceDataTileStride
655       Записывает в SceneData.MaxPersistentPrimitiveIndex значение Scene.GPUScene.GPUSceneMaxPersistentPrimitiveIndex
656       Записывает в SceneData.MaxAllocatedInstanceId значение Scene.GPUScene.GPUSceneMaxAllocatedInstanceId
657       Записывает в SceneData.NumLightmapDataItems значение Scene.GPUScene.GPUSceneNumLightmapDataItems
659 Возвращает SceneData
```

<a id="sym-928101"></a>

## GetGPUSceneFrameNumber

Shaders/Private/SceneData.ush, строка 662 · function

```
uint GetGPUSceneFrameNumber()
```

AST · строки 662–665

```
664 Возвращает GetSceneData().FrameNumber
```

<a id="sym-928102"></a>

## CalcInstanceDataIndex

Shaders/Private/SceneData.ush, строка 670 · function

```
uint CalcInstanceDataIndex(uint InstanceId,uint ArrayIndex)
```

AST · строки 670–676

```
672 Объявляет — FSceneData SceneData = GetSceneData();
673 Объявляет — uint TileId = InstanceId >> SceneData.InstanceDataTileSizeLog2;
674 Объявляет — uint IdInTile = InstanceId & SceneData.InstanceDataTileSizeMask;
675 Возвращает SceneData.InstanceDataTileStride * TileId + (ArrayIndex << SceneData.InstanceDataTileSizeLog2) + IdInTile
```

<a id="sym-928103"></a>

## LoadInstanceSceneDataElement

Shaders/Private/SceneData.ush, строка 678 · function

```
float4 LoadInstanceSceneDataElement(uint Index)
```

AST · строки 678–694

```
680 Ветка препроцессора — #if SHADER_USES_PRIMITIVE_UBO
681   Возвращает 0
682   Ветка препроцессора — #elif USE_GLOBAL_GPU_SCENE_DATA
683     Возвращает GPUSceneInstanceSceneData[Index]
684     Ветка препроцессора — #elif USE_GPU_SCENE_DATA_RW
686       Ветка препроцессора — #if ENABLE_SCENE_DATA_DX11_UB_ERROR_WORKAROUND
687         Возвращает GPUSceneInstanceSceneDataRW[Index]
688         Ветка препроцессора — #else
689           Возвращает GPUSceneWriter.GPUSceneInstanceSceneDataRW[Index]
691       Ветка препроцессора — #else
692         Возвращает Scene.GPUScene.GPUSceneInstanceSceneData[Index]
```

<a id="sym-928104"></a>

## LoadInstanceSceneDataElement

Shaders/Private/SceneData.ush, строка 696 · function

```
float4 LoadInstanceSceneDataElement(uint InstanceId,uint ArrayIndex)
```

AST · строки 696–699

```
698 Возвращает LoadInstanceSceneDataElement(CalcInstanceDataIndex(InstanceId, ArrayIndex))
```

<a id="sym-928105"></a>

## LoadInstancePayloadDataElement

Shaders/Private/SceneData.ush, строка 701 · function

```
float4 LoadInstancePayloadDataElement(uint Index)
```

AST · строки 701–717

```
703 Ветка препроцессора — #if SHADER_USES_PRIMITIVE_UBO
704   Возвращает 0
705   Ветка препроцессора — #elif USE_GLOBAL_GPU_SCENE_DATA
706     Возвращает GPUSceneInstancePayloadData[Index]
707     Ветка препроцессора — #elif USE_GPU_SCENE_DATA_RW
709       Ветка препроцессора — #if ENABLE_SCENE_DATA_DX11_UB_ERROR_WORKAROUND
710         Возвращает GPUSceneInstancePayloadDataRW[Index]
711         Ветка препроцессора — #else
712           Возвращает GPUSceneWriter.GPUSceneInstancePayloadDataRW[Index]
714       Ветка препроцессора — #else
715         Возвращает Scene.GPUScene.GPUSceneInstancePayloadData[Index]
```

<a id="sym-928106"></a>

## LoadInstancePayloadExtensionElement

Shaders/Private/SceneData.ush, строка 719 · function

```
float4 LoadInstancePayloadExtensionElement(FInstanceSceneData InstanceData,uint Index)
```

AST · строки 719–723

```
721 Вызывает checkSlow(InstanceData.PayloadExtensionOffset != INVALID_INSTANCE_PAYLOAD_OFFSET)
722 Возвращает LoadInstancePayloadDataElement(InstanceData.PayloadExtensionOffset + Index)
```

<a id="sym-928107"></a>

## LoadInstanceCustomDataElement

Shaders/Private/SceneData.ush, строка 725 · function

```
float4 LoadInstanceCustomDataElement(FInstanceSceneData SceneData,uint Float4Index)
```

AST · строки 725–740

```
727 Ветка препроцессора — #if ENABLE_PER_INSTANCE_CUSTOM_DATA
728   Ветка препроцессора — #if SHADER_USES_PRIMITIVE_UBO
730     Возвращает (float4)0.0f
731     Ветка препроцессора — #else
732       Объявляет — const uint NumCustomFloat4s = (SceneData.CustomDataCount + 3u) >> 2u;
733       Если (SceneData.CustomDataOffset != 0xFFFFFFFFu && Float4Index < NumCustomFloat4s)
735         Возвращает LoadInstancePayloadDataElement(SceneData.CustomDataOffset + Float4Index)
739 Возвращает (float4)0.0f
```

<a id="sym-928108"></a>

## LoadInstanceCustomDataFloat

Shaders/Private/SceneData.ush, строка 742 · function

```
float LoadInstanceCustomDataFloat(FInstanceSceneData SceneData,uint FloatIndex)
```

AST · строки 742–756

```
744 Ветка препроцессора — #if ENABLE_PER_INSTANCE_CUSTOM_DATA
745   Ветка препроцессора — #if SHADER_USES_PRIMITIVE_UBO
746     Возвращает LoadInstanceCustomDataElementUBO(SceneData.PrimitiveId, FloatIndex, 0.0f)
747     Ветка препроцессора — #else
748       Объявляет — const uint Float4Index = FloatIndex >> 2u;
749       Объявляет — const uint ComponentIndex = FloatIndex % 4u;
750       Объявляет — const float4 Element = LoadInstanceCustomDataElement(SceneData, Float4Index);
751       Возвращает Element[ComponentIndex]
753   Ветка препроцессора — #else
754     Возвращает 0.0f
```

<a id="sym-928109"></a>

## GetHemiOrthoBasis

Shaders/Private/SceneData.ush, строка 759 · function

```
void GetHemiOrthoBasis(inout float3 BasisX,inout float3 BasisY,float3 BasisZ)
```

AST · строки 759–765

```
761 Объявляет — float A = 1.0f / ( 1.0f + BasisZ.z );
762 Объявляет — float B = -BasisZ.x * BasisZ.y * A;
763 Записывает в BasisX значение float3( 1.0f - BasisZ.x * BasisZ.x * A, B, -BasisZ.x )
764 Записывает в BasisY значение float3( B, 1.0f - BasisZ.y * BasisZ.y * A, -BasisZ.y )
```

<a id="sym-928110"></a>

## EncodeScaleAndRotation

Shaders/Private/SceneData.ush, строка 767 · function

```
uint4 EncodeScaleAndRotation(float3 Scale,float3x3 Axis)
```

AST · строки 767–845

```
769 Объявляет — const uint ExpBits = 8;
770 Объявляет — const uint ExpBias = ( 1u << (ExpBits - 1) ) - 1;
771 Объявляет — const uint SignMantissaBits = 16;
772 Объявляет — const uint SignMantissaMask = (1u << SignMantissaBits) - 1;
773 Объявляет — const uint MantissaBits = SignMantissaBits - 1;
774 Объявляет — const float Sqrt2 = 1.41421356f;
776 Объявляет — uint4 Output;
780 Если ( Axis[2].z < 0.0f )
782   Обновляет Axis[2] операцией *= с -1.0f
783   Обновляет Scale.z операцией *= с -1.0f
786 Объявляет — float2 OctZ = UnitVectorToHemiOctahedron( Axis[2] );
788 Объявляет — float3 BasisX, BasisY;
789 Вызывает GetHemiOrthoBasis( BasisX, BasisY, Axis[2] )
791 Объявляет — float X = dot(Axis[0], BasisX);
792 Объявляет — float Y = dot(Axis[0], BasisY);
794 Объявляет — float aX = abs( X );
795 Объявляет — float aY = abs( Y );
797 Объявляет — bool bSpinIsX = aX < aY;
798 Объявляет — float Spin0 = bSpinIsX ? X : Y;
799 Объявляет — float Spin1 = bSpinIsX ? Y : X;
800 Объявляет — float Sign1 = Spin1 < 0.0f ? -1.0f : 1.0f;
803 Обновляет Scale.x операцией *= с Sign1
804 Обновляет Spin0 операцией *= с Sign1
806 Объявляет — float3 GeneratedY = cross(Axis[2], Axis[0]);
807 Обновляет Scale.y операцией *= с dot( Axis[1], GeneratedY ) < 0.0f ? -Sign1 : Sign1
810 Записывает в Output.x значение (((int)round( OctZ.x * 32767.0f ) + 32768) & 0xFFFF) << 0
811 Обновляет Output.x операцией |= с (((int)round( OctZ.y * 32767.0f ) + 32768) & 0xFFFF) << 16
815 Записывает в Output.y значение ((int)round( Spin0 * 16383.0f * Sqrt2 ) + 16384)
816 Обновляет Output.y операцией |= с bSpinIsX ? (1u << 15) : 0
821 Объявляет — float MaxComponent = max3(abs(Scale.x), abs(Scale.y), abs(Scale.z));
822 Объявляет — uint MaxComponentExponent = (asuint(MaxComponent) & 0x7f800000u) >> 23;
827 Объявляет — uint SharedExp = MaxComponentExponent + 1;
829 Объявляет — float ExpScale = asfloat(((127 + ExpBias + MantissaBits - SharedExp) & 0xFFu) << 23);
831 Если ( (uint)round( MaxComponent * ExpScale ) == (1u << MantissaBits) )
834   Операция — SharedExp++
835   Обновляет ExpScale операцией *= с 0.5f
838 Записывает в Output.z значение (((int)round( Scale.x * ExpScale ) + (1u << MantissaBits)) & 0xFFFFu) << 0
839 Обновляет Output.z операцией |= с (((int)round( Scale.y * ExpScale ) + (1u << MantissaBits)) & 0xFFFFu) << 16
840 Записывает в Output.w значение (((int)round( Scale.z * ExpScale ) + (1u << MantissaBits)) & 0xFFFFu) << 0
841 Обновляет Output.w операцией |= с SharedExp << 16
844 Возвращает Output
```

<a id="sym-928111"></a>

## EncodeScaleAndRotation

Shaders/Private/SceneData.ush, строка 847 · function

```
uint4 EncodeScaleAndRotation(float3x3 InTransform)
```

AST · строки 847–860

```
849 Объявляет — float3 Scale = { length(InTransform[0]), length(InTransform[1]), length(InTransform[2]) };
854 Объявляет — float3x3 Axis = { InTransform[0] / Scale.x, InTransform[1] / Scale.y, InTransform[2] / Scale.z };
859 Возвращает EncodeScaleAndRotation(Scale, Axis)
```

<a id="sym-928112"></a>

## EncodeTransform

Shaders/Private/SceneData.ush, строка 862 · function

```
void EncodeTransform(float4x4 InTransform,inout uint4 OutRotationScale,inout float3 OutTranslation)
```

AST · строки 862–866

```
864 Записывает в OutRotationScale значение EncodeScaleAndRotation((float3x3)InTransform)
865 Записывает в OutTranslation значение InTransform[3].xyz
```

<a id="sym-928113"></a>

## DecodeTransform

Shaders/Private/SceneData.ush, строка 868 · function

```
float4x4 DecodeTransform(uint4 RotationScale,float3 Translation,inout float3 Scale)
```

AST · строки 868–941

```
870 Объявляет — float4x4 M = 0.0;
871 Записывает в M[3].xyz значение Translation
872 Записывает в M[3].w значение 1.0
876 Объявляет — float3 Rotation = { ( RotationScale[0] >> 0 ) & 0xffff, ( RotationScale[0] >> 16 ) & 0xffff, ( RotationScale[1] >> 0 ) & 0x7fff };
883 Объявляет — float2 OctZ = ( Rotation.xy - 32768 ) * (1.0f / 32767.0f);
884 Объявляет — float Spin0 = ( Rotation.z - 16384 ) * (0.70710678f / 16383.0f);
885 Объявляет — bool bSpinIsX = RotationScale[1] & 0x8000;
887 Записывает в M[2].xyz значение HemiOctahedronToUnitVector( OctZ )
889 Объявляет — float3 BasisX, BasisY;
890 Вызывает GetHemiOrthoBasis( BasisX, BasisY, M[2].xyz )
892 Объявляет — float Spin1 = sqrt( 1.0f - Spin0 * Spin0 );
893 Объявляет — float X = bSpinIsX ? Spin0 : Spin1;
894 Объявляет — float Y = bSpinIsX ? Spin1 : Spin0;
896 Записывает в M[0].xyz значение BasisX * X + BasisY * Y
897 Записывает в M[1].xyz значение cross( M[2].xyz, M[0].xyz )
902 Объявляет — const uint SignMantissaBits = 16;
903 Объявляет — const uint SignMantissaMask = (1u << SignMantissaBits) - 1;
904 Объявляет — const uint MantissaBits = SignMantissaBits - 1;
906 Ветка препроцессора — #if 0
907   Объявляет — uint SharedExp = RotationScale[3] >> 22;
909   Объявляет — float ExpScale = asfloat( ( SharedExp - MantissaBits ) << 23 );
911   Объявляет — int3 Mantissa = { ( RotationScale[2] >> 0 ), ( RotationScale[2] >> 18 ) | ( RotationScale[3] << 14 ), ( RotationScale[3] >> 4 ) };
917   Ветка препроцессора — #else
918     Объявляет — uint SharedExp = RotationScale[3] >> 16;
920     Объявляет — float ExpScale = asfloat( ( SharedExp - MantissaBits ) << 23 );
922     Объявляет — uint3 Mantissa = { RotationScale[2] >> 0, RotationScale[2] >> 16, RotationScale[3] >> 0 };
930 Обновляет Mantissa операцией &= с SignMantissaMask
931 Записывает в Scale значение Mantissa
932 Обновляет Scale операцией -= с 1u << MantissaBits
933 Обновляет Scale операцией *= с ExpScale
935 Обновляет M[0] операцией *= с Scale[0]
936 Обновляет M[1] операцией *= с Scale[1]
937 Обновляет M[2] операцией *= с Scale[2]
940 Возвращает M
```

<a id="sym-928114"></a>

## UnpackPrimitiveIdAndInstanceFlags

Shaders/Private/SceneData.ush, строка 944 · function

```
void UnpackPrimitiveIdAndInstanceFlags(uint PackedPrimitiveIdAndFlags,inout uint OutPrimitiveId,inout uint OutInstanceFlags)
```

AST · строки 944–948

```
946 Записывает в OutPrimitiveId значение BitFieldExtractU32(PackedPrimitiveIdAndFlags, PRIMITIVE_ID_NUM_BITS, 0)
947 Записывает в OutInstanceFlags значение BitFieldExtractU32(PackedPrimitiveIdAndFlags, INSTANCE_SCENE_DATA_FLAGS_NUM_BITS, PRIMITIVE_ID_NUM_BITS)
```

<a id="sym-928115"></a>

## PackPrimitiveIdAndInstanceFlags

Shaders/Private/SceneData.ush, строка 950 · function

```
uint PackPrimitiveIdAndInstanceFlags(uint PrimitiveId,uint InstanceFlags)
```

AST · строки 950–953

```
952 Возвращает (PrimitiveId & PRIMITIVE_ID_MASK) | (InstanceFlags << PRIMITIVE_ID_NUM_BITS)
```

<a id="sym-928116"></a>

## LoadInstancePrimitiveIdAndFlags

Shaders/Private/SceneData.ush, строка 955 · function

```
void LoadInstancePrimitiveIdAndFlags(uint InstanceId,inout uint OutPrimitiveId,inout uint OutInstanceFlags)
```

AST · строки 955–959

```
957 Объявляет — const uint PackedPrimitiveIdAndFlags = asuint(LoadInstanceSceneDataElement(InstanceId, 0).x);
958 Вызывает UnpackPrimitiveIdAndInstanceFlags(PackedPrimitiveIdAndFlags, OutPrimitiveId, OutInstanceFlags)
```

<a id="sym-928117"></a>

## UnpackInstanceRelativeIdAndCustomDataCount

Shaders/Private/SceneData.ush, строка 962 · function

```
void UnpackInstanceRelativeIdAndCustomDataCount(uint PackedRelativeIdAndCustomDataCount,inout uint OutRelativeId,inout uint OutCustomDataCount)
```

AST · строки 962–966

```
964 Записывает в OutRelativeId значение BitFieldExtractU32(PackedRelativeIdAndCustomDataCount, INSTANCE_RELATIVE_ID_NUM_BITS, 0)
965 Записывает в OutCustomDataCount значение BitFieldExtractU32(PackedRelativeIdAndCustomDataCount, INSTANCE_CUSTOM_DATA_COUNT_NUM_BITS, INSTANCE_RELATIVE_ID_NUM_BITS)
```

<a id="sym-928118"></a>

## PackInstanceRelativeIdAndCustomDataCount

Shaders/Private/SceneData.ush, строка 968 · function

```
uint PackInstanceRelativeIdAndCustomDataCount(uint RelativeId,uint CustomDataCount)
```

AST · строки 968–971

```
970 Возвращает (RelativeId & INSTANCE_RELATIVE_ID_MASK) | (CustomDataCount << INSTANCE_RELATIVE_ID_NUM_BITS)
```

<a id="sym-928119"></a>

## LoadInstanceRelativeIdAndCustomDataCount

Shaders/Private/SceneData.ush, строка 973 · function

```
void LoadInstanceRelativeIdAndCustomDataCount(uint InstanceId,inout uint OutPrimitiveId,inout uint OutInstanceFlags)
```

AST · строки 973–977

```
975 Объявляет — const uint PackedRelativeIdAndCustomDataCount = asuint(LoadInstanceSceneDataElement(InstanceId, 0).y);
976 Вызывает UnpackInstanceRelativeIdAndCustomDataCount(PackedRelativeIdAndCustomDataCount, OutPrimitiveId, OutInstanceFlags)
```

<a id="sym-928120"></a>

## GetInstanceDeterminantSignFromFlags

Shaders/Private/SceneData.ush, строка 980 · function

```
float GetInstanceDeterminantSignFromFlags(uint Flags)
```

Возвращает результат CondMask с аргументами Flags & INSTANCE_SCENE_DATA_FLAG_DETERMINANT_SIGN, -1.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 980–984

```
983 Возвращает CondMask(Flags & INSTANCE_SCENE_DATA_FLAG_DETERMINANT_SIGN, -1.0f, 1.0f)
```

<a id="sym-928121"></a>

## SetInstanceDeterminantSignFlag

Shaders/Private/SceneData.ush, строка 986 · function

```
void SetInstanceDeterminantSignFlag(float Determinant,inout uint Flags)
```

AST · строки 986–996

```
988 Если (Determinant < 0.0f)
990   Обновляет Flags операцией |= с INSTANCE_SCENE_DATA_FLAG_DETERMINANT_SIGN
992 Иначе
994   Обновляет Flags операцией &= с ~INSTANCE_SCENE_DATA_FLAG_DETERMINANT_SIGN
```

<a id="sym-928122"></a>

## GetInstancePayloadDataOffsets

Shaders/Private/SceneData.ush, строка 999 · function

```
FInstancePayloadDataOffsets GetInstancePayloadDataOffsets(uint PrimitiveId,uint Flags,uint InstanceRelativeId)
```

AST · строки 999–1079

```
1001 Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveData(PrimitiveId);
1003 Объявляет — const uint PayloadDataRelativeOffset = InstanceRelativeId * PrimitiveData.InstancePayloadDataStride;
1004 Объявляет — const uint PayloadDataGlobalOffset = PayloadDataRelativeOffset + PrimitiveData.InstancePayloadDataOffset;
1006 Объявляет — const bool bHasHierarchyOffset = (Flags & INSTANCE_SCENE_DATA_FLAG_HAS_HIERARCHY_OFFSET) != 0u;
1007 Объявляет — const bool bHasLocalBounds = (Flags & INSTANCE_SCENE_DATA_FLAG_HAS_LOCAL_BOUNDS) != 0u;
1008 Объявляет — const bool bHasDynamicData = (Flags & INSTANCE_SCENE_DATA_FLAG_HAS_DYNAMIC_DATA) != 0u;
1009 Объявляет — const bool bHasSkinningData = (Flags & INSTANCE_SCENE_DATA_FLAG_HAS_SKINNING_DATA) != 0u;
1010 Объявляет — const bool bHasLightShadowUVBias = (Flags & INSTANCE_SCENE_DATA_FLAG_HAS_LIGHTSHADOW_UV_BIAS) != 0u;
1011 Объявляет — const bool bHasCustomData = (Flags & INSTANCE_SCENE_DATA_FLAG_HAS_CUSTOM_DATA) != 0u;
1012 Объявляет — const bool bHasPayloadExtension = (Flags & INSTANCE_SCENE_DATA_FLAG_HAS_PAYLOAD_EXTENSION) != 0u;
1013 Ветка препроцессора — #if USE_EDITOR_SHADERS
1014   Объявляет — const bool bHasEditorData = (Flags & INSTANCE_SCENE_DATA_FLAG_HAS_EDITOR_DATA) != 0u;
1015   Ветка препроцессора — #else
1016     Объявляет — const bool bHasEditorData = false;
1019 Объявляет — uint CurOffset = PayloadDataGlobalOffset;
1022 Объявляет — FInstancePayloadDataOffsets Offsets;
1023 Записывает в Offsets.HierarchyOffset значение INVALID_INSTANCE_PAYLOAD_OFFSET
1024 Записывает в Offsets.EditorData значение INVALID_INSTANCE_PAYLOAD_OFFSET
1025 Записывает в Offsets.LocalBounds значение INVALID_INSTANCE_PAYLOAD_OFFSET
1026 Записывает в Offsets.DynamicData значение INVALID_INSTANCE_PAYLOAD_OFFSET
1027 Записывает в Offsets.SkinningData значение INVALID_INSTANCE_PAYLOAD_OFFSET
1028 Записывает в Offsets.LightShadowUVBias значение INVALID_INSTANCE_PAYLOAD_OFFSET
1029 Записывает в Offsets.PayloadExtension значение INVALID_INSTANCE_PAYLOAD_OFFSET
1030 Записывает в Offsets.CustomData значение INVALID_INSTANCE_PAYLOAD_OFFSET
1033 Если (bHasHierarchyOffset)
1035   Записывает в Offsets.HierarchyOffset значение CurOffset
1038 Если (bHasSkinningData)
1040   Записывает в Offsets.SkinningData значение CurOffset
1043 Если (bHasLocalBounds)
1045   Записывает в Offsets.LocalBounds значение CurOffset
1047 Обновляет CurOffset операцией += с CondMask(bHasLocalBounds, 2u, CondMask(bHasHierarchyOffset || bHasSkinningData, 1u, 0u))
1049 Если (bHasDynamicData)
1051   Записывает в Offsets.DynamicData значение CurOffset
1052   Обновляет CurOffset операцией += с InstanceTransformSizeFloat4Count
1055 Если (bHasEditorData)
1057   Записывает в Offsets.EditorData значение CurOffset
1058   Операция — ++CurOffset
1061 Если (bHasLightShadowUVBias)
1063   Записывает в Offsets.LightShadowUVBias значение CurOffset
1064   Операция — ++CurOffset
1067 Если (bHasPayloadExtension)
1069   Записывает в Offsets.PayloadExtension значение CurOffset
1070   Обновляет CurOffset операцией += с PrimitiveData.InstancePayloadExtensionSize
1073 Если (bHasCustomData)
1075   Записывает в Offsets.CustomData значение CurOffset
1078 Возвращает Offsets
```

<a id="sym-928123"></a>

## ComputeInstanceDerivedData

Shaders/Private/SceneData.ush, строка 1081 · function

```
void ComputeInstanceDerivedData(inout FInstanceSceneData InstanceData,float3 PositionHigh,float4x4 LocalToRelativeWorld)
```

AST · строки 1081–1109

```
1087 Ветка препроцессора — #if !PLATFORM_ALLOW_SCENE_DATA_COMPRESSED_TRANSFORMS && !SHADER_USES_PRIMITIVE_UBO
1089   Объявляет — float3 Scale2;
1090   Записывает в Scale2.x значение length2(LocalToRelativeWorld[0].xyz)
1091   Записывает в Scale2.y значение length2(LocalToRelativeWorld[1].xyz)
1092   Записывает в Scale2.z значение length2(LocalToRelativeWorld[2].xyz)
1094   Записывает в InstanceData.InvNonUniformScale значение rsqrt(Scale2)
1095   Записывает в InstanceData.NonUniformScale.xyz значение Scale2 * InstanceData.InvNonUniformScale
1098 Записывает в InstanceData.NonUniformScale.w значение max3( InstanceData.NonUniformScale.x, InstanceData.NonUniformScale.y, InstanceData.NonUniformScale.z )
1099 Записывает в InstanceData.DeterminantSign значение GetInstanceDeterminantSignFromFlags(InstanceData.Flags)
1101 Объявляет — float4x4 RelativeWorldToLocal = LocalToRelativeWorld;
1102 Обновляет RelativeWorldToLocal[0].xyz операцией *= с Pow2(InstanceData.InvNonUniformScale.x)
1103 Обновляет RelativeWorldToLocal[1].xyz операцией *= с Pow2(InstanceData.InvNonUniformScale.y)
1104 Обновляет RelativeWorldToLocal[2].xyz операцией *= с Pow2(InstanceData.InvNonUniformScale.z)
1105 Записывает в RelativeWorldToLocal[3].xyz значение 0.0f
1106 Записывает в RelativeWorldToLocal значение transpose(RelativeWorldToLocal)
1107 Записывает в RelativeWorldToLocal[3].xyz значение mul(float4(-LocalToRelativeWorld[3].xyz, 0.0f), RelativeWorldToLocal).xyz
1108 Записывает в InstanceData.WorldToLocal значение MakeDFInverseMatrix(PositionHigh, RelativeWorldToLocal)
```

<a id="sym-928124"></a>

## GetInstanceSceneDataInternal

Shaders/Private/SceneData.ush, строка 1111 · function

```
FInstanceSceneData GetInstanceSceneDataInternal(uint InstanceId,bool bCheckValid)
```

AST с фрагментами · строки 1111–1252

```
1113 Объявляет — FInstanceSceneData InstanceData = (FInstanceSceneData)0;
1115 Записывает в InstanceData.InstanceId значение InstanceId
1122 Вызывает LoadInstancePrimitiveIdAndFlags(InstanceId, InstanceData.PrimitiveId, InstanceData.Flags)
1123 Записывает в InstanceData.ValidInstance значение InstanceData.PrimitiveId != INVALID_PRIMITIVE_ID && ((InstanceData.Flags & INSTANCE_SCENE_DATA_FLAG_HIDDEN) == 0u)
1126 Объявляет — BRANCH if (!bCheckValid || InstanceData.ValidInstance)
1129 Объявляет — uint CustomDataCount;
1130 Вызывает LoadInstanceRelativeIdAndCustomDataCount(InstanceId, InstanceData.RelativeId, CustomDataCount)
1132 Объявляет — FInstancePayloadDataOffsets Offsets = GetInstancePayloadDataOffsets(InstanceData.PrimitiveId, InstanceData.Flags, InstanceData.RelativeId);
1134 Ветка препроцессора — #if ENABLE_PER_INSTANCE_CUSTOM_DATA
1135   Записывает в InstanceData.CustomDataCount значение CustomDataCount
1136   Записывает в InstanceData.CustomDataOffset значение Offsets.CustomData
1138 Записывает в InstanceData.LastUpdateSceneFrameNumber значение asuint(LoadInstanceSceneDataElement(InstanceId, 0).z)
1139 Записывает в InstanceData.RandomID значение LoadInstanceSceneDataElement(InstanceId, 0).w
1141 Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveData(InstanceData.PrimitiveId);
1143 Объявляет — float3 PositionHigh = PrimitiveData.PositionHigh;
1145 Ветка препроцессора — #if PLATFORM_ALLOW_SCENE_DATA_COMPRESSED_TRANSFORMS
1146   Объявляет — uint4 RotationScale = asuint(LoadInstanceSceneDataElement(InstanceId, 1));
1147   Объявляет — float3 Translation = LoadInstanceSceneDataElement(InstanceId, 2).xyz;
1148   Объявляет — float3 Scale = 0;
1149   Объявляет — float4x4 LocalToRelativeWorld = DecodeTransform( RotationScale, Translation, Scale );
1151   Записывает в InstanceData.NonUniformScale.xyz значение abs(Scale)
1152   Записывает в InstanceData.InvNonUniformScale значение rcp(InstanceData.NonUniformScale.xyz)
1153   Ветка препроцессора — #else
1154     Объявляет — float4x4 LocalToRelativeWorld = transpose( float4x4( LoadInstanceSceneDataElement(InstanceId, 1), LoadInstanceSceneDataElement(InstanceId, 2), LoadInstanceSceneDataElement(InstanceId, 3), float4(0.0f, 0.0f, 0.0f, 1.0f) ));
1164 Записывает в InstanceData.LocalToWorld значение MakeDFMatrix(PositionHigh, LocalToRelativeWorld)
1165 Вызывает ComputeInstanceDerivedData(InstanceData, PositionHigh, LocalToRelativeWorld)
1167 Записывает в InstanceData.NaniteRuntimeResourceID значение PrimitiveData.NaniteResourceID
1168 Записывает в InstanceData.NaniteHierarchyOffset значение PrimitiveData.NaniteHierarchyOffset
1170 Объявляет — BRANCH if (Offsets.HierarchyOffset != INVALID_INSTANCE_PAYLOAD_OFFSET)
1173 Объявляет — const uint HierarchyRootOffset = asuint(LoadInstancePayloadDataElement(Offsets.HierarchyOffset)).x;
1176 Обновляет InstanceData.NaniteHierarchyOffset операцией += с HierarchyRootOffset
1179 Записывает в InstanceData.SkinningData значение 0
1180 Объявляет — BRANCH if (Offsets.SkinningData != INVALID_INSTANCE_PAYLOAD_OFFSET)
1183 Записывает в InstanceData.SkinningData значение asuint(LoadInstancePayloadDataElement(Offsets.SkinningData)).y
1186 Ветка препроцессора — #if USE_EDITOR_SHADERS
1187   Объявляет — BRANCH if (Offsets.EditorData != INVALID_INSTANCE_PAYLOAD_OFFSET)
1190   Объявляет — const uint PackedEditorData = asuint(LoadInstancePayloadDataElement(Offsets.EditorData)).x;
1193   Записывает в InstanceData.EditorData.bIsSelected значение (PackedEditorData >> 24u) != 0
1194   Записывает в InstanceData.EditorData.HitProxyPacked значение PackedEditorData & 0x00FFFFFFu
1195   Записывает в InstanceData.EditorData.HitProxyId значение UnpackHitProxyId(InstanceData.EditorData.HitProxyPacked)
1199 Объявляет — BRANCH if (Offsets.LocalBounds != INVALID_INSTANCE_PAYLOAD_OFFSET)
1202 Записывает в InstanceData.LocalBoundsCenter значение float3(LoadInstancePayloadDataElement(Offsets.LocalBounds + 0).zw, LoadInstancePayloadDataElement(Offsets.LocalBounds + 1).x)
1203 Записывает в InstanceData.LocalBoundsExtent значение LoadInstancePayloadDataElement(Offsets.LocalBounds + 1).yzw
1205 Операция — else { InstanceData.LocalBoundsCenter = PrimitiveData.InstanceLocalBoundsCenter
1208 Записывает в InstanceData.LocalBoundsExtent значение PrimitiveData.InstanceLocalBoundsExtent
1211 Объявляет — BRANCH if (Offsets.DynamicData != INVALID_INSTANCE_PAYLOAD_OFFSET)
1214 Ветка препроцессора — #if PLATFORM_ALLOW_SCENE_DATA_COMPRESSED_TRANSFORMS
1215   Объявляет — uint4 PrevRotationScale = asuint(LoadInstancePayloadDataElement(Offsets.DynamicData + 0));
1216   Объявляет — float3 PrevTranslation = LoadInstancePayloadDataElement(Offsets.DynamicData + 1).xyz;
1217   Объявляет — float3 PrevScale = 0;
1218   Объявляет — float4x4 PrevLocalToRelativeWorld = DecodeTransform(PrevRotationScale, PrevTranslation, PrevScale);
1219   Ветка препроцессора — #else
1220     Объявляет — float4x4 PrevLocalToRelativeWorld = transpose( float4x4( LoadInstancePayloadDataElement(Offsets.DynamicData + 0), LoadInstancePayloadDataElement(Offsets.DynamicData + 1), LoadInstancePayloadDataElement(Offsets.DynamicData + 2), float4(0.0f, 0.0f, 0.0f, 1.0f) ));
1229 Записывает в InstanceData.PrevLocalToWorld значение MakeDFMatrix(PositionHigh, PrevLocalToRelativeWorld)
1231 Операция — else { // Since the instance is not dynamic, it cannot move relative to the primitive. However, the primitive itself can // move. So we have to solve for previous Instance->World by taking primitive World->PrevWorld and using it to // transform Instance->World into previous world space. InstanceData.PrevLocalToWorld = MakeDFMatrix(PositionHigh, mul(LocalToRelativeWorld, PrimitiveData.WorldToPreviousWorld))
```

<a id="sym-928125"></a>

## PackInstanceCullingOutput

Shaders/Private/SceneData.ush, строка 1275 · function

```
uint PackInstanceCullingOutput(uint InstanceId,uint ViewIndex,uint CullingFlags)
```

AST · строки 1275–1282

```
1279 Возвращает (InstanceId & INSTANCE_ID_MASK) | ((CullingFlags & INSTANCE_CULLING_FLAGS_MASK) << INSTANCE_ID_NUM_BITS) | (ViewIndex << (INSTANCE_ID_NUM_BITS + INSTANCE_CULLING_FLAGS_NUM_BITS))
```

<a id="sym-928126"></a>

## UnpackInstanceCullingOutput

Shaders/Private/SceneData.ush, строка 1284 · function

```
void UnpackInstanceCullingOutput(uint PackedId,inout uint InstanceId,inout uint ViewIndex,inout uint CullingFlags)
```

AST · строки 1284–1289

```
1286 Записывает в InstanceId значение PackedId & INSTANCE_ID_MASK
1287 Записывает в ViewIndex значение PackedId >> (INSTANCE_ID_NUM_BITS + INSTANCE_CULLING_FLAGS_NUM_BITS)
1288 Записывает в CullingFlags значение (PackedId >> INSTANCE_ID_NUM_BITS) & INSTANCE_CULLING_FLAGS_MASK
```

<a id="sym-928127"></a>

## GetSceneDataIntermediatesUBO

Shaders/Private/SceneData.ush, строка 1293 · function

```
FSceneDataIntermediates GetSceneDataIntermediatesUBO(uint DrawInstanceId)
```

AST · строки 1293–1319

```
1295 Объявляет — FSceneDataIntermediates Intermediates = (FSceneDataIntermediates)0;
1296 Ветка препроцессора — #if USE_INSTANCE_CULLING
1297   Записывает в Intermediates.Primitive значение GetPrimitiveDataFromUniformBuffer()
1298   Записывает в Intermediates.InstanceData значение LoadInstanceDataUBO(DrawInstanceId)
1299   Вызывает ComputeInstanceDerivedData(Intermediates.InstanceData, Intermediates.InstanceData.LocalToWorld.PostTranslation, Intermediates.InstanceData.LocalToWorld.M)
1300   Ветка препроцессора — #else
1301     Записывает в Intermediates.Primitive значение LoadPrimitiveDataUBO(DrawInstanceId)
1303     Записывает в Intermediates.InstanceData.LocalToWorld значение Intermediates.Primitive.LocalToWorld
1304     Записывает в Intermediates.InstanceData.PrevLocalToWorld значение Intermediates.Primitive.PreviousLocalToWorld
1305     Записывает в Intermediates.InstanceData.WorldToLocal значение Intermediates.Primitive.WorldToLocal
1306     Записывает в Intermediates.InstanceData.NonUniformScale значение Intermediates.Primitive.NonUniformScale
1307     Записывает в Intermediates.InstanceData.InvNonUniformScale значение Intermediates.Primitive.InvNonUniformScale
1308     Записывает в Intermediates.InstanceData.DeterminantSign значение GetPrimitive_DeterminantSign_FromFlags(Intermediates.Primitive.Flags)
1310 Записывает в Intermediates.InstanceData.LocalBoundsCenter значение Intermediates.Primitive.InstanceLocalBoundsCenter
1311 Записывает в Intermediates.InstanceData.LocalBoundsExtent значение Intermediates.Primitive.InstanceLocalBoundsExtent
1312 Записывает в Intermediates.InstanceData.ValidInstance значение true
1313 Записывает в Intermediates.InstanceData.PrimitiveId значение DrawInstanceId
1314 Записывает в Intermediates.CullingFlags значение INSTANCE_CULLING_FLAGS_DEFAULT
1315 Записывает в Intermediates.ViewIndex значение 0U
1316 Записывает в Intermediates.PrimitiveId значение DrawInstanceId
1317 Записывает в Intermediates.InstanceId значение 0U
1318 Возвращает Intermediates
```

<a id="sym-928128"></a>

## GetInstanceSceneData

Shaders/Private/SceneData.ush, строка 1322 · function

```
FInstanceSceneData GetInstanceSceneData(uint InstanceId)
```

AST · строки 1322–1329

```
1324 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA && SHADER_USES_PRIMITIVE_UBO
1325   Возвращает GetSceneDataIntermediatesUBO(InstanceId).InstanceData
1326   Ветка препроцессора — #else
1327     Возвращает GetInstanceSceneDataInternal(InstanceId, true)
```

<a id="sym-928129"></a>

## GetInstanceSceneDataUnchecked

Shaders/Private/SceneData.ush, строка 1331 · function

```
FInstanceSceneData GetInstanceSceneDataUnchecked(uint InstanceId)
```

AST · строки 1331–1338

```
1333 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA && SHADER_USES_PRIMITIVE_UBO
1334   Возвращает GetSceneDataIntermediatesUBO(InstanceId).InstanceData
1335   Ветка препроцессора — #else
1336     Возвращает GetInstanceSceneDataInternal(InstanceId, false)
```

<a id="sym-928130"></a>

## GetSceneDataIntermediates

Shaders/Private/SceneData.ush, строка 1346 · function

```
FSceneDataIntermediates GetSceneDataIntermediates(uint InstanceIdOffset,uint DrawInstanceId)
```

AST с фрагментами · строки 1346–1390

```
1348 Объявляет — FSceneDataIntermediates Intermediates = (FSceneDataIntermediates)0;
1349 Ветка препроцессора — #if SHADER_USES_PRIMITIVE_UBO
1350   Записывает в Intermediates значение GetSceneDataIntermediatesUBO(DrawInstanceId)
1351   Ветка препроцессора — #else
1352     Записывает в Intermediates.InstanceIdLoadIndex значение InstanceIdOffset + DrawInstanceId
1358     Если ((InstanceIdOffset & VF_TREAT_INSTANCE_ID_OFFSET_AS_PRIMITIVE_ID_FLAG) != 0U)
1361       Объявляет — uint PrimitiveID = InstanceIdOffset & (VF_TREAT_INSTANCE_ID_OFFSET_AS_PRIMITIVE_ID_FLAG - 1U);
1362       Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveData(PrimitiveID);
1363       Записывает в Intermediates.InstanceId значение PrimitiveData.InstanceSceneDataOffset + DrawInstanceId
1364       Записывает в Intermediates.ViewIndex значение 0
1365       Записывает в Intermediates.CullingFlags значение INSTANCE_CULLING_FLAGS_DEFAULT
1367     Ветка препроцессора — #if RAYHITGROUPSHADER || RAYTRACING_DYNAMIC_GEOMETRY_CONVERTER
1368       Операция — else { Intermediates.InstanceId = InstanceIdOffset + DrawInstanceId
1371       Записывает в Intermediates.ViewIndex значение 0
1372       Записывает в Intermediates.CullingFlags значение INSTANCE_CULLING_FLAGS_DEFAULT
1373       Фрагмент с неоднозначным синтаксисом — }
1376       Ветка препроцессора — #elif USE_INSTANCE_CULLING_DATA
1377         Операция — else { const uint PackedId = InstanceCulling.InstanceIdsBuffer[InstanceIdOffset + DrawInstanceId]; UnpackInstanceCullingOutput(PackedId, Intermediates.InstanceId, Intermediates.ViewIndex, Intermediates.CullingFlags); }
1384     Записывает в Intermediates.InstanceData значение GetInstanceSceneData(Intermediates.InstanceId)
1385     Записывает в Intermediates.PrimitiveId значение Intermediates.InstanceData.PrimitiveId
1386     Записывает в Intermediates.Primitive значение GetPrimitiveData(Intermediates.PrimitiveId)
1389 Возвращает Intermediates
```

<a id="sym-928131"></a>

## GetSceneDataIntermediates

Shaders/Private/SceneData.ush, строка 1392 · function

```
FSceneDataIntermediates GetSceneDataIntermediates()
```

AST · строки 1392–1414

```
1394 Объявляет — FSceneDataIntermediates Intermediates = (FSceneDataIntermediates)0;
1396 Записывает в Intermediates.ViewIndex значение 0U
1397 Записывает в Intermediates.PrimitiveId значение 0U
1398 Записывает в Intermediates.InstanceId значение 0U
1399 Записывает в Intermediates.Primitive значение GetPrimitiveDataFromUniformBuffer()
1401 Записывает в Intermediates.InstanceData.LocalToWorld значение Intermediates.Primitive.LocalToWorld
1402 Записывает в Intermediates.InstanceData.PrevLocalToWorld значение Intermediates.Primitive.PreviousLocalToWorld
1403 Записывает в Intermediates.InstanceData.WorldToLocal значение Intermediates.Primitive.WorldToLocal
1404 Записывает в Intermediates.InstanceData.NonUniformScale значение Intermediates.Primitive.NonUniformScale
1405 Записывает в Intermediates.InstanceData.InvNonUniformScale значение Intermediates.Primitive.InvNonUniformScale
1406 Записывает в Intermediates.InstanceData.DeterminantSign значение GetPrimitive_DeterminantSign_FromFlags(Intermediates.Primitive.Flags)
1407 Записывает в Intermediates.InstanceData.LocalBoundsCenter значение (Intermediates.Primitive.LocalObjectBoundsMax + Intermediates.Primitive.LocalObjectBoundsMin) * 0.5f
1408 Записывает в Intermediates.InstanceData.LocalBoundsExtent значение (Intermediates.Primitive.LocalObjectBoundsMax - Intermediates.Primitive.LocalObjectBoundsMin) * 0.5f
1409 Записывает в Intermediates.InstanceData.ValidInstance значение true
1411 Записывает в Intermediates.CullingFlags значение INSTANCE_CULLING_FLAGS_DEFAULT
1413 Возвращает Intermediates
```

<a id="sym-928132"></a>

## GetLightSceneData

Shaders/Private/SceneData.ush, строка 1431 · function

```
FLightSceneData GetLightSceneData(uint LightId)
```

AST · строки 1431–1458

```
1433 Ветка препроцессора — #if 0
1434   Возвращает GPUSceneLightsBuffer.Load<FLightSceneData>(LightId * SIZEOF_LIGHT_SCENE_DATA)
1435   Ветка препроцессора — #else
1436     Объявляет — FLightSceneData Output;
1438     Объявляет — uint Offset = LightId * (uint)SIZEOF_LIGHT_SCENE_DATA;
1440     Вызывает LoadAndIncrementOffset(Output.WorldPosition.High, GPUSceneLightsBuffer, Offset)
1441     Вызывает LoadAndIncrementOffset(Output.WorldPosition.Low, GPUSceneLightsBuffer, Offset)
1442     Вызывает LoadAndIncrementOffset(Output.InvRadius, GPUSceneLightsBuffer, Offset)
1443     Вызывает LoadAndIncrementOffset(Output.FalloffExponent, GPUSceneLightsBuffer, Offset)
1444     Вызывает LoadAndIncrementOffset(Output.Direction, GPUSceneLightsBuffer, Offset)
1445     Вызывает LoadAndIncrementOffset(Output.InverseExposureBlend, GPUSceneLightsBuffer, Offset)
1446     Вызывает LoadAndIncrementOffset(Output.Tangent, GPUSceneLightsBuffer, Offset)
1447     Вызывает LoadAndIncrementOffset(Output.SourceRadius, GPUSceneLightsBuffer, Offset)
1448     Вызывает LoadAndIncrementOffset(Output.SpotAngles, GPUSceneLightsBuffer, Offset)
1449     Вызывает LoadAndIncrementOffset(Output.SoftSourceRadius, GPUSceneLightsBuffer, Offset)
1450     Вызывает LoadAndIncrementOffset(Output.SourceLength, GPUSceneLightsBuffer, Offset)
1451     Вызывает LoadAndIncrementOffset(Output.RectLightBarnCosAngle, GPUSceneLightsBuffer, Offset)
1452     Вызывает LoadAndIncrementOffset(Output.RectLightBarnLength, GPUSceneLightsBuffer, Offset)
1453     Вызывает LoadAndIncrementOffset(Output.SpecularScale, GPUSceneLightsBuffer, Offset)
1454     Вызывает LoadAndIncrementOffset(Output.DiffuseScale, GPUSceneLightsBuffer, Offset)
1457 Возвращает Output
```

<a id="sym-928133"></a>

## LoadPrimitiveDataElementUBO

Shaders/Private/SceneDataMobileLoader.ush, строка 12 · function

```
float4 LoadPrimitiveDataElementUBO(uint DrawInstanceId,uint DataIdx)
```

AST · строки 12–20

```
14 Ветка препроцессора — #if PLATFORM_USES_PRIMITIVE_UBO
15   Объявляет — uint DataOffset = DrawInstanceId * BATCHED_PRIMITIVE_DATA_STRIDE_FLOAT4 + DataIdx;
16   Возвращает BatchedPrimitive.Data[DataOffset]
17   Ветка препроцессора — #else
18     Возвращает (float4)0
```

<a id="sym-928134"></a>

## LoadPrimitiveDataUBO

Shaders/Private/SceneDataMobileLoader.ush, строка 22 · function

```
FPrimitiveSceneData LoadPrimitiveDataUBO(uint DrawInstanceId)
```

AST с фрагментами · строки 22–180

```
24 Объявляет — FPrimitiveSceneData PrimitiveData = (FPrimitiveSceneData)0;
26 Объявляет — uint DataIdx = 0;
27 Ветка препроцессора — #if ALLOW_STATIC_LIGHTING
29   Объявляет — float4 Data = LoadPrimitiveDataElementUBO(DrawInstanceId, DataIdx+2);
30   Записывает в PrimitiveData.LightmapDataIndex значение asuint(Data.x)
31   Обновляет DataIdx операцией += с 3u
36 Объявляет — float4 Data = LoadPrimitiveDataElementUBO(DrawInstanceId, DataIdx + 0);
37 Записывает в PrimitiveData.PositionHigh значение Data.xyz
38 Записывает в PrimitiveData.Flags значение asuint(Data.w)
39 Обновляет DataIdx операцией += с 1u
44 Объявляет — float4x4 LocalToRelativeWorld = transpose(float4x4( LoadPrimitiveDataElementUBO(DrawInstanceId, DataIdx+0), LoadPrimitiveDataElementUBO(DrawInstanceId, DataIdx+1), LoadPrimitiveDataElementUBO(DrawInstanceId, DataIdx+2), float4(0, 0, 0, 1) ));
50 Записывает в PrimitiveData.LocalToWorld значение MakeDFMatrix4x3(PrimitiveData.PositionHigh, LocalToRelativeWorld)
51 Обновляет DataIdx операцией += с 3u
56 Объявляет — float4 Data = LoadPrimitiveDataElementUBO(DrawInstanceId, DataIdx+0);
57 Записывает в PrimitiveData.InvNonUniformScale значение Data.xyz
58 Обновляет DataIdx операцией += с 1u
61 Записывает в PrimitiveData.NonUniformScale.xyz значение rcp(PrimitiveData.InvNonUniformScale)
62 Записывает в PrimitiveData.NonUniformScale.w значение max3(PrimitiveData.NonUniformScale.x, PrimitiveData.NonUniformScale.y, PrimitiveData.NonUniformScale.z)
67 Объявляет — float4 Data = LoadPrimitiveDataElementUBO(DrawInstanceId, DataIdx+0);
68 Объявляет — float4 Data2 = LoadPrimitiveDataElementUBO(DrawInstanceId, DataIdx+1);
69 Ветка препроцессора — #if PRIMITIVE_HAS_TILEOFFSET_DATA
70   Записывает в PrimitiveData.ObjectWorldPositionTO значение MakeLWCVector3(Data.xyz, Data2.xyz)
71   Записывает в PrimitiveData.ObjectWorldPosition значение DFFromTileOffset(PrimitiveData.ObjectWorldPositionTO)
72   Ветка препроцессора — #else
73     Записывает в PrimitiveData.ObjectWorldPosition значение MakeDFVector3(Data.xyz, Data2.xyz)
75 Записывает в PrimitiveData.ObjectRadius значение Data.w
76 Обновляет DataIdx операцией += с 2u
81 Объявляет — float4 Data = LoadPrimitiveDataElementUBO(DrawInstanceId, DataIdx+0);
82 Объявляет — float4 Data2 = LoadPrimitiveDataElementUBO(DrawInstanceId, DataIdx+1);
83 Ветка препроцессора — #if PRIMITIVE_HAS_TILEOFFSET_DATA
84   Записывает в PrimitiveData.ActorWorldPositionTO значение MakeLWCVector3(Data.xyz, Data2.xyz)
85   Записывает в PrimitiveData.ActorWorldPosition значение DFFromTileOffset(PrimitiveData.ActorWorldPositionTO)
86   Ветка препроцессора — #else
87     Записывает в PrimitiveData.ActorWorldPosition значение MakeDFVector3(Data.xyz, Data2.xyz)
89 Обновляет DataIdx операцией += с 2u
94 Объявляет — float4 Data = LoadPrimitiveDataElementUBO(DrawInstanceId, DataIdx+0);
95 Записывает в PrimitiveData.ObjectOrientation значение Data.xyz
96 Записывает в PrimitiveData.ObjectBoundsX значение Data.w
97 Обновляет DataIdx операцией += с 1u
102 Объявляет — float4 Data = LoadPrimitiveDataElementUBO(DrawInstanceId, DataIdx+0);
103 Записывает в PrimitiveData.LocalObjectBoundsMin значение Data.xyz
104 Записывает в PrimitiveData.ObjectBoundsY значение Data.w
105 Обновляет DataIdx операцией += с 1u
110 Объявляет — float4 Data = LoadPrimitiveDataElementUBO(DrawInstanceId, DataIdx+0);
111 Записывает в PrimitiveData.LocalObjectBoundsMax значение Data.xyz
112 Записывает в PrimitiveData.ObjectBoundsZ значение Data.w
113 Обновляет DataIdx операцией += с 1u
118 Записывает в PrimitiveData.InstanceLocalBoundsCenter значение (PrimitiveData.LocalObjectBoundsMin + PrimitiveData.LocalObjectBoundsMax) * 0.5f
119 Записывает в PrimitiveData.InstanceLocalBoundsExtent значение PrimitiveData.LocalObjectBoundsMax - PrimitiveData.InstanceLocalBoundsCenter
124 Объявляет — float4x4 RelativeWorldToLocal = transpose(float4x4( LoadPrimitiveDataElementUBO(DrawInstanceId, DataIdx+0), LoadPrimitiveDataElementUBO(DrawInstanceId, DataIdx+1), LoadPrimitiveDataElementUBO(DrawInstanceId, DataIdx+2), float4(0, 0, 0, 1) ));
130 Записывает в PrimitiveData.WorldToLocal значение MakeDFInverseMatrix(PrimitiveData.PositionHigh, RelativeWorldToLocal)
131 Обновляет DataIdx операцией += с 3u
136 Объявляет — float4x4 PreviousLocalToRelativeWorld = transpose(float4x4( LoadPrimitiveDataElementUBO(DrawInstanceId, DataIdx+0), LoadPrimitiveDataElementUBO(DrawInstanceId, DataIdx+1), LoadPrimitiveDataElementUBO(DrawInstanceId, DataIdx+2), float4(0, 0, 0, 1) ));
142 Записывает в PrimitiveData.PreviousLocalToWorld значение MakeDFMatrix4x3(PrimitiveData.PositionHigh, PreviousLocalToRelativeWorld)
143 Обновляет DataIdx операцией += с 3u
148 Объявляет — float4x4 PreviousRelativeWorldToLocal = transpose(float4x4( LoadPrimitiveDataElementUBO(DrawInstanceId, DataIdx+0), LoadPrimitiveDataElementUBO(DrawInstanceId, DataIdx+1), LoadPrimitiveDataElementUBO(DrawInstanceId, DataIdx+2), float4(0, 0, 0, 1) ));
154 Записывает в PrimitiveData.PreviousWorldToLocal значение MakeDFInverseMatrix(PrimitiveData.PositionHigh, PreviousRelativeWorldToLocal)
155 Обновляет DataIdx операцией += с 3u
159 Записывает в PrimitiveData.WorldToPreviousWorld значение float4x4(1,0,0,0, 0,1,0,0, 0,0,1,0, 0,0,0,1)
164 Записывает в PrimitiveData.PreSkinnedLocalBoundsMin значение LoadPrimitiveDataElementUBO(DrawInstanceId, DataIdx + 0).xyz
165 Записывает в PrimitiveData.PreSkinnedLocalBoundsMax значение LoadPrimitiveDataElementUBO(DrawInstanceId, DataIdx + 1).xyz
166 Обновляет DataIdx операцией += с 2u
171 Объявляет — uint NumCustomData = min(NUM_CUSTOM_PRIMITIVE_DATA, BATCHED_PRIMITIVE_DATA_STRIDE_FLOAT4 - DataIdx);
172 Объявляет — UNROLL for (uint i = 0;
173 Операция — i < NumCustomData
173 Фрагмент с неоднозначным синтаксисом — ++i)
175 Записывает в PrimitiveData.CustomPrimitiveData[i] значение LoadPrimitiveDataElementUBO(DrawInstanceId, DataIdx+i)
177 Обновляет DataIdx операцией += с NumCustomData
179 Возвращает PrimitiveData
```

<a id="sym-928135"></a>

## LoadInstanceDataElementUBO

Shaders/Private/SceneDataMobileLoader.ush, строка 182 · function

```
float4 LoadInstanceDataElementUBO(uint DrawInstanceId,uint DataIdx)
```

AST · строки 182–190

```
184 Ветка препроцессора — #if PLATFORM_USES_PRIMITIVE_UBO
185   Объявляет — uint DataOffset = DrawInstanceId * BATCHED_INSTANCE_DATA_STRIDE_FLOAT4 + DataIdx;
186   Возвращает BatchedPrimitive.Data[DataOffset]
187   Ветка препроцессора — #else
188     Возвращает (float4)0
```

<a id="sym-928136"></a>

## LoadInstanceDataUBO

Shaders/Private/SceneDataMobileLoader.ush, строка 192 · function

```
FInstanceSceneData LoadInstanceDataUBO(uint DrawInstanceId)
```

AST · строки 192–272

```
194 Объявляет — FInstanceSceneData InstanceData = (FInstanceSceneData)0;
196 Объявляет — uint DataIdx = 0;
199 Объявляет — float3 PositionHigh = 0;
201 Объявляет — float4 Data = LoadInstanceDataElementUBO(DrawInstanceId, DataIdx + 0);
202 Записывает в PositionHigh значение Data.xyz
203 Записывает в InstanceData.Flags значение asuint(Data.w)
204 Обновляет DataIdx операцией += с 1u
209 Объявляет — float4x4 LocalToRelativeWorld = transpose(float4x4( LoadInstanceDataElementUBO(DrawInstanceId, DataIdx+0), LoadInstanceDataElementUBO(DrawInstanceId, DataIdx+1), LoadInstanceDataElementUBO(DrawInstanceId, DataIdx+2), float4(0, 0, 0, 1) ));
215 Записывает в InstanceData.LocalToWorld значение MakeDFMatrix4x3(PositionHigh, LocalToRelativeWorld)
216 Обновляет DataIdx операцией += с 3u
221 Объявляет — float4 Data = LoadInstanceDataElementUBO(DrawInstanceId, DataIdx+0);
222 Записывает в InstanceData.InvNonUniformScale значение Data.xyz
223 Записывает в InstanceData.RandomID значение Data.w
226 Записывает в InstanceData.NonUniformScale.xyz значение rcp(InstanceData.InvNonUniformScale)
227 Записывает в InstanceData.NonUniformScale.w значение max3(InstanceData.NonUniformScale.x, InstanceData.NonUniformScale.y, InstanceData.NonUniformScale.z)
228 Обновляет DataIdx операцией += с 1u
233 Объявляет — float4x4 PreviousLocalToRelativeWorld = transpose(float4x4( LoadInstanceDataElementUBO(DrawInstanceId, DataIdx+0), LoadInstanceDataElementUBO(DrawInstanceId, DataIdx+1), LoadInstanceDataElementUBO(DrawInstanceId, DataIdx+2), float4(0, 0, 0, 1) ));
239 Записывает в InstanceData.PrevLocalToWorld значение MakeDFMatrix4x3(PositionHigh, PreviousLocalToRelativeWorld)
240 Обновляет DataIdx операцией += с 3u
242 Ветка препроцессора — #if ALLOW_STATIC_LIGHTING
243   Объявляет — const bool bHasLightShadowUVBias = (InstanceData.Flags & INSTANCE_SCENE_DATA_FLAG_HAS_LIGHTSHADOW_UV_BIAS) != 0u;
244   Если (bHasLightShadowUVBias)
246     Записывает в InstanceData.LightMapAndShadowMapUVBias значение LoadInstanceDataElementUBO(DrawInstanceId, DataIdx+0)
248   Обновляет DataIdx операцией += с 1u
253 Записывает в InstanceData.SkinningData значение 0
254 Объявляет — const bool bHasSkinningData = (InstanceData.Flags & INSTANCE_SCENE_DATA_FLAG_HAS_SKINNING_DATA) != 0u;
255 Если (bHasSkinningData)
257   Записывает в InstanceData.SkinningData значение asuint(LoadInstanceDataElementUBO(DrawInstanceId, DataIdx+0).x)
259 Обновляет DataIdx операцией += с 1u
264 Объявляет — float4 Data = LoadInstanceDataElementUBO(DrawInstanceId, DataIdx+0);
265 Ветка препроцессора — #if ENABLE_PER_INSTANCE_CUSTOM_DATA
266   Записывает в InstanceData.CustomDataCount значение asuint(Data.x)
268 Обновляет DataIdx операцией += с 1u
271 Возвращает InstanceData
```

<a id="sym-928137"></a>

## LoadInstanceCustomDataElementUBO

Shaders/Private/SceneDataMobileLoader.ush, строка 274 · function

```
float LoadInstanceCustomDataElementUBO(uint DrawInstanceId,uint CustomDataIdx,float DefaultValue)
```

AST · строки 274–293

```
276 Ветка препроцессора — #if USE_INSTANCE_CULLING
277   Объявляет — uint CustomDataFloat4Offset = 8u;
278   Ветка препроцессора — #if ALLOW_STATIC_LIGHTING
279     Обновляет CustomDataFloat4Offset операцией += с 1u
281   Обновляет CustomDataFloat4Offset операцией += с 1u
283   Объявляет — const uint Float4Index = (CustomDataIdx >> 2u);
284   Объявляет — const uint CustomDataCount = asuint(LoadInstanceDataElementUBO(DrawInstanceId, CustomDataFloat4Offset).x);
285   Обновляет CustomDataFloat4Offset операцией += с 1u
286   Если (Float4Index < CustomDataCount)
288     Объявляет — const float4 Float4Packed = LoadInstanceDataElementUBO(DrawInstanceId, Float4Index + CustomDataFloat4Offset);
289     Возвращает Float4Packed[CustomDataIdx & 0x3u]
292 Возвращает DefaultValue
```

<a id="sym-928138"></a>

## WriteDataElementUBO

Shaders/Private/SceneDataMobileWriter.ush, строка 12 · function

```
void WriteDataElementUBO(RWStructuredBuffer<float4> Output,uint Offset,uint DataIdx,float4 Data)
```

AST · строки 12–18

```
14 Ветка препроцессора — #if PLATFORM_USES_PRIMITIVE_UBO
15   Объявляет — uint DataOffset = Offset + DataIdx;
16   Записывает в Output[DataOffset] значение Data
```

<a id="sym-928139"></a>

## WritePrimitiveDataUBO

Shaders/Private/SceneDataMobileWriter.ush, строка 23 · function

```
void WritePrimitiveDataUBO(RWStructuredBuffer<float4> Output,uint Offset,FPrimitiveSceneData PrimitiveData,uint MeshLODIndex)
```

AST с фрагментами · строки 23–160

```
25 Объявляет — uint DataIdx = 0;
27 Ветка препроцессора — #if ALLOW_STATIC_LIGHTING
30   Объявляет — float4 LightMapUVScaleBias = float4(1, 1, 0, 0);
31   Объявляет — float4 ShadowMapUVScaleBias = float4(1, 1, 0, 0);
33   Объявляет — uint LightmapDataIndex = PrimitiveData.LightmapDataIndex + MeshLODIndex;
34   Если (LightmapDataIndex < GetSceneData().NumLightmapDataItems)
36     Объявляет — FLightmapSceneData LightmapData = GetLightmapData(LightmapDataIndex);
38     Записывает в LightMapUVScaleBias значение LightmapData.LightMapCoordinateScaleBias
39     Записывает в ShadowMapUVScaleBias значение LightmapData.ShadowMapCoordinateScaleBias
41   Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 0, LightMapUVScaleBias)
42   Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 1, ShadowMapUVScaleBias)
43   Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 2, float4(asfloat(PrimitiveData.LightmapDataIndex), 0.f, 0.f, 0.f))
44   Обновляет DataIdx операцией += с 3u
50 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 0, float4(PrimitiveData.LocalToWorld.PostTranslation, asfloat(PrimitiveData.Flags)))
51 Обновляет DataIdx операцией += с 1u
56 Объявляет — float4x4 LocalToWorld = transpose(PrimitiveData.LocalToWorld.M);
57 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 0, LocalToWorld[0])
58 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 1, LocalToWorld[1])
59 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 2, LocalToWorld[2])
60 Обновляет DataIdx операцией += с 3u
65 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 0, float4(PrimitiveData.InvNonUniformScale, 0.0))
66 Обновляет DataIdx операцией += с 1u
71 Ветка препроцессора — #if PRIMITIVE_HAS_TILEOFFSET_DATA
72   Объявляет — float3 Data = PrimitiveData.ObjectWorldPositionTO.Tile;
73   Объявляет — float3 Data2 = PrimitiveData.ObjectWorldPositionTO.Offset;
74   Ветка препроцессора — #else
75     Объявляет — float3 Data = PrimitiveData.ObjectWorldPosition.High;
76     Объявляет — float3 Data2 = PrimitiveData.ObjectWorldPosition.Low;
78 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 0, float4(Data, PrimitiveData.ObjectRadius))
79 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 1, float4(Data2, 0))
80 Обновляет DataIdx операцией += с 2u
85 Ветка препроцессора — #if PRIMITIVE_HAS_TILEOFFSET_DATA
86   Объявляет — float3 Data = PrimitiveData.ActorWorldPositionTO.Tile;
87   Объявляет — float3 Data2 = PrimitiveData.ActorWorldPositionTO.Offset;
88   Ветка препроцессора — #else
89     Объявляет — float3 Data = PrimitiveData.ActorWorldPosition.High;
90     Объявляет — float3 Data2 = PrimitiveData.ActorWorldPosition.Low;
92 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 0, float4(Data, 0.0))
93 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 1, float4(Data2, 0.0))
94 Обновляет DataIdx операцией += с 2u
99 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 0, float4(PrimitiveData.ObjectOrientation, PrimitiveData.ObjectBoundsX))
100 Обновляет DataIdx операцией += с 1u
105 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 0, float4(PrimitiveData.LocalObjectBoundsMin, PrimitiveData.ObjectBoundsY))
106 Обновляет DataIdx операцией += с 1u
111 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 0, float4(PrimitiveData.LocalObjectBoundsMax, PrimitiveData.ObjectBoundsZ))
112 Обновляет DataIdx операцией += с 1u
117 Объявляет — float4x4 RelativeWorldToLocal = transpose(PrimitiveData.WorldToLocal.M);
118 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 0, RelativeWorldToLocal[0])
119 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 1, RelativeWorldToLocal[1])
120 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 2, RelativeWorldToLocal[2])
121 Обновляет DataIdx операцией += с 3u
126 Объявляет — float4x4 PreviousLocalToWorld = transpose(PrimitiveData.PreviousLocalToWorld.M);
127 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 0, PreviousLocalToWorld[0])
128 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 1, PreviousLocalToWorld[1])
129 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 2, PreviousLocalToWorld[2])
130 Обновляет DataIdx операцией += с 3u
135 Объявляет — float4x4 PreviousRelativeWorldToLocal = transpose(PrimitiveData.PreviousWorldToLocal.M);
136 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 0, PreviousRelativeWorldToLocal[0])
137 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 1, PreviousRelativeWorldToLocal[1])
138 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 2, PreviousRelativeWorldToLocal[2])
139 Обновляет DataIdx операцией += с 3u
145 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 0, float4(PrimitiveData.PreSkinnedLocalBoundsMin, 0.f))
146 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 1, float4(PrimitiveData.PreSkinnedLocalBoundsMax, 0.f))
147 Обновляет DataIdx операцией += с 2u
152 Объявляет — uint NumCustomData = min(NUM_CUSTOM_PRIMITIVE_DATA, BATCHED_PRIMITIVE_DATA_STRIDE_FLOAT4 - DataIdx);
153 Объявляет — UNROLL for (uint i = 0;
154 Операция — i < NumCustomData
154 Фрагмент с неоднозначным синтаксисом — ++i)
156 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + i, PrimitiveData.CustomPrimitiveData[i])
158 Обновляет DataIdx операцией += с NumCustomData
```

<a id="sym-928140"></a>

## WriteInstanceDataUBO

Shaders/Private/SceneDataMobileWriter.ush, строка 162 · function

```
void WriteInstanceDataUBO(RWStructuredBuffer<float4> Output,uint Offset,uint InstanceId,FInstanceSceneData InstanceData)
```

AST с фрагментами · строки 162–238

```
164 Объявляет — uint DataIdx = 0;
167 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 0, float4(InstanceData.LocalToWorld.PostTranslation, asfloat(InstanceData.Flags)))
168 Обновляет DataIdx операцией += с 1u
172 Объявляет — float4x4 LocalToWorld = transpose(InstanceData.LocalToWorld.M);
173 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 0, LocalToWorld[0])
174 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 1, LocalToWorld[1])
175 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 2, LocalToWorld[2])
176 Обновляет DataIdx операцией += с 3u
180 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 0, float4(InstanceData.InvNonUniformScale, InstanceData.RandomID))
181 Обновляет DataIdx операцией += с 1u
185 Объявляет — float4x4 PrevLocalToWorld = transpose(InstanceData.PrevLocalToWorld.M);
186 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 0, PrevLocalToWorld[0])
187 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 1, PrevLocalToWorld[1])
188 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 2, PrevLocalToWorld[2])
189 Обновляет DataIdx операцией += с 3u
192 Объявляет — uint CustomDataCount = 0;
193 Объявляет — uint InstanceRelativeId = 0;
194 Вызывает LoadInstanceRelativeIdAndCustomDataCount(InstanceId, InstanceRelativeId, CustomDataCount)
195 Объявляет — FInstancePayloadDataOffsets Offsets = GetInstancePayloadDataOffsets(InstanceData.PrimitiveId, InstanceData.Flags, InstanceRelativeId);
197 Ветка препроцессора — #if ALLOW_STATIC_LIGHTING
199   Если (Offsets.LightShadowUVBias != INVALID_INSTANCE_PAYLOAD_OFFSET)
201     Объявляет — float4 LightMapAndShadowMapUVBias = LoadInstancePayloadDataElement(Offsets.LightShadowUVBias);
202     Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 0, LightMapAndShadowMapUVBias)
204   Обновляет DataIdx операцией += с 1u
210 Если (Offsets.SkinningData != INVALID_INSTANCE_PAYLOAD_OFFSET)
212   Объявляет — uint SkinningDataValue = asuint(LoadInstancePayloadDataElement(Offsets.SkinningData)).y;
213   Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 0, float4(asfloat(SkinningDataValue), 0.f, 0.f, 0.f))
215 Обновляет DataIdx операцией += с 1u
220 Записывает в CustomDataCount значение min(CustomDataCount, (BATCHED_INSTANCE_DATA_STRIDE_FLOAT4 - DataIdx - 1u) * 4u)
221 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + 0, float4(asfloat(CustomDataCount), 0.f, 0.f, 0.f))
222 Обновляет DataIdx операцией += с 1u
228 Записывает в InstanceData.CustomDataCount значение CustomDataCount
229 Записывает в InstanceData.CustomDataOffset значение Offsets.CustomData
230 Объявляет — uint CustomDataElements = (CustomDataCount + 3u) >> 2u;
231 Объявляет — UNROLL for (uint i = 0;
232 Операция — i < CustomDataElements
232 Фрагмент с неоднозначным синтаксисом — ++i)
234 Объявляет — float4 CustomData = LoadInstanceCustomDataElement(InstanceData, i);
235 Вызывает WriteDataElementUBO(Output, Offset, DataIdx + i, CustomData)
```

<a id="sym-928141"></a>

## CalcSceneColor

Shaders/Private/SceneTexturesCommon.ush, строка 35 · function

```
float3 CalcSceneColor(float2 ScreenUV)
```

AST · строки 35–42

```
37 Ветка препроцессора — #if SCENE_TEXTURES_DISABLED
38   Возвращает float3(0.0f,0.0f,0.0f)
39   Ветка препроцессора — #else
40     Возвращает Texture2DSampleLevel(SceneTexturesStruct.SceneColorTexture, SceneTexturesStruct_SceneColorTextureSampler, ScreenUV, 0).rgb
```

<a id="sym-928142"></a>

## CalcFullSceneColor

Shaders/Private/SceneTexturesCommon.ush, строка 44 · function

```
float4 CalcFullSceneColor(float2 ScreenUV)
```

AST · строки 44–51

```
46 Ветка препроцессора — #if SCENE_TEXTURES_DISABLED
47   Возвращает float4(0.0f, 0.0f, 0.0f, 0.0f)
48   Ветка препроцессора — #else
49     Возвращает Texture2DSample(SceneTexturesStruct.SceneColorTexture, SceneTexturesStruct_SceneColorTextureSampler,ScreenUV)
```

<a id="sym-928143"></a>

## CalcSceneDepth

Shaders/Private/SceneTexturesCommon.ush, строка 58 · function

```
float CalcSceneDepth(float2 ScreenUV)
```

AST · строки 58–67

```
60 Ветка препроцессора — #if PATH_TRACING
61   Возвращает PathTracerSceneDepth
62   Ветка препроцессора — #elif SCENE_TEXTURES_DISABLED
63     Возвращает SCENE_TEXTURES_DISABLED_SCENE_DEPTH_VALUE
64     Ветка препроцессора — #else
65       Возвращает ConvertFromDeviceZ(Texture2DSampleLevel(SceneTexturesStruct.SceneDepthTexture, SceneTexturesStruct_SceneDepthTextureSampler, ScreenUV, 0).r)
```

<a id="sym-928144"></a>

## CalcSceneColorAndDepth

Shaders/Private/SceneTexturesCommon.ush, строка 70 · function

```
float4 CalcSceneColorAndDepth(float2 ScreenUV)
```

AST · строки 70–73

```
72 Возвращает float4(CalcSceneColor(ScreenUV), CalcSceneDepth(ScreenUV))
```

<a id="sym-928145"></a>

## LookupDeviceZ

Shaders/Private/SceneTexturesCommon.ush, строка 76 · function

```
float LookupDeviceZ(float2 ScreenUV)
```

AST · строки 76–84

```
78 Ветка препроцессора — #if SCENE_TEXTURES_DISABLED
79   Возвращает SCENE_TEXTURES_DISABLED_SCENE_DEPTH_VALUE
80   Ветка препроцессора — #else
82     Возвращает Texture2DSampleLevel(SceneTexturesStruct.SceneDepthTexture, SceneTexturesStruct_SceneDepthTextureSampler, ScreenUV, 0).r
```

<a id="sym-928146"></a>

## LookupDeviceZ

Shaders/Private/SceneTexturesCommon.ush, строка 87 · function

```
float LookupDeviceZ(uint2 PixelPos)
```

AST · строки 87–94

```
89 Ветка препроцессора — #if SCENE_TEXTURES_DISABLED
90   Возвращает SCENE_TEXTURES_DISABLED_SCENE_DEPTH_VALUE
91   Ветка препроцессора — #else
92     Возвращает SceneTexturesStruct.SceneDepthTexture.Load(int3(PixelPos, 0)).r
```

<a id="sym-928147"></a>

## GatherDeviceZ

Shaders/Private/SceneTexturesCommon.ush, строка 97 · function

```
float4 GatherDeviceZ(float2 ScreenUV)
```

AST · строки 97–104

```
99 Ветка препроцессора — #if SCENE_TEXTURES_DISABLED
100   Возвращает (float4)SCENE_TEXTURES_DISABLED_SCENE_DEPTH_VALUE
101   Ветка препроцессора — #else
102     Возвращает SceneTexturesStruct.SceneDepthTexture.GatherRed(GlobalBilinearClampedSampler, ScreenUV)
```

<a id="sym-928148"></a>

## CalcSceneDepth

Shaders/Private/SceneTexturesCommon.ush, строка 107 · function

```
float CalcSceneDepth(uint2 PixelPos)
```

AST · строки 107–117

```
109 Ветка препроцессора — #if SCENE_TEXTURES_DISABLED
110   Возвращает SCENE_TEXTURES_DISABLED_SCENE_DEPTH_VALUE
111   Ветка препроцессора — #else
112     Объявляет — float DeviceZ = SceneTexturesStruct.SceneDepthTexture.Load(int3(PixelPos, 0)).r;
115     Возвращает ConvertFromDeviceZ(DeviceZ)
```

<a id="sym-928149"></a>

## GatherSceneDepth

Shaders/Private/SceneTexturesCommon.ush, строка 120 · function

```
float4 GatherSceneDepth(float2 UV,float2 InvBufferSize)
```

AST · строки 120–127

```
122 Ветка препроцессора — #if SCENE_TEXTURES_DISABLED
123   Возвращает SCENE_TEXTURES_DISABLED_SCENE_DEPTH_VALUE
124   Ветка препроцессора — #else
125     Возвращает GatherDepth(SceneTexturesStruct.SceneDepthTexture, UV)
```

<a id="sym-928150"></a>

## CalcSceneCustomDepth

Shaders/Private/SceneTexturesCommon.ush, строка 130 · function

```
float CalcSceneCustomDepth(float2 ScreenUV)
```

AST · строки 130–137

```
132 Ветка препроцессора — #if SCENE_TEXTURES_DISABLED
133   Возвращает SCENE_TEXTURES_DISABLED_SCENE_DEPTH_VALUE
134   Ветка препроцессора — #else
135     Возвращает ConvertFromDeviceZ(Texture2DSampleLevel(SceneTexturesStruct.CustomDepthTexture, SceneTexturesStruct_CustomDepthTextureSampler, ScreenUV, 0).r)
```

<a id="sym-928151"></a>

## CalcSceneCustomStencil

Shaders/Private/SceneTexturesCommon.ush, строка 139 · function

```
uint CalcSceneCustomStencil(uint2 PixelPos)
```

AST с фрагментами · строки 139–146

```
141 Ветка препроцессора — #if SCENE_TEXTURES_DISABLED
142   Возвращает 0
143   Ветка препроцессора — #else
144     Возвращает SceneTexturesStruct.CustomStencilTexture.Load(uint3(PixelPos, 0))
144     Операция — STENCIL_COMPONENT_SWIZZLE
```

<a id="sym-928152"></a>

## CalcSceneAO

Shaders/Private/SceneTexturesCommon.ush, строка 148 · function

```
float CalcSceneAO(float2 ScreenUV)
```

AST · строки 148–155

```
150 Ветка препроцессора — #if SCENE_TEXTURES_DISABLED
151   Возвращает 1.0f
152   Ветка препроцессора — #else
153     Возвращает Texture2DSampleLevel(SceneTexturesStruct.ScreenSpaceAOTexture, SceneTexturesStruct_ScreenSpaceAOTextureSampler, ScreenUV, 0).r
```

<a id="sym-928153"></a>

## CalcSceneColor

Shaders/Private/SceneTexturesCommon.ush, строка 162 · function

```
float3 CalcSceneColor(float2 ScreenUV)
```

AST · строки 162–169

```
164 Ветка препроцессора — #if SCENE_TEXTURES_DISABLED
165   Возвращает float3(0.0f, 0.0f, 0.0f)
166   Ветка препроцессора — #else
167     Возвращает Texture2DSampleLevel(MobileSceneTextures.SceneColorTexture, MobileSceneTextures.SceneColorTextureSampler, ScreenUV, 0).rgb
```

<a id="sym-928154"></a>

## CalcFullSceneColor

Shaders/Private/SceneTexturesCommon.ush, строка 172 · function

```
float4 CalcFullSceneColor(float2 ScreenUV)
```

AST · строки 172–179

```
174 Ветка препроцессора — #if SCENE_TEXTURES_DISABLED
175   Возвращает float4(0.0f, 0.0f, 0.0f, FarDepthValue)
176   Ветка препроцессора — #else
177     Возвращает Texture2DSample(MobileSceneTextures.SceneColorTexture, MobileSceneTextures.SceneColorTextureSampler,ScreenUV)
```

<a id="sym-928155"></a>

## LookupDeviceZ

Shaders/Private/SceneTexturesCommon.ush, строка 208 · function

```
float LookupDeviceZ(float2 ScreenUV,float ArrayIndex)
```

AST · строки 208–241

```
210 Ветка препроцессора — #if SCENE_TEXTURES_DISABLED
211   Возвращает SCENE_TEXTURES_DISABLED_SCENE_DEPTH_VALUE
212   Ветка препроцессора — #elif FORCE_DEPTH_TEXTURE_READS || PLATFORM_NEEDS_DEPTH_TEXTURE_READS
214     Ветка препроцессора — #if MOBILE_MULTI_VIEW
215       Возвращает MobileSceneTextures.SceneDepthTextureArray.SampleLevel(MobileSceneTextures.SceneDepthTextureSampler, float3(ScreenUV.xy,ArrayIndex), 0).r
216       Ветка препроцессора — #else
217         Возвращает MobileSceneTextures.SceneDepthTexture.SampleLevel(MobileSceneTextures.SceneDepthTextureSampler, ScreenUV, 0).r
219     Ветка препроцессора — #elif MOBILE_DEPTHFECTH && COMPILER_GLSL_ES3_1
220       Возвращает DepthbufferFetchES2()
221       Ветка препроцессора — #elif MOBILE_DEPTHFECTH && VULKAN_PROFILE
222         Возвращает VulkanSubpassDepthFetch()
223         Ветка препроцессора — #elif MOBILE_DEPTHFECTH && (METAL_ES3_1_PROFILE && !MAC) && USE_SCENE_DEPTH_AUX
224           Возвращает DepthbufferFetchES2()
225           Ветка препроцессора — #elif (USE_SCENE_DEPTH_AUX && !MOBILE_DEFERRED_SHADING)
228             Ветка препроцессора — #if MOBILE_MULTI_VIEW
229               Возвращает MobileSceneTextures.SceneDepthAuxTextureArray.SampleLevel(MobileSceneTextures.SceneDepthAuxTextureSampler, float3(ScreenUV.xy,ArrayIndex), 0).r
230               Ветка препроцессора — #else
231                 Возвращает MobileSceneTextures.SceneDepthAuxTexture.SampleLevel(MobileSceneTextures.SceneDepthAuxTextureSampler, ScreenUV, 0).r
233             Ветка препроцессора — #else
235               Ветка препроцессора — #if MOBILE_MULTI_VIEW
236                 Возвращает MobileSceneTextures.SceneDepthTextureArray.SampleLevel(MobileSceneTextures.SceneDepthTextureSampler, float3(ScreenUV.xy, ArrayIndex), 0).r
237                 Ветка препроцессора — #else
238                   Возвращает MobileSceneTextures.SceneDepthTexture.SampleLevel(MobileSceneTextures.SceneDepthTextureSampler, ScreenUV, 0).r
```

<a id="sym-928156"></a>

## LookupDeviceZ

Shaders/Private/SceneTexturesCommon.ush, строка 244 · function

```
float LookupDeviceZ(float2 ScreenUV)
```

AST · строки 244–251

```
246 Ветка препроцессора — #if MOBILE_MULTI_VIEW
247   Возвращает LookupDeviceZ(ScreenUV, ResolvedView.StereoPassIndex)
248   Ветка препроцессора — #else
249     Возвращает LookupDeviceZ(ScreenUV, 0)
```

<a id="sym-928157"></a>

## LookupDeviceZ

Shaders/Private/SceneTexturesCommon.ush, строка 254 · function

```
float LookupDeviceZ(uint2 PixelPos)
```

AST · строки 254–261

```
256 Ветка препроцессора — #if SCENE_TEXTURES_DISABLED
257   Возвращает SCENE_TEXTURES_DISABLED_SCENE_DEPTH_VALUE
258   Ветка препроцессора — #else
259     Возвращает MobileSceneTextures.SceneDepthTexture.Load(int3(PixelPos, 0)).r
```

<a id="sym-928158"></a>

## GatherDeviceZ

Shaders/Private/SceneTexturesCommon.ush, строка 264 · function

```
float4 GatherDeviceZ(float2 ScreenUV)
```

AST · строки 264–279

```
266 Ветка препроцессора — #if SCENE_TEXTURES_DISABLED
267   Возвращает SCENE_TEXTURES_DISABLED_SCENE_DEPTH_VALUE
268   Ветка препроцессора — #elif FORCE_DEPTH_TEXTURE_READS || PLATFORM_NEEDS_DEPTH_TEXTURE_READS
270     Возвращает MobileSceneTextures.SceneDepthTexture.GatherRed(MobileSceneTextures.SceneDepthTextureSampler, ScreenUV)
271     Ветка препроцессора — #elif (USE_SCENE_DEPTH_AUX && !MOBILE_DEFERRED_SHADING)
274       Возвращает MobileSceneTextures.SceneDepthAuxTexture.GatherRed(MobileSceneTextures.SceneDepthAuxTextureSampler, ScreenUV)
275       Ветка препроцессора — #else
277         Возвращает MobileSceneTextures.SceneDepthTexture.GatherRed(MobileSceneTextures.SceneDepthTextureSampler, ScreenUV)
```

<a id="sym-928159"></a>

## CalcSceneDepth

Shaders/Private/SceneTexturesCommon.ush, строка 282 · function

```
float CalcSceneDepth(float2 ScreenUV,float ArrayIndex)
```

AST · строки 282–293

```
284 Ветка препроцессора — #if SCENE_TEXTURES_DISABLED
285   Возвращает SCENE_TEXTURES_DISABLED_SCENE_DEPTH_VALUE
286   Ветка препроцессора — #else
287     Ветка препроцессора — #if MOBILE_MULTI_VIEW
288       Возвращает ConvertFromDeviceZ(LookupDeviceZ(ScreenUV, ArrayIndex))
289       Ветка препроцессора — #else
290         Возвращает ConvertFromDeviceZ(LookupDeviceZ(ScreenUV))
```

<a id="sym-928160"></a>

## CalcSceneDepth

Shaders/Private/SceneTexturesCommon.ush, строка 295 · function

```
float CalcSceneDepth(float2 ScreenUV)
```

AST · строки 295–302

```
297 Ветка препроцессора — #if MOBILE_MULTI_VIEW
298   Возвращает CalcSceneDepth(ScreenUV, ResolvedView.StereoPassIndex)
299   Ветка препроцессора — #else
300     Возвращает CalcSceneDepth(ScreenUV, 0)
```

<a id="sym-928161"></a>

## CalcSceneDepth

Shaders/Private/SceneTexturesCommon.ush, строка 305 · function

```
float CalcSceneDepth(uint2 PixelPos)
```

AST · строки 305–312

```
307 Ветка препроцессора — #if SCENE_TEXTURES_DISABLED
308   Возвращает SCENE_TEXTURES_DISABLED_SCENE_DEPTH_VALUE
309   Ветка препроцессора — #else
310     Возвращает ConvertFromDeviceZ(LookupDeviceZ(PixelPos))
```

<a id="sym-928162"></a>

## ScreenPassStereoOutputSetupVS

Shaders/Private/ScreenPass.usf, строка 21 · prototype

```
ScreenPassStereoOutputSetupVS(StereoInput,StereoOutput)
```

Вхождение вызова · строки 21–21

```
21 В теле другой функции вызывается ScreenPassStereoOutputSetupVS(StereoInput, StereoOutput). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928163"></a>

## DrawRectangle

Shaders/Private/ScreenPass.usf, строка 22 · prototype

```
DrawRectangle(InPosition,InTexCoord,OutPosition,OutUVAndScreenPos)
```

Вхождение вызова · строки 22–22

```
22 В теле другой функции вызывается DrawRectangle(InPosition, InTexCoord, OutPosition, OutUVAndScreenPos). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928164"></a>

## ApplyScreenTransform

Shaders/Private/ScreenPass.ush, строка 26 · function

```
float2 ApplyScreenTransform(float2 PInA,FScreenTransform AToB)
```

AST · строки 26–29

```
28 Возвращает PInA * AToB.xy + AToB.zw
```

<a id="sym-928165"></a>

## ApplyScreenTransform

Shaders/Private/ScreenPass.ush, строка 33 · function

```
half2 ApplyScreenTransform(half2 PInA,FScreenTransform AToB)
```

AST · строки 33–36

```
35 Возвращает PInA * half2(AToB.xy) + half2(AToB.zw)
```

<a id="sym-928166"></a>

## ComputeDenoisingCoc

Shaders/Private/ScreenSpaceDenoise/DenoisingCommon.ush, строка 17 · function

```
float ComputeDenoisingCoc(float DistanceCameraToPixel,float ClosestHitDistance)
```

AST · строки 17–20

```
19 Возвращает ClosestHitDistance / (DistanceCameraToPixel + ClosestHitDistance)
```

<a id="sym-928167"></a>

## ComputeHitDistanceFromDenoisingCoc

Shaders/Private/ScreenSpaceDenoise/DenoisingCommon.ush, строка 22 · function

```
float ComputeHitDistanceFromDenoisingCoc(float DistanceCameraToPixel,float MaxCoc)
```

AST · строки 22–25

```
24 Возвращает MaxCoc * DistanceCameraToPixel / (1.0 - MaxCoc)
```

<a id="sym-928168"></a>

## ComputeSpecularLobeAngles

Shaders/Private/ScreenSpaceDenoise/DenoisingCommon.ush, строка 27 · function

```
void ComputeSpecularLobeAngles(float3 V,float3 N,float Roughness,out float OutMajorRoughnessLobeAngle,out float OutMinorRoughnessLobeAngle)
```

AST с фрагментами · строки 27–57

```
30 Объявляет — const float E = 0.5;
33 Объявляет — const float2 ArrayE[4] = { float2(0.00, E), float2(0.25, E), float2(0.50, E), float2(0.75, E), };
40 Объявляет — float a = Pow2(Roughness);
42 Объявляет — float3x3 TangentBasis = GetTangentBasis(N);
43 Объявляет — float3 TangentV = mul(TangentBasis, V);
46 Объявляет — float3 TangentL[4];
47 Вызывает UNROLL_N(4)
48 Цикл — for (uint i = 0; i < 4; i++)
51   Объявляет — float3 TangentH = ImportanceSampleVisibleGGX(ArrayE[i], a, TangentV).xyz;
52   Записывает в TangentL[i] значение 2 * dot(TangentV, TangentH) * TangentH - TangentV
55 Записывает в OutMajorRoughnessLobeAngle значение acos(dot(TangentL[2], TangentL[3]))
56 Записывает в OutMinorRoughnessLobeAngle значение acos(dot(TangentL[0], TangentL[1]))
```

<a id="sym-928169"></a>

## LobeAngleToViewportRadius

Shaders/Private/ScreenSpaceDenoise/DenoisingCommon.ush, строка 60 · function

```
float LobeAngleToViewportRadius(float LobeAngle)
```

AST · строки 60–63

```
62 Возвращает tan(0.5 * LobeAngle) * GetCotanHalfFieldOfView().x
```

<a id="sym-928170"></a>

## SafeRcp

Shaders/Private/ScreenSpaceDenoise/SSDCommon.ush, строка 124 · function

```
float SafeRcp(float x)
```

AST · строки 124–129

```
126 Если (x > 0)
127   Возвращает rcp(x)
128 Возвращает 0
```

<a id="sym-928171"></a>

## GetScreenToViewDistanceMatrix

Shaders/Private/ScreenSpaceDenoise/SSDCommon.ush, строка 132 · function

```
float4x4 GetScreenToViewDistanceMatrix()
```

AST · строки 132–159

```
134 Объявляет — float4x4 LocalScreenToView = ScreenToView;
139 Записывает в LocalScreenToView[0][1] значение 0.0
140 Записывает в LocalScreenToView[0][2] значение 0.0
141 Записывает в LocalScreenToView[0][3] значение 0.0
143 Записывает в LocalScreenToView[1][0] значение 0.0
144 Записывает в LocalScreenToView[1][2] значение 0.0
145 Записывает в LocalScreenToView[1][3] значение 0.0
147 Записывает в LocalScreenToView[2][0] значение 0.0
148 Записывает в LocalScreenToView[2][1] значение 0.0
149 Записывает в LocalScreenToView[2][2] значение 1.0
150 Записывает в LocalScreenToView[2][3] значение 0.0
152 Записывает в LocalScreenToView[3][0] значение 0.0
153 Записывает в LocalScreenToView[3][1] значение 0.0
154 Записывает в LocalScreenToView[3][2] значение 0.0
155 Записывает в LocalScreenToView[3][3] значение 1.0
158 Возвращает LocalScreenToView
```

<a id="sym-928172"></a>

## ComputeAnisotropyInvFactor

Shaders/Private/ScreenSpaceDenoise/SSDCommon.ush, строка 184 · function

```
float ComputeAnisotropyInvFactor(FSSDSampleSceneInfos SceneMetadata)
```

AST · строки 184–194

```
186 Если (!CONFIG_NORMAL_ANISOTROPY)
188   Возвращает 1
191 Объявляет — float Anysotropy = abs(dot(GetWorldNormal(SceneMetadata), View.ViewForward));
193 Возвращает max(Anysotropy, rcp(8))
```

<a id="sym-928173"></a>

## ComputeWorldBluringRadiusCausedByPixelSize

Shaders/Private/ScreenSpaceDenoise/SSDCommon.ush, строка 197 · function

```
float ComputeWorldBluringRadiusCausedByPixelSize(FSSDSampleSceneInfos SceneMetadata)
```

AST · строки 197–201

```
200 Возвращает GetDepthPixelRadiusForProjectionType(GetWorldDepth(SceneMetadata))
```

<a id="sym-928174"></a>

## WorldBluringRadiusToBilateralWorldDistance

Shaders/Private/ScreenSpaceDenoise/SSDCommon.ush, строка 204 · function

```
float WorldBluringRadiusToBilateralWorldDistance(float WorldBluringRadius)
```

AST · строки 204–218

```
206 Объявляет — float Multiplier = 1;
209 Обновляет Multiplier операцией *= с 2
212 Обновляет Multiplier операцией *= с sqrt(2)
215 Обновляет Multiplier операцией *= с BLURING_ESTIMATION_MULTIPLIER
217 Возвращает WorldBluringRadius * Multiplier
```

<a id="sym-928175"></a>

## BufferUVToBufferPixelCoord

Shaders/Private/ScreenSpaceDenoise/SSDCommon.ush, строка 220 · function

```
uint2 BufferUVToBufferPixelCoord(float2 SceneBufferUV)
```

Возвращает результат uint2 с аргументами SceneBufferUV * BufferUVToOutputPixelPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает uint2(SceneBufferUV * BufferUVToOutputPixelPosition)
```

<a id="sym-928176"></a>

## DenoiserBufferUVToScreenPosition

Shaders/Private/ScreenSpaceDenoise/SSDCommon.ush, строка 225 · function

```
float2 DenoiserBufferUVToScreenPosition(float2 SceneBufferUV)
```

AST · строки 225–228

```
227 Возвращает SceneBufferUV * SceneBufferUVToScreenPosition.xy + SceneBufferUVToScreenPosition.zw
```

<a id="sym-928177"></a>

## MaterialToCompressedSceneMetadata

Shaders/Private/ScreenSpaceDenoise/SSDCommon.ush, строка 230 · function

```
FSSDCompressedSceneInfos MaterialToCompressedSceneMetadata(float Depth,float3 WorldNormal,float Roughness,uint ShadingID)
```

AST · строки 230–242

```
232 Объявляет — FSSDCompressedSceneInfos CompressedMetadata = CreateCompressedSceneInfos();
234 Записывает в CompressedMetadata.VGPR[0] значение asuint(Depth)
235 Записывает в CompressedMetadata.VGPR[1] значение asuint(WorldNormal.x)
236 Записывает в CompressedMetadata.VGPR[2] значение asuint(WorldNormal.y)
237 Записывает в CompressedMetadata.VGPR[3] значение asuint(WorldNormal.z)
238 Записывает в CompressedMetadata.VGPR[4] значение asuint(Roughness)
239 Записывает в CompressedMetadata.VGPR[5] значение ShadingID
241 Возвращает CompressedMetadata
```

<a id="sym-928178"></a>

## SampleCompressedSceneMetadata

Shaders/Private/ScreenSpaceDenoise/SSDCommon.ush, строка 244 · function

```
FSSDCompressedSceneInfos SampleCompressedSceneMetadata(const bool bPrevFrame,float2 BufferUV,uint2 PixelCoord)
```

Границы Ctags · строки 244–294

```
249 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1
250   Объявляет — float SceneDepth = 0;
251   Если (bPrevFrame)
253     Записывает в SceneDepth значение ConvertFromDeviceZ(PrevDepthBuffer.SampleLevel(GlobalPointClampedSampler, BufferUV, 0).r)
255   Иначе
257     Записывает в SceneDepth значение ConvertFromDeviceZ(SampleDeviceZFromSceneTextures(BufferUV))
261   Объявляет — const FSubstrateTopLayerData TopLayerData = SubstrateUnpackTopLayerData(Substrate.TopLayerTexture.Load(uint3(PixelCoord, 0)));
262   Возвращает MaterialToCompressedSceneMetadata(SceneDepth, TopLayerData.WorldNormal, TopLayerData.Roughness, IsSubstrateMaterial(TopLayerData) ? SHADINGMODELID_SUBSTRATE : SHADINGMODELID_UNLIT)
263   Ветка препроцессора — #else // SUBSTRATE_GBUFFER_FORMAT==1
264     Объявляет — FGBufferData GBufferData;
265     Если (bPrevFrame)
267       Объявляет — float DeviceZ = PrevDepthBuffer.SampleLevel(GlobalPointClampedSampler, BufferUV, 0).r;
269       Объявляет — uint CustomStencil = 0;
270       Объявляет — float CustomNativeDepth = 0;
272       Объявляет — float SceneDepth = ConvertFromDeviceZ(DeviceZ);
274       Объявляет — float4 GBufferA = PrevGBufferA.SampleLevel(GlobalPointClampedSampler, BufferUV, 0);
275       Объявляет — float4 GBufferB = PrevGBufferB.SampleLevel(GlobalPointClampedSampler, BufferUV, 0);
276       Объявляет — float4 GBufferC = 0.0;
277       Объявляет — float4 GBufferD = 0.0;
278       Объявляет — float4 GBufferE = 0.0;
279       Объявляет — float4 GBufferF = 0.5f;
280       Объявляет — float4 GBufferVelocity = 0.0;
282       Объявляет — bool bGetNormalizedNormal = false;
284       Записывает в GBufferData значение DecodeGBufferData( GBufferA, GBufferB, GBufferC, GBufferD, GBufferE, GBufferF, GBufferVelocity, CustomNativeDepth, CustomStencil, SceneDepth, bGetNormalizedNormal, CheckerFromSceneColorUV(BufferUV))
288     Иначе
290       Записывает в GBufferData значение GetGBufferDataFromSceneTextures(BufferUV)
292     Возвращает MaterialToCompressedSceneMetadata(GBufferData.Depth, GBufferData.WorldNormal, GBufferData.Roughness, GBufferData.ShadingModelID)
```

<a id="sym-928179"></a>

## FetchCurrentSceneInfosFromGBuffer

Shaders/Private/ScreenSpaceDenoise/SSDCompressMetadata.usf, строка 25 · function

```
FSSDSampleSceneInfos FetchCurrentSceneInfosFromGBuffer(float2 ScreenPosition,float2 BufferUV)
```

AST · строки 25–48

```
27 Объявляет — float DeviceZ = SampleDeviceZFromSceneTextures(BufferUV);
28 Объявляет — FGBufferData GBufferData = GetGBufferDataFromSceneTextures(BufferUV);
30 Объявляет — FSSDSampleSceneInfos Infos = CreateSampleSceneInfos();
31 Записывает в Infos.ScreenPosition значение ScreenPosition
32 Записывает в Infos.DeviceZ значение DeviceZ
33 Записывает в Infos.WorldDepth значение GBufferData.Depth
34 Записывает в Infos.WorldNormal значение GBufferData.WorldNormal
35 Записывает в Infos.Roughness значение GBufferData.Roughness
36 Записывает в Infos.ShadingModelID значение GBufferData.ShadingModelID
40 Объявляет — float2 ClipPosition = GetScreenPositionForProjectionType(ScreenPosition, Infos.WorldDepth);
41 Записывает в Infos.TranslatedWorldPosition значение mul(float4(ClipPosition, Infos.WorldDepth, 1), View.ScreenToTranslatedWorld).xyz
45 Записывает в Infos.ViewNormal значение mul(float4(Infos.WorldNormal, 0), View.TranslatedWorldToView).xyz
47 Возвращает Infos
```

<a id="sym-928180"></a>

## OutputMultiplexedSignal

Shaders/Private/ScreenSpaceDenoise/SSDInjest.usf, строка 159 · prototype

```
OutputMultiplexedSignal(SignalOutput_UAVs_0,SignalOutput_UAVs_1,SignalOutput_UAVs_2,SignalOutput_UAVs_3,CONFIG_SIGNAL_OUTPUT_LAYOUT,CONFIG_SIGNAL_BATCH_SIZE,OutputPixelPostion,MultiplexedSamples,MultiplexedFrequencies)
```

Вхождение вызова · строки 159–168

```
159 В теле другой функции вызывается OutputMultiplexedSignal( SignalOutput_UAVs_0, SignalOutput_UAVs_1, SignalOutput_UAVs_2, SignalOutput_UAVs_3, CONFIG_SIGNAL_OUTPUT_LAYOUT, CONFIG_SIGNAL_BATCH_SIZE, OutputPixelPostion, MultiplexedSamples, MultiplexedFrequencies). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928181"></a>

## DecompressDevizeZAndN

Shaders/Private/ScreenSpaceDenoise/SSDMetadata.ush, строка 18 · function

```
void DecompressDevizeZAndN(uint Compressed,out float DevizeZ,out float3 N)
```

AST · строки 18–29

```
20 Записывает в DevizeZ значение f16tof32(Compressed & 0x3FFF)
22 Объявляет — uint FaceN = (Compressed >> 15) & 0x7;
24 Записывает в N.x значение float((Compressed >> 18) & 0x7F) * rcp(127)
25 Записывает в N.y значение float((Compressed >> 25) & 0x7F) * rcp(127)
26 Записывает в N.z значение 0.0
28 Вызывает DecodeNormal(/* inout */ N, FaceN)
```

<a id="sym-928182"></a>

## CompressDevizeZAndN

Shaders/Private/ScreenSpaceDenoise/SSDMetadata.ush, строка 31 · function

```
uint CompressDevizeZAndN(float DevizeZ,float3 N)
```

AST · строки 31–39

```
33 Объявляет — uint FaceN;
34 Вызывает EncodeNormal(/* inout */ N, /* out */ FaceN)
36 Объявляет — uint2 FaceCood = uint2(clamp(round(127.0 * N.xy), 0, 127.0));
37 Объявляет — uint Compressed = f32tof16(DevizeZ) | (FaceN << 15) | (FaceCood.x << 18) | (FaceCood.y << 25);
38 Возвращает Compressed
```

<a id="sym-928183"></a>

## DenoiseShadingModelID

Shaders/Private/ScreenSpaceDenoise/SSDMetadata.ush, строка 42 · function

```
bool DenoiseShadingModelID(uint ShadingModelID)
```

Результат определяет оператор != для левого операнда ShadingModelID и правого операнда SHADINGMODELID_UNLIT.

AST · строки 42–45

```
44 Возвращает ShadingModelID != SHADINGMODELID_UNLIT
```

<a id="sym-928184"></a>

## CreateCompressedSceneInfos

Shaders/Private/ScreenSpaceDenoise/SSDMetadata.ush, строка 58 · function

```
FSSDCompressedSceneInfos CreateCompressedSceneInfos()
```

AST с фрагментами · строки 58–67

```
60 Объявляет — FSSDCompressedSceneInfos CompressedInfos;
61 Вызывает UNROLL_N(MAX_COMPRESSED_METADATA_VGPRS)
62 Цикл — for (uint i = 0; i < MAX_COMPRESSED_METADATA_VGPRS; i++)
64   Записывает в CompressedInfos.VGPR[i] значение 0
66 Возвращает CompressedInfos
```

<a id="sym-928185"></a>

## CreateSampleSceneInfos

Shaders/Private/ScreenSpaceDenoise/SSDMetadata.ush, строка 100 · function

```
FSSDSampleSceneInfos CreateSampleSceneInfos()
```

AST · строки 100–111

```
102 Объявляет — FSSDSampleSceneInfos Infos;
103 Записывает в Infos.WorldDepth значение 0
104 Записывает в Infos.ScreenPosition значение 0
105 Записывает в Infos.Roughness значение 0
106 Записывает в Infos.WorldNormal значение 0
107 Записывает в Infos.ViewNormal значение 0
108 Записывает в Infos.TranslatedWorldPosition значение 0
109 Записывает в Infos.ShadingModelID значение SHADINGMODELID_DEFAULT_LIT
110 Возвращает Infos
```

<a id="sym-928186"></a>

## UncompressSampleSceneInfo

Shaders/Private/ScreenSpaceDenoise/SSDMetadata.ush, строка 118 · function

```
ISOLATE FSSDSampleSceneInfos UncompressSampleSceneInfo(const uint CompressedLayout,const bool bIsPrevFrame,float2 ScreenPosition,FSSDCompressedSceneInfos CompressedInfos)
```

AST · строки 118–211

```
123 Объявляет — FSSDSampleSceneInfos Infos = CreateSampleSceneInfos();
125 Записывает в Infos.ScreenPosition значение ScreenPosition
127 Если (CompressedLayout == METADATA_BUFFER_LAYOUT_DISABLED)
129   Записывает в Infos.WorldDepth значение asfloat(CompressedInfos.VGPR[0])
130   Записывает в Infos.WorldNormal.x значение asfloat(CompressedInfos.VGPR[1])
131   Записывает в Infos.WorldNormal.y значение asfloat(CompressedInfos.VGPR[2])
132   Записывает в Infos.WorldNormal.z значение asfloat(CompressedInfos.VGPR[3])
133   Записывает в Infos.Roughness значение asfloat(CompressedInfos.VGPR[4])
134   Записывает в Infos.ShadingModelID значение CompressedInfos.VGPR[5]
136   Записывает в Infos.DeviceZ значение ConvertToDeviceZ(Infos.WorldDepth)
137   Записывает в Infos.ViewNormal значение mul(float4(Infos.WorldNormal, 0), View.TranslatedWorldToView).xyz
139 Иначе
139   Если (CompressedLayout == METADATA_BUFFER_LAYOUT_DEPTH_NORMAL)
141     Вызывает DecompressDevizeZAndN(CompressedInfos.VGPR[0], /* out */ Infos.DeviceZ, /* out */ Infos.WorldNormal)
143     Записывает в Infos.WorldDepth значение ConvertFromDeviceZ(Infos.DeviceZ)
144     Записывает в Infos.ViewNormal значение mul(float4(Infos.WorldNormal, 0), View.TranslatedWorldToView).xyz
146   Иначе
146     Если (CompressedLayout == METADATA_BUFFER_LAYOUT_DEPTH_VIEWNORMAL)
148       Объявляет — float3 DecodedViewNormal;
149       Вызывает DecompressDevizeZAndN(CompressedInfos.VGPR[0], /* out */ Infos.DeviceZ, /* out */ DecodedViewNormal)
151       Записывает в Infos.WorldDepth значение ConvertFromDeviceZ(Infos.DeviceZ)
153       Если (bIsPrevFrame)
155         Записывает в Infos.WorldNormal значение mul(float4(DecodedViewNormal, 0), View.PrevViewToTranslatedWorld).xyz
158         Записывает в Infos.ViewNormal значение mul(float4(Infos.WorldNormal, 0), View.TranslatedWorldToView).xyz
160       Иначе
162         Записывает в Infos.ViewNormal значение DecodedViewNormal
163         Записывает в Infos.WorldNormal значение mul(float4(Infos.ViewNormal, 0), View.ViewToTranslatedWorld).xyz
166     Иначе
166       Если (CompressedLayout == METADATA_BUFFER_LAYOUT_FED_DEPTH_SHADINGMODEL)
168         Записывает в Infos.DeviceZ значение asfloat(CompressedInfos.VGPR[0])
169         Записывает в Infos.WorldDepth значение ConvertFromDeviceZ(Infos.DeviceZ)
170         Записывает в Infos.ShadingModelID значение CompressedInfos.VGPR[1]
172       Иначе
172         Если (CompressedLayout == METADATA_BUFFER_LAYOUT_WORLD_POS_SHADINGMODEL)
174           Записывает в Infos.TranslatedWorldPosition.x значение asfloat(CompressedInfos.VGPR[0])
175           Записывает в Infos.TranslatedWorldPosition.y значение asfloat(CompressedInfos.VGPR[1])
176           Записывает в Infos.TranslatedWorldPosition.z значение asfloat(CompressedInfos.VGPR[2])
177           Записывает в Infos.ShadingModelID значение CompressedInfos.VGPR[3]
179           Если (bIsPrevFrame)
181             Записывает в Infos.WorldDepth значение mul(float4(Infos.TranslatedWorldPosition, 1.0), View.TranslatedWorldToView).z
183           Иначе
185             Записывает в Infos.WorldDepth значение mul(float4(Infos.TranslatedWorldPosition, 1.0), View.PrevTranslatedWorldToView).z
187           Записывает в Infos.DeviceZ значение ConvertToDeviceZ(Infos.WorldDepth)
189           Возвращает Infos
191         Иначе
198 Объявляет — float4 ClipPosition = float4(GetScreenPositionForProjectionType(ScreenPosition, Infos.WorldDepth), Infos.WorldDepth, 1);
200 Если (bIsPrevFrame)
202   Объявляет — float3 PreViewTranslationOffset = DFFastLocalSubtractDemote(PrimaryView.PreViewTranslation, PrimaryView.PrevPreViewTranslation);
203   Записывает в Infos.TranslatedWorldPosition значение mul(ClipPosition, View.PrevScreenToTranslatedWorld).xyz + PreViewTranslationOffset
205 Иначе
207   Записывает в Infos.TranslatedWorldPosition значение mul(ClipPosition, View.ScreenToTranslatedWorld).xyz
210 Возвращает Infos
```

<a id="sym-928187"></a>

## CompressSampleSceneInfo

Shaders/Private/ScreenSpaceDenoise/SSDMetadata.ush, строка 214 · function

```
FSSDCompressedSceneInfos CompressSampleSceneInfo(const uint CompressedLayout,FSSDSampleSceneInfos Infos)
```

AST · строки 214–255

```
218 Объявляет — FSSDCompressedSceneInfos CompressedInfos = CreateCompressedSceneInfos();
220 Если (CompressedLayout == METADATA_BUFFER_LAYOUT_DISABLED)
222   Записывает в CompressedInfos.VGPR[0] значение asuint(Infos.WorldDepth)
223   Записывает в CompressedInfos.VGPR[1] значение asuint(Infos.WorldNormal.x)
224   Записывает в CompressedInfos.VGPR[2] значение asuint(Infos.WorldNormal.y)
225   Записывает в CompressedInfos.VGPR[3] значение asuint(Infos.WorldNormal.z)
226   Записывает в CompressedInfos.VGPR[4] значение asuint(Infos.Roughness)
227   Записывает в CompressedInfos.VGPR[5] значение asuint(Infos.ShadingModelID)
229 Иначе
229   Если (CompressedLayout == METADATA_BUFFER_LAYOUT_DEPTH_NORMAL)
231     Записывает в CompressedInfos.VGPR[0] значение CompressDevizeZAndN(Infos.DeviceZ, Infos.WorldNormal)
233   Иначе
233     Если (CompressedLayout == METADATA_BUFFER_LAYOUT_DEPTH_VIEWNORMAL)
235       Записывает в CompressedInfos.VGPR[0] значение CompressDevizeZAndN(Infos.DeviceZ, Infos.ViewNormal)
237     Иначе
237       Если (CompressedLayout == METADATA_BUFFER_LAYOUT_FED_DEPTH_SHADINGMODEL)
239         Записывает в CompressedInfos.VGPR[0] значение asuint(Infos.DeviceZ)
240         Записывает в CompressedInfos.VGPR[1] значение Infos.ShadingModelID
242       Иначе
242         Если (CompressedLayout == METADATA_BUFFER_LAYOUT_WORLD_POS_SHADINGMODEL)
244           Записывает в CompressedInfos.VGPR[0] значение asuint(Infos.TranslatedWorldPosition.x)
245           Записывает в CompressedInfos.VGPR[1] значение asuint(Infos.TranslatedWorldPosition.y)
246           Записывает в CompressedInfos.VGPR[2] значение asuint(Infos.TranslatedWorldPosition.z)
247           Записывает в CompressedInfos.VGPR[3] значение Infos.ShadingModelID
249         Иначе
254 Возвращает CompressedInfos
```

<a id="sym-928188"></a>

## GetWorldNormal

Shaders/Private/ScreenSpaceDenoise/SSDMetadata.ush, строка 257 · function

```
float3 GetWorldNormal(FSSDSampleSceneInfos SceneMetadata)
```

AST · строки 257–260

```
259 Возвращает SceneMetadata.WorldNormal
```

<a id="sym-928189"></a>

## GetWorldDepth

Shaders/Private/ScreenSpaceDenoise/SSDMetadata.ush, строка 262 · function

```
float GetWorldDepth(FSSDSampleSceneInfos SceneMetadata)
```

AST · строки 262–265

```
264 Возвращает SceneMetadata.WorldDepth
```

<a id="sym-928190"></a>

## GetTranslatedWorldPosition

Shaders/Private/ScreenSpaceDenoise/SSDMetadata.ush, строка 267 · function

```
float3 GetTranslatedWorldPosition(FSSDSampleSceneInfos SceneMetadata)
```

AST · строки 267–270

```
269 Возвращает SceneMetadata.TranslatedWorldPosition
```

<a id="sym-928191"></a>

## WaveBroadcastSceneMetadata

Shaders/Private/ScreenSpaceDenoise/SSDMetadata.ush, строка 273 · function

```
FSSDSampleSceneInfos WaveBroadcastSceneMetadata(const FWaveBroadcastSettings Settings,FSSDSampleSceneInfos SceneMetadata)
```

AST · строки 273–283

```
275 Объявляет — FSSDSampleSceneInfos NewSceneMetadata;
276 Записывает в NewSceneMetadata.WorldDepth значение WaveBroadcast(Settings, SceneMetadata.WorldDepth)
277 Записывает в NewSceneMetadata.ScreenPosition значение WaveBroadcast(Settings, SceneMetadata.ScreenPosition)
278 Записывает в NewSceneMetadata.Roughness значение WaveBroadcast(Settings, SceneMetadata.Roughness)
279 Записывает в NewSceneMetadata.WorldNormal значение WaveBroadcast(Settings, SceneMetadata.WorldNormal)
280 Записывает в NewSceneMetadata.ViewNormal значение WaveBroadcast(Settings, SceneMetadata.ViewNormal)
281 Записывает в NewSceneMetadata.TranslatedWorldPosition значение WaveBroadcast(Settings, SceneMetadata.TranslatedWorldPosition)
282 Возвращает NewSceneMetadata
```

<a id="sym-928192"></a>

## Rand1SPPDenoiserInput

Shaders/Private/ScreenSpaceDenoise/SSDPublic.ush, строка 25 · function

```
float2 Rand1SPPDenoiserInput(uint2 PixelPos)
```

AST · строки 25–44

```
27 Объявляет — float2 E;
29 Ветка препроцессора — #if 1
31   Объявляет — uint2 Random = Rand3DPCG16( int3( PixelPos, View.StateFrameIndexMod8 ) ).xy;
32   Записывает в E значение Rand16ToFloat(Random)
34   Ветка препроцессора — #elif 0
36     Объявляет — uint2 SobolFrame = ComputePixelUniqueSobolRandSample(PixelPos);
37     Записывает в E значение SobolIndexToUniformUnitSquare(SobolFrame)
39     Ветка препроцессора — #else
40       Операция — #error Miss-configured random generator.
43 Возвращает E
```

<a id="sym-928193"></a>

## ComputeDenoiserConfusionFactor

Shaders/Private/ScreenSpaceDenoise/SSDPublic.ush, строка 47 · function

```
float ComputeDenoiserConfusionFactor(bool bValid,float DistanceCameraToPixel,float ClosestHitDistance)
```

AST · строки 47–50

```
49 Возвращает bValid ? (ClosestHitDistance / (DistanceCameraToPixel + ClosestHitDistance)) : DENOISER_INVALID_CONFUSION_FACTOR
```

<a id="sym-928194"></a>

## Compress2Floats

Shaders/Private/ScreenSpaceDenoise/SSDPublicBufferEncoding.ush, строка 19 · function

```
uint Compress2Floats(float2 v)
```

AST · строки 19–23

```
22 Возвращает f32tof16(v.x) | (f32tof16(v.y) << 16)
```

<a id="sym-928195"></a>

## Uncompress2Floats

Shaders/Private/ScreenSpaceDenoise/SSDPublicBufferEncoding.ush, строка 25 · function

```
float2 Uncompress2Floats(uint v)
```

AST · строки 25–29

```
28 Возвращает float2(f16tof32(v), f16tof32(v >> 16))
```

<a id="sym-928196"></a>

## Compress4Floats

Shaders/Private/ScreenSpaceDenoise/SSDPublicBufferEncoding.ush, строка 31 · function

```
uint2 Compress4Floats(float4 v)
```

AST · строки 31–34

```
33 Возвращает uint2(Compress2Floats(v.xy), Compress2Floats(v.zw))
```

<a id="sym-928197"></a>

## Uncompress4Floats

Shaders/Private/ScreenSpaceDenoise/SSDPublicBufferEncoding.ush, строка 36 · function

```
float4 Uncompress4Floats(uint2 v)
```

AST · строки 36–39

```
38 Возвращает float4(Uncompress2Floats(v.x), Uncompress2Floats(v.y))
```

<a id="sym-928198"></a>

## f32x4tof16

Shaders/Private/ScreenSpaceDenoise/SSDPublicBufferEncoding.ush, строка 41 · function

```
float4 f32x4tof16(float4 OutRawSample)
```

AST · строки 41–44

```
43 Возвращает float4(asfloat(Compress2Floats(OutRawSample.xy)), asfloat(Compress2Floats(OutRawSample.zw)), 0, 0)
```

<a id="sym-928199"></a>

## EncodeDiffuseSphericalHarmonicTexel

Shaders/Private/ScreenSpaceDenoise/SSDPublicBufferEncoding.ush, строка 48 · function

```
void EncodeDiffuseSphericalHarmonicTexel(float SampleCount,float MissCount,FTwoBandSHVectorRGB ColorSH,const uint Options,out uint2 OutRawSample[4])
```

AST · строки 48–89

```
55 Объявляет — float2 UncompressedSample3;
56 Записывает в UncompressedSample3.x значение SampleCount
58 Объявляет — float NormalizationFactor = SampleCount > 0.0 ? rcp(SampleCount) : 0.0;
59 Если (Options & SSD_ENCODE_NORMALIZE_MISS)
61   Записывает в UncompressedSample3.y значение MissCount * NormalizationFactor
63 Иначе
65   Записывает в UncompressedSample3.y значение MissCount
68 Объявляет — float ColorNormalizationFactor = 1.0;
69 Если (Options & SSD_ENCODE_NORMALIZE_COLOR)
71   Записывает в ColorNormalizationFactor значение NormalizationFactor
74 Объявляет — float4 UncompressedSample0 = ColorSH.R.V * ColorNormalizationFactor;
75 Объявляет — float4 UncompressedSample1 = ColorSH.G.V * ColorNormalizationFactor;
76 Объявляет — float4 UncompressedSample2 = ColorSH.B.V * ColorNormalizationFactor;
78 Если (Options & SSD_ENCODE_CLAMP_COLOR)
80   Записывает в UncompressedSample0 значение min(UncompressedSample0, MaxHalfFloat)
81   Записывает в UncompressedSample1 значение min(UncompressedSample1, MaxHalfFloat)
82   Записывает в UncompressedSample2 значение min(UncompressedSample2, MaxHalfFloat)
85 Записывает в OutRawSample[0] значение Compress4Floats(UncompressedSample0)
86 Записывает в OutRawSample[1] значение Compress4Floats(UncompressedSample1)
87 Записывает в OutRawSample[2] значение Compress4Floats(UncompressedSample2)
88 Записывает в OutRawSample[3] значение uint2(Compress2Floats(UncompressedSample3), 0)
```

<a id="sym-928200"></a>

## DecodeDiffuseSphericalHarmonicTexel

Shaders/Private/ScreenSpaceDenoise/SSDPublicBufferEncoding.ush, строка 92 · function

```
void DecodeDiffuseSphericalHarmonicTexel(uint2 RawSample[4],const uint Options,out float OutSampleCount,out float OutMissCount,out FTwoBandSHVectorRGB OutColorSH)
```

AST · строки 92–117

```
99 Объявляет — float2 UncompressedSample3 = Uncompress2Floats(RawSample[3].x);
101 Объявляет — float Multiplier;
102 Если (Options & SSD_DECODE_NORMALIZE)
104   Записывает в Multiplier значение 1.0
105   Записывает в OutSampleCount значение UncompressedSample3.x > 0.0 ? 1.0 : 0.0
107 Иначе
109   Записывает в Multiplier значение UncompressedSample3.x
110   Записывает в OutSampleCount значение Multiplier
113 Записывает в OutMissCount значение UncompressedSample3.y * Multiplier
114 Записывает в OutColorSH.R.V значение Uncompress4Floats(RawSample[0]) * Multiplier
115 Записывает в OutColorSH.G.V значение Uncompress4Floats(RawSample[1]) * Multiplier
116 Записывает в OutColorSH.B.V значение Uncompress4Floats(RawSample[2]) * Multiplier
```

<a id="sym-928201"></a>

## ComputeLightSampleWorldBluringRadius

Shaders/Private/ScreenSpaceDenoise/SSDPublicHarmonics.ush, строка 21 · function

```
float ComputeLightSampleWorldBluringRadius(float3 TranslatedWorldPosition,uint LightType,FLightShaderParameters Light,float HitT)
```

AST с фрагментами · строки 21–60

```
25 Объявляет — const float ClosestLightDistance = 0.001;
27 Объявляет — BRANCH if (LightType == LIGHT_TYPE_DIRECTIONAL)
32 Возвращает Light.SourceRadius * rsqrt( 1 - Pow2( Light.SourceRadius ) ) * HitT
34 Объявляет — else if (LightType == LIGHT_TYPE_POINT || LightType == LIGHT_TYPE_SPOT)
36 Объявляет — float3 PixelToLightWorldVector = Light.TranslatedWorldPosition - TranslatedWorldPosition;
37 Объявляет — float DistanceFromLight = length(PixelToLightWorldVector);
39 Возвращает Light.SourceRadius * HitT / max(DistanceFromLight - HitT, ClosestLightDistance)
41 Операция — else // if (LightType == LIGHT_TYPE_RECT) { float3 PixelToLightWorldVector = Light.TranslatedWorldPosition - TranslatedWorldPosition
44 Объявляет — float DistanceFromLight = length(PixelToLightWorldVector);
46 Ветка препроцессора — #if CONFIG_VALU_OPTIMIZATIONS
47   Объявляет — float Scalar = abs(dot(PixelToLightWorldVector, Light.Direction)) * rsqrt(length2(PixelToLightWorldVector));
48   Ветка препроцессора — #else
49     Объявляет — float Scalar = abs(dot(normalize(PixelToLightWorldVector), Light.Direction));
52 Объявляет — float2 LightDimensions = GetRectLightDimensions(Light);
55 Объявляет — float SmallestLightDimension = min(LightDimensions.x, LightDimensions.y);
58 Возвращает SmallestLightDimension * HitT / max(DistanceFromLight - HitT, ClosestLightDistance)
```

<a id="sym-928202"></a>

## ProjectWorldDistanceToPixelDistance

Shaders/Private/ScreenSpaceDenoise/SSDPublicHarmonics.ush, строка 62 · function

```
float ProjectWorldDistanceToPixelDistance(float WorldDepth,float WorldDistance)
```

AST · строки 62–65

```
64 Возвращает WorldDistance * View.ViewSizeAndInvSize.x * 0.5 / GetScreenRayLengthMultiplierForProjectionType(WorldDepth).x
```

<a id="sym-928203"></a>

## WorldBluringRadiusToHarmonic

Shaders/Private/ScreenSpaceDenoise/SSDPublicHarmonics.ush, строка 67 · function

```
float WorldBluringRadiusToHarmonic(float WorldDepth,float WorldBluringRadius)
```

AST · строки 67–74

```
69 Объявляет — float PixelBluringRadius = ProjectWorldDistanceToPixelDistance(WorldDepth, WorldBluringRadius);
71 Объявляет — const float TemporalHistoryRejectionDiameter = 3.0;
73 Возвращает clamp(log2(PixelBluringRadius - (TemporalHistoryRejectionDiameter - 1.0)) * 0.5, 0.0, DENOISER_HARMONICS_COUNT - 1.0)
```

<a id="sym-928204"></a>

## InitHarmonicAccumulator

Shaders/Private/ScreenSpaceDenoise/SSDPublicHarmonics.ush, строка 85 · function

```
FSSDHarmonicAccumulator InitHarmonicAccumulator()
```

AST с фрагментами · строки 85–94

```
87 Объявляет — FSSDHarmonicAccumulator Accumulator;
88 Вызывает UNROLL_N(DENOISER_HARMONIC_BORDERS_COUNT)
89 Цикл — for (uint HarmonicBorderId = 0; HarmonicBorderId < DENOISER_HARMONIC_BORDERS_COUNT; HarmonicBorderId++)
91   Записывает в Accumulator.HarmonicBorders[HarmonicBorderId] значение 0.0
93 Возвращает Accumulator
```

<a id="sym-928205"></a>

## AccumulateSampleHarmonic

Shaders/Private/ScreenSpaceDenoise/SSDPublicHarmonics.ush, строка 96 · function

```
void AccumulateSampleHarmonic(inout FSSDHarmonicAccumulator Accumulator,float3 Color,float SceneDepth,float HitHarmonic)
```

AST с фрагментами · строки 96–104

```
98 Вызывает UNROLL_N(DENOISER_HARMONIC_BORDERS_COUNT)
99 Цикл — for (uint HarmonicBorderId = 0; HarmonicBorderId < DENOISER_HARMONIC_BORDERS_COUNT; HarmonicBorderId++)
101   Объявляет — float Incoming = saturate(1.0 - (float(HarmonicBorderId) - HitHarmonic));
102   Обновляет Accumulator.HarmonicBorders[HarmonicBorderId] операцией += с Incoming * Color
```

<a id="sym-928206"></a>

## OutputHarmonicAccumulator

Shaders/Private/ScreenSpaceDenoise/SSDPublicHarmonics.ush, строка 106 · function

```
void OutputHarmonicAccumulator(RWTexture2D<float4> OutputTexture0,RWTexture2D<float4> OutputTexture1,RWTexture2D<float4> OutputTexture2,RWTexture2D<float4> OutputTexture3,RWTexture2D<float4> OutputTexture4,uint2 PixelPosition,FSSDHarmonicAccumulator Accumulator,bool bIsValidPixel)
```

AST с фрагментами · строки 106–141

```
116 Объявляет — float4 RawOutputs[DENOISER_HARMONIC_BORDERS_COUNT];
118 Вызывает UNROLL_N(DENOISER_HARMONIC_BORDERS_COUNT)
119 Цикл — for (uint HarmonicBorderId = 0; HarmonicBorderId < DENOISER_HARMONIC_BORDERS_COUNT; HarmonicBorderId++)
121   Записывает в RawOutputs[HarmonicBorderId] значение float4(Accumulator.HarmonicBorders[HarmonicBorderId], bIsValidPixel ? 1.0 : 0.0)
124 Записывает в OutputTexture0[PixelPosition] значение RawOutputs[0]
126 Ветка препроцессора — #if DENOISER_HARMONIC_BORDERS_COUNT >= 2
127   Записывает в OutputTexture1[PixelPosition] значение RawOutputs[1]
130 Ветка препроцессора — #if DENOISER_HARMONIC_BORDERS_COUNT >= 3
131   Записывает в OutputTexture2[PixelPosition] значение RawOutputs[2]
134 Ветка препроцессора — #if DENOISER_HARMONIC_BORDERS_COUNT >= 4
135   Записывает в OutputTexture3[PixelPosition] значение RawOutputs[3]
138 Ветка препроцессора — #if DENOISER_HARMONIC_BORDERS_COUNT >= 5
139   Записывает в OutputTexture4[PixelPosition] значение RawOutputs[4]
```

<a id="sym-928207"></a>

## CreateSignalAccumulator

Shaders/Private/ScreenSpaceDenoise/SSDSignalAccumulator.ush, строка 92 · function

```
FSSDSignalAccumulator CreateSignalAccumulator()
```

AST · строки 92–139

```
94 Объявляет — FSSDSignalAccumulator Accumulator;
96 Ветка препроцессора — #if COMPILE_MOMENT1_ACCUMULATOR
97   Записывает в Accumulator.Moment1 значение CreateSignalSampleFromScalarValue(0.0)
100 Ветка препроцессора — #if COMPILE_MOMENT2_ACCUMULATOR
101   Записывает в Accumulator.Moment2 значение CreateSignalSampleFromScalarValue(0.0)
104 Ветка препроцессора — #if COMPILE_MOMENT1_ACCUMULATOR
105   Записывает в Accumulator.CompressedMoment1 значение CreateCompressedSignalSampleFromScalarValue(0.0, CONFIG_SIGNAL_VGPR_COMPRESSION)
108 Ветка препроцессора — #if COMPILE_MOMENT2_ACCUMULATOR
109   Записывает в Accumulator.CompressedMoment2 значение CreateCompressedSignalSampleFromScalarValue(0.0, CONFIG_SIGNAL_VGPR_COMPRESSION)
112 Ветка препроцессора — #if COMPILE_MINMAX_ACCUMULATOR
113   Записывает в Accumulator.Min значение CreateSignalSampleFromScalarValue(INFINITE_FLOAT)
114   Записывает в Accumulator.Max значение CreateSignalSampleFromScalarValue(0.0)
117 Ветка препроцессора — #if COMPILE_MIN_FREQUENCY_ACCUMULATOR
118   Записывает в Accumulator.MinFrequency.ClosestHitDistance значение INFINITE_FLOAT
119   Записывает в Accumulator.MinFrequency.WorldBluringRadius значение WORLD_RADIUS_MISS
120   Записывает в Accumulator.MinFrequency.ConfusionFactor значение CONFUSION_FACTOR_MISS
124 Ветка препроцессора — #if COMPILE_DRB_ACCUMULATOR
126   Записывает в Accumulator.Current значение CreateSignalSampleFromScalarValue(0.0)
127   Записывает в Accumulator.CurrentInvFrequency значение 0.0
128   Записывает в Accumulator.CurrentTranslucency значение 0.0
130   Записывает в Accumulator.Previous значение CreateSignalSampleFromScalarValue(0.0)
131   Записывает в Accumulator.PreviousInvFrequency значение 0.0
133   Записывает в Accumulator.BorderingRadius значение 0.0
134   Записывает в Accumulator.HighestInvFrequency значение 0.0
138 Возвращает Accumulator
```

<a id="sym-928208"></a>

## AmendWorldBluringRadiusCausedByPixelSize

Shaders/Private/ScreenSpaceDenoise/SSDSignalAccumulator.ush, строка 161 · function

```
float AmendWorldBluringRadiusCausedByPixelSize(float WorldBluringDistance)
```

AST · строки 161–172

```
163 Объявляет — float Multiplier = 1;
166 Обновляет Multiplier операцией *= с 2
169 Обновляет Multiplier операцией *= с sqrt(2)
171 Возвращает WorldBluringDistance * Multiplier
```

<a id="sym-928209"></a>

## AccumulateSampleInOneBin

Shaders/Private/ScreenSpaceDenoise/SSDSignalAccumulator.ush, строка 179 · function

```
void AccumulateSampleInOneBin(inout FSSDSignalAccumulator Accumulator,FSSDSampleAccumulationInfos SampleInfos)
```

AST · строки 179–190

```
181 Объявляет — float SampleWeight = SampleInfos.FinalWeight;
183 Ветка препроцессора — #if COMPILE_MOMENT1_ACCUMULATOR
184   Записывает в Accumulator.Moment1 значение AddSignal(Accumulator.Moment1, MulSignal(SampleInfos.Sample, SampleWeight))
187 Ветка препроцессора — #if COMPILE_MOMENT2_ACCUMULATOR
188   Записывает в Accumulator.Moment2 значение AddSignal(Accumulator.Moment2, MulSignal(PowerSignal(SampleInfos.Sample, 2), SampleWeight))
```

<a id="sym-928210"></a>

## AccumulateSampleInDomainBoundaries

Shaders/Private/ScreenSpaceDenoise/SSDSignalAccumulator.ush, строка 196 · function

```
void AccumulateSampleInDomainBoundaries(inout FSSDSignalAccumulator Accumulator,FSSDSampleAccumulationInfos SampleInfos)
```

AST с фрагментами · строки 196–217

```
198 Объявляет — FLATTEN if (SampleInfos.FinalWeight > 0)
201 Ветка препроцессора — #if COMPILE_MINMAX_ACCUMULATOR
203   Записывает в Accumulator.Min значение MinSignal(Accumulator.Min, SampleInfos.Sample)
204   Записывает в Accumulator.Max значение MaxSignal(Accumulator.Max, SampleInfos.Sample)
210 Ветка препроцессора — #if COMPILE_MIN_FREQUENCY_ACCUMULATOR
211   Если (SampleInfos.InvFrequency != WORLD_RADIUS_INVALID)
213     Записывает в Accumulator.MinFrequency значение MinSignalFrequency(Accumulator.MinFrequency, SampleInfos.Frequency)
```

<a id="sym-928211"></a>

## StartAccumulatingClusterInDRB

Shaders/Private/ScreenSpaceDenoise/SSDSignalAccumulator.ush, строка 225 · function

```
void StartAccumulatingClusterInDRB(FSSDSampleSceneInfos RefSceneMetadata,inout FSSDSignalAccumulator Accumulator,FSSDSampleClusterInfo ClusterInfo)
```

AST · строки 225–253

```
230 Объявляет — const float ErrorCorrection = 1;
233 Объявляет — float RefPixelWorldBluringRadius = AmendWorldBluringRadiusCausedByPixelSize(ComputeWorldBluringRadiusCausedByPixelSize(RefSceneMetadata));
235 Записывает в Accumulator.BorderingRadius значение RefPixelWorldBluringRadius * (ClusterInfo.OutterBoundaryRadius + ErrorCorrection)
238 Записывает в Accumulator.HighestInvFrequency значение Accumulator.BorderingRadius * 2
242 Записывает в Accumulator.Current значение CreateSignalSampleFromScalarValue(0.0)
243 Записывает в Accumulator.CurrentInvFrequency значение 0.0
244 Записывает в Accumulator.CurrentTranslucency значение 0.0
247 Ветка препроцессора — #if CONFIG_SGPR_HINT_OPTIMIZATION && 0
249   Записывает в Accumulator.BorderingRadius значение ToScalarMemory(Accumulator.BorderingRadius)
250   Записывает в Accumulator.HighestInvFrequency значение ToScalarMemory(Accumulator.HighestInvFrequency)
```

<a id="sym-928212"></a>

## AccumulateSampleInDRB

Shaders/Private/ScreenSpaceDenoise/SSDSignalAccumulator.ush, строка 255 · function

```
void AccumulateSampleInDRB(inout FSSDSignalAccumulator Accumulator,FSSDSampleAccumulationInfos A)
```

AST · строки 255–290

```
257 Объявляет — float ClampedInvFrequency = min(A.InvFrequency, Accumulator.HighestInvFrequency);
260 Объявляет — float bBelongsToPrevious = saturate(ClampedInvFrequency - Accumulator.BorderingRadius + 0.5);
261 Объявляет — float bBelongsToCurrent = 1.0 - bBelongsToPrevious;
265 Объявляет — float CurrentWeight = A.FinalWeight * bBelongsToCurrent;
266 Записывает в Accumulator.Current значение AddSignal(Accumulator.Current, MulSignal(A.Sample, CurrentWeight))
267 Обновляет Accumulator.CurrentInvFrequency операцией += с A.Sample.SampleCount * ClampedInvFrequency * CurrentWeight
272 Объявляет — float SampleTranslucency = saturate(ClampedInvFrequency - Accumulator.BorderingRadius);
276 Объявляет — float R = A.Sample.MissCount * SafeRcp(A.Sample.SampleCount);
278 Объявляет — float Translucency = lerp(R, 1, SampleTranslucency);
279 Объявляет — float TranslucencyWeight = 1;
281 Обновляет Accumulator.CurrentTranslucency операцией += с Translucency * TranslucencyWeight
286 Объявляет — float PreviousWeight = A.FinalWeight * bBelongsToPrevious;
287 Записывает в Accumulator.Previous значение AddSignal(Accumulator.Previous, MulSignal(A.Sample, PreviousWeight))
288 Обновляет Accumulator.PreviousInvFrequency операцией += с A.Sample.SampleCount * ClampedInvFrequency * PreviousWeight
```

<a id="sym-928213"></a>

## DijestSampleClusterInDRB

Shaders/Private/ScreenSpaceDenoise/SSDSignalAccumulator.ush, строка 292 · function

```
void DijestSampleClusterInDRB(inout FSSDSignalAccumulator Accumulator,uint RingId,uint SampleCount)
```

AST · строки 292–323

```
299 Если (Accumulator.Current.SampleCount == 0.0)
301   Завершает вызов без значения
305 Объявляет — float CurrentClusterOpacity = saturate(1 - Accumulator.CurrentTranslucency * rcp(float(SampleCount)));
308 Объявляет — float PreviousInvFrequency = Accumulator.PreviousInvFrequency * SafeRcp(Accumulator.Previous.SampleCount);
309 Объявляет — float CurrentInvFrequency = Accumulator.CurrentInvFrequency * rcp(Accumulator.Current.SampleCount);
313 Объявляет — float bOccludingCluster = saturate((PreviousInvFrequency - CurrentInvFrequency) * rcp(Accumulator.BorderingRadius));
316 Объявляет — float PreviousBucketFactor = (Accumulator.Previous.SampleCount == 0.0) ? 0.0 : (1.0 - CurrentClusterOpacity * bOccludingCluster);
321 Записывает в Accumulator.Previous значение AddSignal(MulSignal(Accumulator.Previous, PreviousBucketFactor), Accumulator.Current)
322 Записывает в Accumulator.PreviousInvFrequency значение Accumulator.PreviousInvFrequency * PreviousBucketFactor + Accumulator.CurrentInvFrequency
```

<a id="sym-928214"></a>

## CompressSignalAccumulator

Shaders/Private/ScreenSpaceDenoise/SSDSignalAccumulator.ush, строка 330 · function

```
void CompressSignalAccumulator(inout FSSDSignalAccumulator Accumulator)
```

AST · строки 330–339

```
332 Ветка препроцессора — #if COMPILE_MOMENT1_ACCUMULATOR
333   Вызывает CompressSignalSample(Accumulator.Moment1, CONFIG_SIGNAL_VGPR_COMPRESSION, /* out */ Accumulator.CompressedMoment1)
336 Ветка препроцессора — #if COMPILE_MOMENT2_ACCUMULATOR
337   Вызывает CompressSignalSample(Accumulator.Moment2, CONFIG_SIGNAL_VGPR_COMPRESSION, /* out */ Accumulator.CompressedMoment2)
```

<a id="sym-928215"></a>

## UncompressSignalAccumulator

Shaders/Private/ScreenSpaceDenoise/SSDSignalAccumulator.ush, строка 341 · function

```
void UncompressSignalAccumulator(inout FSSDSignalAccumulator Accumulator)
```

AST · строки 341–350

```
343 Ветка препроцессора — #if COMPILE_MOMENT1_ACCUMULATOR
344   Вызывает UncompressSignalSample(Accumulator.CompressedMoment1, CONFIG_SIGNAL_VGPR_COMPRESSION, /* inout */ Accumulator.Moment1)
347 Ветка препроцессора — #if COMPILE_MOMENT2_ACCUMULATOR
348   Вызывает UncompressSignalSample(Accumulator.CompressedMoment2, CONFIG_SIGNAL_VGPR_COMPRESSION, /* inout */ Accumulator.Moment2)
```

<a id="sym-928216"></a>

## StartAccumulatingCluster

Shaders/Private/ScreenSpaceDenoise/SSDSignalAccumulator.ush, строка 356 · function

```
void StartAccumulatingCluster(FSSDSampleSceneInfos RefSceneMetadata,inout FSSDSignalAccumulator Accumulator,FSSDSampleClusterInfo ClusterInfo)
```

AST · строки 356–364

```
361 Ветка препроцессора — #if COMPILE_DRB_ACCUMULATOR
362   Вызывает StartAccumulatingClusterInDRB(RefSceneMetadata, /* inout */ Accumulator, ClusterInfo)
```

<a id="sym-928217"></a>

## AccumulateSample

Shaders/Private/ScreenSpaceDenoise/SSDSignalAccumulator.ush, строка 367 · function

```
void AccumulateSample(inout FSSDSignalAccumulator Accumulator,FSSDSampleAccumulationInfos SampleInfos)
```

AST · строки 367–381

```
371 Вызывает UncompressSignalAccumulator(/* inout */ Accumulator)
373 Вызывает AccumulateSampleInOneBin(/* inout */ Accumulator, SampleInfos)
374 Вызывает AccumulateSampleInDomainBoundaries(/* inout */ Accumulator, SampleInfos)
376 Ветка препроцессора — #if COMPILE_DRB_ACCUMULATOR
377   Вызывает AccumulateSampleInDRB(/* inout */ Accumulator, SampleInfos)
380 Вызывает CompressSignalAccumulator(/* inout */ Accumulator)
```

<a id="sym-928218"></a>

## DijestAccumulatedClusterSamples

Shaders/Private/ScreenSpaceDenoise/SSDSignalAccumulator.ush, строка 384 · function

```
void DijestAccumulatedClusterSamples(inout FSSDSignalAccumulator Accumulator,uint RingId,uint SampleCount)
```

AST · строки 384–391

```
388 Ветка препроцессора — #if COMPILE_DRB_ACCUMULATOR
389   Вызывает DijestSampleClusterInDRB(/* inout */ Accumulator, RingId, SampleCount)
```

<a id="sym-928219"></a>

## CreateSignalAccumulatorArray

Shaders/Private/ScreenSpaceDenoise/SSDSignalAccumulatorArray.ush, строка 23 · function

```
FSSDSignalAccumulatorArray CreateSignalAccumulatorArray()
```

AST с фрагментами · строки 23–33

```
25 Объявляет — FSSDSignalAccumulatorArray Accumulators;
27 Вызывает UNROLL_N(SIGNAL_ARRAY_SIZE)
28 Цикл — for (uint i = 0; i < SIGNAL_ARRAY_SIZE; i++)
30   Записывает в Accumulators.Array[i] значение CreateSignalAccumulator()
32 Возвращает Accumulators
```

<a id="sym-928220"></a>

## CreateUninitialisedCompressedAccumulatorArray

Shaders/Private/ScreenSpaceDenoise/SSDSignalAccumulatorArray.ush, строка 36 · function

```
FSSDCompressedSignalAccumulatorArray CreateUninitialisedCompressedAccumulatorArray()
```

AST с фрагментами · строки 36–45

```
38 Объявляет — FSSDCompressedSignalAccumulatorArray CompressedAccumulators;
39 Вызывает UNROLL_N(MAX_ACCUMULATOR_COMPRESSED_VGPRS)
40 Цикл — for (uint i = 0; i < MAX_ACCUMULATOR_COMPRESSED_VGPRS; i++)
42   Записывает в CompressedAccumulators.VGPR[i] значение 0
44 Возвращает CompressedAccumulators
```

<a id="sym-928221"></a>

## CompressAccumulatorArray

Shaders/Private/ScreenSpaceDenoise/SSDSignalAccumulatorArray.ush, строка 48 · function

```
FSSDCompressedSignalAccumulatorArray CompressAccumulatorArray(in FSSDSignalAccumulatorArray Accumulators,uint CompressionLayout)
```

AST с фрагментами · строки 48–97

```
51 Объявляет — float2 RawArray[MAX_ACCUMULATOR_COMPRESSED_VGPRS];
53 Вызывает UNROLL_N(MAX_ACCUMULATOR_COMPRESSED_VGPRS)
54 Цикл — for (uint i = 0; i < 2 * MAX_ACCUMULATOR_COMPRESSED_VGPRS; i++)
56   Записывает в RawArray[i].x значение 0
57   Записывает в RawArray[i].y значение 0
61 Если (CompressionLayout == ACCUMULATOR_COMPRESSION_DISABLED)
65 Ветка препроцессора — #if COMPILE_DRB_ACCUMULATOR && COMPILE_MIN_FREQUENCY_ACCUMULATOR && 0
66   Объявляет — else if (CompressionLayout == ACCUMULATOR_COMPRESSION_PENUMBRA_DRB)
68   Операция — #error Broken
69   Вызывает UNROLL_N(MAX_SIGNAL_BATCH_SIZE)
70   Цикл — for (uint SignalBatchId = 0; SignalBatchId < MAX_SIGNAL_BATCH_SIZE; SignalBatchId++)
72     Объявляет — const FSSDSignalAccumulator Accum = Accumulators.Array[SignalBatchId];
74     Записывает в RawArray[SignalBatchId * 5 + 0].x значение Accum.Current.SampleCount
75     Записывает в RawArray[SignalBatchId * 5 + 0].y значение Accum.Current.MissCount
76     Записывает в RawArray[SignalBatchId * 5 + 1].x значение Accum.CurrentInvFrequency
77     Записывает в RawArray[SignalBatchId * 5 + 1].y значение Accum.CurrentTranslucency
78     Записывает в RawArray[SignalBatchId * 5 + 2].x значение Accum.Previous.SampleCount
79     Записывает в RawArray[SignalBatchId * 5 + 2].y значение Accum.Previous.MissCount
80     Записывает в RawArray[SignalBatchId * 5 + 3].x значение Accum.PreviousInvFrequency
81     Записывает в RawArray[SignalBatchId * 5 + 3].y значение Accum.MinFrequency.WorldBluringRadius
82     Записывает в RawArray[SignalBatchId * 5 + 4].x значение Accum.HighestInvFrequency
83     Записывает в RawArray[SignalBatchId * 5 + 4].y значение Accum.BorderingRadius
89 Объявляет — FSSDCompressedSignalAccumulatorArray CompressedAccumulators;
90 Вызывает UNROLL_N(MAX_ACCUMULATOR_COMPRESSED_VGPRS)
91 Цикл — for (uint i = 0; i < MAX_ACCUMULATOR_COMPRESSED_VGPRS; i++)
93   Записывает в CompressedAccumulators.VGPR[i] значение Compress2Floats(RawArray[i])
96 Возвращает CompressedAccumulators
```

<a id="sym-928222"></a>

## UncompressAccumulatorArray

Shaders/Private/ScreenSpaceDenoise/SSDSignalAccumulatorArray.ush, строка 100 · function

```
FSSDSignalAccumulatorArray UncompressAccumulatorArray(in FSSDCompressedSignalAccumulatorArray CompressedAccumulators,uint CompressionLayout)
```

AST с фрагментами · строки 100–144

```
103 Объявляет — float2 RawArray[MAX_ACCUMULATOR_COMPRESSED_VGPRS];
105 Вызывает UNROLL_N(MAX_ACCUMULATOR_COMPRESSED_VGPRS)
106 Цикл — for (uint i = 0; i < MAX_ACCUMULATOR_COMPRESSED_VGPRS; i++)
108   Записывает в RawArray[i] значение Uncompress2Floats(CompressedAccumulators.VGPR[i])
112 Объявляет — FSSDSignalAccumulatorArray Accumulators = CreateSignalAccumulatorArray();
114 Если (CompressionLayout == ACCUMULATOR_COMPRESSION_DISABLED)
118 Ветка препроцессора — #if COMPILE_DRB_ACCUMULATOR && COMPILE_MIN_FREQUENCY_ACCUMULATOR && 0
119   Объявляет — else if (CompressionLayout == ACCUMULATOR_COMPRESSION_PENUMBRA_DRB)
122   Вызывает UNROLL_N(MAX_SIGNAL_BATCH_SIZE)
123   Цикл — for (uint SignalBatchId = 0; SignalBatchId < MAX_SIGNAL_BATCH_SIZE; SignalBatchId++)
125     Объявляет — FSSDSignalAccumulator Accum = CreateSignalAccumulator();
127     Записывает в Accum.Current.SampleCount значение RawArray[SignalBatchId * 5 + 0].x
128     Записывает в Accum.Current.MissCount значение RawArray[SignalBatchId * 5 + 0].y
129     Записывает в Accum.CurrentInvFrequency значение RawArray[SignalBatchId * 5 + 1].x
130     Записывает в Accum.CurrentTranslucency значение RawArray[SignalBatchId * 5 + 1].y
131     Записывает в Accum.Previous.SampleCount значение RawArray[SignalBatchId * 5 + 2].x
132     Записывает в Accum.Previous.MissCount значение RawArray[SignalBatchId * 5 + 2].y
133     Записывает в Accum.PreviousInvFrequency значение RawArray[SignalBatchId * 5 + 3].x
134     Записывает в Accum.MinInvFrequency значение RawArray[SignalBatchId * 5 + 3].y
135     Записывает в Accum.HighestInvFrequency значение RawArray[SignalBatchId * 5 + 4].x
136     Записывает в Accum.BorderingRadius значение RawArray[SignalBatchId * 5 + 4].y
138     Записывает в Accumulators.Array[SignalBatchId] значение Accum
143 Возвращает Accumulators
```

<a id="sym-928223"></a>

## MulSignalArray

Shaders/Private/ScreenSpaceDenoise/SSDSignalArray.ush, строка 8 · function

```
FSSDSignalArray MulSignalArray(FSSDSignalArray Samples,float Scalar[SIGNAL_ARRAY_SIZE])
```

AST с фрагментами · строки 8–17

```
10 Объявляет — FSSDSignalArray OutSamples;
11 Вызывает UNROLL_N(SIGNAL_ARRAY_SIZE)
12 Цикл — for (uint BatchedSignalId = 0; BatchedSignalId < SIGNAL_ARRAY_SIZE; BatchedSignalId++)
14   Записывает в OutSamples.Array[BatchedSignalId] значение MulSignal(Samples.Array[BatchedSignalId], Scalar[BatchedSignalId])
16 Возвращает OutSamples
```

<a id="sym-928224"></a>

## AddSignalArray

Shaders/Private/ScreenSpaceDenoise/SSDSignalArray.ush, строка 19 · function

```
FSSDSignalArray AddSignalArray(FSSDSignalArray SamplesA,FSSDSignalArray SamplesB)
```

AST с фрагментами · строки 19–28

```
21 Объявляет — FSSDSignalArray OutSamples;
22 Вызывает UNROLL_N(SIGNAL_ARRAY_SIZE)
23 Цикл — for (uint BatchedSignalId = 0; BatchedSignalId < SIGNAL_ARRAY_SIZE; BatchedSignalId++)
25   Записывает в OutSamples.Array[BatchedSignalId] значение AddSignal(SamplesA.Array[BatchedSignalId], SamplesB.Array[BatchedSignalId])
27 Возвращает OutSamples
```

<a id="sym-928225"></a>

## MinusSignalArray

Shaders/Private/ScreenSpaceDenoise/SSDSignalArray.ush, строка 30 · function

```
FSSDSignalArray MinusSignalArray(FSSDSignalArray Samples)
```

AST с фрагментами · строки 30–39

```
32 Объявляет — FSSDSignalArray OutSamples;
33 Вызывает UNROLL_N(SIGNAL_ARRAY_SIZE)
34 Цикл — for (uint BatchedSignalId = 0; BatchedSignalId < SIGNAL_ARRAY_SIZE; BatchedSignalId++)
36   Записывает в OutSamples.Array[BatchedSignalId] значение MinusSignal(Samples.Array[BatchedSignalId])
38 Возвращает OutSamples
```

<a id="sym-928226"></a>

## SubtractSignalArray

Shaders/Private/ScreenSpaceDenoise/SSDSignalArray.ush, строка 41 · function

```
FSSDSignalArray SubtractSignalArray(FSSDSignalArray SamplesA,FSSDSignalArray SamplesB)
```

AST с фрагментами · строки 41–50

```
43 Объявляет — FSSDSignalArray OutSamples;
44 Вызывает UNROLL_N(SIGNAL_ARRAY_SIZE)
45 Цикл — for (uint BatchedSignalId = 0; BatchedSignalId < SIGNAL_ARRAY_SIZE; BatchedSignalId++)
47   Записывает в OutSamples.Array[BatchedSignalId] значение SubtractSignal(SamplesA.Array[BatchedSignalId], SamplesB.Array[BatchedSignalId])
49 Возвращает OutSamples
```

<a id="sym-928227"></a>

## AbsSignalArray

Shaders/Private/ScreenSpaceDenoise/SSDSignalArray.ush, строка 52 · function

```
FSSDSignalArray AbsSignalArray(FSSDSignalArray Samples)
```

AST с фрагментами · строки 52–61

```
54 Объявляет — FSSDSignalArray OutSamples;
55 Вызывает UNROLL_N(SIGNAL_ARRAY_SIZE)
56 Цикл — for (uint BatchedSignalId = 0; BatchedSignalId < SIGNAL_ARRAY_SIZE; BatchedSignalId++)
58   Записывает в OutSamples.Array[BatchedSignalId] значение AbsSignal(Samples.Array[BatchedSignalId])
60 Возвращает OutSamples
```

<a id="sym-928228"></a>

## SqrtSignalArray

Shaders/Private/ScreenSpaceDenoise/SSDSignalArray.ush, строка 63 · function

```
FSSDSignalArray SqrtSignalArray(FSSDSignalArray Samples)
```

AST с фрагментами · строки 63–72

```
65 Объявляет — FSSDSignalArray OutSamples;
66 Вызывает UNROLL_N(SIGNAL_ARRAY_SIZE)
67 Цикл — for (uint BatchedSignalId = 0; BatchedSignalId < SIGNAL_ARRAY_SIZE; BatchedSignalId++)
69   Записывает в OutSamples.Array[BatchedSignalId] значение SqrtSignal(Samples.Array[BatchedSignalId])
71 Возвращает OutSamples
```

<a id="sym-928229"></a>

## PowerSignalArray

Shaders/Private/ScreenSpaceDenoise/SSDSignalArray.ush, строка 74 · function

```
FSSDSignalArray PowerSignalArray(FSSDSignalArray Samples,float Exponent)
```

AST с фрагментами · строки 74–83

```
76 Объявляет — FSSDSignalArray OutSamples;
77 Вызывает UNROLL_N(SIGNAL_ARRAY_SIZE)
78 Цикл — for (uint BatchedSignalId = 0; BatchedSignalId < SIGNAL_ARRAY_SIZE; BatchedSignalId++)
80   Записывает в OutSamples.Array[BatchedSignalId] значение PowerSignal(Samples.Array[BatchedSignalId], Exponent)
82 Возвращает OutSamples
```

<a id="sym-928230"></a>

## MinSignalArray

Shaders/Private/ScreenSpaceDenoise/SSDSignalArray.ush, строка 85 · function

```
FSSDSignalArray MinSignalArray(FSSDSignalArray SamplesA,FSSDSignalArray SamplesB)
```

AST с фрагментами · строки 85–94

```
87 Объявляет — FSSDSignalArray OutSamples;
88 Вызывает UNROLL_N(SIGNAL_ARRAY_SIZE)
89 Цикл — for (uint BatchedSignalId = 0; BatchedSignalId < SIGNAL_ARRAY_SIZE; BatchedSignalId++)
91   Записывает в OutSamples.Array[BatchedSignalId] значение MinSignal(SamplesA.Array[BatchedSignalId], SamplesB.Array[BatchedSignalId])
93 Возвращает OutSamples
```

<a id="sym-928231"></a>

## MaxSignalArray

Shaders/Private/ScreenSpaceDenoise/SSDSignalArray.ush, строка 96 · function

```
FSSDSignalArray MaxSignalArray(FSSDSignalArray SamplesA,FSSDSignalArray SamplesB)
```

AST с фрагментами · строки 96–105

```
98 Объявляет — FSSDSignalArray OutSamples;
99 Вызывает UNROLL_N(SIGNAL_ARRAY_SIZE)
100 Цикл — for (uint BatchedSignalId = 0; BatchedSignalId < SIGNAL_ARRAY_SIZE; BatchedSignalId++)
102   Записывает в OutSamples.Array[BatchedSignalId] значение MaxSignal(SamplesA.Array[BatchedSignalId], SamplesB.Array[BatchedSignalId])
104 Возвращает OutSamples
```

<a id="sym-928232"></a>

## ClampSignalArray

Shaders/Private/ScreenSpaceDenoise/SSDSignalArray.ush, строка 107 · function

```
FSSDSignalArray ClampSignalArray(FSSDSignalArray Samples,FSSDSignalArray SamplesMin,FSSDSignalArray SamplesMax)
```

AST с фрагментами · строки 107–116

```
109 Объявляет — FSSDSignalArray OutSamples;
110 Вызывает UNROLL_N(SIGNAL_ARRAY_SIZE)
111 Цикл — for (uint BatchedSignalId = 0; BatchedSignalId < SIGNAL_ARRAY_SIZE; BatchedSignalId++)
113   Записывает в OutSamples.Array[BatchedSignalId] значение ClampSignal(Samples.Array[BatchedSignalId], SamplesMin.Array[BatchedSignalId], SamplesMax.Array[BatchedSignalId])
115 Возвращает OutSamples
```

<a id="sym-928233"></a>

## LerpSignalArray

Shaders/Private/ScreenSpaceDenoise/SSDSignalArray.ush, строка 118 · function

```
FSSDSignalArray LerpSignalArray(FSSDSignalArray Samples0,FSSDSignalArray Samples1,float Interp[SIGNAL_ARRAY_SIZE])
```

AST с фрагментами · строки 118–127

```
120 Объявляет — FSSDSignalArray OutSamples;
121 Вызывает UNROLL_N(SIGNAL_ARRAY_SIZE)
122 Цикл — for (uint BatchedSignalId = 0; BatchedSignalId < SIGNAL_ARRAY_SIZE; BatchedSignalId++)
124   Записывает в OutSamples.Array[BatchedSignalId] значение LerpSignal(Samples0.Array[BatchedSignalId], Samples1.Array[BatchedSignalId], Interp[BatchedSignalId])
126 Возвращает OutSamples
```

<a id="sym-928234"></a>

## NormalizeToOneSampleArray

Shaders/Private/ScreenSpaceDenoise/SSDSignalArray.ush, строка 129 · function

```
FSSDSignalArray NormalizeToOneSampleArray(FSSDSignalArray Samples)
```

AST с фрагментами · строки 129–138

```
131 Объявляет — FSSDSignalArray OutSamples;
132 Вызывает UNROLL_N(SIGNAL_ARRAY_SIZE)
133 Цикл — for (uint BatchedSignalId = 0; BatchedSignalId < SIGNAL_ARRAY_SIZE; BatchedSignalId++)
135   Записывает в OutSamples.Array[BatchedSignalId] значение NormalizeToOneSample(Samples.Array[BatchedSignalId])
137 Возвращает OutSamples
```

<a id="sym-928235"></a>

## WaveBroadcastSignalArray

Shaders/Private/ScreenSpaceDenoise/SSDSignalArray.ush, строка 140 · function

```
FSSDSignalArray WaveBroadcastSignalArray(const FWaveBroadcastSettings BroadcastSettings,FSSDSignalArray Samples)
```

AST с фрагментами · строки 140–149

```
142 Объявляет — FSSDSignalArray OutSamples;
143 Вызывает UNROLL_N(SIGNAL_ARRAY_SIZE)
144 Цикл — for (uint BatchedSignalId = 0; BatchedSignalId < SIGNAL_ARRAY_SIZE; BatchedSignalId++)
146   Записывает в OutSamples.Array[BatchedSignalId] значение WaveBroadcastSignal(BroadcastSettings, Samples.Array[BatchedSignalId])
148 Возвращает OutSamples
```

<a id="sym-928236"></a>

## WaveBroadcastSignalFrequenciesArray

Shaders/Private/ScreenSpaceDenoise/SSDSignalArray.ush, строка 151 · function

```
FSSDSignalFrequencyArray WaveBroadcastSignalFrequenciesArray(const FWaveBroadcastSettings BroadcastSettings,FSSDSignalFrequencyArray Frequencies)
```

AST с фрагментами · строки 151–160

```
153 Объявляет — FSSDSignalFrequencyArray OutFrequencies;
154 Вызывает UNROLL_N(SIGNAL_ARRAY_SIZE)
155 Цикл — for (uint BatchedSignalId = 0; BatchedSignalId < SIGNAL_ARRAY_SIZE; BatchedSignalId++)
157   Записывает в OutFrequencies.Array[BatchedSignalId] значение WaveBroadcastSignalFrequency(BroadcastSettings, Frequencies.Array[BatchedSignalId])
159 Возвращает OutFrequencies
```

<a id="sym-928237"></a>

## ClampColorForEncoding

Shaders/Private/ScreenSpaceDenoise/SSDSignalBufferEncoding.ush, строка 60 · function

```
float3 ClampColorForEncoding(float3 Color)
```

AST · строки 60–66

```
62 Ветка препроцессора — #if CONFIG_ENCODING_CLAMP_COLOR
63   Записывает в Color значение min(Color, MaxHalfFloat)
65 Возвращает Color
```

<a id="sym-928238"></a>

## ClampColorForEncoding

Shaders/Private/ScreenSpaceDenoise/SSDSignalBufferEncoding.ush, строка 68 · function

```
float4 ClampColorForEncoding(float4 Color)
```

AST · строки 68–71

```
70 Возвращает float4(ClampColorForEncoding(Color.rgb), Color.a)
```

<a id="sym-928239"></a>

## DecodeMultiplexedSignalsFromFloat4

Shaders/Private/ScreenSpaceDenoise/SSDSignalBufferEncoding.ush, строка 82 · function

```
void DecodeMultiplexedSignalsFromFloat4(const uint SignalBufferLayout,const uint MultiplexedSampleId,const bool bNormalizeSample,float4 RawSample[MAX_MULTIPLEXED_TEXTURES],out FSSDSignalArray OutSamples,out FSSDSignalFrequencyArray OutSampleFrequencies)
```

AST с фрагментами · строки 82–431

```
90 Записывает в OutSamples значение CreateSignalArrayFromScalarValue(0.0)
91 Записывает в OutSampleFrequencies значение CreateInvalidSignalFrequencyArray()
93 Если (0)
97 Ветка препроцессора — #if 1
98   Объявляет — else if (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_UNINITIALIZED)
101   Записывает в OutSamples значение CreateSignalArrayFromScalarValue(-INFINITE_FLOAT)
103   Объявляет — else if (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_PENUMBRA_INPUT_NSPP)
105   Вызывает UNROLL_N(MAX_SIGNAL_BATCH_SIZE)
106   Цикл — for (uint BatchSignalId = 0; BatchSignalId < MAX_SIGNAL_BATCH_SIZE; BatchSignalId++)
108     Объявляет — uint MultiplexId = BatchSignalId;
110     Записывает в OutSamples.Array[MultiplexId].SampleCount значение (RawSample[MultiplexId].g == DENOISER_INVALID_HIT_DISTANCE ? 0.0 : 1.0)
111     Записывает в OutSamples.Array[MultiplexId].MissCount значение OutSamples.Array[MultiplexId].SampleCount * RawSample[MultiplexId].r
112     Записывает в OutSamples.Array[MultiplexId].TransmissionDistance значение OutSamples.Array[MultiplexId].SampleCount * RawSample[MultiplexId].a
114     Записывает в OutSampleFrequencies.Array[MultiplexId].ClosestHitDistance значение RawSample[MultiplexId].g
116     Объявляет — FLATTEN if (OutSamples.Array[MultiplexId].SampleCount == 0)
119     Записывает в OutSampleFrequencies.Array[MultiplexId].ClosestHitDistance значение DENOISER_INVALID_HIT_DISTANCE
121     Объявляет — else if (OutSamples.Array[MultiplexId].MissCount > 0.999)
123     Записывает в OutSampleFrequencies.Array[MultiplexId].ClosestHitDistance значение DENOISER_MISS_HIT_DISTANCE
127   Объявляет — else if (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_PENUMBRA_HISTORY)
129   Вызывает UNROLL_N(MAX_SIGNAL_BATCH_SIZE)
130   Цикл — for (uint MultiplexId = 0; MultiplexId < MAX_SIGNAL_BATCH_SIZE; MultiplexId++)
132     Объявляет — float4 Channels = RawSample[MultiplexId].xyzw;
134     Объявляет — float SampleCount = bNormalizeSample ? (Channels.g > 0 ? 1 : 0) : (Channels.g);
136     Записывает в OutSamples.Array[MultiplexId].MissCount значение Channels.r * SampleCount
137     Записывает в OutSamples.Array[MultiplexId].SampleCount значение SampleCount
138     Записывает в OutSamples.Array[MultiplexId].TransmissionDistance значение Channels.a * SampleCount
140     Записывает в OutSampleFrequencies.Array[MultiplexId].WorldBluringRadius значение Channels.b
144 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR_ARRAY >= 2 && SIGNAL_ARRAY_SIZE >= 2
145   Объявляет — else if (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_POLYCHROMATIC_PENUMBRA_HARMONIC_INPUT)
148   Объявляет — float Weight = RawSample[0].a;
150   Если (bNormalizeSample)
152     Записывает в Weight значение Weight > 0.0 ? 1.0 : 0.0
157   Объявляет — const uint MultiplexId = 0;
159   Записывает в OutSamples.Array[MultiplexId].SampleCount значение Weight
160   Записывает в OutSamples.Array[MultiplexId].ColorArray[0] значение RawSample[0].rgb * Weight
161   Записывает в OutSamples.Array[MultiplexId].ColorArray[1] значение RawSample[1].rgb * Weight
166   Объявляет — const uint MultiplexId = 1;
168   Записывает в OutSamples.Array[MultiplexId].SampleCount значение Weight
169   Записывает в OutSamples.Array[MultiplexId].ColorArray[0] значение RawSample[2].rgb * Weight
170   Записывает в OutSamples.Array[MultiplexId].ColorArray[1] значение RawSample[3].rgb * Weight
173   Объявляет — else if (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_POLYCHROMATIC_PENUMBRA_HARMONIC_RECONSTRUCTION)
177   Объявляет — const uint MultiplexId = 0;
179   Объявляет — float Weight = RawSample[0].a;
180   Если (bNormalizeSample)
182     Записывает в Weight значение Weight > 0.0 ? 1.0 : 0.0
185   Записывает в OutSamples.Array[MultiplexId].SampleCount значение Weight
186   Записывает в OutSamples.Array[MultiplexId].ColorArray[0] значение RawSample[0].rgb * Weight
187   Записывает в OutSamples.Array[MultiplexId].ColorArray[1] значение RawSample[1].rgb * Weight
192   Объявляет — const uint MultiplexId = 1;
194   Объявляет — float Weight = RawSample[2].a;
195   Если (bNormalizeSample)
197     Записывает в Weight значение Weight > 0.0 ? 1.0 : 0.0
200   Записывает в OutSamples.Array[MultiplexId].SampleCount значение Weight
201   Записывает в OutSamples.Array[MultiplexId].ColorArray[0] значение RawSample[2].rgb * Weight
202   Записывает в OutSamples.Array[MultiplexId].ColorArray[1] значение RawSample[3].rgb * Weight
206 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR
207   Объявляет — else if (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_POLYCHROMATIC_PENUMBRA_HISTORY)
211   Объявляет — const uint MultiplexId = 0;
213   Объявляет — float Weight = RawSample[0].a;
215   Если (bNormalizeSample)
217     Записывает в Weight значение Weight > 0 ? 1 : 0
220   Записывает в OutSamples.Array[MultiplexId].SampleCount значение Weight
221   Записывает в OutSamples.Array[MultiplexId].SceneColor.rgb значение RawSample[0].rgb * Weight
224   Ветка препроцессора — #if SIGNAL_ARRAY_SIZE >= 2
227     Объявляет — const uint MultiplexId = 1;
229     Объявляет — float Weight = RawSample[1].a;
231     Если (bNormalizeSample)
233       Записывает в Weight значение Weight > 0 ? 1 : 0
236     Записывает в OutSamples.Array[MultiplexId].SampleCount значение Weight
237     Записывает в OutSamples.Array[MultiplexId].SceneColor.rgb значение RawSample[1].rgb * Weight
242 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR
243   Объявляет — else if (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_REFLECTIONS_INPUT)
245   Записывает в OutSamples.Array[0].SampleCount значение RawSample[1].r == DENOISER_INVALID_CONFUSION_FACTOR ? 0 : 1
246   Записывает в OutSamples.Array[0].MissCount значение RawSample[1].r == DENOISER_INVALID_CONFUSION_FACTOR ? 0 : (1 - RawSample[0].a)
247   Записывает в OutSamples.Array[0].SceneColor значение RawSample[0]
250   Записывает в OutSampleFrequencies.Array[0].ConfusionFactor значение RawSample[1].r
252   Объявляет — else if (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_REFLECTIONS_HISTORY)
254   Если (bNormalizeSample)
256     Записывает в OutSamples.Array[0].SampleCount значение RawSample[1].r > 0 ? 1 : 0
258   Иначе
260     Записывает в OutSamples.Array[0].SampleCount значение RawSample[1].r
263   Записывает в OutSamples.Array[0].MissCount значение OutSamples.Array[0].SampleCount * (1 - RawSample[0].a)
264   Записывает в OutSamples.Array[0].SceneColor значение OutSamples.Array[0].SampleCount * RawSample[0]
266   Записывает в OutSampleFrequencies.Array[0].ConfusionFactor значение RawSample[1].g
269 Ветка препроцессора — #if 1
270   Объявляет — else if (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_AO_INPUT)
272   Записывает в OutSamples.Array[0].SampleCount значение RawSample[1].r < 0 ? 0 : 1
273   Записывает в OutSamples.Array[0].MissCount значение OutSamples.Array[0].SampleCount * RawSample[0].r
275   Записывает в OutSampleFrequencies.Array[0].WorldBluringRadius значение RawSample[1].r
277   Объявляет — else if (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_AO_REJECTION)
279   Если (bNormalizeSample)
281     Записывает в OutSamples.Array[0].SampleCount значение RawSample[0].g > 0 ? 1 : 0
282     Записывает в OutSamples.Array[0].MissCount значение RawSample[0].g > 0 ? RawSample[0].r : 0
284     Ветка препроцессора — #if SIGNAL_ARRAY_SIZE >= 2
285       Записывает в OutSamples.Array[1].SampleCount значение RawSample[0].a > 0 ? 1 : 0
286       Записывает в OutSamples.Array[1].MissCount значение RawSample[0].a > 0 ? RawSample[0].b : 0
289   Иначе
291     Записывает в OutSamples.Array[0].SampleCount значение RawSample[0].g
292     Записывает в OutSamples.Array[0].MissCount значение RawSample[0].g * RawSample[0].r
294     Ветка препроцессора — #if SIGNAL_ARRAY_SIZE >= 2
295       Записывает в OutSamples.Array[1].SampleCount значение RawSample[0].a
296       Записывает в OutSamples.Array[1].MissCount значение RawSample[0].a * RawSample[0].b
300   Объявляет — else if (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_AO_HISTORY)
302   Если (bNormalizeSample)
304     Записывает в OutSamples.Array[0].SampleCount значение RawSample[0].g > 0 ? 1 : 0
305     Записывает в OutSamples.Array[0].MissCount значение RawSample[0].g > 0 ? RawSample[0].r : 0
307   Иначе
309     Записывает в OutSamples.Array[0].SampleCount значение RawSample[0].g
310     Записывает в OutSamples.Array[0].MissCount значение RawSample[0].g * RawSample[0].r
313   Записывает в OutSampleFrequencies.Array[0].WorldBluringRadius значение RawSample[0].b
316 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR
317   Объявляет — else if (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_DIFFUSE_INDIRECT_AND_AO_INPUT_NSPP)
319   Записывает в OutSamples.Array[0].SampleCount значение RawSample[1].g
320   Записывает в OutSamples.Array[0].MissCount значение OutSamples.Array[0].SampleCount * (1 - RawSample[0].a)
321   Записывает в OutSamples.Array[0].SceneColor значение OutSamples.Array[0].SampleCount * RawSample[0]
323   Записывает в OutSampleFrequencies.Array[0].ClosestHitDistance значение ((RawSample[1].r == -1.0) ? 1.0e20 : RawSample[1].r)
325   Объявляет — else if (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_DIFFUSE_INDIRECT_AND_AO_RECONSTRUCTION)
327   Если (bNormalizeSample)
329     Записывает в OutSamples.Array[0].SampleCount значение RawSample[1].r > 0 ? 1 : 0
331   Иначе
333     Записывает в OutSamples.Array[0].SampleCount значение RawSample[1].r
336   Записывает в OutSamples.Array[0].MissCount значение OutSamples.Array[0].SampleCount * (1 - RawSample[0].a)
337   Записывает в OutSamples.Array[0].SceneColor значение OutSamples.Array[0].SampleCount * RawSample[0]
339   Объявляет — else if (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_DIFFUSE_INDIRECT_AND_AO_HISTORY)
341   Если (bNormalizeSample)
343     Записывает в OutSamples.Array[0].SampleCount значение RawSample[1].r > 0 ? 1 : 0
345   Иначе
347     Записывает в OutSamples.Array[0].SampleCount значение RawSample[1].r
350   Записывает в OutSamples.Array[0].MissCount значение OutSamples.Array[0].SampleCount * (1 - RawSample[0].a)
351   Записывает в OutSamples.Array[0].SceneColor значение OutSamples.Array[0].SampleCount * RawSample[0]
354   Ветка препроцессора — #if SIGNAL_ARRAY_SIZE >= 3
355     Записывает в OutSamples.Array[1].SampleCount значение OutSamples.Array[0].SampleCount
356     Записывает в OutSamples.Array[1].SceneColor.x значение OutSamples.Array[1].SampleCount * RawSample[1].g
357     Записывает в OutSamples.Array[2].SampleCount значение OutSamples.Array[0].SampleCount
358     Записывает в OutSamples.Array[2].SceneColor.x значение OutSamples.Array[2].SampleCount * RawSample[1].b
361   Объявляет — else if (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_SSGI_INPUT)
363   Записывает в OutSamples.Array[0].SampleCount значение RawSample[0].a
364   Записывает в OutSamples.Array[0].MissCount значение OutSamples.Array[0].SampleCount * RawSample[1].r
365   Записывает в OutSamples.Array[0].SceneColor.rgb значение OutSamples.Array[0].SampleCount * RawSample[0].rgb
367   Объявляет — else if (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_SSGI_HISTORY_R11G11B10)
369   Если (bNormalizeSample)
371     Записывает в OutSamples.Array[0].SampleCount значение RawSample[1].g > 0.0 ? 1.0 : 0.0
373   Иначе
375     Записывает в OutSamples.Array[0].SampleCount значение RawSample[1].g * 64.0
377   Записывает в OutSamples.Array[0].MissCount значение OutSamples.Array[0].SampleCount * RawSample[1].r
378   Записывает в OutSamples.Array[0].SceneColor.rgb значение OutSamples.Array[0].SampleCount * RawSample[0].rgb
381 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR_ARRAY >= 2
382   Объявляет — else if (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_DIFFUSE_PROBE_HIERARCHY_INPUT)
384   Записывает в OutSamples.Array[0].SampleCount значение 1
385   Записывает в OutSamples.Array[0].ColorArray[0].rgb значение OutSamples.Array[0].SampleCount * RawSample[0].rgb
386   Записывает в OutSamples.Array[0].ColorArray[1].rgb значение OutSamples.Array[0].SampleCount * RawSample[1].rgb
388   Объявляет — else if (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_DIFFUSE_PROBE_HIERARCHY_HISTORY)
391   Если (bNormalizeSample)
393     Записывает в OutSamples.Array[0].SampleCount значение RawSample[2].r > 0.0 ? 1.0 : 0.0
395   Иначе
397     Записывает в OutSamples.Array[0].SampleCount значение RawSample[2].r * TARGETED_SAMPLE_COUNT
399   Записывает в OutSamples.Array[0].ColorArray[0].rgb значение OutSamples.Array[0].SampleCount * RawSample[0].rgb
400   Записывает в OutSamples.Array[0].ColorArray[1].rgb значение OutSamples.Array[0].SampleCount * RawSample[1].rgb
403 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR_SH
404   Объявляет — else if (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_LUMEN_DIFFUSE_INPUT)
406   Вызывает DecodeLumenDiffuseLighting(RawSample[0], RawSample[1], /* out */ OutSamples.Array[0].ColorSH)
408   Объявляет — float SampleCount = 1.0;
410   Записывает в OutSamples.Array[0] значение MulSignal(OutSamples.Array[0], SampleCount)
411   Записывает в OutSamples.Array[0].SampleCount значение SampleCount
413   Объявляет — else if (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_LUMEN_DIFFUSE_HISTORY)
415   Вызывает DecodeLumenDiffuseLighting(RawSample[0], RawSample[1], /* out */ OutSamples.Array[0].ColorSH)
417   Объявляет — float SampleCount = RawSample[0].a;
418   Если (bNormalizeSample)
420     Записывает в SampleCount значение SampleCount > 0 ? 1 : 0
422   Иначе
424     Записывает в SampleCount значение RawSample[0].a
427   Записывает в OutSamples.Array[0] значение MulSignal(OutSamples.Array[0], SampleCount)
428   Записывает в OutSamples.Array[0].SampleCount значение SampleCount
```

<a id="sym-928240"></a>

## DecodeMultiplexedSignalsFromUint2

Shaders/Private/ScreenSpaceDenoise/SSDSignalBufferEncoding.ush, строка 433 · function

```
void DecodeMultiplexedSignalsFromUint2(const uint SignalBufferLayout,const uint MultiplexedSampleId,const bool bNormalizeSample,uint2 RawSample[MAX_MULTIPLEXED_TEXTURES],out FSSDSignalArray OutSamples,out FSSDSignalFrequencyArray OutSampleFrequencies)
```

AST с фрагментами · строки 433–472

```
441 Записывает в OutSamples значение CreateSignalArrayFromScalarValue(0.0)
442 Записывает в OutSampleFrequencies значение CreateInvalidSignalFrequencyArray()
444 Если (0)
448 Иначе
448   Если (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_PENUMBRA_INJESTION_NSPP)
450     Вызывает UNROLL_N(MAX_SIGNAL_BATCH_SIZE)
451     Цикл — for (uint BatchSignalId = 0; BatchSignalId < MAX_SIGNAL_BATCH_SIZE; BatchSignalId++)
453       Объявляет — uint MultiplexId = BatchSignalId;
454       Объявляет — uint EncodedData = MultiplexId % 2 ? RawSample[MultiplexId / 2].g : RawSample[MultiplexId / 2].r;
456       Объявляет — float MissCountRatio = (EncodedData & 0xFF) / 255.0;
457       Объявляет — float TransmissionDistanceRatio = ((EncodedData >> 8) & 0xFF) / 255.0;
458       Объявляет — float WorldBluringRadius = f16tof32(EncodedData >> 16);
459       Объявляет — float SampleCount = (WorldBluringRadius == -2.0 ? 0.0 : 1.0);
461       Объявляет — float MissCount = SampleCount * MissCountRatio;
462       Объявляет — float TransmissionDistance = TransmissionDistanceRatio;
465       Записывает в OutSamples.Array[MultiplexId].SampleCount значение SampleCount
466       Записывает в OutSamples.Array[MultiplexId].MissCount значение MissCount
467       Записывает в OutSamples.Array[MultiplexId].TransmissionDistance значение TransmissionDistance
469       Записывает в OutSampleFrequencies.Array[MultiplexId].WorldBluringRadius значение WorldBluringRadius
```

<a id="sym-928241"></a>

## DecodeMultiplexedSignals

Shaders/Private/ScreenSpaceDenoise/SSDSignalBufferEncoding.ush, строка 475 · function

```
void DecodeMultiplexedSignals(const uint SignalBufferLayout,const uint MultiplexedSampleId,const bool bNormalizeSample,FSSDCompressedMultiplexedSample CompressedSample,out FSSDSignalArray OutSamples,out FSSDSignalFrequencyArray OutSampleFrequencies)
```

Передаёт управление DecodeMultiplexedSignalsFromFloat4 с аргументами  SignalBufferLayout, MultiplexedSampleId, bNormalizeSample, CompressedSample.VGPRArray, /* out */ OutSamples, /* out */ OutSampleFrequencies. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 475–491

```
484 Вызывает DecodeMultiplexedSignalsFromFloat4( SignalBufferLayout, MultiplexedSampleId, bNormalizeSample, CompressedSample.VGPRArray, /* out */ OutSamples, /* out */ OutSampleFrequencies)
```

<a id="sym-928242"></a>

## EncodeMultiplexedSignals

Shaders/Private/ScreenSpaceDenoise/SSDSignalBufferEncoding.ush, строка 506 · function

```
void EncodeMultiplexedSignals(const uint SignalBufferLayout,const uint MultiplexCount,FSSDSignalSample Sample[SIGNAL_ARRAY_SIZE],FSSDSignalFrequency SampleFrequency[SIGNAL_ARRAY_SIZE],out FSSDOutputRawSample OutRawSample[MAX_MULTIPLEXED_TEXTURES],out uint OutBufferCount)
```

Границы Ctags с фрагментами · строки 506–694

```
515 Вызывает UNROLL_N(MAX_MULTIPLEXED_TEXTURES)
516 Цикл — for (uint i = 0; i < MAX_MULTIPLEXED_TEXTURES; i++)
517   Записывает в OutRawSample[i] значение 0
520 Записывает в OutBufferCount значение 1
522 Если (0)
526 Ветка препроцессора — #if 1
527   Объявляет — else if (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_PENUMBRA_HISTORY)
529   Объявляет — UNROLL for (uint MultiplexId = 0;
530   Операция — MultiplexId < MultiplexCount
530   Фрагмент с неоднозначным синтаксисом — MultiplexId++)
532   Объявляет — float NormalizationFactor = SafeRcp(Sample[MultiplexId].SampleCount);
534   Объявляет — float NormalizedTransmissionDistance = Sample[MultiplexId].TransmissionDistance * NormalizationFactor;
536   Записывает в OutRawSample[MultiplexId] значение float4( Sample[MultiplexId].MissCount * NormalizationFactor, Sample[MultiplexId].SampleCount, SampleFrequency[MultiplexId].WorldBluringRadius, NormalizedTransmissionDistance)
542   Записывает в OutBufferCount значение MultiplexCount
545 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR_ARRAY >= 2 && SIGNAL_ARRAY_SIZE >= 2
546   Объявляет — else if (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_POLYCHROMATIC_PENUMBRA_HARMONIC_RECONSTRUCTION)
550   Объявляет — const uint MultiplexId = 0;
552   Объявляет — float NormalizationFactor = SafeRcp(Sample[MultiplexId].SampleCount);
554   Записывает в OutRawSample[0].rgb значение Sample[MultiplexId].ColorArray[0] * NormalizationFactor
555   Записывает в OutRawSample[0].a значение Sample[MultiplexId].SampleCount
556   Записывает в OutRawSample[1].rgb значение Sample[MultiplexId].ColorArray[1] * NormalizationFactor
561   Объявляет — const uint MultiplexId = 1;
563   Объявляет — float NormalizationFactor = SafeRcp(Sample[1].SampleCount);
565   Записывает в OutRawSample[2].rgb значение Sample[MultiplexId].ColorArray[0] * NormalizationFactor
566   Записывает в OutRawSample[2].a значение Sample[MultiplexId].SampleCount
567   Записывает в OutRawSample[3].rgb значение Sample[MultiplexId].ColorArray[1] * NormalizationFactor
570   Записывает в OutBufferCount значение 4
573 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR
574   Объявляет — else if (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_POLYCHROMATIC_PENUMBRA_HISTORY)
578   Объявляет — const uint MultiplexId = 0;
580   Объявляет — float NormalizationFactor = SafeRcp(Sample[MultiplexId].SampleCount);
582   Записывает в OutRawSample[0].rgb значение ClampColorForEncoding(Sample[MultiplexId].SceneColor.rgb * NormalizationFactor)
583   Записывает в OutRawSample[0].a значение Sample[MultiplexId].SampleCount
587   Ветка препроцессора — #if SIGNAL_ARRAY_SIZE >= 2
589     Объявляет — const uint MultiplexId = 1;
591     Объявляет — float NormalizationFactor = SafeRcp(Sample[MultiplexId].SampleCount);
593     Записывает в OutRawSample[1].rgb значение ClampColorForEncoding(Sample[MultiplexId].SceneColor.rgb * NormalizationFactor)
594     Записывает в OutRawSample[1].a значение Sample[MultiplexId].SampleCount
598   Записывает в OutBufferCount значение 2
601 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR
602   Объявляет — else if (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_REFLECTIONS_HISTORY)
604   Объявляет — float NormalizationFactor = SafeRcp(Sample[0].SampleCount);
607   Записывает в OutRawSample[0] значение ClampColorForEncoding(Sample[0].SceneColor * NormalizationFactor)
608   Записывает в OutRawSample[1].r значение Sample[0].SampleCount
609   Записывает в OutRawSample[1].g значение SampleFrequency[0].ConfusionFactor
610   Записывает в OutBufferCount значение 2
613 Ветка препроцессора — #if 1
614   Объявляет — else if (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_AO_REJECTION)
617   Записывает в OutRawSample[0].r значение Sample[0].SampleCount > 0 ? Sample[0].MissCount / Sample[0].SampleCount : 1.0
618   Записывает в OutRawSample[0].g значение Sample[0].SampleCount
620   Ветка препроцессора — #if SIGNAL_ARRAY_SIZE >= 2
621     Если (MultiplexCount == 2)
623       Записывает в OutRawSample[0].b значение Sample[1].SampleCount > 0 ? Sample[1].MissCount / Sample[1].SampleCount : 1.0
624       Записывает в OutRawSample[0].a значение Sample[1].SampleCount
628   Объявляет — else if (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_AO_HISTORY)
631   Записывает в OutRawSample[0].r значение Sample[0].SampleCount > 0 ? Sample[0].MissCount / Sample[0].SampleCount : 1.0
632   Записывает в OutRawSample[0].g значение Sample[0].SampleCount
633   Записывает в OutRawSample[0].b значение SampleFrequency[0].WorldBluringRadius
636 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR
637   Объявляет — else if (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_DIFFUSE_INDIRECT_AND_AO_RECONSTRUCTION)
639   Объявляет — float NormalizationFactor = SafeRcp(Sample[0].SampleCount);
641   Записывает в OutRawSample[0] значение ClampColorForEncoding(Sample[0].SceneColor * NormalizationFactor)
642   Записывает в OutRawSample[1].r значение Sample[0].SampleCount
643   Записывает в OutBufferCount значение 2
645   Объявляет — else if (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_DIFFUSE_INDIRECT_AND_AO_HISTORY)
647   Объявляет — float NormalizationFactor = SafeRcp(Sample[0].SampleCount);
649   Записывает в OutRawSample[0] значение ClampColorForEncoding(Sample[0].SceneColor * NormalizationFactor)
650   Записывает в OutRawSample[1].r значение Sample[0].SampleCount
651   Записывает в OutBufferCount значение 2
654   Ветка препроцессора — #if SIGNAL_ARRAY_SIZE >= 3
655     Если (MultiplexCount == 3)
657       Записывает в OutRawSample[1].g значение Sample[1].SceneColor.x * NormalizationFactor
658       Записывает в OutRawSample[1].b значение Sample[2].SceneColor.x * NormalizationFactor
662   Объявляет — else if (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_SSGI_HISTORY_R11G11B10)
664   Объявляет — float NormalizationFactor = SafeRcp(Sample[0].SampleCount);
666   Записывает в OutRawSample[0].rgb значение ClampColorForEncoding(Sample[0].SceneColor * NormalizationFactor).rgb
667   Записывает в OutRawSample[1].g значение saturate(Sample[0].SampleCount * rcp(64.0))
668   Записывает в OutRawSample[1].r значение Sample[0].MissCount * NormalizationFactor
669   Записывает в OutBufferCount значение 2
672 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR_ARRAY >= 2
673   Объявляет — else if (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_DIFFUSE_PROBE_HIERARCHY_HISTORY)
675   Объявляет — float NormalizationFactor = SafeRcp(Sample[0].SampleCount);
676   Записывает в OutRawSample[0].rgb значение ClampColorForEncoding(Sample[0].ColorArray[0] * NormalizationFactor)
677   Записывает в OutRawSample[1].rgb значение ClampColorForEncoding(Sample[0].ColorArray[1] * NormalizationFactor)
678   Записывает в OutRawSample[2].r значение saturate(Sample[0].SampleCount * rcp(TARGETED_SAMPLE_COUNT))
680   Записывает в OutBufferCount значение 3
683 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR_SH
684   Объявляет — else if (SignalBufferLayout == SIGNAL_BUFFER_LAYOUT_LUMEN_DIFFUSE_HISTORY)
686   Объявляет — FSSDSignalSample NormalizedSample = NormalizeToOneSample(Sample[0]);
689   Вызывает EncodeLumenDiffuseLighting(NormalizedSample.ColorSH, /* out */ OutRawSample[0], /* out */ OutRawSample[1])
690   Записывает в OutRawSample[0].a значение Sample[0].SampleCount
691   Записывает в OutBufferCount значение 2
```

<a id="sym-928243"></a>

## SampleCompressedMultiplexedSignals

Shaders/Private/ScreenSpaceDenoise/SSDSignalBufferEncoding.ush, строка 762 · function

```
FSSDCompressedMultiplexedSample SampleCompressedMultiplexedSignals(FSSDTexture2D SignalBuffer0,FSSDTexture2D SignalBuffer1,FSSDTexture2D SignalBuffer2,FSSDTexture2D SignalBuffer3,SamplerState Sampler,float2 UV,uint2 PixelCoord)
```

AST с фрагментами · строки 762–794

```
766 Объявляет — FSSDCompressedMultiplexedSample CompressedSample;
770 Операция — ISOLATE { #if CONFIG_SIGNAL_INPUT_TEXTURE_TYPE == SIGNAL_TEXTURE_TYPE_FLOAT4 { CompressedSample.VGPRArray[0] = SignalBuffer0.SampleLevel(Sampler, UV, 0.0); CompressedSample.VGPRArray[1] = SignalBuffer1.SampleLevel(Sampler, UV, 0.0); CompressedSample.VGPRArray[2] = SignalBuffer2.SampleLevel(Sampler, UV, 0.0); CompressedSample.VGPRArray[3] = SignalBuffer3.SampleLevel(Sampler, UV, 0.0); } #elif CONFIG_SIGNAL_INPUT_TEXTURE_TYPE >= SIGNAL_TEXTURE_TYPE_UINT1 && CONFIG_SIGNAL_INPUT_TEXTURE_TYPE <= SIGNAL_TEXTURE_TYPE_UINT4 { // TODO(Denoiser): Exposed the int3 instead as function parameter. int3 Coord = int3(PixelCoord, 0); CompressedSample.VGPRArray[0] = SignalBuffer0.Load(Coord); CompressedSample.VGPRArray[1] = SignalBuffer1.Load(Coord); CompressedSample.VGPRArray[2] = SignalBuffer2.Load(Coord); CompressedSample.VGPRArray[3] = SignalBuffer3.Load(Coord); } #else #error Unimplemented. #endif }
793 Возвращает CompressedSample
```

<a id="sym-928244"></a>

## SampleMultiplexedSignals

Shaders/Private/ScreenSpaceDenoise/SSDSignalBufferEncoding.ush, строка 798 · function

```
void SampleMultiplexedSignals(FSSDTexture2D SignalBuffer0,FSSDTexture2D SignalBuffer1,FSSDTexture2D SignalBuffer2,FSSDTexture2D SignalBuffer3,SamplerState Sampler,const uint SignalBufferLayout,const uint MultiplexedSampleId,const bool bNormalizeSample,float2 UV,out FSSDSignalArray OutMultiplexedSamples,out FSSDSignalFrequencyArray OutMultiplexedFrequencies)
```

AST · строки 798–817

```
807 Объявляет — uint2 PixelCoord = BufferUVToBufferPixelCoord(UV);
809 Объявляет — FSSDCompressedMultiplexedSample CompressedSample = SampleCompressedMultiplexedSignals( SignalBuffer0, SignalBuffer1, SignalBuffer2, SignalBuffer3, Sampler, UV, PixelCoord);
813 Вызывает DecodeMultiplexedSignals( SignalBufferLayout, MultiplexedSampleId, bNormalizeSample, CompressedSample, /* out */ OutMultiplexedSamples, /* out */ OutMultiplexedFrequencies)
```

<a id="sym-928245"></a>

## OutputMultiplexedSignal

Shaders/Private/ScreenSpaceDenoise/SSDSignalBufferEncoding.ush, строка 821 · function

```
void OutputMultiplexedSignal(FSSDRWTexture2D OutputSignalBuffer0,FSSDRWTexture2D OutputSignalBuffer1,FSSDRWTexture2D OutputSignalBuffer2,FSSDRWTexture2D OutputSignalBuffer3,const uint SignalBufferLayout,const uint MultiplexCount,const uint2 PixelPosition,FSSDSignalArray MultiplexedSamples,FSSDSignalFrequencyArray MultiplexedFrequencies)
```

AST · строки 821–849

```
832 Объявляет — FSSDOutputRawSample RawSample[MAX_MULTIPLEXED_TEXTURES];
833 Объявляет — uint BufferCount;
834 Вызывает EncodeMultiplexedSignals( SignalBufferLayout, MultiplexCount, MultiplexedSamples.Array, MultiplexedFrequencies.Array, /* out */ RawSample, /* out */ BufferCount)
841 Если (BufferCount >= 1)
842   Записывает в OutputSignalBuffer0[PixelPosition] значение RawSample[0]
843 Если (BufferCount >= 2)
844   Записывает в OutputSignalBuffer1[PixelPosition] значение RawSample[1]
845 Если (BufferCount >= 3)
846   Записывает в OutputSignalBuffer2[PixelPosition] значение RawSample[2]
847 Если (BufferCount >= 4)
848   Записывает в OutputSignalBuffer3[PixelPosition] значение RawSample[3]
```

<a id="sym-928246"></a>

## CompressSignalSample

Shaders/Private/ScreenSpaceDenoise/SSDSignalCompression.ush, строка 26 · function

```
void CompressSignalSample(in FSSDSignalSample Sample,uint CompressionLayout,out FSSDCompressedSignalSample OutCompressedSample)
```

AST с фрагментами · строки 26–54

```
28 Вызывает UNROLL_N(MAX_SIGNAL_COMPRESSED_VGPRS)
29 Цикл — for (uint i = 0; i < MAX_SIGNAL_COMPRESSED_VGPRS; i++)
31   Записывает в OutCompressedSample.VGPR[i] значение 0
34 Если (CompressionLayout == SIGNAL_COMPRESSION_DISABLED || DEBUG_DISABLE_SIGNAL_COMPRESSION)
38 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR_SH
39   Объявляет — else if (CompressionLayout == SIGNAL_COMPRESSION_DIFFUSE_INDIRECT_HARMONIC)
41   Записывает в OutCompressedSample.VGPR[0] значение Compress2Floats(float2(Sample.SampleCount, Sample.MissCount))
42   Ветка препроцессора — #if SPHERICAL_HARMONIC_ORDER == 2
43     Записывает в OutCompressedSample.VGPR[1] значение Compress2Floats(Sample.ColorSH.R.V.xy)
44     Записывает в OutCompressedSample.VGPR[2] значение Compress2Floats(Sample.ColorSH.R.V.zw)
45     Записывает в OutCompressedSample.VGPR[3] значение Compress2Floats(Sample.ColorSH.G.V.xy)
46     Записывает в OutCompressedSample.VGPR[4] значение Compress2Floats(Sample.ColorSH.G.V.zw)
47     Записывает в OutCompressedSample.VGPR[5] значение Compress2Floats(Sample.ColorSH.B.V.xy)
48     Записывает в OutCompressedSample.VGPR[6] значение Compress2Floats(Sample.ColorSH.B.V.zw)
49     Ветка препроцессора — #else
50       Операция — #error Unimplemented.
```

<a id="sym-928247"></a>

## UncompressSignalSample

Shaders/Private/ScreenSpaceDenoise/SSDSignalCompression.ush, строка 57 · function

```
void UncompressSignalSample(in FSSDCompressedSignalSample CompressedSample,uint CompressionLayout,inout FSSDSignalSample OutSample)
```

AST с фрагментами · строки 57–80

```
59 Если (CompressionLayout == SIGNAL_COMPRESSION_DISABLED || DEBUG_DISABLE_SIGNAL_COMPRESSION)
63 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR_SH
64   Объявляет — else if (CompressionLayout == SIGNAL_COMPRESSION_DIFFUSE_INDIRECT_HARMONIC)
66   Записывает в OutSample.SampleCount значение Uncompress2Floats(CompressedSample.VGPR[0]).x
67   Записывает в OutSample.MissCount значение Uncompress2Floats(CompressedSample.VGPR[0]).y
68   Ветка препроцессора — #if SPHERICAL_HARMONIC_ORDER == 2
69     Записывает в OutSample.ColorSH.R.V.xy значение Uncompress2Floats(CompressedSample.VGPR[1])
70     Записывает в OutSample.ColorSH.R.V.zw значение Uncompress2Floats(CompressedSample.VGPR[2])
71     Записывает в OutSample.ColorSH.G.V.xy значение Uncompress2Floats(CompressedSample.VGPR[3])
72     Записывает в OutSample.ColorSH.G.V.zw значение Uncompress2Floats(CompressedSample.VGPR[4])
73     Записывает в OutSample.ColorSH.B.V.xy значение Uncompress2Floats(CompressedSample.VGPR[5])
74     Записывает в OutSample.ColorSH.B.V.zw значение Uncompress2Floats(CompressedSample.VGPR[6])
75     Ветка препроцессора — #else
76       Операция — #error Unimplemented.
```

<a id="sym-928248"></a>

## CreateCompressedSignalSampleFromScalarValue

Shaders/Private/ScreenSpaceDenoise/SSDSignalCompression.ush, строка 82 · function

```
FSSDCompressedSignalSample CreateCompressedSignalSampleFromScalarValue(float Scalar,uint CompressionLayout)
```

AST · строки 82–89

```
84 Объявляет — FSSDSignalSample Sample = CreateSignalSampleFromScalarValue(Scalar);
86 Объявляет — FSSDCompressedSignalSample CompressedSample;
87 Вызывает CompressSignalSample(Sample, CompressionLayout, /* out */ CompressedSample)
88 Возвращает CompressedSample
```

<a id="sym-928249"></a>

## CreateSignalSampleFromScalarValue

Shaders/Private/ScreenSpaceDenoise/SSDSignalCore.ush, строка 86 · function

```
FSSDSignalSample CreateSignalSampleFromScalarValue(float Scalar)
```

AST с фрагментами · строки 86–118

```
88 Объявляет — FSSDSignalSample OutSample;
89 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR
90   Записывает в OutSample.SceneColor значение Scalar
92 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR_ARRAY
94   Вызывает UNROLL_N(COMPILE_SIGNAL_COLOR_ARRAY)
95   Цикл — for (uint ColorId = 0; ColorId < COMPILE_SIGNAL_COLOR_ARRAY; ColorId++)
96     Записывает в OutSample.ColorArray[ColorId] значение Scalar
99 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR_SH && SPHERICAL_HARMONIC_ORDER == 2
100   Записывает в OutSample.ColorSH.R.V значение Scalar
101   Записывает в OutSample.ColorSH.G.V значение Scalar
102   Записывает в OutSample.ColorSH.B.V значение Scalar
103   Ветка препроцессора — #elif COMPILE_SIGNAL_COLOR_SH && SPHERICAL_HARMONIC_ORDER == 3
104     Записывает в OutSample.ColorSH.R.V0 значение Scalar
105     Записывает в OutSample.ColorSH.R.V1 значение Scalar
106     Записывает в OutSample.ColorSH.R.V2 значение Scalar
107     Записывает в OutSample.ColorSH.G.V0 значение Scalar
108     Записывает в OutSample.ColorSH.G.V1 значение Scalar
109     Записывает в OutSample.ColorSH.G.V2 значение Scalar
110     Записывает в OutSample.ColorSH.B.V0 значение Scalar
111     Записывает в OutSample.ColorSH.B.V1 значение Scalar
112     Записывает в OutSample.ColorSH.B.V2 значение Scalar
114 Записывает в OutSample.SampleCount значение Scalar
115 Записывает в OutSample.MissCount значение Scalar
116 Записывает в OutSample.TransmissionDistance значение Scalar
117 Возвращает OutSample
```

<a id="sym-928250"></a>

## CreateInvalidSignalFrequency

Shaders/Private/ScreenSpaceDenoise/SSDSignalCore.ush, строка 120 · function

```
FSSDSignalFrequency CreateInvalidSignalFrequency()
```

AST · строки 120–127

```
122 Объявляет — FSSDSignalFrequency Frequency;
123 Записывает в Frequency.ClosestHitDistance значение DENOISER_INVALID_HIT_DISTANCE
124 Записывает в Frequency.WorldBluringRadius значение WORLD_RADIUS_INVALID
125 Записывает в Frequency.ConfusionFactor значение CONFUSION_FACTOR_INVALID
126 Возвращает Frequency
```

<a id="sym-928251"></a>

## CreateSignalSample

Shaders/Private/ScreenSpaceDenoise/SSDSignalCore.ush, строка 129 · function

```
FSSDSignalSample CreateSignalSample()
```

Возвращает результат CreateSignalSampleFromScalarValue с аргументами 0.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает CreateSignalSampleFromScalarValue(0.0)
```

<a id="sym-928252"></a>

## CreateSignalArrayFromScalarValue

Shaders/Private/ScreenSpaceDenoise/SSDSignalCore.ush, строка 134 · function

```
FSSDSignalArray CreateSignalArrayFromScalarValue(float Scalar)
```

AST с фрагментами · строки 134–143

```
136 Объявляет — FSSDSignalArray OutSamples;
137 Вызывает UNROLL_N(SIGNAL_ARRAY_SIZE)
138 Цикл — for (uint BatchedSignalId = 0; BatchedSignalId < SIGNAL_ARRAY_SIZE; BatchedSignalId++)
140   Записывает в OutSamples.Array[BatchedSignalId] значение CreateSignalSampleFromScalarValue(Scalar)
142 Возвращает OutSamples
```

<a id="sym-928253"></a>

## CreateInvalidSignalFrequencyArray

Shaders/Private/ScreenSpaceDenoise/SSDSignalCore.ush, строка 145 · function

```
FSSDSignalFrequencyArray CreateInvalidSignalFrequencyArray()
```

AST с фрагментами · строки 145–154

```
147 Объявляет — FSSDSignalFrequencyArray OutFrequencies;
148 Вызывает UNROLL_N(SIGNAL_ARRAY_SIZE)
149 Цикл — for (uint BatchedSignalId = 0; BatchedSignalId < SIGNAL_ARRAY_SIZE; BatchedSignalId++)
151   Записывает в OutFrequencies.Array[BatchedSignalId] значение CreateInvalidSignalFrequency()
153 Возвращает OutFrequencies
```

<a id="sym-928254"></a>

## MulSignal

Shaders/Private/ScreenSpaceDenoise/SSDSignalCore.ush, строка 159 · function

```
FSSDSignalSample MulSignal(FSSDSignalSample Sample,float Scalar)
```

AST с фрагментами · строки 159–179

```
161 Объявляет — FSSDSignalSample OutSample;
162 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR
163   Записывает в OutSample.SceneColor значение Sample.SceneColor * Scalar
165 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR_ARRAY
167   Вызывает UNROLL_N(COMPILE_SIGNAL_COLOR_ARRAY)
168   Цикл — for (uint ColorId = 0; ColorId < COMPILE_SIGNAL_COLOR_ARRAY; ColorId++)
169     Записывает в OutSample.ColorArray[ColorId] значение Sample.ColorArray[ColorId] * Scalar
172 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR_SH
173   Записывает в OutSample.ColorSH значение MulSH(Sample.ColorSH, Scalar)
175 Записывает в OutSample.SampleCount значение Sample.SampleCount * Scalar
176 Записывает в OutSample.MissCount значение Sample.MissCount * Scalar
177 Записывает в OutSample.TransmissionDistance значение Sample.TransmissionDistance * Scalar
178 Возвращает OutSample
```

<a id="sym-928255"></a>

## AddSignal

Shaders/Private/ScreenSpaceDenoise/SSDSignalCore.ush, строка 181 · function

```
FSSDSignalSample AddSignal(FSSDSignalSample SampleA,FSSDSignalSample SampleB)
```

AST с фрагментами · строки 181–200

```
183 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR
184   Обновляет SampleA.SceneColor операцией += с SampleB.SceneColor
186 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR_ARRAY
188   Вызывает UNROLL_N(COMPILE_SIGNAL_COLOR_ARRAY)
189   Цикл — for (uint ColorId = 0; ColorId < COMPILE_SIGNAL_COLOR_ARRAY; ColorId++)
190     Обновляет SampleA.ColorArray[ColorId] операцией += с SampleB.ColorArray[ColorId]
193 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR_SH
194   Записывает в SampleA.ColorSH значение SSDAddSH(SampleA.ColorSH, SampleB.ColorSH)
196 Обновляет SampleA.SampleCount операцией += с SampleB.SampleCount
197 Обновляет SampleA.MissCount операцией += с SampleB.MissCount
198 Обновляет SampleA.TransmissionDistance операцией += с SampleB.TransmissionDistance
199 Возвращает SampleA
```

<a id="sym-928256"></a>

## MinusSignal

Shaders/Private/ScreenSpaceDenoise/SSDSignalCore.ush, строка 202 · function

```
FSSDSignalSample MinusSignal(FSSDSignalSample Sample)
```

AST с фрагментами · строки 202–221

```
204 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR
205   Записывает в Sample.SceneColor значение -Sample.SceneColor
207 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR_ARRAY
209   Вызывает UNROLL_N(COMPILE_SIGNAL_COLOR_ARRAY)
210   Цикл — for (uint ColorId = 0; ColorId < COMPILE_SIGNAL_COLOR_ARRAY; ColorId++)
211     Записывает в Sample.ColorArray[ColorId] значение -Sample.ColorArray[ColorId]
214 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR_SH
215   Записывает в Sample.ColorSH значение MulSH(Sample.ColorSH, -1.0)
217 Записывает в Sample.SampleCount значение -Sample.SampleCount
218 Записывает в Sample.MissCount значение -Sample.MissCount
219 Записывает в Sample.TransmissionDistance значение -Sample.TransmissionDistance
220 Возвращает Sample
```

<a id="sym-928257"></a>

## SubtractSignal

Shaders/Private/ScreenSpaceDenoise/SSDSignalCore.ush, строка 223 · function

```
FSSDSignalSample SubtractSignal(FSSDSignalSample SampleA,FSSDSignalSample SampleB)
```

AST · строки 223–226

```
225 Возвращает AddSignal(SampleA, MinusSignal(SampleB))
```

<a id="sym-928258"></a>

## AbsSignal

Shaders/Private/ScreenSpaceDenoise/SSDSignalCore.ush, строка 228 · function

```
FSSDSignalSample AbsSignal(FSSDSignalSample Sample)
```

AST с фрагментами · строки 228–259

```
230 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR
231   Записывает в Sample.SceneColor значение abs(Sample.SceneColor)
233 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR_ARRAY
235   Вызывает UNROLL_N(COMPILE_SIGNAL_COLOR_ARRAY)
236   Цикл — for (uint ColorId = 0; ColorId < COMPILE_SIGNAL_COLOR_ARRAY; ColorId++)
237     Записывает в Sample.ColorArray[ColorId] значение abs(Sample.ColorArray[ColorId])
240 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR_SH && SPHERICAL_HARMONIC_ORDER == 2
241   Записывает в Sample.ColorSH.R.V значение abs(Sample.ColorSH.R.V)
242   Записывает в Sample.ColorSH.G.V значение abs(Sample.ColorSH.G.V)
243   Записывает в Sample.ColorSH.B.V значение abs(Sample.ColorSH.B.V)
244   Ветка препроцессора — #elif COMPILE_SIGNAL_COLOR_SH && SPHERICAL_HARMONIC_ORDER == 3
245     Записывает в Sample.ColorSH.R.V0 значение abs(Sample.ColorSH.R.V0)
246     Записывает в Sample.ColorSH.R.V1 значение abs(Sample.ColorSH.R.V1)
247     Записывает в Sample.ColorSH.R.V2 значение abs(Sample.ColorSH.R.V2)
248     Записывает в Sample.ColorSH.G.V0 значение abs(Sample.ColorSH.G.V0)
249     Записывает в Sample.ColorSH.G.V1 значение abs(Sample.ColorSH.G.V1)
250     Записывает в Sample.ColorSH.G.V2 значение abs(Sample.ColorSH.G.V2)
251     Записывает в Sample.ColorSH.B.V0 значение abs(Sample.ColorSH.B.V0)
252     Записывает в Sample.ColorSH.B.V1 значение abs(Sample.ColorSH.B.V1)
253     Записывает в Sample.ColorSH.B.V2 значение abs(Sample.ColorSH.B.V2)
255 Записывает в Sample.SampleCount значение abs(Sample.SampleCount)
256 Записывает в Sample.MissCount значение abs(Sample.MissCount)
257 Записывает в Sample.TransmissionDistance значение abs(Sample.TransmissionDistance)
258 Возвращает Sample
```

<a id="sym-928259"></a>

## SqrtSignal

Shaders/Private/ScreenSpaceDenoise/SSDSignalCore.ush, строка 261 · function

```
FSSDSignalSample SqrtSignal(FSSDSignalSample Sample)
```

AST с фрагментами · строки 261–292

```
263 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR
264   Записывает в Sample.SceneColor значение sqrt(Sample.SceneColor)
266 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR_ARRAY
268   Вызывает UNROLL_N(COMPILE_SIGNAL_COLOR_ARRAY)
269   Цикл — for (uint ColorId = 0; ColorId < COMPILE_SIGNAL_COLOR_ARRAY; ColorId++)
270     Записывает в Sample.ColorArray[ColorId] значение sqrt(Sample.ColorArray[ColorId])
273 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR_SH && SPHERICAL_HARMONIC_ORDER == 2
274   Записывает в Sample.ColorSH.R.V значение sqrt(Sample.ColorSH.R.V)
275   Записывает в Sample.ColorSH.G.V значение sqrt(Sample.ColorSH.G.V)
276   Записывает в Sample.ColorSH.B.V значение sqrt(Sample.ColorSH.B.V)
277   Ветка препроцессора — #elif COMPILE_SIGNAL_COLOR_SH && SPHERICAL_HARMONIC_ORDER == 3
278     Записывает в Sample.ColorSH.R.V0 значение sqrt(Sample.ColorSH.R.V0)
279     Записывает в Sample.ColorSH.R.V1 значение sqrt(Sample.ColorSH.R.V1)
280     Записывает в Sample.ColorSH.R.V2 значение sqrt(Sample.ColorSH.R.V2)
281     Записывает в Sample.ColorSH.G.V0 значение sqrt(Sample.ColorSH.G.V0)
282     Записывает в Sample.ColorSH.G.V1 значение sqrt(Sample.ColorSH.G.V1)
283     Записывает в Sample.ColorSH.G.V2 значение sqrt(Sample.ColorSH.G.V2)
284     Записывает в Sample.ColorSH.B.V0 значение sqrt(Sample.ColorSH.B.V0)
285     Записывает в Sample.ColorSH.B.V1 значение sqrt(Sample.ColorSH.B.V1)
286     Записывает в Sample.ColorSH.B.V2 значение sqrt(Sample.ColorSH.B.V2)
288 Записывает в Sample.SampleCount значение sqrt(Sample.SampleCount)
289 Записывает в Sample.MissCount значение sqrt(Sample.MissCount)
290 Записывает в Sample.TransmissionDistance значение sqrt(Sample.TransmissionDistance)
291 Возвращает Sample
```

<a id="sym-928260"></a>

## PowerSignal

Shaders/Private/ScreenSpaceDenoise/SSDSignalCore.ush, строка 294 · function

```
FSSDSignalSample PowerSignal(FSSDSignalSample Sample,float Exponent)
```

AST с фрагментами · строки 294–328

```
296 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR
297   Записывает в Sample.SceneColor.r значение pow(Sample.SceneColor.r, Exponent)
298   Записывает в Sample.SceneColor.g значение pow(Sample.SceneColor.g, Exponent)
299   Записывает в Sample.SceneColor.b значение pow(Sample.SceneColor.b, Exponent)
300   Записывает в Sample.SceneColor.a значение pow(Sample.SceneColor.a, Exponent)
302 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR_ARRAY
304   Вызывает UNROLL_N(COMPILE_SIGNAL_COLOR_ARRAY)
305   Цикл — for (uint ColorId = 0; ColorId < COMPILE_SIGNAL_COLOR_ARRAY; ColorId++)
306     Записывает в Sample.ColorArray[ColorId] значение pow(Sample.ColorArray[ColorId], Exponent)
309 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR_SH && SPHERICAL_HARMONIC_ORDER == 2
310   Записывает в Sample.ColorSH.R.V значение pow(Sample.ColorSH.R.V, Exponent)
311   Записывает в Sample.ColorSH.G.V значение pow(Sample.ColorSH.G.V, Exponent)
312   Записывает в Sample.ColorSH.B.V значение pow(Sample.ColorSH.B.V, Exponent)
313   Ветка препроцессора — #elif COMPILE_SIGNAL_COLOR_SH && SPHERICAL_HARMONIC_ORDER == 3
314     Записывает в Sample.ColorSH.R.V0 значение pow(Sample.ColorSH.R.V0, Exponent)
315     Записывает в Sample.ColorSH.R.V1 значение pow(Sample.ColorSH.R.V1, Exponent)
316     Записывает в Sample.ColorSH.R.V2 значение pow(Sample.ColorSH.R.V2, Exponent)
317     Записывает в Sample.ColorSH.G.V0 значение pow(Sample.ColorSH.G.V0, Exponent)
318     Записывает в Sample.ColorSH.G.V1 значение pow(Sample.ColorSH.G.V1, Exponent)
319     Записывает в Sample.ColorSH.G.V2 значение pow(Sample.ColorSH.G.V2, Exponent)
320     Записывает в Sample.ColorSH.B.V0 значение pow(Sample.ColorSH.B.V0, Exponent)
321     Записывает в Sample.ColorSH.B.V1 значение pow(Sample.ColorSH.B.V1, Exponent)
322     Записывает в Sample.ColorSH.B.V2 значение pow(Sample.ColorSH.B.V2, Exponent)
324 Записывает в Sample.SampleCount значение pow(Sample.SampleCount, Exponent)
325 Записывает в Sample.MissCount значение pow(Sample.MissCount, Exponent)
326 Записывает в Sample.TransmissionDistance значение pow(Sample.TransmissionDistance, Exponent)
327 Возвращает Sample
```

<a id="sym-928261"></a>

## MinSignal

Shaders/Private/ScreenSpaceDenoise/SSDSignalCore.ush, строка 330 · function

```
FSSDSignalSample MinSignal(FSSDSignalSample SampleA,FSSDSignalSample SampleB)
```

AST с фрагментами · строки 330–362

```
332 Объявляет — FSSDSignalSample OutSample;
333 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR
334   Записывает в OutSample.SceneColor значение min(SampleA.SceneColor, SampleB.SceneColor)
336 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR_ARRAY
338   Вызывает UNROLL_N(COMPILE_SIGNAL_COLOR_ARRAY)
339   Цикл — for (uint ColorId = 0; ColorId < COMPILE_SIGNAL_COLOR_ARRAY; ColorId++)
340     Записывает в OutSample.ColorArray[ColorId] значение min(SampleA.ColorArray[ColorId], SampleB.ColorArray[ColorId])
343 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR_SH && SPHERICAL_HARMONIC_ORDER == 2
344   Записывает в OutSample.ColorSH.R.V значение min(SampleA.ColorSH.R.V, SampleB.ColorSH.R.V)
345   Записывает в OutSample.ColorSH.G.V значение min(SampleA.ColorSH.G.V, SampleB.ColorSH.G.V)
346   Записывает в OutSample.ColorSH.B.V значение min(SampleA.ColorSH.B.V, SampleB.ColorSH.B.V)
347   Ветка препроцессора — #elif COMPILE_SIGNAL_COLOR_SH && SPHERICAL_HARMONIC_ORDER == 3
348     Записывает в OutSample.ColorSH.R.V0 значение min(SampleA.ColorSH.R.V0, SampleB.ColorSH.R.V0)
349     Записывает в OutSample.ColorSH.R.V1 значение min(SampleA.ColorSH.R.V1, SampleB.ColorSH.R.V1)
350     Записывает в OutSample.ColorSH.R.V2 значение min(SampleA.ColorSH.R.V2, SampleB.ColorSH.R.V2)
351     Записывает в OutSample.ColorSH.G.V0 значение min(SampleA.ColorSH.G.V0, SampleB.ColorSH.G.V0)
352     Записывает в OutSample.ColorSH.G.V1 значение min(SampleA.ColorSH.G.V1, SampleB.ColorSH.G.V1)
353     Записывает в OutSample.ColorSH.G.V2 значение min(SampleA.ColorSH.G.V2, SampleB.ColorSH.G.V2)
354     Записывает в OutSample.ColorSH.B.V0 значение min(SampleA.ColorSH.B.V0, SampleB.ColorSH.B.V0)
355     Записывает в OutSample.ColorSH.B.V1 значение min(SampleA.ColorSH.B.V1, SampleB.ColorSH.B.V1)
356     Записывает в OutSample.ColorSH.B.V2 значение min(SampleA.ColorSH.B.V2, SampleB.ColorSH.B.V2)
358 Записывает в OutSample.SampleCount значение min(SampleA.SampleCount, SampleB.SampleCount)
359 Записывает в OutSample.MissCount значение min(SampleA.MissCount, SampleB.MissCount)
360 Записывает в OutSample.TransmissionDistance значение min(SampleA.TransmissionDistance, SampleB.TransmissionDistance)
361 Возвращает OutSample
```

<a id="sym-928262"></a>

## MaxSignal

Shaders/Private/ScreenSpaceDenoise/SSDSignalCore.ush, строка 364 · function

```
FSSDSignalSample MaxSignal(FSSDSignalSample SampleA,FSSDSignalSample SampleB)
```

AST с фрагментами · строки 364–396

```
366 Объявляет — FSSDSignalSample OutSample;
367 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR
368   Записывает в OutSample.SceneColor значение max(SampleA.SceneColor, SampleB.SceneColor)
370 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR_ARRAY
372   Вызывает UNROLL_N(COMPILE_SIGNAL_COLOR_ARRAY)
373   Цикл — for (uint ColorId = 0; ColorId < COMPILE_SIGNAL_COLOR_ARRAY; ColorId++)
374     Записывает в OutSample.ColorArray[ColorId] значение max(SampleA.ColorArray[ColorId], SampleB.ColorArray[ColorId])
377 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR_SH && SPHERICAL_HARMONIC_ORDER == 2
378   Записывает в OutSample.ColorSH.R.V значение max(SampleA.ColorSH.R.V, SampleB.ColorSH.R.V)
379   Записывает в OutSample.ColorSH.G.V значение max(SampleA.ColorSH.G.V, SampleB.ColorSH.G.V)
380   Записывает в OutSample.ColorSH.B.V значение max(SampleA.ColorSH.B.V, SampleB.ColorSH.B.V)
381   Ветка препроцессора — #elif COMPILE_SIGNAL_COLOR_SH && SPHERICAL_HARMONIC_ORDER == 3
382     Записывает в OutSample.ColorSH.R.V0 значение max(SampleA.ColorSH.R.V0, SampleB.ColorSH.R.V0)
383     Записывает в OutSample.ColorSH.R.V1 значение max(SampleA.ColorSH.R.V1, SampleB.ColorSH.R.V1)
384     Записывает в OutSample.ColorSH.R.V2 значение max(SampleA.ColorSH.R.V2, SampleB.ColorSH.R.V2)
385     Записывает в OutSample.ColorSH.G.V0 значение max(SampleA.ColorSH.G.V0, SampleB.ColorSH.G.V0)
386     Записывает в OutSample.ColorSH.G.V1 значение max(SampleA.ColorSH.G.V1, SampleB.ColorSH.G.V1)
387     Записывает в OutSample.ColorSH.G.V2 значение max(SampleA.ColorSH.G.V2, SampleB.ColorSH.G.V2)
388     Записывает в OutSample.ColorSH.B.V0 значение max(SampleA.ColorSH.B.V0, SampleB.ColorSH.B.V0)
389     Записывает в OutSample.ColorSH.B.V1 значение max(SampleA.ColorSH.B.V1, SampleB.ColorSH.B.V1)
390     Записывает в OutSample.ColorSH.B.V2 значение max(SampleA.ColorSH.B.V2, SampleB.ColorSH.B.V2)
392 Записывает в OutSample.SampleCount значение max(SampleA.SampleCount, SampleB.SampleCount)
393 Записывает в OutSample.MissCount значение max(SampleA.MissCount, SampleB.MissCount)
394 Записывает в OutSample.TransmissionDistance значение max(SampleA.TransmissionDistance, SampleB.TransmissionDistance)
395 Возвращает OutSample
```

<a id="sym-928263"></a>

## ClampSignal

Shaders/Private/ScreenSpaceDenoise/SSDSignalCore.ush, строка 398 · function

```
FSSDSignalSample ClampSignal(FSSDSignalSample Sample,FSSDSignalSample SampleMin,FSSDSignalSample SampleMax)
```

AST с фрагментами · строки 398–430

```
400 Объявляет — FSSDSignalSample OutSample;
401 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR
402   Записывает в OutSample.SceneColor значение clamp(Sample.SceneColor, SampleMin.SceneColor, SampleMax.SceneColor)
404 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR_ARRAY
406   Вызывает UNROLL_N(COMPILE_SIGNAL_COLOR_ARRAY)
407   Цикл — for (uint ColorId = 0; ColorId < COMPILE_SIGNAL_COLOR_ARRAY; ColorId++)
408     Записывает в OutSample.ColorArray[ColorId] значение clamp(Sample.ColorArray[ColorId], SampleMin.ColorArray[ColorId], SampleMax.ColorArray[ColorId])
411 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR_SH && SPHERICAL_HARMONIC_ORDER == 2
412   Записывает в OutSample.ColorSH.R.V значение clamp(Sample.ColorSH.R.V, SampleMin.ColorSH.R.V, SampleMax.ColorSH.R.V)
413   Записывает в OutSample.ColorSH.G.V значение clamp(Sample.ColorSH.G.V, SampleMin.ColorSH.G.V, SampleMax.ColorSH.G.V)
414   Записывает в OutSample.ColorSH.B.V значение clamp(Sample.ColorSH.B.V, SampleMin.ColorSH.B.V, SampleMax.ColorSH.B.V)
415   Ветка препроцессора — #elif COMPILE_SIGNAL_COLOR_SH && SPHERICAL_HARMONIC_ORDER == 3
416     Записывает в OutSample.ColorSH.R.V0 значение clamp(Sample.ColorSH.R.V0, SampleMin.ColorSH.R.V0, SampleMax.ColorSH.R.V0)
417     Записывает в OutSample.ColorSH.R.V1 значение clamp(Sample.ColorSH.R.V1, SampleMin.ColorSH.R.V1, SampleMax.ColorSH.R.V1)
418     Записывает в OutSample.ColorSH.R.V2 значение clamp(Sample.ColorSH.R.V2, SampleMin.ColorSH.R.V2, SampleMax.ColorSH.R.V2)
419     Записывает в OutSample.ColorSH.G.V0 значение clamp(Sample.ColorSH.G.V0, SampleMin.ColorSH.G.V0, SampleMax.ColorSH.G.V0)
420     Записывает в OutSample.ColorSH.G.V1 значение clamp(Sample.ColorSH.G.V1, SampleMin.ColorSH.G.V1, SampleMax.ColorSH.G.V1)
421     Записывает в OutSample.ColorSH.G.V2 значение clamp(Sample.ColorSH.G.V2, SampleMin.ColorSH.G.V2, SampleMax.ColorSH.G.V2)
422     Записывает в OutSample.ColorSH.B.V0 значение clamp(Sample.ColorSH.B.V0, SampleMin.ColorSH.B.V0, SampleMax.ColorSH.B.V0)
423     Записывает в OutSample.ColorSH.B.V1 значение clamp(Sample.ColorSH.B.V1, SampleMin.ColorSH.B.V1, SampleMax.ColorSH.B.V1)
424     Записывает в OutSample.ColorSH.B.V2 значение clamp(Sample.ColorSH.B.V2, SampleMin.ColorSH.B.V2, SampleMax.ColorSH.B.V2)
426 Записывает в OutSample.SampleCount значение clamp(Sample.SampleCount, SampleMin.SampleCount, SampleMax.SampleCount)
427 Записывает в OutSample.MissCount значение clamp(Sample.MissCount, SampleMin.MissCount, SampleMax.MissCount)
428 Записывает в OutSample.TransmissionDistance значение clamp(Sample.TransmissionDistance, SampleMin.TransmissionDistance, SampleMax.TransmissionDistance)
429 Возвращает OutSample
```

<a id="sym-928264"></a>

## LerpSignal

Shaders/Private/ScreenSpaceDenoise/SSDSignalCore.ush, строка 432 · function

```
FSSDSignalSample LerpSignal(FSSDSignalSample Sample0,FSSDSignalSample Sample1,float Interp)
```

AST · строки 432–435

```
434 Возвращает AddSignal(Sample0, MulSignal(SubtractSignal(Sample1, Sample0), Interp))
```

<a id="sym-928265"></a>

## NormalizeToOneSample

Shaders/Private/ScreenSpaceDenoise/SSDSignalCore.ush, строка 438 · function

```
FSSDSignalSample NormalizeToOneSample(FSSDSignalSample Sample)
```

AST · строки 438–443

```
440 Объявляет — FSSDSignalSample OutSample = MulSignal(Sample, Sample.SampleCount > 0 ? rcp(Sample.SampleCount) : 0);
441 Записывает в OutSample.SampleCount значение Sample.SampleCount > 0 ? 1 : 0
442 Возвращает OutSample
```

<a id="sym-928266"></a>

## WaveBroadcastSignal

Shaders/Private/ScreenSpaceDenoise/SSDSignalCore.ush, строка 445 · function

```
FSSDSignalSample WaveBroadcastSignal(const FWaveBroadcastSettings BroadcastSettings,FSSDSignalSample Sample)
```

AST с фрагментами · строки 445–477

```
447 Объявляет — FSSDSignalSample OutSample;
448 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR
449   Записывает в OutSample.SceneColor значение WaveBroadcast(BroadcastSettings, Sample.SceneColor)
451 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR_ARRAY
453   Вызывает UNROLL_N(COMPILE_SIGNAL_COLOR_ARRAY)
454   Цикл — for (uint ColorId = 0; ColorId < COMPILE_SIGNAL_COLOR_ARRAY; ColorId++)
455     Записывает в OutSample.ColorArray[ColorId] значение WaveBroadcast(BroadcastSettings, Sample.ColorArray[ColorId])
458 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR_SH && SPHERICAL_HARMONIC_ORDER == 2
459   Записывает в OutSample.ColorSH.R.V значение WaveBroadcast(BroadcastSettings, Sample.ColorSH.R.V)
460   Записывает в OutSample.ColorSH.G.V значение WaveBroadcast(BroadcastSettings, Sample.ColorSH.G.V)
461   Записывает в OutSample.ColorSH.B.V значение WaveBroadcast(BroadcastSettings, Sample.ColorSH.B.V)
462   Ветка препроцессора — #elif COMPILE_SIGNAL_COLOR_SH && SPHERICAL_HARMONIC_ORDER == 3
463     Записывает в OutSample.ColorSH.R.V0 значение WaveBroadcast(BroadcastSettings, Sample.ColorSH.R.V0)
464     Записывает в OutSample.ColorSH.R.V1 значение WaveBroadcast(BroadcastSettings, Sample.ColorSH.R.V1)
465     Записывает в OutSample.ColorSH.R.V2 значение WaveBroadcast(BroadcastSettings, Sample.ColorSH.R.V2)
466     Записывает в OutSample.ColorSH.G.V0 значение WaveBroadcast(BroadcastSettings, Sample.ColorSH.G.V0)
467     Записывает в OutSample.ColorSH.G.V1 значение WaveBroadcast(BroadcastSettings, Sample.ColorSH.G.V1)
468     Записывает в OutSample.ColorSH.G.V2 значение WaveBroadcast(BroadcastSettings, Sample.ColorSH.G.V2)
469     Записывает в OutSample.ColorSH.B.V0 значение WaveBroadcast(BroadcastSettings, Sample.ColorSH.B.V0)
470     Записывает в OutSample.ColorSH.B.V1 значение WaveBroadcast(BroadcastSettings, Sample.ColorSH.B.V1)
471     Записывает в OutSample.ColorSH.B.V2 значение WaveBroadcast(BroadcastSettings, Sample.ColorSH.B.V2)
473 Записывает в OutSample.SampleCount значение WaveBroadcast(BroadcastSettings, Sample.SampleCount)
474 Записывает в OutSample.MissCount значение WaveBroadcast(BroadcastSettings, Sample.MissCount)
475 Записывает в OutSample.TransmissionDistance значение WaveBroadcast(BroadcastSettings, Sample.TransmissionDistance)
476 Возвращает OutSample
```

<a id="sym-928267"></a>

## MinSignalFrequency

Shaders/Private/ScreenSpaceDenoise/SSDSignalCore.ush, строка 479 · function

```
FSSDSignalFrequency MinSignalFrequency(FSSDSignalFrequency FrequencyA,FSSDSignalFrequency FrequencyB)
```

AST · строки 479–486

```
481 Объявляет — FSSDSignalFrequency OutFrequency;
482 Записывает в OutFrequency.ClosestHitDistance значение min(FrequencyA.ClosestHitDistance, FrequencyB.ClosestHitDistance)
483 Записывает в OutFrequency.WorldBluringRadius значение min(FrequencyA.WorldBluringRadius, FrequencyB.WorldBluringRadius)
484 Записывает в OutFrequency.ConfusionFactor значение min(FrequencyA.ConfusionFactor, FrequencyB.ConfusionFactor)
485 Возвращает OutFrequency
```

<a id="sym-928268"></a>

## WaveBroadcastSignalFrequency

Shaders/Private/ScreenSpaceDenoise/SSDSignalCore.ush, строка 488 · function

```
FSSDSignalFrequency WaveBroadcastSignalFrequency(const FWaveBroadcastSettings BroadcastSettings,FSSDSignalFrequency Frequency)
```

AST · строки 488–495

```
490 Объявляет — FSSDSignalFrequency OutFrequency;
491 Записывает в OutFrequency.ClosestHitDistance значение WaveBroadcast(BroadcastSettings, Frequency.ClosestHitDistance)
492 Записывает в OutFrequency.WorldBluringRadius значение WaveBroadcast(BroadcastSettings, Frequency.WorldBluringRadius)
493 Записывает в OutFrequency.ConfusionFactor значение WaveBroadcast(BroadcastSettings, Frequency.ConfusionFactor)
494 Возвращает OutFrequency
```

<a id="sym-928269"></a>

## DECLARE_SCALAR_ARRAY

Shaders/Private/ScreenSpaceDenoise/SSDSignalFramework.ush, строка 73 · prototype

```
DECLARE_SCALAR_ARRAY(float,HitDistanceToWorldBluringRadius,MAX_SIGNAL_BATCH_SIZE)
```

[Одноимённые определения макроса](macros.md#macro-360)

<a id="sym-928270"></a>

## DECLARE_SCALAR_ARRAY

Shaders/Private/ScreenSpaceDenoise/SSDSignalFramework.ush, строка 74 · prototype

```
DECLARE_SCALAR_ARRAY(uint,LightType,MAX_SIGNAL_BATCH_SIZE)
```

[Одноимённые определения макроса](macros.md#macro-360)

<a id="sym-928271"></a>

## GetSignalDomainKnowledge

Shaders/Private/ScreenSpaceDenoise/SSDSignalFramework.ush, строка 79 · function

```
FSSDSignalDomainKnowledge GetSignalDomainKnowledge(uint BatchedSignalId)
```

AST · строки 79–107

```
82 Объявляет — FSSDSignalDomainKnowledge SignalDomain;
83 Записывает в SignalDomain.Light.InvRadius значение 0
84 Записывает в SignalDomain.Light.Color значение 0
85 Записывает в SignalDomain.Light.FalloffExponent значение 0
86 Записывает в SignalDomain.Light.Tangent значение 0
87 Записывает в SignalDomain.Light.SpotAngles значение 0
88 Записывает в SignalDomain.Light.SpecularScale значение 0
89 Записывает в SignalDomain.Light.DiffuseScale значение 0
90 Записывает в SignalDomain.Light.SoftSourceRadius значение 0
91 Записывает в SignalDomain.Light.TranslatedWorldPosition значение LightPositionAndRadius[BatchedSignalId].xyz
92 Записывает в SignalDomain.Light.Direction значение LightDirectionAndLength[BatchedSignalId].xyz
93 Записывает в SignalDomain.Light.SourceRadius значение LightPositionAndRadius[BatchedSignalId].w
94 Записывает в SignalDomain.Light.SourceLength значение LightDirectionAndLength[BatchedSignalId].w
95 Записывает в SignalDomain.HitDistanceToWorldBluringRadius значение GET_SCALAR_ARRAY_ELEMENT(HitDistanceToWorldBluringRadius, BatchedSignalId)
97 Ветка препроцессора — #if !defined(DIM_LIGHT_TYPE)
99   Записывает в SignalDomain.LightType значение GET_SCALAR_ARRAY_ELEMENT(LightType, BatchedSignalId)
101   Ветка препроцессора — #else
103     Записывает в SignalDomain.LightType значение DIM_LIGHT_TYPE
106 Возвращает SignalDomain
```

<a id="sym-928272"></a>

## Luma4

Shaders/Private/ScreenSpaceDenoise/SSDSignalFramework.ush, строка 113 · function

```
float Luma4(float3 Color)
```

AST · строки 113–116

```
115 Возвращает (Color.g * 2.0) + (Color.r + Color.b)
```

<a id="sym-928273"></a>

## KarisHdrWeightY

Shaders/Private/ScreenSpaceDenoise/SSDSignalFramework.ush, строка 118 · function

```
float KarisHdrWeightY(float Color,float Exposure)
```

Возвращает результат rcp с аргументами Color * Exposure + 4.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает rcp(Color * Exposure + 4.0)
```

<a id="sym-928274"></a>

## KarisHdrWeightInvY

Shaders/Private/ScreenSpaceDenoise/SSDSignalFramework.ush, строка 123 · function

```
float KarisHdrWeightInvY(float Color,float Exposure)
```

AST · строки 123–126

```
125 Возвращает 4.0 * rcp(1.0 - Color * Exposure)
```

<a id="sym-928275"></a>

## Luma_To_LumaLog

Shaders/Private/ScreenSpaceDenoise/SSDSignalFramework.ush, строка 128 · function

```
float Luma_To_LumaLog(float x)
```

AST · строки 128–131

```
130 Возвращает max(x > 0 ? log2(x) : -100, -100)
```

<a id="sym-928276"></a>

## GetSignalColorTransformationExposure

Shaders/Private/ScreenSpaceDenoise/SSDSignalFramework.ush, строка 134 · function

```
float GetSignalColorTransformationExposure()
```

AST · строки 134–144

```
137 Объявляет — const float Tweak = 1;
139 Объявляет — float FrameExposureScale = EyeAdaptationLookup();
141 Обновляет FrameExposureScale операцией *= с View.OneOverPreExposure
143 Возвращает ToScalarMemory(FrameExposureScale * Tweak)
```

<a id="sym-928277"></a>

## GetSignalLuma4

Shaders/Private/ScreenSpaceDenoise/SSDSignalFramework.ush, строка 147 · function

```
float GetSignalLuma4(FSSDSignalSample Sample,const uint Basis)
```

Границы Ctags · строки 147–180

```
151 Объявляет — float FrameExposureScale = GetSignalColorTransformationExposure();
154 Объявляет — const bool bIsNormalizedSample = false;
156 Если (Basis & COLOR_SPACE_KARIS_WEIGHTING)
158   Объявляет — float KarisX = Luma4(Sample.SceneColor.rgb);
159   Если ((Basis & 0x3))
161     Записывает в KarisX значение Sample.SceneColor.x
164   Если (!bIsNormalizedSample)
166     Обновляет KarisX операцией *= с SafeRcp(Sample.SampleCount)
169   Возвращает KarisX * KarisHdrWeightInvY(KarisX, FrameExposureScale)
171 Иначе
173   Если ((Basis & 0x3))
175     Возвращает Sample.SceneColor.x
178   Возвращает Luma4(Sample.SceneColor.rgb)
```

<a id="sym-928278"></a>

## TransformSignal

Shaders/Private/ScreenSpaceDenoise/SSDSignalFramework.ush, строка 188 · function

```
FSSDSignalSample TransformSignal(FSSDSignalSample Sample,const uint SrcBasis,const uint DestBasis)
```

Границы Ctags · строки 188–298

```
192 Если (SrcBasis == DestBasis)
194   Возвращает Sample
198 Объявляет — float FrameExposureScale = GetSignalColorTransformationExposure();
201 Объявляет — const bool bIsNormalizedSample = false;
202 Объявляет — const bool bDebugForceNormalizeColor = true;
203 Объявляет — const bool bIsNormalizedColor = bIsNormalizedSample || bDebugForceNormalizeColor;
206 Объявляет — const bool bUnchangeAlphaPremultiply = (SrcBasis & COLOR_SPACE_UNPREMULTIPLY) == (DestBasis & COLOR_SPACE_UNPREMULTIPLY);
207 Объявляет — const bool bUnchangeColorSpace = bUnchangeAlphaPremultiply && (SrcBasis & 0x3) == (DestBasis & 0x3);
209 Если (bDebugForceNormalizeColor)
211   Обновляет Sample.SceneColor операцией *= с SafeRcp(Sample.SampleCount)
215 Если (SrcBasis & COLOR_SPACE_KARIS_WEIGHTING)
217   Объявляет — float KarisX = Luma4(Sample.SceneColor.rgb);
218   Если ((SrcBasis & 0x3))
220     Записывает в KarisX значение Sample.SceneColor.x
223   Если (!bIsNormalizedColor)
225     Обновляет KarisX операцией *= с SafeRcp(Sample.SampleCount)
228   Обновляет Sample.SceneColor операцией *= с KarisHdrWeightInvY(KarisX, FrameExposureScale)
231 Если (bUnchangeColorSpace)
235 Иначе
235   Если ((SrcBasis & 0x3) == COLOR_SPACE_YCOCG)
237     Записывает в Sample.SceneColor.rgb значение YCoCg_2_LinearRGB(Sample.SceneColor.rgb)
239   Иначе
239     Если ((SrcBasis & 0x3) == COLOR_SPACE_LCOCG)
241       Записывает в Sample.SceneColor.rgb значение LCoCg_2_LinearRGB(Sample.SceneColor.rgb)
244 Объявляет — float Alpha = Sample.SceneColor.a * SafeRcp(Sample.SampleCount);
245 Если (bIsNormalizedColor)
247   Записывает в Alpha значение Sample.SceneColor.a
251 Если (bUnchangeAlphaPremultiply)
255 Иначе
255   Если (SrcBasis & COLOR_SPACE_UNPREMULTIPLY)
257     Обновляет Sample.SceneColor.rgb операцией *= с Alpha
259   Иначе
261     Обновляет Sample.SceneColor.rgb операцией *= с SafeRcp(Alpha)
264 Объявляет — float x = Luma4(Sample.SceneColor.rgb);
265 Если ((DestBasis & 0x3) == COLOR_SPACE_YCOCG)
267   Если (!bUnchangeColorSpace)
268     Записывает в Sample.SceneColor.xyz значение LinearRGB_2_YCoCg(Sample.SceneColor.rgb)
270   Записывает в x значение Sample.SceneColor.x
272 Иначе
272   Если ((DestBasis & 0x3) == COLOR_SPACE_LCOCG)
274     Если (!bUnchangeColorSpace)
275       Записывает в Sample.SceneColor.xyz значение LinearRGB_2_LCoCg(Sample.SceneColor.rgb)
277     Записывает в x значение Sample.SceneColor.x
280 Если (DestBasis & COLOR_SPACE_KARIS_WEIGHTING)
282   Если (bIsNormalizedColor)
284     Обновляет Sample.SceneColor операцией *= с KarisHdrWeightY(x, FrameExposureScale)
286   Иначе
288     Обновляет Sample.SceneColor операцией *= с KarisHdrWeightY(x * SafeRcp(Sample.SampleCount), FrameExposureScale)
292 Если (bDebugForceNormalizeColor)
294   Обновляет Sample.SceneColor операцией *= с Sample.SampleCount
297 Возвращает Sample
```

<a id="sym-928279"></a>

## ComputeRoughnessLobe

Shaders/Private/ScreenSpaceDenoise/SSDSignalFramework.ush, строка 319 · function

```
FSphericalGaussian ComputeRoughnessLobe(float Roughness,float3 N,float3 V)
```

AST · строки 319–337

```
322 Объявляет — float a = Pow2( max( 0.001, Roughness ) );
323 Объявляет — float a2 = a*a;
325 Объявляет — float NoV = saturate( abs( dot(N, V) ) + 1e-5 );
328 Объявляет — float3 R = 2 * NoV * N - V;
330 Объявляет — FSphericalGaussian SpecularSG;
331 Записывает в SpecularSG.Axis значение R
332 Записывает в SpecularSG.Sharpness значение 0.5 / ( a2 * max( NoV, 0.1 ) )
334 Записывает в SpecularSG.Amplitude значение rcp( PI * a2 )
336 Возвращает SpecularSG
```

<a id="sym-928280"></a>

## ComputeRoughnessLobe

Shaders/Private/ScreenSpaceDenoise/SSDSignalFramework.ush, строка 340 · function

```
FSphericalGaussian ComputeRoughnessLobe(FSSDSampleSceneInfos RefSceneMetadata)
```

AST · строки 340–353

```
342 Ветка препроцессора — #if CONFIG_USE_VIEW_SPACE
343   Объявляет — float3 N = RefSceneMetadata.ViewNormal;
344   Объявляет — float3 V = float3(1, 0, 0);
345   Ветка препроцессора — #else
346     Объявляет — float3 N = RefSceneMetadata.WorldNormal;
347     Объявляет — float3 V = -GetCameraVectorFromTranslatedWorldPosition(GetTranslatedWorldPosition(RefSceneMetadata));
350 Объявляет — float Roughness = RefSceneMetadata.Roughness;
352 Возвращает ComputeRoughnessLobe(Roughness, N, V)
```

<a id="sym-928281"></a>

## ComputeBluringOutOfFocusOfNormalizedSample

Shaders/Private/ScreenSpaceDenoise/SSDSignalFramework.ush, строка 356 · function

```
float ComputeBluringOutOfFocusOfNormalizedSample(FSSDSignalFrequency SampleFrequency,FSSDSampleSceneInfos SceneMetadata)
```

AST · строки 356–361

```
358 Объявляет — float DistanceCameraToPixel = GetDistanceToCameraFromViewVector(View.TranslatedWorldCameraOrigin - GetTranslatedWorldPosition(SceneMetadata));
360 Возвращает ComputeDenoisingCoc(DistanceCameraToPixel, SampleFrequency.ClosestHitDistance)
```

<a id="sym-928282"></a>

## ProjectSpecularLobeToScreenSpace

Shaders/Private/ScreenSpaceDenoise/SSDSignalFramework.ush, строка 364 · function

```
void ProjectSpecularLobeToScreenSpace(FSSDSampleSceneInfos SceneMetadata,out float2 NormalizedScreenMajorAxis,out float InifinityMajorViewportRadius,out float InifinityMinorViewportRadius)
```

AST · строки 364–394

```
370 Объявляет — float3 N = GetWorldNormal(SceneMetadata);
371 Объявляет — float3 V = -GetCameraVectorFromTranslatedWorldPosition(GetTranslatedWorldPosition(SceneMetadata));
375 Объявляет — float3 R = 2 * dot(V, N) * N - V;
377 Объявляет — float4 RayEndClip = mul(float4(GetTranslatedWorldPosition(SceneMetadata) + R * (0.5 * SceneMetadata.WorldDepth), 1), View.TranslatedWorldToClip);
378 Объявляет — float2 RayEndScreen = RayEndClip.xy * rcp(RayEndClip.w);
380 Объявляет — float2 RayDirectionScreen = RayEndScreen - SceneMetadata.ScreenPosition;
382 Записывает в NormalizedScreenMajorAxis значение normalize(RayDirectionScreen * View.ViewSizeAndInvSize.xy)
386 Объявляет — float MajorRoughnessLobeAngle;
387 Объявляет — float MinorRoughnessLobeAngle;
388 Вызывает ComputeSpecularLobeAngles(V, N, SceneMetadata.Roughness, /* out */ MajorRoughnessLobeAngle, /* out */ MinorRoughnessLobeAngle)
391 Записывает в InifinityMajorViewportRadius значение LobeAngleToViewportRadius(MajorRoughnessLobeAngle)
392 Записывает в InifinityMinorViewportRadius значение LobeAngleToViewportRadius(MinorRoughnessLobeAngle)
```

<a id="sym-928283"></a>

## ComputeMajorLightRayDirection

Shaders/Private/ScreenSpaceDenoise/SSDSignalFramework.ush, строка 399 · function

```
float3 ComputeMajorLightRayDirection(FSSDSampleSceneInfos SceneMetadata,FSSDSignalDomainKnowledge DomainKnowledge)
```

Границы Ctags с фрагментами · строки 399–412

```
402 Объявляет — BRANCH if (DomainKnowledge.LightType == LIGHT_TYPE_DIRECTIONAL)
405 Возвращает -DomainKnowledge.Light.Direction
407 Операция — else { float3 PixelToLightWorldVector = DomainKnowledge.Light.TranslatedWorldPosition - GetTranslatedWorldPosition(SceneMetadata)
410 Возвращает normalize(PixelToLightWorldVector)
```

<a id="sym-928284"></a>

## ComputeLightSourceRadius

Shaders/Private/ScreenSpaceDenoise/SSDSignalFramework.ush, строка 420 · function

```
float ComputeLightSourceRadius(FSSDSignalDomainKnowledge DomainKnowledge)
```

Границы Ctags · строки 420–424

```
423 Возвращает DomainKnowledge.Light.SourceRadius
```

<a id="sym-928285"></a>

## ComputeBilateralWeight

Shaders/Private/ScreenSpaceDenoise/SSDSignalFramework.ush, строка 432 · function

```
float ComputeBilateralWeight(const uint BilateralSettings,float MaxWorldBluringDistance,FSSDSignalDomainKnowledge DomainKnowledge,FSSDSampleSceneInfos RefSceneMetadata,FSSDSampleSceneInfos NeighborSceneMetadata,float3 NeighborToRefVector)
```

AST с фрагментами · строки 432–592

```
440 Если (DEBUG_DISABLE_BILATERAL)
442   Возвращает 1
445 Ветка препроцессора — #if CONFIG_USE_VIEW_SPACE
446   Объявляет — float3 RefNormal = RefSceneMetadata.ViewNormal;
447   Объявляет — float3 NeighborNormal = NeighborSceneMetadata.ViewNormal;
448   Ветка препроцессора — #else
449     Объявляет — float3 RefNormal = RefSceneMetadata.WorldNormal;
450     Объявляет — float3 NeighborNormal = NeighborSceneMetadata.WorldNormal;
454 Объявляет — float InvMaxWorldBluringDistance = rcp(MaxWorldBluringDistance);
456 Объявляет — float PositionBilateralWeight = 1;
457 Если ((BilateralSettings & 0xF) == 1)
459   Объявляет — const float WorldRadius = MaxWorldBluringDistance;
461   Объявляет — float RefAnisotropyInvFactor = ComputeAnisotropyInvFactor(RefSceneMetadata);
463   Объявляет — float3 CameraToRef = View.ViewForward;
465   Объявляет — float Z = dot(CameraToRef, NeighborToRefVector);
466   Объявляет — float XY = length2(NeighborToRefVector - CameraToRef * Z * (1 - RefAnisotropyInvFactor));
468   Объявляет — float DistSquare = XY;
470   Объявляет — float Multiplier = rcp(WorldRadius * WorldRadius);
472   Записывает в PositionBilateralWeight значение saturate(1 - DistSquare * Multiplier)
474 Иначе
474   Если ((BilateralSettings & 0xF) == 2)
480     Объявляет — float DistFromRefPlane = abs(dot(RefNormal, NeighborToRefVector));
482     Записывает в PositionBilateralWeight значение saturate(1 - DistFromRefPlane * InvMaxWorldBluringDistance)
484   Иначе
484     Если ((BilateralSettings & 0xF) == 3)
486       Если (dot(NeighborToRefVector, NeighborToRefVector) > MaxWorldBluringDistance * MaxWorldBluringDistance)
488         Записывает в PositionBilateralWeight значение 0
491     Иначе
491       Если ((BilateralSettings & 0xF) == 4)
494         Записывает в PositionBilateralWeight значение saturate(1 - dot(NeighborToRefVector, NeighborToRefVector) * rcp(MaxWorldBluringDistance * MaxWorldBluringDistance))
496       Иначе
496         Если ((BilateralSettings & 0xF) == 5)
498           Объявляет — float LightTangentBilateral;
501           Объявляет — float3 NeighborToLight = ComputeMajorLightRayDirection(NeighborSceneMetadata, DomainKnowledge);
502           Объявляет — float3 ProjectedNeighborToRefVector = NeighborToRefVector - NeighborToLight * dot(NeighborToLight, NeighborToRefVector);
505           Записывает в LightTangentBilateral значение saturate(1 - dot(ProjectedNeighborToRefVector, ProjectedNeighborToRefVector) * (InvMaxWorldBluringDistance * InvMaxWorldBluringDistance))
508           Объявляет — float PlaneMisAlignementBilateral;
515           Объявляет — const bool bApplyDepthPenaltyWeightForSSS = RefSceneMetadata.ShadingModelID == SHADINGMODELID_SUBSURFACE_PROFILE && ComputeLightSourceRadius(DomainKnowledge) > 0.0f;
516           Объявляет — const float NormalEncodingError = bApplyDepthPenaltyWeightForSSS ? DomainKnowledge.Light.SourceRadius : -0.25;
519           Объявляет — float DistFromRefPlane = dot(RefNormal, -NeighborToRefVector);
521           Объявляет — float NeighborToRefPlaneDistance = length(-NeighborToRefVector - DistFromRefPlane * RefNormal);
522           Объявляет — float NeighborToRefError = NeighborToRefPlaneDistance * NormalEncodingError;
524           Записывает в PlaneMisAlignementBilateral значение saturate(1 - 6 * (abs(DistFromRefPlane) + NeighborToRefError) * InvMaxWorldBluringDistance)
527           Записывает в PositionBilateralWeight значение LightTangentBilateral * PlaneMisAlignementBilateral
529         Иначе
529           Если ((BilateralSettings & 0xF) == 6)
531             Объявляет — float PlaneMisAlignementBilateral;
533             Объявляет — const float NormalEncodingError = View.GeneralPurposeTweak;
535             Объявляет — float DistFromRefPlane = dot(RefNormal, -NeighborToRefVector);
537             Объявляет — float NeighborToRefPlaneDistance = length(-NeighborToRefVector - DistFromRefPlane * RefNormal);
538             Объявляет — float NeighborToRefError = NeighborToRefPlaneDistance * NormalEncodingError;
540             Записывает в PlaneMisAlignementBilateral значение saturate(1 - (abs(DistFromRefPlane) - NeighborToRefError) * InvMaxWorldBluringDistance)
543             Записывает в PositionBilateralWeight значение PlaneMisAlignementBilateral
546 Объявляет — float NormalBilateralWeight = 1;
547 Если (BilateralSettings & BILATERAL_NORMAL)
549   Объявляет — float NoN = max(dot(RefNormal, NeighborNormal), 0);
551   Ветка препроцессора — #if 1 // TODO(Denoiser)
552     Записывает в NormalBilateralWeight значение pow(NoN, 4)
553     Ветка препроцессора — #else
556       Объявляет — float m = MaxWorldBluringDistance;
557       Объявляет — float a = 0.3;
558       Объявляет — float d = sqrt(1 - NoN);
559       Объявляет — float x = d * rcp(a);
561       Записывает в NormalBilateralWeight значение exp(-x * x)
566 Объявляет — float LobeSimilarity = 1;
567 Объявляет — float AxesSimilarity = 1;
568 Если (BilateralSettings & (BILATERAL_TOKOYASHI_LOBE | BILATERAL_TOKOYASHI_AXES))
570   Объявляет — const float Beta = 32;
572   Объявляет — FSphericalGaussian Ref = ComputeRoughnessLobe(RefSceneMetadata);
573   Объявляет — FSphericalGaussian Neighbor = ComputeRoughnessLobe(NeighborSceneMetadata);
575   Объявляет — float InvSharpnessSum = rcp(Ref.Sharpness + Neighbor.Sharpness);
577   Если (BilateralSettings & BILATERAL_TOKOYASHI_LOBE)
578     Записывает в LobeSimilarity значение pow(2 * sqrt(Ref.Sharpness * Neighbor.Sharpness) * InvSharpnessSum, Beta)
580   Если (BilateralSettings & BILATERAL_TOKOYASHI_AXES)
581     Записывает в AxesSimilarity значение exp(-(Beta * (Ref.Sharpness * Neighbor.Sharpness) * InvSharpnessSum) * saturate(1 - dot(Ref.Axis, Neighbor.Axis)))
584 Если (BilateralSettings & BILATERAL_SHADING_MODEL)
586   Объявляет — FLATTEN if (RefSceneMetadata.ShadingModelID != NeighborSceneMetadata.ShadingModelID)
588   Возвращает 0.0
591 Возвращает PositionBilateralWeight * NormalBilateralWeight * LobeSimilarity * AxesSimilarity
```

<a id="sym-928286"></a>

## GetSignalWorldBluringRadius

Shaders/Private/ScreenSpaceDenoise/SSDSignalFramework.ush, строка 594 · function

```
float GetSignalWorldBluringRadius(FSSDSignalFrequency SampleFrequency,FSSDSampleSceneInfos SceneMetadata,FSSDSignalDomainKnowledge DomainKnowledge)
```

Границы Ctags с фрагментами · строки 594–622

```
597 Если (SampleFrequency.ClosestHitDistance == DENOISER_INVALID_HIT_DISTANCE)
599   Возвращает WORLD_RADIUS_INVALID
601 Иначе
601   Если (SampleFrequency.ClosestHitDistance == DENOISER_MISS_HIT_DISTANCE)
603     Возвращает WORLD_RADIUS_MISS
608 Объявляет — const float ClosestLightDistance = 0.001;
610 Объявляет — BRANCH if (DomainKnowledge.LightType == LIGHT_TYPE_DIRECTIONAL)
613 Возвращает DomainKnowledge.HitDistanceToWorldBluringRadius * SampleFrequency.ClosestHitDistance
615 Операция — else { return ComputeLightSampleWorldBluringRadius( GetTranslatedWorldPosition(SceneMetadata), DomainKnowledge.LightType, DomainKnowledge.Light, SampleFrequency.ClosestHitDistance); }
```

<a id="sym-928287"></a>

## GetSamplePenumbraSafe

Shaders/Private/ScreenSpaceDenoise/SSDSignalFramework.ush, строка 667 · function

```
float GetSamplePenumbraSafe(FSSDSignalSample Sample)
```

AST · строки 667–670

```
669 Возвращает (Sample.SampleCount > 0 ? Sample.MissCount / Sample.SampleCount : 1)
```

<a id="sym-928288"></a>

## GetSamplePenumbra

Shaders/Private/ScreenSpaceDenoise/SSDSignalFramework.ush, строка 673 · function

```
float GetSamplePenumbra(FSSDSignalSample Sample)
```

AST · строки 673–680

```
675 Если (1)
677   Возвращает GetSamplePenumbraSafe(Sample)
679 Возвращает Sample.MissCount / Sample.SampleCount
```

<a id="sym-928289"></a>

## ComputeSampleColorSH

Shaders/Private/ScreenSpaceDenoise/SSDSignalFramework.ush, строка 686 · function

```
FSSDSphericalHarmonicRGB ComputeSampleColorSH(FSSDSampleSceneInfos SampleSceneMetadata,FSSDSignalSample Sample,uint2 NeighborPixelCoord)
```

AST · строки 686–702

```
688 Объявляет — float2 RandSample = RandomSequenceCreate(uint3(NeighborPixelCoord, FrameIndex), 0, 1).Get2D();
690 Объявляет — float4 TangentDirection = CosineSampleHemisphere(RandSample);
691 Объявляет — float3 WorldDirection = TangentToWorld(TangentDirection.xyz, GetWorldNormal(SampleSceneMetadata));
693 Ветка препроцессора — #if SPHERICAL_HARMONIC_ORDER == 2
694   Объявляет — FSSDSphericalHarmonic SampleBasis = SHBasisFunction(WorldDirection);
695   Возвращает MulSH(SampleBasis, Sample.SceneColor.rgb)
697   Ветка препроцессора — #elif SPHERICAL_HARMONIC_ORDER == 3
698     Объявляет — FSSDSphericalHarmonic SampleBasis = SHBasisFunction3(WorldDirection);
699     Возвращает MulSH3(SampleBasis, Sample.SceneColor.rgb)
```

<a id="sym-928290"></a>

## GetPixelCoord

Shaders/Private/ScreenSpaceDenoise/SSDSpatialAccumulation.usf, строка 657 · function

```
uint2 GetPixelCoord(uint2 DispatchThreadId)
```

AST · строки 657–665

```
659 Объявляет — uint UpscaleFactorPow2 = UpscaleFactor * UpscaleFactor;
662 Объявляет — uint SubPixelId = View.StateFrameIndex & (UpscaleFactorPow2 - 1);
664 Возвращает DispatchThreadId * UpscaleFactor + uint2(SubPixelId & (UpscaleFactor - 1), SubPixelId / UpscaleFactor)
```

<a id="sym-928291"></a>

## SetBilateralPreset

Shaders/Private/ScreenSpaceDenoise/SSDSpatialAccumulation.usf, строка 808 · prototype

```
SetBilateralPreset(CONFIG_BILATERAL_PRESET,KernelConfig)
```

Вхождение вызова · строки 808–808

```
808 В теле другой функции вызывается SetBilateralPreset(CONFIG_BILATERAL_PRESET, /* inout */ KernelConfig). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928292"></a>

## ProjectSpecularLobeToScreenSpace

Shaders/Private/ScreenSpaceDenoise/SSDSpatialAccumulation.usf, строка 982 · prototype

```
ProjectSpecularLobeToScreenSpace(RefSceneMetadata,NormalizedScreenMajorAxis,InifinityMajorViewportRadius,InifinityMinorViewportRadius)
```

Вхождение вызова · строки 982–986

```
982 В теле другой функции вызывается ProjectSpecularLobeToScreenSpace( RefSceneMetadata, /* out */ NormalizedScreenMajorAxis, /* out */ InifinityMajorViewportRadius, /* out */ InifinityMinorViewportRadius). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928293"></a>

## AccumulateKernel

Shaders/Private/ScreenSpaceDenoise/SSDSpatialAccumulation.usf, строка 1058 · prototype

```
AccumulateKernel(KernelConfig,Signal_Textures_0,Signal_Textures_1,Signal_Textures_2,Signal_Textures_3,UncompressedAccumulators,CompressedAccumulators)
```

Вхождение вызова · строки 1058–1065

```
1058 В теле другой функции вызывается AccumulateKernel( KernelConfig, Signal_Textures_0, Signal_Textures_1, Signal_Textures_2, Signal_Textures_3, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928294"></a>

## AccumulateKernel

Shaders/Private/ScreenSpaceDenoise/SSDSpatialAccumulation.usf, строка 1079 · prototype

```
AccumulateKernel(KernelConfig,Signal_Textures_0,Signal_Textures_1,Signal_Textures_2,Signal_Textures_3,UncompressedAccumulators,CompressedAccumulators)
```

Вхождение вызова · строки 1079–1086

```
1079 В теле другой функции вызывается AccumulateKernel( KernelConfig, Signal_Textures_0, Signal_Textures_1, Signal_Textures_2, Signal_Textures_3, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928295"></a>

## SampleAndAccumulateCenterSampleAsItsOwnCluster

Shaders/Private/ScreenSpaceDenoise/SSDSpatialAccumulation.usf, строка 1098 · prototype

```
SampleAndAccumulateCenterSampleAsItsOwnCluster(KernelConfig,Signal_Textures_0,Signal_Textures_1,Signal_Textures_2,Signal_Textures_3,UncompressedAccumulators,CompressedAccumulators)
```

Вхождение вызова · строки 1098–1105

```
1098 В теле другой функции вызывается SampleAndAccumulateCenterSampleAsItsOwnCluster( KernelConfig, Signal_Textures_0, Signal_Textures_1, Signal_Textures_2, Signal_Textures_3, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928296"></a>

## CreateKernelConfig

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 208 · function

```
FSSDKernelConfig CreateKernelConfig()
```

AST с фрагментами · строки 208–294

```
210 Объявляет — FSSDKernelConfig KernelConfig;
211 Записывает в KernelConfig.SampleSet значение SAMPLE_SET_1X1
212 Записывает в KernelConfig.SampleSubSetId значение 0
213 Записывает в KernelConfig.BufferLayout значение SIGNAL_BUFFER_LAYOUT_UNINITIALIZED
214 Записывает в KernelConfig.MultiplexedSignalsPerSignalDomain значение SIGNAL_ARRAY_SIZE
215 Записывает в KernelConfig.NeighborToRefComputation значение NEIGHBOR_TO_REF_CACHE_WORLD_POSITION
216 Записывает в KernelConfig.RefSceneMetadataLayout значение METADATA_BUFFER_LAYOUT_DISABLED
217 Записывает в KernelConfig.RingCount значение 0
218 Записывает в KernelConfig.WorldBluringDistanceMultiplier значение 1.0
219 Записывает в KernelConfig.bUnroll значение false
220 Записывает в KernelConfig.bSampleKernelCenter значение false
221 Записывает в KernelConfig.bPreviousFrameMetadata значение false
222 Записывает в KernelConfig.bPreviousFrameRefMetadata значение false
223 Записывает в KernelConfig.BilateralDistanceComputation значение SIGNAL_WORLD_FREQUENCY_MIN_METADATA
224 Записывает в KernelConfig.bDescOrder значение false
225 Записывает в KernelConfig.bNormalizeSample значение false
226 Записывает в KernelConfig.bMinSamplePairInvFrequency значение false
227 Записывает в KernelConfig.bMaxWithRefBilateralDistance значение false
228 Записывает в KernelConfig.bComputeSampleColorSH значение false
229 Записывает в KernelConfig.bClampUVPerMultiplexedSignal значение false
232 Вызывает UNROLL_N(SIGNAL_ARRAY_SIZE)
233 Цикл — for (uint MultiplexId = 0; MultiplexId < SIGNAL_ARRAY_SIZE; MultiplexId++)
235   Записывает в KernelConfig.BufferColorSpace[MultiplexId] значение STANDARD_BUFFER_COLOR_SPACE
236   Записывает в KernelConfig.AccumulatorColorSpace[MultiplexId] значение STANDARD_BUFFER_COLOR_SPACE
237   Записывает в KernelConfig.BilateralSettings[MultiplexId] значение 0x0000
242 Записывает в KernelConfig.BufferSizeAndInvSize значение float4(0, 0, 0, 0)
243 Записывает в KernelConfig.BufferBilinearUVMinMax значение float4(0, 0, 0, 0)
244 Записывает в KernelConfig.KernelSpreadFactor значение 1
245 Записывает в KernelConfig.HarmonicPeriode значение 1.0
248 Вызывает UNROLL_N(SIGNAL_ARRAY_SIZE)
249 Цикл — for (uint MultiplexId = 0; MultiplexId < SIGNAL_ARRAY_SIZE; MultiplexId++)
251   Записывает в KernelConfig.PerSignalUVMinMax[MultiplexId] значение 0.0
256 Записывает в KernelConfig.BoxKernelRadius значение 1
257 Записывает в KernelConfig.SampleCount значение 1
258 Записывает в KernelConfig.BufferUV значение 0.0
259 Записывает в KernelConfig.CompressedRefSceneMetadata значение CreateCompressedSceneInfos()
260 Записывает в KernelConfig.RefBufferUV значение 0.0
261 Записывает в KernelConfig.bForceKernelCenterAccumulation значение false
262 Записывает в KernelConfig.bForceAllAccumulation значение false
263 Записывает в KernelConfig.bIsDynamicPixel значение false
264 Записывает в KernelConfig.SampleTrackId значение 0
265 Записывает в KernelConfig.MajorAxis значение 0.0
266 Записывает в KernelConfig.MajorPixelRadius значение 0.0
267 Записывает в KernelConfig.MinorPixelRadius значение 0.0
268 Записывает в KernelConfig.HammersleySeed значение 0
271 Вызывает UNROLL_N(SIGNAL_ARRAY_SIZE)
272 Цикл — for (uint MultiplexId = 0; MultiplexId < SIGNAL_ARRAY_SIZE; MultiplexId++)
274   Записывает в KernelConfig.RefBilateralDistance[MultiplexId] значение 0.0
279 Вызывает UNROLL_N(2)
280 Цикл — for (uint RandomSignalId = 0; RandomSignalId < 1; RandomSignalId++)
282   Записывает в KernelConfig.Randoms[RandomSignalId] значение 0.0
286 Ветка препроцессора — #if DEBUG_OUTPUT
288   Записывает в KernelConfig.DebugPixelPosition значение 0
289   Записывает в KernelConfig.DebugEventCounter значение 0
293 Возвращает KernelConfig
```

<a id="sym-928297"></a>

## SetBilateralPreset

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 297 · function

```
void SetBilateralPreset(uint BilateralPresetId,inout FSSDKernelConfig KernelConfig)
```

AST с фрагментами · строки 297–389

```
299 Если (BilateralPresetId == BILATERAL_PRESET_MONOCHROMATIC_PENUMBRA)
301   Вызывает UNROLL_N(SIGNAL_ARRAY_SIZE)
302   Цикл — for (uint MultiplexId = 0; MultiplexId < SIGNAL_ARRAY_SIZE; MultiplexId++)
307     Записывает в KernelConfig.BilateralSettings[MultiplexId] значение BILATERAL_POSITION_BASED(5) | BILATERAL_NORMAL
310 Иначе
310   Если (BilateralPresetId == BILATERAL_PRESET_POLYCHROMATIC_PENUMBRA)
313     Записывает в KernelConfig.BilateralSettings[0] значение BILATERAL_POSITION_BASED(5) | BILATERAL_NORMAL
316     Ветка препроцессора — #if SIGNAL_ARRAY_SIZE > 1
317       Записывает в KernelConfig.BilateralSettings[1] значение BILATERAL_POSITION_BASED(5) | BILATERAL_TOKOYASHI
320   Иначе
320     Если (BilateralPresetId == BILATERAL_PRESET_REFLECTIONS)
324       Записывает в KernelConfig.BilateralSettings[0] значение BILATERAL_TOKOYASHI
326       Ветка препроцессора — #if SIGNAL_ARRAY_SIZE > 1
328         Записывает в KernelConfig.BilateralSettings[1] значение KernelConfig.BilateralSettings[0]
331     Иначе
331       Если (BilateralPresetId == BILATERAL_PRESET_REFLECTIONS_1SPP)
335         Записывает в KernelConfig.BilateralSettings[0] значение BILATERAL_TOKOYASHI_LOBE
337       Иначе
337         Если (BilateralPresetId == BILATERAL_PRESET_REFLECTIONS_TAA)
341           Записывает в KernelConfig.BilateralSettings[0] значение BILATERAL_POSITION_BASED(1) | BILATERAL_TOKOYASHI
343           Ветка препроцессора — #if SIGNAL_ARRAY_SIZE > 1
345             Записывает в KernelConfig.BilateralSettings[1] значение KernelConfig.BilateralSettings[0]
348         Иначе
348           Если (BilateralPresetId == BILATERAL_PRESET_DIFFUSE)
351             Записывает в KernelConfig.BilateralSettings[0] значение BILATERAL_POSITION_BASED(2) | BILATERAL_NORMAL
353             Ветка препроцессора — #if SIGNAL_ARRAY_SIZE > 1
355               Записывает в KernelConfig.BilateralSettings[1] значение KernelConfig.BilateralSettings[0]
358           Иначе
358             Если (BilateralPresetId == BILATERAL_PRESET_SPHERICAL_HARMONIC)
361               Записывает в KernelConfig.BilateralSettings[0] значение BILATERAL_POSITION_BASED(2)
363             Иначе
363               Если (BilateralPresetId == BILATERAL_PRESET_PROBE_HIERARCHY)
366                 Записывает в KernelConfig.BilateralSettings[0] значение BILATERAL_POSITION_BASED(1) | BILATERAL_SHADING_MODEL
368               Иначе
368                 Если (BilateralPresetId == BILATERAL_PRESET_AO)
371                   Записывает в KernelConfig.BilateralSettings[0] значение BILATERAL_POSITION_BASED(4) | BILATERAL_NORMAL
373                   Ветка препроцессора — #if SIGNAL_ARRAY_SIZE > 1
375                     Записывает в KernelConfig.BilateralSettings[1] значение KernelConfig.BilateralSettings[0]
378                 Иначе
378                   Если (BilateralPresetId == BILATERAL_PRESET_AO_HISTORY)
381                     Записывает в KernelConfig.BilateralSettings[0] значение BILATERAL_POSITION_BASED(2) | BILATERAL_NORMAL
384                     Ветка препроцессора — #if SIGNAL_ARRAY_SIZE > 1
386                       Записывает в KernelConfig.BilateralSettings[1] значение KernelConfig.BilateralSettings[0]
```

<a id="sym-928298"></a>

## ComputeRefBufferUV

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 401 · function

```
ISOLATE float2 ComputeRefBufferUV(FSSDKernelConfig KernelConfig)
```

AST · строки 401–427

```
403 Если (KernelConfig.bPreviousFrameMetadata)
406   Возвращает KernelConfig.RefBufferUV
408 Иначе
408   Если (KernelConfig.SampleSet == SAMPLE_SET_HEXAWEB)
411     Возвращает KernelConfig.RefBufferUV
413   Иначе
413     Если (KernelConfig.SampleSet == SAMPLE_SET_STACKOWIAK_4_SETS)
415       Объявляет — uint SampleTrackId = KernelConfig.SampleTrackId;
419       Объявляет — float2 SampleOffset = float2( SampleTrackId & 0x1 ? 0.5 : -0.5, SampleTrackId & 0x2 ? 0.5 : -0.5);
423       Возвращает KernelConfig.BufferUV + SampleOffset * KernelConfig.BufferSizeAndInvSize.zw
426 Возвращает KernelConfig.BufferUV
```

<a id="sym-928299"></a>

## UncompressRefSceneMetadata

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 431 · function

```
ISOLATE FSSDSampleSceneInfos UncompressRefSceneMetadata(FSSDKernelConfig KernelConfig)
```

AST · строки 431–451

```
434 Объявляет — float2 RefBufferUV = ComputeRefBufferUV(KernelConfig);
436 Объявляет — float2 ScreenPos;
437 Если (KernelConfig.bPreviousFrameMetadata)
439   Записывает в ScreenPos значение RefBufferUV * PrevSceneBufferUVToScreenPosition.xy + PrevSceneBufferUVToScreenPosition.zw
441 Иначе
443   Записывает в ScreenPos значение DenoiserBufferUVToScreenPosition(RefBufferUV)
447 Возвращает UncompressSampleSceneInfo( KernelConfig.RefSceneMetadataLayout, KernelConfig.bPreviousFrameRefMetadata, ScreenPos, KernelConfig.CompressedRefSceneMetadata)
```

<a id="sym-928300"></a>

## UncompressSampleSceneMetadata

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 454 · function

```
FSSDSampleSceneInfos UncompressSampleSceneMetadata(FSSDKernelConfig KernelConfig,float2 SampleBufferUV,FSSDCompressedSceneInfos CompressedSampleSceneMetadata)
```

AST · строки 454–473

```
459 Объявляет — float2 ScreenPos;
460 Если (KernelConfig.bPreviousFrameMetadata)
462   Записывает в ScreenPos значение SampleBufferUV * PrevSceneBufferUVToScreenPosition.xy + PrevSceneBufferUVToScreenPosition.zw
464 Иначе
466   Записывает в ScreenPos значение DenoiserBufferUVToScreenPosition(SampleBufferUV)
469 Возвращает UncompressSampleSceneInfo( CONFIG_METADATA_BUFFER_LAYOUT, KernelConfig.bPreviousFrameMetadata, ScreenPos, CompressedSampleSceneMetadata)
```

<a id="sym-928301"></a>

## ComputeVectorFromNeighborToRef

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 475 · function

```
float3 ComputeVectorFromNeighborToRef(FSSDKernelConfig KernelConfig,FSSDSampleSceneInfos RefSceneMetadata,FSSDSampleSceneInfos NeighborSceneMetadata)
```

AST · строки 475–511

```
480 Объявляет — float RefWorldDepth = GetWorldDepth(RefSceneMetadata);
481 Объявляет — float NeighborWorldDepth = GetWorldDepth(NeighborSceneMetadata);
483 Если (KernelConfig.NeighborToRefComputation == NEIGHBOR_TO_REF_LOWEST_VGPR_PRESSURE)
486   Объявляет — float2 RefScreenPos = RefSceneMetadata.ScreenPosition;
487   Объявляет — float3 RefClipPosition = float3(GetScreenPositionForProjectionType(RefScreenPos, RefWorldDepth), RefWorldDepth);
489   Объявляет — float2 NeighborScreenPos = NeighborSceneMetadata.ScreenPosition;
490   Объявляет — float3 NeighborClipPosition = float3(GetScreenPositionForProjectionType(NeighborScreenPos, NeighborWorldDepth), NeighborWorldDepth);
492   Ветка препроцессора — #if CONFIG_USE_VIEW_SPACE
493     Объявляет — float3 NeighborToRefVector = mul(float4(RefClipPosition - NeighborClipPosition, 0), GetScreenToViewDistanceMatrix()).xyz;
494     Ветка препроцессора — #else
495       Объявляет — float3 NeighborToRefVector = mul(float4(RefClipPosition - NeighborClipPosition, 0), View.ScreenToTranslatedWorld).xyz;
498   Возвращает NeighborToRefVector
500 Иначе
502   Объявляет — float3 NeighborToRefWorldVector = GetTranslatedWorldPosition(RefSceneMetadata) - GetTranslatedWorldPosition(NeighborSceneMetadata);
505   Ветка препроцессора — #if CONFIG_USE_VIEW_SPACE
506     Возвращает mul(float4(NeighborToRefWorldVector, 0), View.TranslatedWorldToView).xyz
509   Возвращает NeighborToRefWorldVector
```

<a id="sym-928302"></a>

## TransformSignalSampleForAccumulation

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 516 · function

```
FSSDSignalSample TransformSignalSampleForAccumulation(FSSDKernelConfig KernelConfig,uint MultiplexId,FSSDSampleSceneInfos SampleSceneMetadata,FSSDSignalSample Sample,uint2 SamplePixelCoord)
```

AST · строки 516–541

```
524 Ветка препроцессора — #if (!FORCE_IDENTICAL_COLOR_SPACE)
526   Записывает в Sample значение TransformSignal( Sample, /* SrcBasis = */ KernelConfig.BufferColorSpace[MultiplexId], /* DestBasis = */ KernelConfig.AccumulatorColorSpace[MultiplexId])
533 Ветка препроцессора — #if COMPILE_SIGNAL_COLOR_SH && COMPILE_SIGNAL_COLOR
534   Если (KernelConfig.bComputeSampleColorSH)
536     Записывает в Sample.ColorSH значение ComputeSampleColorSH(SampleSceneMetadata, Sample, SamplePixelCoord)
540 Возвращает Sample
```

<a id="sym-928303"></a>

## ComputeSignalBatchIdFromSignalMultiplexId

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 544 · function

```
uint ComputeSignalBatchIdFromSignalMultiplexId(FSSDKernelConfig KernelConfig,const uint SignalMultiplexId)
```

AST · строки 544–547

```
546 Возвращает SignalMultiplexId / KernelConfig.MultiplexedSignalsPerSignalDomain
```

<a id="sym-928304"></a>

## IsOutsideViewport

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 550 · function

```
bool IsOutsideViewport(FSSDKernelConfig KernelConfig,float2 SampleBufferUV)
```

AST · строки 550–553

```
552 Возвращает any(or(SampleBufferUV < KernelConfig.BufferBilinearUVMinMax.xy, SampleBufferUV > KernelConfig.BufferBilinearUVMinMax.zw))
```

<a id="sym-928305"></a>

## SampleMultiplexedSignals

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 556 · function

```
void SampleMultiplexedSignals(FSSDKernelConfig KernelConfig,FSSDTexture2D SignalBuffer0,FSSDTexture2D SignalBuffer1,FSSDTexture2D SignalBuffer2,FSSDTexture2D SignalBuffer3,float2 SampleBufferUV,out FSSDCompressedSceneInfos OutCompressedSampleSceneMetadata,out FSSDCompressedMultiplexedSample OutCompressedMultiplexedSamples)
```

AST · строки 556–580

```
566 Объявляет — uint2 PixelCoord = BufferUVToBufferPixelCoord(SampleBufferUV);
568 Записывает в OutCompressedSampleSceneMetadata значение SampleCompressedSceneMetadata( KernelConfig.bPreviousFrameMetadata, SampleBufferUV, PixelCoord)
572 Записывает в OutCompressedMultiplexedSamples значение SampleCompressedMultiplexedSignals( SignalBuffer0, SignalBuffer1, SignalBuffer2, SignalBuffer3, GlobalPointClampedSampler, SampleBufferUV, PixelCoord)
```

<a id="sym-928306"></a>

## UncompressMultiplexedSignals

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 583 · function

```
void UncompressMultiplexedSignals(FSSDKernelConfig KernelConfig,float2 SampleBufferUV,FSSDCompressedMultiplexedSample CompressedMultiplexedSamples,out FSSDSignalArray MultiplexedSamples,out FSSDSignalFrequencyArray MultiplexedFrequencies)
```

AST с фрагментами · строки 583–613

```
591 Вызывает DecodeMultiplexedSignals( KernelConfig.BufferLayout, /* MultiplexedSampleId = */ 0, KernelConfig.bNormalizeSample, CompressedMultiplexedSamples, /* out */ MultiplexedSamples, /* out */ MultiplexedFrequencies)
599 Если (KernelConfig.bClampUVPerMultiplexedSignal)
601   Вызывает UNROLL_N(SIGNAL_ARRAY_SIZE)
602   Цикл — for (uint SignalMultiplexId = 0; SignalMultiplexId < SIGNAL_ARRAY_SIZE; SignalMultiplexId++)
604     Объявляет — bool bInvalidSample = any(SampleBufferUV != clamp( SampleBufferUV, KernelConfig.PerSignalUVMinMax[SignalMultiplexId].xy, KernelConfig.PerSignalUVMinMax[SignalMultiplexId].zw));
607     Если (bInvalidSample)
609       Записывает в MultiplexedSamples.Array[SignalMultiplexId] значение CreateSignalSampleFromScalarValue(0.0)
```

<a id="sym-928307"></a>

## AccumulateSampledMultiplexedSignals

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 616 · function

```
void AccumulateSampledMultiplexedSignals(FSSDKernelConfig KernelConfig,inout FSSDSignalAccumulatorArray UncompressedAccumulators,inout FSSDCompressedSignalAccumulatorArray CompressedAccumulators,FSSDSampleSceneInfos RefSceneMetadata,float2 SampleBufferUV,FSSDSampleSceneInfos SampleSceneMetadata,FSSDSignalArray MultiplexedSamples,FSSDSignalFrequencyArray MultiplexedFrequencies,float KernelSampleWeight,const bool bForceSample,bool bIsOutsideFrustum)
```

AST с фрагментами · строки 616–784

```
630 Объявляет — float RefPixelWorldBluringRadius = ComputeWorldBluringRadiusCausedByPixelSize(RefSceneMetadata);
632 Ветка препроцессора — #if CONFIG_ACCUMULATOR_VGPR_COMPRESSION != ACCUMULATOR_COMPRESSION_DISABLED
633   Объявляет — FSSDSignalAccumulatorArray Accumulators = UncompressAccumulatorArray(CompressedAccumulators, CONFIG_ACCUMULATOR_VGPR_COMPRESSION);
637 Объявляет — float3 NeighborToRefVector = ComputeVectorFromNeighborToRef( KernelConfig, RefSceneMetadata, SampleSceneMetadata);
642 Ветка препроцессора — #if DEBUG_OUTPUT && 0
643   Если (KernelConfig.DebugEventCounter)
645     Объявляет — float4 A = float4( RefSceneMetadata.WorldDepth, SampleSceneMetadata.WorldDepth, length(NeighborToRefVector) / RefPixelWorldBluringRadius, KernelConfig.bPreviousFrameMetadata);
651     Объявляет — float4 B = float4( DenoiserBufferUVToScreenPosition(SampleBufferUV) * 0.5 + 0.5, 0, 0);
656     Объявляет — float4 C = float4( 100 * abs(RefSceneMetadata.WorldDepth - SampleSceneMetadata.WorldDepth), 0, 0, 0);
662     Объявляет — float4 D = float4( length(RefSceneMetadata.TranslatedWorldPosition - SampleSceneMetadata.TranslatedWorldPosition), abs(RefSceneMetadata.WorldDepth - SampleSceneMetadata.WorldDepth), length(RefSceneMetadata.ScreenPosition - SampleSceneMetadata.ScreenPosition), 0);
668     Записывает в DebugOutput[KernelConfig.DebugPixelPosition] значение A
670     Записывает в KernelConfig.DebugEventCounter значение 0
674 Вызывает UNROLL_N(SIGNAL_ARRAY_SIZE)
675 Цикл — for (uint SignalMultiplexId = 0; SignalMultiplexId < SIGNAL_ARRAY_SIZE; SignalMultiplexId++)
678   Объявляет — const uint BatchedSignalId = ComputeSignalBatchIdFromSignalMultiplexId(KernelConfig, SignalMultiplexId);
681   Объявляет — FSSDSignalDomainKnowledge DomainKnowledge = GetSignalDomainKnowledge(BatchedSignalId);
684   Объявляет — uint2 NeighborPixelCoord = floor(SampleBufferUV * KernelConfig.BufferSizeAndInvSize.xy);
687   Объявляет — FSSDSignalSample Sample = MultiplexedSamples.Array[SignalMultiplexId];
688   Записывает в Sample значение TransformSignalSampleForAccumulation(KernelConfig, SignalMultiplexId, SampleSceneMetadata, Sample, NeighborPixelCoord)
691   Объявляет — FSSDSignalFrequency SampleFrequency = MultiplexedFrequencies.Array[SignalMultiplexId];
694   Объявляет — float SamplePixelWorldBluringRadius = ComputeWorldBluringRadiusCausedByPixelSize(SampleSceneMetadata);
697   Объявляет — float SignalConvolutionBluringRadius = GetSignalWorldBluringRadius(SampleFrequency, SampleSceneMetadata, DomainKnowledge);
700   Если (KernelConfig.BilateralDistanceComputation == SIGNAL_WORLD_FREQUENCY_PRECOMPUTED_BLURING_RADIUS)
702     Записывает в SignalConvolutionBluringRadius значение SampleFrequency.WorldBluringRadius
706   Объявляет — float FinalWorldBluringDistance = -1;
707   Если (KernelConfig.BilateralDistanceComputation == SIGNAL_WORLD_FREQUENCY_REF_METADATA_ONLY)
709     Записывает в FinalWorldBluringDistance значение AmendWorldBluringRadiusCausedByPixelSize( RefPixelWorldBluringRadius)
712   Иначе
712     Если (KernelConfig.BilateralDistanceComputation == SIGNAL_WORLD_FREQUENCY_SAMPLE_METADATA_ONLY)
714       Записывает в FinalWorldBluringDistance значение AmendWorldBluringRadiusCausedByPixelSize( SamplePixelWorldBluringRadius)
717     Иначе
717       Если (KernelConfig.BilateralDistanceComputation == SIGNAL_WORLD_FREQUENCY_MIN_METADATA)
719         Записывает в FinalWorldBluringDistance значение AmendWorldBluringRadiusCausedByPixelSize( min(SamplePixelWorldBluringRadius, RefPixelWorldBluringRadius))
722       Иначе
722         Если ( KernelConfig.BilateralDistanceComputation == SIGNAL_WORLD_FREQUENCY_HIT_DISTANCE || KernelConfig.BilateralDistanceComputation == SIGNAL_WORLD_FREQUENCY_PRECOMPUTED_BLURING_RADIUS)
726           Записывает в FinalWorldBluringDistance значение SignalConvolutionBluringRadius
728         Иначе
728           Если (KernelConfig.BilateralDistanceComputation == SIGNAL_WORLD_FREQUENCY_HARMONIC)
730             Записывает в FinalWorldBluringDistance значение AmendWorldBluringRadiusCausedByPixelSize( RefPixelWorldBluringRadius) * KernelConfig.HarmonicPeriode
734   Обновляет FinalWorldBluringDistance операцией *= с KernelConfig.WorldBluringDistanceMultiplier
736   Если (KernelConfig.bMaxWithRefBilateralDistance)
738     Записывает в FinalWorldBluringDistance значение min(FinalWorldBluringDistance, KernelConfig.RefBilateralDistance[SignalMultiplexId])
742   Объявляет — float BilateralWeight = ComputeBilateralWeight( KernelConfig.BilateralSettings[SignalMultiplexId], FinalWorldBluringDistance, DomainKnowledge, RefSceneMetadata, SampleSceneMetadata, NeighborToRefVector);
750   Объявляет — FSSDSampleAccumulationInfos SampleInfos;
751   Записывает в SampleInfos.Sample значение Sample
752   Записывает в SampleInfos.Frequency значение SampleFrequency
753   Записывает в SampleInfos.FinalWeight значение KernelSampleWeight * BilateralWeight
754   Записывает в SampleInfos.InvFrequency значение SignalConvolutionBluringRadius
756   Если (bForceSample || KernelConfig.bForceAllAccumulation)
758     Записывает в SampleInfos.FinalWeight значение 1
762   Объявляет — FLATTEN if (SampleInfos.Sample.SampleCount != 0 && !bIsOutsideFrustum)
765   Ветка препроцессора — #if CONFIG_ACCUMULATOR_VGPR_COMPRESSION == ACCUMULATOR_COMPRESSION_DISABLED
767     Вызывает AccumulateSample( /* inout */ UncompressedAccumulators.Array[SignalMultiplexId], SampleInfos)
771     Ветка препроцессора — #else
773       Вызывает AccumulateSample( /* inout */ Accumulators.Array[SignalMultiplexId], SampleInfos)
781 Ветка препроцессора — #if CONFIG_ACCUMULATOR_VGPR_COMPRESSION != ACCUMULATOR_COMPRESSION_DISABLED
782   Записывает в CompressedAccumulators значение CompressAccumulatorArray(Accumulators, CONFIG_ACCUMULATOR_VGPR_COMPRESSION)
```

<a id="sym-928308"></a>

## SampleAndAccumulateMultiplexedSignals

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 790 · function

```
void SampleAndAccumulateMultiplexedSignals(FSSDKernelConfig KernelConfig,FSSDTexture2D SignalBuffer0,FSSDTexture2D SignalBuffer1,FSSDTexture2D SignalBuffer2,FSSDTexture2D SignalBuffer3,inout FSSDSignalAccumulatorArray UncompressedAccumulators,inout FSSDCompressedSignalAccumulatorArray CompressedAccumulators,float2 SampleBufferUV,float KernelSampleWeight,const bool bForceSample)
```

AST с фрагментами · строки 790–849

```
803 Объявляет — bool bIsOutsideFrustum = IsOutsideViewport(KernelConfig, SampleBufferUV);
805 Объявляет — FSSDCompressedSceneInfos CompressedSampleSceneMetadata;
806 Объявляет — FSSDCompressedMultiplexedSample CompressedMultiplexedSamples;
809 Операция — ISOLATE { SampleMultiplexedSignals( KernelConfig, SignalBuffer0, SignalBuffer1, SignalBuffer2, SignalBuffer3, SampleBufferUV, /* out */ CompressedSampleSceneMetadata, /* out */ CompressedMultiplexedSamples)
```

<a id="sym-928309"></a>

## SampleAndAccumulateMultiplexedSignalsPair

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 851 · function

```
void SampleAndAccumulateMultiplexedSignalsPair(FSSDKernelConfig KernelConfig,FSSDTexture2D SignalBuffer0,FSSDTexture2D SignalBuffer1,FSSDTexture2D SignalBuffer2,FSSDTexture2D SignalBuffer3,inout FSSDSignalAccumulatorArray UncompressedAccumulators,inout FSSDCompressedSignalAccumulatorArray CompressedAccumulators,float2 SampleBufferUV[2],float KernelSampleWeight)
```

AST файла с фрагментами · строки 851–982

```
862 Объявляет — FSSDCompressedSceneInfos CompressedSampleSceneMetadata[2];
863 Объявляет — FSSDCompressedMultiplexedSample CompressedMultiplexedSamples[2];
864 Объявляет — bool bIsOutsideFrustum[2];
867 Операция — ISOLATE { UNROLL_N(2) for (uint PairFetchId = 0; PairFetchId < 2; PairFetchId++) { // Stores in SGPR whether this sample is outside the viewport, to avoid VGPR pressure to // avoid keeping SampleBufferUV after texture fetches. bIsOutsideFrustum[PairFetchId] = IsOutsideViewport(KernelConfig, SampleBufferUV[PairFetchId]); SampleMultiplexedSignals( KernelConfig, SignalBuffer0, SignalBuffer1, SignalBuffer2, SignalBuffer3, SampleBufferUV[PairFetchId], /* out */ CompressedSampleSceneMetadata[PairFetchId], /* out */ CompressedMultiplexedSamples[PairFetchId]); } } // Accumulate the samples, giving full freedom for shader compiler scheduler to put instructions in most optimal way. { // Uncompress the multiplexed signal. FSSDSignalArray MultiplexedSamples[2]; FSSDSignalFrequencyArray MultiplexedFrequencies[2]; UNROLL_N(2) for (uint PairUncompressId = 0; PairUncompressId < 2; PairUncompressId++) { UncompressMultiplexedSignals( KernelConfig, SampleBufferUV[PairUncompressId], CompressedMultiplexedSamples[PairUncompressId], /* out */ MultiplexedSamples[PairUncompressId], /* out */ MultiplexedFrequencies[PairUncompressId]); } // Take the min inverse frequency per signal if desired. if (KernelConfig.bMinSamplePairInvFrequency) { UNROLL_N(SIGNAL_ARRAY_SIZE) for (uint SignalMultiplexId = 0; SignalMultiplexId < SIGNAL_ARRAY_SIZE; SignalMultiplexId++) { float MinInvFrequency = min( MultiplexedFrequencies[0].Array[SignalMultiplexId].WorldBluringRadius, MultiplexedFrequencies[1].Array[SignalMultiplexId].WorldBluringRadius); FLATTEN if (MinInvFrequency > 0) { MultiplexedFrequencies[0].Array[SignalMultiplexId].WorldBluringRadius = MinInvFrequency; MultiplexedFrequencies[1].Array[SignalMultiplexId].WorldBluringRadius = MinInvFrequency; } } } FSSDSampleSceneInfos RefSceneMetadata = UncompressRefSceneMetadata(KernelConfig); UNROLL_N(2) for (uint PairAccumulateId = 0; PairAccumulateId < 2; PairAccumulateId++) { FSSDSampleSceneInfos SampleSceneMetadata = UncompressSampleSceneMetadata( KernelConfig, SampleBufferUV[PairAccumulateId], CompressedSampleSceneMetadata[PairAccumulateId]); AccumulateSampledMultiplexedSignals( KernelConfig, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators, RefSceneMetadata, SampleBufferUV[PairAccumulateId], SampleSceneMetadata, MultiplexedSamples[PairAccumulateId], MultiplexedFrequencies[PairAccumulateId], KernelSampleWeight, /* bForceSample = */ false, bIsOutsideFrustum[PairAccumulateId]); } } } // SampleAndAccumulateMultiplexedSignalsPair() void StartAccumulatingCluster( FSSDKernelConfig KernelConfig, inout FSSDSignalAccumulatorArray UncompressedAccumulators, inout FSSDCompressedSignalAccumulatorArray CompressedAccumulators, FSSDSampleClusterInfo ClusterInfo) { FSSDSampleSceneInfos RefSceneMetadata = UncompressRefSceneMetadata(KernelConfig)
955 Ветка препроцессора — #if CONFIG_ACCUMULATOR_VGPR_COMPRESSION != ACCUMULATOR_COMPRESSION_DISABLED
956   Объявляет — FSSDSignalAccumulatorArray Accumulators = UncompressAccumulatorArray(CompressedAccumulators, CONFIG_ACCUMULATOR_VGPR_COMPRESSION);
959 Вызывает UNROLL_N(SIGNAL_ARRAY_SIZE)
960 Цикл — for (uint SignalMultiplexId = 0; SignalMultiplexId < SIGNAL_ARRAY_SIZE; SignalMultiplexId++)
962   Ветка препроцессора — #if CONFIG_ACCUMULATOR_VGPR_COMPRESSION == ACCUMULATOR_COMPRESSION_DISABLED
964     Вызывает StartAccumulatingCluster( RefSceneMetadata, /* inout */ UncompressedAccumulators.Array[SignalMultiplexId], ClusterInfo)
969     Ветка препроцессора — #else
971       Вызывает StartAccumulatingCluster( RefSceneMetadata, /* inout */ Accumulators.Array[SignalMultiplexId], ClusterInfo)
979 Ветка препроцессора — #if CONFIG_ACCUMULATOR_VGPR_COMPRESSION != ACCUMULATOR_COMPRESSION_DISABLED
980   Записывает в CompressedAccumulators значение CompressAccumulatorArray(Accumulators, CONFIG_ACCUMULATOR_VGPR_COMPRESSION)
```

<a id="sym-928310"></a>

## StartAccumulatingCluster

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 947 · function

```
void StartAccumulatingCluster(FSSDKernelConfig KernelConfig,inout FSSDSignalAccumulatorArray UncompressedAccumulators,inout FSSDCompressedSignalAccumulatorArray CompressedAccumulators,FSSDSampleClusterInfo ClusterInfo)
```

AST с фрагментами · строки 947–982

```
953 Объявляет — FSSDSampleSceneInfos RefSceneMetadata = UncompressRefSceneMetadata(KernelConfig);
955 Ветка препроцессора — #if CONFIG_ACCUMULATOR_VGPR_COMPRESSION != ACCUMULATOR_COMPRESSION_DISABLED
956   Объявляет — FSSDSignalAccumulatorArray Accumulators = UncompressAccumulatorArray(CompressedAccumulators, CONFIG_ACCUMULATOR_VGPR_COMPRESSION);
959 Вызывает UNROLL_N(SIGNAL_ARRAY_SIZE)
960 Цикл — for (uint SignalMultiplexId = 0; SignalMultiplexId < SIGNAL_ARRAY_SIZE; SignalMultiplexId++)
962   Ветка препроцессора — #if CONFIG_ACCUMULATOR_VGPR_COMPRESSION == ACCUMULATOR_COMPRESSION_DISABLED
964     Вызывает StartAccumulatingCluster( RefSceneMetadata, /* inout */ UncompressedAccumulators.Array[SignalMultiplexId], ClusterInfo)
969     Ветка препроцессора — #else
971       Вызывает StartAccumulatingCluster( RefSceneMetadata, /* inout */ Accumulators.Array[SignalMultiplexId], ClusterInfo)
979 Ветка препроцессора — #if CONFIG_ACCUMULATOR_VGPR_COMPRESSION != ACCUMULATOR_COMPRESSION_DISABLED
980   Записывает в CompressedAccumulators значение CompressAccumulatorArray(Accumulators, CONFIG_ACCUMULATOR_VGPR_COMPRESSION)
```

<a id="sym-928311"></a>

## DijestAccumulatedClusterSamples

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 984 · function

```
void DijestAccumulatedClusterSamples(inout FSSDSignalAccumulatorArray UncompressedAccumulators,inout FSSDCompressedSignalAccumulatorArray CompressedAccumulators,uint RingId,uint SampleCount)
```

AST с фрагментами · строки 984–1014

```
989 Ветка препроцессора — #if CONFIG_ACCUMULATOR_VGPR_COMPRESSION != ACCUMULATOR_COMPRESSION_DISABLED
990   Объявляет — FSSDSignalAccumulatorArray Accumulators = UncompressAccumulatorArray(CompressedAccumulators, CONFIG_ACCUMULATOR_VGPR_COMPRESSION);
993 Вызывает UNROLL_N(SIGNAL_ARRAY_SIZE)
994 Цикл — for (uint SignalMultiplexId = 0; SignalMultiplexId < SIGNAL_ARRAY_SIZE; SignalMultiplexId++)
996   Ветка препроцессора — #if CONFIG_ACCUMULATOR_VGPR_COMPRESSION == ACCUMULATOR_COMPRESSION_DISABLED
998     Вызывает DijestAccumulatedClusterSamples( /* inout */ UncompressedAccumulators.Array[SignalMultiplexId], RingId, SampleCount)
1002     Ветка препроцессора — #else
1004       Вызывает DijestAccumulatedClusterSamples( /* inout */ Accumulators.Array[SignalMultiplexId], RingId, SampleCount)
1011 Ветка препроцессора — #if CONFIG_ACCUMULATOR_VGPR_COMPRESSION != ACCUMULATOR_COMPRESSION_DISABLED
1012   Записывает в CompressedAccumulators значение CompressAccumulatorArray(Accumulators, CONFIG_ACCUMULATOR_VGPR_COMPRESSION)
```

<a id="sym-928312"></a>

## SampleAndAccumulateCenterSampleAsItsOwnCluster

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 1016 · function

```
void SampleAndAccumulateCenterSampleAsItsOwnCluster(FSSDKernelConfig KernelConfig,FSSDTexture2D SignalBuffer0,FSSDTexture2D SignalBuffer1,FSSDTexture2D SignalBuffer2,FSSDTexture2D SignalBuffer3,inout FSSDSignalAccumulatorArray UncompressedAccumulators,inout FSSDCompressedSignalAccumulatorArray CompressedAccumulators)
```

AST · строки 1016–1052

```
1025 Объявляет — const uint RingId = 0;
1027 Объявляет — FSSDSampleClusterInfo ClusterInfo;
1028 Записывает в ClusterInfo.OutterBoundaryRadius значение (RingId + 1) * KernelConfig.KernelSpreadFactor
1030 Вызывает StartAccumulatingCluster( KernelConfig, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators, ClusterInfo)
1036 Вызывает SampleAndAccumulateMultiplexedSignals( KernelConfig, SignalBuffer0, SignalBuffer1, SignalBuffer2, SignalBuffer3, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators, KernelConfig.BufferUV, /* KernelSampleWeight = */ 1.0, /* bForceSample = */ KernelConfig.bForceKernelCenterAccumulation)
1048 Вызывает DijestAccumulatedClusterSamples( /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators, RingId, /* SampleCount = */ 1)
```

<a id="sym-928313"></a>

## AccumulateBilinear2x2Kernel

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 1059 · function

```
void AccumulateBilinear2x2Kernel(FSSDKernelConfig KernelConfig,FSSDTexture2D SignalBuffer0,FSSDTexture2D SignalBuffer1,FSSDTexture2D SignalBuffer2,FSSDTexture2D SignalBuffer3,inout FSSDSignalAccumulatorArray UncompressedAccumulators,inout FSSDCompressedSignalAccumulatorArray CompressedAccumulators)
```

AST с фрагментами · строки 1059–1161

```
1068 Объявляет — const float MipLevelPow2 = 1;
1070 Объявляет — FBilinearSampleInfos BilinearInfos = GetBilinearSampleLevelInfosEx( KernelConfig.BufferUV, KernelConfig.BufferSizeAndInvSize.xy, KernelConfig.BufferSizeAndInvSize.zw, MipLevelPow2, rcp(MipLevelPow2));
1076 Объявляет — bool bUseStocasticBilinear = false;
1077 Если (KernelConfig.SampleSet == SAMPLE_SET_2X2_STOCASTIC)
1079   Записывает в bUseStocasticBilinear значение true
1081 Иначе
1081   Если (KernelConfig.SampleSet == SAMPLE_SET_2X2_ADAPTIVE)
1083     Записывает в bUseStocasticBilinear значение !KernelConfig.bIsDynamicPixel
1086 Объявляет — float2 SampleBufferUVArray[4];
1087 Объявляет — float BilinearWeightArray[4];
1089 Вложенное определение — FLATTEN
1113 Операция — else { UNROLL_N(4) for (uint i = 0; i < 4
1116 Фрагмент с неоднозначным синтаксисом — i++)
1118 Объявляет — float2 SampleOffset = BilinearSamplingOffsets2x2[i];
1122 Записывает в SampleBufferUVArray[i] значение (BilinearInfos.TopLeftPixelCoord + (SampleOffset + 0.5)) * MipLevelPow2 * KernelConfig.BufferSizeAndInvSize.zw
1124 Записывает в BilinearWeightArray[i] значение GetSampleWeight(BilinearInfos, i)
```

<a id="sym-928314"></a>

## AccumulateSquareKernel

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 1163 · function

```
void AccumulateSquareKernel(FSSDKernelConfig KernelConfig,FSSDTexture2D SignalBuffer0,FSSDTexture2D SignalBuffer1,FSSDTexture2D SignalBuffer2,FSSDTexture2D SignalBuffer3,inout FSSDSignalAccumulatorArray UncompressedAccumulators,inout FSSDCompressedSignalAccumulatorArray CompressedAccumulators)
```

AST с фрагментами · строки 1163–1265

```
1172 Объявляет — int KernelRadius = 1;
1173 Если (KernelConfig.SampleSet == SAMPLE_SET_5X5_WAVELET)
1175   Записывает в KernelRadius значение 2
1177 Иначе
1177   Если (KernelConfig.SampleSet == SAMPLE_SET_NXN)
1179     Записывает в KernelRadius значение KernelConfig.BoxKernelRadius
1182 Если (KernelConfig.bUnroll)
1184   Объявляет — UNROLL for (int x = -KernelRadius;
1184   Операция — x <= KernelRadius
1184   Фрагмент с неоднозначным синтаксисом — x++)
1186   Объявляет — UNROLL for (int y = -KernelRadius;
1186   Операция — y <= KernelRadius
1186   Фрагмент с неоднозначным синтаксисом — y++)
1188   Объявляет — const bool bIsKernelCenterSample = x == 0 && y == 0;
1190   Если (bIsKernelCenterSample && !KernelConfig.bSampleKernelCenter)
1190     Переходит к следующей итерации — continue;
1192   Объявляет — float2 SampleOffset = float2(x, y);
1193   Если (KernelConfig.SampleSet == SAMPLE_SET_3X3_SOBEK2018)
1195     Записывает в SampleOffset значение mul(float2x2(float2(2, -1), float2(1, 2)), SampleOffset)
1198   Объявляет — float2 SampleBufferUV = KernelConfig.BufferUV + (SampleOffset * KernelConfig.KernelSpreadFactor) * KernelConfig.BufferSizeAndInvSize.zw;
1200   Объявляет — float KernelWeight = 1;
1201   Если (KernelConfig.SampleSet == SAMPLE_SET_5X5_WAVELET)
1203     Записывает в KernelWeight значение kWaveletFilterWeights5x5[abs(x)] * kWaveletFilterWeights5x5[abs(y)] * rcp(kWaveletFilterWeights5x5[0] * kWaveletFilterWeights5x5[0])
1209   Вызывает SampleAndAccumulateMultiplexedSignals( KernelConfig, SignalBuffer0, SignalBuffer1, SignalBuffer2, SignalBuffer3, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators, SampleBufferUV, KernelWeight, /* bForceSample = */ bIsKernelCenterSample && KernelConfig.bForceKernelCenterAccumulation)
1223 Иначе
1226   Объявляет — LOOP for (int x = -KernelRadius;
1226   Операция — x <= KernelRadius
1226   Фрагмент с неоднозначным синтаксисом — x++)
1228   Объявляет — LOOP for (int y = -KernelRadius;
1228   Операция — y <= KernelRadius
1228   Фрагмент с неоднозначным синтаксисом — y++)
1230   Объявляет — const bool bIsKernelCenterSample = x == 0 && y == 0;
1232   Если (bIsKernelCenterSample && !KernelConfig.bSampleKernelCenter)
1232     Переходит к следующей итерации — continue;
1234   Объявляет — float2 SampleOffset = float2(x, y);
1235   Если (KernelConfig.SampleSet == SAMPLE_SET_3X3_SOBEK2018)
1237     Записывает в SampleOffset значение mul(float2x2(float2(2, -1), float2(1, 2)), SampleOffset)
1240   Объявляет — float2 SampleBufferUV = KernelConfig.BufferUV + (SampleOffset * KernelConfig.KernelSpreadFactor) * KernelConfig.BufferSizeAndInvSize.zw;
1242   Объявляет — float KernelWeight = 1;
1243   Если (KernelConfig.SampleSet == SAMPLE_SET_5X5_WAVELET)
1245     Записывает в KernelWeight значение kWaveletFilterWeights5x5[abs(x)] * kWaveletFilterWeights5x5[abs(y)] * rcp(kWaveletFilterWeights5x5[0] * kWaveletFilterWeights5x5[0])
1251   Вызывает SampleAndAccumulateMultiplexedSignals( KernelConfig, SignalBuffer0, SignalBuffer1, SignalBuffer2, SignalBuffer3, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators, SampleBufferUV, KernelWeight, /* bForceSample = */ bIsKernelCenterSample && KernelConfig.bForceKernelCenterAccumulation)
```

<a id="sym-928315"></a>

## BroadcastAccumulateSquare3x3KernelCenter

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 1267 · function

```
void BroadcastAccumulateSquare3x3KernelCenter(FSSDKernelConfig KernelConfig,inout FSSDSignalAccumulatorArray UncompressedAccumulators,inout FSSDCompressedSignalAccumulatorArray CompressedAccumulators,FSSDSampleSceneInfos RefSceneMetadata,float2 SampleBufferUV,FSSDSampleSceneInfos SampleSceneMetadata,FSSDSignalArray SampleMultiplexedSamples,FSSDSignalFrequencyArray SampleMultiplexedFrequencies)
```

Границы Ctags · строки 1267–1346

```
1278 Объявляет — const FWaveBroadcastSettings BroadcastSettingsX = InitWaveSwapWithinLaneGroup(/* LaneGroupSize = */ 2);
1279 Объявляет — const FWaveBroadcastSettings BroadcastSettingsY = InitWaveSwapWithinLaneGroup(/* LaneGroupSize = */ 16);
1282 Записывает в SampleBufferUV значение WaveBroadcast(BroadcastSettingsX, SampleBufferUV)
1283 Записывает в SampleSceneMetadata значение WaveBroadcastSceneMetadata(BroadcastSettingsX, SampleSceneMetadata)
1284 Записывает в SampleMultiplexedSamples значение WaveBroadcastSignalArray(BroadcastSettingsX, SampleMultiplexedSamples)
1285 Записывает в SampleMultiplexedFrequencies значение WaveBroadcastSignalFrequenciesArray(BroadcastSettingsX, SampleMultiplexedFrequencies)
1287 Если (KernelConfig.SampleSet == SAMPLE_SET_3X3 || KernelConfig.SampleSet == SAMPLE_SET_3X3_PLUS)
1289   Вызывает AccumulateSampledMultiplexedSignals( KernelConfig, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators, RefSceneMetadata, SampleBufferUV, SampleSceneMetadata, SampleMultiplexedSamples, SampleMultiplexedFrequencies, /* KernelWeight = */ 1.0, /* bForceSample = */ false, /* bIsOutsideFrustum = */ false)
1304 Записывает в SampleBufferUV значение WaveBroadcast(BroadcastSettingsY, SampleBufferUV)
1305 Записывает в SampleSceneMetadata значение WaveBroadcastSceneMetadata(BroadcastSettingsY, SampleSceneMetadata)
1306 Записывает в SampleMultiplexedSamples значение WaveBroadcastSignalArray(BroadcastSettingsY, SampleMultiplexedSamples)
1307 Записывает в SampleMultiplexedFrequencies значение WaveBroadcastSignalFrequenciesArray(BroadcastSettingsY, SampleMultiplexedFrequencies)
1309 Если (KernelConfig.SampleSet == SAMPLE_SET_3X3 || KernelConfig.SampleSet == SAMPLE_SET_3X3_CROSS)
1311   Вызывает AccumulateSampledMultiplexedSignals( KernelConfig, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators, RefSceneMetadata, SampleBufferUV, SampleSceneMetadata, SampleMultiplexedSamples, SampleMultiplexedFrequencies, /* KernelWeight = */ 1.0, /* bForceSample = */ false, /* bIsOutsideFrustum = */ false)
1326 Записывает в SampleBufferUV значение WaveBroadcast(BroadcastSettingsX, SampleBufferUV)
1327 Записывает в SampleSceneMetadata значение WaveBroadcastSceneMetadata(BroadcastSettingsX, SampleSceneMetadata)
1328 Записывает в SampleMultiplexedSamples значение WaveBroadcastSignalArray(BroadcastSettingsX, SampleMultiplexedSamples)
1329 Записывает в SampleMultiplexedFrequencies значение WaveBroadcastSignalFrequenciesArray(BroadcastSettingsX, SampleMultiplexedFrequencies)
1331 Если (KernelConfig.SampleSet == SAMPLE_SET_3X3 || KernelConfig.SampleSet == SAMPLE_SET_3X3_PLUS)
1333   Вызывает AccumulateSampledMultiplexedSignals( KernelConfig, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators, RefSceneMetadata, SampleBufferUV, SampleSceneMetadata, SampleMultiplexedSamples, SampleMultiplexedFrequencies, /* KernelWeight = */ 1.0, /* bForceSample = */ false, /* bIsOutsideFrustum = */ false)
```

<a id="sym-928316"></a>

## AccumulateSquare3x3Kernel

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 1351 · function

```
void AccumulateSquare3x3Kernel(FSSDKernelConfig KernelConfig,FSSDTexture2D SignalBuffer0,FSSDTexture2D SignalBuffer1,FSSDTexture2D SignalBuffer2,FSSDTexture2D SignalBuffer3,inout FSSDSignalAccumulatorArray UncompressedAccumulators,inout FSSDCompressedSignalAccumulatorArray CompressedAccumulators)
```

Границы Ctags с фрагментами · строки 1351–1480

```
1361 Если (KernelConfig.bSampleKernelCenter)
1363   Объявляет — float2 SampleBufferUV = KernelConfig.BufferUV;
1366   Объявляет — const bool bIsOutsideFrustum = false;
1368   Объявляет — FSSDCompressedSceneInfos CompressedSampleSceneMetadata;
1369   Объявляет — FSSDCompressedMultiplexedSample CompressedMultiplexedSamples;
1372   Операция — ISOLATE { SampleMultiplexedSignals( KernelConfig, SignalBuffer0, SignalBuffer1, SignalBuffer2, SignalBuffer3, SampleBufferUV, /* out */ CompressedSampleSceneMetadata, /* out */ CompressedMultiplexedSamples)
1385 Объявляет — FSSDSampleSceneInfos RefSceneMetadata = UncompressRefSceneMetadata(KernelConfig);
1387 Объявляет — FSSDSignalArray MultiplexedSamples;
1388 Объявляет — FSSDSignalFrequencyArray MultiplexedFrequencies;
1389 Вызывает UncompressMultiplexedSignals( KernelConfig, SampleBufferUV, CompressedMultiplexedSamples, /* out */ MultiplexedSamples, /* out */ MultiplexedFrequencies)
1396 Объявляет — FSSDSampleSceneInfos SampleSceneMetadata = UncompressSampleSceneMetadata( KernelConfig, SampleBufferUV, CompressedSampleSceneMetadata);
1399 Вызывает AccumulateSampledMultiplexedSignals( KernelConfig, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators, RefSceneMetadata, SampleBufferUV, SampleSceneMetadata, MultiplexedSamples, MultiplexedFrequencies, /* KernelWeight = */ 1.0, /* bForceSample = */ true, bIsOutsideFrustum)
1412 Вызывает BroadcastAccumulateSquare3x3KernelCenter( KernelConfig, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators, RefSceneMetadata, SampleBufferUV, SampleSceneMetadata, MultiplexedSamples, MultiplexedFrequencies)
```

<a id="sym-928317"></a>

## ConvolveStackowiakKernel

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 1659 · function

```
void ConvolveStackowiakKernel(FSSDKernelConfig KernelConfig,FSSDTexture2D SignalBuffer0,FSSDTexture2D SignalBuffer1,FSSDTexture2D SignalBuffer2,FSSDTexture2D SignalBuffer3,inout FSSDSignalAccumulatorArray UncompressedAccumulators,inout FSSDCompressedSignalAccumulatorArray CompressedAccumulators)
```

AST с фрагментами · строки 1659–1866

```
1669 Объявляет — const uint kSamplingBatchSize = 2;
1671 Если (KernelConfig.bDescOrder)
1674   Объявляет — const uint BatchCountCount = (KernelConfig.SampleCount + (kSamplingBatchSize - 1)) / kSamplingBatchSize;
1677   Объявляет — const uint SampleCount = BatchCountCount * kSamplingBatchSize;
1680   Объявляет — const uint StocasticSamplesPerCluster = 8 / kStackowiakSampleSetCount;
1683   Объявляет — uint CurrentRingId = 0;
1684   Объявляет — uint NextClusterBoundary = 0;
1686   Если (StocasticSamplesPerCluster == 2)
1688     Объявляет — uint un = SampleCount - 1;
1690     Записывает в CurrentRingId значение (uint(floor(sqrt(4 * un - 3))) + 1) / 2
1692     Записывает в NextClusterBoundary значение 1 + CurrentRingId * (CurrentRingId - 1)
1694   Иначе
1699   Объявляет — FSSDSampleClusterInfo ClusterInfo;
1700   Записывает в ClusterInfo.OutterBoundaryRadius значение (CurrentRingId + 1) * KernelConfig.KernelSpreadFactor
1702   Вызывает StartAccumulatingCluster( KernelConfig, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators, ClusterInfo)
1709   Объявляет — LOOP for (uint BatchId = 0;
1710   Операция — BatchId < BatchCountCount
1710   Фрагмент с неоднозначным синтаксисом — BatchId++)
1712   Вызывает UNROLL_N(2)
1713   Цикл — for (uint SampleBatchId = 0; SampleBatchId < 2; SampleBatchId++)
1715     Объявляет — uint SampleId = (BatchCountCount - BatchId) * kSamplingBatchSize - 1 - SampleBatchId;
1717     Объявляет — bool bIsKernelCenterSample = SampleId == 0 && (SampleBatchId == (kSamplingBatchSize - 1));
1719     Объявляет — uint SampleTrackId = KernelConfig.SampleTrackId;
1721     Объявляет — float2 SampleOffset = kStackowiakSampleSet0[kStackowiakSampleSetCount * SampleId + SampleTrackId];
1722     Если (KernelConfig.SampleSubSetId == 1)
1724       Записывает в SampleOffset значение kStackowiakSampleSet1[kStackowiakSampleSetCount * SampleId + SampleTrackId]
1727     Объявляет — float2 SampleBufferUV = KernelConfig.BufferUV + (SampleOffset * KernelConfig.KernelSpreadFactor) * KernelConfig.BufferSizeAndInvSize.zw;
1729     Объявляет — float KernelWeight = 1;
1730     Вызывает SampleAndAccumulateMultiplexedSignals( KernelConfig, SignalBuffer0, SignalBuffer1, SignalBuffer2, SignalBuffer3, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators, SampleBufferUV, /* KernelWeight = */ 1.0, /* bForceSample = */ bIsKernelCenterSample && KernelConfig.bForceKernelCenterAccumulation)
1743     Объявляет — BRANCH if (SampleId == NextClusterBoundary && (SampleBatchId % 2) == 0)
1747     Объявляет — uint SampleCountForCluster = min(CurrentRingId * StocasticSamplesPerCluster, SampleCount - SampleId);
1750     Вызывает DijestAccumulatedClusterSamples( /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators, CurrentRingId, SampleCountForCluster)
1755     Объявляет — BRANCH if (!KernelConfig.bSampleKernelCenter && SampleId == 1)
1758     Выходит из ближайшего цикла или switch — break;
1762     Обновляет CurrentRingId операцией -= с 1
1763     Обновляет NextClusterBoundary операцией -= с CurrentRingId * StocasticSamplesPerCluster
1765     Объявляет — FSSDSampleClusterInfo ClusterInfo;
1766     Записывает в ClusterInfo.OutterBoundaryRadius значение (CurrentRingId + 1) * KernelConfig.KernelSpreadFactor
1769     Вызывает StartAccumulatingCluster( KernelConfig, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators, ClusterInfo)
1779   Если (KernelConfig.bSampleKernelCenter)
1781     Вызывает DijestAccumulatedClusterSamples( /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators, /* RingId = */ 0, /* SampleCount = */ 1)
1787 Иначе
1789   Если (KernelConfig.bSampleKernelCenter)
1791     Вызывает SampleAndAccumulateCenterSampleAsItsOwnCluster( KernelConfig, SignalBuffer0, SignalBuffer1, SignalBuffer2, SignalBuffer3, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators)
1803   Объявляет — uint SampleTrackId = KernelConfig.SampleTrackId;
1805   Объявляет — uint SampleId = 1;
1807   Объявляет — float2 SampleOffset = kStackowiakSampleSet0[kStackowiakSampleSetCount * SampleId + SampleTrackId];
1808   Если (KernelConfig.SampleSubSetId == 1)
1810     Записывает в SampleOffset значение kStackowiakSampleSet1[kStackowiakSampleSetCount * SampleId + SampleTrackId]
1813   Объявляет — float2 SampleBufferUV = KernelConfig.BufferUV + (SampleOffset * KernelConfig.KernelSpreadFactor) * KernelConfig.BufferSizeAndInvSize.zw;
1815   Вызывает SampleAndAccumulateMultiplexedSignals( KernelConfig, SignalBuffer0, SignalBuffer1, SignalBuffer2, SignalBuffer3, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators, SampleBufferUV, /* KernelWeight = */ 1.0, /* bForceSample = */ false)
1829   Объявляет — const uint BatchCountCount = (KernelConfig.SampleCount - 1) / kSamplingBatchSize;
1833   Объявляет — LOOP for (uint BatchId = 0;
1834   Операция — BatchId < BatchCountCount
1834   Фрагмент с неоднозначным синтаксисом — BatchId++)
1836   Объявляет — float2 SampleBufferUV[2];
1838   Объявляет — uint SampleTrackId = KernelConfig.SampleTrackId;
1840   Вызывает UNROLL_N(2)
1841   Цикл — for (uint SampleBatchId = 0; SampleBatchId < 2; SampleBatchId++)
1843     Объявляет — uint SampleId = BatchId * kSamplingBatchSize + (SampleBatchId + kSamplingBatchSize);
1845     Объявляет — float2 SampleOffset = kStackowiakSampleSet0[kStackowiakSampleSetCount * SampleId + SampleTrackId];
1846     Если (KernelConfig.SampleSubSetId == 1)
1848       Записывает в SampleOffset значение kStackowiakSampleSet1[kStackowiakSampleSetCount * SampleId + SampleTrackId]
1851     Записывает в SampleBufferUV[SampleBatchId] значение KernelConfig.BufferUV + (SampleOffset * KernelConfig.KernelSpreadFactor) * KernelConfig.BufferSizeAndInvSize.zw
1854   Вызывает SampleAndAccumulateMultiplexedSignalsPair( KernelConfig, SignalBuffer0, SignalBuffer1, SignalBuffer2, SignalBuffer3, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators, SampleBufferUV, /* KernelWeight = */ 1.0)
```

<a id="sym-928318"></a>

## GetDiskSampleOnUnitCirle

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 1876 · function

```
float2 GetDiskSampleOnUnitCirle(uint RingId,uint RingSampleIteration,uint RingSampleId)
```

AST · строки 1876–1895

```
1878 Обновляет RingId операцией -= с 1
1880 Объявляет — float SampleRingPos = RingSampleId;
1884 Ветка препроцессора — #if 1
1885   Обновляет SampleRingPos операцией += с (RingId - 2 * (RingId / 2)) * 0.5
1888 Ветка препроцессора — #if 1
1889   Обновляет SampleRingPos операцией += с (RingId + 1) * 0.2
1892 Объявляет — float SampleAngle = PI * SampleRingPos / float(RingSampleIteration);
1894 Возвращает float2(cos(SampleAngle), sin(SampleAngle))
```

<a id="sym-928319"></a>

## GetSampleRotationMatrix

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 1898 · function

```
float2x2 GetSampleRotationMatrix(uint RingSampleIteration)
```

AST · строки 1898–1908

```
1900 Объявляет — float RotationAngle = PI / float(RingSampleIteration);
1902 Объявляет — float C = cos(RotationAngle);
1903 Объявляет — float S = sin(RotationAngle);
1905 Возвращает float2x2( float2( C, S), float2(-S, C))
```

<a id="sym-928320"></a>

## GetRingSamplingPairCount

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 1911 · function

```
uint GetRingSamplingPairCount(const uint SampleSet,uint RingId)
```

AST · строки 1911–1920

```
1913 Если (SampleSet == SAMPLE_SET_HEXAWEB)
1915   Возвращает RingId * 3
1919 Возвращает RingId * 4
```

<a id="sym-928321"></a>

## GetDiskKernelSampleCount

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 1923 · function

```
uint GetDiskKernelSampleCount(const uint SampleSet,uint RingCount)
```

AST · строки 1923–1932

```
1925 Если (SampleSet == SAMPLE_SET_HEXAWEB)
1927   Возвращает 1 + 3 * RingCount * (RingCount + 1)
1931 Возвращает 1 + 4 * RingCount * (RingCount + 1)
```

<a id="sym-928322"></a>

## SampleConstFromBatchConst

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 1935 · function

```
float2 SampleConstFromBatchConst(const uint BatchSampleId,float2 BatchConst)
```

AST · строки 1935–1950

```
1947 Если (BatchSampleId == 1)
1948   Возвращает float2(-BatchConst.y, BatchConst.x)
1949 Возвращает BatchConst
```

<a id="sym-928323"></a>

## GatherRingSamples

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 1955 · function

```
void GatherRingSamples(FSSDKernelConfig KernelConfig,FSSDTexture2D SignalBuffer0,FSSDTexture2D SignalBuffer1,FSSDTexture2D SignalBuffer2,FSSDTexture2D SignalBuffer3,inout FSSDSignalAccumulatorArray UncompressedAccumulators,inout FSSDCompressedSignalAccumulatorArray CompressedAccumulators,const uint RingId)
```

AST с фрагментами · строки 1955–2036

```
1966 Объявляет — const uint RingSamplePairCount = GetRingSamplingPairCount(KernelConfig.SampleSet, RingId);
1970 Объявляет — const uint SamplePairBatchSize = (KernelConfig.SampleSet == SAMPLE_SET_HEXAWEB) ? 1 : 2;
1973 Объявляет — const uint BatchCount = RingSamplePairCount / SamplePairBatchSize;
1976 Объявляет — const uint RingDistance = uint(RingId + 0);
1979 Объявляет — const float2x2 SampleRotationMatrix = GetSampleRotationMatrix(RingSamplePairCount);
1982 Объявляет — const float2 FirstCircleUnitPos = GetDiskSampleOnUnitCirle(RingId, RingSamplePairCount, /* BatchId = */ 0);
1985 Объявляет — float2 FirstCircleSamplePosOffset = (RingDistance * FirstCircleUnitPos) * KernelConfig.KernelSpreadFactor;
1988 Объявляет — float2 CurrentCircleUnitPos = FirstCircleUnitPos;
1989 Объявляет — float2 CurrentCircleSamplePosOffset = FirstCircleSamplePosOffset;
1991 Ветка препроцессора — #if CONFIG_SGPR_HINT_OPTIMIZATION
1993   Записывает в CurrentCircleUnitPos значение ToScalarMemory(CurrentCircleUnitPos)
1994   Записывает в CurrentCircleSamplePosOffset значение ToScalarMemory(CurrentCircleSamplePosOffset)
1999 Объявляет — LOOP for (uint BatchId = 0;
2000 Операция — BatchId < BatchCount
2000 Фрагмент с неоднозначным синтаксисом — BatchId++)
2003 Записывает в CurrentCircleUnitPos значение mul(CurrentCircleUnitPos, SampleRotationMatrix)
2004 Записывает в CurrentCircleSamplePosOffset значение mul(CurrentCircleSamplePosOffset, SampleRotationMatrix)
2006 Ветка препроцессора — #if CONFIG_SGPR_HINT_OPTIMIZATION
2008   Записывает в CurrentCircleUnitPos значение ToScalarMemory(CurrentCircleUnitPos)
2009   Записывает в CurrentCircleSamplePosOffset значение ToScalarMemory(CurrentCircleSamplePosOffset)
2015 Объявляет — UNROLL for (uint BatchSampleId = 0;
2016 Операция — BatchSampleId < SamplePairBatchSize
2016 Фрагмент с неоднозначным синтаксисом — BatchSampleId++)
2018 Объявляет — float2 CircleSamplePosOffset = SampleConstFromBatchConst(BatchSampleId, CurrentCircleSamplePosOffset);
2020 Объявляет — float2 SampleUVPair[2];
2021 Записывает в SampleUVPair[0] значение KernelConfig.BufferUV + CircleSamplePosOffset * KernelConfig.BufferSizeAndInvSize.zw
2022 Записывает в SampleUVPair[1] значение KernelConfig.BufferUV - CircleSamplePosOffset * KernelConfig.BufferSizeAndInvSize.zw
2024 Вызывает SampleAndAccumulateMultiplexedSignalsPair( KernelConfig, SignalBuffer0, SignalBuffer1, SignalBuffer2, SignalBuffer3, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators, SampleUVPair, /* KernelWeight = */ 1.0)
```

<a id="sym-928324"></a>

## ConvolveDiskKernel

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 2038 · function

```
void ConvolveDiskKernel(FSSDKernelConfig KernelConfig,FSSDTexture2D SignalBuffer0,FSSDTexture2D SignalBuffer1,FSSDTexture2D SignalBuffer2,FSSDTexture2D SignalBuffer3,inout FSSDSignalAccumulatorArray UncompressedAccumulators,inout FSSDCompressedSignalAccumulatorArray CompressedAccumulators)
```

AST с фрагментами · строки 2038–2110

```
2048 Если (KernelConfig.bSampleKernelCenter && !KernelConfig.bDescOrder)
2050   Вызывает SampleAndAccumulateCenterSampleAsItsOwnCluster( KernelConfig, SignalBuffer0, SignalBuffer1, SignalBuffer2, SignalBuffer3, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators)
2061 Ветка препроцессора — #if 1
2062   Фрагмент с неоднозначным синтаксисом — LOOP
2063   Ветка препроцессора — #else
2064   Фрагмент с неоднозначным синтаксисом — UNROLL
2066 Цикл — for ( uint RingId = (KernelConfig.bDescOrder ? KernelConfig.RingCount : 1); (KernelConfig.bDescOrder ? RingId > 0 : RingId <= KernelConfig.RingCount); RingId += (KernelConfig.bDescOrder ? ~0u : 1))
2071   Объявляет — const uint RingSamplePairCount = GetRingSamplingPairCount(KernelConfig.SampleSet, RingId);
2073   Объявляет — FSSDSampleClusterInfo ClusterInfo;
2074   Записывает в ClusterInfo.OutterBoundaryRadius значение (RingId + 1) * KernelConfig.KernelSpreadFactor
2076   Вызывает StartAccumulatingCluster( KernelConfig, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators, ClusterInfo)
2082   Вызывает GatherRingSamples( KernelConfig, SignalBuffer0, SignalBuffer1, SignalBuffer2, SignalBuffer3, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators, RingId)
2092   Вызывает DijestAccumulatedClusterSamples( /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators, RingId, RingSamplePairCount * 2)
2099 Если (KernelConfig.bSampleKernelCenter && KernelConfig.bDescOrder)
2101   Вызывает SampleAndAccumulateCenterSampleAsItsOwnCluster( KernelConfig, SignalBuffer0, SignalBuffer1, SignalBuffer2, SignalBuffer3, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators)
```

<a id="sym-928325"></a>

## ConvolveDirectionalRect

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 2119 · function

```
void ConvolveDirectionalRect(FSSDKernelConfig KernelConfig,FSSDTexture2D SignalBuffer0,FSSDTexture2D SignalBuffer1,FSSDTexture2D SignalBuffer2,FSSDTexture2D SignalBuffer3,inout FSSDSignalAccumulatorArray UncompressedAccumulators,inout FSSDCompressedSignalAccumulatorArray CompressedAccumulators)
```

AST с фрагментами · строки 2119–2188

```
2129 Если (KernelConfig.bSampleKernelCenter)
2131   Вызывает SampleAndAccumulateCenterSampleAsItsOwnCluster( KernelConfig, SignalBuffer0, SignalBuffer1, SignalBuffer2, SignalBuffer3, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators)
2142 Объявляет — const uint kSamplingBatchSize = 2;
2146 Объявляет — const uint BatchCountCount = KernelConfig.SampleCount / kSamplingBatchSize;
2149 Объявляет — LOOP for (uint BatchId = 0;
2150 Операция — BatchId < BatchCountCount
2150 Фрагмент с неоднозначным синтаксисом — BatchId++)
2152 Объявляет — float2 SampleBufferUV[2];
2154 Вызывает UNROLL_N(2)
2155 Цикл — for (uint SampleBatchId = 0; SampleBatchId < 2; SampleBatchId++)
2157   Объявляет — uint SampleId = BatchId * kSamplingBatchSize + SampleBatchId;
2159   Объявляет — float2 E = Hammersley16(SampleId, BatchCountCount * kSamplingBatchSize, KernelConfig.HammersleySeed);
2161   Если (KernelConfig.SampleSet == SAMPLE_SET_DIRECTIONAL_RECT)
2163     Записывает в E значение (E * 2.0 - 1.0)
2165   Иначе
2167     Записывает в E значение UniformSampleDiskConcentric(E)
2170   Объявляет — float2 SampleOffset = float2(KernelConfig.MajorAxis) * KernelConfig.MajorPixelRadius * E.x + float2(-KernelConfig.MajorAxis.y, KernelConfig.MajorAxis.x) * KernelConfig.MinorPixelRadius * E.y;
2174   Записывает в SampleBufferUV[SampleBatchId] значение KernelConfig.BufferUV + SampleOffset * KernelConfig.BufferSizeAndInvSize.zw
2177 Вызывает SampleAndAccumulateMultiplexedSignalsPair( KernelConfig, SignalBuffer0, SignalBuffer1, SignalBuffer2, SignalBuffer3, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators, SampleBufferUV, /* KernelWeight = */ 1.0)
```

<a id="sym-928326"></a>

## ConvolveRawExperimentalKernel

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 2592 · function

```
void ConvolveRawExperimentalKernel(FSSDKernelConfig KernelConfig,FSSDTexture2D SignalBuffer0,FSSDTexture2D SignalBuffer1,FSSDTexture2D SignalBuffer2,FSSDTexture2D SignalBuffer3,inout FSSDSignalAccumulatorArray UncompressedAccumulators,inout FSSDCompressedSignalAccumulatorArray CompressedAccumulators)
```

AST с фрагментами · строки 2592–2652

```
2602 Если (KernelConfig.bSampleKernelCenter && !KernelConfig.bDescOrder)
2604   Вызывает SampleAndAccumulateCenterSampleAsItsOwnCluster( KernelConfig, SignalBuffer0, SignalBuffer1, SignalBuffer2, SignalBuffer3, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators)
2614 Объявляет — const uint TileSize = 4;
2615 Объявляет — const uint SampleCount = 16;
2617 Объявляет — uint2 PixelCoord = uint2(KernelConfig.BufferUV * View.BufferSizeAndInvSize.xy) % TileSize;
2619 Объявляет — LOOP for (uint SampleId = 1;
2620 Операция — SampleId < SampleCount
2620 Фрагмент с неоднозначным синтаксисом — SampleId++)
2622 Объявляет — uint MagicIndex = SampleId + SampleCount * (PixelCoord.x + TileSize * PixelCoord.y);
2624 Объявляет — float2 SampleOffset = SampleArray4x4x16[MagicIndex];
2625 Объявляет — float2 SampleBufferUV = KernelConfig.BufferUV + (SampleOffset * KernelConfig.KernelSpreadFactor) * KernelConfig.BufferSizeAndInvSize.zw;
2627 Вызывает SampleAndAccumulateMultiplexedSignals( KernelConfig, SignalBuffer0, SignalBuffer1, SignalBuffer2, SignalBuffer3, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators, SampleBufferUV, /* KernelWeight = */ 1.0, /* bForceSample = */ false)
2641 Если (KernelConfig.bSampleKernelCenter && KernelConfig.bDescOrder)
2643   Вызывает SampleAndAccumulateCenterSampleAsItsOwnCluster( KernelConfig, SignalBuffer0, SignalBuffer1, SignalBuffer2, SignalBuffer3, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators)
```

<a id="sym-928327"></a>

## AccumulateRefSampleAsKernelCenter

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 2664 · function

```
void AccumulateRefSampleAsKernelCenter(FSSDKernelConfig KernelConfig,inout FSSDSignalAccumulatorArray UncompressedAccumulators,inout FSSDCompressedSignalAccumulatorArray CompressedAccumulators,float2 RefBufferUV,FSSDSampleSceneInfos RefSceneMetadata,FSSDSignalArray RefMultiplexedSamples,FSSDSignalFrequencyArray RefMultiplexedFrequencies)
```

AST с фрагментами · строки 2664–2708

```
2673 Если (!KernelConfig.bSampleKernelCenter)
2675   Вызывает AccumulateSampledMultiplexedSignals( KernelConfig, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators, RefSceneMetadata, RefBufferUV, RefSceneMetadata, RefMultiplexedSamples, RefMultiplexedFrequencies, /* KernelWeight = */ 1.0, /* bForceSample = */ true, /* bIsOutsideFrustum = */ false)
2688   Если (KernelConfig.SampleSet == 0xDEADDEAD)
2691   Ветка препроцессора — #if COMPILE_BOX_KERNEL
2692     Объявляет — else if (KernelConfig.SampleSet == SAMPLE_SET_3X3 || KernelConfig.SampleSet == SAMPLE_SET_3X3_PLUS || KernelConfig.SampleSet == SAMPLE_SET_3X3_CROSS)
2696     Вызывает BroadcastAccumulateSquare3x3KernelCenter( KernelConfig, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators, RefSceneMetadata, RefBufferUV, RefSceneMetadata, RefMultiplexedSamples, RefMultiplexedFrequencies)
```

<a id="sym-928328"></a>

## AccumulateKernel

Shaders/Private/ScreenSpaceDenoise/SSDSpatialKernel.ush, строка 2710 · function

```
void AccumulateKernel(FSSDKernelConfig KernelConfig,FSSDTexture2D SignalBuffer0,FSSDTexture2D SignalBuffer1,FSSDTexture2D SignalBuffer2,FSSDTexture2D SignalBuffer3,inout FSSDSignalAccumulatorArray UncompressedAccumulators,inout FSSDCompressedSignalAccumulatorArray CompressedAccumulators)
```

AST с фрагментами · строки 2710–2832

```
2719 Если (KernelConfig.SampleSet == 0xDEADDEAD)
2722 Ветка препроцессора — #if COMPILE_BOX_KERNEL
2723   Объявляет — else if (KernelConfig.SampleSet == SAMPLE_SET_1X1)
2725   Если (KernelConfig.bSampleKernelCenter)
2727     Вызывает SampleAndAccumulateCenterSampleAsItsOwnCluster( KernelConfig, SignalBuffer0, SignalBuffer1, SignalBuffer2, SignalBuffer3, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators)
2737   Объявляет — else if ( KernelConfig.SampleSet == SAMPLE_SET_2X2_BILINEAR || KernelConfig.SampleSet == SAMPLE_SET_2X2_STOCASTIC || KernelConfig.SampleSet == SAMPLE_SET_2X2_ADAPTIVE)
2742   Вызывает AccumulateBilinear2x2Kernel( KernelConfig, SignalBuffer0, SignalBuffer1, SignalBuffer2, SignalBuffer3, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators)
2751   Объявляет — else if ( KernelConfig.SampleSet == SAMPLE_SET_3X3 || KernelConfig.SampleSet == SAMPLE_SET_3X3_PLUS || KernelConfig.SampleSet == SAMPLE_SET_3X3_CROSS)
2756   Вызывает AccumulateSquare3x3Kernel( KernelConfig, SignalBuffer0, SignalBuffer1, SignalBuffer2, SignalBuffer3, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators)
2765   Объявляет — else if ( KernelConfig.SampleSet == SAMPLE_SET_3X3_SOBEK2018 || KernelConfig.SampleSet == SAMPLE_SET_5X5_WAVELET || KernelConfig.SampleSet == SAMPLE_SET_NXN)
2770   Вызывает AccumulateSquareKernel( KernelConfig, SignalBuffer0, SignalBuffer1, SignalBuffer2, SignalBuffer3, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators)
2780 Ветка препроцессора — #if COMPILE_STACKOWIAK_KERNEL
2781   Объявляет — else if (KernelConfig.SampleSet == SAMPLE_SET_STACKOWIAK_4_SETS)
2783   Вызывает ConvolveStackowiakKernel( KernelConfig, SignalBuffer0, SignalBuffer1, SignalBuffer2, SignalBuffer3, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators)
2793 Ветка препроцессора — #if COMPILE_DISK_KERNEL
2794   Объявляет — else if (KernelConfig.SampleSet == SAMPLE_SET_HEXAWEB)
2796   Вызывает ConvolveDiskKernel( KernelConfig, SignalBuffer0, SignalBuffer1, SignalBuffer2, SignalBuffer3, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators)
2806 Ветка препроцессора — #if COMPILE_DIRECTIONAL_KERNEL
2807   Объявляет — else if (KernelConfig.SampleSet == SAMPLE_SET_DIRECTIONAL_RECT || KernelConfig.SampleSet == SAMPLE_SET_DIRECTIONAL_ELLIPSE)
2809   Вызывает ConvolveDirectionalRect( KernelConfig, SignalBuffer0, SignalBuffer1, SignalBuffer2, SignalBuffer3, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators)
2819 Ветка препроцессора — #if COMPILE_RAW_EXPERIMENTAL_KERNEL
2820   Объявляет — else if (KernelConfig.SampleSet == SAMPLE_SET_RAW_EXPERIMENTAL_KERNEL)
2822   Вызывает ConvolveRawExperimentalKernel( KernelConfig, SignalBuffer0, SignalBuffer1, SignalBuffer2, SignalBuffer3, /* inout */ UncompressedAccumulators, /* inout */ CompressedAccumulators)
```

<a id="sym-928329"></a>

## DECLARE_SCALAR_ARRAY

Shaders/Private/ScreenSpaceDenoise/SSDTemporalAccumulation.usf, строка 373 · prototype

```
DECLARE_SCALAR_ARRAY(int,bCameraCut,MAX_SIGNAL_BATCH_SIZE)
```

[Одноимённые определения макроса](macros.md#macro-360)

<a id="sym-928330"></a>

## TransformInputBufferForPreRejection

Shaders/Private/ScreenSpaceDenoise/SSDTemporalAccumulation.usf, строка 469 · function

```
FSSDSignalSample TransformInputBufferForPreRejection(FSSDSignalSample Sample)
```

Возвращает результат TransformSignal с аргументами  Sample, /* SrcConfig = */ STANDARD_BUFFER_COLOR_SPACE, /* DestConfig = */ CONFIG_HISTORY_REJECTION_COLOR_SPACE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 469–475

```
471 Возвращает TransformSignal( Sample, /* SrcConfig = */ STANDARD_BUFFER_COLOR_SPACE, /* DestConfig = */ CONFIG_HISTORY_REJECTION_COLOR_SPACE)
```

<a id="sym-928331"></a>

## TransformSignalForPostRejection

Shaders/Private/ScreenSpaceDenoise/SSDTemporalAccumulation.usf, строка 477 · function

```
FSSDSignalSample TransformSignalForPostRejection(FSSDSignalSample Sample)
```

Возвращает результат TransformSignal с аргументами  Sample, /* SrcConfig = */ CONFIG_HISTORY_REJECTION_COLOR_SPACE, /* DestConfig = */ STANDARD_BUFFER_COLOR_SPACE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–483

```
479 Возвращает TransformSignal( Sample, /* SrcConfig = */ CONFIG_HISTORY_REJECTION_COLOR_SPACE, /* DestConfig = */ STANDARD_BUFFER_COLOR_SPACE)
```

<a id="sym-928332"></a>

## SetBilateralPreset

Shaders/Private/ScreenSpaceDenoise/SSDTemporalAccumulation.usf, строка 592 · prototype

```
SetBilateralPreset(CONFIG_HISTORY_BILATERAL_PRESET,KernelConfig)
```

Вхождение вызова · строки 592–592

```
592 В теле другой функции вызывается SetBilateralPreset(CONFIG_HISTORY_BILATERAL_PRESET, /* inout */ KernelConfig). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928333"></a>

## AccumulateKernel

Shaders/Private/ScreenSpaceDenoise/SSDTemporalAccumulation.usf, строка 655 · prototype

```
AccumulateKernel(KernelConfig,PrevHistory_Textures_0,PrevHistory_Textures_1,PrevHistory_Textures_2,PrevHistory_Textures_3,SignalAccumulators,UnusedCompressedAccumulators)
```

Вхождение вызова · строки 655–662

```
655 В теле другой функции вызывается AccumulateKernel( KernelConfig, PrevHistory_Textures_0, PrevHistory_Textures_1, PrevHistory_Textures_2, PrevHistory_Textures_3, /* inout */ SignalAccumulators, /* inout */ UnusedCompressedAccumulators). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928334"></a>

## SetBilateralPreset

Shaders/Private/ScreenSpaceDenoise/SSDTemporalAccumulation.usf, строка 792 · prototype

```
SetBilateralPreset(CONFIG_BILATERAL_PRESET,KernelConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-928335"></a>

## AccumulateKernel

Shaders/Private/ScreenSpaceDenoise/SSDTemporalAccumulation.usf, строка 838 · prototype

```
AccumulateKernel(KernelConfig,HistoryRejectionSignal_Textures_0,HistoryRejectionSignal_Textures_1,HistoryRejectionSignal_Textures_2,HistoryRejectionSignal_Textures_3,SignalAccumulators,UnusedCompressedAccumulators)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 419](symbols-0920.md#sym-919245)

<a id="sym-928336"></a>

## AccumulateKernel

Shaders/Private/ScreenSpaceDenoise/SSDTemporalAccumulation.usf, строка 847 · prototype

```
AccumulateKernel(KernelConfig,SignalInput_Textures_0,SignalInput_Textures_1,SignalInput_Textures_2,SignalInput_Textures_3,SignalAccumulators,UnusedCompressedAccumulators)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 419](symbols-0920.md#sym-919245)

<a id="sym-928337"></a>

## ProjectSpecularLobeToScreenSpace

Shaders/Private/ScreenSpaceDenoise/SSDTemporalAccumulation.usf, строка 1085 · prototype

```
ProjectSpecularLobeToScreenSpace(RefSceneMetadata,NormalizedScreenMajorAxis,InifinityMajorViewportRadius,InifinityMinorViewportRadius)
```

Реализация для этой записи пока не установлена.

<a id="sym-928338"></a>

## OutputMultiplexedSignal

Shaders/Private/ScreenSpaceDenoise/SSDTemporalAccumulation.usf, строка 1158 · prototype

```
OutputMultiplexedSignal(SignalHistoryOutput_UAVs_0,SignalHistoryOutput_UAVs_1,SignalHistoryOutput_UAVs_2,SignalHistoryOutput_UAVs_3,CONFIG_SIGNAL_HISTORY_LAYOUT,MultiplexCount,OutputPixelPostion,OutputSamples,OutputFrequencies)
```

Реализация для этой записи пока не установлена.

<a id="sym-928339"></a>

## TemporallyAccumulate

Shaders/Private/ScreenSpaceDenoise/SSDTemporalAccumulation.usf, строка 1181 · prototype

```
TemporallyAccumulate(DispatchThreadId,GroupId,GroupThreadId,GroupThreadIndex)
```

Вхождение вызова · строки 1181–1181

```
1181 В теле другой функции вызывается TemporallyAccumulate(DispatchThreadId, GroupId, GroupThreadId, GroupThreadIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928340"></a>

## IsSSRTileUsed

Shaders/Private/ScreenSpaceReflectionTileCommons.ush, строка 16 · function

```
bool IsSSRTileUsed(uint2 PixelPos,uint2 InSSRTiledViewRes,StructuredBuffer<uint> InSSRTileMaskBuffer)
```

AST · строки 16–24

```
18 Объявляет — uint2 SSRTileIndex = PixelPos / SSR_TILE_SIZE_XY;
19 Объявляет — uint MaskLinearIndex = InSSRTiledViewRes.x * SSRTileIndex.y + SSRTileIndex.x;
20 Объявляет — uint Mask = 1u << (MaskLinearIndex % 32u);
21 Объявляет — bool bTileUsed = (InSSRTileMaskBuffer[MaskLinearIndex / 32u] & Mask) != 0;
23 Возвращает bTileUsed
```

<a id="sym-928341"></a>

## CastScreenSpaceShadowRay

Shaders/Private/ScreenSpaceShadowRayCast.ush, строка 9 · function

```
float CastScreenSpaceShadowRay(float3 RayOriginTranslatedWorld,float3 RayDirection,float RayLength,int NumSteps,float Dither,float CompareToleranceScale,bool bHairNoShadowLight,out float2 HitUV)
```

AST с фрагментами · строки 9–100

```
14 Объявляет — const float4 RayStartClip = mul(float4(RayOriginTranslatedWorld, 1), View.TranslatedWorldToClip);
15 Объявляет — const float4 RayDirClip = mul(float4(RayDirection * RayLength, 0), View.TranslatedWorldToClip);
16 Объявляет — const float4 RayEndClip = RayStartClip + RayDirClip;
18 Объявляет — const float3 RayStart = RayStartClip.xyz / RayStartClip.w;
19 Объявляет — const float3 RayEnd = RayEndClip.xyz / RayEndClip.w;
21 Объявляет — const float3 RayStep = RayEnd - RayStart;
23 Объявляет — const float4 RayDepthClip = RayStartClip + mul(float4(0, 0, RayLength, 0), View.ViewToClip);
24 Объявляет — const float3 RayDepth = RayDepthClip.xyz / RayDepthClip.w;
26 Объявляет — const float StepOffset = Dither - 0.5f;
27 Объявляет — const float Step = 1.0 / NumSteps;
29 Объявляет — const float CompareTolerance = abs(RayDepth.z - RayStart.z) * Step * CompareToleranceScale;
31 Объявляет — const float StartDepth = LookupDeviceZ(RayStart.xy * View.ScreenPositionScaleBias.xy + View.ScreenPositionScaleBias.wz);
33 Ветка препроцессора — #if SUBSTRATE_ENABLED // TODO: Reconsider this for non-Substrate
34   Объявляет — const float FirstSampleTime = StepOffset * Step + Step;
36   Объявляет — const float3 SamplePos = RayStart + RayStep * FirstSampleTime;
38   Объявляет — float2 SampleUV = SamplePos.xy * View.ScreenPositionScaleBias.xy + View.ScreenPositionScaleBias.wz;
39   Объявляет — float SampleZ = SamplePos.z + CompareTolerance;
40   Объявляет — float Result = RayLength * FirstSampleTime;
42   Объявляет — const float2 SampleUVStep = (RayStep.xy * Step) * View.ScreenPositionScaleBias.xy;
43   Объявляет — const float SampleZStep = RayStep.z * Step;
44   Объявляет — const float ResultStep = RayLength * Step;
46   Объявляет — UNROLL for (int i = 0;
47   Операция — i < NumSteps
47   Фрагмент с неоднозначным синтаксисом — i++)
49   Объявляет — const float SampleDepth = LookupDeviceZ(SampleUV);
53   Если (abs(SampleZ - SampleDepth) < CompareTolerance && (SampleDepth != StartDepth || bHairNoShadowLight))
55     Записывает в HitUV значение SampleUV
58     Объявляет — bool bValidPos = all( abs(SampleUV - View.ScreenPositionScaleBias.wz) < abs(View.ScreenPositionScaleBias.xy) );
59     Возвращает bValidPos ? Result : -1.0
62   Обновляет SampleUV операцией += с SampleUVStep
63   Обновляет SampleZ операцией += с SampleZStep
64   Обновляет Result операцией += с ResultStep
66   Ветка препроцессора — #else
67     Объявляет — float SampleTime = StepOffset * Step + Step;
69     Объявляет — UNROLL for (int i = 0;
70     Операция — i < NumSteps
70     Фрагмент с неоднозначным синтаксисом — i++)
73     Объявляет — const float3 SamplePos = RayStart + RayStep * SampleTime;
74     Объявляет — const float2 SampleUV = SamplePos.xy * View.ScreenPositionScaleBias.xy + View.ScreenPositionScaleBias.wz;
75     Объявляет — const float SampleDepth = LookupDeviceZ(SampleUV);
79     Если (SampleDepth != StartDepth || bHairNoShadowLight)
81       Объявляет — const float DepthDiff = SamplePos.z - SampleDepth;
82       Объявляет — const bool bHit = abs(DepthDiff + CompareTolerance) < CompareTolerance;
84       Если (bHit)
86         Записывает в HitUV значение SampleUV
89         Объявляет — bool bValidPos = all(and(-1.0 < SamplePos.xy, SamplePos.xy < 1.0));
91         Возвращает bValidPos ? (RayLength * SampleTime) : -1.0
95     Обновляет SampleTime операцией += с Step
99 Возвращает -1
```

<a id="sym-928342"></a>

## SetupBendDispatchParameters

Shaders/Private/ScreenSpaceShadows.usf, строка 30 · function

```
DispatchParameters SetupBendDispatchParameters(Texture2D DepthTexture,float NearDepthVal,float FarDepthVal,float SurfaceThickness)
```

AST · строки 30–49

```
32 Объявляет — DispatchParameters Parameters;
33 Вызывает Parameters.SetDefaults()
35 Записывает в Parameters.LightCoordinate значение LightCoordinate
36 Записывает в Parameters.WaveOffset значение WaveOffset.xy
38 Записывает в Parameters.FarDepthValue значение FarDepthVal
39 Записывает в Parameters.NearDepthValue значение NearDepthVal
41 Записывает в Parameters.InvDepthTextureSize значение InvDepthTextureSize
43 Записывает в Parameters.DepthTexture значение DepthTexture
44 Записывает в Parameters.PointBorderSampler значение PointBorderSampler
46 Записывает в Parameters.SurfaceThickness значение SurfaceThickness
48 Возвращает Parameters
```

<a id="sym-928343"></a>

## GetContactShadowOcclusion

Shaders/Private/ScreenSpaceShadows.usf, строка 92 · function

```
float GetContactShadowOcclusion(float2 HitUV)
```

AST с фрагментами · строки 92–121

```
94 Объявляет — const uint2 HitPixelCoord = uint2(HitUV * View.BufferSizeAndInvSize.xy);
96 Ветка препроцессора — #if SHADING_PATH_MOBILE
97   Ветка препроцессора — # if MOBILE_DEFERRED_SHADING
98     Объявляет — FGBufferData SampleGBuffer = MobileFetchAndDecodeGBuffer(HitUV, HitPixelCoord);
99     Объявляет — const bool bHitCastContactShadow = CastContactShadow(SampleGBuffer);
100     Ветка препроцессора — # else
101       Объявляет — uint Stencil = StencilTexture.Load(int3(HitPixelCoord, 0))
101       Операция — STENCIL_COMPONENT_SWIZZLE
102       Объявляет — const bool bHitCastContactShadow = Stencil & STENCIL_MOBILE_CAST_CONTACT_SHADOW_MASK;
104   Ветка препроцессора — #else
105     Ветка препроцессора — # if SUBSTRATE_GBUFFER_FORMAT==1
106       Ветка препроцессора — # if SUBSTRATE_RAYCAST_ENABLED && SUBSTRATE_MATERIALCONTAINER_IS_VIEWRESOURCE
107         Объявляет — uint2 PixelPos = View.ViewRectMin.xy + View.ViewSizeAndInvSize.xy * HitUV;
108         Объявляет — FSubstrateAddressing SubstrateAddressing = GetSubstratePixelDataByteOffset(PixelPos, uint2(View.BufferSizeAndInvSize.xy), SubstrateRayCast.MaxBytesPerPixel);
109         Объявляет — FSubstratePixelHeader SubstratePixelHeader = UnpackSubstrateHeaderIn(SubstrateRayCast.MaterialTextureArray, SubstrateAddressing, SubstrateRayCast.TopLayerTexture);
110         Объявляет — const bool bHitCastContactShadow = SubstratePixelHeader.DoesCastContactShadow();
111         Ветка препроцессора — # else
112           Объявляет — const bool bHitCastContactShadow = false;
114       Ветка препроцессора — # else
115         Объявляет — FGBufferData SampleGBuffer = GetGBufferData(HitUV);
116         Объявляет — const bool bHitCastContactShadow = CastContactShadow(SampleGBuffer);
120 Возвращает bHitCastContactShadow ? ContactShadowCastingIntensity : ContactShadowNonCastingIntensity
```

<a id="sym-928344"></a>

## SSSSTransmittance

Shaders/Private/SeparableSSS.ush, строка 137 · function

```
float3 SSSSTransmittance(float translucency,float sssWidth,float3 worldPosition,float3 worldNormal,float3 light,float4x4 lightViewProjection,float lightFarPlane)
```

AST · строки 137–177

```
142 Объявляет — float scale = 8.25 * (1.0 - translucency) / sssWidth;
148 Объявляет — float4 shrinkedPos = float4(worldPosition - 0.005 * worldNormal, 1.0);
153 Объявляет — float4 shadowPosition = SSSSMul(shrinkedPos, lightViewProjection);
154 Объявляет — float d1 = SSSSSampleShadowmap(shadowPosition.xy / shadowPosition.w).r;
155 Объявляет — float d2 = shadowPosition.z;
156 Обновляет d1 операцией *= с lightFarPlane
157 Объявляет — float d = scale * abs(d1 - d2);
164 Объявляет — float dd = -d * d;
165 Объявляет — float3 profile = float3(0.233, 0.455, 0.649) * exp(dd / 0.0064) + float3(0.1, 0.336, 0.344) * exp(dd / 0.0484) + float3(0.118, 0.198, 0.0) * exp(dd / 0.187) + float3(0.113, 0.007, 0.007) * exp(dd / 0.567) + float3(0.358, 0.004, 0.0) * exp(dd / 1.99) + float3(0.078, 0.0, 0.0) * exp(dd / 7.41);
176 Возвращает profile * saturate(0.3 + dot(light, -worldNormal))
```

<a id="sym-928345"></a>

## FillBurleyParameters

Shaders/Private/SeparableSSS.ush, строка 192 · function

```
void FillBurleyParameters(FSubstrateSubsurfaceData SSSData,inout FSeparableFilterParameters Parameters)
```

AST · строки 192–201

```
195 Объявляет — const FBurleyParameter BurleyParameter = GetBurleyParameters(SSSData);
196 Объявляет — const float3 S3D = GetScalingFactor3D(BurleyParameter.SurfaceAlbedo.xyz);
198 Записывает в Parameters.D3D значение BurleyParameter.DiffuseMeanFreePath.xyz / S3D.xyz
199 Записывает в Parameters.ScatterRadius значение BurleyParameter.DiffuseMeanFreePath.w
200 Записывает в Parameters.WorldUnitScale значение BurleyParameter.WorldUnitScale
```

<a id="sym-928346"></a>

## GetSubsurfaceProfileKernel

Shaders/Private/SeparableSSS.ush, строка 204 · function

```
half4 GetSubsurfaceProfileKernel(uint index,FSeparableFilterParameters Parameters)
```

AST · строки 204–224

```
206 Объявляет — half4 Kernel = (half4)0.0f;
207 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1
208   Если (Parameters.SubsurfaceProfileInt == SSS_PROFILE_ID_PERPIXEL)
210     Записывает в Kernel значение GetSubsurfaceProfileKernel(index, Parameters.D3D, Parameters.ScatterRadius, Parameters.WorldUnitScale)
214   Иначе
216     Записывает в Kernel значение GetSubsurfaceProfileKernel(SSSS_N_KERNELWEIGHTOFFSET + index, Parameters.SubsurfaceProfileInt)
219   Ветка препроцессора — #else
220     Записывает в Kernel значение GetSubsurfaceProfileKernel(SSSS_N_KERNELWEIGHTOFFSET + index, Parameters.SubsurfaceProfileInt)
223 Возвращает Kernel
```

<a id="sym-928347"></a>

## SSSSBlurPS

Shaders/Private/SeparableSSS.ush, строка 232 · function

```
float4 SSSSBlurPS(uint2 BufferPos,float2 BufferUV,float2 dir,bool initStencil,float2 Extent)
```

AST с фрагментами · строки 232–367

```
235 Объявляет — float4 colorM = SSSSSampleSceneColorPoint(BufferUV);
238 Объявляет — float OutDepth = colorM.a;
240 Записывает в colorM.a значение GetMaskFromDepthInAlpha(colorM.a)
243 Объявляет — BRANCH if(!colorM.a)
247 Возвращает 0.0f
251 Объявляет — float SSSStrength = GetSubsurfaceStrength(BufferUV);
253 Ветка препроцессора — #if !SSSS_COMPUTESHADER
255   Если (initStencil)
256     Если (SSSStrength < 1 / 256.0f)
256       Операция — discard
258 Объявляет — float SSSScaleX = SubsurfaceParams.x;
260 Объявляет — float scale = SSSScaleX / OutDepth;
263 Объявляет — float2 finalStep = scale * dir;
266 Обновляет finalStep операцией *= с SSSStrength
268 Объявляет — FSeparableFilterParameters SeparableFilterParameters;
270 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1
271   Объявляет — const FSubstrateSubsurfaceData SSSData = LoadSubstrateSSSData(BufferUV);
273   Объявляет — const uint SubsurfaceProfileInt = SubstrateSubSurfaceHeaderGetIsProfile(SSSData.Header) ? SubstrateSubSurfaceHeaderGetProfileId(SSSData.Header) : SSS_PROFILE_ID_PERPIXEL;
274   Записывает в SeparableFilterParameters.SubsurfaceProfileInt значение SubsurfaceProfileInt
275   Вызывает FillBurleyParameters(SSSData, SeparableFilterParameters)
276   Ветка препроцессора — #else
278     Ветка препроцессора — #if ENABLE_PROFILE_ID_CACHE
279       Объявляет — const uint SubsurfaceProfileInt = ExtractSubsurfaceProfileIntWithInvalid(BufferUV, colorM.a);
280       Ветка препроцессора — #else
281         Объявляет — const FGBufferData GBufferData = GetGBufferData(BufferUV);
284         Объявляет — const uint SubsurfaceProfileInt = ExtractSubsurfaceProfileInt(GBufferData);
287     Записывает в SeparableFilterParameters.SubsurfaceProfileInt значение SubsurfaceProfileInt
291 Объявляет — float3 colorAccum = 0;
293 Объявляет — const float3 initColorInvDiv = 0.00001f;
294 Объявляет — float3 colorInvDiv = initColorInvDiv;
297 Объявляет — half3 CentralKernelWeight = GetSubsurfaceProfileKernel(0, SeparableFilterParameters).rgb;
299 Обновляет colorInvDiv операцией += с CentralKernelWeight
300 Записывает в colorAccum значение colorM.rgb * CentralKernelWeight
301 Объявляет — float3 BoundaryColorBleed = GetSubsurfaceProfileBoundaryColorBleed(SubsurfaceProfileInt);
304 Объявляет — SSSS_UNROLL for (int i = 1;
305 Операция — i < SSSS_N_KERNELWEIGHTCOUNT
305 Фрагмент с неоднозначным синтаксисом — i++)
308 Объявляет — half4 Kernel = GetSubsurfaceProfileKernel(i, SeparableFilterParameters);
310 Объявляет — float4 LocalAccum = 0;
312 Объявляет — float2 UVOffset = Kernel.a * finalStep;
316 Объявляет — SSSS_UNROLL for (int Side = -1;
317 Операция — Side <= 1
317 Фрагмент с неоднозначным синтаксисом — Side += 2)
320 Объявляет — float2 LocalUV = BufferUV + UVOffset * Side;
321 Объявляет — float4 color = SSSSSampleSceneColor(LocalUV);
322 Ветка препроцессора — #if ENABLE_PROFILE_ID_CACHE
323   Объявляет — uint LocalSubsurfaceProfileInt = ExtractSubsurfaceProfileIntWithInvalid(LocalUV,color.a);
324   Ветка препроцессора — #else
325     Объявляет — uint LocalSubsurfaceProfileInt = SSSSSampleProfileId(LocalUV);
327 Объявляет — float3 ColorTint = (LocalSubsurfaceProfileInt == SubsurfaceProfileInt || LocalSubsurfaceProfileInt == SSS_PROFILE_ID_INVALID) ? 1.0f : BoundaryColorBleed;
330 Объявляет — float LocalDepth = color.a;
331 Записывает в color.a значение GetMaskFromDepthInAlpha(color.a)
333 Ветка препроцессора — #if SSSS_FOLLOW_SURFACE == 1
335   Объявляет — float s = saturate(12000.0f / 400000 * SubsurfaceParams.y * // float s = saturate(300.0f/400000 * SubsurfaceParams.y * abs(OutDepth - LocalDepth));
339   Обновляет color.a операцией *= с 1 - s
342 Обновляет color.a операцией *= с (LocalSubsurfaceProfileInt != SSS_PROFILE_ID_INVALID) ? 1 : 0
346 Обновляет color.rgb операцией *= с color.a * ColorTint
349 Обновляет LocalAccum операцией += с color
353 Обновляет colorAccum операцией += с Kernel.rgb * LocalAccum.rgb
354 Обновляет colorInvDiv операцией += с Kernel.rgb * LocalAccum.a
359 Объявляет — float3 OutColor = colorAccum / colorInvDiv;
363 Записывает в OutColor значение select(colorInvDiv == initColorInvDiv, colorM.rgb, OutColor)
366 Возвращает float4(OutColor, OutDepth)
```

<a id="sym-928348"></a>

## UpdateNearestSample

Shaders/Private/SeparateTranslucency.ush, строка 9 · function

```
void UpdateNearestSample(float Z,float2 UV,float FullResZ,inout float MinDist,inout float2 NearestUV)
```

AST с фрагментами · строки 9–19

```
11 Объявляет — float DepthDelta = abs(Z - FullResZ);
13 Объявляет — FLATTEN if (DepthDelta < MinDist)
16 Записывает в MinDist значение DepthDelta
17 Записывает в NearestUV значение UV
```

<a id="sym-928349"></a>

## NearestDepthNeighborUpsampling

Shaders/Private/SeparateTranslucency.ush, строка 26 · function

```
NearestDepthNeighborUpsamplingResult NearestDepthNeighborUpsampling(Texture2D<float> LowResDepthTexture,Texture2D<float> FullResDepthTexture,float2 Position,float2 UV,float2 LowResTexelSize)
```

AST с фрагментами · строки 26–88

```
32 Объявляет — NearestDepthNeighborUpsamplingResult UpsampleResult;
35 Ветка препроцессора — #if FEATURE_LEVEL >= FEATURE_LEVEL_SM5
38   Объявляет — float MaxOperationDepth = 2000000.0f;
41   Объявляет — float4 LowResDepthBuffer = LowResDepthTexture.GatherRed(GlobalBilinearClampedSampler, UV);
42   Объявляет — float4 LowResDepth = min(float4(ConvertFromDeviceZ(LowResDepthBuffer.x), ConvertFromDeviceZ(LowResDepthBuffer.y), ConvertFromDeviceZ(LowResDepthBuffer.z), ConvertFromDeviceZ(LowResDepthBuffer.w)), MaxOperationDepth.xxxx);
43   Объявляет — float FullResDepth = min(ConvertFromDeviceZ(FullResDepthTexture[uint2(Position.xy)].x), MaxOperationDepth);
45   Объявляет — float RelativeDepthThreshold = .1f;
48   Объявляет — float MinDist = 1.e8f;
50   Объявляет — float2 UV00 = UV - 0.5f * LowResTexelSize;
51   Объявляет — float2 NearestUV = UV00;
52   Вызывает UpdateNearestSample(LowResDepth.w, UV00, FullResDepth, MinDist, NearestUV)
54   Объявляет — float2 UV10 = float2(UV00.x + LowResTexelSize.x, UV00.y);
55   Вызывает UpdateNearestSample(LowResDepth.z, UV10, FullResDepth, MinDist, NearestUV)
57   Объявляет — float2 UV01 = float2(UV00.x, UV00.y + LowResTexelSize.y);
58   Вызывает UpdateNearestSample(LowResDepth.x, UV01, FullResDepth, MinDist, NearestUV)
60   Объявляет — float2 UV11 = float2(UV00.x + LowResTexelSize.x, UV00.y + LowResTexelSize.y);
61   Вызывает UpdateNearestSample(LowResDepth.y, UV11, FullResDepth, MinDist, NearestUV)
63   Объявляет — float InvFullResDepth = 1.0f / FullResDepth;
65   Объявляет — BRANCH if (abs(LowResDepth.w - FullResDepth) * InvFullResDepth < RelativeDepthThreshold && abs(LowResDepth.z - FullResDepth) * InvFullResDepth < RelativeDepthThreshold && abs(LowResDepth.x - FullResDepth) * InvFullResDepth < RelativeDepthThreshold && abs(LowResDepth.y - FullResDepth) * InvFullResDepth < RelativeDepthThreshold)
71   Записывает в UpsampleResult.bUsePointSampler значение false
72   Записывает в UpsampleResult.UV значение UV
74   Операция — else { UpsampleResult.bUsePointSampler = true
77   Записывает в UpsampleResult.UV значение NearestUV
78   Фрагмент с неоднозначным синтаксисом — }
80   Ветка препроцессора — #else
82     Записывает в UpsampleResult.bUsePointSampler значение false
83     Записывает в UpsampleResult.UV значение UV
87 Возвращает UpsampleResult
```

<a id="sym-928350"></a>

## GetRecordCount

Shaders/Private/ShaderBundleDispatch.usf, строка 18 · function

```
uint GetRecordCount()
```

AST · строки 18–18

```
18 Возвращает GetAllRootConstants().x
```

<a id="sym-928351"></a>

## GetPlatformData

Shaders/Private/ShaderBundleDispatch.usf, строка 19 · function

```
uint3 GetPlatformData()
```

AST · строки 19–19

```
19 Возвращает GetAllRootConstants().yzw
```

<a id="sym-928352"></a>

## ProcessShaderBundleRecord

Shaders/Private/ShaderBundleDispatch.usf, строка 32 · prototype

```
ProcessShaderBundleRecord(GetPlatformData (),RecordIndex,GetRecordCount (),RecordArgBuffer,RecordDataBuffer,RWExecutionBuffer)
```

Комментарий исходника

```
Note: Make sure the process record call is not under flow control
```

<a id="sym-928353"></a>

## Get

Shaders/Private/ShaderBundleWorkGraphDispatch.usf, строка 59 · prototype

```
OutputRecord. Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-928354"></a>

## OutputComplete

Shaders/Private/ShaderBundleWorkGraphDispatch.usf, строка 61 · prototype

```
OutputRecord. OutputComplete()
```

Реализация для этой записи пока не установлена.

<a id="sym-928355"></a>

## SCREEN_PASS_TEXTURE_VIEWPORT

Shaders/Private/ShaderComplexityApplyPixelShader.usf, строка 10 · prototype

```
Input SCREEN_PASS_TEXTURE_VIEWPORT(Output)
```

[Одноимённые определения макроса](macros.md#macro-1765)

<a id="sym-928356"></a>

## QuadOverdrawOffset

Shaders/Private/ShaderComplexityApplyPixelShader.usf, строка 19 · function

```
uint2 QuadOverdrawOffset()
```

AST · строки 19–24

```
21 Объявляет — uint3 QuadBufferSize;
22 Вызывает QuadOverdrawTexture.GetDimensions(0, QuadBufferSize.x, QuadBufferSize.y, QuadBufferSize.z)
23 Возвращает uint2(QuadBufferSize.x / 2, 0)
```

<a id="sym-928357"></a>

## ColorizeComplexity

Shaders/Private/ShaderComplexityApplyPixelShader.usf, строка 37 · function

```
half3 ColorizeComplexity(float Complexity)
```

AST · строки 37–97

```
39 Записывает в Complexity значение clamp(Complexity, 0.0f, .999f)
43 Объявляет — float ExpandedComplexity = min(ShaderComplexityColorCount - 2.f, Complexity * 18.f);
45 Объявляет — half4 ColorLow = half4(0,0,0,0);
46 Объявляет — half4 ColorHigh = half4(0,0,0,0);
49 Если (ExpandedComplexity < 1)
51   Записывает в ColorLow значение ShaderComplexityColors[0]
52   Записывает в ColorHigh значение ShaderComplexityColors[1]
54 Иначе
54   Если (ExpandedComplexity < 2)
56     Записывает в ColorLow значение ShaderComplexityColors[1]
57     Записывает в ColorHigh значение ShaderComplexityColors[2]
59   Иначе
59     Если (ExpandedComplexity < 3)
61       Записывает в ColorLow значение ShaderComplexityColors[2]
62       Записывает в ColorHigh значение ShaderComplexityColors[3]
64     Иначе
64       Если (ExpandedComplexity < 4)
66         Записывает в ColorLow значение ShaderComplexityColors[3]
67         Записывает в ColorHigh значение ShaderComplexityColors[4]
69       Иначе
69         Если (ExpandedComplexity < 5)
71           Записывает в ColorLow значение ShaderComplexityColors[4]
72           Записывает в ColorHigh значение ShaderComplexityColors[5]
74         Иначе
74           Если (ExpandedComplexity < 6)
76             Записывает в ColorLow значение ShaderComplexityColors[5]
77             Записывает в ColorHigh значение ShaderComplexityColors[6]
79           Иначе
82             Записывает в ExpandedComplexity значение (Complexity - .33333333f) * (ShaderComplexityColorCount <= 8 ? 1.5f : 3.0f)
83             Если (ExpandedComplexity <= 1)
85               Записывает в ColorLow значение ShaderComplexityColors[6]
86               Записывает в ColorHigh значение ShaderComplexityColors[7]
88             Иначе
90               Записывает в ColorLow значение ShaderComplexityColors[7]
91               Записывает в ColorHigh значение ShaderComplexityColors[8]
96 Возвращает lerp(ColorLow.rgb, ColorHigh.rgb, frac(ExpandedComplexity))
```

<a id="sym-928358"></a>

## ColorizeComplexityLinear

Shaders/Private/ShaderComplexityApplyPixelShader.usf, строка 99 · function

```
half3 ColorizeComplexityLinear(float Complexity)
```

AST · строки 99–104

```
101 Объявляет — float ExpandedComplexity = clamp(Complexity, 0.0f, .999f) * (ShaderComplexityColorCount - 1);
102 Объявляет — int ColorIndex = floor(ExpandedComplexity);
103 Возвращает lerp(ShaderComplexityColors[ColorIndex].rgb, ShaderComplexityColors[ColorIndex + 1].rgb, frac(ExpandedComplexity))
```

<a id="sym-928359"></a>

## ColorizeComplexityStep

Shaders/Private/ShaderComplexityApplyPixelShader.usf, строка 106 · function

```
half3 ColorizeComplexityStep(float Complexity)
```

AST · строки 106–110

```
108 Объявляет — int ColorIndex = round(saturate(Complexity) * (ShaderComplexityColorCount - 1));
109 Возвращает ShaderComplexityColors[ColorIndex].rgb
```

<a id="sym-928360"></a>

## ColorizeComplexityFromMode

Shaders/Private/ShaderComplexityApplyPixelShader.usf, строка 112 · function

```
half3 ColorizeComplexityFromMode(float C)
```

AST с фрагментами · строки 112–137

```
114 Объявляет — uint LocalColorSamplingMethod = CS_RAMP;
116 Ветка препроцессора — #if READ_QUAD_OVERDRAW || FEATURE_LEVEL >= FEATURE_LEVEL_SM4
117   Записывает в LocalColorSamplingMethod значение ColorSamplingMethod
120 Фрагмент с неоднозначным синтаксисом — [branch]
121 Если (LocalColorSamplingMethod == CS_RAMP)
123   Возвращает ColorizeComplexity(C)
125 Фрагмент с неоднозначным синтаксисом — [branch]
126 Если (LocalColorSamplingMethod == CS_LINEAR)
128   Возвращает ColorizeComplexityLinear(C)
130 Фрагмент с неоднозначным синтаксисом — [branch]
131 Если (LocalColorSamplingMethod == CS_STAIR)
133   Возвращает ColorizeComplexityStep(C)
136 Возвращает 0
```

<a id="sym-928361"></a>

## PackShaderPrintConfig

Shaders/Private/ShaderPrint.ush, строка 66 · function

```
void PackShaderPrintConfig(FShaderPrintConfig In)
```

AST · строки 66–82

```
68 Объявляет — const uint Offset = SHADER_PRINT_DIAGNOSTIC_BUFFER_PARAMETERS_OFFSET;
70 Записывает в UEDiagnosticBuffer[Offset+0] значение PackUInt2ToUInt(In.Resolution.x, In.Resolution.y)
71 Записывает в UEDiagnosticBuffer[Offset+1] значение PackFloat2ToUInt(In.CursorCoord)
72 Записывает в UEDiagnosticBuffer[Offset+2] значение asuint(In.TranslatedWorldOffset.x)
73 Записывает в UEDiagnosticBuffer[Offset+3] значение asuint(In.TranslatedWorldOffset.y)
74 Записывает в UEDiagnosticBuffer[Offset+4] значение asuint(In.TranslatedWorldOffset.z)
75 Записывает в UEDiagnosticBuffer[Offset+5] значение PackFloat2ToUInt(In.FontSize)
76 Записывает в UEDiagnosticBuffer[Offset+6] значение PackFloat2ToUInt(In.FontSpacing)
77 Записывает в UEDiagnosticBuffer[Offset+7] значение In.MaxCharacterCount
78 Записывает в UEDiagnosticBuffer[Offset+8] значение In.MaxSymbolCount
79 Записывает в UEDiagnosticBuffer[Offset+9] значение In.MaxStateCount
80 Записывает в UEDiagnosticBuffer[Offset+10] значение (In.MaxLineCount << 1) | (In.bIsDrawLocked ? 1 : 0)
81 Записывает в UEDiagnosticBuffer[Offset+11] значение In.MaxTriangleCount
```

<a id="sym-928362"></a>

## UnpackShaderPrintConfig

Shaders/Private/ShaderPrint.ush, строка 84 · function

```
FShaderPrintConfig UnpackShaderPrintConfig()
```

AST · строки 84–112

```
86 Объявляет — const uint Offset = SHADER_PRINT_DIAGNOSTIC_BUFFER_PARAMETERS_OFFSET;
88 Объявляет — FShaderPrintConfig Out;
89 Записывает в Out.Resolution значение UnpackUInt2FromUInt(UEDiagnosticBuffer[Offset+0])
90 Записывает в Out.CursorCoord значение UnpackFloat2FromUInt(UEDiagnosticBuffer[Offset+1])
91 Записывает в Out.TranslatedWorldOffset.x значение asfloat(UEDiagnosticBuffer[Offset+2])
92 Записывает в Out.TranslatedWorldOffset.y значение asfloat(UEDiagnosticBuffer[Offset+3])
93 Записывает в Out.TranslatedWorldOffset.z значение asfloat(UEDiagnosticBuffer[Offset+4])
94 Записывает в Out.FontSize значение UnpackFloat2FromUInt(UEDiagnosticBuffer[Offset+5])
95 Записывает в Out.FontSpacing значение UnpackFloat2FromUInt(UEDiagnosticBuffer[Offset+6])
96 Записывает в Out.MaxCharacterCount значение UEDiagnosticBuffer[Offset+7]
97 Записывает в Out.MaxSymbolCount значение UEDiagnosticBuffer[Offset+8]
98 Записывает в Out.MaxStateCount значение UEDiagnosticBuffer[Offset+9]
99 Записывает в Out.MaxLineCount значение UEDiagnosticBuffer[Offset+10] >> 1
100 Записывает в Out.bIsDrawLocked значение (UEDiagnosticBuffer[Offset+10] & 1) != 0
101 Записывает в Out.MaxTriangleCount значение UEDiagnosticBuffer[Offset+11]
104 Ветка препроцессора — #if SHADER_PRINT_EXPLICIT_BINDING
105   Если (Out.Resolution.x > 15999)
107     Записывает в ShaderPrint_RWEntryBuffer[0] значение 0
111 Возвращает Out
```

<a id="sym-928363"></a>

## InitShaderPrintContextBuffers

Shaders/Private/ShaderPrint.ush, строка 115 · function

```
FShaderPrintBuffers InitShaderPrintContextBuffers()
```

AST · строки 115–126

```
117 Объявляет — FShaderPrintBuffers Buffers;
118 Ветка препроцессора — #if SHADER_PRINT_USE_DIAGNOSTIC_BUFFER
121   Ветка препроцессора — #else
122     Записывает в Buffers.StateBuffer значение ShaderPrint_StateBuffer
123     Записывает в Buffers.RWEntryBuffer значение ShaderPrint_RWEntryBuffer
125 Возвращает Buffers
```

<a id="sym-928364"></a>

## InitShaderPrintContextConfig

Shaders/Private/ShaderPrint.ush, строка 129 · function

```
FShaderPrintConfig InitShaderPrintContextConfig()
```

AST · строки 129–148

```
131 Ветка препроцессора — #if SHADER_PRINT_USE_DIAGNOSTIC_BUFFER
132   Возвращает UnpackShaderPrintConfig()
133   Ветка препроцессора — #else
134     Объявляет — FShaderPrintConfig Config;
135     Записывает в Config.Resolution значение ShaderPrintData.Resolution
136     Записывает в Config.CursorCoord значение ShaderPrintData.CursorCoord
137     Записывает в Config.TranslatedWorldOffset значение ShaderPrintData.TranslatedWorldOffset
138     Записывает в Config.FontSize значение ShaderPrintData.FontSize
139     Записывает в Config.FontSpacing значение ShaderPrintData.FontSpacing
140     Записывает в Config.MaxCharacterCount значение ShaderPrintData.MaxCharacterCount
141     Записывает в Config.MaxSymbolCount значение ShaderPrintData.MaxSymbolCount
142     Записывает в Config.MaxStateCount значение ShaderPrintData.MaxStateCount
143     Записывает в Config.MaxLineCount значение ShaderPrintData.MaxLineCount
144     Записывает в Config.MaxTriangleCount значение ShaderPrintData.MaxTriangleCount
145     Записывает в Config.bIsDrawLocked значение ShaderPrintData.IsDrawLocked
146     Возвращает Config
```

<a id="sym-928365"></a>

## InitShaderPrintContext

Shaders/Private/ShaderPrint.ush, строка 151 · function

```
FShaderPrintContext InitShaderPrintContext(bool bActive,float2 InStartPos)
```

AST · строки 151–164

```
153 Объявляет — FShaderPrintContext Out;
154 Записывает в Out.bIsActive значение bActive && SHADER_PRINT_ALLOW != 0
155 Записывает в Out.StartPos значение InStartPos
156 Записывает в Out.Pos значение InStartPos
157 Записывает в Out.RectMin значение InStartPos
158 Записывает в Out.RectMax значение InStartPos
159 Записывает в Out.Config значение InitShaderPrintContextConfig()
160 Ветка препроцессора — #if !SHADER_PRINT_USE_GLOBAL_RESOURCE
161   Записывает в Out.Buffers значение InitShaderPrintContextBuffers()
163 Возвращает Out
```

<a id="sym-928366"></a>

## InitShaderPrintContext

Shaders/Private/ShaderPrint.ush, строка 166 · function

```
FShaderPrintContext InitShaderPrintContext(bool bActive,uint2 InStartCoord)
```

AST · строки 166–170

```
168 Объявляет — FShaderPrintConfig Config = InitShaderPrintContextConfig();
169 Возвращает InitShaderPrintContext(bActive, float2(InStartCoord) / float2(Config.Resolution))
```

<a id="sym-928367"></a>

## InitShaderPrintContextAtCursor

Shaders/Private/ShaderPrint.ush, строка 172 · function

```
FShaderPrintContext InitShaderPrintContextAtCursor(uint2 InCurrentCoord,uint2 InStartCoord)
```

AST · строки 172–177

```
174 Объявляет — FShaderPrintConfig Config = InitShaderPrintContextConfig();
175 Объявляет — const bool bActive = all(int2(InCurrentCoord) == Config.CursorCoord);
176 Возвращает InitShaderPrintContext(bActive, float2(InStartCoord) / float2(Config.Resolution))
```

<a id="sym-928368"></a>

## InitShaderPrintContextAtCursor

Shaders/Private/ShaderPrint.ush, строка 179 · function

```
FShaderPrintContext InitShaderPrintContextAtCursor(uint2 InStartCoord)
```

AST · строки 179–182

```
181 Возвращает InitShaderPrintContextAtCursor(GetShaderPrintCurrentPixelCoord(), InStartCoord)
```

<a id="sym-928369"></a>

## InitShaderPrintContext

Shaders/Private/ShaderPrint.ush, строка 184 · function

```
FShaderPrintContext InitShaderPrintContext()
```

AST · строки 184–187

```
186 Возвращает InitShaderPrintContext(true, float2(0, 0))
```

<a id="sym-928370"></a>

## GetCursorPos

Shaders/Private/ShaderPrint.ush, строка 190 · function

```
int2 GetCursorPos()
```

AST · строки 190–193

```
192 Возвращает GetCursorPos(InitShaderPrintContext())
```

<a id="sym-928371"></a>

## AddFilledTriangleTWS

Shaders/Private/ShaderPrint.ush, строка 194 · function

```
void AddFilledTriangleTWS(float3 Pos0,float3 Pos1,float3 Pos2,float4 Color)
```

AST · строки 194–197

```
196 Вызывает AddFilledTriangleTWS(InitShaderPrintContext(), Pos0, Pos1, Pos2, Color)
```

<a id="sym-928372"></a>

## AddFilledTriangleWS

Shaders/Private/ShaderPrint.ush, строка 198 · function

```
void AddFilledTriangleWS(float3 Pos0,float3 Pos1,float3 Pos2,float4 Color)
```

AST · строки 198–201

```
200 Вызывает AddFilledTriangleWS(InitShaderPrintContext(), Pos0, Pos1, Pos2, Color)
```

<a id="sym-928373"></a>

## AddFilledQuadTWS

Shaders/Private/ShaderPrint.ush, строка 202 · function

```
void AddFilledQuadTWS(float3 Pos0,float3 Pos1,float3 Pos2,float3 Pos3,float4 Color)
```

AST · строки 202–205

```
204 Вызывает AddFilledQuadTWS(InitShaderPrintContext(), Pos0, Pos1, Pos2, Pos3, Color)
```

<a id="sym-928374"></a>

## AddFilledQuadWS

Shaders/Private/ShaderPrint.ush, строка 206 · function

```
void AddFilledQuadWS(float3 Pos0,float3 Pos1,float3 Pos2,float3 Pos3,float4 Color)
```

AST · строки 206–209

```
208 Вызывает AddFilledQuadWS(InitShaderPrintContext(), Pos0, Pos1, Pos2, Pos3, Color)
```

<a id="sym-928375"></a>

## AddFilledQuadSS

Shaders/Private/ShaderPrint.ush, строка 210 · function

```
void AddFilledQuadSS(float2 Pos0,float2 Pos1,float4 Color)
```

AST · строки 210–213

```
212 Вызывает AddFilledQuadSS(InitShaderPrintContext(), Pos0, Pos1, Color)
```

<a id="sym-928376"></a>

## AddLineTWS

Shaders/Private/ShaderPrint.ush, строка 214 · function

```
void AddLineTWS(float3 Pos0,float3 Pos1,float4 Color)
```

AST · строки 214–217

```
216 Вызывает AddLineTWS(InitShaderPrintContext(), Pos0, Pos1, Color)
```

<a id="sym-928377"></a>

## AddLineTWS

Shaders/Private/ShaderPrint.ush, строка 218 · function

```
void AddLineTWS(float3 Pos0,float3 Pos1,float4 Color0,float4 Color1)
```

AST · строки 218–221

```
220 Вызывает AddLineTWS(InitShaderPrintContext(), Pos0, Pos1, Color0, Color1)
```

<a id="sym-928378"></a>

## AddLineWS

Shaders/Private/ShaderPrint.ush, строка 222 · function

```
void AddLineWS(float3 Pos0,float3 Pos1,float4 Color)
```

AST · строки 222–225

```
224 Вызывает AddLineWS(InitShaderPrintContext(), Pos0, Pos1, Color)
```

<a id="sym-928379"></a>

## AddLineWS

Shaders/Private/ShaderPrint.ush, строка 226 · function

```
void AddLineWS(float3 Pos0,float3 Pos1,float4 Color0,float4 Color1)
```

AST · строки 226–229

```
228 Вызывает AddLineWS(InitShaderPrintContext(), Pos0, Pos1, Color0, Color1)
```

<a id="sym-928380"></a>

## AddLine

Shaders/Private/ShaderPrint.ush, строка 230 · function

```
void AddLine(float3 Pos0,float3 Pos1,float4 Color)
```

AST · строки 230–233

```
232 Вызывает AddLine(InitShaderPrintContext(), Pos0, Pos1, Color)
```

<a id="sym-928381"></a>

## AddLine

Shaders/Private/ShaderPrint.ush, строка 234 · function

```
void AddLine(float3 Pos0,float3 Pos1,float4 Color0,float4 Color1)
```

AST · строки 234–237

```
236 Вызывает AddLine(InitShaderPrintContext(), Pos0, Pos1, Color0, Color1)
```

<a id="sym-928382"></a>

## AddLineSS

Shaders/Private/ShaderPrint.ush, строка 238 · function

```
void AddLineSS(float2 Pos0,float2 Pos1,float4 Color)
```

AST · строки 238–241

```
240 Вызывает AddLineSS(InitShaderPrintContext(), Pos0, Pos1, Color)
```

<a id="sym-928383"></a>

## AddQuadWS

Shaders/Private/ShaderPrint.ush, строка 242 · function

```
void AddQuadWS(float3 Pos0,float3 Pos1,float3 Pos2,float3 Pos3,float4 Color)
```

AST · строки 242–245

```
244 Вызывает AddQuadWS(InitShaderPrintContext(), Pos0, Pos1, Pos2, Pos3, Color)
```

<a id="sym-928384"></a>

## AddQuadTWS

Shaders/Private/ShaderPrint.ush, строка 246 · function

```
void AddQuadTWS(float3 Pos0,float3 Pos1,float3 Pos2,float3 Pos3,float4 Color)
```

AST · строки 246–249

```
248 Вызывает AddQuadTWS(InitShaderPrintContext(), Pos0, Pos1, Pos2, Pos3, Color)
```

<a id="sym-928385"></a>

## AddQuad

Shaders/Private/ShaderPrint.ush, строка 250 · function

```
void AddQuad(float3 Pos0,float3 Pos1,float3 Pos2,float3 Pos3,float4 Color)
```

AST · строки 250–253

```
252 Вызывает AddQuad(InitShaderPrintContext(), Pos0, Pos1, Pos2, Pos3, Color)
```

<a id="sym-928386"></a>

## AddQuadSS

Shaders/Private/ShaderPrint.ush, строка 254 · function

```
void AddQuadSS(float2 MinPos,float2 MaxPos,float4 Color)
```

AST · строки 254–257

```
256 Вызывает AddQuadSS(InitShaderPrintContext(), MinPos, MaxPos, Color)
```

<a id="sym-928387"></a>

## AddAABBTWS

Shaders/Private/ShaderPrint.ush, строка 258 · function

```
void AddAABBTWS(float3 Min,float3 Max,float4 Color)
```

AST · строки 258–261

```
260 Вызывает AddAABBTWS(InitShaderPrintContext(), Min, Max, Color)
```

<a id="sym-928388"></a>

## AddAABBWS

Shaders/Private/ShaderPrint.ush, строка 262 · function

```
void AddAABBWS(float3 Min,float3 Max,float4 Color)
```

AST · строки 262–265

```
264 Вызывает AddAABBWS(InitShaderPrintContext(), Min, Max, Color)
```

<a id="sym-928389"></a>

## AddAABB

Shaders/Private/ShaderPrint.ush, строка 266 · function

```
void AddAABB(float3 Min,float3 Max,float4 Color)
```

AST · строки 266–269

```
268 Вызывает AddAABB(InitShaderPrintContext(), Min, Max, Color)
```

<a id="sym-928390"></a>

## AddCrossWS

Shaders/Private/ShaderPrint.ush, строка 270 · function

```
void AddCrossWS(float3 Pos,float Size,float4 Color)
```

AST · строки 270–273

```
272 Вызывает AddCrossWS(InitShaderPrintContext(), Pos, Size, Color)
```

<a id="sym-928391"></a>

## AddCrossTWS

Shaders/Private/ShaderPrint.ush, строка 274 · function

```
void AddCrossTWS(float3 Pos,float Size,float4 Color)
```

AST · строки 274–277

```
276 Вызывает AddCrossTWS(InitShaderPrintContext(), Pos, Size, Color)
```

<a id="sym-928392"></a>

## AddCross

Shaders/Private/ShaderPrint.ush, строка 278 · function

```
void AddCross(float3 Pos,float Size,float4 Color)
```

AST · строки 278–281

```
280 Вызывает AddCross(InitShaderPrintContext(), Pos, Size, Color)
```

<a id="sym-928393"></a>

## AddReferentialWS

Shaders/Private/ShaderPrint.ush, строка 282 · function

```
void AddReferentialWS(float3 Pos,float3x3 InM,float Scale=1)
```

AST · строки 282–285

```
284 Вызывает AddReferentialWS(InitShaderPrintContext(), Pos, InM, Scale)
```

<a id="sym-928394"></a>

## AddReferentialWS

Shaders/Private/ShaderPrint.ush, строка 286 · function

```
void AddReferentialWS(float4x4 InM,float Scale=1)
```

AST · строки 286–289

```
288 Вызывает AddReferentialWS(InitShaderPrintContext(), InM, Scale)
```

<a id="sym-928395"></a>

## AddReferentialWS

Shaders/Private/ShaderPrint.ush, строка 290 · function

```
void AddReferentialWS(float3 Pos,float3 TangentZ,float Scale=1)
```

AST · строки 290–293

```
292 Вызывает AddReferentialWS(InitShaderPrintContext(), Pos, TangentZ, Scale)
```

<a id="sym-928396"></a>

## AddReferentialWS

Shaders/Private/ShaderPrint.ush, строка 294 · function

```
void AddReferentialWS(float3 Pos,float3 T,float3 B,float3 N,float Scale=1)
```

AST · строки 294–297

```
296 Вызывает AddReferentialWS(InitShaderPrintContext(), Pos, T, B, N, Scale)
```

<a id="sym-928397"></a>

## AddReferentialTWS

Shaders/Private/ShaderPrint.ush, строка 298 · function

```
void AddReferentialTWS(float3 Pos,float3x3 InM,float Scale=1)
```

AST · строки 298–301

```
300 Вызывает AddReferentialTWS(InitShaderPrintContext(), Pos, InM, Scale)
```

<a id="sym-928398"></a>

## AddReferentialTWS

Shaders/Private/ShaderPrint.ush, строка 302 · function

```
void AddReferentialTWS(float4x4 InM,float Scale=1)
```

AST · строки 302–305

```
304 Вызывает AddReferentialTWS(InitShaderPrintContext(), InM, Scale)
```

<a id="sym-928399"></a>

## AddReferentialTWS

Shaders/Private/ShaderPrint.ush, строка 306 · function

```
void AddReferentialTWS(float3 Pos,float3 TangentZ,float Scale=1)
```

AST · строки 306–309

```
308 Вызывает AddReferentialTWS(InitShaderPrintContext(), Pos, TangentZ, Scale)
```

<a id="sym-928400"></a>

## AddReferentialTWS

Shaders/Private/ShaderPrint.ush, строка 310 · function

```
void AddReferentialTWS(float3 Pos,float3 T,float3 B,float3 N,float Scale=1)
```

AST · строки 310–313

```
312 Вызывает AddReferentialTWS(InitShaderPrintContext(), Pos, T, B, N, Scale)
```

<a id="sym-928401"></a>

## AddReferential

Shaders/Private/ShaderPrint.ush, строка 314 · function

```
void AddReferential(float3 Pos,float3x3 InM,float Scale=1)
```

AST · строки 314–317

```
316 Вызывает AddReferential(InitShaderPrintContext(), Pos, InM, Scale)
```

<a id="sym-928402"></a>

## AddReferential

Shaders/Private/ShaderPrint.ush, строка 318 · function

```
void AddReferential(float4x4 InM,float Scale=1)
```

AST · строки 318–321

```
320 Вызывает AddReferential(InitShaderPrintContext(), InM, Scale)
```

<a id="sym-928403"></a>

## AddReferential

Shaders/Private/ShaderPrint.ush, строка 322 · function

```
void AddReferential(float3 Pos,float3 TangentZ,float Scale=1)
```

AST · строки 322–325

```
324 Вызывает AddReferential(InitShaderPrintContext(), Pos, TangentZ, Scale)
```

<a id="sym-928404"></a>

## AddReferential

Shaders/Private/ShaderPrint.ush, строка 326 · function

```
void AddReferential(float3 Pos,float3 T,float3 B,float3 N,float Scale=1)
```

AST · строки 326–329

```
328 Вызывает AddReferential(InitShaderPrintContext(), Pos, T, B, N, Scale)
```

<a id="sym-928405"></a>

## AddLineTriangleWS

Shaders/Private/ShaderPrint.ush, строка 330 · function

```
void AddLineTriangleWS(float3 P0,float3 P1,float3 P2,float4 Color)
```

AST · строки 330–333

```
332 Вызывает AddLineTriangleWS(InitShaderPrintContext(), P0, P1, P2, Color)
```

<a id="sym-928406"></a>

## AddLineTriangleTWS

Shaders/Private/ShaderPrint.ush, строка 334 · function

```
void AddLineTriangleTWS(float3 P0,float3 P1,float3 P2,float4 Color)
```

AST · строки 334–337

```
336 Вызывает AddLineTriangleTWS(InitShaderPrintContext(), P0, P1, P2, Color)
```

<a id="sym-928407"></a>

## AddLineTriangle

Shaders/Private/ShaderPrint.ush, строка 338 · function

```
void AddLineTriangle(float3 P0,float3 P1,float3 P2,float4 Color)
```

AST · строки 338–341

```
340 Вызывает AddLineTriangle(InitShaderPrintContext(), P0, P1, P2, Color)
```

<a id="sym-928408"></a>

## AddOBBWS

Shaders/Private/ShaderPrint.ush, строка 342 · function

```
void AddOBBWS(float3 Min,float3 Max,float4 Color,float4x4 Transform)
```

AST · строки 342–345

```
344 Вызывает AddOBBWS(InitShaderPrintContext(), Min, Max, Color, Transform)
```

<a id="sym-928409"></a>

## AddOBBTWS

Shaders/Private/ShaderPrint.ush, строка 346 · function

```
void AddOBBTWS(float3 Min,float3 Max,float4 Color,float4x4 Transform)
```

AST · строки 346–349

```
348 Вызывает AddOBBTWS(InitShaderPrintContext(), Min, Max, Color, Transform)
```

<a id="sym-928410"></a>

## AddOBB

Shaders/Private/ShaderPrint.ush, строка 350 · function

```
void AddOBB(float3 Min,float3 Max,float4 Color,float4x4 Transform)
```

AST · строки 350–353

```
352 Вызывает AddOBB(InitShaderPrintContext(), Min, Max, Color, Transform)
```

<a id="sym-928411"></a>

## Assert

Shaders/Private/ShaderPrint.ush, строка 370 · function

```
FShaderPrintContext Assert(bool InCondition,FShaderPrintText InText,uint2 InWritePos=uint2 (50,150))
```

AST · строки 370–384

```
372 Объявляет — FShaderPrintContext OutCtx = InitShaderPrintContext(false, InWritePos);
373 Если (!InCondition)
375   Объявляет — uint LineOffset = 0;
376   Вызывает SHADER_PRINT_INTERLOCKEDADD(SHADER_PRINT_RWENTRYBUFFER(OutCtx, 3) /* Free counter */, 1, LineOffset)
377   Обновляет InWritePos.y операцией += с LineOffset * 12
379   Записывает в OutCtx значение InitShaderPrintContext(true, InWritePos)
380   Вызывает Print(OutCtx, InText, FontRed)
383 Возвращает OutCtx
```

<a id="sym-928412"></a>

## Assert

Shaders/Private/ShaderPrint.ush, строка 386 · function

```
FShaderPrintContext Assert(bool InCondition,FShaderPrintText InText,FShaderPrintText InFile,uint InLine,FShaderPrintText InSeparator,uint2 InWritePos=uint2 (50,150))
```

AST · строки 386–404

```
388 Объявляет — FShaderPrintContext OutCtx = InitShaderPrintContext(false, InWritePos);
389 Если (!InCondition)
391   Объявляет — uint LineOffset = 0;
392   Вызывает SHADER_PRINT_INTERLOCKEDADD(SHADER_PRINT_RWENTRYBUFFER(OutCtx, 3) /* Free counter */, 1, LineOffset)
393   Обновляет InWritePos.y операцией += с LineOffset * 12
395   Записывает в OutCtx значение InitShaderPrintContext(true, InWritePos)
396   Вызывает Print(OutCtx, InText, FontRed)
397   Вызывает Print(OutCtx, InSeparator, FontRed)
398   Вызывает Print(OutCtx, InFile, FontRed)
399   Вызывает Print(OutCtx, InSeparator, FontRed)
400   Вызывает Print(OutCtx, InLine, FontRed)
403 Возвращает OutCtx
```

<a id="sym-928413"></a>

## GetSymbolOffset

Shaders/Private/ShaderPrintCommon.ush, строка 120 · function

```
uint GetSymbolOffset(uint InIndex)
```

AST · строки 120–123

```
122 Возвращает SHADER_PRINT_COUNTER_COUNT + SHADER_PRINT_UINT_COUNT_SYMBOL * InIndex
```

<a id="sym-928414"></a>

## GetPrimitiveLineOffset

Shaders/Private/ShaderPrintCommon.ush, строка 124 · function

```
uint GetPrimitiveLineOffset(uint InIndex,uint MaxCharacterCount)
```

AST · строки 124–127

```
126 Возвращает SHADER_PRINT_COUNTER_COUNT + SHADER_PRINT_UINT_COUNT_SYMBOL * MaxCharacterCount + SHADER_PRINT_UINT_COUNT_LINE * InIndex
```

<a id="sym-928415"></a>

## GetPrimitiveTriangleOffset

Shaders/Private/ShaderPrintCommon.ush, строка 128 · function

```
uint GetPrimitiveTriangleOffset(uint InIndex,uint MaxCharacterCount,uint MaxLineCount)
```

AST · строки 128–131

```
130 Возвращает SHADER_PRINT_COUNTER_COUNT + SHADER_PRINT_UINT_COUNT_SYMBOL * MaxCharacterCount + SHADER_PRINT_UINT_COUNT_LINE * MaxLineCount + SHADER_PRINT_UINT_COUNT_TRIANGLE * InIndex
```

<a id="sym-928416"></a>

## ClearCounters

Shaders/Private/ShaderPrintCommon.ush, строка 133 · function

```
void ClearCounters(RWStructuredBuffer<uint> InRWBuffer)
```

AST · строки 133–140

```
136 Записывает в InRWBuffer[SHADER_PRINT_COUNTER_OFFSET_LINE] значение 0
137 Записывает в InRWBuffer[SHADER_PRINT_COUNTER_OFFSET_TRIANGLE] значение 0
138 Записывает в InRWBuffer[SHADER_PRINT_COUNTER_OFFSET_SYMBOL] значение 0
139 Записывает в InRWBuffer[SHADER_PRINT_COUNTER_OFFSET_FREE] значение 0
```

<a id="sym-928417"></a>

## ClearCounters

Shaders/Private/ShaderPrintCommon.ush, строка 142 · function

```
void ClearCounters(RWBuffer<uint> InRWBuffer)
```

AST · строки 142–149

```
145 Записывает в InRWBuffer[SHADER_PRINT_COUNTER_OFFSET_LINE] значение 0
146 Записывает в InRWBuffer[SHADER_PRINT_COUNTER_OFFSET_TRIANGLE] значение 0
147 Записывает в InRWBuffer[SHADER_PRINT_COUNTER_OFFSET_SYMBOL] значение 0
148 Записывает в InRWBuffer[SHADER_PRINT_COUNTER_OFFSET_FREE] значение 0
```

<a id="sym-928418"></a>

## InitFontColor

Shaders/Private/ShaderPrintCommon.ush, строка 188 · function

```
FFontColor InitFontColor(float InX,float InY,float InZ)
```

AST · строки 188–188

```
188 Объявляет — FFontColor Out;
188 Записывает в Out.Color значение float3(InX, InY, InZ)
188 Возвращает Out
```

<a id="sym-928419"></a>

## InitFontColor

Shaders/Private/ShaderPrintCommon.ush, строка 189 · function

```
FFontColor InitFontColor(float3 In)
```

AST · строки 189–189

```
189 Объявляет — FFontColor Out;
189 Записывает в Out.Color значение In
189 Возвращает Out
```

<a id="sym-928420"></a>

## GetDefaultFontColor

Shaders/Private/ShaderPrintCommon.ush, строка 190 · function

```
FFontColor GetDefaultFontColor()
```

AST · строки 190–190

```
190 Объявляет — FFontColor Out;
190 Записывает в Out.Color значение float3(1,1,1)
190 Возвращает Out
```

<a id="sym-928421"></a>

## Select

Shaders/Private/ShaderPrintCommon.ush, строка 192 · function

```
FFontColor Select(bool Condition,FFontColor A,FFontColor B)
```

AST · строки 192–199

```
194 Если (Condition)
196   Возвращает A
198 Возвращает B
```

<a id="sym-928422"></a>

## PackShaderPrintItem

Shaders/Private/ShaderPrintCommon.ush, строка 270 · function

```
FPackedShaderPrintItem PackShaderPrintItem(FShaderPrintItem In)
```

AST · строки 270–281

```
272 Объявляет — const uint3 Color8bits = uint3(saturate(In.Color) * 255.0f);
273 Объявляет — const uint2 ScreenPos16bit = f32tof16(In.ScreenPos);
275 Объявляет — FPackedShaderPrintItem Out;
276 Записывает в Out.ScreenPos16bits значение ScreenPos16bit.x | (ScreenPos16bit.y<<16)
277 Записывает в Out.Value значение asuint(In.Value)
278 Записывает в Out.TypeAndColor значение (Color8bits.z << 24) | (Color8bits.y << 16) | (Color8bits.x << 8) | (In.Type & 0xFF)
279 Записывает в Out.Metadata значение In.Metadata
280 Возвращает Out
```

<a id="sym-928423"></a>

## UnpackShaderPrintItem

Shaders/Private/ShaderPrintCommon.ush, строка 283 · function

```
FShaderPrintItem UnpackShaderPrintItem(FPackedShaderPrintItem In)
```

AST · строки 283–296

```
285 Объявляет — const uint2 ScreenPos16bits = uint2(In.ScreenPos16bits & 0xFFFF, (In.ScreenPos16bits>>16) & 0xFFFF);
287 Объявляет — FShaderPrintItem Out;
288 Записывает в Out.ScreenPos значение f16tof32(ScreenPos16bits)
289 Записывает в Out.Value значение asint(In.Value)
290 Записывает в Out.Type значение (In.TypeAndColor) & 0xFF
291 Записывает в Out.Color.x значение float((In.TypeAndColor >> 8) & 0xFF) / 255.f
292 Записывает в Out.Color.y значение float((In.TypeAndColor >> 16) & 0xFF) / 255.f
293 Записывает в Out.Color.z значение float((In.TypeAndColor >> 24) & 0xFF) / 255.f
294 Записывает в Out.Metadata значение In.Metadata
295 Возвращает Out
```

<a id="sym-928424"></a>

## WriteSymbol

Shaders/Private/ShaderPrintCommon.ush, строка 299 · function

```
void WriteSymbol(uint Offset,FShaderPrintItem In,RWBuffer<uint> InRWBuffer)
```

AST · строки 299–308

```
301 Объявляет — const uint Offset4 = GetSymbolOffset(Offset);
303 Объявляет — const FPackedShaderPrintItem Packed = PackShaderPrintItem(In);
304 Записывает в InRWBuffer[Offset4 + 0] значение Packed.ScreenPos16bits
305 Записывает в InRWBuffer[Offset4 + 1] значение Packed.Value
306 Записывает в InRWBuffer[Offset4 + 2] значение Packed.TypeAndColor
307 Записывает в InRWBuffer[Offset4 + 3] значение Packed.Metadata
```

<a id="sym-928425"></a>

## ReadSymbol

Shaders/Private/ShaderPrintCommon.ush, строка 310 · function

```
FShaderPrintItem ReadSymbol(uint Offset,StructuredBuffer<uint> InBuffer)
```

AST · строки 310–321

```
312 Объявляет — const uint Offset4 = GetSymbolOffset(Offset);
314 Объявляет — FPackedShaderPrintItem Packed = (FPackedShaderPrintItem)0;
315 Записывает в Packed.ScreenPos16bits значение InBuffer[Offset4 + 0]
316 Записывает в Packed.Value значение InBuffer[Offset4 + 1]
317 Записывает в Packed.TypeAndColor значение InBuffer[Offset4 + 2]
318 Записывает в Packed.Metadata значение InBuffer[Offset4 + 3]
320 Возвращает UnpackShaderPrintItem(Packed)
```

<a id="sym-928426"></a>

## ReadSymbol

Shaders/Private/ShaderPrintCommon.ush, строка 323 · function

```
FShaderPrintItem ReadSymbol(uint Offset,Buffer<uint> InBuffer)
```

AST · строки 323–334

```
325 Объявляет — const uint Offset4 = GetSymbolOffset(Offset);
327 Объявляет — FPackedShaderPrintItem Packed = (FPackedShaderPrintItem)0;
328 Записывает в Packed.ScreenPos16bits значение InBuffer[Offset4 + 0]
329 Записывает в Packed.Value значение InBuffer[Offset4 + 1]
330 Записывает в Packed.TypeAndColor значение InBuffer[Offset4 + 2]
331 Записывает в Packed.Metadata значение InBuffer[Offset4 + 3]
333 Возвращает UnpackShaderPrintItem(Packed)
```

<a id="sym-928427"></a>

## FShaderPrintContext::IsDrawLocked

Shaders/Private/ShaderPrintCommon.ush, строка 373 · function

```
bool FShaderPrintContext::IsDrawLocked()
```

AST · строки 373–373

```
373 Возвращает Config.bIsDrawLocked
```

<a id="sym-928428"></a>

## WriteSymbol

Shaders/Private/ShaderPrintCommon.ush, строка 381 · function

```
void WriteSymbol(uint Offset,FShaderPrintItem In,FShaderPrintContext Ctx)
```

AST · строки 381–390

```
383 Объявляет — const uint Offset4 = GetSymbolOffset(Offset);
385 Объявляет — const FPackedShaderPrintItem Packed = PackShaderPrintItem(In);
386 Записывает в SHADER_PRINT_RWENTRYBUFFER(Ctx, Offset4 + 0) значение Packed.ScreenPos16bits
387 Записывает в SHADER_PRINT_RWENTRYBUFFER(Ctx, Offset4 + 1) значение Packed.Value
388 Записывает в SHADER_PRINT_RWENTRYBUFFER(Ctx, Offset4 + 2) значение Packed.TypeAndColor
389 Записывает в SHADER_PRINT_RWENTRYBUFFER(Ctx, Offset4 + 3) значение Packed.Metadata
```

<a id="sym-928429"></a>

## ShaderPrint_Internal

Shaders/Private/ShaderPrintCommon.ush, строка 395 · function

```
void ShaderPrint_Internal(FShaderPrintContext Ctx,in FShaderPrintItem Item)
```

AST · строки 395–415

```
398 Если (!Ctx.bIsActive || Ctx.Config.MaxCharacterCount == 0)
400   Завершает вызов без значения
404 Объявляет — int IndexToStore = 0;
405 Вызывает SHADER_PRINT_INTERLOCKEDADD(SHADER_PRINT_RWENTRYBUFFER(Ctx,SHADER_PRINT_COUNTER_OFFSET_SYMBOL), 1, IndexToStore)
409 Если (uint(IndexToStore) >= Ctx.Config.MaxCharacterCount)
411   Завершает вызов без значения
414 Вызывает WriteSymbol(IndexToStore, Item, Ctx)
```

<a id="sym-928430"></a>

## ShaderPrint_Internal

Shaders/Private/ShaderPrintCommon.ush, строка 417 · function

```
void ShaderPrint_Internal(FShaderPrintContext Ctx,in float2 ScreenPos,in int Value,in FFontColor FontColor,in uint Metadata,in int Type)
```

AST · строки 417–426

```
419 Объявляет — FShaderPrintItem Item;
420 Записывает в Item.ScreenPos значение ScreenPos
421 Записывает в Item.Value значение Value
422 Записывает в Item.Type значение Type
423 Записывает в Item.Color значение FontColor.Color
424 Записывает в Item.Metadata значение Metadata
425 Вызывает ShaderPrint_Internal(Ctx, Item)
```

<a id="sym-928431"></a>

## PrintSymbol

Shaders/Private/ShaderPrintCommon.ush, строка 431 · function

```
void PrintSymbol(inout FShaderPrintContext Ctx,in int Symbol,in FFontColor Color)
```

AST · строки 431–438

```
433 Если (Ctx.bIsActive)
435   Вызывает ShaderPrint_Internal(Ctx, Ctx.Pos, Symbol, Color, 0u, SHADER_PRINT_TYPE_SYMBOL)
436   Обновляет Ctx.Pos.x операцией += с Ctx.Config.FontSpacing.x
```

<a id="sym-928432"></a>

## PrintSymbol

Shaders/Private/ShaderPrintCommon.ush, строка 439 · function

```
void PrintSymbol(inout FShaderPrintContext Ctx,in int Symbol)
```

AST · строки 439–439

```
439 Вызывает PrintSymbol(Ctx, Symbol, GetDefaultFontColor())
```

<a id="sym-928433"></a>

## Newline

Shaders/Private/ShaderPrintCommon.ush, строка 441 · function

```
void Newline(inout FShaderPrintContext Ctx)
```

AST · строки 441–451

```
443 Если (Ctx.bIsActive)
445   Записывает в Ctx.RectMax.x значение max(Ctx.RectMax.x, Ctx.Pos.x)
446   Записывает в Ctx.RectMax.y значение Ctx.Pos.y + Ctx.Config.FontSpacing.y
448   Записывает в Ctx.Pos.x значение Ctx.StartPos.x
449   Обновляет Ctx.Pos.y операцией += с Ctx.Config.FontSpacing.y
```

<a id="sym-928434"></a>

## GetCursorPos

Shaders/Private/ShaderPrintCommon.ush, строка 453 · function

```
int2 GetCursorPos(FShaderPrintContext Ctx)
```

AST · строки 453–456

```
455 Возвращает Ctx.Config.CursorCoord
```

<a id="sym-928435"></a>

## InitShaderPrintText

Shaders/Private/ShaderPrintCommon.ush, строка 466 · function

```
FShaderPrintText InitShaderPrintText(uint InIndex)
```

AST · строки 466–471

```
468 Объявляет — FShaderPrintText Out;
469 Записывает в Out.Index значение InIndex
470 Возвращает Out
```

<a id="sym-928436"></a>

## ShaderPrintGetChar

Shaders/Private/ShaderPrintCommon.ush, строка 474 · prototype

```
uint ShaderPrintGetChar(uint InIndex)
```

Комментарий исходника

```
Forward declarations for text accessors
```

<a id="sym-928437"></a>

## ShaderPrintGetOffset

Shaders/Private/ShaderPrintCommon.ush, строка 475 · prototype

```
uint ShaderPrintGetOffset(FShaderPrintText InTextEntry)
```

Реализация для этой записи пока не установлена.

<a id="sym-928438"></a>

## ShaderPrintGetHash

Shaders/Private/ShaderPrintCommon.ush, строка 476 · prototype

```
uint ShaderPrintGetHash(FShaderPrintText InTextEntry)
```

Реализация для этой записи пока не установлена.

<a id="sym-928439"></a>

## ShaderPrintText_Internal

Shaders/Private/ShaderPrintCommon.ush, строка 480 · function

```
ISOLATE float2 ShaderPrintText_Internal(FShaderPrintContext Ctx,bool bIsActive,float2 InPos,FShaderPrintText InTextEntry,FFontColor InColor)
```

AST · строки 480–513

```
483 Если (bIsActive && Ctx.Config.MaxCharacterCount > 0)
485   Объявляет — const uint Begin = ShaderPrintGetOffset(InTextEntry);
486   Объявляет — const uint End = ShaderPrintGetOffset(InitShaderPrintText(InTextEntry.Index + 1));
487   Объявляет — const uint Count = End - Begin;
492   Объявляет — int IndexToStore = 0;
493   Вызывает SHADER_PRINT_INTERLOCKEDADD(SHADER_PRINT_RWENTRYBUFFER(Ctx,SHADER_PRINT_COUNTER_OFFSET_SYMBOL), Count, IndexToStore)
494   Если (uint(IndexToStore + Count) < Ctx.Config.MaxCharacterCount)
496     Цикл — for (uint i = Begin; i < End; ++i)
498       Объявляет — FShaderPrintItem Item;
499       Записывает в Item.ScreenPos значение InPos
500       Записывает в Item.Value значение ShaderPrintGetChar(i)
501       Записывает в Item.Type значение SHADER_PRINT_TYPE_SYMBOL
502       Записывает в Item.Color значение InColor.Color
503       Записывает в Item.Metadata значение 0u
505       Вызывает WriteSymbol(IndexToStore, Item, Ctx)
507       Операция — ++IndexToStore
508       Обновляет InPos.x операцией += с Ctx.Config.FontSpacing.x
512 Возвращает InPos
```

<a id="sym-928440"></a>

## Print

Shaders/Private/ShaderPrintCommon.ush, строка 515 · function

```
void Print(inout FShaderPrintContext Ctx,FShaderPrintText InTextEntry,FFontColor InColor)
```

AST · строки 515–515

```
515 Записывает в Ctx.Pos значение ShaderPrintText_Internal(Ctx, Ctx.bIsActive, Ctx.Pos, InTextEntry, InColor)
```

<a id="sym-928441"></a>

## Print

Shaders/Private/ShaderPrintCommon.ush, строка 516 · function

```
void Print(inout FShaderPrintContext Ctx,FShaderPrintText InTextEntry)
```

AST · строки 516–516

```
516 Записывает в Ctx.Pos значение ShaderPrintText_Internal(Ctx, Ctx.bIsActive, Ctx.Pos, InTextEntry, GetDefaultFontColor())
```

<a id="sym-928442"></a>

## ShaderPrintValue_Internal

Shaders/Private/ShaderPrintCommon.ush, строка 523 · function

```
float2 ShaderPrintValue_Internal(FShaderPrintContext Ctx,float2 ScreenPos,float Value,FFontColor Color,uint MaxDigit,uint MaxDecimal)
```

AST · строки 523–523

```
523 Вызывает ShaderPrint_Internal(Ctx, ScreenPos, asint(Value), Color, MaxDecimal, SHADER_PRINT_TYPE_FLOAT)
523 Обновляет ScreenPos.x операцией += с Ctx.Config.FontSpacing.x * MaxDigit
523 Возвращает ScreenPos
```

<a id="sym-928443"></a>

## ShaderPrintValue_Internal

Shaders/Private/ShaderPrintCommon.ush, строка 524 · function

```
float2 ShaderPrintValue_Internal(FShaderPrintContext Ctx,float2 ScreenPos,int Value,FFontColor Color,uint MaxDigit,uint MaxDecimal)
```

AST · строки 524–524

```
524 Вызывает ShaderPrint_Internal(Ctx, ScreenPos, Value, Color, MaxDecimal, SHADER_PRINT_TYPE_INT)
524 Обновляет ScreenPos.x операцией += с Ctx.Config.FontSpacing.x * MaxDigit
524 Возвращает ScreenPos
```

<a id="sym-928444"></a>

## ShaderPrintValue_Internal

Shaders/Private/ShaderPrintCommon.ush, строка 525 · function

```
float2 ShaderPrintValue_Internal(FShaderPrintContext Ctx,float2 ScreenPos,uint Value,FFontColor Color,uint MaxDigit,uint MaxDecimal)
```

AST · строки 525–525

```
525 Вызывает ShaderPrint_Internal(Ctx, ScreenPos, asint(Value), Color, MaxDecimal, SHADER_PRINT_TYPE_UINT)
525 Обновляет ScreenPos.x операцией += с Ctx.Config.FontSpacing.x * MaxDigit
525 Возвращает ScreenPos
```

<a id="sym-928445"></a>

## ShaderPrintValue_Internal

Shaders/Private/ShaderPrintCommon.ush, строка 526 · function

```
float2 ShaderPrintValue_Internal(FShaderPrintContext Ctx,float2 ScreenPos,bool Value,FFontColor Color,uint MaxDigit,uint MaxDecimal)
```

AST · строки 526–526

```
526 Вызывает ShaderPrint_Internal(Ctx, ScreenPos, asint(Value ? 1u : 0u), Color, MaxDecimal, SHADER_PRINT_TYPE_UINT)
526 Обновляет ScreenPos.x операцией += с Ctx.Config.FontSpacing.x * MaxDigit
526 Возвращает ScreenPos
```

<a id="sym-928446"></a>

## GetCheckboxWidgetSize

Shaders/Private/ShaderPrintCommon.ush, строка 581 · function

```
GetCheckboxWidgetSize(float2 FontSpacing,int2 Resolution)
```

AST · строки 581–584

```
583 Возвращает uint(FontSpacing.x * Resolution.x).xx
```

<a id="sym-928447"></a>

## GetSliderWidgetSize

Shaders/Private/ShaderPrintCommon.ush, строка 586 · function

```
uint2 GetSliderWidgetSize(float2 FontSpacing,int2 Resolution)
```

AST · строки 586–589

```
588 Возвращает uint2(10,1) * uint(FontSpacing.x * Resolution.x)
```

<a id="sym-928448"></a>

## ShaderPrintPackMetadata

Shaders/Private/ShaderPrintCommon.ush, строка 597 · function

```
uint ShaderPrintPackMetadata(uint InHash,uint InIndex)
```

AST · строки 597–600

```
599 Возвращает ((InIndex & 0xFFu) << 24) | (InHash & SHADER_PRINT_STATE_HASH_MASK)
```

<a id="sym-928449"></a>

## ShaderPrintPackMetadata

Shaders/Private/ShaderPrintCommon.ush, строка 601 · function

```
uint ShaderPrintPackMetadata(FShaderPrintMetadata In)
```

Возвращает результат ShaderPrintPackMetadata с аргументами In.Hash, In.Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 601–601

```
601 Возвращает ShaderPrintPackMetadata(In.Hash, In.Index)
```

<a id="sym-928450"></a>

## ShaderPrintUnpackMetadata

Shaders/Private/ShaderPrintCommon.ush, строка 603 · function

```
FShaderPrintMetadata ShaderPrintUnpackMetadata(uint Metadata)
```

AST · строки 603–609

```
605 Объявляет — FShaderPrintMetadata Out;
606 Записывает в Out.Hash значение (Metadata & SHADER_PRINT_STATE_HASH_MASK)
607 Записывает в Out.Index значение (Metadata >> 24) & 0xFF
608 Возвращает Out
```

<a id="sym-928451"></a>

## ShaderPrintGetStateValue

Shaders/Private/ShaderPrintCommon.ush, строка 612 · function

```
bool ShaderPrintGetStateValue(FShaderPrintContext Ctx,in uint InHash,inout uint OutIndex,inout uint OutValue)
```

AST · строки 612–631

```
614 Записывает в OutIndex значение SHADER_PRINT_STATE_INVALID_INDEX
615 Записывает в OutValue значение 0
618 Объявляет — const uint MaxCount = min(SHADER_PRINT_RWSTATEBUFFER(Ctx, SHADER_PRINT_STATE_COUNT_OFFSET), Ctx.Config.MaxStateCount);
619 Цикл — for (uint Index = 0; Index < MaxCount; ++Index)
621   Объявляет — const uint Index3 = Index * SHADER_PRINT_STATE_STRIDE + SHADER_PRINT_STATE_VALUE_OFFSET;
622   Объявляет — const FShaderPrintMetadata Metadata = ShaderPrintUnpackMetadata(SHADER_PRINT_RWSTATEBUFFER(Ctx, Index3 + SHADER_PRINT_STATE_INDEX_METADATA));
623   Если (Metadata.Hash == InHash)
625     Записывает в OutIndex значение Metadata.Index
626     Записывает в OutValue значение SHADER_PRINT_RWSTATEBUFFER(Ctx, Index3 + SHADER_PRINT_STATE_INDEX_VALUE)
627     Возвращает true
630 Возвращает false
```

<a id="sym-928452"></a>

## AddCheckbox

Shaders/Private/ShaderPrintCommon.ush, строка 634 · function

```
bool AddCheckbox(inout FShaderPrintContext Ctx,FShaderPrintText InTextEntry,bool bDefault,in FFontColor InColor)
```

AST · строки 634–684

```
636 Объявляет — uint Index = 0;
637 Объявляет — uint RawValue = 0;
638 Объявляет — const uint Hash = ShaderPrintGetHash(InTextEntry) & SHADER_PRINT_STATE_HASH_MASK;
639 Объявляет — const bool bIsValid = ShaderPrintGetStateValue(Ctx, Hash, Index, RawValue);
640 Записывает в RawValue значение bIsValid ? RawValue : (bDefault ? 0x1 : 0x0)
642 Если (Ctx.bIsActive)
644   Объявляет — const uint2 Coord = Ctx.Pos * Ctx.Config.Resolution;
645   Объявляет — const uint2 Cusor = Ctx.Config.CursorCoord;
646   Объявляет — const uint2 WidgetSize = GetCheckboxWidgetSize(Ctx.Config.FontSpacing, Ctx.Config.Resolution);
647   Объявляет — const uint2 WidgetMax = uint2(Coord.x + WidgetSize.x, Coord.y + WidgetSize.y / 2);
648   Объявляет — const uint2 WidgetMin = uint2(Coord.x, Coord.y - WidgetSize.y / 2);
649   Объявляет — const bool bIsInside = all(Cusor >= WidgetMin) && all(Cusor <= WidgetMax);
651   Объявляет — const bool bWasInside = RawValue & 0x2;
655   Если (bIsInside)
657     Если (!bWasInside)
660       Записывает в RawValue значение ((RawValue & 0x1) == 1 ? 0x0 : 0x1) | 0x2
663   Иначе
665     Записывает в RawValue значение (RawValue & 0x1)
668   Объявляет — FShaderPrintItem E;
669   Записывает в E.ScreenPos значение Ctx.Pos
670   Записывает в E.Value значение RawValue
671   Записывает в E.Type значение SHADER_PRINT_TYPE_CHECK
672   Записывает в E.Color значение bIsInside ? FontYellow.Color : FontWhite.Color
673   Записывает в E.Metadata значение ShaderPrintPackMetadata(Hash, Index)
674   Вызывает ShaderPrint_Internal(Ctx, E)
676   Обновляет Ctx.Pos.x операцией += с float(WidgetSize.x) / float(Ctx.Config.Resolution.x) + Ctx.Config.FontSpacing.x
679   Вызывает Print(Ctx, InTextEntry, InColor)
680   Обновляет Ctx.Pos.x операцией += с Ctx.Config.FontSpacing.x
683 Возвращает RawValue & 0x1
```

<a id="sym-928453"></a>

## AddSlider

Shaders/Private/ShaderPrintCommon.ush, строка 687 · function

```
float AddSlider(inout FShaderPrintContext Ctx,FShaderPrintText InTextEntry,float bDefault,in FFontColor InColor,float InMin=0.f,float InMax=1.f)
```

AST · строки 687–732

```
691 Объявляет — uint Index = 0;
692 Объявляет — uint RawValue = 0;
693 Объявляет — const uint Hash = ShaderPrintGetHash(InTextEntry) & SHADER_PRINT_STATE_HASH_MASK;
694 Объявляет — const bool bIsValid = ShaderPrintGetStateValue(Ctx, Hash, Index, RawValue);
695 Объявляет — float NormalizedValue = bIsValid ? asfloat(RawValue) : bDefault;
696 Объявляет — float Value = NormalizedValue * (InMax - InMin) + InMin;
698 Если (Ctx.bIsActive)
700   Объявляет — const uint2 Coord = Ctx.Pos * Ctx.Config.Resolution;
701   Объявляет — const uint2 Cusor = Ctx.Config.CursorCoord;
702   Объявляет — const uint2 WidgetSize = GetSliderWidgetSize(Ctx.Config.FontSpacing, Ctx.Config.Resolution);
703   Объявляет — const uint2 WidgetMax = uint2(Coord.x + WidgetSize.x, Coord.y + WidgetSize.y / 2);
704   Объявляет — const uint2 WidgetMin = uint2(Coord.x, Coord.y - WidgetSize.y / 2);
705   Объявляет — const bool bIsInside = all(Cusor >= WidgetMin) && all(Cusor <= WidgetMax);
708   Если (bIsInside)
710     Объявляет — const float S = saturate(float(Cusor.x - WidgetMin.x) / float(WidgetMax.x - WidgetMin.x));
711     Записывает в Value значение lerp(InMin, InMax, S)
714   Записывает в NormalizedValue значение saturate((Value - InMin) / (InMax - InMin))
716   Объявляет — FShaderPrintItem E;
717   Записывает в E.ScreenPos значение Ctx.Pos
718   Записывает в E.Value значение asint(NormalizedValue)
719   Записывает в E.Type значение SHADER_PRINT_TYPE_SLIDER
720   Записывает в E.Color значение bIsInside ? FontYellow.Color : FontWhite.Color
721   Записывает в E.Metadata значение ShaderPrintPackMetadata(Hash, Index)
722   Вызывает ShaderPrint_Internal(Ctx, E)
724   Обновляет Ctx.Pos.x операцией += с float(WidgetSize.x) / float(Ctx.Config.Resolution.x) + Ctx.Config.FontSpacing.x
727   Вызывает Print(Ctx, InTextEntry, InColor)
728   Обновляет Ctx.Pos.x операцией += с Ctx.Config.FontSpacing.x
731 Возвращает Value
```

<a id="sym-928454"></a>

## UnpackTriangleElement

Shaders/Private/ShaderPrintCommon.ush, строка 756 · function

```
FTriangleElement UnpackTriangleElement(FPackedTriangleElement In)
```

AST · строки 756–779

```
758 Объявляет — FTriangleElement Out = (FTriangleElement)0;
760 Записывает в Out.Pos0.x значение asfloat(In.Packed0.x)
761 Записывает в Out.Pos0.y значение asfloat(In.Packed0.y)
762 Записывает в Out.Pos0.z значение asfloat(In.Packed0.z)
763 Записывает в Out.Color значение float4((In.Packed0.w >> 24) & 0xFF, (In.Packed0.w >> 16) & 0xFF, (In.Packed0.w >> 8) & 0xFF, (In.Packed0.w) & 0xFF) / 255.0f
766 Записывает в Out.Pos1.x значение asfloat(In.Packed1.x)
767 Записывает в Out.Pos1.y значение asfloat(In.Packed1.y)
768 Записывает в Out.Pos1.z значение asfloat(In.Packed1.z)
771 Записывает в Out.bIsScreenSpace значение (In.Packed1.w & 0x1) > 0u
774 Записывает в Out.Pos2.x значение asfloat(In.Packed2.x)
775 Записывает в Out.Pos2.y значение asfloat(In.Packed2.y)
776 Записывает в Out.Pos2.z значение asfloat(In.Packed2.z)
778 Возвращает Out
```

<a id="sym-928455"></a>

## PackTriangleElement

Shaders/Private/ShaderPrintCommon.ush, строка 781 · function

```
FPackedTriangleElement PackTriangleElement(FTriangleElement In)
```

AST · строки 781–801

```
783 Объявляет — uint4 PackedC = uint4(255.0f * saturate(In.Color));
785 Объявляет — FPackedTriangleElement Out = (FPackedTriangleElement)0;
786 Записывает в Out.Packed0.x значение asuint(In.Pos0.x)
787 Записывает в Out.Packed0.y значение asuint(In.Pos0.y)
788 Записывает в Out.Packed0.z значение asuint(In.Pos0.z)
789 Записывает в Out.Packed0.w значение (PackedC.x << 24) | (PackedC.y << 16) | (PackedC.z << 8) | (PackedC.w)
791 Записывает в Out.Packed1.x значение asuint(In.Pos1.x)
792 Записывает в Out.Packed1.y значение asuint(In.Pos1.y)
793 Записывает в Out.Packed1.z значение asuint(In.Pos1.z)
794 Записывает в Out.Packed1.w значение In.bIsScreenSpace ? 0x1 : 0x0
796 Записывает в Out.Packed2.x значение asuint(In.Pos2.x)
797 Записывает в Out.Packed2.y значение asuint(In.Pos2.y)
798 Записывает в Out.Packed2.z значение asuint(In.Pos2.z)
799 Записывает в Out.Packed2.w значение 0
800 Возвращает Out
```

<a id="sym-928456"></a>

## UnpackTriangleElement

Shaders/Private/ShaderPrintCommon.ush, строка 803 · function

```
FTriangleElement UnpackTriangleElement(Buffer<uint> InPrimitiveBuffer,uint InIndex,uint MaxCharacterCount,uint MaxLineCount)
```

AST · строки 803–823

```
805 Объявляет — const uint Index12 = GetPrimitiveTriangleOffset(InIndex, MaxCharacterCount, MaxLineCount);
807 Объявляет — FPackedTriangleElement Out = (FPackedTriangleElement)0;
808 Записывает в Out.Packed0.x значение InPrimitiveBuffer[Index12 + 0]
809 Записывает в Out.Packed0.y значение InPrimitiveBuffer[Index12 + 1]
810 Записывает в Out.Packed0.z значение InPrimitiveBuffer[Index12 + 2]
811 Записывает в Out.Packed0.w значение InPrimitiveBuffer[Index12 + 3]
813 Записывает в Out.Packed1.x значение InPrimitiveBuffer[Index12 + 4]
814 Записывает в Out.Packed1.y значение InPrimitiveBuffer[Index12 + 5]
815 Записывает в Out.Packed1.z значение InPrimitiveBuffer[Index12 + 6]
816 Записывает в Out.Packed1.w значение InPrimitiveBuffer[Index12 + 7]
818 Записывает в Out.Packed2.x значение InPrimitiveBuffer[Index12 + 8]
819 Записывает в Out.Packed2.y значение InPrimitiveBuffer[Index12 + 9]
820 Записывает в Out.Packed2.z значение InPrimitiveBuffer[Index12 + 10]
821 Записывает в Out.Packed2.w значение InPrimitiveBuffer[Index12 + 11]
822 Возвращает UnpackTriangleElement(Out)
```

<a id="sym-928457"></a>

## AllocateTriangleElement

Shaders/Private/ShaderPrintCommon.ush, строка 825 · function

```
bool AllocateTriangleElement(FShaderPrintContext Ctx,uint Count,inout uint OutIndex)
```

AST · строки 825–835

```
827 Записывает в OutIndex значение 0
828 Если (Ctx.Config.MaxTriangleCount == 0)
830   Возвращает false
833 Вызывает SHADER_PRINT_INTERLOCKEDADD(SHADER_PRINT_RWENTRYBUFFER(Ctx,SHADER_PRINT_COUNTER_OFFSET_TRIANGLE), Count, OutIndex)
834 Возвращает (OutIndex + Count) < Ctx.Config.MaxTriangleCount
```

<a id="sym-928458"></a>

## AddTriangleElement

Shaders/Private/ShaderPrintCommon.ush, строка 837 · function

```
void AddTriangleElement(FShaderPrintContext Ctx,FTriangleElement In,uint Index)
```

AST · строки 837–856

```
839 Объявляет — const uint Index12 = GetPrimitiveTriangleOffset(Index, Ctx.Config.MaxCharacterCount, Ctx.Config.MaxLineCount);
841 Объявляет — FPackedTriangleElement Out = PackTriangleElement(In);
842 Записывает в SHADER_PRINT_RWENTRYBUFFER(Ctx, Index12 + 0) значение Out.Packed0.x
843 Записывает в SHADER_PRINT_RWENTRYBUFFER(Ctx, Index12 + 1) значение Out.Packed0.y
844 Записывает в SHADER_PRINT_RWENTRYBUFFER(Ctx, Index12 + 2) значение Out.Packed0.z
845 Записывает в SHADER_PRINT_RWENTRYBUFFER(Ctx, Index12 + 3) значение Out.Packed0.w
847 Записывает в SHADER_PRINT_RWENTRYBUFFER(Ctx, Index12 + 4) значение Out.Packed1.x
848 Записывает в SHADER_PRINT_RWENTRYBUFFER(Ctx, Index12 + 5) значение Out.Packed1.y
849 Записывает в SHADER_PRINT_RWENTRYBUFFER(Ctx, Index12 + 6) значение Out.Packed1.z
850 Записывает в SHADER_PRINT_RWENTRYBUFFER(Ctx, Index12 + 7) значение Out.Packed1.w
852 Записывает в SHADER_PRINT_RWENTRYBUFFER(Ctx, Index12 + 8) значение Out.Packed2.x
853 Записывает в SHADER_PRINT_RWENTRYBUFFER(Ctx, Index12 + 9) значение Out.Packed2.y
854 Записывает в SHADER_PRINT_RWENTRYBUFFER(Ctx, Index12 + 10) значение Out.Packed2.z
855 Записывает в SHADER_PRINT_RWENTRYBUFFER(Ctx, Index12 + 11) значение Out.Packed2.w
```

<a id="sym-928459"></a>

## AddFilledTriangleTWS

Shaders/Private/ShaderPrintCommon.ush, строка 860 · function

```
void AddFilledTriangleTWS(FShaderPrintContext Ctx,float3 Pos0,float3 Pos1,float3 Pos2,float4 Color)
```

AST · строки 860–877

```
862 Если (Ctx.bIsActive)
864   Объявляет — uint Offset = 0;
865   Если (AllocateTriangleElement(Ctx, 1, Offset))
867     Объявляет — FTriangleElement Element;
868     Записывает в Element.bIsScreenSpace значение false
869     Записывает в Element.Color значение Color
871     Записывает в Element.Pos0 значение Pos0
872     Записывает в Element.Pos1 значение Pos1
873     Записывает в Element.Pos2 значение Pos2
874     Вызывает AddTriangleElement(Ctx, Element, Offset + 0)
```

<a id="sym-928460"></a>

## AddFilledTriangleWS

Shaders/Private/ShaderPrintCommon.ush, строка 879 · function

```
void AddFilledTriangleWS(FShaderPrintContext Ctx,float3 Pos0,float3 Pos1,float3 Pos2,float4 Color)
```

Передаёт управление AddFilledTriangleTWS с аргументами Ctx, Pos0 + Ctx.Config.TranslatedWorldOffset, Pos1 + Ctx.Config.TranslatedWorldOffset, Pos2 + Ctx.Config.TranslatedWorldOffset, Color. Сам вызов записан как отдельная инструкция.

AST · строки 879–879

```
879 Вызывает AddFilledTriangleTWS(Ctx, Pos0 + Ctx.Config.TranslatedWorldOffset, Pos1 + Ctx.Config.TranslatedWorldOffset, Pos2 + Ctx.Config.TranslatedWorldOffset, Color)
```

<a id="sym-928461"></a>

## AddFilledQuadTWS

Shaders/Private/ShaderPrintCommon.ush, строка 884 · function

```
void AddFilledQuadTWS(FShaderPrintContext Ctx,float3 Pos0,float3 Pos1,float3 Pos2,float3 Pos3,float4 Color)
```

AST · строки 884–906

```
886 Если (Ctx.bIsActive)
888   Объявляет — uint Offset = 0;
889   Если (AllocateTriangleElement(Ctx, 2, Offset))
891     Объявляет — FTriangleElement Element;
892     Записывает в Element.bIsScreenSpace значение false
893     Записывает в Element.Color значение Color
895     Записывает в Element.Pos0 значение Pos0
896     Записывает в Element.Pos1 значение Pos1
897     Записывает в Element.Pos2 значение Pos2
898     Вызывает AddTriangleElement(Ctx, Element, Offset + 0)
900     Записывает в Element.Pos0 значение Pos0
901     Записывает в Element.Pos1 значение Pos2
902     Записывает в Element.Pos2 значение Pos3
903     Вызывает AddTriangleElement(Ctx, Element, Offset + 1)
```

<a id="sym-928462"></a>

## AddFilledQuadWS

Shaders/Private/ShaderPrintCommon.ush, строка 908 · function

```
void AddFilledQuadWS(FShaderPrintContext Ctx,float3 Pos0,float3 Pos1,float3 Pos2,float3 Pos3,float4 Color)
```

Передаёт управление AddFilledQuadTWS с аргументами Ctx, Pos0 + Ctx.Config.TranslatedWorldOffset, Pos1 + Ctx.Config.TranslatedWorldOffset, Pos2 + Ctx.Config.TranslatedWorldOffset, Pos3 + Ctx.Config.TranslatedWorldOffset, Color. Сам вызов записан как отдельная инструкция.

AST · строки 908–908

```
908 Вызывает AddFilledQuadTWS(Ctx, Pos0 + Ctx.Config.TranslatedWorldOffset, Pos1 + Ctx.Config.TranslatedWorldOffset, Pos2 + Ctx.Config.TranslatedWorldOffset, Pos3 + Ctx.Config.TranslatedWorldOffset, Color)
```

<a id="sym-928463"></a>

## AddFilledQuadSS

Shaders/Private/ShaderPrintCommon.ush, строка 913 · function

```
void AddFilledQuadSS(FShaderPrintContext Ctx,float2 InPosInPixel0,float2 InPosInPixel2,float4 Color)
```

AST · строки 913–944

```
915 Если (Ctx.bIsActive)
917   Объявляет — const float2 InPosInPixel1 = float2(InPosInPixel2.x, InPosInPixel0.y);
918   Объявляет — const float2 InPosInPixel3 = float2(InPosInPixel0.x, InPosInPixel2.y);
920   Объявляет — const float Depth = 0.5f;
921   Объявляет — const float3 Pos0 = float3((InPosInPixel0) / float2(Ctx.Config.Resolution), Depth);
922   Объявляет — const float3 Pos1 = float3((InPosInPixel1) / float2(Ctx.Config.Resolution), Depth);
923   Объявляет — const float3 Pos2 = float3((InPosInPixel2) / float2(Ctx.Config.Resolution), Depth);
924   Объявляет — const float3 Pos3 = float3((InPosInPixel3) / float2(Ctx.Config.Resolution), Depth);
926   Объявляет — uint Offset = 0;
927   Если (AllocateTriangleElement(Ctx, 2, Offset))
929     Объявляет — FTriangleElement Element;
930     Записывает в Element.bIsScreenSpace значение true
931     Записывает в Element.Color значение Color
933     Записывает в Element.Pos0 значение Pos0
934     Записывает в Element.Pos1 значение Pos1
935     Записывает в Element.Pos2 значение Pos2
936     Вызывает AddTriangleElement(Ctx, Element, Offset + 0)
938     Записывает в Element.Pos0 значение Pos0
939     Записывает в Element.Pos1 значение Pos2
940     Записывает в Element.Pos2 значение Pos3
941     Вызывает AddTriangleElement(Ctx, Element, Offset + 1)
```

<a id="sym-928464"></a>

## UnpackLineElement

Shaders/Private/ShaderPrintCommon.ush, строка 964 · function

```
FLineElement UnpackLineElement(FPackedLineElement In)
```

AST · строки 964–983

```
966 Объявляет — FLineElement Out = (FLineElement)0;
968 Записывает в Out.Pos0.x значение asfloat(In.Packed0.x)
969 Записывает в Out.Pos0.y значение asfloat(In.Packed0.y)
970 Записывает в Out.Pos0.z значение asfloat(In.Packed0.z)
971 Записывает в Out.Color0 значение float4((In.Packed0.w >> 24) & 0xFF, (In.Packed0.w >> 16) & 0xFF, (In.Packed0.w >> 8) & 0xFF, (In.Packed0.w) & 0xFF) / 255.0f
974 Записывает в Out.Pos1.x значение asfloat(In.Packed1.x)
975 Записывает в Out.Pos1.y значение asfloat(In.Packed1.y)
976 Записывает в Out.Pos1.z значение asfloat(In.Packed1.z)
977 Записывает в Out.Color1 значение float4((In.Packed1.w >> 24) & 0xFF, (In.Packed1.w >> 16) & 0xFF, (In.Packed1.w >> 8) & 0xFF, (In.Packed1.w) & 0xFF) / 255.0f
980 Записывает в Out.bIsScreenSpace значение (In.Packed1.w & 0x1) > 0u
982 Возвращает Out
```

<a id="sym-928465"></a>

## PackLineElement

Shaders/Private/ShaderPrintCommon.ush, строка 985 · function

```
FPackedLineElement PackLineElement(FLineElement In)
```

AST · строки 985–1005

```
987 Объявляет — uint4 PackedC0 = uint4(255.0f * saturate(In.Color0));
988 Объявляет — uint4 PackedC1 = uint4(255.0f * saturate(In.Color1));
991 Записывает в PackedC1 значение PackedC1 & 0xFE
992 Записывает в PackedC1 значение PackedC1 | (In.bIsScreenSpace ? 0x1 : 0x0)
994 Объявляет — FPackedLineElement Out = (FPackedLineElement)0;
995 Записывает в Out.Packed0.x значение asuint(In.Pos0.x)
996 Записывает в Out.Packed0.y значение asuint(In.Pos0.y)
997 Записывает в Out.Packed0.z значение asuint(In.Pos0.z)
998 Записывает в Out.Packed0.w значение (PackedC0.x << 24) | (PackedC0.y << 16) | (PackedC0.z << 8) | (PackedC0.w)
1000 Записывает в Out.Packed1.x значение asuint(In.Pos1.x)
1001 Записывает в Out.Packed1.y значение asuint(In.Pos1.y)
1002 Записывает в Out.Packed1.z значение asuint(In.Pos1.z)
1003 Записывает в Out.Packed1.w значение (PackedC1.x << 24) | (PackedC1.y << 16) | (PackedC1.z << 8) | (PackedC1.w)
1004 Возвращает Out
```

<a id="sym-928466"></a>

## UnpackLineElement

Shaders/Private/ShaderPrintCommon.ush, строка 1007 · function

```
FLineElement UnpackLineElement(Buffer<uint> InPrimitiveBuffer,uint InIndex,uint MaxCharacterCount)
```

AST · строки 1007–1022

```
1009 Объявляет — const uint Index8 = GetPrimitiveLineOffset(InIndex, MaxCharacterCount);
1011 Объявляет — FPackedLineElement Out = (FPackedLineElement)0;
1012 Записывает в Out.Packed0.x значение InPrimitiveBuffer[Index8 + 0]
1013 Записывает в Out.Packed0.y значение InPrimitiveBuffer[Index8 + 1]
1014 Записывает в Out.Packed0.z значение InPrimitiveBuffer[Index8 + 2]
1015 Записывает в Out.Packed0.w значение InPrimitiveBuffer[Index8 + 3]
1017 Записывает в Out.Packed1.x значение InPrimitiveBuffer[Index8 + 4]
1018 Записывает в Out.Packed1.y значение InPrimitiveBuffer[Index8 + 5]
1019 Записывает в Out.Packed1.z значение InPrimitiveBuffer[Index8 + 6]
1020 Записывает в Out.Packed1.w значение InPrimitiveBuffer[Index8 + 7]
1021 Возвращает UnpackLineElement(Out)
```

<a id="sym-928467"></a>

## AllocateLineElement

Shaders/Private/ShaderPrintCommon.ush, строка 1024 · function

```
bool AllocateLineElement(FShaderPrintContext Ctx,uint Count,inout uint OutIndex)
```

AST · строки 1024–1034

```
1026 Записывает в OutIndex значение 0
1027 Если (Ctx.Config.MaxLineCount == 0)
1029   Возвращает false
1032 Вызывает SHADER_PRINT_INTERLOCKEDADD(SHADER_PRINT_RWENTRYBUFFER(Ctx,SHADER_PRINT_COUNTER_OFFSET_LINE), Count, OutIndex)
1033 Возвращает (OutIndex + Count) < Ctx.Config.MaxLineCount
```

<a id="sym-928468"></a>

## AddLineElement

Shaders/Private/ShaderPrintCommon.ush, строка 1036 · function

```
void AddLineElement(FShaderPrintContext Ctx,FLineElement In,uint Index)
```

AST · строки 1036–1050

```
1038 Объявляет — const uint Index8 = GetPrimitiveLineOffset(Index, Ctx.Config.MaxCharacterCount);
1040 Объявляет — FPackedLineElement Out = PackLineElement(In);
1041 Записывает в SHADER_PRINT_RWENTRYBUFFER(Ctx,Index8 + 0) значение Out.Packed0.x
1042 Записывает в SHADER_PRINT_RWENTRYBUFFER(Ctx,Index8 + 1) значение Out.Packed0.y
1043 Записывает в SHADER_PRINT_RWENTRYBUFFER(Ctx,Index8 + 2) значение Out.Packed0.z
1044 Записывает в SHADER_PRINT_RWENTRYBUFFER(Ctx,Index8 + 3) значение Out.Packed0.w
1046 Записывает в SHADER_PRINT_RWENTRYBUFFER(Ctx,Index8 + 4) значение Out.Packed1.x
1047 Записывает в SHADER_PRINT_RWENTRYBUFFER(Ctx,Index8 + 5) значение Out.Packed1.y
1048 Записывает в SHADER_PRINT_RWENTRYBUFFER(Ctx,Index8 + 6) значение Out.Packed1.z
1049 Записывает в SHADER_PRINT_RWENTRYBUFFER(Ctx,Index8 + 7) значение Out.Packed1.w
```

<a id="sym-928469"></a>

## AddLineTWS

Shaders/Private/ShaderPrintCommon.ush, строка 1055 · function

```
void AddLineTWS(FShaderPrintContext Ctx,float3 Pos0,float3 Pos1,float4 Color0,float4 Color1)
```

AST · строки 1055–1071

```
1057 Если (Ctx.bIsActive)
1059   Объявляет — uint Offset = 0;
1060   Если (AllocateLineElement(Ctx, 1, Offset))
1062     Объявляет — FLineElement Element;
1063     Записывает в Element.Pos0 значение Pos0
1064     Записывает в Element.Pos1 значение Pos1
1065     Записывает в Element.Color0 значение Color0
1066     Записывает в Element.Color1 значение Color1
1067     Записывает в Element.bIsScreenSpace значение false
1068     Вызывает AddLineElement(Ctx, Element, Offset)
```

<a id="sym-928470"></a>

## AddLineTWS

Shaders/Private/ShaderPrintCommon.ush, строка 1073 · function

```
void AddLineTWS(FShaderPrintContext Ctx,float3 Pos0,float3 Pos1,float4 Color)
```

Передаёт управление AddLineTWS с аргументами Ctx, Pos0, Pos1, Color, Color. Сам вызов записан как отдельная инструкция.

AST · строки 1073–1073

```
1073 Вызывает AddLineTWS(Ctx, Pos0, Pos1, Color, Color)
```

<a id="sym-928471"></a>

## AddLineWS

Shaders/Private/ShaderPrintCommon.ush, строка 1074 · function

```
void AddLineWS(FShaderPrintContext Ctx,float3 Pos0,float3 Pos1,float4 Color)
```

Передаёт управление AddLineTWS с аргументами Ctx, Pos0+Ctx.Config.TranslatedWorldOffset, Pos1+Ctx.Config.TranslatedWorldOffset, Color, Color. Сам вызов записан как отдельная инструкция.

AST · строки 1074–1074

```
1074 Вызывает AddLineTWS(Ctx, Pos0+Ctx.Config.TranslatedWorldOffset, Pos1+Ctx.Config.TranslatedWorldOffset, Color, Color)
```

<a id="sym-928472"></a>

## AddLineWS

Shaders/Private/ShaderPrintCommon.ush, строка 1075 · function

```
void AddLineWS(FShaderPrintContext Ctx,float3 Pos0,float3 Pos1,float4 Color0,float4 Color1)
```

Передаёт управление AddLineTWS с аргументами Ctx, Pos0+Ctx.Config.TranslatedWorldOffset, Pos1+Ctx.Config.TranslatedWorldOffset, Color0, Color1. Сам вызов записан как отдельная инструкция.

AST · строки 1075–1075

```
1075 Вызывает AddLineTWS(Ctx, Pos0+Ctx.Config.TranslatedWorldOffset, Pos1+Ctx.Config.TranslatedWorldOffset, Color0, Color1)
```

<a id="sym-928473"></a>

## AddLine

Shaders/Private/ShaderPrintCommon.ush, строка 1076 · function

```
void AddLine(FShaderPrintContext Ctx,float3 Pos0,float3 Pos1,float4 Color)
```

Передаёт управление AddLineTWS с аргументами Ctx, Pos0+Ctx.Config.TranslatedWorldOffset, Pos1+Ctx.Config.TranslatedWorldOffset, Color, Color. Сам вызов записан как отдельная инструкция.

AST · строки 1076–1076

```
1076 Вызывает AddLineTWS(Ctx, Pos0+Ctx.Config.TranslatedWorldOffset, Pos1+Ctx.Config.TranslatedWorldOffset, Color, Color)
```

<a id="sym-928474"></a>

## AddLine

Shaders/Private/ShaderPrintCommon.ush, строка 1077 · function

```
void AddLine(FShaderPrintContext Ctx,float3 Pos0,float3 Pos1,float4 Color0,float4 Color1)
```

Передаёт управление AddLineTWS с аргументами Ctx, Pos0+Ctx.Config.TranslatedWorldOffset, Pos1+Ctx.Config.TranslatedWorldOffset, Color0, Color1. Сам вызов записан как отдельная инструкция.

AST · строки 1077–1077

```
1077 Вызывает AddLineTWS(Ctx, Pos0+Ctx.Config.TranslatedWorldOffset, Pos1+Ctx.Config.TranslatedWorldOffset, Color0, Color1)
```

<a id="sym-928475"></a>

## AddLineSS

Shaders/Private/ShaderPrintCommon.ush, строка 1080 · function

```
void AddLineSS(FShaderPrintContext Ctx,float2 InPosInPixel0,float2 InPosInPixel1,float4 Color0,float4 Color1)
```

AST · строки 1080–1099

```
1082 Если (Ctx.bIsActive)
1084   Объявляет — const float2 Pos0 = float2(InPosInPixel0) / float2(Ctx.Config.Resolution);
1085   Объявляет — const float2 Pos1 = float2(InPosInPixel1) / float2(Ctx.Config.Resolution);
1087   Объявляет — uint Offset = 0;
1088   Если (AllocateLineElement(Ctx, 1, Offset))
1090     Объявляет — FLineElement Element;
1091     Записывает в Element.Pos0 значение float3(Pos0, 0)
1092     Записывает в Element.Pos1 значение float3(Pos1, 0)
1093     Записывает в Element.Color0 значение Color0
1094     Записывает в Element.Color1 значение Color1
1095     Записывает в Element.bIsScreenSpace значение true
1096     Вызывает AddLineElement(Ctx, Element, Offset)
```

<a id="sym-928476"></a>

## AddLineSS

Shaders/Private/ShaderPrintCommon.ush, строка 1101 · function

```
void AddLineSS(FShaderPrintContext Ctx,float2 Pos0,float2 Pos1,float4 Color)
```

Передаёт управление AddLineSS с аргументами Ctx, Pos0, Pos1, Color, Color. Сам вызов записан как отдельная инструкция.

AST · строки 1101–1101

```
1101 Вызывает AddLineSS(Ctx, Pos0, Pos1, Color, Color)
```

<a id="sym-928477"></a>

## AddQuadTWS

Shaders/Private/ShaderPrintCommon.ush, строка 1106 · function

```
void AddQuadTWS(FShaderPrintContext Ctx,float3 Pos0,float3 Pos1,float3 Pos2,float3 Pos3,float4 Color)
```

AST · строки 1106–1122

```
1108 Если (Ctx.bIsActive)
1110   Объявляет — uint Offset = 0;
1111   Если (AllocateLineElement(Ctx, 4, Offset))
1113     Объявляет — FLineElement Element;
1114     Записывает в Element.bIsScreenSpace значение false
1115     Записывает в Element.Color0 значение Element.Color1 = Color
1116     Записывает в Element.Pos0 значение Pos0
1116     Записывает в Element.Pos1 значение Pos1
1116     Вызывает AddLineElement(Ctx, Element, Offset + 0)
1117     Записывает в Element.Pos0 значение Pos1
1117     Записывает в Element.Pos1 значение Pos2
1117     Вызывает AddLineElement(Ctx, Element, Offset + 1)
1118     Записывает в Element.Pos0 значение Pos2
1118     Записывает в Element.Pos1 значение Pos3
1118     Вызывает AddLineElement(Ctx, Element, Offset + 2)
1119     Записывает в Element.Pos0 значение Pos3
1119     Записывает в Element.Pos1 значение Pos0
1119     Вызывает AddLineElement(Ctx, Element, Offset + 3)
```

<a id="sym-928478"></a>

## AddQuadWS

Shaders/Private/ShaderPrintCommon.ush, строка 1124 · function

```
void AddQuadWS(FShaderPrintContext Ctx,float3 Pos0,float3 Pos1,float3 Pos2,float3 Pos3,float4 Color)
```

Передаёт управление AddQuadTWS с аргументами Ctx, Pos0+Ctx.Config.TranslatedWorldOffset, Pos1+Ctx.Config.TranslatedWorldOffset, Pos2+Ctx.Config.TranslatedWorldOffset, Pos3+Ctx.Config.TranslatedWorldOffset, Color. Сам вызов записан как отдельная инструкция.

AST · строки 1124–1124

```
1124 Вызывает AddQuadTWS(Ctx, Pos0+Ctx.Config.TranslatedWorldOffset, Pos1+Ctx.Config.TranslatedWorldOffset, Pos2+Ctx.Config.TranslatedWorldOffset, Pos3+Ctx.Config.TranslatedWorldOffset, Color)
```

<a id="sym-928479"></a>

## AddQuad

Shaders/Private/ShaderPrintCommon.ush, строка 1125 · function

```
void AddQuad(FShaderPrintContext Ctx,float3 Pos0,float3 Pos1,float3 Pos2,float3 Pos3,float4 Color)
```

Передаёт управление AddQuadTWS с аргументами Ctx, Pos0+Ctx.Config.TranslatedWorldOffset, Pos1+Ctx.Config.TranslatedWorldOffset, Pos2+Ctx.Config.TranslatedWorldOffset, Pos3+Ctx.Config.TranslatedWorldOffset, Color. Сам вызов записан как отдельная инструкция.

AST · строки 1125–1125

```
1125 Вызывает AddQuadTWS(Ctx, Pos0+Ctx.Config.TranslatedWorldOffset, Pos1+Ctx.Config.TranslatedWorldOffset, Pos2+Ctx.Config.TranslatedWorldOffset, Pos3+Ctx.Config.TranslatedWorldOffset, Color)
```

<a id="sym-928480"></a>

## AddQuadSS

Shaders/Private/ShaderPrintCommon.ush, строка 1128 · function

```
void AddQuadSS(FShaderPrintContext Ctx,float2 MinPos,float2 MaxPos,float4 Color)
```

AST · строки 1128–1152

```
1130 Если (Ctx.bIsActive)
1132   Объявляет — uint Offset = 0;
1133   Если (AllocateLineElement(Ctx, 4, Offset))
1135     Записывает в MinPos значение float2(MinPos) / float2(Ctx.Config.Resolution)
1136     Записывает в MaxPos значение float2(MaxPos) / float2(Ctx.Config.Resolution)
1138     Объявляет — float3 Pos0 = float3(MinPos.x, MinPos.y, 0);
1139     Объявляет — float3 Pos1 = float3(MaxPos.x, MinPos.y, 0);
1140     Объявляет — float3 Pos2 = float3(MaxPos.x, MaxPos.y, 0);
1141     Объявляет — float3 Pos3 = float3(MinPos.x, MaxPos.y, 0);
1143     Объявляет — FLineElement Element;
1144     Записывает в Element.bIsScreenSpace значение true
1145     Записывает в Element.Color0 значение Element.Color1 = Color
1146     Записывает в Element.Pos0 значение Pos0
1146     Записывает в Element.Pos1 значение Pos1
1146     Вызывает AddLineElement(Ctx, Element, Offset + 0)
1147     Записывает в Element.Pos0 значение Pos1
1147     Записывает в Element.Pos1 значение Pos2
1147     Вызывает AddLineElement(Ctx, Element, Offset + 1)
1148     Записывает в Element.Pos0 значение Pos2
1148     Записывает в Element.Pos1 значение Pos3
1148     Вызывает AddLineElement(Ctx, Element, Offset + 2)
1149     Записывает в Element.Pos0 значение Pos3
1149     Записывает в Element.Pos1 значение Pos0
1149     Вызывает AddLineElement(Ctx, Element, Offset + 3)
```

<a id="sym-928481"></a>

## AddAABBTWS

Shaders/Private/ShaderPrintCommon.ush, строка 1157 · function

```
void AddAABBTWS(FShaderPrintContext Ctx,float3 Min,float3 Max,float4 Color)
```

AST · строки 1157–1193

```
1159 Если (Ctx.bIsActive)
1161   Объявляет — uint Offset = 0;
1162   Если (AllocateLineElement(Ctx, 12, Offset))
1164     Объявляет — float3 P0 = float3(Min.x, Min.y, Min.z);
1165     Объявляет — float3 P1 = float3(Max.x, Min.y, Min.z);
1166     Объявляет — float3 P2 = float3(Max.x, Max.y, Min.z);
1167     Объявляет — float3 P3 = float3(Min.x, Max.y, Min.z);
1168     Объявляет — float3 P4 = float3(Min.x, Min.y, Max.z);
1169     Объявляет — float3 P5 = float3(Max.x, Min.y, Max.z);
1170     Объявляет — float3 P6 = float3(Max.x, Max.y, Max.z);
1171     Объявляет — float3 P7 = float3(Min.x, Max.y, Max.z);
1173     Объявляет — FLineElement Element;
1174     Записывает в Element.bIsScreenSpace значение false
1175     Записывает в Element.Color0 значение Element.Color1 = Color
1177     Записывает в Element.Pos0 значение P0
1177     Записывает в Element.Pos1 значение P1
1177     Вызывает AddLineElement(Ctx, Element, Offset + 0)
1178     Записывает в Element.Pos0 значение P1
1178     Записывает в Element.Pos1 значение P2
1178     Вызывает AddLineElement(Ctx, Element, Offset + 1)
1179     Записывает в Element.Pos0 значение P2
1179     Записывает в Element.Pos1 значение P3
1179     Вызывает AddLineElement(Ctx, Element, Offset + 2)
1180     Записывает в Element.Pos0 значение P3
1180     Записывает в Element.Pos1 значение P0
1180     Вызывает AddLineElement(Ctx, Element, Offset + 3)
1182     Записывает в Element.Pos0 значение P4
1182     Записывает в Element.Pos1 значение P5
1182     Вызывает AddLineElement(Ctx, Element, Offset + 4)
1183     Записывает в Element.Pos0 значение P5
1183     Записывает в Element.Pos1 значение P6
1183     Вызывает AddLineElement(Ctx, Element, Offset + 5)
1184     Записывает в Element.Pos0 значение P6
1184     Записывает в Element.Pos1 значение P7
1184     Вызывает AddLineElement(Ctx, Element, Offset + 6)
1185     Записывает в Element.Pos0 значение P7
1185     Записывает в Element.Pos1 значение P4
1185     Вызывает AddLineElement(Ctx, Element, Offset + 7)
1187     Записывает в Element.Pos0 значение P0
1187     Записывает в Element.Pos1 значение P4
1187     Вызывает AddLineElement(Ctx, Element, Offset + 8)
1188     Записывает в Element.Pos0 значение P1
1188     Записывает в Element.Pos1 значение P5
1188     Вызывает AddLineElement(Ctx, Element, Offset + 9)
1189     Записывает в Element.Pos0 значение P2
1189     Записывает в Element.Pos1 значение P6
1189     Вызывает AddLineElement(Ctx, Element, Offset +10)
1190     Записывает в Element.Pos0 значение P3
1190     Записывает в Element.Pos1 значение P7
1190     Вызывает AddLineElement(Ctx, Element, Offset +11)
```

<a id="sym-928482"></a>

## AddAABBWS

Shaders/Private/ShaderPrintCommon.ush, строка 1195 · function

```
void AddAABBWS(FShaderPrintContext Ctx,float3 Min,float3 Max,float4 Color)
```

Передаёт управление AddAABBTWS с аргументами Ctx, Min + Ctx.Config.TranslatedWorldOffset, Max + Ctx.Config.TranslatedWorldOffset, Color. Сам вызов записан как отдельная инструкция.

AST · строки 1195–1195

```
1195 Вызывает AddAABBTWS(Ctx, Min + Ctx.Config.TranslatedWorldOffset, Max + Ctx.Config.TranslatedWorldOffset, Color)
```

<a id="sym-928483"></a>

## AddAABB

Shaders/Private/ShaderPrintCommon.ush, строка 1196 · function

```
void AddAABB(FShaderPrintContext Ctx,float3 Min,float3 Max,float4 Color)
```

Передаёт управление AddAABBTWS с аргументами Ctx, Min + Ctx.Config.TranslatedWorldOffset, Max + Ctx.Config.TranslatedWorldOffset, Color. Сам вызов записан как отдельная инструкция.

AST · строки 1196–1196

```
1196 Вызывает AddAABBTWS(Ctx, Min + Ctx.Config.TranslatedWorldOffset, Max + Ctx.Config.TranslatedWorldOffset, Color)
```

<a id="sym-928484"></a>

## AddCrossTWS

Shaders/Private/ShaderPrintCommon.ush, строка 1201 · function

```
void AddCrossTWS(FShaderPrintContext Ctx,float3 Pos,float Size,float4 Color)
```

AST · строки 1201–1209

```
1203 Если (Ctx.bIsActive)
1205   Вызывает AddLineTWS(Ctx, Pos - float3(Size,0,0), Pos + float3(Size,0,0), Color, Color)
1206   Вызывает AddLineTWS(Ctx, Pos - float3(0,Size,0), Pos + float3(0,Size,0), Color, Color)
1207   Вызывает AddLineTWS(Ctx, Pos - float3(0,0,Size), Pos + float3(0,0,Size), Color, Color)
```

<a id="sym-928485"></a>

## AddCrossWS

Shaders/Private/ShaderPrintCommon.ush, строка 1211 · function

```
void AddCrossWS(FShaderPrintContext Ctx,float3 Pos,float Size,float4 Color)
```

Передаёт управление AddCrossTWS с аргументами Ctx, Pos + Ctx.Config.TranslatedWorldOffset, Size, Color. Сам вызов записан как отдельная инструкция.

AST · строки 1211–1211

```
1211 Вызывает AddCrossTWS(Ctx, Pos + Ctx.Config.TranslatedWorldOffset, Size, Color)
```

<a id="sym-928486"></a>

## AddCross

Shaders/Private/ShaderPrintCommon.ush, строка 1212 · function

```
void AddCross(FShaderPrintContext Ctx,float3 Pos,float Size,float4 Color)
```

Передаёт управление AddCrossTWS с аргументами Ctx, Pos + Ctx.Config.TranslatedWorldOffset, Size, Color. Сам вызов записан как отдельная инструкция.

AST · строки 1212–1212

```
1212 Вызывает AddCrossTWS(Ctx, Pos + Ctx.Config.TranslatedWorldOffset, Size, Color)
```

<a id="sym-928487"></a>

## AddCircleSS

Shaders/Private/ShaderPrintCommon.ush, строка 1217 · function

```
void AddCircleSS(FShaderPrintContext Ctx,float2 Center,float Radius,float4 Color,uint SegmentCount=16)
```

AST · строки 1217–1236

```
1219 Если (Ctx.bIsActive)
1221   Объявляет — const float AngleStep = 2.0f * PI * rcp(float(SegmentCount-1));
1222   Объявляет — float Angle = 0.0f;
1223   Объявляет — float2 PrevP = Center + float2(Radius, 0.0f);
1224   Цикл — for (uint SegIt = 0; SegIt < SegmentCount; ++SegIt)
1226     Обновляет Angle операцией += с AngleStep
1228     Объявляет — float S, C;
1229     Вызывает sincos(Angle, S, C)
1230     Объявляет — float2 P = Center + float2(C, S) * Radius;
1232     Вызывает AddLineSS(Ctx, PrevP, P, Color, Color)
1233     Записывает в PrevP значение P
```

<a id="sym-928488"></a>

## AddCircleTWS

Shaders/Private/ShaderPrintCommon.ush, строка 1238 · function

```
void AddCircleTWS(FShaderPrintContext Ctx,float3 Center,float3 Normal,float Radius,float4 Color,uint SegmentCount=16)
```

AST · строки 1238–1264

```
1240 Если (Ctx.bIsActive)
1243   Объявляет — const float3 RefUp = abs(Normal.z) < 0.999f ? float3(0, 0, 1) : float3(1, 0, 0);
1244   Объявляет — float3 X = normalize(cross(RefUp, Normal));
1245   Объявляет — float3 Y = cross(Normal, X);
1246   Обновляет X операцией *= с Radius
1247   Обновляет Y операцией *= с Radius
1249   Объявляет — const float AngleStep = 2.0f * PI * rcp(float(SegmentCount-1));
1250   Объявляет — float Angle = 0.0f;
1251   Объявляет — float3 PrevP = Center + X;
1252   Цикл — for (uint SegIt = 0; SegIt < SegmentCount; ++SegIt)
1254     Обновляет Angle операцией += с AngleStep
1256     Объявляет — float S, C;
1257     Вызывает sincos(Angle, S, C)
1258     Объявляет — float3 P = Center + X * C + Y * S;
1260     Вызывает AddLineTWS(Ctx, PrevP, P, Color, Color)
1261     Записывает в PrevP значение P
```

<a id="sym-928489"></a>

## AddCircleWS

Shaders/Private/ShaderPrintCommon.ush, строка 1266 · function

```
void AddCircleWS(FShaderPrintContext Ctx,float3 Center,float3 Normal,float Radius,float4 Color,uint SegmentCount=16)
```

Передаёт управление AddCircleTWS с аргументами Ctx, Center + Ctx.Config.TranslatedWorldOffset, Normal, Radius, Color, SegmentCount. Сам вызов записан как отдельная инструкция.

AST · строки 1266–1266

```
1266 Вызывает AddCircleTWS(Ctx, Center + Ctx.Config.TranslatedWorldOffset, Normal, Radius, Color, SegmentCount)
```

<a id="sym-928490"></a>

## AddCircle

Shaders/Private/ShaderPrintCommon.ush, строка 1267 · function

```
void AddCircle(FShaderPrintContext Ctx,float3 Center,float3 Normal,float Radius,float4 Color,uint SegmentCount=16)
```

Передаёт управление AddCircleTWS с аргументами Ctx, Center + Ctx.Config.TranslatedWorldOffset, Normal, Radius, Color, SegmentCount. Сам вызов записан как отдельная инструкция.

AST · строки 1267–1267

```
1267 Вызывает AddCircleTWS(Ctx, Center + Ctx.Config.TranslatedWorldOffset, Normal, Radius, Color, SegmentCount)
```

<a id="sym-928491"></a>

## AddSphereTWS

Shaders/Private/ShaderPrintCommon.ush, строка 1272 · function

```
void AddSphereTWS(FShaderPrintContext Ctx,float3 Center,float Radius,float4 Color,uint SegmentCount=16)
```

AST · строки 1272–1277

```
1274 Вызывает AddCircleTWS(Ctx, Center, float3(1, 0, 0), Radius, Color, SegmentCount)
1275 Вызывает AddCircleTWS(Ctx, Center, float3(0, 1, 0), Radius, Color, SegmentCount)
1276 Вызывает AddCircleTWS(Ctx, Center, float3(0, 0, 1), Radius, Color, SegmentCount)
```

<a id="sym-928492"></a>

## AddSphereWS

Shaders/Private/ShaderPrintCommon.ush, строка 1279 · function

```
void AddSphereWS(FShaderPrintContext Ctx,float3 Center,float Radius,float4 Color,uint SegmentCount=16)
```

Передаёт управление AddSphereTWS с аргументами Ctx, Center + Ctx.Config.TranslatedWorldOffset, Radius, Color, SegmentCount. Сам вызов записан как отдельная инструкция.

AST · строки 1279–1279

```
1279 Вызывает AddSphereTWS(Ctx, Center + Ctx.Config.TranslatedWorldOffset, Radius, Color, SegmentCount)
```

<a id="sym-928493"></a>

## AddSphere

Shaders/Private/ShaderPrintCommon.ush, строка 1280 · function

```
void AddSphere(FShaderPrintContext Ctx,float3 Center,float Radius,float4 Color,uint SegmentCount=16)
```

Передаёт управление AddSphereTWS с аргументами Ctx, Center + Ctx.Config.TranslatedWorldOffset, Radius, Color, SegmentCount. Сам вызов записан как отдельная инструкция.

AST · строки 1280–1280

```
1280 Вызывает AddSphereTWS(Ctx, Center + Ctx.Config.TranslatedWorldOffset, Radius, Color, SegmentCount)
```

<a id="sym-928494"></a>

## AddReferentialTWS

Shaders/Private/ShaderPrintCommon.ush, строка 1285 · function

```
void AddReferentialTWS(FShaderPrintContext Ctx,float3 Pos,float3 T,float3 B,float3 N,float Scale=1)
```

AST · строки 1285–1293

```
1287 Если (Ctx.bIsActive)
1289   Вызывает AddLineTWS(Ctx, Pos, Pos + normalize(T)*Scale, ColorRed, ColorRed)
1290   Вызывает AddLineTWS(Ctx, Pos, Pos + normalize(B)*Scale, ColorGreen, ColorGreen)
1291   Вызывает AddLineTWS(Ctx, Pos, Pos + normalize(N)*Scale, ColorBlue, ColorBlue)
```

<a id="sym-928495"></a>

## AddReferentialTWS

Shaders/Private/ShaderPrintCommon.ush, строка 1295 · function

```
void AddReferentialTWS(FShaderPrintContext Ctx,float3 Pos,float3x3 InM,float Scale=1)
```

Передаёт управление AddReferentialTWS с аргументами Ctx, Pos, InM[0].xyz, InM[1].xyz, InM[2].xyz, Scale. Сам вызов записан как отдельная инструкция.

AST · строки 1295–1298

```
1297 Вызывает AddReferentialTWS(Ctx, Pos, InM[0].xyz, InM[1].xyz, InM[2].xyz, Scale)
```

<a id="sym-928496"></a>

## AddReferentialTWS

Shaders/Private/ShaderPrintCommon.ush, строка 1300 · function

```
void AddReferentialTWS(FShaderPrintContext Ctx,float4x4 InM,float Scale=1)
```

Передаёт управление AddReferentialTWS с аргументами Ctx, InM[3].xyz, InM[0].xyz, InM[1].xyz, InM[2].xyz, Scale. Сам вызов записан как отдельная инструкция.

AST · строки 1300–1303

```
1302 Вызывает AddReferentialTWS(Ctx, InM[3].xyz, InM[0].xyz, InM[1].xyz, InM[2].xyz, Scale)
```

<a id="sym-928497"></a>

## AddReferentialTWS

Shaders/Private/ShaderPrintCommon.ush, строка 1305 · function

```
void AddReferentialTWS(FShaderPrintContext Ctx,float3 Pos,float3 TangentZ,float Scale=1)
```

AST · строки 1305–1318

```
1307 Если (Ctx.bIsActive)
1309   Объявляет — const float Sign = TangentZ.z >= 0 ? 1 : -1;
1310   Объявляет — const float a = -rcp(Sign + TangentZ.z);
1311   Объявляет — const float b = TangentZ.x * TangentZ.y * a;
1313   Объявляет — const float3 TangentX = { 1 + Sign * a * Pow2(TangentZ.x), Sign * b, -Sign * TangentZ.x };
1314   Объявляет — const float3 TangentY = { b, Sign + a * Pow2(TangentZ.y), -TangentZ.y };
1316   Вызывает AddReferentialTWS(Ctx, Pos, TangentX, TangentY, TangentZ, Scale)
```

<a id="sym-928498"></a>

## AddReferentialWS

Shaders/Private/ShaderPrintCommon.ush, строка 1320 · function

```
void AddReferentialWS(FShaderPrintContext Ctx,float4x4 InM,float Scale=1)
```

Передаёт управление AddReferentialTWS с аргументами Ctx, InM[3].xyz + Ctx.Config.TranslatedWorldOffset, InM[0].xyz, InM[1].xyz, InM[2].xyz, Scale. Сам вызов записан как отдельная инструкция.

AST · строки 1320–1320

```
1320 Вызывает AddReferentialTWS(Ctx, InM[3].xyz + Ctx.Config.TranslatedWorldOffset, InM[0].xyz, InM[1].xyz, InM[2].xyz, Scale)
```

<a id="sym-928499"></a>

## AddReferentialWS

Shaders/Private/ShaderPrintCommon.ush, строка 1321 · function

```
void AddReferentialWS(FShaderPrintContext Ctx,float3 Pos,float3x3 InM,float Scale=1)
```

Передаёт управление AddReferentialTWS с аргументами Ctx, Pos + Ctx.Config.TranslatedWorldOffset, InM[0].xyz, InM[1].xyz, InM[2].xyz, Scale. Сам вызов записан как отдельная инструкция.

AST · строки 1321–1321

```
1321 Вызывает AddReferentialTWS(Ctx, Pos + Ctx.Config.TranslatedWorldOffset, InM[0].xyz, InM[1].xyz, InM[2].xyz, Scale)
```

<a id="sym-928500"></a>

## AddReferentialWS

Shaders/Private/ShaderPrintCommon.ush, строка 1322 · function

```
void AddReferentialWS(FShaderPrintContext Ctx,float3 Pos,float3 TangentZ,float Scale=1)
```

Передаёт управление AddReferentialTWS с аргументами Ctx, Pos + Ctx.Config.TranslatedWorldOffset, TangentZ, Scale. Сам вызов записан как отдельная инструкция.

AST · строки 1322–1322

```
1322 Вызывает AddReferentialTWS(Ctx, Pos + Ctx.Config.TranslatedWorldOffset, TangentZ, Scale)
```

<a id="sym-928501"></a>

## AddReferentialWS

Shaders/Private/ShaderPrintCommon.ush, строка 1323 · function

```
void AddReferentialWS(FShaderPrintContext Ctx,float3 Pos,float3 T,float3 B,float3 N,float Scale=1)
```

Передаёт управление AddReferentialTWS с аргументами Ctx, Pos + Ctx.Config.TranslatedWorldOffset, T, B, N, Scale. Сам вызов записан как отдельная инструкция.

AST · строки 1323–1323

```
1323 Вызывает AddReferentialTWS(Ctx, Pos + Ctx.Config.TranslatedWorldOffset, T, B, N, Scale)
```

<a id="sym-928502"></a>

## AddReferential

Shaders/Private/ShaderPrintCommon.ush, строка 1324 · function

```
void AddReferential(FShaderPrintContext Ctx,float4x4 InM,float Scale=1)
```

Передаёт управление AddReferentialTWS с аргументами Ctx, InM[3].xyz + Ctx.Config.TranslatedWorldOffset, InM[0].xyz, InM[1].xyz, InM[2].xyz, Scale. Сам вызов записан как отдельная инструкция.

AST · строки 1324–1324

```
1324 Вызывает AddReferentialTWS(Ctx, InM[3].xyz + Ctx.Config.TranslatedWorldOffset, InM[0].xyz, InM[1].xyz, InM[2].xyz, Scale)
```

<a id="sym-928503"></a>

## AddReferential

Shaders/Private/ShaderPrintCommon.ush, строка 1325 · function

```
void AddReferential(FShaderPrintContext Ctx,float3 Pos,float3x3 InM,float Scale=1)
```

Передаёт управление AddReferentialTWS с аргументами Ctx, Pos + Ctx.Config.TranslatedWorldOffset, InM[0].xyz, InM[1].xyz, InM[2].xyz, Scale. Сам вызов записан как отдельная инструкция.

AST · строки 1325–1325

```
1325 Вызывает AddReferentialTWS(Ctx, Pos + Ctx.Config.TranslatedWorldOffset, InM[0].xyz, InM[1].xyz, InM[2].xyz, Scale)
```

<a id="sym-928504"></a>

## AddReferential

Shaders/Private/ShaderPrintCommon.ush, строка 1326 · function

```
void AddReferential(FShaderPrintContext Ctx,float3 Pos,float3 TangentZ,float Scale=1)
```

Передаёт управление AddReferentialTWS с аргументами Ctx, Pos + Ctx.Config.TranslatedWorldOffset, TangentZ, Scale. Сам вызов записан как отдельная инструкция.

AST · строки 1326–1326

```
1326 Вызывает AddReferentialTWS(Ctx, Pos + Ctx.Config.TranslatedWorldOffset, TangentZ, Scale)
```

<a id="sym-928505"></a>

## AddReferential

Shaders/Private/ShaderPrintCommon.ush, строка 1327 · function

```
void AddReferential(FShaderPrintContext Ctx,float3 Pos,float3 T,float3 B,float3 N,float Scale=1)
```

Передаёт управление AddReferentialTWS с аргументами Ctx, Pos + Ctx.Config.TranslatedWorldOffset, T, B, N, Scale. Сам вызов записан как отдельная инструкция.

AST · строки 1327–1327

```
1327 Вызывает AddReferentialTWS(Ctx, Pos + Ctx.Config.TranslatedWorldOffset, T, B, N, Scale)
```

<a id="sym-928506"></a>

## AddLineTriangleTWS

Shaders/Private/ShaderPrintCommon.ush, строка 1332 · function

```
void AddLineTriangleTWS(FShaderPrintContext Ctx,float3 P0,float3 P1,float3 P2,float4 Color)
```

AST · строки 1332–1340

```
1334 Если (Ctx.bIsActive)
1336   Вызывает AddLineTWS(Ctx, P0, P1, Color, Color)
1337   Вызывает AddLineTWS(Ctx, P1, P2, Color, Color)
1338   Вызывает AddLineTWS(Ctx, P2, P0, Color, Color)
```

<a id="sym-928507"></a>

## AddLineTriangleWS

Shaders/Private/ShaderPrintCommon.ush, строка 1342 · function

```
void AddLineTriangleWS(FShaderPrintContext Ctx,float3 P0,float3 P1,float3 P2,float4 Color)
```

Передаёт управление AddLineTriangleTWS с аргументами Ctx, P0 + Ctx.Config.TranslatedWorldOffset, P1 + Ctx.Config.TranslatedWorldOffset, P2 + Ctx.Config.TranslatedWorldOffset, Color. Сам вызов записан как отдельная инструкция.

AST · строки 1342–1342

```
1342 Вызывает AddLineTriangleTWS(Ctx, P0 + Ctx.Config.TranslatedWorldOffset, P1 + Ctx.Config.TranslatedWorldOffset, P2 + Ctx.Config.TranslatedWorldOffset, Color)
```

<a id="sym-928508"></a>

## AddLineTriangle

Shaders/Private/ShaderPrintCommon.ush, строка 1343 · function

```
void AddLineTriangle(FShaderPrintContext Ctx,float3 P0,float3 P1,float3 P2,float4 Color)
```

Передаёт управление AddLineTriangleTWS с аргументами Ctx, P0 + Ctx.Config.TranslatedWorldOffset, P1 + Ctx.Config.TranslatedWorldOffset, P2 + Ctx.Config.TranslatedWorldOffset, Color. Сам вызов записан как отдельная инструкция.

AST · строки 1343–1343

```
1343 Вызывает AddLineTriangleTWS(Ctx, P0 + Ctx.Config.TranslatedWorldOffset, P1 + Ctx.Config.TranslatedWorldOffset, P2 + Ctx.Config.TranslatedWorldOffset, Color)
```

<a id="sym-928509"></a>

## AddOBBTWS

Shaders/Private/ShaderPrintCommon.ush, строка 1348 · function

```
void AddOBBTWS(FShaderPrintContext Ctx,float3 Min,float3 Max,float4 Color,float4x4 Transform,bool bHomogeneousDivide=false)
```

AST · строки 1348–1395

```
1350 Если (Ctx.bIsActive)
1352   Объявляет — uint Offset = 0;
1353   Если (AllocateLineElement(Ctx, 12, Offset))
1355     Объявляет — float4 P0 = mul(float4(Min.x, Min.y, Min.z, 1.0f), Transform);
1356     Объявляет — float4 P1 = mul(float4(Max.x, Min.y, Min.z, 1.0f), Transform);
1357     Объявляет — float4 P2 = mul(float4(Max.x, Max.y, Min.z, 1.0f), Transform);
1358     Объявляет — float4 P3 = mul(float4(Min.x, Max.y, Min.z, 1.0f), Transform);
1359     Объявляет — float4 P4 = mul(float4(Min.x, Min.y, Max.z, 1.0f), Transform);
1360     Объявляет — float4 P5 = mul(float4(Max.x, Min.y, Max.z, 1.0f), Transform);
1361     Объявляет — float4 P6 = mul(float4(Max.x, Max.y, Max.z, 1.0f), Transform);
1362     Объявляет — float4 P7 = mul(float4(Min.x, Max.y, Max.z, 1.0f), Transform);
1364     Если (bHomogeneousDivide)
1366       Обновляет P0.xyz операцией /= с P0.w
1367       Обновляет P1.xyz операцией /= с P1.w
1368       Обновляет P2.xyz операцией /= с P2.w
1369       Обновляет P3.xyz операцией /= с P3.w
1370       Обновляет P4.xyz операцией /= с P4.w
1371       Обновляет P5.xyz операцией /= с P5.w
1372       Обновляет P6.xyz операцией /= с P6.w
1373       Обновляет P7.xyz операцией /= с P7.w
1375     Объявляет — FLineElement Element;
1376     Записывает в Element.bIsScreenSpace значение false
1377     Записывает в Element.Color0 значение Element.Color1 = Color
1379     Записывает в Element.Pos0 значение P0.xyz
1379     Записывает в Element.Pos1 значение P1.xyz
1379     Вызывает AddLineElement(Ctx, Element, Offset + 0)
1380     Записывает в Element.Pos0 значение P1.xyz
1380     Записывает в Element.Pos1 значение P2.xyz
1380     Вызывает AddLineElement(Ctx, Element, Offset + 1)
1381     Записывает в Element.Pos0 значение P2.xyz
1381     Записывает в Element.Pos1 значение P3.xyz
1381     Вызывает AddLineElement(Ctx, Element, Offset + 2)
1382     Записывает в Element.Pos0 значение P3.xyz
1382     Записывает в Element.Pos1 значение P0.xyz
1382     Вызывает AddLineElement(Ctx, Element, Offset + 3)
1384     Записывает в Element.Pos0 значение P4.xyz
1384     Записывает в Element.Pos1 значение P5.xyz
1384     Вызывает AddLineElement(Ctx, Element, Offset + 4)
1385     Записывает в Element.Pos0 значение P5.xyz
1385     Записывает в Element.Pos1 значение P6.xyz
1385     Вызывает AddLineElement(Ctx, Element, Offset + 5)
1386     Записывает в Element.Pos0 значение P6.xyz
1386     Записывает в Element.Pos1 значение P7.xyz
1386     Вызывает AddLineElement(Ctx, Element, Offset + 6)
1387     Записывает в Element.Pos0 значение P7.xyz
1387     Записывает в Element.Pos1 значение P4.xyz
1387     Вызывает AddLineElement(Ctx, Element, Offset + 7)
1389     Записывает в Element.Pos0 значение P0.xyz
1389     Записывает в Element.Pos1 значение P4.xyz
1389     Вызывает AddLineElement(Ctx, Element, Offset + 8)
1390     Записывает в Element.Pos0 значение P1.xyz
1390     Записывает в Element.Pos1 значение P5.xyz
1390     Вызывает AddLineElement(Ctx, Element, Offset + 9)
1391     Записывает в Element.Pos0 значение P2.xyz
1391     Записывает в Element.Pos1 значение P6.xyz
1391     Вызывает AddLineElement(Ctx, Element, Offset + 10)
1392     Записывает в Element.Pos0 значение P3.xyz
1392     Записывает в Element.Pos1 значение P7.xyz
1392     Вызывает AddLineElement(Ctx, Element, Offset + 11)
```

<a id="sym-928510"></a>

## AddOBBWS

Shaders/Private/ShaderPrintCommon.ush, строка 1397 · function

```
void AddOBBWS(FShaderPrintContext Ctx,float3 Min,float3 Max,float4 Color,float4x4 Transform,bool bHomogeneousDivide=false)
```

AST · строки 1397–1397

```
1397 Обновляет Transform[3].xyz операцией += с Ctx.Config.TranslatedWorldOffset
1397 Вызывает AddOBBTWS(Ctx, Min, Max, Color, Transform, bHomogeneousDivide)
```

<a id="sym-928511"></a>

## AddOBB

Shaders/Private/ShaderPrintCommon.ush, строка 1398 · function

```
void AddOBB(FShaderPrintContext Ctx,float3 Min,float3 Max,float4 Color,float4x4 Transform,bool bHomogeneousDivide=false)
```

AST · строки 1398–1398

```
1398 Обновляет Transform[3].xyz операцией += с Ctx.Config.TranslatedWorldOffset
1398 Вызывает AddOBBTWS(Ctx, Min, Max, Color, Transform, bHomogeneousDivide)
```

<a id="sym-928512"></a>

## UnpackStringInfo

Shaders/Private/ShaderPrintCommon.ush, строка 1410 · function

```
FStringInfo UnpackStringInfo(uint2 In)
```

AST · строки 1410–1417

```
1412 Объявляет — FStringInfo Out = (FStringInfo)0;
1413 Записывает в Out.EntryID значение In.x
1414 Записывает в Out.Offset значение (In.y) & 0xFFFF
1415 Записывает в Out.Length значение (In.y >> 16) & 0xFF
1416 Возвращает Out
```

<a id="sym-928513"></a>

## FindStringInfo

Shaders/Private/ShaderPrintCommon.ush, строка 1419 · function

```
FStringInfo FindStringInfo(uint InEntryID,uint InInfoCount,StructuredBuffer<uint2> InInfoBuffer)
```

AST · строки 1419–1431

```
1421 Объявляет — FStringInfo Out = (FStringInfo)0;
1422 Записывает в Out.EntryID значение ~0
1423 Цикл — for (uint It = 0; It < InInfoCount; ++It)
1425   Если (InInfoBuffer[It].x == InEntryID)
1427     Возвращает UnpackStringInfo(InInfoBuffer[It])
1430 Возвращает Out
```

<a id="sym-928514"></a>

## PrintString

Shaders/Private/ShaderPrintCommon.ush, строка 1433 · function

```
void PrintString(inout FShaderPrintContext Ctx,uint InEntryID,FFontColor InColor,uint InInfoCount,uint InCharCount,StructuredBuffer<uint2> InInfoBuffer,Buffer<uint> InCharBuffer)
```

AST · строки 1433–1444

```
1435 Объявляет — const FStringInfo Info = FindStringInfo(InEntryID, InInfoCount, InInfoBuffer);
1436 Если (Info.EntryID != ~0 && (Info.Length + Info.Offset) <= InCharCount)
1438   Цикл — for (uint It = 0; It < Info.Length; ++It)
1440     Объявляет — const uint Char = InCharBuffer[It + Info.Offset];
1441     Вызывает PrintSymbol(Ctx, Char, InColor)
```

<a id="sym-928515"></a>

## LenString

Shaders/Private/ShaderPrintCommon.ush, строка 1446 · function

```
uint LenString(uint InEntryID,uint InInfoCount,StructuredBuffer<uint2> InInfoBuffer)
```

AST · строки 1446–1450

```
1448 Объявляет — const FStringInfo Info = FindStringInfo(InEntryID, InInfoCount, InInfoBuffer);
1449 Возвращает Info.EntryID != ~0 ? Info.Length : 0
```

<a id="sym-928516"></a>

## SetShaderPrintCurrentPixelCoord

Shaders/Private/ShaderPrintCommon.ush, строка 1478 · function

```
void SetShaderPrintCurrentPixelCoord(uint2 In)
```

Выполняет присваивание ShaderPrintCurrentPixelCoord из In. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1478–1481

```
1480 Записывает в ShaderPrintCurrentPixelCoord значение In
```

<a id="sym-928517"></a>

## GetShaderPrintCurrentPixelCoord

Shaders/Private/ShaderPrintCommon.ush, строка 1484 · function

```
uint2 GetShaderPrintCurrentPixelCoord()
```

AST · строки 1484–1487

```
1486 Возвращает ShaderPrintCurrentPixelCoord
```

<a id="sym-928518"></a>

## AddTextBackground

Shaders/Private/ShaderPrintCommon.ush, строка 1497 · function

```
void AddTextBackground(inout FShaderPrintContext Ctx,float4 Color)
```

AST · строки 1497–1507

```
1499 Если (Ctx.bIsActive)
1501   Вызывает AddFilledQuadSS( Ctx, (Ctx.RectMin - Ctx.Config.FontSize) * Ctx.Config.Resolution, (Ctx.RectMax + Ctx.Config.FontSize) * Ctx.Config.Resolution, Color)
```

<a id="sym-928519"></a>

## ClearCounterCS

Shaders/Private/ShaderPrintDraw.usf, строка 34 · function

```
[numthreads (1,1,1)]void ClearCounterCS()
```

Передаёт управление ClearCounters с аргументами RWValuesBuffer. Сам вызов записан как отдельная инструкция.

AST · строки 34–38

```
37 Вызывает ClearCounters(RWValuesBuffer)
```

<a id="sym-928520"></a>

## BuildIndirectDispatchArgsCS

Shaders/Private/ShaderPrintDraw.usf, строка 45 · function

```
[numthreads (1,1,1)]void BuildIndirectDispatchArgsCS()
```

AST · строки 45–50

```
47 Объявляет — uint ValueCount = min(ShaderPrintData.MaxCharacterCount, ValuesBuffer[SHADER_PRINT_COUNTER_OFFSET_SYMBOL]);
48 Вызывает WriteDispatchIndirectArgs(RWIndirectDispatchArgsBuffer, 0, (ValueCount + 63)/64, 1, 1)
49 Вызывает ClearCounters(RWSymbolsBuffer)
```

<a id="sym-928521"></a>

## AddSymbol

Shaders/Private/ShaderPrintDraw.usf, строка 55 · function

```
void AddSymbol(inout float2 ScreenPos,in int Symbol,in float3 Color,uint Type=SHADER_PRINT_TYPE_SYMBOL)
```

AST · строки 55–79

```
57 Объявляет — FShaderPrintItem Item;
58 Записывает в Item.ScreenPos значение ScreenPos
59 Записывает в Item.Value значение Symbol
60 Записывает в Item.Type значение Type
61 Записывает в Item.Color значение Color
62 Записывает в Item.Metadata значение 0
65 Объявляет — int IndexToStore = 0;
66 Вызывает InterlockedAdd(RWSymbolsBuffer[SHADER_PRINT_COUNTER_OFFSET_SYMBOL], 1, IndexToStore)
70 Если (uint(IndexToStore) >= ShaderPrintData.MaxSymbolCount)
72   Завершает вызов без значения
75 Вызывает WriteSymbol(IndexToStore, Item, RWSymbolsBuffer)
78 Обновляет ScreenPos.x операцией += с ShaderPrintData.FontSpacing.x
```

<a id="sym-928522"></a>

## AddState

Shaders/Private/ShaderPrintDraw.usf, строка 81 · function

```
void AddState(in uint InValue,in uint InPackedMetadata)
```

AST · строки 81–97

```
83 Объявляет — FShaderPrintMetadata Metadata = ShaderPrintUnpackMetadata(InPackedMetadata);
84 Если (Metadata.Index == SHADER_PRINT_STATE_INVALID_INDEX)
87   Вызывает InterlockedAdd(RWStateBuffer[SHADER_PRINT_STATE_COUNT_OFFSET], 1, Metadata.Index)
90 Если (Metadata.Index < ShaderPrintData.MaxStateCount)
92   Объявляет — const uint Index3 = Metadata.Index * SHADER_PRINT_STATE_STRIDE + SHADER_PRINT_STATE_VALUE_OFFSET;
93   Записывает в RWStateBuffer[Index3 + SHADER_PRINT_STATE_INDEX_METADATA] значение ShaderPrintPackMetadata(Metadata)
94   Записывает в RWStateBuffer[Index3 + SHADER_PRINT_STATE_INDEX_VALUE] значение InValue
95   Записывает в RWStateBuffer[Index3 + SHADER_PRINT_STATE_INDEX_FRAME] значение FrameIndex
```

<a id="sym-928523"></a>

## GetDecimalSymbol

Shaders/Private/ShaderPrintDraw.usf, строка 99 · function

```
int GetDecimalSymbol(in int Digit)
```

AST · строки 99–103

```
101 Записывает в Digit значение clamp(Digit, 0, 9)
102 Возвращает (Digit + _0_)
```

<a id="sym-928524"></a>

## GetHexSymbol

Shaders/Private/ShaderPrintDraw.usf, строка 105 · function

```
int GetHexSymbol(in int Digit)
```

AST · строки 105–109

```
107 Записывает в Digit значение clamp(Digit, 0, 15)
108 Возвращает Digit < 10 ? Digit + _0_ : Digit - 10 + _A_
```

<a id="sym-928525"></a>

## AddUIntSymbols

Shaders/Private/ShaderPrintDraw.usf, строка 111 · function

```
void AddUIntSymbols(inout float2 ScreenPos,in uint Value,in float3 Color)
```

AST · строки 111–138

```
113 Объявляет — const uint MaxSymbols = 10;
114 Объявляет — uint SymbolCount = 1;
115 Объявляет — uint Divisor = 1;
116 Объявляет — uint TestValue = Value;
118 Цикл — for (uint i = 0; i < MaxSymbols-1; ++i)
120   Обновляет TestValue операцией /= с 10
121   Если (TestValue > 0)
123     Операция — SymbolCount ++
124     Обновляет Divisor операцией *= с 10
130 Цикл — for (uint i = 0; i < SymbolCount; ++i)
132   Объявляет — uint Digit = Value / Divisor;
133   Вызывает AddSymbol(ScreenPos, GetDecimalSymbol((int)Digit), Color)
134   Записывает в Value значение Value - (Digit * Divisor)
135   Обновляет Divisor операцией /= с 10
```

<a id="sym-928526"></a>

## AddIntSymbols

Shaders/Private/ShaderPrintDraw.usf, строка 140 · function

```
void AddIntSymbols(inout float2 ScreenPos,in int Value,in float3 Color)
```

AST · строки 140–149

```
142 Если (Value < 0)
144   Вызывает AddSymbol(ScreenPos, _MINUS_, Color)
145   Записывает в Value значение -Value
148 Вызывает AddUIntSymbols(ScreenPos, (uint)Value, Color)
```

<a id="sym-928527"></a>

## AddFloatSymbols

Shaders/Private/ShaderPrintDraw.usf, строка 151 · function

```
void AddFloatSymbols(inout float2 ScreenPos,in float Value,in float3 Color,in uint MaxDecimalCount)
```

AST · строки 151–188

```
153 Если (isinf(Value))
155   Вызывает AddSymbol(ScreenPos, _I_, Color)
156   Вызывает AddSymbol(ScreenPos, _N_, Color)
157   Вызывает AddSymbol(ScreenPos, _F_, Color)
158   Завершает вызов без значения
161 Если (isnan(Value))
163   Вызывает AddSymbol(ScreenPos, _N_, Color)
164   Вызывает AddSymbol(ScreenPos, _A_, Color)
165   Вызывает AddSymbol(ScreenPos, _N_, Color)
166   Завершает вызов без значения
169 Если (Value < 0)
171   Вызывает AddSymbol(ScreenPos, _MINUS_, Color)
172   Записывает в Value значение -Value
175 Вызывает AddIntSymbols(ScreenPos, (int)Value, Color)
176 Вызывает AddSymbol(ScreenPos, _DOT_, Color)
178 Записывает в MaxDecimalCount значение min(MaxDecimalCount, MAX_DECIMAL_COUNT)
179 Цикл — for (uint i = MaxDecimalCount; i > 0; --i)
181   Записывает в Value значение frac(Value)
182   Если (Value > 0.f)
184     Обновляет Value операцией *= с 10.f
185     Вызывает AddSymbol(ScreenPos, GetDecimalSymbol((int)Value), Color)
```

<a id="sym-928528"></a>

## AddHexSymbols

Shaders/Private/ShaderPrintDraw.usf, строка 190 · function

```
void AddHexSymbols(inout float2 ScreenPos,uint Value,in float3 Color)
```

AST · строки 190–200

```
192 Вызывает AddSymbol(ScreenPos, _0_, Color)
193 Вызывает AddSymbol(ScreenPos, _X_, Color)
195 Цикл — for (int i = 7; i >= 0; --i)
197   Объявляет — uint Digit = (Value >> (i*4)) & 0xf;
198   Вызывает AddSymbol(ScreenPos, GetHexSymbol((int)Digit), Color)
```

<a id="sym-928529"></a>

## BuildIndirectDrawArgsCS

Shaders/Private/ShaderPrintDraw.usf, строка 271 · function

```
[numthreads (1,1,1)]void BuildIndirectDrawArgsCS()
```

AST · строки 271–277

```
273 Объявляет — const uint SymbolCount = min(ShaderPrintData.MaxSymbolCount, SymbolsBuffer[SHADER_PRINT_COUNTER_OFFSET_SYMBOL]);
274 Объявляет — const uint IndexCount = 6;
275 Объявляет — const uint InstanceCount = SymbolCount * 2;
276 Вызывает WriteIndirectIndexedDrawArgs(RWIndirectDrawArgsBuffer, 0, IndexCount, InstanceCount)
```

<a id="sym-928530"></a>

## IsInside

Shaders/Private/ShaderPrintDraw.usf, строка 334 · function

```
bool IsInside(float2 InUV,float2 InDistToBorder)
```

AST · строки 334–339

```
336 Возвращает InUV.x > InDistToBorder.x && InUV.x < (1.f - InDistToBorder.x) && InUV.y > InDistToBorder.y && InUV.y < (1.f - InDistToBorder.y)
```

<a id="sym-928531"></a>

## IsOutside

Shaders/Private/ShaderPrintDraw.usf, строка 341 · function

```
bool IsOutside(float2 InUV,float2 InDistToBorder)
```

AST · строки 341–346

```
343 Возвращает InUV.x < InDistToBorder.x || InUV.x > (1.f - InDistToBorder.x) || InUV.y < InDistToBorder.y || InUV.y > (1.f - InDistToBorder.y)
```

<a id="sym-928532"></a>

## IsValid

Shaders/Private/ShaderPrintDraw.usf, строка 412 · function

```
bool IsValid(int2 InCoord)
```

AST · строки 412–415

```
414 Возвращает all(InCoord >= 0) && all(InCoord < Resolution)
```

<a id="sym-928533"></a>

## IsOnBorder

Shaders/Private/ShaderPrintDraw.usf, строка 417 · function

```
bool IsOnBorder(int2 In,int2 MinB,int2 MaxB)
```

AST · строки 417–422

```
419 Возвращает all(In <= MaxB) && all(In >= MinB) && (In.x == MinB.x || In.x == MaxB.x || In.y == MinB.y || In.y == MaxB.y)
```

<a id="sym-928534"></a>

## PackShaderPrintConfig

Shaders/Private/ShaderPrintDraw.usf, строка 498 · prototype

```
PackShaderPrintConfig(In)
```

Вхождение вызова · строки 498–498

```
498 В теле другой функции вызывается PackShaderPrintConfig(In). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928535"></a>

## SHADER_PRINT_RWENTRYBUFFER

Shaders/Private/ShaderPrintDraw.usf, строка 502 · prototype

```
SHADER_PRINT_RWENTRYBUFFER(Ctx,SHADER_PRINT_COUNTER_OFFSET_LINE)
```

Явное объявление · строки 502–502

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-928536"></a>

## SHADER_PRINT_RWENTRYBUFFER

Shaders/Private/ShaderPrintDraw.usf, строка 503 · prototype

```
SHADER_PRINT_RWENTRYBUFFER(Ctx,SHADER_PRINT_COUNTER_OFFSET_TRIANGLE)
```

Явное объявление · строки 503–503

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-928537"></a>

## SHADER_PRINT_RWENTRYBUFFER

Shaders/Private/ShaderPrintDraw.usf, строка 504 · prototype

```
SHADER_PRINT_RWENTRYBUFFER(Ctx,SHADER_PRINT_COUNTER_OFFSET_SYMBOL)
```

Явное объявление · строки 504–504

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-928538"></a>

## SHADER_PRINT_RWENTRYBUFFER

Shaders/Private/ShaderPrintDraw.usf, строка 505 · prototype

```
SHADER_PRINT_RWENTRYBUFFER(Ctx,SHADER_PRINT_COUNTER_OFFSET_FREE)
```

Явное объявление · строки 505–505

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-928539"></a>

## CopyDataType

Shaders/Private/ShaderPrintDraw.usf, строка 520 · function

```
void CopyDataType(FShaderPrintConfig Config,uint Type)
```

AST · строки 520–570

```
522 Объявляет — uint CounterOffset = 0;
523 Объявляет — uint DataTypeSizeInUint = 0;
524 Объявляет — uint DataOffset0 = 0;
526 Если (Type == TYPE_SYMBOL)
528   Записывает в CounterOffset значение SHADER_PRINT_COUNTER_OFFSET_SYMBOL
529   Записывает в DataTypeSizeInUint значение SHADER_PRINT_UINT_COUNT_SYMBOL
530   Записывает в DataOffset0 значение GetSymbolOffset(0)
532 Иначе
532   Если (Type == TYPE_LINE)
534     Записывает в CounterOffset значение SHADER_PRINT_COUNTER_OFFSET_LINE
535     Записывает в DataTypeSizeInUint значение SHADER_PRINT_UINT_COUNT_LINE
536     Записывает в DataOffset0 значение GetPrimitiveLineOffset(0, Config.MaxCharacterCount)
538   Иначе
538     Если (Type == TYPE_TRIANGLE)
540       Записывает в CounterOffset значение SHADER_PRINT_COUNTER_OFFSET_TRIANGLE
541       Записывает в DataTypeSizeInUint значение SHADER_PRINT_UINT_COUNT_TRIANGLE
542       Записывает в DataOffset0 значение GetPrimitiveTriangleOffset(0, Config.MaxCharacterCount, Config.MaxLineCount)
544     Иначе
546       Завершает вызов без значения
549 Объявляет — FShaderPrintContext Ctx;
550 Объявляет — const uint SrcCount = SHADER_PRINT_RWENTRYBUFFER(Ctx, CounterOffset);
551 Объявляет — const uint DstCount = RWValuesBuffer[CounterOffset];
557 Объявляет — const uint SrcOffsetInUint = DataOffset0 + SHADER_PRINT_DIAGNOSTIC_BUFFER_ENTRY_OFFSET;
558 Объявляет — const uint DstOffsetInUint = DataOffset0 + DstCount * DataTypeSizeInUint;
562 Объявляет — const uint CountInUint = SrcCount * DataTypeSizeInUint;
563 Цикл — for (uint It = 0; It < CountInUint; ++It)
565   Объявляет — const uint SrcIndex = SrcOffsetInUint + It;
566   Объявляет — const uint DstIndex = DstOffsetInUint + It;
567   Записывает в RWValuesBuffer[DstIndex] значение UEDiagnosticBuffer[SrcIndex]
569 Записывает в RWValuesBuffer[CounterOffset] значение SrcCount + DstCount
```

<a id="sym-928540"></a>

## CopyDataType

Shaders/Private/ShaderPrintDraw.usf, строка 585 · prototype

```
CopyDataType(Config,TYPE_LINE)
```

Вхождение вызова · строки 585–585

```
585 В теле другой функции вызывается CopyDataType(Config, TYPE_LINE). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928541"></a>

## CopyDataType

Shaders/Private/ShaderPrintDraw.usf, строка 586 · prototype

```
CopyDataType(Config,TYPE_TRIANGLE)
```

Вхождение вызова · строки 586–586

```
586 В теле другой функции вызывается CopyDataType(Config, TYPE_TRIANGLE). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928542"></a>

## CopyDataType

Shaders/Private/ShaderPrintDraw.usf, строка 587 · prototype

```
CopyDataType(Config,TYPE_SYMBOL)
```

Вхождение вызова · строки 587–587

```
587 В теле другой функции вызывается CopyDataType(Config, TYPE_SYMBOL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928543"></a>

## GetShadingModelColor

Shaders/Private/ShadingCommon.ush, строка 56 · function

```
float3 GetShadingModelColor(uint ShadingModelID)
```

AST · строки 56–94

```
60 Ветка препроцессора — #if PS4_PROFILE
61   Если (ShadingModelID == SHADINGMODELID_UNLIT)
61     Возвращает float3(0.1f, 0.1f, 0.2f)
62   Иначе
62     Если (ShadingModelID == SHADINGMODELID_DEFAULT_LIT)
62       Возвращает float3(0.1f, 1.0f, 0.1f)
63     Иначе
63       Если (ShadingModelID == SHADINGMODELID_SUBSURFACE)
63         Возвращает float3(1.0f, 0.1f, 0.1f)
64       Иначе
64         Если (ShadingModelID == SHADINGMODELID_PREINTEGRATED_SKIN)
64           Возвращает float3(0.6f, 0.4f, 0.1f)
65         Иначе
65           Если (ShadingModelID == SHADINGMODELID_CLEAR_COAT)
65             Возвращает float3(0.1f, 0.4f, 0.4f)
66           Иначе
66             Если (ShadingModelID == SHADINGMODELID_SUBSURFACE_PROFILE)
66               Возвращает float3(0.2f, 0.6f, 0.5f)
67             Иначе
67               Если (ShadingModelID == SHADINGMODELID_TWOSIDED_FOLIAGE)
67                 Возвращает float3(0.2f, 0.2f, 0.8f)
68               Иначе
68                 Если (ShadingModelID == SHADINGMODELID_HAIR)
68                   Возвращает float3(0.6f, 0.1f, 0.5f)
69                 Иначе
69                   Если (ShadingModelID == SHADINGMODELID_CLOTH)
69                     Возвращает float3(0.7f, 1.0f, 1.0f)
70                   Иначе
70                     Если (ShadingModelID == SHADINGMODELID_EYE)
70                       Возвращает float3(0.3f, 1.0f, 1.0f)
71                     Иначе
71                       Если (ShadingModelID == SHADINGMODELID_SINGLELAYERWATER)
71                         Возвращает float3(0.5f, 0.5f, 1.0f)
72                       Иначе
72                         Если (ShadingModelID == SHADINGMODELID_THIN_TRANSLUCENT)
72                           Возвращает float3(1.0f, 0.8f, 0.3f)
73                         Иначе
73                           Если (ShadingModelID == SHADINGMODELID_SUBSTRATE)
73                             Возвращает float3(1.0f, 1.0f, 0.0f)
74                           Иначе
74                             Возвращает float3(1.0f, 1.0f, 1.0f)
75   Ветка препроцессора — #else
76     Выбор ветви — switch(ShadingModelID)
78       Ветка SHADINGMODELID_UNLIT
78         Возвращает float3(0.1f, 0.1f, 0.2f)
79       Ветка SHADINGMODELID_DEFAULT_LIT
79         Возвращает float3(0.1f, 1.0f, 0.1f)
80       Ветка SHADINGMODELID_SUBSURFACE
80         Возвращает float3(1.0f, 0.1f, 0.1f)
81       Ветка SHADINGMODELID_PREINTEGRATED_SKIN
81         Возвращает float3(0.6f, 0.4f, 0.1f)
82       Ветка SHADINGMODELID_CLEAR_COAT
82         Возвращает float3(0.1f, 0.4f, 0.4f)
83       Ветка SHADINGMODELID_SUBSURFACE_PROFILE
83         Возвращает float3(0.2f, 0.6f, 0.5f)
84       Ветка SHADINGMODELID_TWOSIDED_FOLIAGE
84         Возвращает float3(0.2f, 0.2f, 0.8f)
85       Ветка SHADINGMODELID_HAIR
85         Возвращает float3(0.6f, 0.1f, 0.5f)
86       Ветка SHADINGMODELID_CLOTH
86         Возвращает float3(0.7f, 1.0f, 1.0f)
87       Ветка SHADINGMODELID_EYE
87         Возвращает float3(0.3f, 1.0f, 1.0f)
88       Ветка SHADINGMODELID_SINGLELAYERWATER
88         Возвращает float3(0.5f, 0.5f, 1.0f)
89       Ветка SHADINGMODELID_THIN_TRANSLUCENT
89         Возвращает float3(1.0f, 0.8f, 0.3f)
90       Ветка SHADINGMODELID_SUBSTRATE
90         Возвращает float3(1.0f, 1.0f, 0.0f)
91       Ветка default
91         Возвращает float3(1.0f, 1.0f, 1.0f)
```

<a id="sym-928544"></a>

## GetShadingModelRequiresBackfaceLighting

Shaders/Private/ShadingCommon.ush, строка 99 · function

```
bool GetShadingModelRequiresBackfaceLighting(uint ShadingModelID)
```

Результат определяет оператор == для левого операнда ShadingModelID и правого операнда SHADINGMODELID_TWOSIDED_FOLIAGE.

AST · строки 99–102

```
101 Возвращает ShadingModelID == SHADINGMODELID_TWOSIDED_FOLIAGE
```

<a id="sym-928545"></a>

## F0ToDielectricSpecular

Shaders/Private/ShadingCommon.ush, строка 107 · function

```
float F0ToDielectricSpecular(float F0)
```

Возвращает результат saturate с аргументами F0 / 0.08f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает saturate(F0 / 0.08f)
```

<a id="sym-928546"></a>

## F0RGBToF0

Shaders/Private/ShadingCommon.ush, строка 112 · function

```
float F0RGBToF0(float3 F0)
```

Возвращает результат max3 с аргументами F0.r, F0.g, F0.b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает max3(F0.r, F0.g, F0.b)
```

<a id="sym-928547"></a>

## F0RGBToDielectricSpecular

Shaders/Private/ShadingCommon.ush, строка 117 · function

```
float F0RGBToDielectricSpecular(float3 F0)
```

AST · строки 117–120

```
119 Возвращает F0ToDielectricSpecular(F0RGBToF0(F0))
```

<a id="sym-928548"></a>

## DielectricSpecularToF0

Shaders/Private/ShadingCommon.ush, строка 122 · function

```
half DielectricSpecularToF0(half Specular)
```

Возвращает результат half с аргументами 0.08f * Specular. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает half(0.08f * Specular)
```

<a id="sym-928549"></a>

## DielectricF0ToIor

Shaders/Private/ShadingCommon.ush, строка 128 · function

```
float DielectricF0ToIor(float F0)
```

AST · строки 128–131

```
130 Возвращает 2.0f / (1.0f - sqrt(min(F0,0.99))) - 1.0f
```

<a id="sym-928550"></a>

## DielectricF0RGBToIor

Shaders/Private/ShadingCommon.ush, строка 133 · function

```
float DielectricF0RGBToIor(float3 F0)
```

AST · строки 133–136

```
135 Возвращает DielectricF0ToIor(F0RGBToF0(F0))
```

<a id="sym-928551"></a>

## DielectricIorToF0

Shaders/Private/ShadingCommon.ush, строка 138 · function

```
float DielectricIorToF0(float Ior)
```

AST · строки 138–143

```
140 Объявляет — const float F0Sqrt = (Ior-1)/(Ior+1);
141 Объявляет — const float F0 = F0Sqrt*F0Sqrt;
142 Возвращает F0
```

<a id="sym-928552"></a>

## ConductorIorToF0

Shaders/Private/ShadingCommon.ush, строка 151 · function

```
float3 ConductorIorToF0(float3 n,float3 k)
```

AST · строки 151–156

```
153 Объявляет — const float3 k2 = k*k;
154 Объявляет — const float3 F0 = (Pow2(n-1) + k2) / (Pow2(n+1) + k2);
155 Возвращает F0
```

<a id="sym-928553"></a>

## GetF0MicroOcclusionThreshold

Shaders/Private/ShadingCommon.ush, строка 160 · function

```
float GetF0MicroOcclusionThreshold()
```

AST · строки 160–160

```
160 Возвращает 0.02f
```

<a id="sym-928554"></a>

## F0ToMicroOcclusion

Shaders/Private/ShadingCommon.ush, строка 161 · function

```
float F0ToMicroOcclusion(float F0)
```

Возвращает результат saturate с аргументами 50.0 * F0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–161

```
161 Возвращает saturate(50.0 * F0)
```

<a id="sym-928555"></a>

## F0ToMicroOcclusion

Shaders/Private/ShadingCommon.ush, строка 162 · function

```
float3 F0ToMicroOcclusion(float3 F0)
```

Возвращает результат saturate с аргументами 50.0 * F0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–162

```
162 Возвращает saturate(50.0 * F0)
```

<a id="sym-928556"></a>

## F0RGBToMicroOcclusion

Shaders/Private/ShadingCommon.ush, строка 164 · function

```
float F0RGBToMicroOcclusion(float3 F0)
```

AST · строки 164–167

```
166 Возвращает F0ToMicroOcclusion(F0RGBToF0(F0))
```

<a id="sym-928557"></a>

## ComputeF0

Shaders/Private/ShadingCommon.ush, строка 169 · function

```
half3 ComputeF0(half Specular,half3 BaseColor,half Metallic)
```

AST · строки 169–172

```
171 Возвращает lerp(DielectricSpecularToF0(Specular).xxx, BaseColor, Metallic.xxx)
```

<a id="sym-928558"></a>

## ComputeF90

Shaders/Private/ShadingCommon.ush, строка 174 · function

```
float3 ComputeF90(float3 F0,float3 EdgeColor,float Metallic)
```

Возвращает результат lerp с аргументами 1.0, EdgeColor, Metallic.xxx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает lerp(1.0, EdgeColor, Metallic.xxx)
```

<a id="sym-928559"></a>

## ComputeDiffuseAlbedo

Shaders/Private/ShadingCommon.ush, строка 179 · function

```
float3 ComputeDiffuseAlbedo(float3 BaseColor,float Metallic)
```

AST · строки 179–182

```
181 Возвращает BaseColor - BaseColor * Metallic
```

<a id="sym-928560"></a>

## MakeRoughnessSafe

Shaders/Private/ShadingCommon.ush, строка 184 · function

```
float MakeRoughnessSafe(float Roughness,float MinRoughness=0.001f)
```

Возвращает результат clamp с аргументами Roughness, MinRoughness, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает clamp(Roughness, MinRoughness, 1.0f)
```

<a id="sym-928561"></a>

## F0ToMetallic

Shaders/Private/ShadingCommon.ush, строка 189 · function

```
float F0ToMetallic(float F0)
```

AST · строки 189–197

```
192 Объявляет — const float FullMetalBeginF0 = 0.08f;
193 Объявляет — const float FullMetalEndF0 = 0.4f;
196 Возвращает saturate((F0 - FullMetalBeginF0) / (FullMetalEndF0 - FullMetalBeginF0))
```

<a id="sym-928562"></a>

## F0RGBToMetallic

Shaders/Private/ShadingCommon.ush, строка 199 · function

```
float F0RGBToMetallic(float3 F0)
```

AST · строки 199–202

```
201 Возвращает F0ToMetallic(F0RGBToF0(F0))
```

<a id="sym-928563"></a>

## GetVerticalLayeringInfo

Shaders/Private/ShadingCommon.ush, строка 223 · function

```
FVerticalLayeringInfo GetVerticalLayeringInfo(const float TopCoverage,const float BottomCoverage)
```

AST · строки 223–238

```
225 Объявляет — FVerticalLayeringInfo Info;
227 Записывает в Info.TransmittanceTopAndBottom значение TopCoverage * BottomCoverage
228 Записывает в Info.TransmittanceOnlyBottom значение (1.0f - TopCoverage) * BottomCoverage
229 Записывает в Info.TransmittanceOnlyTop значение (1.0f - BottomCoverage) * TopCoverage
231 Записывает в Info.SurfaceBottom значение Info.TransmittanceOnlyBottom
232 Записывает в Info.SurfaceTop значение TopCoverage
234 Записывает в Info.Coverage значение Info.SurfaceTop + Info.SurfaceBottom
235 Записывает в Info.NoSurface значение 1.0f - Info.Coverage
237 Возвращает Info
```

<a id="sym-928564"></a>

## GGXEnergyLookupEnv

Shaders/Private/ShadingEnergyConservation.ush, строка 65 · function

```
float2 GGXEnergyLookupEnv(float Roughness,float NoV)
```

AST · строки 65–68

```
67 Возвращает View.ShadingEnergyGGXSpecTexture.SampleLevel(SharedShadingEnergySampler, float2(NoV, Roughness), 0)
```

<a id="sym-928565"></a>

## GGXEnergyLookup

Shaders/Private/ShadingEnergyConservation.ush, строка 70 · function

```
float2 GGXEnergyLookup(float Roughness,float NoV)
```

AST · строки 70–83

```
72 Ветка препроцессора — #if USE_ENERGY_CONSERVATION == 1
73   Возвращает View.ShadingEnergyGGXSpecTexture.SampleLevel(SharedShadingEnergySampler, float2(NoV, Roughness), 0)
74   Ветка препроцессора — #elif USE_ENERGY_CONSERVATION == 2
75     Объявляет — const float r = Roughness;
76     Объявляет — const float c = NoV;
77     Объявляет — const float E = 1.0 - saturate(pow(r, c / r) * ((r * c + 0.0266916) / (0.466495 + c)));
78     Объявляет — const float Ef = Pow5(1 - c) * pow(2.36651 * pow(c, 4.7703 * r) + 0.0387332, r);
79     Возвращает float2(E, Ef)
80     Ветка препроцессора — #else
81       Возвращает float2(1, 0)
```

<a id="sym-928566"></a>

## GGXEnergyLookup

Shaders/Private/ShadingEnergyConservation.ush, строка 85 · function

```
float GGXEnergyLookup(float Roughness,float NoV,float Eta)
```

AST · строки 85–97

```
89 Ветка препроцессора — #if USE_ENERGY_CONSERVATION == 1
91   Объявляет — float2 E = View.ShadingEnergyGGXGlassTexture.SampleLevel(SharedShadingEnergySampler, float3(NoV, Roughness, max(Eta, rcp(Eta)) * 0.5 - 0.5), 0);
92   Возвращает Eta >= 1.0 ? E.x : E.y
93   Ветка препроцессора — #else
95     Возвращает 1.0
```

<a id="sym-928567"></a>

## GGXMaxEnergyLookup

Shaders/Private/ShadingEnergyConservation.ush, строка 99 · function

```
float GGXMaxEnergyLookup(float Roughness,float Anisotropy,float NoV)
```

AST · строки 99–117

```
102 Объявляет — const float4 ValuesAlongNoV = GGX_MAX_LUT_LOAD_SCALE * View.ShadingEnergyGGXMaxSpecTexture.SampleLevel(SharedShadingEnergySampler, float2(Roughness, abs(Anisotropy)) * GGX_MAX_LUT_LOAD_UV_SCALE + GGX_MAX_LUT_LOAD_UV_BIAS, 0).rgba;
104 Объявляет — const float Step = 0.3333f;
105 Ветка препроцессора — #if 1
106   Объявляет — const float4 StepScale = float4(0.0f, 0.3333f, 0.6666f, 1.0f);
107   Объявляет — float4 LerpFactors = 1.0f - saturate(abs(NoV - StepScale) / Step);
108   Возвращает dot(ValuesAlongNoV, LerpFactors)
109   Ветка препроцессора — #else
110     Если (NoV <= Step)
111       Возвращает lerp(ValuesAlongNoV.x, ValuesAlongNoV.y, saturate((NoV - 0.0f * Step) / Step))
112     Иначе
112       Если (NoV <= 2.0f * Step)
113         Возвращает lerp(ValuesAlongNoV.y, ValuesAlongNoV.z, saturate((NoV - 1.0f * Step) / Step))
115     Возвращает lerp(ValuesAlongNoV.z, ValuesAlongNoV.w, saturate((NoV - 2.0f * Step) / Step))
```

<a id="sym-928568"></a>

## ClothEnergyLookup

Shaders/Private/ShadingEnergyConservation.ush, строка 119 · function

```
float2 ClothEnergyLookup(float Roughness,float NoV)
```

AST · строки 119–135

```
121 Ветка препроцессора — #if USE_ENERGY_CONSERVATION == 1
122   Возвращает View.ShadingEnergyClothSpecTexture.SampleLevel(SharedShadingEnergySampler, float2(NoV, Roughness), 0)
123   Ветка препроцессора — #elif USE_ENERGY_CONSERVATION == 2
126     Объявляет — const float c = NoV;
127     Объявляет — const float r = Roughness;
128     Возвращает float2( (0.526422 / ((-0.227114 + r) * (-0.968835 + r) * ((5.38869 - 20.2835 * c) * r) - (-1.18761 - ((2.58744 - c) * c)))) + 0.0615456, 0.0 // TODO: is it worth capturing this? this term is close to 0 (and experiments with the tabulated form show it doesn't have much impact) )
132     Ветка препроцессора — #else
133       Возвращает float2(1, 0)
```

<a id="sym-928569"></a>

## DiffuseEnergyLookup

Shaders/Private/ShadingEnergyConservation.ush, строка 137 · function

```
float DiffuseEnergyLookup(float Roughness,float NoV)
```

AST · строки 137–151

```
139 Ветка препроцессора — #if USE_ENERGY_CONSERVATION == 1
144   Возвращает 1.0f
145   Ветка препроцессора — #elif USE_ENERGY_CONSERVATION == 2
147     Возвращает 1.f
148     Ветка препроцессора — #else
149       Возвращает 1.f
```

<a id="sym-928570"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/ShadingEnergyConservationTable.usf, строка 185 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-928571"></a>

## BXDF_ENERGY_SUFFIX

Shaders/Private/ShadingEnergyConservationTemplate.ush, строка 20 · function

```
BXDF_ENERGY_TYPE BXDF_ENERGY_SUFFIX(GetF0F90)
```

AST · строки 20–27

```
22 Ветка препроцессора — #if IS_BXDF_ENERGY_TYPE_ACHROMATIC
23   Возвращает max3(InF0.x, InF0.y, InF0.z)
24   Ветка препроцессора — #else
25     Возвращает InF0
```

<a id="sym-928572"></a>

## GetEnergyLuminance

Shaders/Private/ShadingEnergyConservationTemplate.ush, строка 29 · function

```
float GetEnergyLuminance(BXDF_ENERGY_TYPE InE)
```

AST · строки 29–36

```
31 Ветка препроцессора — #if IS_BXDF_ENERGY_TYPE_ACHROMATIC
32   Возвращает InE
33   Ветка препроцессора — #else
34     Возвращает Luminance(InE)
```

<a id="sym-928573"></a>

## BXDF_ENERGY_SUFFIX

Shaders/Private/ShadingEnergyConservationTemplate.ush, строка 38 · function

```
meta:struct BXDF_ENERGY_SUFFIX(FBxDFEnergyTerms)
```

Границы Ctags · строки 38–42

```
40 Объявляет — BXDF_ENERGY_TYPE W;
41 Объявляет — BXDF_ENERGY_TYPE E;
```

<a id="sym-928574"></a>

## BXDF_ENERGY_SUFFIX

Shaders/Private/ShadingEnergyConservationTemplate.ush, строка 46 · function

```
FBxDFEnergyTerms BXDF_ENERGY_SUFFIX(ComputeFresnelEnergyTerms)
```

AST с фрагментами · строки 46–64

```
48 Объявляет — BXDF_ENERGY_TYPE F0 = BXDF_ENERGY_SUFFIX(GetF0F90)(InF0);
49 Объявляет — BXDF_ENERGY_TYPE F90 = BXDF_ENERGY_SUFFIX(GetF0F90)(InF90);
51 Вызывает BXDF_ENERGY_SUFFIX(FBxDFEnergyTerms)
51 Операция — Result
54 Ветка препроцессора — #if USE_DEVELOPMENT_SHADERS
55   Записывает в Result.W значение View.bShadingEnergyConservation ? (1.0 + F0 * ((1 - E.x) / E.x)) : 1.0f
56   Ветка препроцессора — #else
57     Записывает в Result.W значение 1.0 + F0 * ((1 - E.x) / E.x)
62 Записывает в Result.E значение Result.W * (E.x * F0 + E.y * (F90 - F0))
63 Возвращает Result
```

<a id="sym-928575"></a>

## BXDF_ENERGY_SUFFIX

Shaders/Private/ShadingEnergyConservationTemplate.ush, строка 66 · function

```
FBxDFEnergyTerms BXDF_ENERGY_SUFFIX(ComputeGGXSpecEnergyTerms)
```

AST с фрагментами · строки 66–80

```
68 Вызывает BXDF_ENERGY_SUFFIX(FBxDFEnergyTerms)
68 Операция — Out
69 Ветка препроцессора — #if USE_ENERGY_CONSERVATION > 0
71   Записывает в Out значение BXDF_ENERGY_SUFFIX(ComputeFresnelEnergyTerms)(GGXEnergyLookup(Roughness, NoV), F0, F90)
73   Ветка препроцессора — #else
75     Записывает в Out.W значение 1.0f
76     Записывает в Out.E значение BXDF_ENERGY_SUFFIX(GetF0F90)(F0)
79 Возвращает Out
```

<a id="sym-928576"></a>

## BXDF_ENERGY_SUFFIX

Shaders/Private/ShadingEnergyConservationTemplate.ush, строка 82 · function

```
FBxDFEnergyTerms BXDF_ENERGY_SUFFIX(ComputeGGXSpecEnergyTerms)
```

AST · строки 82–86

```
84 Объявляет — const float F90 = F0RGBToMicroOcclusion(F0);
85 Возвращает BXDF_ENERGY_SUFFIX(ComputeGGXSpecEnergyTerms)(Roughness, NoV, F0, F90)
```

<a id="sym-928577"></a>

## BXDF_ENERGY_SUFFIX

Shaders/Private/ShadingEnergyConservationTemplate.ush, строка 88 · function

```
FBxDFEnergyTerms BXDF_ENERGY_SUFFIX(ComputeClothEnergyTerms)
```

AST с фрагментами · строки 88–103

```
90 Вызывает BXDF_ENERGY_SUFFIX(FBxDFEnergyTerms)
90 Операция — Out
91 Ветка препроцессора — #if USE_ENERGY_CONSERVATION > 0
93   Записывает в Out.W значение 1.f
94   Записывает в Out.E значение ClothEnergyLookup(Roughness, NoV).x
96   Ветка препроцессора — #else
98     Записывает в Out.W значение 1.0f
99     Записывает в Out.E значение 1.0f
102 Возвращает Out
```

<a id="sym-928578"></a>

## BXDF_ENERGY_SUFFIX

Shaders/Private/ShadingEnergyConservationTemplate.ush, строка 105 · function

```
FBxDFEnergyTerms BXDF_ENERGY_SUFFIX(ComputeDiffuseEnergyTerms)
```

AST с фрагментами · строки 105–119

```
107 Вызывает BXDF_ENERGY_SUFFIX(FBxDFEnergyTerms)
107 Операция — Out
108 Ветка препроцессора — #if USE_ENERGY_CONSERVATION > 0
110   Записывает в Out.E значение DiffuseEnergyLookup(Roughness, NoV)
112   Ветка препроцессора — #else
114     Записывает в Out.E значение 1.0f
117 Записывает в Out.W значение 1.0f
118 Возвращает Out
```

<a id="sym-928579"></a>

## ComputeEnergyPreservation

Shaders/Private/ShadingEnergyConservationTemplate.ush, строка 126 · function

```
float ComputeEnergyPreservation(BXDF_ENERGY_SUFFIX (FBxDFEnergyTerms)EnergyTerms)
```

AST · строки 126–137

```
128 Ветка препроцессора — #if USE_ENERGY_CONSERVATION > 0
129   Ветка препроцессора — #if USE_DEVELOPMENT_SHADERS
130     Возвращает View.bShadingEnergyPreservation ? (1 - GetEnergyLuminance(EnergyTerms.E)) : 1.0f
131     Ветка препроцессора — #else
132       Возвращает 1 - GetEnergyLuminance(EnergyTerms.E)
134   Ветка препроцессора — #else
135     Возвращает 1.0f
```

<a id="sym-928580"></a>

## ComputeEnergyConservation

Shaders/Private/ShadingEnergyConservationTemplate.ush, строка 140 · function

```
BXDF_ENERGY_TYPE ComputeEnergyConservation(BXDF_ENERGY_SUFFIX (FBxDFEnergyTerms)EnergyTerms)
```

AST · строки 140–143

```
142 Возвращает EnergyTerms.W
```

<a id="sym-928581"></a>

## GetSSProfilePreIntegratedValue

Shaders/Private/ShadingModels.ush, строка 62 · function

```
half4 GetSSProfilePreIntegratedValue(uint SubsurfaceProfileInt,half NoL,half Curvature)
```

AST · строки 62–67

```
64 Объявляет — float3 UV = float3((NoL * .5 + .5), Curvature, SubsurfaceProfileInt);
66 Возвращает Texture2DArraySampleLevel(View.SSProfilesPreIntegratedTexture, View.SSProfilesPreIntegratedSampler, UV, 0)
```

<a id="sym-928582"></a>

## GetEnvBRDF

Shaders/Private/ShadingModels.ush, строка 69 · function

```
half3 GetEnvBRDF(half3 SpecularColor,half Roughness,half NoV)
```

AST · строки 69–83

```
71 Ветка препроцессора — #if FULLY_ROUGH
72   Возвращает 0.0f
73   Ветка препроцессора — #elif MOBILE_USE_PREINTEGRATED_GF
74     Возвращает EnvBRDF(SpecularColor, Roughness, NoV)
75     Ветка препроцессора — #elif NONMETAL
79       Возвращает EnvBRDFApproxNonmetal(Roughness, NoV).xxx
80       Ветка препроцессора — #else
81         Возвращает EnvBRDFApprox(SpecularColor, Roughness, NoV)
```

<a id="sym-928583"></a>

## HairBxDF

Shaders/Private/ShadingModels.ush, строка 111 · function

```
FDirectLighting HairBxDF(FGBufferData GBuffer,half3 N,half3 V,FAreaLight AreaLight,FShadowTerms Shadow)
```

AST · строки 111–120

```
113 Объявляет — const float3 BsdfValue = HairShading(GBuffer, AreaLight.DiffuseL, V, N, Shadow.TransmissionShadow, Shadow.HairTransmittance, HAIR_BSDF_BACKLIT, 0, uint2(0, 0));
115 Объявляет — FDirectLighting Lighting;
116 Записывает в Lighting.Diffuse значение 0
117 Записывает в Lighting.Specular значение 0
118 Записывает в Lighting.Transmission значение AreaLight.FalloffColor * AreaLight.Falloff * BsdfValue
119 Возвращает Lighting
```

<a id="sym-928584"></a>

## New_a2

Shaders/Private/ShadingModels.ush, строка 122 · function

```
float New_a2(float a2,float SinAlpha,float VoH)
```

AST · строки 122–127

```
124 Возвращает a2 + 0.25 * SinAlpha * (3.0 * sqrtFast(a2) + SinAlpha) / ( VoH + 0.001 )
```

<a id="sym-928585"></a>

## EnergyNormalization

Shaders/Private/ShadingModels.ush, строка 129 · function

```
float EnergyNormalization(inout float a2,float VoH,FAreaLight AreaLight)
```

AST · строки 129–161

```
131 Если ( AreaLight.SphereSinAlphaSoft > 0 )
134   Записывает в a2 значение saturate( a2 + Pow2( AreaLight.SphereSinAlphaSoft ) / ( VoH * 3.6 + 0.4 ) )
137 Объявляет — float Sphere_a2 = a2;
138 Объявляет — float Energy = 1;
139 Если ( AreaLight.SphereSinAlpha > 0 )
141   Записывает в Sphere_a2 значение New_a2( a2, AreaLight.SphereSinAlpha, VoH )
142   Записывает в Energy значение a2 / Sphere_a2
145 Если ( AreaLight.LineCosSubtended < 1 )
147   Ветка препроцессора — #if 1
148     Объявляет — float LineCosTwoAlpha = AreaLight.LineCosSubtended;
149     Объявляет — float LineTanAlpha = sqrt( ( 1.0001 - LineCosTwoAlpha ) / ( 1 + LineCosTwoAlpha ) );
150     Объявляет — float Line_a2 = New_a2( Sphere_a2, LineTanAlpha, VoH );
151     Обновляет Energy операцией *= с sqrt( Sphere_a2 / max(Line_a2, 1e-5) )
152     Ветка препроцессора — #else
153       Объявляет — float LineCosTwoAlpha = AreaLight.LineCosSubtended;
154       Объявляет — float LineSinAlpha = sqrt( 0.5 - 0.5 * LineCosTwoAlpha );
155       Объявляет — float Line_a2 = New_a2( Sphere_a2, LineSinAlpha, VoH );
156       Обновляет Energy операцией *= с Sphere_a2 / max(Line_a2, 1e-5)
160 Возвращает Energy
```

<a id="sym-928586"></a>

## SpecularGGX

Shaders/Private/ShadingModels.ush, строка 164 · function

```
float3 SpecularGGX(float Roughness,float Anisotropy,float3 SpecularColor,BxDFContext Context,FAreaLight AreaLight)
```

AST · строки 164–177

```
166 Объявляет — float Alpha = Roughness * Roughness;
167 Объявляет — float ax = 0;
168 Объявляет — float ay = 0;
169 Вызывает GetAnisotropicRoughness(Alpha, Anisotropy, ax, ay)
172 Объявляет — float3 D = D_GGXaniso(ax, ay, Context.NoH, Context.XoH, Context.YoH);
173 Объявляет — float3 Vis = Vis_SmithJointAniso(ax, ay, Context.NoV, AreaLight.NoL, Context.XoV, Context.XoL, Context.YoV, Context.YoL);
174 Объявляет — float3 F = F_Schlick( SpecularColor, Context.VoH );
176 Возвращает (D * Vis) * F
```

<a id="sym-928587"></a>

## SpecularGGX

Shaders/Private/ShadingModels.ush, строка 180 · function

```
float3 SpecularGGX(float Roughness,float3 SpecularColor,BxDFContext Context,FAreaLight AreaLight)
```

AST · строки 180–191

```
182 Объявляет — float a2 = Pow4( Roughness );
183 Объявляет — float Energy = EnergyNormalization( a2, Context.VoH, AreaLight );
186 Объявляет — float D = D_GGX( a2, Context.NoH ) * Energy;
187 Объявляет — float Vis = Vis_SmithJointApprox( a2, Context.NoV, AreaLight.NoL );
188 Объявляет — float3 F = F_Schlick( SpecularColor, Context.VoH );
190 Возвращает (D * Vis) * F
```

<a id="sym-928588"></a>

## DualSpecularGGX

Shaders/Private/ShadingModels.ush, строка 194 · function

```
half3 DualSpecularGGX(half AverageRoughness,half Lobe0Roughness,half Lobe1Roughness,half LobeMix,half3 SpecularColor,BxDFContext Context,FAreaLight AreaLight)
```

AST · строки 194–209

```
196 Объявляет — float AverageAlpha2 = Pow4(AverageRoughness);
197 Объявляет — float Lobe0Alpha2 = Pow4(Lobe0Roughness);
198 Объявляет — float Lobe1Alpha2 = Pow4(Lobe1Roughness);
200 Объявляет — float Lobe0Energy = EnergyNormalization(Lobe0Alpha2, Context.VoH, AreaLight);
201 Объявляет — float Lobe1Energy = EnergyNormalization(Lobe1Alpha2, Context.VoH, AreaLight);
204 Объявляет — float D = lerp(D_GGX(Lobe0Alpha2, Context.NoH) * Lobe0Energy, D_GGX(Lobe1Alpha2, Context.NoH) * Lobe1Energy, LobeMix);
205 Объявляет — float Vis = Vis_SmithJointApprox(AverageAlpha2, Context.NoV, AreaLight.NoL);
206 Объявляет — float3 F = F_Schlick(SpecularColor, Context.VoH);
208 Возвращает (D * Vis) * F
```

<a id="sym-928589"></a>

## DefaultLitBxDF

Shaders/Private/ShadingModels.ush, строка 212 · function

```
FDirectLighting DefaultLitBxDF(FGBufferData GBuffer,half3 N,half3 V,FAreaLight AreaLight,FShadowTerms Shadow)
```

AST с фрагментами · строки 212–293

```
214 Объявляет — BxDFContext Context;
215 Объявляет — FDirectLighting Lighting;
216 Записывает в Lighting.Diffuse значение 0
217 Записывает в Lighting.Specular значение 0
218 Записывает в Lighting.Transmission значение 0
220 Объявляет — BRANCH if (AreaLight.NoL > 0.0f)
223 Ветка препроцессора — #if SUPPORTS_ANISOTROPIC_MATERIALS
224   Объявляет — bool bHasAnisotropy = HasAnisotropy(GBuffer.SelectiveOutputMask);
225   Ветка препроцессора — #else
226     Объявляет — bool bHasAnisotropy = false;
229 Объявляет — float NoV, VoH, NoH;
230 Вложенное определение — BRANCH
241 Операция — else { Init(Context, N, V, AreaLight.SpecularL)
245 Записывает в NoV значение Context.NoV
246 Записывает в VoH значение Context.VoH
247 Записывает в NoH значение Context.NoH
249 Вызывает SphereMaxNoH(Context, AreaLight.SphereSinAlpha, true)
252 Записывает в Context.NoV значение saturate(abs( Context.NoV ) + 1e-5)
254 Ветка препроцессора — #if MATERIAL_ROUGHDIFFUSE
258   Записывает в Lighting.Diffuse значение Diffuse_GGX_Rough(GBuffer.DiffuseColor, GBuffer.Roughness, NoV, AreaLight.NoL, VoH, NoH, GetAreaLightDiffuseMicroReflWeight(AreaLight))
259   Ветка препроцессора — #else
260     Записывает в Lighting.Diffuse значение Diffuse_Lambert(GBuffer.DiffuseColor)
262 Обновляет Lighting.Diffuse операцией *= с AreaLight.FalloffColor * (AreaLight.Falloff * AreaLight.NoL)
264 Вложенное определение — BRANCH
269 Операция — else { if( IsRectLight(AreaLight) ) { Lighting.Specular = RectGGXApproxLTC(GBuffer.Roughness, GBuffer.SpecularColor, N, V, AreaLight.Rect, AreaLight.Texture); } else { Lighting.Specular = AreaLight.FalloffColor * (AreaLight.Falloff * AreaLight.NoL) * SpecularGGX(GBuffer.Roughness, GBuffer.SpecularColor, Context, AreaLight); } }
281 Объявляет — FBxDFEnergyTerms EnergyTerms = ComputeGGXSpecEnergyTerms(GBuffer.Roughness, Context.NoV, GBuffer.SpecularColor);
284 Обновляет Lighting.Diffuse операцией *= с ComputeEnergyPreservation(EnergyTerms)
287 Обновляет Lighting.Specular операцией *= с ComputeEnergyConservation(EnergyTerms)
289 Записывает в Lighting.Transmission значение 0
```

<a id="sym-928590"></a>

## SimpleShading

Shaders/Private/ShadingModels.ush, строка 297 · function

```
float3 SimpleShading(float3 DiffuseColor,float3 SpecularColor,float Roughness,float3 L,float3 V,half3 N)
```

AST · строки 297–313

```
299 Объявляет — const float NoV = saturate(dot(N, V));
300 Объявляет — const FBxDFEnergyTerms EnergyTerms = ComputeGGXSpecEnergyTerms(Roughness, NoV, SpecularColor);
302 Объявляет — float3 H = normalize(V + L);
303 Объявляет — float NoH = saturate( dot(N, H) );
306 Объявляет — float D = D_GGX( Pow4(Roughness), NoH );
307 Объявляет — float Vis = Vis_Implicit();
308 Объявляет — float3 F = F_None( SpecularColor );
310 Возвращает Diffuse_Lambert( DiffuseColor ) * ComputeEnergyPreservation(EnergyTerms) + (D * Vis) * F * ComputeEnergyConservation(EnergyTerms)
```

<a id="sym-928591"></a>

## RefractBlend

Shaders/Private/ShadingModels.ush, строка 315 · function

```
float RefractBlend(float VoH,float Eta)
```

AST · строки 315–320

```
318 Объявляет — float k = 1.0 - Eta * Eta * (1.0 - VoH * VoH);
319 Возвращает Eta * VoH - sqrt(k)
```

<a id="sym-928592"></a>

## RefractBlendClearCoatApprox

Shaders/Private/ShadingModels.ush, строка 322 · function

```
half RefractBlendClearCoatApprox(half VoH)
```

AST · строки 322–326

```
325 Возвращает (0.63 - 0.22 * VoH) * VoH - 0.745
```

<a id="sym-928593"></a>

## Refract

Shaders/Private/ShadingModels.ush, строка 328 · function

```
float3 Refract(float3 V,float3 H,float Eta)
```

AST · строки 328–333

```
331 Объявляет — float VoH = dot(V, H);
332 Возвращает RefractBlend(VoH, Eta) * H - Eta * V
```

<a id="sym-928594"></a>

## RefractClearCoatContext

Shaders/Private/ShadingModels.ush, строка 335 · function

```
BxDFContext RefractClearCoatContext(BxDFContext Context)
```

AST · строки 335–355

```
345 Объявляет — BxDFContext RefractedContext = Context;
346 Объявляет — half Eta = 1.0 / 1.5;
347 Объявляет — half RefractionBlendFactor = RefractBlendClearCoatApprox(Context.VoH);
348 Объявляет — half RefractionProjectionTerm = RefractionBlendFactor * Context.NoH;
349 Записывает в RefractedContext.NoV значение clamp(Eta * Context.NoV - RefractionProjectionTerm, 0.001, 1.0)
350 Записывает в RefractedContext.NoL значение clamp(Eta * Context.NoL - RefractionProjectionTerm, 0.001, 1.0)
351 Записывает в RefractedContext.VoH значение saturate(Eta * Context.VoH - RefractionBlendFactor)
352 Записывает в RefractedContext.VoL значение 2.0 * RefractedContext.VoH * RefractedContext.VoH - 1.0
353 Записывает в RefractedContext.NoH значение Context.NoH
354 Возвращает RefractedContext
```

<a id="sym-928595"></a>

## ClearCoatBxDF

Shaders/Private/ShadingModels.ush, строка 358 · function

```
FDirectLighting ClearCoatBxDF(FGBufferData GBuffer,half3 N,half3 V,FAreaLight AreaLight,FShadowTerms Shadow)
```

AST с фрагментами · строки 358–565

```
360 Объявляет — const float ClearCoat = GBuffer.CustomData.x;
361 Объявляет — const float ClearCoatRoughness = max(GBuffer.CustomData.y, 0.02f);
363 Объявляет — FDirectLighting Lighting = { float3(0.0, 0.0, 0.0), float3(0.0, 0.0, 0.0), float3(0.0, 0.0, 0.0) };
369 Объявляет — BxDFContext Context;
370 Объявляет — half3 Nspec = N;
372 Если (CLEAR_COAT_BOTTOM_NORMAL)
374   Записывает в Nspec значение GBuffer.WorldNormal
377 Ветка препроцессора — #if SUPPORTS_ANISOTROPIC_MATERIALS
378   Объявляет — bool bHasAnisotropy = HasAnisotropy(GBuffer.SelectiveOutputMask);
379   Ветка препроцессора — #else
380     Объявляет — bool bHasAnisotropy = false;
383 Объявляет — half3 X = 0;
384 Объявляет — half3 Y = 0;
391 Вызывает Init(Context, Nspec, V, AreaLight.SpecularL)
395 Объявляет — float SphereSinAlpha = AreaLight.SphereSinAlpha;
396 Объявляет — float RoughnessCompensation = 1 - Pow2(GBuffer.Roughness);
397 Объявляет — half Alpha = ClearCoatRoughness * ClearCoatRoughness;
398 Записывает в RoughnessCompensation значение RoughnessCompensation > 0.0 ? (1 - Alpha) / RoughnessCompensation : 0.0
399 Записывает в AreaLight.SphereSinAlpha значение saturate(AreaLight.SphereSinAlpha * RoughnessCompensation)
401 Вызывает SphereMaxNoH(Context, AreaLight.SphereSinAlpha, CLEAR_COAT_BOTTOM_NORMAL == 0)
402 Записывает в Context.NoV значение saturate(abs(Context.NoV) + 1e-5)
403 Объявляет — const bool bIsRect = IsRectLight(AreaLight);
404 Записывает в Context.VoH значение bIsRect ? Context.NoV : Context.VoH
407 Объявляет — float F0 = 0.04;
408 Объявляет — float Fc = Pow5(1 - Context.VoH);
409 Объявляет — float F = Fc + (1 - Fc) * F0;
411 Объявляет — FBxDFEnergyTerms EnergyTermsCoat = ComputeGGXSpecEnergyTerms(ClearCoatRoughness, Context.NoV, F0);
413 Если (bIsRect)
415   Записывает в Lighting.Specular значение ClearCoat * RectGGXApproxLTC(ClearCoatRoughness, F0, Nspec, V, AreaLight.Rect, AreaLight.Texture)
417 Иначе
420   Объявляет — float a2 = Pow2(Alpha);
421   Объявляет — float ClearCoatEnergy = EnergyNormalization(a2, Context.VoH, AreaLight);
422   Объявляет — half Vis = Vis_SmithJointApprox(a2, Context.NoV, AreaLight.NoL);
423   Объявляет — float D = D_GGX(a2, Context.NoH) * ClearCoatEnergy;
424   Объявляет — half Fr1 = (D * Vis) * F;
425   Записывает в Lighting.Specular значение ClearCoat * AreaLight.FalloffColor * (AreaLight.Falloff * AreaLight.NoL * Fr1)
427 Обновляет Lighting.Specular операцией *= с ComputeEnergyConservation(EnergyTermsCoat)
431 Записывает в AreaLight.SphereSinAlpha значение SphereSinAlpha
432 Записывает в Alpha значение Pow2(GBuffer.Roughness)
436 Ветка препроцессора — #if USE_ENERGY_CONSERVATION
437   Объявляет — float3 FresnelCoeff = ComputeEnergyPreservation(EnergyTermsCoat);
438   Ветка препроцессора — #else
440     Объявляет — half FresnelCoeff = 1.0 - F;
442 Обновляет FresnelCoeff операцией *= с FresnelCoeff
448 Если (CLEAR_COAT_BOTTOM_NORMAL)
450   Объявляет — BxDFContext TempContext;
452   Вложенное определение — BRANCH
457   Операция — else { Init(TempContext, Nspec, V, AreaLight.SpecularL)
463 Объявляет — float3 H = normalize(V + AreaLight.SpecularL);
464 Записывает в Context.NoH значение saturate(dot(N, H))
465 Записывает в Context.NoV значение saturate(dot(N, V))
466 Записывает в Context.NoL значение saturate(dot(N, AreaLight.SpecularL))
467 Записывает в Context.VoL значение saturate(dot(V, AreaLight.SpecularL))
468 Записывает в Context.VoH значение saturate(dot(V, H))
470 Записывает в Context.XoV значение TempContext.XoV
471 Записывает в Context.XoL значение TempContext.XoL
472 Записывает в Context.XoH значение TempContext.XoH
473 Записывает в Context.YoV значение TempContext.YoV
474 Записывает в Context.YoL значение TempContext.YoL
475 Записывает в Context.YoH значение TempContext.YoH
477 Если (!bHasAnisotropy)
479   Объявляет — bool bNewtonIteration = true;
480   Вызывает SphereMaxNoH(Context, AreaLight.SphereSinAlpha, bNewtonIteration)
483 Записывает в Context.NoV значение saturate(abs(Context.NoV) + 1e-5)
```

<a id="sym-928596"></a>

## ApproximateHG

Shaders/Private/ShadingModels.ush, строка 568 · function

```
float ApproximateHG(float cosJ,float g)
```

AST · строки 568–577

```
570 Объявляет — float g2 = g * g;
571 Объявляет — float gcos2 = 1.0f - (g * cosJ);
572 Обновляет gcos2 операцией *= с gcos2
574 Объявляет — const float ISO_PHASE_FUNC_Normalized = 0.5;
576 Возвращает (ISO_PHASE_FUNC_Normalized * (1.0f - g2) / max( 1e-5, gcos2))
```

<a id="sym-928597"></a>

## GetProfileDualSpecular

Shaders/Private/ShadingModels.ush, строка 579 · function

```
void GetProfileDualSpecular(uint SubsurfaceProfileInt,half Roughness,half Opacity,out half LobeRoughness0,out half LobeRoughness1,out half LobeMix)
```

AST · строки 579–589

```
581 Ветка препроцессора — #if !FORWARD_SHADING
582   Вызывает GetSubsurfaceProfileDualSpecular(SubsurfaceProfileInt, Roughness, Opacity, LobeRoughness0, LobeRoughness1, LobeMix)
583   Ветка препроцессора — #else
585     Записывает в LobeRoughness0 значение Roughness
586     Записывает в LobeRoughness1 значение Roughness
587     Записывает в LobeMix значение 0.f
```

<a id="sym-928598"></a>

## SubsurfaceProfileBxDF

Shaders/Private/ShadingModels.ush, строка 592 · function

```
FDirectLighting SubsurfaceProfileBxDF(FGBufferData GBuffer,half3 N,half3 V,FAreaLight AreaLight,FShadowTerms Shadow)
```

AST · строки 592–671

```
594 Объявляет — BxDFContext Context;
595 Вызывает Init( Context, N, V, AreaLight.SpecularL )
596 Вызывает SphereMaxNoH( Context, AreaLight.SphereSinAlpha, true )
597 Записывает в Context.NoV значение saturate( abs( Context.NoV ) + 1e-5 )
599 Объявляет — uint SubsurfaceProfileId = ExtractSubsurfaceProfileInt(GBuffer);
600 Объявляет — half Opacity = GBuffer.CustomData.a;
601 Объявляет — half Roughness = GBuffer.Roughness;
603 Объявляет — half Lobe0Roughness = 0;
604 Объявляет — half Lobe1Roughness = 0;
605 Объявляет — half LobeMix = 0;
607 Вызывает GetProfileDualSpecular(SubsurfaceProfileId, Roughness, Opacity, Lobe0Roughness, Lobe1Roughness, LobeMix)
608 Объявляет — half AverageRoughness = lerp(Lobe0Roughness, Lobe1Roughness, LobeMix);
611 Объявляет — const FBxDFEnergyTerms EnergyTerms = ComputeGGXSpecEnergyTerms(AverageRoughness, Context.NoV, GBuffer.SpecularColor);
613 Объявляет — FDirectLighting Lighting;
614 Ветка препроцессора — #if SHADING_PATH_MOBILE
615   Объявляет — half Curvature = GBuffer.Curvature;
616   Объявляет — half UnClampedNoL = dot(GBuffer.WorldNormal, AreaLight.DiffuseL);
617   Объявляет — half ShadowFactor = 1.0f - sqrt(Shadow.SurfaceShadow);
619   Объявляет — half UnClampedRotatedNoL = max(UnClampedNoL - max(2.0f * UnClampedNoL, 0.4f) * ShadowFactor, -1.0f);
620   Объявляет — half4 BurleyDiffuse = GetSSProfilePreIntegratedValue(SubsurfaceProfileId, UnClampedRotatedNoL, Curvature);
622   Объявляет — half3 Tint = GetSubsurfaceProfileTexture(SSSS_TINT_SCALE_OFFSET, SubsurfaceProfileId).rgb;
625   Записывает в Lighting.Diffuse значение (AreaLight.Falloff * AreaLight.NoL) * lerp(AreaLight.FalloffColor * Shadow.SurfaceShadow, BurleyDiffuse.rgb, Tint) * Diffuse_Lambert(GBuffer.DiffuseColor)
626   Ветка препроцессора — #else
628     Ветка препроцессора — #if MATERIAL_ROUGHDIFFUSE
630       Объявляет — const float3 DiffuseReflection = Diffuse_GGX_Rough(GBuffer.DiffuseColor, GBuffer.Roughness, Context.NoV, AreaLight.NoL, Context.VoH, Context.NoH, GetAreaLightDiffuseMicroReflWeight(AreaLight));
631       Ветка препроцессора — #else
632         Объявляет — const float3 DiffuseReflection = Diffuse_Burley(GBuffer.DiffuseColor, GBuffer.Roughness, Context.NoV, AreaLight.NoL, Context.VoH);
635     Записывает в Lighting.Diffuse значение AreaLight.FalloffColor * (AreaLight.Falloff * AreaLight.NoL) * DiffuseReflection
638 Если (IsRectLight(AreaLight))
640   Объявляет — float3 Lobe0Specular = RectGGXApproxLTC(Lobe0Roughness, GBuffer.SpecularColor, N, V, AreaLight.Rect, AreaLight.Texture);
641   Объявляет — float3 Lobe1Specular = RectGGXApproxLTC(Lobe1Roughness, GBuffer.SpecularColor, N, V, AreaLight.Rect, AreaLight.Texture);
642   Записывает в Lighting.Specular значение lerp(Lobe0Specular, Lobe1Specular, LobeMix)
644 Иначе
646   Записывает в Lighting.Specular значение AreaLight.FalloffColor * (AreaLight.Falloff * AreaLight.NoL) * DualSpecularGGX(AverageRoughness, Lobe0Roughness, Lobe1Roughness, LobeMix, GBuffer.SpecularColor, Context, AreaLight)
649 Обновляет Lighting.Diffuse операцией *= с ComputeEnergyPreservation(EnergyTerms)
650 Обновляет Lighting.Specular операцией *= с ComputeEnergyConservation(EnergyTerms)
652 Ветка препроцессора — #if USE_TRANSMISSION
654   Объявляет — const uint ProfileId = ExtractSubsurfaceProfileInt(GBuffer);
655   Объявляет — FTransmissionProfileParams TransmissionParams = GetTransmissionProfileParams(ProfileId);
657   Объявляет — float ShadowOpticalDepth= DecodeOpticalDepthFromShadowMask(Shadow.TransmittanceOrOpticalThickness);
658   Объявляет — float3 Profile = GetTransmissionProfile(ProfileId, ShadowOpticalDepth).rgb;
660   Объявляет — float3 RefracV = refract(V, -N, TransmissionParams.OneOverIOR);
661   Объявляет — float PhaseFunction = ApproximateHG( dot(-AreaLight.DiffuseL, RefracV), TransmissionParams.ScatteringDistribution );
662   Записывает в Lighting.Transmission значение AreaLight.FalloffColor * Profile * (AreaLight.Falloff * PhaseFunction)
664   Ветка препроцессора — #else // USE_TRANSMISSION
666     Записывает в Lighting.Transmission значение 0
670 Возвращает Lighting
```

<a id="sym-928599"></a>

## ClothBxDF

Shaders/Private/ShadingModels.ush, строка 674 · function

```
FDirectLighting ClothBxDF(FGBufferData GBuffer,half3 N,half3 V,FAreaLight AreaLight,FShadowTerms Shadow)
```

AST · строки 674–713

```
676 Объявляет — const float3 FuzzColor = ExtractSubsurfaceColor(GBuffer);
677 Объявляет — const float Cloth = saturate(GBuffer.CustomData.a);
679 Объявляет — BxDFContext Context;
680 Вызывает Init( Context, N, V, AreaLight.SpecularL )
681 Вызывает SphereMaxNoH( Context, AreaLight.SphereSinAlpha, true )
682 Записывает в Context.NoV значение saturate( abs( Context.NoV ) + 1e-5 )
684 Объявляет — float3 Spec1;
685 Если (IsRectLight(AreaLight))
686   Записывает в Spec1 значение RectGGXApproxLTC( GBuffer.Roughness, GBuffer.SpecularColor, N, V, AreaLight.Rect, AreaLight.Texture )
687 Иначе
688   Записывает в Spec1 значение AreaLight.FalloffColor * (AreaLight.Falloff * AreaLight.NoL) * SpecularGGX( GBuffer.Roughness, GBuffer.SpecularColor, Context, AreaLight )
690 Объявляет — const FBxDFEnergyTerms EnergyTerms1 = ComputeGGXSpecEnergyTerms(GBuffer.Roughness, Context.NoV, GBuffer.SpecularColor);
691 Обновляет Spec1 операцией *= с ComputeEnergyConservation(EnergyTerms1)
694 Объявляет — float D2 = D_InvGGX( Pow4( GBuffer.Roughness ), Context.NoH );
695 Объявляет — float Vis2 = Vis_Cloth( Context.NoV, AreaLight.NoL );
696 Ветка препроцессора — #if SHADING_PATH_MOBILE
697   Записывает в Vis2 значение saturate(Vis2)
699 Объявляет — float3 F2 = F_Schlick( FuzzColor, Context.VoH );
700 Объявляет — float3 Spec2 = AreaLight.FalloffColor * (AreaLight.Falloff * AreaLight.NoL) * (D2 * Vis2) * F2;
702 Объявляет — const FBxDFEnergyTermsA EnergyTerms2 = ComputeClothEnergyTermsA(GBuffer.Roughness, Context.NoV);
703 Обновляет Spec2 операцией *= с ComputeEnergyConservation(EnergyTerms2)
705 Объявляет — FDirectLighting Lighting;
706 Записывает в Lighting.Diffuse значение AreaLight.FalloffColor * (AreaLight.Falloff * AreaLight.NoL) * Diffuse_Lambert( GBuffer.DiffuseColor )
707 Записывает в Lighting.Specular значение lerp( Spec1, Spec2, Cloth )
708 Записывает в Lighting.Transmission значение 0
710 Обновляет Lighting.Diffuse операцией *= с lerp(ComputeEnergyPreservation(EnergyTerms1), ComputeEnergyPreservation(EnergyTerms2), Cloth)
712 Возвращает Lighting
```

<a id="sym-928600"></a>

## SubsurfaceBxDF

Shaders/Private/ShadingModels.ush, строка 716 · function

```
FDirectLighting SubsurfaceBxDF(FGBufferData GBuffer,half3 N,half3 V,FAreaLight AreaLight,FShadowTerms Shadow)
```

AST · строки 716–751

```
718 Объявляет — FDirectLighting Lighting = DefaultLitBxDF( GBuffer, N, V, AreaLight, Shadow);
720 Объявляет — half3 SubsurfaceColor = ExtractSubsurfaceColor(GBuffer);
721 Объявляет — half Opacity = GBuffer.CustomData.a;
725 Объявляет — half InScatter = pow(saturate(dot(AreaLight.DiffuseL, -V)), 12) * lerp(3, .1f, Opacity);
733 Объявляет — const half WrappedDiffuse = pow(saturate(dot(N, AreaLight.DiffuseL) * (1.f / 1.5f) + (0.5f / 1.5f)), 1.5f) * (2.5f / 1.5f);
734 Объявляет — const half NormalContribution = lerp(1.f, WrappedDiffuse, Opacity);
735 Объявляет — const half BackScatter = GBuffer.GBufferAO * NormalContribution / (PI * 2);
742 Объявляет — const half3 ExtinctionCoefficients = TransmittanceToExtinction(SubsurfaceColor, View.SubSurfaceColorAsTransmittanceAtDistanceInMeters);
743 Объявляет — const half3 RawTransmittedColor = ExtinctionToTransmittance(ExtinctionCoefficients, 1.0f /*At 1 meters, as we use normalized units*/);
744 Объявляет — const half3 TransmittedColor = HSV_2_LinearRGB(half3(LinearRGB_2_HSV(RawTransmittedColor).xy, LinearRGB_2_HSV(SubsurfaceColor).z));
747 Объявляет — const float SubsurfaceTransmittance = Shadow.TransmittanceOrOpticalThickness;
748 Записывает в Lighting.Transmission значение AreaLight.FalloffColor * (AreaLight.Falloff * lerp(BackScatter, 1, InScatter)) * lerp(TransmittedColor, SubsurfaceColor, SubsurfaceTransmittance)
750 Возвращает Lighting
```

<a id="sym-928601"></a>

## TwoSidedBxDF

Shaders/Private/ShadingModels.ush, строка 845 · function

```
FDirectLighting TwoSidedBxDF(FGBufferData GBuffer,half3 N,half3 V,FAreaLight AreaLight,FShadowTerms Shadow)
```

AST · строки 845–956

```
847 Объявляет — half3 SubsurfaceColor = ExtractSubsurfaceColor(GBuffer);
849 Ветка препроцессора — #if 0
850   Объявляет — half NormalLength2 = length2( GBuffer.NormalDistribution );
851   Объявляет — half RcpNormalLength = rsqrt( NormalLength2 );
852   Объявляет — half NormalLength = NormalLength2 * RcpNormalLength;
853   Записывает в N значение GBuffer.NormalDistribution * RcpNormalLength
855   Объявляет — half3 L = AreaLight.DiffuseL;
856   Объявляет — half NoL = dot(N, L);
857   Объявляет — half NoV = dot(N, V);
858   Объявляет — half VoL = dot(V, L);
859   Объявляет — half InvLenH = rsqrt( 2 + 2 * VoL );
860   Объявляет — half NoH = ( NoL + NoV ) * InvLenH;
861   Объявляет — half VoH = InvLenH + InvLenH * VoL;
862   Объявляет — half3 H = ( L + V ) * InvLenH;
864   Объявляет — float Geo_a = 0.5 - 0.5 * NormalLength;
865   Если ( NoV < 0 )
866     Записывает в Geo_a значение 1 - Geo_a
868   Записывает в Geo_a значение clamp( Geo_a, 0.01, 0.999 )
870   Если ( Geo_a > 0.5 )
871     Записывает в Geo_a значение rcp( 2 - 2 * Geo_a )
872   Иначе
873     Записывает в Geo_a значение 2 * Geo_a
875   Объявляет — float Geo_a2 = Pow2( Geo_a );
876   Объявляет — float Geo_Area = SGGX_SurfaceArea( Geo_a2 );
878   Объявляет — float3x3 TangentToWorld = GetTangentBasis( N );
880   Объявляет — float3 TangentV = mul( TangentToWorld, V );
881   Объявляет — float3 TangentL = mul( TangentToWorld, L );
883   Объявляет — float3 SphereScale = 1;
884   Записывает в SphereScale.xy значение Geo_a
886   Объявляет — float3 SphereV = normalize( TangentV * SphereScale );
887   Объявляет — float3 SphereL = normalize( TangentL * SphereScale );
889   Объявляет — float SphereVoL = dot( SphereV, SphereL );
891   Ветка препроцессора — #if 0
892     Объявляет — float vNoV = SGGX_ProjectedArea( Geo_a2, NoV ) * 2 / Geo_Area;
893     Объявляет — float vNoL = SGGX_ProjectedArea( Geo_a2, NoL ) * 2 / Geo_Area;
894     Ветка препроцессора — #else
895       Объявляет — float vNoV = 2 * TangentV.z / ( SphereV.z * Geo_Area );
896       Объявляет — float vNoL = 2 * TangentL.z / ( SphereL.z * Geo_Area );
899   Обновляет vNoL операцией *= с SGGX_Diffuse( SphereVoL )
900   Обновляет vNoL операцией *= с lerp( 0.5 * PI, 2, saturate( Geo_a ) )
902   Объявляет — FDirectLighting Lighting = (FDirectLighting)0;
905   Записывает в Lighting.Diffuse значение AreaLight.FalloffColor * (AreaLight.Falloff * vNoL) * Diffuse_Lambert( GBuffer.DiffuseColor )
909   Объявляет — float Mat_a2 = Pow4( GBuffer.Roughness );
910   Объявляет — float Spec_a2 = SGGX_Convolve( Geo_a2, Mat_a2 );
912   Объявляет — float D = D_GGX( Spec_a2, NoH );
914   Объявляет — float Vis_SmithV = vNoL * SGGX_ProjectedArea( Spec_a2, NoV );
915   Объявляет — float Vis_SmithL = vNoV * SGGX_ProjectedArea( Spec_a2, NoL );
918   Записывает в Vis_SmithL значение lerp( vNoV * SGGX_ProjectedArea( Mat_a2, vNoL ), Vis_SmithL, VoH )
920   Объявляет — float Vis = 0.5 * rcp( Vis_SmithV + Vis_SmithL );
922   Объявляет — float3 F = F_Schlick( GBuffer.SpecularColor, VoH );
924   Записывает в Lighting.Specular значение AreaLight.FalloffColor * (AreaLight.Falloff * vNoL * D * Vis) * F
928   Объявляет — float InvNoL = -0.6 * SphereVoL;
929   Обновляет InvNoL операцией *= с TangentL.z / SphereL.z
930   Обновляет InvNoL операцией /= с 0.25 * Geo_Area
933   Объявляет — half Wrap = 0.5;
934   Объявляет — half WrapNoL = saturate( ( InvNoL + Wrap ) / Square( 1 + Wrap ) );
937   Объявляет — float Scatter = D_GGX( 0.6*0.6, saturate( -VoL ) );
939   Записывает в Lighting.Transmission значение AreaLight.FalloffColor * (AreaLight.Falloff * WrapNoL * Scatter) * SubsurfaceColor
941   Ветка препроцессора — #else
942     Объявляет — FDirectLighting Lighting = DefaultLitBxDF( GBuffer, N, V, AreaLight, Shadow );
945     Объявляет — half Wrap = 0.5;
946     Объявляет — half WrapNoL = saturate( ( -dot(N, AreaLight.DiffuseL) + Wrap ) / Square( 1 + Wrap ) );
949     Объявляет — half VoL = dot(V, AreaLight.DiffuseL);
950     Объявляет — float Scatter = D_GGX( 0.6*0.6, saturate( -VoL ) );
952     Записывает в Lighting.Transmission значение AreaLight.FalloffColor * (AreaLight.Falloff * WrapNoL * Scatter) * SubsurfaceColor
955 Возвращает Lighting
```

<a id="sym-928602"></a>

## EyeBxDF

Shaders/Private/ShadingModels.ush, строка 959 · function

```
FDirectLighting EyeBxDF(FGBufferData GBuffer,half3 N,half3 V,FAreaLight AreaLight,FShadowTerms Shadow)
```

AST · строки 959–1049

```
961 Ветка препроцессора — #if IRIS_NORMAL
962   Объявляет — const float2 CausticNormalDelta = float2( GBuffer.StoredMetallic, GBuffer.StoredSpecular ) * 2 - (256.0/255.0);
963   Объявляет — const float2 IrisNormalDelta = float2( GBuffer.CustomData.y, GBuffer.CustomData.z ) * 2 - (256.0/255.0);
964   Объявляет — const float IrisMask = 1.0f - GBuffer.CustomData.w;
966   Объявляет — const float2 WorldNormalOct = UnitVectorToOctahedron( GBuffer.WorldNormal );
967   Объявляет — const float3 CausticNormal = OctahedronToUnitVector( WorldNormalOct + CausticNormalDelta );
968   Объявляет — const float3 IrisNormal = OctahedronToUnitVector( WorldNormalOct + IrisNormalDelta );
969   Ветка препроцессора — #else
970     Объявляет — const float3 IrisNormal = OctahedronToUnitVector( GBuffer.CustomData.yz * 2 - 1 );
971     Объявляет — const float IrisDistance = GBuffer.StoredMetallic;
972     Объявляет — const float IrisMask = 1.0f - GBuffer.CustomData.w;
978     Объявляет — const float3 CausticNormal = normalize(lerp(IrisNormal, -N, IrisMask*IrisDistance));
981 Объявляет — BxDFContext Context;
982 Вызывает Init( Context, N, V, AreaLight.SpecularL )
983 Вызывает SphereMaxNoH( Context, AreaLight.SphereSinAlpha, false )
984 Записывает в Context.NoV значение saturate( abs( Context.NoV ) + 1e-5 )
985 Объявляет — const bool bIsRect = IsRectLight(AreaLight);
986 Записывает в Context.VoH значение bIsRect ? Context.NoV : Context.VoH
989 Объявляет — float F0 = GBuffer.Specular * 0.08;
990 Объявляет — float Fc = Pow5( 1 - Context.VoH );
991 Объявляет — float F = Fc + (1 - Fc) * F0;
993 Объявляет — const FBxDFEnergyTerms EnergyTerms = ComputeGGXSpecEnergyTerms(GBuffer.Roughness, Context.NoV, F0);
995 Объявляет — FDirectLighting Lighting;
997 Если ( bIsRect )
999   Записывает в Lighting.Specular значение RectGGXApproxLTC( GBuffer.Roughness, F0, N, V, AreaLight.Rect, AreaLight.Texture )
1001 Иначе
1003   Объявляет — float a2 = Pow4( GBuffer.Roughness );
1004   Объявляет — float Energy = EnergyNormalization( a2, Context.VoH, AreaLight );
1006   Объявляет — float Vis = Vis_SmithJointApprox(a2, Context.NoV, AreaLight.NoL);
1007   Объявляет — float D = D_GGX(a2, Context.NoH) * Energy;
1008   Записывает в Lighting.Specular значение AreaLight.FalloffColor * (AreaLight.Falloff * AreaLight.NoL) * D * Vis * F
1011 Объявляет — float IrisNoL = saturate( dot( IrisNormal, AreaLight.SpecularL ) );
1012 Объявляет — float Power = lerp( 12, 1, IrisNoL );
1013 Объявляет — float Caustic = 0.8 + 0.2 * ( Power + 1 ) * pow( saturate( dot( CausticNormal, AreaLight.SpecularL ) ), Power );
1014 Объявляет — float Iris = IrisNoL * Caustic;
1015 Объявляет — float Sclera = AreaLight.NoL;
1017 Обновляет Lighting.Specular операцией *= с ComputeEnergyConservation(EnergyTerms)
1019 Ветка препроцессора — #if USE_ENERGY_CONSERVATION
1020   Объявляет — const float3 EnergyPreservation = ComputeEnergyPreservation(EnergyTerms);
1021   Ветка препроцессора — #else
1023     Объявляет — const float EnergyPreservation = 1.0f - F;
1026 Записывает в Lighting.Diffuse значение 0
1027 Записывает в Lighting.Transmission значение AreaLight.FalloffColor * ( AreaLight.Falloff * lerp( Sclera, Iris, IrisMask ) * EnergyPreservation ) * Diffuse_Lambert( GBuffer.DiffuseColor )
1028 Ветка препроцессора — #if SHADING_PATH_MOBILE
1029   Объявляет — uint SubsurfaceProfileId = ExtractSubsurfaceProfileInt(GBuffer);
1030   Объявляет — half Curvature = GBuffer.Curvature;
1031   Объявляет — half ShadowFactor = 1.0f - sqrt(Shadow.SurfaceShadow);
1034   Объявляет — half UnClampedNoL = dot(GBuffer.WorldNormal, AreaLight.DiffuseL);
1035   Объявляет — half UnClampedRotatedNoL = max(UnClampedNoL - max(2.0f * UnClampedNoL, 0.4f) * ShadowFactor, -1.0f);
1036   Объявляет — half4 BurleyDiffuse = GetSSProfilePreIntegratedValue(SubsurfaceProfileId, UnClampedRotatedNoL, Curvature);
1039   Объявляет — half UnClampedIrisNoL = dot(IrisNormal, AreaLight.SpecularL);
1040   Объявляет — half UnClampedRotatedIrisNoL = max(UnClampedIrisNoL - max(2.0f * UnClampedIrisNoL, 0.4f) * ShadowFactor, -1.0f);
1041   Объявляет — half4 IrisBurleyDiffuse = GetSSProfilePreIntegratedValue(SubsurfaceProfileId, UnClampedRotatedIrisNoL * Caustic, Curvature);
1043   Объявляет — half3 Tint = GetSubsurfaceProfileTexture(SSSS_TINT_SCALE_OFFSET, SubsurfaceProfileId).rgb;
1046   Записывает в Lighting.Transmission значение lerp(Lighting.Transmission * Shadow.SurfaceShadow, AreaLight.Falloff * lerp(BurleyDiffuse.rgb, IrisBurleyDiffuse.rgb, IrisMask) * Diffuse_Lambert(GBuffer.DiffuseColor), Tint)
1048 Возвращает Lighting
```

<a id="sym-928603"></a>

## PreintegratedSkinBxDF

Shaders/Private/ShadingModels.ush, строка 1051 · function

```
FDirectLighting PreintegratedSkinBxDF(FGBufferData GBuffer,half3 N,half3 V,FAreaLight AreaLight,FShadowTerms Shadow)
```

AST · строки 1051–1062

```
1053 Объявляет — FDirectLighting Lighting = DefaultLitBxDF( GBuffer, N, V, AreaLight, Shadow );
1055 Объявляет — half3 SubsurfaceColor = ExtractSubsurfaceColor(GBuffer);
1056 Объявляет — half Opacity = GBuffer.CustomData.a;
1058 Объявляет — half3 PreintegratedBRDF = Texture2DSampleLevel(View.PreIntegratedBRDF, View.PreIntegratedBRDFSampler, float2(saturate(dot(N, AreaLight.DiffuseL) * .5 + .5), 1 - Opacity), 0).rgb;
1059 Записывает в Lighting.Transmission значение AreaLight.FalloffColor * AreaLight.Falloff * PreintegratedBRDF * SubsurfaceColor
1061 Возвращает Lighting
```

<a id="sym-928604"></a>

## ToonBxDF

Shaders/Private/ShadingModels.ush, строка 1069 · function

```
FDirectLighting ToonBxDF(FGBufferData GBuffer,half3 N,half3 V,FAreaLight AreaLight,FShadowTerms ShadowTerms)
```

AST с фрагментами · строки 1069–1133

```
1071 Объявляет — const bool bThisPassAppliesDiffuseRamp = true;
1072 Ветка препроцессора — #if SUPPORTS_ANISOTROPIC_MATERIALS
1073   Объявляет — bool bHasAnisotropy = HasAnisotropy(GBuffer.SelectiveOutputMask);
1074   Ветка препроцессора — #else
1075     Объявляет — bool bHasAnisotropy = false;
1077 Объявляет — const bool bIsRect = IsRectLight(AreaLight);
1080 Объявляет — BxDFContext Context;
1081 Объявляет — float NoV, VoH, NoH;
1082 Вложенное определение — BRANCH
1093 Операция — else { Init(Context, N, V, AreaLight.SpecularL)
1097 Записывает в NoV значение Context.NoV
1098 Записывает в VoH значение Context.VoH
1099 Записывает в NoH значение Context.NoH
1101 Вызывает SphereMaxNoH(Context, AreaLight.SphereSinAlpha, true)
```

<a id="sym-928605"></a>

## IntegrateBxDF

Shaders/Private/ShadingModels.ush, строка 1137 · function

```
FDirectLighting IntegrateBxDF(FGBufferData GBuffer,half3 N,half3 V,FAreaLight AreaLight,FShadowTerms Shadow)
```

AST · строки 1137–1168

```
1139 Выбор ветви — switch( GBuffer.ShadingModelID )
1141   Ветка SHADINGMODELID_DEFAULT_LIT
1142   Ветка SHADINGMODELID_SINGLELAYERWATER
1143   Ветка SHADINGMODELID_THIN_TRANSLUCENT
1144     Возвращает DefaultLitBxDF( GBuffer, N, V, AreaLight, Shadow )
1145   Ветка SHADINGMODELID_SUBSURFACE
1146     Возвращает SubsurfaceBxDF( GBuffer, N, V, AreaLight, Shadow )
1147   Ветка SHADINGMODELID_PREINTEGRATED_SKIN
1148     Возвращает PreintegratedSkinBxDF( GBuffer, N, V, AreaLight, Shadow )
1149   Ветка SHADINGMODELID_CLEAR_COAT
1150     Возвращает ClearCoatBxDF( GBuffer, N, V, AreaLight, Shadow )
1151   Ветка SHADINGMODELID_SUBSURFACE_PROFILE
1152     Возвращает SubsurfaceProfileBxDF( GBuffer, N, V, AreaLight, Shadow )
1153   Ветка SHADINGMODELID_TWOSIDED_FOLIAGE
1154     Возвращает TwoSidedBxDF( GBuffer, N, V, AreaLight, Shadow )
1155   Ветка SHADINGMODELID_HAIR
1156     Возвращает HairBxDF( GBuffer, N, V, AreaLight, Shadow )
1157   Ветка SHADINGMODELID_CLOTH
1158     Возвращает ClothBxDF( GBuffer, N, V, AreaLight, Shadow )
1159   Ветка SHADINGMODELID_EYE
1160     Возвращает EyeBxDF( GBuffer, N, V, AreaLight, Shadow )
1161   Ветка препроцессора — #if SUBSTRATE_ENABLED
1162     Ветка SHADINGMODELID_SUBSTRATE_TOON
1163       Возвращает ToonBxDF( GBuffer, N, V, AreaLight, Shadow )
1165   Ветка default
1166     Возвращает (FDirectLighting)0
```

<a id="sym-928606"></a>

## EvaluateBxDF

Shaders/Private/ShadingModels.ush, строка 1171 · function

```
FDirectLighting EvaluateBxDF(FGBufferData GBuffer,half3 N,half3 V,half3 L,float NoL,FShadowTerms Shadow)
```

AST · строки 1171–1179

```
1173 Объявляет — FAreaLight AreaLight = InitAreaLight();
1174 Записывает в AreaLight.DiffuseL значение L
1175 Записывает в AreaLight.SpecularL значение L
1176 Записывает в AreaLight.NoL значение NoL
1178 Возвращает IntegrateBxDF( GBuffer, N, V, AreaLight, Shadow )
```

<a id="sym-928607"></a>

## SetGBufferForShadingModel

Shaders/Private/ShadingModelsMaterial.ush, строка 12 · function

```
void SetGBufferForShadingModel(in out FGBufferData GBuffer,in out FMaterialPixelParameters MaterialParameters,FPixelMaterialInputs PixelMaterialInputs,const float Opacity,const half3 BaseColor,const half Metallic,const half Specular,const float Roughness,const float Anisotropy,const float3 SubsurfaceColor,const float SubsurfaceProfile,const float Dither,const uint ShadingModel)
```

Текст тела в диапазоне Ctags · строки 12–216

```
27 Строка реализации — GBuffer.WorldNormal = MaterialParameters.WorldNormal;
28 Строка реализации — GBuffer.WorldTangent = MaterialParameters.WorldTangent;
29 Строка реализации — GBuffer.BaseColor = BaseColor;
30 Строка реализации — GBuffer.Metallic = Metallic;
31 Директива препроцессора — #if SHADING_PATH_MOBILE
32 Строка реализации — GBuffer.Specular = Specular;
33 Директива препроцессора — #else
35 Строка реализации — GBuffer.Specular = Dither8bits(Specular, Dither);
36 Директива препроцессора — #endif
37 Строка реализации — GBuffer.Roughness = Roughness;
38 Строка реализации — GBuffer.Anisotropy = Anisotropy;
39 Строка реализации — GBuffer.ShadingModelID = ShadingModel;
44 Условие в исходнике — if (false)
47 Директива препроцессора — #if MATERIAL_SHADINGMODEL_SUBSURFACE
48 Альтернативная ветвь — else if (ShadingModel == SHADINGMODELID_SUBSURFACE)
50 Строка реализации — GBuffer.CustomData.rgb = EncodeSubsurfaceColor(SubsurfaceColor);
51 Строка реализации — GBuffer.CustomData.a = Opacity;
53 Директива препроцессора — #endif
54 Директива препроцессора — #if MATERIAL_SHADINGMODEL_PREINTEGRATED_SKIN
55 Альтернативная ветвь — else if (ShadingModel == SHADINGMODELID_PREINTEGRATED_SKIN)
57 Строка реализации — GBuffer.CustomData.rgb = EncodeSubsurfaceColor(SubsurfaceColor);
58 Строка реализации — GBuffer.CustomData.a = Opacity;
60 Директива препроцессора — #endif
61 Директива препроцессора — #if MATERIAL_SHADINGMODEL_SUBSURFACE_PROFILE
62 Альтернативная ветвь — else if (ShadingModel == SHADINGMODELID_SUBSURFACE_PROFILE)
65 Директива препроцессора — #if SUBSURFACE_PROFILE_OPACITY_THRESHOLD
66 Условие в исходнике — if (Opacity > SSSS_OPACITY_THRESHOLD_EPS)
67 Директива препроцессора — #endif
69 Строка реализации — GBuffer.CustomData.rgb = EncodeSubsurfaceProfile(SubsurfaceProfile);
70 Строка реализации — GBuffer.CustomData.a = Opacity;
72 Директива препроцессора — #if SHADING_PATH_MOBILE
73 Директива препроцессора — #if MATERIAL_SUBSURFACE_PROFILE_USE_CURVATURE
74 Строка реализации — GBuffer.Curvature = GetMaterialCustomData0(PixelMaterialInputs);
75 Директива препроцессора — #else
76 Строка реализации — GBuffer.Curvature = CalculateCurvature(GBuffer.WorldNormal, MaterialParameters.WorldPosition_CamRelative);
77 Директива препроцессора — #endif
79 Строка реализации — GBuffer.Curvature = clamp(GBuffer.Curvature, 0.001f, 1.0f);
80 Директива препроцессора — #endif
82 Директива препроцессора — #if SUBSURFACE_PROFILE_OPACITY_THRESHOLD
83 Альтернативная ветвь — else
85 Строка реализации — GBuffer.ShadingModelID = SHADINGMODELID_DEFAULT_LIT;
86 Строка реализации — GBuffer.CustomData = 0;
88 Директива препроцессора — #endif
90 Директива препроцессора — #endif
91 Директива препроцессора — #if MATERIAL_SHADINGMODEL_CLEAR_COAT
92 Альтернативная ветвь — else if (ShadingModel == SHADINGMODELID_CLEAR_COAT)
94 Строка реализации — float ClearCoat				= saturate( GetMaterialCustomData0(PixelMaterialInputs) );
95 Строка реализации — float ClearCoatRoughness	= saturate( GetMaterialCustomData1(PixelMaterialInputs) );
96 Строка реализации — GBuffer.CustomData.x = ClearCoat;
97 Строка реализации — GBuffer.CustomData.y = ClearCoatRoughness;
100 Строка реализации — GBuffer.Roughness = clamp(GBuffer.Roughness, 0.0, 254.0 / 255.0);
102 Директива препроцессора — #if CLEAR_COAT_BOTTOM_NORMAL
104 Строка реализации — float2 oct2 = UnitVectorToOctahedron(GBuffer.WorldNormal);
106 Директива препроцессора — #if NUM_MATERIAL_OUTPUTS_CLEARCOATBOTTOMNORMAL > 0
107 Директива препроцессора — #if MATERIAL_TANGENTSPACENORMAL
108 Строка реализации — float3 tempnormal = normalize(TransformTangentVectorToWorld( MaterialParameters.TangentToWorld, ClearCoatBottomNormal0(MaterialParameters) ));
109 Директива препроцессора — #else
110 Строка реализации — float3 tempnormal =  ClearCoatBottomNormal0(MaterialParameters);
111 Директива препроцессора — #endif
113 Строка реализации — float2 oct1 = UnitVectorToOctahedron(tempnormal);
114 Строка реализации — float2 oct3 = ( (oct1 - oct2) *  0.25 ) + (128.0/255.0);
115 Строка реализации — GBuffer.CustomData.a = oct3.x;
116 Строка реализации — GBuffer.CustomData.z = oct3.y;
117 Директива препроцессора — #else
118 Строка реализации — GBuffer.CustomData.a = 128.0/255.0;
119 Строка реализации — GBuffer.CustomData.z = 128.0/255.0;
120 Директива препроцессора — #endif
122 Директива препроцессора — #endif
124 Директива препроцессора — #endif
125 Директива препроцессора — #if MATERIAL_SHADINGMODEL_TWOSIDED_FOLIAGE
126 Альтернативная ветвь — else if (ShadingModel == SHADINGMODELID_TWOSIDED_FOLIAGE)
128 Строка реализации — GBuffer.CustomData.rgb = EncodeSubsurfaceColor(SubsurfaceColor);
129 Строка реализации — GBuffer.CustomData.a = Opacity;
131 Директива препроцессора — #endif
132 Директива препроцессора — #if MATERIAL_SHADINGMODEL_HAIR
133 Альтернативная ветвь — else if (ShadingModel == SHADINGMODELID_HAIR)
135 Строка реализации — GBuffer.CustomData.xy = UnitVectorToOctahedron( MaterialParameters.WorldNormal ) * 0.5 + 0.5;
136 Строка реализации — GBuffer.CustomData.z = saturate( GetMaterialCustomData0(PixelMaterialInputs) );	// Backlit
138 Директива препроцессора — #endif
139 Директива препроцессора — #if MATERIAL_SHADINGMODEL_CLOTH
140 Альтернативная ветвь — else if (ShadingModel == SHADINGMODELID_CLOTH)
142 Строка реализации — GBuffer.CustomData.rgb = EncodeSubsurfaceColor(SubsurfaceColor);
143 Строка реализации — GBuffer.CustomData.a = saturate( GetMaterialCustomData0(PixelMaterialInputs) );	// Cloth
144 Строка реализации — GBuffer.IndirectIrradiance *= 1 - GBuffer.CustomData.a;
146 Директива препроцессора — #endif
147 Директива препроцессора — #if MATERIAL_SHADINGMODEL_EYE
148 Альтернативная ветвь — else if (ShadingModel == SHADINGMODELID_EYE)
150 Строка реализации — const float IrisMask     = saturate(GetMaterialCustomData0(PixelMaterialInputs));
151 Строка реализации — const float IrisDistance = saturate(GetMaterialCustomData1(PixelMaterialInputs));
153 Строка реализации — GBuffer.CustomData.x = EncodeSubsurfaceProfile(SubsurfaceProfile).x;
154 Строка реализации — GBuffer.CustomData.w = 1.0f - IrisMask;	// Opacity
156 Директива препроцессора — #if IRIS_NORMAL
157 Строка реализации — float2 WorldNormalOct = UnitVectorToOctahedron( GBuffer.WorldNormal );
160 Директива препроцессора — #if NUM_MATERIAL_OUTPUTS_GETTANGENTOUTPUT > 0
165 Строка реализации — float3 PlaneNormal = normalize( GetTangentOutput0(MaterialParameters) );
166 Строка реализации — float3 CausticNormal = normalize( lerp( PlaneNormal, -GBuffer.WorldNormal, IrisMask*IrisDistance ) );
167 Строка реализации — float2 CausticNormalOct  = UnitVectorToOctahedron( CausticNormal );
168 Строка реализации — float2 CausticNormalDelta = ( CausticNormalOct - WorldNormalOct ) * 0.5 + (128.0/255.0);
169 Строка реализации — GBuffer.Metallic = CausticNormalDelta.x;
170 Строка реализации — GBuffer.Specular = CausticNormalDelta.y;
171 Директива препроцессора — #else
172 Строка реализации — float3 PlaneNormal = GBuffer.WorldNormal;
173 Строка реализации — GBuffer.Metallic = 128.0/255.0;
174 Строка реализации — GBuffer.Specular = 128.0/255.0;
175 Директива препроцессора — #endif
178 Директива препроцессора — #if NUM_MATERIAL_OUTPUTS_CLEARCOATBOTTOMNORMAL > 0
179 Строка реализации — float3 IrisNormal = normalize( ClearCoatBottomNormal0(MaterialParameters) );
180 Директива препроцессора — #if MATERIAL_TANGENTSPACENORMAL
181 Строка реализации — IrisNormal = normalize( TransformTangentVectorToWorld( MaterialParameters.TangentToWorld, IrisNormal ) );
182 Директива препроцессора — #endif
183 Директива препроцессора — #else
184 Строка реализации — float3 IrisNormal = PlaneNormal;
185 Директива препроцессора — #endif
187 Строка реализации — float2 IrisNormalOct  = UnitVectorToOctahedron( IrisNormal );
188 Строка реализации — float2 IrisNormalDelta = ( IrisNormalOct - WorldNormalOct ) * 0.5 + (128.0/255.0);
189 Строка реализации — GBuffer.CustomData.yz = IrisNormalDelta;
190 Директива препроцессора — #else
191 Строка реализации — GBuffer.Metallic = IrisDistance;
193 Директива препроцессора — #if NUM_MATERIAL_OUTPUTS_GETTANGENTOUTPUT > 0
194 Строка реализации — float3 Tangent = GetTangentOutput0(MaterialParameters);
195 Строка реализации — GBuffer.CustomData.yz = UnitVectorToOctahedron( normalize(Tangent) ) * 0.5 + 0.5;
196 Директива препроцессора — #endif
197 Директива препроцессора — #endif
199 Директива препроцессора — #if SHADING_PATH_MOBILE
200 Директива препроцессора — #if MATERIAL_SHADINGMODEL_EYE_USE_CURVATURE
201 Строка реализации — GBuffer.Curvature = Metallic;
202 Директива препроцессора — #else
203 Строка реализации — GBuffer.Curvature = CalculateCurvature(GBuffer.WorldNormal, MaterialParameters.WorldPosition_CamRelative);
204 Директива препроцессора — #endif
206 Строка реализации — GBuffer.Curvature = clamp(GBuffer.Curvature, 0.001f, 1.0f);
207 Директива препроцессора — #endif
209 Директива препроцессора — #endif
210 Директива препроцессора — #if MATERIAL_SHADINGMODEL_TOON
211 Альтернативная ветвь — else if (ShadingModel == SHADINGMODELID_SUBSTRATE_TOON)
215 Директива препроцессора — #endif
```

<a id="sym-928608"></a>

## SampleDiffuseBxDF

Shaders/Private/ShadingModelsSampling.ush, строка 54 · function

```
FBxDFSample SampleDiffuseBxDF(float3 N,float4 E)
```

AST · строки 54–66

```
56 Объявляет — float2 DiskE = UniformSampleDiskConcentric(E.xy);
57 Объявляет — float3x3 TangentBasis = GetTangentBasis(N);
58 Объявляет — FBxDFSample BxDFSample = (FBxDFSample)0;
59 Объявляет — const float TangentZ = sqrt(1 - length2(DiskE));
61 Записывает в BxDFSample.L значение mul(float3(DiskE, TangentZ), TangentBasis)
62 Записывает в BxDFSample.PDF значение TangentZ * rcp(PI)
63 Записывает в BxDFSample.Weight значение 1.0
64 Записывает в BxDFSample.Term значение SHADING_TERM_DIFFUSE
65 Возвращает BxDFSample
```

<a id="sym-928609"></a>

## SampleDefaultLitBxDF

Shaders/Private/ShadingModelsSampling.ush, строка 68 · function

```
FBxDFSample SampleDefaultLitBxDF(uint TermMask,float3 WorldNormal,float3x3 TangentBasis,float Anisotropy,float Roughness,float3 V,float4 E)
```

AST · строки 68–130

```
70 Обновляет TermMask операцией &= с SHADING_TERM_DIFFUSE | SHADING_TERM_SPECULAR
72 Объявляет — float2 DiskE = UniformSampleDiskConcentric(E.xy);
73 Объявляет — float3 N = WorldNormal;
77 Объявляет — FBxDFSample BxDFSample = (FBxDFSample)0;
78 Если (TermMask == SHADING_TERM_DIFFUSE)
80   Объявляет — float TangentZ = sqrt(1 - length2(DiskE));
82   Записывает в BxDFSample.L значение mul(float3(DiskE, TangentZ), TangentBasis)
83   Записывает в BxDFSample.PDF значение TangentZ * rcp(PI)
84   Записывает в BxDFSample.Weight значение 1.0
85   Записывает в BxDFSample.Term значение SHADING_TERM_DIFFUSE
87 Иначе
87   Если (TermMask == SHADING_TERM_SPECULAR)
89     Объявляет — float2 Alpha = Pow2(Roughness).xx;
91     Если (Anisotropy != 0)
93       Вызывает GetAnisotropicRoughness(Alpha.x, Anisotropy, Alpha.x, Alpha.y)
96     Объявляет — float3 TangentV = mul(TangentBasis, V);
98     Ветка препроцессора — #if 1
101       Объявляет — float4 TangentH = ImportanceSampleVisibleGGX(E.xy, Alpha, TangentV);
102       Ветка препроцессора — #else
104         Объявляет — float4 TangentH = ImportanceSampleGGX(E.xy, Alpha * Alpha);
107     Объявляет — float HPDF = TangentH.w;
109     Объявляет — float3 H = mul(TangentH.xyz, TangentBasis);
111     Объявляет — float VoH = saturate(dot(V, H));
113     Записывает в BxDFSample.L значение 2 * dot(V, H) * H - V
114     Записывает в BxDFSample.PDF значение RayPDFToReflectionRayPDF(VoH, HPDF)
124     Записывает в BxDFSample.Weight значение 1.0
126     Записывает в BxDFSample.Term значение SHADING_TERM_SPECULAR
129 Возвращает BxDFSample
```

<a id="sym-928610"></a>

## SampleDefaultLitBxDF

Shaders/Private/ShadingModelsSampling.ush, строка 133 · function

```
FBxDFSample SampleDefaultLitBxDF(uint TermMask,FGBufferData GBuffer,float3 V,float4 E)
```

AST · строки 133–148

```
135 Объявляет — float3x3 TangentBasis;
137 Если (GBuffer.Anisotropy != 0)
139   Записывает в TangentBasis[0] значение GBuffer.WorldTangent
140   Записывает в TangentBasis[1] значение cross(GBuffer.WorldNormal, GBuffer.WorldTangent)
141   Записывает в TangentBasis[2] значение GBuffer.WorldNormal
143 Иначе
145   Записывает в TangentBasis значение GetTangentBasis(GBuffer.WorldNormal)
147 Возвращает SampleDefaultLitBxDF(TermMask, GBuffer.WorldNormal, TangentBasis, GBuffer.Anisotropy, GBuffer.Roughness, V, E)
```

<a id="sym-928611"></a>

## SampleHairBxDF

Shaders/Private/ShadingModelsSampling.ush, строка 151 · function

```
FBxDFSample SampleHairBxDF(uint TermMask,FGBufferData GBuffer,float3 V,float4 E)
```

Границы Ctags · строки 151–171

```
154 Объявляет — float4 L = UniformSampleSphere(E.xy);
156 Объявляет — FDirectLighting Lighting;
157 Объявляет — const float OpaqueVisibility = 1;
158 Объявляет — const float Area = 0;
159 Объявляет — const float Backlit = 1;
160 Записывает в Lighting.Diffuse значение 1
161 Записывает в Lighting.Transmission значение 0
162 Записывает в Lighting.Specular значение 0
164 Объявляет — FBxDFSample BxDFSample;
165 Записывает в BxDFSample.L значение L.xyz
166 Записывает в BxDFSample.PDF значение L.w
167 Записывает в BxDFSample.Weight значение 1
168 Записывает в BxDFSample.Term значение TermMask
170 Возвращает BxDFSample
```

<a id="sym-928612"></a>

## SampleBxDF

Shaders/Private/ShadingModelsSampling.ush, строка 208 · function

```
FBxDFSample SampleBxDF(const uint TermMask,FGBufferData GBuffer,float3 V,float4 E)
```

AST · строки 208–227

```
210 Выбор ветви — switch( GBuffer.ShadingModelID )
212   Ветка SHADINGMODELID_DEFAULT_LIT
213   Ветка SHADINGMODELID_SINGLELAYERWATER
214   Ветка SHADINGMODELID_SUBSURFACE
215   Ветка SHADINGMODELID_SUBSURFACE_PROFILE
216   Ветка SHADINGMODELID_PREINTEGRATED_SKIN
217   Ветка SHADINGMODELID_CLEAR_COAT
218   Ветка SHADINGMODELID_TWOSIDED_FOLIAGE
219   Ветка SHADINGMODELID_CLOTH
220   Ветка SHADINGMODELID_EYE
221     Возвращает SampleDefaultLitBxDF(TermMask, GBuffer, V, E)
222   Ветка SHADINGMODELID_HAIR
223     Возвращает SampleHairBxDF(TermMask, GBuffer, V, E)
224   Ветка default
225     Возвращает (FBxDFSample)0
```

<a id="sym-928613"></a>

## SupportsSampleBxDF

Shaders/Private/ShadingModelsSampling.ush, строка 229 · function

```
bool SupportsSampleBxDF(uint ShadingModelID)
```

AST · строки 229–247

```
231 Выбор ветви — switch (ShadingModelID)
233   Ветка SHADINGMODELID_DEFAULT_LIT
234   Ветка SHADINGMODELID_SINGLELAYERWATER
235   Ветка SHADINGMODELID_SUBSURFACE
236   Ветка SHADINGMODELID_SUBSURFACE_PROFILE
237   Ветка SHADINGMODELID_PREINTEGRATED_SKIN
238   Ветка SHADINGMODELID_CLEAR_COAT
239   Ветка SHADINGMODELID_TWOSIDED_FOLIAGE
240   Ветка SHADINGMODELID_CLOTH
241   Ветка SHADINGMODELID_EYE
242   Ветка SHADINGMODELID_HAIR
243     Возвращает true
244   Ветка default
245     Возвращает false
```

<a id="sym-928614"></a>

## GetMaterialClippingShadowDepth

Shaders/Private/ShadowDepthPixelShader.usf, строка 75 · prototype

```
GetMaterialClippingShadowDepth(MaterialParameters,PixelMaterialInputs)
```

Комментарий исходника

```
Evaluate the mask for masked materials
```

<a id="sym-928615"></a>

## ScaleBiasClipToPhysicalSmPage

Shaders/Private/ShadowDepthVertexShader.usf, строка 42 · function

```
float4 ScaleBiasClipToPhysicalSmPage(FNaniteView NaniteView,float4 InPositionClip,inout float4 ClipPlanesInOut,FPageInfo PageInfo)
```

AST · строки 42–66

```
44 Объявляет — float2 vUV = InPositionClip.xy * float2(0.5, -0.5) + 0.5 * InPositionClip.w;
45 Объявляет — float2 vPixels = vUV * ( uint(VSM_VIRTUAL_MAX_RESOLUTION_XY) >> NaniteView.TargetMipLevel );
47 Объявляет — float4 PositionClip = InPositionClip;
49 Объявляет — float2 Scale = exp2( -NaniteView.TargetMipLevel );
50 Обновляет PositionClip.xy операцией *= с Scale
51 Обновляет PositionClip.xy операцией += с ( Scale * float2(1,-1) + float2(-1,1) ) * PositionClip.w
56 Объявляет — uint4 PageRect = PassStruct.UncachedPageRectBounds[ NaniteView.TargetLayerIndex * VSM_MAX_MIP_LEVELS + NaniteView.TargetMipLevel ];
58 Объявляет — float2 MinClip = vPixels - ( PageRect.xy + 0 ) * VSM_PAGE_SIZE * PositionClip.w;
59 Объявляет — float2 MaxClip = -vPixels + ( PageRect.zw + 1 ) * VSM_PAGE_SIZE * PositionClip.w;
61 Записывает в ClipPlanesInOut.xy значение MinClip
62 Записывает в ClipPlanesInOut.zw значение MaxClip
65 Возвращает PositionClip
```

<a id="sym-928616"></a>

## TransformShadowVSM

Shaders/Private/ShadowDepthVertexShader.usf, строка 68 · function

```
float4 TransformShadowVSM(inout float4 ClipPlanesInOut,FPageInfo PageInfo,float3 PointTranslatedWorld)
```

AST · строки 68–94

```
71 Объявляет — FNaniteView NaniteView = UnpackNaniteView(PassStruct.PackedNaniteViews[PageInfo.ViewId]);
73 Обновляет PointTranslatedWorld операцией += с DFFastSubtractDemote( NaniteView.PreViewTranslation, ResolvedView.PreViewTranslation )
74 Объявляет — float4 PointClip = mul( float4( PointTranslatedWorld, 1 ), NaniteView.TranslatedWorldToClip );
78 Если (PassStruct.bClampToNearPlane > 0 && PointClip.z > PointClip.w)
80   Записывает в PointClip.z значение 0.999999f
81   Записывает в PointClip.w значение 1.0f
84 Записывает в PointClip значение ScaleBiasClipToPhysicalSmPage(NaniteView, PointClip, ClipPlanesInOut, PageInfo)
86 Ветка препроцессора — #if VF_USE_VSM_CONSTANT_BIAS
88   Объявляет — const float ConstantDepthBias = VertexFactoryGetNonNaniteVirtualShadowMapConstantDepthBias();
89   Записывает в PointClip.z значение clamp(PointClip.z + ConstantDepthBias * NaniteView.ViewToClip[2][2], -PointClip.w, PointClip.w)
93 Возвращает PointClip
```

<a id="sym-928617"></a>

## ComputeDepthBiasDirectionalSpot

Shaders/Private/ShadowDepthVertexShader.usf, строка 97 · function

```
float ComputeDepthBiasDirectionalSpot(float4x4 WorldToShadowMatrix,float3 WorldVertexNormal)
```

AST · строки 97–113

```
99 Объявляет — const float NoL = abs(dot( float3(WorldToShadowMatrix[0].z, WorldToShadowMatrix[1].z, WorldToShadowMatrix[2].z), WorldVertexNormal));
103 Объявляет — const float MaxSlopeDepthBias = PassStruct.ShadowParams.z;
104 Объявляет — const float Slope = clamp(abs(NoL) > 0 ? sqrt(saturate(1 - NoL*NoL)) / NoL : MaxSlopeDepthBias, 0, MaxSlopeDepthBias);
106 Объявляет — const float SlopeDepthBias = PassStruct.ShadowParams.y;
107 Объявляет — const float SlopeBias = SlopeDepthBias * Slope;
109 Объявляет — const float ConstantDepthBias = PassStruct.ShadowParams.x;
110 Объявляет — const float DepthBias = SlopeBias + ConstantDepthBias;
112 Возвращает DepthBias
```

<a id="sym-928618"></a>

## TransformShadowDirectional

Shaders/Private/ShadowDepthVertexShader.usf, строка 116 · function

```
float4 TransformShadowDirectional(float4x4 WorldToClipMatrix,float4x4 WorldToShadowMatrix,float4 WorldPosition,float3 WorldVertexNormal)
```

AST с фрагментами · строки 116–143

```
122 Объявляет — float4 OutPosition = mul(WorldPosition, WorldToClipMatrix);
126 Если (PassStruct.bClampToNearPlane > 0 && OutPosition.z > OutPosition.w)
128   Записывает в OutPosition.z значение 0.999999f
129   Записывает в OutPosition.w значение 1.0f
132 Объявляет — const float DepthBias = ComputeDepthBiasDirectionalSpot(WorldToShadowMatrix, WorldVertexNormal);
135 Объявляет — const float InvMaxSubjectDepth = PassStruct.ShadowParams.w;
136 Ветка препроцессора — #if PLATFORM_NEEDS_PRECISE_SHADOW_DEPTH
137   Фрагмент с неоднозначным синтаксисом — precise
139 Объявляет — float AdjustedDepth = ( 1 - OutPosition.z * InvMaxSubjectDepth ) + DepthBias;
140 Записывает в OutPosition.z значение AdjustedDepth
142 Возвращает OutPosition
```

<a id="sym-928619"></a>

## TransformShadowSpot

Shaders/Private/ShadowDepthVertexShader.usf, строка 146 · function

```
float4 TransformShadowSpot(float4x4 WorldToClipMatrix,float4x4 WorldToShadowMatrix,float4 WorldPosition,float3 WorldVertexNormal,out float OutShadowDepth,out float OutDepthBias)
```

AST · строки 146–158

```
154 Объявляет — float4 OutPosition = mul(WorldPosition, WorldToClipMatrix);
155 Записывает в OutShadowDepth значение OutPosition.z
156 Записывает в OutDepthBias значение ComputeDepthBiasDirectionalSpot(WorldToShadowMatrix, WorldVertexNormal)
157 Возвращает OutPosition
```

<a id="sym-928620"></a>

## UpsampleShadowFactors

Shaders/Private/ShadowFactorsUpsampleCommon.ush, строка 14 · function

```
void UpsampleShadowFactors(float4 SVPos,int4 ScissorRectMinAndSize,float OneOverDownsampleFactor,float ShadowFactorsMinDepth,float ShadowFactorsMaxDepth,Texture2D ShadowFactorsTexture,SamplerState ShadowFactorsSampler,float2 ShadowFactorsUVBilinearMax,out float ShadowFactor,out float SceneDepth,uint EyeIndex)
```

AST · строки 14–91

```
27 Объявляет — float2 BufferUV = SvPositionToBufferUV(SVPos);
30 Объявляет — float2 ShadowFactorsUV = BufferUV - ScissorRectMinAndSize.xy * View.BufferSizeAndInvSize.zw;
31 Ветка препроцессора — #if MOBILE_MULTI_VIEW
32   Записывает в SceneDepth значение CalcSceneDepth(BufferUV, EyeIndex)
33   Ветка препроцессора — #else
34     Записывает в SceneDepth значение CalcSceneDepth(BufferUV)
37 Операция — #define BILATERAL_UPSAMPLE 1
38 Ветка препроцессора — #if BILATERAL_UPSAMPLE && SHADOW_FACTORS_UPSAMPLE_REQUIRED
39   Объявляет — float2 LowResBufferSize = floor(View.BufferSizeAndInvSize.xy * OneOverDownsampleFactor);
40   Объявляет — float2 LowResTexelSize = 1.0f / LowResBufferSize;
45   Объявляет — float2 Corner00UVBase = floor(ShadowFactorsUV * LowResBufferSize) / LowResBufferSize;
48   Объявляет — float2 Corner00UV = Corner00UVBase + 0.5f * View.BufferSizeAndInvSize.zw;
49   Объявляет — float2 BilinearWeights = saturate((ShadowFactorsUV - Corner00UV) * LowResBufferSize);
52   Объявляет — float2 Corner00SampleUV = Corner00UVBase + 0.5f * LowResTexelSize;
54   Объявляет — float2 TextureValues00 = Texture2DSampleLevel(ShadowFactorsTexture, ShadowFactorsSampler, min(Corner00SampleUV, ShadowFactorsUVBilinearMax), 0).xy;
55   Объявляет — float2 TextureValues10 = Texture2DSampleLevel(ShadowFactorsTexture, ShadowFactorsSampler, min(Corner00SampleUV + float2(LowResTexelSize.x, 0), ShadowFactorsUVBilinearMax), 0).xy;
56   Объявляет — float2 TextureValues01 = Texture2DSampleLevel(ShadowFactorsTexture, ShadowFactorsSampler, min(Corner00SampleUV + float2(0, LowResTexelSize.y), ShadowFactorsUVBilinearMax), 0).xy;
57   Объявляет — float2 TextureValues11 = Texture2DSampleLevel(ShadowFactorsTexture, ShadowFactorsSampler, min(Corner00SampleUV + LowResTexelSize, ShadowFactorsUVBilinearMax), 0).xy;
59   Объявляет — float4 CornerWeights = float4( (1 - BilinearWeights.y) * (1 - BilinearWeights.x), (1 - BilinearWeights.y) * BilinearWeights.x, BilinearWeights.y * (1 - BilinearWeights.x), BilinearWeights.y * BilinearWeights.x);
65   Объявляет — float Epsilon = .0001f;
67   Объявляет — float4 ShadowFactors = float4(TextureValues00.x, TextureValues10.x, TextureValues01.x, TextureValues11.x);
68   Объявляет — float4 CornerDepths = abs(float4(TextureValues00.y, TextureValues10.y, TextureValues01.y, TextureValues11.y));
72   Объявляет — float4 CornerDepthsValid = or( and(ShadowFactorsMinDepth.xxxx < CornerDepths, CornerDepths < ShadowFactorsMaxDepth.xxxx), ShadowFactors < 1.0 );
77   Объявляет — float4 DepthWeights = 1.0f / (abs(CornerDepths - SceneDepth.xxxx) + Epsilon);
78   Объявляет — float4 FinalWeights = CornerWeights * CornerDepthsValid * DepthWeights;
79   Объявляет — float TotalWeight = dot(FinalWeights, 1);
81   Объявляет — float InterpolatedResult = 1;
82   Если (TotalWeight != 0)
84     Записывает в InterpolatedResult значение dot(ShadowFactors, FinalWeights) / TotalWeight
87   Записывает в ShadowFactor значение InterpolatedResult
88   Ветка препроцессора — #else
89     Записывает в ShadowFactor значение Texture2DSampleLevel(ShadowFactorsTexture, ShadowFactorsSampler, ShadowFactorsUV, 0).x
```

<a id="sym-928621"></a>

## UpsampleShadowFactors

Shaders/Private/ShadowFactorsUpsampleCommon.ush, строка 93 · function

```
void UpsampleShadowFactors(float4 SVPos,int4 ScissorRectMinAndSize,float OneOverDownsampleFactor,float ShadowFactorsMinDepth,float ShadowFactorsMaxDepth,Texture2D ShadowFactorsTexture,SamplerState ShadowFactorsSampler,float2 ShadowFactorsUVBilinearMax,out float ShadowFactor,out float SceneDepth)
```

Передаёт управление UpsampleShadowFactors с аргументами SVPos, ScissorRectMinAndSize, OneOverDownsampleFactor, ShadowFactorsMinDepth, ShadowFactorsMaxDepth, ShadowFactorsTexture, ShadowFactorsSampler, ShadowFactorsUVBilinearMax, ShadowFactor, SceneDepth, 0. Сам вызов записан как отдельная инструкция.

AST · строки 93–106

```
105 Вызывает UpsampleShadowFactors(SVPos, ScissorRectMinAndSize, OneOverDownsampleFactor, ShadowFactorsMinDepth, ShadowFactorsMaxDepth, ShadowFactorsTexture, ShadowFactorsSampler, ShadowFactorsUVBilinearMax, ShadowFactor, SceneDepth, 0)
```

<a id="sym-928622"></a>

## PCF2x2

Shaders/Private/ShadowFilteringCommon.ush, строка 44 · function

```
float PCF2x2(float2 Fraction,float3 Values0,float3 Values1,float3 Values2)
```

AST · строки 44–59

```
46 Объявляет — float3 Results;
48 Записывает в Results.x значение Values0.x * (1.0f - Fraction.x)
49 Записывает в Results.y значение Values1.x * (1.0f - Fraction.x)
50 Записывает в Results.z значение Values2.x * (1.0f - Fraction.x)
51 Обновляет Results.x операцией += с Values0.y
52 Обновляет Results.y операцией += с Values1.y
53 Обновляет Results.z операцией += с Values2.y
54 Обновляет Results.x операцией += с Values0.z * Fraction.x
55 Обновляет Results.y операцией += с Values1.z * Fraction.x
56 Обновляет Results.z операцией += с Values2.z * Fraction.x
58 Возвращает saturate(0.25f * dot(Results, half3(1.0f - Fraction.y, 1.0f, Fraction.y)))
```

<a id="sym-928623"></a>

## PCF3x3

Shaders/Private/ShadowFilteringCommon.ush, строка 66 · function

```
float PCF3x3(float2 Fraction,float4 Values0,float4 Values1,float4 Values2,float4 Values3)
```

AST · строки 66–88

```
68 Объявляет — float4 Results;
70 Записывает в Results.x значение Values0.x * (1.0f - Fraction.x)
71 Записывает в Results.y значение Values1.x * (1.0f - Fraction.x)
72 Записывает в Results.z значение Values2.x * (1.0f - Fraction.x)
73 Записывает в Results.w значение Values3.x * (1.0f - Fraction.x)
74 Обновляет Results.x операцией += с Values0.y
75 Обновляет Results.y операцией += с Values1.y
76 Обновляет Results.z операцией += с Values2.y
77 Обновляет Results.w операцией += с Values3.y
78 Обновляет Results.x операцией += с Values0.z
79 Обновляет Results.y операцией += с Values1.z
80 Обновляет Results.z операцией += с Values2.z
81 Обновляет Results.w операцией += с Values3.z
82 Обновляет Results.x операцией += с Values0.w * Fraction.x
83 Обновляет Results.y операцией += с Values1.w * Fraction.x
84 Обновляет Results.z операцией += с Values2.w * Fraction.x
85 Обновляет Results.w операцией += с Values3.w * Fraction.x
87 Возвращает saturate(dot(Results, float4(1.0f - Fraction.y, 1.0f, 1.0f, Fraction.y)) * (1.0f / 9.0f))
```

<a id="sym-928624"></a>

## PCF3x3gather

Shaders/Private/ShadowFilteringCommon.ush, строка 97 · function

```
float PCF3x3gather(float2 Fraction,float4 Values0,float4 Values1,float4 Values2,float4 Values3)
```

AST · строки 97–119

```
99 Объявляет — float4 Results;
101 Записывает в Results.x значение Values0.w * (1.0 - Fraction.x)
102 Записывает в Results.y значение Values0.x * (1.0 - Fraction.x)
103 Записывает в Results.z значение Values2.w * (1.0 - Fraction.x)
104 Записывает в Results.w значение Values2.x * (1.0 - Fraction.x)
105 Обновляет Results.x операцией += с Values0.z
106 Обновляет Results.y операцией += с Values0.y
107 Обновляет Results.z операцией += с Values2.z
108 Обновляет Results.w операцией += с Values2.y
109 Обновляет Results.x операцией += с Values1.w
110 Обновляет Results.y операцией += с Values1.x
111 Обновляет Results.z операцией += с Values3.w
112 Обновляет Results.w операцией += с Values3.x
113 Обновляет Results.x операцией += с Values1.z * Fraction.x
114 Обновляет Results.y операцией += с Values1.y * Fraction.x
115 Обновляет Results.z операцией += с Values3.z * Fraction.x
116 Обновляет Results.w операцией += с Values3.y * Fraction.x
118 Возвращает dot( Results, float4( 1.0 - Fraction.y, 1.0, 1.0, Fraction.y) * ( 1.0 / 9.0) )
```

<a id="sym-928625"></a>

## HorizontalPCF5x2

Shaders/Private/ShadowFilteringCommon.ush, строка 122 · function

```
float2 HorizontalPCF5x2(float2 Fraction,float4 Values00,float4 Values20,float4 Values40)
```

AST · строки 122–141

```
124 Объявляет — float Results0;
125 Объявляет — float Results1;
127 Записывает в Results0 значение Values00.w * (1.0 - Fraction.x)
128 Записывает в Results1 значение Values00.x * (1.0 - Fraction.x)
129 Обновляет Results0 операцией += с Values00.z
130 Обновляет Results1 операцией += с Values00.y
131 Обновляет Results0 операцией += с Values20.w
132 Обновляет Results1 операцией += с Values20.x
133 Обновляет Results0 операцией += с Values20.z
134 Обновляет Results1 операцией += с Values20.y
135 Обновляет Results0 операцией += с Values40.w
136 Обновляет Results1 операцией += с Values40.x
137 Обновляет Results0 операцией += с Values40.z * Fraction.x
138 Обновляет Results1 операцией += с Values40.y * Fraction.x
140 Возвращает float2(Results0, Results1)
```

<a id="sym-928626"></a>

## PCF1x1

Shaders/Private/ShadowFilteringCommon.ush, строка 144 · function

```
float PCF1x1(float2 Fraction,float4 Values00)
```

AST · строки 144–149

```
146 Объявляет — float2 HorizontalLerp00 = lerp(Values00.wx, Values00.zy, Fraction.xx);
148 Возвращает lerp(HorizontalLerp00.x, HorizontalLerp00.y, Fraction.y)
```

<a id="sym-928627"></a>

## CalculateShadowVisibilityTransmittanceFactor

Shaders/Private/ShadowFilteringCommon.ush, строка 151 · function

```
float4 CalculateShadowVisibilityTransmittanceFactor(float4 ShadowmapDepth,FPCFSamplerSettings Settings)
```

AST с фрагментами · строки 151–180

```
153 Если (Settings.bSubsurface)
155   Объявляет — float4 OccluderDistance = max(Settings.SceneDepth - ShadowmapDepth, 0);
156   Объявляет — float4 Transmittance = GetSubSurfaceTransmission(OccluderDistance, Settings.DensityMulConstant);
158   Возвращает select(ShadowmapDepth > .99f, 1.0f, Transmittance)
160 Иначе
165   Объявляет — float TransitionScale = Settings.TransitionScale;
169   Объявляет — float ConstantFactor = (Settings.SceneDepth * TransitionScale - 1);
170   Объявляет — float4 ShadowFactor = saturate(ShadowmapDepth * TransitionScale - ConstantFactor);
172   Объявляет — FLATTEN if (Settings.bTreatMaxDepthUnshadowed)
175   Записывает в ShadowFactor значение saturate(ShadowFactor + (ShadowmapDepth > .99f))
178   Возвращает ShadowFactor
```

<a id="sym-928628"></a>

## CalculateShadowVisibilityTransmittanceFactor

Shaders/Private/ShadowFilteringCommon.ush, строка 182 · function

```
float3 CalculateShadowVisibilityTransmittanceFactor(float3 ShadowmapDepth,FPCFSamplerSettings Settings)
```

AST с фрагментами · строки 182–215

```
184 Если (Settings.bSubsurface)
189   Объявляет — float3 Thickness = max(Settings.SceneDepth - ShadowmapDepth, 0);
190   Объявляет — float3 OpticalDepth = Thickness * Settings.DensityMulConstant;
191   Объявляет — float3 Transmittance = saturate(FastExp(-OpticalDepth));
193   Возвращает select(ShadowmapDepth > .99f, 1.0, Transmittance)
195 Иначе
200   Объявляет — float TransitionScale = Settings.TransitionScale;
204   Объявляет — float ConstantFactor = (Settings.SceneDepth * TransitionScale - 1);
205   Объявляет — float3 ShadowFactor = saturate(ShadowmapDepth * TransitionScale - ConstantFactor);
207   Объявляет — FLATTEN if (Settings.bTreatMaxDepthUnshadowed)
210   Записывает в ShadowFactor значение saturate(ShadowFactor + (ShadowmapDepth > .99f))
213   Возвращает ShadowFactor
```

<a id="sym-928629"></a>

## FetchRowOfThree

Shaders/Private/ShadowFilteringCommon.ush, строка 217 · function

```
float3 FetchRowOfThree(float2 Sample00TexelCenter,float VerticalOffset,FPCFSamplerSettings Settings)
```

AST · строки 217–224

```
219 Объявляет — float3 Values;
220 Записывает в Values.x значение Texture2DSampleLevel(Settings.ShadowDepthTexture, Settings.ShadowDepthTextureSampler, (Sample00TexelCenter + float2(0, VerticalOffset)) * Settings.ShadowBufferSize.zw, 0).r
221 Записывает в Values.y значение Texture2DSampleLevel(Settings.ShadowDepthTexture, Settings.ShadowDepthTextureSampler, (Sample00TexelCenter + float2(1, VerticalOffset)) * Settings.ShadowBufferSize.zw, 0).r
222 Записывает в Values.z значение Texture2DSampleLevel(Settings.ShadowDepthTexture, Settings.ShadowDepthTextureSampler, (Sample00TexelCenter + float2(2, VerticalOffset)) * Settings.ShadowBufferSize.zw, 0).r
223 Возвращает CalculateShadowVisibilityTransmittanceFactor(Values, Settings)
```

<a id="sym-928630"></a>

## FetchRowOfFour

Shaders/Private/ShadowFilteringCommon.ush, строка 226 · function

```
float4 FetchRowOfFour(float2 Sample00TexelCenter,float VerticalOffset,FPCFSamplerSettings Settings)
```

AST · строки 226–234

```
228 Объявляет — float4 Values;
229 Записывает в Values.x значение Texture2DSampleLevel(Settings.ShadowDepthTexture, Settings.ShadowDepthTextureSampler, (Sample00TexelCenter + float2(0, VerticalOffset)) * Settings.ShadowBufferSize.zw, 0).r
230 Записывает в Values.y значение Texture2DSampleLevel(Settings.ShadowDepthTexture, Settings.ShadowDepthTextureSampler, (Sample00TexelCenter + float2(1, VerticalOffset)) * Settings.ShadowBufferSize.zw, 0).r
231 Записывает в Values.z значение Texture2DSampleLevel(Settings.ShadowDepthTexture, Settings.ShadowDepthTextureSampler, (Sample00TexelCenter + float2(2, VerticalOffset)) * Settings.ShadowBufferSize.zw, 0).r
232 Записывает в Values.w значение Texture2DSampleLevel(Settings.ShadowDepthTexture, Settings.ShadowDepthTextureSampler, (Sample00TexelCenter + float2(3, VerticalOffset)) * Settings.ShadowBufferSize.zw, 0).r
233 Возвращает CalculateShadowVisibilityTransmittanceFactor(Values, Settings)
```

<a id="sym-928631"></a>

## FetchRowOfThreeAfterFour

Shaders/Private/ShadowFilteringCommon.ush, строка 236 · function

```
float3 FetchRowOfThreeAfterFour(float2 Sample00TexelCenter,float VerticalOffset,FPCFSamplerSettings Settings)
```

AST · строки 236–243

```
238 Объявляет — float3 Values;
239 Записывает в Values.x значение Texture2DSampleLevel(Settings.ShadowDepthTexture, Settings.ShadowDepthTextureSampler, (Sample00TexelCenter + float2(4, VerticalOffset)) * Settings.ShadowBufferSize.zw, 0).r
240 Записывает в Values.y значение Texture2DSampleLevel(Settings.ShadowDepthTexture, Settings.ShadowDepthTextureSampler, (Sample00TexelCenter + float2(5, VerticalOffset)) * Settings.ShadowBufferSize.zw, 0).r
241 Записывает в Values.z значение Texture2DSampleLevel(Settings.ShadowDepthTexture, Settings.ShadowDepthTextureSampler, (Sample00TexelCenter + float2(6, VerticalOffset)) * Settings.ShadowBufferSize.zw, 0).r
242 Возвращает CalculateShadowVisibilityTransmittanceFactor(Values, Settings)
```

<a id="sym-928632"></a>

## Manual3x3PCF

Shaders/Private/ShadowFilteringCommon.ush, строка 245 · function

```
float Manual3x3PCF(float2 ShadowPosition,FPCFSamplerSettings Settings)
```

AST · строки 245–262

```
249 Объявляет — float2 TexelPos = ShadowPosition * Settings.ShadowBufferSize.xy - 0.5f;
250 Объявляет — float2 Fraction = frac(TexelPos);
251 Объявляет — float2 TexelCorner = floor(TexelPos);
255 Объявляет — float2 SamplePos = (TexelCorner + 1.0f) * Settings.ShadowBufferSize.zw;
256 Объявляет — float4 SampleValues0 = CalculateShadowVisibilityTransmittanceFactor(Settings.ShadowDepthTexture.Gather(Settings.ShadowDepthTextureSampler, SamplePos, int2(-1, -1)), Settings);
257 Объявляет — float4 SampleValues1 = CalculateShadowVisibilityTransmittanceFactor(Settings.ShadowDepthTexture.Gather(Settings.ShadowDepthTextureSampler, SamplePos, int2(1, -1)), Settings);
258 Объявляет — float4 SampleValues2 = CalculateShadowVisibilityTransmittanceFactor(Settings.ShadowDepthTexture.Gather(Settings.ShadowDepthTextureSampler, SamplePos, int2(-1, 1)), Settings);
259 Объявляет — float4 SampleValues3 = CalculateShadowVisibilityTransmittanceFactor(Settings.ShadowDepthTexture.Gather(Settings.ShadowDepthTextureSampler, SamplePos, int2(1, 1)), Settings);
260 Возвращает PCF3x3gather(Fraction, SampleValues0, SampleValues1, SampleValues2, SampleValues3)
```

<a id="sym-928633"></a>

## Manual5x5PCF

Shaders/Private/ShadowFilteringCommon.ush, строка 264 · function

```
float Manual5x5PCF(float2 ShadowPosition,FPCFSamplerSettings Settings)
```

AST · строки 264–295

```
267 Объявляет — float2 TexelPos = ShadowPosition * Settings.ShadowBufferSize.xy - 0.5f;
268 Объявляет — float2 Fraction = frac(TexelPos);
271 Объявляет — float2 SamplePos = (floor(TexelPos) + 1.0f) * Settings.ShadowBufferSize.zw;
273 Объявляет — float4 Values00 = CalculateShadowVisibilityTransmittanceFactor(Settings.ShadowDepthTexture.Gather(Settings.ShadowDepthTextureSampler, SamplePos, int2(-2, -2)), Settings);
274 Объявляет — float4 Values20 = CalculateShadowVisibilityTransmittanceFactor(Settings.ShadowDepthTexture.Gather(Settings.ShadowDepthTextureSampler, SamplePos, int2(0, -2)), Settings);
275 Объявляет — float4 Values40 = CalculateShadowVisibilityTransmittanceFactor(Settings.ShadowDepthTexture.Gather(Settings.ShadowDepthTextureSampler, SamplePos, int2(2, -2)), Settings);
277 Объявляет — float2 Row0 = HorizontalPCF5x2(Fraction, Values00, Values20, Values40);
278 Объявляет — float Results = Row0.x * (1.0f - Fraction.y) + Row0.y;
280 Объявляет — float4 Values02 = CalculateShadowVisibilityTransmittanceFactor(Settings.ShadowDepthTexture.Gather(Settings.ShadowDepthTextureSampler, SamplePos, int2(-2, 0)), Settings);
281 Объявляет — float4 Values22 = CalculateShadowVisibilityTransmittanceFactor(Settings.ShadowDepthTexture.Gather(Settings.ShadowDepthTextureSampler, SamplePos, int2(0, 0)), Settings);
282 Объявляет — float4 Values42 = CalculateShadowVisibilityTransmittanceFactor(Settings.ShadowDepthTexture.Gather(Settings.ShadowDepthTextureSampler, SamplePos, int2(2, 0)), Settings);
284 Объявляет — float2 Row1 = HorizontalPCF5x2(Fraction, Values02, Values22, Values42);
285 Обновляет Results операцией += с Row1.x + Row1.y
287 Объявляет — float4 Values04 = CalculateShadowVisibilityTransmittanceFactor(Settings.ShadowDepthTexture.Gather(Settings.ShadowDepthTextureSampler, SamplePos, int2(-2, 2)), Settings);
288 Объявляет — float4 Values24 = CalculateShadowVisibilityTransmittanceFactor(Settings.ShadowDepthTexture.Gather(Settings.ShadowDepthTextureSampler, SamplePos, int2(0, 2)), Settings);
289 Объявляет — float4 Values44 = CalculateShadowVisibilityTransmittanceFactor(Settings.ShadowDepthTexture.Gather(Settings.ShadowDepthTextureSampler, SamplePos, int2(2, 2)), Settings);
291 Объявляет — float2 Row2 = HorizontalPCF5x2(Fraction, Values04, Values24, Values44);
292 Обновляет Results операцией += с Row2.x + Row2.y * Fraction.y
294 Возвращает 0.04f * Results
```

<a id="sym-928634"></a>

## Manual2x2PCF

Shaders/Private/ShadowFilteringCommon.ush, строка 298 · function

```
float Manual2x2PCF(float2 ShadowPosition,FPCFSamplerSettings Settings)
```

AST · строки 298–311

```
300 Объявляет — float2 TexelPos = ShadowPosition * Settings.ShadowBufferSize.xy;
301 Объявляет — float2 Fraction = frac(TexelPos);
302 Объявляет — float2 TexelCenter = floor(TexelPos) + 0.5f;
304 Объявляет — float2 Sample00TexelCenter = TexelCenter - float2(1, 1);
306 Объявляет — float3 SamplesValues0 = FetchRowOfThree(Sample00TexelCenter, 0, Settings);
307 Объявляет — float3 SamplesValues1 = FetchRowOfThree(Sample00TexelCenter, 1, Settings);
308 Объявляет — float3 SamplesValues2 = FetchRowOfThree(Sample00TexelCenter, 2, Settings);
310 Возвращает PCF2x2(Fraction, SamplesValues0, SamplesValues1, SamplesValues2)
```

<a id="sym-928635"></a>

## Manuax2PCF

Shaders/Private/ShadowFilteringCommon.ush, строка 314 · function

```
float Manuax2PCF(float2 ShadowPosition,FPCFSamplerSettings Settings)
```

AST · строки 314–327

```
316 Объявляет — float2 TexelPos = ShadowPosition * Settings.ShadowBufferSize.xy;
317 Объявляет — float2 Fraction = frac(TexelPos);
318 Объявляет — float2 TexelCenter = floor(TexelPos) + 0.5f;
320 Объявляет — float2 Sample00TexelCenter = TexelCenter - float2(1, 1);
322 Объявляет — float3 SamplesValues0 = FetchRowOfThree(Sample00TexelCenter, 0, Settings);
323 Объявляет — float3 SamplesValues1 = FetchRowOfThree(Sample00TexelCenter, 1, Settings);
324 Объявляет — float3 SamplesValues2 = FetchRowOfThree(Sample00TexelCenter, 2, Settings);
326 Возвращает PCF2x2(Fraction, SamplesValues0, SamplesValues1, SamplesValues2)
```

<a id="sym-928636"></a>

## ManualNoFiltering

Shaders/Private/ShadowFilteringCommon.ush, строка 329 · function

```
float ManualNoFiltering(float2 ShadowPosition,FPCFSamplerSettings Settings)
```

AST · строки 329–333

```
332 Возвращает CalculateShadowVisibilityTransmittanceFactor(Texture2DSampleLevel(Settings.ShadowDepthTexture, Settings.ShadowDepthTextureSampler, ShadowPosition, 0).rrr, Settings).r
```

<a id="sym-928637"></a>

## Manual1x1PCF

Shaders/Private/ShadowFilteringCommon.ush, строка 335 · function

```
float Manual1x1PCF(float2 ShadowPosition,FPCFSamplerSettings Settings)
```

AST · строки 335–350

```
337 Объявляет — float2 TexelPos = ShadowPosition * Settings.ShadowBufferSize.xy - 0.5f;
338 Объявляет — float2 Fraction = frac(TexelPos);
341 Объявляет — float4 Samples;
345 Объявляет — float2 QuadCenter = floor(TexelPos) + 1.0f;
346 Записывает в Samples значение Settings.ShadowDepthTexture.Gather(Settings.ShadowDepthTextureSampler, QuadCenter * Settings.ShadowBufferSize.zw)
348 Объявляет — float4 Values00 = CalculateShadowVisibilityTransmittanceFactor(Samples, Settings);
349 Возвращает PCF1x1(Fraction, Values00)
```

<a id="sym-928638"></a>

## ManualPCF

Shaders/Private/ShadowFilteringCommon.ush, строка 353 · function

```
float ManualPCF(float2 ShadowPosition,FPCFSamplerSettings Settings)
```

AST · строки 353–365

```
355 Ветка препроцессора — #if SHADOW_QUALITY == 1
356   Возвращает ManualNoFiltering(ShadowPosition, Settings)
357   Ветка препроцессора — #elif SHADOW_QUALITY == 2
359     Возвращает Manual1x1PCF(ShadowPosition, Settings)
360     Ветка препроцессора — #elif SHADOW_QUALITY == 3
361       Возвращает Manual3x3PCF(ShadowPosition, Settings)
362       Ветка препроцессора — #else
363         Возвращает Manual5x5PCF(ShadowPosition, Settings)
```

<a id="sym-928639"></a>

## GenerateScale2x2Matrix

Shaders/Private/ShadowPercentageCloserFiltering.ush, строка 94 · function

```
float2x2 GenerateScale2x2Matrix(float2 MajorAxis,float MajorMinusMinorScale,float MinorScale)
```

Возвращает результат float2x2 с аргументами  MinorScale + MajorMinusMinorScale * MajorAxis.x * MajorAxis.x, MajorMinusMinorScale * MajorAxis.y * MajorAxis.x, MajorMinusMinorScale * MajorAxis.x * MajorAxis.y, MinorScale + MajorMinusMinorScale * MajorAxis.y * MajorAxis.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–99

```
96 Возвращает float2x2( MinorScale + MajorMinusMinorScale * MajorAxis.x * MajorAxis.x, MajorMinusMinorScale * MajorAxis.y * MajorAxis.x, MajorMinusMinorScale * MajorAxis.x * MajorAxis.y, MinorScale + MajorMinusMinorScale * MajorAxis.y * MajorAxis.y)
```

<a id="sym-928640"></a>

## GenerateDirectionalScale2x2Matrix

Shaders/Private/ShadowPercentageCloserFiltering.ush, строка 101 · function

```
float2x2 GenerateDirectionalScale2x2Matrix(float2 Direction,float ScaleMinusOne)
```

Возвращает результат float2x2 с аргументами  1 + ScaleMinusOne * Direction.x * Direction.x, ScaleMinusOne * Direction.y * Direction.x, ScaleMinusOne * Direction.x * Direction.y, 1 + ScaleMinusOne * Direction.y * Direction.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–106

```
103 Возвращает float2x2( 1 + ScaleMinusOne * Direction.x * Direction.x, ScaleMinusOne * Direction.y * Direction.x, ScaleMinusOne * Direction.x * Direction.y, 1 + ScaleMinusOne * Direction.y * Direction.y)
```

<a id="sym-928641"></a>

## PCSSDebugUVDir

Shaders/Private/ShadowPercentageCloserFiltering.ush, строка 111 · function

```
float PCSSDebugUVDir(float2 v)
```

AST · строки 111–114

```
113 Возвращает frac(atan2(v.x, v.y) / (PI)+0.25)
```

<a id="sym-928642"></a>

## DirectionalPCSS

Shaders/Private/ShadowPercentageCloserFiltering.ush, строка 122 · function

```
float DirectionalPCSS(FPCSSSamplerSettings Settings,float2 ShadowPosition,float3 ShadowPositionDDX,float3 ShadowPositionDDY)
```

AST · строки 122–466

```
124 Объявляет — float3 DepthBiasPlaneNormal = cross(ShadowPositionDDX, ShadowPositionDDY);
125 Ветка препроцессора — #if PCSS_MAX_DEPTH_BIAS
126   Объявляет — float DepthBiasFactor = 1 / max(abs(DepthBiasPlaneNormal.z), length(DepthBiasPlaneNormal) * 0.0872665);
127   Ветка препроцессора — #else
128     Объявляет — float DepthBiasFactor = 1 / abs(DepthBiasPlaneNormal.z);
130 Объявляет — float2 DepthBiasDotFactors = DepthBiasPlaneNormal.xy * DepthBiasFactor;
132 Объявляет — float2 ShadowTexelSizeX = Settings.ShadowBufferSize.zw / Settings.ShadowTileOffsetAndSize.zw;
133 Объявляет — const float MinFilterSize = max(ShadowTexelSizeX.x, ShadowTexelSizeX.y);
134 Объявляет — float PCSSMinFilterSize = MinFilterSize;
135 Объявляет — float PCFMinFilterSize = MinFilterSize;
138 Объявляет — float3 NormalizedDepthBiasPlaneNormal = normalize(DepthBiasPlaneNormal);
139 Объявляет — float DotNormal = NormalizedDepthBiasPlaneNormal.z;
141 Объявляет — uint2 SobolRandom = SobolIndex(SobolPixel(Settings.SvPosition.xy), View.StateFrameIndexMod8);
142 Объявляет — float RandomFilterScale = 0.75;
143 Объявляет — float2x2 PerPixelRotationMatrix = float2x2(1, 0, 0, 1);
145 Ветка препроцессора — #if PCSS_ANTI_ALIASING_METHOD == 1 || PCSS_ANTI_ALIASING_METHOD == 2 // Dilate occluder search.
146   Обновляет PCSSMinFilterSize операцией *= с 3
149 Ветка препроцессора — #if SPOT_LIGHT_PCSS
150   Объявляет — float SearchRadius = Settings.ProjectedSourceRadius;
151   Ветка препроцессора — #else
152     Объявляет — float SearchRadius = Settings.SceneDepth * Settings.TanLightSourceAngle;
154 Записывает в SearchRadius значение clamp(PCSSMinFilterSize, Settings.MaxKernelSize, SearchRadius)
156 Ветка препроцессора — #if PCSS_ANTI_ALIASING_METHOD == 6 // Experience 6: anysotropy.
157   Объявляет — float2 ShadowPositionDx = ddx(ShadowPosition);
158   Объявляет — float2 ShadowPositionDy = ddy(ShadowPosition);
159   Объявляет — float2 ShadowAnisotropicVector = ShadowPositionDx + ShadowPositionDy;
160   Объявляет — float2 ShadowPositionDelta = sqrt(float2( ShadowPositionDx.x * ShadowPositionDx.x + ShadowPositionDy.x * ShadowPositionDy.x, ShadowPositionDx.y * ShadowPositionDx.y + ShadowPositionDy.y * ShadowPositionDy.y));
164   Объявляет — float MajorAnisotropy = max(ShadowPositionDelta.x, ShadowPositionDelta.y);
165   Объявляет — float MinorAnisotropy = min(ShadowPositionDelta.x, ShadowPositionDelta.y);
167   Объявляет — float MinorAnisotropyFactor = clamp(MinorAnisotropy / SearchRadius, 1, 7);
168   Объявляет — float MajorAnisotropyFactor = clamp(MajorAnisotropy / SearchRadius, 1, 7);
180   Объявляет — float2 ShadowAnisotropicDir = normalize(ShadowAnisotropicVector);
181   Объявляет — float2x2 AnysotropticProjectionMatrix = GenerateScale2x2Matrix( ShadowAnisotropicDir, MajorAnisotropyFactor - MinorAnisotropyFactor, MinorAnisotropyFactor);
184   Записывает в PerPixelRotationMatrix значение AnysotropticProjectionMatrix
188 Объявляет — float DepthSum = 0;
189 Объявляет — float DepthSquaredSum = 0;
190 Объявляет — float SumWeight = 0;
191 Объявляет — float DiscardedSampleCount = 0;
192 Объявляет — float2 UVOffsetSum = float2(0, 0);
193 Объявляет — float2 UVOffsetSquareSum = float2(0, 0);
194 Объявляет — float UVCrossSum = 0;
195 Цикл — for (int i = 0; i < PCSS_SEARCH_SAMPLES; i++)
197   Объявляет — float2 E = SobolIndex(SobolRandom ^ uint2(0x4B05, 0xB0CD), i << 3, PCSS_SEARCH_BITS + 3) / float(0x10000);
198   Объявляет — float2 PCSSSample = UniformSampleDiskConcentricApprox(E);
199   Объявляет — float2 SampleUVOffset = PCSSSample * SearchRadius;
200   Объявляет — float2 SampleUV = ShadowPosition + SampleUVOffset * Settings.ShadowTileOffsetAndSize.zw;
202   Объявляет — float ShadowDepth = Texture2DSampleLevel(Settings.ShadowDepthTexture, Settings.ShadowDepthTextureSampler, SampleUV, 0).r;
203   Объявляет — float ShadowDepthCompare = Settings.SceneDepth - ShadowDepth;
205   Объявляет — float SampleDepthBias = max(dot(DepthBiasDotFactors, SampleUVOffset), 0);
208   Если (ShadowDepthCompare > SampleDepthBias)
210     Обновляет DepthSum операцией += с ShadowDepth
211     Обновляет DepthSquaredSum операцией += с ShadowDepth * ShadowDepth
212     Обновляет SumWeight операцией += с 1
213     Объявляет — float2 UV = PCSSSample;
214     Обновляет UVOffsetSum операцией += с UV
215     Обновляет UVOffsetSquareSum операцией += с UV * UV
216     Обновляет UVCrossSum операцией += с UV.x * UV.y
218   Иначе
218     Если (ShadowDepthCompare > 0)
220       Обновляет DiscardedSampleCount операцией += с 1
224 Ветка препроцессора — #if PCSS_SHARE_PER_PIXEL_QUAD // Pixel quad share setup.
225   Объявляет — const float MaxTexelShare = 1;
226   Объявляет — float2 MaxDerivative = max(abs(ddx(ShadowPosition)), abs(ddy(ShadowPosition)));
227   Объявляет — float DoPerQuad = 0.8 * max(1 - max(MaxDerivative.x, MaxDerivative.y) / (MinFilterSize * MaxTexelShare), 0);
228   Ветка препроцессора — #else
229     Объявляет — float DoPerQuad = 0;
232 Ветка препроцессора — #if PCSS_SHARE_PER_PIXEL_QUAD >= 1 // Share occluder search computation per quad.
233   Записывает в DepthSum значение lerp(DepthSum, 4 * PQMPAverage(Settings.PQMPContext, DepthSum), DoPerQuad)
234   Записывает в DepthSquaredSum значение lerp(DepthSquaredSum, 4 * PQMPAverage(Settings.PQMPContext, DepthSquaredSum), DoPerQuad)
235   Записывает в SumWeight значение lerp(SumWeight, 4 * PQMPAverage(Settings.PQMPContext, SumWeight), DoPerQuad)
236   Записывает в UVOffsetSum значение lerp(UVOffsetSum, 4 * PQMPAverage(Settings.PQMPContext, UVOffsetSum), DoPerQuad)
237   Записывает в UVOffsetSquareSum значение lerp(UVOffsetSquareSum, 4 * PQMPAverage(Settings.PQMPContext, UVOffsetSquareSum), DoPerQuad)
238   Записывает в UVCrossSum значение lerp(UVCrossSum, 4 * PQMPAverage(Settings.PQMPContext, UVCrossSum), DoPerQuad)
241 Если (SumWeight == 0)
244   Возвращает PCSS_DEBUG_EARLY_RETURN ? 0.8 : 1
246 Иначе
246   Если (SumWeight >= lerp(PCSS_SEARCH_SAMPLES, 4 * PCSS_SEARCH_SAMPLES - 0.5, DoPerQuad))
249     Возвращает PCSS_DEBUG_EARLY_RETURN ? 0.2 : 0
252 Объявляет — float NormalizeFactor = (1 / SumWeight);
253 Объявляет — float2 OccluderUVGradient = UVOffsetSum * NormalizeFactor;
254 Объявляет — float2x2 PCFUVMatrix = PerPixelRotationMatrix;
256 Ветка препроцессора — #if 0 // Signal analysis:
258   Если (Settings.DebugScreenUV.x > 0.7 && 1)
258     Возвращает PCSSDebugUVDir(OccluderUVGradient)
261   Если (Settings.DebugScreenUV.x > 0.5 && 0)
261     Возвращает length(OccluderUVGradient)
264   Если (Settings.DebugScreenUV.x > 0.5 && 0)
264     Возвращает SumWeight / 3
267 Объявляет — float DepthAvg = DepthSum * NormalizeFactor;
268 Объявляет — float DepthVariance = NormalizeFactor * DepthSquaredSum - DepthAvg * DepthAvg;
269 Объявляет — float DepthStandardDeviation = sqrt(DepthVariance);
270 Объявляет — float AverageOccluderDistance = Settings.SceneDepth - DepthAvg;
271 Ветка препроцессора — #if SPOT_LIGHT_PCSS
272   Объявляет — float Penumbra = Settings.ProjectedSourceRadius * AverageOccluderDistance / DepthAvg;
273   Ветка препроцессора — #else
274     Объявляет — float Penumbra = Settings.TanLightSourceAngle * AverageOccluderDistance;
276 Записывает в Penumbra значение min(Penumbra, Settings.MaxKernelSize)
278 Объявляет — float RawFilterRadius = RandomFilterScale * Penumbra;
279 Объявляет — float FilterRadius = max(PCFMinFilterSize, RawFilterRadius);
280 Объявляет — float TanDirectionalLightAngle = FilterRadius / (RandomFilterScale * AverageOccluderDistance);
282 Ветка препроцессора — #if PCSS_ANTI_ALIASING_METHOD == 1 // Experiement 4: do elliptical PCF kernel according to the occluder UV gradient.
284   Объявляет — float ElepticalFading = PCFMinFilterSize / FilterRadius;
285   Объявляет — float ElepticalFactor = length(OccluderUVGradient) * SumWeight * ElepticalFading;
286   Объявляет — float2 GrandAxisDir = normalize(float2(OccluderUVGradient.y, -OccluderUVGradient.x));
287   Объявляет — float2x2 ElepticalProjectionMatrix = GenerateDirectionalScale2x2Matrix(GrandAxisDir, ElepticalFactor);
289   Записывает в PCFUVMatrix значение mul(ElepticalProjectionMatrix, PCFUVMatrix)
291   Ветка препроцессора — #elif PCSS_ANTI_ALIASING_METHOD == 2
294     Объявляет — const float EigenThreshold = 1.3;
297     Объявляет — const float MinimumCovaranceOccluders = 2;
307     Объявляет — float CovarianceMatrixNonDiagonal = SumWeight * UVCrossSum - OccluderUVGradient.x * OccluderUVGradient.y;
308     Объявляет — float2 CovarianceMatrixDiagonal = float2( SumWeight * UVOffsetSquareSum.x - OccluderUVGradient.x * OccluderUVGradient.x, SumWeight * UVOffsetSquareSum.y - OccluderUVGradient.y * OccluderUVGradient.y);
313     Объявляет — float CovarianceMatrixTrace = CovarianceMatrixDiagonal.x + CovarianceMatrixDiagonal.y;
314     Объявляет — float T = sqrt(CovarianceMatrixTrace * CovarianceMatrixTrace - 4 * (CovarianceMatrixDiagonal.x * CovarianceMatrixDiagonal.y - CovarianceMatrixNonDiagonal * CovarianceMatrixNonDiagonal));
316     Объявляет — float2 EigenValues = 0.5 * (CovarianceMatrixTrace + float2(T, -T));
319     Объявляет — float MaxEigenValue = max(EigenValues.x, EigenValues.y);
320     Объявляет — float MinEigenValue = min(EigenValues.x, EigenValues.y);
322     Объявляет — float2 LongestEigenVector = normalize(float2(MaxEigenValue - CovarianceMatrixDiagonal.y, CovarianceMatrixNonDiagonal));
323     Объявляет — float LongestEigenVectorFactor = sqrt(MaxEigenValue / MinEigenValue) - EigenThreshold;
324     Объявляет — float CovarianceBasedEllipticalFactor = 8 * LongestEigenVectorFactor;
327     Объявляет — float CovarianceFade = saturate((SumWeight >= MinimumCovaranceOccluders ? 1 : 0) * LongestEigenVectorFactor);
330     Обновляет CovarianceFade операцией *= с saturate(1 - 5 * (length(OccluderUVGradient) - 0.5))
333     Объявляет — float2 AverageBasedMajorAxis = normalize(float2(OccluderUVGradient.y, -OccluderUVGradient.x));
334     Объявляет — float AverageBasedEllipticalFactor = length(OccluderUVGradient) * SumWeight;
337     Объявляет — float EllipticalFade = PCFMinFilterSize / FilterRadius;
340     Объявляет — float2 EllipseMajorAxis = normalize(lerp(AverageBasedMajorAxis, LongestEigenVector, CovarianceFade));
341     Объявляет — float MaxEllipticalFactor = 6 - 3 * CovarianceFade;
342     Объявляет — float EllipticalFactor = min(lerp(AverageBasedEllipticalFactor, CovarianceBasedEllipticalFactor, CovarianceFade), MaxEllipticalFactor) * EllipticalFade;
349     Объявляет — float2x2 ElepticalProjectionMatrix = GenerateDirectionalScale2x2Matrix(EllipseMajorAxis, EllipticalFactor);
352     Записывает в PCFUVMatrix значение mul(ElepticalProjectionMatrix, PCFUVMatrix)
354     Ветка препроцессора — #if 0 // Final major axis analysis.
355       Если (Settings.DebugScreenUV.x > 0.5)
355         Возвращает PCSSDebugUVDir(EllipseMajorAxis)
357       Ветка препроцессора — #elif 0 // Final elliptical factor
358         Если (Settings.DebugScreenUV.x > 0.5)
358           Возвращает EllipticalFactor * 0.1
360         Ветка препроцессора — #elif 0 // Covarance fade factor
361           Если (Settings.DebugScreenUV.x > 0.5)
361             Возвращает CovarianceFade
363           Ветка препроцессора — #elif 0 // Not enough occluder samples.
364             Если (Settings.DebugScreenUV.x > 0.5)
364               Возвращает SumWeight < 3 ? 1 : 0
366             Ветка препроцессора — #elif 0
367               Если (Settings.DebugScreenUV.x > 0.5)
367                 Возвращает ShadowCornerMultiplier
369               Ветка препроцессора — #elif 0 // Egein vector
370                 Если (Settings.DebugScreenUV.x > 0.5)
370                   Возвращает sqrt(MaxEigenValue / MinEigenValue) - 1
372                 Ветка препроцессора — #elif 0
373                   Если (Settings.DebugScreenUV.x > 0.5)
373                     Возвращает (length(OccluderUVGradient) - 0.7) * 5
375                   Ветка препроцессора — #elif 0 // Signal analysis.
376                     Если (Settings.DebugScreenUV.x > 0.7 && 1)
376                       Возвращает EllipticalFade
377                     Если (Settings.DebugScreenUV.x > 0.5 && 1)
377                       Возвращает EllipticalFactor
378                     Если (Settings.DebugScreenUV.x > 0.3 && 1)
378                       Возвращает CovarianceFade
380                     Ветка препроцессора — #elif 0 // Major axis transition analysis.
381                       Если (Settings.DebugScreenUV.x > 0.7)
381                         Возвращает PCSSDebugUVDir(AverageBasedMajorAxis)
382                       Если (Settings.DebugScreenUV.x > 0.5)
382                         Возвращает PCSSDebugUVDir(LongestEigenVector)
383                       Если (Settings.DebugScreenUV.x > 0.3)
383                         Возвращает CovarianceFade
388 Ветка препроцессора — #if PCSS_PCF_EXPERIMENT == 1 // -> Shadow occlusion sum.
390   Объявляет — const float NormalizedSampleArea = 1 / float(PCSS_SAMPLES);
393   Объявляет — float ShadowOcclusionSum = 0;
394   Цикл — for (int j = 0; j < PCSS_SAMPLES; j++)
396     Объявляет — float2 E = SobolIndex(SobolRandom, j << 3, PCSS_SAMPLE_BITS + 3) / float(0x10000);
397     Объявляет — float2 PCFSample = UniformSampleDiskConcentricApprox(E);
399     Объявляет — float OriginalUVLength = length(PCFSample);
400     Объявляет — float2 SampleUVOffset = mul(PCFUVMatrix, PCFSample) * FilterRadius;
401     Объявляет — float2 SampleUV = ShadowPosition + SampleUVOffset * Settings.ShadowTileOffsetAndSize.zw;
402     Объявляет — float SampleDepth = Texture2DSampleLevel(Settings.ShadowDepthTexture, Settings.ShadowDepthTextureSampler, SampleUV, 0).r;
403     Объявляет — float ShadowDepthCompare = Settings.SceneDepth - SampleDepth;
405     Объявляет — float SampleDepthBias = length(SampleUVOffset) / TanLightSourceAngle;
408     Если (ShadowDepthCompare > SampleDepthBias)
410       Объявляет — float SampleSizeMultiplier = AverageOccluderDistance / min(ShadowDepthCompare, AverageOccluderDistance);
411       Обновляет ShadowOcclusionSum операцией += с NormalizedSampleArea * SampleSizeMultiplier * SampleSizeMultiplier
414   Записывает в ShadowOcclusionSum значение lerp(ShadowOcclusionSum, PQMPAverage(Settings.PQMPContext, ShadowOcclusionSum), DoPerQuad * 0.5)
415   Объявляет — float Visibility = max(1.0 - ShadowOcclusionSum, 0.0);
417   Ветка препроцессора — #else
419     Объявляет — float VisibleLightAccumulation = 0;
420     Цикл — for (int j = 0; j < PCSS_SAMPLES; j++)
422       Объявляет — float2 E = SobolIndex(SobolRandom, j << 3, PCSS_SAMPLE_BITS + 3) / float(0x10000);
423       Объявляет — float2 PCFSample = UniformSampleDiskConcentricApprox(E);
424       Объявляет — float2 SampleUVOffset = mul(PCFUVMatrix, PCFSample) * FilterRadius;
425       Объявляет — float2 SampleUV = ShadowPosition + SampleUVOffset * Settings.ShadowTileOffsetAndSize.zw;
426       Объявляет — float SampleDepth = Texture2DSampleLevel(Settings.ShadowDepthTexture, Settings.ShadowDepthTextureSampler, SampleUV, 0).r;
428       Объявляет — float SampleDepthBias = max(dot(DepthBiasDotFactors, SampleUVOffset), 0);
430       Обновляет VisibleLightAccumulation операцией += с saturate((SampleDepth - Settings.SceneDepth + SampleDepthBias) * Settings.TransitionScale + 1)
433     Объявляет — float Visibility = VisibleLightAccumulation / float(PCSS_SAMPLES);
437 Ветка препроцессора — #if PCSS_ENABLE_POST_PCF_SHARPENING // Sharpen the PCF result.
440   Объявляет — const float AverageSampleDistance = sqrt(1 / (float(PCSS_SAMPLES) * PI));
443   Объявляет — const float MaxSharpnessFactor = 4;
446   Объявляет — float SharpenessFading = saturate(1.5 * (length(OccluderUVGradient) - AverageSampleDistance));
449   Объявляет — float FinalSharpenessFactor = lerp(1, clamp(PCFMinFilterSize / RawFilterRadius, 1, MaxSharpnessFactor), SharpenessFading);
452   Записывает в Visibility значение saturate(FinalSharpenessFactor * (Visibility - 0.5) + 0.5)
454   Ветка препроцессора — #if 0
455     Если (Settings.DebugScreenUV.x > 0.8)
455       Возвращает SharpeningFade
456     Если (Settings.DebugScreenUV.x > 0.5)
456       Возвращает (SharpeningFactor - 1) * 0.25
461 Ветка препроцессора — #if PCSS_SHARE_PER_PIXEL_QUAD >= 2 // Share PCF computation.
462   Записывает в Visibility значение lerp(Visibility, PQMPAverage(Settings.PQMPContext, Visibility), DoPerQuad * 0.5)
465 Возвращает Visibility
```

<a id="sym-928643"></a>

## CubePCF3x3Quarter

Shaders/Private/ShadowProjectionCommon.ush, строка 33 · function

```
float CubePCF3x3Quarter(float3 NormalizedLightVector,float3 SideVector,float3 UpVector,float CompareDistance,float Bias=0)
```

AST · строки 33–62

```
35 Объявляет — float3 Sample00Coordinate = NormalizedLightVector + SideVector * 0.5f + UpVector * 0.5f;
36 Объявляет — float3 Sample01Coordinate = NormalizedLightVector + SideVector * 0.5f + UpVector * 1.5f;
37 Объявляет — float3 Sample02Coordinate = NormalizedLightVector + SideVector * 0.5f + UpVector * 2.5f;
38 Объявляет — float3 Sample10Coordinate = NormalizedLightVector + SideVector * 1.5f + UpVector * 0.5f;
39 Объявляет — float3 Sample11Coordinate = NormalizedLightVector + SideVector * 1.5f + UpVector * 1.5f;
40 Объявляет — float3 Sample12Coordinate = NormalizedLightVector + SideVector * 1.5f + UpVector * 2.5f;
41 Объявляет — float3 Sample20Coordinate = NormalizedLightVector + SideVector * 2.5f + UpVector * 0.5f;
42 Объявляет — float3 Sample21Coordinate = NormalizedLightVector + SideVector * 2.5f + UpVector * 1.5f;
43 Объявляет — float3 Sample22Coordinate = NormalizedLightVector + SideVector * 2.5f + UpVector * 2.5f;
46 Объявляет — float3 ShadowResults0;
47 Записывает в ShadowResults0.x значение ShadowDepthCubeTexture.SampleCmpLevelZero(ShadowDepthCubeTextureSampler, Sample00Coordinate, CompareDistance + Bias * length(float2(0.5f, 0.5f)))
48 Записывает в ShadowResults0.y значение ShadowDepthCubeTexture.SampleCmpLevelZero(ShadowDepthCubeTextureSampler, Sample01Coordinate, CompareDistance + Bias * length(float2(0.5f, 1.5f)))
49 Записывает в ShadowResults0.z значение ShadowDepthCubeTexture.SampleCmpLevelZero(ShadowDepthCubeTextureSampler, Sample02Coordinate, CompareDistance + Bias * length(float2(0.5f, 2.5f)))
51 Объявляет — float3 ShadowResults1;
52 Записывает в ShadowResults1.x значение ShadowDepthCubeTexture.SampleCmpLevelZero(ShadowDepthCubeTextureSampler, Sample10Coordinate, CompareDistance + Bias * length(float2(1.5f, 0.5f)))
53 Записывает в ShadowResults1.y значение ShadowDepthCubeTexture.SampleCmpLevelZero(ShadowDepthCubeTextureSampler, Sample11Coordinate, CompareDistance + Bias * length(float2(1.5f, 1.5f)))
54 Записывает в ShadowResults1.z значение ShadowDepthCubeTexture.SampleCmpLevelZero(ShadowDepthCubeTextureSampler, Sample12Coordinate, CompareDistance + Bias * length(float2(1.5f, 2.5f)))
56 Объявляет — float3 ShadowResults2;
57 Записывает в ShadowResults2.x значение ShadowDepthCubeTexture.SampleCmpLevelZero(ShadowDepthCubeTextureSampler, Sample20Coordinate, CompareDistance + Bias * length(float2(2.5f, 0.5f)))
58 Записывает в ShadowResults2.y значение ShadowDepthCubeTexture.SampleCmpLevelZero(ShadowDepthCubeTextureSampler, Sample21Coordinate, CompareDistance + Bias * length(float2(2.5f, 1.5f)))
59 Записывает в ShadowResults2.z значение ShadowDepthCubeTexture.SampleCmpLevelZero(ShadowDepthCubeTextureSampler, Sample22Coordinate, CompareDistance + Bias * length(float2(2.5f, 2.5f)))
61 Возвращает dot(ShadowResults0 + ShadowResults1 + ShadowResults2, .1111111f)
```

<a id="sym-928644"></a>

## CalcCubemapVectorAndFaceIndex

Shaders/Private/ShadowProjectionCommon.ush, строка 122 · function

```
void CalcCubemapVectorAndFaceIndex(float3 NormalizedLightVector,float ShadowFilterRadius,out float3 SideVector,out float3 UpVector,out int CubeFaceIndex)
```

AST · строки 122–148

```
124 Записывает в SideVector значение normalize(cross(NormalizedLightVector, float3(0, 0, 1)))
125 Записывает в UpVector значение cross(SideVector, NormalizedLightVector)
127 Обновляет SideVector операцией *= с InvShadowmapResolution * ShadowFilterRadius
128 Обновляет UpVector операцией *= с InvShadowmapResolution * ShadowFilterRadius
133 Объявляет — float3 AbsLightVector = abs(NormalizedLightVector);
134 Объявляет — float MaxCoordinate = max(AbsLightVector.x, max(AbsLightVector.y, AbsLightVector.z));
136 Если (MaxCoordinate == AbsLightVector.x)
138   Записывает в CubeFaceIndex значение AbsLightVector.x == NormalizedLightVector.x ? 0 : 1
140 Иначе
140   Если (MaxCoordinate == AbsLightVector.y)
142     Записывает в CubeFaceIndex значение AbsLightVector.y == NormalizedLightVector.y ? 2 : 3
144   Иначе
146     Записывает в CubeFaceIndex значение AbsLightVector.z == NormalizedLightVector.z ? 4 : 5
```

<a id="sym-928645"></a>

## CubemapHardwarePCF

Shaders/Private/ShadowProjectionCommon.ush, строка 151 · function

```
float CubemapHardwarePCF(TextureCube InShadowDepthCubeTexture,SamplerComparisonState InShadowDepthCubeTextureSampler,float4x4 InShadowViewProjectionMatrices[6],float InInvShadowmapResolution,float3 WorldPosition,float3 LightPosition,float LightInvRadius,float DepthBias,float SlopeDepthBias,float MaxSlopeDepthBias)
```

AST с фрагментами · строки 151–254

```
155 Объявляет — float Shadow = 1;
157 Объявляет — float3 WorldSampleToLightVec = LightPosition - WorldPosition.xyz;
158 Объявляет — float Distance = length(WorldSampleToLightVec);
160 Объявляет — BRANCH // Skip pixels outside of the light's influence if (Distance * LightInvRadius < 1.0f)
164 Объявляет — float3 NormalizedLightVector = WorldSampleToLightVec / Distance;
165 Объявляет — float3 SideVector = normalize(cross(NormalizedLightVector, float3(0, 0, 1)));
166 Объявляет — float3 UpVector = cross(SideVector, NormalizedLightVector);
168 Обновляет SideVector операцией *= с InvShadowmapResolution
169 Обновляет UpVector операцией *= с InvShadowmapResolution
172 Объявляет — float3 AbsLightVector = abs(WorldSampleToLightVec);
173 Объявляет — float MaxCoordinate = max(AbsLightVector.x, max(AbsLightVector.y, AbsLightVector.z));
175 Объявляет — int CubeFaceIndex = 0;
176 Если (MaxCoordinate == AbsLightVector.x)
178   Записывает в CubeFaceIndex значение AbsLightVector.x == WorldSampleToLightVec.x ? 0 : 1
180 Иначе
180   Если (MaxCoordinate == AbsLightVector.y)
182     Записывает в CubeFaceIndex значение AbsLightVector.y == WorldSampleToLightVec.y ? 2 : 3
184   Иначе
186     Записывает в CubeFaceIndex значение AbsLightVector.z == WorldSampleToLightVec.z ? 4 : 5
190 Объявляет — float4 ShadowPosition = mul(float4(-WorldSampleToLightVec, 1), InShadowViewProjectionMatrices[CubeFaceIndex]);
193 Объявляет — float CompareDistance = ShadowPosition.z / ShadowPosition.w;
194 Объявляет — float ShadowDepthBias = - (DepthBias + SlopeDepthBias) / ShadowPosition.w;
196 Записывает в Shadow значение 0
198 Ветка препроцессора — #if SHADOW_QUALITY <= 2
200   Записывает в Shadow значение InShadowDepthCubeTexture.SampleCmpLevelZero(InShadowDepthCubeTextureSampler, WorldSampleToLightVec, CompareDistance - ShadowDepthBias)
202   Ветка препроцессора — #elif SHADOW_QUALITY == 3
203     Объявляет — UNROLL for(int i = 0;
203     Операция — i < 5
203     Фрагмент с неоднозначным синтаксисом — ++i)
205     Объявляет — float3 SamplePos = NormalizedLightVector + SideVector * DiscSamples5[i].x + UpVector * DiscSamples5[i].y;
206     Обновляет Shadow операцией += с InShadowDepthCubeTexture.SampleCmpLevelZero( InShadowDepthCubeTextureSampler, SamplePos, CompareDistance - ShadowDepthBias * length(DiscSamples5[i]))
211     Обновляет Shadow операцией /= с 5
213     Ветка препроцессора — #elif SHADOW_QUALITY == 4
215       Объявляет — UNROLL for(int i = 0;
215       Операция — i < 12
215       Фрагмент с неоднозначным синтаксисом — ++i)
217       Объявляет — float3 SamplePos = NormalizedLightVector + SideVector * DiscSamples12[i].x + UpVector * DiscSamples12[i].y;
218       Обновляет Shadow операцией += с InShadowDepthCubeTexture.SampleCmpLevelZero( InShadowDepthCubeTextureSampler, SamplePos, CompareDistance - ShadowDepthBias * length(DiscSamples12[i]))
223       Обновляет Shadow операцией /= с 12
225       Ветка препроцессора — #else // SHADOW_QUALITY
227         Объявляет — UNROLL for(int i = 0;
227         Операция — i < 29
227         Фрагмент с неоднозначным синтаксисом — ++i)
229         Объявляет — float3 SamplePos = NormalizedLightVector + SideVector * DiscSamples29[i].x + UpVector * DiscSamples29[i].y;
230         Обновляет Shadow операцией += с InShadowDepthCubeTexture.SampleCmpLevelZero( InShadowDepthCubeTextureSampler, SamplePos, CompareDistance - ShadowDepthBias * length(DiscSamples29[i]))
235         Обновляет Shadow операцией /= с 29
253 Возвращает 1.0f - Shadow
```

<a id="sym-928646"></a>

## CubemapHardwarePCF

Shaders/Private/ShadowProjectionCommon.ush, строка 256 · function

```
float CubemapHardwarePCF(float3 WorldPosition,float3 LightPosition,float LightInvRadius,float DepthBias,float SlopeDepthBias,float MaxSlopeDepthBias)
```

Возвращает результат CubemapHardwarePCF с аргументами ShadowDepthCubeTexture, ShadowDepthCubeTextureSampler, ShadowViewProjectionMatrices, InvShadowmapResolution, WorldPosition, LightPosition, LightInvRadius, DepthBias, SlopeDepthBias, MaxSlopeDepthBias. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–261

```
259 Возвращает CubemapHardwarePCF(ShadowDepthCubeTexture, ShadowDepthCubeTextureSampler, ShadowViewProjectionMatrices, InvShadowmapResolution, WorldPosition, LightPosition, LightInvRadius, DepthBias, SlopeDepthBias, MaxSlopeDepthBias)
```

<a id="sym-928647"></a>

## CalculateTranslucencyShadowingDensity

Shaders/Private/ShadowProjectionCommon.ush, строка 286 · function

```
float CalculateTranslucencyShadowingDensity(float2 ShadowUV,float ShadingDepth)
```

AST · строки 286–349

```
289 Операция — #define USE_FOURIER_OPACITY_MAP 1
290 Ветка препроцессора — #if USE_FOURIER_OPACITY_MAP
294   Объявляет — float4 CosCoefficients0 = Texture2DSampleLevel(TranslucencyShadowTransmission0, TranslucencyShadowTransmission0Sampler, ShadowUV, 0);
295   Объявляет — float4 SinCoefficients0 = Texture2DSampleLevel(TranslucencyShadowTransmission1, TranslucencyShadowTransmission1Sampler, ShadowUV, 0);
297   Объявляет — float3 FrequencyScales0 = 2.0 * PI * float3(1, 2, 3);
298   Объявляет — float3 CoefficientScales0 = RingingSuppressionScale(float3(1, 2, 3)) / FrequencyScales0;
301   Объявляет — float3 ShadingSinCoefficient0;
302   Объявляет — float3 ShadingCosCoefficient0;
303   Вызывает sincos(FrequencyScales0 * ShadingDepth, ShadingSinCoefficient0, ShadingCosCoefficient0)
304   Записывает в ShadingCosCoefficient0 значение 1 - ShadingCosCoefficient0
307   Объявляет — float FinalDensity = (CosCoefficients0.x * ShadingDepth / 2.0) + dot(ShadingSinCoefficient0 * CosCoefficients0.yzw * CoefficientScales0, 1) + dot(ShadingCosCoefficient0 * SinCoefficients0.yzw * CoefficientScales0, 1);
308   Возвращает FinalDensity
310   Ветка препроцессора — #else
313     Объявляет — float LayerSize = 1.0f / 15.0f;
315     Объявляет — float4 LayerDepths0 = float4(0, 1, 2, 3) * LayerSize;
316     Объявляет — float4 LayerDepths1 = float4(4, 5, 6, 7) * LayerSize;
317     Объявляет — float4 LayerDepths2 = float4(8, 9, 10, 11) * LayerSize;
318     Объявляет — float4 LayerDepths3 = float4(12, 13, 14, 15) * LayerSize;
320     Объявляет — float4 Densities0 = Texture2DSampleLevel(TranslucencyShadowTransmission0, TranslucencyShadowTransmission0Sampler, ShadowUV, 0);
321     Объявляет — float4 Densities1 = Texture2DSampleLevel(TranslucencyShadowTransmission1, TranslucencyShadowTransmission1Sampler, ShadowUV, 0);
322     Объявляет — float4 Densities2 = Texture2DSampleLevel(TranslucencyShadowTransmission2, TranslucencyShadowTransmission2Sampler, ShadowUV, 0);
323     Объявляет — float4 Densities3 = Texture2DSampleLevel(TranslucencyShadowTransmission3, TranslucencyShadowTransmission3Sampler, ShadowUV, 0);
326     Объявляет — float4 LayerFractions0 = (ShadingDepth - LayerDepths0) / LayerSize;
327     Объявляет — float4 LayerFractions1 = (ShadingDepth - LayerDepths1) / LayerSize;
328     Объявляет — float4 LayerFractions2 = (ShadingDepth - LayerDepths2) / LayerSize;
329     Объявляет — float4 LayerFractions3 = (ShadingDepth - LayerDepths3) / LayerSize;
333     Объявляет — float4 LayerMask0 = (LayerFractions0 < 1) * float4(1, LayerFractions0.yzw >= 0);
334     Объявляет — float4 LayerMask1 = (LayerFractions1 < 1) * (LayerFractions1 >= 0);
335     Объявляет — float4 LayerMask2 = (LayerFractions2 < 1) * (LayerFractions2 >= 0);
336     Объявляет — float4 LayerMask3 = float4(LayerFractions3.xyz < 1, 1) * (LayerFractions3 >= 0);
339     Объявляет — float FinalDensity0 = lerp(dot(LayerMask0, float4(0, Densities0.xyz)), dot(LayerMask0, Densities0), saturate(dot(LayerMask0, LayerFractions0)));
340     Объявляет — float FinalDensity1 = lerp(dot(LayerMask1, float4(Densities0.w, Densities1.xyz)), dot(LayerMask1, Densities1), saturate(dot(LayerMask1, LayerFractions1)));
341     Объявляет — float FinalDensity2 = lerp(dot(LayerMask2, float4(Densities1.w, Densities2.xyz)), dot(LayerMask2, Densities2), saturate(dot(LayerMask2, LayerFractions2)));
342     Объявляет — float FinalDensity3 = lerp(dot(LayerMask3, float4(Densities2.w, Densities3.xyz)), dot(LayerMask3, Densities3), saturate(dot(LayerMask3, LayerFractions3)));
344     Объявляет — float FinalDensity = FinalDensity0 + FinalDensity1 + FinalDensity2 + FinalDensity3;
346     Возвращает FinalDensity
```

<a id="sym-928648"></a>

## CalculateTranslucencyShadowing

Shaders/Private/ShadowProjectionCommon.ush, строка 351 · function

```
float CalculateTranslucencyShadowing(float2 ShadowUV,float ShadingDepth)
```

AST · строки 351–356

```
353 Объявляет — float ShadowDensity = CalculateTranslucencyShadowingDensity(ShadowUV, ShadingDepth);
354 Объявляет — float FinalTransmission = saturate(exp(-ShadowDensity));
355 Возвращает FinalTransmission
```

<a id="sym-928649"></a>

## ModulatedShadowBlendOp

Shaders/Private/ShadowProjectionPixelShader.usf, строка 81 · function

```
float3 ModulatedShadowBlendOp(float3 Source)
```

AST · строки 81–85

```
83 Объявляет — half4 Dest = half4(0, 0, 0, 0);
84 Возвращает Source.rgb*Dest.rgb
```

<a id="sym-928650"></a>

## ApplyPCFOverBlurCorrection

Shaders/Private/ShadowProjectionPixelShader.usf, строка 90 · function

```
float ApplyPCFOverBlurCorrection(float Shadow)
```

Возвращает результат Square с аргументами Shadow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает Square(Shadow)
```

<a id="sym-928651"></a>

## StereoSetupPS

Shaders/Private/ShadowProjectionPixelShader.usf, строка 119 · prototype

```
StereoSetupPS(StereoInput)
```

Вхождение вызова · строки 119–119

```
119 В теле другой функции вызывается StereoSetupPS(StereoInput). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928652"></a>

## StereoSetupPS

Shaders/Private/ShadowProjectionPixelShader.usf, строка 451 · prototype

```
StereoSetupPS(StereoInput)
```

Вхождение вызова · строки 451–451

```
451 В теле другой функции вызывается StereoSetupPS(StereoInput). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928653"></a>

## StereoSetupVS

Shaders/Private/ShadowProjectionVertexShader.usf, строка 16 · prototype

```
StereoSetupVS(StereoInput,StereoOutput)
```

Вхождение вызова · строки 16–16

```
16 В теле другой функции вызывается StereoSetupVS(StereoInput, StereoOutput). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928654"></a>

## StereoSetupVS

Shaders/Private/ShadowProjectionVertexShader.usf, строка 32 · prototype

```
StereoSetupVS(StereoInput,StereoOutput)
```

Вхождение вызова · строки 32–32

```
32 В теле другой функции вызывается StereoSetupVS(StereoInput, StereoOutput). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928655"></a>

## ReplicateChannelSimpleElementShader

Shaders/Private/SimpleElementPixelShader.usf, строка 25 · function

```
void ReplicateChannelSimpleElementShader(inout float4 BaseColor)
```

Передаёт управление ReplicateChannel с аргументами BaseColor, TextureComponentReplicate, TextureComponentReplicateAlpha. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает ReplicateChannel(BaseColor, TextureComponentReplicate, TextureComponentReplicateAlpha)
```

<a id="sym-928656"></a>

## ColourTexture2DSample

Shaders/Private/SimpleElementPixelShader.usf, строка 30 · function

```
MaterialFloat4 ColourTexture2DSample(Texture2D Tex,SamplerState Sampler,float2 UV)
```

AST · строки 30–34

```
32 Объявляет — MaterialFloat4 Sample = Tex.Sample(Sampler, UV);
33 Возвращает Sample
```

<a id="sym-928657"></a>

## SimpleElementFrameBufferBlendOp

Shaders/Private/SimpleElementPixelShader.usf, строка 36 · function

```
float3 SimpleElementFrameBufferBlendOp(float4 Source)
```

AST · строки 36–63

```
38 Объявляет — half4 Dest = half4(0, 0, 0, 0);
40 Ветка препроцессора — #if SE_BLEND_MODE == SE_BLEND_OPAQUE || SE_BLEND_MODE == SE_BLEND_MASKED || SE_BLEND_MODE == SE_BLEND_MASKEDDISTANCEFIELD || SE_BLEND_MODE == SE_BLEND_MASKEDDISTANCEFIELDSHADOWED
41   Возвращает Source.rgb
44   Ветка препроцессора — #elif MATERIALBLENDING_ALPHACOMPOSITE
45     Возвращает Source.rgb + (Dest.rgb*(1.0 - Source.a))
48     Ветка препроцессора — #elif MATERIALBLENDING_ALPHAHOLDOUT
49       Возвращает (Dest.rgb*(1.0 - Source.a))
50       Ветка препроцессора — #elif SE_BLEND_MODE == SE_BLEND_TRANSLUCENT || SE_BLEND_MODE == SE_BLEND_TRANSLUCENTALPHAONLY || SE_BLEND_MODE == SE_BLEND_ALPHABLEND || SE_BLEND_MODE == SE_BLEND_TRANSLUCENTDISTANCEFIELD || SE_BLEND_MODE == SE_BLEND_TRANSLUCENTDISTANCEFIELDSHADOWED || SE_BLEND_MODE == SE_BLEND_TRANSLUCENTALPHAONLYWRITEALPHA
51         Возвращает (Source.rgb*Source.a) + (Dest.rgb*(1.0 - Source.a))
52         Ветка препроцессора — #elif SE_BLEND_MODE == SE_BLEND_ADDITIVE
53           Возвращает Source.rgb + Dest.rgb
54           Ветка препроцессора — #elif SE_BLEND_MODE == SE_BLEND_MODULATE
55             Возвращает Source.rgb * Dest.rgb
56             Ветка препроцессора — #elif SE_BLEND_MODE == SE_BLEND_ALPHACOMPOSITE
57               Возвращает Source.rgb + (Dest.rgb*(1.0 - Source.a))
58               Ветка препроцессора — #elif SE_BLEND_MODE == SE_BLEND_ALPHAHOLDOUT
59                 Возвращает (Dest.rgb*(1.0 - Source.a))
60                 Ветка препроцессора — #else
61                   Возвращает Source.rgb
```

<a id="sym-928658"></a>

## SimpleElementEncodeFor32BPPHDR

Shaders/Private/SimpleElementPixelShader.usf, строка 65 · function

```
float4 SimpleElementEncodeFor32BPPHDR(float4 OutColor)
```

Возвращает результат RETURN_COLOR с аргументами OutColor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает RETURN_COLOR(OutColor)
```

<a id="sym-928659"></a>

## ReplicateChannelSimpleElementShader

Shaders/Private/SimpleElementPixelShader.usf, строка 85 · prototype

```
ReplicateChannelSimpleElementShader(BaseColor)
```

Вхождение вызова · строки 85–85

```
85 В теле другой функции вызывается ReplicateChannelSimpleElementShader(BaseColor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928660"></a>

## ReplicateChannelSimpleElementShader

Shaders/Private/SimpleElementPixelShader.usf, строка 137 · prototype

```
ReplicateChannelSimpleElementShader(BaseColor)
```

Вхождение вызова · строки 137–137

```
137 В теле другой функции вызывается ReplicateChannelSimpleElementShader(BaseColor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928661"></a>

## ReplicateChannelSimpleElementShader

Shaders/Private/SimpleElementPixelShader.usf, строка 199 · prototype

```
ReplicateChannelSimpleElementShader(BaseColor)
```

Вхождение вызова · строки 199–199

```
199 В теле другой функции вызывается ReplicateChannelSimpleElementShader(BaseColor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928662"></a>

## ReplicateChannelSimpleElementShader

Shaders/Private/SimpleElementPixelShader.usf, строка 250 · prototype

```
ReplicateChannelSimpleElementShader(BaseTexture)
```

Вхождение вызова · строки 250–250

```
250 В теле другой функции вызывается ReplicateChannelSimpleElementShader(BaseTexture). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928663"></a>

## ReplicateChannelSimpleElementShader

Shaders/Private/SimpleElementPixelShader.usf, строка 265 · prototype

```
ReplicateChannelSimpleElementShader(ShadowTexture)
```

Вхождение вызова · строки 265–265

```
265 В теле другой функции вызывается ReplicateChannelSimpleElementShader(ShadowTexture). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928664"></a>

## ExtractLargestComponent

Shaders/Private/SimpleElementPixelShader.usf, строка 411 · function

```
float3 ExtractLargestComponent(float3 v)
```

AST · строки 411–431

```
413 Объявляет — float3 a = abs(v);
415 Если (a.x > a.y)
417   Если (a.x > a.z)
419     Возвращает float3(v.x > 0 ? 1 : -1, 0, 0)
422 Иначе
424   Если (a.y > a.z)
426     Возвращает float3(0, v.y > 0 ? 1 : -1, 0)
430 Возвращает float3(0, 0, v.z > 0 ? 1 : -1)
```

<a id="sym-928665"></a>

## ReplicateChannel

Shaders/Private/SimpleElementTexture2DPreviewPixelShader.usf, строка 113 · prototype

```
ReplicateChannel(Sample,TextureComponentReplicate,TextureComponentReplicateAlpha)
```

Вхождение вызова · строки 113–113

```
113 В теле другой функции вызывается ReplicateChannel(Sample,TextureComponentReplicate,TextureComponentReplicateAlpha). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928666"></a>

## RotateAboutAxis

Shaders/Private/SimpleElementVolumeTexturePreviewPixelShader.usf, строка 103 · function

```
float3 RotateAboutAxis(float4 NormalizedRotationAxisAndAngle,float3 PositionOnAxis,float3 Position)
```

AST · строки 103–119

```
106 Объявляет — float3 ClosestPointOnAxis = PositionOnAxis + NormalizedRotationAxisAndAngle.xyz * dot(NormalizedRotationAxisAndAngle.xyz, Position - PositionOnAxis);
108 Объявляет — float3 UAxis = Position - ClosestPointOnAxis;
109 Объявляет — float3 VAxis = cross(NormalizedRotationAxisAndAngle.xyz, UAxis);
110 Объявляет — float CosAngle;
111 Объявляет — float SinAngle;
112 Вызывает sincos(NormalizedRotationAxisAndAngle.w, SinAngle, CosAngle)
114 Объявляет — float3 R = UAxis * CosAngle + VAxis * SinAngle;
116 Объявляет — float3 RotatedPosition = ClosestPointOnAxis + R;
118 Возвращает RotatedPosition - Position
```

<a id="sym-928667"></a>

## RayBoxIntersection

Shaders/Private/SimpleElementVolumeTexturePreviewPixelShader.usf, строка 121 · function

```
float2 RayBoxIntersection(float3 RO,float3 RD,float3 Extents)
```

AST · строки 121–138

```
123 Объявляет — float3 invraydir = 1 / RD;
125 Объявляет — float3 firstintersections = (-Extents - RO) * invraydir;
126 Объявляет — float3 secondintersections = (Extents - RO) * invraydir;
127 Объявляет — float3 closest = min(firstintersections, secondintersections);
128 Объявляет — float3 furthest = max(firstintersections, secondintersections);
130 Объявляет — float t0 = max(closest.x, max(closest.y, closest.z));
131 Объявляет — float t1 = min(furthest.x, min(furthest.y, furthest.z));
133 Записывает в t0 значение max(0, t0)
134 Записывает в t1 значение max(0, t1)
135 Записывает в t0 значение min(t0, t1)
137 Возвращает float2(t0, t1)
```

<a id="sym-928668"></a>

## GetTraceViewMatrix

Shaders/Private/SimpleElementVolumeTexturePreviewPixelShader.usf, строка 140 · function

```
float3x3 GetTraceViewMatrix()
```

AST · строки 140–148

```
142 Объявляет — float3 CameraX = normalize(float3(-1, 0.1,0));
143 Объявляет — float rot = frac( View.GameTime * 0.1) * 2 * PI;
144 Записывает в CameraX значение RotateAboutAxis( float4( float3(0,0,1) , rot) , 0 , CameraX) + CameraX
145 Объявляет — float3 CameraY = normalize( cross( CameraX, float3(0,0,1) ) );
146 Объявляет — float3x3 ViewMatrix = { CameraX, CameraY, -normalize(cross( CameraX, CameraY ) ) };
147 Возвращает ViewMatrix
```

<a id="sym-928669"></a>

## GetTexCoordAndIncrement

Shaders/Private/SimpleElementVolumeTexturePreviewPixelShader.usf, строка 150 · function

```
void GetTexCoordAndIncrement(in float2 TextureCoordinate,out int NumSteps,out float boxthickness,out float edgeonly,out float3 TexCoord,out float3 Increment)
```

AST · строки 150–212

```
152 Объявляет — const float MaxSteps = 128;
155 Объявляет — float3x3 ViewMatrix = (float3x3)TraceViewMatrix;
158 Объявляет — const float FOV = 90;
159 Объявляет — const float ZVec = 1 / tan(FOV / 2 / 57.295799);
160 Объявляет — float CameraDistance = (TraceVolumeScaling.w / ( 0.5 / ZVec )) + TraceVolumeScaling.w;
163 Объявляет — float2 UV = (TextureCoordinate - 0.5) * float2(1,-1);
164 Обновляет UV операцией *= с 1.5
167 Объявляет — float3 RO = -float3( CameraDistance, 0, 0 );
168 Объявляет — float3 RD = normalize( float3( ZVec, UV ) );
171 Объявляет — float3 localcampos = mul(RO, ViewMatrix);
172 Объявляет — float3 localcamvec = normalize(mul(RD, ViewMatrix));
175 Объявляет — float2 box1 = RayBoxIntersection( localcampos, localcamvec, TraceVolumeScaling.xyz * 0.5);
176 Объявляет — float t0 = box1.x;
177 Объявляет — float t1 = box1.y;
179 Объявляет — float planeoffset = 1-frac( ( t0 - length(localcampos) ) * MaxSteps );
181 Обновляет t0 операцией += с (planeoffset / MaxSteps)
182 Обновляет t1 операцией += с (planeoffset / MaxSteps)
184 Объявляет — float3 entrypos = localcampos + t0 * localcamvec;
185 Объявляет — float3 exitpos = localcampos + t1 * localcamvec;
187 Записывает в boxthickness значение length( (entrypos - exitpos) / TraceVolumeScaling.xyz)
190 Объявляет — float2 box2 = RayBoxIntersection( localcampos, localcamvec, TraceVolumeScaling.xyz * 0.4975);
191 Записывает в t0 значение box2.x
192 Записывает в t1 значение box2.y
194 Записывает в entrypos значение localcampos + t0 * localcamvec
195 Записывает в exitpos значение localcampos + t1 * localcamvec
197 Записывает в edgeonly значение length( (entrypos - exitpos) / TraceVolumeScaling.xyz)
198 Записывает в edgeonly значение boxthickness - edgeonly
200 Объявляет — float StepSize = 1.f / MaxSteps;
203 Записывает в NumSteps значение round(boxthickness * MaxSteps)
205 Объявляет — float3 CurPos = ( entrypos / TraceVolumeScaling.xyz ) + 0.5;
206 Обновляет localcamvec операцией /= с TraceVolumeScaling.xyz
210 Записывает в TexCoord значение CurPos
211 Записывает в Increment значение localcamvec * StepSize
```

<a id="sym-928670"></a>

## GetTexCoordAndIncrement

Shaders/Private/SimpleElementVolumeTexturePreviewPixelShader.usf, строка 238 · prototype

```
GetTexCoordAndIncrement(TextureCoordinate,NumSteps,boxthickness,edgeonly,TexCoord3D,Increment3D)
```

Вхождение вызова · строки 238–238

```
238 В теле другой функции вызывается GetTexCoordAndIncrement(TextureCoordinate, NumSteps, boxthickness, edgeonly, TexCoord3D, Increment3D). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928671"></a>

## GetSingleLayerWaterRefractionUVMinMax

Shaders/Private/SingleLayerWaterCommon.ush, строка 47 · function

```
float4 GetSingleLayerWaterRefractionUVMinMax(float2 RefractionTextureSize,float2 RefractionTextureInvSize)
```

AST · строки 47–56

```
49 Объявляет — const float2 EyeViewMin = ResolvedView.ViewRectMin.xy;
50 Объявляет — const float2 EyeViewMax = EyeViewMin + ResolvedView.ViewSizeAndInvSize.xy;
51 Объявляет — const float2 BufferToRefraction = View.BufferSizeAndInvSize.zw * RefractionTextureSize;
52 Объявляет — const float PixelSafeGuardBand = 0.55f;
53 Объявляет — const float2 MinRefraction = floor(EyeViewMin * BufferToRefraction) + PixelSafeGuardBand;
54 Объявляет — const float2 MaxRefraction = floor(EyeViewMax * BufferToRefraction) - PixelSafeGuardBand;
55 Возвращает float4(MinRefraction, MaxRefraction) * RefractionTextureInvSize.xyxy
```

<a id="sym-928672"></a>

## WaterRefract

Shaders/Private/SingleLayerWaterCommon.ush, строка 59 · function

```
bool WaterRefract(float3 V,float3 N,float Eta,out float3 R)
```

AST · строки 59–73

```
61 Объявляет — const float CosThetaI = dot(V, N);
62 Объявляет — const float CosThetaT2 = 1.f - Eta * Eta * (1.0f - CosThetaI * CosThetaI);
63 Если (CosThetaT2 < 0.0f)
66   Записывает в R значение reflect(-V, N)
67   Возвращает false
70 Объявляет — const float CosThetaT = -(CosThetaI >= 0.0f ? 1.0f : -1.0f) * sqrt(CosThetaT2);
71 Записывает в R значение (Eta * CosThetaI + CosThetaT) * N - Eta * V
72 Возвращает true
```

<a id="sym-928673"></a>

## WaterSampleSceneDepthWithoutWater

Shaders/Private/SingleLayerWaterCommon.ush, строка 75 · function

```
float WaterSampleSceneDepthWithoutWater(Texture2D SceneDepthWithoutWaterTexture,SamplerState SceneDepthWithoutWaterSampler,float2 UV,float2 SceneDepthWithoutWaterTextureSize,float2 SceneDepthWithoutWaterTextureInvSize)
```

AST · строки 75–86

```
77 Ветка препроцессора — #if METAL_ES3_1_PROFILE
79   Объявляет — FBilinearSampleInfos SampleInfos = GetBilinearSampleLevelInfos(UV, SceneDepthWithoutWaterTextureSize, SceneDepthWithoutWaterTextureInvSize);
80   Объявляет — float4 PixelSceneDepth4 = SceneDepthWithoutWaterTexture.Gather(SceneDepthWithoutWaterSampler, UV).wzxy;
81   Возвращает GetBilinearInterpolation(SampleInfos, PixelSceneDepth4)
82   Ветка препроцессора — #else
84     Возвращает SceneDepthWithoutWaterTexture.SampleLevel(SceneDepthWithoutWaterSampler, UV, 0).x
```

<a id="sym-928674"></a>

## PackWaterRefractionMask

Shaders/Private/SingleLayerWaterCommon.ush, строка 91 · function

```
float PackWaterRefractionMask(bool bIsWater,float RefractionMask)
```

AST · строки 91–98

```
93 Если (bIsWater)
95   Возвращает saturate(RefractionMask) * SLW_MASK_REFRACTION_BITMASK + SLW_MASK_IS_WATER_BITMASK
97 Возвращает 0.0f
```

<a id="sym-928675"></a>

## UnpackWaterRefractionMask

Shaders/Private/SingleLayerWaterCommon.ush, строка 100 · function

```
void UnpackWaterRefractionMask(float PackedRefractionMask,out bool bOutIsWater,out float OutRefractionMask)
```

AST · строки 100–104

```
102 Записывает в bOutIsWater значение PackedRefractionMask >= SLW_MASK_IS_WATER_BITMASK
103 Записывает в OutRefractionMask значение bOutIsWater ? (PackedRefractionMask - SLW_MASK_IS_WATER_BITMASK) / SLW_MASK_REFRACTION_BITMASK : 0.0f
```

<a id="sym-928676"></a>

## UnpackWaterRefractionMask

Shaders/Private/SingleLayerWaterCommon.ush, строка 106 · function

```
void UnpackWaterRefractionMask(float4 PackedRefractionMask,out bool4 bOutIsWater,out float4 OutRefractionMask)
```

AST · строки 106–110

```
108 Записывает в bOutIsWater значение PackedRefractionMask >= SLW_MASK_IS_WATER_BITMASK
109 Записывает в OutRefractionMask значение select(bOutIsWater, (PackedRefractionMask - SLW_MASK_IS_WATER_BITMASK) / SLW_MASK_REFRACTION_BITMASK, 0.0f)
```

<a id="sym-928677"></a>

## SampleSceneDepthWithoutWaterBilateral

Shaders/Private/SingleLayerWaterCommon.ush, строка 115 · function

```
void SampleSceneDepthWithoutWaterBilateral(Texture2D Tex,SamplerState TexSampler,float2 UV,float2 TexSize,float2 InvTexSize,float WaterSurfaceSceneDepth,Texture2D RefractionMaskTex,out float OutDeviceZ,out float OutSceneDepth,out float4 OutWeights,out float4 OutRefractionMask)
```

AST · строки 115–162

```
123 Обновляет UV операцией += с (0.5f / 256.0f) * InvTexSize
125 Объявляет — const float4 DeviceZ4 = Tex.Gather(TexSampler, UV);
126 Объявляет — const float4 SceneDepth4 = float4(ConvertFromDeviceZ(DeviceZ4.x), ConvertFromDeviceZ(DeviceZ4.y), ConvertFromDeviceZ(DeviceZ4.z), ConvertFromDeviceZ(DeviceZ4.w));
129 Объявляет — const float2 BilinearInterp = frac(UV * TexSize - 0.5f);
130 Объявляет — const float4 BilinearWeights = float4( (1.0f - BilinearInterp.x) * BilinearInterp.y, BilinearInterp.x * BilinearInterp.y, BilinearInterp.x * (1.0f - BilinearInterp.y), (1.0f - BilinearInterp.x) * (1.0f - BilinearInterp.y));
137 Объявляет — float SlopeTolerance = max(abs(ddx_fine(WaterSurfaceSceneDepth)), abs(ddy_fine(WaterSurfaceSceneDepth)));
138 Объявляет — float4 BilateralWeights = select((SceneDepth4 + SlopeTolerance) >= WaterSurfaceSceneDepth, 1.0f, 0.0f);
141 Ветка препроцессора — #if SINGLE_LAYER_WATER_REFRACTION_MASK_AVAILABLE
142   Объявляет — const float4 PackedRefractionMask4 = RefractionMaskTex.Gather(TexSampler, UV);
143   Объявляет — bool4 bIsWater4 = false;
144   Объявляет — float4 RefractionMask4 = 0.0f;
145   Вызывает UnpackWaterRefractionMask(PackedRefractionMask4, bIsWater4, RefractionMask4)
146   Обновляет BilateralWeights операцией *= с select(bIsWater4, 1.0f, 0.0f)
150 Объявляет — float4 FinalWeights = BilinearWeights * BilateralWeights;
151 Объявляет — const float WeightsSum = FinalWeights.x + FinalWeights.y + FinalWeights.z + FinalWeights.w;
152 Обновляет FinalWeights операцией *= с WeightsSum > 1e-5f ? rcp(WeightsSum) : 0.0f
154 Записывает в OutSceneDepth значение dot(SceneDepth4, FinalWeights)
155 Записывает в OutDeviceZ значение ConvertToDeviceZ(OutSceneDepth)
156 Записывает в OutWeights значение FinalWeights
157 Ветка препроцессора — #if SINGLE_LAYER_WATER_REFRACTION_MASK_AVAILABLE
158   Записывает в OutRefractionMask значение RefractionMask4
159   Ветка препроцессора — #else
160     Записывает в OutRefractionMask значение 1.0f
```

<a id="sym-928678"></a>

## SingleLayerWaterComposite

Shaders/Private/SingleLayerWaterComposite.usf, строка 61 · function

```
SingleLayerWaterCompositeOutput SingleLayerWaterComposite(float2 BufferUV,float2 ScreenPosition,float4 SvPosition)
```

Текст тела в диапазоне Ctags · строки 61–279

```
63 Строка реализации — const uint2 PixelPos = uint2(SvPosition.xy);
67 Строка реализации — const float3 OneThird3 = float3(1.0f / 3.0f, 1.0f / 3.0f, 1.0f / 3.0f);
68 Строка реализации — const bool CameraIsUnderWater = false;
70 Строка реализации — SingleLayerWaterCompositeOutput Output;
71 Строка реализации — Output.LuminanceTransmittance = float4(0.0f, 0.0f, 0.0f, 1.0f);
72 Строка реализации — Output.Clip = 1.0f; // no clipping
74 Строка реализации — float3 TransmittanceToScene = 1.0f;
75 Строка реализации — float3 SeparatedMainDirLightContribution = 0.0f;
77 Строка реализации — const float4 SceneNoWaterMinMaxUV = GetSingleLayerWaterRefractionUVMinMax(SceneNoWaterTextureSize, SceneNoWaterInvTextureSize);
79 Директива препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1
82 Строка реализации — FSubstrateAddressing SubstrateAddressing = GetSubstratePixelDataByteOffset(SvPosition.xy, uint2(View.BufferSizeAndInvSize.xy), Substrate.MaxBytesPerPixel);
83 Строка реализации — FSubstratePixelHeader SubstratePixelHeader = UnpackSubstrateHeaderIn(Substrate.MaterialTextureArray, SubstrateAddressing, Substrate.TopLayerTexture);
84 Условие в исходнике — if (SubstratePixelHeader.ClosureCount > 0 && SubstratePixelHeader.IsSingleLayerWater())
86 Строка реализации — float DeviceZ = SampleDeviceZFromSceneTextures(BufferUV);
87 Строка реализации — float SceneDepth = ConvertFromDeviceZ(DeviceZ);
88 Строка реализации — float WaterDepth = SceneDepth;
89 Строка реализации — const float2 SceneNoWaterUV = clamp(BufferUV, SceneNoWaterMinMaxUV.xy, SceneNoWaterMinMaxUV.zw);
91 Строка реализации — float OpaqueDeviceZ;
92 Строка реализации — float OpaqueDepth;
93 Строка реализации — float4 WeightsDummy;
94 Строка реализации — float4 RefractionMaskDummy;
95 Строка реализации — SampleSceneDepthWithoutWaterBilateral(SceneNoWaterDepthTexture, SceneNoWaterDepthSampler, SceneNoWaterUV, SceneNoWaterTextureSize, SceneNoWaterInvTextureSize, WaterDepth, OpaqueDeviceZ, OpaqueDepth, WeightsDummy, RefractionMaskDummy);
97 Строка реализации — float DeltaDepth = CameraIsUnderWater ? WaterDepth : OpaqueDepth - WaterDepth;	// Inverted depth
98 Условие в исходнике — if (DeltaDepth > 0.0)
100 Строка реализации — const FSubstrateBSDF SLWaterBSDF = UnpackSubstrateBSDFIn(Substrate.MaterialTextureArray, SubstrateAddressing, SubstratePixelHeader);
101 Строка реализации — const float3 WorldNormal = SubstrateGetBSDFSharedBasis(SubstratePixelHeader, SLWaterBSDF, SubstrateAddressing)[2];
102 Строка реализации — const float3 F0 = ComputeF0(SLW_SPECULAR(SLWaterBSDF), SLW_BASECOLOR(SLWaterBSDF), SLW_METALLIC(SLWaterBSDF));
103 Строка реализации — const float Roughness = SLW_ROUGHNESS(SLWaterBSDF);
104 Строка реализации — const float SafeRoughness = MakeRoughnessSafe(Roughness);
106 Условие в исходнике — if (UseSeparatedMainDirLightTexture > 0.0f)
109 Строка реализации — SeparatedMainDirLightContribution = SeparatedMainDirLightTexture[PixelPos].rgb;
113 Строка реализации — float3 Reflection = 0.0f;
116 Строка реализации — float3 TranslatedWorldPosition = mul(float4(GetScreenPositionForProjectionType(ScreenPosition, WaterDepth), WaterDepth, 1), View.ScreenToTranslatedWorld).xyz;
117 Строка реализации — float3 CameraToPixel = GetCameraVectorFromTranslatedWorldPosition(TranslatedWorldPosition);
118 Строка реализации — float3 ReflectionVector = reflect(CameraToPixel, WorldNormal);
119 Строка реализации — float IndirectIrradiance = 0.0;
120 Строка реализации — float IndirectSpecularOcclusion = 1.0f;
121 Строка реализации — float3 ExtraIndirectSpecular = 0;
124 Директива препроцессора — #if FEATURE_LEVEL >= FEATURE_LEVEL_SM5
125 Строка реализации — float2 LocalPosition = SvPosition.xy - View.ViewRectMin.xy;
127 Строка реализации — uint GridIndex = ComputeLightGridCellIndex(uint2(LocalPosition.x, LocalPosition.y), WaterDepth, 0);
129 Строка реализации — FCulledReflectionCapturesGridHeader CulledReflectionCapturesGridHeader = GetCulledReflectionCapturesGridHeader(GridIndex);
130 Строка реализации — uint NumCulledReflectionCaptures = CulledReflectionCapturesGridHeader.NumReflectionCaptures;
131 Строка реализации — uint CaptureDataStartIndex = CulledReflectionCapturesGridHeader.DataStartIndex;
132 Директива препроцессора — #else
133 Строка реализации — uint NumCulledReflectionCaptures = 0;
134 Строка реализации — uint CaptureDataStartIndex = 0;
135 Директива препроцессора — #endif
138 Строка реализации — float3 N = WorldNormal;
139 Строка реализации — float3 V = -CameraToPixel;
140 Строка реализации — float3 R = 2 * dot(V, N) * N - V;
141 Строка реализации — float NoV = saturate(dot(N, V));
143 Строка реализации — R = GetOffSpecularPeakReflectionDir(N, R, SafeRoughness);
144 Строка реализации — const bool bCompositeSkylight = true;
145 Строка реализации — Reflection += View.PreExposure * CompositeReflectionCapturesAndSkylightTWS(
146 Строка реализации — 1,
147 Строка реализации — TranslatedWorldPosition,
148 Строка реализации — R,
149 Строка реализации — SafeRoughness,
150 Строка реализации — IndirectIrradiance,
151 Строка реализации — IndirectSpecularOcclusion,
152 Строка реализации — ExtraIndirectSpecular,
153 Строка реализации — NumCulledReflectionCaptures,
154 Строка реализации — CaptureDataStartIndex,
155 Строка реализации — 0,
156 Строка реализации — bCompositeSkylight);
159 Строка реализации — float4 SSR = Texture2DSample(ScreenSpaceReflectionsTexture, ScreenSpaceReflectionsSampler, BufferUV);
160 Строка реализации — Reflection = SSR.rgb + Reflection * (1 - SSR.a);
162 Строка реализации — const float3 BSDFCoverage = 1.0f;	// Since the SLW BSDF is always isolated and composited onto the Substrate material buffer, this is assumed to be 1 here.
165 Строка реализации — float3 EnvBrdfValue = BSDFCoverage * EnvBRDF(F0, SafeRoughness, saturate(NoV));
167 Директива препроцессора — #else // SUBSTRATE_GBUFFER_FORMAT==1
170 Строка реализации — FGBufferData GBuffer = GetGBufferDataFromSceneTextures(BufferUV);
171 Строка реализации — uint ShadingModelID = GBuffer.ShadingModelID;
173 Условие в исходнике — if (ShadingModelID == SHADINGMODELID_SINGLELAYERWATER)
175 Строка реализации — float WaterDepth = GBuffer.Depth;
176 Строка реализации — const float2 SceneNoWaterUV = clamp(BufferUV, SceneNoWaterMinMaxUV.xy, SceneNoWaterMinMaxUV.zw);
178 Строка реализации — float OpaqueDeviceZ;
179 Строка реализации — float OpaqueDepth;
180 Строка реализации — float4 WeightsDummy;
181 Строка реализации — float4 RefractionMaskDummy;
182 Строка реализации — SampleSceneDepthWithoutWaterBilateral(SceneNoWaterDepthTexture, SceneNoWaterDepthSampler, SceneNoWaterUV, SceneNoWaterTextureSize, SceneNoWaterInvTextureSize, WaterDepth, OpaqueDeviceZ, OpaqueDepth, WeightsDummy, RefractionMaskDummy);
184 Строка реализации — float DeltaDepth = CameraIsUnderWater ? WaterDepth : OpaqueDepth - WaterDepth;	// Inverted depth
185 Условие в исходнике — if (DeltaDepth > 0.0)
188 Строка реализации — float3 Reflection = 0.0f;
191 Строка реализации — const float3 TranslatedWorldPosition = mul(float4(GetScreenPositionForProjectionType(ScreenPosition, GBuffer.Depth), GBuffer.Depth, 1), View.ScreenToTranslatedWorld).xyz;
192 Строка реализации — float IndirectIrradiance = 0.0;// GBuffer.IndirectIrradiance;
193 Строка реализации — float IndirectSpecularOcclusion = 1.0f;
194 Строка реализации — float3 ExtraIndirectSpecular = 0;
197 Директива препроцессора — #if FEATURE_LEVEL >= FEATURE_LEVEL_SM5
198 Строка реализации — float2 LocalPosition = SvPosition.xy - View.ViewRectMin.xy;
200 Строка реализации — uint GridIndex = ComputeLightGridCellIndex(uint2(LocalPosition.x, LocalPosition.y), WaterDepth, 0);
202 Строка реализации — FCulledReflectionCapturesGridHeader CulledReflectionCapturesGridHeader = GetCulledReflectionCapturesGridHeader(GridIndex);
203 Строка реализации — uint NumCulledReflectionCaptures = CulledReflectionCapturesGridHeader.NumReflectionCaptures;
204 Строка реализации — uint CaptureDataStartIndex = CulledReflectionCapturesGridHeader.DataStartIndex;
205 Директива препроцессора — #else
206 Строка реализации — uint NumCulledReflectionCaptures = 0;
207 Строка реализации — uint CaptureDataStartIndex = 0;
208 Директива препроцессора — #endif
211 Строка реализации — float3 N = GBuffer.WorldNormal;
212 Строка реализации — float3 V = -GetCameraVectorFromTranslatedWorldPosition(TranslatedWorldPosition);
213 Строка реализации — float3 R = 2 * dot(V, N) * N - V;
214 Строка реализации — float NoV = saturate(dot(N, V));
216 Строка реализации — R = GetOffSpecularPeakReflectionDir(N, R, GBuffer.Roughness);
217 Строка реализации — const bool bCompositeSkylight = true;
218 Строка реализации — Reflection += View.PreExposure * CompositeReflectionCapturesAndSkylightTWS(
219 Строка реализации — 1,
220 Строка реализации — TranslatedWorldPosition,
221 Строка реализации — R,
222 Строка реализации — GBuffer.Roughness,
223 Строка реализации — IndirectIrradiance,
224 Строка реализации — IndirectSpecularOcclusion,
225 Строка реализации — ExtraIndirectSpecular,
226 Строка реализации — NumCulledReflectionCaptures,
227 Строка реализации — CaptureDataStartIndex,
228 Строка реализации — 0,
229 Строка реализации — bCompositeSkylight);
232 Строка реализации — float4 SSR = Texture2DSample(ScreenSpaceReflectionsTexture, ScreenSpaceReflectionsSampler, BufferUV);
233 Строка реализации — Reflection = SSR.rgb + Reflection * (1 - SSR.a);
237 Строка реализации — float3 EnvBrdfValue = EnvBRDF(GBuffer.SpecularColor, GBuffer.Roughness, NoV);
239 Условие в исходнике — if (UseSeparatedMainDirLightTexture > 0.0f)
242 Строка реализации — SeparatedMainDirLightContribution = SeparatedMainDirLightTexture[PixelPos].rgb;
245 Директива препроцессора — #endif // SUBSTRATE_GBUFFER_FORMAT==1
247 Строка реализации — Reflection *= EnvBrdfValue;
250 Строка реализации — const float ShoreOpacity = saturate(DeltaDepth * 0.02f);
251 Строка реализации — Reflection.rgb *= ShoreOpacity;
254 Условие в исходнике — if (CameraIsUnderWater)
256 Строка реализации — TransmittanceToScene *= 1.0 - EnvBrdfValue;
259 Строка реализации — float3 WaterMediumScattering = 0.0f;
260 Строка реализации — float3 WaterMediumTransmittance = float3(0.1, 0.1, 0.8);
262 Строка реализации — Reflection *= WaterMediumTransmittance;
263 Строка реализации — TransmittanceToScene *= WaterMediumTransmittance;
266 Строка реализации — Output.LuminanceTransmittance = float4(Reflection + SeparatedMainDirLightContribution, dot(OneThird3, TransmittanceToScene));
268 Альтернативная ветвь — else
270 Строка реализации — Output.Clip = -1.0f;
273 Альтернативная ветвь — else
275 Строка реализации — Output.Clip = -1.0f;
278 Возвращает — return Output;
```

<a id="sym-928679"></a>

## DoesPixelContainWater

Shaders/Private/SingleLayerWaterComposite.usf, строка 299 · function

```
bool DoesPixelContainWater(uint2 PixelPos)
```

AST с фрагментами · строки 299–315

```
301 Ветка препроцессора — #if USE_WATER_PRE_PASS_STENCIL
302   Объявляет — uint Stencil = WaterDepthStencilTexture.Load(uint3(PixelPos, 0))
302   Операция — STENCIL_COMPONENT_SWIZZLE
303   Возвращает (Stencil & 1U) != 0U
304   Ветка препроцессора — #else // !USE_WATER_PRE_PASS_STENCIL
305     Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1
306       Объявляет — FSubstrateAddressing SubstrateAddressing = GetSubstratePixelDataByteOffset(PixelPos, uint2(View.BufferSizeAndInvSize.xy), Substrate.MaxBytesPerPixel);
307       Объявляет — FSubstratePixelHeader SubstratePixelHeader = UnpackSubstrateHeaderIn(Substrate.MaterialTextureArray, SubstrateAddressing, Substrate.TopLayerTexture);
308       Возвращает (SubstratePixelHeader.ClosureCount > 0 && SubstratePixelHeader.IsSingleLayerWater())
309       Ветка препроцессора — #else
310         Объявляет — float2 BufferUV = (PixelPos + 0.5f) * View.BufferSizeAndInvSize.zw;
311         Объявляет — FGBufferData GBuffer = GetGBufferDataFromSceneTextures(BufferUV);
312         Возвращает (GBuffer.ShadingModelID == SHADINGMODELID_SINGLELAYERWATER)
```

<a id="sym-928680"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/SingleLayerWaterComposite.usf, строка 363 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-928681"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/SingleLayerWaterComposite.usf, строка 370 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-928682"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/SingleLayerWaterComposite.usf, строка 380 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-928683"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/SingleLayerWaterComposite.usf, строка 386 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-928684"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/SingleLayerWaterComposite.usf, строка 391 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-928685"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/SingleLayerWaterComposite.usf, строка 400 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-928686"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/SingleLayerWaterComposite.usf, строка 405 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-928687"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/SingleLayerWaterComposite.usf, строка 410 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-928688"></a>

## HashBuildFroxelsFromDeviceZ

Shaders/Private/SingleLayerWaterComposite.usf, строка 442 · prototype

```
HashBuildFroxelsFromDeviceZ(DeviceZ,GroupThreadIndex,LocalLinearTileId,GroupTileOffset)
```

Вхождение вызова · строки 442–442

```
442 В теле другой функции вызывается HashBuildFroxelsFromDeviceZ(DeviceZ, GroupThreadIndex, LocalLinearTileId, GroupTileOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928689"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/SingleLayerWaterComposite.usf, строка 496 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-928690"></a>

## InterlockedAdd

Shaders/Private/SingleLayerWaterComposite.usf, строка 536 · prototype

```
InterlockedAdd(DrawIndirectDataUAV[1],NumTilesInWave)
```

Вхождение вызова · строки 536–536

```
536 В теле другой функции вызывается InterlockedAdd(DrawIndirectDataUAV[1], NumTilesInWave). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928691"></a>

## InterlockedAdd

Shaders/Private/SingleLayerWaterComposite.usf, строка 538 · prototype

```
InterlockedAdd(DispatchIndirectDataUAV[0],NumTilesInWave,GlobalTileOffset)
```

Вхождение вызова · строки 538–538

```
538 В теле другой функции вызывается InterlockedAdd(DispatchIndirectDataUAV[0], NumTilesInWave, GlobalTileOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928692"></a>

## InterlockedAdd

Shaders/Private/SingleLayerWaterComposite.usf, строка 557 · prototype

```
InterlockedAdd(DispatchClearIndirectDataUAV[0],NumTilesInWave,GlobalTileOffset)
```

Вхождение вызова · строки 557–557

```
557 В теле другой функции вызывается InterlockedAdd(DispatchClearIndirectDataUAV[0], NumTilesInWave, GlobalTileOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928693"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/SingleLayerWaterComposite.usf, строка 581 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-928694"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/SingleLayerWaterComposite.usf, строка 644 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-928695"></a>

## InterlockedAdd

Shaders/Private/SingleLayerWaterComposite.usf, строка 650 · prototype

```
InterlockedAdd(DrawIndirectDataUAV[1],SharedNumTiles)
```

Вхождение вызова · строки 650–650

```
650 В теле другой функции вызывается InterlockedAdd(DrawIndirectDataUAV[1], SharedNumTiles). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928696"></a>

## InterlockedAdd

Shaders/Private/SingleLayerWaterComposite.usf, строка 652 · prototype

```
InterlockedAdd(DispatchIndirectDataUAV[0],SharedNumTiles,SharedGlobalTileOffset)
```

Вхождение вызова · строки 652–652

```
652 В теле другой функции вызывается InterlockedAdd(DispatchIndirectDataUAV[0], SharedNumTiles, SharedGlobalTileOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928697"></a>

## InterlockedAdd

Shaders/Private/SingleLayerWaterComposite.usf, строка 658 · prototype

```
InterlockedAdd(DispatchClearIndirectDataUAV[0],SharedNumClearTiles,SharedGlobalClearTileOffset)
```

Вхождение вызова · строки 658–658

```
658 В теле другой функции вызывается InterlockedAdd(DispatchClearIndirectDataUAV[0], SharedNumClearTiles, SharedGlobalClearTileOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928698"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/SingleLayerWaterComposite.usf, строка 662 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-928699"></a>

## UnpackWaterRefractionMask

Shaders/Private/SingleLayerWaterRefractionCulling.usf, строка 83 · prototype

```
UnpackWaterRefractionMask(PackedRefractionMask,bIsWater,RefractionMask)
```

Вхождение вызова · строки 83–83

```
83 В теле другой функции вызывается UnpackWaterRefractionMask(PackedRefractionMask, bIsWater, RefractionMask). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928700"></a>

## SampleSceneColorWithoutWaterBilateral

Shaders/Private/SingleLayerWaterShading.ush, строка 24 · function

```
float3 SampleSceneColorWithoutWaterBilateral(Texture2D Tex,SamplerState TexSampler,float2 UV,float4 Weights)
```

AST · строки 24–35

```
26 Объявляет — const float4 Red = Tex.GatherRed(TexSampler, UV);
27 Объявляет — const float4 Green = Tex.GatherGreen(TexSampler, UV);
28 Объявляет — const float4 Blue = Tex.GatherBlue(TexSampler, UV);
30 Объявляет — float3 BehindWaterSceneLuminance = float3(dot(Red, Weights), dot(Green, Weights), dot(Blue, Weights));
34 Возвращает BehindWaterSceneLuminance
```

<a id="sym-928701"></a>

## EvaluateWaterVolumeLighting

Shaders/Private/SingleLayerWaterShading.ush, строка 45 · function

```
WaterVolumeLightingOutput EvaluateWaterVolumeLighting(FMaterialPixelParameters MaterialParameters,FPixelMaterialInputs PixelMaterialInputs,ViewState ResolvedView,float DirectionalLightShadow,Texture2D SceneDepthWithoutSingleLayerWaterTexture,SamplerState SceneDepthWithoutSingleLayerWaterSampler,float2 SceneDepthWithoutSingleLayerWaterTextureSize,float2 SceneDepthWithoutSingleLayerWaterTextureInvSize,Texture2D SceneColorWithoutSingleLayerWaterTexture,SamplerState SceneColorWithoutSingleLayerWaterSampler,float2 SceneWithoutSingleLayerWaterMinUV,float2 SceneWithoutSingleLayerWaterMaxUV,Texture2D RefractionMaskTexture,float Specular,const float4 DistortionParams,float3 SunIlluminance,float3 AmbiantIlluminance,float3 EnvBrdf,bool bCameraIsUnderWater,float WaterVisibility,uint EyeIndex,bool bSeparateMainDirLight,inout float3 SeparatedWaterMainDirLightScatteredLuminance,in float3 LightFunctionColor=1.0f)
```

AST с фрагментами · строки 45–244

```
67 Объявляет — WaterVolumeLightingOutput Output;
68 Записывает в Output.Luminance значение 0.0f
69 Записывает в Output.WaterToSceneTransmittance значение 1.0f
70 Записывает в Output.WaterToSceneToLightTransmittance значение 1.0f
72 Объявляет — float2 ViewportUV = MaterialParameters.ViewBufferUV;
74 Если (WaterVisibility > 0.0f)
76   Объявляет — float WaterSurfaceSceneDepth = GetPixelDepth(MaterialParameters);
77   Ветка препроцессора — #if SINGLE_LAYER_WATER_MOBILE_SHADING
79     Ветка препроцессора — #if SINGLE_LAYER_WATER_SHADING_QUALITY == SINGLE_LAYER_WATER_SHADING_QUALITY_MOBILE_WITH_DEPTH_TEXTURE
80       Объявляет — float BehindWaterSceneDeviceZ;
81       Объявляет — float BehindWaterSceneDepth;
82       Объявляет — float4 BehindWaterSceneColorWeights;
83       Объявляет — float4 DummyRefractionMask;
84       Вызывает SampleSceneDepthWithoutWaterBilateral(SceneDepthWithoutSingleLayerWaterTexture, SceneDepthWithoutSingleLayerWaterSampler, ViewportUV, SceneDepthWithoutSingleLayerWaterTextureSize, SceneDepthWithoutSingleLayerWaterTextureInvSize, WaterSurfaceSceneDepth, BehindWaterSceneDeviceZ, BehindWaterSceneDepth, BehindWaterSceneColorWeights, DummyRefractionMask)
87       Ветка препроцессора — #else
88         Объявляет — float BehindWaterSceneDeviceZ = LookupDeviceZ(ViewportUV);
89         Объявляет — float BehindWaterSceneDepth = ConvertFromDeviceZ(BehindWaterSceneDeviceZ);
92     Объявляет — float2 BehindWaterUV = ViewportUV;
94     Ветка препроцессора — #else // !SINGLE_LAYER_WATER_MOBILE_SHADING
96       Объявляет — float IorWater = DielectricF0ToIor(DielectricSpecularToF0(Specular));
98       Записывает в ViewportUV значение clamp(ViewportUV, SceneWithoutSingleLayerWaterMinUV, SceneWithoutSingleLayerWaterMaxUV)
101       Объявляет — float PixelBehindWaterSceneDeviceZ;
102       Объявляет — float PixelBehindWaterSceneDepth;
103       Объявляет — float4 PixelSceneColorWeights;
104       Объявляет — float4 PixelRefractionMask;
105       Вызывает SampleSceneDepthWithoutWaterBilateral(SceneDepthWithoutSingleLayerWaterTexture, SceneDepthWithoutSingleLayerWaterSampler, ViewportUV, SceneDepthWithoutSingleLayerWaterTextureSize, SceneDepthWithoutSingleLayerWaterTextureInvSize, WaterSurfaceSceneDepth, #if SINGLE_LAYER_WATER_REFRACTION_MASK_AVAILABLE RefractionMaskTexture, #endif PixelBehindWaterSceneDeviceZ, PixelBehindWaterSceneDepth, PixelSceneColorWeights, PixelRefractionMask)
113       Объявляет — FMaterialRefractionData RefractionData = GetMaterialRefraction(PixelMaterialInputs);
114       Объявляет — float2 BufferUVDistortion = ComputeBufferUVDistortion( MaterialParameters, PixelMaterialInputs, ResolvedView, MaterialParameters.WorldNormal, IorWater, DistortionParams, ViewportUV, RefractionData, false, EyeIndex);
118       Вызывает PostProcessUVDistortion(MaterialParameters, PixelMaterialInputs, PixelBehindWaterSceneDepth, BufferUVDistortion, RefractionData)
120       Обновляет BufferUVDistortion операцией *= с saturate((PixelBehindWaterSceneDepth - WaterSurfaceSceneDepth) * 1.0 / 30.0f)
121       Объявляет — const float2 DistortedUV = clamp(ViewportUV + BufferUVDistortion, SceneWithoutSingleLayerWaterMinUV, SceneWithoutSingleLayerWaterMaxUV);
124       Объявляет — float DistortedSceneDeviceZ;
125       Объявляет — float DistortedSceneDepth;
126       Объявляет — float4 DistortedSceneColorWeights;
127       Объявляет — float4 DistortedRefractionMask;
128       Вызывает SampleSceneDepthWithoutWaterBilateral(SceneDepthWithoutSingleLayerWaterTexture, SceneDepthWithoutSingleLayerWaterSampler, DistortedUV, SceneDepthWithoutSingleLayerWaterTextureSize, SceneDepthWithoutSingleLayerWaterTextureInvSize, WaterSurfaceSceneDepth, #if SINGLE_LAYER_WATER_REFRACTION_MASK_AVAILABLE RefractionMaskTexture, #endif DistortedSceneDeviceZ, DistortedSceneDepth, DistortedSceneColorWeights, DistortedRefractionMask)
136       Объявляет — float BehindWaterSceneDepth;
137       Объявляет — float BehindWaterSceneDeviceZ;
138       Объявляет — float4 BehindWaterSceneColorWeights;
139       Объявляет — float2 BehindWaterUV;
140       Если (all(DistortedSceneColorWeights == 0.0f))
142         Записывает в BehindWaterSceneDepth значение PixelBehindWaterSceneDepth
143         Записывает в BehindWaterSceneDeviceZ значение PixelBehindWaterSceneDeviceZ
144         Записывает в BehindWaterSceneColorWeights значение PixelSceneColorWeights * PixelRefractionMask
145         Записывает в BehindWaterUV значение ViewportUV
147       Иначе
149         Записывает в BehindWaterSceneDepth значение DistortedSceneDepth
150         Записывает в BehindWaterSceneDeviceZ значение DistortedSceneDeviceZ
151         Записывает в BehindWaterSceneColorWeights значение DistortedSceneColorWeights * DistortedRefractionMask
152         Записывает в BehindWaterUV значение DistortedUV
158   Записывает в BehindWaterSceneDeviceZ значение max(0.000000000001f, BehindWaterSceneDeviceZ)
160   Объявляет — const float WaterVolumeDepth = bCameraIsUnderWater ? WaterSurfaceSceneDepth : max(0.0f, BehindWaterSceneDepth - WaterSurfaceSceneDepth);
162   Ветка препроцессора — #if SUBSTRATE_INLINE_SINGLELAYERWATER
163     Вызывает MaterialParameters.SubstrateTree.BSDFs[0].SubstrateSanitizeBSDF()
164     Объявляет — FSubstrateBSDF SLWBSDF = MaterialParameters.SubstrateTree.BSDFs[0];
165     Объявляет — const float3 Albedo = SLW_WATERALBEDO(SLWBSDF);
166     Объявляет — const float3 ExtinctionCoeff = SLW_WATEREXTINCTION(SLWBSDF);
167     Объявляет — const float3 ScatteringCoeff = Albedo * ExtinctionCoeff;
168     Объявляет — const float3 AbsorptionCoeff = max(0.0, ExtinctionCoeff - ScatteringCoeff);
169     Объявляет — const float PhaseG = SLW_WATERPHASEG(SLWBSDF);
171     Объявляет — float3 ColorScaleBehindWater = lerp(1.0f, SLW_COLORSCALEBEHINDWATER(SLWBSDF), saturate(WaterVolumeDepth * 0.02f));
172     Ветка препроцессора — #else
173       Объявляет — const float3 ScatteringCoeff = max(0.0f, DFDemote(GetSingleLayerWaterMaterialOutput0(MaterialParameters)));
174       Объявляет — const float3 AbsorptionCoeff = max(0.0f, DFDemote(GetSingleLayerWaterMaterialOutput1(MaterialParameters)));
175       Объявляет — const float PhaseG = clamp(DFDemote(GetSingleLayerWaterMaterialOutput2(MaterialParameters).x), -1.0f, 1.0f);
177       Объявляет — float3 ColorScaleBehindWater = lerp(1.0f, max(0.0f, DFDemote(GetSingleLayerWaterMaterialOutput3(MaterialParameters))), saturate(WaterVolumeDepth * 0.02f));
178       Объявляет — const float3 ExtinctionCoeff = ScatteringCoeff + AbsorptionCoeff;
179       Объявляет — const float3 Albedo = ScatteringCoeff / max(ExtinctionCoeff, 1e-7f);
184   Объявляет — const float3 ExtinctionCoeffSafe = max(ExtinctionCoeff, 1e-5);
186   Объявляет — float DirLightPhaseValue = 0.0f;
188   Ветка препроцессора — #if SINGLE_LAYER_WATER_MOBILE_SHADING
189     Записывает в DirLightPhaseValue значение IsotropicPhase()
190     Ветка препроцессора — #else
191       Объявляет — float IorFrom = 1.0f;
192       Объявляет — const float relativeIOR = IorFrom / IorWater;
193       Объявляет — float3 UnderWaterRayDir = 0.0f;
194       Если (WaterRefract(MaterialParameters.CameraVector, MaterialParameters.WorldNormal, relativeIOR, UnderWaterRayDir))
196         Записывает в DirLightPhaseValue значение SchlickPhase(PhaseG, dot(-ResolvedView.DirectionalLightDirection.xyz, UnderWaterRayDir))
204   Объявляет — const float3 BehindWaterSceneWorldPos = SvPositionToResolvedTranslatedWorld(float4(MaterialParameters.SvPosition.xy, BehindWaterSceneDeviceZ, 1.0));
205   Объявляет — const float DistanceFromScenePixelToWaterTop = max(0.0, (GetTranslatedWorldPosition(MaterialParameters).z - BehindWaterSceneWorldPos.z));
206   Объявляет — const float3 MeanTransmittanceToLightSources = exp(-DistanceFromScenePixelToWaterTop * ExtinctionCoeff);
208   Ветка препроцессора — #if SINGLE_LAYER_WATER_MOBILE_SHADING
209     Объявляет — const float3 BehindWaterSceneLuminance = 0.0f;
210     Ветка препроцессора — #else
211       Объявляет — float3 BehindWaterSceneLuminance = SampleSceneColorWithoutWaterBilateral(SceneColorWithoutSingleLayerWaterTexture, SceneColorWithoutSingleLayerWaterSampler, BehindWaterUV, BehindWaterSceneColorWeights);
212       Обновляет BehindWaterSceneLuminance операцией *= с MeanTransmittanceToLightSources * ResolvedView.OneOverPreExposure
215   Объявляет — float3 SunScattLuminance = DirLightPhaseValue * SunIlluminance;
216   Объявляет — float3 AmbScattLuminance = IsotropicPhase() * AmbiantIlluminance;
218   Объявляет — const float MainDirLightFactor = bSeparateMainDirLight ? 0.0f : 1.0f;
219   Объявляет — const float SeparatedMainDirLightFactor = bSeparateMainDirLight ? 1.0f : 0.0f;
221   Объявляет — const float3 OpticalDepth = ExtinctionCoeff * WaterVolumeDepth;
222   Объявляет — float3 Transmittance = exp(-OpticalDepth);
223   Объявляет — float3 IncomingLuminance = (AmbScattLuminance + SunScattLuminance * LightFunctionColor * DirectionalLightShadow * MainDirLightFactor);
225   Объявляет — float3 SafeScatteringAmount = saturate(ScatteringCoeff * (1.0f - Transmittance) / ExtinctionCoeffSafe);
226   Объявляет — float3 ScatteredLuminance = IncomingLuminance * SafeScatteringAmount;
229   Объявляет — float3 SeparatedIncomingLuminance = SunScattLuminance * LightFunctionColor * DirectionalLightShadow * SeparatedMainDirLightFactor;
231   Обновляет SeparatedWaterMainDirLightScatteredLuminance операцией += с SeparatedIncomingLuminance * SafeScatteringAmount * (bCameraIsUnderWater ? 1.0 : (1.0 - EnvBrdf)) * WaterVisibility
234   Обновляет ScatteredLuminance операцией *= с bCameraIsUnderWater ? 1.0 : (1.0 - EnvBrdf)
235   Обновляет Transmittance операцией *= с bCameraIsUnderWater ? (1.0 - EnvBrdf) : 1.0
238   Записывает в Output.Luminance значение WaterVisibility * (ScatteredLuminance + Transmittance * (BehindWaterSceneLuminance * ColorScaleBehindWater))
239   Записывает в Output.WaterToSceneTransmittance значение Transmittance
240   Записывает в Output.WaterToSceneToLightTransmittance значение Transmittance * MeanTransmittanceToLightSources
243 Возвращает Output
```

<a id="sym-928702"></a>

## GetKeyIndicesFromTime

Shaders/Private/Skinning/AnimBankEval.usf, строка 26 · function

```
FKeyIndices GetKeyIndicesFromTime(float Time,int KeyCount,float SequenceLength,float FramesPerSecond)
```

AST · строки 26–72

```
28 Объявляет — FKeyIndices Indices;
31 Если (Time <= 0.0f || KeyCount == 1)
33   Записывает в Indices.KeyIndex1 значение 0
34   Записывает в Indices.KeyIndex2 значение 0
35   Записывает в Indices.Alpha значение 0.0f
37 Иначе
37   Если (Time >= SequenceLength)
39     Записывает в Indices.KeyIndex1 значение KeyCount - 1
40     Записывает в Indices.KeyIndex2 значение 0
41     Записывает в Indices.Alpha значение 0.0f
43   Иначе
46     Если (FramesPerSecond <= 0.0f)
48       Объявляет — const int FrameCount = KeyCount - 1;
49       Записывает в FramesPerSecond значение FrameCount / SequenceLength
52     Объявляет — const float KeyPos = Time * FramesPerSecond;
55     Объявляет — int IntegerPart = int(KeyPos);
56     Обновляет IntegerPart операцией -= с ((float)IntegerPart > KeyPos)
57     Записывает в Indices.KeyIndex1 значение clamp(IntegerPart, 0, KeyCount - 1)
60     Записывает в Indices.Alpha значение KeyPos - (float)Indices.KeyIndex1
62     Записывает в Indices.KeyIndex2 значение Indices.KeyIndex1 + 1
65     Если (Indices.KeyIndex2 == KeyCount)
67       Записывает в Indices.KeyIndex2 значение Indices.KeyIndex1
71 Возвращает Indices
```

<a id="sym-928703"></a>

## StoreCompressedBoneTransform

Shaders/Private/Skinning/AnimBankEval.usf, строка 144 · prototype

```
StoreCompressedBoneTransform(TransformBuffer,OutputTransformOffset,TransformIndex,CurrentTransform)
```

Вхождение вызова · строки 144–144

```
144 В теле другой функции вызывается StoreCompressedBoneTransform(TransformBuffer, OutputTransformOffset, TransformIndex, CurrentTransform). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928704"></a>

## StoreCompressedBoneTransform

Shaders/Private/Skinning/AnimBankEval.usf, строка 149 · prototype

```
StoreCompressedBoneTransform(TransformBuffer,SecondaryOutputTransformOffset,TransformIndex,CurrentTransform)
```

Вхождение вызова · строки 149–149

```
149 В теле другой функции вызывается StoreCompressedBoneTransform(TransformBuffer, SecondaryOutputTransformOffset, TransformIndex, CurrentTransform). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928705"></a>

## LoadBoneRetargetingData

Shaders/Private/Skinning/AnimSequenceTransformProvider.usf, строка 38 · function

```
FBoneRetargetingData LoadBoneRetargetingData(ByteAddressBuffer Buffer,uint BaseOffset,uint Index)
```

AST · строки 38–43

```
40 Объявляет — uint Offset = BaseOffset + Index * (uint)sizeof(FBoneRetargetingData);
42 Возвращает Buffer.Load<FBoneRetargetingData>(Offset)
```

<a id="sym-928706"></a>

## LoadBoneTransformWithUniformScale

Shaders/Private/Skinning/AnimSequenceTransformProvider.usf, строка 45 · function

```
FBoneTransformWithUniformScale LoadBoneTransformWithUniformScale(StructuredBuffer<float4> Buffer,uint BaseIndex,uint Index)
```

AST · строки 45–71

```
47 Объявляет — FBoneTransformWithUniformScale Output;
49 Ветка препроцессора — #if HALF_PRECISION_SEQUENCES
50   Объявляет — float4 Packed = Buffer[BaseIndex + Index];
51   Записывает в Output.Rotation значение FQuat( f16tof32(asuint(Packed.x)), f16tof32(asuint(Packed.x) >> 16), f16tof32(asuint(Packed.y)), f16tof32(asuint(Packed.y) >> 16))
56   Записывает в Output.Location значение float3( f16tof32(asuint(Packed.z)), f16tof32(asuint(Packed.z) >> 16), f16tof32(asuint(Packed.w)))
60   Записывает в Output.Scale значение f16tof32(asuint(Packed.w) >> 16)
61   Ветка препроцессора — #else
62     Объявляет — const uint Float4Index = BaseIndex + Index * 2;
63     Объявляет — float4 D0 = Buffer[Float4Index];
64     Объявляет — float4 D1 = Buffer[Float4Index + 1];
65     Записывает в Output.Rotation значение FQuat(D0.x, D0.y, D0.z, D0.w)
66     Записывает в Output.Location значение float3(D1.x, D1.y, D1.z)
67     Записывает в Output.Scale значение D1.w
70 Возвращает Output
```

<a id="sym-928707"></a>

## StoreBoneTransformWithUniformScale

Shaders/Private/Skinning/AnimSequenceTransformProvider.usf, строка 73 · function

```
void StoreBoneTransformWithUniformScale(RWByteAddressBuffer Buffer,uint BaseOffset,uint Index,FBoneTransformWithUniformScale Transform)
```

AST · строки 73–79

```
75 Объявляет — uint Offset = BaseOffset + Index * (uint)sizeof(FBoneTransformWithUniformScale);
77 Вызывает Buffer.Store4(Offset, asuint(float4(Transform.Rotation)))
78 Вызывает Buffer.Store4(Offset + 16, asuint(float4(Transform.Location, Transform.Scale.x)))
```

<a id="sym-928708"></a>

## EvaluateAndRetargetBone

Shaders/Private/Skinning/AnimSequenceTransformProvider.usf, строка 81 · function

```
FBoneTransformWithUniformScale EvaluateAndRetargetBone(uint BoneIndex,uint SequenceTransformBufferOffset,uint RetargetingTransformBufferOffset,uint RetargetingDataBufferOffset,uint KeyIndex0,uint KeyIndex1,float Alpha,uint NumAnimBones)
```

AST · строки 81–158

```
91 Объявляет — FBoneRetargetingData RetargetingData = LoadBoneRetargetingData(RetargetingDataBuffer, RetargetingDataBufferOffset, BoneIndex);
93 Объявляет — const uint RetargetingTransformIndex = BoneIndex * (RetargetingData.bRequiresRefPoseRetarget ? 2 : 1);
94 Объявляет — const bool bIsRootBone = BoneIndex == 0;
96 Объявляет — FBoneTransformWithUniformScale RetargetingTransform = LoadBoneTransformWithUniformScale(SequenceTransformBuffer, RetargetingTransformBufferOffset, RetargetingTransformIndex);
98 Если (RetargetingData.AnimBoneIndex == INVALID_BONE_INDEX)
101   Возвращает RetargetingTransform
104 Объявляет — const uint KeyIndexA = RetargetingData.AnimBoneIndex + KeyIndex0 * NumAnimBones;
105 Объявляет — const uint KeyIndexB = RetargetingData.AnimBoneIndex + KeyIndex1 * NumAnimBones;
107 Объявляет — FBoneTransformWithUniformScale MeshLocalTransformA = LoadBoneTransformWithUniformScale(SequenceTransformBuffer, SequenceTransformBufferOffset, KeyIndexA);
108 Объявляет — FBoneTransformWithUniformScale MeshLocalTransformB = LoadBoneTransformWithUniformScale(SequenceTransformBuffer, SequenceTransformBufferOffset, KeyIndexB);
109 Объявляет — FBoneTransformWithUniformScale MeshLocalAnimTransform = BlendBoneTransformsWithUniformScale(MeshLocalTransformA, MeshLocalTransformB, Alpha);
111 Если (RetargetingData.bRequiresRefPoseRetarget && !bIsRootBone)
113   Объявляет — FBoneTransformWithUniformScale RefPoseData = LoadBoneTransformWithUniformScale(SequenceTransformBuffer, RetargetingTransformBufferOffset, RetargetingTransformIndex + 1);
116   Объявляет — FQuat Q0 = FQuat(RefPoseData.Rotation[0], RefPoseData.Rotation[1], RefPoseData.Rotation[2], RefPoseData.Rotation[3]);
119   Объявляет — FQuat Q1 = FQuat(RefPoseData.Location.x, RefPoseData.Location.y, RefPoseData.Location.z, RefPoseData.Scale);
121   Записывает в MeshLocalAnimTransform.Rotation значение QuatNormalize(QuatMultiply(QuatMultiply(Q0, MeshLocalAnimTransform.Rotation), Q1))
123   Если (RetargetingData.RetargetMode != RETARGET_MODE_SKELETON)
125     Записывает в MeshLocalAnimTransform.Location значение QuatRotateVector(Q0, MeshLocalAnimTransform.Location)
129 Выбор ветви — switch (RetargetingData.RetargetMode)
131   Ветка RETARGET_MODE_ANIMATION
132     Выходит из ближайшего цикла или switch — break;
134   Ветка RETARGET_MODE_SKELETON
135     Записывает в MeshLocalAnimTransform.Location значение RetargetingTransform.Location
136     Если (bIsRootBone)
138       Записывает в MeshLocalAnimTransform.Rotation значение RetargetingTransform.Rotation
140     Выходит из ближайшего цикла или switch — break;
142   Ветка RETARGET_MODE_ANIMATION_RELATIVE
143     Записывает в MeshLocalAnimTransform.Rotation значение QuatNormalize(QuatMultiply(MeshLocalAnimTransform.Rotation, RetargetingTransform.Rotation))
144     Обновляет MeshLocalAnimTransform.Location операцией += с RetargetingTransform.Location
145     Обновляет MeshLocalAnimTransform.Scale операцией *= с RetargetingTransform.Scale
146     Выходит из ближайшего цикла или switch — break;
148   Ветка RETARGET_MODE_ANIMATION_SCALED
149     Обновляет MeshLocalAnimTransform.Location операцией *= с RetargetingTransform.Scale
150     Выходит из ближайшего цикла или switch — break;
152   Ветка RETARGET_MODE_ORIENT_AND_SCALE
153     Записывает в MeshLocalAnimTransform.Location значение QuatRotateVector(RetargetingTransform.Rotation, MeshLocalAnimTransform.Location) * RetargetingTransform.Scale.x
154     Выходит из ближайшего цикла или switch — break;
157 Возвращает MeshLocalAnimTransform
```

<a id="sym-928709"></a>

## PackScaleWithParent

Shaders/Private/Skinning/AnimSequenceTransformProvider.usf, строка 163 · function

```
float PackScaleWithParent(float Value,uint ParentIndex)
```

AST · строки 163–166

```
165 Возвращает asfloat((f32tof16(Value) & 0xFFFF) | (ParentIndex << 16))
```

<a id="sym-928710"></a>

## UnpackScale

Shaders/Private/Skinning/AnimSequenceTransformProvider.usf, строка 168 · function

```
float UnpackScale(float Packed)
```

AST · строки 168–171

```
170 Возвращает f16tof32(asuint(Packed) & 0xFFFF)
```

<a id="sym-928711"></a>

## UnpackParentIndex

Shaders/Private/Skinning/AnimSequenceTransformProvider.usf, строка 173 · function

```
uint UnpackParentIndex(float Packed)
```

AST · строки 173–176

```
175 Возвращает asuint(Packed) >> 16
```

<a id="sym-928712"></a>

## StoreSharedTransform

Shaders/Private/Skinning/AnimSequenceTransformProvider.usf, строка 178 · function

```
void StoreSharedTransform(uint Index,FBoneTransformWithUniformScale Transform,uint ParentIndex)
```

AST · строки 178–182

```
180 Записывает в Transform.Scale значение PackScaleWithParent(Transform.Scale, ParentIndex)
181 Записывает в SharedTransform[Index] значение Transform
```

<a id="sym-928713"></a>

## LoadSharedTransform

Shaders/Private/Skinning/AnimSequenceTransformProvider.usf, строка 184 · function

```
FBoneTransformWithUniformScale LoadSharedTransform(uint Index)
```

AST · строки 184–189

```
186 Объявляет — FBoneTransformWithUniformScale T = SharedTransform[Index];
187 Записывает в T.Scale значение UnpackScale(T.Scale)
188 Возвращает T
```

<a id="sym-928714"></a>

## GetSharedParentIndex

Shaders/Private/Skinning/AnimSequenceTransformProvider.usf, строка 191 · function

```
uint GetSharedParentIndex(uint Index)
```

Возвращает результат UnpackParentIndex с аргументами SharedTransform[Index].Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает UnpackParentIndex(SharedTransform[Index].Scale)
```

<a id="sym-928715"></a>

## LoadBoneHierarchyData

Shaders/Private/Skinning/AnimSequenceTransformProvider.usf, строка 196 · function

```
FBoneHierarchyData LoadBoneHierarchyData(ByteAddressBuffer Buffer,uint BaseOffset,uint Index)
```

AST · строки 196–200

```
198 Объявляет — uint Offset = BaseOffset + Index * (uint)sizeof(FBoneHierarchyData);
199 Возвращает Buffer.Load<FBoneHierarchyData>(Offset)
```

<a id="sym-928716"></a>

## LoadBoneMaskWeight

Shaders/Private/Skinning/AnimSequenceTransformProvider.usf, строка 204 · function

```
float LoadBoneMaskWeight(FEvaluateLayerHeader Header,uint BoneIndex)
```

AST · строки 204–213

```
206 Если (!HasBoneMask(Header))
208   Возвращает 1.0f
211 Объявляет — uint BoneMaskOffset = GetBoneMaskOffset(Header);
212 Возвращает asfloat(BoneMaskBuffer.Load(BoneMaskOffset + BoneIndex * 4))
```

<a id="sym-928717"></a>

## EvaluateWeightedSamples

Shaders/Private/Skinning/AnimSequenceTransformProvider.usf, строка 215 · function

```
FBoneTransformWithUniformScale EvaluateWeightedSamples(uint BoneIndex,uint Offset,uint Count)
```

AST · строки 215–257

```
217 Объявляет — FSamplePoseData Sample = SamplePoseBuffer[Offset];
218 Объявляет — FBoneTransformWithUniformScale Result = EvaluateAndRetargetBone( BoneIndex, Sample.SequenceTransformBufferOffset, Sample.RetargetingTransformBufferOffset, Sample.RetargetingDataBufferOffset, Sample.KeyIndex0, Sample.KeyIndex1, Sample.Alpha, Sample.NumAnimBones);
225 Объявляет — float AccumulatedWeight = Sample.Weight;
227 Если (Count >= 2)
229   Записывает в Sample значение SamplePoseBuffer[Offset + 1]
230   Объявляет — FBoneTransformWithUniformScale Pose = EvaluateAndRetargetBone( BoneIndex, Sample.SequenceTransformBufferOffset, Sample.RetargetingTransformBufferOffset, Sample.RetargetingDataBufferOffset, Sample.KeyIndex0, Sample.KeyIndex1, Sample.Alpha, Sample.NumAnimBones);
237   Объявляет — float SampleWeight = Sample.Weight;
238   Записывает в Result значение BlendBoneTransformsWithUniformScale(Result, Pose, SampleWeight / (AccumulatedWeight + SampleWeight))
239   Обновляет AccumulatedWeight операцией += с SampleWeight
242 Если (Count >= 3)
244   Записывает в Sample значение SamplePoseBuffer[Offset + 2]
245   Объявляет — FBoneTransformWithUniformScale Pose = EvaluateAndRetargetBone( BoneIndex, Sample.SequenceTransformBufferOffset, Sample.RetargetingTransformBufferOffset, Sample.RetargetingDataBufferOffset, Sample.KeyIndex0, Sample.KeyIndex1, Sample.Alpha, Sample.NumAnimBones);
252   Объявляет — float SampleWeight = Sample.Weight;
253   Записывает в Result значение BlendBoneTransformsWithUniformScale(Result, Pose, SampleWeight / (AccumulatedWeight + SampleWeight))
256 Возвращает Result
```

<a id="sym-928718"></a>

## ConcatenateToGlobal

Shaders/Private/Skinning/AnimSequenceTransformProvider.usf, строка 259 · function

```
FBoneTransformWithUniformScale ConcatenateToGlobal(uint BoneIndex,uint SharedTransformOffset,uint InvGlobalRefPoseTransformBufferOffset)
```

AST · строки 259–275

```
264 Объявляет — FBoneTransformWithUniformScale GlobalTransform = LoadSharedTransform(SharedTransformOffset + BoneIndex);
266 Объявляет — uint ParentIndex = GetSharedParentIndex(SharedTransformOffset + BoneIndex);
267 Цикл с условием — while (ParentIndex != INVALID_BONE_INDEX)
269   Записывает в GlobalTransform значение MultiplyBoneTransformWithUniformScale(GlobalTransform, LoadSharedTransform(SharedTransformOffset + ParentIndex))
270   Записывает в ParentIndex значение GetSharedParentIndex(SharedTransformOffset + ParentIndex)
273 Объявляет — FBoneTransformWithUniformScale InvRefPose = LoadBoneTransformWithUniformScale(SequenceTransformBuffer, InvGlobalRefPoseTransformBufferOffset, BoneIndex);
274 Возвращает MultiplyBoneTransformWithUniformScale(InvRefPose, GlobalTransform)
```

<a id="sym-928719"></a>

## ScatterGlobalSpaceTransform

Shaders/Private/Skinning/AnimSequenceTransformProvider.usf, строка 277 · function

```
void ScatterGlobalSpaceTransform(uint DstTransformBufferOffset1,uint DstTransformBufferOffset2,uint TransformIndex,FBoneTransformWithUniformScale GlobalTransform)
```

AST · строки 277–286

```
279 Объявляет — float4x3 OutputMatrix = (float4x3)MatrixFromBoneTransformWithUniformScale(GlobalTransform);
280 Вызывает StoreCompressedBoneTransform(SkinningTransformBufferUAV, DstTransformBufferOffset1, TransformIndex, OutputMatrix)
282 Если (DstTransformBufferOffset1 != DstTransformBufferOffset2)
284   Вызывает StoreCompressedBoneTransform(SkinningTransformBufferUAV, DstTransformBufferOffset2, TransformIndex, OutputMatrix)
```

<a id="sym-928720"></a>

## StoreMeshSpaceLayerRotation

Shaders/Private/Skinning/AnimSequenceTransformProvider.usf, строка 290 · function

```
void StoreMeshSpaceLayerRotation(uint Index,FQuat Q,uint ParentIndex)
```

AST · строки 290–294

```
292 Записывает в SharedTransform[Index].Location значение float3(Q.x, Q.y, Q.z)
293 Записывает в SharedTransform[Index].Scale значение PackScaleWithParent(Q.w, ParentIndex)
```

<a id="sym-928721"></a>

## LoadMeshSpaceLayerRotation

Shaders/Private/Skinning/AnimSequenceTransformProvider.usf, строка 296 · function

```
FQuat LoadMeshSpaceLayerRotation(uint Index)
```

AST · строки 296–301

```
298 Объявляет — float3 XYZ = SharedTransform[Index].Location;
299 Объявляет — float W = UnpackScale(SharedTransform[Index].Scale);
300 Возвращает FQuat(XYZ.x, XYZ.y, XYZ.z, W)
```

<a id="sym-928722"></a>

## BlendMeshSpaceOverride

Shaders/Private/Skinning/AnimSequenceTransformProvider.usf, строка 311 · function

```
FMeshSpaceBlendResult BlendMeshSpaceOverride(FBoneTransformWithUniformScale LayerPose,FBoneTransformWithUniformScale Result,uint BoneIndex,uint SharedOffset,float EffectiveWeight)
```

AST · строки 311–345

```
318 Объявляет — uint SharedIndex = SharedOffset + BoneIndex;
319 Объявляет — FQuat BaseLocal = SharedTransform[SharedIndex].Rotation;
320 Объявляет — FQuat LayerLocal = LoadMeshSpaceLayerRotation(SharedIndex);
321 Объявляет — FQuat BaseParentGlobal = QuatIdentity();
322 Объявляет — FQuat LayerParentGlobal = QuatIdentity();
324 Объявляет — uint ParentIndex = GetSharedParentIndex(SharedIndex);
326 Объявляет — uint WalkIndex = ParentIndex;
327 Цикл с условием — while (WalkIndex != INVALID_BONE_INDEX)
329   Объявляет — uint ParentSharedIndex = SharedOffset + WalkIndex;
330   Записывает в BaseParentGlobal значение QuatMultiply(SharedTransform[ParentSharedIndex].Rotation, BaseParentGlobal)
331   Записывает в LayerParentGlobal значение QuatMultiply(LoadMeshSpaceLayerRotation(ParentSharedIndex), LayerParentGlobal)
332   Записывает в WalkIndex значение GetSharedParentIndex(ParentSharedIndex)
335 Объявляет — FQuat BaseGlobal = QuatMultiply(BaseParentGlobal, BaseLocal);
336 Объявляет — FQuat LayerGlobal = QuatMultiply(LayerParentGlobal, LayerLocal);
337 Объявляет — FQuat BlendedGlobal = QuatNormalize(QuatSlerpApproximate(BaseGlobal, LayerGlobal, EffectiveWeight));
339 Объявляет — FMeshSpaceBlendResult Out;
340 Записывает в Out.BlendedGlobal значение BlendedGlobal
341 Записывает в Out.ParentIndex значение ParentIndex
342 Записывает в Out.Location значение lerp(Result.Location, LayerPose.Location, EffectiveWeight)
343 Записывает в Out.Scale значение lerp(Result.Scale, LayerPose.Scale, EffectiveWeight)
344 Возвращает Out
```

<a id="sym-928723"></a>

## BlendMeshSpaceAdditive

Shaders/Private/Skinning/AnimSequenceTransformProvider.usf, строка 347 · function

```
FMeshSpaceBlendResult BlendMeshSpaceAdditive(FBoneTransformWithUniformScale LayerPose,FBoneTransformWithUniformScale Result,uint BoneIndex,uint SharedOffset,float EffectiveWeight)
```

AST · строки 347–378

```
354 Объявляет — uint SharedIndex = SharedOffset + BoneIndex;
355 Объявляет — FQuat BaseGlobal = SharedTransform[SharedIndex].Rotation;
356 Объявляет — FQuat BaseParentGlobal = QuatIdentity();
358 Объявляет — uint ParentIndex = GetSharedParentIndex(SharedIndex);
360 Объявляет — uint WalkIndex = ParentIndex;
361 Цикл с условием — while (WalkIndex != INVALID_BONE_INDEX)
363   Записывает в BaseParentGlobal значение QuatMultiply(SharedTransform[SharedOffset + WalkIndex].Rotation, BaseParentGlobal)
364   Записывает в WalkIndex значение GetSharedParentIndex(SharedOffset + WalkIndex)
367 Записывает в BaseGlobal значение QuatMultiply(BaseParentGlobal, BaseGlobal)
369 Объявляет — FQuat WeightedDelta = QuatSlerpApproximate(QuatIdentity(), LayerPose.Rotation, EffectiveWeight);
370 Объявляет — FQuat BlendedGlobal = QuatNormalize(QuatMultiply(WeightedDelta, BaseGlobal));
372 Объявляет — FMeshSpaceBlendResult Out;
373 Записывает в Out.BlendedGlobal значение BlendedGlobal
374 Записывает в Out.ParentIndex значение ParentIndex
375 Записывает в Out.Location значение Result.Location + LayerPose.Location * EffectiveWeight
376 Записывает в Out.Scale значение Result.Scale * lerp(1.0, LayerPose.Scale, EffectiveWeight)
377 Возвращает Out
```

<a id="sym-928724"></a>

## StoreSharedTransform

Shaders/Private/Skinning/AnimSequenceTransformProvider.usf, строка 488 · prototype

```
StoreSharedTransform(SharedIndex,Result,BoneParentIndex)
```

Вхождение вызова · строки 488–488

```
488 В теле другой функции вызывается StoreSharedTransform(SharedIndex, Result, BoneParentIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928725"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Skinning/AnimSequenceTransformProvider.usf, строка 496 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-928726"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Skinning/AnimSequenceTransformProvider.usf, строка 514 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-928727"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Skinning/AnimSequenceTransformProvider.usf, строка 529 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-928728"></a>

## StoreSharedTransform

Shaders/Private/Skinning/AnimSequenceTransformProvider.usf, строка 536 · prototype

```
StoreSharedTransform(SharedIndex,Result,BoneParentIndex)
```

Вхождение вызова · строки 536–536

```
536 В теле другой функции вызывается StoreSharedTransform(SharedIndex, Result, BoneParentIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928729"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Skinning/AnimSequenceTransformProvider.usf, строка 538 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-928730"></a>

## ScatterGlobalSpaceTransform

Shaders/Private/Skinning/AnimSequenceTransformProvider.usf, строка 546 · prototype

```
ScatterGlobalSpaceTransform(DstTransformBufferOffset1,DstTransformBufferOffset2,BoneTransformIndex,GlobalTransform)
```

Вхождение вызова · строки 546–549

```
546 В теле другой функции вызывается ScatterGlobalSpaceTransform( DstTransformBufferOffset1, DstTransformBufferOffset2, BoneTransformIndex, GlobalTransform). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928731"></a>

## Store4

Shaders/Private/Skinning/CopyPreviousTransforms.usf, строка 55 · prototype

```
DstTransformBuffer. Store4(DstOffset,Data0)
```

Реализация для этой записи пока не установлена.

<a id="sym-928732"></a>

## LoadRefPoseMatrix

Shaders/Private/Skinning/ResolveAttachments.usf, строка 15 · function

```
float4x4 LoadRefPoseMatrix(FResolveAttachmentBlockHeader Header)
```

AST · строки 15–23

```
17 Объявляет — float4 Row0 = float4(Header.BoneRefPoseRow0[0], Header.BoneRefPoseRow0[1], Header.BoneRefPoseRow0[2], Header.BoneRefPoseRow0[3]);
18 Объявляет — float4 Row1 = float4(Header.BoneRefPoseRow1[0], Header.BoneRefPoseRow1[1], Header.BoneRefPoseRow1[2], Header.BoneRefPoseRow1[3]);
19 Объявляет — float4 Row2 = float4(Header.BoneRefPoseRow2[0], Header.BoneRefPoseRow2[1], Header.BoneRefPoseRow2[2], Header.BoneRefPoseRow2[3]);
20 Объявляет — float3x4 Packed = float3x4(Row0, Row1, Row2);
21 Объявляет — float4x3 Unpacked = transpose(Packed);
22 Возвращает float4x4(float4(Unpacked[0], 0), float4(Unpacked[1], 0), float4(Unpacked[2], 0), float4(Unpacked[3], 1))
```

<a id="sym-928733"></a>

## LoadLocalOffsetMatrix

Shaders/Private/Skinning/ResolveAttachments.usf, строка 25 · function

```
float4x4 LoadLocalOffsetMatrix(FResolveAttachmentBlockHeader Header)
```

AST · строки 25–36

```
27 Объявляет — FQuat Quat = FQuat( Header.LocalOffsetRotation[0], Header.LocalOffsetRotation[1], Header.LocalOffsetRotation[2], Header.LocalOffsetRotation[3]);
33 Объявляет — float3 Trans = float3(Header.LocalOffsetTranslation[0], Header.LocalOffsetTranslation[1], Header.LocalOffsetTranslation[2]);
35 Возвращает MatrixFromBoneTransform(MakeBoneTransform(Quat, Trans))
```

<a id="sym-928734"></a>

## ComposeBoneAttachmentTransform

Shaders/Private/Skinning/ResolveAttachments.usf, строка 40 · function

```
float4x4 ComposeBoneAttachmentTransform(uint BoneBase,float4x4 RefPoseMatrix,float4x4 LocalOffsetMatrix,float4x4 ParentLocalToWorld,float3 PositionHigh,uint BoneIndex)
```

AST · строки 40–62

```
48 Объявляет — float4x4 Bone;
49 Если (BoneIndex != 0xFFFF)
51   Объявляет — float4x3 SkinMatrix = LoadCompressedBoneTransform(SkinningTransformBuffer, 0, BoneBase + BoneIndex);
52   Записывает в Bone значение mul(RefPoseMatrix, float4x4(float4(SkinMatrix[0], 0), float4(SkinMatrix[1], 0), float4(SkinMatrix[2], 0), float4(SkinMatrix[3], 1)))
54 Иначе
56   Записывает в Bone значение RefPoseMatrix
59 Объявляет — float4x4 Result = mul(mul(LocalOffsetMatrix, Bone), ParentLocalToWorld);
60 Обновляет Result[3].xyz операцией -= с PositionHigh
61 Возвращает Result
```

<a id="sym-928735"></a>

## GetBoneColor

Shaders/Private/Skinning/SkinnedMeshDebug.usf, строка 13 · function

```
float3 GetBoneColor(uint BoneIndex,uint BoneDepth,uint BoneCount)
```

AST · строки 13–28

```
15 Ветка препроцессора — #if 0
16   Объявляет — float Scale = 20.0f;
17   Возвращает ColorMapTurbo((float(BoneDepth) / float(BoneCount)) * Scale)
18   Ветка препроцессора — #else
19     Если (!bPreviousTransform)
21       Возвращает IntToColor(BoneIndex)
23     Иначе
25       Возвращает float3(0.5f, 0.5f, 0.5f)
```

<a id="sym-928736"></a>

## GetPackedBone

Shaders/Private/Skinning/SkinnedMeshDebug.usf, строка 36 · function

```
FPackedBone GetPackedBone(FSkinningHeader SkinningHeader,uint BoneIndex)
```

AST · строки 36–49

```
38 Если (SkinningHeader.HierarchyBufferOffset == SKINNING_BUFFER_HIERARCHY_OFFSET_INVALID)
41   Объявляет — FPackedBone PackedBone;
42   Записывает в PackedBone.BoneParent значение BoneIndex
43   Записывает в PackedBone.BoneDepth значение 0
44   Возвращает PackedBone
46 Объявляет — const uint BaseOffset = SkinningHeader.HierarchyBufferOffset * (uint)sizeof(uint);
47 Объявляет — const uint BoneOffset = BoneIndex * (uint)sizeof(uint);
48 Возвращает Scene.Skinning.BoneHierarchy.Load<FPackedBone>(BaseOffset + BoneOffset)
```

<a id="sym-928737"></a>

## MatrixFrom4x3

Shaders/Private/Skinning/SkinnedMeshDebug.usf, строка 51 · function

```
float4x4 MatrixFrom4x3(float4x3 M)
```

AST · строки 51–59

```
53 Возвращает float4x4( float4(M[0], 0.0f), float4(M[1], 0.0f), float4(M[2], 0.0f), float4(M[3], 1.0f) )
```

<a id="sym-928738"></a>

## UnpackCompressedBoneTransform

Shaders/Private/Skinning/SkinningDataDecode.ush, строка 11 · function

```
float4x3 UnpackCompressedBoneTransform(uint4 Data0,uint4 Data1)
```

AST · строки 11–19

```
13 Объявляет — float4x3 Result;
14 Записывает в Result[0] значение float3(f16tof32(Data0.w), f16tof32(Data0.w >> 16), f16tof32(Data1.x))
15 Записывает в Result[1] значение float3(f16tof32(Data1.x >> 16), f16tof32(Data1.y), f16tof32(Data1.y >> 16))
16 Записывает в Result[2] значение float3(f16tof32(Data1.z), f16tof32(Data1.z >> 16), f16tof32(Data1.w))
17 Записывает в Result[3] значение asfloat(Data0.xyz)
18 Возвращает Result
```

<a id="sym-928739"></a>

## LoadCompressedBoneTransform

Shaders/Private/Skinning/SkinningDataDecode.ush, строка 21 · function

```
float4x3 LoadCompressedBoneTransform(FCompressedBoneTransformBuffer SrcBuffer,uint BaseOffset,uint BoneIndex)
```

AST · строки 21–29

```
23 Объявляет — const uint Offset = BaseOffset + BoneIndex * 32u;
25 Объявляет — const uint4 Data0 = SrcBuffer.Load4(Offset);
26 Объявляет — const uint4 Data1 = SrcBuffer.Load4(Offset + 16);
28 Возвращает UnpackCompressedBoneTransform(Data0, Data1)
```

<a id="sym-928740"></a>

## UnpackCompressedBoneTransformTransposed

Shaders/Private/Skinning/SkinningDataDecode.ush, строка 31 · function

```
float3x4 UnpackCompressedBoneTransformTransposed(uint4 Data0,uint4 Data1)
```

AST · строки 31–38

```
33 Объявляет — float3x4 Result;
34 Записывает в Result[0] значение float4(f16tof32(Data0.w), f16tof32(Data1.x >> 16), f16tof32(Data1.z), asfloat(Data0.x))
35 Записывает в Result[1] значение float4(f16tof32(Data0.w >> 16), f16tof32(Data1.y), f16tof32(Data1.z >> 16), asfloat(Data0.y))
36 Записывает в Result[2] значение float4(f16tof32(Data1.x), f16tof32(Data1.y >> 16), f16tof32(Data1.w), asfloat(Data0.z))
37 Возвращает Result
```

<a id="sym-928741"></a>

## LoadCompressedBoneTransformTransposed

Shaders/Private/Skinning/SkinningDataDecode.ush, строка 40 · function

```
float3x4 LoadCompressedBoneTransformTransposed(FCompressedBoneTransformBuffer SrcBuffer,uint BaseOffset,uint BoneIndex)
```

AST · строки 40–48

```
42 Объявляет — const uint Offset = BaseOffset + BoneIndex * 32u;
44 Объявляет — const uint4 Data0 = SrcBuffer.Load4(Offset);
45 Объявляет — const uint4 Data1 = SrcBuffer.Load4(Offset + 16);
47 Возвращает UnpackCompressedBoneTransformTransposed(Data0, Data1)
```

<a id="sym-928742"></a>

## LoadCompressedBoneTransform

Shaders/Private/Skinning/SkinningDataDecode.ush, строка 50 · function

```
float4x3 LoadCompressedBoneTransform(FCompressedBoneTransformRWBuffer SrcBuffer,uint BaseOffset,uint BoneIndex)
```

AST · строки 50–58

```
52 Объявляет — const uint Offset = BaseOffset + BoneIndex * 32u;
54 Объявляет — const uint4 Data0 = SrcBuffer.Load4(Offset);
55 Объявляет — const uint4 Data1 = SrcBuffer.Load4(Offset + 16);
57 Возвращает UnpackCompressedBoneTransform(Data0, Data1)
```

<a id="sym-928743"></a>

## StoreCompressedBoneTransform

Shaders/Private/Skinning/SkinningDataDecode.ush, строка 60 · function

```
void StoreCompressedBoneTransform(FCompressedBoneTransformRWBuffer DstBuffer,uint BaseOffset,uint BoneIndex,float4x3 BoneTransform)
```

AST · строки 60–73

```
62 Объявляет — const uint Offset = BaseOffset + BoneIndex * 32u;
64 Объявляет — const uint3 XAxis = f32tof16(BoneTransform[0]);
65 Объявляет — const uint3 YAxis = f32tof16(BoneTransform[1]);
66 Объявляет — const uint3 ZAxis = f32tof16(BoneTransform[2]);
68 Объявляет — const uint4 Data0 = uint4(asuint(BoneTransform[3]), XAxis.x | (XAxis.y << 16));
69 Объявляет — const uint4 Data1 = uint4(XAxis.z | (YAxis.x << 16), YAxis.y | (YAxis.z << 16), ZAxis.x | (ZAxis.y << 16), ZAxis.z);
71 Вызывает DstBuffer.Store4(Offset, Data0)
72 Вызывает DstBuffer.Store4(Offset + 16, Data1)
```

<a id="sym-928744"></a>

## LoadCompressedBoneTransformTransposed

Shaders/Private/Skinning/SkinningDataDecode.ush, строка 78 · function

```
float3x4 LoadCompressedBoneTransformTransposed(FCompressedBoneTransformBuffer SrcBuffer,uint BaseOffset,uint BoneIndex)
```

AST · строки 78–83

```
80 Объявляет — const uint BaseIndex = (BaseOffset >> 4) + BoneIndex * 3;
82 Возвращает float3x4(SrcBuffer[BaseIndex], SrcBuffer[BaseIndex + 1], SrcBuffer[BaseIndex + 2])
```

<a id="sym-928745"></a>

## LoadCompressedBoneTransform

Shaders/Private/Skinning/SkinningDataDecode.ush, строка 85 · function

```
float4x3 LoadCompressedBoneTransform(FCompressedBoneTransformBuffer SrcBuffer,uint BaseOffset,uint BoneIndex)
```

AST · строки 85–88

```
87 Возвращает transpose(LoadCompressedBoneTransformTransposed(SrcBuffer, BaseOffset, BoneIndex))
```

<a id="sym-928746"></a>

## LoadCompressedBoneTransform

Shaders/Private/Skinning/SkinningDataDecode.ush, строка 90 · function

```
float4x3 LoadCompressedBoneTransform(FCompressedBoneTransformRWBuffer SrcBuffer,uint BaseOffset,uint BoneIndex)
```

AST · строки 90–95

```
92 Объявляет — const uint BaseIndex = (BaseOffset >> 4) + BoneIndex * 3;
94 Возвращает transpose(float3x4(SrcBuffer[BaseIndex], SrcBuffer[BaseIndex + 1], SrcBuffer[BaseIndex + 2]))
```

<a id="sym-928747"></a>

## StoreCompressedBoneTransform

Shaders/Private/Skinning/SkinningDataDecode.ush, строка 99 · function

```
void StoreCompressedBoneTransform(FCompressedBoneTransformRWBuffer DstBuffer,uint BaseOffset,uint BoneIndex,float4x3 BoneTransform)
```

AST · строки 99–106

```
101 Объявляет — const uint BaseIndex = (BaseOffset >> 4) + BoneIndex * 3;
102 Объявляет — float3x4 Transposed = transpose(BoneTransform);
103 Записывает в DstBuffer[BaseIndex + 0] значение Transposed[0]
104 Записывает в DstBuffer[BaseIndex + 1] значение Transposed[1]
105 Записывает в DstBuffer[BaseIndex + 2] значение Transposed[2]
```

<a id="sym-928748"></a>

## LoadSkinningBoneTransform

Shaders/Private/Skinning/SkinningSceneDataDecode.ush, строка 14 · function

```
float4x3 LoadSkinningBoneTransform(uint TransformIndex)
```

AST · строки 14–21

```
16 Если ((TransformIndex & SKINNING_REF_POSE_TRANSFORM_OFFSET) != 0u)
18   Возвращает float4x3(1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0)
20 Возвращает LoadCompressedBoneTransform(Scene.Skinning.BoneTransforms, 0, TransformIndex)
```

<a id="sym-928749"></a>

## LoadSkinningBoneTransformTransposed

Shaders/Private/Skinning/SkinningSceneDataDecode.ush, строка 23 · function

```
float3x4 LoadSkinningBoneTransformTransposed(uint TransformIndex)
```

AST · строки 23–30

```
25 Если ((TransformIndex & SKINNING_REF_POSE_TRANSFORM_OFFSET) != 0u)
27   Возвращает float3x4(1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0)
29 Возвращает LoadCompressedBoneTransformTransposed(Scene.Skinning.BoneTransforms, 0,TransformIndex)
```

<a id="sym-928750"></a>

## LoadSkinningHeader

Shaders/Private/Skinning/SkinningSceneDataDecode.ush, строка 34 · function

```
FSkinningHeader LoadSkinningHeader(uint InPrimitiveIndex)
```

AST · строки 34–38

```
36 Объявляет — const uint Offset = InPrimitiveIndex * (uint)sizeof(FSkinningHeader);
37 Возвращает Scene.Skinning.Headers.Load<FSkinningHeader>(Offset)
```

<a id="sym-928751"></a>

## LoadSkinningBoneObjectSpaceWithScale

Shaders/Private/Skinning/SkinningSceneDataDecode.ush, строка 40 · function

```
FBoneTransformWithScale LoadSkinningBoneObjectSpaceWithScale(uint BufferOffset,uint BoneIndex)
```

AST · строки 40–44

```
42 Объявляет — const uint BufferOffsetBytes = BufferOffset * (uint)sizeof(float);
43 Возвращает Scene.Skinning.BoneObjectSpace.Load<FBoneTransformWithScale>(BufferOffsetBytes + BoneIndex * (uint)sizeof(FBoneTransformWithScale))
```

<a id="sym-928752"></a>

## LoadSkinningBoneObjectSpace

Shaders/Private/Skinning/SkinningSceneDataDecode.ush, строка 46 · function

```
FBoneTransform LoadSkinningBoneObjectSpace(uint BufferOffset,uint BoneIndex)
```

AST · строки 46–50

```
48 Объявляет — const uint BufferOffsetBytes = BufferOffset * (uint)sizeof(float);
49 Возвращает Scene.Skinning.BoneObjectSpace.Load<FBoneTransform>(BufferOffsetBytes + BoneIndex * (uint)sizeof(FBoneTransform))
```

<a id="sym-928753"></a>

## GetSkinningBoneTransformOffset

Shaders/Private/Skinning/SkinningSceneDataDecode.ush, строка 52 · function

```
uint GetSkinningBoneTransformOffset(FSkinningHeader SkinningHeader,uint InstanceIndex,bool bPrevious)
```

AST · строки 52–59

```
54 Если (SkinningHeader.bIsRefPose)
56   Возвращает SKINNING_REF_POSE_TRANSFORM_OFFSET
58 Возвращает SkinningHeader.TransformBufferOffset + (InstanceIndex + (bPrevious ^ SkinningHeader.CurrentTransformSlot)) * SkinningHeader.MaxTransformCount
```

<a id="sym-928754"></a>

## GetSkinningBoneTransformOffset

Shaders/Private/Skinning/SkinningSceneDataDecode.ush, строка 61 · function

```
uint GetSkinningBoneTransformOffset(uint PrimitiveIndex,uint InstanceIndex,bool bPrevious)
```

AST · строки 61–65

```
63 Объявляет — FSkinningHeader SkinningHeader = LoadSkinningHeader(PrimitiveIndex);
64 Возвращает GetSkinningBoneTransformOffset(SkinningHeader, InstanceIndex, bPrevious)
```

<a id="sym-928755"></a>

## RaySphereIntersectNearest

Shaders/Private/SkyAtmosphere.usf, строка 142 · function

```
float RaySphereIntersectNearest(float3 RayOrigin,float3 RayDir,float3 SphereCenter,float SphereRadius)
```

AST · строки 142–160

```
144 Объявляет — float2 Sol = RayIntersectSphere(RayOrigin, RayDir, float4(SphereCenter, SphereRadius));
145 Объявляет — float Sol0 = Sol.x;
146 Объявляет — float Sol1 = Sol.y;
147 Если (Sol0 < 0.0f && Sol1 < 0.0f)
149   Возвращает -1.0f
151 Если (Sol0 < 0.0f)
153   Возвращает max(0.0f, Sol1)
155 Иначе
155   Если (Sol1 < 0.0f)
157     Возвращает max(0.0f, Sol0)
159 Возвращает max(0.0f, min(Sol0, Sol1))
```

<a id="sym-928756"></a>

## GetScreenTranslatedWorldPos

Shaders/Private/SkyAtmosphere.usf, строка 163 · function

```
float4 GetScreenTranslatedWorldPos(float4 SVPos,float DeviceZ)
```

AST · строки 163–167

```
165 Записывает в DeviceZ значение max(0.000000000001, DeviceZ)
166 Возвращает float4(SvPositionToTranslatedWorld(float4(SVPos.xy, DeviceZ, 1.0)), 1.0)
```

<a id="sym-928757"></a>

## MoveToTopAtmosphere

Shaders/Private/SkyAtmosphere.usf, строка 169 · function

```
bool MoveToTopAtmosphere(inout float3 WorldPos,in float3 WorldDir,in float AtmosphereTopRadius)
```

AST · строки 169–188

```
171 Объявляет — float ViewHeight = length(WorldPos);
172 Если (ViewHeight > AtmosphereTopRadius)
174   Объявляет — float TTop = RaySphereIntersectNearest(WorldPos, WorldDir, float3(0.0f, 0.0f, 0.0f), AtmosphereTopRadius);
175   Если (TTop >= 0.0f)
177     Объявляет — float3 UpVector = WorldPos / ViewHeight;
178     Объявляет — float3 UpOffset = UpVector * -PLANET_RADIUS_OFFSET;
179     Записывает в WorldPos значение WorldPos + WorldDir * TTop + UpOffset
181   Иначе
184     Возвращает false
187 Возвращает true
```

<a id="sym-928758"></a>

## UvToLutTransmittanceParams

Shaders/Private/SkyAtmosphere.usf, строка 199 · function

```
void UvToLutTransmittanceParams(out float ViewHeight,out float ViewZenithCosAngle,in float2 UV)
```

Передаёт управление fromTransmittanceLutUVs с аргументами ViewHeight, ViewZenithCosAngle, Atmosphere.BottomRadiusKm, Atmosphere.TopRadiusKm, UV. Сам вызов записан как отдельная инструкция.

AST · строки 199–203

```
202 Вызывает fromTransmittanceLutUVs(ViewHeight, ViewZenithCosAngle, Atmosphere.BottomRadiusKm, Atmosphere.TopRadiusKm, UV)
```

<a id="sym-928759"></a>

## LutTransmittanceParamsToUv

Shaders/Private/SkyAtmosphere.usf, строка 205 · function

```
void LutTransmittanceParamsToUv(in float ViewHeight,in float ViewZenithCosAngle,out float2 UV)
```

Передаёт управление getTransmittanceLutUvs с аргументами ViewHeight, ViewZenithCosAngle, Atmosphere.BottomRadiusKm, Atmosphere.TopRadiusKm, UV. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает getTransmittanceLutUvs(ViewHeight, ViewZenithCosAngle, Atmosphere.BottomRadiusKm, Atmosphere.TopRadiusKm, UV)
```

<a id="sym-928760"></a>

## UvToSkyViewLutParams

Shaders/Private/SkyAtmosphere.usf, строка 214 · function

```
void UvToSkyViewLutParams(out float3 ViewDir,in float ViewHeight,in float2 UV)
```

AST · строки 214–252

```
217 Записывает в UV значение FromSubUvsToUnit(UV, SkyAtmosphere.SkyViewLutSizeAndInvSize)
219 Объявляет — float Vhorizon = sqrt(ViewHeight * ViewHeight - Atmosphere.BottomRadiusKm * Atmosphere.BottomRadiusKm);
220 Объявляет — float CosBeta = Vhorizon / ViewHeight;
221 Объявляет — float Beta = acosFast4(CosBeta);
222 Объявляет — float ZenithHorizonAngle = PI - Beta;
224 Объявляет — float ViewZenithAngle;
225 Если (UV.y < 0.5f)
227   Объявляет — float Coord = 2.0f * UV.y;
228   Записывает в Coord значение 1.0f - Coord
229   Обновляет Coord операцией *= с Coord
230   Записывает в Coord значение 1.0f - Coord
231   Записывает в ViewZenithAngle значение ZenithHorizonAngle * Coord
233 Иначе
235   Объявляет — float Coord = UV.y * 2.0f - 1.0f;
236   Обновляет Coord операцией *= с Coord
237   Записывает в ViewZenithAngle значение ZenithHorizonAngle + Beta * Coord
239 Объявляет — float CosViewZenithAngle = cos(ViewZenithAngle);
240 Объявляет — float SinViewZenithAngle = sqrt(1.0 - CosViewZenithAngle * CosViewZenithAngle) * (ViewZenithAngle > 0.0f ? 1.0f : -1.0f);
242 Объявляет — float LongitudeViewCosAngle = UV.x * 2.0f * PI;
245 Объявляет — float CosLongitudeViewCosAngle = cos(LongitudeViewCosAngle);
246 Объявляет — float SinLongitudeViewCosAngle = sqrt(1.0 - CosLongitudeViewCosAngle * CosLongitudeViewCosAngle) * (LongitudeViewCosAngle <= PI ? 1.0f : -1.0f);
247 Записывает в ViewDir значение float3( SinViewZenithAngle * CosLongitudeViewCosAngle, SinViewZenithAngle * SinLongitudeViewCosAngle, CosViewZenithAngle )
```

<a id="sym-928761"></a>

## GetSkyViewLutReferentialParameter

Shaders/Private/SkyAtmosphere.usf, строка 281 · function

```
float3x3 GetSkyViewLutReferentialParameter()
```

Возвращает результат GetSkyViewLutReferential с аргументами SkyAtmosphereRealTimeReflectionLUTParameters.SkyViewLutReferential. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает GetSkyViewLutReferential(SkyAtmosphereRealTimeReflectionLUTParameters.SkyViewLutReferential)
```

<a id="sym-928762"></a>

## GetSkyPlanetTranslatedWorldCenterAndViewHeightParameter

Shaders/Private/SkyAtmosphere.usf, строка 286 · function

```
float3 GetSkyPlanetTranslatedWorldCenterAndViewHeightParameter()
```

AST · строки 286–289

```
288 Возвращает SkyAtmosphereRealTimeReflectionLUTParameters.SkyPlanetTranslatedWorldCenterAndViewHeight.xyz
```

<a id="sym-928763"></a>

## GetSkyCameraTranslatedWorldOriginParameter

Shaders/Private/SkyAtmosphere.usf, строка 291 · function

```
float3 GetSkyCameraTranslatedWorldOriginParameter()
```

AST · строки 291–294

```
293 Возвращает SkyAtmosphereRealTimeReflectionLUTParameters.SkyCameraTranslatedWorldOrigin
```

<a id="sym-928764"></a>

## GetSkyViewLutReferentialParameter

Shaders/Private/SkyAtmosphere.usf, строка 298 · function

```
float3x3 GetSkyViewLutReferentialParameter()
```

Возвращает результат GetSkyViewLutReferential с аргументами View.SkyViewLutReferential. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–301

```
300 Возвращает GetSkyViewLutReferential(View.SkyViewLutReferential)
```

<a id="sym-928765"></a>

## GetSkyPlanetTranslatedWorldCenterAndViewHeightParameter

Shaders/Private/SkyAtmosphere.usf, строка 303 · function

```
float3 GetSkyPlanetTranslatedWorldCenterAndViewHeightParameter()
```

AST · строки 303–306

```
305 Возвращает View.SkyPlanetTranslatedWorldCenterAndViewHeight.xyz
```

<a id="sym-928766"></a>

## GetSkyCameraTranslatedWorldOriginParameter

Shaders/Private/SkyAtmosphere.usf, строка 308 · function

```
float3 GetSkyCameraTranslatedWorldOriginParameter()
```

AST · строки 308–311

```
310 Возвращает View.SkyCameraTranslatedWorldOrigin
```

<a id="sym-928767"></a>

## GetCameraTranslatedWorldPos

Shaders/Private/SkyAtmosphere.usf, строка 317 · function

```
float3 GetCameraTranslatedWorldPos()
```

Возвращает результат GetSkyCameraTranslatedWorldOriginParameter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–320

```
319 Возвращает GetSkyCameraTranslatedWorldOriginParameter()
```

<a id="sym-928768"></a>

## GetTranslatedCameraPlanetPos

Shaders/Private/SkyAtmosphere.usf, строка 324 · function

```
float3 GetTranslatedCameraPlanetPos()
```

AST · строки 324–327

```
326 Возвращает (GetCameraTranslatedWorldPos() - GetSkyPlanetTranslatedWorldCenterAndViewHeightParameter()) * CM_TO_SKY_UNIT
```

<a id="sym-928769"></a>

## GetLightDiskLuminance

Shaders/Private/SkyAtmosphere.usf, строка 357 · function

```
float3 GetLightDiskLuminance(float3 PlanetCenterToCamera,float3 WorldDir,uint LightIndex)
```

AST · строки 357–377

```
359 Объявляет — float t = RaySphereIntersectNearest(PlanetCenterToCamera, WorldDir, float3(0.0f, 0.0f, 0.0f), Atmosphere.BottomRadiusKm);
360 Если (t < 0.0f // No intersection with the planet && View.RenderingReflectionCaptureMask==0.0f)
364   Объявляет — float3 LightDiskLuminance = GetLightDiskLuminance( PlanetCenterToCamera, WorldDir, Atmosphere.BottomRadiusKm, Atmosphere.TopRadiusKm, TransmittanceLutTexture, TransmittanceLutTextureSampler, View.AtmosphereLightDirection[LightIndex].xyz, View.AtmosphereLightDiscCosHalfApexAngle_PPTrans[LightIndex].x, View.AtmosphereLightDiscLuminance[LightIndex].xyz);
370   Объявляет — const float3 MaxLightLuminance = 64000.0f;
371   Объявляет — float3 ExposedLightLuminance = LightDiskLuminance * OutputPreExposure;
372   Записывает в ExposedLightLuminance значение min(ExposedLightLuminance, MaxLightLuminance)
374   Возвращает ExposedLightLuminance
376 Возвращает 0.0f
```

<a id="sym-928770"></a>

## GetMultipleScattering

Shaders/Private/SkyAtmosphere.usf, строка 381 · function

```
float3 GetMultipleScattering(float3 WorlPos,float ViewZenithCosAngle)
```

AST · строки 381–387

```
383 Объявляет — float2 UV = saturate(float2(ViewZenithCosAngle*0.5f + 0.5f, (length(WorlPos) - Atmosphere.BottomRadiusKm) / (Atmosphere.TopRadiusKm - Atmosphere.BottomRadiusKm)));
385 Объявляет — float3 MultiScatteredLuminance = MultiScatteredLuminanceLutTexture.SampleLevel(MultiScatteredLuminanceLutTextureSampler, UV, 0).rgb;
386 Возвращает MultiScatteredLuminance
```

<a id="sym-928771"></a>

## GetTransmittance

Shaders/Private/SkyAtmosphere.usf, строка 390 · function

```
float3 GetTransmittance(in float LightZenithCosAngle,in float PHeight)
```

AST · строки 390–401

```
392 Объявляет — float2 UV;
393 Вызывает LutTransmittanceParamsToUv(PHeight, LightZenithCosAngle, UV)
394 Ветка препроцессора — #ifdef WHITE_TRANSMITTANCE
395   Объявляет — float3 TransmittanceToLight = 1.0f;
396   Ветка препроцессора — #else
397     Объявляет — float3 TransmittanceToLight = TransmittanceLutTexture.SampleLevel(TransmittanceLutTextureSampler, UV, 0).rgb;
398     Записывает в TransmittanceToLight значение DecodeTransmittance(TransmittanceToLight)
400 Возвращает TransmittanceToLight
```

<a id="sym-928772"></a>

## SkyAtmosphereNoise

Shaders/Private/SkyAtmosphere.usf, строка 405 · function

```
float SkyAtmosphereNoise(float2 UV)
```

AST · строки 405–418

```
409 Ветка препроцессора — #if VIEWDATA_AVAILABLE && PER_PIXEL_NOISE
410   Ветка препроцессора — #if 0 // Simple noise
411     Возвращает View.RealTimeReflectionCapture ? DEFAULT_SAMPLE_OFFSET : InterleavedGradientNoise(UV.xy, float(View.StateFrameIndexMod8))
412     Ветка препроцессора — #else // Blue noise works best
413       Возвращает View.RealTimeReflectionCapture ? DEFAULT_SAMPLE_OFFSET : BlueNoiseScalar(uint2(UV), View.StateFrameIndex)
415   Ветка препроцессора — #else
416     Возвращает DEFAULT_SAMPLE_OFFSET
```

<a id="sym-928773"></a>

## IntegrateSingleScatteredLuminance

Shaders/Private/SkyAtmosphere.usf, строка 448 · function

```
SingleScatteringResult IntegrateSingleScatteredLuminance(in float4 SVPos,in float3 WorldPos,in float3 WorldDir,in bool Ground,in SamplingSetup Sampling,in float DeviceZ,in bool MieRayPhase,in float3 Light0Dir,in float3 Light1Dir,in float3 Light0Illuminance,in float3 Light1Illuminance,in float AerialPespectiveViewDistanceScale,in float tMaxMax=9000000.0f)
```

AST · строки 448–846

```
455 Объявляет — SingleScatteringResult Result;
456 Записывает в Result.L значение 0
457 Записывает в Result.LMieOnly значение 0
458 Записывает в Result.LRayOnly значение 0
459 Записывает в Result.OpticalDepth значение 0
460 Записывает в Result.Transmittance значение 1.0f
461 Записывает в Result.TransmittanceMieOnly значение 1.0f
462 Записывает в Result.TransmittanceRayOnly значение 1.0f
463 Записывает в Result.MultiScatAs1 значение 0
465 Если (dot(WorldPos, WorldPos) <= Atmosphere.BottomRadiusKm * Atmosphere.BottomRadiusKm)
467   Возвращает Result
470 Объявляет — float2 PixPos = SVPos.xy;
473 Объявляет — float3 PlanetO = float3(0.0f, 0.0f, 0.0f);
474 Объявляет — float tMax = 0.0f;
475 Ветка препроцессора — #if 0
478   Объявляет — float tBottom = RaySphereIntersectNearest(WorldPos, WorldDir, PlanetO, Atmosphere.BottomRadiusKm);
479   Объявляет — float tTop = RaySphereIntersectNearest(WorldPos, WorldDir, PlanetO, Atmosphere.TopRadiusKm);
480   Если (tBottom < 0.0f)
482     Если (tTop < 0.0f)
484       Записывает в tMax значение 0.0f
485       Возвращает Result
487     Иначе
489       Записывает в tMax значение tTop
492   Иначе
494     Если (tTop > 0.0f)
496       Записывает в tMax значение min(tTop, tBottom)
499   Ветка препроцессора — #else
500     Объявляет — float tBottom = 0.0f;
501     Объявляет — float2 SolB = RayIntersectSphere(WorldPos, WorldDir, float4(PlanetO, Atmosphere.BottomRadiusKm));
502     Объявляет — float2 SolT = RayIntersectSphere(WorldPos, WorldDir, float4(PlanetO, Atmosphere.TopRadiusKm));
504     Объявляет — const bool bNoBotIntersection = all(SolB < 0.0f);
505     Объявляет — const bool bNoTopIntersection = all(SolT < 0.0f);
506     Если (bNoTopIntersection)
509       Записывает в tMax значение 0.0f
510       Возвращает Result
512     Иначе
512       Если (bNoBotIntersection)
516         Записывает в tMax значение max(SolT.x, SolT.y)
518       Иначе
523         Записывает в tBottom значение max(0.0f, min(SolB.x, SolB.y))
524         Записывает в tMax значение tBottom
528 Объявляет — float PlanetOnOpaque = 1.0f;
529 Ветка препроцессора — #if VIEWDATA_AVAILABLE
530   Ветка препроцессора — #if SAMPLE_ATMOSPHERE_ON_CLOUDS
531     Если (true)
533       Объявляет — float tDepth = DeviceZ;
534       Если (tDepth < tMax)
536         Записывает в tMax значение tDepth
539     Ветка препроцессора — #else // SAMPLE_ATMOSPHERE_ON_CLOUDS
540       Если (DeviceZ != FarDepthValue)
542         Объявляет — const float3 DepthBufferTranslatedWorldPosKm = GetScreenTranslatedWorldPos(SVPos, DeviceZ).xyz * CM_TO_SKY_UNIT;
543         Объявляет — const float3 TraceStartTranslatedWorldPosKm = WorldPos + GetSkyPlanetTranslatedWorldCenterAndViewHeightParameter() * CM_TO_SKY_UNIT;
544         Объявляет — const float3 TraceStartToSurfaceWorldKm = DepthBufferTranslatedWorldPosKm - TraceStartTranslatedWorldPosKm;
545         Объявляет — float tDepth = length(TraceStartToSurfaceWorldKm);
546         Если (tDepth < tMax)
548           Записывает в tMax значение tDepth
550         Иначе
558         Если (dot(WorldDir, TraceStartToSurfaceWorldKm) < 0.0)
560           Возвращает Result
565 Записывает в tMax значение min(tMax, tMaxMax)
568 Объявляет — float SampleCount = Sampling.SampleCountIni;
569 Объявляет — float SampleCountFloor = Sampling.SampleCountIni;
570 Объявляет — float tMaxFloor = tMax;
571 Если (Sampling.VariableSampleCount)
573   Записывает в SampleCount значение lerp(Sampling.MinSampleCount, Sampling.MaxSampleCount, saturate(tMax*Sampling.DistanceToSampleCountMaxInv))
574   Записывает в SampleCountFloor значение floor(SampleCount)
575   Записывает в tMaxFloor значение tMax * SampleCountFloor / SampleCount
577 Объявляет — float dt = tMax / SampleCount;
580 Объявляет — const float uniformPhase = 1.0f / (4.0f * PI);
581 Объявляет — const float3 wi = Light0Dir;
582 Объявляет — const float3 wo = WorldDir;
583 Объявляет — float cosTheta = dot(wi, wo);
584 Объявляет — float MiePhaseValueLight0 = HenyeyGreensteinPhase(Atmosphere.MiePhaseG, -cosTheta);
585 Объявляет — float RayleighPhaseValueLight0 = RayleighPhase(cosTheta);
586 Ветка препроцессора — #if SECOND_ATMOSPHERE_LIGHT_ENABLED
587   Записывает в cosTheta значение dot(Light1Dir, wo)
588   Объявляет — float MiePhaseValueLight1 = HenyeyGreensteinPhase(Atmosphere.MiePhaseG, -cosTheta);
589   Объявляет — float RayleighPhaseValueLight1 = RayleighPhase(cosTheta);
593 Объявляет — float3 L = 0.0f;
594 Объявляет — float3 LMieOnly = 0.0f;
595 Объявляет — float3 LRayOnly = 0.0f;
596 Объявляет — float3 Throughput = 1.0f;
597 Объявляет — float3 ThroughputMieOnly = 1.0f;
598 Объявляет — float3 ThroughputRayOnly = 1.0f;
599 Объявляет — float3 OpticalDepth = 0.0f;
600 Объявляет — float t = 0.0f;
601 Объявляет — float tPrev = 0.0f;
603 Объявляет — float3 ExposedLight0Illuminance = Light0Illuminance * OutputPreExposure;
604 Ветка препроцессора — #if SECOND_ATMOSPHERE_LIGHT_ENABLED
605   Объявляет — float3 ExposedLight1Illuminance = Light1Illuminance * OutputPreExposure;
610 Ветка препроцессора — #if SKYVIEWLUT_PASS
611   Объявляет — float3x3 LocalReferencial = GetSkyViewLutReferentialParameter();
615 Объявляет — float PixelNoise = PER_PIXEL_NOISE ? SkyAtmosphereNoise(PixPos.xy) : DEFAULT_SAMPLE_OFFSET;
616 Цикл — for (float SampleI = 0.0f; SampleI < SampleCount; SampleI += 1.0f)
619   Если (Sampling.VariableSampleCount)
622     Объявляет — float t0 = (SampleI) / SampleCountFloor;
623     Объявляет — float t1 = (SampleI + 1.0f) / SampleCountFloor;
623     Операция — ;
625     Записывает в t0 значение t0 * t0
626     Записывает в t1 значение t1 * t1
628     Записывает в t0 значение tMaxFloor * t0
629     Если (t1 > 1.0f)
631       Записывает в t1 значение tMax
634     Иначе
636       Записывает в t1 значение tMaxFloor * t1
638     Записывает в t значение t0 + (t1 - t0) * PixelNoise
639     Записывает в dt значение t1 - t0
641   Иначе
643     Записывает в t значение tMax * (SampleI + PixelNoise) / SampleCount
645   Объявляет — float3 P = WorldPos + t * WorldDir;
646   Объявляет — float PHeight = length(P);
649   Объявляет — MediumSampleRGB Medium = SampleAtmosphereMediumRGB(P);
650   Объявляет — const float3 SampleOpticalDepth = Medium.Extinction * dt * AerialPespectiveViewDistanceScale;
651   Объявляет — const float3 SampleTransmittance = exp(-SampleOpticalDepth);
652   Обновляет OpticalDepth операцией += с SampleOpticalDepth
657   Обновляет ThroughputMieOnly операцией *= с exp(-(Medium.ExtinctionMie + Medium.ExtinctionOzo) * dt * AerialPespectiveViewDistanceScale)
658   Обновляет ThroughputRayOnly операцией *= с exp(-(Medium.ExtinctionRay + Medium.ExtinctionOzo) * dt * AerialPespectiveViewDistanceScale)
661   Объявляет — const float3 UpVector = P / PHeight;
662   Объявляет — float Light0ZenithCosAngle = dot(Light0Dir, UpVector);
663   Объявляет — float3 TransmittanceToLight0 = GetTransmittance(Light0ZenithCosAngle, PHeight);
664   Объявляет — float3 PhaseTimesScattering0;
665   Объявляет — float3 PhaseTimesScattering0MieOnly;
666   Объявляет — float3 PhaseTimesScattering0RayOnly;
667   Если (MieRayPhase)
669     Записывает в PhaseTimesScattering0MieOnly значение Medium.ScatteringMie * MiePhaseValueLight0
670     Записывает в PhaseTimesScattering0RayOnly значение Medium.ScatteringRay * RayleighPhaseValueLight0
671     Записывает в PhaseTimesScattering0 значение PhaseTimesScattering0MieOnly + PhaseTimesScattering0RayOnly
673   Иначе
675     Записывает в PhaseTimesScattering0MieOnly значение Medium.ScatteringMie * uniformPhase
676     Записывает в PhaseTimesScattering0RayOnly значение Medium.ScatteringRay * uniformPhase
677     Записывает в PhaseTimesScattering0 значение Medium.Scattering * uniformPhase
679   Ветка препроцессора — #if SECOND_ATMOSPHERE_LIGHT_ENABLED
681     Объявляет — float Light1ZenithCosAngle = dot(Light1Dir, UpVector);
682     Объявляет — float3 TransmittanceToLight1 = GetTransmittance(Light1ZenithCosAngle, PHeight);
683     Объявляет — float3 PhaseTimesScattering1;
684     Объявляет — float3 PhaseTimesScattering1MieOnly;
685     Объявляет — float3 PhaseTimesScattering1RayOnly;
686     Если (MieRayPhase)
688       Записывает в PhaseTimesScattering1MieOnly значение Medium.ScatteringMie * MiePhaseValueLight1
689       Записывает в PhaseTimesScattering1RayOnly значение Medium.ScatteringRay * RayleighPhaseValueLight1
690       Записывает в PhaseTimesScattering1 значение PhaseTimesScattering1MieOnly + PhaseTimesScattering1RayOnly
692     Иначе
694       Записывает в PhaseTimesScattering1MieOnly значение Medium.ScatteringMie * uniformPhase
695       Записывает в PhaseTimesScattering1RayOnly значение Medium.ScatteringRay * uniformPhase
696       Записывает в PhaseTimesScattering1 значение Medium.Scattering * uniformPhase
701   Объявляет — float3 MultiScatteredLuminance0 = 0.0f;
702   Ветка препроцессора — #if MULTISCATTERING_APPROX_SAMPLING_ENABLED
703     Записывает в MultiScatteredLuminance0 значение GetMultipleScattering(P, Light0ZenithCosAngle)
705   Ветка препроцессора — #if SECOND_ATMOSPHERE_LIGHT_ENABLED
706     Объявляет — float3 MultiScatteredLuminance1 = 0.0f;
707     Ветка препроцессора — #if MULTISCATTERING_APPROX_SAMPLING_ENABLED
708       Записывает в MultiScatteredLuminance1 значение GetMultipleScattering(P, Light1ZenithCosAngle)
713   Объявляет — float tPlanet0 = RaySphereIntersectNearest(P, Light0Dir, PlanetO + PLANET_RADIUS_OFFSET * UpVector, Atmosphere.BottomRadiusKm);
714   Объявляет — float PlanetShadow0 = tPlanet0 >= 0.0f ? 0.0f : 1.0f;
715   Объявляет — float3 ShadowP0 = P;
716   Объявляет — bool bUnused = false;
717   Ветка препроцессора — #if SKYVIEWLUT_PASS
718     Записывает в ShadowP0 значение GetTranslatedCameraPlanetPos() + t * mul(LocalReferencial, WorldDir)
720   Ветка препроцессора — #if SAMPLE_OPAQUE_SHADOW
722     Объявляет — float3 ShadowSampleWorldPosition0 = ShadowP0 * SKY_UNIT_TO_CM + GetSkyPlanetTranslatedWorldCenterAndViewHeightParameter();
723     Обновляет PlanetShadow0 операцией *= с ComputeLight0VolumeShadowing(ShadowSampleWorldPosition0 /* - DFHackToFloat(PrimaryView.PreViewTranslation)*/, false, false, bUnused)
725     Ветка препроцессора — #if VIRTUAL_SHADOW_MAP
726       Если (VirtualShadowMapId0 != INDEX_NONE)
728         Объявляет — FVirtualShadowMapSampleResult VirtualShadowMapSample = SampleVirtualShadowMapDirectional(VirtualShadowMapId0, ShadowSampleWorldPosition0);
729         Обновляет PlanetShadow0 операцией *= с VirtualShadowMapSample.ShadowFactor
734   Ветка препроцессора — #if SAMPLE_CLOUD_SKYAO
735     Объявляет — float OutOpticalDepth = 0.0f;
736     Обновляет MultiScatteredLuminance0 операцией *= с GetCloudVolumetricShadow(ShadowP0 * SKY_UNIT_TO_CM + GetSkyPlanetTranslatedWorldCenterAndViewHeightParameter(), VolumetricCloudCommonParameters.CloudSkyAOTranslatedWorldToLightClipMatrix, VolumetricCloudCommonParameters.CloudSkyAOFarDepthKm, VolumetricCloudSkyAOTexture, VolumetricCloudSkyAOTextureSampler, OutOpticalDepth)
739   Ветка препроцессора — #if SAMPLE_CLOUD_SHADOW
740     Объявляет — float OutOpticalDepth2 = 0.0f;
741     Обновляет PlanetShadow0 операцией *= с saturate(lerp(1.0f, GetCloudVolumetricShadow(ShadowP0 * SKY_UNIT_TO_CM + GetSkyPlanetTranslatedWorldCenterAndViewHeightParameter(), VolumetricCloudCommonParameters.CloudShadowmapTranslatedWorldToLightClipMatrix[0], VolumetricCloudCommonParameters.CloudShadowmapFarDepthKm[0].x, VolumetricCloudShadowMapTexture0, VolumetricCloudShadowMapTexture0Sampler, OutOpticalDepth2), VolumetricCloudShadowStrength0))
746   Объявляет — float3 S = ExposedLight0Illuminance * (PlanetShadow0 * TransmittanceToLight0 * PhaseTimesScattering0 + MultiScatteredLuminance0 * Medium.Scattering);
747   Объявляет — float3 SMieOnly = ExposedLight0Illuminance * (PlanetShadow0 * TransmittanceToLight0 * PhaseTimesScattering0MieOnly + MultiScatteredLuminance0 * Medium.ScatteringMie);
748   Объявляет — float3 SRayOnly = ExposedLight0Illuminance * (PlanetShadow0 * TransmittanceToLight0 * PhaseTimesScattering0RayOnly + MultiScatteredLuminance0 * Medium.ScatteringRay);
750   Ветка препроцессора — #if SECOND_ATMOSPHERE_LIGHT_ENABLED
751     Объявляет — float tPlanet1 = RaySphereIntersectNearest(P, Light1Dir, PlanetO + PLANET_RADIUS_OFFSET * UpVector, Atmosphere.BottomRadiusKm);
752     Объявляет — float PlanetShadow1 = tPlanet1 >= 0.0f ? 0.0f : 1.0f;
753     Объявляет — float3 ShadowP1 = P;
754     Ветка препроцессора — #if SAMPLE_OPAQUE_SHADOW
755       Ветка препроцессора — #if SKYVIEWLUT_PASS
756         Записывает в ShadowP1 значение GetTranslatedCameraPlanetPos() + t * mul(LocalReferencial, WorldDir)
759       Объявляет — float3 ShadowSampleWorldPosition1 = ShadowP1 * SKY_UNIT_TO_CM + GetSkyPlanetTranslatedWorldCenterAndViewHeightParameter();
760       Обновляет PlanetShadow1 операцией *= с ComputeLight1VolumeShadowing(ShadowSampleWorldPosition1/* - DFHackToFloat(PrimaryView.PreViewTranslation)*/, false, false, bUnused)
761       Ветка препроцессора — #if VIRTUAL_SHADOW_MAP
762         Если (VirtualShadowMapId1 != INDEX_NONE)
764           Объявляет — FVirtualShadowMapSampleResult VirtualShadowMapSample = SampleVirtualShadowMapDirectional(VirtualShadowMapId1, ShadowSampleWorldPosition1);
765           Обновляет PlanetShadow1 операцией *= с VirtualShadowMapSample.ShadowFactor
770     Ветка препроцессора — #if SAMPLE_CLOUD_SHADOW
771       Объявляет — float OutOpticalDepth3 = 0.0f;
772       Обновляет PlanetShadow1 операцией *= с saturate(lerp(1.0f, GetCloudVolumetricShadow(ShadowP1 * SKY_UNIT_TO_CM + GetSkyPlanetTranslatedWorldCenterAndViewHeightParameter(), VolumetricCloudCommonParameters.CloudShadowmapTranslatedWorldToLightClipMatrix[1], VolumetricCloudCommonParameters.CloudShadowmapFarDepthKm[1].x, VolumetricCloudShadowMapTexture1, VolumetricCloudShadowMapTexture1Sampler, OutOpticalDepth3), VolumetricCloudShadowStrength1))
776     Обновляет S операцией += с ExposedLight1Illuminance * (PlanetShadow1 * TransmittanceToLight1 * PhaseTimesScattering1 + MultiScatteredLuminance1 * Medium.Scattering)
777     Обновляет SMieOnly операцией += с ExposedLight1Illuminance * (PlanetShadow1 * TransmittanceToLight1 * PhaseTimesScattering1MieOnly + MultiScatteredLuminance1 * Medium.ScatteringMie)
778     Обновляет SRayOnly операцией += с ExposedLight1Illuminance * (PlanetShadow1 * TransmittanceToLight1 * PhaseTimesScattering1RayOnly + MultiScatteredLuminance1 * Medium.ScatteringRay)
785   Операция — #define MULTI_SCATTERING_POWER_SERIE 0
786   Объявляет — const float3 SafeMediumExtinction = max(Medium.Extinction, 1.e-9);
787   Ветка препроцессора — #if MULTI_SCATTERING_POWER_SERIE==0
789     Обновляет Result.MultiScatAs1 операцией += с Throughput * Medium.Scattering * 1.0f * dt
790     Ветка препроцессора — #else
791       Объявляет — float3 MS = Medium.Scattering * 1;
792       Объявляет — float3 MSint = (MS - MS * SampleTransmittance) / SafeMediumExtinction;
793       Обновляет Result.MultiScatAs1 операцией += с Throughput * MSint
796   Ветка препроцессора — #if 0
797     Обновляет L операцией += с Throughput * S * dt
798     Обновляет LMieOnly операцией += с Throughput * SMieOnly * dt
799     Обновляет LRayOnly операцией += с Throughput * SRayOnly * dt
800     Обновляет Throughput операцией *= с SampleTransmittance
801     Ветка препроцессора — #else
803       Объявляет — float3 Sint = (S - S * SampleTransmittance) / SafeMediumExtinction;
804       Объявляет — float3 SintMieOnly = (SMieOnly - SMieOnly * SampleTransmittance) / SafeMediumExtinction;
805       Объявляет — float3 SintRayOnly = (SRayOnly - SRayOnly * SampleTransmittance) / SafeMediumExtinction;
806       Обновляет L операцией += с Throughput * Sint
807       Обновляет LMieOnly операцией += с Throughput * SintMieOnly
808       Обновляет LRayOnly операцией += с Throughput * SintRayOnly
809       Обновляет Throughput операцией *= с SampleTransmittance
812   Записывает в tPrev значение t
815 Если (Ground && tMax == tBottom)
818   Объявляет — float3 P = WorldPos + tBottom * WorldDir;
819   Объявляет — float PHeight = length(P);
821   Объявляет — const float3 UpVector = P / PHeight;
822   Объявляет — float Light0ZenithCosAngle = dot(Light0Dir, UpVector);
823   Объявляет — float3 TransmittanceToLight0 = GetTransmittance(Light0ZenithCosAngle, PHeight);
825   Объявляет — const float NdotL0 = saturate(dot(UpVector, Light0Dir));
826   Обновляет L операцией += с Light0Illuminance * TransmittanceToLight0 * Throughput * NdotL0 * Atmosphere.GroundAlbedo.rgb / PI
827   Ветка препроцессора — #if SECOND_ATMOSPHERE_LIGHT_ENABLED
829     Объявляет — const float NdotL1 = saturate(dot(UpVector, Light1Dir));
830     Объявляет — float Light1ZenithCosAngle = dot(UpVector, Light1Dir);
831     Объявляет — float3 TransmittanceToLight1 = GetTransmittance(Light1ZenithCosAngle, PHeight);
832     Обновляет L операцией += с Light1Illuminance * TransmittanceToLight1 * Throughput * NdotL1 * Atmosphere.GroundAlbedo.rgb / PI
837 Записывает в Result.L значение L
838 Записывает в Result.LMieOnly значение LMieOnly
839 Записывает в Result.LRayOnly значение LRayOnly
840 Записывает в Result.OpticalDepth значение OpticalDepth
841 Записывает в Result.Transmittance значение Throughput * PlanetOnOpaque
842 Записывает в Result.TransmittanceMieOnly значение ThroughputMieOnly * PlanetOnOpaque
843 Записывает в Result.TransmittanceRayOnly значение ThroughputRayOnly * PlanetOnOpaque
845 Возвращает Result
```

<a id="sym-928774"></a>

## PrepareOutput

Shaders/Private/SkyAtmosphere.usf, строка 869 · function

```
float4 PrepareOutput(float3 PreExposedLuminance,float3 Transmittance=float3 (1.0f,1.0f,1.0f))
```

AST с фрагментами · строки 869–890

```
874 Объявляет — const float3 SafePreExposedLuminance = min(PreExposedLuminance, Max10BitsFloat.xxx * 0.5f);
876 Объявляет — const float GreyScaleTransmittance = dot(Transmittance, float3(1.0f / 3.0f, 1.0f / 3.0f, 1.0f / 3.0f));
877 Объявляет — float4 LuminanceAlpha = float4(SafePreExposedLuminance, GreyScaleTransmittance);
879 Объявляет — FLATTEN if(bPropagateAlphaNonReflection > 0)
882 Ветка препроцессора — #if SUPPORT_PRIMITIVE_ALPHA_HOLDOUT
883   Записывает в LuminanceAlpha.rgb значение (IsSkyAtmosphereHoldout(View.EnvironmentComponentsFlags) && View.bPrimitiveAlphaHoldoutEnabled) ? 0.0f : LuminanceAlpha.rgb
885 Записывает в LuminanceAlpha.a значение 1 - GreyScaleTransmittance
888 Возвращает LuminanceAlpha
```

<a id="sym-928775"></a>

## UpdateVisibleSkyAlpha

Shaders/Private/SkyAtmosphere.usf, строка 894 · function

```
void UpdateVisibleSkyAlpha(in float DeviceZ,inout float4 OutLuminance)
```

AST · строки 894–908

```
898 Объявляет — bool bOutputFullyOpaque = (bPropagateAlphaNonReflection > 0) && (DeviceZ == FarDepthValue);
899 Ветка препроцессора — #if SUPPORT_PRIMITIVE_ALPHA_HOLDOUT
900   Обновляет bOutputFullyOpaque операцией &= с !IsSkyAtmosphereHoldout(View.EnvironmentComponentsFlags) || !View.bPrimitiveAlphaHoldoutEnabled
903 Вложенное определение — FLATTEN
```

<a id="sym-928776"></a>

## UpdateVisibleSkyAlpha

Shaders/Private/SkyAtmosphere.usf, строка 1035 · prototype

```
UpdateVisibleSkyAlpha(DeviceZ,OutLuminance)
```

Вхождение вызова · строки 1035–1035

```
1035 В теле другой функции вызывается UpdateVisibleSkyAlpha(DeviceZ, OutLuminance). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928777"></a>

## UpdateVisibleSkyAlpha

Shaders/Private/SkyAtmosphere.usf, строка 1066 · prototype

```
UpdateVisibleSkyAlpha(DeviceZ,OutLuminance)
```

Вхождение вызова · строки 1066–1066

```
1066 В теле другой функции вызывается UpdateVisibleSkyAlpha(DeviceZ, OutLuminance). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928778"></a>

## UpdateVisibleSkyAlpha

Shaders/Private/SkyAtmosphere.usf, строка 1142 · prototype

```
UpdateVisibleSkyAlpha(DeviceZ,OutLuminance)
```

Вхождение вызова · строки 1142–1142

```
1142 В теле другой функции вызывается UpdateVisibleSkyAlpha(DeviceZ, OutLuminance). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928779"></a>

## UvToLutTransmittanceParams

Shaders/Private/SkyAtmosphere.usf, строка 1175 · prototype

```
UvToLutTransmittanceParams(ViewHeight,ViewZenithCosAngle,UV)
```

Вхождение вызова · строки 1175–1175

```
1175 В теле другой функции вызывается UvToLutTransmittanceParams(ViewHeight, ViewZenithCosAngle, UV). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928780"></a>

## UvToSkyViewLutParams

Shaders/Private/SkyAtmosphere.usf, строка 1370 · prototype

```
UvToSkyViewLutParams(WorldDir,ViewHeight,UV)
```

Вхождение вызова · строки 1370–1370

```
1370 В теле другой функции вызывается UvToSkyViewLutParams(WorldDir, ViewHeight, UV). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928781"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/SkyAtmosphere.usf, строка 1469 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

Комментарий исходника

```
Wait for all group threads to be done
```

<a id="sym-928782"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/SkyAtmosphere.usf, строка 1480 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-928783"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/SkyAtmosphere.usf, строка 1485 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-928784"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/SkyAtmosphere.usf, строка 1491 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-928785"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/SkyAtmosphere.usf, строка 1497 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-928786"></a>

## Mean3

Shaders/Private/SkyAtmosphere.usf, строка 1720 · function

```
float Mean3(float3 v)
```

AST · строки 1720–1723

```
1722 Возвращает dot(v, float3(1.0f / 3.0f, 1.0f / 3.0f, 1.0f / 3.0f))
```

<a id="sym-928787"></a>

## SimpleTonemap

Shaders/Private/SkyAtmosphere.usf, строка 1725 · function

```
float3 SimpleTonemap(float3 Luminance)
```

Возвращает результат pow с аргументами Luminance, 1.0 / 2.2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1725–1728

```
1727 Возвращает pow(Luminance, 1.0 / 2.2)
```

<a id="sym-928788"></a>

## P

Shaders/Private/SkyAtmosphere.usf, строка 1901 · prototype

```
_Y_ P(_O_)
```

Реализация для этой записи пока не установлена.

<a id="sym-928789"></a>

## P

Shaders/Private/SkyAtmosphere.usf, строка 1924 · prototype

```
_B_ P(_U_)
```

Реализация для этой записи пока не установлена.

<a id="sym-928790"></a>

## FromUnitToSubUvs

Shaders/Private/SkyAtmosphereCommon.ush, строка 38 · function

```
float2 FromUnitToSubUvs(float2 uv,float4 SizeAndInvSize)
```

AST · строки 38–38

```
38 Возвращает (uv + 0.5f * SizeAndInvSize.zw) * (SizeAndInvSize.xy / (SizeAndInvSize.xy + 1.0f))
```

<a id="sym-928791"></a>

## FromSubUvsToUnit

Shaders/Private/SkyAtmosphereCommon.ush, строка 39 · function

```
float2 FromSubUvsToUnit(float2 uv,float4 SizeAndInvSize)
```

AST · строки 39–39

```
39 Возвращает (uv - 0.5f * SizeAndInvSize.zw) * (SizeAndInvSize.xy / (SizeAndInvSize.xy - 1.0f))
```

<a id="sym-928792"></a>

## GetAerialPerspectiveLuminanceTransmittance

Shaders/Private/SkyAtmosphereCommon.ush, строка 42 · function

```
float4 GetAerialPerspectiveLuminanceTransmittance(bool ViewIsRealTimeReflectionCapture,float4 CameraAerialPerspectiveVolumeSizeAndInvSize,float4 NDC,float3 WorldPositionRelativeToCamera,Texture3D<float4> AerialPerspectiveVolumeTexture,SamplerState AerialPerspectiveVolumeTextureSampler,float AerialPerspectiveVolumeDepthResolutionInv,float AerialPerspectiveVolumeDepthResolution,float AerialPerspectiveVolumeStartDepth,float AerialPerspectiveVolumeDepthSliceLengthKm,float AerialPerspectiveVolumeDepthSliceLengthKmInv,float OneOverExposure,float NearFadeOutRangeInvDepthKm)
```

AST · строки 42–121

```
54 Если (View.RenderingReflectionCaptureMask == 0.0f && !IsSkyAtmosphereRenderedInMain(View.EnvironmentComponentsFlags))
56   Возвращает float4(0.0f, 0.0f, 0.0f, 1.0f)
59 Если (IsOrthoProjection())
61   Объявляет — float2 SvPosXY = (((NDC.xy * float2(0.5f, -0.5f)) + 0.5f) * View.ViewSizeAndInvSize.xy) + ResolvedView.ViewRectMin.xy;
62   Обновляет WorldPositionRelativeToCamera операцией += с (GetTranslatedWorldCameraPosFromView(SvPosXY, true) * CM_TO_SKY_UNIT) + WorldPositionRelativeToCamera
65 Объявляет — float2 ScreenUv = (NDC.xy / NDC.ww) * float2(0.5f, -0.5f) + 0.5f;
67 Объявляет — float tDepth = max(0.0f, length(WorldPositionRelativeToCamera) - AerialPerspectiveVolumeStartDepth);
69 Объявляет — float LinearSlice = tDepth * AerialPerspectiveVolumeDepthSliceLengthKmInv;
70 Объявляет — float LinearW = LinearSlice * AerialPerspectiveVolumeDepthResolutionInv;
71 Объявляет — float NonLinW = sqrt(LinearW);
72 Объявляет — float NonLinSlice = NonLinW * AerialPerspectiveVolumeDepthResolution;
74 Объявляет — const float HalfSliceDepth = 0.70710678118654752440084436210485f;
75 Объявляет — float Weight = 1.0f;
76 Если (NonLinSlice < HalfSliceDepth)
79   Записывает в Weight значение saturate(NonLinSlice*NonLinSlice * 2.0f)
81 Обновляет Weight операцией *= с saturate(tDepth * NearFadeOutRangeInvDepthKm)
83 Ветка препроцессора — #if AP_SUPPORT_REALTIME_REFLECTION_CAPTURE
84   Если (ViewIsRealTimeReflectionCapture)
88     Объявляет — float3 WorldDir = normalize(WorldPositionRelativeToCamera);
90     Объявляет — float SinPhi = WorldDir.z;
91     Объявляет — float CosPhi = sqrt(1.0f - SinPhi * SinPhi);
92     Записывает в ScreenUv.y значение WorldDir.z * 0.5f + 0.5f
94     Объявляет — float CosTheta = WorldDir.x / CosPhi;
95     Объявляет — float SinTheta = WorldDir.y / CosPhi;
96     Объявляет — float Theta = acos(CosTheta);
97     Записывает в Theta значение SinTheta < 0.0f ? (PI-Theta) + PI : Theta
98     Записывает в ScreenUv.x значение Theta / (2.0 * PI)
100     Записывает в ScreenUv значение FromUnitToSubUvs(ScreenUv, CameraAerialPerspectiveVolumeSizeAndInvSize)
104 Объявляет — float4 AP = Texture3DSampleLevel(AerialPerspectiveVolumeTexture, AerialPerspectiveVolumeTextureSampler, float3(ScreenUv, NonLinW), 0.0f);
107 Обновляет AP.rgb операцией *= с Weight
108 Записывает в AP.a значение 1.0 - (Weight * (1.0f - AP.a))
111 Ветка препроцессора — #if 0
112   Обновляет AP.rgba операцией *= с frac(clamp(NonLinSlice, 0, AerialPerspectiveVolumeDepthResolution))
113   Обновляет AP.r операцией += с LinearW <= 0.0f ? 0.5f : 0.0f
114   Обновляет AP.g операцией += с LinearW >= 1.0f ? 0.5f : 0.0f
115   Обновляет AP.b операцией += с Weight < 1.0f ? 0.2f+0.2f*Weight : 0.0f
118 Обновляет AP.rgb операцией *= с OneOverExposure
120 Возвращает AP
```

<a id="sym-928793"></a>

## GetAerialPerspectiveLuminanceTransmittanceWithFogOver

Shaders/Private/SkyAtmosphereCommon.ush, строка 123 · function

```
float4 GetAerialPerspectiveLuminanceTransmittanceWithFogOver(bool ViewIsRealTimeReflectionCapture,float4 CameraAerialPerspectiveVolumeSizeAndInvSize,float4 NDC,float3 WorldPositionRelativeToCamera,Texture3D<float4> AerialPerspectiveVolumeTexture,SamplerState AerialPerspectiveVolumeTextureSampler,float AerialPerspectiveVolumeDepthResolutionInv,float AerialPerspectiveVolumeDepthResolution,float AerialPerspectiveVolumeStartDepth,float AerialPerspectiveVolumeDepthSliceLengthKm,float AerialPerspectiveVolumeDepthSliceLengthKmInv,float OneOverExposure,float4 FogToApplyOver)
```

AST · строки 123–154

```
134 Объявляет — const float NearFadeOutRangeInvDepthKm = 1.0 / 0.00001f;
135 Объявляет — float4 AP = GetAerialPerspectiveLuminanceTransmittance( ViewIsRealTimeReflectionCapture, CameraAerialPerspectiveVolumeSizeAndInvSize, NDC, WorldPositionRelativeToCamera, AerialPerspectiveVolumeTexture, AerialPerspectiveVolumeTextureSampler, AerialPerspectiveVolumeDepthResolutionInv, AerialPerspectiveVolumeDepthResolution, AerialPerspectiveVolumeStartDepth, AerialPerspectiveVolumeDepthSliceLengthKm, AerialPerspectiveVolumeDepthSliceLengthKmInv, OneOverExposure, NearFadeOutRangeInvDepthKm);
147 Объявляет — float4 FinalFog;
149 Записывает в FinalFog.rgb значение FogToApplyOver.rgb + AP.rgb * FogToApplyOver.a
151 Записывает в FinalFog.a значение FogToApplyOver.a * AP.a
153 Возвращает FinalFog
```

<a id="sym-928794"></a>

## fromTransmittanceLutUVs

Shaders/Private/SkyAtmosphereCommon.ush, строка 156 · function

```
void fromTransmittanceLutUVs(out float ViewHeight,out float ViewZenithCosAngle,in float BottomRadius,in float TopRadius,in float2 UV)
```

AST · строки 156–172

```
160 Объявляет — float Xmu = UV.x;
161 Объявляет — float Xr = UV.y;
163 Объявляет — float H = sqrt(TopRadius * TopRadius - BottomRadius * BottomRadius);
164 Объявляет — float Rho = H * Xr;
165 Записывает в ViewHeight значение sqrt(Rho * Rho + BottomRadius * BottomRadius)
167 Объявляет — float Dmin = TopRadius - ViewHeight;
168 Объявляет — float Dmax = Rho + H;
169 Объявляет — float D = Dmin + Xmu * (Dmax - Dmin);
170 Записывает в ViewZenithCosAngle значение D == 0.0f ? 1.0f : (H * H - Rho * Rho - D * D) / (2.0f * ViewHeight * D)
171 Записывает в ViewZenithCosAngle значение clamp(ViewZenithCosAngle, -1.0f, 1.0f)
```

<a id="sym-928795"></a>

## getTransmittanceLutUvs

Shaders/Private/SkyAtmosphereCommon.ush, строка 175 · function

```
void getTransmittanceLutUvs(in float viewHeight,in float viewZenithCosAngle,in float BottomRadius,in float TopRadius,out float2 UV)
```

AST · строки 175–192

```
179 Объявляет — float H = sqrt(max(0.0f, TopRadius * TopRadius - BottomRadius * BottomRadius));
180 Объявляет — float Rho = sqrt(max(0.0f, viewHeight * viewHeight - BottomRadius * BottomRadius));
182 Объявляет — float Discriminant = viewHeight * viewHeight * (viewZenithCosAngle * viewZenithCosAngle - 1.0f) + TopRadius * TopRadius;
183 Объявляет — float D = max(0.0f, (-viewHeight * viewZenithCosAngle + sqrt(Discriminant)));
185 Объявляет — float Dmin = TopRadius - viewHeight;
186 Объявляет — float Dmax = Rho + H;
187 Объявляет — float Xmu = (D - Dmin) / (Dmax - Dmin);
188 Объявляет — float Xr = Rho / H;
190 Записывает в UV значение float2(Xmu, Xr)
```

<a id="sym-928796"></a>

## SkyViewLutParamsToUv

Shaders/Private/SkyAtmosphereCommon.ush, строка 194 · function

```
void SkyViewLutParamsToUv(in bool IntersectGround,in float ViewZenithCosAngle,in float3 ViewDir,in float ViewHeight,in float BottomRadius,in float4 SkyViewLutSizeAndInvSize,out float2 UV)
```

AST · строки 194–225

```
198 Объявляет — float Vhorizon = sqrt(ViewHeight * ViewHeight - BottomRadius * BottomRadius);
199 Объявляет — float CosBeta = Vhorizon / ViewHeight;
200 Объявляет — float Beta = acosFast4(CosBeta);
201 Объявляет — float ZenithHorizonAngle = PI - Beta;
202 Объявляет — float ViewZenithAngle = acosFast4(ViewZenithCosAngle);
204 Если (!IntersectGround)
206   Объявляет — float Coord = ViewZenithAngle / ZenithHorizonAngle;
207   Записывает в Coord значение 1.0f - Coord
208   Записывает в Coord значение sqrt(Coord)
209   Записывает в Coord значение 1.0f - Coord
210   Записывает в UV.y значение Coord * 0.5f
212 Иначе
214   Объявляет — float Coord = (ViewZenithAngle - ZenithHorizonAngle) / Beta;
215   Записывает в Coord значение sqrt(Coord)
216   Записывает в UV.y значение Coord * 0.5f + 0.5f
220 Записывает в UV.x значение (atan2Fast(-ViewDir.y, -ViewDir.x) + PI) / (2.0f * PI)
224 Записывает в UV значение FromUnitToSubUvs(UV, SkyViewLutSizeAndInvSize)
```

<a id="sym-928797"></a>

## GetSkyViewLutReferential

Shaders/Private/SkyAtmosphereCommon.ush, строка 227 · function

```
float3x3 GetSkyViewLutReferential(in float4x4 ViewSkyViewLutReferential)
```

AST · строки 227–231

```
229 Объявляет — float3x3 SkyViewLutReferential = (float3x3) ViewSkyViewLutReferential;
230 Возвращает SkyViewLutReferential
```

<a id="sym-928798"></a>

## EncodeTransmittance

Shaders/Private/SkyAtmosphereCommon.ush, строка 233 · function

```
float3 EncodeTransmittance(float3 Transmittance)
```

Возвращает результат sqrt с аргументами Transmittance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–239

```
238 Возвращает sqrt(Transmittance)
```

<a id="sym-928799"></a>

## DecodeTransmittance

Shaders/Private/SkyAtmosphereCommon.ush, строка 241 · function

```
float3 DecodeTransmittance(float3 Transmittance)
```

AST · строки 241–244

```
243 Возвращает Transmittance * Transmittance
```

<a id="sym-928800"></a>

## GetAtmosphereTransmittance

Shaders/Private/SkyAtmosphereCommon.ush, строка 246 · function

```
float3 GetAtmosphereTransmittance(float3 PlanetCenterToWorldPos,float3 WorldDir,float BottomRadius,float TopRadius,Texture2D<float4> TransmittanceLutTexture,SamplerState TransmittanceLutTextureSampler)
```

AST · строки 246–267

```
254 Объявляет — const float2 Sol = RayIntersectSphere(PlanetCenterToWorldPos, WorldDir, float4(float3(0.0f, 0.0f, 0.0f), BottomRadius));
255 Если (Sol.x > 0.0f || Sol.y > 0.0f)
257   Возвращает 0.0f
260 Объявляет — const float PHeight = length(PlanetCenterToWorldPos);
261 Объявляет — const float3 UpVector = PlanetCenterToWorldPos / PHeight;
262 Объявляет — const float LightZenithCosAngle = dot(WorldDir, UpVector);
263 Объявляет — float2 TransmittanceLutUv;
264 Вызывает getTransmittanceLutUvs(PHeight, LightZenithCosAngle, BottomRadius, TopRadius, TransmittanceLutUv)
265 Объявляет — const float3 TransmittanceToLight = Texture2DSampleLevel(TransmittanceLutTexture, TransmittanceLutTextureSampler, TransmittanceLutUv, 0.0f).rgb;
266 Возвращает DecodeTransmittance(TransmittanceToLight)
```

<a id="sym-928801"></a>

## GetLightDiskLuminance

Shaders/Private/SkyAtmosphereCommon.ush, строка 269 · function

```
float3 GetLightDiskLuminance(float3 PlanetCenterToWorldPos,float3 WorldDir,float BottomRadius,float TopRadius,Texture2D<float4> TransmittanceLutTexture,SamplerState TransmittanceLutTextureSampler,float3 AtmosphereLightDirection,float AtmosphereLightDiscCosHalfApexAngle,float3 AtmosphereLightDiscLuminance)
```

AST · строки 269–287

```
274 Объявляет — const float ViewDotLight = dot(WorldDir, AtmosphereLightDirection);
275 Объявляет — const float CosHalfApex = AtmosphereLightDiscCosHalfApexAngle;
276 Если (ViewDotLight > CosHalfApex)
278   Объявляет — const float3 TransmittanceToLight = GetAtmosphereTransmittance( PlanetCenterToWorldPos, WorldDir, BottomRadius, TopRadius, TransmittanceLutTexture, TransmittanceLutTextureSampler);
282   Объявляет — const float SoftEdge = saturate(2.0f * (ViewDotLight - CosHalfApex) / (1.0f - CosHalfApex));
284   Возвращает TransmittanceToLight * AtmosphereLightDiscLuminance * SoftEdge
286 Возвращает 0.0f
```

<a id="sym-928802"></a>

## GetAlbedo

Shaders/Private/SkyAtmosphereCommon.ush, строка 294 · function

```
float3 GetAlbedo(float3 Scattering,float3 Extinction)
```

AST · строки 294–297

```
296 Возвращает Scattering / max(0.001f, Extinction)
```

<a id="sym-928803"></a>

## SampleAtmosphereMediumRGB

Shaders/Private/SkyAtmosphereCommon.ush, строка 321 · function

```
MediumSampleRGB SampleAtmosphereMediumRGB(in float3 WorldPos)
```

AST · строки 321–353

```
323 Объявляет — const float SampleHeight = max(0.0, (length(WorldPos) - Atmosphere.BottomRadiusKm));
325 Объявляет — const float DensityMie = exp(Atmosphere.MieDensityExpScale * SampleHeight);
327 Объявляет — const float DensityRay = exp(Atmosphere.RayleighDensityExpScale * SampleHeight);
329 Объявляет — const float DensityOzo = SampleHeight < Atmosphere.AbsorptionDensity0LayerWidth ? saturate(Atmosphere.AbsorptionDensity0LinearTerm * SampleHeight + Atmosphere.AbsorptionDensity0ConstantTerm) : // We use saturate to allow the user to create plateau, and it is free on GCN. saturate(Atmosphere.AbsorptionDensity1LinearTerm * SampleHeight + Atmosphere.AbsorptionDensity1ConstantTerm);
333 Объявляет — MediumSampleRGB s;
335 Записывает в s.ScatteringMie значение DensityMie * Atmosphere.MieScattering.rgb
336 Записывает в s.AbsorptionMie значение DensityMie * Atmosphere.MieAbsorption.rgb
337 Записывает в s.ExtinctionMie значение DensityMie * Atmosphere.MieExtinction.rgb
339 Записывает в s.ScatteringRay значение DensityRay * Atmosphere.RayleighScattering.rgb
340 Записывает в s.AbsorptionRay значение 0.0f
341 Записывает в s.ExtinctionRay значение s.ScatteringRay + s.AbsorptionRay
343 Записывает в s.ScatteringOzo значение 0.0f
344 Записывает в s.AbsorptionOzo значение DensityOzo * Atmosphere.AbsorptionExtinction.rgb
345 Записывает в s.ExtinctionOzo значение s.ScatteringOzo + s.AbsorptionOzo
347 Записывает в s.Scattering значение s.ScatteringMie + s.ScatteringRay + s.ScatteringOzo
348 Записывает в s.Absorption значение s.AbsorptionMie + s.AbsorptionRay + s.AbsorptionOzo
349 Записывает в s.Extinction значение s.ExtinctionMie + s.ExtinctionRay + s.ExtinctionOzo
350 Записывает в s.Albedo значение GetAlbedo(s.Scattering, s.Extinction)
352 Возвращает s
```

<a id="sym-928804"></a>

## GetViewDistanceSkyLightColor

Shaders/Private/SkyAtmosphereCommon.ush, строка 356 · function

```
float3 GetViewDistanceSkyLightColor()
```

AST · строки 356–365

```
358 Ветка препроцессора — #if SHADING_PATH_MOBILE && VERTEXSHADER
360   Возвращает View.MobileDistantSkyLightLutBufferSRV[0].rgb
361   Ветка препроцессора — #else
363     Возвращает View.DistantSkyLightLutBufferSRV[0].rgb
```

<a id="sym-928805"></a>

## GetSkyLightVisibilityData

Shaders/Private/SkyLightingDiffuseShared.ush, строка 32 · function

```
FSkyLightVisibilityData GetSkyLightVisibilityData(float3 SkyLightingNormal,const float3 WorldNormal,const float GBufferAO,float ScreenAO,const float3 BentNormal)
```

AST · строки 32–83

```
34 Объявляет — float SkyVisibility = 1;
35 Объявляет — float DotProductFactor = 1;
37 Ветка препроцессора — #if APPLY_SKY_SHADOWING
38   Операция — #define USE_DIRECTIONAL_OCCLUSION_ON_SKY_DIFFUSE 1
39   Ветка препроцессора — #if USE_DIRECTIONAL_OCCLUSION_ON_SKY_DIFFUSE
41     Записывает в SkyVisibility значение length(BentNormal)
42     Объявляет — float3 NormalizedBentNormal = BentNormal / (max(SkyVisibility, .00001f));
45     Объявляет — float BentNormalWeightFactor = SkyVisibility;
47     Записывает в SkyLightingNormal значение lerp(NormalizedBentNormal, WorldNormal, BentNormalWeightFactor)
48     Записывает в DotProductFactor значение lerp(dot(NormalizedBentNormal, WorldNormal), 1, BentNormalWeightFactor)
50     Ветка препроцессора — #else
52       Записывает в SkyVisibility значение length(BentNormal)
56   Объявляет — float ContrastCurve = 1 / (1 + exp(-ContrastAndNormalizeMulAdd.x * (SkyVisibility * 10 - 5)));
57   Записывает в SkyVisibility значение saturate(ContrastCurve * ContrastAndNormalizeMulAdd.y + ContrastAndNormalizeMulAdd.z)
60   Записывает в SkyVisibility значение pow(SkyVisibility, OcclusionExponent)
61   Записывает в SkyVisibility значение lerp(SkyVisibility, 1, OcclusionTintAndMinOcclusion.w)
65 Если (OcclusionCombineMode == 0)
68   Записывает в SkyVisibility значение min(SkyVisibility, min(GBufferAO, ScreenAO))
70 Иначе
73   Записывает в SkyVisibility значение SkyVisibility * min(GBufferAO, ScreenAO)
78 Объявляет — FSkyLightVisibilityData SkyVisData;
79 Записывает в SkyVisData.SkyDiffuseLookUpMul значение SkyVisibility * DotProductFactor
80 Записывает в SkyVisData.SkyDiffuseLookUpAdd значение (1 - SkyVisibility) * OcclusionTintAndMinOcclusion.xyz
81 Записывает в SkyVisData.SkyDiffuseLookUpNormal значение SkyLightingNormal
82 Возвращает SkyVisData
```

<a id="sym-928806"></a>

## SkyLightDiffuse

Shaders/Private/SkyLightingDiffuseShared.ush, строка 85 · function

```
float3 SkyLightDiffuse(FGBufferData GBuffer,float AmbientOcclusion,float2 BufferUV,float2 ScreenPosition,float3 BentNormal,float3 DiffuseColor)
```

AST с фрагментами · строки 85–142

```
87 Объявляет — float2 UV = BufferUV;
88 Объявляет — float3 Lighting = 0;
90 Объявляет — float3 SkyLightingNormal = GetClearCoatBottomNormal(GBuffer, GBuffer.WorldNormal);
91 Объявляет — FSkyLightVisibilityData SkyVisData = GetSkyLightVisibilityData(SkyLightingNormal, GBuffer.WorldNormal, GBuffer.GBufferAO, AmbientOcclusion, BentNormal);
93 Объявляет — const float3 N = GBuffer.WorldNormal;
94 Объявляет — const float3 V = -normalize(mul(float3(ScreenPosition, 1), DFToFloat3x3(PrimaryView.ScreenToWorld)).xyz);
95 Объявляет — const float NoV = saturate(dot(V, N));
96 Объявляет — const FBxDFEnergyTerms EnergyTerms = ComputeGGXSpecEnergyTerms(GBuffer.Roughness, NoV, GBuffer.SpecularColor);
97 Объявляет — float3 DiffuseWeight = ComputeEnergyPreservation(EnergyTerms);
99 Объявляет — BRANCH if (GBuffer.ShadingModelID == SHADINGMODELID_TWOSIDED_FOLIAGE)
102 Объявляет — float3 SubsurfaceLookup = GetSkySHDiffuse(-GBuffer.WorldNormal) * View.SkyLightColor.rgb;
103 Объявляет — float3 SubsurfaceColor = ExtractSubsurfaceColor(GBuffer);
104 Обновляет Lighting операцией += с SkyVisData.SkyDiffuseLookUpMul * SubsurfaceLookup * SubsurfaceColor
107 Если (GBuffer.ShadingModelID == SHADINGMODELID_SUBSURFACE || GBuffer.ShadingModelID == SHADINGMODELID_PREINTEGRATED_SKIN)
109   Объявляет — float3 SubsurfaceColor = ExtractSubsurfaceColor(GBuffer);
111   Обновляет DiffuseColor операцией += с SubsurfaceColor
114 Объявляет — BRANCH if (GBuffer.ShadingModelID == SHADINGMODELID_HAIR)
117 Объявляет — float3 L = 0;
118 Записывает в DiffuseColor значение EvaluateEnvHair(GBuffer, V, N, L /*out*/)
119 Записывает в DiffuseWeight значение 1.0f
120 Записывает в SkyVisData.SkyDiffuseLookUpNormal значение L
123 Если (GBuffer.ShadingModelID == SHADINGMODELID_CLOTH)
125   Объявляет — float3 ClothFuzz = ExtractSubsurfaceColor(GBuffer);
126   Обновляет DiffuseColor операцией += с ClothFuzz * GBuffer.CustomData.a
130 Объявляет — float3 DiffuseLookup = GetSkySHDiffuse(SkyVisData.SkyDiffuseLookUpNormal) * View.SkyLightColor.rgb;
133 Обновляет Lighting операцией += с (SkyVisData.SkyDiffuseLookUpMul * DiffuseLookup + SkyVisData.SkyDiffuseLookUpAdd) * DiffuseColor * DiffuseWeight
135 Ветка препроцессора — #if FEATURE_LEVEL > FEATURE_LEVEL_ES3_1
136   Обновляет Lighting операцией *= с View.PreExposure
141 Возвращает Lighting
```

<a id="sym-928807"></a>

## ApproximateConeConeIntersection

Shaders/Private/SkyLightingShared.ush, строка 9 · function

```
float ApproximateConeConeIntersection(float ArcLength0,float ArcLength1,float AngleBetweenCones)
```

AST · строки 9–19

```
11 Объявляет — float AngleDifference = abs(ArcLength0 - ArcLength1);
13 Объявляет — float Intersection = smoothstep( 0, 1.0, 1.0 - saturate((AngleBetweenCones - AngleDifference) / (ArcLength0 + ArcLength1 - AngleDifference)));
18 Возвращает Intersection
```

<a id="sym-928808"></a>

## GetDistanceFieldAOSpecularOcclusion

Shaders/Private/SkyLightingShared.ush, строка 25 · function

```
void GetDistanceFieldAOSpecularOcclusion(float3 BentNormalAO,float3 ReflectionVector,float Roughness,bool bTwoSidedFoliage,out float IndirectSpecularOcclusion,out float IndirectDiffuseOcclusion,out float3 ExtraIndirectSpecular)
```

AST с фрагментами · строки 25–64

```
27 Записывает в IndirectSpecularOcclusion значение 1
28 Записывает в IndirectDiffuseOcclusion значение 1
29 Записывает в ExtraIndirectSpecular значение 0
31 Объявляет — BRANCH if (ApplyBentNormalAO > 0)
34 Объявляет — float BentNormalLength = length(BentNormalAO);
36 Объявляет — BRANCH if (View.DistanceFieldAOSpecularOcclusionMode == 0)
39 Записывает в IndirectSpecularOcclusion значение BentNormalLength
41 Операция — else { BRANCH if (bTwoSidedFoliage) { IndirectSpecularOcclusion = BentNormalLength; } else { float ReflectionConeAngle = max(Roughness, .1f) * PI; float UnoccludedAngle = BentNormalLength * PI * InvSkySpecularOcclusionStrength; float AngleBetween = acos(dot(BentNormalAO, ReflectionVector) / max(BentNormalLength, .001f)); IndirectSpecularOcclusion = ApproximateConeConeIntersection(ReflectionConeAngle, UnoccludedAngle, AngleBetween); // Can't rely on the direction of the bent normal when close to fully occluded, lerp to shadowed IndirectSpecularOcclusion = lerp(0, IndirectSpecularOcclusion, saturate((UnoccludedAngle - .1f) / .2f)); } }
60 Записывает в IndirectSpecularOcclusion значение lerp(IndirectSpecularOcclusion, 1, OcclusionTintAndMinOcclusion.w)
61 Записывает в ExtraIndirectSpecular значение (1 - IndirectSpecularOcclusion) * OcclusionTintAndMinOcclusion.xyz
62 Записывает в IndirectDiffuseOcclusion значение lerp(BentNormalLength, 1, OcclusionTintAndMinOcclusion.w)
```

<a id="sym-928809"></a>

## GetDynamicSkyIndirectIrradiance

Shaders/Private/SkyLightingShared.ush, строка 66 · function

```
float GetDynamicSkyIndirectIrradiance(float3 BentNormal,float3 WorldNormal)
```

AST · строки 66–71

```
68 Объявляет — float SkyVisibility = length(BentNormal);
69 Объявляет — float3 DiffuseLookup = GetSkySHDiffuse(WorldNormal) * View.SkyLightColor.rgb;
70 Возвращает Luminance(DiffuseLookup) * SkyVisibility
```

<a id="sym-928810"></a>

## GetSlateShaderType

Shaders/Private/SlateElementPixelShader.usf, строка 38 · function

```
uint GetSlateShaderType()
```

AST · строки 38–45

```
40 Ветка препроцессора — #if SHADER_TYPE == ST_Dynamic
41   Возвращает DrawFlags.y
42   Ветка препроцессора — #else
43     Возвращает SHADER_TYPE
```

<a id="sym-928811"></a>

## ApplyContrast

Shaders/Private/SlateElementPixelShader.usf, строка 76 · function

```
half4 ApplyContrast(half4 InColor)
```

AST с фрагментами · строки 76–85

```
78 Объявляет — FLATTEN if( GammaAndAlphaValues.w != 1.0f )
80 Объявляет — float ContrastMidpoint = 0.25;
81 Записывает в InColor.rgb значение saturate(((InColor.rgb - ContrastMidpoint) * GammaAndAlphaValues.w) + ContrastMidpoint)
84 Возвращает InColor
```

<a id="sym-928812"></a>

## GammaCorrect

Shaders/Private/SlateElementPixelShader.usf, строка 87 · function

```
half3 GammaCorrect(half3 InColor)
```

AST с фрагментами · строки 87–99

```
89 Объявляет — half3 CorrectedColor = InColor;
91 Ветка препроцессора — #if SOURCE_IN_LINEAR_SPACE
92   Объявляет — FLATTEN if( GammaAndAlphaValues.y != 1.0f )
94   Записывает в CorrectedColor значение ApplyGammaCorrection(CorrectedColor, GammaAndAlphaValues.x)
98 Возвращает CorrectedColor
```

<a id="sym-928813"></a>

## GetSlateUVs

Shaders/Private/SlateElementPixelShader.usf, строка 101 · function

```
void GetSlateUVs(VertexToPixelInterpolants Interpolants,inout float2 UVs[8])
```

AST · строки 101–127

```
103 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS > 0
104   Записывает в UVs[0] значение SLATE_UV0( Interpolants )
106 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS > 1
107   Записывает в UVs[1] значение SLATE_UV1( Interpolants )
109 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS > 2
110   Записывает в UVs[2] значение SLATE_UV2( Interpolants )
112 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS > 3
113   Записывает в UVs[3] значение SLATE_UV3( Interpolants )
115 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS > 4
116   Записывает в UVs[4] значение SLATE_UV4( Interpolants )
118 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS > 5
119   Записывает в UVs[5] значение SLATE_UV5( Interpolants )
121 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS > 6
122   Записывает в UVs[6] значение SLATE_UV6( Interpolants )
124 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS > 7
125   Записывает в UVs[7] значение SLATE_UV7( Interpolants )
```

<a id="sym-928814"></a>

## FillTexCoords

Shaders/Private/SlateElementPixelShader.usf, строка 130 · function

```
void FillTexCoords(inout FMaterialPixelParameters Parameters,VertexToPixelInterpolants InVertex,float2 InDefaultUV)
```

AST с фрагментами · строки 130–184

```
132 Объявляет — const uint ShaderType = GetSlateShaderType();
134 Если (ShaderType == ST_GrayscaleFont || ShaderType == ST_ColorFont || ShaderType == ST_SdfFont || ShaderType == ST_MsdfFont)
136   Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS == 1
138     Записывает в Parameters.TexCoords[0] значение SLATE_UV1( InVertex )
139     Ветка препроцессора — #elif NUM_MATERIAL_TEXCOORDS == 2
141       Записывает в Parameters.TexCoords[0] значение SLATE_UV1( InVertex )
142       Записывает в Parameters.TexCoords[1] значение InVertex.MaterialTexCoords
145   Завершает вызов без значения
148 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS > 0
149   Если (ShaderType == ST_Custom || NUM_CUSTOMIZED_UVS != 0)
152     Объявляет — float2 UVs[8];
152     Вызывает GetSlateUVs(InVertex, UVs)
153     Объявляет — UNROLL for (int CoordinateIndex = 0;
154     Операция — CoordinateIndex < NUM_MATERIAL_TEXCOORDS
154     Фрагмент с неоднозначным синтаксисом — CoordinateIndex++)
156     Записывает в Parameters.TexCoords[CoordinateIndex] значение UVs[CoordinateIndex]
159     Завершает вызов без значения
163 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS == 1
164   Записывает в Parameters.TexCoords[0] значение InDefaultUV
165   Ветка препроцессора — #elif NUM_MATERIAL_TEXCOORDS == 2
166     Записывает в Parameters.TexCoords[0] значение InDefaultUV
167     Записывает в Parameters.TexCoords[1] значение SLATE_UV0(InVertex)
168     Ветка препроцессора — #elif NUM_MATERIAL_TEXCOORDS == 3
169       Записывает в Parameters.TexCoords[0] значение InDefaultUV
170       Записывает в Parameters.TexCoords[1] значение SLATE_UV0(InVertex)
171       Записывает в Parameters.TexCoords[2] значение SLATE_UV1(InVertex)
172       Ветка препроцессора — #elif NUM_MATERIAL_TEXCOORDS >= 4
173         Записывает в Parameters.TexCoords[0] значение InDefaultUV
174         Записывает в Parameters.TexCoords[1] значение SLATE_UV0(InVertex)
175         Записывает в Parameters.TexCoords[2] значение SLATE_UV1(InVertex)
177         Объявляет — float2 UVs[8];
177         Вызывает GetSlateUVs(InVertex, UVs)
178         Объявляет — UNROLL for (int CoordinateIndex = 3;
179         Операция — CoordinateIndex < NUM_MATERIAL_TEXCOORDS
179         Фрагмент с неоднозначным синтаксисом — CoordinateIndex++)
181         Записывает в Parameters.TexCoords[CoordinateIndex] значение UVs[CoordinateIndex]
```

<a id="sym-928815"></a>

## GetMaterialColor

Shaders/Private/SlateElementPixelShader.usf, строка 186 · function

```
half4 GetMaterialColor(VertexToPixelInterpolants InVertex,float2 MeshUV,float4 InFontSignedDistanceData=float4 (0.0,0.0,0.0,0.0))
```

AST · строки 186–261

```
188 Записывает в ResolvedView значение ResolveView()
189 Объявляет — FMaterialPixelParameters Parameters = MakeInitializedMaterialPixelParameters();
192 Вызывает FillTexCoords( Parameters, InVertex, MeshUV )
194 Записывает в Parameters.VertexColor значение InVertex.Color
195 Ветка препроцессора — #if SHADER_TYPE == ST_GrayscaleFont || SHADER_TYPE == ST_ColorFont || SHADER_TYPE == ST_SdfFont || SHADER_TYPE == ST_MsdfFont || SHADER_TYPE == ST_Dynamic
196   Записывает в Parameters.FontSignedDistanceData значение InFontSignedDistanceData
199 Объявляет — FPixelMaterialInputs PixelMaterialInputs;
200 Вызывает CalcMaterialParameters( Parameters, PixelMaterialInputs, InVertex.Position, true )
203 Вызывает GetMaterialCoverageAndClipping( Parameters, PixelMaterialInputs )
205 Объявляет — half4 OutColor;
207 Ветка препроцессора — #if SUBSTRATE_ENABLED && TEMPLATE_USES_SUBSTRATE
210   Объявляет — FSubstratePixelHeader SubstratePixelHeader = Parameters.GetFrontSubstrateHeader();
211   Объявляет — FSubstrateBSDF UnlitBSDF = SubstratePixelHeader.SubstrateTree.BSDFs[0];
212   Вызывает UnlitBSDF.SubstrateSanitizeBSDF()
214   Объявляет — float3 UnlitLuminance = BSDF_GETEMISSIVE(UnlitBSDF);
215   Объявляет — float3 UnlitTransmittance= UNLIT_TRANSMITTANCE(UnlitBSDF);
216   Объявляет — float UnlitGreyCoverage = 1.0 - UnlitTransmittance.x;
218   Ветка препроцессора — #if ((SUBSTRATE_OPAQUE_DEFERRED || (SUBSTRATE_OPAQUE_MATERIAL && SUBSTRATE_FORWARD_SHADING)))
220     Записывает в OutColor значение half4(UnlitLuminance, 1.0f)
222     Ветка препроцессора — #else // SUBSTRATE_OPAQUE_DEFERRED
224       Ветка препроцессора — #if MATERIALBLENDING_ALPHACOMPOSITE
226         Ветка препроцессора — #if SUBSTRATE_USE_PREMULTALPHA_OVERRIDE // AlphaComposite - Premultiplied alpha blending
227           Записывает в UnlitGreyCoverage значение GetMaterialOpacity(PixelMaterialInputs)
229         Записывает в OutColor значение half4(UnlitLuminance, UnlitGreyCoverage)
231         Ветка препроцессора — #elif MATERIALBLENDING_MODULATE
232           Записывает в OutColor значение half4(UnlitTransmittance, 0.0f)
233           Ветка препроцессора — #elif MATERIALBLENDING_ALPHAHOLDOUT
234             Записывает в OutColor значение half4(0.0f, 0.0f, 0.0f, UnlitGreyCoverage)
235             Ветка препроцессора — #elif MATERIALBLENDING_ADDITIVE
236               Записывает в OutColor значение half4(UnlitLuminance, 1.0)
237               Ветка препроцессора — #else // MATERIALBLENDING_TRANSLUCENT
238                 Записывает в OutColor значение half4(UnlitLuminance, UnlitBSDF.Coverage)
243   Ветка препроцессора — #else // SUBSTRATE_ENABLED
245     Объявляет — half Opacity = GetMaterialOpacity(PixelMaterialInputs);
246     Объявляет — half3 Color = GetMaterialEmissive(PixelMaterialInputs);
248     Ветка препроцессора — #if MATERIALBLENDING_ADDITIVE
249       Записывает в OutColor значение half4(Color * Opacity, 0.0f)
250       Ветка препроцессора — #else
251         Записывает в OutColor значение half4(Color, Opacity)
256 Ветка препроцессора — #if MATERIAL_VIRTUALTEXTURE_FEEDBACK
257   Вызывает FinalizeVirtualTextureFeedback(Parameters.VirtualTextureFeedback, Parameters.SvPosition, View.VTFeedbackBuffer)
260 Возвращает OutColor
```

<a id="sym-928816"></a>

## GetTextureColor

Shaders/Private/SlateElementPixelShader.usf, строка 265 · function

```
half4 GetTextureColor(VertexToPixelInterpolants InVertex,float2 UV)
```

AST · строки 265–295

```
267 Объявляет — half4 BaseColor;
269 Ветка препроцессора — #if SAMPLE_VIRTUAL_TEXTURE
270   Объявляет — FVirtualTextureFeedbackParams VirtualTextureFeedback;
271   Вызывает InitializeVirtualTextureFeedback(VirtualTextureFeedback)
272   Объявляет — VTPageTableUniform PageTableUniform = VTPageTableUniform_Unpack(SlateElementVirtualTextureParams.PackedPageTableUniform0, SlateElementVirtualTextureParams.PackedPageTableUniform1);
273   Объявляет — VTPageTableResult PageTableResult = TextureLoadVirtualPageTable(SlateElementVirtualTextureParams.PageTableTexture, PageTableUniform, UV, VTADDRESSMODE_WRAP, VTADDRESSMODE_WRAP, 0.0f, InVertex.Position.xy, VirtualTextureFeedback);
274   Записывает в BaseColor значение TextureVirtualSampleLevel(ElementTexture, ElementTextureSampler, PageTableResult, SlateElementVirtualTextureParams.LayerIndex, VTUniform_Unpack(SlateElementVirtualTextureParams.PackedUniform))
275   Вызывает FinalizeVirtualTextureFeedback(VirtualTextureFeedback, SlateElementVirtualTextureParams.FeedbackParams, InVertex.Position, SlateElementVirtualTextureParams.FeedbackBuffer)
276   Ветка препроцессора — #else
277     Записывает в BaseColor значение Texture2DSample(ElementTexture, ElementTextureSampler, UV )
280 Ветка препроцессора — #if USE_TEXTURE_GRAYSCALE
281   Ветка препроцессора — #if !USE_TEXTURE_ALPHA
282     Записывает в BaseColor.rgb значение BaseColor.rrr
283     Записывает в BaseColor.a значение 1
284     Ветка препроцессора — #else
285       Записывает в BaseColor.a значение BaseColor.r
286       Записывает в BaseColor.rgb значение half3(1,1,1)
288   Ветка препроцессора — #else
289     Ветка препроцессора — #if !USE_TEXTURE_ALPHA
290       Записывает в BaseColor.a значение 1.0f
294 Возвращает BaseColor
```

<a id="sym-928817"></a>

## GetColor

Shaders/Private/SlateElementPixelShader.usf, строка 299 · function

```
half4 GetColor(VertexToPixelInterpolants InVertex,FMaterialColorParameters MaterialColorParameters)
```

AST · строки 299–325

```
301 Объявляет — half4 FinalColor;
303 Ветка препроцессора — #if USE_MATERIALS
304   Объявляет — half4 BaseColor = MaterialColorParameters.MaterialColor;
305   Ветка препроцессора — #else
306     Объявляет — half4 BaseColor = GetTextureColor( InVertex, MaterialColorParameters.MeshUVs );
309 Объявляет — const uint ShaderType = GetSlateShaderType();
311 Если (ShaderType == ST_Custom)
314   Записывает в FinalColor значение BaseColor
316 Иначе
318   Записывает в FinalColor значение BaseColor * InVertex.Color
319   Ветка препроцессора — #if USE_MATERIALS && MATERIALBLENDING_ADDITIVE
320     Обновляет FinalColor операцией *= с InVertex.Color.a
324 Возвращает FinalColor
```

<a id="sym-928818"></a>

## SampleFontSignedDistance

Shaders/Private/SlateElementPixelShader.usf, строка 327 · function

```
FontSignedDistanceSample SampleFontSignedDistance(float2 TextureCoordinate)
```

AST с фрагментами · строки 327–348

```
329 Объявляет — FontSignedDistanceSample OutSample;
330 Объявляет — const MaterialFloat4 MultiDistance = Texture2DSample(ElementTexture, ElementTextureSampler, TextureCoordinate);
332 Объявляет — const uint ShaderType = GetSlateShaderType();
334 Если (GetSlateShaderType() == ST_MsdfFont)
336   Записывает в OutSample.DistanceSample значение max(min(MultiDistance.r, MultiDistance.g), min(max(MultiDistance.r, MultiDistance.g), MultiDistance.b))
337   Записывает в OutSample.SmoothDistanceSample значение MultiDistance.a
339 Иначе
341   Записывает в OutSample.DistanceSample значение lerp(MultiDistance A8_SAMPLE_MASK, MultiDistance.a, ShaderParams2.x)
342   Записывает в OutSample.SmoothDistanceSample значение OutSample.DistanceSample
345 Объявляет — const float2 ScreenSpaceTextureSize = float2(1.0, 1.0) / fwidth(TextureCoordinate);
346 Записывает в OutSample.ScreenSpaceSpread значение max(dot(ShaderParams.xy, ScreenSpaceTextureSize), 1.0)
347 Возвращает OutSample
```

<a id="sym-928819"></a>

## GetFontSignedDistanceOpacity

Shaders/Private/SlateElementPixelShader.usf, строка 350 · function

```
float GetFontSignedDistanceOpacity(FontSignedDistanceSample InSample)
```

AST · строки 350–354

```
352 Объявляет — const float ScreenSpaceDistance = (InSample.DistanceSample - ShaderParams.z) * InSample.ScreenSpaceSpread;
353 Возвращает saturate(ScreenSpaceDistance + 0.5)
```

<a id="sym-928820"></a>

## GetFontSignedDistanceData

Shaders/Private/SlateElementPixelShader.usf, строка 357 · function

```
float4 GetFontSignedDistanceData(FontSignedDistanceSample InSample)
```

AST · строки 357–363

```
359 Объявляет — const float EmSignedDistance = (InSample.DistanceSample - ShaderParams.z) * ShaderParams.w;
360 Объявляет — const float EmSmoothDistance = (InSample.SmoothDistanceSample - ShaderParams.z) * ShaderParams.w;
361 Объявляет — const float EmPxFactor = InSample.ScreenSpaceSpread / ShaderParams.w;
362 Возвращает float4(EmSignedDistance, EmSmoothDistance, EmPxFactor, GetFontSignedDistanceOpacity(InSample))
```

<a id="sym-928821"></a>

## GetSdfTextElementColor

Shaders/Private/SlateElementPixelShader.usf, строка 366 · function

```
half4 GetSdfTextElementColor(VertexToPixelInterpolants InVertex,FMaterialColorParameters MaterialColorParameters)
```

AST · строки 366–385

```
368 Объявляет — const FontSignedDistanceSample SdfSample = MaterialColorParameters.SdfSample;
369 Объявляет — half4 OutColor = InVertex.Color;
370 Ветка препроцессора — #if USE_MATERIALS
371   Объявляет — const float4 SdfData = MaterialColorParameters.SdfData;
372   Обновляет OutColor операцией *= с MaterialColorParameters.MaterialColor
373   Если (ShaderParams2.y < 0.5)
375     Ветка препроцессора — #if MATERIALBLENDING_ADDITIVE || MATERIALBLENDING_ALPHACOMPOSITE
376       Обновляет OutColor операцией *= с SdfData.a
377       Ветка препроцессора — #else
378         Обновляет OutColor.a операцией *= с SdfData.a
381   Ветка препроцессора — #else // !USE_MATERIALS
382     Обновляет OutColor.a операцией *= с GetFontSignedDistanceOpacity(SdfSample)
384 Возвращает OutColor
```

<a id="sym-928822"></a>

## GetFontElementSampledColor

Shaders/Private/SlateElementPixelShader.usf, строка 387 · function

```
MaterialFloat4 GetFontElementSampledColor(VertexToPixelInterpolants InVertex)
```

AST · строки 387–406

```
389 Объявляет — float2 AtlasTextureCoordinates = SLATE_UV0( InVertex );
390 Объявляет — MaterialFloat4 SampledColor = MaterialFloat4(1,1,1,1);
392 Если (GetSlateShaderType() == ST_GrayscaleFont)
394   Ветка препроцессора — #if USE_MATERIALS && (MATERIALBLENDING_ADDITIVE || MATERIALBLENDING_ALPHACOMPOSITE)
395     Обновляет SampledColor операцией *= с Texture2DSample_A8(ElementTexture, ElementTextureSampler, AtlasTextureCoordinates)
396     Ветка препроцессора — #else
397       Записывает в SampledColor.a значение Texture2DSample_A8(ElementTexture, ElementTextureSampler, AtlasTextureCoordinates)
400 Иначе
402   Записывает в SampledColor значение Texture2DSample(ElementTexture, ElementTextureSampler, AtlasTextureCoordinates)
405 Возвращает SampledColor
```

<a id="sym-928823"></a>

## GetFontElementColor

Shaders/Private/SlateElementPixelShader.usf, строка 408 · function

```
half4 GetFontElementColor(VertexToPixelInterpolants InVertex,FMaterialColorParameters MaterialColorParameters)
```

AST · строки 408–424

```
410 Объявляет — MaterialFloat4 SampledColor = MaterialColorParameters.FontSampledColor;
412 Объявляет — half4 OutColor = InVertex.Color;
413 Ветка препроцессора — #if USE_MATERIALS
414   Обновляет OutColor операцией *= с MaterialColorParameters.MaterialColor
415   Если (ShaderParams2.y < 0.5)
417     Обновляет OutColor операцией *= с half4(SampledColor)
419   Ветка препроцессора — #else
420     Обновляет OutColor операцией *= с half4(SampledColor)
423 Возвращает OutColor
```

<a id="sym-928824"></a>

## GetDefaultElementColor

Shaders/Private/SlateElementPixelShader.usf, строка 426 · function

```
half4 GetDefaultElementColor(VertexToPixelInterpolants InVertex,FMaterialColorParameters MaterialColorParameters)
```

Возвращает результат GetColor с аргументами  InVertex, MaterialColorParameters . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 426–429

```
428 Возвращает GetColor( InVertex, MaterialColorParameters )
```

<a id="sym-928825"></a>

## GetBorderElementColorUV

Shaders/Private/SlateElementPixelShader.usf, строка 431 · function

```
float2 GetBorderElementColorUV(VertexToPixelInterpolants InVertex)
```

AST · строки 431–463

```
433 Объявляет — float4 TextureCoordinates = InVertex.TextureCoordinates0;
434 Объявляет — float2 NewUV;
435 Если ( TextureCoordinates.z == 0.0f && TextureCoordinates.w == 0.0f )
437   Записывает в NewUV значение TextureCoordinates.xy
439 Иначе
441   Объявляет — float2 MinUV;
442   Объявляет — float2 MaxUV;
444   Если ( TextureCoordinates.z > 0 )
446     Записывает в MinUV значение float2(ShaderParams.x,0)
447     Записывает в MaxUV значение float2(ShaderParams.y,1)
448     Записывает в TextureCoordinates.w значение 1.0f
450   Иначе
452     Записывает в MinUV значение float2(0,ShaderParams.z)
453     Записывает в MaxUV значение float2(1,ShaderParams.w)
454     Записывает в TextureCoordinates.z значение 1.0f
457   Записывает в NewUV значение TextureCoordinates.xy*TextureCoordinates.zw
458   Записывает в NewUV значение frac(NewUV)
459   Записывает в NewUV значение lerp(MinUV,MaxUV,NewUV)
462 Возвращает NewUV
```

<a id="sym-928826"></a>

## GetBorderElementColor

Shaders/Private/SlateElementPixelShader.usf, строка 465 · function

```
half4 GetBorderElementColor(VertexToPixelInterpolants InVertex,FMaterialColorParameters MaterialColorParameters)
```

Возвращает результат GetColor с аргументами  InVertex, MaterialColorParameters . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 465–468

```
467 Возвращает GetColor( InVertex, MaterialColorParameters )
```

<a id="sym-928827"></a>

## GetRoundedBoxElementColor

Shaders/Private/SlateElementPixelShader.usf, строка 470 · function

```
half4 GetRoundedBoxElementColor(VertexToPixelInterpolants InVertex,FMaterialColorParameters MaterialColorParameters)
```

AST · строки 470–473

```
472 Возвращает GetRoundedBoxElementColorInternal(ShaderParams.zw, InVertex.MaterialTexCoords.xy, ShaderParams.y, ShaderParams2, GetColor(InVertex, MaterialColorParameters), InVertex.SecondaryColor)
```

<a id="sym-928828"></a>

## ModulateDashedLine

Shaders/Private/SlateElementPixelShader.usf, строка 486 · function

```
float ModulateDashedLine(float Distance,float DashLength)
```

AST · строки 486–501

```
489 Обновляет DashLength операцией += с 1.f
491 Объявляет — const float HalfDash = 0.5f*DashLength;
492 Объявляет — const float Period = 2.0f*DashLength;
495 Объявляет — const float Interp = Distance - HalfDash + 0.5f;
496 Объявляет — const float Mod = Interp - Period*floor(Interp/Period);
499 Объявляет — const float TriWave = 2.0f * abs(Mod - DashLength) - DashLength;
500 Возвращает clamp(TriWave, -1.0f, 1.0f)*0.5f + 0.5f
```

<a id="sym-928829"></a>

## GetLineSegmentElementColor

Shaders/Private/SlateElementPixelShader.usf, строка 513 · function

```
half4 GetLineSegmentElementColor(VertexToPixelInterpolants InVertex)
```

AST · строки 513–529

```
515 Объявляет — const float2 Gradient = SLATE_UV0(InVertex);
516 Объявляет — const float2 DashParams = SLATE_UV1(InVertex);
519 Объявляет — const float2 OutsideFilterUV = float2(1.0f, 1.0f);
520 Объявляет — const float2 InsideFilterUV = float2(ShaderParams.x, 0.0f);
521 Объявляет — const float2 LineCoverage = smoothstep(OutsideFilterUV, InsideFilterUV, abs(Gradient));
523 Объявляет — const float DashLength = DashParams.y;
524 Объявляет — const float DashAlpha = ModulateDashedLine(DashParams.x, DashParams.y);
526 Объявляет — half4 Color = InVertex.Color;
527 Обновляет Color.a операцией *= с LineCoverage.x * LineCoverage.y * DashAlpha
528 Возвращает Color
```

<a id="sym-928830"></a>

## GetMaterialColorParameters

Shaders/Private/SlateElementPixelShader.usf, строка 531 · function

```
FMaterialColorParameters GetMaterialColorParameters(VertexToPixelInterpolants InVertex,const uint ShaderType)
```

AST · строки 531–570

```
533 Объявляет — FMaterialColorParameters Output = (FMaterialColorParameters)0;
534 Записывает в Output.bNeedMaterialColor значение true
536 Если (ShaderType == ST_Default || ShaderType == ST_Custom)
538   Записывает в Output.MeshUVs значение SLATE_UV0(InVertex) * SLATE_UV1(InVertex)
540 Иначе
540   Если (ShaderType == ST_RoundedBox)
542     Записывает в Output.MeshUVs значение SLATE_UV0(InVertex) * SLATE_UV1(InVertex)
544   Иначе
544     Если (ShaderType == ST_Border)
546       Записывает в Output.MeshUVs значение GetBorderElementColorUV(InVertex)
548     Иначе
548       Если (ShaderType == ST_GrayscaleFont || ShaderType == ST_ColorFont)
550         Записывает в Output.MeshUVs значение float2(0,0)
551         Записывает в Output.FontSampledColor значение GetFontElementSampledColor(InVertex)
552         Записывает в Output.SdfData значение float4(0, 0, 0, Output.FontSampledColor.a)
554       Иначе
554         Если (ShaderType == ST_SdfFont || ShaderType == ST_MsdfFont)
556           Записывает в Output.MeshUVs значение float2(0, 0)
557           Записывает в Output.SdfSample значение SampleFontSignedDistance(SLATE_UV0(InVertex))
558           Ветка препроцессора — #if USE_MATERIALS
559             Записывает в Output.SdfData значение GetFontSignedDistanceData(Output.SdfSample)
562         Иначе
564           Записывает в Output.bNeedMaterialColor значение false
566           Записывает в Output.MeshUVs значение float2(0, 0)
569 Возвращает Output
```

<a id="sym-928831"></a>

## Main

Shaders/Private/SlateElementPixelShader.usf, строка 572 · prototype

```
HALF4_TYPE Main(VertexToPixelInterpolants VIn)
```

AST файла с фрагментами · строки 572–662

```
574 Объявляет — half4 OutColor;
575 Объявляет — const uint ShaderType = GetSlateShaderType();
577 Объявляет — FMaterialColorParameters MaterialColorParameters = GetMaterialColorParameters(VIn, ShaderType);
579 Объявляет — BRANCH if (MaterialColorParameters.bNeedMaterialColor)
582 Ветка препроцессора — #if USE_MATERIALS
583   Записывает в MaterialColorParameters.MaterialColor значение GetMaterialColor(VIn, MaterialColorParameters.MeshUVs, MaterialColorParameters.SdfData)
587 Если (ShaderType == ST_Default || ShaderType == ST_Custom)
589   Записывает в OutColor значение GetDefaultElementColor(VIn, MaterialColorParameters)
591 Иначе
591   Если (ShaderType == ST_RoundedBox)
593     Записывает в OutColor значение GetRoundedBoxElementColor( VIn, MaterialColorParameters )
595   Иначе
595     Если (ShaderType == ST_Border)
597       Записывает в OutColor значение GetBorderElementColor(VIn, MaterialColorParameters)
599     Иначе
599       Если (ShaderType == ST_GrayscaleFont || ShaderType == ST_ColorFont)
601         Записывает в OutColor значение GetFontElementColor(VIn, MaterialColorParameters)
603       Иначе
603         Если (ShaderType == ST_SdfFont || ShaderType == ST_MsdfFont)
605           Записывает в OutColor значение GetSdfTextElementColor(VIn, MaterialColorParameters)
607         Иначе
609           Записывает в OutColor значение GetLineSegmentElementColor(VIn)
615 Ветка препроцессора — #if USE_MATERIALS
616   Объявляет — const half DrawDisabledEffect = DrawFlags.x;
617   Ветка препроцессора — #else
618     Ветка препроцессора — #if DRAW_DISABLED_EFFECT
619       Объявляет — const half DrawDisabledEffect = 1;
620       Ветка препроцессора — #else
621         Объявляет — const half DrawDisabledEffect = 0;
625 Если (DrawDisabledEffect != 0)
627   Ветка препроцессора — #if USE_LEGACY_DISABLED_EFFECT
628     Ветка препроцессора — #if SOURCE_IN_LINEAR_SPACE
629       Объявляет — half3 LumCoeffs = half3( 0.3, 0.59, .11 );
630       Объявляет — half3 Grayish = half3(.1, .1, .1);
631       Ветка препроцессора — #else
633         Объявляет — half3 LumCoeffs = float3( 0.5843, 0.7921, 0.3647 );
634         Объявляет — half3 Grayish = float3(0.349, 0.349, 0.349);
638     Объявляет — half Lum = dot( LumCoeffs, OutColor.rgb );
639     Записывает в OutColor.rgb значение lerp( OutColor.rgb, float3(Lum,Lum,Lum), .8 )
640     Записывает в OutColor.rgb значение lerp( OutColor.rgb, Grayish, clamp( distance( OutColor.rgb, Grayish ), 0, .8) )
641     Ветка препроцессора — #else
645       Обновляет OutColor.a операцией *= с .45f
650 Записывает в OutColor значение ApplyContrast(OutColor)
653 Записывает в OutColor.rgb значение GammaCorrect(OutColor.rgb)
655 Ветка препроцессора — #if !USE_MATERIALS
658   Записывает в OutColor.a значение lerp(OutColor.a, 1 - OutColor.a, GammaAndAlphaValues.z)
661 Возвращает OutColor
```

<a id="sym-928832"></a>

## GetSample

Shaders/Private/SlatePostProcessPixelShader.usf, строка 23 · function

```
float4 GetSample(float Weight,float Offset,float2 UV)
```

AST · строки 23–34

```
25 Объявляет — const float2 MinUV = UVBounds.xy;
26 Объявляет — const float2 MaxUV = UVBounds.zw;
27 Объявляет — const float2 Direction = BufferSizeAndDirection.zw;
28 Объявляет — const float2 BufferSize = BufferSizeAndDirection.xy;
29 Объявляет — const float2 UVOffset = float2(Offset*BufferSize.x*Direction.x, Offset*BufferSize.y*Direction.y);
31 Возвращает Texture2DSample(ElementTexture, ElementTextureSampler, clamp(UV + UVOffset, MinUV, MaxUV)) * Weight + Texture2DSample(ElementTexture, ElementTextureSampler, clamp(UV - UVOffset, MinUV, MaxUV)) * Weight
```

<a id="sym-928833"></a>

## cross

Shaders/Private/SlateShaderCommon.ush, строка 64 · function

```
float cross(float2 a,float2 b)
```

AST · строки 64–67

```
66 Возвращает a.x*b.y - a.y*b.x
```

<a id="sym-928834"></a>

## GetRoundedBoxDistance

Shaders/Private/SlateShaderCommon.ush, строка 69 · function

```
float GetRoundedBoxDistance(float2 pos,float2 center,float radius,float inset)
```

AST · строки 69–82

```
72 Записывает в pos значение abs(pos - center)
75 Записывает в pos значение pos - (center - float2(radius + inset, radius + inset))
81 Возвращает lerp( length(pos) - radius, max(pos.x - radius, pos.y - radius), float(pos.x <= 0 || pos.y <=0) )
```

<a id="sym-928835"></a>

## GetRoundedBoxElementColorInternal

Shaders/Private/SlateShaderCommon.ush, строка 84 · function

```
float4 GetRoundedBoxElementColorInternal(float2 size,float2 UV,float thickness,float4 cornerRadii,float4 fillColor,float4 borderColor)
```

AST · строки 84–120

```
86 Объявляет — float2 pos = size * UV;
87 Объявляет — float2 center = size / 2.0;
92 Объявляет — float2 quadrant = step(UV, float2(.5,.5));
94 Объявляет — float left = lerp(cornerRadii.y, cornerRadii.x, quadrant.x);
95 Объявляет — float right = lerp(cornerRadii.z, cornerRadii.w, quadrant.x);
96 Объявляет — float radius = lerp(right, left, quadrant.y);
99 Объявляет — float dext = GetRoundedBoxDistance(pos, center, radius, 0.0);
100 Объявляет — float din = GetRoundedBoxDistance(pos, center, max(radius - thickness, 0), thickness);
103 Объявляет — float bi_spread = 1.0;
104 Объявляет — float bi = smoothstep(bi_spread, -bi_spread, dext);
106 Объявляет — float fi_spread = .5;
107 Объявляет — float fi = smoothstep(fi_spread, -fi_spread, din);
109 Объявляет — float4 fill = fillColor;
110 Объявляет — float4 border = borderColor;
113 Объявляет — float4 OutColor = lerp(border, fill, float(thickness > radius));
114 Записывает в OutColor.a значение 0.0
117 Записывает в OutColor значение lerp(OutColor, border, bi)
118 Записывает в OutColor значение lerp(OutColor, fill, fi)
119 Возвращает OutColor
```

<a id="sym-928836"></a>

## EvaluateVertexMaterialAttributes

Shaders/Private/SlateVertexShader.usf, строка 78 · prototype

```
EvaluateVertexMaterialAttributes(VertexParameters)
```

Употребления имени в той же области · [строка 309](symbols-0921.md#sym-920125) · [строка 374](symbols-0921.md#sym-920179) · [строка 602](symbols-0923.md#sym-922571) · [строка 771](symbols-0923.md#sym-922957)

Комментарий исходника

```
This needs to be called after MakeMaterialLWCData, so that GetWorldPosition can be used :
```

<a id="sym-928837"></a>

## GetMaterialCustomizedUVs

Shaders/Private/SlateVertexShader.usf, строка 83 · prototype

```
GetMaterialCustomizedUVs(VertexParameters,CustomizedUVs)
```

Вхождение вызова · строки 83–83

```
83 В теле другой функции вызывается GetMaterialCustomizedUVs(VertexParameters, CustomizedUVs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928838"></a>

## SLATE_UV0

Shaders/Private/SlateVertexShader.usf, строка 85 · prototype

```
SLATE_UV0(VOut)
```

[Одноимённые определения макроса](macros.md#macro-1819)

<a id="sym-928839"></a>

## SLATE_UV1

Shaders/Private/SlateVertexShader.usf, строка 87 · prototype

```
SLATE_UV1(VOut)
```

[Одноимённые определения макроса](macros.md#macro-1820)

<a id="sym-928840"></a>

## SLATE_UV2

Shaders/Private/SlateVertexShader.usf, строка 90 · prototype

```
SLATE_UV2(VOut)
```

[Одноимённые определения макроса](macros.md#macro-1821)

<a id="sym-928841"></a>

## SLATE_UV3

Shaders/Private/SlateVertexShader.usf, строка 93 · prototype

```
SLATE_UV3(VOut)
```

[Одноимённые определения макроса](macros.md#macro-1822)

<a id="sym-928842"></a>

## SLATE_UV4

Shaders/Private/SlateVertexShader.usf, строка 96 · prototype

```
SLATE_UV4(VOut)
```

[Одноимённые определения макроса](macros.md#macro-1823)

<a id="sym-928843"></a>

## SLATE_UV5

Shaders/Private/SlateVertexShader.usf, строка 99 · prototype

```
SLATE_UV5(VOut)
```

[Одноимённые определения макроса](macros.md#macro-1824)

<a id="sym-928844"></a>

## SLATE_UV6

Shaders/Private/SlateVertexShader.usf, строка 102 · prototype

```
SLATE_UV6(VOut)
```

[Одноимённые определения макроса](macros.md#macro-1825)

<a id="sym-928845"></a>

## SLATE_UV7

Shaders/Private/SlateVertexShader.usf, строка 105 · prototype

```
SLATE_UV7(VOut)
```

[Одноимённые определения макроса](macros.md#macro-1826)

<a id="sym-928846"></a>

## EvaluateVertexMaterialAttributes

Shaders/Private/SlateVertexShader.usf, строка 116 · prototype

```
EvaluateVertexMaterialAttributes(VertexParameters)
```

Вхождение вызова · строки 116–116

```
116 В теле другой функции вызывается EvaluateVertexMaterialAttributes(VertexParameters). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928847"></a>

## SobolPixel

Shaders/Private/SobolRandom.ush, строка 24 · function

```
uint2 SobolPixel(uint2 Pixel)
```

AST · строки 24–31

```
27 Объявляет — int3 SobolLo = int3(Pixel & 0xfu, 0);
28 Объявляет — int3 SobolHi = int3((Pixel >> 4u) & 0xfu, 0) + int3(16, 0, 0);
29 Объявляет — uint Packed = View.SobolSamplingTexture.Load(SobolLo) ^ View.SobolSamplingTexture.Load(SobolHi);
30 Возвращает uint2(Packed, Packed << 8u) & 0xff00u
```

<a id="sym-928848"></a>

## SobolIndex

Shaders/Private/SobolRandom.ush, строка 38 · function

```
uint2 SobolIndex(uint2 Base,int Index,int Bits=10)
```

AST с фрагментами · строки 38–51

```
40 Объявляет — uint2 SobolNumbers[10] = { uint2(0x8680u, 0x4c80u), uint2(0xf240u, 0x9240u), uint2(0x8220u, 0x0e20u), uint2(0x4110u, 0x1610u), uint2(0xa608u, 0x7608u), uint2(0x8a02u, 0x280au), uint2(0xe204u, 0x9e04u), uint2(0xa400u, 0x4682u), uint2(0xe300u, 0xa74du), uint2(0xb700u, 0x9817u), };
45 Объявляет — uint2 Result = Base;
46 Объявляет — UNROLL for (int b = 0;
46 Операция — b < 10 && b < Bits
46 Фрагмент с неоднозначным синтаксисом — ++b)
48 Обновляет Result операцией ^= с (Index & (1u << b)) ? SobolNumbers[b] : 0
50 Возвращает Result
```

<a id="sym-928849"></a>

## ComputePixelUniqueSobolRandSample

Shaders/Private/SobolRandom.ush, строка 54 · function

```
uint2 ComputePixelUniqueSobolRandSample(uint2 PixelCoord)
```

AST · строки 54–61

```
56 Объявляет — const uint TemporalBits = 10;
57 Объявляет — uint FrameIndexMod1024 = ReverseBitsN(GetPowerOfTwoModulatedFrameIndex(1u << TemporalBits), TemporalBits);
59 Объявляет — uint2 SobolBase = SobolPixel(PixelCoord);
60 Возвращает SobolIndex(SobolBase, FrameIndexMod1024, TemporalBits)
```

<a id="sym-928850"></a>

## SobolIndexToUniformUnitSquare

Shaders/Private/SobolRandom.ush, строка 64 · function

```
float2 SobolIndexToUniformUnitSquare(uint2 SobolRand)
```

AST · строки 64–67

```
66 Возвращает float2(SobolRand) * rcp(65536.0) + rcp(65536.0 * 2.0)
```

<a id="sym-928851"></a>

## SparseVolumeTextureApplyAddressModeMirror

Shaders/Private/SparseVolumeTexture/SparseVolumeTextureCommon.ush, строка 20 · function

```
float SparseVolumeTextureApplyAddressModeMirror(float v)
```

AST · строки 20–24

```
22 Объявляет — float t = frac(v * 0.5f) * 2.0f;
23 Возвращает 1.0f - abs(t - 1.0f)
```

<a id="sym-928852"></a>

## SparseVolumeTextureApplyAddressMode

Shaders/Private/SparseVolumeTexture/SparseVolumeTextureCommon.ush, строка 26 · function

```
float SparseVolumeTextureApplyAddressMode(float v,uint AddressMode)
```

AST · строки 26–40

```
32 Объявляет — const float MaxTextureSize = 65536.0f;
34 Выбор ветви — switch (AddressMode)
36   Ветка SVTADDRESSMODE_WRAP
36     Возвращает frac(v)
37   Ветка SVTADDRESSMODE_MIRROR
37     Возвращает SparseVolumeTextureApplyAddressModeMirror(v)
38   Ветка default
38     Возвращает clamp(v, 0.0f, 1.0f - (1.0f / MaxTextureSize))
```

<a id="sym-928853"></a>

## SparseVolumeTextureApplyAddressMode

Shaders/Private/SparseVolumeTexture/SparseVolumeTextureCommon.ush, строка 42 · function

```
float3 SparseVolumeTextureApplyAddressMode(float3 UVW,uint AddressU,uint AddressV,uint AddressW)
```

AST · строки 42–48

```
44 Возвращает float3( SparseVolumeTextureApplyAddressMode(UVW.x, AddressU), SparseVolumeTextureApplyAddressMode(UVW.y, AddressV), SparseVolumeTextureApplyAddressMode(UVW.z, AddressW))
```

<a id="sym-928854"></a>

## SparseVolumeTextureUnpackUniforms

Shaders/Private/SparseVolumeTexture/SparseVolumeTextureCommon.ush, строка 59 · function

```
FSparseVolumeTextureUniforms SparseVolumeTextureUnpackUniforms(const uint4 Packed0,const uint4 Packed1)
```

AST · строки 59–71

```
61 Объявляет — FSparseVolumeTextureUniforms Result;
62 Записывает в Result.VolumePageResolution значение asfloat(Packed0.xyz)
63 Записывает в Result.PageTableOffset.x значение float(Packed0.w & 0x7FFu)
64 Записывает в Result.PageTableOffset.y значение float((Packed0.w >> 11u) & 0x7FFu)
65 Записывает в Result.PageTableOffset.z значение float((Packed0.w >> 22u) & 0x3FFu)
66 Записывает в Result.TileDataTexelSize значение asfloat(Packed1.xyz)
67 Записывает в Result.FrameIndex значение int(Packed1.w & 0xFFFFu)
68 Записывает в Result.HighestMipLevel значение int((Packed1.w >> 16u) & 0xFFFFu)
70 Возвращает Result
```

<a id="sym-928855"></a>

## SparseVolumeTextureCalculateMipLevel

Shaders/Private/SparseVolumeTexture/SparseVolumeTextureCommon.ush, строка 73 · function

```
float SparseVolumeTextureCalculateMipLevel(FSparseVolumeTextureUniforms Uniforms,float3 UVWDDX,float3 UVWDDY,float MipBias,float2 SvPositionXY)
```

AST · строки 73–91

```
75 Объявляет — const float3 Resolution = Uniforms.VolumePageResolution * float(SPARSE_VOLUME_TILE_RES);
76 Объявляет — const float3 TexCoordDDX = UVWDDX * Resolution;
77 Объявляет — const float3 TexCoordDDY = UVWDDY * Resolution;
78 Объявляет — const float DDXLengthSquared = dot(TexCoordDDX, TexCoordDDX);
79 Объявляет — const float DDYLengthSquared = dot(TexCoordDDY, TexCoordDDY);
80 Объявляет — const float MaxLengthSquared = max(DDXLengthSquared, DDYLengthSquared);
81 Объявляет — const float ComputedMipLevel = 0.5f * log2(max(MaxLengthSquared, 1e-8f));
83 Ветка препроцессора — #if SPARSE_VOLUME_TEXTURE_SOFTWARE_LINEAR_MIP_FILTERING
84   Объявляет — const float Noise = 0.0f;
85   Ветка препроцессора — #else
86     Объявляет — const float Noise = InterleavedGradientNoise(SvPositionXY, View.StateFrameIndexMod8);
89 Объявляет — const float FinalMipLevelClamped = max(0.0f, ComputedMipLevel + MipBias + Noise);
90 Возвращает FinalMipLevelClamped
```

<a id="sym-928856"></a>

## SparseVolumeTextureGetVoxelCoord

Shaders/Private/SparseVolumeTexture/SparseVolumeTextureCommon.ush, строка 93 · function

```
float3 SparseVolumeTextureGetVoxelCoord(Texture3D<uint> PageTable,FSparseVolumeTextureUniforms Uniforms,float3 PageTableCoord,int MipLevel)
```

AST · строки 93–106

```
96 Объявляет — const uint PackedPhysicalTileCoord = PageTable.Load(int4(floor(PageTableCoord), MipLevel)).x;
97 Объявляет — const int3 PhysicalTileCoord = int3(PackedPhysicalTileCoord & 0xFFu, (PackedPhysicalTileCoord >> 8u) & 0xFFu, (PackedPhysicalTileCoord >> 16u) & 0xFFu);
98 Объявляет — const uint TileMipLevel = PackedPhysicalTileCoord >> 24u;
101 Объявляет — const float TileRcpMipLevelFactor = rcp(float(1u << (TileMipLevel - uint(MipLevel))));
102 Объявляет — const float3 FracTileCoord = frac(PageTableCoord * TileRcpMipLevelFactor);
104 Объявляет — const float3 VoxelCoord = float3(PhysicalTileCoord) * float(SPARSE_VOLUME_TILE_RES_PADDED) + (FracTileCoord * float(SPARSE_VOLUME_TILE_RES) + float(SPARSE_VOLUME_TILE_BORDER));
105 Возвращает VoxelCoord
```

<a id="sym-928857"></a>

## SparseVolumeTextureSamplePageTable

Shaders/Private/SparseVolumeTexture/SparseVolumeTextureCommon.ush, строка 108 · function

```
float3 SparseVolumeTextureSamplePageTable(Texture3D<uint> PageTable,FSparseVolumeTextureUniforms Uniforms,float3 UVW,uint AddressU,uint AddressV,uint AddressW,int MipLevel=0)
```

AST · строки 108–122

```
111 Записывает в UVW значение SparseVolumeTextureApplyAddressMode(UVW, AddressU, AddressV, AddressW)
112 Записывает в MipLevel значение clamp(MipLevel, 0, Uniforms.HighestMipLevel)
114 Объявляет — const float RcpMipLevelFactor = rcp(float(1u << (uint)MipLevel));
115 Объявляет — const float3 VolumePageCoord = UVW * Uniforms.VolumePageResolution;
116 Объявляет — const float3 MipPageTableOffset = floor(Uniforms.PageTableOffset * RcpMipLevelFactor);
117 Объявляет — const float3 PageTableCoord = VolumePageCoord * RcpMipLevelFactor - MipPageTableOffset;
119 Объявляет — const float3 VoxelCoord = SparseVolumeTextureGetVoxelCoord(PageTable, Uniforms, PageTableCoord, MipLevel);
120 Объявляет — const float3 VoxelUVW = VoxelCoord * Uniforms.TileDataTexelSize;
121 Возвращает VoxelUVW
```

<a id="sym-928858"></a>

## SparseVolumeTextureLoadPageTable

Shaders/Private/SparseVolumeTexture/SparseVolumeTextureCommon.ush, строка 124 · function

```
int3 SparseVolumeTextureLoadPageTable(Texture3D<uint> PageTable,FSparseVolumeTextureUniforms Uniforms,int3 TexelCoord,int MipLevel=0)
```

AST · строки 124–137

```
126 Если (MipLevel < 0 || MipLevel > Uniforms.HighestMipLevel)
128   Возвращает 0
130 Объявляет — const float RcpMipLevelFactor = rcp(float(1u << (uint)MipLevel));
131 Объявляет — const float3 VolumeMipPageCoord = (TexelCoord + 0.5f) / float(SPARSE_VOLUME_TILE_RES);
132 Объявляет — const float3 MipPageTableOffset = floor(Uniforms.PageTableOffset * RcpMipLevelFactor);
133 Объявляет — const float3 PageTableCoord = VolumeMipPageCoord - MipPageTableOffset;
135 Объявляет — const float3 VoxelCoord = SparseVolumeTextureGetVoxelCoord(PageTable, Uniforms, PageTableCoord, MipLevel);
136 Возвращает int3(VoxelCoord)
```

<a id="sym-928859"></a>

## SparseVolumeTextureSamplePhysicalTileData

Shaders/Private/SparseVolumeTexture/SparseVolumeTextureCommon.ush, строка 139 · function

```
float4 SparseVolumeTextureSamplePhysicalTileData(Texture3D PhysicalTileDataA,Texture3D PhysicalTileDataB,SamplerState TileDataSampler,float3 VoxelUVW,int PhysicalTileDataIndex)
```

AST · строки 139–147

```
141 Выбор ветви — switch (PhysicalTileDataIndex)
143   Ветка 0
143     Возвращает PhysicalTileDataA.SampleLevel(TileDataSampler, VoxelUVW, 0.0f)
144   Ветка 1
144     Возвращает PhysicalTileDataB.SampleLevel(TileDataSampler, VoxelUVW, 0.0f)
145   Ветка default
145     Возвращает 0.0f
```

<a id="sym-928860"></a>

## SparseVolumeTextureSamplePageTableSecondMipWrapper

Shaders/Private/SparseVolumeTexture/SparseVolumeTextureCommon.ush, строка 149 · function

```
float3 SparseVolumeTextureSamplePageTableSecondMipWrapper(Texture3D<uint> PageTable,FSparseVolumeTextureUniforms Uniforms,float3 UVW,uint AddressU,uint AddressV,uint AddressW,int MipLevel=0)
```

AST · строки 149–156

```
151 Ветка препроцессора — #if SPARSE_VOLUME_TEXTURE_SOFTWARE_LINEAR_MIP_FILTERING
152   Возвращает SparseVolumeTextureSamplePageTable(PageTable, Uniforms, UVW, AddressU, AddressV, AddressW, MipLevel)
153   Ветка препроцессора — #else
154     Возвращает 0.0f
```

<a id="sym-928861"></a>

## SparseVolumeTextureSamplePhysicalTileDataSecondMipWrapper

Shaders/Private/SparseVolumeTexture/SparseVolumeTextureCommon.ush, строка 158 · function

```
float4 SparseVolumeTextureSamplePhysicalTileDataSecondMipWrapper(Texture3D PhysicalTileDataA,Texture3D PhysicalTileDataB,SamplerState TileDataSampler,float3 VoxelUVW,int PhysicalTileDataIndex)
```

AST · строки 158–165

```
160 Ветка препроцессора — #if SPARSE_VOLUME_TEXTURE_SOFTWARE_LINEAR_MIP_FILTERING
161   Возвращает SparseVolumeTextureSamplePhysicalTileData(PhysicalTileDataA, PhysicalTileDataB, TileDataSampler, VoxelUVW, PhysicalTileDataIndex)
162   Ветка препроцессора — #else
163     Возвращает 0.0f
```

<a id="sym-928862"></a>

## SparseVolumeTextureCombineMipSamples

Shaders/Private/SparseVolumeTexture/SparseVolumeTextureCommon.ush, строка 167 · function

```
float4 SparseVolumeTextureCombineMipSamples(float4 LowerMipSample,float4 UpperMipSample,float MipLevelFractionalPart)
```

AST · строки 167–174

```
169 Ветка препроцессора — #if SPARSE_VOLUME_TEXTURE_SOFTWARE_LINEAR_MIP_FILTERING
170   Возвращает lerp(LowerMipSample, UpperMipSample, MipLevelFractionalPart)
171   Ветка препроцессора — #else
172     Возвращает LowerMipSample
```

<a id="sym-928863"></a>

## FlattenCoord

Shaders/Private/SparseVolumeTexture/UpdateSparseVolumeTexture.usf, строка 8 · function

```
uint FlattenCoord(uint3 Coord,uint3 VolumeSize)
```

AST · строки 8–11

```
10 Возвращает Coord.z * (VolumeSize.y * VolumeSize.x) + Coord.y * VolumeSize.x + Coord.x
```

<a id="sym-928864"></a>

## UnflattenCoord

Shaders/Private/SparseVolumeTexture/UpdateSparseVolumeTexture.usf, строка 13 · function

```
uint3 UnflattenCoord(uint Index,uint3 VolumeSize)
```

AST · строки 13–24

```
15 Объявляет — const uint SliceIndex = Index / (VolumeSize.y * VolumeSize.x);
16 Объявляет — const uint SliceLocalIndex = Index - SliceIndex * (VolumeSize.y * VolumeSize.x);
18 Объявляет — uint3 Result;
19 Записывает в Result.z значение SliceIndex
20 Записывает в Result.y значение SliceLocalIndex / VolumeSize.x
21 Записывает в Result.x значение SliceLocalIndex - (Result.y * VolumeSize.x)
23 Возвращает Result
```

<a id="sym-928865"></a>

## ComputeLocalVoxelDataLoadIndex

Shaders/Private/SparseVolumeTexture/UpdateSparseVolumeTexture.usf, строка 58 · function

```
uint ComputeLocalVoxelDataLoadIndex(uint VoxelIndex,uint2 OccupancyBits,out bool bValidVoxel)
```

AST · строки 58–75

```
60 Обновляет VoxelIndex операцией &= с 63u
61 Записывает в bValidVoxel значение false
62 Объявляет — uint PrefixSum = 0;
63 Если (VoxelIndex < 32u)
65   Записывает в bValidVoxel значение OccupancyBits.x & (1u << VoxelIndex)
66   Записывает в PrefixSum значение countbits(OccupancyBits.x & ((1u << VoxelIndex) - 1u))
68 Иначе
70   Объявляет — const uint WrappedVoxelIndex = VoxelIndex - 32u;
71   Записывает в bValidVoxel значение OccupancyBits.y & (1u << WrappedVoxelIndex)
72   Записывает в PrefixSum значение countbits(OccupancyBits.x) + countbits(OccupancyBits.y & ((1u << WrappedVoxelIndex) - 1u))
74 Возвращает PrefixSum
```

<a id="sym-928866"></a>

## CopyToTileDataTexture

Shaders/Private/SparseVolumeTexture/UpdateSparseVolumeTexture.usf, строка 77 · function

```
void CopyToTileDataTexture(RWTexture3D<float4> DstTileTexture,Buffer<float4> SrcBuffer,uint SrcVoxelDataOffset,uint TileIdx,uint TextureTileOffset,uint3 DstBaseCoord,float4 FallbackValue,uint GroupThreadIndex)
```

AST · строки 77–108

```
79 Объявляет — const uint NumVoxelsPerPaddedTile = PaddedTileSize * PaddedTileSize * PaddedTileSize;
80 Объявляет — const uint NumOccupancyWordsPerPaddedTile = (NumVoxelsPerPaddedTile + 31u) / 32u;
83 Объявляет — const uint TileDataOffset = TileDataOffsetsBuffer.Load((TileIdx + TextureTileOffset) << 2u);
84 Объявляет — uint OccupancyLoadIdx = (TileIdx + TextureTileOffset) * NumOccupancyWordsPerPaddedTile;
86 Объявляет — uint NumReadVoxels = 0;
89 Цикл — for (uint VoxelIdx = GroupThreadIndex; VoxelIdx < NumVoxelsPerPaddedTile; VoxelIdx += 64)
91   Объявляет — const uint2 OccupancyBits = OccupancyBitsBuffer.Load2(OccupancyLoadIdx << 2u);
93   Объявляет — bool bValidVoxel = false;
94   Объявляет — const uint LocalLoadIndex = ComputeLocalVoxelDataLoadIndex(VoxelIdx, OccupancyBits, bValidVoxel);
95   Объявляет — const uint VoxelLoadIndex = TileDataOffset + NumReadVoxels + LocalLoadIndex;
96   Объявляет — const uint3 DstCoord = DstBaseCoord + UnflattenCoord(VoxelIdx, PaddedTileSize);
98   Объявляет — float4 Voxel = FallbackValue;
99   Вложенное определение — BRANCH if (bValidVoxel)
103   Записывает в DstTileTexture[DstCoord] значение Voxel
105   Обновляет OccupancyLoadIdx операцией += с 2
106   Обновляет NumReadVoxels операцией += с countbits(OccupancyBits.x) + countbits(OccupancyBits.y)
```

<a id="sym-928867"></a>

## CopyToTileDataTexture

Shaders/Private/SparseVolumeTexture/UpdateSparseVolumeTexture.usf, строка 126 · prototype

```
CopyToTileDataTexture(DstPhysicalTileTextureA,SrcPhysicalTileBufferA,SrcVoxelDataOffsetA,TileIdx,TextureTileOffset,DstBaseCoord,FallbackValueA,GroupThreadIndex)
```

Вхождение вызова · строки 126–126

```
126 В теле другой функции вызывается CopyToTileDataTexture(DstPhysicalTileTextureA, SrcPhysicalTileBufferA, SrcVoxelDataOffsetA, TileIdx, TextureTileOffset, DstBaseCoord, FallbackValueA, GroupThreadIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928868"></a>

## CopyToTileDataTexture

Shaders/Private/SparseVolumeTexture/UpdateSparseVolumeTexture.usf, строка 131 · prototype

```
CopyToTileDataTexture(DstPhysicalTileTextureB,SrcPhysicalTileBufferB,SrcVoxelDataOffsetB,TileIdx,TextureTileOffset,DstBaseCoord,FallbackValueB,GroupThreadIndex)
```

Вхождение вызова · строки 131–131

```
131 В теле другой функции вызывается CopyToTileDataTexture(DstPhysicalTileTextureB, SrcPhysicalTileBufferB, SrcVoxelDataOffsetB, TileIdx, TextureTileOffset, DstBaseCoord, FallbackValueB, GroupThreadIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-928869"></a>

## Slabs

Shaders/Private/SparseVolumeTexture/VisualizeSparseVolumeTexture.usf, строка 32 · function

```
bool Slabs(float3 p0,float3 p1,float3 rayOrigin,float3 invRaydir,out float outTMin,out float outTMax)
```

AST · строки 32–42

```
34 Объявляет — float3 t0 = (p0 - rayOrigin) * invRaydir;
35 Объявляет — float3 t1 = (p1 - rayOrigin) * invRaydir;
36 Объявляет — float3 tmin = min(t0, t1), tmax = max(t0, t1);
37 Объявляет — float maxtmin = max(max(tmin.x, tmin.y), tmin.z);
38 Объявляет — float mintmax = min(min(tmax.x, tmax.y), tmax.z);
39 Записывает в outTMin значение maxtmin
40 Записывает в outTMax значение mintmax
41 Возвращает maxtmin <= mintmax
```

<a id="sym-928870"></a>

## EvaluateSpecularProfile

Shaders/Private/SpecularProfile.usf, строка 75 · function

```
float3 EvaluateSpecularProfile(float NoV,float NoL,float VoH,float NoH,float SpecularProfileId)
```

AST · строки 75–86

```
77 Объявляет — const float3 ProfileCoord = GetSpecularProfileCoord(SpecularProfileId, NoV, NoL, VoH, NoH);
78 Объявляет — uint3 FetchCoord = uint3(ProfileCoord.xy * (Resolution - 1), ProfileCoord.z);
79 Записывает в FetchCoord.x значение clamp(FetchCoord.x, 0u, uint(Resolution.x - 1))
80 Записывает в FetchCoord.y значение clamp(FetchCoord.y, 0u, uint(Resolution.y - 1))
81 Ветка препроцессора — #if PERMUTATION_READ_WRITE_ON_ARRAY
82   Возвращает TargetTexture[FetchCoord].xyz
83   Ветка препроцессора — #else
84     Возвращает SourceTexture[FetchCoord].xyz
```

<a id="sym-928871"></a>

## Convolve

Shaders/Private/SpecularProfile.usf, строка 88 · function

```
float3 Convolve(float3 V,float3 N,float Roughness,float SpecularProfileId)
```

AST с фрагментами · строки 88–121

```
90 Объявляет — float3 OutValue = 0;
91 Объявляет — float OutWeight = 0;
93 Объявляет — LOOP for (uint SampleIt = 0;
94 Операция — SampleIt < SampleCount
94 Фрагмент с неоднозначным синтаксисом — ++SampleIt)
96 Объявляет — const float2 E = Hammersley(SampleIt, SampleCount, 0);
98 Объявляет — const float4 HAndPDF = ImportanceSampleVisibleGGX(E, Pow2(Roughness), V);
99 Объявляет — const float3 H = HAndPDF.xyz;
100 Объявляет — const float PDF = HAndPDF.w;
103 Объявляет — const float3 L = 2 * dot(V, H) * H - V;
104 Если (L.z > 0)
106   Объявляет — const float NoV = saturate(dot(N, V));
107   Объявляет — const float NoL = saturate(dot(N, L));
108   Объявляет — const float NoH = saturate(dot(N, H));
109   Объявляет — const float VoH = saturate(dot(V, H));
111   Если (PDF > 0)
113     Объявляет — const float3 Value = EvaluateSpecularProfile(NoV, NoL, VoH, NoH, SpecularProfileId);
114     Обновляет OutValue операцией += с Value
115     Обновляет OutWeight операцией += с 1
119 Обновляет OutValue операцией /= с max(0.001f, OutWeight)
120 Возвращает OutValue
```

<a id="sym-928872"></a>

## GetSpecularProfileId

Shaders/Private/SpecularProfileCommon.ush, строка 5 · function

```
uint GetSpecularProfileId(float In)
```

AST · строки 5–8

```
7 Возвращает uint(abs(In))
```

<a id="sym-928873"></a>

## GetSpecularProfileParameterization

Shaders/Private/SpecularProfileCommon.ush, строка 11 · function

```
uint GetSpecularProfileParameterization(float In)
```

AST · строки 11–14

```
13 Возвращает In > 0.f ? 0u : 1u
```

<a id="sym-928874"></a>

## InternalGetSpecularProfileCoord

Shaders/Private/SpecularProfileCommon.ush, строка 16 · function

```
float2 InternalGetSpecularProfileCoord(float InSpecularProfileId,float NoV,float NoL,float VoH,float NoH)
```

AST · строки 16–20

```
18 Объявляет — const bool bUseHalfVector = GetSpecularProfileParameterization(InSpecularProfileId) == 1;
19 Возвращает bUseHalfVector ? float2(VoH, NoH) : float2(NoV, NoL)
```

<a id="sym-928875"></a>

## GetSpecularProfileCoord

Shaders/Private/SpecularProfileCommon.ush, строка 22 · function

```
float3 GetSpecularProfileCoord(float InSpecularProfileId,float NoV,float NoL,float VoH,float NoH)
```

AST · строки 22–27

```
24 Объявляет — const uint ProfileID = GetSpecularProfileId(InSpecularProfileId);
25 Объявляет — const uint SliceIndex = ProfileID * SUBSTRATE_SPECULAR_PROFILE_ENTRY_COUNT + SUBSTRATE_SPECULAR_PROFILE_ENTRY_LIGHT;
26 Возвращает float3(InternalGetSpecularProfileCoord(InSpecularProfileId, NoV, NoL, VoH, NoH), SliceIndex)
```

<a id="sym-928876"></a>

## GetSpecularProfileEnvCoord

Shaders/Private/SpecularProfileCommon.ush, строка 29 · function

```
float3 GetSpecularProfileEnvCoord(float InSpecularProfileId,float NoV,float InRoughness)
```

AST · строки 29–34

```
31 Объявляет — const uint ProfileID = GetSpecularProfileId(InSpecularProfileId);
32 Объявляет — const uint SliceIndex = ProfileID * SUBSTRATE_SPECULAR_PROFILE_ENTRY_COUNT + SUBSTRATE_SPECULAR_PROFILE_ENTRY_ENV;
33 Возвращает float3(NoV, InRoughness, SliceIndex)
```

<a id="sym-928877"></a>

## GetCurrentSpeedTreeData

Shaders/Private/SpeedTreeCommon.ush, строка 35 · function

```
FSpeedTreeData GetCurrentSpeedTreeData()
```

AST · строки 35–59

```
38 Объявляет — FSpeedTreeData STData;
39 Записывает в STData.WindVector значение SpeedTreeData.WindVector
40 Записывает в STData.WindGlobal значение SpeedTreeData.WindGlobal
41 Записывает в STData.WindBranch значение SpeedTreeData.WindBranch
42 Записывает в STData.WindBranchTwitch значение SpeedTreeData.WindBranchTwitch
43 Записывает в STData.WindBranchWhip значение SpeedTreeData.WindBranchWhip
44 Записывает в STData.WindBranchAnchor значение SpeedTreeData.WindBranchAnchor
45 Записывает в STData.WindBranchAdherences значение SpeedTreeData.WindBranchAdherences
46 Записывает в STData.WindTurbulences значение SpeedTreeData.WindTurbulences
47 Записывает в STData.WindLeaf1Ripple значение SpeedTreeData.WindLeaf1Ripple
48 Записывает в STData.WindLeaf1Tumble значение SpeedTreeData.WindLeaf1Tumble
49 Записывает в STData.WindLeaf1Twitch значение SpeedTreeData.WindLeaf1Twitch
50 Записывает в STData.WindLeaf2Ripple значение SpeedTreeData.WindLeaf2Ripple
51 Записывает в STData.WindLeaf2Tumble значение SpeedTreeData.WindLeaf2Tumble
52 Записывает в STData.WindLeaf2Twitch значение SpeedTreeData.WindLeaf2Twitch
53 Записывает в STData.WindFrondRipple значение SpeedTreeData.WindFrondRipple
54 Записывает в STData.WindRollingBranch значение SpeedTreeData.WindRollingBranch
55 Записывает в STData.WindRollingLeafAndDirection значение SpeedTreeData.WindRollingLeafAndDirection
56 Записывает в STData.WindRollingNoise значение SpeedTreeData.WindRollingNoise
57 Записывает в STData.WindAnimation значение SpeedTreeData.WindAnimation
58 Возвращает STData
```

<a id="sym-928878"></a>

## GetPreviousSpeedTreeData

Shaders/Private/SpeedTreeCommon.ush, строка 61 · function

```
FSpeedTreeData GetPreviousSpeedTreeData()
```

AST · строки 61–85

```
64 Объявляет — FSpeedTreeData STData;
65 Записывает в STData.WindVector значение SpeedTreeData.PrevWindVector
66 Записывает в STData.WindGlobal значение SpeedTreeData.PrevWindGlobal
67 Записывает в STData.WindBranch значение SpeedTreeData.PrevWindBranch
68 Записывает в STData.WindBranchTwitch значение SpeedTreeData.PrevWindBranchTwitch
69 Записывает в STData.WindBranchWhip значение SpeedTreeData.PrevWindBranchWhip
70 Записывает в STData.WindBranchAnchor значение SpeedTreeData.PrevWindBranchAnchor
71 Записывает в STData.WindBranchAdherences значение SpeedTreeData.PrevWindBranchAdherences
72 Записывает в STData.WindTurbulences значение SpeedTreeData.PrevWindTurbulences
73 Записывает в STData.WindLeaf1Ripple значение SpeedTreeData.PrevWindLeaf1Ripple
74 Записывает в STData.WindLeaf1Tumble значение SpeedTreeData.PrevWindLeaf1Tumble
75 Записывает в STData.WindLeaf1Twitch значение SpeedTreeData.PrevWindLeaf1Twitch
76 Записывает в STData.WindLeaf2Ripple значение SpeedTreeData.PrevWindLeaf2Ripple
77 Записывает в STData.WindLeaf2Tumble значение SpeedTreeData.PrevWindLeaf2Tumble
78 Записывает в STData.WindLeaf2Twitch значение SpeedTreeData.PrevWindLeaf2Twitch
79 Записывает в STData.WindFrondRipple значение SpeedTreeData.PrevWindFrondRipple
80 Записывает в STData.WindRollingBranch значение SpeedTreeData.PrevWindRollingBranch
81 Записывает в STData.WindRollingLeafAndDirection значение SpeedTreeData.PrevWindRollingLeafAndDirection
82 Записывает в STData.WindRollingNoise значение SpeedTreeData.PrevWindRollingNoise
83 Записывает в STData.WindAnimation значение SpeedTreeData.PrevWindAnimation
84 Возвращает STData
```

<a id="sym-928879"></a>

## UnpackNormalFromFloat

Shaders/Private/SpeedTreeCommon.ush, строка 128 · function

```
float3 UnpackNormalFromFloat(float fValue)
```

AST · строки 128–137

```
130 Объявляет — float3 vDecodeKey = float3(16.0, 1.0, 0.0625);
133 Объявляет — float3 vDecodedValue = frac(fValue / vDecodeKey);
136 Возвращает (vDecodedValue * 2.0 - 1.0)
```

<a id="sym-928880"></a>

## CubicSmooth

Shaders/Private/SpeedTreeCommon.ush, строка 143 · function

```
float4 CubicSmooth(float4 vData)
```

AST · строки 143–146

```
145 Возвращает vData * vData * (3.0 - 2.0 * vData)
```

<a id="sym-928881"></a>

## TriangleWave

Shaders/Private/SpeedTreeCommon.ush, строка 152 · function

```
float4 TriangleWave(float4 vData)
```

AST · строки 152–155

```
154 Возвращает abs((frac(vData + 0.5) * 2.0) - 1.0)
```

<a id="sym-928882"></a>

## TrigApproximate

Shaders/Private/SpeedTreeCommon.ush, строка 161 · function

```
float4 TrigApproximate(float4 vData)
```

AST · строки 161–164

```
163 Возвращает (CubicSmooth(TriangleWave(vData)) - 0.5) * 2.0
```

<a id="sym-928883"></a>

## RotationMatrix

Shaders/Private/SpeedTreeCommon.ush, строка 172 · function

```
float3x3 RotationMatrix(float3 vAxis,float fAngle)
```

AST · строки 172–193

```
175 Объявляет — float2 vSinCos;
176 Ветка препроцессора — #if COMPILER_GLSL || COMPILER_GLSL_ES3_1
177   Записывает в vSinCos.x значение sin(fAngle)
178   Записывает в vSinCos.y значение cos(fAngle)
179   Ветка препроцессора — #else
180     Вызывает sincos(fAngle, vSinCos.x, vSinCos.y)
183 Объявляет — const float c = vSinCos.y;
184 Объявляет — const float s = vSinCos.x;
185 Объявляет — const float t = 1.0 - c;
186 Объявляет — const float x = vAxis.x;
187 Объявляет — const float y = vAxis.y;
188 Объявляет — const float z = vAxis.z;
190 Возвращает float3x3(t * x * x + c, t * x * y - s * z, t * x * z + s * y, t * x * y + s * z, t * y * y + c, t * y * z - s * x, t * x * z - s * y, t * y * z + s * x, t * z * z + c)
```

<a id="sym-928884"></a>

## mul_float3x3_float3x3

Shaders/Private/SpeedTreeCommon.ush, строка 199 · function

```
float3x3 mul_float3x3_float3x3(float3x3 mMatrixA,float3x3 mMatrixB)
```

Возвращает результат mul с аргументами mMatrixA, mMatrixB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает mul(mMatrixA, mMatrixB)
```

<a id="sym-928885"></a>

## mul_float3x3_float3

Shaders/Private/SpeedTreeCommon.ush, строка 208 · function

```
float3 mul_float3x3_float3(float3x3 mMatrix,float3 vVector)
```

Возвращает результат mul с аргументами mMatrix, vVector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает mul(mMatrix, vVector)
```

<a id="sym-928886"></a>

## Roll

Shaders/Private/SpeedTreeCommon.ush, строка 223 · function

```
float Roll(FSpeedTreeData STData,float fCurrent,float fMaxScale,float fMinScale,float fSpeed,float fRipple,float3 vPos,float fTime)
```

AST · строки 223–237

```
232 Объявляет — float fWindAngle = dot(vPos, -STData.WindVector.xyz) * fRipple;
233 Объявляет — float fAdjust = TrigApproximate(float4(fWindAngle + fTime * fSpeed, 0.0, 0.0, 0.0)).x;
234 Записывает в fAdjust значение (fAdjust + 1.0) * 0.5
236 Возвращает lerp(fCurrent * fMinScale, fCurrent * fMaxScale, fAdjust)
```

<a id="sym-928887"></a>

## Twitch

Shaders/Private/SpeedTreeCommon.ush, строка 243 · function

```
float Twitch(float3 vPos,float fAmount,float fSharpness,float fTime)
```

AST · строки 243–253

```
245 Объявляет — const float c_fTwitchFudge = 0.87;
246 Объявляет — float4 vOscillations = TrigApproximate(float4(fTime + (vPos.x + vPos.z), c_fTwitchFudge * fTime + vPos.y, 0.0, 0.0));
249 Объявляет — float fTwitch = vOscillations.x * vOscillations.y * vOscillations.y;
250 Записывает в fTwitch значение (fTwitch + 1.0) * 0.5
252 Возвращает fAmount * pow(saturate(fTwitch), fSharpness)
```

<a id="sym-928888"></a>

## Oscillate

Shaders/Private/SpeedTreeCommon.ush, строка 263 · function

```
float Oscillate(FSpeedTreeData STData,float3 vPos,float fTime,float fOffset,float fWeight,float fWhip,bool bWhip,bool bRoll,bool bComplex,float fTwitch,float fTwitchFreqScale,inout float4 vOscillations)
```

AST · строки 263–322

```
276 Объявляет — float fOscillation = 1.0;
277 Если (bComplex)
279   Если (bWhip)
280     Записывает в vOscillations значение TrigApproximate(float4(fTime + fOffset, fTime * fTwitchFreqScale + fOffset, fTwitchFreqScale * 0.5 * (fTime + fOffset), fTime + fOffset + (1.0 - fWeight)))
281   Иначе
282     Записывает в vOscillations значение TrigApproximate(float4(fTime + fOffset, fTime * fTwitchFreqScale + fOffset, fTwitchFreqScale * 0.5 * (fTime + fOffset), 0.0))
284   Объявляет — float fFineDetail = vOscillations.x;
285   Объявляет — float fBroadDetail = vOscillations.y * vOscillations.z;
287   Объявляет — float fTarget = 1.0;
288   Объявляет — float fAmount = fBroadDetail;
289   Если (fBroadDetail < 0.0)
291     Записывает в fTarget значение -fTarget
292     Записывает в fAmount значение abs(fAmount)
295   Записывает в fBroadDetail значение lerp(fBroadDetail, fTarget, fAmount)
296   Записывает в fBroadDetail значение lerp(fBroadDetail, fTarget, fAmount)
298   Записывает в fOscillation значение fBroadDetail * fTwitch * (1.0 - STData.WindVector.w) + fFineDetail * (1.0 - fTwitch)
300   Если (bWhip)
301     Обновляет fOscillation операцией *= с 1.0 + (vOscillations.w * fWhip)
303 Иначе
305   Если (bWhip)
306     Записывает в vOscillations значение TrigApproximate(float4(fTime + fOffset, fTime * 0.689 + fOffset, 0.0, fTime + fOffset + (1.0 - fWeight)))
307   Иначе
308     Записывает в vOscillations значение TrigApproximate(float4(fTime + fOffset, fTime * 0.689 + fOffset, 0.0, 0.0))
310   Записывает в fOscillation значение vOscillations.x + vOscillations.y * vOscillations.x
312   Если (bWhip)
313     Обновляет fOscillation операцией *= с 1.0 + (vOscillations.w * fWhip)
321 Возвращает fOscillation
```

<a id="sym-928889"></a>

## Turbulence

Shaders/Private/SpeedTreeCommon.ush, строка 328 · function

```
float Turbulence(float fTime,float fOffset,float fGlobalTime,float fTurbulence)
```

AST · строки 328–335

```
330 Объявляет — const float c_fTurbulenceFactor = 0.1;
332 Объявляет — float4 vOscillations = TrigApproximate(float4(fTime * c_fTurbulenceFactor + fOffset, fGlobalTime * fTurbulence * c_fTurbulenceFactor + fOffset, 0.0, 0.0));
334 Возвращает 1.0 - (vOscillations.x * vOscillations.y * vOscillations.x * vOscillations.y * fTurbulence)
```

<a id="sym-928890"></a>

## GlobalWind

Shaders/Private/SpeedTreeCommon.ush, строка 344 · function

```
float3 GlobalWind(FSpeedTreeData STData,float3 vPos,float3 vInstancePos,bool bPreserveShape,bool bGlobalWind,bool bExtraBend,float3 ExtraBend)
```

AST · строки 344–400

```
349 Объявляет — float fLength = 1.0;
350 Если (bPreserveShape)
351   Записывает в fLength значение length(vPos.xyz)
354 Ветка препроцессора — #ifdef SPEEDTREE_Z_UP
355   Объявляет — float fAdjust = max(vPos.z - (1.0 / STData.WindGlobal.z) * 0.25, 0.0) * STData.WindGlobal.z;
356   Ветка препроцессора — #else
357     Объявляет — float fAdjust = max(vPos.y - (1.0 / STData.WindGlobal.z) * 0.25, 0.0) * STData.WindGlobal.z;
359 Если (fAdjust != 0.0)
360   Записывает в fAdjust значение pow(fAdjust, STData.WindGlobal.w)
362 Если (bGlobalWind)
365   Объявляет — float4 vOscillations = TrigApproximate(float4(vInstancePos.x + STData.WindGlobal.x, vInstancePos.y + STData.WindGlobal.x * 0.8, 0.0, 0.0));
366   Объявляет — float fOsc = vOscillations.x + (vOscillations.y * vOscillations.y);
367   Объявляет — float fMoveAmount = STData.WindGlobal.y * fOsc;
370   Объявляет — float fMinMove = STData.WindBranchAdherences.x;
371   Если (STData.WindGlobal.z != 0.0)
372     Обновляет fMinMove операцией /= с STData.WindGlobal.z
373   Обновляет fMoveAmount операцией += с fMinMove
376   Обновляет fMoveAmount операцией *= с fAdjust
379   Ветка препроцессора — #ifdef SPEEDTREE_Z_UP
380     Обновляет vPos.xy операцией += с STData.WindVector.xy * fMoveAmount
381     Ветка препроцессора — #else
382       Обновляет vPos.xz операцией += с STData.WindVector.xz * fMoveAmount
386 Если (bExtraBend)
388   Ветка препроцессора — #ifdef SPEEDTREE_Z_UP
389     Обновляет vPos.xy операцией += с ExtraBend.xy * fAdjust
390     Ветка препроцессора — #else
391       Обновляет vPos.xz операцией += с ExtraBend.xz * fAdjust
395 Если (bPreserveShape)
396   Записывает в vPos.xyz значение normalize(vPos.xyz) * fLength
399 Возвращает vPos
```

<a id="sym-928891"></a>

## SimpleBranchWind

Shaders/Private/SpeedTreeCommon.ush, строка 406 · function

```
float3 SimpleBranchWind(FSpeedTreeData STData,float3 vPos,float3 vInstancePos,float fWeight,float fOffset,float fTime,float fDistance,float fTwitch,float fTwitchScale,float fWhip,bool bWhip,bool bRoll,bool bComplex)
```

AST · строки 406–435

```
422 Объявляет — float3 vWindVector = UnpackNormalFromFloat(fOffset);
423 Записывает в vWindVector значение vWindVector * fWeight
426 Обновляет fTime операцией += с vInstancePos.x + vInstancePos.y
429 Объявляет — float4 vOscillations;
430 Объявляет — float fOsc = Oscillate(STData, vPos, fTime, fOffset, fWeight, fWhip, bWhip, bRoll, bComplex, fTwitch, fTwitchScale, vOscillations);
432 Обновляет vPos.xyz операцией += с vWindVector * fOsc * fDistance
434 Возвращает vPos
```

<a id="sym-928892"></a>

## DirectionalBranchWind

Shaders/Private/SpeedTreeCommon.ush, строка 441 · function

```
float3 DirectionalBranchWind(FSpeedTreeData STData,float3 vPos,float3 vInstancePos,float fWeight,float fOffset,float fTime,float fDistance,float fTurbulence,float fAdherence,float fTwitch,float fTwitchScale,float fWhip,bool bWhip,bool bRoll,bool bComplex,bool bTurbulence)
```

AST · строки 441–485

```
459 Объявляет — float3 vWindVector = UnpackNormalFromFloat(fOffset);
460 Записывает в vWindVector значение vWindVector * fWeight
463 Обновляет fTime операцией += с vInstancePos.x + vInstancePos.y
466 Объявляет — float4 vOscillations;
467 Объявляет — float fOsc = Oscillate(STData, vPos, fTime, fOffset, fWeight, fWhip, bWhip, false, bComplex, fTwitch, fTwitchScale, vOscillations);
469 Обновляет vPos.xyz операцией += с vWindVector * fOsc * fDistance
472 Объявляет — float fAdherenceScale = 1.0;
473 Если (bTurbulence)
474   Записывает в fAdherenceScale значение Turbulence(fTime, fOffset, STData.WindAnimation.x, fTurbulence)
476 Если (bWhip)
477   Обновляет fAdherenceScale операцией += с vOscillations.w * STData.WindVector.w * fWhip
482 Обновляет vPos.xyz операцией += с STData.WindVector.xyz * fAdherence * fAdherenceScale * fWeight
484 Возвращает vPos
```

<a id="sym-928893"></a>

## DirectionalBranchWindFrondStyle

Shaders/Private/SpeedTreeCommon.ush, строка 491 · function

```
float3 DirectionalBranchWindFrondStyle(FSpeedTreeData STData,float3 vPos,float3 vInstancePos,float fWeight,float fOffset,float fTime,float fDistance,float fTurbulence,float fAdherence,float fTwitch,float fTwitchScale,float fWhip,bool bWhip,bool bRoll,bool bComplex,bool bTurbulence)
```

AST · строки 491–536

```
509 Объявляет — float3 vWindVector = UnpackNormalFromFloat(fOffset);
510 Записывает в vWindVector значение vWindVector * fWeight
513 Обновляет fTime операцией += с vInstancePos.x + vInstancePos.y
516 Объявляет — float4 vOscillations;
517 Объявляет — float fOsc = Oscillate(STData, vPos, fTime, fOffset, fWeight, fWhip, bWhip, false, bComplex, fTwitch, fTwitchScale, vOscillations);
519 Обновляет vPos.xyz операцией += с vWindVector * fOsc * fDistance
522 Объявляет — float fAdherenceScale = 1.0;
523 Если (bTurbulence)
524   Записывает в fAdherenceScale значение Turbulence(fTime, fOffset, STData.WindAnimation.x, fTurbulence)
529 Если (bWhip)
530   Обновляет fAdherenceScale операцией += с vOscillations.w * STData.WindVector.w * fWhip
532 Объявляет — float3 vWindAdherenceVector = STData.WindBranchAnchor.xyz - vPos.xyz;
533 Обновляет vPos.xyz операцией += с vWindAdherenceVector * fAdherence * fAdherenceScale * fWeight
535 Возвращает vPos
```

<a id="sym-928894"></a>

## BranchWind

Shaders/Private/SpeedTreeCommon.ush, строка 542 · function

```
float3 BranchWind(FSpeedTreeData STData,float3 vPos,float3 vInstancePos,float4 vWindData,int WindType)
```

AST · строки 542–554

```
544 Если (WindType == SPEEDTREE_WIND_TYPE_PALM)
546   Записывает в vPos значение DirectionalBranchWindFrondStyle(STData, vPos, vInstancePos, vWindData.x, vWindData.y, STData.WindBranch.x, STData.WindBranch.y, STData.WindTurbulences.x, STData.WindBranchAdherences.y, STData.WindBranchTwitch.x, STData.WindBranchTwitch.y, STData.WindBranchWhip.x, true, false, true, true)
548 Иначе
550   Записывает в vPos значение SimpleBranchWind(STData, vPos, vInstancePos, vWindData.x, vWindData.y, STData.WindBranch.x, STData.WindBranch.y, STData.WindBranchTwitch.x, STData.WindBranchTwitch.y, STData.WindBranchWhip.x, false, false, true)
553 Возвращает vPos
```

<a id="sym-928895"></a>

## LeafRipple

Shaders/Private/SpeedTreeCommon.ush, строка 560 · function

```
float3 LeafRipple(float3 vPos,inout float3 vDirection,float fScale,float fPackedRippleDir,float fTime,float fAmount,bool bDirectional,float fTrigOffset)
```

AST · строки 560–584

```
570 Объявляет — float4 vInput = float4(fTime + fTrigOffset, 0.0, 0.0, 0.0);
571 Объявляет — float fMoveAmount = fAmount * TrigApproximate(vInput).x;
573 Если (bDirectional)
575   Обновляет vPos.xyz операцией += с vDirection.xyz * fMoveAmount * fScale
577 Иначе
579   Объявляет — float3 vRippleDir = UnpackNormalFromFloat(fPackedRippleDir);
580   Обновляет vPos.xyz операцией += с vRippleDir * fMoveAmount * fScale
583 Возвращает vPos
```

<a id="sym-928896"></a>

## LeafTumble

Shaders/Private/SpeedTreeCommon.ush, строка 590 · function

```
float3 LeafTumble(FSpeedTreeData STData,float3 vPos,inout float3 vDirection,float fScale,float3 vAnchor,float3 vGrowthDir,float fTrigOffset,float fTime,float fFlip,float fTwist,float fAdherence,float3 vTwitch,float4 vRoll,int WindType,bool bTwitch,bool bRoll)
```

AST · строки 590–655

```
608 Объявляет — float3 vFracs = frac((vAnchor + fTrigOffset) * 30.3);
609 Объявляет — float fOffset = vFracs.x + vFracs.y + vFracs.z;
610 Объявляет — float4 vOscillations = TrigApproximate(float4(fTime + fOffset, fTime * 0.75 - fOffset, fTime * 0.01 + fOffset, fTime * 1.0 + fOffset));
613 Объявляет — float3 vOriginPos = vPos.xyz - vAnchor;
614 Объявляет — float fLength = length(vOriginPos);
617 Объявляет — float fOsc = vOscillations.x + vOscillations.y * vOscillations.y;
618 Объявляет — float3x3 matTumble = RotationMatrix(vGrowthDir, fScale * fTwist * fOsc);
620 Если (WindType >= SPEEDTREE_WIND_TYPE_BEST_PLUS)
623   Объявляет — float3 vAxis = wind_cross(vGrowthDir, STData.WindVector.xyz);
624   Объявляет — float fDot = clamp(dot(STData.WindVector.xyz, vGrowthDir), -1.0, 1.0);
625   Ветка препроцессора — #ifdef SPEEDTREE_Z_UP
626     Обновляет vAxis.z операцией += с fDot
627     Ветка препроцессора — #else
628       Обновляет vAxis.y операцией += с fDot
630   Записывает в vAxis значение normalize(vAxis)
632   Объявляет — float fAngle = acos(fDot);
634   Объявляет — float fAdherenceScale = 1.0;
638   Записывает в fOsc значение vOscillations.y - vOscillations.x * vOscillations.x
640   Объявляет — float fTwitch = 0.0;
641   Если (bTwitch)
642     Записывает в fTwitch значение Twitch(vAnchor.xyz, vTwitch.x, vTwitch.y, vTwitch.z + fOffset)
645   Записывает в matTumble значение mul_float3x3_float3x3(matTumble, RotationMatrix(vAxis, fScale * (fAngle * fAdherence * fAdherenceScale + fOsc * fFlip + fTwitch)))
649 Записывает в vDirection значение mul_float3x3_float3(matTumble, vDirection)
650 Записывает в vOriginPos значение mul_float3x3_float3(matTumble, vOriginPos)
652 Записывает в vOriginPos значение normalize(vOriginPos) * fLength
654 Возвращает (vOriginPos + vAnchor)
```

<a id="sym-928897"></a>

## RippleFrondOneSided

Shaders/Private/SpeedTreeCommon.ush, строка 661 · function

```
float3 RippleFrondOneSided(FSpeedTreeData STData,float3 vPos,inout float3 vDirection,float fU,float fV,float fRippleScale,float3 vBinormal,float3 vTangent)
```

AST · строки 661–692

```
673 Объявляет — float fOffset = 0.0;
674 Если (fU < 0.5)
675   Записывает в fOffset значение 0.75
677 Объявляет — float4 vOscillations = TrigApproximate(float4((STData.WindFrondRipple.x + fV) * STData.WindFrondRipple.z + fOffset, 0.0, 0.0, 0.0));
679 Объявляет — float fAmount = fRippleScale * vOscillations.x * STData.WindFrondRipple.y;
680 Объявляет — float3 vOffset = fAmount * vDirection;
681 Обновляет vPos.xyz операцией += с vOffset
683 Ветка препроцессора — #ifdef WIND_EFFECT_FROND_RIPPLE_ADJUST_LIGHTING
684   Записывает в vTangent.xyz значение normalize(vTangent.xyz + vOffset * STData.WindFrondRipple.w)
685   Объявляет — float3 vNewNormal = normalize(wind_cross(vBinormal.xyz, vTangent.xyz));
686   Если (dot(vNewNormal, vDirection.xyz) < 0.0)
687     Записывает в vNewNormal значение -vNewNormal
688   Записывает в vDirection.xyz значение vNewNormal
691 Возвращает vPos
```

<a id="sym-928898"></a>

## RippleFrondTwoSided

Shaders/Private/SpeedTreeCommon.ush, строка 697 · function

```
float3 RippleFrondTwoSided(FSpeedTreeData STData,float3 vPos,inout float3 vDirection,float fU,float fLengthPercent,float fPackedRippleDir,float fRippleScale,float3 vBinormal,float3 vTangent)
```

AST · строки 697–728

```
710 Объявляет — float4 vOscillations = TrigApproximate(float4(STData.WindFrondRipple.x * fLengthPercent * STData.WindFrondRipple.z, 0.0, 0.0, 0.0));
712 Объявляет — float3 vRippleDir = UnpackNormalFromFloat(fPackedRippleDir);
714 Объявляет — float fAmount = fRippleScale * vOscillations.x * STData.WindFrondRipple.y;
715 Объявляет — float3 vOffset = fAmount * vRippleDir;
717 Обновляет vPos.xyz операцией += с vOffset
719 Ветка препроцессора — #ifdef WIND_EFFECT_FROND_RIPPLE_ADJUST_LIGHTING
720   Записывает в vTangent.xyz значение normalize(vTangent.xyz + vOffset * STData.WindFrondRipple.w)
721   Объявляет — float3 vNewNormal = normalize(wind_cross(vBinormal.xyz, vTangent.xyz));
722   Если (dot(vNewNormal, vDirection.xyz) < 0.0)
723     Записывает в vNewNormal значение -vNewNormal
724   Записывает в vDirection.xyz значение vNewNormal
727 Возвращает vPos
```

<a id="sym-928899"></a>

## RippleFrond

Shaders/Private/SpeedTreeCommon.ush, строка 734 · function

```
float3 RippleFrond(FSpeedTreeData STData,float3 vPos,inout float3 vDirection,float fU,float fV,float fPackedRippleDir,float fRippleScale,float fLenghtPercent,float3 vBinormal,float3 vTangent)
```

Возвращает результат RippleFrondOneSided с аргументами STData, vPos, vDirection, fU, fV, fRippleScale #ifdef WIND_EFFECT_FROND_RIPPLE_ADJUST_LIGHTING , vBinormal , vTangent #endif . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 734–758

```
748 Возвращает RippleFrondOneSided(STData, vPos, vDirection, fU, fV, fRippleScale #ifdef WIND_EFFECT_FROND_RIPPLE_ADJUST_LIGHTING , vBinormal , vTangent #endif )
```

<a id="sym-928900"></a>

## LeafWind

Shaders/Private/SpeedTreeCommon.ush, строка 767 · function

```
float3 LeafWind(FSpeedTreeData STData,bool bLeaf2,float3 vPos,inout float3 vDirection,float fScale,float3 vAnchor,float fPackedGrowthDir,float fPackedRippleDir,float fRippleTrigOffset,int WindType)
```

AST · строки 767–804

```
779 Если (WindType >= SPEEDTREE_WIND_TYPE_BEST_PLUS)
781   Записывает в vPos значение LeafRipple(vPos, vDirection, fScale, fPackedRippleDir, (bLeaf2 ? STData.WindLeaf2Ripple.x : STData.WindLeaf1Ripple.x), (bLeaf2 ? STData.WindLeaf2Ripple.y : STData.WindLeaf1Ripple.y), false, fRippleTrigOffset)
788 Если (WindType >= SPEEDTREE_WIND_TYPE_BEST)
790   Объявляет — float3 vGrowthDir = UnpackNormalFromFloat(fPackedGrowthDir);
791   Записывает в vPos значение LeafTumble(STData, vPos, vDirection, fScale, vAnchor, vGrowthDir, fPackedGrowthDir, (bLeaf2 ? STData.WindLeaf2Tumble.x : STData.WindLeaf1Tumble.x), (bLeaf2 ? STData.WindLeaf2Tumble.y : STData.WindLeaf1Tumble.y), (bLeaf2 ? STData.WindLeaf2Tumble.z : STData.WindLeaf1Tumble.z), (bLeaf2 ? STData.WindLeaf2Tumble.w : STData.WindLeaf1Tumble.w), (bLeaf2 ? STData.WindLeaf2Twitch.xyz : STData.WindLeaf1Twitch.xyz), 0.0f, WindType, (bLeaf2 ? true : true), (bLeaf2 ? true : true))
803 Возвращает vPos
```

<a id="sym-928901"></a>

## Evaluate

Shaders/Private/SphericalGaussian.ush, строка 14 · function

```
float Evaluate(FSphericalGaussian G,float3 Direction)
```

AST · строки 14–19

```
18 Возвращает G.Amplitude * exp( G.Sharpness * (dot( G.Axis, Direction ) - 1) )
```

<a id="sym-928902"></a>

## Integral

Shaders/Private/SphericalGaussian.ush, строка 22 · function

```
float Integral(FSphericalGaussian G)
```

AST · строки 22–28

```
27 Возвращает (2*PI) * G.Amplitude / G.Sharpness * ( 1 - exp( -2 * G.Sharpness ) )
```

<a id="sym-928903"></a>

## Normalize

Shaders/Private/SphericalGaussian.ush, строка 31 · function

```
FSphericalGaussian Normalize(FSphericalGaussian G)
```

AST · строки 31–38

```
36 Записывает в G.Amplitude значение G.Sharpness / ( (2*PI) - (2*PI) * exp( -2 * G.Sharpness ) )
37 Возвращает G
```

<a id="sym-928904"></a>

## Mul

Shaders/Private/SphericalGaussian.ush, строка 41 · function

```
FSphericalGaussian Mul(FSphericalGaussian G0,FSphericalGaussian G1)
```

AST · строки 41–58

```
46 Объявляет — float Lm = G0.Sharpness + G1.Sharpness;
47 Объявляет — float3 um = G0.Sharpness * G0.Axis + G1.Sharpness * G1.Axis;
48 Объявляет — float umLength = length(um);
50 Объявляет — FSphericalGaussian G = { um / umLength, umLength, G0.Amplitude * G1.Amplitude * exp( umLength - Lm ) };
57 Возвращает G
```

<a id="sym-928905"></a>

## Dot

Shaders/Private/SphericalGaussian.ush, строка 61 · function

```
float Dot(FSphericalGaussian G0,FSphericalGaussian G1)
```

AST · строки 61–74

```
67 Объявляет — float Lm = G0.Sharpness + G1.Sharpness;
68 Объявляет — float3 um = G0.Sharpness * G0.Axis + G1.Sharpness * G1.Axis;
69 Объявляет — float umLength = length(um);
73 Возвращает (2*PI) * G0.Amplitude * G1.Amplitude * exp( umLength - Lm ) * ( 1 - exp( -2 * umLength ) ) / umLength
```

<a id="sym-928906"></a>

## Convolve

Shaders/Private/SphericalGaussian.ush, строка 77 · function

```
FSphericalGaussian Convolve(FSphericalGaussian G0,FSphericalGaussian G1)
```

AST · строки 77–87

```
79 Объявляет — FSphericalGaussian G = { G0.Axis, ( G0.Sharpness * G1.Sharpness ) / ( G0.Sharpness + G1.Sharpness ), (2*PI) * ( G0.Amplitude * G1.Amplitude ) / ( G0.Sharpness + G1.Sharpness ) };
86 Возвращает G
```

<a id="sym-928907"></a>

## ToSphericalGaussian

Shaders/Private/SphericalGaussian.ush, строка 90 · function

```
FSphericalGaussian ToSphericalGaussian(float3 r,float Value)
```

AST · строки 90–106

```
94 Объявляет — FSphericalGaussian G;
96 Объявляет — float LengthR2 = dot( r, r );
97 Объявляет — float InvLengthR = rsqrt( LengthR2 );
98 Объявляет — float LengthR = LengthR2 * InvLengthR;
100 Записывает в G.Axis значение r * InvLengthR
101 Записывает в G.Sharpness значение LengthR * ( 3 - LengthR2 ) / ( 1 - min( LengthR2, 0.9999 ) )
102 Записывает в G.Amplitude значение Value * G.Sharpness / ( (2*PI) - (2*PI) * exp( -2 * G.Sharpness ) )
105 Возвращает G
```

<a id="sym-928908"></a>

## Add

Shaders/Private/SphericalGaussian.ush, строка 108 · function

```
FSphericalGaussian Add(FSphericalGaussian G0,FSphericalGaussian G1)
```

AST · строки 108–126

```
114 Объявляет — float exp2L0 = exp( -2 * G0.Sharpness );
115 Объявляет — float exp2L1 = exp( -2 * G1.Sharpness );
117 Объявляет — float3 r0 = ( (1 + exp2L0) / (1 - exp2L0) - rcp( G0.Sharpness ) ) * G0.Axis;
118 Объявляет — float3 r1 = ( (1 + exp2L1) / (1 - exp2L1) - rcp( G1.Sharpness ) ) * G1.Axis;
119 Объявляет — float w0 = Integral( G0 );
120 Объявляет — float w1 = Integral( G1 );
122 Объявляет — float3 r = ( r0*w0 + r1*w1 ) / (w0 + w1);
123 Объявляет — float w = w0 + w1;
125 Возвращает ToSphericalGaussian( r, w )
```

<a id="sym-928909"></a>

## GetConeAngle

Shaders/Private/SphericalGaussian.ush, строка 129 · function

```
float GetConeAngle(FSphericalGaussian G)
```

Возвращает результат sqrt с аргументами  2 / G.Sharpness . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–136

```
135 Возвращает sqrt( 2 / G.Sharpness )
```

<a id="sym-928910"></a>

## DotCosineLobe

Shaders/Private/SphericalGaussian.ush, строка 140 · function

```
float DotCosineLobe(FSphericalGaussian G,float3 N)
```

AST · строки 140–162

```
142 Объявляет — const float muDotN = dot( G.Axis, N );
144 Объявляет — const float c0 = 0.36;
145 Объявляет — const float c1 = 0.25 / c0;
147 Объявляет — float eml = exp( -G.Sharpness );
148 Объявляет — float em2l = eml * eml;
149 Объявляет — float rl = rcp( G.Sharpness );
151 Объявляет — float scale = 1.0f + 2.0f * em2l - rl;
152 Объявляет — float bias = (eml - em2l) * rl - em2l;
154 Объявляет — float x = sqrt( 1.0 - scale );
155 Объявляет — float x0 = c0 * muDotN;
156 Объявляет — float x1 = c1 * x;
158 Объявляет — float n = x0 + x1;
159 Объявляет — float y = ( abs( x0 ) <= x1 ) ? n*n / x : saturate( muDotN );
161 Возвращает scale * y + bias
```

<a id="sym-928911"></a>

## ClampedCosine_ToSphericalGaussian

Shaders/Private/SphericalGaussian.ush, строка 165 · function

```
FSphericalGaussian ClampedCosine_ToSphericalGaussian(float3 Normal)
```

AST · строки 165–178

```
167 Объявляет — FSphericalGaussian G;
169 Записывает в G.Axis значение Normal
170 Записывает в G.Sharpness значение 2.133
171 Записывает в G.Amplitude значение 1.17
177 Возвращает G
```

<a id="sym-928912"></a>

## Hemisphere_ToSphericalGaussian

Shaders/Private/SphericalGaussian.ush, строка 180 · function

```
FSphericalGaussian Hemisphere_ToSphericalGaussian(float3 Normal)
```

AST · строки 180–189

```
182 Объявляет — FSphericalGaussian G;
184 Записывает в G.Axis значение Normal
185 Записывает в G.Sharpness значение 0.81
186 Записывает в G.Amplitude значение 0.81 / ( 1 - exp( -2 * 0.81 ) )
188 Возвращает G
```

<a id="sym-928913"></a>

## BentNormalAO_ToSphericalGaussian

Shaders/Private/SphericalGaussian.ush, строка 192 · function

```
FSphericalGaussian BentNormalAO_ToSphericalGaussian(float3 BentNormal,float AO)
```

AST · строки 192–223

```
197 Объявляет — FSphericalGaussian G;
199 Записывает в G.Axis значение BentNormal
201 Ветка препроцессора — #if 1
207   Записывает в G.Sharpness значение ( 0.75 + 1.25 * sqrt( 1 - AO ) ) / AO
208   Ветка препроцессора — #else
215     Записывает в G.Sharpness значение ( 1 - 0.19 * AO ) / AO
219 Объявляет — const float HemisphereSharpness = 0.81;
220 Записывает в G.Amplitude значение HemisphereSharpness / ( 1 - exp( -2 * HemisphereSharpness ) )
222 Возвращает G
```

<a id="sym-928914"></a>

## Evaluate

Shaders/Private/SphericalGaussian.ush, строка 251 · function

```
float Evaluate(FAnisoSphericalGaussian ASG,float3 Direction)
```

AST · строки 251–256

```
253 Объявляет — float L = ASG.SharpnessX * Pow2( dot( Direction, ASG.AxisX ) );
254 Объявляет — float u = ASG.SharpnessY * Pow2( dot( Direction, ASG.AxisY ) );
255 Возвращает ASG.Amplitude * saturate( dot( Direction, ASG.AxisZ ) ) * exp( -L - u )
```

<a id="sym-928915"></a>

## Dot

Shaders/Private/SphericalGaussian.ush, строка 258 · function

```
float Dot(FAnisoSphericalGaussian ASG,FSphericalGaussian SG)
```

AST · строки 258–270

```
262 Объявляет — float nu = SG.Sharpness * 0.5;
264 Обновляет ASG.Amplitude операцией *= с SG.Amplitude
265 Обновляет ASG.Amplitude операцией *= с PI * rsqrt( (nu + ASG.SharpnessX) * (nu + ASG.SharpnessY) )
266 Записывает в ASG.SharpnessX значение (nu * ASG.SharpnessX) / (nu + ASG.SharpnessX)
267 Записывает в ASG.SharpnessY значение (nu * ASG.SharpnessY) / (nu + ASG.SharpnessY)
269 Возвращает Evaluate( ASG, SG.Axis )
```

<a id="sym-928916"></a>

## SplineMeshLoadParamsFromInstancePayload

Shaders/Private/SplineMeshCommon.ush, строка 21 · function

```
FSplineMeshShaderParams SplineMeshLoadParamsFromInstancePayload(uint PayloadOffset)
```

AST · строки 21–35

```
23 Объявляет — const float4 SplineParams[SPLINE_MESH_PARAMS_FLOAT4_SIZE] = { LoadInstancePayloadDataElement(PayloadOffset + 0), LoadInstancePayloadDataElement(PayloadOffset + 1), LoadInstancePayloadDataElement(PayloadOffset + 2), LoadInstancePayloadDataElement(PayloadOffset + 3), LoadInstancePayloadDataElement(PayloadOffset + 4), LoadInstancePayloadDataElement(PayloadOffset + 5), LoadInstancePayloadDataElement(PayloadOffset + 6) };
34 Возвращает UnpackSplineMeshParams(SplineParams)
```

<a id="sym-928917"></a>

## SplineMeshLoadParamsFromInstancePayload

Shaders/Private/SplineMeshCommon.ush, строка 37 · function

```
FSplineMeshShaderParams SplineMeshLoadParamsFromInstancePayload(FInstanceSceneData InstanceData)
```

AST · строки 37–41

```
39 Вызывает checkSlow(InstanceData.PayloadExtensionOffset != INVALID_INSTANCE_PAYLOAD_OFFSET)
40 Возвращает SplineMeshLoadParamsFromInstancePayload(InstanceData.PayloadExtensionOffset)
```

<a id="sym-928918"></a>

## SplineMeshCalcSplineDistance

Shaders/Private/SplineMeshCommon.ush, строка 44 · function

```
half SplineMeshCalcSplineDistance(FSplineMeshShaderParams Params,float3 LocalPos)
```

AST · строки 44–48

```
46 Объявляет — float ZPos = dot(LocalPos, Params.MeshDir);
47 Возвращает half(ZPos * Params.MeshZScale + Params.MeshZOffset)
```

<a id="sym-928919"></a>

## SplineMeshEvalSplinePos

Shaders/Private/SplineMeshCommon.ush, строка 51 · function

```
float3 SplineMeshEvalSplinePos(FSplineMeshShaderParams Params,half SplineDist)
```

AST · строки 51–61

```
53 Объявляет — float A = SplineDist;
54 Объявляет — float A2 = A * A;
55 Объявляет — float A3 = A * A2;
57 Возвращает (((2*A3)-(3*A2)+1) * Params.StartPos) + ((A3-(2*A2)+A) * Params.StartTangent) + ((A3-A2) * Params.EndTangent) + (((-2*A3)+(3*A2)) * Params.EndPos)
```

<a id="sym-928920"></a>

## SplineMeshEvalSplineDir

Shaders/Private/SplineMeshCommon.ush, строка 64 · function

```
half3 SplineMeshEvalSplineDir(FSplineMeshShaderParams Params,half SplineDist)
```

AST · строки 64–74

```
66 Объявляет — float3 C = (6*Params.StartPos) + (3*Params.StartTangent) + (3*Params.EndTangent) - (6*Params.EndPos);
67 Объявляет — float3 D = (-6*Params.StartPos) - (4*Params.StartTangent) - (2*Params.EndTangent) + (6*Params.EndPos);
68 Объявляет — float3 E = Params.StartTangent;
70 Объявляет — float A = SplineDist;
71 Объявляет — float A2 = A * A;
73 Возвращает half3(normalize((C * A2) + (D * A) + E))
```

<a id="sym-928921"></a>

## SplineMeshEvalSliceScale

Shaders/Private/SplineMeshCommon.ush, строка 77 · function

```
half2 SplineMeshEvalSliceScale(FSplineMeshShaderParams Params,half SplineDist)
```

AST · строки 77–81

```
79 Объявляет — half HermiteAlpha = Params.bSmoothInterpRollScale ? smoothstep(half(0.0), half(1.0), SplineDist) : SplineDist;
80 Возвращает lerp(Params.StartScale, Params.EndScale, HermiteAlpha)
```

<a id="sym-928922"></a>

## SplineMeshEvalSliceRoll

Shaders/Private/SplineMeshCommon.ush, строка 84 · function

```
half SplineMeshEvalSliceRoll(FSplineMeshShaderParams Params,half SplineDist)
```

AST · строки 84–88

```
86 Объявляет — half HermiteAlpha = Params.bSmoothInterpRollScale ? smoothstep(half(0.0), half(1.0), SplineDist) : SplineDist;
87 Возвращает lerp(Params.StartRoll, Params.EndRoll, HermiteAlpha)
```

<a id="sym-928923"></a>

## SplineMeshEvalSliceOffset

Shaders/Private/SplineMeshCommon.ush, строка 91 · function

```
float2 SplineMeshEvalSliceOffset(FSplineMeshShaderParams Params,half SplineDist)
```

AST · строки 91–95

```
93 Объявляет — float HermiteAlpha = Params.bSmoothInterpRollScale ? smoothstep(0.0, 1.0, SplineDist) : SplineDist;
94 Возвращает lerp(Params.StartOffset, Params.EndOffset, HermiteAlpha)
```

<a id="sym-928924"></a>

## SplineMeshCalcSlice

Shaders/Private/SplineMeshCommon.ush, строка 112 · function

```
FSplineMeshSlice SplineMeshCalcSlice(FSplineMeshShaderParams Params,half SplineDist)
```

AST · строки 112–135

```
115 Объявляет — const half SplineLastTexel = (SPLINE_MESH_TEXEL_WIDTH - 1);
116 Объявляет — const half SplineDistTexels = clamp(SplineDist * Params.SplineDistToTexelScale + Params.SplineDistToTexelOffset, 0, SplineLastTexel);
117 Объявляет — const float2 TexelSizeUV = Scene.SplineMesh.SplineTextureInvExtent;
118 Объявляет — const float2 UVOffset = (Params.TextureCoord + (float2)0.5f) * TexelSizeUV;
119 Объявляет — const float2 UV = UVOffset + float2(SplineDistTexels * TexelSizeUV.x, 0);
120 Объявляет — const float3 Pos = Scene.SplineMesh.SplinePosTexture.SampleLevel(Scene.SplineMesh.SplineSampler, UV, 0).xyz;
122 Объявляет — const half Slerp = frac(SplineDistTexels);
123 Объявляет — const uint2 TC0 = Params.TextureCoord + uint2(SplineDistTexels, 0);
124 Объявляет — const uint2 TC1 = Params.TextureCoord + uint2(min(SplineDistTexels + 1.0f, SplineLastTexel), 0);
125 Объявляет — const FQuat Q0 = FQuat(Scene.SplineMesh.SplineRotTexture.Load(uint3(TC0, 0)));
126 Объявляет — const FQuat Q1 = FQuat(Scene.SplineMesh.SplineRotTexture.Load(uint3(TC1, 0)));
128 Объявляет — FSplineMeshSlice Output;
129 Записывает в Output.Pos значение Pos
130 Записывает в Output.Quat значение QuatSlerp(Q0, Q1, Slerp)
131 Записывает в Output.Rot значение QuatToMatrix(Output.Quat)
132 Записывает в Output.ScaleXY значение SplineMeshEvalSliceScale(Params, SplineDist)
134 Возвращает Output
```

<a id="sym-928925"></a>

## SplineMeshCalcSlice

Shaders/Private/SplineMeshCommon.ush, строка 140 · function

```
FSplineMeshSlice SplineMeshCalcSlice(FSplineMeshShaderParams Params,half SplineDist)
```

AST · строки 140–166

```
143 Объявляет — const float3 SplinePos = SplineMeshEvalSplinePos(Params, SplineDist);
144 Объявляет — const half3 SplineDir = SplineMeshEvalSplineDir(Params, SplineDist);
145 Объявляет — const half Roll = SplineMeshEvalSliceRoll(Params, SplineDist);
146 Объявляет — const float2 Offset = SplineMeshEvalSliceOffset(Params, SplineDist);
147 Объявляет — const half2 Scale = SplineMeshEvalSliceScale(Params, SplineDist);
150 Объявляет — const half3 BaseXVec = normalize( cross(Params.SplineUpDir, SplineDir) );
151 Объявляет — const half3 BaseYVec = cross(SplineDir, BaseXVec);
154 Объявляет — half SinAng, CosAng;
155 Вызывает sincos(Roll, SinAng, CosAng)
156 Объявляет — const half3 XVec = (CosAng * BaseXVec) - (SinAng * BaseYVec);
157 Объявляет — const half3 YVec = (CosAng * BaseYVec) + (SinAng * BaseXVec);
159 Объявляет — FSplineMeshSlice Output;
160 Записывает в Output.Pos значение SplinePos + Offset.x * BaseXVec + Offset.y * BaseYVec
161 Записывает в Output.Rot значение half3x3(SplineDir, XVec, YVec)
162 Записывает в Output.Quat значение QuatFromMatrix(Output.Rot)
163 Записывает в Output.ScaleXY значение Scale
165 Возвращает Output
```

<a id="sym-928926"></a>

## SplineMeshCalcSliceTransform

Shaders/Private/SplineMeshCommon.ush, строка 171 · function

```
float4x3 SplineMeshCalcSliceTransform(FSplineMeshShaderParams Params,FSplineMeshSlice Slice)
```

AST · строки 171–182

```
174 Объявляет — const float3 XVec = Slice.ScaleXY.x * float3(Slice.Rot[1]);
175 Объявляет — const float3 YVec = Slice.ScaleXY.y * float3(Slice.Rot[2]);
178 Объявляет — float3x3 SliceTransform3 = mul(transpose(float3x3(Params.MeshDir, Params.MeshX, Params.MeshY)), float3x3(float3(0,0,0), XVec, YVec));
179 Объявляет — float4x3 SliceTransform = float4x3(SliceTransform3[0], SliceTransform3[1], SliceTransform3[2], Slice.Pos);
181 Возвращает SliceTransform
```

<a id="sym-928927"></a>

## SplineMeshCalcSliceTransform

Shaders/Private/SplineMeshCommon.ush, строка 185 · function

```
float4x3 SplineMeshCalcSliceTransform(FSplineMeshShaderParams Params,half SplineDist)
```

AST · строки 185–190

```
188 Объявляет — const FSplineMeshSlice Slice = SplineMeshCalcSlice(Params, SplineDist);
189 Возвращает SplineMeshCalcSliceTransform(Params, Slice)
```

<a id="sym-928928"></a>

## SplineMeshCalcSliceTransformFromLocalPos

Shaders/Private/SplineMeshCommon.ush, строка 193 · function

```
float4x3 SplineMeshCalcSliceTransformFromLocalPos(FSplineMeshShaderParams Params,float3 LocalPos)
```

AST · строки 193–196

```
195 Возвращает SplineMeshCalcSliceTransform(Params, SplineMeshCalcSplineDistance(Params, LocalPos))
```

<a id="sym-928929"></a>

## SplineMeshCalcSliceRot

Shaders/Private/SplineMeshCommon.ush, строка 199 · function

```
half3x3 SplineMeshCalcSliceRot(FSplineMeshShaderParams Params,FSplineMeshSlice Slice)
```

AST · строки 199–209

```
202 Объявляет — const half3 XVec = half(Slice.ScaleXY.x >= 0.0f ? 1.0f : -1.0f) * Slice.Rot[1];
203 Объявляет — const half3 YVec = half(Slice.ScaleXY.y >= 0.0f ? 1.0f : -1.0f) * Slice.Rot[2];
206 Объявляет — const half3x3 SliceTransform = mul(transpose(half3x3(Params.MeshDir, Params.MeshX, Params.MeshY)), half3x3(Slice.Rot[0], XVec, YVec));
208 Возвращает SliceTransform
```

<a id="sym-928930"></a>

## SplineMeshCalcSliceRot

Shaders/Private/SplineMeshCommon.ush, строка 212 · function

```
half3x3 SplineMeshCalcSliceRot(FSplineMeshShaderParams Params,half SplineDist)
```

AST · строки 212–217

```
215 Объявляет — const FSplineMeshSlice Slice = SplineMeshCalcSlice(Params, SplineDist);
216 Возвращает SplineMeshCalcSliceRot(Params, Slice)
```

<a id="sym-928931"></a>

## SplineMeshCalcSliceRotFromLocalPos

Shaders/Private/SplineMeshCommon.ush, строка 220 · function

```
half3x3 SplineMeshCalcSliceRotFromLocalPos(FSplineMeshShaderParams Params,float3 LocalPos)
```

AST · строки 220–223

```
222 Возвращает SplineMeshCalcSliceRot(Params, SplineMeshCalcSplineDistance(Params, LocalPos))
```

<a id="sym-928932"></a>

## SplineMeshDeformLocalPos

Shaders/Private/SplineMeshCommon.ush, строка 226 · function

```
float3 SplineMeshDeformLocalPos(FSplineMeshShaderParams Params,half SplineDist,float3 LocalPos)
```

AST · строки 226–230

```
228 Объявляет — const float4x3 SliceTransform = SplineMeshCalcSliceTransform(Params, SplineDist);
229 Возвращает mul(float4(LocalPos, 1), SliceTransform).xyz
```

<a id="sym-928933"></a>

## SplineMeshDeformLocalPos

Shaders/Private/SplineMeshCommon.ush, строка 233 · function

```
float3 SplineMeshDeformLocalPos(FSplineMeshShaderParams Params,float3 LocalPos)
```

AST · строки 233–237

```
235 Объявляет — const float4x3 SliceTransform = SplineMeshCalcSliceTransformFromLocalPos(Params, LocalPos);
236 Возвращает mul(float4(LocalPos, 1), SliceTransform).xyz
```

<a id="sym-928934"></a>

## SplineMeshDeformLocalNormal

Shaders/Private/SplineMeshCommon.ush, строка 240 · function

```
float3 SplineMeshDeformLocalNormal(FSplineMeshShaderParams Params,half SplineDist,half3 LocalNormal)
```

AST · строки 240–244

```
242 Объявляет — const half3x3 SliceRot = SplineMeshCalcSliceRot(Params, SplineDist);
243 Возвращает mul(LocalNormal, SliceRot)
```

<a id="sym-928935"></a>

## SplineMeshDeformLocalPosNormalTangent

Shaders/Private/SplineMeshCommon.ush, строка 247 · function

```
half SplineMeshDeformLocalPosNormalTangent(FSplineMeshShaderParams Params,inout float3 Pos,inout half3 Normal,inout half3 Tangent)
```

AST · строки 247–259

```
249 Объявляет — const half SplineDist = SplineMeshCalcSplineDistance(Params, Pos);
250 Объявляет — const FSplineMeshSlice Slice = SplineMeshCalcSlice(Params, SplineDist);
252 Записывает в Pos значение mul(float4(Pos, 1), SplineMeshCalcSliceTransform(Params, Slice)).xyz
254 Объявляет — const half3x3 SliceRot = SplineMeshCalcSliceRot(Params, Slice);
255 Записывает в Normal значение mul(Normal, SliceRot)
256 Записывает в Tangent значение mul(Tangent, SliceRot)
258 Возвращает SplineDist
```

<a id="sym-928936"></a>

## SplineMeshInitializeDeformBoundsContext

Shaders/Private/SplineMeshCommon.ush, строка 284 · function

```
FSplineMeshDeformBoundsContext SplineMeshInitializeDeformBoundsContext(FSplineMeshShaderParams Params,float3 MeshBoundsCenter,float3 MeshBoundsExtent,FShaderPrintContext ShaderPrint,float4x4 LocalToTWS)
```

AST · строки 284–306

```
292 Объявляет — FSplineMeshDeformBoundsContext Result;
293 Записывает в Result.Params значение Params
294 Записывает в Result.MeshBoundsCenter значение MeshBoundsCenter
295 Записывает в Result.MeshBoundsExtent значение MeshBoundsExtent
296 Записывает в Result.MeshMinBounds значение MeshBoundsCenter - MeshBoundsExtent
297 Записывает в Result.MeshMaxBounds значение MeshBoundsCenter + MeshBoundsExtent
298 Записывает в Result.DeformedMinBounds значение (float3)POSITIVE_INFINITY
299 Записывает в Result.DeformedMaxBounds значение (float3)NEGATIVE_INFINITY
300 Записывает в Result.CurSplineLength значение -1.0f
301 Записывает в Result.MaxScaleXY значение 0.0f
302 Записывает в Result.ShaderPrint значение ShaderPrint
303 Записывает в Result.LocalToTWS значение LocalToTWS
305 Возвращает Result
```

<a id="sym-928937"></a>

## SplineMeshInitializeDeformBoundsContext

Shaders/Private/SplineMeshCommon.ush, строка 308 · function

```
FSplineMeshDeformBoundsContext SplineMeshInitializeDeformBoundsContext(FSplineMeshShaderParams Params,float3 MeshBoundsCenter,float3 MeshBoundsExtent)
```

AST · строки 308–329

```
314 Объявляет — FSplineMeshDeformBoundsContext Result;
315 Записывает в Result.Params значение Params
316 Записывает в Result.MeshBoundsCenter значение MeshBoundsCenter
317 Записывает в Result.MeshBoundsExtent значение MeshBoundsExtent
318 Записывает в Result.MeshMinBounds значение MeshBoundsCenter - MeshBoundsExtent
319 Записывает в Result.MeshMaxBounds значение MeshBoundsCenter + MeshBoundsExtent
320 Записывает в Result.DeformedMinBounds значение (float3)POSITIVE_INFINITY
321 Записывает в Result.DeformedMaxBounds значение (float3)NEGATIVE_INFINITY
322 Записывает в Result.CurSplineLength значение -1.0f
323 Записывает в Result.MaxScaleXY значение 0.0f
325 Записывает в Result.ShaderPrint.bIsActive значение false
326 Записывает в Result.LocalToTWS значение (float4x4)0
328 Возвращает Result
```

<a id="sym-928938"></a>

## SplineMeshDeformLocalBoundsStep

Shaders/Private/SplineMeshCommon.ush, строка 332 · function

```
void SplineMeshDeformLocalBoundsStep(inout FSplineMeshDeformBoundsContext Context,half SplineDist)
```

AST с фрагментами · строки 332–408

```
335 Объявляет — const FSplineMeshSlice Slice = SplineMeshCalcSlice(Context.Params, SplineDist);
336 Объявляет — const float AbsMaxScaleXY = max(abs(Slice.ScaleXY.x), abs(Slice.ScaleXY.y));
337 Объявляет — const float3 XVec = Slice.Rot[1];
338 Объявляет — const float3 YVec = Slice.Rot[2];
340 Объявляет — float3 SliceMin, SliceMax;
341 Ветка препроцессора — #if SPLINE_MESH_DEFORM_BOUNDS_METHOD == SPLINE_MESH_DEFORM_BOUNDS_METHOD_QUADS
343   Объявляет — const float2 MeshMinXY = Slice.ScaleXY * float2(dot(Context.Params.MeshX, Context.MeshMinBounds), dot(Context.Params.MeshY, Context.MeshMinBounds));
345   Объявляет — const float2 MeshMaxXY = Slice.ScaleXY * float2(dot(Context.Params.MeshX, Context.MeshMaxBounds), dot(Context.Params.MeshY, Context.MeshMaxBounds));
349   Объявляет — const float3 RectPoints[4] = { Slice.Pos + XVec * MeshMinXY.x + YVec * MeshMinXY.y, Slice.Pos + XVec * MeshMinXY.x + YVec * MeshMaxXY.y, Slice.Pos + XVec * MeshMaxXY.x + YVec * MeshMaxXY.y, Slice.Pos + XVec * MeshMaxXY.x + YVec * MeshMinXY.y };
357   Записывает в SliceMin значение min(min(RectPoints[0], RectPoints[1]), min(RectPoints[2], RectPoints[3]))
358   Записывает в SliceMax значение max(max(RectPoints[0], RectPoints[1]), max(RectPoints[2], RectPoints[3]))
359   Ветка препроцессора — #elif SPLINE_MESH_DEFORM_BOUNDS_METHOD == SPLINE_MESH_DEFORM_BOUNDS_METHOD_SPHERES
360     Объявляет — const float2 SphereOffsetXY = Slice.ScaleXY * float2(dot(Context.Params.MeshX, Context.MeshBoundsCenter), dot(Context.Params.MeshY, Context.MeshBoundsCenter));
362     Объявляет — const float3 SphereCenter = Slice.Pos + XVec * SphereOffsetXY.x + YVec * SphereOffsetXY.y;
363     Объявляет — const float RadiusXY = AbsMaxScaleXY * abs(dot(Context.Params.MeshX + Context.Params.MeshY, Context.MeshBoundsExtent));
365     Записывает в SliceMin значение SphereCenter - RadiusXY.xxx
366     Записывает в SliceMax значение SphereCenter + RadiusXY.xxx
367     Ветка препроцессора — #else
368       Операция — #error Invalid SPLINE_MESH_DEFORM_BOUNDS_METHOD
372 Записывает в Context.DeformedMinBounds значение min(Context.DeformedMinBounds, SliceMin)
373 Записывает в Context.DeformedMaxBounds значение max(Context.DeformedMaxBounds, SliceMax)
374 Если (Context.CurSplineLength < 0.0f)
376   Записывает в Context.CurSplineLength значение 0.0f
378 Иначе
380   Обновляет Context.CurSplineLength операцией += с length(Slice.Pos - Context.LastSlicePos)
382 Записывает в Context.MaxScaleXY значение max(Context.MaxScaleXY, AbsMaxScaleXY)
383 Записывает в Context.LastSlicePos значение Slice.Pos
386 Если (Context.ShaderPrint.bIsActive)
388   Ветка препроцессора — #if SPLINE_MESH_DEFORM_BOUNDS_METHOD == SPLINE_MESH_DEFORM_BOUNDS_METHOD_QUADS
389     Объявляет — float3 RectPointsTWS[4];
390     Вызывает UNROLL_N(4)
391     Цикл — for(int i = 0; i < 4; ++i)
393       Записывает в RectPointsTWS[i] значение mul(float4(RectPoints[i], 1.0f), Context.LocalToTWS).xyz
396     Объявляет — const float4 MinColor = { 1.0f, 0.0f, 0.0f, 1.0f };
397     Объявляет — const float4 MaxColor = { 0.0f, 1.0f, 0.0f, 1.0f };
398     Вызывает AddLineTWS(Context.ShaderPrint, RectPointsTWS[0], RectPointsTWS[1], MinColor)
399     Вызывает AddLineTWS(Context.ShaderPrint, RectPointsTWS[1], RectPointsTWS[2], MaxColor)
400     Вызывает AddLineTWS(Context.ShaderPrint, RectPointsTWS[2], RectPointsTWS[3], MaxColor)
401     Вызывает AddLineTWS(Context.ShaderPrint, RectPointsTWS[3], RectPointsTWS[0], MinColor)
402     Ветка препроцессора — #elif SPLINE_MESH_DEFORM_BOUNDS_METHOD == SPLINE_MESH_DEFORM_BOUNDS_METHOD_SPHERES
403       Объявляет — const float3 SphereCenterTWS = mul(float4(SphereCenter, 1.0f), Context.LocalToTWS).xyz;
404       Объявляет — const float4 SphereColor = { 0.0f, 1.0f, 0.0f, 1.0f };
405       Вызывает AddSphereTWS(Context.ShaderPrint, SphereCenterTWS, RadiusXY, SphereColor)
```

<a id="sym-928939"></a>

## SplineMeshDeformLocalBounds

Shaders/Private/SplineMeshCommon.ush, строка 411 · function

```
FSplineMeshDeformedLocalBounds SplineMeshDeformLocalBounds(FSplineMeshDeformBoundsContext Context)
```

AST с фрагментами · строки 411–444

```
414 Объявляет — const half SplineDistMin = SplineMeshCalcSplineDistance(Context.Params, Context.MeshMinBounds);
415 Объявляет — const half SplineDistMax = SplineMeshCalcSplineDistance(Context.Params, Context.MeshMaxBounds);
417 Объявляет — const uint NUM_SLICE_SAMPLES = 8;
418 Объявляет — half CurSplineDist = SplineDistMin;
419 Объявляет — const half SplineDistStep = (SplineDistMax - SplineDistMin) / half(NUM_SLICE_SAMPLES - 1);
422 Объявляет — LOOP for (uint i = 0;
423 Операция — i < NUM_SLICE_SAMPLES
423 Фрагмент с неоднозначным синтаксисом — ++i)
425 Вызывает SplineMeshDeformLocalBoundsStep(Context, CurSplineDist)
426 Обновляет CurSplineDist операцией += с SplineDistStep
429 Объявляет — FSplineMeshDeformedLocalBounds Result;
430 Записывает в Result.BoundsCenter значение (Context.DeformedMinBounds + Context.DeformedMaxBounds) * 0.5f
431 Записывает в Result.BoundsExtent значение (Context.DeformedMaxBounds - Context.DeformedMinBounds) * 0.5f
435 Обновляет Result.BoundsExtent операцией *= с Context.Params.NaniteClusterBoundsScale
439 Объявляет — const float PreDeformLen = 2.0f * abs(dot(Context.Params.MeshDir, Context.MeshBoundsExtent));
440 Объявляет — const float DeformLenScale = PreDeformLen == 0.0f ? 1.0f : Context.CurSplineLength * rcp(PreDeformLen);
441 Записывает в Result.MaxDeformScale значение max(DeformLenScale, Context.MaxScaleXY)
443 Возвращает Result
```

<a id="sym-928940"></a>

## SplineMeshDeformLocalBounds

Shaders/Private/SplineMeshCommon.ush, строка 446 · function

```
FSplineMeshDeformedLocalBounds SplineMeshDeformLocalBounds(FSplineMeshShaderParams Params,float3 BoundsCenter,float3 BoundsExtent)
```

AST · строки 446–455

```
448 Возвращает SplineMeshDeformLocalBounds( SplineMeshInitializeDeformBoundsContext( Params, BoundsCenter, BoundsExtent ) )
```

<a id="sym-928941"></a>

## SplineMeshDeformLocalBoundsDebug

Shaders/Private/SplineMeshCommon.ush, строка 457 · function

```
FSplineMeshDeformedLocalBounds SplineMeshDeformLocalBoundsDebug(FSplineMeshShaderParams Params,FShaderPrintContext ShaderPrint,float4x4 LocalToTWS,float3 BoundsCenter,float3 BoundsExtent)
```

AST · строки 457–474

```
465 Возвращает SplineMeshDeformLocalBounds( SplineMeshInitializeDeformBoundsContext( Params, BoundsCenter, BoundsExtent, ShaderPrint, LocalToTWS ) )
```

<a id="sym-928942"></a>

## SplineMeshDeformLODSphereBounds

Shaders/Private/SplineMeshCommon.ush, строка 484 · function

```
float4 SplineMeshDeformLODSphereBounds(FSplineMeshShaderParams Params,float4 LODSphere)
```

AST · строки 484–494

```
487 Объявляет — const half SplineDist = SplineMeshCalcSplineDistance(Params, LODSphere.xyz);
488 Объявляет — const FSplineMeshSlice Slice = SplineMeshCalcSlice(Params, SplineDist);
489 Объявляет — const float2 SphereOffsetXY = Slice.ScaleXY * float2(dot(Params.MeshX, LODSphere.xyz), dot(Params.MeshY, LODSphere.xyz));
491 Объявляет — const float3 SpherePos = Slice.Pos + Slice.Rot[1] * SphereOffsetXY.x + Slice.Rot[2] * SphereOffsetXY.y;
493 Возвращает float4(SpherePos, LODSphere.w * Params.MeshDeformScaleMinMax.y)
```

<a id="sym-928943"></a>

## CalculateAlpha

Shaders/Private/StereoLayerShader.usf, строка 36 · function

```
float CalculateAlpha(float4 OutColor)
```

AST · строки 36–40

```
39 Возвращает (OutColor.a * (1.0 - InIsOpaque) + InIsOpaque)
```

<a id="sym-928944"></a>

## PackNormalAndShadingInfo

Shaders/Private/StochasticLighting/StochasticLightingCommon.ush, строка 19 · function

```
float4 PackNormalAndShadingInfo(FNormalAndShadingInfo In)
```

AST · строки 19–28

```
22 Объявляет — const float3 PackedN = In.Normal * 0.5 + 0.5;
24 Объявляет — uint PackedA = In.bIsHair ? 0x1 : 0;
25 Обновляет PackedA операцией |= с In.bHasBackfaceDiffuse ? 0x2 : 0
27 Возвращает float4(PackedN, (PackedA + 0.5f) / 4.0f)
```

<a id="sym-928945"></a>

## UnpackNormalAndShadingInfo

Shaders/Private/StochasticLighting/StochasticLightingCommon.ush, строка 30 · function

```
FNormalAndShadingInfo UnpackNormalAndShadingInfo(float4 In)
```

AST · строки 30–40

```
32 Объявляет — uint PackedA = In.w * 3.0f + 0.5f;
35 Объявляет — FNormalAndShadingInfo Out;
36 Записывает в Out.Normal значение In.xyz * 2 - 1
37 Записывает в Out.bIsHair значение PackedA & 0x1 ? true : false
38 Записывает в Out.bHasBackfaceDiffuse значение PackedA & 0x2 ? true : false
39 Возвращает Out
```

<a id="sym-928946"></a>

## EncodeHistoryScreenCoord

Shaders/Private/StochasticLighting/StochasticLightingCommon.ush, строка 42 · function

```
uint2 EncodeHistoryScreenCoord(float2 HistoryScreenCoord,float2 SubPixelGridSize)
```

AST · строки 42–46

```
44 Объявляет — uint2 EncodeCoord = clamp(HistoryScreenCoord * SubPixelGridSize + 0.5f, 0.0f, 65535.0f);
45 Возвращает EncodeCoord
```

<a id="sym-928947"></a>

## DecodeHistoryScreenCoord

Shaders/Private/StochasticLighting/StochasticLightingCommon.ush, строка 48 · function

```
float4 DecodeHistoryScreenCoord(uint2 EncodeCoord,uint2 HistoryScreenCoordShift,float2 InvSubPixelGridSize)
```

AST · строки 48–54

```
50 Объявляет — uint2 HistoryScreenCoord = EncodeCoord >> HistoryScreenCoordShift;
51 Объявляет — uint2 SubPixelCoord = EncodeCoord - (HistoryScreenCoord << HistoryScreenCoordShift);
52 Объявляет — float2 BilinearWeights = float2(SubPixelCoord) * InvSubPixelGridSize;
53 Возвращает float4(HistoryScreenCoord, BilinearWeights)
```

<a id="sym-928948"></a>

## FLumenPackedPixelData::SetHistorySampleValidity

Shaders/Private/StochasticLighting/StochasticLightingCommon.ush, строка 60 · function

```
void FLumenPackedPixelData::SetHistorySampleValidity(bool4 bSampleValid)
```

AST · строки 60–66

```
62 Цикл — for (uint HistoryIndex = 0; HistoryIndex < 4; ++HistoryIndex)
64   Обновляет Packed операцией |= с bSampleValid[HistoryIndex] ? 1u << HistoryIndex : 0
```

<a id="sym-928949"></a>

## FLumenPackedPixelData::GetHistorySampleValidity

Shaders/Private/StochasticLighting/StochasticLightingCommon.ush, строка 68 · function

```
bool4 FLumenPackedPixelData::GetHistorySampleValidity()
```

AST · строки 68–76

```
70 Объявляет — bool4 bHistoryValid;
71 Цикл — for (uint HistoryIndex = 0; HistoryIndex < 4; ++HistoryIndex)
73   Записывает в bHistoryValid[HistoryIndex] значение (Packed & (1u << HistoryIndex)) != 0
75 Возвращает bHistoryValid
```

<a id="sym-928950"></a>

## FLumenPackedPixelData::AnyHistoryValid

Shaders/Private/StochasticLighting/StochasticLightingCommon.ush, строка 78 · function

```
bool FLumenPackedPixelData::AnyHistoryValid()
```

AST · строки 78–81

```
80 Возвращает (Packed & 0xF) != 0
```

<a id="sym-928951"></a>

## FLumenPackedPixelData::SetStochasticSampleOffset

Shaders/Private/StochasticLighting/StochasticLightingCommon.ush, строка 83 · function

```
void FLumenPackedPixelData::SetStochasticSampleOffset(uint2 Offset,bool bCanReconstruct)
```

AST · строки 83–91

```
85 Если (bCanReconstruct)
87   Обновляет Packed операцией |= с Offset.x << 4
88   Обновляет Packed операцией |= с Offset.y << 5
89   Обновляет Packed операцией |= с 1u << 6
```

<a id="sym-928952"></a>

## FLumenPackedPixelData::GetStochasticSampleOffset

Shaders/Private/StochasticLighting/StochasticLightingCommon.ush, строка 93 · function

```
uint2 FLumenPackedPixelData::GetStochasticSampleOffset()
```

AST · строки 93–96

```
95 Возвращает select(bool2(Packed & (1u << 4), Packed & (1u << 5)), 1u, 0u)
```

<a id="sym-928953"></a>

## FLumenPackedPixelData::HasValidStochasticSample

Shaders/Private/StochasticLighting/StochasticLightingCommon.ush, строка 98 · function

```
bool FLumenPackedPixelData::HasValidStochasticSample()
```

AST · строки 98–101

```
100 Возвращает (Packed & (1u << 6)) != 0
```

<a id="sym-928954"></a>

## FLumenPackedPixelData::SetHasBackfaceDiffuse

Shaders/Private/StochasticLighting/StochasticLightingCommon.ush, строка 103 · function

```
void FLumenPackedPixelData::SetHasBackfaceDiffuse(bool bBackfaceDiffuse)
```

AST · строки 103–106

```
105 Обновляет Packed операцией |= с bBackfaceDiffuse ? 1u << 7 : 0
```

<a id="sym-928955"></a>

## FLumenPackedPixelData::HasBackfaceDiffuse

Shaders/Private/StochasticLighting/StochasticLightingCommon.ush, строка 108 · function

```
bool FLumenPackedPixelData::HasBackfaceDiffuse()
```

AST · строки 108–111

```
110 Возвращает (Packed & (1u << 7)) != 0
```

<a id="sym-928956"></a>

## FLumenPackedPixelData::IsValid

Shaders/Private/StochasticLighting/StochasticLightingCommon.ush, строка 113 · function

```
bool FLumenPackedPixelData::IsValid()
```

Результат определяет оператор != для левого операнда Packed и правого операнда LUMEN_INVALID_PACKED_PIXEL_DATA.

AST · строки 113–116

```
115 Возвращает Packed != LUMEN_INVALID_PACKED_PIXEL_DATA
```

<a id="sym-928957"></a>

## FMegaLightsPackedPixelData::SetHistorySampleValidity

Shaders/Private/StochasticLighting/StochasticLightingCommon.ush, строка 123 · function

```
void FMegaLightsPackedPixelData::SetHistorySampleValidity(bool4 bSampleValid)
```

AST · строки 123–129

```
125 Цикл — for (uint HistoryIndex = 0; HistoryIndex < 4; ++HistoryIndex)
127   Обновляет Packed операцией |= с bSampleValid[HistoryIndex] ? 1u << HistoryIndex : 0
```

<a id="sym-928958"></a>

## FMegaLightsPackedPixelData::GetHistorySampleValidity

Shaders/Private/StochasticLighting/StochasticLightingCommon.ush, строка 131 · function

```
bool4 FMegaLightsPackedPixelData::GetHistorySampleValidity()
```

AST · строки 131–139

```
133 Объявляет — bool4 bHistoryValid;
134 Цикл — for (uint HistoryIndex = 0; HistoryIndex < 4; ++HistoryIndex)
136   Записывает в bHistoryValid[HistoryIndex] значение (Packed & (1u << HistoryIndex)) != 0
138 Возвращает bHistoryValid
```

<a id="sym-928959"></a>

## FMegaLightsPackedPixelData::AnyHistoryValid

Shaders/Private/StochasticLighting/StochasticLightingCommon.ush, строка 141 · function

```
bool FMegaLightsPackedPixelData::AnyHistoryValid()
```

AST · строки 141–144

```
143 Возвращает (Packed & 0xF) != 0
```

<a id="sym-928960"></a>

## FMegaLightsPackedPixelData::SetStochasticSampleOffset

Shaders/Private/StochasticLighting/StochasticLightingCommon.ush, строка 146 · function

```
void FMegaLightsPackedPixelData::SetStochasticSampleOffset(uint2 Offset,bool bCanReconstruct)
```

AST · строки 146–154

```
148 Если (bCanReconstruct)
150   Обновляет Packed операцией |= с Offset.x << 4
151   Обновляет Packed операцией |= с Offset.y << 5
152   Обновляет Packed операцией |= с 1u << 6
```

<a id="sym-928961"></a>

## FMegaLightsPackedPixelData::GetStochasticSampleOffset

Shaders/Private/StochasticLighting/StochasticLightingCommon.ush, строка 156 · function

```
uint2 FMegaLightsPackedPixelData::GetStochasticSampleOffset()
```

AST · строки 156–159

```
158 Возвращает select(bool2(Packed & (1u << 4), Packed & (1u << 5)), 1u, 0u)
```

<a id="sym-928962"></a>

## FMegaLightsPackedPixelData::GetStochasticSampleOffset

Shaders/Private/StochasticLighting/StochasticLightingCommon.ush, строка 161 · function

```
int2 FMegaLightsPackedPixelData::GetStochasticSampleOffset(int2 SampleOffsets[4])
```

AST · строки 161–165

```
163 Объявляет — uint SampleOffsetIndex = BitFieldExtractU32(Packed, 2, 4);
164 Возвращает SampleOffsets[SampleOffsetIndex]
```

<a id="sym-928963"></a>

## FMegaLightsPackedPixelData::HasValidStochasticSample

Shaders/Private/StochasticLighting/StochasticLightingCommon.ush, строка 167 · function

```
bool FMegaLightsPackedPixelData::HasValidStochasticSample()
```

AST · строки 167–170

```
169 Возвращает (Packed & (1u << 6)) != 0
```

<a id="sym-928964"></a>

## FMegaLightsPackedPixelData::SetBicubicFootprintValid

Shaders/Private/StochasticLighting/StochasticLightingCommon.ush, строка 172 · function

```
void FMegaLightsPackedPixelData::SetBicubicFootprintValid(bool bAnyValid)
```

AST · строки 172–175

```
174 Обновляет Packed операцией |= с bAnyValid ? 1u << 7 : 0
```

<a id="sym-928965"></a>

## FMegaLightsPackedPixelData::IsBicubicFootprintValid

Shaders/Private/StochasticLighting/StochasticLightingCommon.ush, строка 177 · function

```
bool FMegaLightsPackedPixelData::IsBicubicFootprintValid()
```

AST · строки 177–180

```
179 Возвращает (Packed & (1u << 7)) != 0
```

<a id="sym-928966"></a>

## FMegaLightsPackedPixelData::IsValid

Shaders/Private/StochasticLighting/StochasticLightingCommon.ush, строка 182 · function

```
bool FMegaLightsPackedPixelData::IsValid()
```

Результат определяет оператор != для левого операнда Packed и правого операнда MEGALIGHTS_INVALID_PACKED_PIXEL_DATA.

AST · строки 182–185

```
184 Возвращает Packed != MEGALIGHTS_INVALID_PACKED_PIXEL_DATA
```

<a id="sym-928967"></a>

## IsLightingValid

Shaders/Private/StochasticLighting/StochasticLightingCommon.ush, строка 191 · function

```
bool IsLightingValid(half3 V)
```

AST · строки 191–194

```
193 Возвращает !all(V == INVALID_LIGHTING)
```

<a id="sym-928968"></a>

## LumenRGBToYCoCg

Shaders/Private/StochasticLighting/StochasticLightingCommon.ush, строка 196 · function

```
half3 LumenRGBToYCoCg(half3 RGB)
```

AST · строки 196–204

```
198 Объявляет — half Y = dot(RGB, half3( 0.25, 0.5, 0.25));
199 Объявляет — half Co = dot(RGB, half3( 0.5, 0, -0.5));
200 Объявляет — half Cg = dot(RGB, half3(-0.25, 0.5, -0.25));
202 Объявляет — half3 YCoCg = half3(Y, Co, Cg);
203 Возвращает YCoCg
```

<a id="sym-928969"></a>

## LumenYCoCgToRGB

Shaders/Private/StochasticLighting/StochasticLightingCommon.ush, строка 206 · function

```
half3 LumenYCoCgToRGB(half3 YCoCg)
```

AST · строки 206–218

```
208 Объявляет — half Y = YCoCg.x;
209 Объявляет — half Co = YCoCg.y;
210 Объявляет — half Cg = YCoCg.z;
212 Объявляет — half R = Y + Co - Cg;
213 Объявляет — half G = Y + Cg;
214 Объявляет — half B = Y - Co - Cg;
216 Объявляет — half3 RGB = half3(R, G, B);
217 Возвращает RGB
```

<a id="sym-928970"></a>

## GetSpecularDominantDirFactor

Shaders/Private/StochasticLighting/StochasticLightingCommon.ush, строка 222 · function

```
float GetSpecularDominantDirFactor(float Roughness)
```

AST · строки 222–226

```
224 Объявляет — float S = saturate(1.0f - Roughness);
225 Возвращает S * (sqrt(S) + Roughness)
```

<a id="sym-928971"></a>

## GetSpecularLobeHalfAngle

Shaders/Private/StochasticLighting/StochasticLightingCommon.ush, строка 229 · function

```
float GetSpecularLobeHalfAngle(float Roughness)
```

AST · строки 229–234

```
231 Объявляет — float FractionOfPreservedEnergy = 0.75;
232 Объявляет — float LobeHalfAngle = AtanFast((Pow2(Roughness) * FractionOfPreservedEnergy) / (1.0 - FractionOfPreservedEnergy));
233 Возвращает LobeHalfAngle
```

<a id="sym-928972"></a>

## DegreesToRadians

Shaders/Private/StochasticLighting/StochasticLightingCommon.ush, строка 236 · function

```
float DegreesToRadians(float InDeg)
```

AST · строки 236–239

```
238 Возвращает InDeg / 180.0 * PI
```

<a id="sym-928973"></a>

## ClipFirstPersonScreenSpaceRay

Shaders/Private/StochasticLighting/StochasticLightingRayTracing.ush, строка 12 · function

```
float ClipFirstPersonScreenSpaceRay(float3 TranslatedWorldPosition,float3 RayDirection,float RayT,bool bHit)
```

AST · строки 12–26

```
14 Ветка препроцессора — #if HAS_FIRST_PERSON_GBUFFER_BIT
15   Если (!bHit && FirstPersonWorldSpaceRepresentationBounds.w > 0.0)
17     Объявляет — const float2 Intersections = RayIntersectSphere(TranslatedWorldPosition, RayDirection, FirstPersonWorldSpaceRepresentationBounds);
18     Если (all(Intersections != -1.0f))
20       Записывает в RayT значение min(RayT, max(Intersections.x, FirstPersonMinimumHitDistanceOnScreenTraceMiss))
25 Возвращает RayT
```

<a id="sym-928974"></a>

## WriteSharedTileBitmask

Shaders/Private/StochasticLighting/StochasticLightingTileClassification.usf, строка 82 · function

```
void WriteSharedTileBitmask(uint LinearThreadIndex,uint InBitmask,uint InBitmaskIndex)
```

AST · строки 82–82

```
82 Обновляет SharedTileBitmask[LinearThreadIndex] операцией |= с (TILE_BITMASK_BIT_MASK & InBitmask) << (InBitmaskIndex*TILE_BITMASK_BIT_COUNT)
```

<a id="sym-928975"></a>

## ReadSharedTileBitmask

Shaders/Private/StochasticLighting/StochasticLightingTileClassification.usf, строка 83 · function

```
uint ReadSharedTileBitmask(uint LinearThreadIndex,uint InBitmaskIndex)
```

Возвращает результат BitFieldExtractU32 с аргументами SharedTileBitmask[LinearThreadIndex], TILE_BITMASK_BIT_COUNT, InBitmaskIndex*TILE_BITMASK_BIT_COUNT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает BitFieldExtractU32(SharedTileBitmask[LinearThreadIndex], TILE_BITMASK_BIT_COUNT, InBitmaskIndex*TILE_BITMASK_BIT_COUNT)
```

<a id="sym-928976"></a>

## StoreDepthToCache

Shaders/Private/StochasticLighting/StochasticLightingTileClassification.usf, строка 97 · function

```
void StoreDepthToCache(uint2 SharedCoord,const uint2 DownsampleFactor,float Depth)
```

AST · строки 97–107

```
99 Если (all(DownsampleFactor == 2))
101   Записывает в SharedSceneDepth2x2[SharedCoord.x][SharedCoord.y] значение Depth
103 Иначе
105   Записывает в SharedSceneDepth2x1[SharedCoord.x][SharedCoord.y] значение Depth
```

<a id="sym-928977"></a>

## LoadDepthFromCache

Shaders/Private/StochasticLighting/StochasticLightingTileClassification.usf, строка 109 · function

```
float LoadDepthFromCache(uint2 SharedCoord,const uint2 DownsampleFactor)
```

AST · строки 109–119

```
111 Если (all(DownsampleFactor == 2))
113   Возвращает SharedSceneDepth2x2[SharedCoord.x][SharedCoord.y]
115 Иначе
117   Возвращает SharedSceneDepth2x1[SharedCoord.x][SharedCoord.y]
```

<a id="sym-928978"></a>

## StoreNormalToCache

Shaders/Private/StochasticLighting/StochasticLightingTileClassification.usf, строка 121 · function

```
void StoreNormalToCache(uint2 SharedCoord,const uint2 DownsampleFactor,float3 Normal)
```

AST · строки 121–131

```
123 Если (all(DownsampleFactor == 2))
125   Записывает в SharedEncodedNormal2x2[SharedCoord.x][SharedCoord.y] значение Normal
127 Иначе
129   Записывает в SharedEncodedNormal2x1[SharedCoord.x][SharedCoord.y] значение Normal
```

<a id="sym-928979"></a>

## LoadNormalFromCache

Shaders/Private/StochasticLighting/StochasticLightingTileClassification.usf, строка 133 · function

```
float3 LoadNormalFromCache(uint2 SharedCoord,const uint2 DownsampleFactor)
```

AST · строки 133–143

```
135 Если (all(DownsampleFactor == 2))
137   Возвращает SharedEncodedNormal2x2[SharedCoord.x][SharedCoord.y]
139 Иначе
141   Возвращает SharedEncodedNormal2x1[SharedCoord.x][SharedCoord.y]
```

<a id="sym-928980"></a>

## GetNormalWeight

Shaders/Private/StochasticLighting/StochasticLightingTileClassification.usf, строка 145 · function

```
float GetNormalWeight(float3 SceneWorldNormal,float3 SampleWorldNormal)
```

AST · строки 145–151

```
147 Объявляет — float AngleBetweenNormals = acosFast(saturate(dot(SampleWorldNormal, SceneWorldNormal)));
148 Объявляет — float NormalWeight = 1.0f - saturate(AngleBetweenNormals);
150 Возвращает Pow2(NormalWeight)
```

<a id="sym-928981"></a>

## ThreadIndexToBorderCoord

Shaders/Private/StochasticLighting/StochasticLightingTileClassification.usf, строка 153 · function

```
uint2 ThreadIndexToBorderCoord(uint LinearThreadIndex,const uint2 DownsampleFactor)
```

AST · строки 153–179

```
155 Объявляет — const uint TileBorder = 1;
156 Объявляет — const uint2 TileSize = TILE_SIZE / DownsampleFactor + TileBorder * 2;
157 Объявляет — const uint NumPartialRows = TileSize.y - TileBorder * 2;
158 Объявляет — const uint PixelsPerPartialRow = TileBorder * 2;
160 Объявляет — uint2 BorderCoord;
161 Если (LinearThreadIndex < TileSize.x * TileBorder)
163   Записывает в BorderCoord значение uint2(LinearThreadIndex % TileSize.x, LinearThreadIndex / TileSize.x)
165 Иначе
165   Если (LinearThreadIndex - TileSize.x * TileBorder < NumPartialRows * PixelsPerPartialRow)
167     Объявляет — uint LocalIndex = LinearThreadIndex - TileSize.x * TileBorder;
168     Записывает в BorderCoord значение uint2(LocalIndex % PixelsPerPartialRow, LocalIndex / PixelsPerPartialRow)
169     Обновляет BorderCoord.x операцией += с BorderCoord.x < TileBorder ? 0 : (TileSize.x - TileBorder * 2)
170     Обновляет BorderCoord.y операцией += с TileBorder
172   Иначе
174     Объявляет — uint LocalIndex = LinearThreadIndex - TileSize.x * TileBorder - NumPartialRows * PixelsPerPartialRow;
175     Записывает в BorderCoord значение uint2(LocalIndex % TileSize.x, TileSize.y - TileBorder + LocalIndex / TileSize.x)
178 Возвращает BorderCoord
```

<a id="sym-928982"></a>

## GetDownsampleJitter

Shaders/Private/StochasticLighting/StochasticLightingTileClassification.usf, строка 181 · function

```
uint2 GetDownsampleJitter(uint2 DownsampledCoord,const uint2 DownsampleFactor)
```

AST · строки 181–195

```
183 Объявляет — uint2 Jitter = 0;
185 Если (all(DownsampleFactor == 2))
187   Записывает в Jitter значение GetDownsampleJitter2x2(DownsampledCoord)
189 Иначе
189   Если (all(DownsampleFactor == uint2(2, 1)))
191     Записывает в Jitter значение GetDownsampleJitter2x1(DownsampledCoord)
194 Возвращает Jitter
```

<a id="sym-928983"></a>

## DownsampleDepthAndNormal

Shaders/Private/StochasticLighting/StochasticLightingTileClassification.usf, строка 197 · function

```
void DownsampleDepthAndNormal(uint2 GroupId,uint2 GroupThreadId,uint2 ScreenCoord,FLumenMaterialData Material,const uint2 DownsampleFactor,RWTexture2D<float> RWDownsampledDepth,RWTexture2D<UNORM float3> RWDownsampledNormal)
```

AST · строки 197–265

```
206 Объявляет — const uint TileBorder = 1;
207 Объявляет — const uint2 TileSize = TILE_SIZE / DownsampleFactor + TileBorder * 2;
209 Объявляет — uint2 DownsampledScreenCoord = ScreenCoord / DownsampleFactor;
210 Объявляет — uint2 Jitter = GetDownsampleJitter(DownsampledScreenCoord, DownsampleFactor);
212 Если (all(Jitter == ScreenCoord % DownsampleFactor))
214   Если (OutputDownsampledDepthAndNormal > 0)
216     Записывает в RWDownsampledDepth[DownsampledScreenCoord] значение Material.IsValid() ? Material.SceneDepth : -1.0f
217     Записывает в RWDownsampledNormal[DownsampledScreenCoord] значение EncodeNormal(Material.WorldNormalForPositionBias)
220   Объявляет — uint2 SharedCoord = GroupThreadId / DownsampleFactor + TileBorder;
221   Вызывает StoreDepthToCache(SharedCoord, DownsampleFactor, Material.IsValid() ? Material.SceneDepth : -1.0f)
222   Вызывает StoreNormalToCache(SharedCoord, DownsampleFactor, Material.WorldNormalForPositionBias)
225 Объявляет — const uint NumBorderPixels = (TileSize.x + TileSize.y - TileBorder * 2) * TileBorder * 2;
226 Объявляет — uint LinearThreadIndex = GroupThreadId.x + THREADGROUP_SIZE * GroupThreadId.y;
228 Если (LinearThreadIndex < NumBorderPixels)
230   Объявляет — uint2 BorderSharedCoord = ThreadIndexToBorderCoord(LinearThreadIndex, DownsampleFactor);
231   Объявляет — uint2 BorderDownsampledCoord = (View.ViewRectMinAndSize.xy + GroupId * TILE_SIZE) / DownsampleFactor - TileBorder + BorderSharedCoord;
232   Объявляет — uint2 BorderScreenCoord = BorderDownsampledCoord * DownsampleFactor + GetDownsampleJitter(BorderDownsampledCoord, DownsampleFactor);
234   Объявляет — bool bCanLoadFromCache = false;
235   Ветка препроцессора — #if STOCHASTIC_SAMPLE_OFFSET == (STOCHASTIC_SAMPLE_OFFSET_2x1 | STOCHASTIC_SAMPLE_OFFSET_2x2)
236     Если (all(DownsampleFactor == uint2(2, 1)))
238       Объявляет — uint2 DownsampledCoord2x2 = BorderDownsampledCoord / uint2(1, 2);
239       Объявляет — uint2 ScreenCoord2x2 = DownsampledCoord2x2 * 2 + GetDownsampleJitter2x2(DownsampledCoord2x2);
240       Записывает в bCanLoadFromCache значение all(BorderScreenCoord == ScreenCoord2x2)
244   Объявляет — float BorderDepth = -1.0f;
245   Объявляет — float3 BorderNormal = 0.0f;
246   Если (bCanLoadFromCache)
248     Объявляет — uint2 SharedCoord2x2 = BorderSharedCoord / uint2(1, 2);
249     Записывает в BorderDepth значение LoadDepthFromCache(SharedCoord2x2, uint2(2, 2))
250     Записывает в BorderNormal значение LoadNormalFromCache(SharedCoord2x2, uint2(2, 2))
252   Иначе
252     Если (all(BorderScreenCoord - View.ViewRectMinAndSize.xy < View.ViewRectMinAndSize.zw))
254       Объявляет — FLumenMaterialCoord BorderCoord = (FLumenMaterialCoord)0;
255       Записывает в BorderCoord.SvPosition значение BorderScreenCoord
256       Объявляет — FLumenMaterialData BorderMaterial = ReadMaterialData(BorderCoord, MaxRoughnessToTrace);
258       Записывает в BorderDepth значение BorderMaterial.IsValid() ? BorderMaterial.SceneDepth : -1.0f
259       Записывает в BorderNormal значение BorderMaterial.WorldNormalForPositionBias
262   Вызывает StoreDepthToCache(BorderSharedCoord, DownsampleFactor, BorderDepth)
263   Вызывает StoreNormalToCache(BorderSharedCoord, DownsampleFactor, BorderNormal)
```

<a id="sym-928984"></a>

## IsValidDownsampledCoord

Shaders/Private/StochasticLighting/StochasticLightingTileClassification.usf, строка 267 · function

```
bool IsValidDownsampledCoord(uint2 DownsampledScreenCoord,const uint2 DownsampleFactor)
```

AST · строки 267–277

```
269 Если (all(DownsampleFactor == 2))
271   Возвращает all(DownsampledScreenCoord.xy < DownsampledViewMin2x2 + DownsampledViewSize2x2)
273 Иначе
275   Возвращает all(DownsampledScreenCoord.xy < DownsampledViewMin2x1 + DownsampledViewSize2x1)
```

<a id="sym-928985"></a>

## ComputeUpsampleWeights

Shaders/Private/StochasticLighting/StochasticLightingTileClassification.usf, строка 279 · function

```
float4 ComputeUpsampleWeights(uint2 GroupThreadId,uint2 ScreenCoord,float2 ScreenUV,float2 ScreenPosition,float3 TranslatedWorldPosition,FLumenMaterialData Material,const uint2 DownsampleFactor)
```

AST · строки 279–382

```
281 Объявляет — const uint TileBorder = 1;
282 Объявляет — const bool bDownsample2x1 = all(DownsampleFactor == uint2(2, 1));
284 Объявляет — int2 SampleOffsets[4];
285 Объявляет — int2 SharedCoord00;
286 Объявляет — int2 DownsampledCoord00;
288 Если (bDownsample2x1)
290   Записывает в SampleOffsets[0] значение int2(0, 0)
291   Записывает в SampleOffsets[1] значение int2(ScreenCoord.x % DownsampleFactor.x == 0 ? -1 : 1, 0)
292   Записывает в SampleOffsets[2] значение int2(0, -1)
293   Записывает в SampleOffsets[3] значение int2(0, 1)
295   Записывает в SharedCoord00 значение GroupThreadId / DownsampleFactor + TileBorder
296   Записывает в DownsampledCoord00 значение ScreenCoord / DownsampleFactor
298 Иначе
300   Записывает в SampleOffsets[0] значение int2(0, 0)
301   Записывает в SampleOffsets[1] значение int2(1, 0)
302   Записывает в SampleOffsets[2] значение int2(0, 1)
303   Записывает в SampleOffsets[3] значение int2(1, 1)
305   Записывает в SharedCoord00 значение (GroupThreadId + TileBorder * 2 - 1) / DownsampleFactor
306   Записывает в DownsampledCoord00 значение floor(ScreenUV * View.BufferSizeAndInvSize.xy / DownsampleFactor - 0.5f)
309 Объявляет — float4 CornerDepths;
310 Записывает в CornerDepths.x значение LoadDepthFromCache(SharedCoord00 + SampleOffsets[0], DownsampleFactor)
311 Записывает в CornerDepths.y значение LoadDepthFromCache(SharedCoord00 + SampleOffsets[1], DownsampleFactor)
312 Записывает в CornerDepths.z значение LoadDepthFromCache(SharedCoord00 + SampleOffsets[2], DownsampleFactor)
313 Записывает в CornerDepths.w значение LoadDepthFromCache(SharedCoord00 + SampleOffsets[3], DownsampleFactor)
315 Объявляет — int2 ScreenCoordOffset = ScreenCoord - DownsampledCoord00 * DownsampleFactor;
316 Объявляет — int2 SampleScreenOffset00 = GetDownsampleJitter(DownsampledCoord00 + SampleOffsets[0], DownsampleFactor) + SampleOffsets[0] * 2 - ScreenCoordOffset;
317 Объявляет — int2 SampleScreenOffset10 = GetDownsampleJitter(DownsampledCoord00 + SampleOffsets[1], DownsampleFactor) + SampleOffsets[1] * 2 - ScreenCoordOffset;
318 Объявляет — int2 SampleScreenOffset01 = GetDownsampleJitter(DownsampledCoord00 + SampleOffsets[2], DownsampleFactor) + SampleOffsets[2] * 2 - ScreenCoordOffset;
319 Объявляет — int2 SampleScreenOffset11 = GetDownsampleJitter(DownsampledCoord00 + SampleOffsets[3], DownsampleFactor) + SampleOffsets[3] * 2 - ScreenCoordOffset;
322 Объявляет — float4 UpsampleWeights;
323 Если (bDownsample2x1)
325   Записывает в UpsampleWeights значение select(SampleScreenOffset00.x == 0, float4(1.0, 0.0, 0.0, 0.0), float4(0.25, 0.25, 0.25, 0.25))
327 Иначе
329   Записывает в UpsampleWeights.x значение (2.0f - abs(SampleScreenOffset00.x)) * (2.0f - abs(SampleScreenOffset00.y))
330   Записывает в UpsampleWeights.y значение (2.0f - abs(SampleScreenOffset10.x)) * (2.0f - abs(SampleScreenOffset10.y))
331   Записывает в UpsampleWeights.z значение (2.0f - abs(SampleScreenOffset01.x)) * (2.0f - abs(SampleScreenOffset01.y))
332   Записывает в UpsampleWeights.w значение (2.0f - abs(SampleScreenOffset11.x)) * (2.0f - abs(SampleScreenOffset11.y))
335 Объявляет — float4 DepthWeights = 1.0f;
337 Объявляет — float4 ScenePlane = float4(Material.WorldNormalForPositionBias, dot(TranslatedWorldPosition, Material.WorldNormalForPositionBias));
339 Объявляет — float2 ScreenPosition00 = ScreenPosition + SampleScreenOffset00 * View.BufferSizeAndInvSize.zw / View.ScreenPositionScaleBias.xy;
340 Объявляет — float2 ScreenPosition10 = ScreenPosition + SampleScreenOffset10 * View.BufferSizeAndInvSize.zw / View.ScreenPositionScaleBias.xy;
341 Объявляет — float2 ScreenPosition01 = ScreenPosition + SampleScreenOffset01 * View.BufferSizeAndInvSize.zw / View.ScreenPositionScaleBias.xy;
342 Объявляет — float2 ScreenPosition11 = ScreenPosition + SampleScreenOffset11 * View.BufferSizeAndInvSize.zw / View.ScreenPositionScaleBias.xy;
344 Объявляет — float3 Position00 = mul(float4(GetScreenPositionForProjectionType(ScreenPosition00, CornerDepths.x), CornerDepths.x, 1), View.ScreenToTranslatedWorld).xyz;
345 Объявляет — float3 Position10 = mul(float4(GetScreenPositionForProjectionType(ScreenPosition10, CornerDepths.y), CornerDepths.y, 1), View.ScreenToTranslatedWorld).xyz;
346 Объявляет — float3 Position01 = mul(float4(GetScreenPositionForProjectionType(ScreenPosition01, CornerDepths.z), CornerDepths.z, 1), View.ScreenToTranslatedWorld).xyz;
347 Объявляет — float3 Position11 = mul(float4(GetScreenPositionForProjectionType(ScreenPosition11, CornerDepths.w), CornerDepths.w, 1), View.ScreenToTranslatedWorld).xyz;
349 Объявляет — float4 PlaneDistances;
350 Записывает в PlaneDistances.x значение abs(dot(float4(Position00, -1), ScenePlane))
351 Записывает в PlaneDistances.y значение abs(dot(float4(Position10, -1), ScenePlane))
352 Записывает в PlaneDistances.z значение abs(dot(float4(Position01, -1), ScenePlane))
353 Записывает в PlaneDistances.w значение abs(dot(float4(Position11, -1), ScenePlane))
355 Объявляет — float4 RelativeDepthDifference = PlaneDistances / Material.SceneDepth;
357 Записывает в DepthWeights значение select(CornerDepths > 0.0f, exp2(-5000.0f * (RelativeDepthDifference * RelativeDepthDifference)), 0.0f)
359 Обновляет UpsampleWeights операцией *= с DepthWeights
361 Объявляет — float4 NormalWeights = 1.0f;
363 Объявляет — float3 SampleWorldNormal00 = LoadNormalFromCache(SharedCoord00 + SampleOffsets[0], DownsampleFactor);
364 Объявляет — float3 SampleWorldNormal10 = LoadNormalFromCache(SharedCoord00 + SampleOffsets[1], DownsampleFactor);
365 Объявляет — float3 SampleWorldNormal01 = LoadNormalFromCache(SharedCoord00 + SampleOffsets[2], DownsampleFactor);
366 Объявляет — float3 SampleWorldNormal11 = LoadNormalFromCache(SharedCoord00 + SampleOffsets[3], DownsampleFactor);
368 Записывает в NormalWeights.x значение GetNormalWeight(Material.WorldNormalForPositionBias, SampleWorldNormal00)
369 Записывает в NormalWeights.y значение GetNormalWeight(Material.WorldNormalForPositionBias, SampleWorldNormal10)
370 Записывает в NormalWeights.z значение GetNormalWeight(Material.WorldNormalForPositionBias, SampleWorldNormal01)
371 Записывает в NormalWeights.w значение GetNormalWeight(Material.WorldNormalForPositionBias, SampleWorldNormal11)
373 Обновляет UpsampleWeights операцией *= с NormalWeights
376 Записывает в UpsampleWeights.x значение IsValidDownsampledCoord(DownsampledCoord00 + SampleOffsets[0], DownsampleFactor) ? UpsampleWeights.x : 0.0f
377 Записывает в UpsampleWeights.y значение IsValidDownsampledCoord(DownsampledCoord00 + SampleOffsets[1], DownsampleFactor) ? UpsampleWeights.y : 0.0f
378 Записывает в UpsampleWeights.z значение IsValidDownsampledCoord(DownsampledCoord00 + SampleOffsets[2], DownsampleFactor) ? UpsampleWeights.z : 0.0f
379 Записывает в UpsampleWeights.w значение IsValidDownsampledCoord(DownsampledCoord00 + SampleOffsets[3], DownsampleFactor) ? UpsampleWeights.w : 0.0f
381 Возвращает UpsampleWeights
```

<a id="sym-928986"></a>

## GetTileListBufferOffsets

Shaders/Private/StochasticLighting/StochasticLightingTileClassification.usf, строка 390 · function

```
uint GetTileListBufferOffsets(uint Type)
```

AST · строки 390–393

```
392 Возвращает TileListBufferOffsets[Type].x
```

<a id="sym-928987"></a>

## ConvertFromDeviceZ4

Shaders/Private/StochasticLighting/StochasticLightingTileClassification.usf, строка 396 · function

```
float4 ConvertFromDeviceZ4(float4 DeviceZ4)
```

AST · строки 396–404

```
398 Объявляет — float4 V;
399 Записывает в V.x значение ConvertFromDeviceZ(DeviceZ4.x)
400 Записывает в V.y значение ConvertFromDeviceZ(DeviceZ4.y)
401 Записывает в V.z значение ConvertFromDeviceZ(DeviceZ4.z)
402 Записывает в V.w значение ConvertFromDeviceZ(DeviceZ4.w)
403 Возвращает V
```

<a id="sym-928988"></a>

## FHistoryTaps4::Init

Shaders/Private/StochasticLighting/StochasticLightingTileClassification.usf, строка 413 · function

```
void FHistoryTaps4::Init()
```

Выполняет присваивание Quad из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 413–416

```
415 Записывает в Quad значение true
```

<a id="sym-928989"></a>

## FHistoryTaps4::SetBilinear

Shaders/Private/StochasticLighting/StochasticLightingTileClassification.usf, строка 418 · function

```
void FHistoryTaps4::SetBilinear(bool4 bValid)
```

Выполняет присваивание Quad из bValid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 418–421

```
420 Записывает в Quad значение bValid
```

<a id="sym-928990"></a>

## FHistoryTaps4::TestBilinear

Shaders/Private/StochasticLighting/StochasticLightingTileClassification.usf, строка 423 · function

```
void FHistoryTaps4::TestBilinear(bool4 bValid)
```

AST · строки 423–426

```
425 Записывает в Quad значение and(Quad, bValid)
```

<a id="sym-928991"></a>

## FHistoryTaps4::GetBilinear

Shaders/Private/StochasticLighting/StochasticLightingTileClassification.usf, строка 428 · function

```
bool4 FHistoryTaps4::GetBilinear()
```

AST · строки 428–431

```
430 Возвращает Quad
```

<a id="sym-928992"></a>

## FHistoryTaps12::Init

Shaders/Private/StochasticLighting/StochasticLightingTileClassification.usf, строка 449 · function

```
void FHistoryTaps12::Init()
```

AST · строки 449–455

```
451 Записывает в Quad0 значение true
452 Записывает в Quad1 значение true
453 Записывает в Quad2 значение true
454 Записывает в Quad3 значение true
```

<a id="sym-928993"></a>

## FHistoryTaps12::SetBicubic

Shaders/Private/StochasticLighting/StochasticLightingTileClassification.usf, строка 457 · function

```
void FHistoryTaps12::SetBicubic(bool3 bValid0,bool3 bValid1,bool3 bValid2,bool3 bValid3)
```

AST · строки 457–463

```
459 Записывает в Quad0 значение bValid0
460 Записывает в Quad1 значение bValid1
461 Записывает в Quad2 значение bValid2
462 Записывает в Quad3 значение bValid3
```

<a id="sym-928994"></a>

## FHistoryTaps12::TestBicubic

Shaders/Private/StochasticLighting/StochasticLightingTileClassification.usf, строка 465 · function

```
void FHistoryTaps12::TestBicubic(bool3 bValid0,bool3 bValid1,bool3 bValid2,bool3 bValid3)
```

AST · строки 465–471

```
467 Записывает в Quad0 значение and(Quad0, bValid0)
468 Записывает в Quad1 значение and(Quad1, bValid1)
469 Записывает в Quad2 значение and(Quad2, bValid2)
470 Записывает в Quad3 значение and(Quad3, bValid3)
```

<a id="sym-928995"></a>

## FHistoryTaps12::SetBilinear

Shaders/Private/StochasticLighting/StochasticLightingTileClassification.usf, строка 473 · function

```
void FHistoryTaps12::SetBilinear(bool4 bValid)
```

AST · строки 473–479

```
475 Записывает в Quad0.z значение bValid.x
476 Записывает в Quad1.y значение bValid.y
477 Записывает в Quad2.y значение bValid.z
478 Записывает в Quad3.x значение bValid.w
```

<a id="sym-928996"></a>

## FHistoryTaps12::TestBilinear

Shaders/Private/StochasticLighting/StochasticLightingTileClassification.usf, строка 481 · function

```
void FHistoryTaps12::TestBilinear(bool4 bValid)
```

AST · строки 481–487

```
483 Записывает в Quad0.z значение and(Quad0.z, bValid.x)
484 Записывает в Quad1.y значение and(Quad1.y, bValid.y)
485 Записывает в Quad2.y значение and(Quad2.y, bValid.z)
486 Записывает в Quad3.x значение and(Quad3.x, bValid.w)
```

<a id="sym-928997"></a>

## FHistoryTaps12::GetBilinear

Shaders/Private/StochasticLighting/StochasticLightingTileClassification.usf, строка 489 · function

```
bool4 FHistoryTaps12::GetBilinear()
```

Возвращает результат bool4 с аргументами Quad0.z, Quad1.y, Quad2.y, Quad3.x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 489–492

```
491 Возвращает bool4(Quad0.z, Quad1.y, Quad2.y, Quad3.x)
```

<a id="sym-928998"></a>

## FHistoryTaps12::IsBicubicValid

Shaders/Private/StochasticLighting/StochasticLightingTileClassification.usf, строка 494 · function

```
bool FHistoryTaps12::IsBicubicValid()
```

AST · строки 494–497

```
496 Возвращает all(and(and(and(Quad0, Quad1), Quad2), Quad3))
```

<a id="sym-928999"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/StochasticLighting/StochasticLightingTileClassification.usf, строка 518 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-929000"></a>

## WriteSharedTileBitmask

Shaders/Private/StochasticLighting/StochasticLightingTileClassification.usf, строка 596 · prototype

```
WriteSharedTileBitmask(LinearThreadIndex,TileBitmask,TILE_BITMASK_INDEX_LUMEN)
```

[Одноимённые определения макроса](macros.md#macro-2043)

Комментарий исходника

```
Pack into shared tile bitmask for 8x8 reduction
```

