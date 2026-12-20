# Записи 930001–931000

[По модулям](README.md) · [Предыдущий том](symbols-0930.md) · [Следующий том](symbols-0932.md)

<a id="sym-930001"></a>

## FilmToneMap

Shaders/Private/TonemapCommon.ush, строка 110 · function

```
half3 FilmToneMap(half3 LinearColor)
```

AST · строки 110–225

```
112 Объявляет — const float3x3 sRGB_2_AP0 = mul( XYZ_2_AP0_MAT, mul( D65_2_D60_CAT, sRGB_2_XYZ_MAT ) );
113 Объявляет — const float3x3 sRGB_2_AP1 = mul( XYZ_2_AP1_MAT, mul( D65_2_D60_CAT, sRGB_2_XYZ_MAT ) );
115 Объявляет — const float3x3 AP0_2_sRGB = mul( XYZ_2_sRGB_MAT, mul( D60_2_D65_CAT, AP0_2_XYZ_MAT ) );
116 Объявляет — const float3x3 AP1_2_sRGB = mul( XYZ_2_sRGB_MAT, mul( D60_2_D65_CAT, AP1_2_XYZ_MAT ) );
118 Объявляет — const float3x3 AP0_2_AP1 = mul( XYZ_2_AP1_MAT, AP0_2_XYZ_MAT );
119 Объявляет — const float3x3 AP1_2_AP0 = mul( XYZ_2_AP0_MAT, AP1_2_XYZ_MAT );
121 Объявляет — float3 ColorAP1 = LinearColor;
124 Ветка препроцессора — #if 0
126   Объявляет — float3 oces = Inverse_ODT_sRGB_D65( LinearColor );
127   Объявляет — float3 aces = Inverse_RRT( oces );
128   Записывает в ColorAP1 значение mul( AP0_2_AP1, aces )
132 Ветка препроцессора — #if 0
133   Объявляет — float3 ColorSRGB = mul( AP1_2_sRGB, ColorAP1 );
134   Записывает в ColorSRGB значение max( 0, ColorSRGB )
135   Записывает в ColorAP1 значение mul( sRGB_2_AP1, ColorSRGB )
138 Объявляет — float3 ColorAP0 = mul( AP1_2_AP0, ColorAP1 );
140 Ветка препроцессора — #if 0
142   Объявляет — float3 aces = ColorAP0;
143   Объявляет — float3 oces = RRT( aces );
144   Записывает в LinearColor значение ODT_sRGB_D65( oces )
146   Возвращает mul( sRGB_2_AP1, LinearColor )
149 Ветка препроцессора — #if 1
151   Объявляет — const float RRT_GLOW_GAIN = 0.05;
152   Объявляет — const float RRT_GLOW_MID = 0.08;
154   Объявляет — float saturation = rgb_2_saturation( ColorAP0 );
155   Объявляет — float ycIn = rgb_2_yc( ColorAP0 );
156   Объявляет — float s = sigmoid_shaper( (saturation - 0.4) / 0.2);
157   Объявляет — float addedGlow = 1 + glow_fwd( ycIn, RRT_GLOW_GAIN * s, RRT_GLOW_MID);
158   Обновляет ColorAP0 операцией *= с addedGlow
161 Ветка препроцессора — #if 1
163   Объявляет — const float RRT_RED_SCALE = 0.82;
164   Объявляет — const float RRT_RED_PIVOT = 0.03;
165   Объявляет — const float RRT_RED_HUE = 0;
166   Объявляет — const float RRT_RED_WIDTH = 135;
167   Объявляет — float hue = rgb_2_hue( ColorAP0 );
168   Объявляет — float centeredHue = center_hue( hue, RRT_RED_HUE );
169   Объявляет — float hueWeight = Square( smoothstep( 0, 1, 1 - abs( 2 * centeredHue / RRT_RED_WIDTH ) ) );
171   Обновляет ColorAP0.r операцией += с hueWeight * saturation * (RRT_RED_PIVOT - ColorAP0.r) * (1. - RRT_RED_SCALE)
175 Объявляет — float3 WorkingColor = mul( AP0_2_AP1_MAT, ColorAP0 );
177 Записывает в WorkingColor значение max( 0, WorkingColor )
180 Записывает в WorkingColor значение lerp( dot( WorkingColor, AP1_RGB2Y ), WorkingColor, 0.96 )
182 Объявляет — const half ToeScale = 1 + FilmBlackClip - FilmToe;
183 Объявляет — const half ShoulderScale = 1 + FilmWhiteClip - FilmShoulder;
185 Объявляет — const float InMatch = 0.18;
186 Объявляет — const float OutMatch = 0.18;
188 Объявляет — float ToeMatch;
189 Если ( FilmToe > 0.8 )
192   Записывает в ToeMatch значение ( 1 - FilmToe - OutMatch ) / FilmSlope + log10( InMatch )
194 Иначе
199   Объявляет — const float bt = ( OutMatch + FilmBlackClip ) / ToeScale - 1;
200   Записывает в ToeMatch значение log10( InMatch ) - 0.5 * log( (1+bt)/(1-bt) ) * (ToeScale / FilmSlope)
203 Объявляет — float StraightMatch = ( 1 - FilmToe ) / FilmSlope - ToeMatch;
204 Объявляет — float ShoulderMatch = FilmShoulder / FilmSlope - StraightMatch;
206 Объявляет — half3 LogColor = log10( WorkingColor );
207 Объявляет — half3 StraightColor = FilmSlope * ( LogColor + StraightMatch );
209 Объявляет — half3 ToeColor = ( -FilmBlackClip ) + (2 * ToeScale) / ( 1 + exp( (-2 * FilmSlope / ToeScale) * ( LogColor - ToeMatch ) ) );
210 Объявляет — half3 ShoulderColor = ( 1 + FilmWhiteClip ) - (2 * ShoulderScale) / ( 1 + exp( ( 2 * FilmSlope / ShoulderScale) * ( LogColor - ShoulderMatch ) ) );
212 Записывает в ToeColor значение select(LogColor < ToeMatch, ToeColor, StraightColor)
213 Записывает в ShoulderColor значение select(LogColor > ShoulderMatch, ShoulderColor, StraightColor)
215 Объявляет — half3 t = saturate( ( LogColor - ToeMatch ) / ( ShoulderMatch - ToeMatch ) );
216 Записывает в t значение ShoulderMatch < ToeMatch ? 1 - t : t
217 Записывает в t значение (3-2*t)*t*t
218 Объявляет — half3 ToneColor = lerp( ToeColor, ShoulderColor, t );
221 Записывает в ToneColor значение lerp( dot( float3(ToneColor), AP1_RGB2Y ), ToneColor, 0.93 )
224 Возвращает max( 0, ToneColor )
```

<a id="sym-930002"></a>

## FilmToneMapInverse

Shaders/Private/TonemapCommon.ush, строка 227 · function

```
half3 FilmToneMapInverse(half3 ToneColor)
```

AST · строки 227–257

```
229 Объявляет — const float3x3 sRGB_2_AP1 = mul( XYZ_2_AP1_MAT, mul( D65_2_D60_CAT, sRGB_2_XYZ_MAT ) );
230 Объявляет — const float3x3 AP1_2_sRGB = mul( XYZ_2_sRGB_MAT, mul( D60_2_D65_CAT, AP1_2_XYZ_MAT ) );
233 Объявляет — half3 WorkingColor = mul( sRGB_2_AP1, saturate( ToneColor ) );
235 Записывает в WorkingColor значение max( 0, WorkingColor )
238 Записывает в WorkingColor значение lerp( dot( WorkingColor, AP1_RGB2Y ), WorkingColor, 1.0 / 0.93 )
240 Объявляет — half3 ToeColor = 0.374816 * pow( 0.9 / min( WorkingColor, 0.8 ) - 1, -0.588729 );
241 Объявляет — half3 ShoulderColor = 0.227986 * pow( 1.56 / ( 1.04 - WorkingColor ) - 1, 1.02046 );
243 Объявляет — half3 t = saturate( ( WorkingColor - 0.35 ) / ( 0.45 - 0.35 ) );
244 Записывает в t значение (3-2*t)*t*t
245 Объявляет — half3 LinearColor = lerp( ToeColor, ShoulderColor, t );
248 Записывает в LinearColor значение lerp( dot( LinearColor, AP1_RGB2Y ), LinearColor, 1.0 / 0.96 )
250 Ветка препроцессора — #if WORKING_COLOR_SPACE_IS_SRGB
251   Записывает в LinearColor значение mul( AP1_2_sRGB, LinearColor )
252   Ветка препроцессора — #else
253     Записывает в LinearColor значение mul( XYZ_TO_RGB_WORKING_COLOR_SPACE_MAT, mul( AP1_2_XYZ_MAT, LinearColor ) )
256 Возвращает max( 0, LinearColor )
```

<a id="sym-930003"></a>

## GetWhiteStandard

Shaders/Private/TonemapCommon.ush, строка 259 · function

```
WhiteStandard GetWhiteStandard(uint OutputGamut)
```

AST · строки 259–271

```
261 Если (OutputGamut == TONEMAPPER_GAMUT_DCIP3_D65)
262   Возвращает WhiteStandard_D65
263 Иначе
263   Если (OutputGamut == TONEMAPPER_GAMUT_Rec2020_D65)
264     Возвращает WhiteStandard_D65
265   Иначе
265     Если (OutputGamut == TONEMAPPER_GAMUT_ACES_D60)
266       Возвращает WhiteStandard_D60
267     Иначе
267       Если (OutputGamut == TONEMAPPER_GAMUT_ACEScg_D60)
268         Возвращает WhiteStandard_D60
269       Иначе
270         Возвращает WhiteStandard_D65
```

<a id="sym-930004"></a>

## XYZtoRGBMatrix

Shaders/Private/TonemapCommon.ush, строка 273 · function

```
float3x3 XYZtoRGBMatrix(uint OutputGamut)
```

AST · строки 273–285

```
275 Если (OutputGamut == TONEMAPPER_GAMUT_DCIP3_D65)
276   Возвращает XYZ_2_P3D65_MAT
277 Иначе
277   Если (OutputGamut == TONEMAPPER_GAMUT_Rec2020_D65)
278     Возвращает XYZ_2_Rec2020_MAT
279   Иначе
279     Если (OutputGamut == TONEMAPPER_GAMUT_ACES_D60)
280       Возвращает XYZ_2_AP0_MAT
281     Иначе
281       Если (OutputGamut == TONEMAPPER_GAMUT_ACEScg_D60)
282         Возвращает XYZ_2_AP1_MAT
283       Иначе
284         Возвращает XYZ_2_sRGB_MAT
```

<a id="sym-930005"></a>

## RGBtoXYZMatrix

Shaders/Private/TonemapCommon.ush, строка 287 · function

```
float3x3 RGBtoXYZMatrix(uint OutputGamut)
```

AST · строки 287–299

```
289 Если (OutputGamut == TONEMAPPER_GAMUT_DCIP3_D65)
290   Возвращает P3D65_2_XYZ_MAT
291 Иначе
291   Если (OutputGamut == TONEMAPPER_GAMUT_Rec2020_D65)
292     Возвращает Rec2020_2_XYZ_MAT
293   Иначе
293     Если (OutputGamut == TONEMAPPER_GAMUT_ACES_D60)
294       Возвращает AP0_2_XYZ_MAT
295     Иначе
295       Если (OutputGamut == TONEMAPPER_GAMUT_ACEScg_D60)
296         Возвращает AP1_2_XYZ_MAT
297       Иначе
298         Возвращает sRGB_2_XYZ_MAT
```

<a id="sym-930006"></a>

## GetColorSpace

Shaders/Private/TonemapCommon.ush, строка 301 · function

```
FColorSpace GetColorSpace(uint OutputGamut)
```

AST · строки 301–308

```
303 Объявляет — FColorSpace OutColorSpace;
304 Записывает в OutColorSpace.White значение GetWhiteStandard(OutputGamut)
305 Записывает в OutColorSpace.XYZtoRGB значение XYZtoRGBMatrix(OutputGamut)
306 Записывает в OutColorSpace.RGBtoXYZ значение RGBtoXYZMatrix(OutputGamut)
307 Возвращает OutColorSpace
```

<a id="sym-930007"></a>

## ACESOutputTransform

Shaders/Private/TonemapCommon.ush, строка 326 · function

```
float3 ACESOutputTransform(float3 SceneReferredLinearColor,const float3x3 WCS_2_AP0,float PeakLuminance,Texture2D<float> ReachTable,Texture2D<float> GamutTable,Texture2D<float> GammaTable,bool bScaleWhite,float3x3 LIMIT_RGB_TO_XYZ,float3x3 LIMIT_XYZ_TO_RGB,FColorSpace EncodingColorSpace)
```

AST · строки 326–364

```
339 Объявляет — float3 Aces = mul( WCS_2_AP0, SceneReferredLinearColor );
341 Объявляет — ODTParams PARAMS = init_ODTParams( PeakLuminance, LIMIT_RGB_TO_XYZ, LIMIT_XYZ_TO_RGB, EncodingColorSpace.RGBtoXYZ, EncodingColorSpace.XYZtoRGB, ReachTable, GamutTable, GammaTable );
352 Объявляет — float3 ColorXYZ = outputTransform_fwd(Aces, PARAMS);
355 Записывает в ColorXYZ значение clamp_zero_to_peakLuminance(ColorXYZ, PARAMS)
357 Если (bScaleWhite)
359   Записывает в ColorXYZ значение apply_white_scale(ColorXYZ, PARAMS, false)
363 Возвращает mul(EncodingColorSpace.XYZtoRGB, ColorXYZ) * referenceLuminance
```

<a id="sym-930008"></a>

## ACESInvOutputTransform

Shaders/Private/TonemapCommon.ush, строка 366 · function

```
float3 ACESInvOutputTransform(float3 EncodingNits,const float3x3 AP0_2_WCS,float PeakLuminance,Texture2D<float> ReachTable,Texture2D<float> GamutTable,Texture2D<float> GammaTable,const bool bScaleWhite,float3x3 LIMIT_RGB_TO_XYZ,float3x3 LIMIT_XYZ_TO_RGB,FColorSpace EncodingColorSpace)
```

AST · строки 366–403

```
379 Объявляет — float3 ColorXYZ = mul(EncodingColorSpace.RGBtoXYZ, EncodingNits / referenceLuminance);
381 Объявляет — ODTParams PARAMS = init_ODTParams( PeakLuminance, LIMIT_RGB_TO_XYZ, LIMIT_XYZ_TO_RGB, EncodingColorSpace.RGBtoXYZ, EncodingColorSpace.XYZtoRGB, ReachTable, GamutTable, GammaTable );
392 Если (bScaleWhite)
394   Записывает в ColorXYZ значение apply_white_scale(ColorXYZ, PARAMS, true)
398 Записывает в ColorXYZ значение clamp_zero_to_peakLuminance(ColorXYZ, PARAMS)
400 Объявляет — float3 Aces = outputTransform_inv(ColorXYZ, PARAMS);
402 Возвращает mul(AP0_2_WCS, Aces)
```

<a id="sym-930009"></a>

## ComputeACESTonemapParams

Shaders/Private/TonemapCommon.ush, строка 413 · function

```
FACESTonemapParams ComputeACESTonemapParams(float4 InACESMinMaxData,float4 InACESMidData,float4 InACESCoefsLow_0,float4 InACESCoefsHigh_0,float InACESCoefsLow_4,float InACESCoefsHigh_4,float SceneColorMultiplier,float GamutCompression)
```

AST · строки 413–447

```
415 Объявляет — FACESTonemapParams OutACESTonemapParams;
416 Записывает в OutACESTonemapParams.AcesParams.Min.x значение InACESMinMaxData.x
417 Записывает в OutACESTonemapParams.AcesParams.Min.y значение InACESMinMaxData.y
418 Записывает в OutACESTonemapParams.AcesParams.Min.slope значение 0
420 Записывает в OutACESTonemapParams.AcesParams.Mid.x значение InACESMidData.x
421 Записывает в OutACESTonemapParams.AcesParams.Mid.y значение InACESMidData.y
422 Записывает в OutACESTonemapParams.AcesParams.Mid.slope значение InACESMidData.z
424 Записывает в OutACESTonemapParams.AcesParams.Max.x значение InACESMinMaxData.z
425 Записывает в OutACESTonemapParams.AcesParams.Max.y значение InACESMinMaxData.w
426 Записывает в OutACESTonemapParams.AcesParams.Max.slope значение 0
428 Записывает в OutACESTonemapParams.AcesParams.coefsLow[0] значение InACESCoefsLow_0.x
429 Записывает в OutACESTonemapParams.AcesParams.coefsLow[1] значение InACESCoefsLow_0.y
430 Записывает в OutACESTonemapParams.AcesParams.coefsLow[2] значение InACESCoefsLow_0.z
431 Записывает в OutACESTonemapParams.AcesParams.coefsLow[3] значение InACESCoefsLow_0.w
432 Записывает в OutACESTonemapParams.AcesParams.coefsLow[4] значение InACESCoefsLow_4
433 Записывает в OutACESTonemapParams.AcesParams.coefsLow[5] значение InACESCoefsLow_4
435 Записывает в OutACESTonemapParams.AcesParams.coefsHigh[0] значение InACESCoefsHigh_0.x
436 Записывает в OutACESTonemapParams.AcesParams.coefsHigh[1] значение InACESCoefsHigh_0.y
437 Записывает в OutACESTonemapParams.AcesParams.coefsHigh[2] значение InACESCoefsHigh_0.z
438 Записывает в OutACESTonemapParams.AcesParams.coefsHigh[3] значение InACESCoefsHigh_0.w
439 Записывает в OutACESTonemapParams.AcesParams.coefsHigh[4] значение InACESCoefsHigh_4
440 Записывает в OutACESTonemapParams.AcesParams.coefsHigh[5] значение InACESCoefsHigh_4
442 Записывает в OutACESTonemapParams.SceneColorMultiplier значение SceneColorMultiplier
443 Записывает в OutACESTonemapParams.GamutCompression значение GamutCompression
445 Возвращает OutACESTonemapParams
```

<a id="sym-930010"></a>

## ACESOutputTransform

Shaders/Private/TonemapCommon.ush, строка 454 · function

```
float3 ACESOutputTransform(float3 SceneReferredLinearColor,const float3x3 WCS_2_AP0,FACESTonemapParams InACESTonemapParams)
```

AST · строки 454–466

```
456 Объявляет — float3 aces = mul( WCS_2_AP0, SceneReferredLinearColor * InACESTonemapParams.SceneColorMultiplier);
457 Объявляет — float3 AcesCompressed = compressColor(aces);
458 Записывает в aces значение lerp(aces, AcesCompressed, InACESTonemapParams.GamutCompression)
460 Объявляет — const FColorSpace UE_ACES_AP1_DISPLAY_PRI = GetColorSpace(TONEMAPPER_GAMUT_ACEScg_D60);
461 Объявляет — const FColorSpace UE_ACES_AP1_LIMITING_PRI = GetColorSpace(TONEMAPPER_GAMUT_ACEScg_D60);
462 Объявляет — float3 OutputReferredLinearAP1Color = outputTransform(aces, InACESTonemapParams.AcesParams, UE_ACES_AP1_DISPLAY_PRI, UE_ACES_AP1_LIMITING_PRI, UE_ACES_EOTF, UE_ACES_SURROUND, UE_ACES_STRETCH_BLACK, UE_ACES_D60_SIM, UE_ACES_LEGAL_RANGE);
465 Возвращает OutputReferredLinearAP1Color
```

<a id="sym-930011"></a>

## ACESOutputTransform

Shaders/Private/TonemapCommon.ush, строка 468 · function

```
float3 ACESOutputTransform(float3 SceneReferredLinearsRGBColor,FACESTonemapParams InACESTonemapParams)
```

AST · строки 468–473

```
470 Объявляет — const float3x3 sRGB_2_AP0 = mul( XYZ_2_AP0_MAT, mul( D65_2_D60_CAT, sRGB_2_XYZ_MAT ) );
472 Возвращает ACESOutputTransform( SceneReferredLinearsRGBColor, sRGB_2_AP0, InACESTonemapParams)
```

<a id="sym-930012"></a>

## OutputGamutMappingMatrix

Shaders/Private/TonemapCommon.ush, строка 481 · function

```
float3x3 OutputGamutMappingMatrix(uint OutputGamut)
```

AST · строки 481–506

```
484 Объявляет — const float3x3 AP1_2_sRGB = mul( XYZ_2_sRGB_MAT, mul( D60_2_D65_CAT, AP1_2_XYZ_MAT ) );
485 Объявляет — const float3x3 AP1_2_DCI_D65 = mul( XYZ_2_P3D65_MAT, mul( D60_2_D65_CAT, AP1_2_XYZ_MAT ) );
486 Объявляет — const float3x3 AP1_2_Rec2020 = mul( XYZ_2_Rec2020_MAT, mul( D60_2_D65_CAT, AP1_2_XYZ_MAT ) );
495 Объявляет — float3x3 GamutMappingMatrix = AP1_2_sRGB;
496 Если ( OutputGamut == TONEMAPPER_GAMUT_DCIP3_D65)
497   Записывает в GamutMappingMatrix значение AP1_2_DCI_D65
498 Иначе
498   Если ( OutputGamut == TONEMAPPER_GAMUT_Rec2020_D65)
499     Записывает в GamutMappingMatrix значение AP1_2_Rec2020
500   Иначе
500     Если ( OutputGamut == TONEMAPPER_GAMUT_ACES_D60)
501       Записывает в GamutMappingMatrix значение AP1_2_AP0_MAT
502     Иначе
502       Если ( OutputGamut == TONEMAPPER_GAMUT_ACEScg_D60)
503         Записывает в GamutMappingMatrix значение GamutMappingIdentityMatrix
505 Возвращает GamutMappingMatrix
```

<a id="sym-930013"></a>

## OutputInverseGamutMappingMatrix

Shaders/Private/TonemapCommon.ush, строка 508 · function

```
float3x3 OutputInverseGamutMappingMatrix(uint OutputGamut)
```

AST · строки 508–531

```
511 Объявляет — const float3x3 sRGB_2_AP1 = mul( XYZ_2_AP1_MAT, mul( D65_2_D60_CAT, sRGB_2_XYZ_MAT ) );
512 Объявляет — const float3x3 DCI_D65_2_AP1 = mul( XYZ_2_AP1_MAT, mul( D65_2_D60_CAT, P3D65_2_XYZ_MAT ) );
513 Объявляет — const float3x3 Rec2020_2_AP1 = mul( XYZ_2_AP1_MAT, mul( D65_2_D60_CAT, Rec2020_2_XYZ_MAT ) );
520 Объявляет — float3x3 GamutMappingMatrix = sRGB_2_AP1;
521 Если ( OutputGamut == TONEMAPPER_GAMUT_DCIP3_D65)
522   Записывает в GamutMappingMatrix значение DCI_D65_2_AP1
523 Иначе
523   Если ( OutputGamut == TONEMAPPER_GAMUT_Rec2020_D65)
524     Записывает в GamutMappingMatrix значение Rec2020_2_AP1
525   Иначе
525     Если ( OutputGamut == TONEMAPPER_GAMUT_ACES_D60)
526       Записывает в GamutMappingMatrix значение AP0_2_AP1_MAT
527     Иначе
527       Если (OutputGamut == TONEMAPPER_GAMUT_ACEScg_D60)
528         Записывает в GamutMappingMatrix значение GamutMappingIdentityMatrix
530 Возвращает GamutMappingMatrix
```

<a id="sym-930014"></a>

## PlanckianLocusChromaticity

Shaders/Private/TonemapCommon.ush, строка 535 · function

```
float2 PlanckianLocusChromaticity(float Temp)
```

AST · строки 535–544

```
537 Объявляет — float u = ( 0.860117757f + 1.54118254e-4f * Temp + 1.28641212e-7f * Temp*Temp ) / ( 1.0f + 8.42420235e-4f * Temp + 7.08145163e-7f * Temp*Temp );
538 Объявляет — float v = ( 0.317398726f + 4.22806245e-5f * Temp + 4.20481691e-8f * Temp*Temp ) / ( 1.0f - 2.89741816e-5f * Temp + 1.61456053e-7f * Temp*Temp );
540 Объявляет — float x = 3*u / ( 2*u - 8*v + 4 );
541 Объявляет — float y = 2*v / ( 2*u - 8*v + 4 );
543 Возвращает float2(x,y)
```

<a id="sym-930015"></a>

## D_IlluminantChromaticity

Shaders/Private/TonemapCommon.ush, строка 549 · function

```
float2 D_IlluminantChromaticity(float Temp)
```

AST · строки 549–562

```
553 Обновляет Temp операцией *= с 1.4388 / 1.438
554 Объявляет — float OneOverTemp = 1.0/Temp;
555 Объявляет — float x = Temp <= 7000 ? 0.244063 + ( 0.09911e3 + ( 2.9678e6 - 4.6070e9 * OneOverTemp ) * OneOverTemp) * OneOverTemp: 0.237040 + ( 0.24748e3 + ( 1.9018e6 - 2.0064e9 * OneOverTemp ) * OneOverTemp ) * OneOverTemp;
559 Объявляет — float y = -3 * x*x + 2.87 * x - 0.275;
561 Возвращает float2(x,y)
```

<a id="sym-930016"></a>

## CorrelatedColorTemperature

Shaders/Private/TonemapCommon.ush, строка 566 · function

```
float CorrelatedColorTemperature(float x,float y)
```

AST · строки 566–570

```
568 Объявляет — float n = (x - 0.3320) / (y - 0.1858);
569 Возвращает -449 * n*n*n + 3525 * n*n - 6823.3 * n + 5520.33
```

<a id="sym-930017"></a>

## PlanckianIsothermal

Shaders/Private/TonemapCommon.ush, строка 572 · function

```
float2 PlanckianIsothermal(float Temp,float Tint)
```

AST · строки 572–590

```
574 Объявляет — float u = ( 0.860117757f + 1.54118254e-4f * Temp + 1.28641212e-7f * Temp*Temp ) / ( 1.0f + 8.42420235e-4f * Temp + 7.08145163e-7f * Temp*Temp );
575 Объявляет — float v = ( 0.317398726f + 4.22806245e-5f * Temp + 4.20481691e-8f * Temp*Temp ) / ( 1.0f - 2.89741816e-5f * Temp + 1.61456053e-7f * Temp*Temp );
577 Объявляет — float ud = ( -1.13758118e9f - 1.91615621e6f * Temp - 1.53177f * Temp*Temp ) / Square( 1.41213984e6f + 1189.62f * Temp + Temp*Temp );
578 Объявляет — float vd = ( 1.97471536e9f - 705674.0f * Temp - 308.607f * Temp*Temp ) / Square( 6.19363586e6f - 179.456f * Temp + Temp*Temp );
580 Объявляет — float2 uvd = normalize(float2(ud, vd));
583 Обновляет u операцией += с uvd.y * Tint * 0.05
584 Обновляет v операцией += с -uvd.x * Tint * 0.05
586 Объявляет — float x = 3*u / ( 2*u - 8*v + 4 );
587 Объявляет — float y = 2*v / ( 2*u - 8*v + 4 );
589 Возвращает float2(x,y)
```

<a id="sym-930018"></a>

## WhiteBalance

Shaders/Private/TonemapCommon.ush, строка 592 · function

```
float3 WhiteBalance(float3 LinearColor,float WhiteTemp,float WhiteTint,bool bIsTemperatureWhiteBalance,const float3x3 WCS_2_XYZ,const float3x3 XYZ_2_WCS)
```

AST · строки 592–617

```
594 Объявляет — float2 SrcWhiteDaylight = D_IlluminantChromaticity(WhiteTemp);
595 Объявляет — float2 SrcWhitePlankian = PlanckianLocusChromaticity(WhiteTemp);
597 Объявляет — float2 SrcWhite = WhiteTemp < 4000 ? SrcWhitePlankian : SrcWhiteDaylight;
598 Объявляет — float2 D65White = float2(0.31270, 0.32900);
602 Объявляет — float2 Isothermal = PlanckianIsothermal(WhiteTemp, WhiteTint) - SrcWhitePlankian;
603 Обновляет SrcWhite операцией += с Isothermal
606 Если (!bIsTemperatureWhiteBalance)
608   Объявляет — float2 Temp = SrcWhite;
609   Записывает в SrcWhite значение D65White
610   Записывает в D65White значение Temp
613 Объявляет — float3x3 WhiteBalanceMat = ChromaticAdaptation(SrcWhite, D65White);
614 Записывает в WhiteBalanceMat значение mul( XYZ_2_WCS, mul( WhiteBalanceMat, WCS_2_XYZ ) )
616 Возвращает mul(WhiteBalanceMat, LinearColor)
```

<a id="sym-930019"></a>

## HableToneMapCurve

Shaders/Private/TonemapCommon.ush, строка 619 · function

```
float3 HableToneMapCurve(float3 X)
```

AST · строки 619–629

```
621 Объявляет — const float A = 0.15f;
622 Объявляет — const float B = 0.50f;
623 Объявляет — const float C = 0.10f;
624 Объявляет — const float D = 0.20f;
625 Объявляет — const float E = 0.02f;
626 Объявляет — const float F = 0.30f;
628 Возвращает ((X*(A*X+C*B)+D*E)/(X*(A*X+B)+D*F))-E/F
```

<a id="sym-930020"></a>

## HableToneMap

Shaders/Private/TonemapCommon.ush, строка 631 · function

```
float3 HableToneMap(float3 LinearColor)
```

AST · строки 631–640

```
633 Записывает в LinearColor значение max(0, LinearColor)
635 Объявляет — const float3 W = 11.2f;
636 Объявляет — const float3 WhiteScale = 1.0f / HableToneMapCurve(W);
637 Объявляет — const float ExposureBias = 2.0f;
639 Возвращает HableToneMapCurve(LinearColor * ExposureBias) * WhiteScale
```

<a id="sym-930021"></a>

## SimpleReinhardToneMap

Shaders/Private/TonemapCommon.ush, строка 642 · function

```
float3 SimpleReinhardToneMap(float3 LinearColor)
```

AST · строки 642–645

```
644 Возвращает LinearColor / (1.0f + LinearColor)
```

<a id="sym-930022"></a>

## IntensityToIntensityBin

Shaders/Private/Tools/ColorGradingHistogram.usf, строка 13 · function

```
int IntensityToIntensityBin(float NormalizedIntensity)
```

AST · строки 13–17

```
15 Объявляет — int Bin = round(NormalizedIntensity * (PER_CHANNEL_RESOLUTION - 1));
16 Возвращает Bin
```

<a id="sym-930023"></a>

## ClearLDS

Shaders/Private/Tools/ColorGradingHistogram.usf, строка 32 · function

```
void ClearLDS(uint GroupThreadIndex)
```

AST · строки 32–42

```
34 Цикл — for (uint Index = GroupThreadIndex; Index < PER_CHANNEL_RESOLUTION; Index += THREADGROUP_THREADCOUNT)
36   Записывает в LDS[Index] значение 0
38 Цикл — for (uint Index = GroupThreadIndex; Index < NUM_CHANNELS; Index += THREADGROUP_THREADCOUNT)
40   Записывает в LDS_Max[Index] значение 0
```

<a id="sym-930024"></a>

## FlushAndClearLDS

Shaders/Private/Tools/ColorGradingHistogram.usf, строка 44 · function

```
void FlushAndClearLDS(uint Channel,uint GroupThreadIndex)
```

AST · строки 44–60

```
46 Цикл — for (uint Bin = GroupThreadIndex; Bin < PER_CHANNEL_RESOLUTION; Bin += THREADGROUP_THREADCOUNT)
48   Объявляет — uint Value = LDS[Bin];
50   Если (Value > 0)
52     Записывает в LDS[Bin] значение 0
54     Объявляет — uint PrevValue;
55     Вызывает InterlockedAdd(OutputHistogramTexture[int2(Bin, Channel)], Value, PrevValue)
56     Объявляет — uint CurValue = PrevValue + Value;
57     Вызывает InterlockedMax(LDS_Max[Channel], CurValue)
```

<a id="sym-930025"></a>

## ClearLDS

Shaders/Private/Tools/ColorGradingHistogram.usf, строка 86 · prototype

```
ClearLDS(GroupThreadIndex)
```

Вхождение вызова · строки 86–86

```
86 В теле другой функции вызывается ClearLDS(GroupThreadIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930026"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Tools/ColorGradingHistogram.usf, строка 87 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-930027"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Tools/ColorGradingHistogram.usf, строка 95 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-930028"></a>

## FlushAndClearLDS

Shaders/Private/Tools/ColorGradingHistogram.usf, строка 97 · prototype

```
FlushAndClearLDS(Channel,GroupThreadIndex)
```

Вхождение вызова · строки 97–97

```
97 В теле другой функции вызывается FlushAndClearLDS(Channel, GroupThreadIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930029"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Tools/ColorGradingHistogram.usf, строка 99 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-930030"></a>

## InterlockedMax

Shaders/Private/Tools/ColorGradingHistogram.usf, строка 106 · prototype

```
InterlockedMax(OutputMetaDataBuffer[Channel],LDS_Max[Channel])
```

Вхождение вызова · строки 106–106

```
106 В теле другой функции вызывается InterlockedMax(OutputMetaDataBuffer[Channel], LDS_Max[Channel]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930031"></a>

## ImageColumnToHistogramColumn

Shaders/Private/Tools/ColorGradingParade.usf, строка 25 · function

```
int ImageColumnToHistogramColumn(int Column,int ChannelIndex,int2 InputViewRectSize)
```

AST · строки 25–29

```
27 Возвращает Column*3 + ChannelIndex
```

<a id="sym-930032"></a>

## ClearLDS

Shaders/Private/Tools/ColorGradingParade.usf, строка 44 · function

```
void ClearLDS(uint GroupThreadIndex)
```

AST · строки 44–50

```
46 Цикл — for (uint Index = GroupThreadIndex; Index < NUM_BINS; Index += THREADGROUP_THREADCOUNT)
48   Записывает в Bins[Index] значение 0
```

<a id="sym-930033"></a>

## ClearLDS

Shaders/Private/Tools/ColorGradingParade.usf, строка 95 · prototype

```
ClearLDS(GroupThreadIndex)
```

Вхождение вызова · строки 95–95

```
95 В теле другой функции вызывается ClearLDS(GroupThreadIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930034"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Tools/ColorGradingParade.usf, строка 96 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-930035"></a>

## InterlockedAdd

Shaders/Private/Tools/ColorGradingParade.usf, строка 113 · prototype

```
InterlockedAdd(Bins[ceil (BinIndexFloat)],QUANT (frac (BinIndexFloat)),PrevValue)
```

Вхождение вызова · строки 113–113

```
113 В теле другой функции вызывается InterlockedAdd(Bins[ceil(BinIndexFloat)], QUANT(frac(BinIndexFloat)), PrevValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930036"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Tools/ColorGradingParade.usf, строка 116 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-930037"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/Tools/ColorGradingParade.usf, строка 125 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-930038"></a>

## InterlockedAdd

Shaders/Private/Tools/ColorGradingParade.usf, строка 139 · prototype

```
InterlockedAdd(OutputTexture[int2 (HistogramColumn,BinIndex)],QUANT (BinValue[ComponentIndex]))
```

Вхождение вызова · строки 139–139

```
139 В теле другой функции вызывается InterlockedAdd(OutputTexture[int2(HistogramColumn, BinIndex)], QUANT(BinValue[ComponentIndex])). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930039"></a>

## InterlockedOr

Shaders/Private/Tools/ColorGradingParade.usf, строка 154 · prototype

```
InterlockedOr(OutputColumnFlagsBuffer[HistogramColumn],ColumnFlags)
```

Вхождение вызова · строки 154–154

```
154 В теле другой функции вызывается InterlockedOr(OutputColumnFlagsBuffer[HistogramColumn], ColumnFlags). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930040"></a>

## SampleHistogram

Shaders/Private/Tools/ColorGradingParade.usf, строка 175 · function

```
float SampleHistogram(const float2 UV,int Channel)
```

AST · строки 175–186

```
177 Объявляет — float2 HistogramBufferSize = float2(HistogramSize.x * 3, HistogramSize.y);
179 Объявляет — int InputColumnsPerOutputColumn = ceil(float(InputViewSize.x) / HistogramSize.x);
180 Объявляет — float HistogramActualWidth = InputViewSize.x / InputColumnsPerOutputColumn;
182 Объявляет — float HistogramColumn = ImageColumnToHistogramColumn(floor(UV.x * HistogramActualWidth), Channel, InputViewSize);
183 Объявляет — float2 BufferUV = float2((HistogramColumn + 0.5) / HistogramBufferSize.x, UV.y);
185 Возвращает DEQUANT(HistogramTexture.Load(int3(BufferUV.x * HistogramBufferSize.x, BufferUV.y * HistogramBufferSize.y, 0)).r)
```

<a id="sym-930041"></a>

## GetColumnFlags

Shaders/Private/Tools/ColorGradingParade.usf, строка 188 · function

```
uint GetColumnFlags(const float2 UV,int Channel)
```

AST · строки 188–195

```
190 Объявляет — int InputColumnsPerOutputColumn = ceil(float(InputViewSize.x) / HistogramSize.x);
191 Объявляет — float HistogramActualWidth = InputViewSize.x / InputColumnsPerOutputColumn;
193 Объявляет — int HistogramColumn = ImageColumnToHistogramColumn(floor(UV.x * HistogramActualWidth), Channel, InputViewSize);
194 Возвращает ColumnFlagsBuffer[HistogramColumn]
```

<a id="sym-930042"></a>

## RGBToYCbCr

Shaders/Private/Tools/ColorGradingVectorScope.usf, строка 14 · function

```
float3 RGBToYCbCr(float3 In)
```

AST · строки 14–21

```
17 Объявляет — float Y = 0.212600 * In.r + 0.715200 * In.g + 0.072200 * In.b;
18 Объявляет — float Cb = -0.114572 * In.r + -0.385428 * In.g + 0.500000 * In.b;
19 Объявляет — float Cr = 0.500000 * In.r + -0.454153 * In.g + -0.045847 * In.b;
20 Возвращает float3(Y, Cb, Cr)
```

<a id="sym-930043"></a>

## YCbCrToRGB

Shaders/Private/Tools/ColorGradingVectorScope.usf, строка 23 · function

```
float3 YCbCrToRGB(float3 In)
```

AST · строки 23–30

```
26 Объявляет — float R = 1.000000 * In.r + 0.000000 * In.g + 1.574800 * In.b;
27 Объявляет — float G = 1.000000 * In.r + -0.187324 * In.g + -0.468124 * In.b;
28 Объявляет — float B = 1.000000 * In.r + 1.855600 * In.g + 0.000000 * In.b;
29 Возвращает float3(R, G, B)
```

<a id="sym-930044"></a>

## RGBToNormalizedYCbCr

Shaders/Private/Tools/ColorGradingVectorScope.usf, строка 32 · function

```
float3 RGBToNormalizedYCbCr(float3 In)
```

AST · строки 32–43

```
34 Объявляет — float3 YCbCrSample = RGBToYCbCr(In);
35 Объявляет — float Y = YCbCrSample[0];
36 Объявляет — float2 CbCr = float2(YCbCrSample[1], YCbCrSample[2]);
39 Объявляет — const float2 CbCrMinMax = float2(-0.5f, 0.5f);
40 Объявляет — float2 NormalizedCbCr = (CbCr - CbCrMinMax[0]) / (CbCrMinMax[1] - CbCrMinMax[0]);
42 Возвращает float3(Y, NormalizedCbCr[0], NormalizedCbCr[1])
```

<a id="sym-930045"></a>

## NormalizedYCbCrToRGB

Shaders/Private/Tools/ColorGradingVectorScope.usf, строка 45 · function

```
float3 NormalizedYCbCrToRGB(float3 In)
```

AST · строки 45–51

```
47 Объявляет — float2 CbCr = In.yz - 0.5f;
48 Объявляет — float3 YCbCr = float3(In.x, CbCr[0], CbCr[1]);
50 Возвращает YCbCrToRGB(YCbCr)
```

<a id="sym-930046"></a>

## HueToHueBin

Shaders/Private/Tools/ColorGradingVectorScope.usf, строка 53 · function

```
int HueToHueBin(float Hue)
```

AST · строки 53–57

```
55 Объявляет — int HueBin = round(Hue * (HUE_RESOLUTION - 1));
56 Возвращает HueBin
```

<a id="sym-930047"></a>

## SaturationToSaturationBin

Shaders/Private/Tools/ColorGradingVectorScope.usf, строка 59 · function

```
int SaturationToSaturationBin(float Saturation)
```

AST · строки 59–63

```
61 Объявляет — int SaturationBin = round(Saturation * (SATURATION_RESOLUTION - 1));
62 Возвращает SaturationBin
```

<a id="sym-930048"></a>

## sincos

Shaders/Private/Tools/ColorGradingVectorScope.usf, строка 146 · prototype

```
sincos(Rot,SinRot,CosRot)
```

Вхождение вызова · строки 146–146

```
146 В теле другой функции вызывается sincos(Rot, SinRot, CosRot). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930049"></a>

## PLATFORM_BREAK

Shaders/Private/Tools/GPUDebugCrashUtils.usf, строка 15 · prototype

```
PLATFORM_BREAK()
```

[Одноимённые определения макроса](macros.md#macro-1641)

<a id="sym-930050"></a>

## SafeNormalize

Shaders/Private/Tools/VisualizeLightShape.usf, строка 14 · function

```
float3 SafeNormalize(float3 V)
```

AST · строки 14–19

```
16 Объявляет — float L2 = dot(V, V);
17 Объявляет — float InvLength = L2 > 1e-8 ? rsqrt(L2) : 0.0;
18 Возвращает V * InvLength
```

<a id="sym-930051"></a>

## GetLightShapeVertexTranslatedWorldPosition

Shaders/Private/Tools/VisualizeLightShape.usf, строка 21 · function

```
float3 GetLightShapeVertexTranslatedWorldPosition(float3 LocalPosition,FDeferredLightData LightData)
```

AST · строки 21–75

```
23 Объявляет — float LightRadius = rcp(LightData.InvRadius);
24 Объявляет — float3 OutPosition;
26 Ветка препроцессора — #if LIGHT_TYPE == LIGHT_TYPE_POINT
27   Записывает в OutPosition значение LocalPosition * LightRadius + LightData.TranslatedWorldPosition
28   Ветка препроцессора — #elif LIGHT_TYPE == LIGHT_TYPE_SPOT
29     Объявляет — float ConeAngle = acos(LightData.SpotAngles.x) * LocalPosition.x;
31     Объявляет — float SinConeAngle, CosConeAngle;
32     Вызывает sincos(ConeAngle, SinConeAngle, CosConeAngle)
34     Записывает в OutPosition значение float3(CosConeAngle, LocalPosition.yz * SinConeAngle) * LightRadius
35     Записывает в OutPosition значение select(LocalPosition.xxx > 1.0001, 0.0, OutPosition)
37     Объявляет — float3x3 LocalToWorldRotation = GetTangentBasis(-LightData.Direction);
38     Записывает в OutPosition значение mul(OutPosition.zyx, LocalToWorldRotation) + LightData.TranslatedWorldPosition
39     Ветка препроцессора — #else // LIGHT_TYPE_RECT
40       Объявляет — float Width = LightData.SourceRadius * 2.0;
41       Объявляет — float Height = LightData.SourceLength * 2.0;
42       Объявляет — float CosBarnAngle = LightData.RectLightData.BarnCosAngle;
43       Объявляет — float SinBarnAngle = sqrt(1.0 - CosBarnAngle * CosBarnAngle);
44       Объявляет — float BarnLength = LightData.RectLightData.BarnLength;
46       Объявляет — float3 LightForward = float3(1, 0, 0);
47       Объявляет — float3 NormPos = LocalPosition * 2.0;
48       Объявляет — float3 BaseRect = LocalPosition * float3(0, Width, Height);
49       Объявляет — float3 BarnRect = BaseRect + float3(CosBarnAngle, SinBarnAngle * NormPos.yz) * BarnLength;
53       Объявляет — float3 Dir = BarnRect + BaseRect;
54       Объявляет — float A = dot(Dir, Dir);
55       Объявляет — float B = -2.0 * dot(Dir, BaseRect);
56       Объявляет — float C = dot(BaseRect, BaseRect) - LightRadius * LightRadius;
57       Объявляет — float T = (-B + sqrt(B * B - 4.0 * A * C)) / (2.0 * A);
58       Объявляет — float3 OuterRect = -BaseRect + Dir * T;
61       Записывает в Dir значение normalize(OuterRect)
62       Объявляет — float AngleBetween = acos(dot(Dir, LightForward)) * NormPos.x;
63       Объявляет — float SinAngleBetween, CosAngleBetween;
64       Вызывает sincos(AngleBetween, SinAngleBetween, CosAngleBetween)
65       Объявляет — float3 RotationAxis = SafeNormalize(cross(Dir, LightForward));
67       Записывает в OutPosition значение OuterRect * CosAngleBetween + cross(RotationAxis, OuterRect) * SinAngleBetween
68       Записывает в OutPosition значение select(NormPos.xxx < -0.0001, BarnRect, OutPosition)
70       Объявляет — float3x3 LightToWorldRotation = float3x3(-LightData.Direction, cross(LightData.Tangent, -LightData.Direction), LightData.Tangent);
71       Записывает в OutPosition значение mul(OutPosition, LightToWorldRotation) + LightData.TranslatedWorldPosition
74 Возвращает OutPosition
```

<a id="sym-930052"></a>

## EvaluateToonProfileRamp

Shaders/Private/ToonProfileCommon.ush, строка 15 · function

```
float3 EvaluateToonProfileRamp(in float ToonProfileId,in float NoL,in float TOON_PROFILE_RAMP)
```

AST · строки 15–23

```
17 Объявляет — const float3 ToonProfileCoord = float3( NoL, // The toon ramp is applied over NoL in [-1, 1] (TOON_PROFILE_RAMP + 0.5f) * View.ToonProfileTextureSizeAndInvSize.w, // Center of the row of texel ToonProfileId // Slice index );
22 Возвращает View.ToonProfileTexture.SampleLevel(SharedToonProfileSampler, ToonProfileCoord, 0).xyz
```

<a id="sym-930053"></a>

## EvaluateToonProfileDiffuseRamp

Shaders/Private/ToonProfileCommon.ush, строка 26 · function

```
float3 EvaluateToonProfileDiffuseRamp(in float ToonProfileId,in float NoL)
```

AST · строки 26–29

```
28 Возвращает EvaluateToonProfileRamp(ToonProfileId, saturate(NoL), TOON_PROFILE_DIFFUSE_RAMP_Y)
```

<a id="sym-930054"></a>

## EvaluateToonProfileSpecularRamp

Shaders/Private/ToonProfileCommon.ush, строка 31 · function

```
float3 EvaluateToonProfileSpecularRamp(in float ToonProfileId,in float Specular)
```

Возвращает результат EvaluateToonProfileRamp с аргументами ToonProfileId, Specular, TOON_PROFILE_SPECULAR_RAMP_Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает EvaluateToonProfileRamp(ToonProfileId, Specular, TOON_PROFILE_SPECULAR_RAMP_Y)
```

<a id="sym-930055"></a>

## EvaluateToonProfileSpecularIndirectRamp

Shaders/Private/ToonProfileCommon.ush, строка 36 · function

```
float EvaluateToonProfileSpecularIndirectRamp(in float ToonProfileId,in float Level)
```

AST · строки 36–39

```
38 Возвращает EvaluateToonProfileRamp(ToonProfileId, Level, TOON_PROFILE_SPEC_IND_RAMP_Y).x
```

<a id="sym-930056"></a>

## EvaluateToonProfileShadowHatchingPatternDistributionRamp

Shaders/Private/ToonProfileCommon.ush, строка 41 · function

```
float EvaluateToonProfileShadowHatchingPatternDistributionRamp(in float ToonProfileId,in float Transmittance)
```

AST · строки 41–44

```
43 Возвращает EvaluateToonProfileRamp(ToonProfileId, Transmittance, TOON_PROFILE_SHADOW_RAMP_Y).r
```

<a id="sym-930057"></a>

## GetToonProfileEvaluateSettings

Shaders/Private/ToonProfileCommon.ush, строка 57 · function

```
FToonProfileEvaluateSettings GetToonProfileEvaluateSettings(in float ToonProfileId)
```

AST · строки 57–80

```
59 Объявляет — const float3 ToonProfileCoord = float3( (TOON_PROFILE_EVAL_PARAMS_X + 0.5f) * View.ToonProfileTextureSizeAndInvSize.z, (TOON_PROFILE_PARAMETERS_Y + 0.5f) * View.ToonProfileTextureSizeAndInvSize.w, // Center of the row of texel ToonProfileId // EvaluateToonProfileDiffuseDither / Slice index );
64 Объявляет — float4 Data = View.ToonProfileTexture.SampleLevel(SharedToonProfileSampler, ToonProfileCoord, 0);
66 Объявляет — FToonProfileEvaluateSettings Ret;
67 Записывает в Ret.DiffuseRampOffsetStrength значение Data.x
68 Записывает в Ret.DiffuseRampOffsetSize значение Data.y
69 Записывает в Ret.SpecularRampOffsetStrength значение Data.z
70 Записывает в Ret.SpecularRampOffsetSize значение Data.w
72 Объявляет — const float3 ToonProfileCoord2 = float3( (TOON_PROFILE_EVAL_PARAMS2_X + 0.5f) * View.ToonProfileTextureSizeAndInvSize.z, ToonProfileCoord.yz);
75 Объявляет — float4 Data2 = View.ToonProfileTexture.SampleLevel(SharedToonProfileSampler, ToonProfileCoord2, 0).xyzw;
77 Записывает в Ret.bDiffuseRampIncludeShadow значение Data2.x
79 Возвращает Ret
```

<a id="sym-930058"></a>

## EvaluateToonProfileDiffuseDither

Shaders/Private/ToonProfileCommon.ush, строка 82 · function

```
float EvaluateToonProfileDiffuseDither(in float ToonProfileId,in float2 PatternUVs,in FToonProfileEvaluateSettings ToonProfileEvaluateSettings)
```

AST · строки 82–103

```
84 Если (ToonProfileEvaluateSettings.DiffuseRampOffsetStrength > 0.0f)
88   Записывает в PatternUVs значение frac(PatternUVs * ToonProfileEvaluateSettings.DiffuseRampOffsetSize)
90   Объявляет — const float2 FullOrigin = float2(0.0f, TOON_PROFILE_TEXTURES_Y + TOON_PROFILE_TEXTURE_RAMPOFFSET_IDX * View.ToonProfileDitherPatternSizeAndInvSize.x);
91   Объявляет — const float2 BakeOrigin = FullOrigin + 1.0f;
93   Объявляет — const float2 BakeCoords = BakeOrigin + PatternUVs * View.ToonProfileDitherPatternSizeAndInvSize.x;
95   Объявляет — const float3 ToonProfileCoord = float3( BakeCoords.xy * View.ToonProfileTextureSizeAndInvSize.zw, ToonProfileId );
100   Возвращает ToonProfileEvaluateSettings.DiffuseRampOffsetStrength * (View.ToonProfileTexture.SampleLevel(SharedToonProfileSampler, ToonProfileCoord, 0).x * 2.0f - 1.0f)
102 Возвращает 0.0f
```

<a id="sym-930059"></a>

## EvaluateToonProfileSpecularDither

Shaders/Private/ToonProfileCommon.ush, строка 105 · function

```
float EvaluateToonProfileSpecularDither(in float ToonProfileId,in float2 PatternUVs,in FToonProfileEvaluateSettings ToonProfileEvaluateSettings)
```

AST · строки 105–126

```
107 Если (ToonProfileEvaluateSettings.SpecularRampOffsetStrength > 0.0f)
111   Записывает в PatternUVs значение frac(PatternUVs * ToonProfileEvaluateSettings.SpecularRampOffsetSize)
113   Объявляет — const float2 FullOrigin = float2(0.0f, TOON_PROFILE_TEXTURES_Y + TOON_PROFILE_TEXTURE_RAMPOFFSET_IDX * View.ToonProfileTextureSizeAndInvSize.x);
114   Объявляет — const float2 BakeOrigin = FullOrigin + 1.0f;
116   Объявляет — const float2 BakeCoords = BakeOrigin + PatternUVs * View.ToonProfileDitherPatternSizeAndInvSize.x;
118   Объявляет — const float3 ToonProfileCoord = float3( BakeCoords.xy * View.ToonProfileTextureSizeAndInvSize.zw, ToonProfileId );
123   Возвращает ToonProfileEvaluateSettings.SpecularRampOffsetStrength * (View.ToonProfileTexture.SampleLevel(SharedToonProfileSampler, ToonProfileCoord, 0).y * 2.0f - 1.0f)
125 Возвращает 0.0f
```

<a id="sym-930060"></a>

## GetToonProfileShadowSettings

Shaders/Private/ToonProfileCommon.ush, строка 138 · function

```
FToonProfileShadowSettings GetToonProfileShadowSettings(in float ToonProfileId)
```

AST · строки 138–158

```
140 Объявляет — const float3 ToonProfileCoord = float3( (TOON_PROFILE_SHADOW_PARAMS_X + 0.5f) * View.ToonProfileTextureSizeAndInvSize.z, (TOON_PROFILE_PARAMETERS_Y + 0.5f) * View.ToonProfileTextureSizeAndInvSize.w, // Center of the row of texel ToonProfileId // Slice index );
145 Объявляет — float4 Data = View.ToonProfileTexture.SampleLevel(SharedToonProfileSampler, ToonProfileCoord, 0).xyzw;
147 Объявляет — FToonProfileShadowSettings Ret;
148 Записывает в Ret.ShadowExtinctionCoefficientInInvCentimeter значение Data.x
150 Объявляет — const float ShadowExtinctionCoefficientInInvMeter = Ret.ShadowExtinctionCoefficientInInvCentimeter * (1.0f / CENTIMETER_TO_METER);
151 Записывает в Ret.ShadowMFPInMeters значение 1.0f / max(0.000001f, ShadowExtinctionCoefficientInInvMeter)
153 Записывает в Ret.ShadowHatchingPatternSize значение Data.y
155 Записывает в Ret.ShadowHatchingPatternStrength значение Data.z
157 Возвращает Ret
```

<a id="sym-930061"></a>

## EvaluateToonProfileShadowHatching

Shaders/Private/ToonProfileCommon.ush, строка 161 · function

```
float EvaluateToonProfileShadowHatching(in float ToonProfileId,in float2 PatternUVs,in FToonProfileShadowSettings ToonProfileShadowSettings,in float Transmittance)
```

AST · строки 161–207

```
163 Если (ToonProfileShadowSettings.ShadowHatchingPatternStrength > 0.0f)
167   Записывает в PatternUVs значение frac(PatternUVs * ToonProfileShadowSettings.ShadowHatchingPatternSize)
169   Объявляет — const float2 FullOrigin = float2(0.0f, TOON_PROFILE_TEXTURES_Y + TOON_PROFILE_TEXTURE_SHADOWHATCHING_IDX * View.ToonProfileTextureSizeAndInvSize.x);
170   Объявляет — const float2 BakeOrigin = FullOrigin + 1.0f;
172   Объявляет — const float2 BakeCoords = BakeOrigin + PatternUVs * View.ToonProfileDitherPatternSizeAndInvSize.x;
174   Объявляет — const float3 ToonProfileCoord = float3( BakeCoords.xy * View.ToonProfileTextureSizeAndInvSize.zw, ToonProfileId );
179   Объявляет — const float4 ShadowHatching = View.ToonProfileTexture.SampleLevel(SharedToonProfileSampler, ToonProfileCoord, 0).rgba;
181   Объявляет — const float Distribution = EvaluateToonProfileShadowHatchingPatternDistributionRamp(ToonProfileId, Transmittance).x;
184   Объявляет — const float Step = 0.25f;
185   Объявляет — float FinalShadow = 0.0;
186   Если (Distribution <= 0.25)
188     Записывает в FinalShadow значение lerp(ShadowHatching.a, ShadowHatching.b, saturate((Distribution - 0.00) / 0.25))
190   Иначе
190     Если (Distribution <= 0.5)
192       Записывает в FinalShadow значение lerp(ShadowHatching.b, ShadowHatching.g, saturate((Distribution - 0.25) / 0.25))
194     Иначе
194       Если (Distribution <= 0.75)
196         Записывает в FinalShadow значение lerp(ShadowHatching.g, ShadowHatching.r, saturate((Distribution - 0.50) / 0.25))
198       Иначе
198         Если (Distribution <= 1.0)
200           Записывает в FinalShadow значение lerp(ShadowHatching.r, 1.0f , saturate((Distribution - 0.75) / 0.25))
203   Объявляет — const float FadeToWhite = ToonProfileShadowSettings.ShadowHatchingPatternStrength;
204   Возвращает lerp(1.0f, FinalShadow, FadeToWhite)
206 Возвращает Transmittance
```

<a id="sym-930062"></a>

## GetToonProfileGISettings

Shaders/Private/ToonProfileCommon.ush, строка 218 · function

```
FToonProfileGISettings GetToonProfileGISettings(in float ToonProfileId)
```

AST · строки 218–232

```
220 Объявляет — const float3 ToonProfileCoord = float3( (TOON_PROFILE_GI_PARAMS_X + 0.5f) * View.ToonProfileTextureSizeAndInvSize.z, (TOON_PROFILE_PARAMETERS_Y + 0.5f) * View.ToonProfileTextureSizeAndInvSize.w, // Center of the row of texel ToonProfileId // Slice index );
225 Объявляет — float4 Data = View.ToonProfileTexture.SampleLevel(SharedToonProfileSampler, ToonProfileCoord, 0).xyzw;
227 Объявляет — FToonProfileGISettings Ret;
228 Записывает в Ret.DiffuseIndirectScale значение Data.x
229 Записывает в Ret.SpecularIndirectScale значение Data.y
230 Записывает в Ret.SpecularIndirectRampRepetition значение Data.z
231 Возвращает Ret
```

<a id="sym-930063"></a>

## SubstrateToonQuantize

Shaders/Private/ToonProfileCommon.ush, строка 238 · function

```
float3 SubstrateToonQuantize(in float ToonProfileId,in float3 InSpecularLighting)
```

AST · строки 238–268

```
242 Если (ToonProfileId >= 0.0f)
244   Объявляет — FToonProfileGISettings ToonProfileGISettings = GetToonProfileGISettings(ToonProfileId);
245   Объявляет — const float RampScale = ToonProfileGISettings.SpecularIndirectRampRepetition;
246   Если (RampScale <= 0.0)
248     Возвращает InSpecularLighting
251   Объявляет — float3 SpecularLighting = log(max(0.001, InSpecularLighting));
252   Объявляет — float3 SpecularLightingHSV = LinearRGB_2_HSV(SpecularLighting);
254   Обновляет SpecularLightingHSV.z операцией *= с RampScale
256   Объявляет — const float RampSpecLevel = frac(SpecularLightingHSV.z);
257   Объявляет — const float UntouchedSpec = SpecularLightingHSV.z - RampSpecLevel;
259   Записывает в SpecularLightingHSV.z значение UntouchedSpec + EvaluateToonProfileSpecularIndirectRamp(ToonProfileId, RampSpecLevel)
261   Обновляет SpecularLightingHSV.z операцией *= с (1.0f / RampScale)
263   Записывает в SpecularLighting значение HSV_2_LinearRGB(SpecularLightingHSV)
264   Записывает в SpecularLighting значение exp(SpecularLighting)
265   Возвращает SpecularLighting
267 Возвращает InSpecularLighting
```

<a id="sym-930064"></a>

## ComputeVolumeUVs

Shaders/Private/TranslucencyVolumeCommon.ush, строка 12 · function

```
void ComputeVolumeUVs(float3 TranslatedWorldPosition,float3 LightingPositionOffset,out float3 InnerVolumeUVs,out float3 OuterVolumeUVs,out float FinalLerpFactor)
```

AST · строки 12–24

```
15 Записывает в InnerVolumeUVs значение (TranslatedWorldPosition + LightingPositionOffset * View.TranslucencyLightingVolumeInvSize[0].w - View.TranslucencyLightingVolumeMin[0].xyz) * View.TranslucencyLightingVolumeInvSize[0].xyz
16 Записывает в OuterVolumeUVs значение (TranslatedWorldPosition + LightingPositionOffset * View.TranslucencyLightingVolumeInvSize[1].w - View.TranslucencyLightingVolumeMin[1].xyz) * View.TranslucencyLightingVolumeInvSize[1].xyz
20 Объявляет — float TransitionScale = 6;
22 Объявляет — float3 LerpFactors = saturate((.5f - abs(InnerVolumeUVs - .5f)) * TransitionScale);
23 Записывает в FinalLerpFactor значение LerpFactors.x * LerpFactors.y * LerpFactors.z
```

<a id="sym-930065"></a>

## GetAmbientLightingVectorFromTranslucentLightingVolume

Shaders/Private/TranslucencyVolumeCommon.ush, строка 26 · function

```
float4 GetAmbientLightingVectorFromTranslucentLightingVolume(float3 InnerVolumeUVs,float3 OuterVolumeUVs,float FinalLerpFactor)
```

AST · строки 26–34

```
29 Объявляет — float4 InnerLighting = Texture3DSampleLevel(TranslucencyLightingVolumeAmbientInner, SharedAmbientInnerSampler, InnerVolumeUVs, 0);
30 Объявляет — float4 OuterLighting = Texture3DSampleLevel(TranslucencyLightingVolumeAmbientOuter, SharedAmbientOuterSampler, OuterVolumeUVs, 0);
33 Возвращает lerp(OuterLighting, InnerLighting, FinalLerpFactor)
```

<a id="sym-930066"></a>

## GetDirectionalLightingVectorFromTranslucentLightingVolume

Shaders/Private/TranslucencyVolumeCommon.ush, строка 36 · function

```
float3 GetDirectionalLightingVectorFromTranslucentLightingVolume(float3 InnerVolumeUVs,float3 OuterVolumeUVs,float FinalLerpFactor)
```

AST · строки 36–44

```
39 Объявляет — float3 InnerVector1 = Texture3DSampleLevel(TranslucencyLightingVolumeDirectionalInner, SharedDirectionalInnerSampler, InnerVolumeUVs, 0).rgb;
40 Объявляет — float3 OuterVector1 = Texture3DSampleLevel(TranslucencyLightingVolumeDirectionalOuter, SharedDirectionalOuterSampler, OuterVolumeUVs, 0).rgb;
43 Возвращает lerp(OuterVector1, InnerVector1, FinalLerpFactor)
```

<a id="sym-930067"></a>

## GetSpecularDirectionFromTranslucentLightingVolume

Shaders/Private/TranslucencyVolumeCommon.ush, строка 46 · function

```
float3 GetSpecularDirectionFromTranslucentLightingVolume(float3 InnerVolumeUVs,float3 OuterVolumeUVs,float FinalLerpFactor)
```

AST · строки 46–57

```
49 Объявляет — float3 InnerDir = Texture3DSampleLevel(TranslucencySpecularDirectionInner, SharedSpecularDirectionInnerSampler, InnerVolumeUVs, 0).rgb * 2.0f - 1.0f;
50 Объявляет — float3 OuterDir = Texture3DSampleLevel(TranslucencySpecularDirectionOuter, SharedSpecularDirectionOuterSampler, OuterVolumeUVs, 0).rgb * 2.0f - 1.0f;
53 Объявляет — float3 BlendedDir = lerp(OuterDir, InnerDir, FinalLerpFactor);
55 Объявляет — float BlendedDirLength = length(BlendedDir);
56 Возвращает BlendedDirLength > 0 ? BlendedDir / BlendedDirLength : float3(0, 0, 0)
```

<a id="sym-930068"></a>

## ReconstructSHCoefficients

Shaders/Private/TranslucencyVolumeCommon.ush, строка 61 · function

```
FTwoBandSHVectorRGB ReconstructSHCoefficients(float4 AmbientLightingVector,float3 DirectionalLightingVector)
```

AST · строки 61–76

```
64 Объявляет — FTwoBandSHVectorRGB TranslucentLighting;
65 Записывает в TranslucentLighting.R.V.x значение AmbientLightingVector.r
66 Записывает в TranslucentLighting.G.V.x значение AmbientLightingVector.g
67 Записывает в TranslucentLighting.B.V.x значение AmbientLightingVector.b
68 Объявляет — float3 NormalizedAmbientColor = AmbientLightingVector.rgb / (Luminance(AmbientLightingVector.rgb) + 0.00001f);
71 Записывает в TranslucentLighting.R.V.yzw значение DirectionalLightingVector.rgb * NormalizedAmbientColor.r
72 Записывает в TranslucentLighting.G.V.yzw значение DirectionalLightingVector.rgb * NormalizedAmbientColor.g
73 Записывает в TranslucentLighting.B.V.yzw значение DirectionalLightingVector.rgb * NormalizedAmbientColor.b
75 Возвращает TranslucentLighting
```

<a id="sym-930069"></a>

## GetVolumeLightingNonDirectional

Shaders/Private/TranslucencyVolumeCommon.ush, строка 78 · function

```
void GetVolumeLightingNonDirectional(float4 AmbientLightingVector,float3 DiffuseColor,inout float3 InterpolatedLighting,out float4 VolumeLighting)
```

AST · строки 78–89

```
81 Объявляет — FOneBandSHVectorRGB TranslucentLighting;
82 Записывает в TranslucentLighting.R.V.x значение AmbientLightingVector.r
83 Записывает в TranslucentLighting.G.V.x значение AmbientLightingVector.g
84 Записывает в TranslucentLighting.B.V.x значение AmbientLightingVector.b
86 Объявляет — FOneBandSHVector DiffuseTransferSH = CalcDiffuseTransferSH1(1);
87 Записывает в VolumeLighting значение float4(DotSH1(TranslucentLighting, DiffuseTransferSH), AmbientLightingVector.a)
88 Записывает в InterpolatedLighting значение DiffuseColor * VolumeLighting.rgb
```

<a id="sym-930070"></a>

## GetVolumeLightingDirectional

Shaders/Private/TranslucencyVolumeCommon.ush, строка 91 · function

```
void GetVolumeLightingDirectional(FTwoBandSHVectorRGB TranslucentLighting,float DirectionalLightContribution,float3 WorldNormal,float3 DiffuseColor,float DirectionalLightingIntensity,inout float3 InterpolatedLighting,out float4 VolumeLighting)
```

AST · строки 91–97

```
94 Объявляет — FTwoBandSHVector DiffuseTransferSH = CalcDiffuseTransferSH(WorldNormal * DirectionalLightingIntensity, 1);
95 Записывает в VolumeLighting значение float4(max(half3(0, 0, 0), DotSH(TranslucentLighting, DiffuseTransferSH)), DirectionalLightContribution)
96 Обновляет InterpolatedLighting операцией += с DiffuseColor * VolumeLighting.rgb
```

<a id="sym-930071"></a>

## GetVolumeLightingDirectional

Shaders/Private/TranslucencyVolumeCommon.ush, строка 99 · function

```
void GetVolumeLightingDirectional(float4 AmbientLightingVector,float3 DirectionalLightingVector,float3 WorldNormal,float3 DiffuseColor,float DirectionalLightingIntensity,inout float3 InterpolatedLighting,out float4 VolumeLighting)
```

AST · строки 99–104

```
101 Объявляет — FTwoBandSHVectorRGB TranslucentLighting = ReconstructSHCoefficients(AmbientLightingVector, DirectionalLightingVector);
103 Вызывает GetVolumeLightingDirectional(TranslucentLighting, AmbientLightingVector.a, WorldNormal, DiffuseColor, DirectionalLightingIntensity, InterpolatedLighting, VolumeLighting)
```

<a id="sym-930072"></a>

## GetVolumeLightingDirectional

Shaders/Private/TranslucencyVolumeCommon.ush, строка 106 · function

```
float4 GetVolumeLightingDirectional(float4 AmbientLightingVector,float3 DirectionalLightingVector,float3 WorldNormal,float DirectionalLightingIntensity)
```

AST · строки 106–115

```
108 Объявляет — float3 DiffuseColor = 1.0f;
109 Объявляет — float3 InterpolatedLighting = 0.0f;
110 Объявляет — float4 VolumeLighting = 0.0f;
112 Вызывает GetVolumeLightingDirectional(AmbientLightingVector, DirectionalLightingVector, WorldNormal, DiffuseColor, DirectionalLightingIntensity, InterpolatedLighting, VolumeLighting)
114 Возвращает VolumeLighting
```

<a id="sym-930073"></a>

## GetTranslatedWorldPositionForLighting

Shaders/Private/TranslucencyVolumeInjectionCommon.ush, строка 12 · function

```
float3 GetTranslatedWorldPositionForLighting(float3 TranslatedWorldPosition,float3 NormalizedLightVector,uint VolumeCascadeIndex)
```

AST · строки 12–19

```
14 Объявляет — float VoxelSize = View.TranslucencyLightingVolumeInvSize[VolumeCascadeIndex].w;
17 Объявляет — float3 LightingOffset = -NormalizedLightVector * 0.5f * VoxelSize;
18 Возвращает TranslatedWorldPosition + LightingOffset
```

<a id="sym-930074"></a>

## GetBorderLerpFactorFromVolumeUVs

Shaders/Private/TranslucencyVolumeInjectionCommon.ush, строка 21 · function

```
float GetBorderLerpFactorFromVolumeUVs(float3 VolumeUVs,uint VolumeCascadeIndex)
```

AST · строки 21–33

```
24 Объявляет — float TransitionScale = 10;
27 Объявляет — float3 FadeUVs = VolumeUVs * (1 + 4 * View.TranslucencyLightingVolumeMin[VolumeCascadeIndex].w) - 2 * View.TranslucencyLightingVolumeMin[VolumeCascadeIndex].w;
29 Объявляет — float3 LerpFactors = saturate((.5f - abs(FadeUVs - .5f)) * TransitionScale);
30 Объявляет — float FinalLerpFactor = LerpFactors.x * LerpFactors.y * LerpFactors.z;
32 Возвращает FinalLerpFactor
```

<a id="sym-930075"></a>

## GetBorderLerpFactor

Shaders/Private/TranslucencyVolumeInjectionCommon.ush, строка 35 · function

```
float GetBorderLerpFactor(float2 UV,uint LayerIndex,uint VolumeCascadeIndex)
```

AST · строки 35–39

```
37 Объявляет — const float3 VolumeUVs = float3(UV, (LayerIndex + .5f) * View.TranslucencyLightingVolumeMin[VolumeCascadeIndex].w);
38 Возвращает GetBorderLerpFactorFromVolumeUVs(VolumeUVs, VolumeCascadeIndex)
```

<a id="sym-930076"></a>

## GetBorderLerpFactor

Shaders/Private/TranslucencyVolumeInjectionCommon.ush, строка 41 · function

```
float GetBorderLerpFactor(uint3 VolumeCoord,uint VolumeCascadeIndex)
```

AST · строки 41–45

```
43 Объявляет — const float3 VolumeUVs = (VolumeCoord + 0.5f) * View.TranslucencyLightingVolumeMin[VolumeCascadeIndex].w;
44 Возвращает GetBorderLerpFactorFromVolumeUVs(VolumeUVs, VolumeCascadeIndex)
```

<a id="sym-930077"></a>

## AccumulateSHLighting

Shaders/Private/TranslucencyVolumeInjectionCommon.ush, строка 47 · function

```
void AccumulateSHLighting(float3 NormalizedLightVector,float3 Lighting,float DirectionalLightContribution,inout float4 OutColor0,inout float4 OutColor1)
```

AST · строки 47–64

```
54 Объявляет — FTwoBandSHVectorRGB SHLighting = MulSH(SHBasisFunction(NormalizedLightVector), Lighting);
57 Обновляет OutColor0 операцией += с float4(SHLighting.R.V.x, SHLighting.G.V.x, SHLighting.B.V.x, DirectionalLightContribution)
59 Объявляет — float3 LuminanceWeights = LuminanceFactors();
60 Объявляет — float3 Coefficient0 = float3(SHLighting.R.V.y, SHLighting.G.V.y, SHLighting.B.V.y);
61 Объявляет — float3 Coefficient1 = float3(SHLighting.R.V.z, SHLighting.G.V.z, SHLighting.B.V.z);
62 Объявляет — float3 Coefficient2 = float3(SHLighting.R.V.w, SHLighting.G.V.w, SHLighting.B.V.w);
63 Обновляет OutColor1 операцией += с float4(dot(Coefficient0, LuminanceWeights), dot(Coefficient1, LuminanceWeights), dot(Coefficient2, LuminanceWeights), 0)
```

<a id="sym-930078"></a>

## GetTranslatedWorldPosition

Shaders/Private/TranslucencyVolumeVisualize.usf, строка 27 · function

```
float3 GetTranslatedWorldPosition(float2 UV,uint LayerIndex)
```

AST · строки 27–32

```
29 Объявляет — float ZPosition = View.TranslucencyLightingVolumeMin[VolumeCascadeIndex].z + (LayerIndex + .5f) * View.TranslucencyLightingVolumeInvSize[VolumeCascadeIndex].w;
30 Объявляет — float3 TranslatedWorldPosition = float3(View.TranslucencyLightingVolumeMin[VolumeCascadeIndex].xy + UV / View.TranslucencyLightingVolumeInvSize[VolumeCascadeIndex].xy, ZPosition);
31 Возвращает TranslatedWorldPosition
```

<a id="sym-930079"></a>

## GetTranslatedWorldPosition

Shaders/Private/TranslucencyVolumeVisualize.usf, строка 34 · function

```
float3 GetTranslatedWorldPosition(uint3 VolumeCoord)
```

AST · строки 34–37

```
36 Возвращает View.TranslucencyLightingVolumeMin[VolumeCascadeIndex].xyz + (VolumeCoord + .5f) * View.TranslucencyLightingVolumeInvSize[VolumeCascadeIndex].w
```

<a id="sym-930080"></a>

## GetTranslatedWorldPosition

Shaders/Private/TranslucentLightInjectionShaders.usf, строка 54 · function

```
float3 GetTranslatedWorldPosition(float2 UV,uint LayerIndex)
```

AST · строки 54–59

```
56 Объявляет — float ZPosition = View.TranslucencyLightingVolumeMin[VolumeCascadeIndex].z + (LayerIndex + .5f) * View.TranslucencyLightingVolumeInvSize[VolumeCascadeIndex].w;
57 Объявляет — float3 TranslatedWorldPosition = float3(View.TranslucencyLightingVolumeMin[VolumeCascadeIndex].xy + UV / View.TranslucencyLightingVolumeInvSize[VolumeCascadeIndex].xy, ZPosition);
58 Возвращает TranslatedWorldPosition
```

<a id="sym-930081"></a>

## GetTranslatedWorldPosition

Shaders/Private/TranslucentLightInjectionShaders.usf, строка 61 · function

```
float3 GetTranslatedWorldPosition(uint3 VolumeCoord)
```

AST · строки 61–64

```
63 Возвращает View.TranslucencyLightingVolumeMin[VolumeCascadeIndex].xyz + (VolumeCoord + .5f) * View.TranslucencyLightingVolumeInvSize[VolumeCascadeIndex].w
```

<a id="sym-930082"></a>

## CalcSimpleLightAttenuation

Shaders/Private/TranslucentLightInjectionShaders.usf, строка 66 · function

```
float CalcSimpleLightAttenuation(float3 TranslatedWorldPosition)
```

AST · строки 66–88

```
68 Объявляет — float3 WorldLightVector = SimpleLightPositionAndRadius.xyz - TranslatedWorldPosition;
70 Объявляет — float Attenuation = 1;
72 Если (SimpleLightColorAndExponent.w == 0)
74   Объявляет — float DistanceSqr = dot( WorldLightVector, WorldLightVector );
77   Записывает в Attenuation значение 1 / ( DistanceSqr + 1 )
79   Объявляет — float LightRadiusMask = Square(saturate(1 - Square(DistanceSqr / (SimpleLightPositionAndRadius.w * SimpleLightPositionAndRadius.w))));
80   Обновляет Attenuation операцией *= с LightRadiusMask
82 Иначе
84   Записывает в Attenuation значение RadialAttenuation(WorldLightVector / SimpleLightPositionAndRadius.w, SimpleLightColorAndExponent.w)
87 Возвращает Attenuation
```

<a id="sym-930083"></a>

## AccumulateSHLighting

Shaders/Private/TranslucentLightInjectionShaders.usf, строка 108 · prototype

```
AccumulateSHLighting(NormalizedLightVector,Lighting,DirectionalLightContribution,OutColor0,OutColor1)
```

Вхождение вызова · строки 108–109

```
108 В теле другой функции вызывается AccumulateSHLighting(NormalizedLightVector, Lighting, DirectionalLightContribution, OutColor0, OutColor1). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930084"></a>

## GetTranslucencyVolumeLocalLightAttenuation

Shaders/Private/TranslucentLightInjectionShaders.usf, строка 112 · function

```
float GetTranslucencyVolumeLocalLightAttenuation(float3 TranslatedWorldPosition,FDeferredLightData LightData)
```

AST · строки 112–134

```
114 Объявляет — float3 ToLight, L;
115 Объявляет — float Attenuation = GetLocalLightAttenuation(TranslatedWorldPosition, LightData, ToLight, L);
117 Если (LightData.bRectLight)
119   Если (Attenuation > 0.0f)
122     Объявляет — FRect Rect = GetRect(ToLight, LightData);
123     Обновляет Attenuation операцией *= с IntegrateLight(Rect)
126 Иначе
126   Если (LightData.bInverseSquared)
129     Объявляет — float DistanceSqr = dot(ToLight, ToLight);
130     Обновляет Attenuation операцией *= с 1.0f / (DistanceSqr + 1.0f)
133 Возвращает Attenuation
```

<a id="sym-930085"></a>

## GetLightFunctionShadowFactor

Shaders/Private/TranslucentLightInjectionShaders.usf, строка 146 · function

```
float GetLightFunctionShadowFactor(float3 TranslatedWorldPositionForLighting)
```

AST · строки 146–161

```
148 Объявляет — float ShadowFactor = 1;
151 Ветка препроцессора — #if APPLY_LIGHT_FUNCTION
152   Объявляет — float4 LightVector = mul(float4(TranslatedWorldPositionForLighting, 1),LightFunctionTranslatedWorldToLight);
153   Обновляет LightVector.xyz операцией /= с LightVector.w
154   Объявляет — float3 LightFunction = GetLightFunctionColor(LightVector.xyz, TranslatedWorldPositionForLighting);
157   Записывает в ShadowFactor значение dot(LightFunction, .3333f).x
160 Возвращает ShadowFactor
```

<a id="sym-930086"></a>

## clip

Shaders/Private/TranslucentLightInjectionShaders.usf, строка 211 · prototype

```
clip(DistToNear)
```

Употребления имени в той же области · [строка 269](symbols-0919.md#sym-918927) · [строка 394](symbols-0919.md#sym-918930) · [строка 483](symbols-0919.md#sym-918932) · [строка 144](symbols-0919.md#sym-918956)

Комментарий исходника

```
cull volumes outside the cascade (value is < 0)
```

<a id="sym-930087"></a>

## clip

Shaders/Private/TranslucentLightInjectionShaders.usf, строка 212 · prototype

```
clip(DistToFar)
```

Вхождение вызова · строки 212–212

```
212 В теле другой функции вызывается clip(DistToFar). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930088"></a>

## AccumulateSHLighting

Shaders/Private/TranslucentLightInjectionShaders.usf, строка 296 · prototype

```
AccumulateSHLighting(NormalizedLightVector,Lighting,DirectionalLightContribution,OutColor0,OutColor1)
```

Вхождение вызова · строки 296–297

```
296 В теле другой функции вызывается AccumulateSHLighting(NormalizedLightVector, Lighting, DirectionalLightContribution, OutColor0, OutColor1). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930089"></a>

## AccumulateSHLighting

Shaders/Private/TranslucentLightInjectionShaders.usf, строка 415 · prototype

```
AccumulateSHLighting(NormalizedLightVector,Lighting,DirectionalLightContribution,OutColor0,OutColor1)
```

Вхождение вызова · строки 415–416

```
415 В теле другой функции вызывается AccumulateSHLighting(NormalizedLightVector, Lighting, DirectionalLightContribution, OutColor0, OutColor1). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930090"></a>

## EncodeSceneColorForMaterialNode

Shaders/Private/TranslucentLightingShaders.usf, строка 45 · function

```
MaterialFloat3 EncodeSceneColorForMaterialNode(MaterialFloat3 LinearSceneColor)
```

Возвращает результат pow с аргументами LinearSceneColor * .1f, .25f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–50

```
49 Возвращает pow(LinearSceneColor * .1f, .25f)
```

<a id="sym-930091"></a>

## WriteToSliceMainGS

Shaders/Private/TranslucentLightingShaders.usf, строка 73 · function

```
[maxvertexcount (3)]void WriteToSliceMainGS(triangle FWriteToSliceVertexOutput Input[3],inout TriangleStream<FWriteToSliceGeometryOutput> OutStream)
```

AST · строки 73–90

```
75 Объявляет — FWriteToSliceGeometryOutput Vertex0;
76 Записывает в Vertex0.Vertex значение Input[0].Vertex
77 Записывает в Vertex0.LayerIndex значение Input[0].LayerIndex
79 Объявляет — FWriteToSliceGeometryOutput Vertex1;
80 Записывает в Vertex1.Vertex значение Input[1].Vertex
81 Записывает в Vertex1.LayerIndex значение Input[1].LayerIndex
83 Объявляет — FWriteToSliceGeometryOutput Vertex2;
84 Записывает в Vertex2.Vertex значение Input[2].Vertex
85 Записывает в Vertex2.LayerIndex значение Input[2].LayerIndex
87 Вызывает OutStream.Append(Vertex0)
88 Вызывает OutStream.Append(Vertex1)
89 Вызывает OutStream.Append(Vertex2)
```

<a id="sym-930092"></a>

## GetTranslatedWorldPositionFromVolumeCoord

Shaders/Private/TranslucentLightingShaders.usf, строка 92 · function

```
float3 GetTranslatedWorldPositionFromVolumeCoord(uint3 VolumeCoord,uint CascadeIndex)
```

AST · строки 92–95

```
94 Возвращает View.TranslucencyLightingVolumeMin[CascadeIndex].xyz + (VolumeCoord + .5f) * View.TranslucencyLightingVolumeInvSize[CascadeIndex].w
```

<a id="sym-930093"></a>

## GetTranslatedWorldPositionFromVolumeCoord

Shaders/Private/TranslucentLightingShaders.usf, строка 97 · function

```
float3 GetTranslatedWorldPositionFromVolumeCoord(uint3 VolumeCoord)
```

AST · строки 97–100

```
99 Возвращает View.TranslucencyLightingVolumeMin[VolumeCascadeIndex].xyz + (VolumeCoord + .5f) * View.TranslucencyLightingVolumeInvSize[VolumeCascadeIndex].w
```

<a id="sym-930094"></a>

## MarkVoxel

Shaders/Private/TranslucentLightingShaders.usf, строка 108 · function

```
void MarkVoxel(int3 VoxelCoord)
```

AST · строки 108–114

```
110 Если (all(VoxelCoord >= 0) && all(VoxelCoord < (int3)VolumeSize))
112   Записывает в RWVolumeMarkTexture[VoxelCoord] значение 255
```

<a id="sym-930095"></a>

## Newline

Shaders/Private/TranslucentLightingShaders.usf, строка 477 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 477–477

```
477 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930096"></a>

## Newline

Shaders/Private/TranslucentLightingShaders.usf, строка 480 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 480–480

```
480 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930097"></a>

## Print

Shaders/Private/TranslucentLightingShaders.usf, строка 483 · prototype

```
Print(Context,VolSize0,FontYellow)
```

Вхождение вызова · строки 483–483

```
483 В теле другой функции вызывается Print(Context, VolSize0, FontYellow). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930098"></a>

## Newline

Shaders/Private/TranslucentLightingShaders.usf, строка 484 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 484–484

```
484 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930099"></a>

## Print

Shaders/Private/TranslucentLightingShaders.usf, строка 489 · prototype

```
Print(Context,VisibleVoxels0,FontYellow)
```

Вхождение вызова · строки 489–489

```
489 В теле другой функции вызывается Print(Context, VisibleVoxels0, FontYellow). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930100"></a>

## Print

Shaders/Private/TranslucentLightingShaders.usf, строка 491 · prototype

```
Print(Context,NumVoxels,FontYellow)
```

Вхождение вызова · строки 491–491

```
491 В теле другой функции вызывается Print(Context, NumVoxels, FontYellow). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930101"></a>

## Newline

Shaders/Private/TranslucentLightingShaders.usf, строка 495 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 495–495

```
495 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930102"></a>

## Print

Shaders/Private/TranslucentLightingShaders.usf, строка 500 · prototype

```
Print(Context,MarkedVoxels0,FontYellow)
```

Вхождение вызова · строки 500–500

```
500 В теле другой функции вызывается Print(Context, MarkedVoxels0, FontYellow). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930103"></a>

## Print

Shaders/Private/TranslucentLightingShaders.usf, строка 502 · prototype

```
Print(Context,NumVoxels,FontYellow)
```

Вхождение вызова · строки 502–502

```
502 В теле другой функции вызывается Print(Context, NumVoxels, FontYellow). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930104"></a>

## Newline

Shaders/Private/TranslucentLightingShaders.usf, строка 506 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 506–506

```
506 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930105"></a>

## Newline

Shaders/Private/TranslucentLightingShaders.usf, строка 509 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 509–509

```
509 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930106"></a>

## Print

Shaders/Private/TranslucentLightingShaders.usf, строка 512 · prototype

```
Print(Context,VolSize1,FontYellow)
```

Вхождение вызова · строки 512–512

```
512 В теле другой функции вызывается Print(Context, VolSize1, FontYellow). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930107"></a>

## Newline

Shaders/Private/TranslucentLightingShaders.usf, строка 513 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 513–513

```
513 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930108"></a>

## Print

Shaders/Private/TranslucentLightingShaders.usf, строка 518 · prototype

```
Print(Context,VisibleVoxels1,FontYellow)
```

Вхождение вызова · строки 518–518

```
518 В теле другой функции вызывается Print(Context, VisibleVoxels1, FontYellow). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930109"></a>

## Print

Shaders/Private/TranslucentLightingShaders.usf, строка 520 · prototype

```
Print(Context,NumVoxels,FontYellow)
```

Вхождение вызова · строки 520–520

```
520 В теле другой функции вызывается Print(Context, NumVoxels, FontYellow). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930110"></a>

## Newline

Shaders/Private/TranslucentLightingShaders.usf, строка 524 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 524–524

```
524 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930111"></a>

## Print

Shaders/Private/TranslucentLightingShaders.usf, строка 529 · prototype

```
Print(Context,MarkedVoxels1,FontYellow)
```

Вхождение вызова · строки 529–529

```
529 В теле другой функции вызывается Print(Context, MarkedVoxels1, FontYellow). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930112"></a>

## Print

Shaders/Private/TranslucentLightingShaders.usf, строка 531 · prototype

```
Print(Context,NumVoxels,FontYellow)
```

Вхождение вызова · строки 531–531

```
531 В теле другой функции вызывается Print(Context, NumVoxels, FontYellow). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930113"></a>

## SetShadowDepthOutputs

Shaders/Private/TranslucentShadowDepthShaders.usf, строка 25 · function

```
void SetShadowDepthOutputs(float4 WorldPosition,out float4 OutPosition,out float ShadowDepth)
```

AST · строки 25–46

```
27 Записывает в OutPosition значение mul(WorldPosition, TranslucentDepthPass.ProjectionMatrix)
31 Если (TranslucentDepthPass.bClampToNearPlane && OutPosition.z < 0)
33   Записывает в OutPosition.z значение 0.000001f
34   Записывает в OutPosition.w значение 1.0f
37 Ветка препроцессора — #if SUPPORT_SHADOW_DEPTH_SPOT
38   Записывает в ShadowDepth значение OutPosition.z
39   Ветка препроцессора — #else
40     Объявляет — float InvMaxSubjectDepth = TranslucentDepthPass.InvMaxSubjectDepth;
43     Записывает в ShadowDepth значение OutPosition.z * InvMaxSubjectDepth
44     Записывает в OutPosition.z значение ShadowDepth * OutPosition.w
```

<a id="sym-930114"></a>

## GetMaterialClippingShadowDepth

Shaders/Private/TranslucentShadowDepthShaders.usf, строка 93 · prototype

```
GetMaterialClippingShadowDepth(MaterialParameters,PixelMaterialInputs)
```

Комментарий исходника

```
Evaluate the mask for translucent materials
```

<a id="sym-930115"></a>

## SubstrateUpdateTree

Shaders/Private/TranslucentShadowDepthShaders.usf, строка 110 · prototype

```
SubstratePixelHeader. SubstrateUpdateTree(V,Settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-930116"></a>

## InitTransmissionProfileParams

Shaders/Private/TransmissionCommon.ush, строка 20 · function

```
FTransmissionProfileParams InitTransmissionProfileParams()
```

AST · строки 20–28

```
22 Объявляет — FTransmissionProfileParams Out;
23 Записывает в Out.ExtinctionScale значение 1.0f
24 Записывает в Out.NormalScale значение 0.08f
25 Записывает в Out.ScatteringDistribution значение 0.0f
26 Записывает в Out.OneOverIOR значение 1.0f
27 Возвращает Out
```

<a id="sym-930117"></a>

## GetTransmissionProfileParams

Shaders/Private/TransmissionCommon.ush, строка 30 · function

```
FTransmissionProfileParams GetTransmissionProfileParams(uint SubsurfaceProfileInt)
```

AST · строки 30–43

```
32 Объявляет — FTransmissionProfileParams Result;
35 Объявляет — float4 Data = View.SSProfilesTexture.Load(int3(SSSS_TRANSMISSION_OFFSET, SubsurfaceProfileInt, 0));
37 Записывает в Result.ExtinctionScale значение DecodeExtinctionScale(Data.x)
38 Записывает в Result.NormalScale значение Data.y
39 Записывает в Result.ScatteringDistribution значение DecodeScatteringDistribution(Data.z)
40 Записывает в Result.OneOverIOR значение Data.w
42 Возвращает Result
```

<a id="sym-930118"></a>

## GetTransmissionProfile

Shaders/Private/TransmissionCommon.ush, строка 45 · function

```
float4 GetTransmissionProfile(uint SubsurfaceProfileInt,float Thickness)
```

AST · строки 45–52

```
48 Объявляет — const float2 TextureSize = View.SSProfilesTextureSizeAndInvSize.xy;
49 Объявляет — float ProfileOffset = BSSS_TRANSMISSION_PROFILE_OFFSET;
50 Объявляет — float2 uv = float2((ProfileOffset + Thickness / SSSS_MAX_TRANSMISSION_PROFILE_DISTANCE * (BSSS_TRANSMISSION_PROFILE_SIZE - 1) + 0.5f), SubsurfaceProfileInt + 0.5f) / (TextureSize.xy);
51 Возвращает Texture2DSampleLevel(View.SSProfilesTexture, View.SSProfilesTransmissionSampler, uv, 0)
```

<a id="sym-930119"></a>

## EncodeOpticalDepthToShadowMask

Shaders/Private/TransmissionCommon.ush, строка 54 · function

```
float EncodeOpticalDepthToShadowMask(float OpticalDepth,float MaxOpticalDepth=SSSS_MAX_TRANSMISSION_PROFILE_DISTANCE)
```

AST · строки 54–57

```
56 Возвращает 1 - (OpticalDepth / MaxOpticalDepth)
```

<a id="sym-930120"></a>

## DecodeOpticalDepthFromShadowMask

Shaders/Private/TransmissionCommon.ush, строка 59 · function

```
float DecodeOpticalDepthFromShadowMask(float EncodedOpticalDepth)
```

AST · строки 59–62

```
61 Возвращает (1 - EncodedOpticalDepth) * SSSS_MAX_TRANSMISSION_PROFILE_DISTANCE
```

<a id="sym-930121"></a>

## CalcShadowLinearDepth

Shaders/Private/TransmissionThickness.ush, строка 98 · function

```
float CalcShadowLinearDepth(float shadowDepth,float2 param)
```

AST · строки 98–101

```
100 Возвращает 1.0f / (shadowDepth * param.x - param.y)
```

<a id="sym-930122"></a>

## CalculateOpticalDepth

Shaders/Private/TransmissionThickness.ush, строка 104 · function

```
float CalculateOpticalDepth(float ShadowmapDepth,float SceneDepth,float Extinction,float NormalScale,float NoL)
```

AST · строки 104–119

```
109 Объявляет — float Thickness = (SceneDepth - ShadowmapDepth);
112 Объявляет — float OpticalDepth = Thickness * Extinction;
115 Записывает в OpticalDepth значение clamp(abs(OpticalDepth > 0 ? OpticalDepth + NormalScale : max(0.0, OpticalDepth * NoL + NormalScale)), 0.15, 5) + 0.25
118 Возвращает OpticalDepth
```

<a id="sym-930123"></a>

## CalculateEncodedOpticalDepth

Shaders/Private/TransmissionThickness.ush, строка 121 · function

```
float CalculateEncodedOpticalDepth(float3 ViewPos,float3 LightPos,float3 WorldNormal,FTransmissionProfileParams TransmissionParams,FPCFSamplerSettings Settings)
```

AST · строки 121–166

```
124 Объявляет — float4 HomogeneousWorldPosition = mul(float4(ViewPos.xyz, 1), DFHackToFloat(PrimaryView.ScreenToWorld));
125 Объявляет — float3 WorldPosition = HomogeneousWorldPosition.xyz / HomogeneousWorldPosition.w;
126 Объявляет — float3 ToLight = LightPos.xyz - WorldPosition;
127 Объявляет — float DistanceSqr = dot(ToLight, ToLight);
128 Объявляет — float3 L = ToLight * rsqrt(DistanceSqr);
129 Объявляет — float NoL = 1;
132 Объявляет — float3 ViewNormal = mul(WorldNormal, (float3x3)View.TranslatedWorldToView);
136 Объявляет — float Extinction = TransmissionParams.ExtinctionScale;
137 Объявляет — float NormalScale = TransmissionParams.NormalScale * 0.5;
139 Объявляет — float ShadowFilterRadius = ShadowBufferSize.w;
141 Объявляет — float4 ShrinkedPos = float4(ViewPos.xyz - (NormalScale)* ViewNormal.xyz, 1.0);
142 Объявляет — float4 ShrinkedScreenPos = mul(ShrinkedPos, ScreenToShadowMatrix);
145 Записывает в ShrinkedScreenPos.xy значение ShrinkedScreenPos.xy / ShrinkedScreenPos.w
146 Объявляет — float ExtinctionTimesDepthScale = Extinction * ProjectionDepthBiasParameters.w;
148 Записывает в Settings.SceneDepth значение (1.0f - ShrinkedScreenPos.z) + ProjectionDepthBiasParameters.x
150 Объявляет — float OpticalDepthSum = 0.0;
151 Объявляет — uint PoissonMethod = 4;
152 Объявляет — float SampleNum = PoissonStartAndEnd[PoissonMethod].y - PoissonStartAndEnd[PoissonMethod].x;
154 Цикл — for (int i = PoissonStartAndEnd[PoissonMethod].x; i < PoissonStartAndEnd[PoissonMethod].y; i++)
156   Объявляет — float2 DeltUv = PoissonDisk[i] * ShadowFilterRadius;
157   Объявляет — float2 ShadowUv = ShrinkedScreenPos.xy + DeltUv;
158   Объявляет — float ShadowmapDepth = Texture2DSampleLevel(Settings.ShadowDepthTexture, Settings.ShadowDepthTextureSampler, ShadowUv.xy, 0).r;
159   Объявляет — float OpticalDepth = CalculateOpticalDepth(ShadowmapDepth, Settings.SceneDepth, ExtinctionTimesDepthScale, NormalScale, NoL);
160   Обновляет OpticalDepthSum операцией += с (OpticalDepth)
162 Объявляет — float OpticalDepth = OpticalDepthSum / SampleNum;
164 Возвращает EncodeOpticalDepthToShadowMask(OpticalDepth)
```

<a id="sym-930124"></a>

## CalculateEncodedOpticalDepth

Shaders/Private/TransmissionThickness.ush, строка 171 · function

```
float CalculateEncodedOpticalDepth(float3 WorldNormal,FTransmissionProfileParams TransmissionParams,float3 WorldSampleToLightVec,float2 ProjParam,float LightInvRadius,float DepthBias)
```

AST с фрагментами · строки 171–224

```
173 Объявляет — float OpticalDepth = 1;
175 Объявляет — float DepthScale = TransmissionParams.ExtinctionScale;
176 Объявляет — float NormalScale = TransmissionParams.NormalScale * 0.5;
179 Объявляет — float3 Normal = WorldNormal;
180 Объявляет — float3 LightRelativeBiasedPosition = -WorldSampleToLightVec - Normal * NormalScale;
181 Объявляет — float DistanceSqr = dot(WorldSampleToLightVec, WorldSampleToLightVec);
182 Объявляет — float3 L = WorldSampleToLightVec * rsqrt(DistanceSqr);
183 Объявляет — float NoL = pow(saturate(1 * dot(-L, Normal)), 1);
184 Объявляет — float Distance = length(WorldSampleToLightVec);
186 Объявляет — float ShadowFilterRadius = 1.0f;
188 Объявляет — BRANCH // Skip pixels outside of the light's influence if (Distance * LightInvRadius < 1.0f)
191 Объявляет — float3 NormalizedLightVector = WorldSampleToLightVec / Distance, SideVector = 0, UpVector = 0;
192 Объявляет — int CubeFaceIndex = 0;
193 Вызывает CalcCubemapVectorAndFaceIndex(NormalizedLightVector, ShadowFilterRadius, SideVector, UpVector, CubeFaceIndex)
195 Объявляет — float4 ShadowPosition = mul(float4(LightRelativeBiasedPosition, 1), ShadowViewProjectionMatrices[CubeFaceIndex]);
198 Объявляет — float CompareDistance = ShadowPosition.z / ShadowPosition.w;
199 Объявляет — float ShadowDepthBias = -DepthBias / ShadowPosition.w;
202 Объявляет — float Extinction = TransmissionParams.ExtinctionScale;
203 Объявляет — float ExtinctionTimesDepthScale = Extinction * (10.0f / LightInvRadius);
204 Объявляет — float SceneDepth = CalcShadowLinearDepth(CompareDistance + ShadowDepthBias, ProjParam) * LightInvRadius;
206 Записывает в OpticalDepth значение 0
208 Объявляет — UNROLL for (int i = 0;
208 Операция — i < 5
208 Фрагмент с неоднозначным синтаксисом — ++i)
210 Объявляет — float2 DeltUv = DiscSamples5[i] * ShadowFilterRadius;
211 Объявляет — float3 SamplePos = NormalizedLightVector + SideVector * DeltUv.x + UpVector * DeltUv.y;
212 Ветка препроцессора — #if USE_SEPARATE_SHADOW_DEPTH_CUBE_TEXTURE
213   Объявляет — float ShadowSample = TextureCubeSampleLevel(ShadowDepthCubeTexture2, ShadowDepthTextureSampler, SamplePos, 0.0).r;
214   Ветка препроцессора — #else
215     Объявляет — float ShadowSample = TextureCubeSampleDepthLevel(ShadowDepthCubeTexture, ShadowDepthTextureSampler, SamplePos, 0.0);
217 Объявляет — float ShadowDepth = CalcShadowLinearDepth(ShadowSample, ProjParam) * LightInvRadius;
218 Обновляет OpticalDepth операцией += с CalculateOpticalDepth(ShadowDepth, SceneDepth, ExtinctionTimesDepthScale, NormalScale, NoL)
220 Обновляет OpticalDepth операцией /= с 5
223 Возвращает EncodeOpticalDepthToShadowMask(OpticalDepth)
```

<a id="sym-930125"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/VariableRateShading/VRSShadingRateCalculate.usf, строка 118 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-930126"></a>

## InterlockedOr

Shaders/Private/VariableRateShading/VRSShadingRateCalculate.usf, строка 122 · prototype

```
InterlockedOr(GroupHWUnsupported[HwTileIndex],UnsupportedShadingRate)
```

Вхождение вызова · строки 122–122

```
122 В теле другой функции вызывается InterlockedOr(GroupHWUnsupported[HwTileIndex], UnsupportedShadingRate). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930127"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/VariableRateShading/VRSShadingRateCalculate.usf, строка 124 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-930128"></a>

## ShadingRateMax

Shaders/Private/VariableRateShading/VRSShadingRateCombine.usf, строка 16 · function

```
uint ShadingRateMax(uint InputRate0,uint InputRate1)
```

AST · строки 16–22

```
18 Объявляет — uint2 SeparatedShadingRate0 = SeparateShadingRateAxes(InputRate0);
19 Объявляет — uint2 SeparatedShadingRate1 = SeparateShadingRateAxes(InputRate1);
20 Объявляет — uint2 SeparatedMaxRate = max(SeparatedShadingRate0, SeparatedShadingRate1);
21 Возвращает CombineShadingRateAxes(SeparatedMaxRate)
```

<a id="sym-930129"></a>

## SeparateShadingRateAxes

Shaders/Private/VariableRateShading/VRSShadingRateCommon.ush, строка 35 · function

```
uint2 SeparateShadingRateAxes(uint CombinedShadingRate)
```

AST · строки 35–41

```
37 Объявляет — uint2 SeparatedShadingRate;
38 Записывает в SeparatedShadingRate.x значение D3D12_SHADING_RATE_VALID_MASK & (CombinedShadingRate >> D3D12_SHADING_RATE_X_AXIS_SHIFT)
39 Записывает в SeparatedShadingRate.y значение D3D12_SHADING_RATE_VALID_MASK & CombinedShadingRate
40 Возвращает SeparatedShadingRate
```

<a id="sym-930130"></a>

## CombineShadingRateAxes

Shaders/Private/VariableRateShading/VRSShadingRateCommon.ush, строка 43 · function

```
uint CombineShadingRateAxes(uint2 SeparatedShadingRate)
```

AST · строки 43–46

```
45 Возвращает ((SeparatedShadingRate.x << D3D12_SHADING_RATE_X_AXIS_SHIFT) | SeparatedShadingRate.y)
```

<a id="sym-930131"></a>

## AxisShadingRateToFragmentDensity

Shaders/Private/VariableRateShading/VRSShadingRateCommon.ush, строка 51 · function

```
float AxisShadingRateToFragmentDensity(uint AxisShadingRate)
```

AST · строки 51–65

```
53 Объявляет — float AxisFragmentDensity = 1.0f;
55 Если (AxisShadingRate == D3D12_AXIS_SHADING_RATE_2X)
57   Записывает в AxisFragmentDensity значение 0.5f
59 Иначе
59   Если (AxisShadingRate == D3D12_AXIS_SHADING_RATE_4X)
61     Записывает в AxisFragmentDensity значение 0.25f
64 Возвращает AxisFragmentDensity
```

<a id="sym-930132"></a>

## AxisFragmentDensityToShadingRate

Shaders/Private/VariableRateShading/VRSShadingRateCommon.ush, строка 67 · function

```
uint AxisFragmentDensityToShadingRate(float AxisFragmentDensity)
```

AST · строки 67–83

```
69 Объявляет — const float DensityDelta = 0.004f;
71 Объявляет — uint AxisShadingRate = D3D12_AXIS_SHADING_RATE_1X;
73 Если (AxisFragmentDensity <= 0.25f + DensityDelta)
75   Записывает в AxisShadingRate значение D3D12_AXIS_SHADING_RATE_4X
77 Иначе
77   Если (AxisFragmentDensity <= 0.5f + DensityDelta)
79     Записывает в AxisShadingRate значение D3D12_AXIS_SHADING_RATE_2X
82 Возвращает AxisShadingRate
```

<a id="sym-930133"></a>

## ShadingRateToFragmentDensity

Shaders/Private/VariableRateShading/VRSShadingRateCommon.ush, строка 85 · function

```
float2 ShadingRateToFragmentDensity(uint ShadingRate)
```

AST · строки 85–91

```
87 Объявляет — uint2 SeparatedShadingRate = SeparateShadingRateAxes(ShadingRate);
88 Объявляет — float FragmentDensityX = AxisShadingRateToFragmentDensity(SeparatedShadingRate.x);
89 Объявляет — float FragmentDensityY = AxisShadingRateToFragmentDensity(SeparatedShadingRate.y);
90 Возвращает float2(FragmentDensityX, FragmentDensityY)
```

<a id="sym-930134"></a>

## FragmentDensityToShadingRate

Shaders/Private/VariableRateShading/VRSShadingRateCommon.ush, строка 93 · function

```
uint FragmentDensityToShadingRate(float2 FragmentDensity)
```

AST · строки 93–110

```
95 Объявляет — uint2 SeparatedShadingRate = 0;
96 Записывает в SeparatedShadingRate.x значение AxisFragmentDensityToShadingRate(FragmentDensity.x)
97 Записывает в SeparatedShadingRate.y значение AxisFragmentDensityToShadingRate(FragmentDensity.y)
100 Если (SeparatedShadingRate.x == D3D12_AXIS_SHADING_RATE_1X && SeparatedShadingRate.y == D3D12_AXIS_SHADING_RATE_4X)
102   Записывает в SeparatedShadingRate.x значение D3D12_AXIS_SHADING_RATE_2X
104 Если (SeparatedShadingRate.x == D3D12_AXIS_SHADING_RATE_4X && SeparatedShadingRate.y == D3D12_AXIS_SHADING_RATE_1X)
106   Записывает в SeparatedShadingRate.y значение D3D12_AXIS_SHADING_RATE_2X
109 Возвращает CombineShadingRateAxes(SeparatedShadingRate)
```

<a id="sym-930135"></a>

## VisualizeShadingRate

Shaders/Private/VariableRateShading/VRSShadingRateCommon.ush, строка 114 · function

```
float4 VisualizeShadingRate(uint ShadingRate)
```

AST · строки 114–144

```
116 Объявляет — float3 RateColor = 0;
118 Выбор ветви — switch (ShadingRate)
120   Ветка D3D12_SHADING_RATE_1X1
121     Записывает в RateColor значение RATE_1X1_COLOR
122     Выходит из ближайшего цикла или switch — break;
123   Ветка D3D12_SHADING_RATE_1X2
124     Записывает в RateColor значение RATE_1X2_COLOR
125     Выходит из ближайшего цикла или switch — break;
126   Ветка D3D12_SHADING_RATE_2X1
127     Записывает в RateColor значение RATE_2X1_COLOR
128     Выходит из ближайшего цикла или switch — break;
129   Ветка D3D12_SHADING_RATE_2X2
130     Записывает в RateColor значение RATE_2X2_COLOR
131     Выходит из ближайшего цикла или switch — break;
132   Ветка D3D12_SHADING_RATE_2X4
133     Записывает в RateColor значение RATE_2X4_COLOR
134     Выходит из ближайшего цикла или switch — break;
135   Ветка D3D12_SHADING_RATE_4X2
136     Записывает в RateColor значение RATE_4X2_COLOR
137     Выходит из ближайшего цикла или switch — break;
138   Ветка D3D12_SHADING_RATE_4X4
139     Записывает в RateColor значение RATE_4X4_COLOR
140     Выходит из ближайшего цикла или switch — break;
143 Возвращает float4(RateColor.rgb, 0.5f)
```

<a id="sym-930136"></a>

## VisualizeFragmentDensity

Shaders/Private/VariableRateShading/VRSShadingRateCommon.ush, строка 146 · function

```
float4 VisualizeFragmentDensity(float2 FragmentDensity)
```

AST · строки 146–150

```
148 Объявляет — uint ApproximateEquivalentShadingRate = FragmentDensityToShadingRate(FragmentDensity);
149 Возвращает VisualizeShadingRate(ApproximateEquivalentShadingRate)
```

<a id="sym-930137"></a>

## GetFractionalOffsetFromEyeOrigin

Shaders/Private/VariableRateShading/VRSShadingRateFoveated.usf, строка 55 · function

```
float GetFractionalOffsetFromEyeOrigin(float2 PixelPosition)
```

AST · строки 55–69

```
57 Если ((ShadingRateAttachmentGenerationFlags & SIDE_BY_SIDE_STEREO) != 0)
59   Объявляет — const float2 VecToLeft = PixelPosition - LeftEyeCenterPixelXY;
60   Объявляет — const float2 VecToRight = PixelPosition - RightEyeCenterPixelXY;
61   Возвращает min(dot(VecToLeft, VecToLeft), dot(VecToRight, VecToRight)) / ViewDiagonalSquaredInPixels
63 Иначе
66   Объявляет — const float2 Vec = PixelPosition - LeftEyeCenterPixelXY;
67   Возвращает dot(Vec, Vec) / ViewDiagonalSquaredInPixels
```

<a id="sym-930138"></a>

## GetFoveatedShadingRate

Shaders/Private/VariableRateShading/VRSShadingRateFoveated.usf, строка 75 · function

```
uint GetFoveatedShadingRate(uint2 PixelPositionIn)
```

AST · строки 75–91

```
77 Объявляет — const float2 PixelPosition = float2((float)PixelPositionIn.x, (float)PixelPositionIn.y);
78 Объявляет — const float FractionalOffset = GetFractionalOffsetFromEyeOrigin(PixelPosition);
80 Если (FractionalOffset > FoveationHalfRateCutoffSquared)
82   Возвращает SHADING_RATE_4x4
85 Если (FractionalOffset > FoveationFullRateCutoffSquared)
87   Возвращает SHADING_RATE_2x2
90 Возвращает SHADING_RATE_1x1
```

<a id="sym-930139"></a>

## ReprojectBufferUV

Shaders/Private/VariableRateShading/VRSShadingRateReproject.usf, строка 34 · function

```
float2 ReprojectBufferUV(uint3 DispatchThreadId,uint3 GroupThreadId,float2 BufferUV,bool bValidThread)
```

AST · строки 34–63

```
40 Объявляет — uint2 CachedDepthIndex = uint2(GroupThreadId.x / 2, GroupThreadId.y / 2);
41 Если ( GroupThreadId.x % 2 == 0 && GroupThreadId.y % 2 == 0 && bValidThread)
43   Объявляет — const float2 pixelUVSize = InvTextureDimensions;
46   Объявляет — float2 UVOffset = ScaledUVOffset;
47   Объявляет — float2 DepthUV = UVOffset + (float2(DispatchThreadId.xy) + float2(1, 1)) * pixelUVSize;
48   Записывает в DepthUV значение clamp(DepthUV, View.BufferBilinearUVMinMax.xy, View.BufferBilinearUVMinMax.zw)
49   Записывает в CachedDepth[CachedDepthIndex.x][CachedDepthIndex.y] значение LookupDeviceZ(DepthUV)
51 Вызывает GroupMemoryBarrierWithGroupSync()
53 Если (bValidThread)
55   Объявляет — float DeviceZ = CachedDepth[CachedDepthIndex.x][CachedDepthIndex.y];
56   Объявляет — float2 ScreenPosition = ViewportUVToScreenPos(BufferUVToViewportUV(BufferUV));
57   Объявляет — float4 ThisClip = float4(ScreenPosition, DeviceZ, 1);
58   Объявляет — float4 PrevClip = mul(ThisClip, View.ClipToPrevClip);
59   Объявляет — float2 PrevScreen = PrevClip.xy / PrevClip.w;
60   Записывает в BufferUV значение ViewportUVToBufferUV(ScreenPosToViewportUV(PrevScreen))
62 Возвращает BufferUV
```

<a id="sym-930140"></a>

## Extrude_X

Shaders/Private/VectorFieldCompositeShaders.usf, строка 21 · function

```
void Extrude_X(float3 VolumeUV,out float2 ImageUV,out float3 AxisX,out float3 AxisY,out float3 AxisZ)
```

AST · строки 21–28

```
23 Записывает в ImageUV.x значение VolumeUV.y
24 Записывает в ImageUV.y значение 1.0f - VolumeUV.z
25 Записывает в AxisX значение float3(0,1,0)
26 Записывает в AxisY значение float3(0,0,1)
27 Записывает в AxisZ значение float3(1,0,0)
```

<a id="sym-930141"></a>

## Extrude_Y

Shaders/Private/VectorFieldCompositeShaders.usf, строка 30 · function

```
void Extrude_Y(float3 VolumeUV,out float2 ImageUV,out float3 AxisX,out float3 AxisY)
```

AST · строки 30–36

```
32 Записывает в ImageUV.x значение VolumeUV.x
33 Записывает в ImageUV.y значение 1.0f - VolumeUV.z
34 Записывает в AxisX значение float3(1,0,0)
35 Записывает в AxisY значение float3(0,0,1)
```

<a id="sym-930142"></a>

## Extrude_Z

Shaders/Private/VectorFieldCompositeShaders.usf, строка 38 · function

```
void Extrude_Z(float3 VolumeUV,out float2 ImageUV,out float3 AxisX,out float3 AxisY)
```

AST · строки 38–44

```
40 Записывает в ImageUV.x значение VolumeUV.x
41 Записывает в ImageUV.y значение 1.0f - VolumeUV.y
42 Записывает в AxisX значение float3(1,0,0)
43 Записывает в AxisY значение float3(0,1,0)
```

<a id="sym-930143"></a>

## Revolve_HalfZ

Shaders/Private/VectorFieldCompositeShaders.usf, строка 46 · function

```
void Revolve_HalfZ(float3 VolumeUV,out float2 ImageUV,out float3 AxisX,out float3 AxisY,out float3 AxisZ)
```

AST · строки 46–55

```
48 Объявляет — const float2 PlaneDir = VolumeUV.xy * 2 - 1;
50 Записывает в ImageUV.x значение saturate(length(PlaneDir))
51 Записывает в ImageUV.y значение 1.0f - VolumeUV.z
52 Записывает в AxisX значение float3(normalize(PlaneDir),0)
53 Записывает в AxisY значение float3(0,0,1)
54 Записывает в AxisZ значение cross(AxisX,AxisY)
```

<a id="sym-930144"></a>

## Extrude_X

Shaders/Private/VectorFieldCompositeShaders.usf, строка 81 · prototype

```
Extrude_X(VolumeUV,ImageUV,AxisX,AxisY,AxisZ)
```

Вхождение вызова · строки 81–81

```
81 В теле другой функции вызывается Extrude_X(VolumeUV, ImageUV, AxisX, AxisY, AxisZ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930145"></a>

## Revolve_HalfZ

Shaders/Private/VectorFieldCompositeShaders.usf, строка 85 · prototype

```
Revolve_HalfZ(VolumeUV,ImageUV,AxisX,AxisY,AxisZ)
```

Вхождение вызова · строки 85–85

```
85 В теле другой функции вызывается Revolve_HalfZ(VolumeUV, ImageUV, AxisX, AxisY, AxisZ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930146"></a>

## GetPrimitiveData

Shaders/Private/VectorFieldVisualizationVertexFactory.ush, строка 53 · function

```
FPrimitiveSceneData GetPrimitiveData(FVertexFactoryIntermediates Intermediates)
```

AST · строки 53–56

```
55 Возвращает Intermediates.SceneData.Primitive
```

<a id="sym-930147"></a>

## GetVertexFactoryIntermediates

Shaders/Private/VectorFieldVisualizationVertexFactory.ush, строка 63 · function

```
FVertexFactoryIntermediates GetVertexFactoryIntermediates(FVertexFactoryInput Input)
```

AST · строки 63–89

```
66 Объявляет — const float3 VoxelSize = VectorFieldVis.VoxelSize.xyz;
67 Объявляет — const float3 HalfVoxelOffset = VoxelSize.xyz * 0.5f;
68 Объявляет — const float3 VoxelMultipliers = float3(1, VoxelSize.x, VoxelSize.x * VoxelSize.y);
69 Объявляет — const float3 VoxelIndex = floor((float3)GetInstanceId(Input.InstanceId).xxx * VoxelMultipliers.xyz);
70 Объявляет — const float3 VoxelUV = frac(VoxelIndex.xyz * VoxelSize.xyz) + HalfVoxelOffset;
73 Объявляет — const float3 Force = Texture3DSampleLevel(VectorFieldTexture, VectorFieldTextureSampler, VoxelUV, 0).xyz;
74 Объявляет — const float ForceScale = min(length(Force) * VectorFieldVis.Scale, 10.0f);
75 Объявляет — const float3 Vec = normalize(Force) * ForceScale;
78 Объявляет — const FDFMatrix VolumeToWorld = MakeDFMatrix(VectorFieldVis.VolumeToWorldHigh, VectorFieldVis.RelativeVolumeToWorld);
79 Объявляет — const float4 VolumeSpacePosition = float4(VoxelUV.xyz, 1);
80 Объявляет — float3 BasePosition = DFTransformLocalToTranslatedWorld(VolumeSpacePosition.xyz, VolumeToWorld, ResolvedView.PreViewTranslation).xyz;
81 Объявляет — const float3 Position = BasePosition + float(Input.VertexId) * mul(float4(Vec,0), VectorFieldVis.VolumeToWorldNoScale).xyz;
84 Объявляет — FVertexFactoryIntermediates Intermediates;
85 Записывает в Intermediates.SceneData значение VF_GPUSCENE_GET_INTERMEDIATES(Input)
86 Записывает в Intermediates.WorldPosition значение float4(Position.xyz,1)
87 Записывает в Intermediates.PositionInstanceSpace значение VolumeSpacePosition
88 Возвращает Intermediates
```

<a id="sym-930148"></a>

## GetMaterialPixelParameters

Shaders/Private/VectorFieldVisualizationVertexFactory.ush, строка 96 · function

```
FMaterialPixelParameters GetMaterialPixelParameters(FVertexFactoryInterpolantsVSToPS Interpolants,float4 SvPosition)
```

AST с фрагментами · строки 96–116

```
99 Объявляет — FMaterialPixelParameters Result = MakeInitializedMaterialPixelParameters();
105 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS
106   Объявляет — UNROLL for(int CoordinateIndex = 0;
107   Операция — CoordinateIndex < NUM_MATERIAL_TEXCOORDS
107   Фрагмент с неоднозначным синтаксисом — CoordinateIndex++)
109   Записывает в Result.TexCoords[CoordinateIndex] значение Interpolants.DummyTexCoord
113 Записывает в Result.VertexColor значение 1
114 Записывает в Result.TwoSidedSign значение 1
115 Возвращает Result
```

<a id="sym-930149"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Shaders/Private/VectorFieldVisualizationVertexFactory.ush, строка 118 · prototype

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

[Разбор связанной реализации](symbols-0931.md#sym-930153)

<a id="sym-930150"></a>

## VertexFactoryGetInstanceSpacePosition

Shaders/Private/VectorFieldVisualizationVertexFactory.ush, строка 119 · prototype

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

[Разбор связанной реализации](symbols-0931.md#sym-930159)

<a id="sym-930151"></a>

## GetMaterialVertexParameters

Shaders/Private/VectorFieldVisualizationVertexFactory.ush, строка 129 · function

```
FMaterialVertexParameters GetMaterialVertexParameters(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 WorldPosition,float3x3 TangentToLocal,bool bIsPreviousFrame=false)
```

AST · строки 129–157

```
136 Объявляет — FMaterialVertexParameters Result = MakeInitializedMaterialVertexParameters();
137 Записывает в Result.SceneData значение Intermediates.SceneData
139 Записывает в Result.WorldPosition значение WorldPosition
140 Если (bIsPreviousFrame)
142   Записывает в Result.PositionInstanceSpace значение VertexFactoryGetPreviousInstanceSpacePosition(Input, Intermediates)
144 Иначе
146   Записывает в Result.PositionInstanceSpace значение VertexFactoryGetInstanceSpacePosition(Input, Intermediates)
148 Записывает в Result.PositionPrimitiveSpace значение Result.PositionInstanceSpace
150 Записывает в Result.VertexColor значение float4(1,1,1,1)
151 Записывает в Result.TangentToWorld значение mul(TangentToLocal, GetLocalToWorld3x3())
152 Записывает в Result.PrevFrameLocalToWorld значение GetPrimitiveDataFromUniformBuffer().LocalToWorld
154 Записывает в Result.LWCData значение MakeMaterialLWCData(Result)
156 Возвращает Result
```

<a id="sym-930152"></a>

## VertexFactoryGetWorldPosition

Shaders/Private/VectorFieldVisualizationVertexFactory.ush, строка 165 · function

```
float4 VertexFactoryGetWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 165–168

```
167 Возвращает Intermediates.WorldPosition
```

<a id="sym-930153"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Shaders/Private/VectorFieldVisualizationVertexFactory.ush, строка 170 · function

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 170–173

```
172 Возвращает Intermediates.PositionInstanceSpace.xyz
```

<a id="sym-930154"></a>

## VertexFactoryGetWorldNormal

Shaders/Private/VectorFieldVisualizationVertexFactory.ush, строка 175 · function

```
float3 VertexFactoryGetWorldNormal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Возвращает результат float3 с аргументами 0,0,1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает float3(0,0,1)
```

<a id="sym-930155"></a>

## VertexFactoryGetRasterizedWorldPosition

Shaders/Private/VectorFieldVisualizationVertexFactory.ush, строка 180 · function

```
float4 VertexFactoryGetRasterizedWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float4 TranslatedWorldPosition)
```

AST · строки 180–183

```
182 Возвращает TranslatedWorldPosition
```

<a id="sym-930156"></a>

## VertexFactoryGetPositionForVertexLighting

Shaders/Private/VectorFieldVisualizationVertexFactory.ush, строка 185 · function

```
float3 VertexFactoryGetPositionForVertexLighting(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 TranslatedWorldPosition)
```

AST · строки 185–188

```
187 Возвращает TranslatedWorldPosition
```

<a id="sym-930157"></a>

## VertexFactoryGetInterpolantsVSToPS

Shaders/Private/VectorFieldVisualizationVertexFactory.ush, строка 196 · function

```
FVertexFactoryInterpolantsVSToPS VertexFactoryGetInterpolantsVSToPS(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FMaterialVertexParameters VertexParameters)
```

AST · строки 196–202

```
198 Объявляет — FVertexFactoryInterpolantsVSToPS Interpolants;
199 Записывает в Interpolants.DummyTexCoord значение float2(0,0)
201 Возвращает Interpolants
```

<a id="sym-930158"></a>

## VertexFactoryGetPreviousWorldPosition

Shaders/Private/VectorFieldVisualizationVertexFactory.ush, строка 210 · function

```
float4 VertexFactoryGetPreviousWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 210–213

```
212 Возвращает Intermediates.WorldPosition
```

<a id="sym-930159"></a>

## VertexFactoryGetInstanceSpacePosition

Shaders/Private/VectorFieldVisualizationVertexFactory.ush, строка 215 · function

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 215–218

```
217 Возвращает Intermediates.PositionInstanceSpace.xyz
```

<a id="sym-930160"></a>

## VertexFactoryGetTangentToLocal

Shaders/Private/VectorFieldVisualizationVertexFactory.ush, строка 226 · function

```
float3x3 VertexFactoryGetTangentToLocal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 226–233

```
228 Объявляет — float3x3 TangentToLocal;
229 Записывает в TangentToLocal[0] значение float3(1,0,0)
230 Записывает в TangentToLocal[1] значение float3(0,1,0)
231 Записывает в TangentToLocal[2] значение float3(0,0,1)
232 Возвращает TangentToLocal
```

<a id="sym-930161"></a>

## VertexFactoryGetTranslatedPrimitiveVolumeBounds

Shaders/Private/VectorFieldVisualizationVertexFactory.ush, строка 235 · function

```
float4 VertexFactoryGetTranslatedPrimitiveVolumeBounds(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 235–238

```
237 Возвращает 0
```

<a id="sym-930162"></a>

## VertexFactoryGetPrimitiveId

Shaders/Private/VectorFieldVisualizationVertexFactory.ush, строка 240 · function

```
uint VertexFactoryGetPrimitiveId(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 240–243

```
242 Возвращает 0
```

<a id="sym-930163"></a>

## Calculate3DVelocityBase

Shaders/Private/VelocityCommon.ush, строка 9 · function

```
float3 Calculate3DVelocityBase(float4 PackedVelocityA,float4 PackedVelocityC,float2 JitterA,float2 JitterC)
```

AST · строки 9–22

```
11 Объявляет — float2 ScreenPos = PackedVelocityA.xy / PackedVelocityA.w - JitterA;
12 Объявляет — float2 PrevScreenPos = PackedVelocityC.xy / PackedVelocityC.w - JitterC;
14 Объявляет — float DeviceZ = PackedVelocityA.z / PackedVelocityA.w;
15 Объявляет — float PrevDeviceZ = PackedVelocityC.z / PackedVelocityC.w;
18 Объявляет — float3 Velocity = float3(ScreenPos - PrevScreenPos, DeviceZ - PrevDeviceZ);
21 Возвращает Velocity
```

<a id="sym-930164"></a>

## IsSmoothRotation

Shaders/Private/VelocityCommon.ush, строка 28 · function

```
bool IsSmoothRotation(float3 PrevAxis1,float3 PrevAxis2,float3 CurrAxis1,float3 CurrAxis2)
```

AST · строки 28–34

```
30 Объявляет — const float angleThreshold = 0.984f;
31 Объявляет — float2 AngleDot = float2( dot(normalize(PrevAxis1), normalize(CurrAxis1)), dot(normalize(PrevAxis2), normalize(CurrAxis2)));
33 Возвращает all(AngleDot > angleThreshold)
```

<a id="sym-930165"></a>

## Calculate3DVelocity

Shaders/Private/VelocityCommon.ush, строка 37 · function

```
float3 Calculate3DVelocity(float4 PackedVelocityA,float4 PackedVelocityC)
```

Возвращает результат Calculate3DVelocityBase с аргументами PackedVelocityA, PackedVelocityC, ResolvedView.TemporalAAJitter.xy, ResolvedView.TemporalAAJitter.zw. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает Calculate3DVelocityBase(PackedVelocityA, PackedVelocityC, ResolvedView.TemporalAAJitter.xy, ResolvedView.TemporalAAJitter.zw)
```

<a id="sym-930166"></a>

## Calculate3DVelocityOffset

Shaders/Private/VelocityCommon.ush, строка 43 · function

```
float3 Calculate3DVelocityOffset(float4 PackedVelocityA,float4 PackedVelocityC)
```

Возвращает результат Calculate3DVelocityBase с аргументами PackedVelocityA, PackedVelocityC, ResolvedView.TemporalAAJitter.xy, ResolvedView.TemporalAAJitter.xy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает Calculate3DVelocityBase(PackedVelocityA, PackedVelocityC, ResolvedView.TemporalAAJitter.xy, ResolvedView.TemporalAAJitter.xy)
```

<a id="sym-930167"></a>

## StereoSetupPS

Shaders/Private/VelocityShader.usf, строка 134 · prototype

```
StereoSetupPS(StereoInput)
```

Вхождение вызова · строки 134–134

```
134 В теле другой функции вызывается StereoSetupPS(StereoInput). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930168"></a>

## CalcMaterialParameters

Shaders/Private/VelocityShader.usf, строка 152 · prototype

```
CalcMaterialParameters(MaterialParameters,PixelMaterialInputs,SvPosition,bIsFrontFace)
```

Вхождение вызова · строки 152–152

```
152 В теле другой функции вызывается CalcMaterialParameters(MaterialParameters, PixelMaterialInputs, SvPosition, bIsFrontFace). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930169"></a>

## SubstrateUpdateTree

Shaders/Private/VelocityShader.usf, строка 192 · prototype

```
SubstratePixelHeader. SubstrateUpdateTree(V,Settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-930170"></a>

## ClipLODTransition

Shaders/Private/VelocityShader.usf, строка 211 · prototype

```
ClipLODTransition(MaterialParameters)
```

Комментарий исходника

```
We set the bit for those with Opacity value < Opacity Mask Clip Value.
```

<a id="sym-930171"></a>

## ApplyPixelDepthOffsetToMaterialParameters

Shaders/Private/VelocityShader.usf, строка 222 · prototype

```
ApplyPixelDepthOffsetToMaterialParameters(MaterialParameters,PixelMaterialInputs,CurrentTranslucencyDepth)
```

Вхождение вызова · строки 222–222

```
222 В теле другой функции вызывается ApplyPixelDepthOffsetToMaterialParameters(MaterialParameters, PixelMaterialInputs, CurrentTranslucencyDepth). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930172"></a>

## GetMaterialClippingVelocity

Shaders/Private/VelocityShader.usf, строка 246 · prototype

```
GetMaterialClippingVelocity(MaterialParameters,PixelMaterialInputs,bThinTranslucentMaterial,MaterialOpacity)
```

Вхождение вызова · строки 246–246

```
246 В теле другой функции вызывается GetMaterialClippingVelocity(MaterialParameters, PixelMaterialInputs, bThinTranslucentMaterial, MaterialOpacity). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930173"></a>

## PointInView

Shaders/Private/VelocityUpdate.usf, строка 23 · function

```
bool PointInView(float2 Position)
```

AST · строки 23–27

```
25 Возвращает (all(Position >= ResolvedView.ViewRectMin.xy) && all(Position < ResolvedView.ViewRectMin.xy + ResolvedView.ViewSizeAndInvSize.xy))
```

<a id="sym-930174"></a>

## DecodeVelocityTexture

Shaders/Private/VelocityUpdate.usf, строка 29 · function

```
float3 DecodeVelocityTexture(Texture2D<ENCODED_VELOCITY_TYPE> Velocity,float2 Position)
```

AST · строки 29–35

```
31 Объявляет — int2 IntPosition = int2(Position);
33 Объявляет — ENCODED_VELOCITY_TYPE EncodedVelocity = Velocity[IntPosition + int2(0, 0)];
34 Возвращает EncodedVelocity.x > 0 ? DecodeVelocityFromTexture(EncodedVelocity) : 0
```

<a id="sym-930175"></a>

## CalcDeviceZ

Shaders/Private/VelocityUpdate.usf, строка 37 · function

```
float CalcDeviceZ(float2 Position)
```

AST · строки 37–50

```
39 Объявляет — int2 IntPosition = int2(Position);
40 Ветка препроцессора — #if 1
41   Возвращает DepthTexture.Load(int3(IntPosition, 0)).r
42   Ветка препроцессора — #else
43     Объявляет — float2 Weight = frac(Position);
44     Объявляет — float P00 = DepthTexture.Load(int3(IntPosition + int2(0, 0), 0)).r;
45     Объявляет — float P01 = DepthTexture.Load(int3(IntPosition + int2(0, 1), 0)).r;
46     Объявляет — float P10 = DepthTexture.Load(int3(IntPosition + int2(1, 0), 0)).r;
47     Объявляет — float P11 = DepthTexture.Load(int3(IntPosition + int2(1, 1), 0)).r;
48     Возвращает lerp(lerp(P00, P10, Weight.x),lerp(P01,P11, Weight.x),Weight.y)
```

<a id="sym-930176"></a>

## TransformLocalToWorld

Shaders/Private/VertexFactoryCommon.ush, строка 104 · function

```
FDFVector3 TransformLocalToWorld(float3 LocalPosition,FDFMatrix LocalToWorld)
```

Возвращает результат DFMultiplyAffine с аргументами LocalPosition, LocalToWorld. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает DFMultiplyAffine(LocalPosition, LocalToWorld)
```

<a id="sym-930177"></a>

## TransformLocalToWorld

Shaders/Private/VertexFactoryCommon.ush, строка 109 · function

```
FDFVector3 TransformLocalToWorld(float3 LocalPosition)
```

AST · строки 109–112

```
111 Возвращает TransformLocalToWorld(LocalPosition, GetPrimitiveDataFromUniformBuffer().LocalToWorld)
```

<a id="sym-930178"></a>

## TransformLocalToTranslatedWorld

Shaders/Private/VertexFactoryCommon.ush, строка 114 · function

```
float4 TransformLocalToTranslatedWorld(float3 LocalPosition,FDFMatrix LocalToWorld)
```

Возвращает результат DFTransformLocalToTranslatedWorld с аргументами LocalPosition, LocalToWorld, ResolvedView.PreViewTranslation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает DFTransformLocalToTranslatedWorld(LocalPosition, LocalToWorld, ResolvedView.PreViewTranslation)
```

<a id="sym-930179"></a>

## TransformLocalToTranslatedWorld

Shaders/Private/VertexFactoryCommon.ush, строка 119 · function

```
float4 TransformLocalToTranslatedWorld(float3 LocalPosition,float4x4 LocalToWorld)
```

AST · строки 119–122

```
121 Возвращает TransformLocalToTranslatedWorld(LocalPosition, DFPromote(LocalToWorld))
```

<a id="sym-930180"></a>

## TransformPreviousLocalPositionToTranslatedWorld

Shaders/Private/VertexFactoryCommon.ush, строка 124 · function

```
float4 TransformPreviousLocalPositionToTranslatedWorld(float3 PrevLocalPosition,FDFMatrix PrevLocalToWorld)
```

Возвращает результат DFTransformLocalToTranslatedWorld с аргументами PrevLocalPosition, PrevLocalToWorld, ResolvedView.PrevPreViewTranslation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает DFTransformLocalToTranslatedWorld(PrevLocalPosition, PrevLocalToWorld, ResolvedView.PrevPreViewTranslation)
```

<a id="sym-930181"></a>

## TransformPreviousLocalPositionToTranslatedWorld

Shaders/Private/VertexFactoryCommon.ush, строка 129 · function

```
float4 TransformPreviousLocalPositionToTranslatedWorld(float3 PrevLocalPosition,float4x4 PrevLocalToWorld)
```

AST · строки 129–132

```
131 Возвращает TransformPreviousLocalPositionToTranslatedWorld(PrevLocalPosition, DFPromote(PrevLocalToWorld))
```

<a id="sym-930182"></a>

## RotateLocalToWorld

Shaders/Private/VertexFactoryCommon.ush, строка 134 · function

```
float3 RotateLocalToWorld(float3 LocalDirection,float3x3 LocalToWorld,float3 InvScale)
```

AST · строки 134–140

```
136 Возвращает InvScale.x * LocalToWorld[0] * LocalDirection.xxx + InvScale.y * LocalToWorld[1] * LocalDirection.yyy + InvScale.z * LocalToWorld[2] * LocalDirection.zzz
```

<a id="sym-930183"></a>

## RotateLocalToWorld

Shaders/Private/VertexFactoryCommon.ush, строка 142 · function

```
float3 RotateLocalToWorld(float3 LocalDirection,float4x4 LocalToWorld,float3 InvScale)
```

AST · строки 142–145

```
144 Возвращает RotateLocalToWorld(LocalDirection, (float3x3)LocalToWorld, InvScale)
```

<a id="sym-930184"></a>

## RotateLocalToWorld

Shaders/Private/VertexFactoryCommon.ush, строка 147 · function

```
float3 RotateLocalToWorld(float3 LocalDirection,FDFMatrix LocalToWorld,float3 InvScale)
```

AST · строки 147–150

```
149 Возвращает RotateLocalToWorld(LocalDirection, DFToFloat3x3(LocalToWorld), InvScale)
```

<a id="sym-930185"></a>

## TransformLocalToTranslatedWorld

Shaders/Private/VertexFactoryCommon.ush, строка 154 · function

```
float4 TransformLocalToTranslatedWorld(float3 LocalPosition)
```

AST · строки 154–157

```
156 Возвращает TransformLocalToTranslatedWorld(LocalPosition, GetPrimitiveDataFromUniformBuffer().LocalToWorld)
```

<a id="sym-930186"></a>

## RotateLocalToWorld

Shaders/Private/VertexFactoryCommon.ush, строка 159 · function

```
float3 RotateLocalToWorld(float3 LocalDirection)
```

AST · строки 159–163

```
161 Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveDataFromUniformBuffer();
162 Возвращает RotateLocalToWorld(LocalDirection, PrimitiveData.LocalToWorld, PrimitiveData.InvNonUniformScale)
```

<a id="sym-930187"></a>

## RotateWorldToLocal

Shaders/Private/VertexFactoryCommon.ush, строка 165 · function

```
float3 RotateWorldToLocal(float3 WorldDirection)
```

AST · строки 165–177

```
167 Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveDataFromUniformBuffer();
168 Объявляет — const float3 InvScale = PrimitiveData.InvNonUniformScale;
169 Объявляет — const float3x3 LocalToWorld = DFToFloat3x3(PrimitiveData.LocalToWorld);
170 Объявляет — float3x3 InvRot = { InvScale.x * LocalToWorld[0], InvScale.y * LocalToWorld[1], InvScale.z * LocalToWorld[2] };
175 Записывает в InvRot значение transpose(InvRot)
176 Возвращает mul(WorldDirection, InvRot)
```

<a id="sym-930188"></a>

## UnitToOct

Shaders/Private/VertexFactoryCommon.ush, строка 190 · function

```
float2 UnitToOct(float3 N)
```

AST · строки 190–198

```
192 Обновляет N.xy операцией /= с dot( 1, abs(N) )
193 Если ( N.z <= 0 )
195   Записывает в N.xy значение ( 1 - abs(N.yx) ) * select( N.xy >= 0, float2(1,1), float2(-1,-1) )
197 Возвращает N.xy
```

<a id="sym-930189"></a>

## OctToUnit

Shaders/Private/VertexFactoryCommon.ush, строка 200 · function

```
float3 OctToUnit(float2 Oct)
```

AST · строки 200–208

```
202 Объявляет — float3 N = float3( Oct, 1 - dot( 1, abs(Oct) ) );
203 Если ( N.z < 0 )
205   Записывает в N.xy значение ( 1 - abs(N.yx) ) * select( N.xy >= 0, float2(1,1), float2(-1,-1) )
207 Возвращает normalize(N)
```

<a id="sym-930190"></a>

## IsFrontFaceHit

Shaders/Private/VertexFactoryCommon.ush, строка 211 · function

```
bool IsFrontFaceHit()
```

AST · строки 211–214

```
213 Возвращает HitKind() == HIT_KIND_TRIANGLE_FRONT_FACE
```

<a id="sym-930191"></a>

## GetSceneDataIntermediates

Shaders/Private/VertexFactoryDefaultInterface.ush, строка 9 · function

```
FSceneDataIntermediates GetSceneDataIntermediates(FVertexFactoryIntermediates Intermediates)
```

AST · строки 9–12

```
11 Возвращает Intermediates.SceneData
```

<a id="sym-930192"></a>

## VertexFactoryGetViewIndex

Shaders/Private/VertexFactoryDefaultInterface.ush, строка 20 · function

```
uint VertexFactoryGetViewIndex(FVertexFactoryIntermediates Intermediates)
```

AST · строки 20–23

```
22 Возвращает GetSceneDataIntermediates(Intermediates).ViewIndex
```

<a id="sym-930193"></a>

## VertexFactoryGetInstanceIdLoadIndex

Shaders/Private/VertexFactoryDefaultInterface.ush, строка 25 · function

```
uint VertexFactoryGetInstanceIdLoadIndex(FVertexFactoryIntermediates Intermediates)
```

AST · строки 25–28

```
27 Возвращает GetSceneDataIntermediates(Intermediates).InstanceIdLoadIndex
```

<a id="sym-930194"></a>

## VertexFactoryGetLocalToWorld

Shaders/Private/VertexFactoryDefaultInterface.ush, строка 30 · function

```
FDFMatrix VertexFactoryGetLocalToWorld(FVertexFactoryIntermediates Intermediates)
```

AST · строки 30–33

```
32 Возвращает GetSceneDataIntermediates(Intermediates).InstanceData.LocalToWorld
```

<a id="sym-930195"></a>

## VertexFactoryGetWorldToLocal

Shaders/Private/VertexFactoryDefaultInterface.ush, строка 35 · function

```
FDFInverseMatrix VertexFactoryGetWorldToLocal(FVertexFactoryIntermediates Intermediates)
```

AST · строки 35–38

```
37 Возвращает GetSceneDataIntermediates(Intermediates).InstanceData.WorldToLocal
```

<a id="sym-930196"></a>

## VertexFactoryGetViewIndex

Shaders/Private/VertexFactoryDefaultInterface.ush, строка 42 · function

```
uint VertexFactoryGetViewIndex(FPositionOnlyVertexFactoryInput Input)
```

AST · строки 42–46

```
44 Объявляет — FSceneDataIntermediates SceneData = VF_GPUSCENE_GET_INTERMEDIATES(Input);
45 Возвращает SceneData.ViewIndex
```

<a id="sym-930197"></a>

## VertexFactoryGetViewIndex

Shaders/Private/VertexFactoryDefaultInterface.ush, строка 48 · function

```
uint VertexFactoryGetViewIndex(FPositionAndNormalOnlyVertexFactoryInput Input)
```

AST · строки 48–52

```
50 Объявляет — FSceneDataIntermediates SceneData = VF_GPUSCENE_GET_INTERMEDIATES(Input);
51 Возвращает SceneData.ViewIndex
```

<a id="sym-930198"></a>

## VertexFactoryGetInstanceIdLoadIndex

Shaders/Private/VertexFactoryDefaultInterface.ush, строка 54 · function

```
uint VertexFactoryGetInstanceIdLoadIndex(FPositionOnlyVertexFactoryInput Input)
```

AST · строки 54–58

```
56 Объявляет — FSceneDataIntermediates SceneData = VF_GPUSCENE_GET_INTERMEDIATES(Input);
57 Возвращает SceneData.InstanceIdLoadIndex
```

<a id="sym-930199"></a>

## VertexFactoryGetInstanceIdLoadIndex

Shaders/Private/VertexFactoryDefaultInterface.ush, строка 60 · function

```
uint VertexFactoryGetInstanceIdLoadIndex(FPositionAndNormalOnlyVertexFactoryInput Input)
```

AST · строки 60–64

```
62 Объявляет — FSceneDataIntermediates SceneData = VF_GPUSCENE_GET_INTERMEDIATES(Input);
63 Возвращает SceneData.InstanceIdLoadIndex
```

<a id="sym-930200"></a>

## VertexFactoryGetInstanceHitProxyId

Shaders/Private/VertexFactoryDefaultInterface.ush, строка 73 · function

```
float4 VertexFactoryGetInstanceHitProxyId(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 73–80

```
75 Ветка препроцессора — #if USE_EDITOR_SHADERS
76   Возвращает float4(GetSceneDataIntermediates(Intermediates).InstanceData.EditorData.HitProxyId, 0.0f)
77   Ветка препроцессора — #else
78     Возвращает float4(0.0f, 0.0f, 0.0f, 0.0f)
```

<a id="sym-930201"></a>

## MarkInstanceAsDeforming

Shaders/Private/ViewData.ush, строка 24 · function

```
void MarkInstanceAsDeforming(uint InstanceId,uint ViewIndex)
```

AST · строки 24–30

```
26 Объявляет — uint Mask = 1u << (InstanceId % 32u);
27 Объявляет — uint MaskWordOffset = InstanceId / 32u;
29 Вызывает InterlockedOr(OutDeformingInstanceViewMask[(InstanceMaskWordStride * ViewIndex) + MaskWordOffset], Mask)
```

<a id="sym-930202"></a>

## MarkInstanceAsDeformingWithViewMask

Shaders/Private/ViewData.ush, строка 32 · function

```
void MarkInstanceAsDeformingWithViewMask(uint InstanceId,uint ViewMask)
```

AST · строки 32–48

```
34 Объявляет — uint Mask = 1u << (InstanceId % 32u);
35 Объявляет — uint MaskWordOffset = InstanceId / 32u;
37 Если (ViewMask != 0u)
40   Цикл — for (uint ViewIndex = 0u; ViewIndex < NumSceneRendererPrimaryViews; ++ViewIndex)
42     Если (((1u << ViewIndex) & ViewMask) != 0u)
44       Вызывает InterlockedOr(OutDeformingInstanceViewMask[(InstanceMaskWordStride * ViewIndex) + MaskWordOffset], Mask)
```

<a id="sym-930203"></a>

## GetViewData

Shaders/Private/ViewData.ush, строка 59 · function

```
FViewData GetViewData()
```

AST · строки 59–72

```
61 Объявляет — FViewData ViewData;
62 Ветка препроцессора — #if VIEW_DATA_ACCESS_MODE == VIEW_DATA_ACCESS_RW
63   Записывает в ViewData.MaxPersistentViewId значение MaxPersistentViewId
64   Записывает в ViewData.InstanceMaskWordStride значение InstanceMaskWordStride
65   Записывает в ViewData.NumSceneRendererPrimaryViews значение NumSceneRendererPrimaryViews
66   Ветка препроцессора — #else
67     Записывает в ViewData.MaxPersistentViewId значение Scene.ViewData.MaxPersistentViewId
68     Записывает в ViewData.InstanceMaskWordStride значение Scene.ViewData.InstanceMaskWordStride
69     Записывает в ViewData.NumSceneRendererPrimaryViews значение Scene.ViewData.NumSceneRendererPrimaryViews
71 Возвращает ViewData
```

<a id="sym-930204"></a>

## LoadInstanceDeformingWord

Shaders/Private/ViewData.ush, строка 77 · function

```
uint LoadInstanceDeformingWord(uint MaskWordOffset,int ViewIndex)
```

AST · строки 77–85

```
79 Объявляет — uint BaseOffset = ViewIndex * GetViewData().InstanceMaskWordStride;
80 Ветка препроцессора — #if VIEW_DATA_ACCESS_MODE == VIEW_DATA_ACCESS_RW
81   Возвращает OutDeformingInstanceViewMask[BaseOffset + MaskWordOffset]
82   Ветка препроцессора — #else // VIEW_DATA_ACCESS_SCENE_UB
83     Возвращает Scene.ViewData.DeformingInstanceViewMask[BaseOffset + MaskWordOffset]
```

<a id="sym-930205"></a>

## IsInstanceDeforming

Shaders/Private/ViewData.ush, строка 90 · function

```
bool IsInstanceDeforming(uint InstanceId,int SceneRendererPrimaryViewId)
```

AST · строки 90–95

```
92 Объявляет — uint Mask = 1u << (InstanceId % 32u);
93 Объявляет — uint MaskWordOffset = InstanceId / 32u;
94 Возвращает (LoadInstanceDeformingWord(MaskWordOffset, SceneRendererPrimaryViewId) & Mask) != 0u
```

<a id="sym-930206"></a>

## RemapPersisitentViewId

Shaders/Private/ViewData.ush, строка 100 · function

```
int RemapPersisitentViewId(int PersistentViewId)
```

AST · строки 100–111

```
102 Если (PersistentViewId < GetViewData().MaxPersistentViewId)
104   Ветка препроцессора — #if VIEW_DATA_ACCESS_MODE == VIEW_DATA_ACCESS_RW
105     Возвращает int(PersistentIdToIndexMap[PersistentViewId]) - 1
106     Ветка препроцессора — #else
107       Возвращает int(Scene.ViewData.PersistentIdToIndexMap[PersistentViewId]) - 1
110 Возвращает -1
```

<a id="sym-930207"></a>

## GetInstanceViewData

Shaders/Private/ViewData.ush, строка 125 · function

```
FInstanceViewData GetInstanceViewData(uint InstanceId,int SceneRendererPrimaryViewId)
```

AST · строки 125–139

```
127 Вызывает checkSlow(SceneRendererPrimaryViewId < GetViewData().NumSceneRendererPrimaryViews && SceneRendererPrimaryViewId >= 0)
129 Объявляет — FInstanceViewData InstanceViewData;
132 Записывает в InstanceViewData.SceneRendererPrimaryViewId значение SceneRendererPrimaryViewId
133 Записывает в InstanceViewData.InstanceId значение InstanceId
135 Записывает в InstanceViewData.bIsValid значение true
137 Записывает в InstanceViewData.bIsDeforming значение IsInstanceDeforming(InstanceId, SceneRendererPrimaryViewId)
138 Возвращает InstanceViewData
```

<a id="sym-930208"></a>

## Grayscale

Shaders/Private/VirtualShadowMaps/Desaturate.usf, строка 8 · function

```
float Grayscale(float3 SourceClr)
```

AST · строки 8–11

```
10 Возвращает 0.299 * SourceClr.r + 0.587 * SourceClr.g + 0.114 * SourceClr.b
```

<a id="sym-930209"></a>

## GetInclusiveRectArea

Shaders/Private/VirtualShadowMaps/VirtualShadowMapBuildPerPageDrawCommands.usf, строка 55 · function

```
uint GetInclusiveRectArea(uint4 Rect)
```

AST · строки 55–63

```
57 Если (all(Rect.zw >= Rect.xy))
59   Объявляет — uint2 Size = Rect.zw - Rect.xy;
60   Возвращает (Size.x + 1) * (Size.y + 1)
62 Возвращает 0
```

<a id="sym-930210"></a>

## WriteCmd

Shaders/Private/VirtualShadowMaps/VirtualShadowMapBuildPerPageDrawCommands.usf, строка 65 · function

```
bool WriteCmd(uint MipViewId,uint InstanceId,uint IndirectArgIndex,uint CullingFlags,bool bStaticPage)
```

AST · строки 65–87

```
67 Объявляет — FPageInfo PageInfo;
68 Записывает в PageInfo.ViewId значение MipViewId
69 Записывает в PageInfo.bStaticPage значение bStaticPage
71 Объявляет — FVSMVisibleInstanceCmd VisibleInstanceCmd;
72 Записывает в VisibleInstanceCmd.PackedPageInfo значение PackPageInfo(PageInfo)
73 Записывает в VisibleInstanceCmd.InstanceIdAndFlags значение (CullingFlags << INSTANCE_ID_NUM_BITS) | InstanceId
74 Записывает в VisibleInstanceCmd.IndirectArgIndex значение IndirectArgIndex
76 Объявляет — uint VisibleInstanceOutputOffset = 0U;
77 Вызывает WaveInterlockedAddScalar_(VisibleInstanceCountBufferOut[0], 1U, VisibleInstanceOutputOffset)
78 Если (VisibleInstanceOutputOffset < VisibleInstancesBufferNum)
80   Записывает в VisibleInstancesOut[VisibleInstanceOutputOffset] значение VisibleInstanceCmd
81   Возвращает true
83 Иначе
85   Возвращает false
```

<a id="sym-930211"></a>

## PackJob

Shaders/Private/VirtualShadowMaps/VirtualShadowMapBuildPerPageDrawCommands.usf, строка 104 · function

```
uint2 PackJob(FSharedMarkingJob Job)
```

AST · строки 104–116

```
106 Объявляет — uint2 Packed;
107 Записывает в Packed.x значение (Job.RectPages.x << 25U) | (Job.RectPages.y << 18U) | (Job.RectPages.z << 11U) | (Job.RectPages.w << 4u) | Job.FlagMask
112 Записывает в Packed.y значение (Job.VirtualShadowMapId << 10U) | (Job.MipLevel << 6U) | (Job.MarkPageDirtyFlags & 0x3F)
115 Возвращает Packed
```

<a id="sym-930212"></a>

## UnpackJob

Shaders/Private/VirtualShadowMaps/VirtualShadowMapBuildPerPageDrawCommands.usf, строка 118 · function

```
FSharedMarkingJob UnpackJob(uint2 Packed)
```

AST · строки 118–130

```
120 Объявляет — FSharedMarkingJob Job;
121 Записывает в Job.RectPages.x значение Packed.x >> 25u
122 Записывает в Job.RectPages.y значение (Packed.x >> 18u) & 0x7Fu
123 Записывает в Job.RectPages.z значение (Packed.x >> 11u) & 0x7Fu
124 Записывает в Job.RectPages.w значение (Packed.x >> 4u) & 0x7Fu
125 Записывает в Job.FlagMask значение Packed.x & 0xFu
126 Записывает в Job.VirtualShadowMapId значение Packed.y >> 10U
127 Записывает в Job.MipLevel значение (Packed.y >> 6u) & 0x7
128 Записывает в Job.MarkPageDirtyFlags значение (Packed.y & 0x3F)
129 Возвращает Job
```

<a id="sym-930213"></a>

## MarkPageDirty

Shaders/Private/VirtualShadowMaps/VirtualShadowMapBuildPerPageDrawCommands.usf, строка 132 · function

```
bool MarkPageDirty(FVirtualSMLevelOffset PageTableLevelOffset,uint2 vPage,uint MipLevel,uint PageFlagMask,uint MarkPageDirtyFlags)
```

AST · строки 132–147

```
140 Объявляет — FVSMPageOffset PageFlagOffset = CalcPageOffset(PageTableLevelOffset, MipLevel, vPage);
141 Объявляет — uint PageFlag = VirtualShadowMapGetPageFlag(PageFlagOffset);
142 Если ((PageFlag & PageFlagMask) != 0)
144   Возвращает VirtualShadowMapMarkPageDirty(PageFlagOffset, MarkPageDirtyFlags)
146 Возвращает false
```

<a id="sym-930214"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/VirtualShadowMaps/VirtualShadowMapBuildPerPageDrawCommands.usf, строка 168 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-930215"></a>

## Distance

Shaders/Private/VirtualShadowMaps/VirtualShadowMapBuildPerPageDrawCommands.usf, строка 247 · prototype

```
Cull. Distance(PrimitiveData)
```

Реализация для этой записи пока не установлена.

<a id="sym-930216"></a>

## GlobalClipPlane

Shaders/Private/VirtualShadowMaps/VirtualShadowMapBuildPerPageDrawCommands.usf, строка 271 · prototype

```
Cull. GlobalClipPlane()
```

Реализация для этой записи пока не установлена.

<a id="sym-930217"></a>

## StatsBufferInterlockedInc

Shaders/Private/VirtualShadowMaps/VirtualShadowMapBuildPerPageDrawCommands.usf, строка 322 · prototype

```
StatsBufferInterlockedInc(VSM_STAT_NON_NANITE_INSTANCES_HZB_CULLED)
```

Вхождение вызова · строки 322–322

```
322 В теле другой функции вызывается StatsBufferInterlockedInc(VSM_STAT_NON_NANITE_INSTANCES_HZB_CULLED). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930218"></a>

## StatsBufferInterlockedInc

Shaders/Private/VirtualShadowMaps/VirtualShadowMapBuildPerPageDrawCommands.usf, строка 388 · prototype

```
StatsBufferInterlockedInc(VSM_STAT_NON_NANITE_INSTANCES_PAGE_MASK_CULLED)
```

Вхождение вызова · строки 388–388

```
388 В теле другой функции вызывается StatsBufferInterlockedInc(VSM_STAT_NON_NANITE_INSTANCES_PAGE_MASK_CULLED). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930219"></a>

## StatsBufferInterlockedAdd

Shaders/Private/VirtualShadowMaps/VirtualShadowMapBuildPerPageDrawCommands.usf, строка 398 · prototype

```
StatsBufferInterlockedAdd(VSM_STAT_NON_NANITE_INSTANCES_DRAWN,ThreadTotalForAllViews)
```

Вхождение вызова · строки 398–398

```
398 В теле другой функции вызывается StatsBufferInterlockedAdd(VSM_STAT_NON_NANITE_INSTANCES_DRAWN, ThreadTotalForAllViews). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930220"></a>

## StatsBufferInterlockedEnableFlags

Shaders/Private/VirtualShadowMaps/VirtualShadowMapBuildPerPageDrawCommands.usf, строка 399 · prototype

```
StatsBufferInterlockedEnableFlags(VSM_STAT_OVERFLOW_FLAGS,VSM_STAT_OVERFLOW_FLAG_MARKING_JOB_QUEUE,bMarkingJobQueueOverflow,true)
```

Вхождение вызова · строки 399–399

```
399 В теле другой функции вызывается StatsBufferInterlockedEnableFlags(VSM_STAT_OVERFLOW_FLAGS, VSM_STAT_OVERFLOW_FLAG_MARKING_JOB_QUEUE, bMarkingJobQueueOverflow, true). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930221"></a>

## StatsBufferInterlockedEnableFlags

Shaders/Private/VirtualShadowMaps/VirtualShadowMapBuildPerPageDrawCommands.usf, строка 400 · prototype

```
StatsBufferInterlockedEnableFlags(VSM_STAT_OVERFLOW_FLAGS,VSM_STAT_OVERFLOW_FLAG_VISIBLE_INSTANCES,bVisibleInstancesOverflow,true)
```

Вхождение вызова · строки 400–400

```
400 В теле другой функции вызывается StatsBufferInterlockedEnableFlags(VSM_STAT_OVERFLOW_FLAGS, VSM_STAT_OVERFLOW_FLAG_VISIBLE_INSTANCES, bVisibleInstancesOverflow, true). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930222"></a>

## InterlockedAdd

Shaders/Private/VirtualShadowMaps/VirtualShadowMapBuildPerPageDrawCommands.usf, строка 403 · prototype

```
InterlockedAdd(DrawIndirectArgsBufferOut[Payload.IndirectArgIndex * INDIRECT_ARGS_NUM_WORDS+1],ThreadTotalForAllViews)
```

Употребления имени в той же области · [строка 464](symbols-0919.md#sym-918531) · [строка 754](symbols-0919.md#sym-918536) · [строка 269](symbols-0920.md#sym-919421) · [строка 20](symbols-0921.md#sym-920023)

Комментарий исходника

```
Accumulate total number of instances for each indirect argument, is also used to allocate space and output compact range of instances later
```

<a id="sym-930223"></a>

## InterlockedMax

Shaders/Private/VirtualShadowMaps/VirtualShadowMapBuildPerPageDrawCommands.usf, строка 412 · prototype

```
InterlockedMax(OutStatsBuffer[VSM_STAT_NUM+2U* Index],TotalPageArea,PrevArea)
```

Употребления имени в той же области · [строка 222](symbols-0919.md#sym-918530) · [строка 465](symbols-0920.md#sym-919423) · [строка 121](symbols-0921.md#sym-920356) · [строка 845](symbols-0922.md#sym-921327)

Комментарий исходника

```
Store these after the stats slots
```

<a id="sym-930224"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/VirtualShadowMaps/VirtualShadowMapBuildPerPageDrawCommands.usf, строка 424 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-930225"></a>

## InterlockedAdd

Shaders/Private/VirtualShadowMaps/VirtualShadowMapBuildPerPageDrawCommands.usf, строка 462 · prototype

```
InterlockedAdd(OutputOffsetBufferOut[0],CommandInstanceCount,CommandInstanceOffset)
```

Вхождение вызова · строки 462–462

```
462 В теле другой функции вызывается InterlockedAdd(OutputOffsetBufferOut[0], CommandInstanceCount, CommandInstanceOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930226"></a>

## PackInvalidationItem

Shaders/Private/VirtualShadowMaps/VirtualShadowMapCacheGPUInvalidation.usf, строка 19 · function

```
uint PackInvalidationItem(uint InstanceId,int SceneRendererPrimaryViewId,bool bStateChange)
```

AST · строки 19–24

```
21 Вызывает check(InstanceId < (1u << 24u))
22 Вызывает check(SceneRendererPrimaryViewId >= 0 && SceneRendererPrimaryViewId < (1u << 7u))
23 Возвращает (InstanceId << 8u) | (uint(SceneRendererPrimaryViewId) << 1u) | select(bStateChange, 1u, 0u)
```

<a id="sym-930227"></a>

## UnpackInvalidationItem

Shaders/Private/VirtualShadowMaps/VirtualShadowMapCacheGPUInvalidation.usf, строка 33 · function

```
FInvalidationItem UnpackInvalidationItem(uint PackedItem)
```

AST · строки 33–40

```
35 Объявляет — FInvalidationItem Result;
36 Записывает в Result.InstanceId значение PackedItem >> 8u
37 Записывает в Result.SceneRendererPrimaryViewId значение (PackedItem >> 1u) & 0x7fu
38 Записывает в Result.bStateChange значение (PackedItem & 1u) != 0u
39 Возвращает Result
```

<a id="sym-930228"></a>

## FOREACH_SET_BIT_BEGIN

Shaders/Private/VirtualShadowMaps/VirtualShadowMapCacheGPUInvalidation.usf, строка 130 · function

```
FOREACH_SET_BIT_BEGIN(InvalidationMask,BitIndex,BitMask)
```

AST · строки 130–139

```
132 Объявляет — uint WriteOffset = 0;
133 Вызывает WaveInterlockedAddScalarInGroups(OutInvalidationArgs[3], OutInvalidationArgs[0], THREAD_GROUP_SIZE, 1, WriteOffset)
134 Если (WriteOffset < InvalidationQueueMax)
137   Записывает в OutInvalidationQueue[WriteOffset] значение PackInvalidationItem(WordIndex * 32u + BitIndex, SceneRendererViewId, (BitMask & StateChangeMask) != 0u)
```

<a id="sym-930229"></a>

## InvalidateInstancePages

Shaders/Private/VirtualShadowMaps/VirtualShadowMapCacheGPUInvalidation.usf, строка 191 · prototype

```
InvalidateInstancePages(ProjectionData,InstanceSceneData,OverrideInvalidationFlags)
```

Вхождение вызова · строки 191–191

```
191 В теле другой функции вызывается InvalidateInstancePages(ProjectionData, InstanceSceneData, OverrideInvalidationFlags). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930230"></a>

## InterlockedAnd

Shaders/Private/VirtualShadowMaps/VirtualShadowMapCacheGPUInvalidation.usf, строка 231 · prototype

```
InterlockedAnd(InOutViewInstanceState[WordIndex],Mask)
```

Вхождение вызова · строки 231–231

```
231 В теле другой функции вызывается InterlockedAnd(InOutViewInstanceState[WordIndex], Mask). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930231"></a>

## InterlockedAnd

Shaders/Private/VirtualShadowMaps/VirtualShadowMapCacheGPUInvalidation.usf, строка 232 · prototype

```
InterlockedAnd(InOutViewInstanceState[WordIndex+StateWordStride],Mask)
```

Вхождение вызова · строки 232–232

```
232 В теле другой функции вызывается InterlockedAnd(InOutViewInstanceState[WordIndex + StateWordStride], Mask). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930232"></a>

## IsValidInstanceAndCastShadows

Shaders/Private/VirtualShadowMaps/VirtualShadowMapCacheInvalidation.ush, строка 22 · function

```
bool IsValidInstanceAndCastShadows(FInstanceSceneData InstanceSceneData)
```

AST · строки 22–35

```
24 Если (!InstanceSceneData.ValidInstance)
26   Возвращает false
29 Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveData(InstanceSceneData.PrimitiveId);
30 Объявляет — const bool bCastShadows = (PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_CAST_SHADOWS) != 0U;
31 Объявляет — const bool bForceHidden = (PrimitiveData.VisibilityFlags & PRIMITIVE_VISIBILITY_FLAG_FORCE_HIDDEN) != 0u;
34 Возвращает bCastShadows && !bForceHidden
```

<a id="sym-930233"></a>

## IsValidInstanceAndCastShadows

Shaders/Private/VirtualShadowMaps/VirtualShadowMapCacheInvalidation.ush, строка 37 · function

```
bool IsValidInstanceAndCastShadows(uint InstanceId)
```

AST · строки 37–41

```
39 Объявляет — FInstanceSceneData InstanceSceneData = GetInstanceSceneData(InstanceId);
40 Возвращает IsValidInstanceAndCastShadows(InstanceSceneData)
```

<a id="sym-930234"></a>

## InvalidateInstancePages

Shaders/Private/VirtualShadowMaps/VirtualShadowMapCacheInvalidation.ush, строка 43 · function

```
void InvalidateInstancePages(FVirtualShadowMapProjectionShaderData ProjectionData,FInstanceSceneData InstanceSceneData,uint OverrideInvalidationFlags)
```

AST · строки 43–163

```
45 Объявляет — const bool bIsNanite = InstanceSceneData.NaniteRuntimeResourceID != 0xFFFFFFFFu;
47 Объявляет — const bool bDirectionalLight = (ProjectionData.LightType == LIGHT_TYPE_DIRECTIONAL);
50 Объявляет — float4x4 LocalToTranslatedWorld = DFMultiplyAffineTranslationDemote(InstanceSceneData.LocalToWorld, ProjectionData.PreViewTranslation);
53 Если (!bDirectionalLight)
55   Объявляет — float InstanceRadius = length(InstanceSceneData.LocalBoundsExtent * InstanceSceneData.NonUniformScale.xyz);
56   Объявляет — float3 TranslatedWorldCenter = mul(float4(InstanceSceneData.LocalBoundsCenter, 1.0f), LocalToTranslatedWorld).xyz;
57   Если (length2(TranslatedWorldCenter) > Square(ProjectionData.LightRadius + InstanceRadius))
59     Завершает вызов без значения
64 Объявляет — float4x4 UVToClip;
65 Записывает в UVToClip[0] значение float4(2, 0, 0, 0)
66 Записывает в UVToClip[1] значение float4(0, -2, 0, 0)
67 Записывает в UVToClip[2] значение float4(0, 0, 1, 0)
68 Записывает в UVToClip[3] значение float4(-1, 1, 0, 1)
70 Объявляет — const bool bIsOrtho = bDirectionalLight;
71 Объявляет — const bool bNearClip = !bDirectionalLight;
73 Объявляет — FFrustumCullData Cull = BoxCullFrustum( InstanceSceneData.LocalBoundsCenter, InstanceSceneData.LocalBoundsExtent, LocalToTranslatedWorld, mul(ProjectionData.TranslatedWorldToShadowUVMatrix, UVToClip), ProjectionData.ShadowViewToClipMatrix, bIsOrtho, bNearClip, false);
80 Объявляет — float PixelEstRadius = CalcClipSpaceRadiusEstimate(bIsOrtho, InstanceSceneData, LocalToTranslatedWorld, ProjectionData.ShadowViewToClipMatrix) * float(VSM_VIRTUAL_MAX_RESOLUTION_XY);
82 Если (Cull.bIsVisible)
84   Объявляет — bool bAllowWPO = VirtualShadowMapIsWPOAllowed(GetPrimitiveData(InstanceSceneData.PrimitiveId), ProjectionData.VirtualShadowMapHandle);
85   Объявляет — bool bShouldCacheAsStatic = ShouldCacheInstanceAsStatic(InstanceSceneData.InstanceId, ProjectionData.bUnCached, bAllowWPO, ProjectionData.SceneRendererPrimaryViewId);
86   Объявляет — uint InvalidationFlags = (bShouldCacheAsStatic ? VSM_EXTENDED_FLAG_INVALIDATE_STATIC : VSM_EXTENDED_FLAG_INVALIDATE_DYNAMIC);
87   Если (OverrideInvalidationFlags != 0u)
89     Записывает в InvalidationFlags значение OverrideInvalidationFlags
91   Объявляет — bool bInvalidateStaticPage = (InvalidationFlags & VSM_EXTENDED_FLAG_INVALIDATE_STATIC) != 0;
93   Если (ProjectionData.VirtualShadowMapHandle.IsSinglePage())
96     Объявляет — FVSMPageOffset PageOffset = CalcPageOffset(ProjectionData.VirtualShadowMapHandle, VSM_MAX_MIP_LEVELS - 1, uint2(0, 0));
97     Вызывает InterlockedOr(OutPageRequestFlags[PageOffset.GetResourceAddress()], VSM_EXTENDED_FLAG_INVALIDATE_STATIC)
98     Завершает вызов без значения
103   Объявляет — int NumMipLevels = (ProjectionData.ClipmapLevelCountRemaining <= 0) ? VSM_MAX_MIP_LEVELS : 1;
105   Цикл — for (int MipLevel = ProjectionData.MinMipLevel; MipLevel < NumMipLevels; ++MipLevel)
107     Объявляет — int ViewDim = int(uint(VSM_VIRTUAL_MAX_RESOLUTION_XY) >> MipLevel);
108     Объявляет — FScreenRect Rect = GetScreenRect(int4(0, 0, ViewDim, ViewDim), Cull, 4);
115     Обновляет Rect.Depth операцией += с 1e-8f
119     Объявляет — uint4 RectPages = VirtualShadowMapGetAllocatedPageRect(Rect, ProjectionData.VirtualShadowMapHandle, MipLevel);
121     Объявляет — bool bDetailGeometry = IsDetailGeometry(bInvalidateStaticPage, bIsNanite, PixelEstRadius);
122     Обновляет PixelEstRadius операцией *= с 0.5f
125     Если (OverlapsAnyValidPage(ProjectionData.VirtualShadowMapHandle, MipLevel, RectPages, VSM_FLAG_ALLOCATED, bDetailGeometry))
127       Ветка препроцессора — #if USE_HZB_OCCLUSION
128         Объявляет — FPageTestScreenRect HZBTestRect = SetupPageHZBRect(Rect, ProjectionData.VirtualShadowMapHandle, MipLevel);
132       Объявляет — FVirtualSMLevelOffset PageTableLevelOffset = CalcPageTableLevelOffset(ProjectionData.VirtualShadowMapHandle, MipLevel);
133       Цикл — for (uint y = RectPages.y; y <= RectPages.w; y++)
135         Цикл — for (uint x = RectPages.x; x <= RectPages.z; x++)
137           Объявляет — FVSMPageOffset PageFlagOffset = CalcPageOffset(PageTableLevelOffset, MipLevel, uint2(x, y));
138           Объявляет — uint PageFlags = VirtualShadowMapGetPageFlag(PageFlagOffset);
140           Объявляет — uint TestFlags = VSM_FLAG_ALLOCATED // Only invalidate dynamic pages marked with VSM_FLAG_DETAIL_GEOMETRY if bForceCacheDynamicCoarse is enabled for the SM // Note that this is also suppressed downstream so not super important to skip here perhaps. | ((ProjectionData.bForceCacheDynamicCoarse && !bInvalidateStaticPage) ? VSM_FLAG_DETAIL_GEOMETRY : 0u);
144           Если ((PageFlags & TestFlags) == TestFlags)
146             Ветка препроцессора — #if USE_HZB_OCCLUSION
147               Если (!IsPageVisibleHZB(uint2(x, y), PageFlagOffset, false, HZBTestRect, true))
149                 Переходит к следующей итерации — continue;
155             Вызывает InterlockedOr(OutPageRequestFlags[PageFlagOffset.GetResourceAddress()], InvalidationFlags)
```

<a id="sym-930235"></a>

## InvalidateInstancePages

Shaders/Private/VirtualShadowMaps/VirtualShadowMapCacheInvalidation.ush, строка 165 · function

```
void InvalidateInstancePages(FVirtualShadowMapHandle VirtualShadowMapHandle,uint InstanceId,uint OverrideInvalidationFlags)
```

AST · строки 165–170

```
167 Объявляет — FInstanceSceneData InstanceSceneData = GetInstanceSceneData(InstanceId);
168 Объявляет — FVirtualShadowMapProjectionShaderData ProjectionData = GetVirtualShadowMapProjectionData(VirtualShadowMapHandle);
169 Вызывает InvalidateInstancePages(ProjectionData, InstanceSceneData, OverrideInvalidationFlags)
```

<a id="sym-930236"></a>

## DecodeInstanceInvalidationPayload

Shaders/Private/VirtualShadowMaps/VirtualShadowMapCacheLoadBalancer.usf, строка 19 · function

```
FInstanceInvalidationPayload DecodeInstanceInvalidationPayload(uint Payload)
```

AST · строки 19–25

```
21 Объявляет — FInstanceInvalidationPayload Result;
22 Записывает в Result.VirtualShadowMapId значение Payload >> VSM_INVALIDATION_PAYLOAD_FLAG_BITS
23 Записывает в Result.Flags значение Payload & ((1U<<VSM_INVALIDATION_PAYLOAD_FLAG_BITS)-1U)
24 Возвращает Result
```

<a id="sym-930237"></a>

## PackViewIdMip

Shaders/Private/VirtualShadowMaps/VirtualShadowMapCompactViews.usf, строка 29 · function

```
uint PackViewIdMip(uint PrimaryViewId,uint MipLevel)
```

AST · строки 29–32

```
31 Возвращает (PrimaryViewId << 4) | MipLevel
```

<a id="sym-930238"></a>

## UnpackViewIdMip

Shaders/Private/VirtualShadowMaps/VirtualShadowMapCompactViews.usf, строка 34 · function

```
uint2 UnpackViewIdMip(uint Packed)
```

Возвращает результат uint2 с аргументами Packed >> 4, Packed & 0xF. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает uint2(Packed >> 4, Packed & 0xF)
```

<a id="sym-930239"></a>

## InterlockedAdd

Shaders/Private/VirtualShadowMaps/VirtualShadowMapCompactViews.usf, строка 70 · prototype

```
InterlockedAdd(CompactedViewsAllocationOut[1],OutputViewCount,OutputViewRangeOffset)
```

Вхождение вызова · строки 70–70

```
70 В теле другой функции вызывается InterlockedAdd(CompactedViewsAllocationOut[1], OutputViewCount, OutputViewRangeOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930240"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/VirtualShadowMaps/VirtualShadowMapCompactViews.usf, строка 79 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-930241"></a>

## CopyStatsCS

Shaders/Private/VirtualShadowMaps/VirtualShadowMapCopyStats.usf, строка 14 · function

```
[numthreads (1,1,1)]void CopyStatsCS()
```

AST · строки 14–32

```
16 Объявляет — uint Index;
17 Вызывает InterlockedAdd(AccumulatedStatsBufferOut[0], 1, Index)
18 Если (Index < MAX_STAT_FRAMES)
20   Объявляет — uint Offset = 1 + Index * VSM_STAT_NUM;
21   Цикл — for (uint StatInd = 0; StatInd < VSM_STAT_NUM; ++StatInd)
23     Записывает в AccumulatedStatsBufferOut[Offset + StatInd] значение InStatsBuffer[StatInd]
27   Объявляет — FNaniteStats NaniteStats = NaniteStatsBuffer[0];
28   Записывает в AccumulatedStatsBufferOut[Offset + VSM_STAT_NANITE_TRIANGLES] значение NaniteStats.NumTris
29   Записывает в AccumulatedStatsBufferOut[Offset + VSM_STAT_NANITE_INSTANCES_MAIN] значение NaniteStats.NumMainInstancesPostCull
30   Записывает в AccumulatedStatsBufferOut[Offset + VSM_STAT_NANITE_INSTANCES_POST] значение NaniteStats.NumPostInstancesPostCull
```

<a id="sym-930242"></a>

## DebugVisualizeClipmap

Shaders/Private/VirtualShadowMaps/VirtualShadowMapDebug.usf, строка 27 · function

```
float3 DebugVisualizeClipmap(float2 PixelUV,FVirtualShadowMapProjectionShaderData ProjectionData0)
```

AST · строки 27–109

```
29 Объявляет — float UVScale = 0.0f;
30 Объявляет — int LastValidLevelIndex = -1;
32 Ветка препроцессора — #if 1
34   Цикл — for (int Index = ProjectionData0.ClipmapLevelCountRemaining - 1; Index >= 0; --Index)
36     Объявляет — FVirtualShadowMapHandle LevelSmHandle = ProjectionData0.VirtualShadowMapHandle.MakeOffset(Index);
37     Объявляет — uint4 AllocatedBounds = VirtualShadowMap.AllocatedPageRectBounds[LevelSmHandle.GetDataIndex() * VSM_MAX_MIP_LEVELS];
39     Если (all(AllocatedBounds.xy <= AllocatedBounds.zw))
41       Объявляет — FVirtualShadowMapProjectionShaderData Level = GetVirtualShadowMapProjectionData(LevelSmHandle);
43       Объявляет — float3 OriginTranslatedWorld = Level.ClipmapWorldOriginOffset;
44       Объявляет — float4 ShadowUVz = mul(float4(OriginTranslatedWorld, 1.0f), Level.TranslatedWorldToShadowUVMatrix);
45       Объявляет — const float2 PageCenter = ShadowUVz.xy * float(VSM_LEVEL0_DIM_PAGES_XY);
46       Объявляет — float2 AllocatedExtentPages = max(abs(float2(AllocatedBounds.xy) - PageCenter), abs(float2(AllocatedBounds.zw) - PageCenter));
48       Объявляет — float NewUVScale = (2.0f + max(AllocatedExtentPages.x, AllocatedExtentPages.y)) / float(VSM_LEVEL0_DIM_PAGES_XY / 2);
50       Если (LastValidLevelIndex < 0)
52         Записывает в UVScale значение NewUVScale
53         Записывает в LastValidLevelIndex значение Index
55       Иначе
57         Записывает в UVScale значение max(UVScale, NewUVScale / float(1u << (LastValidLevelIndex - Index)))
63 Если (LastValidLevelIndex < 0)
65   Возвращает BlackColor
68 Объявляет — const float2 CenteredPixelUV = PixelUV - 0.5f;
70 Объявляет — int PageOverlayCount = 0;
72 Объявляет — float3 ResultColor = BlackColor;
73 Цикл — for (int Index = LastValidLevelIndex; Index >= 0; --Index)
75   Объявляет — FVirtualShadowMapHandle LevelSmHandle = ProjectionData0.VirtualShadowMapHandle.MakeOffset(Index);
77   Объявляет — FVirtualShadowMapProjectionShaderData Level = GetVirtualShadowMapProjectionData(LevelSmHandle);
79   Объявляет — float3 OriginTranslatedWorld = Level.ClipmapWorldOriginOffset;
80   Объявляет — float4 ShadowUVz = mul(float4(OriginTranslatedWorld, 1.0f), Level.TranslatedWorldToShadowUVMatrix);
82   Объявляет — int2 vPage = int2((CenteredPixelUV * UVScale + ShadowUVz.xy) * float(VSM_LEVEL0_DIM_PAGES_XY));
83   Обновляет UVScale операцией *= с 2.0f
85   Если (any(vPage < 0) || any(vPage >= VSM_LEVEL0_DIM_PAGES_XY))
87     Переходит к следующей итерации — continue;
90   Объявляет — FVSMPageOffset PageOffset = CalcPageOffset(LevelSmHandle, 0, vPage);
91   Объявляет — FShadowPhysicalPage pPage = ShadowGetPhysicalPage(PageOffset);
93   Если (pPage.bThisLODValid)
95     Объявляет — FPhysicalPageMetaData MetaData = PhysicalPageMetaData[VSMPhysicalPageAddressToIndex(pPage.PhysicalAddress)];
97     Обновляет PageOverlayCount операцией += с 1
98     Записывает в ResultColor значение lerp(IntToColor(vPage.x + (vPage.y << 10U)), IntToColor(Level.ClipmapLevel), 0.75f)
103 Если (PageOverlayCount > 0)
108 Возвращает ResultColor
```

<a id="sym-930243"></a>

## DebugVisualizeClipmap

Shaders/Private/VirtualShadowMaps/VirtualShadowMapDebug.usf, строка 111 · function

```
float4 DebugVisualizeClipmap(uint2 OutputPixel,int VirtualShadowMapId)
```

AST · строки 111–132

```
114 Объявляет — uint SquareDomainDim = min(DebugTargetWidth, DebugTargetHeight) - BorderWidth * 2U;
117 Если (any(or(OutputPixel < BorderWidth, OutputPixel >(SquareDomainDim + BorderWidth))))
119   Возвращает float4(0, 0, 0, 0)
123 Объявляет — float2 PixelUV = float2(OutputPixel - BorderWidth) / float(SquareDomainDim);
125 Объявляет — FVirtualShadowMapProjectionShaderData ProjectionData = GetVirtualShadowMapProjectionData(FVirtualShadowMapHandle::MakeFromId(VirtualShadowMapId));
126 Если (ProjectionData.LightType != LIGHT_TYPE_DIRECTIONAL)
128   Возвращает float4(0, 0, 0, 0)
131 Возвращает float4(DebugVisualizeClipmap(PixelUV, ProjectionData), 1.0)
```

<a id="sym-930244"></a>

## FVirtualShadowMapHandle::MakeFromId

Shaders/Private/VirtualShadowMaps/VirtualShadowMapHandle.ush, строка 15 · function

```
FVirtualShadowMapHandle FVirtualShadowMapHandle::MakeFromId(uint VirtualShadowMapId)
```

AST · строки 15–21

```
17 Объявляет — FVirtualShadowMapHandle Result;
18 Записывает в Result.Id значение VirtualShadowMapId
19 Записывает в Result.bIsSinglePageSM значение VirtualShadowMapId < uint(VSM_MAX_SINGLE_PAGE_SHADOW_MAPS)
20 Возвращает Result
```

<a id="sym-930245"></a>

## FVirtualShadowMapHandle::MakeFromIdDirectional

Shaders/Private/VirtualShadowMaps/VirtualShadowMapHandle.ush, строка 23 · function

```
FVirtualShadowMapHandle FVirtualShadowMapHandle::MakeFromIdDirectional(uint VirtualShadowMapId)
```

AST · строки 23–29

```
25 Объявляет — FVirtualShadowMapHandle Result;
26 Записывает в Result.Id значение VirtualShadowMapId
27 Записывает в Result.bIsSinglePageSM значение false
28 Возвращает Result
```

<a id="sym-930246"></a>

## FVirtualShadowMapHandle::MakeFromFullIndex

Shaders/Private/VirtualShadowMaps/VirtualShadowMapHandle.ush, строка 31 · function

```
FVirtualShadowMapHandle FVirtualShadowMapHandle::MakeFromFullIndex(uint FullVirtualShadowMapIndex)
```

AST · строки 31–37

```
33 Объявляет — FVirtualShadowMapHandle Result;
34 Записывает в Result.Id значение FullVirtualShadowMapIndex + VSM_MAX_SINGLE_PAGE_SHADOW_MAPS
35 Записывает в Result.bIsSinglePageSM значение false
36 Возвращает Result
```

<a id="sym-930247"></a>

## FVirtualShadowMapHandle::MakeInvalid

Shaders/Private/VirtualShadowMaps/VirtualShadowMapHandle.ush, строка 39 · function

```
FVirtualShadowMapHandle FVirtualShadowMapHandle::MakeInvalid()
```

AST · строки 39–45

```
41 Объявляет — FVirtualShadowMapHandle Result;
42 Записывает в Result.Id значение 0xFFFFFFFFu
43 Записывает в Result.bIsSinglePageSM значение false
44 Возвращает Result
```

<a id="sym-930248"></a>

## FVirtualShadowMapHandle::MakeOffset

Shaders/Private/VirtualShadowMaps/VirtualShadowMapHandle.ush, строка 50 · function

```
FVirtualShadowMapHandle FVirtualShadowMapHandle::MakeOffset(int Offset)
```

AST · строки 50–59

```
52 Вызывает checkSlow(IsValid())
53 Вызывает checkSlow(int(Id) + Offset >= 0)
55 Объявляет — FVirtualShadowMapHandle Result;
56 Записывает в Result.Id значение uint(int(Id) + Offset)
57 Записывает в Result.bIsSinglePageSM значение bIsSinglePageSM
58 Возвращает Result
```

<a id="sym-930249"></a>

## FVirtualShadowMapHandle::IsValid

Shaders/Private/VirtualShadowMaps/VirtualShadowMapHandle.ush, строка 61 · function

```
bool FVirtualShadowMapHandle::IsValid()
```

AST · строки 61–64

```
63 Возвращает Id != 0xFFFFFFFFu
```

<a id="sym-930250"></a>

## FVirtualShadowMapHandle::IsSinglePage

Shaders/Private/VirtualShadowMaps/VirtualShadowMapHandle.ush, строка 66 · function

```
bool FVirtualShadowMapHandle::IsSinglePage()
```

AST · строки 66–69

```
68 Возвращает bIsSinglePageSM
```

<a id="sym-930251"></a>

## FVirtualShadowMapHandle::GetDataIndex

Shaders/Private/VirtualShadowMaps/VirtualShadowMapHandle.ush, строка 71 · function

```
uint FVirtualShadowMapHandle::GetDataIndex()
```

AST · строки 71–74

```
73 Возвращает Id
```

<a id="sym-930252"></a>

## VirtualShadowMapGetLightsGridHeader

Shaders/Private/VirtualShadowMaps/VirtualShadowMapLightGrid.ush, строка 11 · function

```
FCulledLightsGridHeader VirtualShadowMapGetLightsGridHeader(uint2 PixelPos,float SceneDepth)
```

AST · строки 11–22

```
13 Объявляет — uint EyeIndex = View.StereoPassIndex;
15 Объявляет — uint GridLinearIndex = min(VirtualShadowMap.MaxLightGridEntryIndex, ComputeLightGridCellIndex(PixelPos, SceneDepth, EyeIndex));
16 Объявляет — FCulledLightsGridHeader CulledLightGridHeader = GetCulledLightsGridHeader(GridLinearIndex);
19 Вызывает checkStructuredBufferAccessSlow(VirtualShadowMap.NumCulledLightsGrid, GridLinearIndex)
20 Записывает в CulledLightGridHeader.NumLights значение VirtualShadowMap.NumCulledLightsGrid[GridLinearIndex]
21 Возвращает CulledLightGridHeader
```

<a id="sym-930253"></a>

## VirtualShadowMapGetLocalLightData

Shaders/Private/VirtualShadowMaps/VirtualShadowMapLightGrid.ush, строка 24 · function

```
FLocalLightData VirtualShadowMapGetLocalLightData(FCulledLightsGridHeader GridHeader,uint Index)
```

AST · строки 24–32

```
26 Объявляет — uint EyeIndex = View.StereoPassIndex;
28 Объявляет — const uint ListIndex = GridHeader.DataStartIndex + Index;
29 Вызывает checkStructuredBufferAccessSlow(VirtualShadowMap.LightGridData, ListIndex)
30 Объявляет — const uint LightGridLightIndex = VirtualShadowMap.LightGridData[ListIndex];
31 Возвращает GetLocalLightData(LightGridLightIndex, EyeIndex)
```

<a id="sym-930254"></a>

## GetVirtualShadowMapMaskForLight

Shaders/Private/VirtualShadowMaps/VirtualShadowMapMaskBitsCommon.ush, строка 16 · function

```
float GetVirtualShadowMapMaskForLight(uint4 ShadowMask,uint2 PixelPos,float SceneDepth,int VirtualShadowMapId,float3 TranslatedWorldPosition,inout uint OutLightIndex)
```

AST · строки 16–60

```
25 Объявляет — const uint2 LocalPixelPos = PixelPos.xy - uint2(View.ViewRectMinAndSize.xy);
26 Объявляет — const FCulledLightsGridHeader LightGridHeader = VirtualShadowMapGetLightsGridHeader(LocalPixelPos, SceneDepth);
29 Объявляет — uint LightCount = min(GetPackedShadowMaskMaxLightCount(), LightGridHeader.NumLights);
31 Записывает в OutLightIndex значение 0
32 Цикл — for (; OutLightIndex < LightCount; ++OutLightIndex)
34   Объявляет — const FLocalLightData LightData = VirtualShadowMapGetLocalLightData(LightGridHeader, OutLightIndex);
35   Если (LightData.Internal.VirtualShadowMapId == VirtualShadowMapId)
37     Выходит из ближайшего цикла или switch — break;
41 Объявляет — float LightAttenuation = 1.0f;
42 Если (OutLightIndex < LightCount)
45   Записывает в LightAttenuation значение UnpackShadowMask(ShadowMask, OutLightIndex)
47 Иначе
49   Объявляет — const float StaticBias = 200.0f;
51   Объявляет — FVirtualShadowMapSampleResult VSMResult = SampleVirtualShadowMapLocal( VirtualShadowMapId, TranslatedWorldPosition, StaticBias );
56   Записывает в LightAttenuation значение VSMResult.ShadowFactor
59 Возвращает LightAttenuation
```

<a id="sym-930255"></a>

## GetVirtualShadowMapMaskForLight

Shaders/Private/VirtualShadowMaps/VirtualShadowMapMaskBitsCommon.ush, строка 62 · function

```
float GetVirtualShadowMapMaskForLight(uint4 ShadowMask,uint2 PixelPos,float SceneDepth,int VirtualShadowMapId,float3 TranslatedWorldPosition)
```

AST · строки 62–71

```
69 Объявляет — uint OutDummyLightIndex = 0;
70 Возвращает GetVirtualShadowMapMaskForLight(ShadowMask, PixelPos, SceneDepth, VirtualShadowMapId, TranslatedWorldPosition, OutDummyLightIndex)
```

<a id="sym-930256"></a>

## CalcLog2LevelDimsPages

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 72 · function

```
uint CalcLog2LevelDimsPages(uint Level)
```

AST · строки 72–75

```
74 Возвращает VSM_LOG2_LEVEL0_DIM_PAGES_XY - Level
```

<a id="sym-930257"></a>

## CalcLevelDimsPages

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 77 · function

```
uint CalcLevelDimsPages(uint Level)
```

AST · строки 77–80

```
79 Возвращает 1u << CalcLog2LevelDimsPages( Level )
```

<a id="sym-930258"></a>

## CalcLevelDimsTexels

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 82 · function

```
uint CalcLevelDimsTexels(uint Level)
```

AST · строки 82–85

```
84 Возвращает uint(VSM_VIRTUAL_MAX_RESOLUTION_XY) >> Level
```

<a id="sym-930259"></a>

## CalcLevelOffsets

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 87 · function

```
uint2 CalcLevelOffsets(uint MipLevel)
```

AST · строки 87–100

```
89 Объявляет — uint2 Result = uint2(0u, 0u);
90 Если (MipLevel > 0u)
93   Обновляет Result.y операцией += с VSM_LEVEL0_DIM_PAGES_XY
95   Объявляет — uint MaxMask = (1u << (VSM_MAX_MIP_LEVELS - 1)) - 1u;
96   Объявляет — uint StartBit = VSM_MAX_MIP_LEVELS - MipLevel;
97   Обновляет Result.x операцией += с MaxMask & (MaxMask << StartBit)
99 Возвращает Result
```

<a id="sym-930260"></a>

## FVirtualSMLevelOffset::GetPacked

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 107 · function

```
uint FVirtualSMLevelOffset::GetPacked()
```

AST · строки 107–110

```
109 Возвращает (LevelTexelOffset.x << 16u) | LevelTexelOffset.y
```

<a id="sym-930261"></a>

## FVirtualSMLevelOffset::Unpack

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 112 · function

```
FVirtualSMLevelOffset FVirtualSMLevelOffset::Unpack(uint PackedLevelOffset)
```

AST · строки 112–120

```
114 Объявляет — FVirtualSMLevelOffset Result;
115 Записывает в Result.LevelTexelOffset.x значение PackedLevelOffset >> 16u
116 Записывает в Result.LevelTexelOffset.y значение PackedLevelOffset & 0xFFFFu
118 Записывает в Result.bIsSinglePageSM значение all(Result.LevelTexelOffset < VSM_PAGE_SIZE)
119 Возвращает Result
```

<a id="sym-930262"></a>

## CalcPageTableLevelOffset

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 127 · function

```
FVirtualSMLevelOffset CalcPageTableLevelOffset(FVirtualShadowMapHandle VirtualShadowMapHandle,uint MipLevel)
```

AST · строки 127–147

```
129 Объявляет — FVirtualSMLevelOffset Result;
130 Записывает в Result.bIsSinglePageSM значение VirtualShadowMapHandle.IsSinglePage()
131 Если (Result.bIsSinglePageSM)
134   Записывает в Result.LevelTexelOffset.y значение VirtualShadowMapHandle.Id >> VSM_LOG2_PAGE_SIZE
135   Записывает в Result.LevelTexelOffset.x значение VirtualShadowMapHandle.Id & VSM_PAGE_SIZE_MASK
137 Иначе
140   Объявляет — uint FullId = uint(VirtualShadowMapHandle.Id - VSM_MAX_SINGLE_PAGE_SHADOW_MAPS) + 1u;
141   Записывает в Result.LevelTexelOffset.y значение (FullId >> VirtualShadowMap.PageTableRowShift) * VSM_PAGE_TABLE_TEX2D_SIZE_Y
142   Записывает в Result.LevelTexelOffset.x значение (FullId & VirtualShadowMap.PageTableRowMask) * VSM_PAGE_TABLE_TEX2D_SIZE_X
144   Обновляет Result.LevelTexelOffset операцией += с CalcLevelOffsets(MipLevel)
146 Возвращает Result
```

<a id="sym-930263"></a>

## CalcPageTableLevelOffset

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 152 · function

```
FVirtualSMLevelOffset CalcPageTableLevelOffset(int VirtualShadowMapId,uint MipLevel)
```

AST · строки 152–155

```
154 Возвращает CalcPageTableLevelOffset(FVirtualShadowMapHandle::MakeFromId(VirtualShadowMapId), MipLevel)
```

<a id="sym-930264"></a>

## CalcPageOffsetInFullLevel

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 157 · function

```
uint2 CalcPageOffsetInFullLevel(uint Level,uint2 PageAddress)
```

AST · строки 157–160

```
159 Возвращает PageAddress
```

<a id="sym-930265"></a>

## FVSMPageOffset::GetResourceAddress

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 170 · function

```
uint2 FVSMPageOffset::GetResourceAddress()
```

AST · строки 170–173

```
172 Возвращает TexelAddress
```

<a id="sym-930266"></a>

## FVSMPageOffset::GetPacked

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 175 · function

```
uint FVSMPageOffset::GetPacked()
```

AST · строки 175–178

```
177 Возвращает (TexelAddress.x << 16u) | TexelAddress.y
```

<a id="sym-930267"></a>

## FVSMPageOffset::Unpack

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 180 · function

```
FVSMPageOffset FVSMPageOffset::Unpack(uint Packed)
```

AST · строки 180–186

```
182 Объявляет — FVSMPageOffset Result;
183 Записывает в Result.TexelAddress.x значение Packed >> 16u
184 Записывает в Result.TexelAddress.y значение Packed & 0xFFFFu
185 Возвращает Result
```

<a id="sym-930268"></a>

## CalcPageOffset

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 192 · function

```
FVSMPageOffset CalcPageOffset(FVirtualSMLevelOffset LevelOffset,uint Level,uint2 PageAddress)
```

AST · строки 192–204

```
195 Объявляет — FVSMPageOffset Result;
196 Записывает в Result.TexelAddress значение LevelOffset.LevelTexelOffset
198 Если (!LevelOffset.bIsSinglePageSM)
200   Обновляет Result.TexelAddress операцией += с CalcPageOffsetInFullLevel(Level, PageAddress)
203 Возвращает Result
```

<a id="sym-930269"></a>

## CalcPageOffset

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 206 · function

```
FVSMPageOffset CalcPageOffset(FVirtualShadowMapHandle VirtualShadowMapHandle,uint Level,uint2 PageAddress)
```

AST · строки 206–210

```
208 Объявляет — FVirtualSMLevelOffset LevelOffset = CalcPageTableLevelOffset(VirtualShadowMapHandle, Level);
209 Возвращает CalcPageOffset(LevelOffset, Level, PageAddress)
```

<a id="sym-930270"></a>

## CalcPageOffset

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 212 · function

```
FVSMPageOffset CalcPageOffset(int VirtualShadowMapId,uint Level,uint2 PageAddress)
```

AST · строки 212–215

```
214 Возвращает CalcPageOffset(FVirtualShadowMapHandle::MakeFromId(VirtualShadowMapId), Level, PageAddress)
```

<a id="sym-930271"></a>

## IsVirtualShadowMapPageAddressValid

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 217 · function

```
bool IsVirtualShadowMapPageAddressValid(int2 PageAddress,uint Level)
```

AST · строки 217–220

```
219 Возвращает (all(PageAddress >= 0) && all(PageAddress < CalcLevelDimsPages(Level)))
```

<a id="sym-930272"></a>

## VSMPhysicalPageAddressToIndex

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 223 · function

```
uint VSMPhysicalPageAddressToIndex(uint2 PhysicalPageAddress)
```

AST · строки 223–226

```
225 Возвращает (PhysicalPageAddress.y << VirtualShadowMap.PhysicalPageRowShift) + PhysicalPageAddress.x
```

<a id="sym-930273"></a>

## VSMPhysicalIndexToPageAddress

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 228 · function

```
uint2 VSMPhysicalIndexToPageAddress(uint PageIndex)
```

AST · строки 228–234

```
230 Объявляет — uint2 PageAddress;
231 Записывает в PageAddress.x значение PageIndex & VirtualShadowMap.PhysicalPageRowMask
232 Записывает в PageAddress.y значение PageIndex >> VirtualShadowMap.PhysicalPageRowShift
233 Возвращает PageAddress
```

<a id="sym-930274"></a>

## ShadowEncodePageTable

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 261 · function

```
uint ShadowEncodePageTable(uint2 PhysicalAddress,bool bValidForRendering,bool bIsSecondaryRequest)
```

AST · строки 261–269

```
263 Возвращает (PhysicalAddress.y << 10) | (PhysicalAddress.x) | (bValidForRendering ? (VSM_PHYSICAL_PAGE_ANY_MIP_VALID_FLAG | VSM_PHYSICAL_PAGE_VALID_FOR_RENDERING_FLAG) : (VSM_PHYSICAL_PAGE_ANY_MIP_VALID_FLAG)) | (bIsSecondaryRequest ? VSM_PHYSICAL_PAGE_SECONDARY_REQUEST_FLAG : 0u)
```

<a id="sym-930275"></a>

## ShadowEncodePageTable

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 270 · function

```
uint ShadowEncodePageTable(uint2 PhysicalAddress,uint LODOffset)
```

AST · строки 270–275

```
274 Возвращает VSM_PHYSICAL_PAGE_ANY_MIP_VALID_FLAG | (LODOffset << 20) | (PhysicalAddress.y << 10) | (PhysicalAddress.x)
```

<a id="sym-930276"></a>

## ShadowDecodePageTable

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 277 · function

```
FShadowPhysicalPage ShadowDecodePageTable(uint Value)
```

AST · строки 277–287

```
279 Объявляет — FShadowPhysicalPage Result;
280 Записывает в Result.PhysicalAddress значение uint2(Value & 0x3FFu, (Value >> 10u) & 0x3FFu)
281 Записывает в Result.LODOffset значение (Value >> 20u) & 0x3Fu
282 Записывает в Result.bAnyLODValid значение (Value & VSM_PHYSICAL_PAGE_ANY_MIP_VALID_FLAG) != 0u
283 Записывает в Result.bIsSecondaryRequest значение (Value & VSM_PHYSICAL_PAGE_SECONDARY_REQUEST_FLAG) != 0u
284 Записывает в Result.bThisLODValidForRendering значение (Value & VSM_PHYSICAL_PAGE_VALID_FOR_RENDERING_FLAG) != 0u
285 Записывает в Result.bThisLODValid значение Result.bAnyLODValid && Result.LODOffset == 0u
286 Возвращает Result
```

<a id="sym-930277"></a>

## ShadowGetPhysicalPage

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 289 · function

```
FShadowPhysicalPage ShadowGetPhysicalPage(FVSMPageOffset VSMPageOffset,Texture2D<uint> InPageTable)
```

AST · строки 289–292

```
291 Возвращает ShadowDecodePageTable(InPageTable[VSMPageOffset.GetResourceAddress()])
```

<a id="sym-930278"></a>

## ShadowGetPhysicalPage

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 294 · function

```
FShadowPhysicalPage ShadowGetPhysicalPage(FVSMPageOffset VSMPageOffset)
```

Возвращает результат ShadowGetPhysicalPage с аргументами VSMPageOffset, VirtualShadowMap.PageTable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–297

```
296 Возвращает ShadowGetPhysicalPage(VSMPageOffset, VirtualShadowMap.PageTable)
```

<a id="sym-930279"></a>

## VirtualShadowMapGetPageFlag

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 299 · function

```
uint VirtualShadowMapGetPageFlag(FVSMPageOffset VSMPageOffset)
```

AST · строки 299–302

```
301 Возвращает VirtualShadowMap.PageFlags[VSMPageOffset.GetResourceAddress()]
```

<a id="sym-930280"></a>

## VirtualToPhysicalTexelBase

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 305 · function

```
FShadowPhysicalPage VirtualToPhysicalTexelBase(FVirtualSMLevelOffset PageTableLevelOffset,uint Level,uint2 VirtualTexelAddress,inout uint2 PhysicalTexelAddress)
```

AST · строки 305–313

```
307 Объявляет — uint VPageX = VirtualTexelAddress.x >> VSM_LOG2_PAGE_SIZE;
308 Объявляет — uint VPageY = VirtualTexelAddress.y >> VSM_LOG2_PAGE_SIZE;
310 Объявляет — FShadowPhysicalPage PhysicalPageEntry = ShadowGetPhysicalPage(CalcPageOffset(PageTableLevelOffset, Level, uint2(VPageX, VPageY)));
311 Записывает в PhysicalTexelAddress значение PhysicalPageEntry.PhysicalAddress * VSM_PAGE_SIZE + (VirtualTexelAddress & VSM_PAGE_SIZE_MASK)
312 Возвращает PhysicalPageEntry
```

<a id="sym-930281"></a>

## VirtualToPhysicalTexelForRendering

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 316 · function

```
bool VirtualToPhysicalTexelForRendering(FVirtualSMLevelOffset PageTableLevelOffset,uint Level,uint2 VirtualTexelAddress,inout uint2 PhysicalTexelAddress)
```

AST · строки 316–319

```
318 Возвращает VirtualToPhysicalTexelBase(PageTableLevelOffset, Level, VirtualTexelAddress, PhysicalTexelAddress).bThisLODValidForRendering
```

<a id="sym-930282"></a>

## VirtualToPhysicalTexel

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 322 · function

```
bool VirtualToPhysicalTexel(FVirtualSMLevelOffset PageTableLevelOffset,uint Level,uint2 VirtualTexelAddress,inout uint2 PhysicalTexelAddress)
```

AST · строки 322–325

```
324 Возвращает VirtualToPhysicalTexelBase(PageTableLevelOffset, Level, VirtualTexelAddress, PhysicalTexelAddress).bThisLODValid
```

<a id="sym-930283"></a>

## VirtualToPhysicalTexel

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 327 · function

```
bool VirtualToPhysicalTexel(FVirtualShadowMapHandle VirtualShadowMapHandle,uint Level,uint2 VirtualTexelAddress,inout uint2 PhysicalTexelAddress)
```

AST · строки 327–330

```
329 Возвращает VirtualToPhysicalTexel(CalcPageTableLevelOffset(VirtualShadowMapHandle, Level), Level, VirtualTexelAddress, PhysicalTexelAddress)
```

<a id="sym-930284"></a>

## VirtualToPhysicalPage

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 332 · function

```
bool VirtualToPhysicalPage(FVirtualSMLevelOffset PageTableLevelOffset,uint Level,int2 VirtualPageAddress,inout uint2 PhysicalPageAddress)
```

AST · строки 332–345

```
334 Если (any(VirtualPageAddress < 0) || any(VirtualPageAddress >= (VSM_LEVEL0_DIM_PAGES_XY >> Level)))
336   Возвращает false
339 Объявляет — FShadowPhysicalPage PhysicalPageEntry = ShadowGetPhysicalPage(CalcPageOffset(PageTableLevelOffset, Level, uint2(VirtualPageAddress)));
340 Если (PhysicalPageEntry.bThisLODValid)
342   Записывает в PhysicalPageAddress значение PhysicalPageEntry.PhysicalAddress
344 Возвращает (PhysicalPageEntry.bThisLODValid)
```

<a id="sym-930285"></a>

## ShadowVirtualToPhysicalUV

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 357 · function

```
FShadowPageTranslationResult ShadowVirtualToPhysicalUV(FVirtualShadowMapHandle VirtualShadowMapHandle,float2 ShadowMapUV,uint MinMipLevel)
```

AST · строки 357–371

```
359 Объявляет — uint2 vPage = uint2(ShadowMapUV * VSM_LEVEL0_DIM_PAGES_XY);
360 Объявляет — FShadowPhysicalPage PhysicalPageEntry = ShadowGetPhysicalPage(CalcPageOffset(VirtualShadowMapHandle, MinMipLevel, vPage >> MinMipLevel));
362 Объявляет — FShadowPageTranslationResult Result;
363 Записывает в Result.bValid значение PhysicalPageEntry.bAnyLODValid
364 Записывает в Result.LODOffset значение VirtualShadowMapHandle.IsSinglePage() ? (VSM_MAX_MIP_LEVELS - 1U) : (PhysicalPageEntry.LODOffset + MinMipLevel)
366 Записывает в Result.VirtualTexelAddressFloat значение ShadowMapUV * float(CalcLevelDimsTexels(Result.LODOffset))
367 Записывает в Result.VirtualTexelAddress значение uint2(Result.VirtualTexelAddressFloat)
368 Записывает в Result.PhysicalTexelAddress значение PhysicalPageEntry.PhysicalAddress * VSM_PAGE_SIZE + (Result.VirtualTexelAddress & VSM_PAGE_SIZE_MASK)
370 Возвращает Result
```

<a id="sym-930286"></a>

## PackPageInfo

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 379 · function

```
uint PackPageInfo(FPageInfo PageInfo)
```

AST · строки 379–385

```
382 Возвращает PageInfo.ViewId | (PageInfo.bStaticPage ? (1U << 16) : 0U)
```

<a id="sym-930287"></a>

## UnpackPageInfo

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 387 · function

```
FPageInfo UnpackPageInfo(uint PackedData)
```

AST · строки 387–393

```
389 Объявляет — FPageInfo PageInfo;
390 Записывает в PageInfo.ViewId значение PackedData & 0xFFFF
391 Записывает в PageInfo.bStaticPage значение ((PackedData >> 16) & 0x1) != 0
392 Возвращает PageInfo
```

<a id="sym-930288"></a>

## GetVirtualShadowMapStaticArrayIndex

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 395 · function

```
uint GetVirtualShadowMapStaticArrayIndex()
```

AST · строки 395–398

```
397 Возвращает VirtualShadowMap.StaticCachedArrayIndex
```

<a id="sym-930289"></a>

## GetVirtualShadowMapHZBArrayIndex

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 400 · function

```
uint GetVirtualShadowMapHZBArrayIndex(bool bUseStaticOcclusion)
```

Возвращает результат select с аргументами bUseStaticOcclusion, VirtualShadowMap.StaticHZBArrayIndex, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–403

```
402 Возвращает select(bUseStaticOcclusion, VirtualShadowMap.StaticHZBArrayIndex, 0)
```

<a id="sym-930290"></a>

## GatherPageTable

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 406 · function

```
uint4 GatherPageTable(Texture2D<uint> PageTableTexture,uint2 TexelCoord,uint HMipLevel,float2 UVScaleFactor)
```

AST · строки 406–424

```
408 Объявляет — uint2 TexelCoordMip = TexelCoord >> HMipLevel;
409 Ветка препроцессора — #if COMPILER_SUPPORTS_GATHER_LOD_RED
411   Объявляет — float MipScale = float(1U << HMipLevel);
412   Объявляет — float2 UV = float2(TexelCoordMip + uint2(1U, 1U)) * MipScale * UVScaleFactor;
413   Объявляет — uint4 Result2x2 = PageTableTexture.GatherLODRed(VirtualShadowMap.PageTableSampler, UV, HMipLevel);
414   Ветка препроцессора — #else
415     Объявляет — uint4 TexelRectMip = uint4(TexelCoordMip.xy, TexelCoordMip.xy + uint2(1U, 1U));
416     Объявляет — uint4 Result2x2 = uint4( PageTableTexture.Load(uint3(TexelRectMip.xw, HMipLevel)), // (-, +) PageTableTexture.Load(uint3(TexelRectMip.zw, HMipLevel)), // (+, +) PageTableTexture.Load(uint3(TexelRectMip.zy, HMipLevel)), // (+, -) PageTableTexture.Load(uint3(TexelRectMip.xy, HMipLevel)) // (-, -) );
423 Возвращает Result2x2
```

<a id="sym-930291"></a>

## GatherPageTableRW

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageAccessCommon.ush, строка 426 · function

```
uint4 GatherPageTableRW(RWTexture2D<uint> PageTableTexture,uint2 TexelCoord)
```

AST · строки 426–436

```
428 Объявляет — uint4 TexelRect = uint4(TexelCoord.xy, TexelCoord.xy + uint2(1U, 1U));
429 Объявляет — uint4 Result2x2 = uint4( PageTableTexture[TexelRect.xw], // (-, +) PageTableTexture[TexelRect.zw], // (+, +) PageTableTexture[TexelRect.zy], // (+, -) PageTableTexture[TexelRect.xy] // (-, -) );
435 Возвращает Result2x2
```

<a id="sym-930292"></a>

## ShouldMaterialInvalidateShadowCache

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageCacheCommon.ush, строка 11 · function

```
bool ShouldMaterialInvalidateShadowCache(FPrimitiveSceneData PrimitiveData,bool bEnableWPO)
```

AST · строки 11–21

```
14 Объявляет — bool bInvalidate = bEnableWPO;
16 Обновляет bInvalidate операцией |= с ((PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_HAS_ALWAYS_EVALUATE_WPO_MATERIALS) != 0u)
18 Обновляет bInvalidate операцией &= с ((PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_DISABLE_MATERIAL_INVALIDATIONS) == 0u)
20 Возвращает bInvalidate
```

<a id="sym-930293"></a>

## VirtualShadowMapIsWPOAllowed

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageCacheCommon.ush, строка 26 · function

```
bool VirtualShadowMapIsWPOAllowed(FPrimitiveSceneData PrimitiveData,FVirtualShadowMapHandle VirtualShadowMapHandle)
```

AST · строки 26–44

```
29 Если ((PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_HAS_ALWAYS_EVALUATE_WPO_MATERIALS) != 0u)
31   Возвращает true
34 Объявляет — bool bEvaluateWPO = (PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_EVALUATE_WORLD_POSITION_OFFSET) != 0u;
35 Объявляет — bool bWPODisableDistance = (PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_WPO_DISABLE_DISTANCE) != 0u;
36 Если (bEvaluateWPO && bWPODisableDistance && VirtualShadowMapHandle.IsValid())
38   Объявляет — FVirtualShadowMapProjectionShaderData ProjectionData = GetVirtualShadowMapProjectionData(VirtualShadowMapHandle);
40   Возвращает ProjectionData.ClipmapLevelWPODistanceDisabledThresholdSquared <= PrimitiveData.InstanceWPODisableDistanceSquared
43 Возвращает bEvaluateWPO
```

<a id="sym-930294"></a>

## VirtualShadowMapIsWPOAllowed

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageCacheCommon.ush, строка 46 · function

```
bool VirtualShadowMapIsWPOAllowed(FPrimitiveSceneData PrimitiveData,int VirtualShadowMapId)
```

AST · строки 46–49

```
48 Возвращает VirtualShadowMapIsWPOAllowed(PrimitiveData, FVirtualShadowMapHandle::MakeFromId(VirtualShadowMapId))
```

<a id="sym-930295"></a>

## GetCachePrimitiveAsDynamic

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageCacheCommon.ush, строка 51 · function

```
bool GetCachePrimitiveAsDynamic(uint PersistentPrimitiveIndex)
```

AST · строки 51–62

```
54 Если (PersistentPrimitiveIndex >= GetSceneData().MaxPersistentPrimitiveIndex)
56   Возвращает true
59 Объявляет — uint PrimitiveIdWordOffset = PersistentPrimitiveIndex / 32U;
60 Объявляет — uint PrimitiveIdWordMask = 1U << (PersistentPrimitiveIndex % 32U);
61 Возвращает (VirtualShadowMap.CachePrimitiveAsDynamic[PrimitiveIdWordOffset] & PrimitiveIdWordMask) != 0
```

<a id="sym-930296"></a>

## GetCacheInstanceAsDynamic

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageCacheCommon.ush, строка 64 · function

```
bool GetCacheInstanceAsDynamic(uint InstanceId,int SceneRendererPrimaryViewId)
```

AST · строки 64–75

```
66 Объявляет — uint WordOffset = InstanceId / 32U;
67 Объявляет — uint WordMask = 1U << (InstanceId % 32U);
68 Ветка препроцессора — #if USE_GLOBAL_GPU_SCENE_DATA
70   Возвращает false
71   Ветка препроцессора — #else
72     Объявляет — uint ViewWordOffset = Scene.VSMCache.InstanceStateViewWordStride * SceneRendererPrimaryViewId * 2;
73     Возвращает (Scene.VSMCache.CacheInstanceAsDynamic[ViewWordOffset + WordOffset] & WordMask) != 0
```

<a id="sym-930297"></a>

## GetCacheTransitioned

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageCacheCommon.ush, строка 80 · function

```
bool GetCacheTransitioned(uint InstanceId,int SceneRendererPrimaryViewId)
```

AST · строки 80–92

```
82 Объявляет — uint WordOffset = InstanceId / 32U;
83 Объявляет — uint WordMask = 1U << (InstanceId % 32U);
84 Ветка препроцессора — #if USE_GLOBAL_GPU_SCENE_DATA
86   Возвращает false
87   Ветка препроцессора — #else
89     Объявляет — uint ViewWordOffset = Scene.VSMCache.InstanceStateViewWordStride * SceneRendererPrimaryViewId * 2 + Scene.VSMCache.InstanceStateViewWordStride;
90     Возвращает (Scene.VSMCache.CacheInstanceAsDynamic[ViewWordOffset + WordOffset] & WordMask) != 0
```

<a id="sym-930298"></a>

## ShouldCacheInstanceAsStatic

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageCacheCommon.ush, строка 94 · function

```
bool ShouldCacheInstanceAsStatic(uint InstanceId,bool bViewUncached,bool bAllowWPO,int SceneRendererPrimaryViewId)
```

AST · строки 94–122

```
96 Если (bViewUncached)
98   Возвращает false
101 Объявляет — FInstanceSceneData InstanceData = GetInstanceSceneDataUnchecked(InstanceId);
102 Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveData(InstanceData.PrimitiveId);
104 Если (ShouldMaterialInvalidateShadowCache(PrimitiveData, bAllowWPO))
106   Возвращает false
111 Если (GetCachePrimitiveAsDynamic(PrimitiveData.PersistentPrimitiveIndex))
113   Возвращает false
116 Если (GetCacheInstanceAsDynamic(InstanceId, SceneRendererPrimaryViewId))
118   Возвращает false
121 Возвращает true
```

<a id="sym-930299"></a>

## MipMask8x4

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageManagement.usf, строка 21 · function

```
uint MipMask8x4(uint2 Mask2x1)
```

AST · строки 21–47

```
24 Объявляет — uint Packed = Mask2x1.x | (Mask2x1.y << 16u);
27 Обновляет Packed операцией |= с Packed >> 4u
29 Обновляет Packed операцией |= с Packed >> 1u
31 Обновляет Packed операцией &= с 0x5050505u
35 Обновляет Packed операцией |= с Packed >> 1u
36 Обновляет Packed операцией &= с 0x3030303u
39 Обновляет Packed операцией |= с Packed >> 4u
42 Обновляет Packed операцией |= с Packed >> 14u
45 Обновляет Packed операцией &= с 0xFFu
46 Возвращает Packed
```

<a id="sym-930300"></a>

## MipMask8x8

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageManagement.usf, строка 50 · function

```
uint MipMask8x8(uint4 Mask2x2)
```

AST · строки 50–62

```
58 Объявляет — uint Result = (MipMask8x4(uint2(Mask2x2.x, Mask2x2.y)) << 8u) | MipMask8x4(uint2(Mask2x2.w, Mask2x2.z));
61 Возвращает Result
```

<a id="sym-930301"></a>

## MipMask4x4

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageManagement.usf, строка 65 · function

```
uint MipMask4x4(uint Mask4x4,uint2 FracPos)
```

AST · строки 65–72

```
68 Объявляет — uint Mask2x2 = MipMask8x4(uint2(Mask4x4, 0u)) & 0x33u;
69 Объявляет — uint Shift = FracPos.y * 8u + FracPos.x * 2u;
70 Объявляет — uint Res4x4 = Mask2x2 << Shift;
71 Возвращает Res4x4
```

<a id="sym-930302"></a>

## ProcessMipLevel

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageManagement.usf, строка 97 · function

```
bool ProcessMipLevel(RWTexture2D<uint> OutPageFlagMip,uint Flag,FVSMPageOffset PageOffset,uint HMipLevel)
```

AST · строки 97–106

```
100 Объявляет — uint2 MipTexelAddress = PageOffset.TexelAddress >> HMipLevel;
102 Объявляет — uint PreviousValue = 0;
103 Вызывает InterlockedOr(OutPageFlagMip[MipTexelAddress], Flag, PreviousValue)
105 Возвращает PreviousValue == Flag
```

<a id="sym-930303"></a>

## IntersectMask8x8

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageManagement.usf, строка 109 · function

```
bool IntersectMask8x8(uint4 Mask2x2,uint2 Min,uint2 Max)
```

AST · строки 109–142

```
116 Объявляет — uint NumXBits8 = Max.x - Min.x + 1u;
117 Объявляет — uint XMask8 = BitFieldMaskU32(NumXBits8, Min.x);
119 Объявляет — uint XMaskLow = XMask8 & 0xFu;
120 Объявляет — uint XMaskHigh = XMask8 >> 4u;
123 Объявляет — uint MaxY4 = Max.y << 2u;
124 Объявляет — uint MinY4 = Min.y << 2u;
125 Объявляет — uint NumYBits = MaxY4 - MinY4 + 1u;
126 Объявляет — uint YMask8 = BitFieldMaskU32(NumYBits, MinY4);
127 Объявляет — uint RowMultLow = 0x1111u & YMask8;
128 Объявляет — uint RowMultHigh = 0x1111u & (YMask8 >> 16u);
132 Объявляет — uint4 TestMask;
133 Записывает в TestMask.w значение XMaskLow * RowMultLow
134 Записывает в TestMask.x значение XMaskLow * RowMultHigh
135 Записывает в TestMask.z значение XMaskHigh * RowMultLow
136 Записывает в TestMask.y значение XMaskHigh * RowMultHigh
138 Возвращает (Mask2x2.x & TestMask.x) != 0u || (Mask2x2.y & TestMask.y) != 0u || (Mask2x2.z & TestMask.z) != 0u || (Mask2x2.w & TestMask.w) != 0u
```

<a id="sym-930304"></a>

## ProcessMaskMip4x4

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageManagement.usf, строка 145 · function

```
void ProcessMaskMip4x4(RWTexture2D<uint> OutPageReceiverMaskMip,inout uint Mask4x4,inout uint2 MaskAddress)
```

AST · строки 145–151

```
147 Записывает в Mask4x4 значение MipMask4x4(Mask4x4, MaskAddress & 1u)
148 Записывает в MaskAddress значение MaskAddress >> 1u
149 Объявляет — uint PrevMask = 0u;
150 Вызывает InterlockedOr(OutPageReceiverMaskMip[MaskAddress], Mask4x4, PrevMask)
```

<a id="sym-930305"></a>

## GatherReceiverMask

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageManagement.usf, строка 154 · function

```
uint4 GatherReceiverMask(uint2 TexelCoord)
```

Возвращает результат GatherPageTable с аргументами InPageReceiverMasks, TexelCoord, 0u, VirtualShadowMap.PageReceiverMaskTextureSizeInvSize.zw. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает GatherPageTable(InPageReceiverMasks, TexelCoord, 0u, VirtualShadowMap.PageReceiverMaskTextureSizeInvSize.zw)
```

<a id="sym-930306"></a>

## InterlockedOr

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageManagement.usf, строка 252 · prototype

```
InterlockedOr(OutPageReceiverMaskMips_0[MaskAddress],Mask4x4,PreviousMask4x4)
```

Вхождение вызова · строки 252–252

```
252 В теле другой функции вызывается InterlockedOr(OutPageReceiverMaskMips_0[MaskAddress], Mask4x4, PreviousMask4x4). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930307"></a>

## ProcessMaskMip4x4

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageManagement.usf, строка 256 · prototype

```
ProcessMaskMip4x4(OutPageReceiverMaskMips_1,Mask4x4,MaskAddress)
```

Комментарий исходника

```
2. propagate upwards, at this point it is all self-similar as we shrink a 4x4 -> 2x2 word and store back
```

<a id="sym-930308"></a>

## ProcessMaskMip4x4

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageManagement.usf, строка 257 · prototype

```
ProcessMaskMip4x4(OutPageReceiverMaskMips_2,Mask4x4,MaskAddress)
```

Вхождение вызова · строки 257–257

```
257 В теле другой функции вызывается ProcessMaskMip4x4(OutPageReceiverMaskMips_2, Mask4x4, MaskAddress). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930309"></a>

## ProcessMaskMip4x4

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageManagement.usf, строка 258 · prototype

```
ProcessMaskMip4x4(OutPageReceiverMaskMips_3,Mask4x4,MaskAddress)
```

Вхождение вызова · строки 258–258

```
258 В теле другой функции вызывается ProcessMaskMip4x4(OutPageReceiverMaskMips_3, Mask4x4, MaskAddress). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930310"></a>

## ProcessMaskMip4x4

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageManagement.usf, строка 259 · prototype

```
ProcessMaskMip4x4(OutPageReceiverMaskMips_4,Mask4x4,MaskAddress)
```

Вхождение вызова · строки 259–259

```
259 В теле другой функции вызывается ProcessMaskMip4x4(OutPageReceiverMaskMips_4, Mask4x4, MaskAddress). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930311"></a>

## ProcessMaskMip4x4

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageManagement.usf, строка 260 · prototype

```
ProcessMaskMip4x4(OutPageReceiverMaskMips_5,Mask4x4,MaskAddress)
```

Вхождение вызова · строки 260–260

```
260 В теле другой функции вызывается ProcessMaskMip4x4(OutPageReceiverMaskMips_5, Mask4x4, MaskAddress). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930312"></a>

## ProcessMaskMip4x4

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageManagement.usf, строка 261 · prototype

```
ProcessMaskMip4x4(OutPageReceiverMaskMips_6,Mask4x4,MaskAddress)
```

Вхождение вызова · строки 261–261

```
261 В теле другой функции вызывается ProcessMaskMip4x4(OutPageReceiverMaskMips_6, Mask4x4, MaskAddress). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930313"></a>

## FMappedMipPropagator::Run

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageManagement.usf, строка 273 · function

```
void FMappedMipPropagator::Run(FPerPageDispatchSetup Setup)
```

AST с фрагментами · строки 273–384

```
275 Если (Setup.VirtualShadowMapHandle.IsSinglePage())
277   Завершает вызов без значения
280 Объявляет — FVirtualShadowMapProjectionShaderData ProjectionData = GetVirtualShadowMapProjectionData(Setup.VirtualShadowMapHandle);
282 Если (ProjectionData.LightType == LIGHT_TYPE_DIRECTIONAL)
284   Объявляет — const uint NumLevel0Entries = VSM_LEVEL0_DIM_PAGES_XY * VSM_LEVEL0_DIM_PAGES_XY;
285   Объявляет — uint LoopEndXY = Setup.GetLoopEnd(0);
286   Цикл — for (uint PageY = Setup.LoopStart.y; PageY < LoopEndXY; PageY += Setup.LoopStride)
288     Цикл — for (uint PageX = Setup.LoopStart.x; PageX < LoopEndXY; PageX += Setup.LoopStride)
290       Объявляет — uint2 Level0Page;
291       Записывает в Level0Page.x значение PageX
292       Записывает в Level0Page.y значение PageY
299       Объявляет — FVSMPageOffset Page0Offset = CalcPageOffset(Setup.VirtualShadowMapHandle, 0, Level0Page);
300       Объявляет — FShadowPhysicalPage pPage0 = ShadowDecodePageTable(OutPageTable[Page0Offset.GetResourceAddress()]);
302       Объявляет — BRANCH if (!pPage0.bThisLODValid)
305       Объявляет — const int OffsetScale = (VSM_LEVEL0_DIM_PAGES_XY >> 2);
306       Объявляет — int2 BaseOffset = OffsetScale * ProjectionData.ClipmapCornerRelativeOffset;
307       Объявляет — int2 BasePage = int2(Level0Page) - BaseOffset;
310       Объявляет — uint RemainingLevels = ProjectionData.ClipmapLevelCountRemaining;
311       Цикл — for (uint ClipmapOffset = 1; ClipmapOffset < RemainingLevels; ++ClipmapOffset)
313         Объявляет — FVirtualShadowMapHandle ClipmapLevelHandle = Setup.VirtualShadowMapHandle.MakeOffset(int(ClipmapOffset));
314         Объявляет — FVirtualShadowMapProjectionShaderData LevelProjectionData = GetVirtualShadowMapProjectionData(ClipmapLevelHandle);
315         Объявляет — int2 LevelOffset = OffsetScale * LevelProjectionData.ClipmapCornerRelativeOffset;
317         Объявляет — int2 LevelPage = (BasePage + (LevelOffset << ClipmapOffset)) >> ClipmapOffset;
318         Если (IsVirtualShadowMapPageAddressValid(LevelPage, 0))
320           Объявляет — FVSMPageOffset LevelPageOffset = CalcPageOffset(ClipmapLevelHandle, 0, uint2(LevelPage));
321           Объявляет — FShadowPhysicalPage pPage = ShadowDecodePageTable(OutPageTable[LevelPageOffset.GetResourceAddress()]);
322           Если (pPage.bThisLODValid)
324             Записывает в OutPageTable[Page0Offset.GetResourceAddress()] значение ShadowEncodePageTable(pPage.PhysicalAddress, ClipmapOffset)
325             Выходит из ближайшего цикла или switch — break;
328         Иначе
337 Иначе
339   Объявляет — int MinLevel = Setup.MipLevelStart;
340   Объявляет — uint LoopEndXY = Setup.GetLoopEnd(MinLevel);
341   Цикл — for (uint PageY = Setup.LoopStart.y; PageY < LoopEndXY; PageY += Setup.LoopStride)
343     Цикл — for (uint PageX = Setup.LoopStart.x; PageX < LoopEndXY; PageX += Setup.LoopStride)
345       Объявляет — uint2 MinLevelPage;
346       Записывает в MinLevelPage.x значение PageX
347       Записывает в MinLevelPage.y значение PageY
350       Объявляет — int MappedPageLevel = -1;
351       Объявляет — uint2 MappedPhysicalAddress = 0;
353       Цикл — for (int Level = (VSM_MAX_MIP_LEVELS - 1); Level >= MinLevel; --Level)
355         Объявляет — int LevelDelta = Level - MinLevel;
356         Объявляет — uint2 vPage = MinLevelPage >> LevelDelta;
357         Объявляет — FVSMPageOffset PageOffset = CalcPageOffset(Setup.VirtualShadowMapHandle, Level, vPage);
358         Объявляет — FShadowPhysicalPage pPage = ShadowDecodePageTable(OutPageTable[PageOffset.GetResourceAddress()]);
360         Объявляет — BRANCH if (pPage.bThisLODValid)
364         Записывает в MappedPageLevel значение Level
365         Записывает в MappedPhysicalAddress значение pPage.PhysicalAddress
367         Объявляет — else if( MappedPageLevel >= 0 )
374         Если (all((vPage << LevelDelta) == MinLevelPage))
376           Объявляет — uint MipOffset = MappedPageLevel - Level;
377           Записывает в OutPageTable[PageOffset.GetResourceAddress()] значение ShadowEncodePageTable(MappedPhysicalAddress, MipOffset)
```

<a id="sym-930314"></a>

## Execute

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageManagement.usf, строка 398 · prototype

```
Setup. Execute(DispatchThreadId,Propagator)
```

Реализация для этой записи пока не установлена.

<a id="sym-930315"></a>

## FRequestPropagator::Run

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageManagement.usf, строка 410 · function

```
void FRequestPropagator::Run(FPerPageDispatchSetup Setup)
```

AST с фрагментами · строки 410–495

```
412 Если (Setup.VirtualShadowMapHandle.IsSinglePage())
414   Завершает вызов без значения
417 Объявляет — FVirtualShadowMapProjectionShaderData ProjectionData = GetVirtualShadowMapProjectionData(Setup.VirtualShadowMapHandle);
419 Если (ProjectionData.LightType == LIGHT_TYPE_DIRECTIONAL)
421   Объявляет — const uint NumLevel0Entries = VSM_LEVEL0_DIM_PAGES_XY * VSM_LEVEL0_DIM_PAGES_XY;
422   Объявляет — uint LoopEndXY = Setup.GetLoopEnd(0);
423   Цикл — for (uint PageY = Setup.LoopStart.y; PageY < LoopEndXY; PageY += Setup.LoopStride)
425     Цикл — for (uint PageX = Setup.LoopStart.x; PageX < LoopEndXY; PageX += Setup.LoopStride)
427       Объявляет — uint2 Level0Page;
428       Записывает в Level0Page.x значение PageX
429       Записывает в Level0Page.y значение PageY
436       Объявляет — FVSMPageOffset Page0Offset = CalcPageOffset(Setup.VirtualShadowMapHandle, 0, Level0Page);
437       Объявляет — uint Page0Flags = InOutPageRequestFlags[Page0Offset.GetResourceAddress()];
439       Объявляет — uint Mask4x4 = 0u;
440       Если (ProjectionData.bUseReceiverMask)
442         Объявляет — uint2 MaskAddress = Page0Offset.GetResourceAddress() * 2u;
444         Объявляет — uint4 Mask8x8 = GatherPageTableRW(InOutPageReceiverMasks, MaskAddress);
446         Записывает в Mask4x4 значение MipMask8x8(Mask8x8)
449       Объявляет — BRANCH if (Page0Flags != 0u)
452       Объявляет — const int OffsetScale = (VSM_LEVEL0_DIM_PAGES_XY >> 2);
453       Объявляет — int2 BaseOffset = OffsetScale * ProjectionData.ClipmapCornerRelativeOffset;
454       Объявляет — int2 BasePage = int2(Level0Page) - BaseOffset;
457       Объявляет — uint RemainingLevels = ProjectionData.ClipmapLevelCountRemaining;
458       Цикл — for (uint ClipmapOffset = 1; ClipmapOffset < RemainingLevels; ++ClipmapOffset)
460         Объявляет — FVirtualShadowMapHandle ClipmapLevelHandle = Setup.VirtualShadowMapHandle.MakeOffset(int(ClipmapOffset));
461         Объявляет — FVirtualShadowMapProjectionShaderData LevelProjectionData = GetVirtualShadowMapProjectionData(ClipmapLevelHandle);
462         Объявляет — int2 LevelOffset = OffsetScale * LevelProjectionData.ClipmapCornerRelativeOffset;
464         Объявляет — int2 LevelMaskAddress = (BasePage + (LevelOffset << ClipmapOffset)) >> (ClipmapOffset - 1u);
465         Объявляет — uint2 FractPage = uint2(LevelMaskAddress) & 1u;
466         Объявляет — int2 LevelPage = LevelMaskAddress >> 1u;
467         Если (IsVirtualShadowMapPageAddressValid(LevelPage, 0))
469           Объявляет — FVSMPageOffset LevelPageOffset = CalcPageOffset(ClipmapLevelHandle, 0, uint2(LevelPage));
470           Объявляет — uint PrevFlags = 0u;
471           Объявляет — uint2 PageTableAddress = LevelPageOffset.GetResourceAddress();
472           Вызывает InterlockedOr(InOutPageRequestFlags[LevelPageOffset.GetResourceAddress()], VSM_FLAG_SECONDARY_REQUEST | VSM_FLAG_DETAIL_GEOMETRY, PrevFlags)
473           Объявляет — bool bResultUnchanged = (PrevFlags & VSM_FLAG_SECONDARY_REQUEST) != 0u;
475           Если (ProjectionData.bUseReceiverMask)
477             Объявляет — uint2 PageTableMaskAddress = PageTableAddress * 2u + FractPage;
478             Объявляет — uint PrevMask = 0u;
479             Вызывает InterlockedOr(InOutPageReceiverMasks[PageTableMaskAddress], Mask4x4, PrevMask)
480             Записывает в bResultUnchanged значение bResultUnchanged && PrevMask == Mask4x4
482             Записывает в Mask4x4 значение MipMask4x4(Mask4x4, FractPage)
485           Если (bResultUnchanged)
487             Выходит из ближайшего цикла или switch — break;
```

<a id="sym-930316"></a>

## Execute

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageManagement.usf, строка 505 · prototype

```
Setup. Execute(DispatchThreadId,Propagator)
```

Реализация для этой записи пока не установлена.

<a id="sym-930317"></a>

## MakeMask4x4

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageMarking.usf, строка 53 · function

```
uint MakeMask4x4(uint2 Min,uint2 Max)
```

AST · строки 53–64

```
55 Объявляет — uint NumXBits = Max.x - Min.x + 1u;
56 Объявляет — uint XMask = BitFieldMaskU32(NumXBits, Min.x);
58 Объявляет — uint MaxY4 = Max.y << 2u;
59 Объявляет — uint MinY4 = Min.y << 2u;
60 Объявляет — uint NumYBits = MaxY4 - MinY4 + 4u;
61 Объявляет — uint YMask = BitFieldMaskU32(NumYBits, MinY4);
62 Объявляет — uint RowMult = 0x1111u & YMask;
63 Возвращает XMask * RowMult
```

<a id="sym-930318"></a>

## MarkPageFroxel

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageMarking.usf, строка 67 · function

```
void MarkPageFroxel(FVirtualShadowMapProjectionShaderData ProjectionData,bool bUsePageDilation,float2 PageDilationOffset,float3 TranslatedWorldPosition,FFroxelViewBounds FroxelViewAabb,uint MipLevel,bool bDirectionalLight,FFroxelDebugDrawSetup FroxelDebugDrawSetup)
```

AST с фрагментами · строки 67–173

```
77 Объявляет — const bool bIsOrtho = bDirectionalLight;
78 Объявляет — const bool bNearClip = !bDirectionalLight;
80 Объявляет — uint Flags = VSM_FLAG_ALLOCATED | VSM_FLAG_DETAIL_GEOMETRY | VSM_FLAG_PRIMARY_REQUEST;
85 Объявляет — float4x4 UVToClip;
86 Записывает в UVToClip[0] значение float4(2, 0, 0, 0)
87 Записывает в UVToClip[1] значение float4(0, -2, 0, 0)
88 Записывает в UVToClip[2] значение float4(0, 0, 1, 0)
89 Записывает в UVToClip[3] значение float4(-1, 1, 0, 1)
91 Объявляет — float3 ViewToShadowTranslation = DFFastLocalSubtractDemote(ProjectionData.PreViewTranslation, PrimaryView.PreViewTranslation);
93 Объявляет — float4x4 ViewToShadowTranslatedWorld = PrimaryView.ViewToTranslatedWorld;
94 Обновляет ViewToShadowTranslatedWorld[3].xyz операцией += с DFFastLocalSubtractDemote(ProjectionData.PreViewTranslation, PrimaryView.PreViewTranslation)
96 Объявляет — FFrustumCullData Cull = BoxCullFrustum( (FroxelViewAabb.Max + FroxelViewAabb.Min) * 0.5f, (FroxelViewAabb.Max - FroxelViewAabb.Min) * 0.5f, ViewToShadowTranslatedWorld, mul(ProjectionData.TranslatedWorldToShadowUVMatrix, UVToClip), ProjectionData.ShadowViewToClipMatrix, bIsOrtho, bNearClip, false /*bSkipFrustumCull*/);
104 Если (!Cull.bIsVisible)
106   Завершает вызов без значения
109 Объявляет — FScreenRect Rect = GetScreenRect(int4(0, 0, VSM_VIRTUAL_MAX_RESOLUTION_XY >> MipLevel, VSM_VIRTUAL_MAX_RESOLUTION_XY >> MipLevel), Cull, 4);
110 Объявляет — uint4 RectPages = uint4(Rect.Pixels) >> VSM_LOG2_PAGE_SIZE;
112 Ветка препроцессора — #if DEBUG_DRAW_GENERATE_FROM_FROXELS
113   Если (FroxelDebugDrawSetup.bDraw)
115     Объявляет — float XLoc = 0.3;
116     Записывает в FroxelDebugDrawSetup.Context.Pos.y значение 0.13f + 0.02f * float(PassId)
117     Записывает в FroxelDebugDrawSetup.Context.Pos.x значение XLoc
118     Вызывает Print(FroxelDebugDrawSetup.Context, RectPages, FontGreen)
119     Вызывает Newline(FroxelDebugDrawSetup.Context)
120     Записывает в FroxelDebugDrawSetup.Context.Pos.x значение XLoc
122     Объявляет — float3 ViewToShadowTranslation = DFFastLocalSubtractDemote(ProjectionData.PreViewTranslation, PrimaryView.PreViewTranslation);
123     Объявляет — float3 ShadowTranslatedWorldPosition = TranslatedWorldPosition + ViewToShadowTranslation;
124     Объявляет — float4 ShadowUVz = mul(float4(ShadowTranslatedWorldPosition, 1.0f), ProjectionData.TranslatedWorldToShadowUVMatrix);
125     Обновляет ShadowUVz.xyz операцией /= с ShadowUVz.w
126     Объявляет — uint MaxVirtualAddress = CalcLevelDimsTexels(MipLevel) - 1U;
127     Объявляет — float2 VirtualAddressFloat = ShadowUVz.xy * CalcLevelDimsTexels(MipLevel);
129     Объявляет — uint2 VirtualAddress = clamp(uint2(VirtualAddressFloat), 0U, MaxVirtualAddress);
130     Объявляет — uint2 PageAddress = VirtualAddress >> VSM_LOG2_PAGE_SIZE;
131     Вызывает Print(FroxelDebugDrawSetup.Context, PageAddress, FontGreen)
135 Объявляет — FVirtualSMLevelOffset PageTableLevelOffset = CalcPageTableLevelOffset(ProjectionData.VirtualShadowMapHandle, MipLevel);
136 Цикл — for (uint y = RectPages.y; y <= RectPages.w; ++y)
138   Цикл — for (uint x = RectPages.x; x <= RectPages.z; ++x)
140     Объявляет — FVSMPageOffset PageFlagOffset = CalcPageOffset(PageTableLevelOffset, MipLevel, uint2(x, y));
141     Вызывает MarkPageAddress(PageFlagOffset, Flags)
145 Объявляет — BRANCH if (ProjectionData.bUseReceiverMask)
149 Объявляет — uint4 MaskFPRect = uint4(Rect.Pixels) >> (VSM_LOG2_PAGE_SIZE - 1u);
151 Объявляет — uint4 MaskRect = uint4(Rect.Pixels) >> (VSM_LOG2_PAGE_SIZE - VSM_LOG2_RECEIVER_MASK_SIZE);
152 Цикл — for (uint y = MaskFPRect.y; y <= MaskFPRect.w; ++y)
154   Цикл — for (uint x = MaskFPRect.x; x <= MaskFPRect.z; ++x)
157     Объявляет — uint2 SubMaskOffset = uint2(x, y);
160     Объявляет — uint2 LocalMaskMin = clamp(int2(MaskRect.xy) - int2(SubMaskOffset * 4), 0, 3);
161     Объявляет — uint2 LocalMaskMax = clamp(int2(MaskRect.zw) - int2(SubMaskOffset * 4), 0, 3);
163     Объявляет — uint LocalRectMask = MakeMask4x4(LocalMaskMin, LocalMaskMax);
165     Если (LocalRectMask != 0u)
167       Объявляет — uint2 SubMaskAddress = PageTableLevelOffset.LevelTexelOffset * 2u + uint2(x, y);
168       Вызывает InterlockedOr(OutPageReceiverMasks[SubMaskAddress], LocalRectMask)
```

<a id="sym-930319"></a>

## MarkPageClipmapFroxel

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageMarking.usf, строка 176 · function

```
void MarkPageClipmapFroxel(FVirtualShadowMapProjectionShaderData BaseProjectionData,bool bUsePageDilation,float2 PageDilationOffset,float3 TranslatedWorldPosition,FFroxelViewBounds FroxelViewAabb,FFroxelDebugDrawSetup FroxelDebugDrawSetup,float ExtraBias=0.0f,int MinLevelClamp=0)
```

AST · строки 176–201

```
186 Объявляет — const int ClipmapLevel = max(MinLevelClamp, GetBiasedClipmapLevel(BaseProjectionData, TranslatedWorldPosition, ExtraBias));
187 Объявляет — int ClipmapIndex = max(0, ClipmapLevel - BaseProjectionData.ClipmapLevel);
188 Если (ClipmapIndex < BaseProjectionData.ClipmapLevelCountRemaining)
190   Объявляет — FVirtualShadowMapProjectionShaderData ProjectionData = GetVirtualShadowMapProjectionData(BaseProjectionData.VirtualShadowMapHandle.MakeOffset(ClipmapIndex));
191   Вызывает MarkPageFroxel( ProjectionData, bUsePageDilation, PageDilationOffset, TranslatedWorldPosition, FroxelViewAabb, 0u, // MipLevel true, // bDirectionalLight FroxelDebugDrawSetup)
```

<a id="sym-930320"></a>

## checkStructuredBufferAccessSlow

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageMarking.usf, строка 272 · prototype

```
checkStructuredBufferAccessSlow(OutPrunedNumCulledLightsGrid,GridLinearIndex)
```

[Одноимённые определения макроса](macros.md#macro-2277)

Употребления имени в той же области · [строка 98](symbols-0923.md#sym-922378) · [строка 108](symbols-0923.md#sym-922379) · [строка 152](symbols-0923.md#sym-922381) · [строка 59](symbols-0923.md#sym-922912)

<a id="sym-930321"></a>

## InitPositionData

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageMarking.usf, строка 301 · function

```
FPositionData InitPositionData(uint2 PixelPos,float DeviceZ,bool bIsValid)
```

AST · строки 301–312

```
303 Объявляет — FPositionData Out = (FPositionData)0;
304 Если (bIsValid)
306   Записывает в Out.DeviceZ значение DeviceZ
307   Записывает в Out.SceneDepth значение ConvertFromDeviceZ(Out.DeviceZ)
308   Записывает в Out.SvPosition значение float4(float2(PixelPos) + 0.5f, Out.DeviceZ, 1.0f)
309   Записывает в Out.TranslatedWorldPosition значение SvPositionToTranslatedWorld(Out.SvPosition)
311 Возвращает Out
```

<a id="sym-930322"></a>

## LoadFroxel

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageMarking.usf, строка 622 · function

```
int3 LoadFroxel(uint Index)
```

Возвращает результат UnpackFroxel с аргументами Froxels[Index]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 622–625

```
624 Возвращает UnpackFroxel(Froxels[Index])
```

<a id="sym-930323"></a>

## VirtualShadowMapGetLightsGridForFroxel

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageMarking.usf, строка 627 · function

```
FCulledLightsGridHeader VirtualShadowMapGetLightsGridForFroxel(int3 FroxelCoord,float FroxelCenterViewZ)
```

AST · строки 627–641

```
629 Объявляет — uint EyeIndex = View.StereoPassIndex;
632 Объявляет — uint2 PixelPos = FroxelCoord.xy * FROXEL_TILE_SIZE + FROXEL_TILE_SIZE / 2;
635 Объявляет — uint GridLinearIndex = ComputeLightGridCellIndex(PixelPos, FroxelCenterViewZ, EyeIndex);
636 Объявляет — FCulledLightsGridHeader CulledLightGridData = GetCulledLightsGridHeader(GridLinearIndex);
639 Записывает в CulledLightGridData.NumLights значение VirtualShadowMap.NumCulledLightsGrid[GridLinearIndex]
640 Возвращает CulledLightGridData
```

<a id="sym-930324"></a>

## MarkPageClipmapFroxel

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageMarking.usf, строка 721 · prototype

```
MarkPageClipmapFroxel(ProjectionData,bUsePageDilation,PageDilationOffset,FroxelCenterTranslatedWorld,FroxelViewAabb,DebugDrawSetup,PrimaryExtraBias)
```

Вхождение вызова · строки 721–721

```
721 В теле другой функции вызывается MarkPageClipmapFroxel(ProjectionData, bUsePageDilation, PageDilationOffset, FroxelCenterTranslatedWorld, FroxelViewAabb, DebugDrawSetup, PrimaryExtraBias). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930325"></a>

## MarkPageFroxel

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageMarking.usf, строка 789 · prototype

```
MarkPageFroxel(ProjectionData,bUsePageDilation,PageDilationOffset,FroxelCenterTranslatedWorld,FroxelViewAabb,MipLevel,false,DebugDrawSetup)
```

Вхождение вызова · строки 789–789

```
789 В теле другой функции вызывается MarkPageFroxel(ProjectionData, bUsePageDilation, PageDilationOffset, FroxelCenterTranslatedWorld, FroxelViewAabb, MipLevel, false, DebugDrawSetup). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930326"></a>

## MarkPageAddress

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageMarking.usf, строка 866 · prototype

```
MarkPageAddress(PageOffset,Flags)
```

Вхождение вызова · строки 866–866

```
866 В теле другой функции вызывается MarkPageAddress(PageOffset, Flags). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930327"></a>

## MarkFullPageReceiverMask

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageMarking.usf, строка 870 · prototype

```
MarkFullPageReceiverMask(PageOffset)
```

Вхождение вызова · строки 870–870

```
870 В теле другой функции вызывается MarkFullPageReceiverMask(PageOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930328"></a>

## GetBiasedClipmapLevel

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageMarking.ush, строка 18 · function

```
int GetBiasedClipmapLevel(FVirtualShadowMapProjectionShaderData BaseProjectionData,float3 TranslatedWorldPosition,float ExtraBias)
```

AST · строки 18–39

```
20 Ветка препроцессора — #if PERMUTATION_THROTTLING
21   Объявляет — float BiasedLevel = CalcAbsoluteClipmapLevel(BaseProjectionData, TranslatedWorldPosition) + VirtualShadowMap.GlobalResolutionLodBias + ExtraBias;
23   Объявляет — int ClipmapIndex = max(0, BiasedLevel - BaseProjectionData.ClipmapLevel);
24   Если (ClipmapIndex < BaseProjectionData.ClipmapLevelCountRemaining)
26     Объявляет — const FVirtualShadowMapHandle VSMHandle = BaseProjectionData.VirtualShadowMapHandle.MakeOffset(ClipmapIndex);
27     Объявляет — float PerVSMBias = GetVirtualShadowMapProjectionData(VSMHandle).ResolutionLodBias;
28     Обновляет BiasedLevel операцией += с PerVSMBias
30   Иначе
32     Обновляет BiasedLevel операцией += с BaseProjectionData.ResolutionLodBias
34   Ветка препроцессора — #else
35     Объявляет — float BiasedLevel = CalcAbsoluteClipmapLevel(BaseProjectionData, TranslatedWorldPosition) + BaseProjectionData.ResolutionLodBias + VirtualShadowMap.GlobalResolutionLodBias + ExtraBias;
38 Возвращает int(floor(BiasedLevel))
```

<a id="sym-930329"></a>

## GetMipLevelLocal

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageMarking.ush, строка 41 · function

```
uint GetMipLevelLocal(FVirtualShadowMapProjectionShaderData ProjectionData,float3 TranslatedWorldPosition,float SceneDepth,float ExtraBias=0.0f)
```

AST · строки 41–49

```
44 Объявляет — float3 ViewToShadowTranslation = DFFastLocalSubtractDemote(ProjectionData.PreViewTranslation, PrimaryView.PreViewTranslation);
45 Объявляет — float3 ShadowTranslatedWorldPosition = TranslatedWorldPosition + ViewToShadowTranslation;
47 Объявляет — float Footprint = VirtualShadowMapCalcPixelFootprintLocal(ProjectionData, ShadowTranslatedWorldPosition, SceneDepth);
48 Возвращает GetMipLevelLocal(Footprint, VirtualShadowMap.MipModeLocal, ProjectionData.ResolutionLodBias, VirtualShadowMap.GlobalResolutionLodBias, ExtraBias)
```

<a id="sym-930330"></a>

## GetMipLevelLocal

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageMarking.ush, строка 51 · function

```
uint GetMipLevelLocal(FVirtualShadowMapHandle VirtualShadowMapHandle,float3 TranslatedWorldPosition,float SceneDepth,float ExtraBias=0.0f)
```

AST · строки 51–54

```
53 Возвращает GetMipLevelLocal(GetVirtualShadowMapProjectionData(VirtualShadowMapHandle), TranslatedWorldPosition, SceneDepth, ExtraBias)
```

<a id="sym-930331"></a>

## MarkPageAddress

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageMarking.ush, строка 56 · function

```
void MarkPageAddress(FVSMPageOffset PageOffset,uint Flags)
```

AST · строки 56–60

```
59 Записывает в OutPageRequestFlags[PageOffset.GetResourceAddress()] значение Flags
```

<a id="sym-930332"></a>

## MarkFullPageReceiverMask

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageMarking.ush, строка 62 · function

```
void MarkFullPageReceiverMask(FVSMPageOffset PageOffset)
```

AST · строки 62–69

```
65 Записывает в OutPageReceiverMasks[PageOffset.GetResourceAddress() * 2u + uint2(0,0)] значение 0xFFFFu
66 Записывает в OutPageReceiverMasks[PageOffset.GetResourceAddress() * 2u + uint2(1,0)] значение 0xFFFFu
67 Записывает в OutPageReceiverMasks[PageOffset.GetResourceAddress() * 2u + uint2(0,1)] значение 0xFFFFu
68 Записывает в OutPageReceiverMasks[PageOffset.GetResourceAddress() * 2u + uint2(1,1)] значение 0xFFFFu
```

<a id="sym-930333"></a>

## MarkPageReceiverMask

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageMarking.ush, строка 71 · function

```
void MarkPageReceiverMask(FVSMPageOffset PageOffset,uint2 VirtualAddress)
```

AST · строки 71–80

```
75 Объявляет — uint2 MaskAddress = (VirtualAddress >> (VSM_LOG2_PAGE_SIZE - VSM_LOG2_RECEIVER_MASK_SIZE)) & VSM_RECEIVER_MASK_SUBMASK;
77 Объявляет — uint2 MaskQuadrant = (VirtualAddress >> (VSM_LOG2_PAGE_SIZE - 1u) & 1u);
79 Вызывает InterlockedOr(OutPageReceiverMasks[PageOffset.GetResourceAddress() * 2u + MaskQuadrant], 1u << (MaskAddress.y * 4u + MaskAddress.x))
```

<a id="sym-930334"></a>

## MarkPage

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageMarking.ush, строка 82 · function

```
void MarkPage(FVirtualShadowMapHandle VirtualShadowMapHandle,uint MipLevel,float3 TranslatedWorldPosition,bool bUsePageDilation,float2 PageDilationOffset)
```

AST с фрагментами · строки 82–137

```
84 Объявляет — FVirtualShadowMapProjectionShaderData ProjectionData = GetVirtualShadowMapProjectionData(VirtualShadowMapHandle);
87 Вызывает checkSlow(!VirtualShadowMapHandle.IsSinglePage())
89 Объявляет — float3 ViewToShadowTranslation = DFFastLocalSubtractDemote(ProjectionData.PreViewTranslation, PrimaryView.PreViewTranslation);
90 Объявляет — float3 ShadowTranslatedWorldPosition = TranslatedWorldPosition + ViewToShadowTranslation;
91 Объявляет — float4 ShadowUVz = mul(float4(ShadowTranslatedWorldPosition, 1.0f), ProjectionData.TranslatedWorldToShadowUVMatrix);
92 Обновляет ShadowUVz.xyz операцией /= с ShadowUVz.w
96 Объявляет — bool bInClip = ShadowUVz.w > 0.0f && all(and(ShadowUVz.xyz <= ShadowUVz.w, ShadowUVz.xyz >= float3(-ShadowUVz.ww, 0.0f)));
99 Если (!bInClip)
101   Завершает вызов без значения
104 Объявляет — uint Flags = VSM_FLAG_ALLOCATED | VSM_FLAG_DETAIL_GEOMETRY | VSM_FLAG_PRIMARY_REQUEST;
106 Объявляет — uint MaxVirtualAddress = CalcLevelDimsTexels(MipLevel) - 1U;
107 Объявляет — float2 VirtualAddressFloat = ShadowUVz.xy * CalcLevelDimsTexels(MipLevel);
108 Объявляет — uint2 VirtualAddress = clamp(uint2(VirtualAddressFloat), 0U, MaxVirtualAddress);
109 Объявляет — uint2 PageAddress = VirtualAddress >> VSM_LOG2_PAGE_SIZE;
110 Объявляет — FVSMPageOffset PageOffset = CalcPageOffset(VirtualShadowMapHandle, MipLevel, PageAddress);
111 Вызывает MarkPageAddress(PageOffset, Flags)
113 Объявляет — BRANCH if (ProjectionData.bUseReceiverMask)
116 Вызывает MarkPageReceiverMask(PageOffset, VirtualAddress)
120 Если (bUsePageDilation)
122   Объявляет — uint MaxPageAddress = MaxVirtualAddress >> VSM_LOG2_PAGE_SIZE;
123   Объявляет — float2 PageAddressFloat = VirtualAddressFloat / float(VSM_PAGE_SIZE);
124   Объявляет — uint2 PageAddress2 = clamp(uint2(PageAddressFloat + PageDilationOffset), 0U, MaxPageAddress);
125   Объявляет — FVSMPageOffset PageOffset2 = CalcPageOffset(VirtualShadowMapHandle, MipLevel, PageAddress2);
126   Если (PageOffset2.GetPacked() != PageOffset.GetPacked())
128     Вызывает MarkPageAddress(PageOffset2, Flags)
130   Объявляет — uint2 PageAddress3 = clamp(uint2(PageAddressFloat - PageDilationOffset), 0U, MaxPageAddress);
131   Объявляет — FVSMPageOffset PageOffset3 = CalcPageOffset(VirtualShadowMapHandle, MipLevel, PageAddress3);
132   Если (PageOffset3.GetPacked() != PageOffset.GetPacked())
134     Вызывает MarkPageAddress(PageOffset3, Flags)
```

<a id="sym-930335"></a>

## MarkPageDirectional

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageMarking.ush, строка 139 · function

```
void MarkPageDirectional(FVirtualShadowMapHandle VirtualShadowMapHandle,float3 TranslatedWorldPosition,bool bUsePageDilation=false,float2 PageDilationOffset=float2 (0,0),float ExtraBias=0.0f,int MinLevelClamp=-10000)
```

AST · строки 139–154

```
147 Объявляет — FVirtualShadowMapProjectionShaderData ProjectionData = GetVirtualShadowMapProjectionData(VirtualShadowMapHandle);
148 Объявляет — const int ClipmapLevel = max(MinLevelClamp, GetBiasedClipmapLevel(ProjectionData, TranslatedWorldPosition, ExtraBias));
149 Объявляет — int ClipmapIndex = max(0, ClipmapLevel - ProjectionData.ClipmapLevel);
150 Если (ClipmapIndex < ProjectionData.ClipmapLevelCountRemaining)
152   Вызывает MarkPage(ProjectionData.VirtualShadowMapHandle.MakeOffset(ClipmapIndex), 0, TranslatedWorldPosition, bUsePageDilation, PageDilationOffset)
```

<a id="sym-930336"></a>

## MarkPageLocal

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageMarking.ush, строка 156 · function

```
void MarkPageLocal(FDeferredLightData Light,FVirtualShadowMapHandle VirtualShadowMapHandle,float3 TranslatedWorldPosition,float SceneDepth,bool bUsePageDilation=false,float2 PageDilationOffset=float2 (0,0),float LocalExtraBias=0.0f)
```

AST · строки 156–174

```
166 Если (Light.bRadialLight && !Light.bSpotLight)
168   Объявляет — float3 ToLightSq = (Light.TranslatedWorldPosition - TranslatedWorldPosition);
169   Записывает в VirtualShadowMapHandle значение VirtualShadowMapHandle.MakeOffset(VirtualShadowMapGetCubeFace(-ToLightSq))
172 Объявляет — uint MipLevel = GetMipLevelLocal(VirtualShadowMapHandle, TranslatedWorldPosition, SceneDepth, LocalExtraBias);
173 Вызывает MarkPage(VirtualShadowMapHandle, MipLevel, TranslatedWorldPosition, bUsePageDilation, PageDilationOffset)
```

<a id="sym-930337"></a>

## VirtualShadowMapGetPageRect

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageOverlap.ush, строка 16 · function

```
uint4 VirtualShadowMapGetPageRect(FScreenRect Rect)
```

AST · строки 16–19

```
18 Возвращает uint4(Rect.Pixels) >> VSM_LOG2_PAGE_SIZE
```

<a id="sym-930338"></a>

## VirtualShadowMapClipPageRect

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageOverlap.ush, строка 21 · function

```
uint4 VirtualShadowMapClipPageRect(uint4 RectPages,FVirtualShadowMapHandle VirtualShadowMapHandle,uint MipLevel,StructuredBuffer<uint4> PageRectBoundsBuffer)
```

AST · строки 21–25

```
23 Объявляет — uint4 Bounds = PageRectBoundsBuffer[VirtualShadowMapHandle.GetDataIndex() * VSM_MAX_MIP_LEVELS + MipLevel];
24 Возвращает uint4(max(RectPages.xy, Bounds.xy), min(RectPages.zw, Bounds.zw))
```

<a id="sym-930339"></a>

## VirtualShadowMapGetAllocatedPageRect

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageOverlap.ush, строка 27 · function

```
uint4 VirtualShadowMapGetAllocatedPageRect(FScreenRect Rect,FVirtualShadowMapHandle VirtualShadowMapHandle,uint MipLevel)
```

AST · строки 27–34

```
29 Возвращает VirtualShadowMapClipPageRect( VirtualShadowMapGetPageRect(Rect), VirtualShadowMapHandle, MipLevel, VirtualShadowMap.AllocatedPageRectBounds)
```

<a id="sym-930340"></a>

## VirtualShadowMapGetUncachedPageRect

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageOverlap.ush, строка 36 · function

```
uint4 VirtualShadowMapGetUncachedPageRect(FScreenRect Rect,FVirtualShadowMapHandle VirtualShadowMapHandle,uint MipLevel)
```

AST · строки 36–43

```
38 Возвращает VirtualShadowMapClipPageRect( VirtualShadowMapGetPageRect(Rect), VirtualShadowMapHandle, MipLevel, VirtualShadowMap.UncachedPageRectBounds)
```

<a id="sym-930341"></a>

## VirtualShadowMapClipScreenRect

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageOverlap.ush, строка 45 · function

```
FScreenRect VirtualShadowMapClipScreenRect(FScreenRect ScreenRect,FVirtualShadowMapHandle VirtualShadowMapHandle,uint MipLevel,StructuredBuffer<uint4> PageRectBoundsBuffer)
```

AST · строки 45–54

```
48 Объявляет — uint4 BoundsPages = PageRectBoundsBuffer[VirtualShadowMapHandle.GetDataIndex() * VSM_MAX_MIP_LEVELS + MipLevel];
50 Объявляет — int4 Bounds = uint4(BoundsPages.xy << VSM_LOG2_PAGE_SIZE, (BoundsPages.zw << VSM_LOG2_PAGE_SIZE) + VSM_PAGE_SIZE - 1u);
51 Объявляет — FScreenRect Result = ScreenRect;
52 Записывает в Result.Pixels значение int4(max(ScreenRect.Pixels.xy, Bounds.xy), min(ScreenRect.Pixels.zw, Bounds.zw))
53 Возвращает Result
```

<a id="sym-930342"></a>

## VirtualShadowMapGetUncachedScreenRect

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageOverlap.ush, строка 59 · function

```
FScreenRect VirtualShadowMapGetUncachedScreenRect(FScreenRect ScreenRect,FVirtualShadowMapHandle VirtualShadowMapHandle,uint MipLevel)
```

Возвращает результат VirtualShadowMapClipScreenRect с аргументами ScreenRect, VirtualShadowMapHandle, MipLevel, VirtualShadowMap.UncachedPageRectBounds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает VirtualShadowMapClipScreenRect(ScreenRect, VirtualShadowMapHandle, MipLevel, VirtualShadowMap.UncachedPageRectBounds)
```

<a id="sym-930343"></a>

## GatherPageFlags

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageOverlap.ush, строка 64 · function

```
uint4 GatherPageFlags(uint2 TexelCoord,uint HMipLevel)
```

Возвращает результат GatherPageTable с аргументами VirtualShadowMap.PageFlags, TexelCoord, HMipLevel, VirtualShadowMap.PageTableTextureSizeInvSize.zw. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает GatherPageTable(VirtualShadowMap.PageFlags, TexelCoord, HMipLevel, VirtualShadowMap.PageTableTextureSizeInvSize.zw)
```

<a id="sym-930344"></a>

## GatherReceiverMask

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageOverlap.ush, строка 69 · function

```
uint4 GatherReceiverMask(uint2 TexelCoord,uint HMipLevel)
```

Возвращает результат GatherPageTable с аргументами VirtualShadowMap.PageReceiverMasks, TexelCoord, HMipLevel, VirtualShadowMap.PageReceiverMaskTextureSizeInvSize.zw. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–73

```
72 Возвращает GatherPageTable(VirtualShadowMap.PageReceiverMasks, TexelCoord, HMipLevel, VirtualShadowMap.PageReceiverMaskTextureSizeInvSize.zw)
```

<a id="sym-930345"></a>

## TestPageFlagMask

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageOverlap.ush, строка 75 · function

```
bool TestPageFlagMask(uint PageFlags,uint PageFlagMask)
```

AST · строки 75–86

```
78 Объявляет — uint AnyMask = PageFlagMask & VSM_FLAG_TEST_ANY_MASK;
79 Если ((PageFlags & AnyMask) == 0u)
81   Возвращает false
84 Объявляет — uint AllMask = PageFlagMask & VSM_FLAG_TEST_ALL_MASK;
85 Возвращает (PageFlags & AllMask) == AllMask
```

<a id="sym-930346"></a>

## OverlapsAnyValidPage

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageOverlap.ush, строка 91 · function

```
bool OverlapsAnyValidPage(FVirtualShadowMapHandle VirtualShadowMapHandle,uint MipLevel,uint4 RectPages,uint InFlagMask,bool bDetailGeometry)
```

AST · строки 91–115

```
94 Если (any(RectPages.zw < RectPages.xy))
96   Возвращает false
99 Объявляет — uint FlagMask = InFlagMask | (bDetailGeometry ? VSM_FLAG_DETAIL_GEOMETRY : 0u);
101 Объявляет — uint HMipLevel = MipLevelForRect(RectPages, 2);
104 Объявляет — FVSMPageOffset VSMPageOffset = CalcPageOffset(VirtualShadowMapHandle, MipLevel, RectPages.xy);
105 Объявляет — uint4 PageFlags2x2 = GatherPageFlags(VSMPageOffset.TexelAddress, HMipLevel);
108 Обновляет RectPages операцией >>= с HMipLevel
109 Записывает в PageFlags2x2.yz значение (RectPages.x == RectPages.z) ? 0u : PageFlags2x2.yz
110 Записывает в PageFlags2x2.xy значение (RectPages.y == RectPages.w) ? 0u : PageFlags2x2.xy
113 Объявляет — uint PageFlags = PageFlags2x2.x | PageFlags2x2.y | PageFlags2x2.z | PageFlags2x2.w;
114 Возвращает TestPageFlagMask(PageFlags, FlagMask)
```

<a id="sym-930347"></a>

## IntersectMask8x8

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageOverlap.ush, строка 117 · function

```
bool IntersectMask8x8(uint4 Mask2x2,uint2 Min,uint2 Max)
```

AST · строки 117–150

```
124 Объявляет — uint NumXBits8 = Max.x - Min.x + 1u;
125 Объявляет — uint XMask8 = BitFieldMaskU32(NumXBits8, Min.x);
127 Объявляет — uint XMaskLow = XMask8 & 0xFu;
128 Объявляет — uint XMaskHigh = XMask8 >> 4u;
131 Объявляет — uint MaxY4 = Max.y << 2u;
132 Объявляет — uint MinY4 = Min.y << 2u;
133 Объявляет — uint NumYBits = MaxY4 - MinY4 + 1u;
134 Объявляет — uint YMask8 = BitFieldMaskU32(NumYBits, MinY4);
135 Объявляет — uint RowMultLow = 0x1111u & YMask8;
136 Объявляет — uint RowMultHigh = 0x1111u & (YMask8 >> 16u);
140 Объявляет — uint4 TestMask;
141 Записывает в TestMask.w значение XMaskLow * RowMultLow
142 Записывает в TestMask.x значение XMaskLow * RowMultHigh
143 Записывает в TestMask.z значение XMaskHigh * RowMultLow
144 Записывает в TestMask.y значение XMaskHigh * RowMultHigh
146 Возвращает (Mask2x2.x & TestMask.x) != 0u || (Mask2x2.y & TestMask.y) != 0u || (Mask2x2.z & TestMask.z) != 0u || (Mask2x2.w & TestMask.w) != 0u
```

<a id="sym-930348"></a>

## OverlapsAnyValidPage

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageOverlap.ush, строка 155 · function

```
bool OverlapsAnyValidPage(FVirtualShadowMapHandle VirtualShadowMapHandle,uint MipLevel,FScreenRect ClampedScreenRect,uint InFlagMask,bool bDetailGeometry,bool bUseReceiverMask)
```

AST · строки 155–205

```
158 Если (any(ClampedScreenRect.Pixels.zw < ClampedScreenRect.Pixels.xy))
160   Возвращает false
162 Объявляет — uint4 RectPages = VirtualShadowMapGetPageRect(ClampedScreenRect);
163 Объявляет — uint HMipLevel = MipLevelForRect(RectPages, 2);
165 Объявляет — uint FlagMask = InFlagMask | (bDetailGeometry ? VSM_FLAG_DETAIL_GEOMETRY : 0u);
168 Объявляет — FVSMPageOffset VSMPageOffset = CalcPageOffset(VirtualShadowMapHandle, MipLevel, RectPages.xy);
169 Объявляет — uint4 PageFlags2x2 = GatherPageFlags(VSMPageOffset.TexelAddress, HMipLevel);
172 Объявляет — uint4 UnitRect = RectPages >> HMipLevel;
173 Записывает в PageFlags2x2.yz значение (UnitRect.x == UnitRect.z) ? 0u : PageFlags2x2.yz
174 Записывает в PageFlags2x2.xy значение (UnitRect.y == UnitRect.w) ? 0u : PageFlags2x2.xy
177 Объявляет — uint PageFlags = PageFlags2x2.x | PageFlags2x2.y | PageFlags2x2.z | PageFlags2x2.w;
178 Если (TestPageFlagMask(PageFlags, FlagMask))
180   Вложенное определение — BRANCH
201   Возвращает true
204 Возвращает false
```

<a id="sym-930349"></a>

## SetupPageHZBRect

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageOverlap.ush, строка 224 · function

```
FPageTestScreenRect SetupPageHZBRect(FScreenRect ScreenRect,FVirtualShadowMapHandle VirtualShadowMapHandle,uint MipLevel)
```

AST · строки 224–244

```
226 Объявляет — FPageTestScreenRect Result;
227 Записывает в Result.ScreenRect значение ScreenRect
229 Если (Result.ScreenRect.HZBLevel > (VSM_LOG2_PAGE_SIZE - 3))
232   Записывает в Result.ScreenRect.HZBTexels значение int4(Result.ScreenRect.Pixels.xy, max(Result.ScreenRect.Pixels.xy, Result.ScreenRect.Pixels.zw)) >> (VSM_LOG2_PAGE_SIZE - 2U)
233   Записывает в Result.ScreenRect.HZBLevel значение VSM_LOG2_PAGE_SIZE - 3U
235 Записывает в Result.HZBLevelPageSizeShift значение VSM_LOG2_PAGE_SIZE - 1U - Result.ScreenRect.HZBLevel
236 Записывает в Result.HZBLevelPageSizeInclusive значение (1U << Result.HZBLevelPageSizeShift) - 1
237 Объявляет — uint4 UnClippedRectPages = VirtualShadowMapGetPageRect(ScreenRect);
240 Записывает в Result.RectPages значение VirtualShadowMapClipPageRect(UnClippedRectPages, VirtualShadowMapHandle, MipLevel, HZBPageRectBounds)
241 Записывает в Result.bWasPageRectClipped значение any(Result.RectPages.xy > UnClippedRectPages.xy) || any(Result.RectPages.zw < UnClippedRectPages.zw)
243 Возвращает Result
```

<a id="sym-930350"></a>

## IsPageVisibleHZB

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageOverlap.ush, строка 247 · function

```
bool IsPageVisibleHZB(uint2 vPage,FVSMPageOffset PageFlagOffset,bool bTreatUnmappedAsOccluded,FPageTestScreenRect PageTestScreenRect,bool bUseStaticOcclusion)
```

AST · строки 247–267

```
249 Объявляет — FShadowPhysicalPage pPage = ShadowDecodePageTable(HZBPageTable[PageFlagOffset.GetResourceAddress()]);
251 Если (pPage.bThisLODValid)
253   Объявляет — uint2 PhysicalAddress = pPage.PhysicalAddress;
255   Объявляет — FScreenRect HZBTestRect = PageTestScreenRect.ScreenRect;
258   Обновляет HZBTestRect.HZBTexels операцией -= с (vPage << PageTestScreenRect.HZBLevelPageSizeShift).xyxy
259   Записывает в HZBTestRect.HZBTexels значение clamp(HZBTestRect.HZBTexels, 0, PageTestScreenRect.HZBLevelPageSizeInclusive)
261   Обновляет HZBTestRect.HZBTexels операцией += с (PhysicalAddress << PageTestScreenRect.HZBLevelPageSizeShift).xyxy
263   Возвращает IsVisibleHZBArray(HZBTestRect, true, GetVirtualShadowMapHZBArrayIndex(bUseStaticOcclusion))
266 Возвращает !bTreatUnmappedAsOccluded
```

<a id="sym-930351"></a>

## IsVisibleMaskedHZB

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageOverlap.ush, строка 275 · function

```
bool IsVisibleMaskedHZB(FVirtualShadowMapHandle PrevShadowMapHandle,uint MipLevel,FScreenRect Rect,bool bClampToPageLevel,bool bTreatUnmappedAsOccluded,uint VisiblePageMask,uint TestPageMask,bool bUseStaticOcclusion)
```

AST · строки 275–321

```
278 Если (!PrevShadowMapHandle.IsValid())
280   Возвращает true
284 Если (!bClampToPageLevel && Rect.HZBLevel > VSM_LOG2_PAGE_SIZE - 3)
286   Возвращает true
289 Объявляет — FPageTestScreenRect HZBTestRect = SetupPageHZBRect(Rect, PrevShadowMapHandle, MipLevel);
292 Если (!bTreatUnmappedAsOccluded && HZBTestRect.bWasPageRectClipped)
294   Возвращает true
298 Объявляет — uint4 RectPages = HZBTestRect.RectPages;
299 Объявляет — FVirtualSMLevelOffset PageTableLevelOffset = CalcPageTableLevelOffset(PrevShadowMapHandle, MipLevel);
301 Цикл — for (uint y = RectPages.y; y <= RectPages.w; y++)
303   Цикл — for (uint x = RectPages.x; x <= RectPages.z; x++)
305     Объявляет — FVSMPageOffset PageFlagOffset = CalcPageOffset(PageTableLevelOffset, MipLevel, uint2(x, y));
306     Объявляет — uint PageFlag = HZBPageFlags[PageFlagOffset.GetResourceAddress()];
309     Если (!bTreatUnmappedAsOccluded || ((PageFlag & TestPageMask) != 0U))
312       Если ((PageFlag & VisiblePageMask) != 0U || IsPageVisibleHZB(uint2(x, y), PageFlagOffset, bTreatUnmappedAsOccluded, HZBTestRect, bUseStaticOcclusion))
314         Возвращает true
320 Возвращает false
```

<a id="sym-930352"></a>

## IsVisibleMaskedHZB

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageOverlap.ush, строка 329 · function

```
bool IsVisibleMaskedHZB(uint PrevShadowMapID,uint MipLevel,FScreenRect Rect,bool bClampToPageLevel,bool bTreatUnmappedAsOccluded,uint VisiblePageMask,uint TestPageMask,bool bUseStaticOcclusion)
```

AST · строки 329–332

```
331 Возвращает IsVisibleMaskedHZB(FVirtualShadowMapHandle::MakeFromId(PrevShadowMapID), MipLevel, Rect, bClampToPageLevel, bTreatUnmappedAsOccluded, VisiblePageMask, TestPageMask, bUseStaticOcclusion)
```

<a id="sym-930353"></a>

## GetPageFlagMaskForRendering

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageOverlap.ush, строка 334 · function

```
uint GetPageFlagMaskForRendering(bool bCacheAsStatic,uint InstanceId,int SceneRendererPrimaryViewId)
```

AST · строки 334–346

```
336 Объявляет — uint PageFlagMask = (bCacheAsStatic ? VSM_FLAG_STATIC_UNCACHED : VSM_FLAG_DYNAMIC_UNCACHED);
338 Если (bCacheAsStatic)
340   Если (GetCacheTransitioned(InstanceId, SceneRendererPrimaryViewId))
342     Возвращает VSM_FLAG_ALLOCATED | VSM_FLAG_DYNAMIC_UNCACHED
345 Возвращает PageFlagMask
```

<a id="sym-930354"></a>

## CalcClipSpaceRadiusEstimate

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageOverlap.ush, строка 348 · function

```
float CalcClipSpaceRadiusEstimate(bool bIsOrtho,FInstanceSceneData InstanceData,float4x4 LocalToTranslatedWorld,float4x4 ViewToClip)
```

AST · строки 348–362

```
350 Объявляет — float WorldSpaceRadiusLength = length(InstanceData.LocalBoundsExtent * InstanceData.NonUniformScale.xyz);
351 Если (bIsOrtho)
354   Возвращает WorldSpaceRadiusLength * ViewToClip[0][0]
356 Иначе
358   Объявляет — const float3 TranslatedWorldCenter = mul(float4(InstanceData.LocalBoundsCenter, 1.0f), LocalToTranslatedWorld).xyz;
359   Объявляет — float4 RadiusClipH = mul(float4(WorldSpaceRadiusLength, 0.0f, length(TranslatedWorldCenter), 1.0f), ViewToClip);
360   Возвращает abs(RadiusClipH.x / RadiusClipH.w)
```

<a id="sym-930355"></a>

## IsDetailGeometry

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageOverlap.ush, строка 370 · function

```
bool IsDetailGeometry(bool bCacheAsStatic,bool bIsNaniteGeometry,float InstancePixelEstRadius)
```

AST · строки 370–392

```
373 Если (VirtualShadowMap.bExcludeNonNaniteFromCoarsePages)
375   Возвращает !bIsNaniteGeometry
380 Если (bCacheAsStatic)
382   Возвращает InstancePixelEstRadius < VirtualShadowMap.CoarsePagePixelThresholdStatic
385 Если (bIsNaniteGeometry)
388   Возвращает InstancePixelEstRadius < VirtualShadowMap.CoarsePagePixelThresholdDynamicNanite
391 Возвращает InstancePixelEstRadius < VirtualShadowMap.CoarsePagePixelThresholdDynamic
```

<a id="sym-930356"></a>

## VirtualShadowMapGetMarkPageDirtyFlags

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageOverlap.ush, строка 405 · function

```
uint VirtualShadowMapGetMarkPageDirtyFlags(bool bCacheAsStatic,bool bInvalidatePage,bool bWPOAllowed,bool bInvalidateLODDelta)
```

AST · строки 405–426

```
411 Объявляет — uint Flags = bCacheAsStatic ? VSM_MARK_PAGE_DIRTY_FLAG_STATIC : VSM_MARK_PAGE_DIRTY_FLAG_DYNAMIC;
412 Если (bInvalidatePage)
414   Обновляет Flags операцией |= с bCacheAsStatic ? VSM_MARK_PAGE_DIRTY_FLAG_INVALIDATE_STATIC : VSM_MARK_PAGE_DIRTY_FLAG_INVALIDATE_DYNAMIC
416 Иначе
416   Если (bWPOAllowed)
418     Обновляет Flags операцией |= с VSM_MARK_PAGE_DIRTY_FLAG_WPO_ALLOWED
420 Если (bInvalidateLODDelta)
423   Обновляет Flags операцией |= с VSM_MARK_PAGE_DIRTY_FLAG_INVALIDATE_LOD_DELTA
425 Возвращает Flags
```

<a id="sym-930357"></a>

## VirtualShadowMapMarkPageDirty

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPageOverlap.ush, строка 428 · function

```
bool VirtualShadowMapMarkPageDirty(FVSMPageOffset PageFlagOffset,uint MarkPageDirtyFlags)
```

AST · строки 428–464

```
432 Объявляет — FShadowPhysicalPage PhysPage = ShadowGetPhysicalPage(PageFlagOffset);
433 Если (PhysPage.bThisLODValid)
436   Объявляет — uint PhysPageIndex = VSMPhysicalPageAddressToIndex(PhysPage.PhysicalAddress);
437   Если (MarkPageDirtyFlags & VSM_MARK_PAGE_DIRTY_FLAG_DYNAMIC)
439     Записывает в OutDirtyPageFlags[PhysPageIndex] значение 1U
441   Если (MarkPageDirtyFlags & VSM_MARK_PAGE_DIRTY_FLAG_STATIC)
443     Записывает в OutDirtyPageFlags[(VirtualShadowMap.MaxPhysicalPages * 1U) + PhysPageIndex] значение 1U
445   Если (MarkPageDirtyFlags & VSM_MARK_PAGE_DIRTY_FLAG_INVALIDATE_DYNAMIC)
447     Записывает в OutDirtyPageFlags[(VirtualShadowMap.MaxPhysicalPages * 2U) + PhysPageIndex] значение 1U
449   Если (MarkPageDirtyFlags & VSM_MARK_PAGE_DIRTY_FLAG_INVALIDATE_STATIC)
451     Записывает в OutDirtyPageFlags[(VirtualShadowMap.MaxPhysicalPages * 3U) + PhysPageIndex] значение 1U
453   Если (MarkPageDirtyFlags & VSM_MARK_PAGE_DIRTY_FLAG_WPO_ALLOWED)
455     Записывает в OutDirtyPageFlags[(VirtualShadowMap.MaxPhysicalPages * 4U) + PhysPageIndex] значение 1U
457   Если (MarkPageDirtyFlags & VSM_MARK_PAGE_DIRTY_FLAG_INVALIDATE_LOD_DELTA)
459     Записывает в OutDirtyPageFlags[(VirtualShadowMap.MaxPhysicalPages * 5U) + PhysPageIndex] значение 1U
461   Возвращает true
463 Возвращает false
```

<a id="sym-930358"></a>

## FPerPageDispatchSetup::Init

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPerPageDispatch.ush, строка 30 · function

```
void FPerPageDispatchSetup::Init(uint3 DispatchThreadId)
```

AST · строки 30–72

```
32 Записывает в bValid значение false
33 Записывает в VirtualShadowMapHandle значение FVirtualShadowMapHandle::MakeInvalid()
34 Если (bUseThreadPerId)
37   Записывает в LoopStart значение uint2(0u, 0u)
38   Записывает в LoopStride значение 1
40   Объявляет — uint LinearThreadId = DispatchThreadId.y * PerPageDispatchDimXY + DispatchThreadId.x;
41   Если (LinearThreadId < NumVirtualShadowMapIds)
43     Записывает в bValid значение true
44     Записывает в VirtualShadowMapHandle значение FVirtualShadowMapHandle::MakeFromId(VirtualShadowMapIds[VirtualShadowMapIdsOffset + LinearThreadId])
47 Иначе
49   Записывает в bValid значение true
50   Записывает в VirtualShadowMapHandle значение FVirtualShadowMapHandle::MakeFromId(VirtualShadowMapIds[VirtualShadowMapIdsOffset + DispatchThreadId.z])
53   Записывает в LoopStart значение DispatchThreadId.xy
54   Записывает в LoopStride значение PerPageDispatchDimXY
57 Если (VirtualShadowMapHandle.IsSinglePage())
59   Записывает в MipLevelStart значение VSM_MAX_MIP_LEVELS - 1u
60   Записывает в MipLevelEnd значение VSM_MAX_MIP_LEVELS
62 Иначе
64   Объявляет — const FVirtualShadowMapProjectionShaderData ProjectionData = GetVirtualShadowMapProjectionData(VirtualShadowMapHandle);
65   Записывает в MipLevelStart значение ProjectionData.MinMipLevel
66   Записывает в MipLevelEnd значение VSM_MAX_MIP_LEVELS
67   Если (ProjectionData.LightType == LIGHT_TYPE_DIRECTIONAL)
69     Записывает в MipLevelEnd значение 1u
```

<a id="sym-930359"></a>

## FPerPageDispatchSetup::GetLoopEnd

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPerPageDispatch.ush, строка 74 · function

```
uint FPerPageDispatchSetup::GetLoopEnd(uint MipLevel)
```

AST · строки 74–77

```
76 Возвращает VSM_LEVEL0_DIM_PAGES_XY >> MipLevel
```

<a id="sym-930360"></a>

## FPerPageDispatchSetup::ExecuteInternal

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPerPageDispatch.ush, строка 80 · function

```
void FPerPageDispatchSetup::ExecuteInternal(inout FWorkType Work)
```

AST · строки 80–99

```
82 Если (VirtualShadowMapHandle.IsSinglePage())
84   Записывает в MipLevelStart значение VSM_MAX_MIP_LEVELS - 1u
85   Записывает в MipLevelEnd значение VSM_MAX_MIP_LEVELS
87 Иначе
89   Объявляет — const FVirtualShadowMapProjectionShaderData ProjectionData = GetVirtualShadowMapProjectionData(VirtualShadowMapHandle);
90   Записывает в MipLevelStart значение ProjectionData.MinMipLevel
91   Записывает в MipLevelEnd значение VSM_MAX_MIP_LEVELS
93   Если (ProjectionData.LightType == LIGHT_TYPE_DIRECTIONAL)
95     Записывает в MipLevelEnd значение 1u
98 Вызывает Work.Run(this)
```

<a id="sym-930361"></a>

## FPerPageDispatchSetup::Execute

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPerPageDispatch.ush, строка 102 · function

```
void FPerPageDispatchSetup::Execute(uint3 DispatchThreadId,inout FWorkType Work)
```

AST · строки 102–128

```
104 Записывает в bValid значение false
105 Записывает в VirtualShadowMapHandle значение FVirtualShadowMapHandle::MakeInvalid()
106 Если (bUseThreadPerId)
109   Записывает в LoopStart значение uint2(0u, 0u)
110   Записывает в LoopStride значение 1
112   Объявляет — uint LinearThreadId = DispatchThreadId.y * PerPageDispatchDimXY + DispatchThreadId.x;
113   Если (LinearThreadId < NumVirtualShadowMapIds)
115     Записывает в VirtualShadowMapHandle значение FVirtualShadowMapHandle::MakeFromId(VirtualShadowMapIds[VirtualShadowMapIdsOffset + LinearThreadId])
116     Вызывает ExecuteInternal(Work)
118   Завершает вызов без значения
121 Записывает в VirtualShadowMapHandle значение FVirtualShadowMapHandle::MakeFromId(VirtualShadowMapIds[VirtualShadowMapIdsOffset + DispatchThreadId.z])
124 Записывает в LoopStart значение DispatchThreadId.xy
125 Записывает в LoopStride значение PerPageDispatchDimXY
127 Вызывает ExecuteInternal(Work)
```

<a id="sym-930362"></a>

## GetPhysicalPageListStart

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 45 · function

```
int GetPhysicalPageListStart(int PageList)
```

AST · строки 45–48

```
47 Возвращает PageList * (VirtualShadowMap.MaxPhysicalPages + 1)
```

<a id="sym-930363"></a>

## GetPhysicalPageListItem

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 50 · function

```
int GetPhysicalPageListItem(uint PageList,int Index)
```

AST · строки 50–53

```
52 Возвращает OutPhysicalPageLists[GetPhysicalPageListStart(PageList) + Index]
```

<a id="sym-930364"></a>

## SetPhysicalPageListItem

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 55 · function

```
void SetPhysicalPageListItem(uint PageList,int Index,int Value)
```

AST · строки 55–59

```
58 Записывает в OutPhysicalPageLists[GetPhysicalPageListStart(PageList) + Index] значение Value
```

<a id="sym-930365"></a>

## GetPhysicalPageListCount

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 61 · function

```
int GetPhysicalPageListCount(int PageList)
```

AST · строки 61–64

```
63 Возвращает OutPhysicalPageLists[GetPhysicalPageListStart(PageList) + VirtualShadowMap.MaxPhysicalPages]
```

<a id="sym-930366"></a>

## SetPhysicalPageListCount

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 66 · function

```
void SetPhysicalPageListCount(int PageList,int NewCount)
```

AST · строки 66–69

```
68 Записывает в OutPhysicalPageLists[GetPhysicalPageListStart(PageList) + VirtualShadowMap.MaxPhysicalPages] значение NewCount
```

<a id="sym-930367"></a>

## PushPhysicalPageList

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 71 · function

```
bool PushPhysicalPageList(uint PageList,int PhysicalPageIndex)
```

AST · строки 71–87

```
73 Объявляет — uint PageListStart = GetPhysicalPageListStart(PageList);
75 Объявляет — int Offset = 0;
76 Вызывает WaveInterlockedAddScalar_(OutPhysicalPageLists[PageListStart + VirtualShadowMap.MaxPhysicalPages], 1, Offset)
78 Если (Offset < VirtualShadowMap.MaxPhysicalPages)
80   Записывает в OutPhysicalPageLists[PageListStart + Offset] значение PhysicalPageIndex
81   Возвращает true
83 Иначе
85   Возвращает false
```

<a id="sym-930368"></a>

## PopPhysicalPageList

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 90 · function

```
int PopPhysicalPageList(uint PageList)
```

AST · строки 90–105

```
92 Объявляет — uint PageListStart = GetPhysicalPageListStart(PageList);
93 Объявляет — int Offset = 0;
95 Ветка препроцессора — #if 1
96   Вызывает WaveInterlockedAddScalar_(OutPhysicalPageLists[PageListStart + VirtualShadowMap.MaxPhysicalPages], -1, Offset)
97   Ветка препроцессора — #else
99     Вызывает InterlockedAdd(OutPhysicalPageLists[PageListStart + VirtualShadowMap.MaxPhysicalPages], -1, Offset)
103 Операция — --Offset
104 Возвращает Offset < 0 ? INDEX_NONE : OutPhysicalPageLists[PageListStart + Offset]
```

<a id="sym-930369"></a>

## checkStructuredBufferAccessSlow

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 166 · prototype

```
checkStructuredBufferAccessSlow(OutPhysicalPageMetaData,PhysicalPageIndex)
```

[Одноимённые определения макроса](macros.md#macro-2277)

Употребления имени в той же области · [строка 98](symbols-0923.md#sym-922378) · [строка 108](symbols-0923.md#sym-922379) · [строка 152](symbols-0923.md#sym-922381) · [строка 59](symbols-0923.md#sym-922912)

<a id="sym-930370"></a>

## checkStructuredBufferAccessSlow

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 264 · prototype

```
checkStructuredBufferAccessSlow(OutPhysicalPageMetaData,PhysicalPageIndex)
```

[Одноимённые определения макроса](macros.md#macro-2277)

Употребления имени в той же области · [строка 98](symbols-0923.md#sym-922378) · [строка 108](symbols-0923.md#sym-922379) · [строка 152](symbols-0923.md#sym-922381) · [строка 59](symbols-0923.md#sym-922912)

<a id="sym-930371"></a>

## StatsBufferInterlockedInc

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 387 · prototype

```
StatsBufferInterlockedInc(VSM_STAT_REQUESTED_THIS_FRAME_PAGES)
```

Вхождение вызова · строки 387–387

```
387 В теле другой функции вызывается StatsBufferInterlockedInc(VSM_STAT_REQUESTED_THIS_FRAME_PAGES). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930372"></a>

## PushPhysicalPageList

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 389 · prototype

```
PushPhysicalPageList(PHYSICAL_PAGE_LIST_REQUESTED,PhysicalPageIndex)
```

Употребления имени в той же области · [строка 493](symbols-0931.md#sym-930380)

Комментарий исходника

```
Remove from LRU list and add to requested list
```

<a id="sym-930373"></a>

## StatsBufferInterlockedInc

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 406 · prototype

```
StatsBufferInterlockedInc(VSM_STAT_STATIC_INVALIDATED_PAGES)
```

Вхождение вызова · строки 406–406

```
406 В теле другой функции вызывается StatsBufferInterlockedInc(VSM_STAT_STATIC_INVALIDATED_PAGES). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930374"></a>

## StatsBufferInterlockedInc

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 410 · prototype

```
StatsBufferInterlockedInc(VSM_STAT_STATIC_CACHED_PAGES)
```

Вхождение вызова · строки 410–410

```
410 В теле другой функции вызывается StatsBufferInterlockedInc(VSM_STAT_STATIC_CACHED_PAGES). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930375"></a>

## StatsBufferInterlockedInc

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 414 · prototype

```
StatsBufferInterlockedInc(VSM_STAT_DYNAMIC_INVALIDATED_PAGES)
```

Вхождение вызова · строки 414–414

```
414 В теле другой функции вызывается StatsBufferInterlockedInc(VSM_STAT_DYNAMIC_INVALIDATED_PAGES). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930376"></a>

## StatsBufferInterlockedInc

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 418 · prototype

```
StatsBufferInterlockedInc(VSM_STAT_DYNAMIC_CACHED_PAGES)
```

Вхождение вызова · строки 418–418

```
418 В теле другой функции вызывается StatsBufferInterlockedInc(VSM_STAT_DYNAMIC_CACHED_PAGES). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930377"></a>

## StatsBufferInterlockedInc

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 447 · prototype

```
StatsBufferInterlockedInc(VSM_STAT_WPO_CONSIDERED_PAGES)
```

Вхождение вызова · строки 447–447

```
447 В теле другой функции вызывается StatsBufferInterlockedInc(VSM_STAT_WPO_CONSIDERED_PAGES). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930378"></a>

## StatsBufferInterlockedInc

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 464 · prototype

```
StatsBufferInterlockedInc(VSM_STAT_EMPTY_PAGES)
```

Вхождение вызова · строки 464–464

```
464 В теле другой функции вызывается StatsBufferInterlockedInc(VSM_STAT_EMPTY_PAGES). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930379"></a>

## PushPhysicalPageList

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 465 · prototype

```
PushPhysicalPageList(PHYSICAL_PAGE_LIST_EMPTY,PhysicalPageIndex)
```

Вхождение вызова · строки 465–465

```
465 В теле другой функции вызывается PushPhysicalPageList(PHYSICAL_PAGE_LIST_EMPTY, PhysicalPageIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930380"></a>

## AllocateNewPageMappings

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 475 · function

```
void AllocateNewPageMappings(FVirtualShadowMapHandle VirtualShadowMapHandle,FVSMPageOffset GlobalPageOffset,uint MipLevel,uint2 PageAddress)
```

AST · строки 475–541

```
477 Объявляет — const uint RequestFlags = PageRequestFlags[GlobalPageOffset.GetResourceAddress()];
478 Если (RequestFlags != 0)
481   Объявляет — const uint PageFlags = (OutPageFlags[GlobalPageOffset.GetResourceAddress()] & VSM_PAGE_FLAGS_BITS_MASK);
483   Если (PageFlags == 0u)
485     Вызывает StatsBufferInterlockedInc(VSM_STAT_REQUESTED_THIS_FRAME_PAGES)
487     Объявляет — int PhysicalPageIndex = PopPhysicalPageList(PHYSICAL_PAGE_LIST_AVAILABLE);
488     Если (PhysicalPageIndex >= 0)
490       Вызывает StatsBufferInterlockedInc(VSM_STAT_ALLOCATED_NEW)
493       Вызывает PushPhysicalPageList(PHYSICAL_PAGE_LIST_REQUESTED, PhysicalPageIndex)
495       Объявляет — uint2 PhysicalPageAddress = VSMPhysicalIndexToPageAddress(PhysicalPageIndex);
499       Объявляет — uint PrevPhysicalFlags = 0;
501       Объявляет — FPhysicalPageMetaData PrevMetaData = OutPhysicalPageMetaData[PhysicalPageIndex];
502       Записывает в PrevPhysicalFlags значение PrevMetaData.Flags
503       Если (PrevPhysicalFlags & VSM_FLAG_ALLOCATED)
505         Объявляет — FVSMPageOffset PrevGlobalPageOffset = CalcPageOffset(FVirtualShadowMapHandle::MakeFromId(PrevMetaData.VirtualShadowMapId), PrevMetaData.MipLevel, PrevMetaData.PageAddress);
506         Записывает в OutPageTable[PrevGlobalPageOffset.GetResourceAddress()] значение 0
507         Записывает в OutPageFlags[PrevGlobalPageOffset.GetResourceAddress()] значение 0
511       Объявляет — uint RequestAuxFlags = RequestFlags & VSM_FLAG_AUX_MASK;
512       Объявляет — uint Flags = VSM_FLAG_ALLOCATED | VSM_FLAG_DYNAMIC_UNCACHED | VSM_FLAG_STATIC_UNCACHED | RequestAuxFlags;
515       Записывает в OutPageTable[GlobalPageOffset.GetResourceAddress()] значение ShadowEncodePageTable(PhysicalPageAddress, true, (Flags & VSM_FLAG_SECONDARY_REQUEST) != 0u)
516       Записывает в OutPageFlags[GlobalPageOffset.GetResourceAddress()] значение Flags
518       Объявляет — const FVirtualShadowMapProjectionShaderData Projection = GetVirtualShadowMapProjectionData(VirtualShadowMapHandle);
519       Объявляет — uint PhysicalFlags = (Projection.bUnCached ? VSM_EXTENDED_FLAG_VIEW_UNCACHED : 0U);
525       Записывает в OutPhysicalPageMetaData[PhysicalPageIndex].Flags значение Flags | PhysicalFlags
526       Записывает в OutPhysicalPageMetaData[PhysicalPageIndex].LastRequestedSceneFrameNumber значение VirtualShadowMap.SceneFrameNumber
527       Записывает в OutPhysicalPageMetaData[PhysicalPageIndex].VirtualShadowMapId значение VirtualShadowMapHandle.Id
528       Записывает в OutPhysicalPageMetaData[PhysicalPageIndex].MipLevel значение MipLevel
529       Записывает в OutPhysicalPageMetaData[PhysicalPageIndex].PageAddress значение PageAddress
531     Иначе
```

<a id="sym-930381"></a>

## ClearMip

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 560 · function

```
void ClearMip(RWTexture2D<uint> OutDestBufferMip,uint HMipLevel,FVirtualSMLevelOffset LevelOffset,uint2 PageCoord,uint SampleStrideLocal,uint MipLevel)
```

AST · строки 560–568

```
562 Объявляет — uint LevelDim = CalcLevelDimsPages(MipLevel + HMipLevel) * SampleStrideLocal;
563 Объявляет — uint2 HMipOffset = (LevelOffset.LevelTexelOffset * SampleStrideLocal) >> HMipLevel;
564 Если (all(PageCoord < LevelDim))
566   Записывает в OutDestBufferMip[HMipOffset + PageCoord] значение ClearValue
```

<a id="sym-930382"></a>

## FClearPageTableWorker::Run

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 574 · function

```
void FClearPageTableWorker::Run(FPerPageDispatchSetup Setup)
```

AST с фрагментами · строки 574–632

```
576 Цикл — for (uint MipLevel = Setup.MipLevelStart; MipLevel < Setup.MipLevelEnd; ++MipLevel)
578   Объявляет — FVirtualSMLevelOffset LevelOffset = CalcPageTableLevelOffset(Setup.VirtualShadowMapHandle, MipLevel);
580   Объявляет — uint LoopEndXY = Setup.GetLoopEnd(MipLevel);
581   Цикл — for (uint PageY = Setup.LoopStart.y; PageY < LoopEndXY; PageY += Setup.LoopStride)
583     Цикл — for (uint PageX = Setup.LoopStart.x; PageX < LoopEndXY; PageX += Setup.LoopStride)
585       Объявляет — const FVSMPageOffset PageOffset = CalcPageOffset(LevelOffset, MipLevel, uint2(PageX, PageY));
586       Объявляет — BRANCH if (SampleStride == 2u)
589       Записывает в OutDestBuffer[PageOffset.GetResourceAddress() * 2u + uint2(0u, 0u)] значение ClearValue
590       Записывает в OutDestBuffer[PageOffset.GetResourceAddress() * 2u + uint2(1u, 0u)] значение ClearValue
591       Записывает в OutDestBuffer[PageOffset.GetResourceAddress() * 2u + uint2(0u, 1u)] значение ClearValue
592       Записывает в OutDestBuffer[PageOffset.GetResourceAddress() * 2u + uint2(1u, 1u)] значение ClearValue
593       Ветка препроцессора — #if HAS_MIP_LEVELS
595         Операция — #define DO_MIP_LEVEL(_HLevel_) ClearMip(OutDestBufferMips_##_HLevel_,_HLevel_ + 1, LevelOffset, uint2(PageX, PageY), 2u, MipLevel)
596         Вызывает DO_MIP_LEVEL(0)
597         Вызывает DO_MIP_LEVEL(1)
598         Вызывает DO_MIP_LEVEL(2)
599         Вызывает DO_MIP_LEVEL(3)
600         Вызывает DO_MIP_LEVEL(4)
601         Вызывает DO_MIP_LEVEL(5)
603         Ветка препроцессора — #if NUM_MIP_LEVELS > 7
604           Вызывает DO_MIP_LEVEL(6)
606         Операция — #undef DO_MIP_LEVEL
610       Операция — else { OutDestBuffer[PageOffset.GetResourceAddress()] = ClearValue
614       Ветка препроцессора — #if HAS_MIP_LEVELS
615         Операция — #define DO_MIP_LEVEL(_HLevel_) ClearMip(OutDestBufferMips_##_HLevel_,_HLevel_ + 1, LevelOffset, uint2(PageX, PageY), 1u, MipLevel)
616         Вызывает DO_MIP_LEVEL(0)
617         Вызывает DO_MIP_LEVEL(1)
618         Вызывает DO_MIP_LEVEL(2)
619         Вызывает DO_MIP_LEVEL(3)
620         Вызывает DO_MIP_LEVEL(4)
621         Вызывает DO_MIP_LEVEL(5)
623         Ветка препроцессора — #if NUM_MIP_LEVELS > 7
624           Вызывает DO_MIP_LEVEL(6)
626         Операция — #undef DO_MIP_LEVEL
```

<a id="sym-930383"></a>

## Execute

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 642 · prototype

```
Setup. Execute(DispatchThreadId,ClearPageTableWorker)
```

Реализация для этой записи пока не установлена.

<a id="sym-930384"></a>

## FAllocateNewPageMappingsWorker::Run

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 651 · function

```
void FAllocateNewPageMappingsWorker::Run(FPerPageDispatchSetup Setup)
```

AST · строки 651–665

```
653 Цикл — for (uint MipLevel = Setup.MipLevelStart; MipLevel < Setup.MipLevelEnd; ++MipLevel)
655   Объявляет — uint LoopEndXY = Setup.GetLoopEnd(MipLevel);
656   Цикл — for (uint PageY = Setup.LoopStart.y; PageY < LoopEndXY; PageY += Setup.LoopStride)
658     Цикл — for (uint PageX = Setup.LoopStart.x; PageX < LoopEndXY; PageX += Setup.LoopStride)
660       Объявляет — const FVSMPageOffset PageOffset = CalcPageOffset(Setup.VirtualShadowMapHandle, MipLevel, uint2(PageX, PageY));
661       Вызывает AllocateNewPageMappings(Setup.VirtualShadowMapHandle, PageOffset, MipLevel, uint2(PageX, PageY))
```

<a id="sym-930385"></a>

## Execute

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 675 · prototype

```
Setup. Execute(DispatchThreadId,AllocateNewPageMappingsWorker)
```

Реализация для этой записи пока не установлена.

<a id="sym-930386"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 714 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

Комментарий исходника

```
This should already be accounted for internally by ThreadGroupPrefixSum, but putting one here
to be absolutely sure.
```

<a id="sym-930387"></a>

## SetPhysicalPageListCount

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 720 · prototype

```
SetPhysicalPageListCount(PHYSICAL_PAGE_LIST_AVAILABLE,TotalCount)
```

Вхождение вызова · строки 720–720

```
720 В теле другой функции вызывается SetPhysicalPageListCount(PHYSICAL_PAGE_LIST_AVAILABLE, TotalCount). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930388"></a>

## SetPhysicalPageListCount

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 751 · prototype

```
SetPhysicalPageListCount(OutputList,NewOutputCount)
```

Вхождение вызова · строки 751–751

```
751 В теле другой функции вызывается SetPhysicalPageListCount(OutputList, NewOutputCount). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930389"></a>

## MergePhysicalPixel

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 805 · function

```
void MergePhysicalPixel(uint2 PixelCoord)
```

AST · строки 805–811

```
808 Записывает в OutPhysicalPagePool[uint3(PixelCoord, 0)] значение max( OutPhysicalPagePool[uint3(PixelCoord, 0)], OutPhysicalPagePool[uint3(PixelCoord, GetVirtualShadowMapStaticArrayIndex())])
```

<a id="sym-930390"></a>

## EmitPageToProcess

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 838 · function

```
void EmitPageToProcess(RWBuffer<uint> OutIndirectArgsBuffer,uint ArgsBufferOffset,RWStructuredBuffer<uint> OutSelectedPhysicalIndexBuffer,uint PhysicalPageIndex)
```

AST · строки 838–844

```
840 Объявляет — int GroupCount = 0;
842 Вызывает WaveInterlockedAddScalar_(OutIndirectArgsBuffer[ArgsBufferOffset], TILES_PER_PAGE_1D, GroupCount)
843 Записывает в OutSelectedPhysicalIndexBuffer[GroupCount >> LOG2_TILES_PER_PAGE_1D] значение PhysicalPageIndex
```

<a id="sym-930391"></a>

## EmitPageToProcess

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 846 · function

```
void EmitPageToProcess(RWBuffer<uint> OutIndirectArgsBuffer,RWStructuredBuffer<uint> OutSelectedPhysicalIndexBuffer,uint PhysicalPageIndex)
```

Передаёт управление EmitPageToProcess с аргументами OutIndirectArgsBuffer, 0u, OutSelectedPhysicalIndexBuffer, PhysicalPageIndex. Сам вызов записан как отдельная инструкция.

AST · строки 846–849

```
848 Вызывает EmitPageToProcess(OutIndirectArgsBuffer, 0u, OutSelectedPhysicalIndexBuffer, PhysicalPageIndex)
```

<a id="sym-930392"></a>

## StatsBufferInterlockedInc

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 885 · prototype

```
StatsBufferInterlockedInc(VSM_STAT_NUM_PAGES_TO_CLEAR)
```

Вхождение вызова · строки 885–885

```
885 В теле другой функции вызывается StatsBufferInterlockedInc(VSM_STAT_NUM_PAGES_TO_CLEAR). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930393"></a>

## EmitPageToProcess

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 897 · prototype

```
EmitPageToProcess(OutInitializePagesIndirectArgsBuffer,OutPhysicalPagesToInitialize,PhysicalPageIndex)
```

Вхождение вызова · строки 897–897

```
897 В теле другой функции вызывается EmitPageToProcess(OutInitializePagesIndirectArgsBuffer, OutPhysicalPagesToInitialize, PhysicalPageIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930394"></a>

## StatsBufferInterlockedInc

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 898 · prototype

```
StatsBufferInterlockedInc(VSM_STAT_NUM_PAGES_TO_CLEAR)
```

Вхождение вызова · строки 898–898

```
898 В теле другой функции вызывается StatsBufferInterlockedInc(VSM_STAT_NUM_PAGES_TO_CLEAR). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930395"></a>

## GetTileInputSetup

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 915 · function

```
FTileInputSetup GetTileInputSetup(uint GroupIndex)
```

AST · строки 915–924

```
917 Объявляет — FTileInputSetup Result;
918 Записывает в Result.PageInputIndex значение GroupIndex >> LOG2_TILES_PER_PAGE_1D
920 Объявляет — const uint LocalTileIndex = GroupIndex & TILES_PER_PAGE_1D_MASK;
922 Записывает в Result.TileOffsetInPage значение uint2(LocalTileIndex & TILES_PER_PAGE_XY_MASK, LocalTileIndex >> LOG2_TILES_PER_PAGE_XY) << LOG2_TILE_SIZE_XY
923 Возвращает Result
```

<a id="sym-930396"></a>

## GetTileSetupBase

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 937 · function

```
FTileSetup GetTileSetupBase(uint GroupIndex,StructuredBuffer<uint> PageIndexBuffer)
```

AST · строки 937–955

```
939 Объявляет — FTileInputSetup TileInputSetup = GetTileInputSetup(GroupIndex);
940 Объявляет — FTileSetup Result;
941 Записывает в Result.TileOffsetInPage значение TileInputSetup.TileOffsetInPage
943 Записывает в Result.PageIndex значение PageIndexBuffer[TileInputSetup.PageInputIndex]
944 Записывает в Result.ArrayIndex значение 0u
946 Если (Result.PageIndex >= VirtualShadowMap.MaxPhysicalPages)
949   Обновляет Result.PageIndex операцией -= с VirtualShadowMap.MaxPhysicalPages
950   Записывает в Result.ArrayIndex значение 1u
952 Записывает в Result.PhysPageAddress значение VSMPhysicalIndexToPageAddress(Result.PageIndex)
954 Возвращает Result
```

<a id="sym-930397"></a>

## GetTileSetup

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 957 · function

```
FTileSetup GetTileSetup(uint GroupIndex,StructuredBuffer<uint> PageIndexBuffer)
```

AST · строки 957–962

```
959 Объявляет — FTileSetup Result = GetTileSetupBase(GroupIndex, PageIndexBuffer);
960 Записывает в Result.MetaData значение PhysicalPageMetaData[Result.PageIndex]
961 Возвращает Result
```

<a id="sym-930398"></a>

## GetTileOffset

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 964 · function

```
uint3 GetTileOffset(uint GroupIndex,StructuredBuffer<uint> PageIndexBuffer,inout FPhysicalPageMetaData OutMetaData)
```

AST · строки 964–972

```
966 Объявляет — FTileSetup TileSetup = GetTileSetup(GroupIndex, PageIndexBuffer);
967 Записывает в OutMetaData значение TileSetup.MetaData
970 Объявляет — const uint2 TileOffset = (TileSetup.PhysPageAddress << VSM_LOG2_PAGE_SIZE) + TileSetup.TileOffsetInPage;
971 Возвращает uint3(TileOffset, TileSetup.ArrayIndex)
```

<a id="sym-930399"></a>

## GetTileBasePos

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 974 · function

```
uint3 GetTileBasePos(uint2 TileThreadID,uint GroupIndex,StructuredBuffer<uint> PageIndexBuffer,inout FPhysicalPageMetaData OutMetaData)
```

AST · строки 974–982

```
977 Объявляет — const uint3 TileOffset = GetTileOffset(GroupIndex, PageIndexBuffer, OutMetaData);
979 Объявляет — const uint2 BasePos = TileOffset.xy + (TileThreadID.xy << 1u);
981 Возвращает uint3(BasePos, TileOffset.z)
```

<a id="sym-930400"></a>

## GetTileBasePos

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 984 · function

```
uint3 GetTileBasePos(uint2 TileThreadID,uint GroupIndex,StructuredBuffer<uint> PageIndexBuffer)
```

AST · строки 984–988

```
986 Объявляет — FPhysicalPageMetaData TmpMetaData;
987 Возвращает GetTileBasePos(TileThreadID, GroupIndex, PageIndexBuffer, TmpMetaData)
```

<a id="sym-930401"></a>

## WaveInterlockedAddScalar_

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 1047 · prototype

```
WaveInterlockedAddScalar_(OutPostProcessPagesIndirectArgsBuffer[PostProcessPagesIndirectArgsBufferStride * 1],VSM_PAGE_SIZE,GroupCount)
```

[Одноимённые определения макроса](macros.md#macro-2039)

Комментарий исходника

```
For separable filter, each page needs VSM_PAGE_SIZE (one per row/col) thread groups
```

<a id="sym-930402"></a>

## StatsBufferInterlockedInc

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 1057 · prototype

```
StatsBufferInterlockedInc(VSM_STAT_PREFILTERED_DISTANT_PAGES)
```

Вхождение вызова · строки 1057–1057

```
1057 В теле другой функции вызывается StatsBufferInterlockedInc(VSM_STAT_PREFILTERED_DISTANT_PAGES). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930403"></a>

## StatsBufferInterlockedInc

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 1067 · prototype

```
StatsBufferInterlockedInc(VSM_STAT_NUM_PAGES_TO_MERGE)
```

Вхождение вызова · строки 1067–1067

```
1067 В теле другой функции вызывается StatsBufferInterlockedInc(VSM_STAT_NUM_PAGES_TO_MERGE). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930404"></a>

## EmitPageToProcess

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 1068 · prototype

```
EmitPageToProcess(OutPostProcessPagesIndirectArgsBuffer,OutPhysicalPagesToMerge,PhysicalPageIndex)
```

Вхождение вызова · строки 1068–1068

```
1068 В теле другой функции вызывается EmitPageToProcess(OutPostProcessPagesIndirectArgsBuffer, OutPhysicalPagesToMerge, PhysicalPageIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930405"></a>

## CalculateOcclusion

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 1091 · function

```
float CalculateOcclusion(float ShadowMapDepth,float TestDepth,float TransitionScale)
```

AST · строки 1091–1108

```
1093 Ветка препроцессора — #if 0
1095   Если (ShadowMapDepth < TestDepth)
1097     Возвращает 1.0f
1099   Объявляет — float Alpha = ShadowMapDepth - TestDepth;
1100   Возвращает 1.0f - saturate(Alpha * TransitionScale)
1101   Ветка препроцессора — #else
1102     Если (ShadowMapDepth > TestDepth)
1104       Возвращает 0.0f
1106     Возвращает 1.0f
```

<a id="sym-930406"></a>

## CalcBorderSampleCoord

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 1123 · function

```
FBorderSampleData CalcBorderSampleCoord(FVirtualSMLevelOffset Level0Offset,uint GroupThreadIndex,uint2 vPageIn,uint RowOrCol,int2 Axis)
```

AST · строки 1123–1158

```
1125 Объявляет — FBorderSampleData BorderSampleData = (FBorderSampleData)0;
1127 Если (GroupThreadIndex < SEPARABLE_KERNEL_EXT * 2)
1130   Объявляет — int BorderId = GroupThreadIndex / SEPARABLE_KERNEL_EXT;
1131   Объявляет — int2 vPage = int2(vPageIn) + Axis * int((BorderId << 1) - 1);
1134   Записывает в BorderSampleData.DestTempIndex значение (GroupThreadIndex % SEPARABLE_KERNEL_EXT) + (VSM_PAGE_SIZE + SEPARABLE_KERNEL_EXT) * BorderId
1136   Объявляет — uint2 pPage = (uint2)0;
1137   Если (VirtualToPhysicalPage(Level0Offset, 0u, vPage, pPage))
1139     Объявляет — uint2 PhysPagePos = pPage << VSM_LOG2_PAGE_SIZE;
1141     Объявляет — uint SrcPageCoordXY = (VSM_PAGE_SIZE - SEPARABLE_KERNEL_EXT) * (1 - BorderId) + (GroupThreadIndex % SEPARABLE_KERNEL_EXT);
1142     Объявляет — uint2 Offset = uint2(SrcPageCoordXY, RowOrCol);
1143     Если (Axis.y)
1145       Вызывает Swap(Offset.x, Offset.y)
1147     Записывает в BorderSampleData.SrcPos значение PhysPagePos + Offset
1148     Записывает в BorderSampleData.bSrcPosValid значение true
1150   Иначе
1153     Объявляет — int BorderIndex = SEPARABLE_KERNEL_EXT + (VSM_PAGE_SIZE - 1u) * BorderId;
1154     Записывает в TmpRowCol[BorderSampleData.DestTempIndex] значение TmpRowCol[BorderIndex]
1157 Возвращает BorderSampleData
```

<a id="sym-930407"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 1195 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-930408"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 1204 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-930409"></a>

## SampleVirtualShadowMapDirectionalPrefilteredDistantMappedPrev

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 1243 · function

```
bool SampleVirtualShadowMapDirectionalPrefilteredDistantMappedPrev(FVirtualShadowMapHandle MappedClipmapHandle,float3 TranslatedWorldPositionView,inout float OutShadowFactor)
```

AST · строки 1243–1255

```
1245 Объявляет — float2 VirtualTexelAddressFloat = ViewTranslatedWorldToVirtualTexel(GetVirtualShadowMapProjectionData(MappedClipmapHandle, PrevProjectionData), TranslatedWorldPositionView);
1247 Объявляет — FVirtualShadowMapFilterableContext Context;
1248 Записывает в Context.PrefilteredDistantPhysicalPagePool значение PrevPrefilteredDistantPhysicalPagePool
1249 Записывает в Context.PageTable значение PrevPageTable
1250 Записывает в Context.bHavePrevReceiverMasks значение bHavePrevReceiverMasks != 0u
1251 Записывает в Context.PageReceiverMasks значение PrevPageReceiverMasks
1253 Объявляет — FVirtualSMLevelOffset PageTableLevelOffset = CalcPageTableLevelOffset(MappedClipmapHandle, 0u);
1254 Возвращает Context.SampleBilinearReceiverMask(PageTableLevelOffset, VirtualTexelAddressFloat, OutShadowFactor)
```

<a id="sym-930410"></a>

## SampleVirtualShadowMapDirectionalPrefilteredDistantPrev

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 1257 · function

```
bool SampleVirtualShadowMapDirectionalPrefilteredDistantPrev(FVirtualShadowMapHandle BaseVirtualShadowMapHandle,FDFVector3 WoldPosition,inout float OutShadowFactor)
```

AST · строки 1257–1278

```
1259 Объявляет — FVirtualShadowMapProjectionShaderData BaseProjectionData = GetVirtualShadowMapProjectionData(BaseVirtualShadowMapHandle, PrevProjectionData);
1261 Объявляет — float3 PrevTranslatedWorldPositionShadow = DFAddDemote(WoldPosition, BaseProjectionData.PreViewTranslation);
1263 Объявляет — float3 PrevTranslatedWorldPositionView = PrevTranslatedWorldPositionShadow - BaseProjectionData.ClipmapWorldOriginOffset;
1265 Вызывает checkSlow(BaseProjectionData.LightType == LIGHT_TYPE_DIRECTIONAL)
1270 Объявляет — const float ClipmapLevelFloat = CalcBiasedAbsoluteClipmapLevelForSampling(BaseProjectionData, length2(PrevTranslatedWorldPositionView), -1.0f);
1271 Объявляет — const int ClipmapLevel = int(floor(ClipmapLevelFloat));
1272 Объявляет — int ClipmapIndex = max(0, ClipmapLevel - BaseProjectionData.ClipmapLevel);
1274 Объявляет — FVirtualShadowMapHandle ClipmapLevelVirtualShadowMapHandle = BaseVirtualShadowMapHandle.MakeOffset(ClipmapIndex);
1275 Возвращает SampleVirtualShadowMapDirectionalPrefilteredDistantMappedPrev(ClipmapLevelVirtualShadowMapHandle, PrevTranslatedWorldPositionView, OutShadowFactor)
1277 Возвращает false
```

<a id="sym-930411"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 1300 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-930412"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 1311 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-930413"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 1328 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-930414"></a>

## MapToNeighborClamp

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 1382 · function

```
void MapToNeighborClamp(FVirtualSMLevelOffset PageTableLevelOffset,int2 Dir,uint2 DestPPage,uint2 DestVPage,inout uint2 DstPhysBaseAddress,inout uint2 SrcPhysBaseAddress)
```

AST · строки 1382–1397

```
1385 Объявляет — int2 SrcVPage = int2(DestVPage) + Dir;
1386 Объявляет — uint2 SrcPPage = DestPPage;
1387 Объявляет — uint2 Offset = uint2(max(Dir, 0) * (VSM_PAGE_SIZE - 1u));
1388 Объявляет — uint2 SrcOffset = Offset;
1389 Если (VirtualToPhysicalPage(PageTableLevelOffset, 0u, SrcVPage, SrcPPage))
1391   Записывает в SrcOffset значение uint2(max(-Dir, 0) * (VSM_PAGE_SIZE - 1u))
1395 Записывает в DstPhysBaseAddress значение DestPPage * VSM_PREFILTERED_DISTANT_PAGE_SIZE + uint2(VSM_PREFILTERED_DISTANT_BORDER_SIZE, VSM_PREFILTERED_DISTANT_BORDER_SIZE) + Offset + Dir
1396 Записывает в SrcPhysBaseAddress значение SrcPPage * VSM_PREFILTERED_DISTANT_PAGE_SIZE + uint2(VSM_PREFILTERED_DISTANT_BORDER_SIZE, VSM_PREFILTERED_DISTANT_BORDER_SIZE) + SrcOffset
```

<a id="sym-930415"></a>

## CopyBorderRowColClamp

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 1399 · function

```
void CopyBorderRowColClamp(FVirtualSMLevelOffset PageTableLevelOffset,int2 Dir,uint2 DestPPage,uint2 DestVPage,uint GroupThreadIndex)
```

AST · строки 1399–1406

```
1401 Объявляет — uint2 SrcPhysBaseAddress;
1402 Объявляет — uint2 DstPhysBaseAddress;
1403 Вызывает MapToNeighborClamp(PageTableLevelOffset, Dir, DestPPage, DestVPage, DstPhysBaseAddress, SrcPhysBaseAddress)
1404 Объявляет — uint2 ThreadOffset = abs(Dir).yx * GroupThreadIndex;
1405 Записывает в InOutPrefilteredDistantPhysicalPagePool[DstPhysBaseAddress + ThreadOffset] значение InOutPrefilteredDistantPhysicalPagePool[SrcPhysBaseAddress + ThreadOffset]
```

<a id="sym-930416"></a>

## MapToNeighborClamp

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 1445 · prototype

```
MapToNeighborClamp(PageTableLevelOffset,Dir,CurrentPhysPageAddress,DestVPage,DstPhysBaseAddress,SrcPhysBaseAddress)
```

Вхождение вызова · строки 1445–1445

```
1445 В теле другой функции вызывается MapToNeighborClamp(PageTableLevelOffset, Dir, CurrentPhysPageAddress, DestVPage, DstPhysBaseAddress, SrcPhysBaseAddress). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930417"></a>

## AccumulateShadowFactor

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 1458 · function

```
void AccumulateShadowFactor(FVirtualShadowMapFilterableContext Context,FShadowPhysicalPage ShadowPhysicalPage,float2 VirtualTexelPos,inout float OutAccumulator)
```

AST · строки 1458–1464

```
1461 Объявляет — float ShadowFactor = 0.0f;
1462 Вызывает Context.SampleBilinear(ShadowPhysicalPage, VirtualTexelPos, ShadowFactor)
1463 Обновляет OutAccumulator операцией *= с ShadowFactor
```

<a id="sym-930418"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 1527 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-930419"></a>

## UpdateAndClearDirtyFlags

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 1580 · function

```
uint UpdateAndClearDirtyFlags(uint PhysicalPageIndex)
```

AST · строки 1580–1625

```
1582 Объявляет — bool bDynamicDirty = DirtyPageFlagsInOut[PhysicalPageIndex + 0U * VirtualShadowMap.MaxPhysicalPages] != 0U;
1583 Объявляет — bool bStaticDirty = DirtyPageFlagsInOut[PhysicalPageIndex + 1U * VirtualShadowMap.MaxPhysicalPages] != 0U;
1584 Объявляет — bool bInvalidatesDynamic = DirtyPageFlagsInOut[PhysicalPageIndex + 2U * VirtualShadowMap.MaxPhysicalPages] != 0U;
1585 Объявляет — bool bInvalidatesStatic = DirtyPageFlagsInOut[PhysicalPageIndex + 3U * VirtualShadowMap.MaxPhysicalPages] != 0U;
1586 Объявляет — bool bWPOAllowed = DirtyPageFlagsInOut[PhysicalPageIndex + 4U * VirtualShadowMap.MaxPhysicalPages] != 0U;
1587 Объявляет — bool bDeferredInvalidation = DirtyPageFlagsInOut[PhysicalPageIndex + 5U * VirtualShadowMap.MaxPhysicalPages] != 0U;
1590 Записывает в DirtyPageFlagsInOut[PhysicalPageIndex + 0U * VirtualShadowMap.MaxPhysicalPages] значение 0U
1591 Записывает в DirtyPageFlagsInOut[PhysicalPageIndex + 1U * VirtualShadowMap.MaxPhysicalPages] значение 0U
1592 Записывает в DirtyPageFlagsInOut[PhysicalPageIndex + 2U * VirtualShadowMap.MaxPhysicalPages] значение 0U
1593 Записывает в DirtyPageFlagsInOut[PhysicalPageIndex + 3U * VirtualShadowMap.MaxPhysicalPages] значение 0U
1594 Записывает в DirtyPageFlagsInOut[PhysicalPageIndex + 4U * VirtualShadowMap.MaxPhysicalPages] значение 0U
1595 Записывает в DirtyPageFlagsInOut[PhysicalPageIndex + 5U * VirtualShadowMap.MaxPhysicalPages] значение 0U
1598 Объявляет — uint Flags = OutPhysicalPageMetaData[PhysicalPageIndex].Flags;
1600 Если (Flags != 0)
1603   Если (bDynamicDirty)
1605     Обновляет Flags операцией &= с ~(VSM_EXTENDED_FLAG_DYNAMIC_INITIALIZED)
1606     Обновляет Flags операцией |= с VSM_EXTENDED_FLAG_DYNAMIC_DIRTY
1608   Если (bStaticDirty)
1610     Обновляет Flags операцией &= с ~(VSM_EXTENDED_FLAG_STATIC_INITIALIZED)
1611     Обновляет Flags операцией |= с VSM_EXTENDED_FLAG_STATIC_DIRTY
1614   Обновляет Flags операцией |= с (bInvalidatesDynamic ? VSM_EXTENDED_FLAG_INVALIDATE_DYNAMIC : 0U) | (bInvalidatesStatic ? VSM_EXTENDED_FLAG_INVALIDATE_STATIC : 0U) | (bWPOAllowed ? VSM_EXTENDED_FLAG_FORCE_CACHED : 0U) | (bDeferredInvalidation ? VSM_EXTENDED_FLAG_DEFERRED_INVALIDATION : 0U)
1621   Записывает в OutPhysicalPageMetaData[PhysicalPageIndex].Flags значение Flags
1624 Возвращает Flags
```

<a id="sym-930420"></a>

## UpdateAndClearDirtyFlags

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 1635 · prototype

```
UpdateAndClearDirtyFlags(PhysicalPageIndex)
```

Вхождение вызова · строки 1635–1635

```
1635 В теле другой функции вызывается UpdateAndClearDirtyFlags(PhysicalPageIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930421"></a>

## StatsBufferInterlockedInc

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 1670 · prototype

```
StatsBufferInterlockedInc(VSM_STAT_NUM_HZB_PAGES_BUILT)
```

Вхождение вызова · строки 1670–1670

```
1670 В теле другой функции вызывается StatsBufferInterlockedInc(VSM_STAT_NUM_HZB_PAGES_BUILT). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930422"></a>

## WaveInterlockedAddScalar_

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 1674 · prototype

```
WaveInterlockedAddScalar_(OutPagesForHZBIndirectArgsBuffer[0],TILES_PER_PAGE_1D,GroupCount)
```

[Одноимённые определения макроса](macros.md#macro-2039)

Комментарий исходника

```
Each page needs TILES_PER_PAGE_1D groups launched
```

<a id="sym-930423"></a>

## Gather4VisZ

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 1687 · function

```
float4 Gather4VisZ(uint2 PixelCoord,uint ArrayIndex)
```

AST · строки 1687–1703

```
1689 Ветка препроцессора — #if COMPILER_SUPPORTS_GATHER_UINT
1691   Объявляет — float2 UV = float2(PixelCoord + uint2(1U, 1U)) * VirtualShadowMap.RecPhysicalPoolSize.xy;
1692   Возвращает asfloat(PhysicalPagePool.Gather(PhysicalPagePoolSampler, float3(UV, ArrayIndex), 0))
1693   Ветка препроцессора — #else
1694     Объявляет — uint4 PixelRect = uint4(PixelCoord.xy, PixelCoord.xy + uint2(1U, 1U));
1695     Объявляет — uint4 UintDepths = uint4( PhysicalPagePool[uint3(PixelRect.xw, ArrayIndex)].r, // (-, +) PhysicalPagePool[uint3(PixelRect.zw, ArrayIndex)].r, // (+, +) PhysicalPagePool[uint3(PixelRect.zy, ArrayIndex)].r, // (+, -) PhysicalPagePool[uint3(PixelRect.xy, ArrayIndex)].r // (-, -) );
1701     Возвращает asfloat(UintDepths)
```

<a id="sym-930424"></a>

## OutputMipLevel

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 1719 · function

```
void OutputMipLevel(uint MipLevel,uint2 OutputPixelPos,int ArrayIndex,float FurthestDeviceZ,float ClosestDeviceZ)
```

AST с фрагментами · строки 1719–1739

```
1721 Ветка препроцессора — #if DIM_FURTHEST
1722   Операция — #define COND_OUTPUT_LEVEL(_level_) \ if (MipLevel == _level_) \ { \ FurthestHZBArrayOutput_##_level_[uint3(OutputPixelPos, ArrayIndex)] = FurthestDeviceZ; \ return; \ }
1729 Ветка препроцессора — #if DIM_CLOSEST
1730   Записывает в ClosestHZBOutput_1[uint3(OutputPixelPos, ArrayIndex)] значение ClosestDeviceZ
1733 Вызывает COND_OUTPUT_LEVEL(1)
1734 Вызывает COND_OUTPUT_LEVEL(2)
1735 Вызывает COND_OUTPUT_LEVEL(3)
1736 Вызывает COND_OUTPUT_LEVEL(4)
1738 Операция — #undef COND_OUTPUT_LEVEL
```

<a id="sym-930425"></a>

## BuildHZBPerPage

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 1741 · function

```
void BuildHZBPerPage(uint2 SrcPos,uint GroupThreadIndex,uint HZBArrayIndex,uint SrcArrayIndex,inout float4 InOutDeviceZ)
```

AST с фрагментами · строки 1741–1806

```
1745 Объявляет — float4 DeviceZ = max(InOutDeviceZ, Gather4VisZ(SrcPos, SrcArrayIndex));
1747 Записывает в InOutDeviceZ значение DeviceZ
1748 Объявляет — float MinDeviceZ = min(min3(DeviceZ.x, DeviceZ.y, DeviceZ.z), DeviceZ.w);
1750 Объявляет — float MaxDeviceZ = 0.0f;
1754 Записывает в SharedMinDeviceZ[GroupThreadIndex] значение MinDeviceZ
1756 Объявляет — uint2 OutPixelPos = SrcPos >> 1U;
1757 Записывает в FurthestHZBArrayOutput_0[uint3(OutPixelPos, HZBArrayIndex)] значение MinDeviceZ
1759 Ветка препроцессора — #if FEATURE_LEVEL >= FEATURE_LEVEL_SM6 || PLATFORM_SUPPORTS_SM6_0_WAVE_OPERATIONS
1760   Объявляет — const uint LaneCount = WaveGetLaneCount();
1761   Ветка препроцессора — #else
1763     Объявляет — const uint LaneCount = 0u;
1767 Объявляет — UNROLL for (uint MipLevel = 1U;
1768 Операция — MipLevel < LOG2_TILE_SIZE_XY
1768 Фрагмент с неоднозначным синтаксисом — ++MipLevel)
1771 Объявляет — const uint OutTileDim = uint(TILE_THREAD_GROUP_SIZE_XY) >> MipLevel;
1772 Объявляет — const uint ReduceBankSize = OutTileDim * OutTileDim;
1775 Если ((ReduceBankSize << 2u) > LaneCount)
1777   Вызывает GroupMemoryBarrierWithGroupSync()
1780 Объявляет — BRANCH if (GroupThreadIndex < ReduceBankSize)
1783 Объявляет — float4 ParentMinDeviceZ;
1785 Записывает в ParentMinDeviceZ[0] значение MinDeviceZ
1788 Объявляет — UNROLL for (uint i = 1;
1789 Операция — i < 4
1789 Фрагмент с неоднозначным синтаксисом — i++)
1791 Объявляет — uint LDSIndex = GroupThreadIndex + i * ReduceBankSize;
1792 Записывает в ParentMinDeviceZ[i] значение SharedMinDeviceZ[LDSIndex]
1796 Записывает в MinDeviceZ значение min(min3(ParentMinDeviceZ.x, ParentMinDeviceZ.y, ParentMinDeviceZ.z), ParentMinDeviceZ.w)
1799 Записывает в OutPixelPos значение OutPixelPos >> 1
1800 Вызывает OutputMipLevel(MipLevel, OutPixelPos, HZBArrayIndex, MinDeviceZ, MaxDeviceZ)
1802 Записывает в SharedMinDeviceZ[GroupThreadIndex] значение MinDeviceZ
```

<a id="sym-930426"></a>

## BuildHZBPerPage

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 1829 · prototype

```
BuildHZBPerPage(SrcPos,GroupThreadIndex,FirstHZBArrayIndex,FirstSrcArrayIndex,StaticDeviceZ)
```

Вхождение вызова · строки 1829–1829

```
1829 В теле другой функции вызывается BuildHZBPerPage(SrcPos, GroupThreadIndex, FirstHZBArrayIndex, FirstSrcArrayIndex, StaticDeviceZ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930427"></a>

## Gather4

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 1839 · function

```
float4 Gather4(Texture2DArray Texture,SamplerState TextureSampler,uint2 SrcPos,uint ArrayIndex,float2 InvSize)
```

AST · строки 1839–1843

```
1841 Объявляет — float2 SrcUV = float2(SrcPos) * InvSize;
1842 Возвращает Texture.GatherRed(TextureSampler, float3(SrcUV, ArrayIndex), 0)
```

<a id="sym-930428"></a>

## BuildHZBPerPageTop

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 1854 · function

```
void BuildHZBPerPageTop(uint2 SrcPos,uint2 GroupThreadId,uint ArrayIndex)
```

AST с фрагментами · строки 1854–1893

```
1857 Объявляет — float4 DeviceZ = Gather4(ParentTextureArrayMip, ParentTextureMipSampler, SrcPos + uint2(1U, 1U), ArrayIndex, InvHzbInputSize);
1858 Объявляет — float MinDeviceZ = min(min3(DeviceZ.x, DeviceZ.y, DeviceZ.z), DeviceZ.w);
1860 Объявляет — float MaxDeviceZ = 0.0f;
1864 Записывает в SharedMinDeviceZ[GroupThreadId.y * TOP_MIP_TILE_THREAD_GROUP_SIZE_XY + GroupThreadId.x] значение MinDeviceZ
1866 Объявляет — uint2 OutPixelPos = SrcPos >> 1U;
1867 Записывает в FurthestHZBArrayOutput_0[uint3(OutPixelPos, ArrayIndex)] значение MinDeviceZ
1870 Вызывает GroupMemoryBarrierWithGroupSync()
1872 Объявляет — BRANCH if (all(GroupThreadId.xy == uint2(0U, 0U)))
1875 Объявляет — float4 ParentMinDeviceZ;
1877 Записывает в ParentMinDeviceZ[0] значение MinDeviceZ
1880 Объявляет — UNROLL for (uint Index = 1;
1881 Операция — Index < 4
1881 Фрагмент с неоднозначным синтаксисом — ++Index)
1883 Записывает в ParentMinDeviceZ[Index] значение SharedMinDeviceZ[Index]
1887 Записывает в MinDeviceZ значение min(min3(ParentMinDeviceZ.x, ParentMinDeviceZ.y, ParentMinDeviceZ.z), ParentMinDeviceZ.w)
1890 Записывает в OutPixelPos значение OutPixelPos >> 1
1891 Записывает в FurthestHZBArrayOutput_1[uint3(OutPixelPos, ArrayIndex)] значение MinDeviceZ
```

<a id="sym-930429"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 1910 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-930430"></a>

## FeedbackStatusCS

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 1919 · function

```
[numthreads (1,1,1)]void FeedbackStatusCS()
```

AST · строки 1919–1931

```
1921 Объявляет — FGPUMessageWriter Mw = GPUMessageBegin(StatusMessageId, 3U);
1923 Вызывает GPUMessageWriteItem(Mw, VSM_STATUS_MSG_PAGE_MANAGEMENT)
1926 Объявляет — int CountIndex = GetPhysicalPageListStart(PHYSICAL_PAGE_LIST_AVAILABLE) + VirtualShadowMap.MaxPhysicalPages;
1927 Вызывает GPUMessageWriteItem(Mw, PhysicalPageLists[CountIndex])
1930 Вызывает GPUMessageWriteItem(Mw, VirtualShadowMap.GlobalResolutionLodBias)
```

<a id="sym-930431"></a>

## LogPageListStatsCS

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPhysicalPageManagement.usf, строка 1938 · function

```
[numthreads (1,1,1)]void LogPageListStatsCS()
```

AST · строки 1938–1952

```
1940 Объявляет — float TopMargin = 0.5f;
1941 Объявляет — float ItemX = 0.05f;
1942 Объявляет — FShaderPrintContext Ctx = InitShaderPrintContext(true, float2(ItemX, TopMargin));
1944 Обновляет Ctx.Pos.y операцией += с PageListStatsRow * 0.02f
1946 Вызывает Print(Ctx, GetPhysicalPageListCount(0))
1947 Цикл — for (int i = 1; i < PHYSICAL_PAGE_LIST_COUNT; ++i)
1949   Вызывает Print(Ctx, TEXT(", "))
1950   Вызывает Print(Ctx, GetPhysicalPageListCount(i))
```

<a id="sym-930432"></a>

## PrintLeftAlign

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPrintStats.usf, строка 24 · function

```
void PrintLeftAlign(inout FShaderPrintContext Context,uint Value)
```

AST · строки 24–42

```
26 Объявляет — int Len = 9;
28 Объявляет — uint Tmp = Value;
29 Цикл с условием — while (Tmp >= 10)
31   Обновляет Tmp операцией /= с 10
32   Операция — Len--
35 Цикл с условием — while (Len > 0)
37   Вызывает PrintSymbol(Context, _SPC_)
38   Операция — Len--
41 Вызывает Print(Context, Value)
```

<a id="sym-930433"></a>

## PrintLeftAlign

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPrintStats.usf, строка 44 · function

```
void PrintLeftAlign(inout FShaderPrintContext Context,float Value)
```

AST · строки 44–62

```
46 Объявляет — int Len = 9;
48 Объявляет — uint Tmp = Value;
49 Цикл с условием — while (Tmp >= 10)
51   Обновляет Tmp операцией /= с 10
52   Операция — Len--
55 Цикл с условием — while (Len > 0)
57   Вызывает PrintSymbol(Context, _SPC_)
58   Операция — Len--
61 Вызывает Print(Context, Value)
```

<a id="sym-930434"></a>

## PrintUnits

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPrintStats.usf, строка 64 · function

```
void PrintUnits(inout FShaderPrintContext Context,uint Value)
```

AST · строки 64–80

```
66 Если (Value >= 1024U * 1024U)
68   Вызывает Print(Context, float((Value * 100U) / (1024U * 1024U)) / 100.0f)
69   Вызывает PrintSymbol(Context, _M_)
71 Иначе
71   Если (Value >= 1024U)
73     Вызывает Print(Context, float((Value * 100U) / (1024U)) / 100.0f)
74     Вызывает Print(Context, TEXT("k"), FontWhite)
76   Иначе
78     Вызывает Print(Context, Value)
```

<a id="sym-930435"></a>

## SendStatusMessage

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPrintStats.usf, строка 98 · function

```
void SendStatusMessage()
```

AST · строки 98–103

```
100 Объявляет — FGPUMessageWriter Mw = GPUMessageBegin(StatusMessageId, 2U);
101 Вызывает GPUMessageWriteItem(Mw, VSM_STATUS_MSG_OVERFLOW)
102 Вызывает GPUMessageWriteItem(Mw, InStatsBuffer[VSM_STAT_OVERFLOW_FLAGS])
```

<a id="sym-930436"></a>

## SendStatsMessage

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPrintStats.usf, строка 105 · function

```
void SendStatsMessage()
```

AST · строки 105–162

```
107 Объявляет — uint MessageSize = 2U + VSM_STAT_NUM + (MAX_PAGE_AREA_DIAGNOSTIC_SLOTS * 2U) + (MAX_NPF_DIAGNOSTIC_SLOTS_SINGLEPAGE + MAX_NPF_DIAGNOSTIC_SLOTS_MULTIPAGE) * 2U;
108 Объявляет — FGPUMessageWriter Mw = GPUMessageBegin(StatsMessageId, MessageSize);
110 Объявляет — uint ClustersHW = NanitePerformanceFeedback[VSM_NPF_HEADER_TOTAL_HW_CLUSTERS];
111 Объявляет — uint ClustersSW = NanitePerformanceFeedback[VSM_NPF_HEADER_TOTAL_SW_CLUSTERS];
114 Вызывает GPUMessageWriteItem(Mw, NaniteStats[0].NumTris)
115 Вызывает GPUMessageWriteItem(Mw, NaniteStats[0].NumMainInstancesPostCull)
117 Объявляет — int Stat = 0;
118 Цикл — for (; Stat < VSM_STAT_NANITE_CLUSTERS_HW; ++Stat)
120   Вызывает GPUMessageWriteItem(Mw, InStatsBuffer[Stat])
122 Вызывает GPUMessageWriteItem(Mw, ClustersHW)
123 Вызывает GPUMessageWriteItem(Mw, ClustersSW)
124 Цикл — for (; Stat < VSM_STAT_NUM; ++Stat)
126   Вызывает GPUMessageWriteItem(Mw, InStatsBuffer[Stat])
130 Цикл — for (uint Index = 0; Index < MAX_PAGE_AREA_DIAGNOSTIC_SLOTS * 2U; ++Index)
132   Вызывает GPUMessageWriteItem(Mw, InStatsBuffer[VSM_STAT_NUM + Index])
136 Цикл — for (uint Index = 0; Index < MAX_NPF_DIAGNOSTIC_SLOTS_SINGLEPAGE; ++Index)
138   Объявляет — uint BufferIndex = Index;
140   Объявляет — uint CurClustersHW = NanitePerformanceFeedback[VSM_NPF_SIZEOF_HEADER + VSM_NPF_SIZEOF_ENTRY * BufferIndex + VSM_NPF_ENTRY_HW_CLUSTERS];
141   Объявляет — uint CurClustersSW = NanitePerformanceFeedback[VSM_NPF_SIZEOF_HEADER + VSM_NPF_SIZEOF_ENTRY * BufferIndex + VSM_NPF_ENTRY_SW_CLUSTERS];
142   Объявляет — uint CurClustersTotal = CurClustersHW + CurClustersSW;
144   Объявляет — FVirtualShadowMapProjectionShaderData ProjectionData = DecodeVirtualShadowMapProjectionData(PrevProjectionData, FVirtualShadowMapHandle::MakeFromId(BufferIndex));
146   Вызывает GPUMessageWriteItem(Mw, ProjectionData.LightId)
147   Вызывает GPUMessageWriteItem(Mw, CurClustersTotal)
149 Цикл — for (uint Index = 0; Index < MAX_NPF_DIAGNOSTIC_SLOTS_MULTIPAGE; ++Index)
151   Объявляет — uint BufferIndex = VSM_MAX_SINGLE_PAGE_SHADOW_MAPS + Index;
153   Объявляет — uint CurClustersHW = NanitePerformanceFeedback[VSM_NPF_SIZEOF_HEADER + VSM_NPF_SIZEOF_ENTRY * BufferIndex + VSM_NPF_ENTRY_HW_CLUSTERS];
154   Объявляет — uint CurClustersSW = NanitePerformanceFeedback[VSM_NPF_SIZEOF_HEADER + VSM_NPF_SIZEOF_ENTRY * BufferIndex + VSM_NPF_ENTRY_SW_CLUSTERS];
155   Объявляет — uint CurClustersTotal = CurClustersHW + CurClustersSW;
157   Объявляет — FVirtualShadowMapProjectionShaderData ProjectionData = DecodeVirtualShadowMapProjectionData(PrevProjectionData, FVirtualShadowMapHandle::MakeFromId(BufferIndex));
159   Вызывает GPUMessageWriteItem(Mw, ProjectionData.LightId)
160   Вызывает GPUMessageWriteItem(Mw, CurClustersTotal)
```

<a id="sym-930437"></a>

## BuildNaniteGeoHistogram

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPrintStats.usf, строка 171 · function

```
void BuildNaniteGeoHistogram(uint ThreadId)
```

AST · строки 171–219

```
173 Если (ThreadId == 0)
175   Записывает в NaniteGeoHistogramMax значение 0
176   Записывает в NaniteGeoHistogramNonZeroBins значение 0
179 Вызывает GroupMemoryBarrierWithGroupSync()
184 Записывает в NaniteGeoHistogramHWClusters[ThreadId] значение 0
185 Записывает в NaniteGeoHistogramSWClusters[ThreadId] значение 0
186 Цикл — for (int Index = ThreadId; Index < VSM_MAX_SINGLE_PAGE_SHADOW_MAPS; Index += VSM_GENERATE_STATS_GROUPSIZE)
188   Объявляет — uint CurClustersHW = NanitePerformanceFeedback[VSM_NPF_SIZEOF_HEADER + VSM_NPF_SIZEOF_ENTRY * Index + VSM_NPF_ENTRY_HW_CLUSTERS];
189   Объявляет — uint CurClustersSW = NanitePerformanceFeedback[VSM_NPF_SIZEOF_HEADER + VSM_NPF_SIZEOF_ENTRY * Index + VSM_NPF_ENTRY_SW_CLUSTERS];
190   Объявляет — uint CurClustersTotal = CurClustersHW + CurClustersSW;
192   Обновляет NaniteGeoHistogramHWClusters[ThreadId] операцией += с CurClustersHW
193   Обновляет NaniteGeoHistogramSWClusters[ThreadId] операцией += с CurClustersSW
194   Вызывает InterlockedMax(NaniteGeoHistogramMax, CurClustersTotal)
197 Записывает в NaniteGeoHistogramHWClusters[VSM_GENERATE_STATS_GROUPSIZE+ThreadId] значение 0
198 Записывает в NaniteGeoHistogramSWClusters[VSM_GENERATE_STATS_GROUPSIZE+ThreadId] значение 0
199 Цикл — for (int Index = VSM_MAX_SINGLE_PAGE_SHADOW_MAPS + ThreadId; Index < NanitePerformanceFeedbackNumEntries; Index += VSM_GENERATE_STATS_GROUPSIZE)
201   Объявляет — uint CurClustersHW = NanitePerformanceFeedback[VSM_NPF_SIZEOF_HEADER + VSM_NPF_SIZEOF_ENTRY * Index + VSM_NPF_ENTRY_HW_CLUSTERS];
202   Объявляет — uint CurClustersSW = NanitePerformanceFeedback[VSM_NPF_SIZEOF_HEADER + VSM_NPF_SIZEOF_ENTRY * Index + VSM_NPF_ENTRY_SW_CLUSTERS];
203   Объявляет — uint CurClustersTotal = CurClustersHW + CurClustersSW;
205   Обновляет NaniteGeoHistogramHWClusters[VSM_GENERATE_STATS_GROUPSIZE+ThreadId] операцией += с CurClustersHW
206   Обновляет NaniteGeoHistogramSWClusters[VSM_GENERATE_STATS_GROUPSIZE+ThreadId] операцией += с CurClustersSW
207   Вызывает InterlockedMax(NaniteGeoHistogramMax, CurClustersTotal)
210 Цикл — for (int Index = ThreadId; Index < NANITE_GEO_HISTOGRAM_NUM_BINS; Index += VSM_GENERATE_STATS_GROUPSIZE)
212   Если (NaniteGeoHistogramHWClusters[Index] + NaniteGeoHistogramSWClusters[Index] > 0)
214     Вызывает InterlockedAdd(NaniteGeoHistogramNonZeroBins, 1)
218 Вызывает GroupMemoryBarrierWithGroupSync()
```

<a id="sym-930438"></a>

## PrintStats

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPrintStats.usf, строка 221 · function

```
void PrintStats()
```

AST · строки 221–476

```
223 Объявляет — const bool bShowBasic = (ShowStatsValue & EVSMStatSection::Basic) > 0;
224 Объявляет — const bool bShowPhysicalPages = (ShowStatsValue & EVSMStatSection::PhysicalPages) > 0;
225 Объявляет — const bool bShowNonNaniteInstances = (ShowStatsValue & EVSMStatSection::NonNanite) > 0;
226 Объявляет — const bool bShowNaniteClusters = (ShowStatsValue & EVSMStatSection::Clusters) > 0;
228 Объявляет — const float TopMargin = 0.05f;
229 Объявляет — const float HeadlineX = 0.47f;
230 Объявляет — const float ItemX = 0.48f;
231 Объявляет — FShaderPrintContext Context = InitShaderPrintContext(true, float2(HeadlineX, TopMargin));
232 Объявляет — const int NumLabelCharacters = 26;
233 Объявляет — const float ValueX = HeadlineX + Context.Config.FontSpacing.x * NumLabelCharacters;
235 Если (bShowBasic || bShowPhysicalPages)
237   Записывает в Context.Pos.x значение HeadlineX
238   Вызывает Print(Context, TEXT("Physical Pages"), FontWhite)
239   Записывает в Context.Pos.x значение ValueX
240   Вызывает PrintLeftAlign(Context, VirtualShadowMap.MaxPhysicalPages)
241   Вызывает Newline(Context)
243   Записывает в Context.Pos.x значение ItemX
244   Вызывает Print(Context, TEXT("Requested"), FontWhite)
245   Записывает в Context.Pos.x значение ValueX
246   Вызывает PrintLeftAlign(Context, InStatsBuffer[VSM_STAT_REQUESTED_THIS_FRAME_PAGES])
247   Вызывает Newline(Context)
249   Если (bShowPhysicalPages)
251     Записывает в Context.Pos.x значение ItemX
252     Вызывает Print(Context, TEXT("Empty"), FontWhite)
253     Записывает в Context.Pos.x значение ValueX
254     Вызывает PrintLeftAlign(Context, InStatsBuffer[VSM_STAT_EMPTY_PAGES])
255     Вызывает Newline(Context)
257     Записывает в Context.Pos.x значение ItemX
258     Вызывает Print(Context, TEXT("Allocated New"), FontWhite)
259     Записывает в Context.Pos.x значение ValueX
260     Вызывает PrintLeftAlign(Context, InStatsBuffer[VSM_STAT_ALLOCATED_NEW])
261     Вызывает Newline(Context)
263     Записывает в Context.Pos.x значение ItemX
264     Вызывает Print(Context, TEXT("Cleared"), FontWhite)
265     Записывает в Context.Pos.x значение ValueX
266     Вызывает PrintLeftAlign(Context, InStatsBuffer[VSM_STAT_NUM_PAGES_TO_CLEAR])
267     Вызывает Newline(Context)
269     Записывает в Context.Pos.x значение ItemX
270     Вызывает Print(Context, TEXT("HZB Built"), FontWhite)
271     Записывает в Context.Pos.x значение ValueX
272     Вызывает PrintLeftAlign(Context, InStatsBuffer[VSM_STAT_NUM_HZB_PAGES_BUILT])
273     Вызывает Newline(Context)
275     Записывает в Context.Pos.x значение ItemX
276     Вызывает Print(Context, TEXT("Prfiltered Distant"), FontWhite)
277     Записывает в Context.Pos.x значение ValueX
278     Вызывает PrintLeftAlign(Context, InStatsBuffer[VSM_STAT_PREFILTERED_DISTANT_PAGES])
279     Вызывает Newline(Context)
283   Записывает в Context.Pos.x значение HeadlineX
284   Вызывает Print(Context, TEXT("Static Cached"), FontWhite)
285   Записывает в Context.Pos.x значение ValueX
286   Вызывает PrintLeftAlign(Context, InStatsBuffer[VSM_STAT_STATIC_CACHED_PAGES])
287   Вызывает Newline(Context)
289   Если (bShowPhysicalPages)
291     Записывает в Context.Pos.x значение ItemX
292     Вызывает Print(Context, TEXT("Invalidated"), FontWhite)
293     Записывает в Context.Pos.x значение ValueX
294     Вызывает PrintLeftAlign(Context, InStatsBuffer[VSM_STAT_STATIC_INVALIDATED_PAGES])
295     Вызывает Newline(Context)
298   Записывает в Context.Pos.x значение HeadlineX
299   Вызывает Print(Context, TEXT("Dynamic Cached"), FontWhite)
300   Записывает в Context.Pos.x значение ValueX
301   Вызывает PrintLeftAlign(Context, InStatsBuffer[VSM_STAT_DYNAMIC_CACHED_PAGES])
302   Вызывает Newline(Context)
304   Если (bShowPhysicalPages)
306     Записывает в Context.Pos.x значение ItemX
307     Вызывает Print(Context, TEXT("Invalidated"), FontWhite)
308     Записывает в Context.Pos.x значение ValueX
309     Вызывает PrintLeftAlign(Context, InStatsBuffer[VSM_STAT_DYNAMIC_INVALIDATED_PAGES])
310     Вызывает Newline(Context)
312     Записывает в Context.Pos.x значение ItemX
313     Вызывает Print(Context, TEXT("Considered for WPO"), FontWhite)
314     Записывает в Context.Pos.x значение ValueX
315     Вызывает PrintLeftAlign(Context, InStatsBuffer[VSM_STAT_WPO_CONSIDERED_PAGES])
316     Вызывает Newline(Context)
318     Записывает в Context.Pos.x значение ItemX
319     Вызывает Print(Context, TEXT("Merged"), FontWhite)
320     Записывает в Context.Pos.x значение ValueX
321     Вызывает PrintLeftAlign(Context, InStatsBuffer[VSM_STAT_NUM_PAGES_TO_MERGE])
322     Вызывает Newline(Context)
326   Записывает в Context.Pos.x значение HeadlineX
327   Вызывает Print(Context, TEXT("Global Resolution Bias   "), FontWhite)
328   Записывает в Context.Pos.x значение ValueX
329   Вызывает PrintLeftAlign(Context, VirtualShadowMap.GlobalResolutionLodBias)
330   Вызывает Newline(Context)
333 Объявляет — float GlobalComputeThrottleIntensity = 0.0f;
334 Если (bThrottlingEnabled)
336   Записывает в GlobalComputeThrottleIntensity значение asfloat(ThrottleBuffer[VSM_TB_HEADER_TOTAL_THROTTLE])
339 Записывает в Context.Pos.x значение HeadlineX
340 Вызывает Print(Context, TEXT("Compute Throttle"), FontWhite)
341 Обновляет Context.Pos операцией *= с float2(Context.Config.Resolution)
342 Объявляет — float ValueWidth = Context.Config.FontSpacing.x * 9.5;
343 Объявляет — float BarStartX = ValueX * Context.Config.Resolution.x;
344 Объявляет — float BarEndX = (ValueX + ValueWidth) * Context.Config.Resolution.x;
345 Объявляет — float BarHeight = 8.0f;
346 Вызывает AddFilledQuadSS(Context, float2(BarStartX, Context.Pos.y - BarHeight/2), float2(BarEndX, Context.Pos.y + BarHeight/2), float4(0,0,0,0.5))
347 Вызывает AddFilledQuadSS(Context, float2(BarStartX, Context.Pos.y - BarHeight/2), float2(lerp(BarStartX, BarEndX, GlobalComputeThrottleIntensity), Context.Pos.y + BarHeight/2), float4(1,0,0,1.0))
348 Обновляет Context.Pos операцией /= с float2(Context.Config.Resolution)
349 Вызывает Newline(Context)
351 Если (bShowNonNaniteInstances)
353   Записывает в Context.Pos.x значение HeadlineX
354   Вызывает Print(Context, TEXT("Non-Nanite Instances"), FontCyan)
355   Вызывает Newline(Context)
357   Записывает в Context.Pos.x значение ItemX
358   Вызывает Print(Context, TEXT("Total"), FontCyan)
359   Записывает в Context.Pos.x значение ValueX
360   Вызывает PrintLeftAlign(Context, InStatsBuffer[VSM_STAT_NON_NANITE_INSTANCES_TOTAL])
361   Вызывает Newline(Context)
363   Записывает в Context.Pos.x значение ItemX
364   Вызывает Print(Context, TEXT("Drawn"), FontCyan)
365   Записывает в Context.Pos.x значение ValueX
366   Вызывает PrintLeftAlign(Context, InStatsBuffer[VSM_STAT_NON_NANITE_INSTANCES_DRAWN])
367   Вызывает Newline(Context)
369   Записывает в Context.Pos.x значение ItemX
370   Вызывает Print(Context, TEXT("HZB Culled"), FontCyan)
371   Записывает в Context.Pos.x значение ValueX
372   Вызывает PrintLeftAlign(Context, InStatsBuffer[VSM_STAT_NON_NANITE_INSTANCES_HZB_CULLED])
373   Вызывает Newline(Context)
375   Записывает в Context.Pos.x значение ItemX
376   Вызывает Print(Context, TEXT("Page Mask Culled"), FontCyan)
377   Записывает в Context.Pos.x значение ValueX
378   Вызывает PrintLeftAlign(Context, InStatsBuffer[VSM_STAT_NON_NANITE_INSTANCES_PAGE_MASK_CULLED])
379   Вызывает Newline(Context)
381   Записывает в Context.Pos.x значение ItemX
382   Вызывает Print(Context, TEXT("Empty Rect Culled"), FontCyan)
383   Записывает в Context.Pos.x значение ValueX
384   Вызывает PrintLeftAlign(Context, InStatsBuffer[VSM_STAT_NON_NANITE_INSTANCES_EMPTY_RECT_CULLED])
385   Вызывает Newline(Context)
387   Записывает в Context.Pos.x значение ItemX
388   Вызывает Print(Context, TEXT("Frustum Culled"), FontCyan)
389   Записывает в Context.Pos.x значение ValueX
390   Вызывает PrintLeftAlign(Context, InStatsBuffer[VSM_STAT_NON_NANITE_INSTANCES_FRUSTUM_CULLED])
391   Вызывает Newline(Context)
394 Объявляет — uint ClustersHW = NanitePerformanceFeedback[VSM_NPF_HEADER_TOTAL_HW_CLUSTERS];
395 Объявляет — uint ClustersSW = NanitePerformanceFeedback[VSM_NPF_HEADER_TOTAL_SW_CLUSTERS];
397 Если (bShowBasic && !bShowNaniteClusters)
399   Записывает в Context.Pos.x значение HeadlineX
400   Вызывает Print(Context, TEXT("Nanite Clusters"), FontWhite)
401   Записывает в Context.Pos.x значение ValueX
402   Вызывает PrintLeftAlign(Context, ClustersHW + ClustersSW)
403   Вызывает Newline(Context)
405 Иначе
405   Если (bShowNaniteClusters)
407     Записывает в Context.Pos.x значение HeadlineX
408     Вызывает Print(Context, TEXT("Nanite Clusters HW"), FontWhite)
409     Записывает в Context.Pos.x значение ValueX
410     Вызывает PrintLeftAlign(Context, ClustersHW)
411     Вызывает Newline(Context)
413     Записывает в Context.Pos.x значение HeadlineX
414     Вызывает Print(Context, TEXT("Nanite Clusters SW"), FontWhite)
415     Записывает в Context.Pos.x значение ValueX
416     Вызывает PrintLeftAlign(Context, ClustersSW)
417     Вызывает Newline(Context)
419     Записывает в Context.Pos.x значение HeadlineX
420     Вызывает Print(Context, TEXT("Nanite Clusters Per VSM"), FontWhite)
421     Вызывает Newline(Context)
423     Объявляет — float2 HistogramScale = float2(4, 200);
424     Объявляет — uint HistogramMax = max(4096U, 2U << firstbithigh(NaniteGeoHistogramMax));
425     Объявляет — float4 HistogramMaxIndicatorColor = float4(GreenToRedTurbo((firstbithigh(HistogramMax) - 12) / 4.0f), 1.0);
426     Если (NaniteGeoHistogramNonZeroBins < 64)
428       Записывает в HistogramScale.x значение 8
431     Вызывает Print(Context, HistogramMax, FontGrey)
432     Записывает в Context.Pos.x значение HeadlineX
433     Обновляет Context.Pos.y операцией += с HistogramScale.y / Context.Config.Resolution.y
434     Вызывает Print(Context, 0U, FontGrey)
435     Записывает в Context.Pos.x значение HeadlineX
436     Обновляет Context.Pos.y операцией -= с HistogramScale.y / Context.Config.Resolution.y
438     Обновляет Context.Pos операцией *= с float2(Context.Config.Resolution)
439     Объявляет — float4 HistogramRect = float4( Context.Pos, Context.Pos + float2(HistogramScale.x * max(50, NaniteGeoHistogramNonZeroBins), HistogramScale.y) );
443     Вызывает AddFilledQuadSS(Context, HistogramRect.xy, HistogramRect.zw, float4(HistogramMaxIndicatorColor.rgb * 0.25,0.4))
444     Обновляет Context.Pos.y операцией += с HistogramScale.y
445     Цикл — for (int Index = 0; Index < NANITE_GEO_HISTOGRAM_NUM_BINS; Index++)
447       Объявляет — float HWClusters = (NaniteGeoHistogramHWClusters[Index] / float(HistogramMax)) * HistogramScale.y;
448       Объявляет — float SWClusters = (NaniteGeoHistogramSWClusters[Index] / float(HistogramMax)) * HistogramScale.y;
450       Объявляет — bool bIsSinglePage = Index < VSM_GENERATE_STATS_GROUPSIZE;
451       Объявляет — FVirtualShadowMapHandle VSMHandle;
452       Если (bIsSinglePage)
454         Записывает в VSMHandle значение FVirtualShadowMapHandle::MakeFromId(Index)
456       Иначе
458         Записывает в VSMHandle значение FVirtualShadowMapHandle::MakeFromFullIndex(Index - VSM_GENERATE_STATS_GROUPSIZE)
460       Объявляет — float ThrottleIntensity = 0.0f;
461       Если (bThrottlingEnabled)
463         Записывает в ThrottleIntensity значение asfloat(ThrottleBuffer[VSM_TB_SIZEOF_HEADER + VSM_TB_SIZEOF_ENTRY * VSMHandle.GetDataIndex() + VSM_TB_ENTRY_THROTTLE])
466       Объявляет — bool bHasClusterData = HWClusters > 0 || SWClusters > 0;
468       Если (HWClusters > 0)
468         Вызывает AddFilledQuadSS(Context, Context.Pos, Context.Pos + float2(HistogramScale.x, -HWClusters), float4(0,0,1,1.0))
469       Если (SWClusters > 0)
469         Вызывает AddFilledQuadSS(Context, Context.Pos + float2(0, -HWClusters), Context.Pos + float2(0, -HWClusters) + float2(HistogramScale.x, -SWClusters), float4(0,1,1,1.0))
470       Если (bHasClusterData && ThrottleIntensity > 0)
470         Вызывает AddFilledQuadSS(Context, Context.Pos, Context.Pos + float2(HistogramScale.x, ThrottleIntensity * HistogramScale.y), float4(1,0,0,1.0))
471       Если (bHasClusterData)
471         Обновляет Context.Pos.x операцией += с HistogramScale.x
473     Обновляет Context.Pos операцией /= с float2(Context.Config.Resolution)
474     Вызывает Newline(Context)
```

<a id="sym-930439"></a>

## SendStatusMessage

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPrintStats.usf, строка 489 · prototype

```
SendStatusMessage()
```

Вхождение вызова · строки 489–489

```
489 В теле другой функции вызывается SendStatusMessage(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930440"></a>

## SendStatsMessage

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPrintStats.usf, строка 495 · prototype

```
SendStatsMessage()
```

Вхождение вызова · строки 495–495

```
495 В теле другой функции вызывается SendStatsMessage(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930441"></a>

## BuildNaniteGeoHistogram

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPrintStats.usf, строка 500 · prototype

```
BuildNaniteGeoHistogram(ThreadId)
```

Вхождение вызова · строки 500–500

```
500 В теле другой функции вызывается BuildNaniteGeoHistogram(ThreadId). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930442"></a>

## PrintStats

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPrintStats.usf, строка 504 · prototype

```
PrintStats()
```

Вхождение вызова · строки 504–504

```
504 В теле другой функции вызывается PrintStats(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930443"></a>

## PrintClipmapStats

Shaders/Private/VirtualShadowMaps/VirtualShadowMapPrintStats.usf, строка 514 · function

```
[numthreads (1,1,1)]void PrintClipmapStats()
```

AST · строки 514–559

```
516 Объявляет — float TopMargin = 0.35f;
517 Объявляет — float HeadlineX = 0.07f;
518 Объявляет — float ItemX = 0.08f;
520 Объявляет — FShaderPrintContext Context = InitShaderPrintContext(true, float2(HeadlineX, TopMargin));
523 Записывает в Context.Pos.x значение ItemX
524 Вызывает Print(Context, TEXT("Allocated Page Rects"))
525 Вызывает Newline(Context)
526 Объявляет — uint TotalArea = 0U;
528 Цикл — for (uint SmId = ShadowMapIdRangeStart; SmId < ShadowMapIdRangeEnd; ++SmId)
530   Объявляет — uint4 Rect = AllocatedPageRectBounds[SmId * VSM_MAX_MIP_LEVELS];
531   Записывает в Context.Pos.x значение ItemX
532   Вызывает Print(Context, Rect.x)
533   Вызывает PrintSymbol(Context, _SPC_)
534   Вызывает Print(Context, Rect.y)
535   Вызывает PrintSymbol(Context, _SPC_)
536   Вызывает Print(Context, Rect.z)
537   Вызывает PrintSymbol(Context, _SPC_)
538   Вызывает Print(Context, Rect.w)
539   Если (Rect.x <= Rect.z && Rect.y <= Rect.w)
541     Вызывает PrintSymbol(Context, _SPC_)
542     Вызывает Print(Context, Rect.z - Rect.x + 1)
543     Вызывает PrintSymbol(Context, _SPC_)
544     Вызывает Print(Context, Rect.w - Rect.y + 1)
546     Объявляет — uint Area = (Rect.z - Rect.x + 1) * (Rect.w - Rect.y + 1);
547     Вызывает PrintSymbol(Context, _SPC_)
548     Вызывает Print(Context, Area)
550     Обновляет TotalArea операцией += с Area
552   Вызывает Newline(Context)
555 Записывает в Context.Pos.x значение ItemX
556 Вызывает Print(Context, TEXT("Total Area "))
557 Вызывает Print(Context, TotalArea)
558 Вызывает Newline(Context)
```

<a id="sym-930444"></a>

## GetProjectionShadingInfo

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjection.usf, строка 68 · function

```
FProjectionShadingInfo GetProjectionShadingInfo(uint2 PixelPos)
```

AST · строки 68–107

```
70 Объявляет — FProjectionShadingInfo Out;
71 Записывает в Out.bDisableBackFaceCulling значение false
73 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1
74   Объявляет — FSubstrateAddressing SubstrateAddressing = GetSubstratePixelDataByteOffset(PixelPos, uint2(View.BufferSizeAndInvSize.xy), Substrate.MaxBytesPerPixel);
75   Объявляет — FSubstratePixelHeader SubstratePixelHeader = UnpackSubstrateHeaderIn(Substrate.MaterialTextureArray, SubstrateAddressing, Substrate.TopLayerTexture);
76   Объявляет — const FSubstrateTopLayerData TopLayerData = SubstrateUnpackTopLayerData(Substrate.TopLayerTexture.Load(uint3(PixelPos, 0)));
78   Объявляет — const bool bHasSSS = SubstratePixelHeader.HasSubsurface();
79   Объявляет — const uint BSDFType = SubstratePixelHeader.SubstrateGetBSDFType();
81   Записывает в Out.bIsValid значение SubstratePixelHeader.IsSubstrateMaterial()
82   Записывает в Out.bIsHair значение BSDFType == SUBSTRATE_BSDF_TYPE_HAIR
83   Записывает в Out.WorldNormal значение TopLayerData.WorldNormal
84   Записывает в Out.bIsSubsurface значение bHasSSS
89   Если (SubstratePixelHeader.GetLocalBasesCount() > 1)
91     Записывает в Out.bDisableBackFaceCulling значение true
93   Записывает в Out.bIsFirstPerson значение SubstratePixelHeader.IsFirstPerson()
94   Ветка препроцессора — #else
95     Объявляет — const FGBufferData GBufferData = GetGBufferDataUint(PixelPos, true);
96     Записывает в Out.bIsValid значение GBufferData.ShadingModelID != SHADINGMODELID_UNLIT
97     Записывает в Out.bIsHair значение GBufferData.ShadingModelID == SHADINGMODELID_HAIR
98     Записывает в Out.bIsSubsurface значение IsSubsurfaceModel(GBufferData.ShadingModelID)
99     Записывает в Out.bDisableBackFaceCulling значение GBufferData.ShadingModelID == SHADINGMODELID_CLEAR_COAT
100     Записывает в Out.WorldNormal значение GBufferData.WorldNormal
101     Записывает в Out.bIsFirstPerson значение IsFirstPerson(GBufferData)
104 Записывает в Out.bDisableBackFaceCulling значение Out.bDisableBackFaceCulling || Out.bIsSubsurface || Out.bIsHair
106 Возвращает Out
```

<a id="sym-930445"></a>

## GetSMRTRayCount

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjection.usf, строка 109 · function

```
int GetSMRTRayCount()
```

AST · строки 109–116

```
111 Ветка препроцессора — #if DIRECTIONAL_LIGHT
112   Возвращает VirtualShadowMap.SMRTRayCountDirectional
113   Ветка препроцессора — #else
114     Возвращает VirtualShadowMap.SMRTRayCountLocal
```

<a id="sym-930446"></a>

## GetEstimatedGeoWorldNormal

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjection.usf, строка 122 · function

```
SCHEDULER_MIN_PRESSURE MAX_OCCUPANCY float3 GetEstimatedGeoWorldNormal(float3 TranslatedWorldPosition,float3 ShadingNormal)
```

AST · строки 122–144

```
125 Объявляет — float3 TranslatedWorldPositionDDX = ddx_fine(TranslatedWorldPosition);
126 Объявляет — float3 TranslatedWorldPositionDDY = ddy_fine(TranslatedWorldPosition);
127 Объявляет — float3 EstimatedGeoWorldNormal = cross(TranslatedWorldPositionDDX, TranslatedWorldPositionDDY);
130 Объявляет — float LengthSq = dot(EstimatedGeoWorldNormal, EstimatedGeoWorldNormal);
131 Записывает в EstimatedGeoWorldNormal значение LengthSq > 1e-8f ? normalize(EstimatedGeoWorldNormal) : float3(0, 0, 0)
133 Ветка препроцессора — #if 1
137   Если (dot(ShadingNormal, EstimatedGeoWorldNormal) < 0.25f)
139     Записывает в EstimatedGeoWorldNormal значение ShadingNormal
143 Возвращает EstimatedGeoWorldNormal
```

<a id="sym-930447"></a>

## ComputeRandom4

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjection.usf, строка 146 · function

```
float4 ComputeRandom4(uint2 PixelPosition)
```

AST · строки 146–154

```
148 Объявляет — const uint InSeed = View.StateFrameIndexMod8;
149 Объявляет — const uint2 Seed0 = Rand3DPCG16(int3(PixelPosition, InSeed)).xy;
150 Объявляет — const uint2 Seed1 = Rand3DPCG16(int3(PixelPosition + 17, InSeed)).xy;
151 Возвращает float4( Hammersley16(InSeed, 8, Seed0), Hammersley16(InSeed, 8, Seed1))
```

<a id="sym-930448"></a>

## SamplShadowMaskMapVirtualBilinear

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjection.usf, строка 161 · function

```
float SamplShadowMaskMapVirtualBilinear(FVirtualShadowMapHandle VirtualShadowMapHandle,float2 VirtualTexelAddressFloat)
```

AST · строки 161–172

```
163 Объявляет — FVirtualShadowMapFilterableContext Context;
164 Записывает в Context.PrefilteredDistantPhysicalPagePool значение PrefilteredDistantPhysicalPagePool
165 Записывает в Context.PageTable значение VirtualShadowMap.PageTable
167 Объявляет — FVirtualSMLevelOffset PageTableLevelOffset = CalcPageTableLevelOffset(VirtualShadowMapHandle, 0u);
169 Объявляет — float Result = 0.0f;
170 Вызывает Context.SampleBilinear(PageTableLevelOffset, VirtualTexelAddressFloat, Result)
171 Возвращает Result
```

<a id="sym-930449"></a>

## SampleVirtualShadowMapDirectionalFilterableMapped

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjection.usf, строка 174 · function

```
FVirtualShadowMapSampleResult SampleVirtualShadowMapDirectionalFilterableMapped(FVirtualShadowMapHandle MappedClipmapHandle,float3 TranslatedWorldPositionView)
```

AST · строки 174–201

```
176 Объявляет — FVirtualShadowMapSampleResult Result = InitVirtualShadowMapSampleResult();
177 Объявляет — FVirtualShadowMapProjectionShaderData ProjectionData = GetVirtualShadowMapProjectionData(MappedClipmapHandle);
178 Объявляет — float2 VirtualTexelAddressFloat = ViewTranslatedWorldToVirtualTexel(ProjectionData, TranslatedWorldPositionView);
179 Объявляет — uint2 VirtualTexelAddress = uint2(floor(VirtualTexelAddressFloat));
180 Объявляет — uint2 BasePage = VirtualTexelAddress >> VSM_LOG2_PAGE_SIZE;
182 Объявляет — FShadowPhysicalPage PhysicalPageEntry = ShadowGetPhysicalPage(CalcPageOffset(MappedClipmapHandle, 0, BasePage));
185 Записывает в Result.VirtualTexelAddress значение VirtualTexelAddress
186 Записывает в Result.PhysicalTexelAddress значение PhysicalPageEntry.PhysicalAddress * VSM_PAGE_SIZE + (Result.VirtualTexelAddress & VSM_PAGE_SIZE_MASK)
188 Записывает в Result.ShadowFactor значение SamplShadowMaskMapVirtualBilinear(MappedClipmapHandle, VirtualTexelAddressFloat)
190 Записывает в Result.bValid значение true
191 Записывает в Result.ClipmapOrMipLevel значение ProjectionData.ClipmapLevel
194 Записывает в Result.OccluderDistance значение ComputeOccluderDistanceOrtho( ProjectionData.ShadowViewToClipMatrix, ProjectionData.DynamicDepthCullRange.y, ProjectionData.DynamicDepthCullRange.x)
200 Возвращает Result
```

<a id="sym-930450"></a>

## SampleVirtualShadowMapDirectionalPrefilteredDistant

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjection.usf, строка 203 · function

```
FVirtualShadowMapSampleResult SampleVirtualShadowMapDirectionalPrefilteredDistant(int VirtualShadowMapId,FLightShaderParameters Light,uint2 PixelPos,float3 TranslatedWorldPosition)
```

AST · строки 203–246

```
209 Объявляет — FVirtualShadowMapHandle VirtualShadowMapHandle = FVirtualShadowMapHandle::MakeFromIdDirectional(VirtualShadowMapId);
211 Объявляет — FVirtualShadowMapProjectionShaderData BaseProjectionData = GetVirtualShadowMapProjectionData(VirtualShadowMapHandle);
212 Вызывает checkSlow(BaseProjectionData.LightType == LIGHT_TYPE_DIRECTIONAL)
215 Объявляет — const float ClipmapLevelFloat = CalcBiasedAbsoluteClipmapLevelForSampling(BaseProjectionData, TranslatedWorldPosition, -1.0f);
216 Объявляет — const int ClipmapLevel = int(floor(ClipmapLevelFloat));
217 Объявляет — int ClipmapIndexEnd = max(0, ClipmapLevel - BaseProjectionData.ClipmapLevel);
219 Объявляет — FVirtualShadowMapSampleResult Result = InitVirtualShadowMapSampleResult();
220 Объявляет — int ClipmapIndex = ClipmapIndexEnd + 1;
221 Если (ClipmapIndex < BaseProjectionData.ClipmapLevelCountRemaining)
223   Объявляет — FVirtualShadowMapHandle ClipmapLevelVirtualShadowMapHandle = VirtualShadowMapHandle.MakeOffset(ClipmapIndex);
225   Объявляет — FVirtualShadowMapSampleResult LevelResult = SampleVirtualShadowMapDirectionalFilterableMapped(ClipmapLevelVirtualShadowMapHandle, TranslatedWorldPosition);
226   Если (LevelResult.bValid)
228     Записывает в Result.ClipmapOrMipLevel значение LevelResult.ClipmapOrMipLevel
229     Записывает в Result.RayCount значение LevelResult.RayCount
230     Записывает в Result.VirtualTexelAddress значение LevelResult.VirtualTexelAddress
231     Записывает в Result.PhysicalTexelAddress значение LevelResult.PhysicalTexelAddress
232     Записывает в Result.GeneralDebug значение LevelResult.GeneralDebug
234     Обновляет Result.ShadowFactor операцией *= с LevelResult.ShadowFactor
235     Записывает в Result.bValid значение true
236     Записывает в Result.OccluderDistance значение LevelResult.OccluderDistance
239     Если (Result.ShadowFactor < 0.00000001f)
241       Записывает в Result.ShadowFactor значение 0.0f
245 Возвращает Result
```

<a id="sym-930451"></a>

## ProjectLight

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjection.usf, строка 284 · function

```
FVirtualShadowMapSampleResult ProjectLight(int VirtualShadowMapId,FLightShaderParameters Light,FProjectionShadingInfo ShadingInfo,uint2 PixelPos,float SceneDepth,float ScreenRayLengthWorld,float3 TranslatedWorldPosition,const float Noise,const FSubsurfaceOpacityMFP SubsurfaceOpacityMFP)
```

AST · строки 284–663

```
295 Объявляет — const bool bIsHairInput = InputType == INPUT_TYPE_HAIRSTRANDS;
297 Объявляет — bool bBackfaceCull = (bCullBackfacingPixels > 0) && !bIsHairInput && !ShadingInfo.bDisableBackFaceCulling;
298 Ветка препроцессора — #if VISUALIZE
300   Записывает в bBackfaceCull значение bBackfaceCull && VisualizeModeId != VIRTUAL_SHADOW_MAP_VISUALIZE_NANITE_OVERDRAW
304 Ветка препроцессора — #if DIRECTIONAL_LIGHT
305   Объявляет — float3 L = Light.Direction;
306   Объявляет — bool bInLightRegion = true;
308   Если (bBackfaceCull && IsBackfaceToDirectionalLight(ShadingInfo.WorldNormal, Light.Direction, Light.SourceRadius))
310     Записывает в bInLightRegion значение false
313   Ветка препроцессора — #else // Local light
315     Объявляет — float3 ToLight = Light.TranslatedWorldPosition - TranslatedWorldPosition;
316     Объявляет — float InvDist = rsqrt(dot(ToLight, ToLight));
317     Объявляет — float3 L = ToLight * InvDist;
319     Объявляет — bool bInLightRadius = InvDist >= Light.InvRadius;
320     Объявляет — bool bInLightCone = SpotAttenuationMask(L, -Light.Direction, Light.SpotAngles) > 0.0f;
322     Объявляет — bool bInLightRegion = bInLightRadius && bInLightCone;
324     Объявляет — const bool bIsRectLight = Light.RectLightBarnLength > -2.0f;
325     Если (bIsRectLight)
327       Объявляет — const bool bIsBehindRectLight = dot(ToLight, Light.Direction) < 0;
328       Если (bIsBehindRectLight)
330         Записывает в bInLightRegion значение false
334     Если (bInLightRegion && bBackfaceCull)
336       Если (IsBackfaceToLocalLight(ToLight, ShadingInfo.WorldNormal, Light.SourceRadius))
338         Записывает в bInLightRegion значение false
344 Объявляет — FVirtualShadowMapSampleResult Result = InitVirtualShadowMapSampleResult();
345 Объявляет — const bool bValidPixel = bIsHairInput || ShadingInfo.bIsValid;
347 Вложенное определение — BRANCH
662 Возвращает Result
```

<a id="sym-930452"></a>

## GetVirtualPageColor

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjection.usf, строка 665 · function

```
float3 GetVirtualPageColor(uint2 VirtualTexelAddress)
```

AST · строки 665–669

```
667 Объявляет — uint2 vPage = VirtualTexelAddress.xy >> VSM_LOG2_PAGE_SIZE;
668 Возвращает IntToColor(vPage.x + (vPage.y << 10U))
```

<a id="sym-930453"></a>

## Grayscale

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjection.usf, строка 671 · function

```
float Grayscale(float3 SourceClr)
```

AST · строки 671–674

```
673 Возвращает 0.299 * SourceClr.r + 0.587 * SourceClr.g + 0.114 * SourceClr.b
```

<a id="sym-930454"></a>

## OutputVisualize

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjection.usf, строка 676 · function

```
void OutputVisualize(int VirtualShadowMapId,uint2 PixelPos,float3 TranslatedWorldPosition,FVirtualShadowMapSampleResult Result)
```

AST · строки 676–924

```
682 Объявляет — bool bOneLightVisible = VisualizeVirtualShadowMapId >= 0;
683 Если (bOneLightVisible && VisualizeVirtualShadowMapId != VirtualShadowMapId)
685   Завершает вызов без значения
690 Объявляет — float4 Output = float4( 1, 0, 1, 0 );
692 Если ( Result.bValid )
694   Объявляет — const float3 vPageColor = GetVirtualPageColor(Result.VirtualTexelAddress);
696   Объявляет — uint2 pPage = Result.PhysicalTexelAddress.xy >> VSM_LOG2_PAGE_SIZE;
697   Объявляет — bool bValidPageAddress = all( pPage < uint2(VirtualShadowMap.PhysicalPoolSizePages) );
699   Объявляет — FPhysicalPageMetaData pPageMeta = (FPhysicalPageMetaData)0;
700   Если (bValidPageAddress)
702     Записывает в pPageMeta значение PhysicalPageMetaData[VSMPhysicalPageAddressToIndex(pPage)]
705   Объявляет — float4 Accumulator = OutVisualize[PixelPos];
707   Если ( VisualizeModeId == VIRTUAL_SHADOW_MAP_VISUALIZE_SHADOW_FACTOR )
709     Объявляет — float4 Lit = float4(1,1,0,1);
710     Объявляет — float4 Shadow = float4(0,0,0.5,1);
711     Записывает в Output значение lerp(Shadow, Lit, Result.ShadowFactor)
713     Если (!bOneLightVisible)
716       Записывает в Output значение Accumulator + Output*0.25
717       Записывает в Output.b значение min(Output.b, 0.12)
720   Иначе
720     Если ( VisualizeModeId == VIRTUAL_SHADOW_MAP_VISUALIZE_CLIPMAP_OR_MIP )
724       Объявляет — float3 Color = IntToColor( Result.ClipmapOrMipLevel );
725       Записывает в Output значение float4(0.8f*Color + 0.2f*Result.ShadowFactor.xxx, 1.0)
727       Если (!bOneLightVisible)
729         Записывает в Output значение Accumulator + Output*0.25
730         Записывает в Output.a значение 1.0
733     Иначе
733       Если ( VisualizeModeId == VIRTUAL_SHADOW_MAP_VISUALIZE_VIRTUAL_PAGE && bValidPageAddress )
735         Объявляет — float3 MipColor = IntToColor( Result.ClipmapOrMipLevel );
736         Записывает в Output значение float4(0.4f*vPageColor + 0.4f*MipColor + 0.2f*Result.ShadowFactor.xxx, 1.0)
738         Если (!bOneLightVisible)
740           Записывает в Output значение Accumulator + Output*0.25
741           Записывает в Output.a значение 1.0
744       Иначе
744         Если ( VisualizeModeId == VIRTUAL_SHADOW_MAP_VISUALIZE_SMRT_RAY_COUNT )
746           Записывает в Output.xy значение Accumulator.xy + float2(Result.RayCount, GetSMRTRayCount())
747           Записывает в Output.zw значение float2(0, 1.0)
749         Иначе
749           Если ( VisualizeModeId == VIRTUAL_SHADOW_MAP_VISUALIZE_CACHED_PAGE && bValidPageAddress)
751             Объявляет — bool bUncachedDynamic = (pPageMeta.Flags & VSM_FLAG_DYNAMIC_UNCACHED) != 0;
752             Объявляет — bool bUncachedStatic = (pPageMeta.Flags & VSM_FLAG_STATIC_UNCACHED) != 0;
753             Объявляет — bool bForceCached = (pPageMeta.Flags & VSM_EXTENDED_FLAG_FORCE_CACHED) != 0;
755             Объявляет — float CacheAlpha = bOneLightVisible ? 0.9 : 0.25;
756             Объявляет — float VPageAlpha = 0;
757             Объявляет — float ShadowAlpha = 0.1;
759             Объявляет — float4 CacheColor = float4(0, 0, 0, 0);
762             Если (bUncachedDynamic)
764               Если (!bVisualizeCachedPagesOnly)
766                 Записывает в CacheColor значение bUncachedStatic ? float4(1, 0, 0, CacheAlpha) : float4(0, 0, 1, CacheAlpha)
769             Иначе
769               Если (bForceCached)
771                 Если (!bVisualizeCachedPagesOnly)
775                   Записывает в CacheColor значение float4(0.75, 1, 0, CacheAlpha)
778               Иначе
778                 Если (bOneLightVisible || bVisualizeCachedPagesOnly)
780                   Записывает в CacheColor значение float4(0, 1, 0, CacheAlpha)
781                   Записывает в VPageAlpha значение 0.1
784             Если (CacheColor.a > 0)
786               Записывает в Output.rgb значение CacheColor.a*CacheColor.rgb + VPageAlpha*vPageColor + ShadowAlpha*Result.ShadowFactor.xxx
787               Записывает в Output значение float4(Output.rgb + Accumulator.rgb, 0.9f)
789             Иначе
791               Записывает в Output значение float4(0, 0, 0, 0)
794           Иначе
794             Если (VisualizeModeId == VIRTUAL_SHADOW_MAP_VISUALIZE_DIRTY_PAGE)
796               Объявляет — float3 PageColor = vPageColor * 0.4f;
797               Объявляет — float3 DirtyColor = PageColor;
799               Если (!bOneLightVisible)
801                 Записывает в PageColor значение Grayscale(PageColor)
804               Если (bValidPageAddress)
807                 Объявляет — bool bStaticDirty = (pPageMeta.Flags & VSM_EXTENDED_FLAG_STATIC_DIRTY) != 0U;
808                 Объявляет — bool bDynamicDirty = (pPageMeta.Flags & VSM_EXTENDED_FLAG_DYNAMIC_DIRTY) != 0U;
810                 Если (bStaticDirty)
812                   Записывает в DirtyColor.x значение 1.0f
814                 Если (bDynamicDirty)
816                   Записывает в DirtyColor.y значение 1.0f
818                 Записывает в PageColor значение lerp(PageColor, DirtyColor, 0.8f)
820               Записывает в Output значение float4(PageColor, 1.0)
822               Если (!bOneLightVisible)
824                 Записывает в Output значение Accumulator + Output*0.25
825                 Записывает в Output.a значение 1.0
828             Иначе
828               Если (VisualizeModeId == VIRTUAL_SHADOW_MAP_VISUALIZE_GPU_INVALIDATED_PAGE)
830                 Объявляет — float3 CacheColor = float3(0, 0, 0);
831                 Если (bValidPageAddress)
833                   Объявляет — bool bInvalidatedDynamic = (pPageMeta.Flags & VSM_EXTENDED_FLAG_INVALIDATE_DYNAMIC) != 0;
834                   Объявляет — bool bInvalidatedStatic = (pPageMeta.Flags & VSM_EXTENDED_FLAG_INVALIDATE_STATIC) != 0;
836                   Если (bInvalidatedStatic)
838                     Записывает в CacheColor.x значение 1.0f
840                   Если (bInvalidatedDynamic)
842                     Записывает в CacheColor.y значение 1.0f
846                 Если (bOneLightVisible)
848                   Записывает в Output значение float4(0.55f*CacheColor + 0.25f*vPageColor + 0.2f*Result.ShadowFactor.xxx, 1.0)
850                 Иначе
852                   Записывает в Output значение float4(0.55f*CacheColor + 0.25f * Grayscale(vPageColor) + 0.2f*Result.ShadowFactor.xxx, 1.0)
854                   Записывает в Output значение Accumulator + Output*0.25
855                   Записывает в Output.a значение 1.0
858               Иначе
858                 Если ( VisualizeModeId == VIRTUAL_SHADOW_MAP_VISUALIZE_MERGED_PAGE)
861                   Объявляет — bool bMerged = ((pPageMeta.Flags & VSM_EXTENDED_FLAG_STATIC_DIRTY) != 0U);
862                   Если (bOneLightVisible)
864                     Объявляет — float3 Color = float3(0, 1, 0);
865                     Если (bMerged)
867                       Записывает в Color значение float3(1, 0, 0)
869                     Записывает в Output значение float4(0.55f * Color + 0.25f * vPageColor + 0.2f * Result.ShadowFactor.xxx, 1.0)
871                   Иначе
873                     Объявляет — float3 Color = float3(0, 0, 0);
874                     Если (bMerged)
876                       Записывает в Color значение float3(1, 0, 0)
878                     Записывает в Output значение float4(0.55f * Color + 0.25f * Grayscale(vPageColor) + 0.2f * Result.ShadowFactor.xxx, 1.0)
880                     Записывает в Output значение Accumulator + Output*0.25
881                     Записывает в Output.a значение 1.0
884                 Иначе
884                   Если ( VisualizeModeId == VIRTUAL_SHADOW_MAP_VISUALIZE_GENERAL_DEBUG )
886                     Записывает в Output значение float4(0.8f*Result.GeneralDebug + 0.2f*Result.ShadowFactor.xxx, 1.0)
889                     Записывает в Output.xyz значение (Result.OccluderDistance / 2000.0f).xxx
890                     Записывает в Output.a значение 1.0
892                     Если (!bOneLightVisible)
894                       Записывает в Output значение Accumulator + Output*0.25
895                       Записывает в Output.a значение 1.0
898                   Иначе
898                     Если ( VisualizeModeId == VIRTUAL_SHADOW_MAP_VISUALIZE_NANITE_OVERDRAW )
901                       Объявляет — FVirtualShadowMapSampleResult RawResult = SampleVirtualShadowMapTranslatedWorld( VirtualShadowMapId, TranslatedWorldPosition);
904                       Объявляет — const float OverdrawCount = float(VirtualShadowMap.PhysicalPagePool.Load(uint4(RawResult.PhysicalTexelAddress.xy, 2, 0)));
905                       Записывает в Output значение float4(OverdrawCount, 0, 0, 1.0)
907                       Если (!bOneLightVisible)
909                         Обновляет Output.r операцией += с Accumulator.r
920 Если (Output.a > 0)
922   Записывает в OutVisualize[PixelPos] значение Output
```

<a id="sym-930455"></a>

## GetTileCoord

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjection.usf, строка 931 · function

```
uint2 GetTileCoord(uint2 GroupId)
```

AST · строки 931–941

```
933 Объявляет — uint2 Out = GroupId.xy;
934 Ветка препроцессора — #if USE_TILE_LIST
935   Вложенное определение — IF_UBERSHADER(bUseTileList)
940 Возвращает Out
```

<a id="sym-930456"></a>

## IF_UBERSHADER

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjection.usf, строка 988 · function

```
IF_UBERSHADER(bOnePassProjection)
```

AST с фрагментами · строки 988–1041

```
990 Объявляет — const FCulledLightsGridHeader LightGridHeader = VirtualShadowMapGetLightsGridHeader(LocalPixelPos, SceneDepth);
992 Объявляет — const uint LoopCount = min(GetPackedShadowMaskMaxLightCount() + 1, LightGridHeader.NumLights);
994 Объявляет — uint4 ShadowMask = InitializePackedShadowMask();
995 Объявляет — LOOP for (uint Index = 0;
996 Операция — Index < LoopCount
996 Фрагмент с неоднозначным синтаксисом — ++Index)
998 Объявляет — const FLocalLightData LightData = VirtualShadowMapGetLocalLightData(LightGridHeader, Index);
1001 Если (UnpackIsHandledByMegaLights(LightData))
1003   Выходит из ближайшего цикла или switch — break;
1006 Если (Index < GetPackedShadowMaskMaxLightCount())
1009   Объявляет — int VirtualShadowMapId = LightData.Internal.VirtualShadowMapId;
1011   Объявляет — FLightShaderParameters Light = ConvertFromLocal(LightData);
1012   Объявляет — FVirtualShadowMapSampleResult Result = ProjectLight( VirtualShadowMapId, Light, ShadingInfo, PixelPos, SceneDepth, ScreenRayLengthWorld, TranslatedWorldPosition, Noise, SubsurfaceOpacityMFP);
1023   Вызывает FilterVirtualShadowMapSampleResult(PixelPos, Result)
1024   Вызывает PackShadowMask(ShadowMask, Result.ShadowFactor, Index)
1026   Ветка препроцессора — #if VISUALIZE_OUTPUT
1027     Если (bVisualizeOutput)
1029       Вызывает OutputVisualize( VirtualShadowMapId, PixelPos - View.ViewRectMin.xy, TranslatedWorldPosition, Result )
1033 Иначе
1036   Вызывает StatsBufferInterlockedEnableFlags(VSM_STAT_OVERFLOW_FLAGS, VSM_STAT_OVERFLOW_FLAG_OPP_MAX_LIGHTS, true, true)
1040 Записывает в OutShadowMaskBits[PixelPos] значение ShadowMask
```

<a id="sym-930457"></a>

## IF_UBERSHADER

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjection.usf, строка 1075 · function

```
IF_UBERSHADER(bVisualizeOutput)
```

Передаёт управление OutputVisualize с аргументами VirtualShadowMapId, PixelPos - View.ViewRectMin.xy, TranslatedWorldPosition, Result. Сам вызов записан как отдельная инструкция.

AST · строки 1075–1078

```
1077 Вызывает OutputVisualize(VirtualShadowMapId, PixelPos - View.ViewRectMin.xy, TranslatedWorldPosition, Result)
```

<a id="sym-930458"></a>

## CalculateResolutionBiasFromDepthOfField

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 25 · function

```
float CalculateResolutionBiasFromDepthOfField(float SceneDepth)
```

AST · строки 25–38

```
27 Объявляет — bool bApplyBiasFromDOFCoCRadius = DOFBiasStrength != 0.0f;
28 Если (bApplyBiasFromDOFCoCRadius)
30   Объявляет — float AbsCocRadius = abs(SceneDepthToCocRadius(SceneDepth));
31   Объявляет — const float BiasRampUpDistance = 8.0f;
32   Возвращает min(DOFBiasStrength, lerp(0.0f, DOFBiasStrength, AbsCocRadius / BiasRampUpDistance))
34 Иначе
36   Возвращает 0.0f
```

<a id="sym-930459"></a>

## CalcAbsoluteClipmapLevel

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 41 · function

```
float CalcAbsoluteClipmapLevel(float DistanceToClipmapOriginSquared)
```

AST · строки 41–45

```
44 Возвращает log2(DistanceToClipmapOriginSquared) * 0.5f
```

<a id="sym-930460"></a>

## CalcBiasedAbsoluteClipmapLevelForSampling

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 48 · function

```
float CalcBiasedAbsoluteClipmapLevelForSampling(FVirtualShadowMapProjectionShaderData BaseProjectionData,float DistanceToClipmapOriginSquared,float SceneDepth)
```

AST · строки 48–75

```
50 Объявляет — float AbsoluteLevel = CalcAbsoluteClipmapLevel(DistanceToClipmapOriginSquared);
52 Объявляет — float BiasedLevel = AbsoluteLevel;
54 Если (SceneDepth >= 0)
56   Ветка препроцессора — #if VSM_WITH_DOF_BIAS
57     Объявляет — float DOFResolutionBias = CalculateResolutionBiasFromDepthOfField(SceneDepth);
58     Обновляет BiasedLevel операцией += с DOFResolutionBias
62 Объявляет — int ClipmapIndex = max(0, BiasedLevel - BaseProjectionData.ClipmapLevel);
63 Если (ClipmapIndex < BaseProjectionData.ClipmapLevelCountRemaining)
65   Объявляет — const FVirtualShadowMapHandle VSMHandle = BaseProjectionData.VirtualShadowMapHandle.MakeOffset(ClipmapIndex);
66   Объявляет — float PerVSMBias = GetVirtualShadowMapProjectionData(VSMHandle).ResolutionLodBias;
67   Обновляет BiasedLevel операцией += с PerVSMBias
69 Иначе
71   Обновляет BiasedLevel операцией += с BaseProjectionData.ResolutionLodBias
74 Возвращает BiasedLevel
```

<a id="sym-930461"></a>

## CalcDistanceToClipmapOriginSquared

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 77 · function

```
float CalcDistanceToClipmapOriginSquared(FVirtualShadowMapProjectionShaderData BaseProjectionData,float3 TranslatedWorldPosition)
```

AST · строки 77–82

```
79 Объявляет — float3 ViewToShadowTranslation = DFFastLocalSubtractDemote(BaseProjectionData.PreViewTranslation, PrimaryView.PreViewTranslation);
80 Объявляет — float3 TranslatedWorldOrigin = -BaseProjectionData.ClipmapWorldOriginOffset + ViewToShadowTranslation;
81 Возвращает length2(TranslatedWorldPosition + TranslatedWorldOrigin)
```

<a id="sym-930462"></a>

## CalcAbsoluteClipmapLevel

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 84 · function

```
float CalcAbsoluteClipmapLevel(FVirtualShadowMapProjectionShaderData BaseProjectionData,float3 TranslatedWorldPosition)
```

AST · строки 84–87

```
86 Возвращает CalcAbsoluteClipmapLevel(CalcDistanceToClipmapOriginSquared(BaseProjectionData, TranslatedWorldPosition))
```

<a id="sym-930463"></a>

## CalcBiasedAbsoluteClipmapLevelForSampling

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 89 · function

```
float CalcBiasedAbsoluteClipmapLevelForSampling(FVirtualShadowMapProjectionShaderData BaseProjectionData,float3 TranslatedWorldPosition,float SceneDepth)
```

AST · строки 89–92

```
91 Возвращает CalcBiasedAbsoluteClipmapLevelForSampling(BaseProjectionData, CalcDistanceToClipmapOriginSquared(BaseProjectionData, TranslatedWorldPosition), SceneDepth)
```

<a id="sym-930464"></a>

## VirtualShadowMapCalcPixelFootprintLocal

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 96 · function

```
float VirtualShadowMapCalcPixelFootprintLocal(FVirtualShadowMapProjectionShaderData ProjectionData,float3 ShadowTranslatedWorldPosition,float SceneDepth)
```

AST · строки 96–118

```
105 Объявляет — float2 RadiusXY = 1.0f / (View.ViewSizeAndInvSize.xy * View.ViewToClip._m00_m11);
106 Объявляет — float RadiusScreen = min(RadiusXY.x, RadiusXY.y);
107 Объявляет — float DepthScale = SceneDepth * View.ViewToClip[2][3] + View.ViewToClip[3][3];
109 Объявляет — float RadiusWorld = DepthScale * RadiusScreen;
111 Объявляет — float4 ShadowUVz = mul(float4(ShadowTranslatedWorldPosition, 1.0f), ProjectionData.TranslatedWorldToShadowUVMatrix);
113 Объявляет — float4 RadiusClipH = mul(float4(RadiusWorld, 0.0f, ShadowUVz.w, 1.0f), ProjectionData.ShadowViewToClipMatrix);
114 Объявляет — float RadiusClip = abs(RadiusClipH.x / RadiusClipH.w);
115 Объявляет — float Footprint = RadiusClip * float(2 * VSM_VIRTUAL_MAX_RESOLUTION_XY);
117 Возвращает Footprint
```

<a id="sym-930465"></a>

## VirtualShadowMapGetMipLevelLocalFromReceiver

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 120 · function

```
uint VirtualShadowMapGetMipLevelLocalFromReceiver(FVirtualShadowMapProjectionShaderData ProjectionData,float3 ReceiverShadowTranslatedWorld,float ReceiverSceneDepth)
```

AST · строки 120–135

```
125 Объявляет — uint MipLevel = 0;
126 Если (ProjectionData.bUseReceiverMask)
128   Объявляет — float Footprint = VirtualShadowMapCalcPixelFootprintLocal(ProjectionData, ReceiverShadowTranslatedWorld, ReceiverSceneDepth);
129   Возвращает GetMipLevelLocal(Footprint, VirtualShadowMap.MipModeLocal, ProjectionData.ResolutionLodBias, VirtualShadowMap.GlobalResolutionLodBias)
131 Иначе
133   Возвращает 0
```

<a id="sym-930466"></a>

## InitVirtualShadowMapSample

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 148 · function

```
FVirtualShadowMapSample InitVirtualShadowMapSample()
```

AST · строки 148–158

```
150 Объявляет — FVirtualShadowMapSample Result;
151 Записывает в Result.Depth значение 0.0f
152 Записывает в Result.MipLevel значение 0
153 Записывает в Result.VirtualShadowMapHandle значение FVirtualShadowMapHandle::MakeInvalid()
154 Записывает в Result.bValid значение false
155 Записывает в Result.VirtualTexelAddress значение Result.PhysicalTexelAddress = uint2(0U, 0U)
156 Записывает в Result.VirtualTexelAddressFloat значение float2(0.0f, 0.0f)
157 Возвращает Result
```

<a id="sym-930467"></a>

## SampleVirtualShadowMapPhysicalDepth

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 160 · function

```
float SampleVirtualShadowMapPhysicalDepth(uint2 PhysicalTexelAddress)
```

AST · строки 160–163

```
162 Возвращает asfloat(VirtualShadowMap.PhysicalPagePool.Load(uint4(PhysicalTexelAddress, 0, 0)))
```

<a id="sym-930468"></a>

## SampleVirtualShadowMapLevel

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 165 · function

```
FVirtualShadowMapSample SampleVirtualShadowMapLevel(FVirtualShadowMapHandle VirtualShadowMapHandle,float2 ShadowMapUV,uint MipLevel)
```

AST · строки 165–182

```
167 Объявляет — FVirtualShadowMapSample Result = InitVirtualShadowMapSample();
169 Записывает в Result.VirtualTexelAddressFloat значение ShadowMapUV * float(CalcLevelDimsTexels(MipLevel))
170 Записывает в Result.VirtualTexelAddress значение uint2(Result.VirtualTexelAddressFloat)
172 Объявляет — bool PagePresent = VirtualToPhysicalTexel(VirtualShadowMapHandle, MipLevel, Result.VirtualTexelAddress, Result.PhysicalTexelAddress);
173 Если (PagePresent)
175   Записывает в Result.Depth значение SampleVirtualShadowMapPhysicalDepth(Result.PhysicalTexelAddress)
176   Записывает в Result.MipLevel значение MipLevel
177   Записывает в Result.VirtualShadowMapHandle значение VirtualShadowMapHandle
178   Записывает в Result.bValid значение true
181 Возвращает Result
```

<a id="sym-930469"></a>

## SampleVirtualShadowMap

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 184 · function

```
FVirtualShadowMapSample SampleVirtualShadowMap(FVirtualShadowMapHandle VirtualShadowMapHandle,float2 ShadowMapUV,uint MinMipLevel)
```

AST · строки 184–200

```
186 Объявляет — FShadowPageTranslationResult Page = ShadowVirtualToPhysicalUV(VirtualShadowMapHandle, ShadowMapUV, MinMipLevel);
187 Объявляет — FVirtualShadowMapSample Result = InitVirtualShadowMapSample();
188 Если (Page.bValid)
190   Записывает в Result.bValid значение true
191   Записывает в Result.MipLevel значение Page.LODOffset
192   Записывает в Result.VirtualShadowMapHandle значение VirtualShadowMapHandle
193   Записывает в Result.VirtualTexelAddress значение Page.VirtualTexelAddress
194   Записывает в Result.VirtualTexelAddressFloat значение Page.VirtualTexelAddressFloat
195   Записывает в Result.PhysicalTexelAddress значение Page.PhysicalTexelAddress
196   Записывает в Result.Depth значение SampleVirtualShadowMapPhysicalDepth(Result.PhysicalTexelAddress)
199 Возвращает Result
```

<a id="sym-930470"></a>

## VirtualShadowMapGetNormalBiasLength

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 203 · function

```
float3 VirtualShadowMapGetNormalBiasLength(float3 TranslatedWorldPosition)
```

AST · строки 203–208

```
205 Объявляет — float DistanceToCamera = GetDistanceToCameraFromViewVector(TranslatedWorldPosition - View.TranslatedWorldCameraOrigin);
206 Объявляет — float NormalBiasLength = max(0.02f, VirtualShadowMap.NormalBias * DistanceToCamera / GetCotanHalfFieldOfView().x);
207 Возвращает NormalBiasLength
```

<a id="sym-930471"></a>

## CalcClipmapRelativeTransform

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 220 · function

```
FVirtualShadowMapClipmapRelativeTransform CalcClipmapRelativeTransform(FVirtualShadowMapHandle ClipmapHandle,int LevelOffset)
```

AST · строки 220–238

```
222 Объявляет — const FVirtualShadowMapProjectionShaderData ProjectionDataA = GetVirtualShadowMapProjectionData(ClipmapHandle);
223 Объявляет — const FVirtualShadowMapProjectionShaderData ProjectionDataB = GetVirtualShadowMapProjectionData(ClipmapHandle.MakeOffset(LevelOffset));
225 Объявляет — float2 OffsetA = float2(ProjectionDataA.ClipmapCornerRelativeOffset);
226 Объявляет — float2 OffsetB = float2(ProjectionDataB.ClipmapCornerRelativeOffset);
228 Объявляет — FVirtualShadowMapClipmapRelativeTransform Result;
229 Записывает в Result.Scale значение LevelOffset >= 0 ? rcp(float(1U << LevelOffset)) : float(1U << (-LevelOffset))
230 Записывает в Result.Bias.xy значение 0.25f * (OffsetB - Result.Scale * OffsetA)
233 Объявляет — float OffsetZA = ProjectionDataA.ShadowViewToClipMatrix[3][2];
234 Объявляет — float OffsetZB = ProjectionDataB.ShadowViewToClipMatrix[3][2];
235 Записывает в Result.Bias.z значение OffsetZB - Result.Scale * OffsetZA
237 Возвращает Result
```

<a id="sym-930472"></a>

## CalcClipmapOffsetLevelPage

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 243 · function

```
uint2 CalcClipmapOffsetLevelPage(uint2 BasePage,FVirtualShadowMapHandle ClipmapHandle,uint LevelOffset)
```

AST · строки 243–252

```
245 Объявляет — const FVirtualShadowMapProjectionShaderData ProjectionDataA = GetVirtualShadowMapProjectionData(ClipmapHandle);
246 Объявляет — const FVirtualShadowMapProjectionShaderData ProjectionDataB = GetVirtualShadowMapProjectionData(ClipmapHandle.MakeOffset(LevelOffset));
248 Объявляет — const int OffsetScale = (VSM_LEVEL0_DIM_PAGES_XY >> 2);
249 Объявляет — int2 BasePageOffset = OffsetScale * ProjectionDataA.ClipmapCornerRelativeOffset;
250 Объявляет — int2 LevelPageOffset = OffsetScale * ProjectionDataB.ClipmapCornerRelativeOffset;
251 Возвращает (BasePage - BasePageOffset + (LevelPageOffset << LevelOffset)) >> LevelOffset
```

<a id="sym-930473"></a>

## SampleVirtualShadowMapClipmap

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 256 · function

```
FVirtualShadowMapSample SampleVirtualShadowMapClipmap(FVirtualShadowMapHandle VirtualShadowMapHandle,float2 ShadowMapUV)
```

AST · строки 256–327

```
258 Объявляет — FVirtualShadowMapSample Result = InitVirtualShadowMapSample();
260 Операция — #define DEBUG_VSM_CLIPMAP_LEVEL_SEARCH 0
261 Ветка препроцессора — #if !DEBUG_VSM_CLIPMAP_LEVEL_SEARCH
262   Объявляет — uint2 BasePage = uint2(ShadowMapUV * VSM_LEVEL0_DIM_PAGES_XY);
263   Объявляет — FShadowPhysicalPage PhysicalPageEntry = ShadowGetPhysicalPage(CalcPageOffset(VirtualShadowMapHandle, 0, BasePage));
264   Если (PhysicalPageEntry.bAnyLODValid)
266     Объявляет — uint ClipmapLevelOffset = PhysicalPageEntry.LODOffset;
267     Объявляет — FVirtualShadowMapHandle ClipmapLevelHandle = VirtualShadowMapHandle.MakeOffset(ClipmapLevelOffset);
269     Записывает в Result.VirtualTexelAddressFloat значение ShadowMapUV * float(CalcLevelDimsTexels(0))
270     Записывает в Result.VirtualTexelAddress значение uint2(Result.VirtualTexelAddressFloat)
271     Объявляет — float DepthLevelScale = 1.0f;
272     Объявляет — float DepthLevelBias = 0.0f;
275     Если (ClipmapLevelOffset > 0)
279       Объявляет — uint2 vPage = CalcClipmapOffsetLevelPage(BasePage, VirtualShadowMapHandle, ClipmapLevelOffset);
280       Объявляет — uint2 VirtualTexelAddressMin = vPage * VSM_PAGE_SIZE;
281       Объявляет — uint2 VirtualTexelAddressMax = VirtualTexelAddressMin + (VSM_PAGE_SIZE - 1);
283       Объявляет — FVirtualShadowMapClipmapRelativeTransform Transform = CalcClipmapRelativeTransform(VirtualShadowMapHandle, ClipmapLevelOffset);
284       Объявляет — float2 ClipmapUV = ShadowMapUV * Transform.Scale + Transform.Bias.xy;
285       Записывает в DepthLevelScale значение Transform.Scale
286       Записывает в DepthLevelBias значение Transform.Bias.z
289       Записывает в Result.VirtualTexelAddressFloat значение ClipmapUV * float(CalcLevelDimsTexels(0))
290       Записывает в Result.VirtualTexelAddress значение clamp(uint2(Result.VirtualTexelAddressFloat), VirtualTexelAddressMin, VirtualTexelAddressMax)
292       Записывает в PhysicalPageEntry значение ShadowGetPhysicalPage(CalcPageOffset(ClipmapLevelHandle, 0, vPage))
296     Если (PhysicalPageEntry.bThisLODValid)
298       Записывает в Result.PhysicalTexelAddress значение PhysicalPageEntry.PhysicalAddress * VSM_PAGE_SIZE + (Result.VirtualTexelAddress & VSM_PAGE_SIZE_MASK)
303       Записывает в Result.Depth значение (SampleVirtualShadowMapPhysicalDepth(Result.PhysicalTexelAddress) - DepthLevelBias) / DepthLevelScale
304       Записывает в Result.MipLevel значение 0
305       Записывает в Result.VirtualShadowMapHandle значение ClipmapLevelHandle
306       Записывает в Result.bValid значение true
309   Ветка препроцессора — #else // DEBUG_VSM_CLIPMAP_LEVEL_SEARCH
310     Объявляет — FVirtualShadowMapProjectionShaderData BaseProjectionData = GetVirtualShadowMapProjectionData(VirtualShadowMapHandle);
311     Объявляет — const int MaxOffset = BaseProjectionData.ClipmapLevelCountRemaining;
312     Цикл — for (int Offset = 0; Offset < MaxOffset; ++Offset)
314       Объявляет — FVirtualShadowMapClipmapRelativeTransform Transform = CalcClipmapRelativeTransform(VirtualShadowMapHandle, Offset);
315       Объявляет — float2 ClipmapUV = ShadowMapUV * Transform.Scale + Transform.Bias.xy;
316       Записывает в Result значение SampleVirtualShadowMapLevel(VirtualShadowMapHandle.MakeOffset(Offset), ClipmapUV, 0)
317       Если (Result.bValid)
320         Записывает в Result.Depth значение (Result.Depth - Transform.Bias.z) / Transform.Scale
321         Выходит из ближайшего цикла или switch — break;
326 Возвращает Result
```

<a id="sym-930474"></a>

## ComputeVirtualShadowMapOptimalSlopeBias

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 329 · function

```
float ComputeVirtualShadowMapOptimalSlopeBias(FVirtualShadowMapHandle RequestedVirtualShadowMapHandle,FVirtualShadowMapSample SmSample,float3 TranslatedWorldPosition,float3 EstimatedGeoWorldNormal,bool bClamp=true)
```

AST · строки 329–360

```
337 Объявляет — FVirtualShadowMapProjectionShaderData ProjectionData = GetVirtualShadowMapProjectionData(SmSample.VirtualShadowMapHandle);
340 Объявляет — float4 NormalPlaneTranslatedWorld = float4(EstimatedGeoWorldNormal, -dot(EstimatedGeoWorldNormal, TranslatedWorldPosition));
341 Объявляет — float4 NormalPlaneUV = mul(NormalPlaneTranslatedWorld, ProjectionData.TranslatedWorldToShadowUVNormalMatrix);
343 Объявляет — float2 DepthSlopeUV = -NormalPlaneUV.xy / NormalPlaneUV.z;
344 Объявляет — float MipLevelDim = float(CalcLevelDimsTexels(SmSample.MipLevel));
345 Объявляет — float2 TexelCenter = float2(SmSample.VirtualTexelAddress) + 0.5f;
346 Объявляет — float2 TexelCenterOffset = TexelCenter - SmSample.VirtualTexelAddressFloat;
347 Объявляет — float2 TexelCenterOffsetUV = TexelCenterOffset / MipLevelDim;
349 Объявляет — float OptimalSlopeBias = 2.0f * max(0.0f, dot(DepthSlopeUV, TexelCenterOffsetUV));
352 Записывает в OptimalSlopeBias значение bClamp ? min(OptimalSlopeBias, abs(100.0f * ProjectionData.ShadowViewToClipMatrix._33)) : OptimalSlopeBias
357 Обновляет OptimalSlopeBias операцией *= с float(1u << (SmSample.VirtualShadowMapHandle.Id - RequestedVirtualShadowMapHandle.Id))
359 Возвращает OptimalSlopeBias
```

<a id="sym-930475"></a>

## ComputeOccluderDistanceOrtho

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 364 · function

```
float ComputeOccluderDistanceOrtho(float4x4 ShadowViewToClip,float OccluderDepth,float ReceiverDepth)
```

AST · строки 364–372

```
366 Объявляет — float OccluderViewZ = (OccluderDepth - ShadowViewToClip._43) / ShadowViewToClip._33;
367 Объявляет — float ReceiverViewZ = (ReceiverDepth - ShadowViewToClip._43) / ShadowViewToClip._33;
370 Объявляет — float Result = ReceiverViewZ - OccluderViewZ;
371 Возвращает max(VIRTUAL_SHADOW_MAP_MIN_OCCLUDER_DISTANCE, Result)
```

<a id="sym-930476"></a>

## ComputeOccluderDistancePerspective

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 376 · function

```
float ComputeOccluderDistancePerspective(float4x4 ShadowViewToClip,float OccluderDepth,float ReceiverDepth,float ReceiverDistance)
```

AST · строки 376–385

```
378 Объявляет — float OccluderViewZ = ShadowViewToClip._43 / (OccluderDepth - ShadowViewToClip._33);
379 Объявляет — float ReceiverViewZ = ShadowViewToClip._43 / (ReceiverDepth - ShadowViewToClip._33);
382 Объявляет — float OccluderDistance = (ReceiverDistance / ReceiverViewZ) * OccluderViewZ;
383 Объявляет — float Result = ReceiverDistance - OccluderDistance;
384 Возвращает max(VIRTUAL_SHADOW_MAP_MIN_OCCLUDER_DISTANCE, Result)
```

<a id="sym-930477"></a>

## VirtualShadowMapGetCubeFace

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 387 · function

```
uint VirtualShadowMapGetCubeFace(float3 Dir)
```

AST · строки 387–396

```
390 Если ( abs(Dir.x) >= abs(Dir.y) && abs(Dir.x) >= abs(Dir.z) )
391   Возвращает Dir.x > 0 ? 0 : 1
392 Иначе
392   Если ( abs(Dir.y) > abs(Dir.z) )
393     Возвращает Dir.y > 0 ? 2 : 3
394   Иначе
395     Возвращает Dir.z > 0 ? 4 : 5
```

<a id="sym-930478"></a>

## InitVirtualShadowMapSampleResult

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 413 · function

```
FVirtualShadowMapSampleResult InitVirtualShadowMapSampleResult()
```

AST · строки 413–425

```
415 Объявляет — FVirtualShadowMapSampleResult Result;
416 Записывает в Result.bValid значение false
417 Записывает в Result.ShadowFactor значение 1.0f
418 Записывает в Result.OccluderDistance значение -1.0f
419 Записывает в Result.ClipmapOrMipLevel значение 0
420 Записывает в Result.VirtualTexelAddress значение uint2(0xFFFFFFFF, 0xFFFFFFFF)
421 Записывает в Result.PhysicalTexelAddress значение uint2(0xFFFFFFFF, 0xFFFFFFFF)
422 Записывает в Result.RayCount значение 0
423 Записывает в Result.GeneralDebug значение float3(0, 0, 0)
424 Возвращает Result
```

<a id="sym-930479"></a>

## SampleVirtualShadowMapDirectional

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 442 · function

```
FVirtualShadowMapSampleResult SampleVirtualShadowMapDirectional(FVirtualShadowMapHandle VirtualShadowMapHandle,float3 TranslatedWorldPosition,float RayStartDistance,float3 EstimatedGeoWorldNormal,bool bUseOptimalBias=true,float SceneDepth=-1.0f)
```

AST · строки 442–507

```
450 Записывает в RayStartDistance значение max(RayStartDistance, 0.0f)
452 Объявляет — FVirtualShadowMapProjectionShaderData BaseProjectionData = GetVirtualShadowMapProjectionData(VirtualShadowMapHandle);
453 Вызывает checkSlow(BaseProjectionData.LightType == LIGHT_TYPE_DIRECTIONAL)
455 Объявляет — const int ClipmapLevel = int(floor(CalcBiasedAbsoluteClipmapLevelForSampling(BaseProjectionData, TranslatedWorldPosition, SceneDepth)));
456 Объявляет — int ClipmapIndex = max(0, ClipmapLevel - BaseProjectionData.ClipmapLevel);
459 Объявляет — FVirtualShadowMapSampleResult Result = InitVirtualShadowMapSampleResult();
460 Если (ClipmapIndex < BaseProjectionData.ClipmapLevelCountRemaining)
462   Объявляет — FVirtualShadowMapHandle ClipmapLevelVirtualShadowMapHandle = VirtualShadowMapHandle.MakeOffset(ClipmapIndex);
463   Объявляет — FVirtualShadowMapProjectionShaderData ProjectionData = GetVirtualShadowMapProjectionData(ClipmapLevelVirtualShadowMapHandle);
466   Объявляет — float3 ViewToShadowTranslation = DFFastLocalSubtractDemote(ProjectionData.PreViewTranslation, PrimaryView.PreViewTranslation);
467   Объявляет — float3 ShadowTranslatedWorldPosition = TranslatedWorldPosition + ViewToShadowTranslation;
468   Объявляет — float4 ShadowUVz = mul(float4(ShadowTranslatedWorldPosition, 1.0f), ProjectionData.TranslatedWorldToShadowUVMatrix);
470   Объявляет — FVirtualShadowMapSample SmSample;
471   Записывает в SmSample значение SampleVirtualShadowMapClipmap(ClipmapLevelVirtualShadowMapHandle, ShadowUVz.xy)
473   Если (SmSample.bValid)
475     Объявляет — int SampledClipmapIndex = SmSample.VirtualShadowMapHandle.Id - VirtualShadowMapHandle.Id;
477     Записывает в Result.bValid значение true
478     Записывает в Result.ShadowFactor значение 1.0f
479     Записывает в Result.OccluderDistance значение -1.0f
480     Записывает в Result.ClipmapOrMipLevel значение GetVirtualShadowMapProjectionData(SmSample.VirtualShadowMapHandle).ClipmapLevel
481     Записывает в Result.VirtualTexelAddress значение SmSample.VirtualTexelAddress
482     Записывает в Result.PhysicalTexelAddress значение SmSample.PhysicalTexelAddress
483     Записывает в Result.RayCount значение 1
485     Объявляет — float OptimalSlopeBias = 0.0f;
486     Вложенное определение — BRANCH
492     Объявляет — float RayStartBias = -RayStartDistance * ProjectionData.ShadowViewToClipMatrix._33;
493     Объявляет — float BiasedDepth = SmSample.Depth - OptimalSlopeBias - RayStartBias;
495     Если (BiasedDepth > ShadowUVz.z)
497       Записывает в Result.ShadowFactor значение 0.0f
498       Записывает в Result.OccluderDistance значение ComputeOccluderDistanceOrtho( ProjectionData.ShadowViewToClipMatrix, SmSample.Depth, ShadowUVz.z)
506 Возвращает Result
```

<a id="sym-930480"></a>

## SampleVirtualShadowMapDirectional

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 509 · function

```
FVirtualShadowMapSampleResult SampleVirtualShadowMapDirectional(int VirtualShadowMapId,float3 TranslatedWorldPosition,float RayStartDistance,float3 EstimatedGeoWorldNormal,bool bUseOptimalBias=true,float SceneDepth=-1.0f)
```

AST · строки 509–524

```
517 Возвращает SampleVirtualShadowMapDirectional( FVirtualShadowMapHandle::MakeFromIdDirectional(VirtualShadowMapId), TranslatedWorldPosition, RayStartDistance, EstimatedGeoWorldNormal, bUseOptimalBias, SceneDepth)
```

<a id="sym-930481"></a>

## SampleVirtualShadowMapLocal

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 533 · function

```
FVirtualShadowMapSampleResult SampleVirtualShadowMapLocal(FVirtualShadowMapHandle VirtualShadowMapHandle,float3 TranslatedWorldPosition,float RayStartDistance,float3 EstimatedGeoWorldNormal,bool bUseOptimalBias=true,float SceneDepth=-1.0f)
```

AST · строки 533–606

```
541 Записывает в RayStartDistance значение max(RayStartDistance, 0.0f)
543 Объявляет — FVirtualShadowMapProjectionShaderData ProjectionData = GetVirtualShadowMapProjectionData(VirtualShadowMapHandle);
544 Объявляет — float3 ViewToShadowTranslation = DFFastLocalSubtractDemote(ProjectionData.PreViewTranslation, PrimaryView.PreViewTranslation);
545 Объявляет — float3 ShadowTranslatedWorldPosition = TranslatedWorldPosition + ViewToShadowTranslation;
547 Если (ProjectionData.LightType != LIGHT_TYPE_SPOT)
549   Записывает в VirtualShadowMapHandle значение VirtualShadowMapHandle.MakeOffset(VirtualShadowMapGetCubeFace(ShadowTranslatedWorldPosition))
550   Записывает в ProjectionData значение GetVirtualShadowMapProjectionData(VirtualShadowMapHandle)
554 Объявляет — float4 ShadowUVz = mul(float4(ShadowTranslatedWorldPosition, 1.0f), ProjectionData.TranslatedWorldToShadowUVMatrix);
555 Обновляет ShadowUVz.xyz операцией /= с ShadowUVz.w
561 Объявляет — uint MipLevel = 0;
562 Если (SceneDepth >= 0.0f)
564   Записывает в MipLevel значение VirtualShadowMapGetMipLevelLocalFromReceiver(ProjectionData, ShadowTranslatedWorldPosition, SceneDepth)
567 Объявляет — FVirtualShadowMapSample SmSample = SampleVirtualShadowMap(VirtualShadowMapHandle, ShadowUVz.xy, max(MipLevel, ProjectionData.MinMipLevel));
568 Если (SmSample.bValid)
570   Объявляет — FVirtualShadowMapSampleResult Result = InitVirtualShadowMapSampleResult();
571   Записывает в Result.bValid значение true
572   Записывает в Result.ShadowFactor значение 1.0f
573   Записывает в Result.OccluderDistance значение -1.0f
574   Записывает в Result.ClipmapOrMipLevel значение int(SmSample.MipLevel)
575   Записывает в Result.VirtualTexelAddress значение SmSample.VirtualTexelAddress
576   Записывает в Result.PhysicalTexelAddress значение SmSample.PhysicalTexelAddress
577   Записывает в Result.RayCount значение 1
579   Объявляет — float OptimalSlopeBias = 0.0f;
580   Вложенное определение — BRANCH
586   Объявляет — float RayStartBias = -RayStartDistance * ProjectionData.ShadowViewToClipMatrix._33 / ShadowUVz.w;
587   Объявляет — float BiasedDepth = SmSample.Depth - OptimalSlopeBias - RayStartBias;
589   Если (BiasedDepth > ShadowUVz.z)
591     Записывает в Result.ShadowFactor значение 0.0f
593     Объявляет — float ReceiverDistance = length(ShadowTranslatedWorldPosition);
594     Записывает в Result.OccluderDistance значение ComputeOccluderDistancePerspective( ProjectionData.ShadowViewToClipMatrix, BiasedDepth, ShadowUVz.z, ReceiverDistance)
601   Возвращает Result
605 Возвращает InitVirtualShadowMapSampleResult()
```

<a id="sym-930482"></a>

## SampleVirtualShadowMapLocal

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 608 · function

```
FVirtualShadowMapSampleResult SampleVirtualShadowMapLocal(int VirtualShadowMapId,float3 TranslatedWorldPosition,float RayStartDistance,float3 EstimatedGeoWorldNormal,bool bUseOptimalBias=true,float SceneDepth=-1.0f)
```

AST · строки 608–623

```
616 Возвращает SampleVirtualShadowMapLocal( FVirtualShadowMapHandle::MakeFromId(VirtualShadowMapId), TranslatedWorldPosition, RayStartDistance, EstimatedGeoWorldNormal, bUseOptimalBias, SceneDepth)
```

<a id="sym-930483"></a>

## SampleVirtualShadowMapDirectional

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 628 · function

```
FVirtualShadowMapSampleResult SampleVirtualShadowMapDirectional(int VirtualShadowMapId,float3 TranslatedWorldPosition,float RayStartDistance=0.0f,float SceneDepth=-1.0f)
```

AST · строки 628–631

```
630 Возвращает SampleVirtualShadowMapDirectional(VirtualShadowMapId, TranslatedWorldPosition, RayStartDistance, float3(0, 0, 0), false, SceneDepth)
```

<a id="sym-930484"></a>

## SampleVirtualShadowMapDirectional

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 632 · function

```
FVirtualShadowMapSampleResult SampleVirtualShadowMapDirectional(FVirtualShadowMapHandle VirtualShadowMapHandle,float3 TranslatedWorldPosition,float RayStartDistance=0.0f,float SceneDepth=-1.0f)
```

AST · строки 632–635

```
634 Возвращает SampleVirtualShadowMapDirectional(VirtualShadowMapHandle, TranslatedWorldPosition, RayStartDistance, float3(0, 0, 0), false, SceneDepth)
```

<a id="sym-930485"></a>

## SampleVirtualShadowMapLocal

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 636 · function

```
FVirtualShadowMapSampleResult SampleVirtualShadowMapLocal(int VirtualShadowMapId,float3 TranslatedWorldPosition,float RayStartDistance=0.0f,float SceneDepth=-1.0f)
```

AST · строки 636–639

```
638 Возвращает SampleVirtualShadowMapLocal(VirtualShadowMapId, TranslatedWorldPosition, RayStartDistance, float3(0, 0, 0), false, SceneDepth)
```

<a id="sym-930486"></a>

## SampleVirtualShadowMapLocal

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 640 · function

```
FVirtualShadowMapSampleResult SampleVirtualShadowMapLocal(FVirtualShadowMapHandle VirtualShadowMapHandle,float3 TranslatedWorldPosition,float RayStartDistance=0.0f,float SceneDepth=-1.0f)
```

AST · строки 640–643

```
642 Возвращает SampleVirtualShadowMapLocal(VirtualShadowMapHandle, TranslatedWorldPosition, RayStartDistance, float3(0, 0, 0), false, SceneDepth)
```

<a id="sym-930487"></a>

## SampleVirtualShadowMapTranslatedWorld

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 653 · function

```
FVirtualShadowMapSampleResult SampleVirtualShadowMapTranslatedWorld(FVirtualShadowMapHandle VirtualShadowMapHandle,float3 TranslatedWorldPosition,float RayStartDistance=0.0f)
```

AST · строки 653–664

```
655 Объявляет — FVirtualShadowMapProjectionShaderData BaseProjectionData = GetVirtualShadowMapProjectionData(VirtualShadowMapHandle);
656 Если (BaseProjectionData.LightType == LIGHT_TYPE_DIRECTIONAL)
658   Возвращает SampleVirtualShadowMapDirectional(VirtualShadowMapHandle, TranslatedWorldPosition, RayStartDistance)
660 Иначе
662   Возвращает SampleVirtualShadowMapLocal(VirtualShadowMapHandle, TranslatedWorldPosition, RayStartDistance)
```

<a id="sym-930488"></a>

## SampleVirtualShadowMapTranslatedWorld

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 672 · function

```
FVirtualShadowMapSampleResult SampleVirtualShadowMapTranslatedWorld(int VirtualShadowMapId,float3 TranslatedWorldPosition,float RayStartDistance=0.0f)
```

AST · строки 672–675

```
674 Возвращает SampleVirtualShadowMapTranslatedWorld(FVirtualShadowMapHandle::MakeFromId(VirtualShadowMapId), TranslatedWorldPosition, RayStartDistance)
```

<a id="sym-930489"></a>

## FVirtualShadowMapFilterableContext::VirtualToPhysicalTexelBase

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 685 · function

```
FShadowPhysicalPage FVirtualShadowMapFilterableContext::VirtualToPhysicalTexelBase(FVirtualSMLevelOffset PageTableLevelOffset,uint Level,uint2 VirtualTexelAddress,inout uint2 PhysicalTexelAddress)
```

AST · строки 685–693

```
687 Объявляет — uint VPageX = VirtualTexelAddress.x >> VSM_LOG2_PAGE_SIZE;
688 Объявляет — uint VPageY = VirtualTexelAddress.y >> VSM_LOG2_PAGE_SIZE;
690 Объявляет — FShadowPhysicalPage PhysicalPageEntry = ShadowGetPhysicalPage(CalcPageOffset(PageTableLevelOffset, Level, uint2(VPageX, VPageY)), PageTable);
691 Записывает в PhysicalTexelAddress значение PhysicalPageEntry.PhysicalAddress * VSM_PREFILTERED_DISTANT_PAGE_SIZE + (VirtualTexelAddress & VSM_PAGE_SIZE_MASK) + VSM_PREFILTERED_DISTANT_BORDER_SIZE
692 Возвращает PhysicalPageEntry
```

<a id="sym-930490"></a>

## FVirtualShadowMapFilterableContext::VirtualToPhysicalTexel

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 696 · function

```
bool FVirtualShadowMapFilterableContext::VirtualToPhysicalTexel(FVirtualSMLevelOffset PageTableLevelOffset,uint Level,uint2 VirtualTexelAddress,inout uint2 PhysicalTexelAddress)
```

AST · строки 696–699

```
698 Возвращает VirtualToPhysicalTexelBase(PageTableLevelOffset, Level, VirtualTexelAddress, PhysicalTexelAddress).bIsSecondaryRequest
```

<a id="sym-930491"></a>

## FVirtualShadowMapFilterableContext::VirtualToPhysicalTexelBase

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 702 · function

```
FShadowPhysicalPage FVirtualShadowMapFilterableContext::VirtualToPhysicalTexelBase(FVirtualSMLevelOffset PageTableLevelOffset,uint Level,float2 VirtualTexelAddressFloat,inout float2 PhysicalTexelAddressFloat)
```

AST · строки 702–711

```
704 Объявляет — uint2 VirtualTexelAddress = uint2(floor(VirtualTexelAddressFloat));
705 Объявляет — uint2 vPage = VirtualTexelAddress >> VSM_LOG2_PAGE_SIZE;
706 Объявляет — float2 TexelPosInPage = VirtualTexelAddressFloat - float2(vPage << VSM_LOG2_PAGE_SIZE);
708 Объявляет — FShadowPhysicalPage PhysicalPageEntry = ShadowGetPhysicalPage(CalcPageOffset(PageTableLevelOffset, Level, vPage), PageTable);
709 Записывает в PhysicalTexelAddressFloat значение float2(PhysicalPageEntry.PhysicalAddress * VSM_PREFILTERED_DISTANT_PAGE_SIZE + VSM_PREFILTERED_DISTANT_BORDER_SIZE) + TexelPosInPage
710 Возвращает PhysicalPageEntry
```

<a id="sym-930492"></a>

## FVirtualShadowMapFilterableContext::VirtualToPhysicalTexel

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 714 · function

```
bool FVirtualShadowMapFilterableContext::VirtualToPhysicalTexel(FVirtualSMLevelOffset PageTableLevelOffset,uint Level,float2 VirtualTexelAddressFloat,inout float2 PhysicalTexelAddressFloat)
```

AST · строки 714–717

```
716 Возвращает VirtualToPhysicalTexelBase(PageTableLevelOffset, Level, VirtualTexelAddressFloat, PhysicalTexelAddressFloat).bIsSecondaryRequest
```

<a id="sym-930493"></a>

## FVirtualShadowMapFilterableContext::VirtualToPhysicalTexelReceiverMask

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 720 · function

```
bool FVirtualShadowMapFilterableContext::VirtualToPhysicalTexelReceiverMask(FVirtualSMLevelOffset PageTableLevelOffset,uint Level,float2 VirtualTexelAddressFloat,inout float2 PhysicalTexelAddressFloat)
```

AST · строки 720–745

```
722 Объявляет — uint2 VirtualTexelAddress = uint2(floor(VirtualTexelAddressFloat));
723 Объявляет — uint2 vPage = VirtualTexelAddress >> VSM_LOG2_PAGE_SIZE;
724 Объявляет — float2 TexelPosInPage = VirtualTexelAddressFloat - float2(vPage << VSM_LOG2_PAGE_SIZE);
726 Объявляет — FVSMPageOffset PageOffset = CalcPageOffset(PageTableLevelOffset, Level, vPage);
728 Вложенное определение — BRANCH
742 Объявляет — FShadowPhysicalPage PhysicalPageEntry = ShadowGetPhysicalPage(PageOffset, PageTable);
743 Записывает в PhysicalTexelAddressFloat значение float2(PhysicalPageEntry.PhysicalAddress * VSM_PREFILTERED_DISTANT_PAGE_SIZE + VSM_PREFILTERED_DISTANT_BORDER_SIZE) + TexelPosInPage
744 Возвращает PhysicalPageEntry.bIsSecondaryRequest
```

<a id="sym-930494"></a>

## FVirtualShadowMapFilterableContext::SampleBilinearReceiverMask

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 747 · function

```
bool FVirtualShadowMapFilterableContext::SampleBilinearReceiverMask(FVirtualSMLevelOffset PageTableLevelOffset,float2 VirtualTexelAddressFloat,inout float OutShadowFactor)
```

AST · строки 747–758

```
749 Объявляет — float2 PhysicalTexelAddressFloat;
750 Если (VirtualToPhysicalTexelReceiverMask(PageTableLevelOffset, 0u, VirtualTexelAddressFloat, PhysicalTexelAddressFloat))
752   Объявляет — float2 PhysicalTexelUV = PhysicalTexelAddressFloat * VirtualShadowMap.RecFilterablePhysicalPoolSize.xy;
754   Записывает в OutShadowFactor значение PrefilteredDistantPhysicalPagePool.SampleLevel(VirtualShadowMap.BilinearClampedSampler, PhysicalTexelUV, 0)
755   Возвращает true
757 Возвращает false
```

<a id="sym-930495"></a>

## FVirtualShadowMapFilterableContext::SampleBilinear

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 760 · function

```
bool FVirtualShadowMapFilterableContext::SampleBilinear(FVirtualSMLevelOffset PageTableLevelOffset,float2 VirtualTexelAddressFloat,inout float OutShadowFactor)
```

AST · строки 760–771

```
762 Объявляет — float2 PhysicalTexelAddressFloat;
763 Если (VirtualToPhysicalTexel(PageTableLevelOffset, 0u, VirtualTexelAddressFloat, PhysicalTexelAddressFloat))
765   Объявляет — float2 PhysicalTexelUV = PhysicalTexelAddressFloat * VirtualShadowMap.RecFilterablePhysicalPoolSize.xy;
767   Записывает в OutShadowFactor значение PrefilteredDistantPhysicalPagePool.SampleLevel(VirtualShadowMap.BilinearClampedSampler, PhysicalTexelUV, 0)
768   Возвращает true
770 Возвращает false
```

<a id="sym-930496"></a>

## FVirtualShadowMapFilterableContext::SampleBilinear

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 773 · function

```
bool FVirtualShadowMapFilterableContext::SampleBilinear(FShadowPhysicalPage PhysicalPageEntry,float2 VirtualTexelAddressFloat,inout float OutShadowFactor)
```

AST · строки 773–782

```
775 Объявляет — float2 TexelPosInPage = fmod(VirtualTexelAddressFloat, float(VSM_PAGE_SIZE));
777 Объявляет — float2 PhysicalTexelAddressFloat = float2(PhysicalPageEntry.PhysicalAddress * VSM_PREFILTERED_DISTANT_PAGE_SIZE + VSM_PREFILTERED_DISTANT_BORDER_SIZE) + TexelPosInPage;
778 Объявляет — float2 PhysicalTexelUV = PhysicalTexelAddressFloat * VirtualShadowMap.RecFilterablePhysicalPoolSize.xy;
780 Записывает в OutShadowFactor значение PrefilteredDistantPhysicalPagePool.SampleLevel(VirtualShadowMap.BilinearClampedSampler, PhysicalTexelUV, 0)
781 Возвращает true
```

<a id="sym-930497"></a>

## ViewTranslatedWorldToVirtualTexel

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionCommon.ush, строка 785 · function

```
float2 ViewTranslatedWorldToVirtualTexel(FVirtualShadowMapProjectionShaderData ProjectionData,float3 TranslatedWorldPositionView,uint MipLevel=0u)
```

AST · строки 785–790

```
787 Объявляет — float3 ShadowTranslatedWorldPosition = TranslatedWorldPositionView + ProjectionData.ClipmapWorldOriginOffset;
788 Объявляет — float4 ShadowUVZW = mul(float4(ShadowTranslatedWorldPosition, 1.0f), ProjectionData.TranslatedWorldToShadowUVMatrix);
789 Возвращает ShadowUVZW.xy * float(CalcLevelDimsTexels(MipLevel))
```

<a id="sym-930498"></a>

## ComputeDepthSlopeDirectionalUV

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionDirectional.ush, строка 16 · function

```
float2 ComputeDepthSlopeDirectionalUV(FVirtualShadowMapProjectionShaderData ProjectionData,float3 EstimatedGeoWorldNormal,bool bClamp=true)
```

AST · строки 16–29

```
21 Объявляет — float4 NormalPlaneUV = mul(float4(EstimatedGeoWorldNormal, 0.0f), ProjectionData.TranslatedWorldToShadowUVNormalMatrix);
22 Объявляет — float2 DepthSlopeUV = -NormalPlaneUV.xy / NormalPlaneUV.z;
25 Объявляет — float2 Clamp = 0.05f;
26 Записывает в DepthSlopeUV значение bClamp ? clamp(DepthSlopeUV, -Clamp, Clamp) : DepthSlopeUV
28 Возвращает DepthSlopeUV
```

<a id="sym-930499"></a>

## ComputeOptimalSlopeBiasDirectional

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionDirectional.ush, строка 31 · function

```
float ComputeOptimalSlopeBiasDirectional(float2 DepthSlopeUV,float2 OffsetUV)
```

AST · строки 31–36

```
35 Возвращает 2.0f * max(0.0f, dot(DepthSlopeUV, OffsetUV))
```

<a id="sym-930500"></a>

## GetMappedClipmap

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionDirectional.ush, строка 38 · function

```
FVirtualShadowMapHandle GetMappedClipmap(FVirtualShadowMapHandle VirtualShadowMapHandle,float3 RayOriginTranslatedWorld,float SceneDepth)
```

AST · строки 38–71

```
41 Объявляет — const FVirtualShadowMapProjectionShaderData BaseProjectionData = GetVirtualShadowMapProjectionData(VirtualShadowMapHandle);
42 Объявляет — float ClipmapLevelFloat = CalcBiasedAbsoluteClipmapLevelForSampling(BaseProjectionData, RayOriginTranslatedWorld, SceneDepth);
43 Объявляет — int ClipmapIndex = max(0, int(floor(ClipmapLevelFloat)) - BaseProjectionData.ClipmapLevel);
45 Если (ClipmapIndex >= BaseProjectionData.ClipmapLevelCountRemaining)
47   Возвращает FVirtualShadowMapHandle::MakeInvalid()
51 Объявляет — FVirtualShadowMapHandle ClipmapHandle = VirtualShadowMapHandle.MakeOffset(ClipmapIndex);
52 Объявляет — const FVirtualShadowMapProjectionShaderData ProjectionData = GetVirtualShadowMapProjectionData(ClipmapHandle);
53 Объявляет — float3 ViewToShadowTranslation = DFFastLocalSubtractDemote(ProjectionData.PreViewTranslation, PrimaryView.PreViewTranslation);
54 Объявляет — float3 RayOriginShadowTranslatedWorld = RayOriginTranslatedWorld + ViewToShadowTranslation;
55 Объявляет — float3 RayStartUVZ = mul(float4(RayOriginShadowTranslatedWorld, 1.0f), ProjectionData.TranslatedWorldToShadowUVMatrix).xyz;
59 Объявляет — FVirtualShadowMapSample ShadowSample = SampleVirtualShadowMapClipmap(ClipmapHandle, RayStartUVZ.xy);
60 Если (ShadowSample.bValid && ShadowSample.VirtualShadowMapHandle.Id > ClipmapHandle.Id)
67   Обновляет ClipmapIndex операцией += с (ShadowSample.VirtualShadowMapHandle.Id - ClipmapHandle.Id)
70 Возвращает VirtualShadowMapHandle.MakeOffset(ClipmapIndex)
```

<a id="sym-930501"></a>

## SMRTClipmapRayInitialize

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionDirectional.ush, строка 84 · function

```
FSMRTClipmapRayState SMRTClipmapRayInitialize(const FVirtualShadowMapProjectionShaderData ProjectionData,float3 RayOriginShadowTranslatedWorld,float3 RayDir,float RayLength,float RayStartOffset,float2 DepthSlopeUV,float2 TexelOffset,float ExtrapolateSlope)
```

AST · строки 84–122

```
94 Объявляет — float3 RayStart = RayOriginShadowTranslatedWorld + RayDir * RayStartOffset;
95 Объявляет — float3 RayVector = RayDir * RayLength;
97 Объявляет — float3 RayStartUVZ = mul(float4(RayStart, 1.0f), ProjectionData.TranslatedWorldToShadowUVMatrix).xyz;
98 Объявляет — float3 RayStepUVZ = mul(float4(RayVector, 0.0f), ProjectionData.TranslatedWorldToShadowUVMatrix).xyz;
105 Объявляет — float OptimalBias = ComputeOptimalSlopeBiasDirectional(DepthSlopeUV, TexelOffset);
107 Записывает в OptimalBias значение max(0.0f, OptimalBias - abs(RayStartOffset * ProjectionData.ShadowViewToClipMatrix._33))
109 Обновляет RayStartUVZ.xy операцией += с TexelOffset
110 Обновляет RayStartUVZ.z операцией += с OptimalBias
113 Объявляет — FSMRTClipmapRayState Result = (FSMRTClipmapRayState)0;
114 Записывает в Result.ClipmapHandle значение ProjectionData.VirtualShadowMapHandle
115 Записывает в Result.RayStartUVZ значение RayStartUVZ
116 Записывает в Result.RayStepUVZ значение RayStepUVZ
118 Записывает в Result.ExtrapolateSlope значение abs(ExtrapolateSlope * ProjectionData.ShadowViewToClipMatrix._33)
119 Записывает в Result.VirtualTexelAddress значение uint2(0xFFFFFFFF, 0xFFFFFFFF)
120 Записывает в Result.PhysicalTexelAddress значение uint2(0xFFFFFFFF, 0xFFFFFFFF)
121 Возвращает Result
```

<a id="sym-930502"></a>

## SMRTFindSample

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionDirectional.ush, строка 124 · function

```
FSMRTSample SMRTFindSample(inout FSMRTClipmapRayState RayState,float SampleTime)
```

AST · строки 124–145

```
126 Объявляет — const float3 SampleUVZ = RayState.RayStartUVZ + RayState.RayStepUVZ * SampleTime;
127 Объявляет — FVirtualShadowMapSample ShadowSample = SampleVirtualShadowMapClipmap(RayState.ClipmapHandle, SampleUVZ.xy);
129 Объявляет — FSMRTSample Sample = InitSMRTSample();
130 Записывает в Sample.bValid значение ShadowSample.bValid
131 Записывает в Sample.ReferenceDepth значение SampleUVZ.z
132 Записывает в Sample.ExtrapolateSlope значение RayState.ExtrapolateSlope
134 Если (ShadowSample.bValid)
136   Записывает в Sample.SampleDepth значение ShadowSample.Depth
139   Записывает в RayState.VirtualTexelAddress значение ShadowSample.VirtualTexelAddress
140   Записывает в RayState.PhysicalTexelAddress значение ShadowSample.PhysicalTexelAddress
141   Записывает в RayState.SampledClipmapHandle значение ShadowSample.VirtualShadowMapHandle
144 Возвращает Sample
```

<a id="sym-930503"></a>

## GetRandomDirectionalLightRayDir

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionDirectional.ush, строка 153 · function

```
float3 GetRandomDirectionalLightRayDir(FLightShaderParameters Light,float2 E)
```

AST · строки 153–164

```
155 Объявляет — float3 RayDir = Light.Direction;
157 Объявляет — float2 DiskUV = UniformSampleDiskConcentric(E) * Light.SourceRadius;
158 Объявляет — float3 N = RayDir;
159 Объявляет — float3 dPdu = cross(N, (abs(N.x) > 1e-6f) ? float3(1, 0, 0) : float3(0, 1, 0));
160 Объявляет — float3 dPdv = cross(dPdu, N);
161 Обновляет RayDir операцией += с dPdu * DiskUV.x + dPdv * DiskUV.y
163 Возвращает normalize(RayDir)
```

<a id="sym-930504"></a>

## IsBackfaceToDirectionalLight

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionDirectional.ush, строка 167 · function

```
bool IsBackfaceToDirectionalLight(float3 Normal,float3 LightDirection,float LightSourceRadius)
```

AST · строки 167–173

```
170 Объявляет — float MinSinAlpha = 0.1;
171 Объявляет — float SinAlpha = max(abs(LightSourceRadius), MinSinAlpha);
172 Возвращает dot(Normal, LightDirection) < -SinAlpha
```

<a id="sym-930505"></a>

## TraceDirectional

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionDirectional.ush, строка 175 · function

```
FVirtualShadowMapSampleResult TraceDirectional(int VirtualShadowMapId,FLightShaderParameters Light,uint2 PixelPos,const float SceneDepth,float3 TranslatedWorldPosition,float RayStartOffset,const float Noise,float3 WorldNormal,const FSMRTTraceSettings Settings=GetSMRTTraceSettingsDirectional ())
```

AST · строки 175–320

```
186 Объявляет — FVirtualShadowMapHandle VirtualShadowMapHandle = FVirtualShadowMapHandle::MakeFromIdDirectional(VirtualShadowMapId);
187 Объявляет — float3 ViewPosition = mul(float4(TranslatedWorldPosition, 1.0f), View.TranslatedWorldToView).xyz;
188 Объявляет — float DistanceFromViewOrigin = length(ViewPosition);
190 Объявляет — FVirtualShadowMapSampleResult Result = InitVirtualShadowMapSampleResult();
191 Записывает в Result.bValid значение true
192 Записывает в Result.ShadowFactor значение 1.0f
195 Объявляет — const FVirtualShadowMapHandle ClipmapHandle = GetMappedClipmap(VirtualShadowMapHandle, TranslatedWorldPosition, SceneDepth);
196 Если (!ClipmapHandle.IsValid())
199   Записывает в Result.ShadowFactor значение 1.0f
200   Возвращает Result
203 Объявляет — const FVirtualShadowMapProjectionShaderData ProjectionData = GetVirtualShadowMapProjectionData(ClipmapHandle);
214 Объявляет — float PerLightTexelDitherScale = Settings.TexelDitherScale * ProjectionData.TexelDitherScale;
215 Объявляет — float DitherScale = 0.0f;
216 Если (PerLightTexelDitherScale > 0.0f)
218   Записывает в DitherScale значение ((0.5f / float(CalcLevelDimsTexels(0))) * PerLightTexelDitherScale * DistanceFromViewOrigin) / (exp2(ProjectionData.ClipmapLevel - ProjectionData.ResolutionLodBias))
223 Объявляет — float2 DepthSlopeUV = ComputeDepthSlopeDirectionalUV(ProjectionData, WorldNormal);
230 Объявляет — float RayLength = VirtualShadowMap.SMRTRayLengthScale * DistanceFromViewOrigin;
233 Объявляет — float3 ViewToShadowTranslation = DFFastLocalSubtractDemote(ProjectionData.PreViewTranslation, PrimaryView.PreViewTranslation);
234 Объявляет — float3 RayOriginShadowTranslatedWorld = TranslatedWorldPosition + ViewToShadowTranslation;
236 Объявляет — uint RayMissCount = 0;
237 Объявляет — uint i = 0;
238 Объявляет — float OccluderDistanceSum = 0.0f;
239 Объявляет — float MaxOccluderDistance = -1.0f;
240 Объявляет — const uint MaxRayCount = Settings.RayCount;
241 Цикл — for ( ; i < MaxRayCount; i++)
244   Объявляет — float4 RandSample = VirtualShadowMapGetRandomSample(PixelPos, View.StateFrameIndex, i, MaxRayCount);
245   Объявляет — float3 RayDir = GetRandomDirectionalLightRayDir(Light, RandSample.xy);
246   Объявляет — float2 TexelOffset = (RandSample.zw - 0.5f) * DitherScale;
248   Объявляет — FSMRTClipmapRayState RayState = SMRTClipmapRayInitialize( ProjectionData, RayOriginShadowTranslatedWorld, RayDir, RayLength, RayStartOffset, DepthSlopeUV, TexelOffset, Settings.ExtrapolateMaxSlope);
257   Объявляет — FSMRTResult SMRTResult = SMRTRayCast(RayState, Settings.SamplesPerRay, Noise);
260   Записывает в Result.ClipmapOrMipLevel значение GetVirtualShadowMapProjectionData(RayState.SampledClipmapHandle).ClipmapLevel
261   Записывает в Result.VirtualTexelAddress значение RayState.VirtualTexelAddress
262   Записывает в Result.PhysicalTexelAddress значение RayState.PhysicalTexelAddress
265   Если (SMRTResult.bValidHit)
267     Объявляет — float OccluderDistance = ComputeOccluderDistanceOrtho( GetVirtualShadowMapProjectionData(RayState.ClipmapHandle).ShadowViewToClipMatrix, SMRTResult.HitDepth, RayState.RayStartUVZ.z);
272     Обновляет OccluderDistanceSum операцией += с OccluderDistance
273     Записывает в MaxOccluderDistance значение max(MaxOccluderDistance, OccluderDistance)
275   Иначе
277     Операция — ++RayMissCount
280   Ветка препроцессора — #if COMPUTESHADER
281     Если (Settings.AdaptiveRayCount > 0)
284       Если ( i == 0 )
286         Объявляет — bool bHit = SMRTResult.bValidHit;
289         Объявляет — bool bAllLanesMiss = WaveActiveAllTrue( !bHit );
290         Если ( bAllLanesMiss )
292           Выходит из ближайшего цикла или switch — break;
295       Иначе
295         Если (i >= Settings.AdaptiveRayCount)
298           Объявляет — bool bAllLanesHit = WaveActiveAllTrue( RayMissCount == 0 );
299           Если ( bAllLanesHit )
301             Выходит из ближайшего цикла или switch — break;
307 Объявляет — uint RayCount = min(i + 1U, MaxRayCount);
314 Объявляет — float OccluderDistance = (OccluderDistanceSum / float(max(1U, RayCount - RayMissCount)));
316 Записывает в Result.ShadowFactor значение float(RayMissCount) / float(RayCount)
317 Записывает в Result.OccluderDistance значение OccluderDistance
318 Записывает в Result.RayCount значение RayCount
319 Возвращает Result
```

<a id="sym-930506"></a>

## GenerateRayDirectional

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionDirectional.ush, строка 323 · function

```
bool GenerateRayDirectional(FLightShaderParameters Light,uint2 PixelPos,float3 TranslatedWorldPosition,float RayLengthScale,uint RayIndex,uint RayCount,inout float3 OutRayStart,inout float3 OutRayEnd)
```

AST · строки 323–349

```
333 Объявляет — float3 ViewPosition = mul(float4(TranslatedWorldPosition, 1.0f), View.TranslatedWorldToView).xyz;
334 Объявляет — float DistanceFromViewOrigin = length(ViewPosition);
341 Объявляет — float RayLength = RayLengthScale * DistanceFromViewOrigin;
343 Объявляет — float2 E = VirtualShadowMapGetRandomSample(PixelPos, View.StateFrameIndex, RayIndex, RayCount).xy;
345 Объявляет — float3 RayDir = GetRandomDirectionalLightRayDir(Light, E);
346 Записывает в OutRayStart значение TranslatedWorldPosition
347 Записывает в OutRayEnd значение OutRayStart + RayDir * RayLength
348 Возвращает true
```

<a id="sym-930507"></a>

## FilterVirtualShadowMapSampleResult

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionFilter.ush, строка 12 · function

```
void FilterVirtualShadowMapSampleResult(uint2 PixelPos,inout FVirtualShadowMapSampleResult In)
```

AST · строки 12–27

```
21 Объявляет — const float NoiseScale = (1.0f / 15.0f);
22 Если (In.ShadowFactor > (NoiseScale/4.0f) && In.ShadowFactor < 1.0f)
24   Обновляет In.ShadowFactor операцией += с (BlueNoiseScalar(PixelPos, View.StateFrameIndex) - 0.5f) * NoiseScale
25   Записывает в In.ShadowFactor значение saturate(In.ShadowFactor)
```

<a id="sym-930508"></a>

## ComputeDepthSlopeLocalUV

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionSpot.ush, строка 16 · function

```
float2 ComputeDepthSlopeLocalUV(FVirtualShadowMapHandle VirtualShadowMapHandle,float3 ShadowTranslatedWorldPosition,float3 WorldNormal)
```

AST · строки 16–27

```
21 Объявляет — FVirtualShadowMapProjectionShaderData ProjectionData = GetVirtualShadowMapProjectionData(VirtualShadowMapHandle);
23 Объявляет — float4 NormalPlaneTranslatedWorld = float4(WorldNormal, -dot(WorldNormal, ShadowTranslatedWorldPosition));
24 Объявляет — float4 NormalPlaneUV = mul(NormalPlaneTranslatedWorld, ProjectionData.TranslatedWorldToShadowUVNormalMatrix);
25 Объявляет — float2 DepthSlopeUV = -NormalPlaneUV.xy / NormalPlaneUV.z;
26 Возвращает DepthSlopeUV
```

<a id="sym-930509"></a>

## ComputeOptimalSlopeBiasLocal

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionSpot.ush, строка 29 · function

```
float ComputeOptimalSlopeBiasLocal(FVirtualShadowMapHandle VirtualShadowMapHandle,float3 ShadowTranslatedWorldPosition,float2 DepthSlopeUV,bool bClamp=true)
```

AST · строки 29–49

```
36 Объявляет — FVirtualShadowMapProjectionShaderData ProjectionData = GetVirtualShadowMapProjectionData(VirtualShadowMapHandle);
38 Объявляет — float4 ShadowUVz = mul(float4(ShadowTranslatedWorldPosition, 1.0f), ProjectionData.TranslatedWorldToShadowUVMatrix);
39 Обновляет ShadowUVz.xyz операцией /= с ShadowUVz.w
40 Объявляет — FShadowPageTranslationResult Page = ShadowVirtualToPhysicalUV(ProjectionData.VirtualShadowMapHandle, ShadowUVz.xy, ProjectionData.MinMipLevel);
42 Объявляет — float MipLevelDim = float(CalcLevelDimsTexels(Page.LODOffset));
43 Объявляет — float2 TexelCenter = float2(Page.VirtualTexelAddress) + 0.5f;
44 Объявляет — float2 TexelCenterOffset = TexelCenter - Page.VirtualTexelAddressFloat;
45 Объявляет — float2 TexelCenterOffsetUV = TexelCenterOffset / MipLevelDim;
46 Объявляет — float OptimalSlopeBias = 2.0f * max(0.0f, dot(DepthSlopeUV, TexelCenterOffsetUV));
48 Возвращает OptimalSlopeBias
```

<a id="sym-930510"></a>

## SMRTSingleRayInitialize

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionSpot.ush, строка 65 · function

```
FSMRTSingleRayState SMRTSingleRayInitialize(FVirtualShadowMapHandle VirtualShadowMapHandle,float3 RayStartShadowTranslatedWorld,float3 RayEndShadowTranslatedWorld,float ExtrapolateSlope,float DepthBias,uint MipLevel,bool bClampUVs=true)
```

AST · строки 65–107

```
75 Объявляет — FVirtualShadowMapProjectionShaderData ProjectionData = GetVirtualShadowMapProjectionData(VirtualShadowMapHandle);
77 Объявляет — float4 RayStartUVz = mul(float4(RayStartShadowTranslatedWorld, 1), ProjectionData.TranslatedWorldToShadowUVMatrix).xyzw;
78 Объявляет — float4 RayEndUVz = mul(float4(RayEndShadowTranslatedWorld , 1), ProjectionData.TranslatedWorldToShadowUVMatrix).xyzw;
85 Записывает в RayStartUVz.xyz значение RayStartUVz.xyz / RayStartUVz.w
86 Записывает в RayEndUVz.xyz значение RayEndUVz.xyz / RayEndUVz.w
87 Объявляет — float3 RayStepUVz = RayEndUVz.xyz - RayStartUVz.xyz;
91 Если (bClampUVs)
93   Записывает в RayStartUVz.xy значение saturate(RayStartUVz.xy)
95 Обновляет RayStartUVz.z операцией += с DepthBias
97 Объявляет — FSMRTSingleRayState Result;
98 Записывает в Result.VirtualShadowMapHandle значение VirtualShadowMapHandle
99 Записывает в Result.RayStartUVz значение RayStartUVz.xyz
100 Записывает в Result.RayStepUVz значение RayStepUVz.xyz
101 Записывает в Result.ExtrapolateSlope значение ExtrapolateSlope * RayStepUVz.z
102 Записывает в Result.MinMipLevel значение max(MipLevel, ProjectionData.MinMipLevel)
103 Записывает в Result.MipLevel значение 0
104 Записывает в Result.VirtualTexelAddress значение uint2(0xFFFFFFFF, 0xFFFFFFFF)
105 Записывает в Result.PhysicalTexelAddress значение uint2(0xFFFFFFFF, 0xFFFFFFFF)
106 Возвращает Result
```

<a id="sym-930511"></a>

## SMRTFindSample

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionSpot.ush, строка 109 · function

```
FSMRTSample SMRTFindSample(inout FSMRTSingleRayState RayState,float SampleTime)
```

AST · строки 109–134

```
111 Объявляет — float3 UVz = RayState.RayStartUVz.xyz + RayState.RayStepUVz.xyz * SampleTime;
113 Объявляет — FSMRTSample Sample = InitSMRTSample();
114 Записывает в Sample.bValid значение false
115 Записывает в Sample.ReferenceDepth значение UVz.z
116 Записывает в Sample.ExtrapolateSlope значение RayState.ExtrapolateSlope
118 Если (all(UVz.xy == saturate(UVz.xy)))
120   Объявляет — FVirtualShadowMapSample SmSample = SampleVirtualShadowMap(RayState.VirtualShadowMapHandle, UVz.xy, RayState.MinMipLevel);
121   Если (SmSample.bValid)
123     Записывает в Sample.bValid значение true
124     Записывает в Sample.SampleDepth значение SmSample.Depth
127     Записывает в RayState.MipLevel значение SmSample.MipLevel
128     Записывает в RayState.PhysicalTexelAddress значение SmSample.PhysicalTexelAddress
129     Записывает в RayState.VirtualTexelAddress значение SmSample.VirtualTexelAddress
133 Возвращает Sample
```

<a id="sym-930512"></a>

## SMRTTwoCubeFaceRayInitialize

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionSpot.ush, строка 149 · function

```
FSMRTTwoCubeFaceRayState SMRTTwoCubeFaceRayInitialize(FVirtualShadowMapHandle VirtualShadowMapHandle0,FVirtualShadowMapHandle VirtualShadowMapHandle1,float3 RayStartShadowTranslatedWorld,float3 RayEndShadowTranslatedWorld,float ExtrapolateSlope,float DepthBias,uint MipLevel)
```

AST · строки 149–163

```
158 Объявляет — FSMRTTwoCubeFaceRayState Result;
159 Записывает в Result.Face0 значение SMRTSingleRayInitialize(VirtualShadowMapHandle0, RayStartShadowTranslatedWorld, RayEndShadowTranslatedWorld, ExtrapolateSlope, DepthBias, MipLevel, false)
160 Записывает в Result.Face1 значение SMRTSingleRayInitialize(VirtualShadowMapHandle1, RayStartShadowTranslatedWorld, RayEndShadowTranslatedWorld, ExtrapolateSlope, DepthBias, MipLevel, false)
161 Записывает в Result.bSampleInFace1 значение true
162 Возвращает Result
```

<a id="sym-930513"></a>

## SMRTFindSample

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionSpot.ush, строка 165 · function

```
FSMRTSample SMRTFindSample(inout FSMRTTwoCubeFaceRayState RayState,float SampleTime)
```

AST · строки 165–184

```
168 Объявляет — FSMRTSample Sample = InitSMRTSample();
169 Если (RayState.bSampleInFace1)
171   Записывает в Sample значение SMRTFindSample(RayState.Face1, SampleTime)
172   Если (!Sample.bValid)
174     Записывает в Sample значение SMRTFindSample(RayState.Face0, SampleTime)
175     Записывает в Sample.bResetExtrapolation значение true
176     Записывает в RayState.bSampleInFace1 значение false
179 Иначе
181   Записывает в Sample значение SMRTFindSample(RayState.Face0, SampleTime)
183 Возвращает Sample
```

<a id="sym-930514"></a>

## ShadowRayCastSpotLight

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionSpot.ush, строка 192 · function

```
FSMRTResult ShadowRayCastSpotLight(FVirtualShadowMapHandle VirtualShadowMapHandle,float3 RayStartShadowTranslatedWorld,float3 RayEndShadowTranslatedWorld,float DepthBias,uint MipLevel,int NumSteps,float StepOffset,float ExtrapolateSlope,inout FSMRTSingleRayState OutRayState)
```

AST · строки 192–206

```
204 Записывает в OutRayState значение SMRTSingleRayInitialize(VirtualShadowMapHandle, RayStartShadowTranslatedWorld, RayEndShadowTranslatedWorld, ExtrapolateSlope, DepthBias, MipLevel)
205 Возвращает SMRTRayCast(OutRayState, NumSteps, StepOffset)
```

<a id="sym-930515"></a>

## ShadowRayCastPointLight

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionSpot.ush, строка 208 · function

```
FSMRTResult ShadowRayCastPointLight(FVirtualShadowMapHandle VirtualShadowMapHandle,float3 RayStartShadowTranslatedWorld,float3 RayEndShadowTranslatedWorld,float DepthBias,uint MipLevel,int NumSteps,float StepOffset,float ExtrapolateSlope,inout FSMRTSingleRayState OutRayState)
```

AST · строки 208–247

```
220 Объявляет — FVirtualShadowMapHandle RayStartFaceHandle = VirtualShadowMapHandle.MakeOffset(VirtualShadowMapGetCubeFace(RayStartShadowTranslatedWorld));
221 Объявляет — FVirtualShadowMapHandle RayEndFaceHandle = VirtualShadowMapHandle.MakeOffset(VirtualShadowMapGetCubeFace(RayEndShadowTranslatedWorld));
223 Объявляет — FSMRTResult Result;
224 Если (WaveActiveAnyTrue(RayStartFaceHandle.Id != RayEndFaceHandle.Id))
226   Объявляет — FSMRTTwoCubeFaceRayState RayState = SMRTTwoCubeFaceRayInitialize(RayStartFaceHandle, RayEndFaceHandle, RayStartShadowTranslatedWorld, RayEndShadowTranslatedWorld, ExtrapolateSlope, DepthBias, MipLevel);
228   Записывает в Result значение SMRTRayCast(RayState, NumSteps, StepOffset)
230   Если (RayState.bSampleInFace1)
232     Записывает в OutRayState значение RayState.Face1
234   Иначе
236     Записывает в OutRayState значение RayState.Face0
239 Иначе
242   Записывает в OutRayState значение SMRTSingleRayInitialize(RayEndFaceHandle, RayStartShadowTranslatedWorld, RayEndShadowTranslatedWorld, ExtrapolateSlope, DepthBias, MipLevel)
243   Записывает в Result значение SMRTRayCast(OutRayState, NumSteps, StepOffset)
246 Возвращает Result
```

<a id="sym-930516"></a>

## IsBackfaceToLocalLight

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionSpot.ush, строка 250 · function

```
bool IsBackfaceToLocalLight(float3 ToLight,float3 Normal,float LightSourceRadius)
```

AST · строки 250–262

```
255 Объявляет — float DistSqr = dot(ToLight, ToLight);
256 Объявляет — float Falloff = rcp(DistSqr + 1);
257 Объявляет — float InvDist = rsqrt(DistSqr);
258 Объявляет — float SinAlphaSqr = saturate(Pow2(LightSourceRadius) * Falloff);
259 Объявляет — float SinAlpha = sqrt(SinAlphaSqr);
260 Объявляет — bool bBackface = dot(Normal, ToLight * InvDist) < -SinAlpha;
261 Возвращает bBackface
```

<a id="sym-930517"></a>

## ComputeShadowResolutionScale

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionSpot.ush, строка 265 · function

```
float ComputeShadowResolutionScale(FVirtualShadowMapProjectionShaderData ProjectionData,float SceneDepth)
```

AST · строки 265–276

```
267 Объявляет — const float2 RadiusXY = 1.0f / (View.ViewSizeAndInvSize.xy * View.ViewToClip._11_22);
268 Объявляет — const float RadiusScreen = min(RadiusXY.x, RadiusXY.y);
269 Объявляет — const float DepthScale = SceneDepth * View.ViewToClip._34 + View.ViewToClip._44;
270 Объявляет — const float ScreenPixelRadiusWorld = DepthScale * RadiusScreen;
273 Объявляет — float ShadowResolutionScale = max(0.1f, ScreenPixelRadiusWorld * exp2(ProjectionData.ResolutionLodBias));
275 Возвращает ShadowResolutionScale
```

<a id="sym-930518"></a>

## VirtualShadowMapGetClampedRayDistanceScaleLocal

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionSpot.ush, строка 278 · function

```
float VirtualShadowMapGetClampedRayDistanceScaleLocal(float CosTheta)
```

AST · строки 278–287

```
285 Объявляет — float SinTheta = sqrt(1.0f - CosTheta * CosTheta);
286 Возвращает 0.75f * saturate(1.5f / (CosTheta + VirtualShadowMap.SMRTCotMaxRayAngleFromLight * SinTheta))
```

<a id="sym-930519"></a>

## TraceLocalLight

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionSpot.ush, строка 289 · function

```
FVirtualShadowMapSampleResult TraceLocalLight(int VirtualShadowMapId,FLightShaderParameters Light,uint2 PixelPos,const float SceneDepth,float3 TranslatedWorldPosition,float RayStartOffset,const float Noise,float3 WorldNormal,const FSMRTTraceSettings Settings=GetSMRTTraceSettingsLocal ())
```

AST · строки 289–489

```
300 Объявляет — FVirtualShadowMapHandle VirtualShadowMapHandle = FVirtualShadowMapHandle::MakeFromId(VirtualShadowMapId);
301 Объявляет — const uint LightType = Light.SpotAngles.x > -2.0f ? LIGHT_TYPE_SPOT : LIGHT_TYPE_POINT;
303 Объявляет — const float3 ToLight = Light.TranslatedWorldPosition - TranslatedWorldPosition;
304 Объявляет — const float3 ConeAxis = normalize(ToLight);
305 Объявляет — const float DistToLight = length(ToLight);
306 Объявляет — const float ConeSin = Light.SourceRadius / DistToLight;
308 Объявляет — FVirtualShadowMapSampleResult Result = InitVirtualShadowMapSampleResult();
309 Записывает в Result.bValid значение true
310 Записывает в Result.ShadowFactor значение 0.0f
312 Объявляет — FVirtualShadowMapHandle OffsetVirtualShadowMapHandle = VirtualShadowMapHandle;
313 Если (LightType == LIGHT_TYPE_POINT)
315   Записывает в OffsetVirtualShadowMapHandle значение OffsetVirtualShadowMapHandle.MakeOffset(VirtualShadowMapGetCubeFace(-ToLight))
320 Объявляет — FVirtualShadowMapProjectionShaderData ProjectionData = GetVirtualShadowMapProjectionData(OffsetVirtualShadowMapHandle);
321 Объявляет — const float3 PrimaryToShadowTranslation = DFFastLocalSubtractDemote(ProjectionData.PreViewTranslation, PrimaryView.PreViewTranslation);
322 Объявляет — const float3 ShadowTranslatedWorld = TranslatedWorldPosition + PrimaryToShadowTranslation;
324 Объявляет — const float2 DepthSlopeUV = ComputeDepthSlopeLocalUV(OffsetVirtualShadowMapHandle, ShadowTranslatedWorld, WorldNormal);
326 Объявляет — const float ShadowResolutionScale = ComputeShadowResolutionScale(ProjectionData, SceneDepth);
329 Объявляет — const float ShadowDepthFunctionScale = abs(ProjectionData.ShadowViewToClipMatrix._43 / length2(ToLight));
331 Объявляет — const float DitherScale = (Settings.TexelDitherScale * ProjectionData.TexelDitherScale) * ShadowResolutionScale;
332 Объявляет — const float MaxDitherSlope = VirtualShadowMap.SMRTMaxSlopeBiasLocal * DitherScale;
333 Объявляет — const float MaxDepthBias = VirtualShadowMap.SMRTMaxSlopeBiasLocal * ShadowResolutionScale * ShadowDepthFunctionScale;
339 Объявляет — const float3x3 ConeTangentToWorldMatrix = GetTangentBasis(ConeAxis);
340 Объявляет — const float3 NormalPlaneTangent = mul(ConeTangentToWorldMatrix, WorldNormal);
341 Объявляет — const float2 DepthSlopeTangent = -NormalPlaneTangent.xy / NormalPlaneTangent.z;
344 Объявляет — uint SamplesPerRay = Settings.SamplesPerRay;
345 Если (ConeSin == 0.0f)
347   Записывает в SamplesPerRay значение 0
356 Объявляет — uint MipLevel = VirtualShadowMapGetMipLevelLocalFromReceiver(ProjectionData, ShadowTranslatedWorld, SceneDepth);
358 Объявляет — uint i = 0;
359 Объявляет — uint RayMissCount = 0;
360 Объявляет — float StepOffset = Noise;
361 Объявляет — float OccluderDistanceSum = 0.0f;
362 Объявляет — float MaxOccluderDistance = -1.0f;
363 Объявляет — const uint MaxRayCount = Settings.RayCount;
364 Цикл — for( ; i < MaxRayCount; i++ )
366   Объявляет — float4 RandSample = VirtualShadowMapGetRandomSample(PixelPos, View.StateFrameIndex, i, MaxRayCount);
368   Объявляет — float2 LightUV = UniformSampleDiskConcentricApprox( RandSample.xy ).xy;
369   Обновляет LightUV операцией *= с ConeSin
370   Объявляет — float SinTheta2 = dot(LightUV, LightUV);
371   Объявляет — float CosTheta = sqrt(1.0f - SinTheta2);
372   Объявляет — float3 Dir = mul(float3(LightUV, CosTheta), ConeTangentToWorldMatrix);
374   Объявляет — float3 RayStartWithDither = ShadowTranslatedWorld;
376   Если (DitherScale > 0.0f)
379     Объявляет — float2 RandomOffset = (RandSample.zw - 0.5f) * DitherScale;
380     Объявляет — float OffsetZ = min(MaxDitherSlope, 2.0f * max(0.0f, dot(DepthSlopeTangent, RandomOffset)));
381     Объявляет — float3 Offset = mul(float3(RandomOffset, OffsetZ), ConeTangentToWorldMatrix);
382     Обновляет RayStartWithDither операцией += с Offset
385   Объявляет — float ClampedEnd = DistToLight * VirtualShadowMapGetClampedRayDistanceScaleLocal(CosTheta);
386   Объявляет — float Start = min(RayStartOffset, ClampedEnd - 1e-6f);
388   Объявляет — float3 RayStart = RayStartWithDither + Dir * Start;
389   Объявляет — float3 RayEnd = RayStartWithDither + Dir * ClampedEnd;
391   Объявляет — float DepthBias = 0.0f;
392   Если (MaxDepthBias > 0.0f)
395     Записывает в DepthBias значение min(MaxDepthBias, ComputeOptimalSlopeBiasLocal(OffsetVirtualShadowMapHandle, RayStart, DepthSlopeUV))
398   Объявляет — FSMRTResult SMRTResult;
399   Объявляет — FSMRTSingleRayState RayState;
400   Если ( LightType == LIGHT_TYPE_SPOT )
402     Записывает в SMRTResult значение ShadowRayCastSpotLight( VirtualShadowMapHandle, RayStart, RayEnd, DepthBias, MipLevel, SamplesPerRay, StepOffset, Settings.ExtrapolateMaxSlope, RayState)
413   Иначе
415     Записывает в SMRTResult значение ShadowRayCastPointLight( VirtualShadowMapHandle, RayStart, RayEnd, DepthBias, MipLevel, SamplesPerRay, StepOffset, Settings.ExtrapolateMaxSlope, RayState)
427   Если (SMRTResult.bValidHit)
430     Объявляет — float ReceiverDistance = length(RayStart);
431     Объявляет — float OccluderDistance = ComputeOccluderDistancePerspective( // Re-fetch this here to avoid reg pressure GetVirtualShadowMapProjectionData(RayState.VirtualShadowMapHandle).ShadowViewToClipMatrix, SMRTResult.HitDepth, saturate(RayState.RayStartUVz.z), ReceiverDistance);
438     Обновляет OccluderDistanceSum операцией += с OccluderDistance
439     Записывает в MaxOccluderDistance значение max(MaxOccluderDistance, OccluderDistance)
441   Иначе
443     Операция — ++RayMissCount
447   Записывает в Result.ClipmapOrMipLevel значение RayState.MipLevel
448   Записывает в Result.VirtualTexelAddress значение RayState.VirtualTexelAddress
449   Записывает в Result.PhysicalTexelAddress значение RayState.PhysicalTexelAddress
451   Если (MaxRayCount > 1 && Settings.AdaptiveRayCount > 0)
454     Если ( i == 0 )
456       Объявляет — bool bHit = SMRTResult.bValidHit;
459       Объявляет — bool bAllLanesMiss = WaveActiveAllTrue( !bHit );
460       Если ( bAllLanesMiss )
462         Выходит из ближайшего цикла или switch — break;
465     Иначе
465       Если ( i >= Settings.AdaptiveRayCount)
468         Объявляет — bool bAllLanesHit = WaveActiveAllTrue( RayMissCount == 0 );
469         Если ( bAllLanesHit )
471           Выходит из ближайшего цикла или switch — break;
476   Объявляет — uint Seed = asuint( StepOffset );
477   Записывает в StepOffset значение ( EvolveSobolSeed( Seed ) >> 8 ) * 5.96046447754e-08
479 Объявляет — uint RayCount = min(i + 1, MaxRayCount);
481 Объявляет — float OccluderDistance = (OccluderDistanceSum / float(max(1, RayCount - RayMissCount)));
484 Записывает в Result.ShadowFactor значение float(RayMissCount) / float(RayCount)
485 Записывает в Result.RayCount значение RayCount
486 Записывает в Result.OccluderDistance значение OccluderDistance
488 Возвращает Result
```

<a id="sym-930520"></a>

## GenerateRayLocalLight

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionSpot.ush, строка 492 · function

```
bool GenerateRayLocalLight(FLightShaderParameters Light,uint2 PixelPos,float3 TranslatedWorldPosition,float3 WorldNormal,uint RayIndex,uint RayCount,inout float3 OutRayStart,inout float3 OutRayEnd)
```

AST · строки 492–523

```
502 Объявляет — const float3 ToLight = Light.TranslatedWorldPosition - TranslatedWorldPosition;
503 Объявляет — const float3 ConeAxis = normalize(ToLight);
504 Объявляет — const float DistToLight = length(ToLight);
505 Объявляет — const float ConeSin = Light.SourceRadius / DistToLight;
507 Объявляет — bool bBackface = IsBackfaceToLocalLight(ToLight, WorldNormal, Light.SourceRadius);
508 Если (!bBackface)
510   Объявляет — float2 E = VirtualShadowMapGetRandomSample(PixelPos, View.StateFrameIndex, RayIndex, RayCount).xy;
511   Объявляет — float2 LightUV = UniformSampleDiskConcentricApprox(E);
512   Обновляет LightUV операцией *= с ConeSin
513   Объявляет — float SinTheta2 = dot(LightUV, LightUV);
514   Объявляет — float CosTheta = sqrt(1 - SinTheta2);
515   Объявляет — float3 Dir = TangentToWorld(float3(LightUV, CosTheta), ConeAxis);
517   Объявляет — float ClampedLength = DistToLight * VirtualShadowMapGetClampedRayDistanceScaleLocal(CosTheta);
519   Записывает в OutRayStart значение TranslatedWorldPosition
520   Записывает в OutRayEnd значение TranslatedWorldPosition + Dir * ClampedLength
522 Возвращает !bBackface
```

<a id="sym-930521"></a>

## DecodeVirtualShadowMapProjectionData

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionStructs.ush, строка 58 · function

```
FVirtualShadowMapProjectionShaderData DecodeVirtualShadowMapProjectionData(ByteAddressBuffer ProjectionData,FVirtualShadowMapHandle VirtualShadowMapHandle)
```

AST · строки 58–131

```
60 Объявляет — FVirtualShadowMapProjectionShaderData Result;
61 Записывает в Result.VirtualShadowMapHandle значение VirtualShadowMapHandle
63 Объявляет — const uint VSMOffset = VirtualShadowMapHandle.GetDataIndex() * VSM_PSD_STRIDE;
64 Объявляет — uint CurrentLoadOffset = VSMOffset;
65 Вызывает LoadAndIncrementOffset(Result.ShadowViewToClipMatrix, ProjectionData, CurrentLoadOffset)
66 Вызывает LoadAndIncrementOffset(Result.TranslatedWorldToShadowUVMatrix, ProjectionData, CurrentLoadOffset)
67 Вызывает LoadAndIncrementOffset(Result.ShadowUVToTranslatedWorldMatrix, ProjectionData, CurrentLoadOffset)
68 Вызывает LoadAndIncrementOffset(Result.TranslatedWorldToShadowUVNormalMatrix, ProjectionData, CurrentLoadOffset)
72 Вызывает LoadAndIncrementOffset(Result.LightDirection, ProjectionData, CurrentLoadOffset)
73 Вызывает LoadAndIncrementOffset(Result.LightType, ProjectionData, CurrentLoadOffset)
74 Вызывает checkSlow(VSM_PSD_OFFSET_LIGHT_TYPE == (CurrentLoadOffset - VSMOffset))
76 Объявляет — float3 PreViewTranslationHigh;
77 Вызывает LoadAndIncrementOffset(PreViewTranslationHigh, ProjectionData, CurrentLoadOffset)
78 Вызывает LoadAndIncrementOffset(Result.LightRadius, ProjectionData, CurrentLoadOffset)
80 Объявляет — float3 PreViewTranslationLow;
81 Вызывает LoadAndIncrementOffset(PreViewTranslationLow, ProjectionData, CurrentLoadOffset)
82 Вызывает checkSlow(VSM_PSD_OFFSET_RESOLUTION_LOD_BIAS == (CurrentLoadOffset - VSMOffset))
83 Вызывает LoadAndIncrementOffset(Result.ResolutionLodBias, ProjectionData, CurrentLoadOffset)
85 Вызывает LoadAndIncrementOffset(Result.ClipmapWorldOriginOffset, ProjectionData, CurrentLoadOffset)
86 Вызывает LoadAndIncrementOffset(Result.LightSourceRadius, ProjectionData, CurrentLoadOffset)
88 Вызывает LoadAndIncrementOffset(Result.ClipmapCornerRelativeOffset, ProjectionData, CurrentLoadOffset)
90 Объявляет — uint ClipmapLevel_ClipmapLevelCountRemaining = 0;
91 Вызывает LoadAndIncrementOffset(ClipmapLevel_ClipmapLevelCountRemaining, ProjectionData, CurrentLoadOffset)
92 Если (int(ClipmapLevel_ClipmapLevelCountRemaining) != -1)
94   Записывает в Result.ClipmapLevel значение int(ClipmapLevel_ClipmapLevelCountRemaining >> 16u) - VSM_PACKED_CLIP_LEVEL_BIAS
95   Записывает в Result.ClipmapLevelCountRemaining значение int(ClipmapLevel_ClipmapLevelCountRemaining & 0xFFu)
96   Записывает в Result.ClipmapLevelIndex значение (ClipmapLevel_ClipmapLevelCountRemaining >> 8u) & 0xFFu
98 Иначе
100   Записывает в Result.ClipmapLevel значение VSM_PACKED_CLIP_LEVEL_BIAS
101   Записывает в Result.ClipmapLevelCountRemaining значение -1
102   Записывает в Result.ClipmapLevelIndex значение 0
104 Объявляет — uint PackedCullingViewId;
105 Вызывает LoadAndIncrementOffset(PackedCullingViewId, ProjectionData, CurrentLoadOffset)
107 Записывает в Result.SceneRendererPrimaryViewId значение int(PackedCullingViewId >> 16u) - 1
108 Записывает в Result.PersistentViewId значение int(PackedCullingViewId & 0xFFFFu) - 1
110 Вызывает LoadAndIncrementOffset(Result.Flags, ProjectionData, CurrentLoadOffset)
111 Вызывает LoadAndIncrementOffset(Result.ClipmapLevelWPODistanceDisabledThresholdSquared, ProjectionData, CurrentLoadOffset)
113 Вызывает LoadAndIncrementOffset(Result.TexelDitherScale, ProjectionData, CurrentLoadOffset)
114 Вызывает LoadAndIncrementOffset(Result.MinMipLevel, ProjectionData, CurrentLoadOffset)
116 Вызывает LoadAndIncrementOffset(Result.LightId, ProjectionData, CurrentLoadOffset)
118 Вызывает LoadAndIncrementOffset(Result.DynamicDepthCullRange, ProjectionData, CurrentLoadOffset)
121 Записывает в Result.PreViewTranslation значение MakeDFVector3(PreViewTranslationHigh, PreViewTranslationLow)
123 Записывает в Result.bUnCached значение (Result.Flags & VSM_PROJ_FLAG_UNCACHED) != 0u
124 Записывает в Result.bUnreferenced значение (Result.Flags & VSM_PROJ_FLAG_UNREFERENCED) != 0u
125 Записывает в Result.bIsCoarseClipLevel значение (Result.Flags & VSM_PROJ_FLAG_IS_COARSE_CLIP_LEVEL) != 0u
126 Записывает в Result.bHasPrefilteredDistant значение (Result.Flags & VSM_PROJ_FLAG_HAS_PREFILTERED_DISTANT) != 0U
127 Записывает в Result.bUseReceiverMask значение (Result.Flags & VSM_PROJ_FLAG_USE_RECEIVER_MASK) != 0u
128 Записывает в Result.bForceCacheDynamicCoarse значение (Result.Flags & VSM_PROJ_FLAG_FORCE_CACHE_DYNAMIC_COARSE) != 0
130 Возвращает Result
```

<a id="sym-930522"></a>

## GetVirtualShadowMapProjectionData

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionStructs.ush, строка 133 · function

```
FVirtualShadowMapProjectionShaderData GetVirtualShadowMapProjectionData(FVirtualShadowMapHandle VirtualShadowMapHandle)
```

Возвращает результат DecodeVirtualShadowMapProjectionData с аргументами VirtualShadowMap.ProjectionData, VirtualShadowMapHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает DecodeVirtualShadowMapProjectionData(VirtualShadowMap.ProjectionData, VirtualShadowMapHandle)
```

<a id="sym-930523"></a>

## GetVirtualShadowMapProjectionData

Shaders/Private/VirtualShadowMaps/VirtualShadowMapProjectionStructs.ush, строка 138 · function

```
FVirtualShadowMapProjectionShaderData GetVirtualShadowMapProjectionData(FVirtualShadowMapHandle VirtualShadowMapHandle,ByteAddressBuffer ProjectionDataBuffer)
```

Возвращает результат DecodeVirtualShadowMapProjectionData с аргументами ProjectionDataBuffer, VirtualShadowMapHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает DecodeVirtualShadowMapProjectionData(ProjectionDataBuffer, VirtualShadowMapHandle)
```

<a id="sym-930524"></a>

## InitSMRTSample

Shaders/Private/VirtualShadowMaps/VirtualShadowMapSMRTCommon.ush, строка 21 · function

```
FSMRTSample InitSMRTSample()
```

AST · строки 21–30

```
23 Объявляет — FSMRTSample Result;
24 Записывает в Result.bValid значение false
25 Записывает в Result.SampleDepth значение 0
26 Записывает в Result.ReferenceDepth значение 0
27 Записывает в Result.ExtrapolateSlope значение 0
28 Записывает в Result.bResetExtrapolation значение false
29 Возвращает Result
```

<a id="sym-930525"></a>

## R2Sequence

Shaders/Private/VirtualShadowMaps/VirtualShadowMapSMRTCommon.ush, строка 39 · function

```
float2 R2Sequence(int n)
```

AST · строки 39–42

```
41 Возвращает frac(float(n) * float2(0.754877669f, 0.569840296f))
```

<a id="sym-930526"></a>

## VirtualShadowMapGetRandomSample

Shaders/Private/VirtualShadowMaps/VirtualShadowMapSMRTCommon.ush, строка 44 · function

```
float4 VirtualShadowMapGetRandomSample(uint2 PixelPos,uint TimeIndex,uint SampleIndex,uint MaxSampleCount)
```

AST · строки 44–65

```
50 Ветка препроцессора — #if 1
53   Объявляет — int2 Offset1 = int2(R2Sequence(SampleIndex) * BlueNoise.Dimensions.xy);
54   Объявляет — int2 Offset2 = int2(R2Sequence(SampleIndex + MaxSampleCount) * BlueNoise.Dimensions.xy);
55   Объявляет — float4 RandomSample;
56   Записывает в RandomSample.xy значение BlueNoiseVec2(PixelPos + Offset1, TimeIndex)
57   Записывает в RandomSample.zw значение BlueNoiseVec2(PixelPos + Offset2, TimeIndex)
58   Возвращает RandomSample
60   Ветка препроцессора — #else
62     Возвращает RandomSequenceCreate(uint3(PixelPos, TimeIndex), SampleIndex, MaxSampleCount).Get4D()
```

<a id="sym-930527"></a>

## GetSMRTTraceSettingsDirectional

Shaders/Private/VirtualShadowMaps/VirtualShadowMapSMRTCommon.ush, строка 77 · function

```
FSMRTTraceSettings GetSMRTTraceSettingsDirectional()
```

AST · строки 77–86

```
79 Объявляет — FSMRTTraceSettings Settings;
80 Записывает в Settings.AdaptiveRayCount значение VirtualShadowMap.SMRTAdaptiveRayCount
81 Записывает в Settings.RayCount значение VirtualShadowMap.SMRTRayCountDirectional
82 Записывает в Settings.SamplesPerRay значение VirtualShadowMap.SMRTSamplesPerRayDirectional
83 Записывает в Settings.ExtrapolateMaxSlope значение VirtualShadowMap.SMRTExtrapolateMaxSlopeDirectional
84 Записывает в Settings.TexelDitherScale значение VirtualShadowMap.SMRTTexelDitherScaleDirectional
85 Возвращает Settings
```

<a id="sym-930528"></a>

## GetSMRTTraceSettingsLocal

Shaders/Private/VirtualShadowMaps/VirtualShadowMapSMRTCommon.ush, строка 88 · function

```
FSMRTTraceSettings GetSMRTTraceSettingsLocal()
```

AST · строки 88–97

```
90 Объявляет — FSMRTTraceSettings Settings;
91 Записывает в Settings.AdaptiveRayCount значение VirtualShadowMap.SMRTAdaptiveRayCount
92 Записывает в Settings.RayCount значение VirtualShadowMap.SMRTRayCountLocal
93 Записывает в Settings.SamplesPerRay значение VirtualShadowMap.SMRTSamplesPerRayLocal
94 Записывает в Settings.ExtrapolateMaxSlope значение VirtualShadowMap.SMRTExtrapolateMaxSlopeLocal
95 Записывает в Settings.TexelDitherScale значение VirtualShadowMap.SMRTTexelDitherScaleLocal
96 Возвращает Settings
```

<a id="sym-930529"></a>

## SMRTRayCast

Shaders/Private/VirtualShadowMaps/VirtualShadowMapSMRTTemplate.ush, строка 26 · function

```
FSMRTResult SMRTRayCast(inout SMRT_TEMPLATE_RAY_STRUCT RayState,int NumSteps,float StepOffset)
```

AST с фрагментами · строки 26–141

```
35 Объявляет — const float DepthHistoryNotSet = -10000.0f;
36 Объявляет — float DepthHistory = DepthHistoryNotSet;
38 Объявляет — float DepthHistoryTime = -1.0f;
39 Объявляет — float DepthSlope = 0;
41 Объявляет — const float TimeScale = -1.0f / NumSteps;
42 Объявляет — const float TimeBias = 1.0f + ( 1.0 - StepOffset ) * TimeScale;
46 Объявляет — float PrevReferenceDepth = -1;
48 Объявляет — bool bValidHit = false;
49 Объявляет — float SlopeScale = 1;
50 Ветка препроцессора — #if UBERSHADER
51   Записывает в NumSteps значение SMRTSamplePerRay
52   Записывает в SlopeScale значение bSMRTExtrapolateSlope ? 1 : 0
53   Ветка препроцессора — #elif SMRT_TEMPLATE_STATIC_SAMPLES_PER_RAY >= 0
54     Записывает в NumSteps значение SMRT_TEMPLATE_STATIC_SAMPLES_PER_RAY
55   Фрагмент с неоднозначным синтаксисом — UNROLL
57 Цикл — for (int i = 0; i <= NumSteps; i++)
59   Объявляет — const float SampleTime = ( i == NumSteps ) ? 0 : Pow2( TimeScale * i + TimeBias );
61   Объявляет — FSMRTSample Sample = SMRTFindSample(RayState, SampleTime);
62   Объявляет — const float ReferenceDepth = Sample.ReferenceDepth;
64   Если (Sample.bResetExtrapolation)
66     Записывает в DepthSlope значение Sample.ExtrapolateSlope
69   Если (Sample.bValid)
71     Объявляет — const float SampleDepth = Sample.SampleDepth;
72     Если (DepthHistory == DepthHistoryNotSet)
75       Записывает в DepthHistory значение SampleDepth
76       Записывает в DepthHistoryTime значение SampleTime
77       Если (SampleDepth > ReferenceDepth)
79         Объявляет — FSMRTResult Result;
80         Записывает в Result.bValidHit значение true
81         Записывает в Result.HitDepth значение SampleDepth
82         Возвращает Result
85     Иначе
87       Объявляет — const float DeltaReferenceDepth = ReferenceDepth - PrevReferenceDepth;
91       Объявляет — const float EpsScale = 1.05f;
92       Объявляет — const float CompareTolerance = abs(DeltaReferenceDepth) * EpsScale;
94       Объявляет — const bool bBehind = (SampleDepth - ReferenceDepth) > CompareTolerance;
95       Объявляет — float DepthForComparison = SampleDepth;
97       Объявляет — float DeltaHistoryTime = SampleTime - DepthHistoryTime;
99       Если (bBehind)
101         Ветка препроцессора — #if SMRT_EXTRAPOLATE_SLOPE
102           Записывает в DepthForComparison значение SlopeScale * DepthSlope * DeltaHistoryTime + DepthHistory
103           Ветка препроцессора — #else
104             Записывает в DepthForComparison значение DepthHistory
107       Иначе
109         Если (SampleDepth != DepthHistory)
112           Объявляет — const float SlopeClamp = Sample.ExtrapolateSlope;
113           Записывает в DepthSlope значение (SampleDepth - DepthHistory) / DeltaHistoryTime
114           Записывает в DepthSlope значение clamp(DepthSlope, -SlopeClamp, SlopeClamp)
116           Записывает в DepthHistory значение SampleDepth
117           Записывает в DepthHistoryTime значение SampleTime
121       Объявляет — float DepthDiff = ReferenceDepth - DepthForComparison;
122       Объявляет — float HalfCompareTolerance = 0.5 * CompareTolerance;
123       Объявляет — bool bHit = abs(DepthDiff + HalfCompareTolerance) < HalfCompareTolerance;
124       Если (bHit)
126         Объявляет — FSMRTResult Result;
127         Записывает в Result.bValidHit значение true
128         Записывает в Result.HitDepth значение DepthForComparison
129         Возвращает Result
133     Записывает в PrevReferenceDepth значение ReferenceDepth
137 Объявляет — FSMRTResult Result;
138 Записывает в Result.bValidHit значение false
139 Записывает в Result.HitDepth значение -1.0f
140 Возвращает Result
```

<a id="sym-930530"></a>

## VirtualShadowMapScreenRayCast

Shaders/Private/VirtualShadowMaps/VirtualShadowMapScreenRayTrace.ush, строка 12 · function

```
float VirtualShadowMapScreenRayCast(float3 RayOriginTranslatedWorld,float3 RayDirection,float RayLength,float Dither)
```

AST с фрагментами · строки 12–61

```
18 Объявляет — float4 RayStartClip = mul(float4(RayOriginTranslatedWorld, 1), View.TranslatedWorldToClip);
19 Объявляет — float4 RayDirClip = mul(float4(RayDirection * RayLength, 0), View.TranslatedWorldToClip);
20 Объявляет — float4 RayEndClip = RayStartClip + RayDirClip;
22 Объявляет — float3 RayStartScreen = RayStartClip.xyz / RayStartClip.w;
23 Объявляет — float3 RayEndScreen = RayEndClip.xyz / RayEndClip.w;
25 Объявляет — float3 RayStepScreen = RayEndScreen - RayStartScreen;
27 Объявляет — float3 RayStartUVz = float3(RayStartScreen.xy * View.ScreenPositionScaleBias.xy + View.ScreenPositionScaleBias.wz, RayStartScreen.z);
28 Объявляет — float3 RayStepUVz = float3(RayStepScreen.xy * View.ScreenPositionScaleBias.xy, RayStepScreen.z);
30 Объявляет — float4 RayDepthClip = RayStartClip + mul(float4(0, 0, RayLength, 0), View.ViewToClip);
31 Объявляет — float3 RayDepthScreen = RayDepthClip.xyz / RayDepthClip.w;
33 Объявляет — const int Steps = SCREEN_RAY_SAMPLES;
34 Объявляет — float StepOffset = Dither - 0.5f;
35 Объявляет — const float Step = 1.0 / Steps;
36 Объявляет — float SampleTime = StepOffset * Step + Step;
38 Объявляет — const float StartDepth = SceneTexturesStruct.SceneDepthTexture.SampleLevel(SceneTexturesStruct_SceneDepthTextureSampler, RayStartUVz.xy, 0).r;
40 Объявляет — UNROLL for (int i = 0;
41 Операция — i < Steps
41 Фрагмент с неоднозначным синтаксисом — i++)
43 Объявляет — float3 SampleUVz = RayStartUVz + RayStepUVz * SampleTime;
44 Объявляет — float SampleDepth = SceneTexturesStruct.SceneDepthTexture.SampleLevel(SceneTexturesStruct_SceneDepthTextureSampler, SampleUVz.xy, 0).r;
47 Если (SampleDepth != StartDepth)
49   Если (SampleUVz.z < SampleDepth)
52     Возвращает RayLength * max(0.0, SampleTime - 1.5f * Step)
56 Обновляет SampleTime операцией += с Step
60 Возвращает RayLength
```

<a id="sym-930531"></a>

## GetBoundsVertexTWSPosition

Shaders/Private/VirtualShadowMaps/VirtualShadowMapShadowCasterBounds.usf, строка 22 · function

```
float3 GetBoundsVertexTWSPosition(float3 CubeVertex,in FInstanceSceneData InstanceData)
```

AST · строки 22–27

```
24 Объявляет — float3 LocalPosition = (CubeVertex * InstanceData.LocalBoundsExtent * InstanceData.DeterminantSign) + InstanceData.LocalBoundsCenter;
25 Объявляет — float4 WorldPosition = DFTransformLocalToTranslatedWorld(LocalPosition, InstanceData.LocalToWorld, ResolvedView.PreViewTranslation);
26 Возвращает WorldPosition.xyz
```

<a id="sym-930532"></a>

## ComputeDepthMask

Shaders/Private/VirtualShadowMaps/VirtualShadowMapShadowCasterBounds.usf, строка 76 · function

```
float ComputeDepthMask(float DeviceZA,float DeviceZB,float Fade=1e-5)
```

AST · строки 76–79

```
78 Возвращает saturate(1.0f - (DeviceZA - DeviceZB) / Fade)
```

<a id="sym-930533"></a>

## FindMajorComponent

Shaders/Private/VirtualShadowMaps/VirtualShadowMapShadowCasterBounds.usf, строка 82 · function

```
float3 FindMajorComponent(float3 InPosition)
```

AST · строки 82–92

```
84 Объявляет — float3 A = abs(InPosition);
86 Объявляет — uint Index = (A.y > A.x) ? 1 : 0;
87 Объявляет — uint IndexOfMaxComponent = (A.z > A[Index]) ? 2 : Index;
89 Объявляет — float3 Result = 0;
90 Записывает в Result[IndexOfMaxComponent] значение InPosition[IndexOfMaxComponent] > 0 ? 1 : -1
91 Возвращает Result
```

<a id="sym-930534"></a>

## ProjectOntoNearestCubeEdge

Shaders/Private/VirtualShadowMaps/VirtualShadowMapShadowCasterBounds.usf, строка 95 · function

```
float3 ProjectOntoNearestCubeEdge(float3 InPosition)
```

AST · строки 95–106

```
97 Объявляет — float3 UnitLocalPos = InPosition * 0.5 + 0.5;
98 Объявляет — float3 AbsLocalPos = abs(InPosition);
100 Объявляет — float3 Edge = 0;
101 Если (AbsLocalPos.x < AbsLocalPos.y && AbsLocalPos.x < AbsLocalPos.z)
101   Записывает в Edge значение float3(UnitLocalPos.x, round(UnitLocalPos.y), round(UnitLocalPos.z))
102 Иначе
102   Если (AbsLocalPos.y < AbsLocalPos.x && AbsLocalPos.y < AbsLocalPos.z)
102     Записывает в Edge значение float3(round(UnitLocalPos.x), UnitLocalPos.y, round(UnitLocalPos.z))
103   Иначе
103     Записывает в Edge значение float3(round(UnitLocalPos.x), round(UnitLocalPos.y), UnitLocalPos.z)
104 Записывает в Edge значение Edge * 2 - 1
105 Возвращает Edge
```

<a id="sym-930535"></a>

## LinStep

Shaders/Private/VirtualShadowMaps/VirtualShadowMapShadowCasterBounds.usf, строка 108 · function

```
float LinStep(float E0,float E1,float Value)
```

AST · строки 108–111

```
110 Возвращает clamp((Value - E0) / (E1 - E0), 0.0f, 1.0f)
```

<a id="sym-930536"></a>

## SCREEN_PASS_TEXTURE_VIEWPORT

Shaders/Private/VirtualShadowMaps/VirtualShadowMapShadowCasterColor.usf, строка 12 · prototype

```
DebugAuxTextureViewport SCREEN_PASS_TEXTURE_VIEWPORT(SceneColorTextureViewport)
```

[Одноимённые определения макроса](macros.md#macro-1765)

<a id="sym-930537"></a>

## StatsBufferWrite

Shaders/Private/VirtualShadowMaps/VirtualShadowMapStats.ush, строка 20 · function

```
void StatsBufferWrite(uint Index,uint Value,bool bWriteEnabled=VSM_GENERATE_STATS)
```

AST · строки 20–26

```
22 Если (bWriteEnabled)
24   Записывает в OutStatsBuffer[Index] значение Value
```

<a id="sym-930538"></a>

## StatsBufferInterlockedAdd

Shaders/Private/VirtualShadowMaps/VirtualShadowMapStats.ush, строка 28 · function

```
void StatsBufferInterlockedAdd(uint Index,uint Value,bool bWriteEnabled=VSM_GENERATE_STATS)
```

AST · строки 28–34

```
30 Если (bWriteEnabled)
32   Вызывает InterlockedAdd(OutStatsBuffer[Index], Value)
```

<a id="sym-930539"></a>

## StatsBufferInterlockedInc

Shaders/Private/VirtualShadowMaps/VirtualShadowMapStats.ush, строка 36 · function

```
void StatsBufferInterlockedInc(uint Index,bool bWriteEnabled=VSM_GENERATE_STATS)
```

AST · строки 36–42

```
38 Если (bWriteEnabled)
40   Вызывает WaveInterlockedAddScalar(OutStatsBuffer[Index], 1U)
```

<a id="sym-930540"></a>

## StatsBufferInterlockedEnableFlags

Shaders/Private/VirtualShadowMaps/VirtualShadowMapStats.ush, строка 44 · function

```
void StatsBufferInterlockedEnableFlags(uint Index,uint Flags,bool bEnabled,bool bWriteEnabled=VSM_GENERATE_STATS)
```

AST · строки 44–53

```
46 Если (bWriteEnabled)
48   Если (bEnabled)
50     Вызывает WaveInterlockedOr(OutStatsBuffer[Index], Flags * (uint)bEnabled)
```

<a id="sym-930541"></a>

## InterlockedMax

Shaders/Private/VirtualShadowMaps/VirtualShadowMapThrottle.usf, строка 57 · prototype

```
InterlockedMax(OutThrottleBuffer[VSM_TB_HEADER_MAX_HW_CLUSTERS],ClustersHW)
```

Вхождение вызова · строки 57–57

```
57 В теле другой функции вызывается InterlockedMax(OutThrottleBuffer[VSM_TB_HEADER_MAX_HW_CLUSTERS], ClustersHW). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930542"></a>

## InterlockedMax

Shaders/Private/VirtualShadowMaps/VirtualShadowMapThrottle.usf, строка 58 · prototype

```
InterlockedMax(OutThrottleBuffer[VSM_TB_HEADER_MAX_SW_CLUSTERS],ClustersSW)
```

Вхождение вызова · строки 58–58

```
58 В теле другой функции вызывается InterlockedMax(OutThrottleBuffer[VSM_TB_HEADER_MAX_SW_CLUSTERS], ClustersSW). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930543"></a>

## CalculateCostHeuristic

Shaders/Private/VirtualShadowMaps/VirtualShadowMapThrottle.usf, строка 63 · function

```
float CalculateCostHeuristic(const float NaniteClustersHW,const float NaniteClustersSW)
```

AST · строки 63–67

```
66 Возвращает 0.00012176f * NaniteClustersHW + 0.00002700f * NaniteClustersSW
```

<a id="sym-930544"></a>

## ApplyResolutionLODBias

Shaders/Private/VirtualShadowMaps/VirtualShadowMapThrottle.usf, строка 69 · function

```
void ApplyResolutionLODBias(RWByteAddressBuffer ProjectionData,FVirtualShadowMapHandle VirtualShadowMapHandle,float ExtraBias)
```

AST · строки 69–82

```
71 Объявляет — FVirtualShadowMapProjectionShaderData Data;
74 Объявляет — uint Offset = VirtualShadowMapHandle.GetDataIndex() * VSM_PSD_STRIDE + VSM_PSD_OFFSET_RESOLUTION_LOD_BIAS;
75 Записывает в Data.ResolutionLodBias значение asfloat(ProjectionData.Load(Offset))
78 Обновляет Data.ResolutionLodBias операцией += с ExtraBias
81 Вызывает ProjectionData.Store(Offset, asuint(Data.ResolutionLodBias))
```

<a id="sym-930545"></a>

## GetLightType

Shaders/Private/VirtualShadowMaps/VirtualShadowMapThrottle.usf, строка 84 · function

```
uint GetLightType(RWByteAddressBuffer ProjectionData,FVirtualShadowMapHandle VirtualShadowMapHandle)
```

AST · строки 84–88

```
86 Объявляет — uint Offset = VirtualShadowMapHandle.GetDataIndex() * VSM_PSD_STRIDE + VSM_PSD_OFFSET_LIGHT_TYPE;
87 Возвращает ProjectionData.Load(Offset)
```

<a id="sym-930546"></a>

## ApplyResolutionLODBias

Shaders/Private/VirtualShadowMaps/VirtualShadowMapThrottle.usf, строка 158 · prototype

```
ApplyResolutionLODBias(InOutProjectionData,VSMHandle,ExtraBias)
```

Вхождение вызова · строки 158–158

```
158 В теле другой функции вызывается ApplyResolutionLODBias(InOutProjectionData, VSMHandle, ExtraBias). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930547"></a>

## GetSubsurfaceOpacityFromGbuffer

Shaders/Private/VirtualShadowMaps/VirtualShadowMapTransmissionCommon.ush, строка 18 · function

```
FSubsurfaceOpacityMFP GetSubsurfaceOpacityFromGbuffer(uint2 PixelPos)
```

AST с фрагментами · строки 18–80

```
20 Объявляет — FSubsurfaceOpacityMFP SubsurfaceOpacityMFP = GetInitialisedSubsurfaceOpacityMFP();
22 Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1
24   Объявляет — FSubstrateSubsurfaceData LoadStrat = SubstrateLoadSubsurfaceData(Substrate.MaterialTextureArray, Substrate.FirstSliceStoringSubstrateSSSData, PixelPos);
26   Объявляет — const uint SSSType = SubstrateSubSurfaceHeaderGetSSSType(LoadStrat.Header);
28   Ветка препроцессора — #if SUBSTRATE_ENABLED
29     Если (SSSType == SSS_TYPE_TRANSMITTANCE_SHADOW)
31       Записывает в SubsurfaceOpacityMFP.bDataIsOpacity значение true
32       Записывает в SubsurfaceOpacityMFP.Data значение 0
34       Объявляет — const float3 MFPcm = SubstrateSubSurfaceHeaderGetTransmittanceShadowMFPInMeters(LoadStrat.Header) * METER_TO_CENTIMETER;
35       Записывает в SubsurfaceOpacityMFP.Density значение 1.0f / max(0.000001f, MFPcm.x)
37     Фрагмент с неоднозначным синтаксисом — else
39   Если (SSSType != SSS_TYPE_NONE)
42     Записывает в SubsurfaceOpacityMFP значение SubstrateGetSubsurfaceOpacityMFP(LoadStrat.Header, false /*bAllowDiffuse*/, false /*bAllowDiffuseProfile*/)
45   Ветка препроцессора — #else // SUBSTRATE_GBUFFER_FORMAT==1
46     Объявляет — FGBufferData GBufferData = GetGBufferDataUint(PixelPos);
49     Если (GBufferData.ShadingModelID == SHADINGMODELID_SUBSURFACE || GBufferData.ShadingModelID == SHADINGMODELID_PREINTEGRATED_SKIN || GBufferData.ShadingModelID == SHADINGMODELID_TWOSIDED_FOLIAGE)
58       Записывает в SubsurfaceOpacityMFP.bDataIsOpacity значение true
59       Записывает в SubsurfaceOpacityMFP.Data значение min(GBufferData.CustomData.a, 0.99f)
60       Записывает в SubsurfaceOpacityMFP.Density значение SubsurfaceDensityFromOpacity(SubsurfaceOpacityMFP.Data)
62     Ветка препроцессора — #if SUBSTRATE_ENABLED
63       Объявляет — else if (GBufferData.ShadingModelID == SHADINGMODELID_SUBSTRATE_TOON)
65       Записывает в SubsurfaceOpacityMFP.bDataIsOpacity значение true
66       Записывает в SubsurfaceOpacityMFP.Data значение 0
68       Объявляет — float ToonProfileId = 0.0f;
69       Объявляет — float2 PatternUVs = 0.0f;
70       Вызывает UnpackToonCustomData(PackRGBA8(GBufferData.CustomData), PatternUVs, ToonProfileId)
73       Объявляет — FToonProfileShadowSettings ToonProfileShadowSettings = GetToonProfileShadowSettings(ToonProfileId);
74       Записывает в SubsurfaceOpacityMFP.Density значение ToonProfileShadowSettings.ShadowExtinctionCoefficientInInvCentimeter
79 Возвращает SubsurfaceOpacityMFP
```

<a id="sym-930548"></a>

## GetShadowFactorSubsurface

Shaders/Private/VirtualShadowMaps/VirtualShadowMapTransmissionCommon.ush, строка 83 · function

```
float GetShadowFactorSubsurface(float ShadowFactor,float OccluderDistance,FSubsurfaceOpacityMFP SubsurfaceOpacityMFP)
```

AST · строки 83–111

```
85 Если (ShadowFactor < 1.0f)
87   Ветка препроцессора — #if SUBSTRATE_GBUFFER_FORMAT==1
88     Объявляет — float SSSTransmission = 1.0f;
89     Если (SubsurfaceOpacityMFP.bDataIsOpacity)
92       Записывает в SSSTransmission значение GetSubSurfaceTransmission(OccluderDistance, SubsurfaceOpacityMFP.Density)
94     Иначе
96       Объявляет — const float MFP = SubsurfaceOpacityMFP.Data;
97       Объявляет — const float Extinction = SubstrateShadowMFPToExtinction(MFP);
98       Объявляет — const float OpticalDepth = OccluderDistance * Extinction;
99       Записывает в SSSTransmission значение saturate(FastExp(-OpticalDepth))
101     Ветка препроцессора — #else
103       Объявляет — float SSSTransmission = GetSubSurfaceTransmission(OccluderDistance, SubsurfaceOpacityMFP.Density);
108   Возвращает Square(lerp(SSSTransmission, 1, ShadowFactor))
110 Возвращает ShadowFactor
```

<a id="sym-930549"></a>

## GetShadowCasterDrawParameters

Shaders/Private/VirtualShadowMaps/VirtualShadowMapVisualize.ush, строка 15 · function

```
FShadowCasterDrawParameters GetShadowCasterDrawParameters(in FNaniteView NaniteView,in FInstanceSceneData InstanceData,in FInstanceViewData InstanceViewData,in FInstanceDynamicData InstanceDynamicData,in FPrimitiveSceneData PrimitiveData)
```

AST · строки 15–85

```
22 Объявляет — FShadowCasterDrawParameters Result;
24 Объявляет — const uint PrimitiveId = InstanceData.PrimitiveId;
25 Объявляет — const uint InstanceId = InstanceData.InstanceId;
27 Объявляет — const bool bCastShadow = (PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_CAST_SHADOWS) != 0;
28 Если (bCastShadow)
31   Объявляет — const bool bAllowWPO = VirtualShadowMapIsWPOAllowed(PrimitiveData, -1);
32   Объявляет — const bool bCastShadowAsStatic = ShouldCacheInstanceAsStatic(InstanceId, false, bAllowWPO, NaniteView.SceneRendererPrimaryViewId);
33   Объявляет — const bool bIsDeforming = InstanceViewData.bIsDeforming;
34   Если (bCastShadowAsStatic)
36     Если (InstanceDynamicData.bHasMoved || bIsDeforming)
38       Записывает в Result.Color значение float3(1, 0, 0)
39       Записывает в Result.bShowBounds значение true
41     Иначе
43       Записывает в Result.Color значение float3(0, 1, 0)
44       Записывает в Result.bShowBounds значение false
47   Иначе
50     Объявляет — bool bMayInvalidate = bAllowWPO;
51     Объявляет — bool bDefinitelyInvalidating = InstanceDynamicData.bHasMoved || bIsDeforming;
52     Если (bDefinitelyInvalidating)
54       Записывает в Result.Color значение float3(0.5f, 0, 0.5f)
55       Записывает в Result.bShowBounds значение true
57     Иначе
57       Если (bMayInvalidate)
59         Записывает в Result.Color значение float3(0, 0, 1)
60         Записывает в Result.bShowBounds значение true
62       Иначе
64         Записывает в Result.Color значение float3(0, 1, 1)
65         Записывает в Result.bShowBounds значение false
69 Иначе
71   Объявляет — const bool bCastContactShadow = (PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_HAS_CAST_CONTACT_SHADOW) != 0;
72   Если (bCastContactShadow)
74     Записывает в Result.Color значение float3(1, 1, 0)
75     Записывает в Result.bShowBounds значение false
77   Иначе
79     Записывает в Result.Color значение float3(0.5f, 0.5f, 0.5f)
80     Записывает в Result.bShowBounds значение false
84 Возвращает Result
```

<a id="sym-930550"></a>

## ReadBlockRGB

Shaders/Private/VirtualTextureAdapter.usf, строка 58 · prototype

```
ReadBlockRGB(SourceTexture,TextureSampler,UV,TexelSize,BlockRGB)
```

Вхождение вызова · строки 58–58

```
58 В теле другой функции вызывается ReadBlockRGB(SourceTexture, TextureSampler, UV, TexelSize, BlockRGB). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930551"></a>

## ReadBlockRGB

Shaders/Private/VirtualTextureAdapter.usf, строка 69 · prototype

```
ReadBlockRGB(SourceTexture,TextureSampler,UV,TexelSize,BlockRGB)
```

Вхождение вызова · строки 69–69

```
69 В теле другой функции вызывается ReadBlockRGB(SourceTexture, TextureSampler, UV, TexelSize, BlockRGB). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930552"></a>

## ReadBlockAlpha

Shaders/Private/VirtualTextureAdapter.usf, строка 71 · prototype

```
ReadBlockAlpha(SourceTexture,TextureSampler,UV,TexelSize,BlockA)
```

Вхождение вызова · строки 71–71

```
71 В теле другой функции вызывается ReadBlockAlpha(SourceTexture, TextureSampler, UV, TexelSize, BlockA). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930553"></a>

## ReadBlockX

Shaders/Private/VirtualTextureAdapter.usf, строка 82 · prototype

```
ReadBlockX(SourceTexture,TextureSampler,UV,TexelSize,BlockX)
```

Вхождение вызова · строки 82–82

```
82 В теле другой функции вызывается ReadBlockX(SourceTexture, TextureSampler, UV, TexelSize, BlockX). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930554"></a>

## ReadBlockXY

Shaders/Private/VirtualTextureAdapter.usf, строка 89 · prototype

```
ReadBlockXY(SourceTexture,TextureSampler,UV,TexelSize,BlockX,BlockY)
```

Вхождение вызова · строки 89–89

```
89 В теле другой функции вызывается ReadBlockXY(SourceTexture, TextureSampler, UV, TexelSize, BlockX, BlockY). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930555"></a>

## ReadBlockRGB

Shaders/Private/VirtualTextureAdapter.usf, строка 95 · prototype

```
ReadBlockRGB(SourceTexture,TextureSampler,UV,TexelSize,BlockRGB)
```

Вхождение вызова · строки 95–95

```
95 В теле другой функции вызывается ReadBlockRGB(SourceTexture, TextureSampler, UV, TexelSize, BlockRGB). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930556"></a>

## ReadBlockRGB

Shaders/Private/VirtualTextureAdapter.usf, строка 101 · prototype

```
ReadBlockRGB(SourceTexture,TextureSampler,UV,TexelSize,BlockRGB)
```

Вхождение вызова · строки 101–101

```
101 В теле другой функции вызывается ReadBlockRGB(SourceTexture, TextureSampler, UV, TexelSize, BlockRGB). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930557"></a>

## InitializeVirtualTextureFeedback

Shaders/Private/VirtualTextureCommon.ush, строка 48 · function

```
void InitializeVirtualTextureFeedback(in out FVirtualTextureFeedbackParams Params)
```

AST · строки 48–63

```
51 Записывает в Params.Request значение 0xFFFFFFFF
52 Записывает в Params.Count значение 0
53 Ветка препроцессора — #if VT_DISABLE_VIEW_UNIFORM_BUFFER
54   Записывает в Params.RequestIndex значение 0
55   Записывает в Params.Random значение 0
56   Ветка препроцессора — #else
58     Записывает в Params.RequestIndex значение View.VirtualTextureFeedbackSampleOffset % max(NUM_VIRTUALTEXTURE_FEEDBACK_REQUESTS + LIGHTMAP_VT_ENABLED, 1)
59     Записывает в Params.Random значение View.Random
62 Записывает в Params.DebugCounts значение (NUM_VIRTUALTEXTURE_SAMPLES + LIGHTMAP_VT_ENABLED) << 16
```

<a id="sym-930558"></a>

## StoreVirtualTextureFeedback

Shaders/Private/VirtualTextureCommon.ush, строка 66 · function

```
void StoreVirtualTextureFeedback(in out FVirtualTextureFeedbackParams Params,uint Request,uint PendingMips)
```

AST · строки 66–87

```
68 Ветка препроцессора — #if VT_FEEDBACK_RESERVOIR_SAMPLE
75   Операция — Params.Count++
76   Записывает в Params.Request значение ((float)(Params.Random >> 8) / 16777215.0f) * (float)Params.Count <= 1.0f ? Request : Params.Request
77   Записывает в Params.Random значение 1664525u * Params.Random + 1013904223u
78   Ветка препроцессора — #elif (NUM_VIRTUALTEXTURE_FEEDBACK_REQUESTS + LIGHTMAP_VT_ENABLED) > 1
80     Записывает в Params.Request значение Params.Count == Params.RequestIndex ? Request : Params.Request
81     Операция — Params.Count++
82     Ветка препроцессора — #else
84       Записывает в Params.Request значение Request
86 Обновляет Params.DebugCounts операцией += с PendingMips
```

<a id="sym-930559"></a>

## FinalizeVirtualTextureFeedback

Shaders/Private/VirtualTextureCommon.ush, строка 90 · function

```
void FinalizeVirtualTextureFeedback(in FVirtualTextureFeedbackParams Params,in uint4 FeedbackViewParams,in float4 SvPosition,RWStructuredBuffer<uint> OutputBuffer)
```

AST с фрагментами · строки 90–107

```
92 Объявляет — uint2 PixelTilePos = (uint2)SvPosition.xy & FeedbackViewParams.x;
93 Объявляет — uint PixelTileIndex = (PixelTilePos.y << FeedbackViewParams.y) + PixelTilePos.x;
96 Фрагмент с неоднозначным синтаксисом — [branch]
96 Если (PixelTileIndex == FeedbackViewParams.z && Params.Request != 0xFFFFFFFF)
98   Объявляет — uint WriteOffset = 0;
99   Вызывает InterlockedAdd(OutputBuffer[0], 1, WriteOffset)
100   Обновляет WriteOffset операцией += с 1
102   Если (WriteOffset < FeedbackViewParams.w)
104     Записывает в OutputBuffer[WriteOffset] значение Params.Request
```

<a id="sym-930560"></a>

## FinalizeVirtualTextureFeedback

Shaders/Private/VirtualTextureCommon.ush, строка 109 · function

```
void FinalizeVirtualTextureFeedback(in FVirtualTextureFeedbackParams Params,float4 SvPosition,RWStructuredBuffer<uint> OutputBuffer,bool bEnableDebug=false)
```

AST · строки 109–125

```
111 Объявляет — const uint4 FeedbackViewParams = uint4(View.VirtualTextureFeedbackMask, View.VirtualTextureFeedbackShift, View.VirtualTextureFeedbackJitterOffset, View.VirtualTextureFeedbackBufferSize);
112 Вызывает FinalizeVirtualTextureFeedback(Params, FeedbackViewParams, SvPosition, OutputBuffer)
114 Ветка препроцессора — #if VISUALIZE
118   Если (bEnableDebug && View.VirtualTextureExtendedDebugBufferSize > 0)
120     Объявляет — uint IgnoredOldValue;
121     Объявляет — uint WriteOffset = View.VirtualTextureFeedbackBufferSize + (uint)SvPosition.y * (uint)View.ViewSizeAndInvSize.x + (uint)SvPosition.x;
122     Вызывает InterlockedAdd(OutputBuffer[WriteOffset], Params.DebugCounts, IgnoredOldValue)
```

<a id="sym-930561"></a>

## ApplyAddressModeMirror

Shaders/Private/VirtualTextureCommon.ush, строка 136 · function

```
float ApplyAddressModeMirror(float v)
```

AST · строки 136–140

```
138 Объявляет — float t = frac(v * 0.5f) * 2.0f;
139 Возвращает 1.0f - abs(t - 1.0f)
```

<a id="sym-930562"></a>

## ApplyAddressMode

Shaders/Private/VirtualTextureCommon.ush, строка 142 · function

```
float ApplyAddressMode(float v,uint AddressMode)
```

AST · строки 142–153

```
148 Объявляет — const float MaxTextureSize = 65536.0f;
150 Если (AddressMode == VTADDRESSMODE_WRAP)
150   Возвращает frac(v)
151 Иначе
151   Если (AddressMode == VTADDRESSMODE_MIRROR)
151     Возвращает ApplyAddressModeMirror(v)
152   Иначе
152     Возвращает clamp(v, 0.0f, 1.0f - (1.0f / MaxTextureSize))
```

<a id="sym-930563"></a>

## ApplyAddressMode

Shaders/Private/VirtualTextureCommon.ush, строка 155 · function

```
float2 ApplyAddressMode(float2 UV,uint AddressU,uint AddressV)
```

AST · строки 155–158

```
157 Возвращает float2(ApplyAddressMode(UV.x, AddressU), ApplyAddressMode(UV.y, AddressV))
```

<a id="sym-930564"></a>

## MipLevel2D

Shaders/Private/VirtualTextureCommon.ush, строка 161 · function

```
float MipLevel2D(float2 dUVdx,float2 dUVdy)
```

AST · строки 161–166

```
163 Объявляет — const float px = dot( dUVdx, dUVdx );
164 Объявляет — const float py = dot( dUVdy, dUVdy );
165 Возвращает 0.5f * log2( max( px, py ) )
```

<a id="sym-930565"></a>

## MipLevelAniso2D

Shaders/Private/VirtualTextureCommon.ush, строка 169 · function

```
float MipLevelAniso2D(float2 dUVdx,float2 dUVdy,const float MaxAnisoLog2)
```

AST · строки 169–181

```
171 Объявляет — const float px = dot( dUVdx, dUVdx );
172 Объявляет — const float py = dot( dUVdy, dUVdy );
174 Объявляет — const float MinLevel = 0.5f * log2( min( px, py ) );
175 Объявляет — const float MaxLevel = 0.5f * log2( max( px, py ) );
177 Объявляет — const float AnisoBias = min( MaxLevel - MinLevel, MaxAnisoLog2 );
178 Объявляет — const float Level = MaxLevel - AnisoBias;
180 Возвращает Level
```

<a id="sym-930566"></a>

## VTPageTableUniform_Unpack

Shaders/Private/VirtualTextureCommon.ush, строка 202 · function

```
VTPageTableUniform VTPageTableUniform_Unpack(uint4 PackedPageTableUniform0,uint4 PackedPageTableUniform1)
```

AST · строки 202–218

```
204 Объявляет — VTPageTableUniform result;
205 Записывает в result.UVScale значение asfloat(PackedPageTableUniform0.xy)
206 Записывает в result.SizeInPages значение asfloat(PackedPageTableUniform0.zw)
207 Записывает в result.MaxAnisoLog2 значение asfloat(PackedPageTableUniform1.x)
208 Записывает в result.XOffsetInPages значение PackedPageTableUniform1.y & 0xfff
209 Записывает в result.YOffsetInPages значение (PackedPageTableUniform1.y >> 12) & 0xfff
210 Записывает в result.vPageTableMipBias значение (PackedPageTableUniform1.y >> 24) & 0xf
211 Записывает в result.MipBiasGroup значение (PackedPageTableUniform1.y >> 28) & 0x3
212 Записывает в result.MaxLevel значение PackedPageTableUniform1.z & 0xf
213 Записывает в result.AdaptiveLevelBias значение (PackedPageTableUniform1.z >> 4) & 0xf
214 Записывает в result.AllocatedAdaptiveLevelBias значение (PackedPageTableUniform1.z >> 9) & 0xf
215 Записывает в result.bPageTable32Bit значение (PackedPageTableUniform1.z & 0x100) != 0
216 Записывает в result.ShiftedPageTableID значение PackedPageTableUniform1.w
217 Возвращает result
```

<a id="sym-930567"></a>

## VTPageTableUniform_Unpack

Shaders/Private/VirtualTextureCommon.ush, строка 220 · function

```
VTPageTableUniform VTPageTableUniform_Unpack(uint2 PackedPageTableUniform)
```

AST · строки 220–237

```
222 Объявляет — VTPageTableUniform Result;
223 Записывает в Result.UVScale значение 1.f
224 Записывает в Result.SizeInPages.x значение PackedPageTableUniform.y & 0xfff
225 Записывает в Result.SizeInPages.y значение (PackedPageTableUniform.y >> 12) & 0xfff
226 Записывает в Result.MaxAnisoLog2 значение 0
227 Записывает в Result.XOffsetInPages значение PackedPageTableUniform.x & 0xfff
228 Записывает в Result.YOffsetInPages значение (PackedPageTableUniform.x >> 12) & 0xfff
229 Записывает в Result.vPageTableMipBias значение (PackedPageTableUniform.x >> 24) & 0xf
230 Записывает в Result.MipBiasGroup значение 0
231 Записывает в Result.MaxLevel значение (PackedPageTableUniform.y >> 24) & 0xf
232 Записывает в Result.AdaptiveLevelBias значение 0
233 Записывает в Result.AllocatedAdaptiveLevelBias значение 0
234 Записывает в Result.bPageTable32Bit значение (PackedPageTableUniform.y >> 28) & 0x1
235 Записывает в Result.ShiftedPageTableID значение PackedPageTableUniform.x & 0xf0000000
236 Возвращает Result
```

<a id="sym-930568"></a>

## IsValid

Shaders/Private/VirtualTextureCommon.ush, строка 239 · function

```
bool IsValid(VTPageTableUniform PageTableUniform)
```

Результат определяет оператор > для левого операнда PageTableUniform.SizeInPages.x и правого операнда 0.

AST · строки 239–244

```
243 Возвращает PageTableUniform.SizeInPages.x > 0
```

<a id="sym-930569"></a>

## GetVirtualTexturePendingMips

Shaders/Private/VirtualTextureCommon.ush, строка 260 · function

```
uint GetVirtualTexturePendingMips(uint RequestedLevel,uint4 PackedPageTableValue,uint AccumulatedResult)
```

AST · строки 260–275

```
262 Ветка препроцессора — #if VISUALIZE
266   Объявляет — uint4 SampledLevels = select(PackedPageTableValue.xyzw > 1, PackedPageTableValue.xyzw & 0xf, ~0u);
267   Объявляет — uint MinSampledLevel = min(min(min(SampledLevels.x, SampledLevels.y), SampledLevels.z), SampledLevels.w);
268   Если (MinSampledLevel != ~0u && MinSampledLevel > RequestedLevel)
270     Записывает в AccumulatedResult значение max(MinSampledLevel - RequestedLevel, AccumulatedResult)
274 Возвращает AccumulatedResult
```

<a id="sym-930570"></a>

## GetStochasticMipNoise

Shaders/Private/VirtualTextureCommon.ush, строка 277 · function

```
float GetStochasticMipNoise(float2 SvPositionXY)
```

AST · строки 277–284

```
279 Ветка препроцессора — #if VT_DISABLE_VIEW_UNIFORM_BUFFER
280   Возвращает 0
281   Ветка препроцессора — #else
282     Возвращает InterleavedGradientNoise(SvPositionXY, View.StateFrameIndexMod8)
```

<a id="sym-930571"></a>

## GetGlobalVirtualTextureMipBias

Shaders/Private/VirtualTextureCommon.ush, строка 286 · function

```
float GetGlobalVirtualTextureMipBias(int Group)
```

AST · строки 286–293

```
288 Ветка препроцессора — #if VT_DISABLE_VIEW_UNIFORM_BUFFER
289   Возвращает 0
290   Ветка препроцессора — #else
291     Возвращает View.GlobalVirtualTextureMipBias[Group]
```

<a id="sym-930572"></a>

## TextureComputeVirtualMipLevel

Shaders/Private/VirtualTextureCommon.ush, строка 296 · function

```
int TextureComputeVirtualMipLevel(in out VTPageTableResult OutResult,float2 dUVdx,float2 dUVdy,float MipBias,float2 SvPositionXY,VTPageTableUniform PageTableUniform)
```

AST · строки 296–324

```
302 Записывает в OutResult.dUVdx значение dUVdx * PageTableUniform.SizeInPages
303 Записывает в OutResult.dUVdy значение dUVdy * PageTableUniform.SizeInPages
307 Объявляет — const float ComputedLevel = MipLevelAniso2D(OutResult.dUVdx, OutResult.dUVdy, PageTableUniform.MaxAnisoLog2);
309 Объявляет — const float GlobalMipBias = GetGlobalVirtualTextureMipBias(PageTableUniform.MipBiasGroup);
310 Ветка препроцессора — #if VIRTUAL_TEXTURE_MANUAL_TRILINEAR_FILTERING
311   Объявляет — const float Noise = 0.f;
312   Ветка препроцессора — #elif VIRTUAL_TEXTURE_FORCE_BILINEAR_FILTERING
313     Объявляет — const float Noise = 0.5f;
314     Ветка препроцессора — #else
315       Объявляет — const float Noise = GetStochasticMipNoise(SvPositionXY);
318 Объявляет — const float MipLevel = ComputedLevel + MipBias + GlobalMipBias + Noise;
319 Объявляет — const float MipLevelFloor = floor(MipLevel);
321 Записывает в OutResult.MipLevelFrac значение MipLevel - MipLevelFloor
323 Возвращает (int)MipLevelFloor + int(PageTableUniform.vPageTableMipBias)
```

<a id="sym-930573"></a>

## ApplyAdaptivePageTableUniform

Shaders/Private/VirtualTextureCommon.ush, строка 327 · function

```
void ApplyAdaptivePageTableUniform(Texture2D<uint> PageTableIndirection,in out VTPageTableResult InOutResult,in out VTPageTableUniform InOutPageTableUniform,in out float2 UV,in out int vLevel)
```

AST с фрагментами · строки 327–358

```
334 Если (vLevel < 0)
337   Объявляет — float2 AdaptiveGridPos = UV * InOutPageTableUniform.SizeInPages;
338   Объявляет — int2 AdaptiveGridCoord = (int2)floor(AdaptiveGridPos);
339   Объявляет — float2 AdaptiveGridUV = frac(AdaptiveGridPos);
340   Объявляет — uint PackedAdaptiveDesc = PageTableIndirection.Load(int3(AdaptiveGridCoord, 0));
342   Фрагмент с неоднозначным синтаксисом — [branch]
343   Если (PackedAdaptiveDesc != 0)
346     Записывает в InOutPageTableUniform.XOffsetInPages значение PackedAdaptiveDesc & 0xfff
347     Записывает в InOutPageTableUniform.YOffsetInPages значение (PackedAdaptiveDesc >> 12) & 0xfff
348     Записывает в InOutPageTableUniform.MaxLevel значение (PackedAdaptiveDesc >> 24) & 0xf
349     Записывает в InOutPageTableUniform.SizeInPages значение ((int) 1) << InOutPageTableUniform.MaxLevel
351     Обновляет vLevel операцией += с InOutPageTableUniform.MaxLevel
352     Обновляет InOutResult.dUVdx операцией *= с InOutPageTableUniform.SizeInPages
353     Обновляет InOutResult.dUVdy операцией *= с InOutPageTableUniform.SizeInPages
355     Записывает в UV значение frac(AdaptiveGridPos)
```

<a id="sym-930574"></a>

## TextureLoadVirtualPageTableInternal

Shaders/Private/VirtualTextureCommon.ush, строка 361 · function

```
void TextureLoadVirtualPageTableInternal(in out VTPageTableResult OutResult,Texture2D<uint4> PageTable0,VTPageTableUniform PageTableUniform,float2 UV,int vLevel)
```

AST · строки 361–409

```
367 Записывает в OutResult.UV значение UV * PageTableUniform.SizeInPages
368 Записывает в OutResult.bPageTable32Bit значение PageTableUniform.bPageTable32Bit
369 Записывает в OutResult.AllocatedAdaptiveBias значение PageTableUniform.AllocatedAdaptiveLevelBias
371 Объявляет — const uint vLevelClamped = clamp(vLevel, 0, int(PageTableUniform.MaxLevel));
372 Объявляет — uint vPageX = (uint(OutResult.UV.x) + PageTableUniform.XOffsetInPages) >> vLevelClamped;
373 Объявляет — uint vPageY = (uint(OutResult.UV.y) + PageTableUniform.YOffsetInPages) >> vLevelClamped;
375 Записывает в OutResult.PageTableValue[0] значение PageTable0.Load(int3(vPageX, vPageY, vLevelClamped))
376 Записывает в OutResult.PageTableValue[1] значение uint4(0u, 0u, 0u, 0u)
378 Записывает в OutResult.PendingMips значение GetVirtualTexturePendingMips(vLevelClamped, OutResult.PageTableValue[0], 0)
380 Ветка препроцессора — #if VIRTUAL_TEXTURE_MANUAL_TRILINEAR_FILTERING
382   Объявляет — const uint vLevelClamped2 = clamp(vLevel + 1, 0, int(PageTableUniform.MaxLevel));
383   Объявляет — const uint vPageX2 = (uint(OutResult.UV.x) + PageTableUniform.XOffsetInPages) >> vLevelClamped2;
384   Объявляет — const uint vPageY2 = (uint(OutResult.UV.y) + PageTableUniform.YOffsetInPages) >> vLevelClamped2;
386   Записывает в OutResult.PageTableValue[2] значение PageTable0.Load(int3(vPageX2, vPageY2, vLevelClamped2))
387   Записывает в OutResult.PageTableValue[3] значение uint4(0u, 0u, 0u, 0u)
389   Записывает в OutResult.PendingMips значение GetVirtualTexturePendingMips(vLevelClamped2, OutResult.PageTableValue[2], OutResult.PendingMips)
392   Если ((View.FrameNumber & 1u) == 0u)
394     Обновляет vLevel операцией += с 1
395     Записывает в vPageX значение vPageX2
396     Записывает в vPageY значение vPageY2
401 Записывает в OutResult.PackedRequest значение PageTableUniform.ShiftedPageTableID
402 Обновляет OutResult.PackedRequest операцией |= с vPageX
403 Обновляет OutResult.PackedRequest операцией |= с vPageY << 12
407 Объявляет — const uint vFeedbackLevel = clamp(vLevel + VirtualTextureFeedbackBias, 0, int(PageTableUniform.MaxLevel + VirtualTextureFeedbackBias));
408 Обновляет OutResult.PackedRequest операцией |= с vFeedbackLevel << 24
```

<a id="sym-930575"></a>

## TextureLoadVirtualPageTableInternal

Shaders/Private/VirtualTextureCommon.ush, строка 412 · function

```
void TextureLoadVirtualPageTableInternal(in out VTPageTableResult OutResult,Texture2D<uint4> PageTable0,Texture2D<uint4> PageTable1,VTPageTableUniform PageTableUniform,float2 UV,int vLevel)
```

AST · строки 412–459

```
418 Записывает в OutResult.UV значение UV * PageTableUniform.SizeInPages
419 Записывает в OutResult.bPageTable32Bit значение PageTableUniform.bPageTable32Bit
420 Записывает в OutResult.AllocatedAdaptiveBias значение PageTableUniform.AllocatedAdaptiveLevelBias
422 Объявляет — const uint vLevelClamped = clamp(vLevel, 0, int(PageTableUniform.MaxLevel));
423 Объявляет — uint vPageX = (uint(OutResult.UV.x) + PageTableUniform.XOffsetInPages) >> vLevelClamped;
424 Объявляет — uint vPageY = (uint(OutResult.UV.y) + PageTableUniform.YOffsetInPages) >> vLevelClamped;
426 Записывает в OutResult.PageTableValue[0] значение PageTable0.Load(int3(vPageX, vPageY, vLevelClamped))
427 Записывает в OutResult.PageTableValue[1] значение PageTable1.Load(int3(vPageX, vPageY, vLevelClamped))
429 Записывает в OutResult.PendingMips значение GetVirtualTexturePendingMips(vLevelClamped, OutResult.PageTableValue[0], 0)
430 Записывает в OutResult.PendingMips значение GetVirtualTexturePendingMips(vLevelClamped, OutResult.PageTableValue[1], OutResult.PendingMips)
432 Ветка препроцессора — #if VIRTUAL_TEXTURE_MANUAL_TRILINEAR_FILTERING
434   Объявляет — const uint vLevelClamped2 = clamp(vLevel + 1, 0, int(PageTableUniform.MaxLevel));
435   Объявляет — const uint vPageX2 = (uint(OutResult.UV.x) + PageTableUniform.XOffsetInPages) >> vLevelClamped2;
436   Объявляет — const uint vPageY2 = (uint(OutResult.UV.y) + PageTableUniform.YOffsetInPages) >> vLevelClamped2;
438   Записывает в OutResult.PageTableValue[2] значение PageTable0.Load(int3(vPageX2, vPageY2, vLevelClamped2))
439   Записывает в OutResult.PageTableValue[3] значение PageTable1.Load(int3(vPageX2, vPageY2, vLevelClamped2))
442   Если ((View.FrameNumber & 1u) == 0u)
444     Обновляет vLevel операцией += с 1
445     Записывает в vPageX значение vPageX2
446     Записывает в vPageY значение vPageY2
451 Записывает в OutResult.PackedRequest значение PageTableUniform.ShiftedPageTableID
452 Обновляет OutResult.PackedRequest операцией |= с vPageX
453 Обновляет OutResult.PackedRequest операцией |= с vPageY << 12
457 Объявляет — const uint vFeedbackLevel = clamp(vLevel + VirtualTextureFeedbackBias, 0, int(PageTableUniform.MaxLevel + VirtualTextureFeedbackBias));
458 Обновляет OutResult.PackedRequest операцией |= с vFeedbackLevel << 24
```

<a id="sym-930576"></a>

## TextureLoadVirtualPageTable

Shaders/Private/VirtualTextureCommon.ush, строка 472 · function

```
VTPageTableResult TextureLoadVirtualPageTable(Texture2D<uint4> PageTable0,VTPageTableUniform PageTableUniform,float2 UV,uint AddressU,uint AddressV,MaterialFloat MipBias,float2 SvPositionXY,in out FVirtualTextureFeedbackParams Feedback)
```

AST · строки 472–492

```
479 Объявляет — VTPageTableResult Result = (VTPageTableResult)0;
480 Если (IsValid(PageTableUniform))
482   Записывает в UV значение UV * PageTableUniform.UVScale
483   Объявляет — int vLevel = GetGlobalVirtualTextureMipBias(PageTableUniform.MipBiasGroup);
484   Ветка препроцессора — #if VT_SUPPORT_DERIVATIVES
485     Записывает в vLevel значение TextureComputeVirtualMipLevel(Result, DDX(UV), DDY(UV), MipBias, SvPositionXY, PageTableUniform)
487   Записывает в UV значение ApplyAddressMode(UV, AddressU, AddressV)
488   Вызывает TextureLoadVirtualPageTableInternal(Result, PageTable0, PageTableUniform, UV, vLevel)
489   Вызывает StoreVirtualTextureFeedback(Feedback, Result.PackedRequest, Result.PendingMips)
491 Возвращает Result
```

<a id="sym-930577"></a>

## TextureLoadVirtualPageTable

Shaders/Private/VirtualTextureCommon.ush, строка 495 · function

```
VTPageTableResult TextureLoadVirtualPageTable(Texture2D<uint4> PageTable0,VTPageTableUniform PageTableUniform,float2 UV,uint AddressU,uint AddressV,MaterialFloat MipBias,float2 SvPositionXY)
```

AST · строки 495–513

```
501 Объявляет — VTPageTableResult Result = (VTPageTableResult)0;
502 Если (IsValid(PageTableUniform))
504   Записывает в UV значение UV * PageTableUniform.UVScale
505   Объявляет — int vLevel = GetGlobalVirtualTextureMipBias(PageTableUniform.MipBiasGroup);
506   Ветка препроцессора — #if VT_SUPPORT_DERIVATIVES
507     Записывает в vLevel значение TextureComputeVirtualMipLevel(Result, DDX(UV), DDY(UV), MipBias, SvPositionXY, PageTableUniform)
509   Записывает в UV значение ApplyAddressMode(UV, AddressU, AddressV)
510   Вызывает TextureLoadVirtualPageTableInternal(Result, PageTable0, PageTableUniform, UV, vLevel)
512 Возвращает Result
```

<a id="sym-930578"></a>

## TextureLoadVirtualPageTable

Shaders/Private/VirtualTextureCommon.ush, строка 516 · function

```
VTPageTableResult TextureLoadVirtualPageTable(Texture2D<uint4> PageTable0,Texture2D<uint4> PageTable1,VTPageTableUniform PageTableUniform,float2 UV,uint AddressU,uint AddressV,MaterialFloat MipBias,float2 SvPositionXY,in out FVirtualTextureFeedbackParams Feedback)
```

AST · строки 516–536

```
523 Объявляет — VTPageTableResult Result = (VTPageTableResult)0;
524 Если (IsValid(PageTableUniform))
526   Записывает в UV значение UV * PageTableUniform.UVScale
527   Объявляет — int vLevel = GetGlobalVirtualTextureMipBias(PageTableUniform.MipBiasGroup);
528   Ветка препроцессора — #if VT_SUPPORT_DERIVATIVES
529     Записывает в vLevel значение TextureComputeVirtualMipLevel(Result, DDX(UV), DDY(UV), MipBias, SvPositionXY, PageTableUniform)
531   Записывает в UV значение ApplyAddressMode(UV, AddressU, AddressV)
532   Вызывает TextureLoadVirtualPageTableInternal(Result, PageTable0, PageTable1, PageTableUniform, UV, vLevel)
533   Вызывает StoreVirtualTextureFeedback(Feedback, Result.PackedRequest, Result.PendingMips)
535 Возвращает Result
```

<a id="sym-930579"></a>

## TextureLoadVirtualPageTable

Shaders/Private/VirtualTextureCommon.ush, строка 539 · function

```
VTPageTableResult TextureLoadVirtualPageTable(Texture2D<uint4> PageTable0,Texture2D<uint4> PageTable1,VTPageTableUniform PageTableUniform,float2 UV,uint AddressU,uint AddressV,MaterialFloat MipBias,float2 SvPositionXY)
```

AST · строки 539–557

```
545 Объявляет — VTPageTableResult Result = (VTPageTableResult)0;
546 Если (IsValid(PageTableUniform))
548   Записывает в UV значение UV * PageTableUniform.UVScale
549   Объявляет — int vLevel = GetGlobalVirtualTextureMipBias(PageTableUniform.MipBiasGroup);
550   Ветка препроцессора — #if VT_SUPPORT_DERIVATIVES
551     Записывает в vLevel значение TextureComputeVirtualMipLevel(Result, DDX(UV), DDY(UV), MipBias, SvPositionXY, PageTableUniform)
553   Записывает в UV значение ApplyAddressMode(UV, AddressU, AddressV)
554   Вызывает TextureLoadVirtualPageTableInternal(Result, PageTable0, PageTable1, PageTableUniform, UV, vLevel)
556 Возвращает Result
```

<a id="sym-930580"></a>

## TextureLoadVirtualPageTableGrad

Shaders/Private/VirtualTextureCommon.ush, строка 560 · function

```
VTPageTableResult TextureLoadVirtualPageTableGrad(Texture2D<uint4> PageTable0,VTPageTableUniform PageTableUniform,float2 UV,uint AddressU,uint AddressV,MaterialFloat2 dUVdx,MaterialFloat2 dUVdy,float2 SvPositionXY,in out FVirtualTextureFeedbackParams Feedback)
```

AST · строки 560–577

```
567 Объявляет — VTPageTableResult Result = (VTPageTableResult)0;
568 Если (IsValid(PageTableUniform))
570   Объявляет — int vLevel = TextureComputeVirtualMipLevel(Result, dUVdx * PageTableUniform.UVScale, dUVdy * PageTableUniform.UVScale, 0, SvPositionXY, PageTableUniform);
571   Записывает в UV значение UV * PageTableUniform.UVScale
572   Записывает в UV значение ApplyAddressMode(UV, AddressU, AddressV)
573   Вызывает TextureLoadVirtualPageTableInternal(Result, PageTable0, PageTableUniform, UV, vLevel)
574   Вызывает StoreVirtualTextureFeedback(Feedback, Result.PackedRequest, Result.PendingMips)
576 Возвращает Result
```

<a id="sym-930581"></a>

## TextureLoadVirtualPageTableGrad

Shaders/Private/VirtualTextureCommon.ush, строка 580 · function

```
VTPageTableResult TextureLoadVirtualPageTableGrad(Texture2D<uint4> PageTable0,VTPageTableUniform PageTableUniform,float2 UV,uint AddressU,uint AddressV,MaterialFloat2 dUVdx,MaterialFloat2 dUVdy,float2 SvPositionXY)
```

AST · строки 580–595

```
586 Объявляет — VTPageTableResult Result = (VTPageTableResult)0;
587 Если (IsValid(PageTableUniform))
589   Объявляет — int vLevel = TextureComputeVirtualMipLevel(Result, dUVdx * PageTableUniform.UVScale, dUVdy * PageTableUniform.UVScale, 0, SvPositionXY, PageTableUniform);
590   Записывает в UV значение UV * PageTableUniform.UVScale
591   Записывает в UV значение ApplyAddressMode(UV, AddressU, AddressV)
592   Вызывает TextureLoadVirtualPageTableInternal(Result, PageTable0, PageTableUniform, UV, vLevel)
594 Возвращает Result
```

<a id="sym-930582"></a>

## TextureLoadVirtualPageTableGrad

Shaders/Private/VirtualTextureCommon.ush, строка 598 · function

```
VTPageTableResult TextureLoadVirtualPageTableGrad(Texture2D<uint4> PageTable0,Texture2D<uint4> PageTable1,VTPageTableUniform PageTableUniform,float2 UV,uint AddressU,uint AddressV,MaterialFloat2 dUVdx,MaterialFloat2 dUVdy,float2 SvPositionXY,in out FVirtualTextureFeedbackParams Feedback)
```

AST · строки 598–615

```
605 Объявляет — VTPageTableResult Result = (VTPageTableResult)0;
606 Если (IsValid(PageTableUniform))
608   Объявляет — int vLevel = TextureComputeVirtualMipLevel(Result, dUVdx * PageTableUniform.UVScale, dUVdy * PageTableUniform.UVScale, 0, SvPositionXY, PageTableUniform);
609   Записывает в UV значение UV * PageTableUniform.UVScale
610   Записывает в UV значение ApplyAddressMode(UV, AddressU, AddressV)
611   Вызывает TextureLoadVirtualPageTableInternal(Result, PageTable0, PageTable1, PageTableUniform, UV, vLevel)
612   Вызывает StoreVirtualTextureFeedback(Feedback, Result.PackedRequest, Result.PendingMips)
614 Возвращает Result
```

<a id="sym-930583"></a>

## TextureLoadVirtualPageTableGrad

Shaders/Private/VirtualTextureCommon.ush, строка 618 · function

```
VTPageTableResult TextureLoadVirtualPageTableGrad(Texture2D<uint4> PageTable0,Texture2D<uint4> PageTable1,VTPageTableUniform PageTableUniform,float2 UV,uint AddressU,uint AddressV,MaterialFloat2 dUVdx,MaterialFloat2 dUVdy,float2 SvPositionXY)
```

AST · строки 618–633

```
624 Объявляет — VTPageTableResult Result = (VTPageTableResult)0;
625 Если (IsValid(PageTableUniform))
627   Объявляет — int vLevel = TextureComputeVirtualMipLevel(Result, dUVdx * PageTableUniform.UVScale, dUVdy * PageTableUniform.UVScale, 0, SvPositionXY, PageTableUniform);
628   Записывает в UV значение UV * PageTableUniform.UVScale
629   Записывает в UV значение ApplyAddressMode(UV, AddressU, AddressV)
630   Вызывает TextureLoadVirtualPageTableInternal(Result, PageTable0, PageTable1, PageTableUniform, UV, vLevel)
632 Возвращает Result
```

<a id="sym-930584"></a>

## TextureLoadVirtualPageTableLevel

Shaders/Private/VirtualTextureCommon.ush, строка 636 · function

```
VTPageTableResult TextureLoadVirtualPageTableLevel(Texture2D<uint4> PageTable0,VTPageTableUniform PageTableUniform,float2 UV,uint AddressU,uint AddressV,MaterialFloat Level,in out FVirtualTextureFeedbackParams Feedback)
```

AST · строки 636–653

```
643 Объявляет — VTPageTableResult Result = (VTPageTableResult)0;
644 Если (IsValid(PageTableUniform))
646   Записывает в UV значение UV * PageTableUniform.UVScale
647   Объявляет — int vLevel = (int)floor(Level + GetGlobalVirtualTextureMipBias(PageTableUniform.MipBiasGroup));
648   Записывает в UV значение ApplyAddressMode(UV, AddressU, AddressV)
649   Вызывает TextureLoadVirtualPageTableInternal(Result, PageTable0, PageTableUniform, UV, vLevel)
650   Вызывает StoreVirtualTextureFeedback(Feedback, Result.PackedRequest, Result.PendingMips)
652 Возвращает Result
```

<a id="sym-930585"></a>

## TextureLoadVirtualPageTableLevel

Shaders/Private/VirtualTextureCommon.ush, строка 656 · function

```
VTPageTableResult TextureLoadVirtualPageTableLevel(Texture2D<uint4> PageTable0,VTPageTableUniform PageTableUniform,float2 UV,uint AddressU,uint AddressV,MaterialFloat Level)
```

AST · строки 656–671

```
662 Объявляет — VTPageTableResult Result = (VTPageTableResult)0;
663 Если (IsValid(PageTableUniform))
665   Записывает в UV значение UV * PageTableUniform.UVScale
666   Объявляет — int vLevel = (int)floor(Level + GetGlobalVirtualTextureMipBias(PageTableUniform.MipBiasGroup));
667   Записывает в UV значение ApplyAddressMode(UV, AddressU, AddressV)
668   Вызывает TextureLoadVirtualPageTableInternal(Result, PageTable0, PageTableUniform, UV, vLevel)
670 Возвращает Result
```

<a id="sym-930586"></a>

## TextureLoadVirtualPageTableLevel

Shaders/Private/VirtualTextureCommon.ush, строка 674 · function

```
VTPageTableResult TextureLoadVirtualPageTableLevel(Texture2D<uint4> PageTable0,Texture2D<uint4> PageTable1,VTPageTableUniform PageTableUniform,float2 UV,uint AddressU,uint AddressV,MaterialFloat Level,in out FVirtualTextureFeedbackParams Feedback)
```

AST · строки 674–691

```
681 Объявляет — VTPageTableResult Result = (VTPageTableResult)0;
682 Если (IsValid(PageTableUniform))
684   Записывает в UV значение UV * PageTableUniform.UVScale
685   Объявляет — int vLevel = (int)floor(Level + GetGlobalVirtualTextureMipBias(PageTableUniform.MipBiasGroup));
686   Записывает в UV значение ApplyAddressMode(UV, AddressU, AddressV)
687   Вызывает TextureLoadVirtualPageTableInternal(Result, PageTable0, PageTable1, PageTableUniform, UV, vLevel)
688   Вызывает StoreVirtualTextureFeedback(Feedback, Result.PackedRequest, Result.PendingMips)
690 Возвращает Result
```

<a id="sym-930587"></a>

## TextureLoadVirtualPageTableLevel

Shaders/Private/VirtualTextureCommon.ush, строка 694 · function

```
VTPageTableResult TextureLoadVirtualPageTableLevel(Texture2D<uint4> PageTable0,Texture2D<uint4> PageTable1,VTPageTableUniform PageTableUniform,float2 UV,uint AddressU,uint AddressV,MaterialFloat Level)
```

AST · строки 694–706

```
700 Объявляет — VTPageTableResult Result = (VTPageTableResult)0;
701 Записывает в UV значение UV * PageTableUniform.UVScale
702 Объявляет — int vLevel = (int)floor(Level + GetGlobalVirtualTextureMipBias(PageTableUniform.MipBiasGroup));
703 Записывает в UV значение ApplyAddressMode(UV, AddressU, AddressV)
704 Вызывает TextureLoadVirtualPageTableInternal(Result, PageTable0, PageTable1, PageTableUniform, UV, vLevel)
705 Возвращает Result
```

<a id="sym-930588"></a>

## TextureLoadVirtualPageTableAdaptive

Shaders/Private/VirtualTextureCommon.ush, строка 709 · function

```
VTPageTableResult TextureLoadVirtualPageTableAdaptive(Texture2D<uint4> PageTable0,Texture2D<uint> PageTableIndirection,VTPageTableUniform PageTableUniform,float2 UV,uint AddressU,uint AddressV,MaterialFloat MipBias,float2 SvPositionXY,in out FVirtualTextureFeedbackParams Feedback)
```

AST · строки 709–728

```
717 Объявляет — VTPageTableResult Result = (VTPageTableResult)0;
718 Записывает в UV значение UV * PageTableUniform.UVScale
719 Объявляет — int vLevel = GetGlobalVirtualTextureMipBias(PageTableUniform.MipBiasGroup);
720 Ветка препроцессора — #if VT_SUPPORT_DERIVATIVES
721   Записывает в vLevel значение TextureComputeVirtualMipLevel(Result, DDX(UV), DDY(UV), MipBias, SvPositionXY, PageTableUniform)
723 Записывает в UV значение ApplyAddressMode(UV, AddressU, AddressV)
724 Вызывает ApplyAdaptivePageTableUniform(PageTableIndirection, Result, PageTableUniform, UV, vLevel)
725 Вызывает TextureLoadVirtualPageTableInternal(Result, PageTable0, PageTableUniform, UV, vLevel)
726 Вызывает StoreVirtualTextureFeedback(Feedback, Result.PackedRequest, Result.PendingMips)
727 Возвращает Result
```

<a id="sym-930589"></a>

## TextureLoadVirtualPageTableAdaptiveGrad

Shaders/Private/VirtualTextureCommon.ush, строка 731 · function

```
VTPageTableResult TextureLoadVirtualPageTableAdaptiveGrad(Texture2D<uint4> PageTable0,Texture2D<uint> PageTableIndirection,VTPageTableUniform PageTableUniform,float2 UV,uint AddressU,uint AddressV,MaterialFloat2 dUVdx,MaterialFloat2 dUVdy,float2 SvPositionXY,in out FVirtualTextureFeedbackParams Feedback)
```

AST · строки 731–747

```
739 Объявляет — VTPageTableResult Result = (VTPageTableResult)0;
740 Объявляет — int vLevel = TextureComputeVirtualMipLevel(Result, dUVdx * PageTableUniform.UVScale, dUVdy * PageTableUniform.UVScale, 0, SvPositionXY, PageTableUniform);
741 Записывает в UV значение UV * PageTableUniform.UVScale
742 Записывает в UV значение ApplyAddressMode(UV, AddressU, AddressV)
743 Вызывает ApplyAdaptivePageTableUniform(PageTableIndirection, Result, PageTableUniform, UV, vLevel)
744 Вызывает TextureLoadVirtualPageTableInternal(Result, PageTable0, PageTableUniform, UV, vLevel)
745 Вызывает StoreVirtualTextureFeedback(Feedback, Result.PackedRequest, Result.PendingMips)
746 Возвращает Result
```

<a id="sym-930590"></a>

## TextureLoadVirtualPageTableAdaptiveLevel

Shaders/Private/VirtualTextureCommon.ush, строка 750 · function

```
VTPageTableResult TextureLoadVirtualPageTableAdaptiveLevel(Texture2D<uint4> PageTable0,Texture2D<uint> PageTableIndirection,VTPageTableUniform PageTableUniform,float2 UV,uint AddressU,uint AddressV,MaterialFloat Level,in out FVirtualTextureFeedbackParams Feedback)
```

AST · строки 750–767

```
758 Объявляет — VTPageTableResult Result = (VTPageTableResult)0;
760 Объявляет — int vLevel = (int)floor(Level + GetGlobalVirtualTextureMipBias(PageTableUniform.MipBiasGroup)) - PageTableUniform.AdaptiveLevelBias;
761 Записывает в UV значение UV * PageTableUniform.UVScale
762 Записывает в UV значение ApplyAddressMode(UV, AddressU, AddressV)
763 Вызывает ApplyAdaptivePageTableUniform(PageTableIndirection, Result, PageTableUniform, UV, vLevel)
764 Вызывает TextureLoadVirtualPageTableInternal(Result, PageTable0, PageTableUniform, UV, vLevel)
765 Вызывает StoreVirtualTextureFeedback(Feedback, Result.PackedRequest, Result.PendingMips)
766 Возвращает Result
```

<a id="sym-930591"></a>

## TextureLoadVirtualPageTableAdaptiveLevel

Shaders/Private/VirtualTextureCommon.ush, строка 770 · function

```
VTPageTableResult TextureLoadVirtualPageTableAdaptiveLevel(Texture2D<uint4> PageTable0,Texture2D<uint> PageTableIndirection,VTPageTableUniform PageTableUniform,float2 UV,uint AddressU,uint AddressV,MaterialFloat Level)
```

AST · строки 770–785

```
777 Объявляет — VTPageTableResult Result = (VTPageTableResult)0;
779 Объявляет — int vLevel = (int)floor(Level + GetGlobalVirtualTextureMipBias(PageTableUniform.MipBiasGroup)) - PageTableUniform.AdaptiveLevelBias;
780 Записывает в UV значение UV * PageTableUniform.UVScale
781 Записывает в UV значение ApplyAddressMode(UV, AddressU, AddressV)
782 Вызывает ApplyAdaptivePageTableUniform(PageTableIndirection, Result, PageTableUniform, UV, vLevel)
783 Вызывает TextureLoadVirtualPageTableInternal(Result, PageTable0, PageTableUniform, UV, vLevel)
784 Возвращает Result
```

<a id="sym-930592"></a>

## VTUniform_Unpack

Shaders/Private/VirtualTextureCommon.ush, строка 798 · function

```
VTUniform VTUniform_Unpack(uint4 PackedUniform)
```

AST · строки 798–809

```
800 Объявляет — VTUniform result;
801 Записывает в result.pPageSize значение asfloat(PackedUniform.w)
802 Записывает в result.vPageSize значение asfloat(PackedUniform.y)
803 Записывает в result.vPageBorderSize значение asfloat(PackedUniform.z)
804 Записывает в result.FallbackValue.b значение float((PackedUniform.x >> 0) & 0xFF) * (1.0f / 255.0f)
805 Записывает в result.FallbackValue.g значение float((PackedUniform.x >> 8) & 0xFF) * (1.0f / 255.0f)
806 Записывает в result.FallbackValue.r значение float((PackedUniform.x >> 16) & 0xFF) * (1.0f / 255.0f)
807 Записывает в result.FallbackValue.a значение float((PackedUniform.x >> 24) & 0xFF) * (1.0f / 255.0f)
808 Возвращает result
```

<a id="sym-930593"></a>

## IsValid

Shaders/Private/VirtualTextureCommon.ush, строка 812 · function

```
bool IsValid(VTPageTableResult PageTableResult,uint LayerIndex)
```

AST · строки 812–816

```
814 Объявляет — const uint PackedPageTableValue = PageTableResult.PageTableValue[LayerIndex / 4u][LayerIndex & 3u];
815 Возвращает (PackedPageTableValue >> 4) != 0
```

<a id="sym-930594"></a>

## VTComputePhysicalUVs

Shaders/Private/VirtualTextureCommon.ush, строка 819 · function

```
float2 VTComputePhysicalUVs(in out VTPageTableResult PageTableResult,uint LayerIndex,VTUniform Uniform)
```

AST · строки 819–838

```
821 Объявляет — const uint PackedPageTableValue = PageTableResult.PageTableValue[LayerIndex / 4u][LayerIndex & 3u];
824 Объявляет — const uint vLevel = (PackedPageTableValue & 0xf) - PageTableResult.AllocatedAdaptiveBias;
825 Объявляет — const float UVScale = float(4096u >> vLevel) * (1.0f / 4096.0f);
828 Объявляет — const uint pPageX = PageTableResult.bPageTable32Bit ? (PackedPageTableValue >> 4) & 0xff : (PackedPageTableValue >> 4) & 0x3f;
829 Объявляет — const uint pPageY = PageTableResult.bPageTable32Bit ? (PackedPageTableValue >> 12) & 0xff : (PackedPageTableValue >> 10) & 0x3f;
831 Объявляет — const float2 vPageFrac = frac(PageTableResult.UV * UVScale);
832 Объявляет — const float2 pUV = float2(pPageX, pPageY) * Uniform.pPageSize + (vPageFrac * Uniform.vPageSize + Uniform.vPageBorderSize);
834 Объявляет — const float ddxyScale = UVScale * Uniform.vPageSize;
835 Обновляет PageTableResult.dUVdx операцией *= с ddxyScale
836 Обновляет PageTableResult.dUVdy операцией *= с ddxyScale
837 Возвращает pUV
```

<a id="sym-930595"></a>

## TextureVirtualSampleAniso

Shaders/Private/VirtualTextureCommon.ush, строка 841 · function

```
MaterialFloat4 TextureVirtualSampleAniso(Texture2D Physical,SamplerState PhysicalSampler,float2 pUV,float2 dUVdx,float2 dUVdy)
```

AST · строки 841–849

```
843 Ветка препроцессора — #if VIRTUAL_TEXTURE_ANISOTROPIC_FILTERING
844   Возвращает Physical.SampleGrad(PhysicalSampler, pUV, dUVdx, dUVdy)
845   Ветка препроцессора — #else
847     Возвращает Physical.SampleLevel(PhysicalSampler, pUV, 0.0f)
```

<a id="sym-930596"></a>

## TextureVirtualSample

Shaders/Private/VirtualTextureCommon.ush, строка 852 · function

```
MaterialFloat4 TextureVirtualSample(Texture2D Physical,SamplerState PhysicalSampler,VTPageTableResult PageTableResult,uint LayerIndex,VTUniform Uniform)
```

AST · строки 852–886

```
857 Объявляет — bool bValid = IsValid(PageTableResult, LayerIndex);
859 Объявляет — MaterialFloat4 Sample1;
860 Если (bValid)
862   Объявляет — float2 pUV = VTComputePhysicalUVs(PageTableResult, LayerIndex, Uniform);
863   Записывает в Sample1 значение TextureVirtualSampleAniso(Physical, PhysicalSampler, pUV, PageTableResult.dUVdx, PageTableResult.dUVdy)
865 Иначе
867   Записывает в Sample1 значение Uniform.FallbackValue
870 Ветка препроцессора — #if VIRTUAL_TEXTURE_MANUAL_TRILINEAR_FILTERING
871   Записывает в bValid значение IsValid(PageTableResult, LayerIndex + 8u)
872   Объявляет — MaterialFloat4 Sample2;
873   Если (bValid)
875     Объявляет — float2 pUV = VTComputePhysicalUVs(PageTableResult, LayerIndex + 8u, Uniform);
876     Записывает в Sample2 значение TextureVirtualSampleAniso(Physical, PhysicalSampler, pUV, PageTableResult.dUVdx, PageTableResult.dUVdy)
878   Иначе
880     Записывает в Sample2 значение Sample1
882   Возвращает lerp(Sample1, Sample2, PageTableResult.MipLevelFrac)
883   Ветка препроцессора — #else
884     Возвращает Sample1
```

<a id="sym-930597"></a>

## TextureVirtualSampleLevel

Shaders/Private/VirtualTextureCommon.ush, строка 889 · function

```
MaterialFloat4 TextureVirtualSampleLevel(Texture2D Physical,SamplerState PhysicalSampler,VTPageTableResult PageTableResult,uint LayerIndex,VTUniform Uniform)
```

AST · строки 889–902

```
894 Объявляет — const bool bValid = IsValid(PageTableResult, LayerIndex);
895 Если (bValid)
897   Объявляет — const float2 pUV = VTComputePhysicalUVs(PageTableResult, LayerIndex, Uniform);
899   Возвращает Physical.SampleLevel(PhysicalSampler, pUV, 0.0f)
901 Возвращает Uniform.FallbackValue
```

<a id="sym-930598"></a>

## VirtualTextureWorldToUV

Shaders/Private/VirtualTextureCommon.ush, строка 906 · function

```
float2 VirtualTextureWorldToUV(in FDFVector3 WorldPos,in FDFVector3 O,in float3 U,in float3 V)
```

AST · строки 906–911

```
909 Объявляет — float3 P = DFFastSubtractDemote(WorldPos, O);
910 Возвращает float2(dot(P, U), dot(P, V))
```

<a id="sym-930599"></a>

## VirtualTextureWorldToUV

Shaders/Private/VirtualTextureCommon.ush, строка 914 · function

```
float2 VirtualTextureWorldToUV(in FLWCVector3 WorldPos,in FLWCVector3 O,in float3 U,in float3 V)
```

AST · строки 914–919

```
917 Объявляет — float3 P = LWCToFloat(LWCSubtract(WorldPos, O));
918 Возвращает float2(dot(P, U), dot(P, V))
```

<a id="sym-930600"></a>

## VirtualTextureWorldToUV

Shaders/Private/VirtualTextureCommon.ush, строка 922 · function

```
float2 VirtualTextureWorldToUV(in float3 TranslatedWorldPos,in float3 O,in float3 U,in float3 V)
```

AST · строки 922–926

```
924 Объявляет — float3 P = TranslatedWorldPos - O;
925 Возвращает float2(dot(P, U), dot(P, V))
```

<a id="sym-930601"></a>

## VirtualTextureWorldToUVDeriv

Shaders/Private/VirtualTextureCommon.ush, строка 929 · function

```
FloatDeriv2 VirtualTextureWorldToUVDeriv(in FDFVector3Deriv WorldPos,in FDFVector3 O,in float3 U,in float3 V)
```

AST · строки 929–936

```
931 Объявляет — FloatDeriv2 Result;
932 Записывает в Result.Value значение VirtualTextureWorldToUV(WorldPos.Value, O, U, V)
933 Записывает в Result.Ddx значение float2(dot(WorldPos.Ddx, U), dot(WorldPos.Ddx, V))
934 Записывает в Result.Ddy значение float2(dot(WorldPos.Ddy, U), dot(WorldPos.Ddy, V))
935 Возвращает Result
```

<a id="sym-930602"></a>

## VirtualTextureWorldToUVDeriv

Shaders/Private/VirtualTextureCommon.ush, строка 939 · function

```
FloatDeriv2 VirtualTextureWorldToUVDeriv(in FLWCVector3Deriv WorldPos,in FLWCVector3 O,in float3 U,in float3 V)
```

AST · строки 939–946

```
941 Объявляет — FloatDeriv2 Result;
942 Записывает в Result.Value значение VirtualTextureWorldToUV(WorldPos.Value, O, U, V)
943 Записывает в Result.Ddx значение float2(dot(WorldPos.Ddx, U), dot(WorldPos.Ddx, V))
944 Записывает в Result.Ddy значение float2(dot(WorldPos.Ddy, U), dot(WorldPos.Ddy, V))
945 Возвращает Result
```

<a id="sym-930603"></a>

## VirtualTextureWorldToUVDeriv

Shaders/Private/VirtualTextureCommon.ush, строка 949 · function

```
FloatDeriv2 VirtualTextureWorldToUVDeriv(in FloatDeriv3 WorldPos,in float3 O,in float3 U,in float3 V)
```

AST · строки 949–956

```
951 Объявляет — FloatDeriv2 Result;
952 Записывает в Result.Value значение VirtualTextureWorldToUV(WorldPos.Value, O, U, V)
953 Записывает в Result.Ddx значение float2(dot(WorldPos.Ddx, U), dot(WorldPos.Ddx, V))
954 Записывает в Result.Ddy значение float2(dot(WorldPos.Ddy, U), dot(WorldPos.Ddy, V))
955 Возвращает Result
```

<a id="sym-930604"></a>

## VirtualTextureUnpackBaseColorYCoCg

Shaders/Private/VirtualTextureCommon.ush, строка 959 · function

```
float3 VirtualTextureUnpackBaseColorYCoCg(in float4 PackedValue)
```

AST · строки 959–966

```
961 Объявляет — float Y = PackedValue.a;
962 Объявляет — float Scale = 1.f / ((255.f / 8.f) * PackedValue.b + 1.f);
963 Объявляет — float Co = (PackedValue.r - 128.f / 255.f) * Scale;
964 Объявляет — float Cg = (PackedValue.g - 128.f / 255.f) * Scale;
965 Возвращает float3(Y + Co - Cg, Y + Cg, Y - Co - Cg)
```

<a id="sym-930605"></a>

## VirtualTextureUnpackNormal

Shaders/Private/VirtualTextureCommon.ush, строка 969 · function

```
float3 VirtualTextureUnpackNormal(in float2 PackedXY,in float PackedSignZ)
```

AST · строки 969–975

```
971 Объявляет — float2 NormalXY = PackedXY * (255.f / 127.f) - 1.f;
972 Объявляет — float SignZ = PackedSignZ * 2.f - 1.f;
973 Объявляет — float NormalZ = sqrt(saturate(1.0f - dot(NormalXY, NormalXY))) * SignZ;
974 Возвращает float3(NormalXY, NormalZ)
```

<a id="sym-930606"></a>

## VirtualTextureUnpackNormalBC3

Shaders/Private/VirtualTextureCommon.ush, строка 978 · function

```
float3 VirtualTextureUnpackNormalBC3(in float4 PackedValue)
```

Возвращает результат VirtualTextureUnpackNormal с аргументами PackedValue.ag, 1.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 978–981

```
980 Возвращает VirtualTextureUnpackNormal(PackedValue.ag, 1.f)
```

<a id="sym-930607"></a>

## VirtualTextureUnpackNormalBC3BC3

Shaders/Private/VirtualTextureCommon.ush, строка 984 · function

```
float3 VirtualTextureUnpackNormalBC3BC3(in float4 PackedValue0,in float4 PackedValue1)
```

AST · строки 984–987

```
986 Возвращает VirtualTextureUnpackNormal(float2(PackedValue0.a, PackedValue1.a), PackedValue1.b)
```

<a id="sym-930608"></a>

## VirtualTextureUnpackNormalBC5

Shaders/Private/VirtualTextureCommon.ush, строка 990 · function

```
float3 VirtualTextureUnpackNormalBC5(in float4 PackedValue)
```

Возвращает результат VirtualTextureUnpackNormal с аргументами PackedValue.rg, 1.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 990–993

```
992 Возвращает VirtualTextureUnpackNormal(PackedValue.rg, 1.f)
```

<a id="sym-930609"></a>

## VirtualTextureUnpackNormalBC5BC1

Shaders/Private/VirtualTextureCommon.ush, строка 996 · function

```
float3 VirtualTextureUnpackNormalBC5BC1(in float4 PackedValue0,in float4 PackedValue1)
```

AST · строки 996–999

```
998 Возвращает VirtualTextureUnpackNormal(float2(PackedValue0.x, PackedValue0.y), PackedValue1.b)
```

<a id="sym-930610"></a>

## VirtualTextureUnpackHeight

Shaders/Private/VirtualTextureCommon.ush, строка 1002 · function

```
float VirtualTextureUnpackHeight(in float4 PackedValue,in float2 UnpackHeightScaleBias)
```

AST · строки 1002–1005

```
1004 Возвращает PackedValue.r * UnpackHeightScaleBias.x + UnpackHeightScaleBias.y
```

<a id="sym-930611"></a>

## VirtualTextureUnpackNormalBGR565

Shaders/Private/VirtualTextureCommon.ush, строка 1008 · function

```
float3 VirtualTextureUnpackNormalBGR565(in float4 PackedValue)
```

Возвращает результат VirtualTextureUnpackNormal с аргументами PackedValue.xz, 1.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1008–1012

```
1011 Возвращает VirtualTextureUnpackNormal(PackedValue.xz, 1.0)
```

<a id="sym-930612"></a>

## VirtualTextureUnpackBaseColorSRGB

Shaders/Private/VirtualTextureCommon.ush, строка 1015 · function

```
float3 VirtualTextureUnpackBaseColorSRGB(in float4 PackedValue)
```

Возвращает результат sRGBToLinear с аргументами PackedValue.rgb. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1015–1018

```
1017 Возвращает sRGBToLinear(PackedValue.rgb)
```

<a id="sym-930613"></a>

## PackRG32

Shaders/Private/VirtualTextureCompress.usf, строка 73 · function

```
uint4 PackRG32(in uint2 u2)
```

AST · строки 73–80

```
75 Объявляет — uint x0 = (u2.x >> 16) & 0x0000ffff;
76 Объявляет — uint y0 = (u2.y >> 16) & 0x0000ffff;
77 Объявляет — uint x1 = (u2.x) & 0x0000ffff;
78 Объявляет — uint y1 = (u2.y) & 0x0000ffff;
79 Возвращает uint4(x1, x0, y1, y0)
```

<a id="sym-930614"></a>

## PackRG32

Shaders/Private/VirtualTextureCompress.usf, строка 82 · function

```
uint2 PackRG32(in uint2 u2)
```

AST · строки 82–85

```
84 Возвращает u2
```

<a id="sym-930615"></a>

## GetSourceUV

Shaders/Private/VirtualTextureCompress.usf, строка 89 · function

```
float3 GetSourceUV(float2 UV,uint3 ThreadId)
```

Возвращает результат float3 с аргументами UV, ThreadId.z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает float3(UV, ThreadId.z)
```

<a id="sym-930616"></a>

## GetSourceUV

Shaders/Private/VirtualTextureCompress.usf, строка 91 · function

```
float2 GetSourceUV(float2 UV,uint3 ThreadId)
```

AST · строки 91–91

```
91 Возвращает UV
```

<a id="sym-930617"></a>

## GetDestPos

Shaders/Private/VirtualTextureCompress.usf, строка 95 · function

```
uint3 GetDestPos(uint LayerIndex,uint3 ThreadId)
```

AST · строки 95–95

```
95 Возвращает ThreadId
```

<a id="sym-930618"></a>

## GetDestPos

Shaders/Private/VirtualTextureCompress.usf, строка 97 · function

```
uint2 GetDestPos(uint LayerIndex,uint3 ThreadId)
```

AST · строки 97–104

```
100 Объявляет — uint BatchIndex = clamp(ThreadId.z, 0, MAX_BATCH_SIZE - 1);
101 Объявляет — uint ArrayIndex = (BatchIndex * MAX_DST_LAYERS + LayerIndex) * 2;
102 Объявляет — uint2 BasePos = uint2(GET_SCALAR_ARRAY_ELEMENT(DestPos, ArrayIndex), GET_SCALAR_ARRAY_ELEMENT(DestPos, (ArrayIndex + 1)));
103 Возвращает BasePos + ThreadId.xy
```

<a id="sym-930619"></a>

## ReadBlockRGB

Shaders/Private/VirtualTextureCompress.usf, строка 133 · prototype

```
ReadBlockRGB(RenderTexture0,TextureSampler0,GetSourceUV (SampleUV,ThreadId),TexelUVSize,BlockBaseColor)
```

Вхождение вызова · строки 133–133

```
133 В теле другой функции вызывается ReadBlockRGB(RenderTexture0, TextureSampler0, GetSourceUV(SampleUV, ThreadId), TexelUVSize, BlockBaseColor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930620"></a>

## ReadBlockRGB

Shaders/Private/VirtualTextureCompress.usf, строка 172 · prototype

```
ReadBlockRGB(RenderTexture0,TextureSampler0,GetSourceUV (SampleUV,ThreadId),TexelUVSize,BlockBaseColor)
```

Вхождение вызова · строки 172–172

```
172 В теле другой функции вызывается ReadBlockRGB(RenderTexture0, TextureSampler0, GetSourceUV(SampleUV, ThreadId), TexelUVSize, BlockBaseColor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930621"></a>

## ReadBlockXY

Shaders/Private/VirtualTextureCompress.usf, строка 176 · prototype

```
ReadBlockXY(RenderTexture1,TextureSampler1,GetSourceUV (SampleUV,ThreadId),TexelUVSize,BlockNormalX,BlockNormalY)
```

Вхождение вызова · строки 176–176

```
176 В теле другой функции вызывается ReadBlockXY(RenderTexture1, TextureSampler1, GetSourceUV(SampleUV, ThreadId), TexelUVSize, BlockNormalX, BlockNormalY). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930622"></a>

## ReadBlockRGB

Shaders/Private/VirtualTextureCompress.usf, строка 179 · prototype

```
ReadBlockRGB(RenderTexture2,TextureSampler2,GetSourceUV (SampleUV,ThreadId),TexelUVSize,BlockSpecular)
```

Вхождение вызова · строки 179–179

```
179 В теле другой функции вызывается ReadBlockRGB(RenderTexture2, TextureSampler2, GetSourceUV(SampleUV, ThreadId), TexelUVSize, BlockSpecular). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930623"></a>

## ReadBlockRGB

Shaders/Private/VirtualTextureCompress.usf, строка 216 · prototype

```
ReadBlockRGB(RenderTexture0,TextureSampler0,GetSourceUV (SampleUV,ThreadId),TexelUVSize,BlockBaseColor)
```

Вхождение вызова · строки 216–216

```
216 В теле другой функции вызывается ReadBlockRGB(RenderTexture0, TextureSampler0, GetSourceUV(SampleUV, ThreadId), TexelUVSize, BlockBaseColor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930624"></a>

## ReadBlockRGB

Shaders/Private/VirtualTextureCompress.usf, строка 221 · prototype

```
ReadBlockRGB(RenderTexture1,TextureSampler2,GetSourceUV (SampleUV,ThreadId),TexelUVSize,BlockNormalXRougnnessY)
```

Вхождение вызова · строки 221–221

```
221 В теле другой функции вызывается ReadBlockRGB(RenderTexture1, TextureSampler2, GetSourceUV(SampleUV, ThreadId), TexelUVSize, BlockNormalXRougnnessY). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930625"></a>

## ReadBlockRGB

Shaders/Private/VirtualTextureCompress.usf, строка 270 · prototype

```
ReadBlockRGB(RenderTexture0,TextureSampler0,GetSourceUV (SampleUV,ThreadId),TexelUVSize,BlockBaseColor)
```

Вхождение вызова · строки 270–270

```
270 В теле другой функции вызывается ReadBlockRGB(RenderTexture0, TextureSampler0, GetSourceUV(SampleUV, ThreadId), TexelUVSize, BlockBaseColor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930626"></a>

## ReadBlockXY

Shaders/Private/VirtualTextureCompress.usf, строка 274 · prototype

```
ReadBlockXY(RenderTexture1,TextureSampler1,GetSourceUV (SampleUV,ThreadId),TexelUVSize,BlockNormalX,BlockNormalY)
```

Вхождение вызова · строки 274–274

```
274 В теле другой функции вызывается ReadBlockXY(RenderTexture1, TextureSampler1, GetSourceUV(SampleUV, ThreadId), TexelUVSize, BlockNormalX, BlockNormalY). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930627"></a>

## ReadBlockRGB

Shaders/Private/VirtualTextureCompress.usf, строка 277 · prototype

```
ReadBlockRGB(RenderTexture2,TextureSampler2,GetSourceUV (SampleUV,ThreadId),TexelUVSize,BlockSpecular)
```

Вхождение вызова · строки 277–277

```
277 В теле другой функции вызывается ReadBlockRGB(RenderTexture2, TextureSampler2, GetSourceUV(SampleUV, ThreadId), TexelUVSize, BlockSpecular). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930628"></a>

## ReadBlockRGB

Shaders/Private/VirtualTextureCompress.usf, строка 335 · prototype

```
ReadBlockRGB(RenderTexture0,TextureSampler0,GetSourceUV (SampleUV,ThreadId),TexelUVSize,BlockBaseColor)
```

Вхождение вызова · строки 335–335

```
335 В теле другой функции вызывается ReadBlockRGB(RenderTexture0, TextureSampler0, GetSourceUV(SampleUV, ThreadId), TexelUVSize, BlockBaseColor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930629"></a>

## ReadBlockXYA

Shaders/Private/VirtualTextureCompress.usf, строка 340 · prototype

```
ReadBlockXYA(RenderTexture1,TextureSampler1,GetSourceUV (SampleUV,ThreadId),TexelUVSize,BlockNormalX,BlockNormalY,BlockMask)
```

Вхождение вызова · строки 340–340

```
340 В теле другой функции вызывается ReadBlockXYA(RenderTexture1, TextureSampler1, GetSourceUV(SampleUV, ThreadId), TexelUVSize, BlockNormalX, BlockNormalY, BlockMask). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930630"></a>

## ReadBlockRGB

Shaders/Private/VirtualTextureCompress.usf, строка 343 · prototype

```
ReadBlockRGB(RenderTexture2,TextureSampler2,GetSourceUV (SampleUV,ThreadId),TexelUVSize,BlockSpecular)
```

Вхождение вызова · строки 343–343

```
343 В теле другой функции вызывается ReadBlockRGB(RenderTexture2, TextureSampler2, GetSourceUV(SampleUV, ThreadId), TexelUVSize, BlockSpecular). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930631"></a>

## ReadBlockRGB

Shaders/Private/VirtualTextureCompress.usf, строка 403 · prototype

```
ReadBlockRGB(RenderTexture0,TextureSampler0,GetSourceUV (SampleUV,ThreadId),TexelUVSize,BlockXYZ)
```

Вхождение вызова · строки 403–403

```
403 В теле другой функции вызывается ReadBlockRGB(RenderTexture0, TextureSampler0, GetSourceUV(SampleUV, ThreadId), TexelUVSize, BlockXYZ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930632"></a>

## ReadBlockX

Shaders/Private/VirtualTextureCompress.usf, строка 406 · prototype

```
ReadBlockX(RenderTexture1,TextureSampler0,GetSourceUV (SampleUV,ThreadId),TexelUVSize,BlockW)
```

Вхождение вызова · строки 406–406

```
406 В теле другой функции вызывается ReadBlockX(RenderTexture1, TextureSampler0, GetSourceUV(SampleUV, ThreadId), TexelUVSize, BlockW). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930633"></a>

## ReadBlockX

Shaders/Private/VirtualTextureCompress.usf, строка 448 · prototype

```
ReadBlockX(RenderTexture0,TextureSampler0,GetSourceUV (SampleUV,ThreadId),TexelUVSize,Block)
```

Вхождение вызова · строки 448–448

```
448 В теле другой функции вызывается ReadBlockX(RenderTexture0, TextureSampler0, GetSourceUV(SampleUV, ThreadId), TexelUVSize, Block). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930634"></a>

## MainVS

Shaders/Private/VirtualTextureMaterial.usf, строка 25 · function

```
void MainVS(FVertexFactoryInput Input,out FVirtualTextureVSOutput Output)
```

AST · строки 25–54

```
30 Записывает в ResolvedView значение ResolveView()
32 Объявляет — FVertexFactoryIntermediates VFIntermediates = GetVertexFactoryIntermediates(Input);
34 Ветка препроцессора — #if VF_PER_PIXEL_HEIGHTMAP
35   Если (HasVertexFactoryPerPixelHeight())
39     Записывает в VFIntermediates.LocalPosition.z значение 0
43 Объявляет — float4 WorldPosition = VertexFactoryGetWorldPosition(Input, VFIntermediates);
44 Объявляет — float3x3 TangentToLocal = VertexFactoryGetTangentToLocal(Input, VFIntermediates);
45 Объявляет — FMaterialVertexParameters VertexParameters = GetMaterialVertexParameters(Input, VFIntermediates, WorldPosition.xyz, TangentToLocal);
48 Объявляет — float4 RasterizedWorldPosition = VertexFactoryGetRasterizedWorldPosition(Input, VFIntermediates, WorldPosition);
49 Объявляет — float4 ClipSpacePosition = mul(RasterizedWorldPosition, ResolvedView.TranslatedWorldToClip);
50 Записывает в Output.Position значение ClipSpacePosition
53 Записывает в Output.FactoryInterpolants значение VertexFactoryGetInterpolantsVSToPS(Input, VFIntermediates, VertexParameters)
```

<a id="sym-930635"></a>

## PackNormal

Shaders/Private/VirtualTextureMaterial.usf, строка 59 · function

```
float3 PackNormal(in float3 N)
```

AST · строки 59–62

```
61 Возвращает normalize(N) * (127.f / 255.f) + (127.f / 255.f)
```

<a id="sym-930636"></a>

## PackWorldHeight

Shaders/Private/VirtualTextureMaterial.usf, строка 66 · function

```
float PackWorldHeight(in FDFScalar Height,in float2 PackHeightScaleBias)
```

AST · строки 66–69

```
68 Возвращает saturate(DFFastAddDemote(DFMultiply(Height, PackHeightScaleBias.x), PackHeightScaleBias.y))
```

<a id="sym-930637"></a>

## FPixelShaderInOut_MainPS

Shaders/Private/VirtualTextureMaterial.usf, строка 71 · function

```
void FPixelShaderInOut_MainPS(in FVertexFactoryInterpolantsVSToPS Interpolants,inout FPixelShaderIn In,inout FPixelShaderOut Out)
```

AST · строки 71–160

```
76 Записывает в ResolvedView значение ResolveView()
78 Объявляет — FMaterialPixelParameters MaterialParameters = GetMaterialPixelParameters(Interpolants, In.SvPosition);
80 Объявляет — FPixelMaterialInputs PixelMaterialInputs;
81 Вызывает CalcPixelMaterialInputs(MaterialParameters, PixelMaterialInputs)
83 Объявляет — float4 ScreenPosition = SvPositionToResolvedScreenPosition(In.SvPosition);
84 Объявляет — float3 TranslatedWorldPosition = SvPositionToResolvedTranslatedWorld(In.SvPosition);
86 Ветка препроцессора — #if VF_PER_PIXEL_HEIGHTMAP
87   Если (HasVertexFactoryPerPixelHeight())
91     Объявляет — float3 LocalPositionDelta = float3(0, 0, GetVertexFactoryPerPixelHeight(Interpolants));
92     Обновляет TranslatedWorldPosition операцией += с TransformLocalVectorToWorld(MaterialParameters, LocalPositionDelta)
96 Вызывает CalcMaterialParametersEx(MaterialParameters, PixelMaterialInputs, In.SvPosition, ScreenPosition, In.bIsFrontFace, TranslatedWorldPosition, TranslatedWorldPosition)
98 Ветка препроцессора — #if VIRTUAL_TEXTURE_OUTPUT
100   Объявляет — half3 BaseColor = GetVirtualTextureOutput0(MaterialParameters);
101   Объявляет — half Specular = GetVirtualTextureOutput1(MaterialParameters);
102   Объявляет — half Roughness = GetVirtualTextureOutput2(MaterialParameters);
103   Объявляет — half3 Normal = GetVirtualTextureOutput3(MaterialParameters);
104   Объявляет — FDFScalar WorldHeight = WSToDF(GetVirtualTextureOutput4_LWC(MaterialParameters));
105   Объявляет — half Opacity = GetVirtualTextureOutput5(MaterialParameters);
106   Объявляет — half Mask = GetVirtualTextureOutput6(MaterialParameters);
107   Объявляет — half Displacement = GetVirtualTextureOutput7(MaterialParameters);
108   Объявляет — half4 Mask4 = GetVirtualTextureOutput8(MaterialParameters);
109   Ветка препроцессора — #else
111     Объявляет — half3 BaseColor = GetMaterialBaseColor(PixelMaterialInputs);
112     Объявляет — half Specular = GetMaterialSpecular(PixelMaterialInputs);
113     Объявляет — half Roughness = GetMaterialRoughness(PixelMaterialInputs);
114     Объявляет — half3 Normal = MaterialParameters.WorldNormal;
115     Объявляет — FDFScalar WorldHeight = WSToDF(WSGetZ(GetWorldPosition(MaterialParameters)));
116     Объявляет — half Opacity = GetMaterialOpacity(PixelMaterialInputs);
117     Объявляет — half Mask = 0.f;
118     Объявляет — half Displacement = 0.f;
119     Объявляет — half4 Mask4 = 0.f;
123 Если (RuntimeVirtualTexturePassParameters.FixedColor.w > 0)
125   Записывает в BaseColor значение lerp(BaseColor, RuntimeVirtualTexturePassParameters.FixedColor.xyz, RuntimeVirtualTexturePassParameters.FixedColor.w)
126   Записывает в Displacement значение lerp(Displacement, RuntimeVirtualTexturePassParameters.FixedColor.x, RuntimeVirtualTexturePassParameters.FixedColor.w)
130 Если (RuntimeVirtualTexturePassParameters.MipColorAndSize.w < 1)
132   Если (any(abs(ScreenPosition.xy) > RuntimeVirtualTexturePassParameters.MipColorAndSize.w))
134     Записывает в BaseColor значение RuntimeVirtualTexturePassParameters.MipColorAndSize.xyz
138 Ветка препроцессора — #if OUT_BASECOLOR
139   Записывает в Out.MRT[0] значение float4(BaseColor, 1.f) * Opacity
140   Ветка препроцессора — #elif OUT_BASECOLOR_NORMAL_ROUGHNESS
141     Объявляет — float3 PackedNormal = PackNormal(Normal);
143     Записывает в Out.MRT[0] значение float4(LinearToSrgb(BaseColor), 1.f) * Opacity
145     Записывает в Out.MRT[1] значение float4(PackedNormal.x, Roughness, PackedNormal.y, 1.f) * Opacity
146     Ветка препроцессора — #elif OUT_BASECOLOR_NORMAL_SPECULAR
147       Объявляет — float3 PackedNormal = PackNormal(Normal);
148       Записывает в Out.MRT[0] значение float4(BaseColor, 1.f) * Opacity
149       Записывает в Out.MRT[1] значение float4(PackedNormal.xy, Mask, 1.f) * Opacity
150       Записывает в Out.MRT[2] значение float4(Specular, Roughness, PackedNormal.z, 1.f) * Opacity
151       Ветка препроцессора — #elif OUT_MASK4
152         Записывает в Out.MRT[0] значение float4(Mask4.xyz, 1.f) * Opacity
153         Записывает в Out.MRT[1] значение float4(Mask4.w, 0.f, 0.f, 1.f) * Opacity
154         Ветка препроцессора — #elif OUT_WORLDHEIGHT
155           Объявляет — float PackedHeight = PackWorldHeight(WorldHeight, RuntimeVirtualTexturePassParameters.PackHeight);
156           Записывает в Out.MRT[0] значение float4(PackedHeight, 0.f, 0.f, 1.f)
157           Ветка препроцессора — #elif OUT_DISPLACEMENT
158             Записывает в Out.MRT[0] значение float4(Displacement, 0.f, 0.f, 1.f) * Opacity
```

<a id="sym-930638"></a>

## GetRuntimeVirtualTextureMipLevel

Shaders/Private/VirtualTextureMaterial.ush, строка 31 · function

```
float4 GetRuntimeVirtualTextureMipLevel()
```

AST · строки 31–38

```
33 Ветка препроцессора — #if IS_VIRTUAL_TEXTURE_MATERIAL
34   Возвращает RuntimeVirtualTexturePassParameters.MipLevel
35   Ветка препроцессора — #else
36     Возвращает 0
```

<a id="sym-930639"></a>

## GetRuntimeVirtualTextureCustomData

Shaders/Private/VirtualTextureMaterial.ush, строка 40 · function

```
float4 GetRuntimeVirtualTextureCustomData()
```

AST · строки 40–47

```
42 Ветка препроцессора — #if IS_VIRTUAL_TEXTURE_MATERIAL
43   Возвращает RuntimeVirtualTexturePassParameters.CustomMaterialData
44   Ветка препроцессора — #else
45     Возвращает 0
```

<a id="sym-930640"></a>

## IsRuntimeVirtualTextureBaseColor

Shaders/Private/VirtualTextureMaterial.ush, строка 49 · function

```
bool IsRuntimeVirtualTextureBaseColor()
```

AST · строки 49–52

```
51 Возвращает (IS_VIRTUAL_TEXTURE_MATERIAL && OUT_BASECOLOR)
```

<a id="sym-930641"></a>

## IsRuntimeVirtualTextureBaseColorNormalRoughness

Shaders/Private/VirtualTextureMaterial.ush, строка 54 · function

```
bool IsRuntimeVirtualTextureBaseColorNormalRoughness()
```

AST · строки 54–57

```
56 Возвращает (IS_VIRTUAL_TEXTURE_MATERIAL && OUT_BASECOLOR_NORMAL_ROUGHNESS)
```

<a id="sym-930642"></a>

## IsRuntimeVirtualTextureBaseColorNormalSpecular

Shaders/Private/VirtualTextureMaterial.ush, строка 59 · function

```
bool IsRuntimeVirtualTextureBaseColorNormalSpecular()
```

AST · строки 59–62

```
61 Возвращает (IS_VIRTUAL_TEXTURE_MATERIAL && OUT_BASECOLOR_NORMAL_SPECULAR)
```

<a id="sym-930643"></a>

## IsRuntimeVirtualTextureMask4

Shaders/Private/VirtualTextureMaterial.ush, строка 64 · function

```
bool IsRuntimeVirtualTextureMask4()
```

AST · строки 64–67

```
66 Возвращает (IS_VIRTUAL_TEXTURE_MATERIAL && OUT_MASK4)
```

<a id="sym-930644"></a>

## IsRuntimeVirtualTextureWorldHeight

Shaders/Private/VirtualTextureMaterial.ush, строка 69 · function

```
bool IsRuntimeVirtualTextureWorldHeight()
```

AST · строки 69–72

```
71 Возвращает (IS_VIRTUAL_TEXTURE_MATERIAL && OUT_WORLDHEIGHT)
```

<a id="sym-930645"></a>

## IsRuntimeVirtualTextureDisplacement

Shaders/Private/VirtualTextureMaterial.ush, строка 74 · function

```
bool IsRuntimeVirtualTextureDisplacement()
```

AST · строки 74–77

```
76 Возвращает (IS_VIRTUAL_TEXTURE_MATERIAL && OUT_DISPLACEMENT)
```

<a id="sym-930646"></a>

## IntToColor

Shaders/Private/Visualization.ush, строка 8 · function

```
float3 IntToColor(uint Index)
```

AST · строки 8–20

```
10 Объявляет — uint Hash = MurmurMix(Index);
12 Объявляет — float3 Color = float3 ( (Hash >> 0) & 255, (Hash >> 8) & 255, (Hash >> 16) & 255 );
19 Возвращает Color * (1.0f / 255.0f)
```

<a id="sym-930647"></a>

## HUEtoRGB

Shaders/Private/Visualization.ush, строка 22 · function

```
float3 HUEtoRGB(in float H)
```

AST · строки 22–28

```
24 Объявляет — float R = abs(H * 6 - 3) - 1;
25 Объявляет — float G = 2 - abs(H * 6 - 2);
26 Объявляет — float B = 2 - abs(H * 6 - 4);
27 Возвращает saturate(float3(R, G, B))
```

<a id="sym-930648"></a>

## HSVtoRGB

Shaders/Private/Visualization.ush, строка 30 · function

```
float3 HSVtoRGB(in float3 HSV)
```

AST · строки 30–34

```
32 Объявляет — float3 RGB = HUEtoRGB(HSV.x);
33 Возвращает ((RGB - 1) * HSV.y + 1) * HSV.z
```

<a id="sym-930649"></a>

## GetColorCode

Shaders/Private/Visualization.ush, строка 36 · function

```
float3 GetColorCode(float x)
```

AST · строки 36–40

```
38 Объявляет — float c = (1 - saturate(x)) * 0.6;
39 Возвращает x > 0 ? HSVtoRGB(float3(c, 1, 1)) : float3(0, 0, 0)
```

<a id="sym-930650"></a>

## GreenToRedHUE

Shaders/Private/Visualization.ush, строка 42 · function

```
float3 GreenToRedHUE(float s)
```

AST · строки 42–45

```
44 Возвращает HUEtoRGB(lerp(0.333333f, 0.0f, saturate(s)))
```

<a id="sym-930651"></a>

## GreenToRedTurbo

Shaders/Private/Visualization.ush, строка 47 · function

```
float3 GreenToRedTurbo(float s)
```

AST · строки 47–50

```
49 Возвращает ColorMapTurbo(lerp(0.5f, 1.0f, saturate(s)))
```

<a id="sym-930652"></a>

## BlueGreenRedColorMap

Shaders/Private/Visualization.ush, строка 52 · function

```
float3 BlueGreenRedColorMap(float t)
```

AST · строки 52–55

```
54 Возвращает (0.75f * t + 0.25f) * saturate(2.0 - abs(float3(4, 2, 0) - 4.0 * t))
```

<a id="sym-930653"></a>

## BufferOffsetAtPixel

Shaders/Private/VisualizeRayBuffer.usf, строка 14 · function

```
uint BufferOffsetAtPixel(uint2 Pixel)
```

AST · строки 14–17

```
16 Возвращает Pixel.y * View.BufferSizeAndInvSize.x + Pixel.x
```

<a id="sym-930654"></a>

## SCREEN_PASS_TEXTURE_VIEWPORT

Shaders/Private/VisualizeVirtualTexture.usf, строка 8 · prototype

```
Input SCREEN_PASS_TEXTURE_VIEWPORT(Output)
```

[Одноимённые определения макроса](macros.md#macro-1765)

<a id="sym-930655"></a>

## SetGBufferForUnlit

Shaders/Private/VisualizeVolumetricLightmap.usf, строка 116 · prototype

```
SetGBufferForUnlit(OutGBufferB)
```

Комментарий исходника

```
Shading model unlit
```

<a id="sym-930656"></a>

## ComputeLight0VolumeShadowing

Shaders/Private/VolumeLightingCommonSampling.ush, строка 17 · function

```
float ComputeLight0VolumeShadowing(float3 TranslatedWorldPositionForLighting,bool bPointLight,bool bSpotLight,inout bool bShadowFactorValid)
```

Границы Ctags с фрагментами · строки 17–155

```
44 Объявляет — float ShadowFactor = 1;
45 Записывает в bShadowFactorValid значение false
47 Вложенное определение — BRANCH
```

<a id="sym-930657"></a>

## VolumetricCloudCalcPixelMaterialInputs

Shaders/Private/VolumetricCloud.usf, строка 96 · function

```
void VolumetricCloudCalcPixelMaterialInputs(in out FMaterialPixelParameters Parameters,in out FPixelMaterialInputs PixelMaterialInputs)
```

AST с фрагментами · строки 96–107

```
99 Ветка препроцессора — #if USE_ANALYTIC_DERIVATIVES
100   Если (!TEXTURE_SAMPLE_DEBUG || View.GeneralPurposeTweak >= 1.0f)
101     Вызывает CalcPixelMaterialInputsAnalyticDerivatives(Parameters, PixelMaterialInputs)
102   Фрагмент с неоднозначным синтаксисом — else
105 Вызывает CalcPixelMaterialInputs(Parameters, PixelMaterialInputs)
```

<a id="sym-930658"></a>

## SampleExtinctionCoefficients

Shaders/Private/VolumetricCloud.usf, строка 109 · function

```
float3 SampleExtinctionCoefficients(in FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 109–121

```
111 Объявляет — float3 Extinction = 0.0f;
112 Ветка препроцессора — #if TEMPLATE_USES_SUBSTRATE
113   Объявляет — FSubstrateBSDF BSDF = PixelMaterialInputs.FrontMaterial.InlinedBSDF;
114   Записывает в Extinction значение VOLUMETRICFOGCLOUD_EXTINCTION(BSDF).rgb
115   Ветка препроцессора — #else
116     Ветка препроцессора — #if !MATERIAL_SHADINGMODEL_UNLIT
117       Записывает в Extinction значение GetMaterialSubsurfaceDataRaw(PixelMaterialInputs).rgb
120 Возвращает clamp(Extinction, 0.0f, 65000.0f)
```

<a id="sym-930659"></a>

## SampleEmissive

Shaders/Private/VolumetricCloud.usf, строка 123 · function

```
float3 SampleEmissive(in FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 123–133

```
125 Объявляет — float3 EmissiveColor = 0.0f;
126 Ветка препроцессора — #if TEMPLATE_USES_SUBSTRATE
127   Объявляет — FSubstrateBSDF BSDF = PixelMaterialInputs.FrontMaterial.InlinedBSDF;
128   Записывает в EmissiveColor значение BSDF_GETEMISSIVE(BSDF).rgb
129   Ветка препроцессора — #else
130     Записывает в EmissiveColor значение GetMaterialEmissiveRaw(PixelMaterialInputs).rgb
132 Возвращает clamp(EmissiveColor, 0.0f, 65000.0f)
```

<a id="sym-930660"></a>

## SampleAlbedo

Shaders/Private/VolumetricCloud.usf, строка 135 · function

```
float3 SampleAlbedo(in FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 135–147

```
137 Объявляет — float3 Albedo = 0.0f;
138 Ветка препроцессора — #if TEMPLATE_USES_SUBSTRATE
139   Объявляет — FSubstrateBSDF BSDF = PixelMaterialInputs.FrontMaterial.InlinedBSDF;
140   Записывает в Albedo значение VOLUMETRICFOGCLOUD_ALBEDO(BSDF).rgb
141   Ветка препроцессора — #else
142     Ветка препроцессора — #if !MATERIAL_SHADINGMODEL_UNLIT
143       Записывает в Albedo значение GetMaterialBaseColor(PixelMaterialInputs).rgb * View.DiffuseOverrideParameter.w + View.DiffuseOverrideParameter.xyz
146 Возвращает saturate(Albedo)
```

<a id="sym-930661"></a>

## SampleAmbientOcclusion

Shaders/Private/VolumetricCloud.usf, строка 149 · function

```
float SampleAmbientOcclusion(in FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 149–159

```
151 Объявляет — float AO = 0.0f;
152 Ветка препроцессора — #if TEMPLATE_USES_SUBSTRATE
153   Объявляет — FSubstrateBSDF BSDF = PixelMaterialInputs.FrontMaterial.InlinedBSDF;
154   Записывает в AO значение VOLUMETRICFOGCLOUD_AO(BSDF)
155   Ветка препроцессора — #else
156     Записывает в AO значение GetMaterialAmbientOcclusion(PixelMaterialInputs)
158 Возвращает AO
```

<a id="sym-930662"></a>

## ConvertCloudPixelMaterialInputsToWorkingColorSpace

Shaders/Private/VolumetricCloud.usf, строка 161 · function

```
void ConvertCloudPixelMaterialInputsToWorkingColorSpace(inout FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 161–189

```
163 Ветка препроцессора — #if !WORKING_COLOR_SPACE_IS_SRGB
165   Объявляет — float3 ExtinctionSRGB = SampleExtinctionCoefficients(PixelMaterialInputs);
166   Объявляет — float3 AlbedoSRGB = SampleAlbedo(PixelMaterialInputs);
167   Объявляет — float3 EmissiveSRGB = SampleEmissive(PixelMaterialInputs);
174   Объявляет — float3 ExtinctionWCS = SRGBCoefficientsToWorkingColorSpace(ExtinctionSRGB);
175   Объявляет — float3 AlbedoWCS = SRGBColorToWorkingColorSpace(AlbedoSRGB);
176   Объявляет — float3 EmissiveWCS = SRGBColorToWorkingColorSpace(EmissiveSRGB);
178   Ветка препроцессора — #if TEMPLATE_USES_SUBSTRATE
179     Записывает в VOLUMETRICFOGCLOUD_EXTINCTION(PixelMaterialInputs.FrontMaterial.InlinedBSDF) значение ExtinctionWCS
180     Записывает в VOLUMETRICFOGCLOUD_ALBEDO(PixelMaterialInputs.FrontMaterial.InlinedBSDF) значение AlbedoWCS
181     Записывает в BSDF_GETEMISSIVE(PixelMaterialInputs.FrontMaterial.InlinedBSDF) значение EmissiveWCS
182     Ветка препроцессора — #else
184       Записывает в PixelMaterialInputs.Subsurface.rgb значение ExtinctionWCS
185       Записывает в PixelMaterialInputs.BaseColor значение AlbedoWCS
186       Записывает в PixelMaterialInputs.EmissiveColor значение EmissiveWCS
```

<a id="sym-930663"></a>

## RayIntersectSphereSolution

Shaders/Private/VolumetricCloud.usf, строка 229 · function

```
bool RayIntersectSphereSolution(float3 RayOrigin,float3 RayDirection,float4 Sphere,inout float2 Solutions)
```

AST с фрагментами · строки 229–251

```
231 Объявляет — float3 LocalPosition = RayOrigin - Sphere.xyz;
232 Объявляет — float LocalPositionSqr = dot(LocalPosition, LocalPosition);
234 Объявляет — float3 QuadraticCoef;
235 Записывает в QuadraticCoef.x значение dot(RayDirection, RayDirection)
236 Записывает в QuadraticCoef.y значение 2 * dot(RayDirection, LocalPosition)
237 Записывает в QuadraticCoef.z значение LocalPositionSqr - Sphere.w * Sphere.w
239 Объявляет — float Discriminant = QuadraticCoef.y * QuadraticCoef.y - 4 * QuadraticCoef.x * QuadraticCoef.z;
242 Объявляет — FLATTEN if (Discriminant >= 0)
245 Объявляет — float SqrtDiscriminant = sqrt(Discriminant);
246 Записывает в Solutions значение (-QuadraticCoef.y + float2(-1, 1) * SqrtDiscriminant) / (2 * QuadraticCoef.x)
247 Возвращает true
250 Возвращает false
```

<a id="sym-930664"></a>

## SamplePhaseFunction

Shaders/Private/VolumetricCloud.usf, строка 327 · function

```
float SamplePhaseFunction(in float PhaseCosTheta,in float PhaseG,in float PhaseG2,in float PhaseBlend)
```

AST · строки 327–336

```
329 Записывает в PhaseG значение clamp(PhaseG, -0.999f, 0.999f)
330 Записывает в PhaseG2 значение clamp(PhaseG2, -0.999f, 0.999f)
331 Записывает в PhaseBlend значение clamp(PhaseBlend, 0.0f, 1.0f)
332 Объявляет — float MiePhaseValueLight0 = HenyeyGreensteinPhase(PhaseG, -PhaseCosTheta);
333 Объявляет — float MiePhaseValueLight1 = HenyeyGreensteinPhase(PhaseG2, -PhaseCosTheta);
334 Объявляет — const float Phase = MiePhaseValueLight0 + PhaseBlend * (MiePhaseValueLight1 - MiePhaseValueLight0);
335 Возвращает Phase
```

<a id="sym-930665"></a>

## MATVEC_Max

Shaders/Private/VolumetricCloud.usf, строка 357 · function

```
float MATVEC_Max(float3 C)
```

Возвращает результат max3 с аргументами C.r, C.g, C.b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–357

```
357 Возвращает max3(C.r, C.g, C.b)
```

<a id="sym-930666"></a>

## MATVEC_Min

Shaders/Private/VolumetricCloud.usf, строка 358 · function

```
float MATVEC_Min(float3 C)
```

Возвращает результат min3 с аргументами C.r, C.g, C.b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–358

```
358 Возвращает min3(C.r, C.g, C.b)
```

<a id="sym-930667"></a>

## MATVEC_Avg

Shaders/Private/VolumetricCloud.usf, строка 359 · function

```
float MATVEC_Avg(float3 C)
```

Возвращает результат dot с аргументами C, 1.0f / 3.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–359

```
359 Возвращает dot(C, 1.0f / 3.0f)
```

<a id="sym-930668"></a>

## SetupParticipatingMediaContext

Shaders/Private/VolumetricCloud.usf, строка 374 · function

```
ParticipatingMediaContext SetupParticipatingMediaContext(MATVEC BaseAlbedo,MATVEC BaseExtinctionCoefficients,float MsSFactor,float MsEFactor,float3 InitialTransmittanceToLight0,float3 InitialTransmittanceToLight1)
```

AST с фрагментами · строки 374–402

```
376 Объявляет — const MATVEC ScatteringCoefficients = BaseAlbedo * BaseExtinctionCoefficients;
379 Объявляет — ParticipatingMediaContext PMC;
380 Записывает в PMC.ScatteringCoefficients[0] значение ScatteringCoefficients
381 Записывает в PMC.ExtinctionCoefficients[0] значение BaseExtinctionCoefficients
382 Записывает в PMC.TransmittanceToLight0[0] значение InitialTransmittanceToLight0
383 Ветка препроцессора — #if CLOUD_SAMPLE_SECOND_LIGHT
384   Записывает в PMC.TransmittanceToLight1[0] значение InitialTransmittanceToLight1
387 Объявляет — UNROLL for (int ms = 1;
388 Операция — ms < MSCOUNT
388 Фрагмент с неоднозначным синтаксисом — ++ms)
390 Записывает в PMC.ScatteringCoefficients[ms] значение PMC.ScatteringCoefficients[ms - 1] * MsSFactor
391 Записывает в PMC.ExtinctionCoefficients[ms] значение PMC.ExtinctionCoefficients[ms - 1] * MsEFactor
392 Обновляет MsSFactor операцией *= с MsSFactor
393 Обновляет MsEFactor операцией *= с MsEFactor
395 Записывает в PMC.TransmittanceToLight0[ms] значение InitialTransmittanceToLight0
396 Ветка препроцессора — #if CLOUD_SAMPLE_SECOND_LIGHT
397   Записывает в PMC.TransmittanceToLight1[ms] значение InitialTransmittanceToLight1
401 Возвращает PMC
```

<a id="sym-930669"></a>

## SetupParticipatingMediaPhaseContext

Shaders/Private/VolumetricCloud.usf, строка 413 · function

```
ParticipatingMediaPhaseContext SetupParticipatingMediaPhaseContext(float BasePhase0,float BasePhase1,float MsPhaseFactor)
```

AST с фрагментами · строки 413–432

```
415 Объявляет — ParticipatingMediaPhaseContext PMPC;
416 Записывает в PMPC.Phase0[0] значение BasePhase0
417 Ветка препроцессора — #if CLOUD_SAMPLE_SECOND_LIGHT
418   Записывает в PMPC.Phase1[0] значение BasePhase1
421 Объявляет — UNROLL for (int ms = 1;
422 Операция — ms < MSCOUNT
422 Фрагмент с неоднозначным синтаксисом — ++ms)
424 Записывает в PMPC.Phase0[ms] значение lerp(IsotropicPhase(), PMPC.Phase0[0], MsPhaseFactor)
425 Ветка препроцессора — #if CLOUD_SAMPLE_SECOND_LIGHT
426   Записывает в PMPC.Phase1[ms] значение lerp(IsotropicPhase(), PMPC.Phase1[0], MsPhaseFactor)
428 Обновляет MsPhaseFactor операцией *= с MsPhaseFactor
431 Возвращает PMPC
```

<a id="sym-930670"></a>

## MainCommon

Shaders/Private/VolumetricCloud.usf, строка 456 · function

```
void MainCommon(in FMaterialPixelParameters MaterialParameters,in float4 SvPosition,inout float4 OutColor0,inout float4 OutColor1,inout float4 OutDepth,inout float OutHoldOutCoverage,inout float OutAboveCloudHoldOut)
```

Текст тела в диапазоне Ctags · строки 456–1735

```
465 Строка реализации — ResolvedView = ResolveView();
480 Строка реализации — OutColor0					= float4(0.0f, 0.0f, 0.0f, 1.0f);
481 Строка реализации — OutDepth					= MaxHalfFloat;
485 Строка реализации — FPixelMaterialInputs PixelMaterialInputs	= (FPixelMaterialInputs)0;
486 Строка реализации — CalcMaterialParameters(MaterialParameters, PixelMaterialInputs, SvPosition, true);
488 Строка реализации — float3 RayTranslatedWorldOrigin		= GetTranslatedWorldCameraPosFromView(SvPosition.xy);
489 Строка реализации — float3 RayTranslatedWorldOriginKm	= RayTranslatedWorldOrigin * CENTIMETER_TO_KILOMETER;
490 Строка реализации — float3 RayWorldOriginKm				= select(IsOrthoProjection(), DFHackToFloat(DFSubtract(RayTranslatedWorldOrigin, PrimaryView.PreViewTranslation)) * CENTIMETER_TO_KILOMETER, DFHackToFloat(ResolvedView.WorldCameraOrigin) * CENTIMETER_TO_KILOMETER);
491 Строка реализации — float3 Raydir						= -MaterialParameters.CameraVector;
493 Строка реализации — float TMin							= -999999999.0f;
494 Строка реализации — float TMax							= -999999999.0f;
496 Строка реализации — float3 Luminance					= 0.0f;
497 Строка реализации — MATVEC TransmittanceToView			= 1.0f;
498 Строка реализации — float tAPWeightedSum				= 0.0f;
499 Строка реализации — float tAPWeightsSum					= 0.0f;
501 Директива препроцессора — #if CLOUD_MIN_AND_MAX_DEPTH
502 Строка реализации — OutColor1 = float4(0.0f, 0.0f, 0.0f, 1.0f);
503 Строка реализации — float3 ClosestLuminance = 0.0f;
504 Строка реализации — MATVEC ClosestTransmittanceToView = 1.0f;
505 Строка реализации — float ClostestTAPWeightedSum = 0.0f;
506 Строка реализации — float ClostestTAPWeightsSum = 0.0f;
507 Директива препроцессора — #endif // CLOUD_MIN_AND_MAX_DEPTH
509 Директива препроцессора — #if USE_ANALYTIC_DERIVATIVES
510 Строка реализации — const float3 TranslatedWorldPositionOffsetX = SvPositionToResolvedTranslatedWorld(SvPosition + float4(1.0f, 0.0f, 0.0f, 0.0f));
511 Строка реализации — const float3 TranslatedWorldPositionOffsetY = SvPositionToResolvedTranslatedWorld(SvPosition + float4(0.0f, 1.0f, 0.0f, 0.0f));
512 Строка реализации — const float3 RayDirOffsetX = GetCameraVector(ResolvedView, TranslatedWorldPositionOffsetX, ResolvedView.TranslatedWorldCameraOrigin);
513 Строка реализации — const float3 RayDirOffsetY = GetCameraVector(ResolvedView, TranslatedWorldPositionOffsetY, ResolvedView.TranslatedWorldCameraOrigin);
515 Строка реализации — const float3 RayTranslatedWorldOriginOffsetX = GetTranslatedWorldCameraPosFromView(ResolvedView, SvPosition.xy + float2(1.0f, 0.0f));
516 Строка реализации — const float3 RayTranslatedWorldOriginOffsetY = GetTranslatedWorldCameraPosFromView(ResolvedView, SvPosition.xy + float2(0.0f, 1.0f));
517 Директива препроцессора — #endif // USE_ANALYTIC_DERIVATIVES
527 Строка реализации — float2 tTop2 = -1.0f;
528 Строка реализации — float2 tBottom2 = -1.0f;
529 Условие в исходнике — if (RayIntersectSphereSolution(RayWorldOriginKm, Raydir, float4(RenderVolumetricCloudParameters.CloudLayerCenterKm, RenderVolumetricCloudParameters.TopRadiusKm), tTop2))
531 Условие в исходнике — if (RayIntersectSphereSolution(RayWorldOriginKm, Raydir, float4(RenderVolumetricCloudParameters.CloudLayerCenterKm, RenderVolumetricCloudParameters.BottomRadiusKm), tBottom2))
534 Строка реализации — float TempTop = all(tTop2 > 0.0f) ? min(tTop2.x, tTop2.y) : max(tTop2.x, tTop2.y);
535 Строка реализации — float TempBottom = all(tBottom2 > 0.0f) ? min(tBottom2.x, tBottom2.y) : max(tBottom2.x, tBottom2.y);
537 Условие в исходнике — if (all(tBottom2 > 0.0f))
540 Строка реализации — TempTop = max(0.0f, min(tTop2.x, tTop2.y));
543 Строка реализации — TMin = min(TempBottom, TempTop);
544 Строка реализации — TMax = max(TempBottom, TempTop);
546 Альтернативная ветвь — else
549 Строка реализации — TMin = tTop2.x;
550 Строка реализации — TMax = tTop2.y;
553 Альтернативная ветвь — else
557 Возвращает — return;
559 Строка реализации — TMin = max(0.0f, TMin) * KILOMETER_TO_CENTIMETER;
560 Строка реализации — TMax = max(0.0f, TMax) * KILOMETER_TO_CENTIMETER;
562 Строка реализации — const bool bDoDepthIntersectionAndTest = RenderVolumetricCloudParameters.OpaqueIntersectionMode >= 2;
563 Условие в исходнике — if (IsOrthoProjection())
566 Условие в исходнике — if (bDoDepthIntersectionAndTest && length(RayWorldOriginKm - RenderVolumetricCloudParameters.CloudLayerCenterKm) < RenderVolumetricCloudParameters.TopRadiusKm && OutDepth.z > 0.0f)
568 Возвращает — return;
576 Условие в исходнике — if (TMax <= TMin || TMin > RenderVolumetricCloudParameters.TracingStartMaxDistance)
579 Возвращает — return;
588 Строка реализации — uint4 TracingCoordToZbufferCoordScaleBias = RenderVolumetricCloudParameters.TracingCoordToZbufferCoordScaleBias;
589 Строка реализации — uint2 SceneDepthTextureCoord = uint2(SvPosition.xy - 0.5) * TracingCoordToZbufferCoordScaleBias.xy + TracingCoordToZbufferCoordScaleBias.zw;
590 Строка реализации — SceneDepthTextureCoord = clamp(SceneDepthTextureCoord, RenderVolumetricCloudParameters.SceneDepthTextureMinMaxCoord.xy, RenderVolumetricCloudParameters.SceneDepthTextureMinMaxCoord.zw);
592 Директива препроцессора — #if CLOUD_MIN_AND_MAX_DEPTH
594 Строка реализации — float2 MinAndMaxDepth = RenderVolumetricCloudParameters.SceneDepthMinAndMaxTexture.Load(uint3(SceneDepthTextureCoord / 2, 0)).rg;
595 Строка реализации — MinAndMaxDepth = max(0.000000000001, MinAndMaxDepth.yx); // x is clostest depth, y is furthest depth
598 Строка реализации — float DeviceZ = MinAndMaxDepth.y;
600 Строка реализации — float3 ClostestDepthBufferTranslatedWorldPos = SvPositionToTranslatedWorld(float4(SvPosition.xy, MinAndMaxDepth.x, 1.0));
601 Строка реализации — const float TClosestDepthBufferKm = min(length(ClostestDepthBufferTranslatedWorldPos * CENTIMETER_TO_KILOMETER - RayTranslatedWorldOriginKm), MaxHalfFloat);
602 Строка реализации — const float TClosestDepthBufferCm = TClosestDepthBufferKm * KILOMETER_TO_CENTIMETER;
603 Строка реализации — float3 FurthestDepthBufferTranslatedWorldPos = SvPositionToTranslatedWorld(float4(SvPosition.xy, MinAndMaxDepth.y, 1.0));
604 Строка реализации — const float TFurthestDepthBufferKm = min(length(FurthestDepthBufferTranslatedWorldPos * CENTIMETER_TO_KILOMETER - RayTranslatedWorldOriginKm), MaxHalfFloat);
606 Строка реализации — OutDepth.xyzw = float4(TFurthestDepthBufferKm, TFurthestDepthBufferKm, TClosestDepthBufferKm, TFurthestDepthBufferKm);
608 Строка реализации — const float TDepthBufferCm = TFurthestDepthBufferKm * KILOMETER_TO_CENTIMETER;
610 Директива препроцессора — #else // CLOUD_MIN_AND_MAX_DEPTH
612 Строка реализации — float DeviceZ = RenderVolumetricCloudParameters.SceneDepthTexture.Load(uint3(SceneDepthTextureCoord, 0)).r;
613 Строка реализации — DeviceZ = max(0.000000000001, DeviceZ);
614 Строка реализации — float3 DepthBufferTranslatedWorldPos = SvPositionToTranslatedWorld(float4(SvPosition.xy, DeviceZ, 1.0));
615 Строка реализации — const float TDepthBufferKm = min(length(DepthBufferTranslatedWorldPos * CENTIMETER_TO_KILOMETER - RayTranslatedWorldOriginKm), MaxHalfFloat);
616 Строка реализации — OutDepth.xyzw = float4(TDepthBufferKm, TDepthBufferKm, TDepthBufferKm, TDepthBufferKm);
618 Строка реализации — const float TDepthBufferCm = TDepthBufferKm * KILOMETER_TO_CENTIMETER;
620 Директива препроцессора — #endif // CLOUD_MIN_AND_MAX_DEPTH
626 Условие в исходнике — if(!IsOrthoProjection() || TMax < View.OrthoFarPlane)
628 Условие в исходнике — if (bDoDepthIntersectionAndTest && TDepthBufferCm < TMin)
631 Возвращает — return;
634 Условие в исходнике — if (bDoDepthIntersectionAndTest)
637 Строка реализации — TMax = min(TMax, TDepthBufferCm);
645 Директива препроцессора — #if CLOUD_PER_SAMPLE_ATMOSPHERE_TRANSMITTANCE
646 Строка реализации — const float3 Light0Illuminance = ResolvedView.AtmosphereLightIlluminanceOuterSpace[0].rgb;
647 Директива препроцессора — #else
648 Строка реализации — const float3 Light0Illuminance = ResolvedView.AtmosphereLightIlluminanceOnGroundPostTransmittance[0].rgb;
649 Директива препроцессора — #endif
650 Строка реализации — const float3 Light0IlluminanceFinal = Light0Illuminance * (RenderVolumetricCloudParameters.EnableAtmosphericLightsSampling ? RenderVolumetricCloudParameters.AtmosphericLightCloudScatteredLuminanceScale[0].rgb : float3(0.0f, 0.0f, 0.0f));
651 Строка реализации — const float3 Light0Direction = ResolvedView.AtmosphereLightDirection[0].xyz;
653 Директива препроцессора — #if CLOUD_SAMPLE_SECOND_LIGHT
654 Директива препроцессора — #if CLOUD_PER_SAMPLE_ATMOSPHERE_TRANSMITTANCE
655 Строка реализации — const float3 Light1Illuminance = ResolvedView.AtmosphereLightIlluminanceOuterSpace[1].rgb;
656 Директива препроцессора — #else
657 Строка реализации — const float3 Light1Illuminance = ResolvedView.AtmosphereLightIlluminanceOnGroundPostTransmittance[1].rgb;
658 Директива препроцессора — #endif
659 Строка реализации — const float3 Light1IlluminanceFinal = Light1Illuminance * (RenderVolumetricCloudParameters.EnableAtmosphericLightsSampling ? RenderVolumetricCloudParameters.AtmosphericLightCloudScatteredLuminanceScale[1].rgb : float3(0.0f, 0.0f, 0.0f));
660 Строка реализации — const float3 Light1Direction = ResolvedView.AtmosphereLightDirection[1].xyz;
661 Директива препроцессора — #else // CLOUD_SAMPLE_SECOND_LIGHT
662 Строка реализации — const float3 Light1Illuminance = float3(0.0f, 0.0f, 0.0f);
663 Строка реализации — const float3 Light1IlluminanceFinal = float3(0.0f, 0.0f, 0.0f);
664 Строка реализации — const float3 Light1Direction = float3(0.0f, 0.0f, 0.0f);
665 Директива препроцессора — #endif // CLOUD_SAMPLE_SECOND_LIGHT
668 Строка реализации — const bool bTracingMaxDistanceModeFromCamera = RenderVolumetricCloudParameters.TracingMaxDistanceMode == 1;
671 Условие в исходнике — if (RenderVolumetricCloudParameters.TracingMaxDistanceMode == 0)
674 Строка реализации — const float MarchingDistance = min(RenderVolumetricCloudParameters.TracingMaxDistance, TMax - TMin);
675 Строка реализации — TMax = TMin + MarchingDistance;
677 Альтернативная ветвь — else // if (RenderVolumetricCloudParameters.TracingMaxDistanceMode == 1)
680 Строка реализации — TMin = min(RenderVolumetricCloudParameters.TracingMaxDistance, TMin);
682 Строка реализации — const float MaxBottom = max(tBottom2.x, tBottom2.y) * KILOMETER_TO_CENTIMETER;
683 Условие в исходнике — if (all(tBottom2 > 0.0f) && (MaxBottom <= RenderVolumetricCloudParameters.TracingMaxDistance))
687 Строка реализации — TMax = min(RenderVolumetricCloudParameters.TracingMaxDistance, max(tTop2.x, tTop2.y) * KILOMETER_TO_CENTIMETER);
690 Строка реализации — TMax = min(TMax, TDepthBufferCm);
692 Альтернативная ветвь — else
694 Строка реализации — TMax = min(TMax, RenderVolumetricCloudParameters.TracingMaxDistance);
698 Условие в исходнике — if ((TMax - TMin) <= 0.0f)
701 Возвращает — return;
706 Строка реализации — TMin = max(TMin, RenderVolumetricCloudParameters.TracingStartDistanceFromCamera);
707 Строка реализации — TMax = max(TMin, TMax);
710 Строка реализации — const uint  EvaluatedIStepCount = max(RenderVolumetricCloudParameters.SampleCountMin, RenderVolumetricCloudParameters.SampleCountMax * saturate((TMax - TMin) * RenderVolumetricCloudParameters.InvDistanceToSampleCountMax));
711 Строка реализации — const float StepCount = float(EvaluatedIStepCount);
712 Строка реализации — const float StepT = (TMax - TMin) / StepCount; // StepT is step distance in centimeters
713 Строка реализации — const float dtMeters = StepT * CENTIMETER_TO_METER;
718 Строка реализации — const uint  IStepCount = min(EvaluatedIStepCount, RenderVolumetricCloudParameters.SampleCountClamp);
723 Строка реализации — float3 DistantSkyLightLuminance = 0.0f;
724 Условие в исходнике — if (RenderVolumetricCloudParameters.EnableDistantSkyLightSampling)
726 Строка реализации — const bool bSkyAtmospherePresentInScene = ResolvedView.SkyAtmospherePresentInScene > 0.0f;
727 Условие в исходнике — if (bSkyAtmospherePresentInScene)
732 Строка реализации — DistantSkyLightLuminance = GetViewDistanceSkyLightColor();
734 Альтернативная ветвь — else
737 Строка реализации — DistantSkyLightLuminance = GetSkySHDiffuseSimple(float3(0.0f, 0.0f, 0.0f)); // without SH directionality
744 Директива препроцессора — #if MATERIAL_VOLUMETRIC_ADVANCED
745 Директива препроцессора — #if MATERIAL_VOLUMETRIC_ADVANCED_CLAMP_MULTISCATTERING_CONTRIBUTION
746 Строка реализации — const float MsScattFactor = saturate(GetVolumetricAdvancedMaterialOutput3(MaterialParameters));
747 Директива препроцессора — #else
748 Строка реализации — const float MsScattFactor = GetVolumetricAdvancedMaterialOutput3(MaterialParameters);
749 Директива препроцессора — #endif
750 Строка реализации — const float MsExtinFactor = saturate(GetVolumetricAdvancedMaterialOutput4(MaterialParameters));
751 Строка реализации — const float MsPhaseFactor = saturate(GetVolumetricAdvancedMaterialOutput5(MaterialParameters));
752 Директива препроцессора — #else
753 Строка реализации — const float MsScattFactor = 1.0f;
754 Строка реализации — const float MsExtinFactor = 1.0f;
755 Строка реализации — const float MsPhaseFactor = 1.0f;
756 Директива препроцессора — #endif
758 Директива препроцессора — #if CLOUD_DEBUG_VIEW_MODE
759 Строка реализации — uint DebugZeroConservativeDensitySampleCount = 0;
760 Директива препроцессора — #endif
762 Строка реализации — const float3 wi0 = Light0Direction;
763 Строка реализации — const float3 wi1 = Light1Direction;
764 Строка реализации — const float3 wo = Raydir;
765 Строка реализации — const float Phase0CosTheta = dot(wi0, wo);
766 Строка реализации — const float Phase1CosTheta = dot(wi1, wo);
767 Директива препроцессора — #if MATERIAL_VOLUMETRIC_ADVANCED
768 Директива препроцессора — #if MATERIAL_VOLUMETRIC_ADVANCED_PHASE_PERPIXEL
769 Строка реализации — const float PhaseG = GetVolumetricAdvancedMaterialOutput0(MaterialParameters);
770 Строка реализации — const float PhaseG2 = GetVolumetricAdvancedMaterialOutput1(MaterialParameters);
771 Строка реализации — const float PhaseBlend = GetVolumetricAdvancedMaterialOutput2(MaterialParameters);
772 Строка реализации — const float Phase0 = SamplePhaseFunction(Phase0CosTheta, PhaseG, PhaseG2, PhaseBlend);
773 Директива препроцессора — #if CLOUD_SAMPLE_SECOND_LIGHT
774 Строка реализации — const float Phase1 = SamplePhaseFunction(Phase1CosTheta, PhaseG, PhaseG2, PhaseBlend);
775 Директива препроцессора — #else // CLOUD_SAMPLE_SECOND_LIGHT
776 Строка реализации — const float Phase1 = IsotropicPhase();
777 Директива препроцессора — #endif // CLOUD_SAMPLE_SECOND_LIGHT
778 Строка реализации — ParticipatingMediaPhaseContext PMPC = SetupParticipatingMediaPhaseContext(Phase0, Phase1, MsPhaseFactor);
779 Директива препроцессора — #endif
780 Директива препроцессора — #else
781 Строка реализации — ParticipatingMediaPhaseContext PMPC = SetupParticipatingMediaPhaseContext(IsotropicPhase(), IsotropicPhase(), MsPhaseFactor);
782 Директива препроцессора — #endif
784 Строка реализации — FCloudLayerParameters CloudLayerParams = GetCloudLayerParams(
785 Строка реализации — RenderVolumetricCloudParameters.CloudLayerCenterKm, RenderVolumetricCloudParameters.PlanetRadiusKm,
786 Строка реализации — RenderVolumetricCloudParameters.BottomRadiusKm, RenderVolumetricCloudParameters.TopRadiusKm);
792 Директива препроцессора — #if CLOUD_DEBUG_SAMPLES
793 Строка реализации — int2 DebugPixelCoord = float2(ResolvedView.CursorPosition - RenderVolumetricCloudParameters.TracingCoordToFullResPixelCoordScaleBias.zw) / float2(RenderVolumetricCloudParameters.TracingCoordToFullResPixelCoordScaleBias.xy);
794 Строка реализации — const bool bDrawDebugEnabled = all(int2(SvPosition.xy) == DebugPixelCoord);
795 Директива препроцессора — #endif
797 Строка реализации — float t = TMin + 0.5 * StepT;
798 Условие в исходнике — if (RenderVolumetricCloudParameters.IsReflectionRendering == 0)
800 Директива препроцессора — #if 0 // Simple noise
801 Строка реализации — t = TMin + (float(Rand3DPCG16(int3(SvPosition.xy, View.StateFrameIndexMod8)).x) * rcp(65536.0)) * StepT;
802 Директива препроцессора — #else // Blue noise works best
803 Строка реализации — uint2 FullResPixelCoord = SvPosition.xy * RenderVolumetricCloudParameters.TracingCoordToFullResPixelCoordScaleBias.xy; // bias is not needed, noise will still repeat as needed
804 Строка реализации — t = TMin + BlueNoiseScalar(FullResPixelCoord, View.StateFrameIndexMod8) * StepT;
805 Директива препроцессора — #endif
808 Директива препроцессора — #if SHADER_RENDERVIEW_CS_WITH_EMPTY_SPACE_SKIPPING
810 Строка реализации — const float StepSizeOnZeroConservativeDensity = 1.0f;
811 Директива препроцессора — #else
812 Строка реализации — const float StepSizeOnZeroConservativeDensity = RenderVolumetricCloudParameters.StepSizeOnZeroConservativeDensity;
813 Директива препроцессора — #endif
818 Строка реализации — uint StartStepCount = 0;
819 Директива препроцессора — #if SHADER_RENDERVIEW_CS_WITH_EMPTY_SPACE_SKIPPING
820 Строка реализации — const float StartDepthKm = StartTracingDistanceTexture[SvPositionToViewportUV(SvPosition) * StartTracingDistanceTextureResolution];
821 Строка реализации — const float StartDepthCm = StartDepthKm * KILOMETER_TO_CENTIMETER;
822 Директива препроцессора — #if !CLOUD_DEBUG_VIEW_MODE
823 Условие в исходнике — if (t < StartDepthCm)
825 Строка реализации — StartStepCount = uint(StartDepthCm / StepT);
826 Строка реализации — t += float(StartStepCount) * StepSizeOnZeroConservativeDensity * StepT;
830 Директива препроцессора — #endif
831 Директива препроцессора — #endif
833 Строка реализации — float3 S0 = 0.0f;
834 Цикл — for (uint i = StartStepCount; i < IStepCount; ++i)
836 Строка реализации — int ms;
837 Строка реализации — float3 SampleTranslatedWorldPosition = RayTranslatedWorldOrigin + t * Raydir;
838 Директива препроцессора — #if CLOUD_MIN_AND_MAX_DEPTH
839 Строка реализации — const bool SampleContributeToClosest = t <= TClosestDepthBufferCm;
840 Директива препроцессора — #endif // CLOUD_MIN_AND_MAX
842 Директива препроцессора — #if USE_ANALYTIC_DERIVATIVES
843 Строка реализации — float3 SampleWorldPositionDDX = (RayTranslatedWorldOriginOffsetX + t * RayDirOffsetX) - SampleTranslatedWorldPosition;
844 Строка реализации — float3 SampleWorldPositionDDY = (RayTranslatedWorldOriginOffsetY + t * RayDirOffsetY) - SampleTranslatedWorldPosition;
845 Директива препроцессора — #else
846 Строка реализации — float3 SampleWorldPositionDDX = 0.0f;
847 Строка реализации — float3 SampleWorldPositionDDY = 0.0f;
848 Директива препроцессора — #endif // USE_ANALYTIC_DERIVATIVES
851 Строка реализации — const float3 ShadowSampleWorldPositionDDX = SampleWorldPositionDDX;
852 Строка реализации — const float3 ShadowSampleWorldPositionDDY = SampleWorldPositionDDY;
857 Строка реализации — UpdateMaterialCloudParam(MaterialParameters, SampleTranslatedWorldPosition, SampleWorldPositionDDX, SampleWorldPositionDDY,
858 Строка реализации — ResolvedView, CloudLayerParams, TRACING_SHADOW_DISTANCE_OFF, RenderVolumetricCloudParameters.EmptySpaceSkippingSliceDepth);
860 Директива препроцессора — #if MATERIAL_VOLUMETRIC_ADVANCED_CONSERVATIVE_DENSITY && !CLOUD_DEBUG_VIEW_MODE
861 Условие в исходнике — if (MaterialParameters.VolumeSampleConservativeDensity.x <= 0.0f)
863 Строка реализации — i += StepSizeOnZeroConservativeDensity - 1;
864 Строка реализации — t += StepSizeOnZeroConservativeDensity * StepT;
866 Директива препроцессора — #if CLOUD_DEBUG_SAMPLES
867 Условие в исходнике — if (bDrawDebugEnabled) AddCrossTWS(SampleTranslatedWorldPosition, 60000.0f, float4(1, 0, 0, 0.5));
868 Директива препроцессора — #endif
869 Строка реализации — continue; // Conservative density is 0 so skip and go to the next sample
871 Директива препроцессора — #if CLOUD_DEBUG_SAMPLES
872 Альтернативная ветвь — else
874 Условие в исходнике — if(bDrawDebugEnabled) AddCrossTWS(SampleTranslatedWorldPosition, 60000.0f, float4(0, 1, 0, 0.5));
876 Директива препроцессора — #endif // CLOUD_DEBUG_SAMPLES
877 Директива препроцессора — #endif
879 Директива препроцессора — #if CLOUD_DEBUG_VIEW_MODE
880 Условие в исходнике — if (RenderVolumetricCloudParameters.CloudDebugViewMode == 1 && MaterialParameters.VolumeSampleConservativeDensity.x <= 0.0f)
882 Строка реализации — ++DebugZeroConservativeDensitySampleCount;
884 Директива препроцессора — #if SHADER_RENDERVIEW_CS_WITH_EMPTY_SPACE_SKIPPING
885 Альтернативная ветвь — else if (RenderVolumetricCloudParameters.CloudDebugViewMode == 2 && GetVolumetricCloudEmptySpaceSkippingOutput0(MaterialParameters).x <= 0.0f)
887 Строка реализации — ++DebugZeroConservativeDensitySampleCount;
889 Директива препроцессора — #endif
890 Директива препроцессора — #endif
892 Условие в исходнике — if (MaterialParameters.CloudSampleNormAltitudeInLayer <= 0.0f || MaterialParameters.CloudSampleNormAltitudeInLayer >= 1.0f)
896 Строка реализации — t += StepT;
897 Строка реализации — continue;
903 Строка реализации — VolumetricCloudCalcPixelMaterialInputs(MaterialParameters, PixelMaterialInputs);
904 Строка реализации — ConvertCloudPixelMaterialInputsToWorkingColorSpace(PixelMaterialInputs);
905 Строка реализации — const MATVEC ExtinctionCoefficients = ColorToMATVEC(SampleExtinctionCoefficients(PixelMaterialInputs));
906 Строка реализации — const MATVEC EmissiveLuminance = USES_EMISSIVE_COLOR ? ColorToMATVEC(SampleEmissive(PixelMaterialInputs)) : 0.0f;
907 Строка реализации — const MATVEC Albedo = ColorToMATVEC(SampleAlbedo(PixelMaterialInputs));
909 Директива препроцессора — #if MATERIAL_VOLUMETRIC_ADVANCED_PHASE_PERSAMPLE
910 Строка реализации — const float PhaseG = GetVolumetricAdvancedMaterialOutput0(MaterialParameters);
911 Строка реализации — const float PhaseG2 = GetVolumetricAdvancedMaterialOutput1(MaterialParameters);
912 Строка реализации — const float PhaseBlend = GetVolumetricAdvancedMaterialOutput2(MaterialParameters);
913 Строка реализации — const float Phase0 = SamplePhaseFunction(Phase0CosTheta, PhaseG, PhaseG2, PhaseBlend);
914 Директива препроцессора — #if CLOUD_SAMPLE_SECOND_LIGHT
915 Строка реализации — const float Phase1 = SamplePhaseFunction(Phase1CosTheta, PhaseG, PhaseG2, PhaseBlend);
916 Директива препроцессора — #else // CLOUD_SAMPLE_SECOND_LIGHT
917 Строка реализации — const float Phase1 = IsotropicPhase();
918 Директива препроцессора — #endif // CLOUD_SAMPLE_SECOND_LIGHT
919 Строка реализации — ParticipatingMediaPhaseContext PMPC = SetupParticipatingMediaPhaseContext(Phase0, Phase1, MsPhaseFactor);
920 Директива препроцессора — #endif
922 Строка реализации — const float3 PlanetCenterToWorldPos = (SampleTranslatedWorldPosition - ResolvedView.SkyPlanetTranslatedWorldCenterAndViewHeight.xyz) * CM_TO_SKY_UNIT;
923 Директива препроцессора — #if CLOUD_PER_SAMPLE_ATMOSPHERE_TRANSMITTANCE
925 Строка реализации — const float3 AtmosphereTransmittanceToLight0 = GetAtmosphereTransmittance(
926 Строка реализации — PlanetCenterToWorldPos, Light0Direction, ResolvedView.SkyAtmosphereBottomRadiusKm, ResolvedView.SkyAtmosphereTopRadiusKm,
927 Строка реализации — View.TransmittanceLutTexture, View.TransmittanceLutTextureSampler);
928 Директива препроцессора — #else
929 Строка реализации — const float3 AtmosphereTransmittanceToLight0 = 1.0f;
930 Директива препроцессора — #endif
932 Директива препроцессора — #if CLOUD_SAMPLE_SECOND_LIGHT && CLOUD_PER_SAMPLE_ATMOSPHERE_TRANSMITTANCE
934 Строка реализации — const float3 AtmosphereTransmittanceToLight1 = GetAtmosphereTransmittance(
935 Строка реализации — PlanetCenterToWorldPos, Light1Direction, ResolvedView.SkyAtmosphereBottomRadiusKm, ResolvedView.SkyAtmosphereTopRadiusKm,
936 Строка реализации — View.TransmittanceLutTexture, View.TransmittanceLutTextureSampler);
937 Директива препроцессора — #else
938 Строка реализации — const float3 AtmosphereTransmittanceToLight1 = 1.0f;
939 Директива препроцессора — #endif // CLOUD_SAMPLE_SECOND_LIGHT
942 Строка реализации — ParticipatingMediaContext PMC = SetupParticipatingMediaContext(Albedo, ExtinctionCoefficients, MsScattFactor, MsExtinFactor, AtmosphereTransmittanceToLight0, AtmosphereTransmittanceToLight1);
947 Строка реализации — float3 DistantLightLuminance = DistantSkyLightLuminance;
948 Директива препроцессора — #if MATERIAL_VOLUMETRIC_ADVANCED_OVERRIDE_AMBIENT_OCCLUSION
950 Строка реализации — DistantLightLuminance *= SampleAmbientOcclusion(PixelMaterialInputs);
951 Директива препроцессора — #else
953 Строка реализации — DistantLightLuminance *= saturate(RenderVolumetricCloudParameters.SkyLightCloudBottomVisibility + MaterialParameters.CloudSampleNormAltitudeInLayer);
954 Директива препроцессора — #endif
960 Условие в исходнике — if (any(PMC.ScatteringCoefficients[0] > 0.0f))
962 Строка реализации — const float MaxTransmittanceToView = MATVEC_Max(TransmittanceToView);
967 Директива препроцессора — #if MATERIAL_VOLUMETRIC_ADVANCED_GROUND_CONTRIBUTION
968 Условие в исходнике — if (MaxTransmittanceToView > 0.01f)
973 Строка реализации — MATVEC OpticalDepth = 0.0f;
974 Строка реализации — const float ShadowLengthTest = min(5.0 * KILOMETER_TO_CENTIMETER, MaterialParameters.CloudSampleAltitudeInLayer);
975 Строка реализации — const float ShadowStepCount = 5.0f;
976 Строка реализации — const float InvShadowStepCount = 1.0f / ShadowStepCount;
979 Строка реализации — const float3 GroundNormal    = normalize(PlanetCenterToWorldPos);	// Ambient contribution from the clouds is only done on a plane above the planet, e.g. do not support space view yet
980 Строка реализации — const float3 GroundDirection = -GroundNormal;
982 Директива препроцессора — #if 1
984 Строка реализации — float PreviousNormT = 0.0f;
985 Цикл — for (float ShadowT = InvShadowStepCount; ShadowT <= 1.00001f; ShadowT += InvShadowStepCount)
987 Строка реализации — float CurrentNormT = ShadowT * ShadowT; // CurrentNormT is the end of the considered segment to integrate, PreviousNormT is its beginning.
988 Строка реализации — const float DetlaNormT = CurrentNormT - PreviousNormT;
989 Строка реализации — const float ShadowSampleDistance = ShadowLengthTest * (CurrentNormT - 0.5 * DetlaNormT);
990 Строка реализации — UpdateMaterialCloudParam(MaterialParameters, SampleTranslatedWorldPosition + GroundDirection * ShadowSampleDistance, ShadowSampleWorldPositionDDX, ShadowSampleWorldPositionDDY,
991 Строка реализации — ResolvedView, CloudLayerParams, ShadowSampleDistance, SPACE_SKIPPING_SLICE_DEPTH_OFF);
992 Строка реализации — PreviousNormT = CurrentNormT;
993 Директива препроцессора — #if MATERIAL_VOLUMETRIC_ADVANCED_CONSERVATIVE_DENSITY
994 Условие в исходнике — if (MaterialParameters.VolumeSampleConservativeDensity.x <= 0.0f)
996 Строка реализации — continue; // Conservative density is 0 so skip and go to the next sample
998 Директива препроцессора — #endif
999 Строка реализации — VolumetricCloudCalcPixelMaterialInputs(MaterialParameters, PixelMaterialInputs);
1000 Строка реализации — ConvertCloudPixelMaterialInputsToWorkingColorSpace(PixelMaterialInputs);
1001 Строка реализации — OpticalDepth += SampleExtinctionCoefficients(PixelMaterialInputs) * ShadowLengthTest * CENTIMETER_TO_METER * DetlaNormT;
1003 Директива препроцессора — #else
1005 Строка реализации — const float ShadowDtMeter = ShadowLengthTest * CENTIMETER_TO_METER / ShadowStepCount;
1006 Строка реализации — const float ShadowJitteringSeed = float(ResolvedView.StateFrameIndexMod8) + PseudoRandom(SvPosition.xy) + i * 17;
1007 Строка реализации — const float ShadowJitterNorm = InterleavedGradientNoise(SvPosition.xy, ShadowJitteringSeed) - 0.5f;
1008 Цикл — for (float ShadowT = 0.5; ShadowT < ShadowStepCount; ShadowT += 1.0f)
1010 Строка реализации — const float ShadowSampleDistance = ShadowLengthTest * (ShadowT * InvShadowStepCount);
1011 Строка реализации — UpdateMaterialCloudParam(MaterialParameters, SampleTranslatedWorldPosition + float3(0.0f, 0.0f, -1.0f) * ShadowSampleDistance, ShadowSampleWorldPositionDDX, ShadowSampleWorldPositionDDY,
1012 Строка реализации — ResolvedView, CloudLayerParams, ShadowSampleDistance, SPACE_SKIPPING_SLICE_DEPTH_OFF);
1013 Директива препроцессора — #if MATERIAL_VOLUMETRIC_ADVANCED_CONSERVATIVE_DENSITY
1014 Условие в исходнике — if (MaterialParameters.VolumeSampleConservativeDensity.x <= 0.0f)
1016 Строка реализации — continue; // Conservative density is 0 so skip and go to the next sample
1018 Директива препроцессора — #endif
1019 Строка реализации — VolumetricCloudCalcPixelMaterialInputs(MaterialParameters, PixelMaterialInputs);
1020 Строка реализации — ConvertCloudPixelMaterialInputsToWorkingColorSpace(PixelMaterialInputs);
1021 Строка реализации — OpticalDepth += SampleExtinctionCoefficients(PixelMaterialInputs) * ShadowDtMeter;
1023 Директива препроцессора — #endif
1025 Строка реализации — const float3 GroundBrdfNdotL = saturate(dot(Light0Direction, GroundNormal)) * (RenderVolumetricCloudParameters.GroundAlbedo.rgb / PI); // Assuming pure Lambert diffuse surface.
1026 Строка реализации — const float3 GroundHemisphereLuminanceIsotropic = (2.0f * PI) * IsotropicPhase(); // Assumes the ground is uniform luminance to the cloud and solid angle is bottom hemisphere 2PI
1027 Строка реализации — const float3 GroundToCloudTransfertIsoScatter = GroundBrdfNdotL * GroundHemisphereLuminanceIsotropic;
1029 Строка реализации — const float3 AtmosphereTransmittanceToGround0 = AtmosphereTransmittanceToLight0; // big approximation when CLOUD_PER_SAMPLE_ATMOSPHERE_TRANSMITTANCE is true
1030 Строка реализации — const float3 AtmosphereTransmittanceToGround1 = AtmosphereTransmittanceToLight1; // idem
1031 Строка реализации — const float3 ScatteredLightLuminance = (AtmosphereTransmittanceToGround0 * Light0Illuminance + AtmosphereTransmittanceToGround1 * Light1Illuminance) * GroundToCloudTransfertIsoScatter;
1032 Строка реализации — const float3 TransmittedScatteredLightLuminance = ScatteredLightLuminance * exp(-PMC.ExtinctionCoefficients[0] * MaterialParameters.CloudSampleAltitudeInLayer * CENTIMETER_TO_METER);
1034 Строка реализации — DistantLightLuminance += ScatteredLightLuminance * exp(-OpticalDepth);
1036 Директива препроцессора — #endif // MATERIAL_VOLUMETRIC_ADVANCED_GROUND_CONTRIBUTION
1038 Директива препроцессора — #if CLOUD_SAMPLE_ATMOSPHERIC_LIGHT_SHADOWMAP
1042 Строка реализации — bool bUnused;
1043 Строка реализации — float OpaqueShadow = ComputeLight0VolumeShadowing(SampleTranslatedWorldPosition, false, false, bUnused);
1045 Директива препроцессора — #if VIRTUAL_SHADOW_MAP
1046 Условие в исходнике — if (RenderVolumetricCloudParameters.VirtualShadowMapId0 != INDEX_NONE)
1048 Строка реализации — FVirtualShadowMapSampleResult VirtualShadowMapSample = SampleVirtualShadowMapDirectional(RenderVolumetricCloudParameters.VirtualShadowMapId0, SampleTranslatedWorldPosition);
1049 Строка реализации — OpaqueShadow *= VirtualShadowMapSample.ShadowFactor;
1051 Директива препроцессора — #endif // VIRTUALSHADOW_MAP
1053 Строка реализации — UNROLL
1054 Цикл — for (ms = 0; ms < MSCOUNT; ++ms)
1056 Строка реализации — PMC.TransmittanceToLight0[ms] *= OpaqueShadow;
1058 Директива препроцессора — #endif // CLOUD_SAMPLE_ATMOSPHERIC_LIGHT_SHADOWMAP
1063 Строка реализации — MATVEC ExtinctionAcc[MSCOUNT];
1064 Строка реализации — const float ShadowLengthTest = RenderVolumetricCloudParameters.ShadowTracingMaxDistance;
1065 Строка реализации — const float ShadowStepCount = float(RenderVolumetricCloudParameters.ShadowSampleCountMax);
1066 Строка реализации — const float InvShadowStepCount = 1.0f / ShadowStepCount;
1067 Строка реализации — const float ShadowJitteringSeed = float(ResolvedView.StateFrameIndexMod8) + PseudoRandom(SvPosition.xy);
1068 Строка реализации — const float ShadowJitterNorm = 0.5f; // InterleavedGradientNoise(SvPosition.xy, ShadowJitteringSeed); // Disabled jittering for now as this one cannot be hidden well by TAA in some cases.
1069 Директива препроцессора — #if MATERIAL_VOLUMETRIC_ADVANCED_RAYMARCH_VOLUME_SHADOW==0 // Use cloud shadowmap instead of ray marching.
1070 Строка реализации — float OutOpticalDepth = 0.0f;
1071 Строка реализации — float CloudShadow = GetCloudVolumetricShadow(SampleTranslatedWorldPosition, RenderVolumetricCloudParameters.CloudShadowmapTranslatedWorldToLightClipMatrix[0], RenderVolumetricCloudParameters.CloudShadowmapFarDepthKm[0].x,
1072 Строка реализации — RenderVolumetricCloudParameters.CloudShadowTexture0, RenderVolumetricCloudParameters.CloudBilinearTextureSampler, OutOpticalDepth);
1073 Строка реализации — UNROLL
1074 Цикл — for (ms = 0; ms < MSCOUNT; ++ms)
1076 Строка реализации — PMC.TransmittanceToLight0[ms] *= exp(-OutOpticalDepth * (ms == 0 ? 1.0f : pow(MsExtinFactor, ms)));
1078 Директива препроцессора — #else
1080 Строка реализации — UNROLL
1081 Цикл — for (ms = 0; ms < MSCOUNT; ++ms)
1083 Строка реализации — ExtinctionAcc[ms] = 0.0f;
1085 Директива препроцессора — #if 0
1087 Строка реализации — const float ShadowDtMeter = ShadowLengthTest * CENTIMETER_TO_METER / ShadowStepCount;
1088 Цикл — for (float ShadowT = ShadowJitterNorm; ShadowT < ShadowStepCount; ShadowT += 1.0f)
1090 Строка реализации — const float ShadowSampleDistance = ShadowLengthTest * (ShadowT * InvShadowStepCount);
1091 Строка реализации — UpdateMaterialCloudParam(MaterialParameters, SampleTranslatedWorldPosition + Light0Direction * ShadowSampleDistance, ShadowSampleWorldPositionDDX, ShadowSampleWorldPositionDDY,
1092 Строка реализации — ResolvedView, CloudLayerParams, ShadowSampleDistance, SPACE_SKIPPING_SLICE_DEPTH_OFF);
1093 Строка реализации — const float ExtinctionFactor = 1.0f;
1094 Директива препроцессора — #else
1096 Строка реализации — const float ShadowDtMeter = ShadowLengthTest * CENTIMETER_TO_METER;
1097 Строка реализации — float PreviousNormT = 0.0f;
1098 Цикл — for (float ShadowT = InvShadowStepCount; ShadowT <= 1.00001f; ShadowT += InvShadowStepCount)
1100 Строка реализации — float CurrentNormT = ShadowT * ShadowT; // CurrentNormT is the end of the considered segment to integrate, PreviousNormT is its beginning.
1101 Строка реализации — const float DetlaNormT = CurrentNormT - PreviousNormT;
1102 Строка реализации — const float ExtinctionFactor = DetlaNormT;
1103 Строка реализации — const float ShadowSampleDistance = ShadowLengthTest * (PreviousNormT + DetlaNormT * ShadowJitterNorm);
1104 Строка реализации — const float3 ShadowSampleTranslatedWorldPos = SampleTranslatedWorldPosition + Light0Direction * ShadowSampleDistance;
1105 Строка реализации — UpdateMaterialCloudParam(MaterialParameters, ShadowSampleTranslatedWorldPos, ShadowSampleWorldPositionDDX, ShadowSampleWorldPositionDDY,
1106 Строка реализации — ResolvedView, CloudLayerParams, ShadowSampleDistance, SPACE_SKIPPING_SLICE_DEPTH_OFF);
1107 Строка реализации — PreviousNormT = CurrentNormT;
1108 Директива препроцессора — #endif
1110 Директива препроцессора — #if MATERIAL_VOLUMETRIC_ADVANCED_CONSERVATIVE_DENSITY
1111 Условие в исходнике — if (MaterialParameters.VolumeSampleConservativeDensity.x <= 0.0f)
1113 Директива препроцессора — #if CLOUD_DEBUG_SAMPLES
1114 Условие в исходнике — if (bDrawDebugEnabled) AddCrossWS(ShadowSampleTranslatedWorldPos - DFDemote(ResolvedView.PreViewTranslation), 30000.0f, float4(1, 0, 1, 0.5));
1115 Директива препроцессора — #endif
1116 Строка реализации — continue; // Conservative density is 0 so skip and go to the next sample
1118 Директива препроцессора — #if CLOUD_DEBUG_SAMPLES
1119 Альтернативная ветвь — else
1121 Условие в исходнике — if (bDrawDebugEnabled) AddCrossWS(ShadowSampleTranslatedWorldPos - DFDemote(ResolvedView.PreViewTranslation), 30000.0f, float4(0, 1, 1, 0.5));
1123 Директива препроцессора — #endif // CLOUD_DEBUG_SAMPLES
1124 Директива препроцессора — #endif
1126 Условие в исходнике — if (MaterialParameters.CloudSampleNormAltitudeInLayer <= 0.0f || MaterialParameters.CloudSampleNormAltitudeInLayer >= 1.0f)
1128 Строка реализации — break; // Ignore remaining samples since we have just traveled out of the cloud layer.
1131 Строка реализации — VolumetricCloudCalcPixelMaterialInputs(MaterialParameters, PixelMaterialInputs);
1132 Строка реализации — ConvertCloudPixelMaterialInputsToWorkingColorSpace(PixelMaterialInputs);
1133 Строка реализации — MATVEC ShadowExtinctionCoefficients = ColorToMATVEC(SampleExtinctionCoefficients(PixelMaterialInputs));
1135 Строка реализации — ParticipatingMediaContext ShadowPMC = SetupParticipatingMediaContext(0.0f, ShadowExtinctionCoefficients, MsScattFactor, MsExtinFactor, 0.0f, 0.0f);
1137 Строка реализации — UNROLL
1138 Цикл — for (ms = 0; ms < MSCOUNT; ++ms)
1140 Строка реализации — ExtinctionAcc[ms] += ShadowPMC.ExtinctionCoefficients[ms] * ExtinctionFactor;
1144 Строка реализации — UNROLL
1145 Цикл — for (ms = 0; ms < MSCOUNT; ++ms)
1147 Строка реализации — PMC.TransmittanceToLight0[ms] *= exp(-ExtinctionAcc[ms] * ShadowDtMeter);
1149 Директива препроцессора — #endif // Use cloud shadowmap
1154 Директива препроцессора — #if CLOUD_SAMPLE_SECOND_LIGHT
1155 Строка реализации — { // CLOUD_SAMPLE_SECOND_LIGHT
1156 Директива препроцессора — #if MATERIAL_VOLUMETRIC_ADVANCED_RAYMARCH_VOLUME_SHADOW==0 // Use cloud shadowmap instead of ray marching.
1157 Строка реализации — float OutOpticalDepth = 0.0f;
1158 Строка реализации — float CloudShadow = GetCloudVolumetricShadow(SampleTranslatedWorldPosition, RenderVolumetricCloudParameters.CloudShadowmapTranslatedWorldToLightClipMatrix[1], RenderVolumetricCloudParameters.CloudShadowmapFarDepthKm[1].x,
1159 Строка реализации — RenderVolumetricCloudParameters.CloudShadowTexture1, RenderVolumetricCloudParameters.CloudBilinearTextureSampler, OutOpticalDepth);
1160 Строка реализации — UNROLL
1161 Цикл — for (ms = 0; ms < MSCOUNT; ++ms)
1163 Строка реализации — PMC.TransmittanceToLight1[ms] *= exp(-OutOpticalDepth * (ms == 0 ? 1.0f : pow(MsExtinFactor, ms)));
1165 Директива препроцессора — #else // Use cloud shadowmap
1166 Строка реализации — UNROLL
1167 Цикл — for (ms = 0; ms < MSCOUNT; ++ms)
1169 Строка реализации — ExtinctionAcc[ms] = 0.0f;
1172 Строка реализации — const float ShadowDtMeter = ShadowLengthTest * CENTIMETER_TO_METER;
1173 Строка реализации — float PreviousNormT = 0.0f;
1174 Цикл — for (float ShadowT = InvShadowStepCount; ShadowT <= 1.00001f; ShadowT += InvShadowStepCount)
1176 Строка реализации — float CurrentNormT = ShadowT * ShadowT; // CurrentNormT is the end of the considered segment to integrate, PreviousNormT is its beginning.
1177 Строка реализации — const float DetlaNormT = CurrentNormT - PreviousNormT;
1178 Строка реализации — const float ExtinctionFactor = DetlaNormT;
1179 Строка реализации — const float ShadowSampleDistance = ShadowLengthTest * (PreviousNormT + DetlaNormT * ShadowJitterNorm);
1180 Строка реализации — UpdateMaterialCloudParam(MaterialParameters, SampleTranslatedWorldPosition + Light1Direction * ShadowSampleDistance, ShadowSampleWorldPositionDDX, ShadowSampleWorldPositionDDY,
1181 Строка реализации — ResolvedView, CloudLayerParams, ShadowSampleDistance, SPACE_SKIPPING_SLICE_DEPTH_OFF);
1182 Строка реализации — PreviousNormT = CurrentNormT;
1184 Директива препроцессора — #if MATERIAL_VOLUMETRIC_ADVANCED_CONSERVATIVE_DENSITY
1185 Условие в исходнике — if (MaterialParameters.VolumeSampleConservativeDensity.x <= 0.0f)
1187 Строка реализации — continue; // Conservative density is 0 so skip and go to the next sample
1189 Директива препроцессора — #endif
1191 Условие в исходнике — if (MaterialParameters.CloudSampleNormAltitudeInLayer <= 0.0f || MaterialParameters.CloudSampleNormAltitudeInLayer >= 1.0f)
1193 Строка реализации — break; // Ignore remaining samples since we have just traveld out of the cloud layer.
1196 Строка реализации — VolumetricCloudCalcPixelMaterialInputs(MaterialParameters, PixelMaterialInputs);
1197 Строка реализации — ConvertCloudPixelMaterialInputsToWorkingColorSpace(PixelMaterialInputs);
1198 Строка реализации — MATVEC ShadowExtinctionCoefficients = ColorToMATVEC(SampleExtinctionCoefficients(PixelMaterialInputs));
1200 Строка реализации — ParticipatingMediaContext ShadowPMC = SetupParticipatingMediaContext(0.0f, ShadowExtinctionCoefficients, MsScattFactor, MsExtinFactor, 0.0f, 0.0f);
1202 Строка реализации — UNROLL
1203 Цикл — for (ms = 0; ms < MSCOUNT; ++ms)
1205 Строка реализации — ExtinctionAcc[ms] += ShadowPMC.ExtinctionCoefficients[ms] * ExtinctionFactor;
1209 Строка реализации — UNROLL
1210 Цикл — for (ms = 0; ms < MSCOUNT; ++ms)
1212 Строка реализации — PMC.TransmittanceToLight1[ms] *= exp(-ExtinctionAcc[ms] * ShadowDtMeter);
1214 Директива препроцессора — #endif // Use cloud shadowmap
1215 Строка реализации — } // CLOUD_SAMPLE_SECOND_LIGHT
1216 Директива препроцессора — #endif // CLOUD_SAMPLE_SECOND_LIGHT
1226 Условие в исходнике — if (any(PMC.ExtinctionCoefficients[0] > 0.0))
1228 Строка реализации — float tAPWeight = MATVEC_Min(TransmittanceToView);
1229 Строка реализации — tAPWeightedSum += t * tAPWeight;
1230 Строка реализации — tAPWeightsSum += tAPWeight;
1232 Директива препроцессора — #if CLOUD_MIN_AND_MAX_DEPTH
1233 Строка реализации — ClostestTAPWeightedSum += SampleContributeToClosest ? t * tAPWeight : 0.0f;
1234 Строка реализации — ClostestTAPWeightsSum  += SampleContributeToClosest ?     tAPWeight : 0.0f;
1235 Директива препроцессора — #endif // CLOUD_MIN_AND_MAX_DEPTH
1242 Директива препроцессора — #if CLOUD_SAMPLE_LOCAL_LIGHTS
1243 Строка реализации — float3 LocalLightScatteredLuminance[MSCOUNT];
1244 Строка реализации — UNROLL
1245 Цикл — for (ms = 0; ms < MSCOUNT; ++ms)
1247 Строка реализации — LocalLightScatteredLuminance[ms] = 0.0f;
1249 Условие в исходнике — if (ForwardLightStruct.NumLocalLights > 0)
1251 Строка реализации — const float2 PixelPos = SvPosition.xy * RenderVolumetricCloudParameters.TracingCoordToFullResPixelCoordScaleBias.xy - ResolvedView.ViewRectMin.xy;// *RenderVolumetricCloudParameters.TracingCoordToFullResPixelCoordScaleBias.xy; // We do not take into account the bias so this owuld not work for split screens / VR.
1253 Строка реализации — float4 ClipPos = mul(float4(SampleTranslatedWorldPosition, 1.0f), PrimaryView.TranslatedWorldToClip);
1254 Строка реализации — ClipPos /= ClipPos.w;
1255 Строка реализации — const float SceneDepth = ConvertFromDeviceZ(ClipPos.z);
1257 Строка реализации — uint GridIndex = ComputeLightGridCellIndex(PixelPos, SceneDepth, 0);
1258 Строка реализации — const FCulledLightsGridHeader CulledLightsGridHeader = GetCulledLightsGridHeader(GridIndex);
1261 Строка реализации — LOOP
1262 Цикл — for (uint GridLightListIndex = 0; GridLightListIndex < CulledLightsGridHeader.NumLights; GridLightListIndex++)
1264 Строка реализации — const FLocalLightData LocalLight = GetLocalLightDataFromGrid(CulledLightsGridHeader.DataStartIndex + GridLightListIndex, 0);
1266 Строка реализации — const float VolumetricScatteringIntensity = UnpackVolumetricScatteringIntensity(LocalLight);
1268 Условие в исходнике — if (VolumetricScatteringIntensity > 0)
1270 Строка реализации — const FDeferredLightData LightData = ConvertToDeferredLight(LocalLight);
1272 Строка реализации — float3 L = 0;
1273 Строка реализации — float3 ToLight = 0;
1274 Строка реализации — float LightMask = GetLocalLightAttenuation(SampleTranslatedWorldPosition, LightData, ToLight, L);
1276 Строка реализации — float Lighting;
1277 Условие в исходнике — if( LightData.bRectLight )
1279 Строка реализации — FRect Rect = GetRect( ToLight, LightData );
1280 Строка реализации — Lighting = IntegrateLight(Rect);
1282 Альтернативная ветвь — else
1284 Строка реализации — FCapsuleLight Capsule = GetCapsule(ToLight, LightData);
1285 Строка реализации — Capsule.DistBiasSqr = 1.0f;
1286 Строка реализации — Lighting = IntegrateLight(Capsule, LightData.bInverseSquared);
1289 Строка реализации — float3 CombinedAttenuation = Lighting * LightMask;
1290 Условие в исходнике — if (CombinedAttenuation.r <= 0.0f)
1292 Строка реализации — continue;	// Skip shadow tracing if we know light is already not visible here
1294 Строка реализации — CombinedAttenuation *= LightData.Color;
1297 Строка реализации — MATVEC ExtinctionAcc[MSCOUNT];
1298 Строка реализации — const float SampleToLightLen = length(ToLight);
1299 Строка реализации — const float3 SampleToLightNorm = ToLight / max(1e-5, SampleToLightLen);
1300 Строка реализации — const float ShadowLengthTest = SampleToLightLen;
1301 Строка реализации — const float ShadowStepCount = RenderVolumetricCloudParameters.LocalLightsShadowSampleCount;
1302 Строка реализации — const float InvShadowStepCount = 1.0f / ShadowStepCount;
1303 Строка реализации — const float ShadowJitterNorm = 0.5f;
1304 Строка реализации — const float ShadowDtMeter = ShadowLengthTest * CENTIMETER_TO_METER / ShadowStepCount;
1306 Строка реализации — UNROLL
1307 Цикл — for (ms = 0; ms < MSCOUNT; ++ms)
1309 Строка реализации — ExtinctionAcc[ms] = 0.0f;
1311 Условие в исходнике — if (ShadowStepCount > 0.0f)
1314 Цикл — for (float ShadowT = ShadowJitterNorm; ShadowT < ShadowStepCount; ShadowT += 1.0f)
1316 Строка реализации — UpdateMaterialCloudParam(MaterialParameters, SampleTranslatedWorldPosition + SampleToLightNorm * ShadowLengthTest * (ShadowT * InvShadowStepCount), ShadowSampleWorldPositionDDX, ShadowSampleWorldPositionDDY,
1317 Строка реализации — ResolvedView, CloudLayerParams, TRACING_SHADOW_DISTANCE_OFF, SPACE_SKIPPING_SLICE_DEPTH_OFF);
1318 Строка реализации — const float ExtinctionFactor = 1.0f;
1320 Строка реализации — VolumetricCloudCalcPixelMaterialInputs(MaterialParameters, PixelMaterialInputs);
1321 Строка реализации — ConvertCloudPixelMaterialInputsToWorkingColorSpace(PixelMaterialInputs);
1322 Строка реализации — MATVEC ShadowExtinctionCoefficients = ColorToMATVEC(SampleExtinctionCoefficients(PixelMaterialInputs));
1324 Условие в исходнике — if (MaterialParameters.CloudSampleNormAltitudeInLayer <= 0.0f || MaterialParameters.CloudSampleNormAltitudeInLayer >= 1.0f)
1326 Строка реализации — ShadowExtinctionCoefficients = 0.0f; // Ignore remaining samples since we have just traveld out of the cloud layer.
1329 Строка реализации — ParticipatingMediaContext ShadowPMC = SetupParticipatingMediaContext(0.0f, ShadowExtinctionCoefficients, MsScattFactor, MsExtinFactor, 0.0f, 0.0f);
1331 Строка реализации — UNROLL
1332 Цикл — for (ms = 0; ms < MSCOUNT; ++ms)
1334 Строка реализации — ExtinctionAcc[ms] += ShadowPMC.ExtinctionCoefficients[ms] * ExtinctionFactor;
1339 Строка реализации — UNROLL
1340 Цикл — for (ms = 0; ms < MSCOUNT; ++ms)
1342 Строка реализации — MATVEC LocalLightTransmittance = exp(-ExtinctionAcc[ms] * ShadowDtMeter);
1344 Строка реализации — LocalLightScatteredLuminance[ms] +=
1345 Строка реализации — VolumetricScatteringIntensity * CombinedAttenuation
1346 Строка реализации — * IsotropicPhase()				// TODO add support for the cloud phase function
1347 Строка реализации — * LocalLightTransmittance;		// Transmittance accounting for multiple scattering approximation
1352 Директива препроцессора — #endif // CLOUD_SAMPLE_LOCAL_LIGHTS
1358 Строка реализации — UNROLL
1359 Цикл — for (ms = MSCOUNT - 1; ms >= 0; --ms) // Must terminate with 0 because this is where TransmittanceToView is updated.
1361 Строка реализации — const MATVEC ScatteringCoefficients = PMC.ScatteringCoefficients[ms];
1362 Строка реализации — const MATVEC ExtinctionCoefficients = PMC.ExtinctionCoefficients[ms];
1365 Строка реализации — const float3 TransmittanceToLight0 = PMC.TransmittanceToLight0[ms];
1366 Строка реализации — float3 SunSkyLuminance = TransmittanceToLight0 * Light0IlluminanceFinal * PMPC.Phase0[ms];
1368 Директива препроцессора — #if CLOUD_SAMPLE_SECOND_LIGHT
1369 Строка реализации — const float3 TransmittanceToLight1 = PMC.TransmittanceToLight1[ms];
1370 Строка реализации — SunSkyLuminance += TransmittanceToLight1 * Light1IlluminanceFinal * PMPC.Phase1[ms];
1371 Директива препроцессора — #endif
1375 Строка реализации — SunSkyLuminance += (ms == 0 ? DistantLightLuminance : float3(0.0f, 0.0f, 0.0f));
1377 Директива препроцессора — #if CLOUD_SAMPLE_LOCAL_LIGHTS
1378 Строка реализации — SunSkyLuminance += LocalLightScatteredLuminance[ms];
1379 Директива препроцессора — #endif
1384 Строка реализации — const float3 ScatteredLuminance = SunSkyLuminance * ScatteringCoefficients + EmissiveLuminance;
1386 Директива препроцессора — #if 0
1388 Строка реализации — const MATVEC SafePathSegmentTransmittance = exp(-ExtinctionCoefficients * dtMeters);
1389 Строка реализации — const float3 LuminanceContribution = TransmittanceToView * ScatteredLuminance * dtMeters;
1390 Строка реализации — Luminance += LuminanceContribution;
1392 Директива препроцессора — #if CLOUD_MIN_AND_MAX_DEPTH
1393 Строка реализации — ClosestLuminance += SampleContributeToClosest ? LuminanceContribution : 0.0;
1394 Директива препроцессора — #endif // CLOUD_MIN_AND_MAX_DEPTH
1396 Директива препроцессора — #elif 1
1399 Строка реализации — MATVEC SafeExtinctionThreshold = 0.000001f;
1400 Строка реализации — const MATVEC SafeExtinctionCoefficients = max(SafeExtinctionThreshold, ExtinctionCoefficients);
1401 Строка реализации — const MATVEC SafePathSegmentTransmittance = exp(-SafeExtinctionCoefficients * dtMeters);
1402 Строка реализации — float3 LuminanceIntegral = (ScatteredLuminance - ScatteredLuminance * SafePathSegmentTransmittance) / SafeExtinctionCoefficients;
1403 Строка реализации — const float3 LuminanceContribution = TransmittanceToView * LuminanceIntegral;
1404 Строка реализации — Luminance += LuminanceContribution;
1406 Директива препроцессора — #if CLOUD_MIN_AND_MAX_DEPTH
1407 Строка реализации — ClosestLuminance += SampleContributeToClosest ? LuminanceContribution : 0.0;
1408 Директива препроцессора — #endif // CLOUD_MIN_AND_MAX_DEPTH
1410 Директива препроцессора — #else
1412 Строка реализации — MATVEC S1 = TransmittanceToLight0 * ScatteringCoefficients;
1413 Строка реализации — MATVEC SafeExtinctionThreshold = 0.000001f;
1414 Строка реализации — const MATVEC SafeExtinctionCoefficients = max(SafeExtinctionThreshold, ExtinctionCoefficients);
1415 Строка реализации — const MATVEC SafePathSegmentTransmittance = exp(-SafeExtinctionCoefficients * dtMeters);
1416 Строка реализации — MATVEC Factor = SafePathSegmentTransmittance;
1417 Строка реализации — float3 AnalyticalShadowedScattered = (Factor * S0 - Factor * S1 - Factor * dtMeters * SafeExtinctionCoefficients * S1 + ((-float3(1.0, 1.0, 1.0) + dtMeters * SafeExtinctionCoefficients) * S0 + S1))
1418 Строка реализации — / (dtMeters * SafeExtinctionCoefficients * SafeExtinctionCoefficients);
1421 Строка реализации — float3 SkyScatteredLuminance = SunSkyLuminance * ScatteringCoefficients;
1422 Строка реализации — float3 SkyLuminanceIntegral = (ScatteredLuminance - ScatteredLuminance * SafePathSegmentTransmittance) / SafeExtinctionCoefficients;
1423 Строка реализации — const float3 LuminanceContribution = TransmittanceToView * ((AnalyticalShadowedScattered * Light0IlluminanceFinal * PMPC.Phase0[ms]) + (ms == 0 ? SkyLuminanceIntegral : float3(0.0f, 0.0f, 0.0f)));
1424 Строка реализации — Luminance += LuminanceContribution;
1425 Условие в исходнике — if (ms == 0) S0 = S1;
1427 Директива препроцессора — #if CLOUD_MIN_AND_MAX_DEPTH
1428 Строка реализации — ClosestLuminance += SampleContributeToClosest ? LuminanceContribution : 0.0;
1429 Директива препроцессора — #endif // CLOUD_MIN_AND_MAX_DEPTH
1430 Директива препроцессора — #endif
1432 Условие в исходнике — if (ms == 0)
1434 Строка реализации — TransmittanceToView *= SafePathSegmentTransmittance;
1436 Директива препроцессора — #if CLOUD_MIN_AND_MAX_DEPTH
1437 Строка реализации — ClosestTransmittanceToView *= TClosestDepthBufferCm > t ? SafePathSegmentTransmittance : 1.0;
1438 Директива препроцессора — #endif // CLOUD_MIN_AND_MAX_DEPTH
1443 Условие в исходнике — if (all(TransmittanceToView < RenderVolumetricCloudParameters.StopTracingTransmittanceThreshold) && (!CLOUD_DEBUG_VIEW_MODE))
1445 Строка реализации — break;
1448 Строка реализации — t += StepT;
1451 Директива препроцессора — #if CLOUD_DEBUG_VIEW_MODE
1452 Условие в исходнике — if (RenderVolumetricCloudParameters.CloudDebugViewMode >= 1)
1454 Строка реализации — OutColor0.r = 1.0 - saturate(DebugZeroConservativeDensitySampleCount / float(IStepCount));
1455 Директива препроцессора — #if SHADER_RENDERVIEW_CS_WITH_EMPTY_SPACE_SKIPPING
1456 Условие в исходнике — if (RenderVolumetricCloudParameters.CloudDebugViewMode == 2)
1458 Строка реализации — OutColor0.g = saturate(StartDepthCm / StartTracingSampleVolumeDepth);
1460 Директива препроцессора — #endif
1462 Директива препроцессора — #endif
1471 Строка реализации — const float OutputPreExposure = (ResolvedView.RealTimeReflectionCapture ? ResolvedView.RealTimeReflectionCapturePreExposure : ResolvedView.PreExposure);
1473 Директива препроцессора — #if SUPPORT_PRIMITIVE_ALPHA_HOLDOUT
1474 Условие в исходнике — if (IsVolumetricCloudHoldout(View.EnvironmentComponentsFlags) && View.bPrimitiveAlphaHoldoutEnabled)
1476 Строка реализации — Luminance *= 0;
1477 Директива препроцессора — #if CLOUD_MIN_AND_MAX_DEPTH
1478 Строка реализации — ClosestLuminance *= 0;
1479 Директива препроцессора — #endif
1481 Строка реализации — OutHoldOutCoverage = saturate(1.0f - MATVEC_Avg(TransmittanceToView));
1483 Директива препроцессора — #endif
1492 Строка реализации — const float NoCloudDepth = TMax;
1493 Строка реализации — const float tAP = tAPWeightsSum==0.0f ? NoCloudDepth : tAPWeightedSum / max(0.0000000001f, tAPWeightsSum);
1494 Строка реализации — float MeanTransmittance = MATVEC_Avg(TransmittanceToView);
1495 Директива препроцессора — #if CLOUD_MIN_AND_MAX_DEPTH
1496 Строка реализации — const float ClosestTAP = ClostestTAPWeightsSum == 0.0f ? NoCloudDepth : ClostestTAPWeightedSum / max(0.0000000001f, ClostestTAPWeightsSum);
1497 Строка реализации — float ClosestMeanTransmittance = MATVEC_Avg(ClosestTransmittanceToView);
1498 Директива препроцессора — #endif // CLOUD_MIN_AND_MAX
1500 Строка реализации — float3 FogSampleWorldPositionRelativeToCameraCm = tAP * Raydir;
1501 Строка реализации — float4 ClipPos = mul(float4(RayTranslatedWorldOriginKm * KILOMETER_TO_CENTIMETER + FogSampleWorldPositionRelativeToCameraCm, 1.0f), PrimaryView.TranslatedWorldToClip);
1503 Директива препроцессора — #if SUPPORT_PRIMITIVE_ALPHA_HOLDOUT
1504 Строка реализации — const bool bApplyFogOnCloud			= RenderVolumetricCloudParameters.EnableHeightFog >= 2 || tAPWeightsSum;					// Use MeanTransmittance instead of tAPWeightsSum as it is more representative of what can happen since it has not been transformed. (but can result in more fog being applied, this makes alpha holdout correct)
1505 Директива препроцессора — #if CLOUD_MIN_AND_MAX_DEPTH
1506 Строка реализации — const bool bApplyFogOnClosestCloud	= RenderVolumetricCloudParameters.EnableHeightFog >= 2 || ClosestMeanTransmittance < 1.0f;	// Idem
1507 Директива препроцессора — #endif
1508 Директива препроцессора — #else // SUPPORT_PRIMITIVE_ALPHA_HOLDOUT
1510 Строка реализации — const bool bApplyFogOnCloud			= RenderVolumetricCloudParameters.EnableHeightFog >= 2 || tAPWeightsSum > 0.0f;
1511 Директива препроцессора — #if CLOUD_MIN_AND_MAX_DEPTH
1512 Строка реализации — const bool bApplyFogOnClosestCloud	= RenderVolumetricCloudParameters.EnableHeightFog >= 2 || ClostestTAPWeightsSum > 0.0f;
1513 Директива препроцессора — #endif
1514 Директива препроцессора — #endif // SUPPORT_PRIMITIVE_ALPHA_HOLDOUT
1516 Условие в исходнике — if (RenderVolumetricCloudParameters.EnableAerialPerspectiveSampling && bApplyFogOnCloud)
1518 Строка реализации — float4 AerialPerspective;
1520 Условие в исходнике — if (!ResolvedView.RealTimeReflectionCapture &&	// We do not generate a 360 CameraAerialPerspectiveVolume with separated Mie and Ray contribution as of today.
1521 Строка реализации — (RenderVolumetricCloudParameters.AerialPerspectiveRayOnlyStartDistanceKm + RenderVolumetricCloudParameters.AerialPerspectiveMieOnlyStartDistanceKm) > 0.0f)
1523 Строка реализации — float4 MieAP = GETAERIALPERSPECTIVE(View.CameraAerialPerspectiveVolumeMieOnly, View.CameraAerialPerspectiveVolumeMieOnlySampler, FogSampleWorldPositionRelativeToCameraCm,
1524 Строка реализации — max(ResolvedView.SkyAtmosphereAerialPerspectiveStartDepthKm, RenderVolumetricCloudParameters.AerialPerspectiveMieOnlyStartDistanceKm), RenderVolumetricCloudParameters.AerialPerspectiveMieOnlyFadeDistanceKmInv);
1525 Строка реализации — float4 RayAP = GETAERIALPERSPECTIVE(View.CameraAerialPerspectiveVolumeRayOnly, View.CameraAerialPerspectiveVolumeRayOnlySampler, FogSampleWorldPositionRelativeToCameraCm,
1526 Строка реализации — max(ResolvedView.SkyAtmosphereAerialPerspectiveStartDepthKm, RenderVolumetricCloudParameters.AerialPerspectiveRayOnlyStartDistanceKm), RenderVolumetricCloudParameters.AerialPerspectiveRayOnlyFadeDistanceKmInv);
1528 Строка реализации — AerialPerspective = float4(MieAP.rgb + RayAP.rgb, MieAP.a * RayAP.a);
1530 Альтернативная ветвь — else
1532 Строка реализации — const float NearFadeOutRangeInvDepthKm = 1.0 / 0.00001f; // 1 centimeter fade region
1535 Строка реализации — AerialPerspective = GETAERIALPERSPECTIVE(View.CameraAerialPerspectiveVolume, View.CameraAerialPerspectiveVolumeSampler, FogSampleWorldPositionRelativeToCameraCm, ResolvedView.SkyAtmosphereAerialPerspectiveStartDepthKm, NearFadeOutRangeInvDepthKm);
1540 Строка реализации — float CloudMeanCoverage = 1.0 - MeanTransmittance;
1541 Строка реализации — Luminance = AerialPerspective.rgb * CloudMeanCoverage + AerialPerspective.a * Luminance;
1543 Директива препроцессора — #if SUPPORT_PRIMITIVE_ALPHA_HOLDOUT
1544 Условие в исходнике — if(View.bPrimitiveAlphaHoldoutEnabled)
1546 Строка реализации — const float AerialPespectiveTransmittance = AerialPerspective.a;
1547 Строка реализации — const float AerialPespectiveCoverage = saturate(1.0 - AerialPespectiveTransmittance);
1550 Строка реализации — OutHoldOutCoverage   *= AerialPespectiveTransmittance;
1552 Условие в исходнике — if(IsSkyAtmosphereHoldout(View.EnvironmentComponentsFlags))
1554 Строка реализации — OutAboveCloudHoldOut = OutAboveCloudHoldOut * AerialPespectiveTransmittance + CloudMeanCoverage * AerialPespectiveCoverage;
1557 Директива препроцессора — #endif
1564 Условие в исходнике — if (bApplyFogOnCloud)
1566 Строка реализации — float4 HeightFogInscatteringAndTransmittance = float4(0, 0, 0, 1);
1568 Условие в исходнике — if (RenderVolumetricCloudParameters.EnableHeightFog > 0)
1570 Строка реализации — HeightFogInscatteringAndTransmittance = CalculateHeightFog(FogSampleWorldPositionRelativeToCameraCm);
1573 Директива препроцессора — #if PERMUTATION_SUPPORT_LOCAL_FOG_VOLUME
1574 Строка реализации — uint2 TilePos = uint2(SvPosition.xy * RenderVolumetricCloudParameters.TracingCoordToFullResPixelCoordScaleBias.xy - View.ViewRectMin.xy) / LFVTilePixelSize.xx;
1575 Строка реализации — float4 LFVContribution = GetLFVContribution(PrimaryView, TilePos, FogSampleWorldPositionRelativeToCameraCm);
1576 Условие в исходнике — if (LFVRenderInVolumetricFog > 0)
1578 Строка реализации — HeightFogInscatteringAndTransmittance = float4(LFVContribution.rgb + HeightFogInscatteringAndTransmittance.rgb * LFVContribution.a, LFVContribution.a * HeightFogInscatteringAndTransmittance.a);
1580 Директива препроцессора — #endif
1582 Условие в исходнике — if (FogStruct.ApplyVolumetricFog > 0)
1584 Строка реализации — float3 VolumeUV = ComputeVolumeUVFromNDC(ClipPos);
1585 Строка реализации — const uint EyeIndex = 0;
1586 Строка реализации — HeightFogInscatteringAndTransmittance = CombineVolumetricFog(HeightFogInscatteringAndTransmittance, VolumeUV, EyeIndex, length(FogSampleWorldPositionRelativeToCameraCm));
1589 Директива препроцессора — #if PERMUTATION_SUPPORT_LOCAL_FOG_VOLUME
1590 Условие в исходнике — if (LFVRenderInVolumetricFog == 0)
1592 Строка реализации — HeightFogInscatteringAndTransmittance = float4(LFVContribution.rgb + HeightFogInscatteringAndTransmittance.rgb * LFVContribution.a, LFVContribution.a * HeightFogInscatteringAndTransmittance.a);
1594 Директива препроцессора — #endif
1598 Строка реализации — float CloudMeanCoverage = 1.0 - MeanTransmittance;
1599 Строка реализации — Luminance = HeightFogInscatteringAndTransmittance.rgb * CloudMeanCoverage + HeightFogInscatteringAndTransmittance.a * Luminance;
1601 Директива препроцессора — #if SUPPORT_PRIMITIVE_ALPHA_HOLDOUT
1602 Условие в исходнике — if(View.bPrimitiveAlphaHoldoutEnabled)
1604 Строка реализации — const float ExponentialFogTransmittance = HeightFogInscatteringAndTransmittance.a;
1605 Строка реализации — const float ExponentialFogCoverage = saturate(1.0 - ExponentialFogTransmittance);
1608 Строка реализации — OutHoldOutCoverage *= ExponentialFogTransmittance;
1610 Условие в исходнике — if(IsExponentialFogHoldout(View.EnvironmentComponentsFlags))
1612 Строка реализации — OutAboveCloudHoldOut = OutAboveCloudHoldOut * ExponentialFogTransmittance + CloudMeanCoverage * ExponentialFogCoverage;
1615 Директива препроцессора — #endif
1620 Директива препроцессора — #if CLOUD_MIN_AND_MAX_DEPTH
1622 Строка реализации — float3 FogSampleWorldPositionRelativeToCameraCm = ClosestTAP * Raydir;
1623 Строка реализации — float4 ClipPos = mul(float4(RayTranslatedWorldOriginKm * KILOMETER_TO_CENTIMETER + FogSampleWorldPositionRelativeToCameraCm, 1.0f), PrimaryView.TranslatedWorldToClip);
1625 Условие в исходнике — if (RenderVolumetricCloudParameters.EnableAerialPerspectiveSampling && bApplyFogOnClosestCloud)
1627 Строка реализации — float4 AerialPerspective;
1629 Условие в исходнике — if (!ResolvedView.RealTimeReflectionCapture &&	// We do not generate a 360 CameraAerialPerspectiveVolume with separated Mie and Ray contribution as of today.
1630 Строка реализации — (RenderVolumetricCloudParameters.AerialPerspectiveRayOnlyStartDistanceKm + RenderVolumetricCloudParameters.AerialPerspectiveMieOnlyStartDistanceKm) > 0.0f)
1632 Строка реализации — float4 MieAP = GETAERIALPERSPECTIVE(View.CameraAerialPerspectiveVolumeMieOnly, View.CameraAerialPerspectiveVolumeMieOnlySampler, FogSampleWorldPositionRelativeToCameraCm,
1633 Строка реализации — max(ResolvedView.SkyAtmosphereAerialPerspectiveStartDepthKm, RenderVolumetricCloudParameters.AerialPerspectiveMieOnlyStartDistanceKm), RenderVolumetricCloudParameters.AerialPerspectiveMieOnlyFadeDistanceKmInv);
1634 Строка реализации — float4 RayAP = GETAERIALPERSPECTIVE(View.CameraAerialPerspectiveVolumeRayOnly, View.CameraAerialPerspectiveVolumeRayOnlySampler, FogSampleWorldPositionRelativeToCameraCm,
1635 Строка реализации — max(ResolvedView.SkyAtmosphereAerialPerspectiveStartDepthKm, RenderVolumetricCloudParameters.AerialPerspectiveRayOnlyStartDistanceKm), RenderVolumetricCloudParameters.AerialPerspectiveRayOnlyFadeDistanceKmInv);
1637 Строка реализации — AerialPerspective = float4(MieAP.rgb + RayAP.rgb, MieAP.a * RayAP.a);
1639 Альтернативная ветвь — else
1641 Строка реализации — const float NearFadeOutRangeInvDepthKm = 1.0 / 0.00001f; // 1 centimeter fade region
1644 Строка реализации — AerialPerspective = GETAERIALPERSPECTIVE(View.CameraAerialPerspectiveVolume, View.CameraAerialPerspectiveVolumeSampler, FogSampleWorldPositionRelativeToCameraCm, ResolvedView.SkyAtmosphereAerialPerspectiveStartDepthKm, NearFadeOutRangeInvDepthKm);
1649 Строка реализации — float MeanCoverage = 1.0 - ClosestMeanTransmittance;
1650 Строка реализации — ClosestLuminance = AerialPerspective.rgb * MeanCoverage + AerialPerspective.a * ClosestLuminance;
1657 Условие в исходнике — if (bApplyFogOnClosestCloud)
1659 Строка реализации — float4 HeightFogInscatteringAndTransmittance = float4(0, 0, 0, 1);
1661 Условие в исходнике — if (RenderVolumetricCloudParameters.EnableHeightFog > 0)
1663 Строка реализации — HeightFogInscatteringAndTransmittance = CalculateHeightFog(FogSampleWorldPositionRelativeToCameraCm);
1666 Директива препроцессора — #if PERMUTATION_SUPPORT_LOCAL_FOG_VOLUME
1667 Строка реализации — uint2 TilePos = uint2(SvPosition.xy * RenderVolumetricCloudParameters.TracingCoordToFullResPixelCoordScaleBias.xy - View.ViewRectMin.xy) / LFVTilePixelSize.xx;
1668 Строка реализации — float4 LFVContribution = GetLFVContribution(PrimaryView, TilePos, FogSampleWorldPositionRelativeToCameraCm);
1669 Условие в исходнике — if (LFVRenderInVolumetricFog > 0)
1671 Строка реализации — HeightFogInscatteringAndTransmittance = float4(LFVContribution.rgb + HeightFogInscatteringAndTransmittance.rgb * LFVContribution.a, LFVContribution.a * HeightFogInscatteringAndTransmittance.a);
1673 Директива препроцессора — #endif
1675 Условие в исходнике — if (FogStruct.ApplyVolumetricFog > 0)
1677 Строка реализации — float3 VolumeUV = ComputeVolumeUVFromNDC(ClipPos);
1678 Строка реализации — const uint EyeIndex = 0;
1679 Строка реализации — HeightFogInscatteringAndTransmittance = CombineVolumetricFog(HeightFogInscatteringAndTransmittance, VolumeUV, EyeIndex, length(FogSampleWorldPositionRelativeToCameraCm));
1682 Директива препроцессора — #if PERMUTATION_SUPPORT_LOCAL_FOG_VOLUME
1683 Условие в исходнике — if (LFVRenderInVolumetricFog == 0)
1685 Строка реализации — HeightFogInscatteringAndTransmittance = float4(LFVContribution.rgb + HeightFogInscatteringAndTransmittance.rgb * LFVContribution.a, LFVContribution.a * HeightFogInscatteringAndTransmittance.a);
1687 Директива препроцессора — #endif
1691 Строка реализации — float MeanCoverage = 1.0 - ClosestMeanTransmittance;
1692 Строка реализации — ClosestLuminance = HeightFogInscatteringAndTransmittance.rgb * MeanCoverage + HeightFogInscatteringAndTransmittance.a * ClosestLuminance;
1695 Директива препроцессора — #endif // CLOUD_MIN_AND_MAX_DEPTH
1697 Директива препроцессора — #if MATERIAL_VIRTUALTEXTURE_FEEDBACK
1698 Строка реализации — FinalizeVirtualTextureFeedback(MaterialParameters.VirtualTextureFeedback, SvPosition, View.VTFeedbackBuffer);
1699 Директива препроцессора — #endif
1705 Строка реализации — float GrayScaleTransmittance = MeanTransmittance < RenderVolumetricCloudParameters.StopTracingTransmittanceThreshold ? 0.0f : MeanTransmittance;
1706 Директива препроцессора — #if CLOUD_DEBUG_VIEW_MODE
1707 Условие в исходнике — if (RenderVolumetricCloudParameters.CloudDebugViewMode == 1)
1709 Строка реализации — OutColor0 = float4(OutColor0.r * OutputPreExposure, Luminance.gb * OutputPreExposure, GrayScaleTransmittance);
1711 Альтернативная ветвь — else if (RenderVolumetricCloudParameters.CloudDebugViewMode == 2)
1713 Строка реализации — OutColor0 = float4(OutColor0.rg * OutputPreExposure, Luminance.b * OutputPreExposure, GrayScaleTransmittance);
1715 Директива препроцессора — #else
1716 Строка реализации — OutColor0 = float4(Luminance * OutputPreExposure, GrayScaleTransmittance);
1717 Директива препроцессора — #endif
1719 Директива препроцессора — #if CLOUD_MIN_AND_MAX_DEPTH
1720 Директива препроцессора — #if CLOUD_DEBUG_VIEW_MODE
1721 Строка реализации — OutColor1 = OutColor0;
1722 Директива препроцессора — #else
1723 Строка реализации — float ClosestGrayScaleTransmittance = ClosestMeanTransmittance < RenderVolumetricCloudParameters.StopTracingTransmittanceThreshold ? 0.0f : ClosestMeanTransmittance;
1724 Строка реализации — OutColor1 = float4(ClosestLuminance * OutputPreExposure, ClosestGrayScaleTransmittance);
1725 Директива препроцессора — #endif
1726 Директива препроцессора — #endif // CLOUD_MIN_AND_MAX
1728 Строка реализации — OutDepth.x = MaxHalfFloat; // Default to far away depth to be flat and not intersect with any geometry.
1731 Строка реализации — OutDepth.x = ((GrayScaleTransmittance > 0.99) ? NoCloudDepth : tAP) * CENTIMETER_TO_KILOMETER; // using a small threshold on transmittance
```

<a id="sym-930671"></a>

## MainCommon

Shaders/Private/VolumetricCloud.usf, строка 1751 · prototype

```
MainCommon(MaterialParameters,SvPosition,OutColor0,OutDepth4,OutHoldOutCoverage,OutAboveCloudHoldOut)
```

Вхождение вызова · строки 1751–1751

```
1751 В теле другой функции вызывается MainCommon(MaterialParameters, SvPosition, OutColor0, OutDepth4, OutHoldOutCoverage, OutAboveCloudHoldOut). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930672"></a>

## MainCommon

Shaders/Private/VolumetricCloud.usf, строка 1791 · prototype

```
MainCommon(MaterialParameters,SvPosition,OutColor0,OutColor1,OutDepth,OutHoldOutCoverage,OutAboveCloudHoldOut)
```

Вхождение вызова · строки 1791–1797

```
1791 В теле другой функции вызывается MainCommon(MaterialParameters, SvPosition, OutColor0 #if CLOUD_MIN_AND_MAX_DEPTH , OutColor1 #endif , OutDepth , OutHoldOutCoverage , OutAboveCloudHoldOut). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930673"></a>

## GetDefaultDepth

Shaders/Private/VolumetricCloud.usf, строка 1863 · function

```
float GetDefaultDepth()
```

AST · строки 1863–1866

```
1865 Возвращает StartTracingSampleVolumeDepth * CENTIMETER_TO_KILOMETER
```

<a id="sym-930674"></a>

## GetDefaultThreadData

Shaders/Private/VolumetricCloud.usf, строка 1868 · function

```
FThreadData GetDefaultThreadData()
```

AST · строки 1868–1873

```
1870 Объявляет — FThreadData ThreadData;
1871 Записывает в ThreadData.FrontDepthKm значение GetDefaultDepth()
1872 Возвращает ThreadData
```

<a id="sym-930675"></a>

## Reduce

Shaders/Private/VolumetricCloud.usf, строка 1875 · function

```
FThreadData Reduce(FThreadData A,FThreadData B)
```

AST · строки 1875–1880

```
1877 Объявляет — FThreadData Out;
1878 Записывает в Out.FrontDepthKm значение min(A.FrontDepthKm, B.FrontDepthKm)
1879 Возвращает Out
```

<a id="sym-930676"></a>

## GetSliceDepth

Shaders/Private/VolumetricCloud.usf, строка 1882 · function

```
float GetSliceDepth()
```

AST · строки 1882–1885

```
1884 Возвращает RenderVolumetricCloudParameters.EmptySpaceSkippingSliceDepth
```

<a id="sym-930677"></a>

## GetSvPositionEmptySpaceSkippingValue

Shaders/Private/VolumetricCloud.usf, строка 1887 · function

```
float GetSvPositionEmptySpaceSkippingValue(in ViewState ResolvedView,in uint3 DispatchThreadId,in uint3 GroupThreadId,in float3 SampleFroxelOffset)
```

AST · строки 1887–1928

```
1889 Ветка препроцессора — #if MATERIAL_VOLUMETRIC_CLOUD_EMPTY_SPACE_SKIPPING_OUTPUT
1890   Объявляет — float2 PixelUV = float2(DispatchThreadId.x + SampleFroxelOffset.x, DispatchThreadId.y + SampleFroxelOffset.y) / StartTracingDistanceTextureResolution;
1891   Объявляет — float4 SvPosition = float4(PixelUV * ResolvedView.ViewSizeAndInvSize.xy, 0.1, 1);
1893   Объявляет — FMaterialPixelParameters MaterialParameters = MakeInitializedMaterialPixelParameters();
1897   Объявляет — FPixelMaterialInputs PixelMaterialInputs;
1898   Вызывает CalcMaterialParameters(MaterialParameters, PixelMaterialInputs, SvPosition, true)
1900   Объявляет — FCloudLayerParameters CloudLayerParams = GetCloudLayerParams( RenderVolumetricCloudParameters.CloudLayerCenterKm, RenderVolumetricCloudParameters.PlanetRadiusKm, RenderVolumetricCloudParameters.BottomRadiusKm, RenderVolumetricCloudParameters.TopRadiusKm);
1904   Объявляет — const float SampleDistanceFromCamera = (float(GroupThreadId.z) + SampleFroxelOffset.z) * GetSliceDepth();
1905   Объявляет — const float3 Raydir = -MaterialParameters.CameraVector;
1906   Объявляет — const float3 SampleTranslatedWorldPosition = GetTranslatedWorldCameraPosFromView(ResolvedView, SvPosition.xy) + Raydir * SampleDistanceFromCamera;
1908   Ветка препроцессора — #if USE_ANALYTIC_DERIVATIVES
1909     Объявляет — const float3 TranslatedWorldPositionOffsetX = SvPositionToResolvedTranslatedWorld(SvPosition + float4(1.0f, 0.0f, 0.0f, 0.0f));
1910     Объявляет — const float3 TranslatedWorldPositionOffsetY = SvPositionToResolvedTranslatedWorld(SvPosition + float4(0.0f, 1.0f, 0.0f, 0.0f));
1911     Объявляет — const float3 RayDirOffsetX = GetCameraVector(ResolvedView, TranslatedWorldPositionOffsetX, ResolvedView.TranslatedWorldCameraOrigin);
1912     Объявляет — const float3 RayDirOffsetY = GetCameraVector(ResolvedView, TranslatedWorldPositionOffsetY, ResolvedView.TranslatedWorldCameraOrigin);
1913     Объявляет — float3 SampleWorldPositionDDX = (GetTranslatedWorldCameraPosFromView(ResolvedView, SvPosition.xy + float2(1.0f, 0.0f)) + RayDirOffsetX * SampleDistanceFromCamera) - SampleTranslatedWorldPosition;
1914     Объявляет — float3 SampleWorldPositionDDY = (GetTranslatedWorldCameraPosFromView(ResolvedView, SvPosition.xy + float2(0.0f, 1.0f)) + RayDirOffsetY * SampleDistanceFromCamera) - SampleTranslatedWorldPosition;
1915     Ветка препроцессора — #else
1916       Объявляет — float3 SampleWorldPositionDDX = 0.0f;
1917       Объявляет — float3 SampleWorldPositionDDY = 0.0f;
1920   Вызывает UpdateMaterialCloudParam(MaterialParameters, SampleTranslatedWorldPosition, SampleWorldPositionDDX, SampleWorldPositionDDY, ResolvedView, CloudLayerParams, TRACING_SHADOW_DISTANCE_OFF, GetSliceDepth())
1923   Объявляет — const float CloudEmptySpaceSkippingOutput0 = GetVolumetricCloudEmptySpaceSkippingOutput0(MaterialParameters);
1924   Возвращает CloudEmptySpaceSkippingOutput0
1925   Ветка препроцессора — #else
1926     Возвращает 0
```

<a id="sym-930678"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/VolumetricCloud.usf, строка 1966 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-930679"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/VolumetricCloud.usf, строка 1980 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-930680"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/VolumetricCloud.usf, строка 1990 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-930681"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/VolumetricCloud.usf, строка 2000 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-930682"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/VolumetricCloud.usf, строка 2010 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-930683"></a>

## CalcMaterialParameters

Shaders/Private/VolumetricCloud.usf, строка 2102 · prototype

```
CalcMaterialParameters(MaterialParameters,PixelMaterialInputs,SvPosition,true)
```

Вхождение вызова · строки 2102–2102

```
2102 В теле другой функции вызывается CalcMaterialParameters(MaterialParameters, PixelMaterialInputs, SvPosition, true). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930684"></a>

## VolumetricCloudCalcPixelMaterialInputs

Shaders/Private/VolumetricCloud.usf, строка 2196 · prototype

```
VolumetricCloudCalcPixelMaterialInputs(MaterialParameters,PixelMaterialInputs)
```

Вхождение вызова · строки 2196–2196

```
2196 В теле другой функции вызывается VolumetricCloudCalcPixelMaterialInputs(MaterialParameters, PixelMaterialInputs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930685"></a>

## ConvertCloudPixelMaterialInputsToWorkingColorSpace

Shaders/Private/VolumetricCloud.usf, строка 2197 · prototype

```
ConvertCloudPixelMaterialInputsToWorkingColorSpace(PixelMaterialInputs)
```

Вхождение вызова · строки 2197–2197

```
2197 В теле другой функции вызывается ConvertCloudPixelMaterialInputsToWorkingColorSpace(PixelMaterialInputs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930686"></a>

## CloudShadowData_LoadSrc

Shaders/Private/VolumetricCloud.usf, строка 2243 · function

```
CloudShadowData CloudShadowData_LoadSrc(uint2 Coord)
```

AST · строки 2243–2251

```
2245 Объявляет — float3 TexData = CloudShadowTexture.Load(uint3(Coord, 0));
2246 Объявляет — CloudShadowData CloudData;
2247 Записывает в CloudData.DepthKm значение TexData.x
2248 Записывает в CloudData.MeanExtinction значение TexData.y
2249 Записывает в CloudData.MaxOpticalDepth значение TexData.z
2250 Возвращает CloudData
```

<a id="sym-930687"></a>

## CloudShadowData_Sample

Shaders/Private/VolumetricCloud.usf, строка 2253 · function

```
CloudShadowData CloudShadowData_Sample(float2 Coord)
```

AST · строки 2253–2261

```
2255 Объявляет — float3 TexData = CloudShadowTexture.SampleLevel(BilinearSampler, Coord, 0);
2256 Объявляет — CloudShadowData CloudData;
2257 Записывает в CloudData.DepthKm значение TexData.x
2258 Записывает в CloudData.MeanExtinction значение TexData.y
2259 Записывает в CloudData.MaxOpticalDepth значение TexData.z
2260 Возвращает CloudData
```

<a id="sym-930688"></a>

## CloudShadowData_WriteDst

Shaders/Private/VolumetricCloud.usf, строка 2263 · function

```
void CloudShadowData_WriteDst(in CloudShadowData CloudData,uint2 Coord)
```

AST · строки 2263–2266

```
2265 Записывает в OutCloudShadowTexture[Coord] значение float3(CloudData.DepthKm, CloudData.MeanExtinction, CloudData.MaxOpticalDepth)
```

<a id="sym-930689"></a>

## CloudShadowData_WriteDst

Shaders/Private/VolumetricCloud.usf, строка 2326 · prototype

```
CloudShadowData_WriteDst(OutputCloudData,CenterCoord)
```

Вхождение вызова · строки 2326–2326

```
2326 В теле другой функции вызывается CloudShadowData_WriteDst(OutputCloudData, CenterCoord). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930690"></a>

## CloudShadowData_WriteDst

Shaders/Private/VolumetricCloud.usf, строка 2345 · prototype

```
CloudShadowData_WriteDst(Data0,CenterCoord)
```

Вхождение вызова · строки 2345–2345

```
2345 В теле другой функции вызывается CloudShadowData_WriteDst(Data0, CenterCoord). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930691"></a>

## AddQuadWS

Shaders/Private/VolumetricCloud.usf, строка 2395 · prototype

```
AddQuadWS(NearClipPlaneWorldPos00,NearClipPlaneWorldPos01,NearClipPlaneWorldPos11,NearClipPlaneWorldPos10,DebugColor)
```

Вхождение вызова · строки 2395–2395

```
2395 В теле другой функции вызывается AddQuadWS(NearClipPlaneWorldPos00, NearClipPlaneWorldPos01, NearClipPlaneWorldPos11, NearClipPlaneWorldPos10, DebugColor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930692"></a>

## CloudShadowUvToWorldSpace

Shaders/Private/VolumetricCloudCommon.ush, строка 26 · function

```
float3 CloudShadowUvToWorldSpace(in float ZDepth,in float2 UV,in float4x4 WorldToLightClipShadowMatrixInv)
```

AST · строки 26–33

```
28 Объявляет — const float NearZDepth = 1.0f;
29 Объявляет — float4 ClipCoord = float4(UV * float2(2.0f, -2.0f) + float2(-1.0f, 1.0f), ZDepth, 1.0f);
30 Объявляет — float4 HomogeneousCoord = mul(ClipCoord, WorldToLightClipShadowMatrixInv);
31 Объявляет — float3 WorldPos = HomogeneousCoord.xyz / HomogeneousCoord.www;
32 Возвращает WorldPos
```

<a id="sym-930693"></a>

## CloudShadowWorldSpaceToUv

Shaders/Private/VolumetricCloudCommon.ush, строка 40 · function

```
float2 CloudShadowWorldSpaceToUv(in float3 TranslatedWorldPosition,in float4x4 TranslatedWorldToLightClipMatrix,inout float z)
```

AST · строки 40–48

```
42 Объявляет — float4 ClipSpace = mul(float4(TranslatedWorldPosition, 1.0f), TranslatedWorldToLightClipMatrix);
43 Обновляет ClipSpace операцией /= с ClipSpace.wwww
44 Записывает в z значение ClipSpace.z
45 Объявляет — float2 UVs = ClipSpace.xy;
46 Записывает в UVs значение 0.5f + float2(0.5f, -0.5f) * UVs
47 Возвращает UVs
```

<a id="sym-930694"></a>

## GetCloudVolumetricShadow

Shaders/Private/VolumetricCloudCommon.ush, строка 54 · function

```
float GetCloudVolumetricShadow(in float3 TranslatedWorldPosition,in float4x4 CloudShadowmapTranslatedWorldToLightClipMatrix,in float ShadowmapFarDepthKm,Texture2D<float3> VolumetricCloudShadowMapTexture,SamplerState VolumetricCloudShadowMapTextureSampler,inout float OutOpticalDepth)
```

AST · строки 54–68

```
57 Объявляет — float CloudShadowSampleZ = 0.0f;
58 Объявляет — float2 UVs = CloudShadowWorldSpaceToUv(TranslatedWorldPosition, CloudShadowmapTranslatedWorldToLightClipMatrix, CloudShadowSampleZ);
59 Объявляет — const float3 CloudShadowData = VolumetricCloudShadowMapTexture.SampleLevel(VolumetricCloudShadowMapTextureSampler, UVs.xy, 0).rgb;
60 Объявляет — const float ShadowFrontDepthKm = CloudShadowData.r;
61 Объявляет — const float MeanExtinction = CloudShadowData.g;
62 Объявляет — const float MaxOpticalDepth = CloudShadowData.b;
63 Объявляет — const float SampleDepthKm = saturate(1.0f - CloudShadowSampleZ) * ShadowmapFarDepthKm;
64 Записывает в OutOpticalDepth значение MeanExtinction * (max(0.0f, SampleDepthKm - ShadowFrontDepthKm) * KILOMETER_TO_METER)
65 Записывает в OutOpticalDepth значение min(MaxOpticalDepth, OutOpticalDepth)
66 Объявляет — const float CloudShadowFactor = saturate(exp(-OutOpticalDepth));
67 Возвращает CloudShadowFactor
```

<a id="sym-930695"></a>

## GetCloudLuminanceTransmittanceOverFog

Shaders/Private/VolumetricCloudCommon.ush, строка 76 · function

```
float4 GetCloudLuminanceTransmittanceOverFog(float4 NDC,float3 SampledWorldPos,float3 CameraWorldPos,Texture2D<float4> VolumetricCloudColor,SamplerState VolumetricCloudColorSampler,Texture2D<float4> VolumetricCloudDepth,SamplerState VolumetricCloudDepthSampler,float OneOverPreExposure,float4 CurrentVertexFog,float SoftBlendingDistanceKm,float2 UVScale,float2 UVMax)
```

AST · строки 76–117

```
83 Объявляет — float2 ScreenUv = (NDC.xy / NDC.ww) * float2(0.5f, -0.5f) + 0.5f;
84 Обновляет ScreenUv операцией *= с UVScale
85 Записывает в ScreenUv значение min(ScreenUv, UVMax)
88 Ветка препроцессора — #if FEATURE_LEVEL >= FEATURE_LEVEL_SM5
91   Объявляет — float4 FrontDepth4 = VolumetricCloudDepth.Gather(VolumetricCloudDepthSampler, ScreenUv, int2(0, 0));
92   Объявляет — const float CloudFrontDepthKm = min(min(FrontDepth4.x, FrontDepth4.y), min(FrontDepth4.z, FrontDepth4.w));
93   Ветка препроцессора — #else
94     Объявляет — const float CloudFrontDepthKm = Texture2DSample(VolumetricCloudDepth, VolumetricCloudDepthSampler, ScreenUv).r;
97 Объявляет — const float DistanceFromCameraKm = length(SampledWorldPos.xyz - CameraWorldPos) * CENTIMETER_TO_KILOMETER;
98 Объявляет — const float DepthInsideKm = DistanceFromCameraKm - CloudFrontDepthKm;
99 Объявляет — float4 FinalFog = CurrentVertexFog;
100 Если (DepthInsideKm > 0.0f)
102   Объявляет — float4 CloudFog = Texture2DSample(VolumetricCloudColor, VolumetricCloudColorSampler, ScreenUv);
103   Обновляет CloudFog.rgb операцией *= с OneOverPreExposure
105   Объявляет — const float BlendFactor = saturate(DepthInsideKm / SoftBlendingDistanceKm);
106   Объявляет — const float4 FogToApplyUnder = CurrentVertexFog;
107   Объявляет — const float4 FogToApplyOver = lerp(float4(0.0, 0.0, 0.0, 1.0), CloudFog, BlendFactor);
111   Записывает в FinalFog.rgb значение FogToApplyOver.rgb + FogToApplyUnder.rgb * FogToApplyOver.a
113   Записывает в FinalFog.a значение FogToApplyOver.a * FogToApplyUnder.a
116 Возвращает FinalFog
```

<a id="sym-930696"></a>

## GetCloudLayerParams

Shaders/Private/VolumetricCloudMaterialPixelCommon.ush, строка 23 · function

```
FCloudLayerParameters GetCloudLayerParams(in float3 CloudLayerCenterKm,in float PlanetRadiusKm,in float BottomRadiusKm,in float TopRadiusKm)
```

AST · строки 23–36

```
29 Объявляет — FCloudLayerParameters CloudLayerParams;
30 Записывает в CloudLayerParams.CloudLayerCenter значение CloudLayerCenterKm * KILOMETER_TO_CENTIMETER
31 Записывает в CloudLayerParams.PlanetRadius значение PlanetRadiusKm * KILOMETER_TO_CENTIMETER
32 Записывает в CloudLayerParams.BottomRadius значение BottomRadiusKm * KILOMETER_TO_CENTIMETER
33 Записывает в CloudLayerParams.TopRadius значение TopRadiusKm * KILOMETER_TO_CENTIMETER
34 Записывает в CloudLayerParams.ToNormAltitude значение 1.0 / (CloudLayerParams.TopRadius - CloudLayerParams.BottomRadius)
35 Возвращает CloudLayerParams
```

<a id="sym-930697"></a>

## UpdateMaterialCloudParam

Shaders/Private/VolumetricCloudMaterialPixelCommon.ush, строка 45 · function

```
void UpdateMaterialCloudParam(inout FMaterialPixelParameters MaterialParameters,float3 TranslatedWorldPosition,float3 WorldPositionDDX,float3 WorldPositionDDY,in ViewState InputView,in FCloudLayerParameters CloudLayerParams,in float ShadowSampleDistance,in float EmptySpaceSkippingSliceDepth)
```

AST · строки 45–76

```
50 Записывает в MaterialParameters.AbsoluteWorldPosition значение DFFastSubtract(TranslatedWorldPosition, InputView.PreViewTranslation)
51 Записывает в MaterialParameters.LWCData.AbsoluteWorldPosition значение LWCSubtract(TranslatedWorldPosition, MaterialParameters.LWCData.PreViewTranslation)
52 Записывает в MaterialParameters.WorldPosition_CamRelative значение TranslatedWorldPosition
56 Записывает в MaterialParameters.CameraVector значение select(IsOrthoProjection(InputView), InputView.ViewForward, normalize(InputView.TranslatedWorldCameraOrigin - TranslatedWorldPosition))
57 Записывает в MaterialParameters.WorldPosition_DDX значение WorldPositionDDX
58 Записывает в MaterialParameters.WorldPosition_DDY значение WorldPositionDDY
60 Объявляет — float3 AbsoluteWorldPositionTruncated = TranslatedWorldPosition - DFHackToFloat(InputView.PreViewTranslation);
61 Объявляет — float CloudSampleAltitude = length(AbsoluteWorldPositionTruncated - CloudLayerParams.CloudLayerCenter);
62 Записывает в MaterialParameters.CloudSampleAltitude значение CloudSampleAltitude - CloudLayerParams.PlanetRadius
63 Записывает в MaterialParameters.CloudSampleAltitudeInLayer значение CloudSampleAltitude - CloudLayerParams.BottomRadius
64 Записывает в MaterialParameters.CloudSampleNormAltitudeInLayer значение saturate(MaterialParameters.CloudSampleAltitudeInLayer * CloudLayerParams.ToNormAltitude)
66 Объявляет — const float DefaultConservativeDensity = 1.0f;
67 Записывает в MaterialParameters.VolumeSampleConservativeDensity значение DefaultConservativeDensity
68 Ветка препроцессора — #if MATERIAL_VOLUMETRIC_ADVANCED_CONSERVATIVE_DENSITY
69   Записывает в MaterialParameters.VolumeSampleConservativeDensity значение GetVolumetricAdvancedMaterialOutput6(MaterialParameters)
72 Записывает в MaterialParameters.CloudEmptySpaceSkippingSphereCenterWorldPosition значение AbsoluteWorldPositionTruncated
73 Записывает в MaterialParameters.CloudEmptySpaceSkippingSphereRadius значение 0.5f * EmptySpaceSkippingSliceDepth * 1.73f
75 Записывает в MaterialParameters.ShadowSampleDistance значение ShadowSampleDistance
```

<a id="sym-930698"></a>

## ComputeDepthFromZSlice

Shaders/Private/VolumetricFog.usf, строка 56 · function

```
float ComputeDepthFromZSlice(float ZSlice)
```

Возвращает результат ComputeDepthFromZSlice с аргументами VolumetricFog.GridZParams, ZSlice. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает ComputeDepthFromZSlice(VolumetricFog.GridZParams, ZSlice)
```

<a id="sym-930699"></a>

## ComputeZSliceFromDepth

Shaders/Private/VolumetricFog.usf, строка 61 · function

```
float ComputeZSliceFromDepth(float SliceDepth)
```

Возвращает результат ComputeZSliceFromDepth с аргументами VolumetricFog.GridZParams, SliceDepth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает ComputeZSliceFromDepth(VolumetricFog.GridZParams, SliceDepth)
```

<a id="sym-930700"></a>

## ComputeCellTranslatedWorldPosition

Shaders/Private/VolumetricFog.usf, строка 69 · function

```
float3 ComputeCellTranslatedWorldPosition(uint3 GridCoordinate,float3 CellOffset,out float SceneDepth)
```

AST · строки 69–79

```
71 Объявляет — float2 VolumeUV = (GridCoordinate.xy + CellOffset.xy) / VolumetricFog.ViewGridSize.xy;
72 Объявляет — float2 VolumeNDC = (VolumeUV * 2 - 1) * float2(1, -1);
74 Записывает в SceneDepth значение ComputeDepthFromZSlice(max(GridCoordinate.z + CellOffset.z, 0.0f))
76 Объявляет — float TileDeviceZ = ConvertToDeviceZ(SceneDepth);
77 Объявляет — float4 CenterPosition = mul(float4(VolumeNDC, TileDeviceZ, 1), UnjitteredClipToTranslatedWorld);
78 Возвращает CenterPosition.xyz / CenterPosition.w
```

<a id="sym-930701"></a>

## ComputeCellTranslatedWorldPosition

Shaders/Private/VolumetricFog.usf, строка 81 · function

```
float3 ComputeCellTranslatedWorldPosition(uint3 GridCoordinate,float3 CellOffset)
```

AST · строки 81–85

```
83 Объявляет — float Unused;
84 Возвращает ComputeCellTranslatedWorldPosition(GridCoordinate, CellOffset, Unused)
```

<a id="sym-930702"></a>

## ApplyDepthConstraintsToOffset

Shaders/Private/VolumetricFog.usf, строка 91 · function

```
void ApplyDepthConstraintsToOffset(float3 GridCoordinate,inout float3 LocalFrameJitterOffset)
```

AST · строки 91–114

```
93 Если (GridCenterOffsetFromDepthBuffer >= 0.0)
95   Объявляет — float Unused;
96   Объявляет — float4 GridSampleClip = mul(float4(ComputeCellTranslatedWorldPosition(GridCoordinate, LocalFrameJitterOffset, Unused), 1), PrimaryView.TranslatedWorldToClip);
97   Объявляет — float3 GridSampleScreen = GridSampleClip.xyz / GridSampleClip.w;
98   Объявляет — float3 GridSampleUVz = float3(GridSampleScreen.xy * View.ScreenPositionScaleBias.xy + View.ScreenPositionScaleBias.wz, GridSampleScreen.z);
99   Объявляет — float GridSampleSceneDepth = CalcSceneDepth(uint2(GridSampleUVz.xy * View.BufferSizeAndInvSize.xy));
101   Объявляет — float DepthGridCoordinateWithZOffset = ComputeZSliceFromDepth(GridSampleSceneDepth) - GridCenterOffsetFromDepthBuffer;
103   Объявляет — float3 GridCoordinateOffset = float3(GridCoordinate) + LocalFrameJitterOffset;
105   Объявляет — const float DepthToSampleGridOffset = DepthGridCoordinateWithZOffset - GridCoordinateOffset.z;
106   Если (DepthToSampleGridOffset < 0.0 // Move the sample forward only if the depth buffer grid coordinate is closer, && (-DepthToSampleGridOffset < GridCenterOffsetThresholdToAcceptDepthBufferOffset) // But only if it is less than N slice away (to not bring all the sample behind forward) )
111     Обновляет LocalFrameJitterOffset.z операцией += с DepthToSampleGridOffset
```

<a id="sym-930703"></a>

## RaleighScattering

Shaders/Private/VolumetricFog.usf, строка 116 · function

```
float3 RaleighScattering()
```

AST · строки 116–125

```
118 Объявляет — float3 Wavelengths = float3(650.0f, 510.0f, 475.0f);
119 Объявляет — float ParticleDiameter = 60;
120 Объявляет — float ParticleRefractiveIndex = 1.3f;
122 Объявляет — float3 ScaleDependentPortion = pow(ParticleDiameter, 6) / pow(Wavelengths, 4);
123 Объявляет — float RefractiveIndexPortion = (ParticleRefractiveIndex * ParticleRefractiveIndex - 1) / (ParticleRefractiveIndex * ParticleRefractiveIndex + 2);
124 Возвращает (2 * pow(PI, 5) * RefractiveIndexPortion * RefractiveIndexPortion) * ScaleDependentPortion / 3.0f
```

<a id="sym-930704"></a>

## ScatteringFunction

Shaders/Private/VolumetricFog.usf, строка 127 · function

```
float3 ScatteringFunction()
```

AST · строки 127–131

```
129 Возвращает 1
```

<a id="sym-930705"></a>

## ApplyDepthConstraintsToOffset

Shaders/Private/VolumetricFog.usf, строка 165 · prototype

```
ApplyDepthConstraintsToOffset(GridCoordinate,VoxelOffset)
```

Вхождение вызова · строки 165–165

```
165 В теле другой функции вызывается ApplyDepthConstraintsToOffset(GridCoordinate, VoxelOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930706"></a>

## ApplyDepthConstraintsToOffset

Shaders/Private/VolumetricFog.usf, строка 187 · prototype

```
ApplyDepthConstraintsToOffset(GridCoordinate,CellOffset)
```

Вхождение вызова · строки 187–187

```
187 В теле другой функции вызывается ApplyDepthConstraintsToOffset(GridCoordinate, CellOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930707"></a>

## PhaseFunction

Shaders/Private/VolumetricFog.usf, строка 304 · function

```
float PhaseFunction(float g,float CosTheta)
```

Возвращает результат HenyeyGreensteinPhase с аргументами g, CosTheta. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает HenyeyGreensteinPhase(g, CosTheta)
```

<a id="sym-930708"></a>

## ComputeRayTracedShadowFactor

Shaders/Private/VolumetricFog.usf, строка 384 · function

```
float ComputeRayTracedShadowFactor(float3 TranslatedWorldPosition,float3 LightDirection,float TMax)
```

AST · строки 384–407

```
386 Объявляет — uint RayFlags = RAY_FLAG_SKIP_CLOSEST_HIT_SHADER | RAY_FLAG_ACCEPT_FIRST_HIT_AND_END_SEARCH;
387 Объявляет — uint RaytracingMask = RAY_TRACING_MASK_SHADOW | RAY_TRACING_MASK_THIN_SHADOW;
389 Объявляет — FRayDesc Ray;
390 Записывает в Ray.Origin значение TranslatedWorldPosition
391 Записывает в Ray.Direction значение LightDirection
392 Записывает в Ray.TMin значение 0.0f
393 Записывает в Ray.TMax значение TMax
395 Объявляет — FMinimalPayload MinimalPayload = TraceVisibilityRay( TLAS, RayFlags, RaytracingMask, Ray);
401 Если (MinimalPayload.IsHit())
403   Возвращает 0.0f
406 Возвращает 1.0
```

<a id="sym-930709"></a>

## InjectShadowedLocalLightCommon

Shaders/Private/VolumetricFog.usf, строка 421 · function

```
float4 InjectShadowedLocalLightCommon(uint3 GridCoordinate)
```

AST с фрагментами · строки 421–565

```
423 Объявляет — float4 OutScattering = 0;
427 Если (all(int3(GridCoordinate) < VolumetricFog.ResourceGridSizeInt))
429   Объявляет — FDeferredLightData LightData = InitDeferredLightFromUniforms();
431   Объявляет — float VolumetricScatteringIntensity = DeferredLightUniforms.VolumetricScatteringIntensity;
433   Объявляет — float3 L = 0;
434   Объявляет — float3 ToLight = 0;
436   Объявляет — uint NumSuperSamples = 1;
438   Ветка препроцессора — #if USE_TEMPORAL_REPROJECTION
439     Вложенное определение — IF_UBERSHADER(bUseTemporalReprojection)
454   Фрагмент с неоднозначным синтаксисом — const bool bSoftFadeEnabled =
455   Ветка препроцессора — #if UBERSHADER
456     Операция — bUseLightSoftFading && #endif VolumetricFog.LightSoftFading > 0
460     Цикл — for (uint SampleIndex = 0; SampleIndex < NumSuperSamples; SampleIndex++)
462       Объявляет — float3 CellOffset = FrameJitterOffsets[SampleIndex].xyz;
465       Вызывает ApplyDepthConstraintsToOffset(GridCoordinate, CellOffset)
467       Объявляет — float SceneDepth;
468       Объявляет — float3 TranslatedWorldPosition = ComputeCellTranslatedWorldPosition(GridCoordinate, CellOffset, SceneDepth);
469       Объявляет — float3 CameraVector = GetCameraVectorFromTranslatedWorldPosition(TranslatedWorldPosition);
471       Объявляет — float CellRadius = length(TranslatedWorldPosition - ComputeCellTranslatedWorldPosition(GridCoordinate + uint3(1, 1, 1), CellOffset));
472       Объявляет — float Cell2DRadius = length(TranslatedWorldPosition - ComputeCellTranslatedWorldPosition(GridCoordinate + uint3(1, 1, 0), CellOffset));
473       Объявляет — float LightVolumetricSoftFadeDistance = VolumetricFog.LightSoftFading * Cell2DRadius;
475       Объявляет — float DistanceBias = max(CellRadius * InverseSquaredLightDistanceBiasScale, 1);
477       Объявляет — float3 LightColor = DeferredLightUniforms.Color;
478       Объявляет — float LightMask = GetLocalLightAttenuation(TranslatedWorldPosition, LightData, ToLight, L);
480       Объявляет — float Lighting;
481       Если ( LightData.bRectLight )
483         Объявляет — FRect Rect = GetRect(ToLight, LightData);
485         Объявляет — float SoftFade = 1.0f;
486         Ветка препроцессора — #if USE_LIGHT_SOFT_FADING
487           Если (bSoftFadeEnabled)
489             Записывает в SoftFade значение GetRectLightVolumetricSoftFading(LightData, Rect, LightVolumetricSoftFadeDistance, ToLight)
493         Записывает в Lighting значение SoftFade * IntegrateLight(Rect)
495         Ветка препроцессора — #if USE_RECT_LIGHT_TEXTURE
496           Если (IsRectVisible(Rect))
498             Объявляет — const FRectTexture SourceTexture = ConvertToRectTexture(LightData);
499             Объявляет — const float3 FalloffColor = SampleSourceTexture(Lighting, Rect, SourceTexture);
500             Обновляет LightColor операцией *= с FalloffColor
504       Иначе
506         Объявляет — FCapsuleLight Capsule = GetCapsule(ToLight, LightData);
507         Записывает в Capsule.DistBiasSqr значение Pow2(DistanceBias)
509         Объявляет — float SoftFade = 1.0f;
510         Ветка препроцессора — #if USE_LIGHT_SOFT_FADING
511           Если (LightData.bSpotLight && bSoftFadeEnabled)
513             Записывает в SoftFade значение GetSpotLightVolumetricSoftFading(LightData, LightVolumetricSoftFadeDistance, ToLight)
517         Записывает в Lighting значение SoftFade * IntegrateLight(Capsule, LightData.bInverseSquared)
520       Объявляет — float CombinedAttenuation = Lighting * LightMask;
521       Объявляет — float ShadowFactor = 1.0f;
523       Объявляет — bool IsPointLight = LightData.bRadialLight && !LightData.bSpotLight;
525       Ветка препроцессора — #if ENABLE_SHADOW_COMPUTATION
526         Если (CombinedAttenuation > 0)
528           Ветка препроцессора — #if USE_RAYTRACED_SHADOWS
529             Записывает в ShadowFactor значение ComputeRayTracedShadowFactor(TranslatedWorldPosition, normalize(ToLight), length(ToLight))
530             Ветка препроцессора — #else
531               Объявляет — bool bUnused = false;
532               Записывает в ShadowFactor значение ComputeVolumeShadowing(TranslatedWorldPosition, IsPointLight, LightData.bSpotLight, bUnused)
534               Ветка препроцессора — #if VIRTUAL_SHADOW_MAP
535                 Вложенное определение — IF_UBERSHADER(bVirtualShadowMap)
546       Объявляет — FLightFunctionColor LightFunctionColor = 1.0f;
547       Ветка препроцессора — #if USE_LIGHT_FUNCTION_ATLAS
548         Вложенное определение — IF_UBERSHADER(bUseLightFunctionAtlas)
554       Обновляет OutScattering.rgb операцией += с LightColor * LightFunctionColor * (PhaseFunction(PhaseG, dot(L, -CameraVector)) * CombinedAttenuation * ShadowFactor * VolumetricScatteringIntensity)
561     Обновляет OutScattering.rgb операцией *= с View.PreExposure / (float)NumSuperSamples
564 Возвращает OutScattering
```

<a id="sym-930710"></a>

## GetVoxelIndex

Shaders/Private/VolumetricFog.usf, строка 573 · function

```
int3 GetVoxelIndex(int ThreadIndex,int3 Resolution)
```

AST · строки 573–584

```
575 Объявляет — int SliceSize = Resolution.x * Resolution.y;
576 Объявляет — int SliceIndex = ThreadIndex / SliceSize;
577 Объявляет — int SliceRemainder = ThreadIndex - SliceIndex * SliceSize;
579 Возвращает int3( SliceRemainder % Resolution.x, SliceRemainder / Resolution.x, SliceIndex )
```

<a id="sym-930711"></a>

## RAY_TRACING_ENTRY_RAYGEN

Shaders/Private/VolumetricFog.usf, строка 586 · function

```
RAY_TRACING_ENTRY_RAYGEN(InjectShadowedLocalLightRGS)
```

AST · строки 586–595

```
588 Объявляет — int3 Position = GetVoxelIndex(DispatchRaysIndex().x, VolumetricFog.ResourceGridSizeInt);
589 Обновляет Position.z операцией += с FirstSlice
591 Объявляет — float4 OutScattering = InjectShadowedLocalLightCommon(Position);
593 Объявляет — float4 DestValue = OutVolumeTexture[Position];
594 Записывает в OutVolumeTexture[Position] значение DestValue + OutScattering
```

<a id="sym-930712"></a>

## RAY_TRACING_ENTRY_RAYGEN

Shaders/Private/VolumetricFog.usf, строка 599 · function

```
RAY_TRACING_ENTRY_RAYGEN(InjectShadowedDirectionalLightRGS)
```

AST · строки 599–612

```
601 Объявляет — int3 Position = GetVoxelIndex(DispatchRaysIndex().x, VolumetricFog.ResourceGridSizeInt);
603 Объявляет — const int SampleIndex = 0;
604 Объявляет — uint3 Rand32Bits = Rand4DPCG32(int4(Position.xyz, View.StateFrameIndexMod8 + 8 * SampleIndex)).xyz;
605 Объявляет — float3 Rand3D = (float3(Rand32Bits) / float(uint(0xffffffff))) * 2.0f - 1.0f;
606 Объявляет — float3 CellOffset = FrameJitterOffsets[SampleIndex].xyz + LightScatteringSampleJitterMultiplier * Rand3D;
608 Вызывает ApplyDepthConstraintsToOffset(Position, CellOffset)
610 Объявляет — const float3 TranslatedWorldPosition = ComputeCellTranslatedWorldPosition(Position, CellOffset);
611 Записывает в OutShadowVolumeTexture[Position] значение ComputeRayTracedShadowFactor(TranslatedWorldPosition, ForwardLightStruct.DirectionalLightDirection, 1.0e27)
```

<a id="sym-930713"></a>

## HemisphereConeTraceAgainstGlobalDistanceFieldClipmap

Shaders/Private/VolumetricFog.usf, строка 651 · function

```
float HemisphereConeTraceAgainstGlobalDistanceFieldClipmap(uniform uint ClipmapIndex,float3 TranslatedWorldShadingPosition,float3 ConeDirection,float TanConeHalfAngle)
```

AST с фрагментами · строки 651–685

```
657 Объявляет — float MinStepSize = GlobalVolumeTranslatedCenterAndExtent[ClipmapIndex].w * 2 / 100.0f;
658 Объявляет — float InvAOGlobalMaxOcclusionDistance = 1.0f / AOGlobalMaxOcclusionDistance;
660 Объявляет — float MinVisibility = 1;
661 Объявляет — float WorldStepOffset = 2;
663 Объявляет — LOOP for (uint StepIndex = 0;
664 Операция — StepIndex < NUM_CONE_STEPS && WorldStepOffset < AOGlobalMaxOcclusionDistance
664 Фрагмент с неоднозначным синтаксисом — StepIndex++)
666 Объявляет — float3 TranslatedWorldSamplePosition = TranslatedWorldShadingPosition + ConeDirection * WorldStepOffset;
667 Объявляет — float DistanceToOccluder = SampleGlobalDistanceField(TranslatedWorldSamplePosition, AOGlobalMaxOcclusionDistance, ClipmapIndex);
668 Объявляет — float SphereRadius = WorldStepOffset * TanConeHalfAngle;
669 Объявляет — float InvSphereRadius = rcpFast(SphereRadius);
672 Объявляет — float Visibility = saturate(DistanceToOccluder * InvSphereRadius);
674 Объявляет — float OccluderDistanceFraction = (WorldStepOffset + DistanceToOccluder) * InvAOGlobalMaxOcclusionDistance;
677 Записывает в Visibility значение max(Visibility, saturate(OccluderDistanceFraction * OccluderDistanceFraction * .6f))
679 Записывает в MinVisibility значение min(MinVisibility, Visibility)
681 Обновляет WorldStepOffset операцией += с max(DistanceToOccluder, MinStepSize)
684 Возвращает MinVisibility
```

<a id="sym-930714"></a>

## HemisphereConeTraceAgainstGlobalDistanceField

Shaders/Private/VolumetricFog.usf, строка 687 · function

```
float HemisphereConeTraceAgainstGlobalDistanceField(float3 TranslatedWorldShadingPosition,float3 ConeDirection,float TanConeHalfAngle)
```

AST · строки 687–707

```
689 Объявляет — int MinClipmapIndex = -1;
690 Цикл — for (uint ClipmapIndex = 0; ClipmapIndex < NumGlobalSDFClipmaps; ++ClipmapIndex)
692   Объявляет — float DistanceFromClipmap = ComputeDistanceFromBoxToPointInside(GlobalVolumeTranslatedCenterAndExtent[ClipmapIndex].xyz, GlobalVolumeTranslatedCenterAndExtent[ClipmapIndex].www, TranslatedWorldShadingPosition);
693   Если (DistanceFromClipmap > AOGlobalMaxOcclusionDistance)
695     Записывает в MinClipmapIndex значение ClipmapIndex
696     Выходит из ближайшего цикла или switch — break;
700 Объявляет — float MinVisibility = 1.0f;
701 Если (MinClipmapIndex >= 0)
703   Записывает в MinVisibility значение HemisphereConeTraceAgainstGlobalDistanceFieldClipmap(MinClipmapIndex, TranslatedWorldShadingPosition, ConeDirection, TanConeHalfAngle)
706 Возвращает MinVisibility
```

<a id="sym-930715"></a>

## ComputeSkyVisibility

Shaders/Private/VolumetricFog.usf, строка 713 · function

```
float ComputeSkyVisibility(float3 TranslatedWorldPosition,float3 BrickTextureUVs)
```

AST · строки 713–735

```
715 Объявляет — float Visibility = 1;
717 Ветка препроцессора — #if DISTANCE_FIELD_SKY_OCCLUSION
718   Вложенное определение — IF_UBERSHADER(bDistanceFieldSkyOcclusion)
726 Ветка препроцессора — #if ALLOW_STATIC_LIGHTING
727   Если (SkyLightUseStaticShadowing > 0)
729     Объявляет — float3 SkyBentNormal = GetVolumetricLightmapSkyBentNormal(BrickTextureUVs);
730     Записывает в Visibility значение length(SkyBentNormal)
734 Возвращает Visibility
```

<a id="sym-930716"></a>

## GetDirectionalLightFunction

Shaders/Private/VolumetricFog.usf, строка 743 · function

```
FLightFunctionColor GetDirectionalLightFunction(float3 TranslatedWorldPosition)
```

AST · строки 743–760

```
745 Ветка препроцессора — #if USE_LIGHT_FUNCTION_ATLAS // Used when injecting lights from the light grid
746   Вложенное определение — IF_UBERSHADER(bUseLightFunctionAtlas)
755 Объявляет — float4 HomogeneousShadowPosition = mul(float4(TranslatedWorldPosition, 1), DirectionalLightFunctionTranslatedWorldToShadow);
756 Объявляет — float2 LightFunctionUV = HomogeneousShadowPosition.xy * .5f + .5f;
757 Записывает в LightFunctionUV.y значение 1 - LightFunctionUV.y
759 Возвращает Texture2DSampleLevel(DirectionalLightLightFunctionTexture, DirectionalLightLightFunctionSampler, LightFunctionUV, 0).x
```

<a id="sym-930717"></a>

## FixupHistoryUV

Shaders/Private/VolumetricFog.usf, строка 777 · function

```
float2 FixupHistoryUV(float2 UV,float2 Size,float PrevCellNDCPositionZ,out bool bHasValidHistory)
```

AST · строки 777–842

```
779 Объявляет — float2 FullResUV = UV * Size;
781 Объявляет — uint2 ScreenCoord = floor(FullResUV - 0.5f);
782 Объявляет — float2 BilinearWeights = frac(FullResUV - 0.5f);
783 Объявляет — float2 GatherUV = (ScreenCoord + 1.0f) / Size;
785 Объявляет — float2 FullResOffset = FullResUV - ScreenCoord;
788 Объявляет — const float2 PrevConservativeDepthGatherUV = min(GatherUV / PrimaryView.VolumetricFogViewGridUVToPrevViewRectUV.xy, PrimaryView.VolumetricFogPrevUVMax.xy);
789 Объявляет — const float4 PrevSceneDepths = PrevConservativeDepthTexture.Gather(LightScatteringHistorySampler, PrevConservativeDepthGatherUV);
790 Объявляет — const bool4 ValidSamples = PrevSceneDepths < PrevCellNDCPositionZ;
792 Записывает в bHasValidHistory значение true
794 Если (all(ValidSamples))
796   Возвращает UV
803 Если (all(ValidSamples.wz))
805   Возвращает (ScreenCoord + float2(FullResOffset.x, 0.5f)) / Size
807 Если (all(ValidSamples.xy))
809   Возвращает (ScreenCoord + float2(FullResOffset.x, 1.5f)) / Size
811 Если (all(ValidSamples.wx))
813   Возвращает (ScreenCoord + float2(0.5f, FullResOffset.y)) / Size
815 Если (all(ValidSamples.zy))
817   Возвращает (ScreenCoord + float2(1.5f, FullResOffset.y)) / Size
820 Если (ValidSamples.x)
822   Возвращает (ScreenCoord + float2(0.5f, 1.5f)) / Size
825 Если (ValidSamples.y)
827   Возвращает (ScreenCoord + float2(1.5f, 1.5f)) / Size
830 Если (ValidSamples.w)
832   Возвращает (ScreenCoord + float2(0.5f, 0.5f)) / Size
835 Если (ValidSamples.z)
837   Возвращает (ScreenCoord + float2(1.5f, 0.5f)) / Size
840 Записывает в bHasValidHistory значение false
841 Возвращает UV
```

<a id="sym-930718"></a>

## IF_UBERSHADER

Shaders/Private/VolumetricFog.usf, строка 882 · function

```
IF_UBERSHADER(bUseTemporalReprojection)
```

AST · строки 882–890

```
886 Объявляет — float4 PrevCellNDCPosition = mul(float4(CellTranslatedWorldPosition, 1), UnjitteredPrevTranslatedWorldToClip);
887 Обновляет PrevCellNDCPosition.xyz операцией /= с PrevCellNDCPosition.w
889 Записывает в HistoryUV.xy значение FixupHistoryUV(HistoryUV.xy, View.VolumetricFogPrevResourceGridSize.xy, PrevCellNDCPosition.z, bHasValidHistory)
```

<a id="sym-930719"></a>

## IF_UBERSHADER

Shaders/Private/VolumetricFog.usf, строка 896 · function

```
IF_UBERSHADER(bUseTemporalReprojection)
```

AST с фрагментами · строки 896–914

```
899 Объявляет — FLATTEN if (any(HistoryUV < 0) || any(HistoryUV >= float3(View.VolumetricFogPrevUVMaxForTemporalBlend, 1.0f)) || !bHasValidHistory)
902 Записывает в HistoryAlpha значение 0
907 Записывает в NumSuperSamples значение 1
908 Ветка препроцессора — #if USE_SUPER_SAMPLING
909   Вложенное определение — IF_UBERSHADER (bUseSuperSampling)
```

<a id="sym-930720"></a>

## ApplyDepthConstraintsToOffset

Shaders/Private/VolumetricFog.usf, строка 924 · prototype

```
ApplyDepthConstraintsToOffset(GridCoordinate,CellOffset)
```

Вхождение вызова · строки 924–924

```
924 В теле другой функции вызывается ApplyDepthConstraintsToOffset(GridCoordinate, CellOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930721"></a>

## IF_UBERSHADER

Shaders/Private/VolumetricFog.usf, строка 955 · function

```
IF_UBERSHADER(bVirtualShadowMap)
```

AST · строки 955–959

```
957 Объявляет — FVirtualShadowMapSampleResult VirtualShadowMapSample = SampleVirtualShadowMapTranslatedWorld(ForwardLightStruct.DirectionalLightVSM, TranslatedWorldPosition);
958 Обновляет ShadowFactor операцией *= с VirtualShadowMapSample.ShadowFactor
```

<a id="sym-930722"></a>

## IF_UBERSHADER

Shaders/Private/VolumetricFog.usf, строка 963 · function

```
IF_UBERSHADER(bUseRaytracedShadowsVolume)
```

AST · строки 963–966

```
965 Обновляет ShadowFactor операцией *= с RaytracedShadowsVolume[GridCoordinate]
```

<a id="sym-930723"></a>

## IF_UBERSHADER

Shaders/Private/VolumetricFog.usf, строка 1004 · function

```
IF_UBERSHADER(bLumenGI)
```

AST · строки 1004–1010

```
1007 Объявляет — FTwoBandSHVectorRGB TranslucencyGISH = GetTranslucencyGIVolumeLighting(DFPromote(WorldPosition), PrimaryView.WorldToClip, false);
1009 Обновляет LightScattering операцией += с max(DotSH(TranslucencyGISH, RotatedHGZonalHarmonic), 0)
```

<a id="sym-930724"></a>

## IF_UBERSHADER

Shaders/Private/VolumetricFog.usf, строка 1066 · function

```
IF_UBERSHADER(bUseMegaLights)
```

AST · строки 1066–1070

```
1069 Обновляет NumLights операцией -= с CulledLightsGridHeader.NumMegaLights
```

<a id="sym-930725"></a>

## IF_UBERSHADER

Shaders/Private/VolumetricFog.usf, строка 1079 · function

```
IF_UBERSHADER(bUseMegaLights)
```

AST · строки 1079–1082

```
1081 Вызывает checkSlow(!UnpackIsHandledByMegaLights(LocalLight))
```

<a id="sym-930726"></a>

## IF_UBERSHADER

Shaders/Private/VolumetricFog.usf, строка 1132 · function

```
IF_UBERSHADER(bUseLightFunctionAtlas)
```

AST · строки 1132–1136

```
1135 Записывает в LightFunctionColor значение GetLocalLightFunctionCommon(TranslatedWorldPosition, LightData.LightFunctionAtlasLightIndex)
```

<a id="sym-930727"></a>

## IF_UBERSHADER

Shaders/Private/VolumetricFog.usf, строка 1154 · function

```
IF_UBERSHADER(bUseMegaLights)
```

AST · строки 1154–1158

```
1157 Обновляет LightScattering операцией += с MegaLightsVolume[GridCoordinate] * View.OneOverPreExposure
```

<a id="sym-930728"></a>

## IF_UBERSHADER

Shaders/Private/VolumetricFog.usf, строка 1172 · function

```
IF_UBERSHADER(bUseTemporalReprojection)
```

AST с фрагментами · строки 1172–1181

```
1174 Объявляет — BRANCH if (HistoryAlpha > 0)
1177 Объявляет — float4 PreExposedHistoryScatteringAndExtinction = Texture3DSampleLevel(LightScatteringHistory, LightScatteringHistorySampler, min(HistoryUV, float3(View.VolumetricFogPrevUVMax, 1.0f)), 0);
1178 Обновляет PreExposedHistoryScatteringAndExtinction.rgb операцией *= с LightScatteringHistoryPreExposureAndInv.y * View.PreExposure
1179 Записывает в PreExposedScatteringAndExtinction значение lerp(PreExposedScatteringAndExtinction, PreExposedHistoryScatteringAndExtinction, HistoryAlpha)
```

<a id="sym-930729"></a>

## SampleExtinctionCoefficients

Shaders/Private/VolumetricFogVoxelization.usf, строка 29 · function

```
float SampleExtinctionCoefficients(in FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 29–41

```
31 Объявляет — float Extinction = 0.0f;
32 Ветка препроцессора — #if TEMPLATE_USES_SUBSTRATE
33   Объявляет — FSubstrateBSDF BSDF = PixelMaterialInputs.FrontMaterial.InlinedBSDF;
34   Записывает в Extinction значение VOLUMETRICFOGCLOUD_EXTINCTION(BSDF).r
35   Ветка препроцессора — #else
36     Ветка препроцессора — #if !MATERIAL_SHADINGMODEL_UNLIT
37       Записывает в Extinction значение GetMaterialSubsurfaceDataRaw(PixelMaterialInputs).r
40 Возвращает clamp(Extinction, 0.0f, 65000.0f)
```

<a id="sym-930730"></a>

## SampleEmissive

Shaders/Private/VolumetricFogVoxelization.usf, строка 43 · function

```
float3 SampleEmissive(in FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 43–53

```
45 Объявляет — float3 EmissiveColor = 0.0f;
46 Ветка препроцессора — #if TEMPLATE_USES_SUBSTRATE
47   Объявляет — FSubstrateBSDF BSDF = PixelMaterialInputs.FrontMaterial.InlinedBSDF;
48   Записывает в EmissiveColor значение BSDF_GETEMISSIVE(BSDF)
49   Ветка препроцессора — #else
50     Записывает в EmissiveColor значение GetMaterialEmissiveRaw(PixelMaterialInputs)
52 Возвращает clamp(EmissiveColor, 0.0f, 65000.0f)
```

<a id="sym-930731"></a>

## SampleAlbedo

Shaders/Private/VolumetricFogVoxelization.usf, строка 55 · function

```
float3 SampleAlbedo(in FPixelMaterialInputs PixelMaterialInputs,in ViewState InputView)
```

AST · строки 55–67

```
57 Объявляет — float3 Albedo = 0.0f;
58 Ветка препроцессора — #if TEMPLATE_USES_SUBSTRATE
59   Объявляет — FSubstrateBSDF BSDF = PixelMaterialInputs.FrontMaterial.InlinedBSDF;
60   Записывает в Albedo значение VOLUMETRICFOGCLOUD_ALBEDO(BSDF)
61   Ветка препроцессора — #else
62     Ветка препроцессора — #if !MATERIAL_SHADINGMODEL_UNLIT
63       Записывает в Albedo значение GetMaterialBaseColor(PixelMaterialInputs)
66 Возвращает saturate(Albedo)* InputView.DiffuseOverrideParameter.w + InputView.DiffuseOverrideParameter.xyz
```

<a id="sym-930732"></a>

## ComputeZSliceFromDepth

Shaders/Private/VolumetricFogVoxelization.usf, строка 82 · function

```
int ComputeZSliceFromDepth(float SceneDepth)
```

AST · строки 82–85

```
84 Возвращает (int)(log2(SceneDepth * VolumetricFog.GridZParams.x + VolumetricFog.GridZParams.y) * VolumetricFog.GridZParams.z)
```

<a id="sym-930733"></a>

## ComputeDepthFromZSlice

Shaders/Private/VolumetricFogVoxelization.usf, строка 87 · function

```
float ComputeDepthFromZSlice(float ZSlice)
```

AST · строки 87–91

```
89 Объявляет — float SliceDepth = (exp2(ZSlice / VolumetricFog.GridZParams.z) - VolumetricFog.GridZParams.y) / VolumetricFog.GridZParams.x;
90 Возвращает SliceDepth
```

<a id="sym-930734"></a>

## Voxelize

Shaders/Private/VolumetricFogVoxelization.usf, строка 102 · function

```
void Voxelize(FVoxelizeVolumePrimitiveVSToGS Inputs[1],out FVoxelizeVolumePrimitiveGSToPS Output)
```

Границы Ctags с фрагментами · строки 102–218

```
109 Ветка препроцессора — #if !USING_VERTEX_SHADER_LAYER
110   Записывает в ResolvedView значение ResolveView()
113 Объявляет — int GridSizeZ = VolumetricFog.ViewGridSize.z;
114 Объявляет — float4 PrimitiveVolumeBounds = VertexFactoryGetTranslatedPrimitiveVolumeBounds(Inputs[0].FactoryInterpolants);
115 Объявляет — float3 ViewSpacePrimitiveVolumeOrigin = mul(float4(PrimitiveVolumeBounds.xyz, 1), ResolvedView.TranslatedWorldToView).xyz;
117 Объявляет — uint PrimitiveId = VertexFactoryGetPrimitiveId(Inputs[0].FactoryInterpolants);
118 Объявляет — float3 LocalObjectBoundsMin = GetPrimitiveData(PrimitiveId).LocalObjectBoundsMin;
119 Объявляет — float3 LocalObjectBoundsMax = GetPrimitiveData(PrimitiveId).LocalObjectBoundsMax;
120 Объявляет — FDFMatrix LocalToWorld = GetPrimitiveData(PrimitiveId).LocalToWorld;
122 Объявляет — float QuadDepth = ViewSpacePrimitiveVolumeOrigin.z;
124 Объявляет — int FurthestSliceIndexUnclamped = ComputeZSliceFromDepth(QuadDepth + PrimitiveVolumeBounds.w);
125 Объявляет — int ClosestSliceIndexUnclamped = ComputeZSliceFromDepth(QuadDepth - PrimitiveVolumeBounds.w);
128 Объявляет — int ClosestSliceIndex = max(ClosestSliceIndexUnclamped, 0) + MAX_SLICES_PER_VOXELIZATION_PASS * VoxelizationPassIndex;
130 Объявляет — int FurthestSliceIndex = min(min(FurthestSliceIndexUnclamped, GridSizeZ - 1), ClosestSliceIndex + MAX_SLICES_PER_VOXELIZATION_PASS - 1);
132 Если (ClosestSliceIndexUnclamped < GridSizeZ && ClosestSliceIndex <= FurthestSliceIndexUnclamped && FurthestSliceIndexUnclamped >= 0)
136   Ветка препроцессора — #if VOXELIZE_SHAPE_MODE == PRIMITIVE_SPHERE_MODE
138     Объявляет — float InvPrimitiveVolumeRadius = 1.0f / PrimitiveVolumeBounds.w;
139     Объявляет — float2 PrimitiveCenterToVertex[NUM_INPUT_VERTICES];
142     Объявляет — UNROLL for (uint VertexIndex = 0;
143     Операция — VertexIndex < NUM_INPUT_VERTICES
143     Фрагмент с неоднозначным синтаксисом — VertexIndex++)
145     Записывает в PrimitiveCenterToVertex[VertexIndex] значение (Inputs[VertexIndex].VertexQuadCoordinate - ViewSpacePrimitiveVolumeOrigin.xy) * InvPrimitiveVolumeRadius
149     Ветка препроцессора — #elif VOXELIZE_SHAPE_MODE == OBJECT_BOX_MODE
150       Объявляет — float2 ViewSpaceBoundingBoxMin = 10000000;
151       Объявляет — float2 ViewSpaceBoundingBoxMax = -10000000;
153       Цикл — for (int BoxVertex = 0; BoxVertex < 8; BoxVertex++)
155         Объявляет — float3 BoxVertexMask = float3((BoxVertex >> 0) & 1, (BoxVertex >> 1) & 1, (BoxVertex >> 2) & 1);
156         Объявляет — float3 BoxVertexLocalPosition = LocalObjectBoundsMin + (LocalObjectBoundsMax - LocalObjectBoundsMin) * BoxVertexMask;
157         Объявляет — float3 BoxVertexPosition = DFTransformLocalToTranslatedWorld(BoxVertexLocalPosition, LocalToWorld, ResolvedView.PreViewTranslation).xyz;
158         Объявляет — float3 ViewSpaceBoxVertex = mul(float4(BoxVertexPosition, 1), ResolvedView.TranslatedWorldToView).xyz;
159         Записывает в ViewSpaceBoundingBoxMin значение min(ViewSpaceBoundingBoxMin, ViewSpaceBoxVertex.xy)
160         Записывает в ViewSpaceBoundingBoxMax значение max(ViewSpaceBoundingBoxMax, ViewSpaceBoxVertex.xy)
165   Цикл — for (int SliceIndex = ClosestSliceIndex; SliceIndex <= FurthestSliceIndex; SliceIndex++)
167     Объявляет — float SliceDepth = ComputeDepthFromZSlice(SliceIndex + VoxelizeVolumePass.FrameJitterOffset0.z);
168     Объявляет — float SliceDepthOffset = abs(SliceDepth - ViewSpacePrimitiveVolumeOrigin.z);
170     Объявляет — BRANCH if (PrimitiveVolumeBounds.w == 0 || SliceDepthOffset <= PrimitiveVolumeBounds.w)
173     Объявляет — float SliceRadius = sqrt(max(PrimitiveVolumeBounds.w * PrimitiveVolumeBounds.w - SliceDepthOffset * SliceDepthOffset, 0.0f));
175     Объявляет — float2 ViewSpaceVertices[NUM_INPUT_VERTICES];
178     Объявляет — UNROLL for (uint VertexIndex = 0;
179     Операция — VertexIndex < NUM_INPUT_VERTICES
179     Фрагмент с неоднозначным синтаксисом — VertexIndex++)
181     Ветка препроцессора — #if VOXELIZE_SHAPE_MODE == PRIMITIVE_SPHERE_MODE
183       Записывает в ViewSpaceVertices[VertexIndex] значение ViewSpacePrimitiveVolumeOrigin.xy + PrimitiveCenterToVertex[VertexIndex] * SliceRadius
184       Ветка препроцессора — #elif VOXELIZE_SHAPE_MODE == OBJECT_BOX_MODE
187         Объявляет — float2 CornerMask = Inputs[VertexIndex].VertexQuadCoordinate;
188         Записывает в ViewSpaceVertices[VertexIndex] значение ViewSpaceBoundingBoxMin + (ViewSpaceBoundingBoxMax - ViewSpaceBoundingBoxMin) * CornerMask
194     Объявляет — UNROLL for (uint VertexIndex = 0;
195     Операция — VertexIndex < NUM_INPUT_VERTICES
195     Фрагмент с неоднозначным синтаксисом — VertexIndex++)
197     Ветка препроцессора — #if !USING_VERTEX_SHADER_LAYER
198       Объявляет — FVoxelizeVolumePrimitiveGSToPS Output;
200     Записывает в Output.SliceIndex значение SliceIndex
202     Объявляет — float3 ViewSpaceVertexPosition = float3(ViewSpaceVertices[VertexIndex], SliceDepth);
203     Записывает в Output.OutPosition значение mul(float4(ViewSpaceVertexPosition, 1), VoxelizeVolumePass.ViewToVolumeClip)
204     Записывает в Output.FactoryInterpolants значение Inputs[VertexIndex].FactoryInterpolants
206     Ветка препроцессора — #if !USING_VERTEX_SHADER_LAYER
207       Вызывает OutStream.Append(Output)
212     Ветка препроцессора — #if !USING_VERTEX_SHADER_LAYER
213       Вызывает OutStream.RestartStrip()
```

<a id="sym-930735"></a>

## VoxelizeVS

Shaders/Private/VolumetricFogVoxelization.usf, строка 220 · function

```
void VoxelizeVS(FVertexFactoryInput Input,out FVoxelizeVolumePrimitiveGSToPS Output)
```

AST · строки 220–259

```
229 Записывает в ResolvedView значение ResolveView()
231 Объявляет — FVertexFactoryIntermediates VFIntermediates = GetVertexFactoryIntermediates(Input);
232 Объявляет — float4 TranslatedWorldPosition = VertexFactoryGetWorldPosition(Input, VFIntermediates);
233 Объявляет — float3x3 TangentToLocal = VertexFactoryGetTangentToLocal(Input, VFIntermediates);
236 Объявляет — FMaterialVertexParameters VertexParameters = GetMaterialVertexParameters(Input, VFIntermediates, TranslatedWorldPosition.xyz, TangentToLocal);
237 Записывает в Output.FactoryInterpolants значение VertexFactoryGetInterpolantsVSToPS(Input, VFIntermediates, VertexParameters)
239 Объявляет — float3 ViewSpacePosition = mul(TranslatedWorldPosition, ResolvedView.TranslatedWorldToView).xyz;
241 Ветка препроцессора — #if USING_VERTEX_SHADER_LAYER
242   Объявляет — FVoxelizeVolumePrimitiveVSToGS Inputs[1];
243   Записывает в Inputs[0].FactoryInterpolants значение Output.FactoryInterpolants
245   Ветка препроцессора — #if VOXELIZE_SHAPE_MODE == PRIMITIVE_SPHERE_MODE
246     Записывает в Inputs[0].VertexQuadCoordinate значение ViewSpacePosition.xy
247     Ветка препроцессора — #elif VOXELIZE_SHAPE_MODE == OBJECT_BOX_MODE
248       Записывает в Inputs[0].VertexQuadCoordinate значение float2(Input.VertexId & 1, (Input.VertexId >> 1) & 1)
251   Вызывает Voxelize(Inputs, Output)
252   Ветка препроцессора — #else
253     Ветка препроцессора — #if VOXELIZE_SHAPE_MODE == PRIMITIVE_SPHERE_MODE
254       Записывает в Output.VertexQuadCoordinate значение ViewSpacePosition.xy
255       Ветка препроцессора — #elif VOXELIZE_SHAPE_MODE == OBJECT_BOX_MODE
256         Записывает в Output.VertexQuadCoordinate значение float2(Input.VertexId & 1, (Input.VertexId >> 1) & 1)
```

<a id="sym-930736"></a>

## ComputeVolumeShapeMasking

Shaders/Private/VolumetricFogVoxelization.usf, строка 261 · function

```
float ComputeVolumeShapeMasking(float3 TranslatedWorldPosition,uint PrimitiveId,FVertexFactoryInterpolantsVSToPS FactoryInterpolants)
```

AST с фрагментами · строки 261–293

```
263 Объявляет — float ValidRegionMask = 1;
265 Ветка препроцессора — #if VOXELIZE_SHAPE_MODE == PRIMITIVE_SPHERE_MODE
267   Объявляет — float4 PrimitiveVolumeBounds = VertexFactoryGetTranslatedPrimitiveVolumeBounds(FactoryInterpolants);
268   Объявляет — float3 ConnectingVector = PrimitiveVolumeBounds.xyz - TranslatedWorldPosition;
270   Объявляет — FLATTEN if (dot(ConnectingVector, ConnectingVector) > PrimitiveVolumeBounds.w * PrimitiveVolumeBounds.w)
273   Записывает в ValidRegionMask значение 0
276   Ветка препроцессора — #elif VOXELIZE_SHAPE_MODE == OBJECT_BOX_MODE
278     Объявляет — float3 LocalObjectBoundsMin = GetPrimitiveData(PrimitiveId).LocalObjectBoundsMin;
279     Объявляет — float3 LocalObjectBoundsMax = GetPrimitiveData(PrimitiveId).LocalObjectBoundsMax;
281     Объявляет — float4x4 TranslatedWorldToLocal = DFFastToTranslatedWorld(GetPrimitiveData(PrimitiveId).WorldToLocal, ResolvedView.PreViewTranslation);
282     Объявляет — float3 LocalPosition = mul(float4(TranslatedWorldPosition, 1), TranslatedWorldToLocal).xyz;
284     Вложенное определение — FLATTEN
292 Возвращает ValidRegionMask
```

<a id="sym-930737"></a>

## CalcMaterialParameters

Shaders/Private/VolumetricFogVoxelization.usf, строка 322 · prototype

```
CalcMaterialParameters(MaterialParameters,PixelMaterialInputs,AdjustedSvPosition,true)
```

Вхождение вызова · строки 322–322

```
322 В теле другой функции вызывается CalcMaterialParameters(MaterialParameters, PixelMaterialInputs, AdjustedSvPosition, true). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930738"></a>

## ComputeVolumetricLightmapBrickTextureUVs

Shaders/Private/VolumetricLightmapShared.ush, строка 25 · function

```
float3 ComputeVolumetricLightmapBrickTextureUVs(float3 WorldPosition)
```

AST · строки 25–34

```
28 Объявляет — float3 IndirectionVolumeUVs = clamp(WorldPosition * View.VolumetricLightmapWorldToUVScale + View.VolumetricLightmapWorldToUVAdd, 0.0f, .99f);
29 Объявляет — float3 IndirectionTextureTexelCoordinate = IndirectionVolumeUVs * View.VolumetricLightmapIndirectionTextureSize;
30 Объявляет — float4 BrickOffsetAndSize = View.VolumetricLightmapIndirectionTexture.Load(int4(IndirectionTextureTexelCoordinate, 0));
32 Объявляет — float PaddedBrickSize = View.VolumetricLightmapBrickSize + 1;
33 Возвращает (BrickOffsetAndSize.xyz * PaddedBrickSize + frac(IndirectionTextureTexelCoordinate / BrickOffsetAndSize.w) * View.VolumetricLightmapBrickSize + .5f) * View.VolumetricLightmapBrickTexelSize
```

<a id="sym-930739"></a>

## GetVolumetricLightmapAmbient

Shaders/Private/VolumetricLightmapShared.ush, строка 36 · function

```
float3 GetVolumetricLightmapAmbient(float3 BrickTextureUVs)
```

AST · строки 36–39

```
38 Возвращает Texture3DSampleLevel(View.VolumetricLightmapBrickAmbientVector, PIVSharedAmbientSampler, BrickTextureUVs, 0).xyz
```

<a id="sym-930740"></a>

## GetVolumetricLightmapSH1

Shaders/Private/VolumetricLightmapShared.ush, строка 41 · function

```
FOneBandSHVectorRGB GetVolumetricLightmapSH1(float3 BrickTextureUVs)
```

AST · строки 41–51

```
43 Объявляет — float3 AmbientVector = GetVolumetricLightmapAmbient(BrickTextureUVs);
45 Объявляет — FOneBandSHVectorRGB IrradianceSH;
46 Записывает в IrradianceSH.R.V значение AmbientVector.x
47 Записывает в IrradianceSH.G.V значение AmbientVector.y
48 Записывает в IrradianceSH.B.V значение AmbientVector.z
50 Возвращает IrradianceSH
```

<a id="sym-930741"></a>

## GetVolumetricLightmapSHCoefficients0

Shaders/Private/VolumetricLightmapShared.ush, строка 53 · function

```
void GetVolumetricLightmapSHCoefficients0(float3 BrickTextureUVs,out float3 AmbientVector,out float4 SHCoefficients0Red,out float4 SHCoefficients0Green,out float4 SHCoefficients0Blue)
```

AST · строки 53–70

```
55 Записывает в AmbientVector значение GetVolumetricLightmapAmbient(BrickTextureUVs)
56 Записывает в SHCoefficients0Red значение Texture3DSampleLevel(View.VolumetricLightmapBrickSHCoefficients0, PIVSharedSampler0, BrickTextureUVs, 0) * 2 - 1
57 Записывает в SHCoefficients0Green значение Texture3DSampleLevel(View.VolumetricLightmapBrickSHCoefficients2, PIVSharedSampler2, BrickTextureUVs, 0) * 2 - 1
58 Записывает в SHCoefficients0Blue значение Texture3DSampleLevel(View.VolumetricLightmapBrickSHCoefficients4, PIVSharedSampler4, BrickTextureUVs, 0) * 2 - 1
61 Объявляет — float4 SHDenormalizationScales0 = float4( 0.488603f / 0.282095f, 0.488603f / 0.282095f, 0.488603f / 0.282095f, 1.092548f / 0.282095f);
67 Записывает в SHCoefficients0Red значение SHCoefficients0Red * AmbientVector.x * SHDenormalizationScales0
68 Записывает в SHCoefficients0Green значение SHCoefficients0Green * AmbientVector.y * SHDenormalizationScales0
69 Записывает в SHCoefficients0Blue значение SHCoefficients0Blue * AmbientVector.z * SHDenormalizationScales0
```

<a id="sym-930742"></a>

## GetVolumetricLightmapSH2

Shaders/Private/VolumetricLightmapShared.ush, строка 72 · function

```
FTwoBandSHVectorRGB GetVolumetricLightmapSH2(float3 BrickTextureUVs)
```

AST · строки 72–87

```
74 Объявляет — float3 AmbientVector;
75 Объявляет — float4 SHCoefficients0Red;
76 Объявляет — float4 SHCoefficients0Green;
77 Объявляет — float4 SHCoefficients0Blue;
78 Вызывает GetVolumetricLightmapSHCoefficients0(BrickTextureUVs, AmbientVector, SHCoefficients0Red, SHCoefficients0Green, SHCoefficients0Blue)
80 Объявляет — FTwoBandSHVectorRGB IrradianceSH;
82 Записывает в IrradianceSH.R.V значение float4(AmbientVector.x, SHCoefficients0Red.xyz)
83 Записывает в IrradianceSH.G.V значение float4(AmbientVector.y, SHCoefficients0Green.xyz)
84 Записывает в IrradianceSH.B.V значение float4(AmbientVector.z, SHCoefficients0Blue.xyz)
86 Возвращает IrradianceSH
```

<a id="sym-930743"></a>

## GetVolumetricLightmapSH3

Shaders/Private/VolumetricLightmapShared.ush, строка 89 · function

```
FThreeBandSHVectorRGB GetVolumetricLightmapSH3(float3 BrickTextureUVs)
```

AST · строки 89–126

```
91 Объявляет — float3 AmbientVector;
92 Объявляет — float4 SHCoefficients0Red;
93 Объявляет — float4 SHCoefficients0Green;
94 Объявляет — float4 SHCoefficients0Blue;
95 Вызывает GetVolumetricLightmapSHCoefficients0(BrickTextureUVs, AmbientVector, SHCoefficients0Red, SHCoefficients0Green, SHCoefficients0Blue)
97 Объявляет — float4 SHCoefficients1Red = Texture3DSampleLevel(View.VolumetricLightmapBrickSHCoefficients1, PIVSharedSampler1, BrickTextureUVs, 0) * 2 - 1;
98 Объявляет — float4 SHCoefficients1Green = Texture3DSampleLevel(View.VolumetricLightmapBrickSHCoefficients3, PIVSharedSampler3, BrickTextureUVs, 0) * 2 - 1;
99 Объявляет — float4 SHCoefficients1Blue = Texture3DSampleLevel(View.VolumetricLightmapBrickSHCoefficients5, PIVSharedSampler5, BrickTextureUVs, 0) * 2 - 1;
101 Объявляет — float4 SHDenormalizationScales1 = float4( 1.092548f / 0.282095f, 4.0f * 0.315392f / 0.282095f, 1.092548f / 0.282095f, 2.0f * 0.546274f / 0.282095f);
107 Записывает в SHCoefficients1Red значение SHCoefficients1Red * AmbientVector.x * SHDenormalizationScales1
108 Записывает в SHCoefficients1Green значение SHCoefficients1Green * AmbientVector.y * SHDenormalizationScales1
109 Записывает в SHCoefficients1Blue значение SHCoefficients1Blue * AmbientVector.z * SHDenormalizationScales1
111 Объявляет — FThreeBandSHVectorRGB IrradianceSH;
113 Записывает в IrradianceSH.R.V0 значение float4(AmbientVector.x, SHCoefficients0Red.xyz)
114 Записывает в IrradianceSH.R.V1 значение float4(SHCoefficients0Red.w, SHCoefficients1Red.xyz)
115 Записывает в IrradianceSH.R.V2 значение SHCoefficients1Red.w
117 Записывает в IrradianceSH.G.V0 значение float4(AmbientVector.y, SHCoefficients0Green.xyz)
118 Записывает в IrradianceSH.G.V1 значение float4(SHCoefficients0Green.w, SHCoefficients1Green.xyz)
119 Записывает в IrradianceSH.G.V2 значение SHCoefficients1Green.w
121 Записывает в IrradianceSH.B.V0 значение float4(AmbientVector.z, SHCoefficients0Blue.xyz)
122 Записывает в IrradianceSH.B.V1 значение float4(SHCoefficients0Blue.w, SHCoefficients1Blue.xyz)
123 Записывает в IrradianceSH.B.V2 значение SHCoefficients1Blue.w
125 Возвращает IrradianceSH
```

<a id="sym-930744"></a>

## GetVolumetricLightmapSkyBentNormal

Shaders/Private/VolumetricLightmapShared.ush, строка 128 · function

```
float3 GetVolumetricLightmapSkyBentNormal(float3 BrickTextureUVs)
```

AST · строки 128–132

```
130 Объявляет — float3 SkyBentNormal = Texture3DSampleLevel(View.SkyBentNormalBrickTexture, VLSkyBentNormalSharedSampler, BrickTextureUVs, 0).xyz * 2 - 1;
131 Возвращает SkyBentNormal
```

<a id="sym-930745"></a>

## GetVolumetricLightmapDirectionalLightShadowing

Shaders/Private/VolumetricLightmapShared.ush, строка 134 · function

```
float GetVolumetricLightmapDirectionalLightShadowing(float3 BrickTextureUVs)
```

AST · строки 134–137

```
136 Возвращает Texture3DSampleLevel(View.DirectionalLightShadowingBrickTexture, VLDirectionalLightShadowingSampler, BrickTextureUVs, 0).x
```

<a id="sym-930746"></a>

## ComputeBrickLayoutPosition

Shaders/Private/VolumetricLightmapStreaming.usf, строка 9 · function

```
uint3 ComputeBrickLayoutPosition(int BrickLayoutAllocation,uint3 BrickLayoutDimensions)
```

AST · строки 9–17

```
11 Объявляет — uint3 BrickPosition = uint3( (BrickLayoutAllocation % BrickLayoutDimensions.x), (BrickLayoutAllocation / BrickLayoutDimensions.x) % BrickLayoutDimensions.y, (BrickLayoutAllocation / BrickLayoutDimensions.x) / BrickLayoutDimensions.y);
16 Возвращает BrickPosition
```

<a id="sym-930747"></a>

## ApplyFogToCloudSampleFromVPosAndDepth

Shaders/Private/VolumetricRenderTarget.usf, строка 31 · function

```
float4 ApplyFogToCloudSampleFromVPosAndDepth(float2 FullResViewSVPos,float2 BufferSVPos,float DepthKilometer,float4 CloudRGBT,float2 View_ViewRectMin)
```

AST · строки 31–85

```
33 Ветка препроцессора — #if APPLY_FOG_LATE
35   Объявляет — const float CloudCoverage = saturate(1.0 - CloudRGBT.a);
36   Если (CloudCoverage <= 0.0f)
38     Возвращает CloudRGBT
41   Объявляет — float4 HeightFogInscatteringAndTransmittance = float4(0, 0, 0, 1);
42   Объявляет — const float DistanceToPoint = DepthKilometer * KILOMETER_TO_CENTIMETER;
44   Объявляет — const float3 FogSampleWorldPositionRelativeToCameraCm = normalize(GetScreenWorldDir(float4(BufferSVPos, 0.5f, 1.0f))) * DistanceToPoint;
46   Ветка препроцессора — #if PERMUTATION_APPLY_FOG
48     Записывает в HeightFogInscatteringAndTransmittance значение CalculateHeightFog(FogSampleWorldPositionRelativeToCameraCm)
52   Ветка препроцессора — #if PERMUTATION_APPLY_LOCAL_FOG_VOLUME
53     Объявляет — uint2 TilePos = (FullResViewSVPos - View_ViewRectMin) / LFVTilePixelSize.xx;
55     Объявляет — float4 LFVContribution = GetLFVContribution(PrimaryView, TilePos, FogSampleWorldPositionRelativeToCameraCm);
56     Если (LFVRenderInVolumetricFog > 0)
58       Записывает в HeightFogInscatteringAndTransmittance значение float4(LFVContribution.rgb + HeightFogInscatteringAndTransmittance.rgb * LFVContribution.a, LFVContribution.a * HeightFogInscatteringAndTransmittance.a)
62   Ветка препроцессора — #if PERMUTATION_APPLY_FOG
63     Если (FogStruct.ApplyVolumetricFog > 0)
65       Объявляет — float4 ClipPos = mul(float4(FogSampleWorldPositionRelativeToCameraCm, 1.0f), PrimaryView.TranslatedWorldToClip);
66       Объявляет — float3 VolumeUV = ComputeVolumeUVFromNDC(ClipPos);
67       Объявляет — const uint EyeIndex = 0;
68       Записывает в HeightFogInscatteringAndTransmittance значение CombineVolumetricFog(HeightFogInscatteringAndTransmittance, VolumeUV, EyeIndex, DistanceToPoint)
72   Ветка препроцессора — #if PERMUTATION_APPLY_LOCAL_FOG_VOLUME
73     Если (LFVRenderInVolumetricFog == 0)
75       Записывает в HeightFogInscatteringAndTransmittance значение float4(LFVContribution.rgb + HeightFogInscatteringAndTransmittance.rgb * LFVContribution.a, LFVContribution.a * HeightFogInscatteringAndTransmittance.a)
79   Обновляет HeightFogInscatteringAndTransmittance.rgb операцией *= с PrimaryView.PreExposure
81   Записывает в CloudRGBT.rgb значение CloudRGBT.rgb * HeightFogInscatteringAndTransmittance.a + CloudCoverage * HeightFogInscatteringAndTransmittance.rgb
84 Возвращает CloudRGBT
```

<a id="sym-930748"></a>

## GetDepthDataFromVector

Shaders/Private/VolumetricRenderTarget.usf, строка 113 · function

```
FDepthData GetDepthDataFromVector(float4 DepthVector)
```

AST · строки 113–120

```
115 Объявляет — FDepthData DepthData;
116 Записывает в DepthData.CloudFrontDepthFromViewKm значение DepthVector.x
117 Записывает в DepthData.SceneDepthFromViewKm значение DepthVector.y
118 Записывает в DepthData.MinMaxViewDepthKm значение DepthVector.zw
119 Возвращает DepthData
```

<a id="sym-930749"></a>

## SafeLoadTracingVolumetricTexture

Shaders/Private/VolumetricRenderTarget.usf, строка 122 · function

```
float4 SafeLoadTracingVolumetricTexture(uint2 Coord)
```

AST · строки 122–125

```
124 Возвращает TracingVolumetricTexture.Load(uint3(clamp(Coord, TracingVolumetricTextureValidCoordRect.xy, TracingVolumetricTextureValidCoordRect.zw), 0))
```

<a id="sym-930750"></a>

## SafeSampleTracingVolumetricTexture

Shaders/Private/VolumetricRenderTarget.usf, строка 126 · function

```
float4 SafeSampleTracingVolumetricTexture(float2 UV)
```

AST · строки 126–130

```
128 Обновляет UV операцией *= с TracingVolumetricTextureUVScale.xy
129 Возвращает TracingVolumetricTexture.SampleLevel(LinearTextureSampler, clamp(UV, TracingVolumetricTextureValidUvRect.xy, TracingVolumetricTextureValidUvRect.zw), 0)
```

<a id="sym-930751"></a>

## SafeLoadSecondaryTracingVolumetricTexture

Shaders/Private/VolumetricRenderTarget.usf, строка 131 · function

```
float4 SafeLoadSecondaryTracingVolumetricTexture(uint2 Coord)
```

AST · строки 131–134

```
133 Возвращает SecondaryTracingVolumetricTexture.Load(uint3(clamp(Coord, TracingVolumetricTextureValidCoordRect.xy, TracingVolumetricTextureValidCoordRect.zw), 0))
```

<a id="sym-930752"></a>

## SafeSampleSecondaryTracingVolumetricTexture

Shaders/Private/VolumetricRenderTarget.usf, строка 135 · function

```
float4 SafeSampleSecondaryTracingVolumetricTexture(float2 UV)
```

AST · строки 135–139

```
137 Обновляет UV операцией *= с TracingVolumetricTextureUVScale.xy
138 Возвращает SecondaryTracingVolumetricTexture.SampleLevel(LinearTextureSampler, clamp(UV, TracingVolumetricTextureValidUvRect.xy, TracingVolumetricTextureValidUvRect.zw), 0)
```

<a id="sym-930753"></a>

## SafeLoadTracingVolumetricDepthTexture

Shaders/Private/VolumetricRenderTarget.usf, строка 140 · function

```
FDepthData SafeLoadTracingVolumetricDepthTexture(uint2 Coord)
```

AST · строки 140–143

```
142 Возвращает GetDepthDataFromVector(TracingVolumetricDepthTexture.Load(uint3(clamp(Coord, TracingVolumetricTextureValidCoordRect.xy, TracingVolumetricTextureValidCoordRect.zw), 0)))
```

<a id="sym-930754"></a>

## SafeSampleTracingVolumetricDepthTexture

Shaders/Private/VolumetricRenderTarget.usf, строка 144 · function

```
FDepthData SafeSampleTracingVolumetricDepthTexture(float2 UV)
```

AST · строки 144–148

```
146 Обновляет UV операцией *= с TracingVolumetricTextureUVScale.xy
147 Возвращает GetDepthDataFromVector(TracingVolumetricDepthTexture.SampleLevel(LinearTextureSampler, clamp(UV, TracingVolumetricTextureValidUvRect.xy, TracingVolumetricTextureValidUvRect.zw), 0))
```

<a id="sym-930755"></a>

## SafeLoadPreviousFrameVolumetricTexture

Shaders/Private/VolumetricRenderTarget.usf, строка 162 · function

```
float4 SafeLoadPreviousFrameVolumetricTexture(uint2 Coord)
```

AST · строки 162–166

```
164 Объявляет — float4 Result = PreviousFrameVolumetricTexture.Load(uint3(clamp(Coord, PreviousFrameVolumetricTextureValidCoordRect.xy, PreviousFrameVolumetricTextureValidCoordRect.zw), 0));
165 Возвращает float4(Result.rgb * HistoryPreExposureCorrection, Result.a)
```

<a id="sym-930756"></a>

## SafeSamplePreviousFrameVolumetricTexture

Shaders/Private/VolumetricRenderTarget.usf, строка 167 · function

```
float4 SafeSamplePreviousFrameVolumetricTexture(float2 UV)
```

AST · строки 167–172

```
169 Обновляет UV операцией *= с PreviousFrameVolumetricTextureUVScale.xy
170 Объявляет — float4 Result = PreviousFrameVolumetricTexture.SampleLevel(LinearTextureSampler, clamp(UV, PreviousFrameVolumetricTextureValidUvRect.xy, PreviousFrameVolumetricTextureValidUvRect.zw), 0);
171 Возвращает float4(Result.rgb * HistoryPreExposureCorrection, Result.a)
```

<a id="sym-930757"></a>

## SafeLoadPreviousFrameVolumetricSecondaryTexture

Shaders/Private/VolumetricRenderTarget.usf, строка 174 · function

```
float4 SafeLoadPreviousFrameVolumetricSecondaryTexture(uint2 Coord)
```

AST · строки 174–178

```
176 Объявляет — float4 Result = PreviousFrameVolumetricSecondaryTexture.Load(uint3(clamp(Coord, PreviousFrameVolumetricTextureValidCoordRect.xy, PreviousFrameVolumetricTextureValidCoordRect.zw), 0));
177 Возвращает float4(Result.rgb * HistoryPreExposureCorrection, Result.a)
```

<a id="sym-930758"></a>

## SafeSamplePreviousFrameVolumetricSecondaryTexture

Shaders/Private/VolumetricRenderTarget.usf, строка 179 · function

```
float4 SafeSamplePreviousFrameVolumetricSecondaryTexture(float2 UV)
```

AST · строки 179–184

```
181 Обновляет UV операцией *= с PreviousFrameVolumetricTextureUVScale.xy
182 Объявляет — float4 Result = PreviousFrameVolumetricSecondaryTexture.SampleLevel(LinearTextureSampler, clamp(UV, PreviousFrameVolumetricTextureValidUvRect.xy, PreviousFrameVolumetricTextureValidUvRect.zw), 0);
183 Возвращает float4(Result.rgb * HistoryPreExposureCorrection, Result.a)
```

<a id="sym-930759"></a>

## SafeLoadPreviousFrameVolumetricDepthTexture

Shaders/Private/VolumetricRenderTarget.usf, строка 186 · function

```
FDepthData SafeLoadPreviousFrameVolumetricDepthTexture(uint2 Coord)
```

AST · строки 186–189

```
188 Возвращает GetDepthDataFromVector(PreviousFrameVolumetricDepthTexture.Load(uint3(clamp(Coord, PreviousFrameVolumetricTextureValidCoordRect.xy, PreviousFrameVolumetricTextureValidCoordRect.zw), 0)))
```

<a id="sym-930760"></a>

## SafeSamplePreviousFrameVolumetricDepthTexture

Shaders/Private/VolumetricRenderTarget.usf, строка 190 · function

```
FDepthData SafeSamplePreviousFrameVolumetricDepthTexture(float2 UV)
```

AST · строки 190–194

```
192 Обновляет UV операцией *= с PreviousFrameVolumetricTextureUVScale.xy
193 Возвращает GetDepthDataFromVector(PreviousFrameVolumetricDepthTexture.SampleLevel(LinearTextureSampler, clamp(UV, PreviousFrameVolumetricTextureValidUvRect.xy, PreviousFrameVolumetricTextureValidUvRect.zw), 0))
```

<a id="sym-930761"></a>

## RGB2CLIP

Shaders/Private/VolumetricRenderTarget.usf, строка 207 · function

```
float3 RGB2CLIP(float3 RGB)
```

AST · строки 207–214

```
209 Ветка препроцессора — #if USE_YCOCG
210   Возвращает RGBToYCoCg(RGB)
211   Ветка препроцессора — #else
212     Возвращает RGB
```

<a id="sym-930762"></a>

## CLIP2RGB

Shaders/Private/VolumetricRenderTarget.usf, строка 216 · function

```
float3 CLIP2RGB(float3 CLIP)
```

AST · строки 216–223

```
218 Ветка препроцессора — #if USE_YCOCG
219   Возвращает YCoCgToRGB(CLIP)
220   Ветка препроцессора — #else
221     Возвращает CLIP
```

<a id="sym-930763"></a>

## BOX_NORM_LUMA

Shaders/Private/VolumetricRenderTarget.usf, строка 225 · function

```
float BOX_NORM_LUMA(float3 Clip,float3 Min,float3 Max)
```

AST · строки 225–235

```
227 Ветка препроцессора — #if USE_YCOCG
228   Возвращает saturate((Clip.x - Min.x) / max(0.00001f, Max.x - Min.x))
229   Ветка препроцессора — #else
230     Объявляет — float ClipLuma = Luminance(Clip);
231     Объявляет — float MinLuma = Luminance(Min);
232     Объявляет — float MaxLuma = Luminance(Max);
233     Возвращает saturate((ClipLuma.x - MinLuma.x) / max(0.00001f, MaxLuma.x - MinLuma.x))
```

<a id="sym-930764"></a>

## FixupDepthDataSafe

Shaders/Private/VolumetricRenderTarget.usf, строка 237 · function

```
void FixupDepthDataSafe(inout FDepthData DepthData)
```

AST · строки 237–247

```
242 Объявляет — const float MaxDepthKm = 60000.0f;
243 Записывает в DepthData.CloudFrontDepthFromViewKm значение DepthData.CloudFrontDepthFromViewKm > MaxDepthKm ? MaxHalfFloat : DepthData.CloudFrontDepthFromViewKm
244 Записывает в DepthData.SceneDepthFromViewKm значение DepthData.SceneDepthFromViewKm > MaxDepthKm ? MaxHalfFloat : DepthData.SceneDepthFromViewKm
245 Записывает в DepthData.MinMaxViewDepthKm.x значение DepthData.MinMaxViewDepthKm.x > MaxDepthKm ? MaxHalfFloat : DepthData.MinMaxViewDepthKm.x
246 Записывает в DepthData.MinMaxViewDepthKm.y значение DepthData.MinMaxViewDepthKm.y > MaxDepthKm ? MaxHalfFloat : DepthData.MinMaxViewDepthKm.y
```

<a id="sym-930765"></a>

## FixupDepthDataSafe

Shaders/Private/VolumetricRenderTarget.usf, строка 395 · prototype

```
FixupDepthDataSafe(NewDepthData)
```

Вхождение вызова · строки 395–395

```
395 В теле другой функции вызывается FixupDepthDataSafe(NewDepthData). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930766"></a>

## FixupDepthDataSafe

Shaders/Private/VolumetricRenderTarget.usf, строка 396 · prototype

```
FixupDepthDataSafe(HistoryDepthData)
```

Вхождение вызова · строки 396–396

```
396 В теле другой функции вызывается FixupDepthDataSafe(HistoryDepthData). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-930767"></a>

## WrapCoordsForInstancedViews

Shaders/Private/VolumetricRenderTarget.usf, строка 701 · function

```
uint2 WrapCoordsForInstancedViews(uint2 Coord,uint4 ValidRect)
```

AST · строки 701–707

```
703 Возвращает uint2( (Coord.x > ValidRect.z) ? (Coord.x - ValidRect.z) : Coord.x, Coord.y )
```

<a id="sym-930768"></a>

## WrapUVsForInstancedViews

Shaders/Private/VolumetricRenderTarget.usf, строка 708 · function

```
float2 WrapUVsForInstancedViews(float2 UV,float4 ValidRect)
```

AST · строки 708–714

```
710 Возвращает float2( (UV.x > ValidRect.z) ? (UV.x - ValidRect.z) : UV.x, UV.y )
```

<a id="sym-930769"></a>

## WrapCoordsForInstancedViews

Shaders/Private/VolumetricRenderTarget.usf, строка 716 · function

```
uint2 WrapCoordsForInstancedViews(uint2 Coord,uint4 ValidRect)
```

AST · строки 716–719

```
718 Возвращает Coord
```

<a id="sym-930770"></a>

## WrapUVsForInstancedViews

Shaders/Private/VolumetricRenderTarget.usf, строка 720 · function

```
float2 WrapUVsForInstancedViews(float2 UV,float4 ValidRect)
```

AST · строки 720–723

```
722 Возвращает UV
```

<a id="sym-930771"></a>

## SafeLoadVolumetricTexture

Shaders/Private/VolumetricRenderTarget.usf, строка 726 · function

```
float4 SafeLoadVolumetricTexture(uint2 Coord)
```

AST · строки 726–730

```
728 Объявляет — const uint2 WrappedCoords = WrapCoordsForInstancedViews(Coord, VolumetricTextureValidCoordRect);
729 Возвращает VolumetricTexture.Load(uint3(clamp(WrappedCoords, VolumetricTextureValidCoordRect.xy, VolumetricTextureValidCoordRect.zw), 0))
```

<a id="sym-930772"></a>

## SafeSampleVolumetricTexture

Shaders/Private/VolumetricRenderTarget.usf, строка 731 · function

```
float4 SafeSampleVolumetricTexture(float2 UV)
```

AST · строки 731–735

```
733 Объявляет — const float2 WrappedUV = WrapUVsForInstancedViews(UV, VolumetricTextureValidUvRect);
734 Возвращает VolumetricTexture.SampleLevel(LinearTextureSampler, clamp(WrappedUV, VolumetricTextureValidUvRect.xy, VolumetricTextureValidUvRect.zw), 0)
```

<a id="sym-930773"></a>

## SafeLoadVolumetricSecondaryTexture

Shaders/Private/VolumetricRenderTarget.usf, строка 736 · function

```
float4 SafeLoadVolumetricSecondaryTexture(uint2 Coord)
```

AST · строки 736–740

```
738 Объявляет — const uint2 WrappedCoords = WrapCoordsForInstancedViews(Coord, VolumetricTextureValidCoordRect);
739 Возвращает VolumetricSecondaryTexture.Load(uint3(clamp(WrappedCoords, VolumetricTextureValidCoordRect.xy, VolumetricTextureValidCoordRect.zw), 0))
```

<a id="sym-930774"></a>

## SafeSampleVolumetricSecondaryTexture

Shaders/Private/VolumetricRenderTarget.usf, строка 741 · function

```
float4 SafeSampleVolumetricSecondaryTexture(float2 UV)
```

AST · строки 741–745

```
743 Объявляет — const float2 WrappedUV = WrapUVsForInstancedViews(UV, VolumetricTextureValidUvRect);
744 Возвращает VolumetricSecondaryTexture.SampleLevel(LinearTextureSampler, clamp(WrappedUV, VolumetricTextureValidUvRect.xy, VolumetricTextureValidUvRect.zw), 0)
```

<a id="sym-930775"></a>

## SafeLoadVolumetricDepthTexture

Shaders/Private/VolumetricRenderTarget.usf, строка 746 · function

```
float4 SafeLoadVolumetricDepthTexture(uint2 Coord)
```

AST · строки 746–750

```
748 Объявляет — const uint2 WrappedCoords = WrapCoordsForInstancedViews(Coord, VolumetricTextureValidCoordRect);
749 Возвращает VolumetricDepthTexture.Load(uint3(clamp(WrappedCoords, VolumetricTextureValidCoordRect.xy, VolumetricTextureValidCoordRect.zw), 0))
```

<a id="sym-930776"></a>

## SafeSampleVolumetricDepthTexture

Shaders/Private/VolumetricRenderTarget.usf, строка 751 · function

```
float4 SafeSampleVolumetricDepthTexture(float2 UV)
```

AST · строки 751–755

```
753 Объявляет — const float2 WrappedUV = WrapUVsForInstancedViews(UV, VolumetricTextureValidUvRect);
754 Возвращает VolumetricDepthTexture.SampleLevel(LinearTextureSampler, clamp(WrappedUV, VolumetricTextureValidUvRect.xy, VolumetricTextureValidUvRect.zw), 0)
```

<a id="sym-930777"></a>

## ApplyFogToCloudFromUVsAndDepth

Shaders/Private/VolumetricRenderTarget.usf, строка 762 · function

```
float4 ApplyFogToCloudFromUVsAndDepth(float2 UV,float DepthKilometer,float4 CloudRGBT)
```

AST · строки 762–770

```
764 Ветка препроцессора — #if APPLY_FOG_LATE
765   Объявляет — float2 SVPos = (UV / (FullResolutionToVolumetricBufferResolutionScale.x *View.BufferSizeAndInvSize.xy * VolumetricTextureSizeAndInvSize.zw)) * View.BufferSizeAndInvSize.xy + View.ViewRectMin.xy;
766   Записывает в CloudRGBT значение ApplyFogToCloudSampleFromVPosAndDepth(SVPos, SVPos, DepthKilometer, CloudRGBT, View.ViewRectMin.xy)
769 Возвращает CloudRGBT
```

<a id="sym-930778"></a>

## ApplyFogToCloudFromUVs

Shaders/Private/VolumetricRenderTarget.usf, строка 772 · function

```
float4 ApplyFogToCloudFromUVs(float2 UV,float4 CloudRGBT)
```

AST · строки 772–781

```
774 Ветка препроцессора — #if APPLY_FOG_LATE
775   Объявляет — float2 SVPos = (UV / (FullResolutionToVolumetricBufferResolutionScale.x * View.BufferSizeAndInvSize.xy * VolumetricTextureSizeAndInvSize.zw)) * View.BufferSizeAndInvSize.xy + View.ViewRectMin.xy;
776   Объявляет — float VolumeFrontDepthKilometer = SafeSampleVolumetricDepthTexture(UV).x;
777   Записывает в CloudRGBT значение ApplyFogToCloudSampleFromVPosAndDepth(SVPos, SVPos, VolumeFrontDepthKilometer, CloudRGBT, View.ViewRectMin.xy)
780 Возвращает CloudRGBT
```

<a id="sym-930779"></a>

## MakeWaterInfo

Shaders/Private/WaterInfoTextureBlur.usf, строка 21 · function

```
FWaterInfo MakeWaterInfo(float4 InSampleData)
```

AST · строки 21–28

```
23 Объявляет — FWaterInfo Result;
24 Записывает в Result.Velocity значение InSampleData.rg
25 Записывает в Result.NormalizedWaterZ значение InSampleData.b
26 Записывает в Result.NormalizedGroundZ значение InSampleData.a
27 Возвращает Result
```

<a id="sym-930780"></a>

## VelocityBlur

Shaders/Private/WaterInfoTextureBlur.usf, строка 30 · function

```
float2 VelocityBlur(float Radius,uint2 TextureCoordinates)
```

AST · строки 30–63

```
32 Объявляет — float2 Accum = 0;
34 Объявляет — float Neighbors = 0;
36 Объявляет — int2 CurrentTextureCoordinates = int2(TextureCoordinates);
38 Цикл — for (int X = -Radius; X <= Radius; X++)
40   Цикл — for (int Y = -Radius; Y <= Radius; Y++)
42     Записывает в CurrentTextureCoordinates значение TextureCoordinates + int2(X, Y)
44     Объявляет — const FWaterInfo WaterInfo = MakeWaterInfo(WaterInfoTexture.Load(int3(CurrentTextureCoordinates, 0)));
46     Объявляет — const float WaterZ = WaterInfo.NormalizedWaterZ * (WaterZMax - WaterZMin) + WaterZMin;
47     Объявляет — const float GroundZ = WaterInfo.NormalizedGroundZ * (WaterZMax - GroundZMin) + GroundZMin;
49     Если (WaterZ > GroundZ)
51       Обновляет Accum.xy операцией += с WaterInfo.Velocity
52       Обновляет Neighbors операцией += с 1
57 Если (Neighbors > 0)
59   Обновляет Accum.xy операцией /= с Neighbors
62 Возвращает float2(Accum)
```

<a id="sym-930781"></a>

## NormalizeHeight

Shaders/Private/WaterInfoTextureMerge.usf, строка 20 · function

```
float NormalizeHeight(float Height,float Min,float Max)
```

AST · строки 20–30

```
22 Объявляет — float NormalizedHeight = 1.f;
25 Если (Min != Max)
27   Записывает в NormalizedHeight значение saturate((Height - Min) / (Max - Min))
29 Возвращает NormalizedHeight
```

<a id="sym-930782"></a>

## CountBits

Shaders/Private/WaveOpUtil.ush, строка 5 · function

```
uint CountBits(uint2 Bits)
```

AST · строки 5–8

```
7 Возвращает countbits( Bits.x ) + countbits( Bits.y )
```

<a id="sym-930783"></a>

## WaveReadLaneAt

Shaders/Private/WaveOpUtil.ush, строка 155 · function

```
bool WaveReadLaneAt(bool In,uint SrcIndex)
```

AST · строки 155–158

```
157 Возвращает (bool)WaveReadLaneAt((uint)In, SrcIndex)
```

<a id="sym-930784"></a>

## WaveReadLaneAtMatrix

Shaders/Private/WaveOpUtil.ush, строка 163 · function

```
float4x4 WaveReadLaneAtMatrix(float4x4 In,uint SrcIndex)
```

AST · строки 163–171

```
165 Объявляет — float4x4 Result;
166 Записывает в Result[0] значение WaveReadLaneAt(In[0], SrcIndex)
167 Записывает в Result[1] значение WaveReadLaneAt(In[1], SrcIndex)
168 Записывает в Result[2] значение WaveReadLaneAt(In[2], SrcIndex)
169 Записывает в Result[3] значение WaveReadLaneAt(In[3], SrcIndex)
170 Возвращает Result
```

<a id="sym-930785"></a>

## WaveReadLaneAtMatrix

Shaders/Private/WaveOpUtil.ush, строка 172 · function

```
float3x3 WaveReadLaneAtMatrix(float3x3 In,uint SrcIndex)
```

AST · строки 172–179

```
174 Объявляет — float3x3 Result;
175 Записывает в Result[0] значение WaveReadLaneAt(In[0], SrcIndex)
176 Записывает в Result[1] значение WaveReadLaneAt(In[1], SrcIndex)
177 Записывает в Result[2] значение WaveReadLaneAt(In[2], SrcIndex)
178 Возвращает Result
```

<a id="sym-930786"></a>

## CalcSampleWeight

Shaders/Private/WideCustomResolveShaders.usf, строка 29 · function

```
float CalcSampleWeight(float w,float3 Sample)
```

AST · строки 29–34

```
32 Объявляет — float lum = Luminance(Sample)/w;
33 Возвращает rcp(1.0/w + lum)
```

<a id="sym-930787"></a>

## resolve_bspline

Shaders/Private/WideCustomResolve_Wide.ush, строка 9 · function

```
float3 resolve_bspline(uint2 pos)
```

AST · строки 9–22

```
11 Объявляет — float3 sampleSum = 0;
12 Объявляет — float weightSum = 0;
14 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, -1), 0, 0.06620158811400294, sampleSum, weightSum)
15 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, 0), 0, 0.06620158811400294, sampleSum, weightSum)
16 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 0, 0.4371763346585447, sampleSum, weightSum)
17 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 1, 0.4371763346585447, sampleSum, weightSum)
18 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 0), 1, 0.06620158811400294, sampleSum, weightSum)
19 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 1), 1, 0.06620158811400294, sampleSum, weightSum)
21 Возвращает sampleSum / weightSum
```

<a id="sym-930788"></a>

## resolve_bspline

Shaders/Private/WideCustomResolve_Wide.ush, строка 29 · function

```
float3 resolve_bspline(uint2 pos)
```

AST · строки 29–48

```
31 Объявляет — float3 sampleSum = 0;
32 Объявляет — float weightSum = 0;
34 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, -1), 2, 0.01807097080096091, sampleSum, weightSum)
35 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, -1), 3, 0.1569595180916695, sampleSum, weightSum)
36 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, 0), 1, 0.1569595180916695, sampleSum, weightSum)
37 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, 0), 3, 0.01807097080096091, sampleSum, weightSum)
38 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 0, 0.3931577730734018, sampleSum, weightSum)
39 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 1, 0.3931577730734018, sampleSum, weightSum)
40 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 2, 0.3931577730734018, sampleSum, weightSum)
41 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 3, 0.3931577730734018, sampleSum, weightSum)
42 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 0), 0, 0.01807097080096091, sampleSum, weightSum)
43 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 0), 2, 0.1569595180916695, sampleSum, weightSum)
44 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 1), 0, 0.1569595180916695, sampleSum, weightSum)
45 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 1), 1, 0.01807097080096091, sampleSum, weightSum)
47 Возвращает sampleSum / weightSum
```

<a id="sym-930789"></a>

## resolve_bspline

Shaders/Private/WideCustomResolve_Wide.ush, строка 55 · function

```
float3 resolve_bspline(uint2 pos)
```

AST · строки 55–88

```
57 Объявляет — float3 sampleSum = 0;
58 Объявляет — float weightSum = 0;
60 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, -1), 6, 0.0122478272965412, sampleSum, weightSum)
61 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, -1), 1, 0.0562309016241237, sampleSum, weightSum)
62 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, -1), 2, 0.0122478272965412, sampleSum, weightSum)
63 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, -1), 4, 0.0827033532569509, sampleSum, weightSum)
64 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, -1), 6, 0.193574150789398, sampleSum, weightSum)
65 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, -1), 4, 0.0146240789396611, sampleSum, weightSum)
66 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, 0), 0, 0.0173363420873069, sampleSum, weightSum)
67 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, 0), 2, 0.119672122546407, sampleSum, weightSum)
68 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, 0), 6, 0.0239134834315064, sampleSum, weightSum)
69 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, 0), 7, 0.105944474363577, sampleSum, weightSum)
70 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 0, 0.582478054967508, sampleSum, weightSum)
71 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 1, 0.582478054967508, sampleSum, weightSum)
72 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 2, 0.472953920343373, sampleSum, weightSum)
73 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 3, 0.425792848879037, sampleSum, weightSum)
74 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 4, 0.343443361963303, sampleSum, weightSum)
75 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 5, 0.343443361963303, sampleSum, weightSum)
76 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 6, 0.30752408673672, sampleSum, weightSum)
77 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 7, 0.171741918560638, sampleSum, weightSum)
78 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 0), 1, 0.0173363420873069, sampleSum, weightSum)
79 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 0), 3, 0.0373044569342233, sampleSum, weightSum)
80 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 0), 4, 0.0827033532569509, sampleSum, weightSum)
81 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 0), 5, 0.217937457330301, sampleSum, weightSum)
82 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, 1), 7, 0.0640950254051003, sampleSum, weightSum)
83 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 1), 0, 0.0562309016241237, sampleSum, weightSum)
84 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 1), 3, 0.105944474363577, sampleSum, weightSum)
85 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 1), 7, 0.105944474363577, sampleSum, weightSum)
87 Возвращает sampleSum / weightSum
```

<a id="sym-930790"></a>

## resolve_bspline

Shaders/Private/WideCustomResolve_Wider.ush, строка 9 · function

```
float3 resolve_bspline(uint2 pos)
```

AST · строки 9–24

```
11 Объявляет — float3 sampleSum = 0;
12 Объявляет — float weightSum = 0;
14 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, -1), 0, 0.018987121808722307, sampleSum, weightSum)
15 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, -1), 0, 0.10998345731349495, sampleSum, weightSum)
16 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, 0), 0, 0.10998345731349495, sampleSum, weightSum)
17 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 0, 0.4759876197631086, sampleSum, weightSum)
18 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 1, 0.4759876197631086, sampleSum, weightSum)
19 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 0), 1, 0.10998345731349495, sampleSum, weightSum)
20 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 1), 1, 0.10998345731349495, sampleSum, weightSum)
21 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 1), 1, 0.018987121808722307, sampleSum, weightSum)
23 Возвращает sampleSum / weightSum
```

<a id="sym-930791"></a>

## resolve_bspline

Shaders/Private/WideCustomResolve_Wider.ush, строка 31 · function

```
float3 resolve_bspline(uint2 pos)
```

AST · строки 31–54

```
33 Объявляет — float3 sampleSum = 0;
34 Объявляет — float weightSum = 0;
36 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, -1), 3, 0.0166356195196379, sampleSum, weightSum)
37 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, -1), 2, 0.0436989650346848, sampleSum, weightSum)
38 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, -1), 3, 0.215040696804616, sampleSum, weightSum)
39 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, -1), 2, 0.0166356195196379, sampleSum, weightSum)
40 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, 0), 1, 0.215040696804616, sampleSum, weightSum)
41 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, 0), 3, 0.0436989650346848, sampleSum, weightSum)
42 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 0, 0.437822986710637, sampleSum, weightSum)
43 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 1, 0.437822986710637, sampleSum, weightSum)
44 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 2, 0.437822986710637, sampleSum, weightSum)
45 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 3, 0.437822986710637, sampleSum, weightSum)
46 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 0), 0, 0.0436989650346848, sampleSum, weightSum)
47 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 0), 2, 0.215040696804616, sampleSum, weightSum)
48 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, 1), 1, 0.0166356195196379, sampleSum, weightSum)
49 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 1), 0, 0.215040696804616, sampleSum, weightSum)
50 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 1), 1, 0.0436989650346848, sampleSum, weightSum)
51 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 1), 0, 0.0166356195196379, sampleSum, weightSum)
53 Возвращает sampleSum / weightSum
```

<a id="sym-930792"></a>

## resolve_bspline

Shaders/Private/WideCustomResolve_Wider.ush, строка 61 · function

```
float3 resolve_bspline(uint2 pos)
```

AST · строки 61–100

```
63 Объявляет — float3 sampleSum = 0;
64 Объявляет — float weightSum = 0;
66 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, -1), 6, 0.0339294188383364, sampleSum, weightSum)
67 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, -1), 1, 0.0973294466838886, sampleSum, weightSum)
68 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, -1), 2, 0.0339294188383364, sampleSum, weightSum)
69 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, -1), 4, 0.13027142609476, sampleSum, weightSum)
70 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, -1), 6, 0.253056491713026, sampleSum, weightSum)
71 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, -1), 4, 0.0380240356450206, sampleSum, weightSum)
72 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, 0), 0, 0.0425117895952702, sampleSum, weightSum)
73 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, 0), 1, 0.0160844207125355, sampleSum, weightSum)
74 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, 0), 2, 0.173664193976552, sampleSum, weightSum)
75 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, 0), 6, 0.0528021977829688, sampleSum, weightSum)
76 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, 0), 7, 0.157821054227075, sampleSum, weightSum)
77 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 0, 0.598201512794612, sampleSum, weightSum)
78 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 1, 0.598201512794612, sampleSum, weightSum)
79 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 2, 0.506578216352278, sampleSum, weightSum)
80 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 3, 0.466176806839238, sampleSum, weightSum)
81 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 4, 0.393895887877032, sampleSum, weightSum)
82 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 5, 0.393895887877032, sampleSum, weightSum)
83 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 6, 0.361496166875968, sampleSum, weightSum)
84 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 7, 0.23068364966791, sampleSum, weightSum)
85 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 0), 0, 0.0160844207125355, sampleSum, weightSum)
86 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 0), 1, 0.0425117895952702, sampleSum, weightSum)
87 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 0), 3, 0.0721261597683972, sampleSum, weightSum)
88 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 0), 4, 0.13027142609476, sampleSum, weightSum)
89 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 0), 5, 0.277230902459272, sampleSum, weightSum)
90 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, 1), 7, 0.107338134710969, sampleSum, weightSum)
91 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 1), 0, 0.0973294466838886, sampleSum, weightSum)
92 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 1), 2, 0.0121596107377491, sampleSum, weightSum)
93 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 1), 3, 0.157821054227075, sampleSum, weightSum)
94 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 1), 5, 0.0237140722701123, sampleSum, weightSum)
95 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 1), 7, 0.157821054227075, sampleSum, weightSum)
96 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 1), 3, 0.0183766528699515, sampleSum, weightSum)
97 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 1), 5, 0.0140178423987818, sampleSum, weightSum)
99 Возвращает sampleSum / weightSum
```

<a id="sym-930793"></a>

## resolve_bspline

Shaders/Private/WideCustomResolve_Widest.ush, строка 9 · function

```
float3 resolve_bspline(uint2 pos)
```

AST · строки 9–24

```
11 Объявляет — float3 sampleSum = 0;
12 Объявляет — float weightSum = 0;
14 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, -1), 0, 0.033501687796111256, sampleSum, weightSum)
15 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, -1), 0, 0.14105701296377302, sampleSum, weightSum)
16 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, 0), 0, 0.14105701296377302, sampleSum, weightSum)
17 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 0, 0.49682272453233683, sampleSum, weightSum)
18 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 1, 0.49682272453233683, sampleSum, weightSum)
19 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 0), 1, 0.14105701296377302, sampleSum, weightSum)
20 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 1), 1, 0.14105701296377302, sampleSum, weightSum)
21 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 1), 1, 0.033501687796111256, sampleSum, weightSum)
23 Возвращает sampleSum / weightSum
```

<a id="sym-930794"></a>

## resolve_bspline

Shaders/Private/WideCustomResolve_Widest.ush, строка 31 · function

```
float3 resolve_bspline(uint2 pos)
```

AST · строки 31–58

```
33 Объявляет — float3 sampleSum = 0;
34 Объявляет — float weightSum = 0;
36 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, -1), 3, 0.03026498061452987, sampleSum, weightSum)
37 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, -1), 1, 0.012247827296542132, sampleSum, weightSum)
38 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, -1), 2, 0.06502405719651616, sampleSum, weightSum)
39 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, -1), 3, 0.2513298781328992, sampleSum, weightSum)
40 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, -1), 2, 0.03026498061452987, sampleSum, weightSum)
41 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, 0), 0, 0.012247827296542132, sampleSum, weightSum)
42 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, 0), 1, 0.2513298781328992, sampleSum, weightSum)
43 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, 0), 3, 0.06502405719651616, sampleSum, weightSum)
44 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 0, 0.4620897606520458, sampleSum, weightSum)
45 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 1, 0.4620897606520458, sampleSum, weightSum)
46 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 2, 0.4620897606520458, sampleSum, weightSum)
47 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 3, 0.4620897606520458, sampleSum, weightSum)
48 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 0), 0, 0.06502405719651616, sampleSum, weightSum)
49 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 0), 2, 0.2513298781328992, sampleSum, weightSum)
50 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 0), 3, 0.012247827296542132, sampleSum, weightSum)
51 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, 1), 1, 0.03026498061452987, sampleSum, weightSum)
52 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 1), 0, 0.2513298781328992, sampleSum, weightSum)
53 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 1), 1, 0.06502405719651616, sampleSum, weightSum)
54 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 1), 2, 0.012247827296542132, sampleSum, weightSum)
55 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 1), 0, 0.03026498061452987, sampleSum, weightSum)
57 Возвращает sampleSum / weightSum
```

<a id="sym-930795"></a>

## resolve_bspline

Shaders/Private/WideCustomResolve_Widest.ush, строка 65 · function

```
float3 resolve_bspline(uint2 pos)
```

AST · строки 65–110

```
67 Объявляет — float3 sampleSum = 0;
68 Объявляет — float weightSum = 0;
70 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, -1), 2, 0.0151784294879261, sampleSum, weightSum)
71 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, -1), 6, 0.0529585205376858, sampleSum, weightSum)
72 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, -1), 0, 0.0118670945196241, sampleSum, weightSum)
73 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, -1), 1, 0.12703584778653, sampleSum, weightSum)
74 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, -1), 2, 0.0529585205376858, sampleSum, weightSum)
75 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, -1), 4, 0.163230309170888, sampleSum, weightSum)
76 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, -1), 5, 0.017076788366456, sampleSum, weightSum)
77 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, -1), 6, 0.288719608867321, sampleSum, weightSum)
78 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, -1), 4, 0.0580625099705854, sampleSum, weightSum)
79 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, -1), 5, 0.0104325075823223, sampleSum, weightSum)
80 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, 0), 0, 0.0635774636374298, sampleSum, weightSum)
81 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, 0), 1, 0.029496277748209, sampleSum, weightSum)
82 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, 0), 2, 0.209355915537282, sampleSum, weightSum)
83 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, 0), 3, 0.00795620784362564, sampleSum, weightSum)
84 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, 0), 6, 0.0759697458319639, sampleSum, weightSum)
85 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, 0), 7, 0.192774320783819, sampleSum, weightSum)
86 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 0, 0.606372331192617, sampleSum, weightSum)
87 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 1, 0.606372331192617, sampleSum, weightSum)
88 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 2, 0.524471790322168, sampleSum, weightSum)
89 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 3, 0.487920244335862, sampleSum, weightSum)
90 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 4, 0.421745772741109, sampleSum, weightSum)
91 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 5, 0.421745772741109, sampleSum, weightSum)
92 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 6, 0.391699895873873, sampleSum, weightSum)
93 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 0), 7, 0.266825955957159, sampleSum, weightSum)
94 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 0), 0, 0.029496277748209, sampleSum, weightSum)
95 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 0), 1, 0.0635774636374298, sampleSum, weightSum)
96 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 0), 3, 0.0985375898198422, sampleSum, weightSum)
97 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 0), 4, 0.163230309170888, sampleSum, weightSum)
98 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 0), 5, 0.31207800385627, sampleSum, weightSum)
99 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(-1, 1), 7, 0.138139207564974, sampleSum, weightSum)
100 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 1), 0, 0.12703584778653, sampleSum, weightSum)
101 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 1), 1, 0.0118670945196241, sampleSum, weightSum)
102 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 1), 2, 0.0238877132042035, sampleSum, weightSum)
103 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 1), 3, 0.192774320783819, sampleSum, weightSum)
104 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 1), 5, 0.0398344323680373, sampleSum, weightSum)
105 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(0, 1), 7, 0.192774320783819, sampleSum, weightSum)
106 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 1), 3, 0.0326676614159454, sampleSum, weightSum)
107 Вызывает LoadTexSampleAndWeight(Tex, pos + uint2(1, 1), 5, 0.026575186887922, sampleSum, weightSum)
109 Возвращает sampleSum / weightSum
```

<a id="sym-930796"></a>

## DistributeWork

Shaders/Private/WorkDistribution.ush, строка 37 · function

```
void DistributeWork(FWorkContext Context,uint GroupIndex)
```

AST · строки 37–120

```
39 Объявляет — const uint LaneCount = WaveGetLaneCount();
40 Объявляет — const uint LaneIndex = GroupIndex & ( LaneCount - 1 );
41 Объявляет — const uint QueueOffset = GroupIndex & ~( LaneCount - 1 );
42 Объявляет — const uint QueueSize = LaneCount * 2;
43 Объявляет — const uint QueueMask = QueueSize - 1;
45 Операция — #define QUEUE_INDEX(i) ( QueueOffset*2 + ( (i) & QueueMask ) )
47 Объявляет — bool bDone = false;
49 Объявляет — int WorkRead = 0;
50 Объявляет — int WorkWrite = 0;
51 Объявляет — int SourceRead = 0;
52 Объявляет — int SourceWrite = 0;
53 Записывает в WorkQueueAccum[ QueueOffset*2 + QueueMask ] значение 0
55 Цикл с условием — while( true )
58   Цикл с условием — while( WorkWrite - WorkRead < LaneCount && WaveActiveAnyTrue( !bDone ) )
60     Объявляет — FWorkSourceType WorkSource;
64     Объявляет — uint NumWorkItems = GenerateWork( Context, GroupIndex, WorkSource, bDone );
67     Объявляет — uint FirstWorkItem = WorkWrite + WavePrefixSum( NumWorkItems );
68     Объявляет — uint WorkAccum = FirstWorkItem + NumWorkItems;
69     Записывает в WorkWrite значение WaveReadLaneAt( WorkAccum, LaneCount - 1 )
71     Объявляет — bool bHasWork = NumWorkItems != 0;
72     Объявляет — uint QueueIndex = SourceWrite + WavePrefixCountBits( bHasWork );
73     Если ( bHasWork )
75       Записывает в WorkQueueSource[ QUEUE_INDEX( QueueIndex ) ] значение WorkSource
76       Записывает в WorkQueueAccum[ QUEUE_INDEX( QueueIndex ) ] значение WorkAccum
78     Обновляет SourceWrite операцией += с WaveActiveCountBits( bHasWork )
82   Если ( WorkWrite == WorkRead )
83     Выходит из ближайшего цикла или switch — break;
86   Записывает в WorkBoundary[ GroupIndex ] значение 0
87   Вызывает GroupMemoryBarrier()
89   Если ( SourceRead + LaneIndex < SourceWrite )
92     Объявляет — uint LastItemIndex = WorkQueueAccum[ QUEUE_INDEX( SourceRead + LaneIndex ) ] - WorkRead - 1;
93     Если ( LastItemIndex < LaneCount )
94       Записывает в WorkBoundary[ QueueOffset + LastItemIndex ] значение 1
97   Вызывает GroupMemoryBarrier()
99   Объявляет — bool bIsBoundary = WorkBoundary[ GroupIndex ];
101   Объявляет — uint QueueIndex = SourceRead + WavePrefixCountBits( bIsBoundary );
104   Если ( WorkRead + LaneIndex < WorkWrite )
106     Объявляет — uint FirstWorkItem = WorkQueueAccum[ QUEUE_INDEX( QueueIndex - 1 ) ];
107     Объявляет — uint LocalItemIndex = WorkRead + LaneIndex - FirstWorkItem;
109     Объявляет — FWorkSourceType WorkSource = WorkQueueSource[ QUEUE_INDEX( QueueIndex ) ];
111     Вызывает DoWork( Context, WorkSource, LocalItemIndex )
115   Записывает в WorkRead значение min( WorkRead + LaneCount, WorkWrite )
116   Обновляет SourceRead операцией += с WaveActiveCountBits( bIsBoundary )
119 Операция — #undef QUEUE_INDEX
```

<a id="sym-930797"></a>

## WaveFlagLaneAt

Shaders/Private/WorkDistribution.ush, строка 124 · function

```
bool WaveFlagLaneAt(uint DstIndex,uint SrcIndex)
```

AST · строки 124–148

```
126 Объявляет — const uint LaneCount = WaveGetLaneCount();
128 Объявляет — uint DstMask = 1 << ( DstIndex & 31 );
129 Объявляет — uint SrcMask = 1 << ( SrcIndex & 31 );
131 Записывает в DstMask значение DstIndex < LaneCount ? DstMask : 0
133 Если ( LaneCount > 32 )
135   Объявляет — bool bDstLow = DstIndex < 32;
136   Объявляет — bool bSrcLow = SrcIndex < 32;
138   Объявляет — uint2 WaveBits = 0;
139   Записывает в WaveBits.x значение WaveActiveBitOr( bDstLow ? DstMask : 0 )
140   Записывает в WaveBits.y значение WaveActiveBitOr( bDstLow ? 0 : DstMask )
142   Возвращает SrcMask & ( bSrcLow ? WaveBits.x : WaveBits.y )
144 Иначе
146   Возвращает WaveActiveBitOr( DstMask ) & SrcMask
```

<a id="sym-930798"></a>

## DistributeWork

Shaders/Private/WorkDistribution.ush, строка 157 · function

```
void DistributeWork(FWorkContext Context,uint GroupIndex,FWorkSourceType WorkSource,uint NumWorkItems)
```

AST · строки 157–216

```
159 Объявляет — const uint LaneCount = WaveGetLaneCount();
160 Объявляет — const uint LaneIndex = GroupIndex & ( LaneCount - 1 );
161 Объявляет — const uint QueueOffset = GroupIndex & ~( LaneCount - 1 );
163 Объявляет — int WorkRead = 0;
164 Объявляет — int WorkWrite = 0;
165 Объявляет — int SourceRead = 0;
167 Объявляет — uint WorkAccum = 0;
168 Если ( WaveActiveAnyTrue( NumWorkItems != 0 ) )
171   Объявляет — uint FirstWorkItem = WavePrefixSum( NumWorkItems );
172   Записывает в WorkAccum значение FirstWorkItem + NumWorkItems
173   Записывает в WorkWrite значение WaveReadLaneAt( WorkAccum, LaneCount - 1 )
175   Объявляет — bool bHasWork = NumWorkItems != 0;
176   Объявляет — uint QueueIndex = WavePrefixCountBits( bHasWork );
177   Если ( bHasWork )
179     Записывает в WorkQueueSource[ QueueOffset + QueueIndex ] значение WorkSource
180     Записывает в WorkQueueAccum[ QueueOffset + QueueIndex ] значение WorkAccum
185 Цикл с условием — while( WorkRead < WorkWrite )
188   Записывает в WorkBoundary[ GroupIndex ] значение 0
189   Вызывает GroupMemoryBarrier()
192   Объявляет — uint LastItemIndex = WorkAccum - WorkRead - 1;
193   Если ( LastItemIndex < LaneCount )
194     Записывает в WorkBoundary[ QueueOffset + LastItemIndex ] значение 1
196   Вызывает GroupMemoryBarrier()
198   Объявляет — bool bIsBoundary = WorkBoundary[ GroupIndex ];
200   Объявляет — uint QueueIndex = SourceRead + WavePrefixCountBits( bIsBoundary );
202   Если ( WorkRead + LaneIndex < WorkWrite )
204     Объявляет — uint FirstWorkItem = QueueIndex > 0 ? WorkQueueAccum[ QueueOffset + QueueIndex - 1 ] : 0;
205     Объявляет — uint LocalItemIndex = WorkRead + LaneIndex - FirstWorkItem;
207     Объявляет — FWorkSourceType WorkSource = WorkQueueSource[ QueueOffset + QueueIndex ];
209     Вызывает DoWork( Context, WorkSource, LocalItemIndex )
213   Обновляет WorkRead операцией += с LaneCount
214   Обновляет SourceRead операцией += с WaveActiveCountBits( bIsBoundary )
```

<a id="sym-930799"></a>

## DistributeWork

Shaders/Private/WorkDistribution.ush, строка 223 · function

```
void DistributeWork(FTask Task,uint GroupIndex,uint NumWorkItems)
```

AST · строки 223–299

```
225 Объявляет — const uint LaneCount = min(WaveGetLaneCount(), THREADGROUP_SIZE);
226 Объявляет — const uint LaneIndex = GroupIndex & ( LaneCount - 1 );
227 Объявляет — const uint QueueOffset = GroupIndex & ~( LaneCount - 1 );
229 Объявляет — int WorkHead = 0;
230 Объявляет — int WorkTail = 0;
231 Объявляет — int SourceHead = 0;
233 Объявляет — uint WorkSource = LaneIndex;
234 Объявляет — uint WorkAccum = 0;
235 Если ( WaveActiveAnyTrue( NumWorkItems != 0 ) )
238   Объявляет — uint FirstWorkItem = WavePrefixSum( NumWorkItems );
239   Записывает в WorkAccum значение FirstWorkItem + NumWorkItems
240   Записывает в WorkTail значение WaveReadLaneAt( WorkAccum, LaneCount - 1 )
242   Объявляет — bool bHasWork = NumWorkItems != 0;
243   Объявляет — uint QueueIndex = WavePrefixCountBits( bHasWork );
246   Если ( WaveActiveAnyTrue( NumWorkItems == 0 ) )
249     Ветка препроцессора — #if 0//COMPILER_SUPPORTS_WAVE_PERMUTE
250       Записывает в QueueIndex значение bHasWork ? QueueIndex : LaneCount - 1
251       Записывает в WorkSource значение WaveWriteLaneAt( QueueIndex, LaneIndex )
252       Ветка препроцессора — #else
253         Если ( bHasWork )
254           Записывает в WorkBoundary[ QueueOffset + QueueIndex ] значение LaneIndex
256         Вызывает GroupMemoryBarrier()
258         Записывает в WorkSource значение WorkBoundary[ GroupIndex ]
261     Записывает в WorkAccum значение WaveReadLaneAt( WorkAccum, WorkSource )
264     Если ( LaneIndex >= WaveActiveCountBits( bHasWork ) )
265       Записывает в WorkAccum значение WorkTail + LaneCount
270 Цикл с условием — while( WorkHead < WorkTail )
273   Записывает в WorkBoundary[ GroupIndex ] значение 0
274   Вызывает GroupMemoryBarrier()
277   Объявляет — uint LastItemIndex = WorkAccum - WorkHead - 1;
278   Если ( LastItemIndex < LaneCount )
279     Записывает в WorkBoundary[ QueueOffset + LastItemIndex ] значение 1
281   Вызывает GroupMemoryBarrier()
283   Объявляет — bool bIsBoundary = WorkBoundary[ GroupIndex ];
285   Объявляет — bool bActive = (WorkHead + LaneIndex < WorkTail);
286   Объявляет — uint QueueIndex = select( bActive, SourceHead + WavePrefixCountBits( bIsBoundary ), 0 );
287   Объявляет — uint SourceIndex = WaveReadLaneAt( WorkSource, QueueIndex );
289   Объявляет — uint FirstWorkItem = select( QueueIndex > 0, WaveReadLaneAt( WorkAccum, QueueIndex - 1 ), 0 );
290   Объявляет — uint LocalItemIndex = WorkHead + LaneIndex - FirstWorkItem;
292   Объявляет — FTask ChildTask = Task.CreateChild( SourceIndex );
293   Вызывает ChildTask.RunChild( Task, bActive, LocalItemIndex )
296   Обновляет WorkHead операцией += с LaneCount
297   Обновляет SourceHead операцией += с WaveActiveCountBits( bIsBoundary )
```

<a id="sym-930800"></a>

## FOutputQueue::Add

Shaders/Private/WorkDistribution.ush, строка 319 · function

```
uint FOutputQueue::Add()
```

AST · строки 319–326

```
321 Объявляет — uint WriteOffset;
322 Вызывает WaveInterlockedAddScalar_( StateBuffer[ StateIndex ].WriteOffset, 1, WriteOffset )
324 Вызывает WaveInterlockedAddScalar( StateBuffer[ StateIndex ].TaskCount, 1 )
325 Возвращает WriteOffset
```

<a id="sym-930801"></a>

## FOutputQueue::DataBuffer_Load

Shaders/Private/WorkDistribution.ush, строка 328 · function

```
uint FOutputQueue::DataBuffer_Load(uint Address)
```

Возвращает результат DataBuffer.Load с аргументами Address. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–331

```
330 Возвращает DataBuffer.Load(Address)
```

<a id="sym-930802"></a>

## FOutputQueue::DataBuffer_Load4

Shaders/Private/WorkDistribution.ush, строка 333 · function

```
uint4 FOutputQueue::DataBuffer_Load4(uint Address)
```

Возвращает результат DataBuffer.Load4 с аргументами Address. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–336

```
335 Возвращает DataBuffer.Load4(Address)
```

<a id="sym-930803"></a>

## FOutputQueue::DataBuffer_Store4

Shaders/Private/WorkDistribution.ush, строка 338 · function

```
void FOutputQueue::DataBuffer_Store4(uint Address,uint4 Values)
```

Передаёт управление DataBuffer.Store4 с аргументами Address, Values. Сам вызов записан как отдельная инструкция.

AST · строки 338–341

```
340 Вызывает DataBuffer.Store4(Address, Values)
```

<a id="sym-930804"></a>

## FOutputQueue::GetState

Shaders/Private/WorkDistribution.ush, строка 343 · function

```
FWorkQueueState FOutputQueue::GetState(uint Index)
```

Возвращает результат индексирования StateBuffer значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа StateBuffer.

AST · строки 343–346

```
345 Возвращает StateBuffer[Index]
```

<a id="sym-930805"></a>

## FInputQueue::Remove

Shaders/Private/WorkDistribution.ush, строка 357 · function

```
uint FInputQueue::Remove()
```

AST · строки 357–362

```
359 Объявляет — uint ReadOffset;
360 Вызывает WaveInterlockedAddScalar_( StateBuffer[ StateIndex ].ReadOffset, 1, ReadOffset )
361 Возвращает ReadOffset
```

<a id="sym-930806"></a>

## FInputQueue::Num

Shaders/Private/WorkDistribution.ush, строка 364 · function

```
uint FInputQueue::Num()
```

AST · строки 364–367

```
366 Возвращает StateBuffer[ StateIndex ].WriteOffset
```

<a id="sym-930807"></a>

## FGlobalWorkQueue::GetDataBuffer

Shaders/Private/WorkDistribution.ush, строка 376 · function

```
RWCoherentByteAddressBuffer FGlobalWorkQueue::GetDataBuffer()
```

AST · строки 376–376

```
376 Возвращает (RWCoherentByteAddressBuffer)DataBuffer_Private
```

<a id="sym-930808"></a>

## FGlobalWorkQueue::GetStateBuffer

Shaders/Private/WorkDistribution.ush, строка 377 · function

```
FWorkQueueState FGlobalWorkQueue::GetStateBuffer()
```

AST · строки 377–377

```
377 Возвращает (RWCoherentStructuredBuffer( FWorkQueueState ))StateBuffer_Private
```

<a id="sym-930809"></a>

## FGlobalWorkQueue::Add

Shaders/Private/WorkDistribution.ush, строка 386 · function

```
uint FGlobalWorkQueue::Add()
```

AST с фрагментами · строки 386–401

```
388 Ветка препроцессора — #if COMPILER_NEEDS_GLOBALLYCOHERENT_LOCALS
389   Вызывает RWCoherentStructuredBuffer(FWorkQueueState)
389   Записывает в StateBuffer значение GetStateBuffer()
392 Объявляет — uint WriteCount = WaveActiveCountBits( true );
393 Объявляет — uint WriteOffset = 0;
394 Если ( WaveIsFirstLane() )
396   Вызывает InterlockedAdd( StateBuffer[ StateIndex ].WriteOffset, WriteCount, WriteOffset )
397   Вызывает InterlockedAdd( StateBuffer[ StateIndex ].TaskCount, (int)WriteCount )
400 Возвращает WaveReadLaneFirst( WriteOffset ) + WavePrefixCountBits( true )
```

<a id="sym-930810"></a>

## FGlobalWorkQueue::Remove

Shaders/Private/WorkDistribution.ush, строка 403 · function

```
uint FGlobalWorkQueue::Remove()
```

AST с фрагментами · строки 403–412

```
405 Ветка препроцессора — #if COMPILER_NEEDS_GLOBALLYCOHERENT_LOCALS
406   Вызывает RWCoherentStructuredBuffer(FWorkQueueState)
406   Записывает в StateBuffer значение GetStateBuffer()
409 Объявляет — uint ReadOffset;
410 Вызывает WaveInterlockedAddScalar_( StateBuffer[ StateIndex ].ReadOffset, 1, ReadOffset )
411 Возвращает ReadOffset
```

<a id="sym-930811"></a>

## FGlobalWorkQueue::ReleaseTask

Shaders/Private/WorkDistribution.ush, строка 415 · function

```
void FGlobalWorkQueue::ReleaseTask()
```

AST с фрагментами · строки 415–422

```
417 Ветка препроцессора — #if COMPILER_NEEDS_GLOBALLYCOHERENT_LOCALS
418   Вызывает RWCoherentStructuredBuffer(FWorkQueueState)
418   Записывает в StateBuffer значение GetStateBuffer()
421 Вызывает WaveInterlockedAddScalar( StateBuffer[ StateIndex ].TaskCount, -1 )
```

<a id="sym-930812"></a>

## FGlobalWorkQueue::IsEmpty

Shaders/Private/WorkDistribution.ush, строка 424 · function

```
bool FGlobalWorkQueue::IsEmpty()
```

AST с фрагментами · строки 424–440

```
426 Ветка препроцессора — #if COMPILER_NEEDS_GLOBALLYCOHERENT_LOCALS
427   Вызывает RWCoherentStructuredBuffer(FWorkQueueState)
427   Записывает в StateBuffer значение GetStateBuffer()
430 Ветка препроцессора — #if 1
431   Возвращает StateBuffer[ StateIndex ].TaskCount == 0
432   Ветка препроцессора — #else
433     Объявляет — uint Count = 0;
434     Если ( WaveIsFirstLane() )
436       Вызывает InterlockedAdd( StateBuffer[ StateIndex ].TaskCount, 0, Count )
438     Возвращает WaveReadLaneFirst( Count ) == 0
```

<a id="sym-930813"></a>

## FGlobalWorkQueue::DataBuffer_Load

Shaders/Private/WorkDistribution.ush, строка 442 · function

```
uint FGlobalWorkQueue::DataBuffer_Load(uint Address)
```

AST · строки 442–448

```
444 Ветка препроцессора — #if COMPILER_NEEDS_GLOBALLYCOHERENT_LOCALS
445   Объявляет — RWCoherentByteAddressBuffer DataBuffer = GetDataBuffer();
447 Возвращает DataBuffer.Load(Address)
```

<a id="sym-930814"></a>

## FGlobalWorkQueue::DataBuffer_Load4

Shaders/Private/WorkDistribution.ush, строка 450 · function

```
uint4 FGlobalWorkQueue::DataBuffer_Load4(uint Address)
```

AST · строки 450–456

```
452 Ветка препроцессора — #if COMPILER_NEEDS_GLOBALLYCOHERENT_LOCALS
453   Объявляет — RWCoherentByteAddressBuffer DataBuffer = GetDataBuffer();
455 Возвращает DataBuffer.Load4(Address)
```

<a id="sym-930815"></a>

## FGlobalWorkQueue::DataBuffer_Store4

Shaders/Private/WorkDistribution.ush, строка 458 · function

```
void FGlobalWorkQueue::DataBuffer_Store4(uint Address,uint4 Values)
```

AST · строки 458–464

```
460 Ветка препроцессора — #if COMPILER_NEEDS_GLOBALLYCOHERENT_LOCALS
461   Объявляет — RWCoherentByteAddressBuffer DataBuffer = GetDataBuffer();
463 Вызывает DataBuffer.Store4(Address, Values)
```

<a id="sym-930816"></a>

## FGlobalWorkQueue::GetState

Shaders/Private/WorkDistribution.ush, строка 466 · function

```
FWorkQueueState FGlobalWorkQueue::GetState(uint Index)
```

AST с фрагментами · строки 466–472

```
468 Ветка препроцессора — #if COMPILER_NEEDS_GLOBALLYCOHERENT_LOCALS
469   Вызывает RWCoherentStructuredBuffer(FWorkQueueState)
469   Записывает в StateBuffer значение GetStateBuffer()
471 Возвращает StateBuffer[Index]
```

<a id="sym-930817"></a>

## GlobalTaskLoop

Shaders/Private/WorkDistribution.ush, строка 477 · function

```
void GlobalTaskLoop(FGlobalWorkQueue GlobalWorkQueue)
```

AST · строки 477–522

```
479 Объявляет — bool bTaskComplete = true;
481 Объявляет — uint TaskReadOffset = 0;
483 Цикл с условием — while( true )
485   Если ( WaveActiveAllTrue( bTaskComplete ) )
487     Записывает в TaskReadOffset значение GlobalWorkQueue.Remove()
488     Записывает в bTaskComplete значение TaskReadOffset >= GlobalWorkQueue.Size
489     Если ( WaveActiveAllTrue( bTaskComplete ) )
490       Выходит из ближайшего цикла или switch — break;
493   Объявляет — FTask Task;
494   Объявляет — bool bTaskReady = false;
495   Если ( !bTaskComplete )
497     Записывает в bTaskReady значение Task.Load( GlobalWorkQueue, TaskReadOffset )
500   Если ( WaveActiveAnyTrue( bTaskReady ) )
502     Если ( bTaskReady )
504       Вызывает Task.Run( GlobalWorkQueue )
507       Вызывает Task.Clear( GlobalWorkQueue, TaskReadOffset )
508       Записывает в bTaskComplete значение true
511   Иначе
513     Если ( GlobalWorkQueue.IsEmpty() )
514       Выходит из ближайшего цикла или switch — break;
515     Иначе
517       Вызывает DeviceMemoryBarrier()
518       Вызывает ShaderYield()
```

<a id="sym-930818"></a>

## GlobalTaskLoopVariable

Shaders/Private/WorkDistribution.ush, строка 525 · function

```
void GlobalTaskLoopVariable(FGlobalWorkQueue GlobalWorkQueue,uint GroupIndex)
```

AST · строки 525–576

```
527 Объявляет — bool bTaskComplete = true;
529 Объявляет — uint TaskReadOffset = 0;
531 Цикл с условием — while( true )
533   Если ( WaveActiveAllTrue( bTaskComplete ) )
535     Записывает в TaskReadOffset значение GlobalWorkQueue.Remove()
536     Записывает в bTaskComplete значение TaskReadOffset >= GlobalWorkQueue.Size
537     Если ( WaveActiveAllTrue( bTaskComplete ) )
538       Выходит из ближайшего цикла или switch — break;
541   Объявляет — FTask Task = (FTask)0;
542   Объявляет — bool bTaskReady = false;
543   Если ( !bTaskComplete )
545     Записывает в bTaskReady значение Task.Load( GlobalWorkQueue, TaskReadOffset )
548   Если ( WaveActiveAnyTrue( bTaskReady ) )
550     Объявляет — uint NumChildren = 0;
551     Если ( bTaskReady )
553       Записывает в NumChildren значение Task.Run()
556     Вызывает DistributeWork( Task, GroupIndex, NumChildren )
558     Если ( bTaskReady )
561       Вызывает Task.Clear( GlobalWorkQueue, TaskReadOffset )
562       Записывает в bTaskComplete значение true
565   Иначе
567     Если ( GlobalWorkQueue.IsEmpty() )
568       Выходит из ближайшего цикла или switch — break;
569     Иначе
571       Вызывает DeviceMemoryBarrier()
572       Вызывает ShaderYield()
```

<a id="sym-930819"></a>

## UnpackItem

Shaders/Private/WorkGroupLoadBalancer.ush, строка 39 · function

```
FWorkGroupItem UnpackItem(FPackedItem PackedItem)
```

AST · строки 39–49

```
41 Объявляет — FWorkGroupItem Result;
43 Записывает в Result.bHasCarryOver значение (PackedItem.Packed & 1u) != 0u
44 Записывает в Result.NumChildren значение 1u + ((PackedItem.Packed >> 1u) & WGLB_NUM_ITEM_MASK)
45 Записывает в Result.BatchPrefixSum значение (PackedItem.Packed >> (1u + WGLB_NUM_ITEM_BITS)) & WGLB_PREFIX_BIT_MASK
46 Записывает в Result.Payload значение (PackedItem.Packed >> (1u + WGLB_NUM_ITEM_BITS + WGLB_PREFIX_BITS))
48 Возвращает Result
```

<a id="sym-930820"></a>

## WorkGroupLoadBalancer_Setup

Shaders/Private/WorkGroupLoadBalancer.ush, строка 65 · function

```
FWorkGroupSetup WorkGroupLoadBalancer_Setup(uint3 GroupId,uint GroupThreadIndex)
```

AST · строки 65–100

```
67 Объявляет — FWorkGroupSetup Setup = (FWorkGroupSetup)0;
68 Объявляет — uint WorkGroupIndex = GetUnWrappedDispatchGroupId(GroupId);
69 Записывает в Setup.DispatchThreadId значение WorkGroupIndex * WGLB_NUM_THREADS_PER_GROUP + GroupThreadIndex
71 Если (WorkGroupIndex >= NumWorkGroupInfos)
73   Возвращает Setup
77 Записывает в Setup.WorkGroupInfo значение WorkGroupInfoBuffer[WorkGroupIndex]
79 Объявляет — FPackedItem PackedItem = (FPackedItem)0u;
80 Если (GroupThreadIndex < Setup.WorkGroupInfo.NumItems)
82   Записывает в PackedItem значение ItemBuffer[Setup.WorkGroupInfo.FirstItem + GroupThreadIndex]
84 Записывает в Items[GroupThreadIndex] значение PackedItem
86 Вызывает GroupMemoryBarrierWithGroupSync()
87 Записывает в Setup.WorkItemIndex значение MaskedBitCount(Setup.WorkGroupInfo.WorkGroupWorkBoundary, GroupThreadIndex)
88 Записывает в Setup.Item значение UnpackItem(Items[Setup.WorkItemIndex])
90 Записывает в Setup.LocalItemIndex значение int(GroupThreadIndex - Setup.Item.BatchPrefixSum)
91 Записывает в Setup.ChildIndex значение uint(Setup.LocalItemIndex)
93 Если (Setup.Item.bHasCarryOver)
95   Обновляет Setup.ChildIndex операцией += с Setup.WorkGroupInfo.CarryOverStartOffset
97 Записывает в Setup.bValid значение Setup.LocalItemIndex >= 0 && Setup.LocalItemIndex < int(Setup.Item.NumChildren)
99 Возвращает Setup
```

<a id="sym-930821"></a>

## WorkGroupLoadBalancer_GetNumWorkGroups

Shaders/Private/WorkGroupLoadBalancer.ush, строка 103 · function

```
uint WorkGroupLoadBalancer_GetNumWorkGroups()
```

AST · строки 103–106

```
105 Возвращает NumWorkGroupInfos
```

<a id="sym-930822"></a>

## WorkGroupLoadBalancer_GetNumItems

Shaders/Private/WorkGroupLoadBalancer.ush, строка 109 · function

```
uint WorkGroupLoadBalancer_GetNumItems()
```

AST · строки 109–112

```
111 Возвращает NumItems
```

<a id="sym-930823"></a>

## LWCToWS

Shaders/Private/WorldSpaceMath.ush, строка 36 · function

```
FWSScalar LWCToWS(FLWCScalar In)
```

AST · строки 36–36

```
36 Возвращает In
```

<a id="sym-930824"></a>

## DFToWS

Shaders/Private/WorldSpaceMath.ush, строка 37 · function

```
FWSScalar DFToWS(FDFScalar In)
```

Возвращает результат DFToTileOffset с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает DFToTileOffset(In)
```

<a id="sym-930825"></a>

## DFFastToWS

Shaders/Private/WorldSpaceMath.ush, строка 38 · function

```
FWSScalar DFFastToWS(FDFScalar In)
```

Возвращает результат DFFastToTileOffset с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает DFFastToTileOffset(In)
```

<a id="sym-930826"></a>

## WSToLWC

Shaders/Private/WorldSpaceMath.ush, строка 39 · function

```
FLWCScalar WSToLWC(FWSScalar In)
```

AST · строки 39–39

```
39 Возвращает In
```

<a id="sym-930827"></a>

## WSToDF

Shaders/Private/WorldSpaceMath.ush, строка 40 · function

```
FDFScalar WSToDF(FWSScalar In)
```

Возвращает результат DFFromTileOffset с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает DFFromTileOffset(In)
```

<a id="sym-930828"></a>

## LWCToWS

Shaders/Private/WorldSpaceMath.ush, строка 42 · function

```
FWSVector2 LWCToWS(FLWCVector2 In)
```

AST · строки 42–42

```
42 Возвращает In
```

<a id="sym-930829"></a>

## DFToWS

Shaders/Private/WorldSpaceMath.ush, строка 43 · function

```
FWSVector2 DFToWS(FDFVector2 In)
```

Возвращает результат DFToTileOffset с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает DFToTileOffset(In)
```

<a id="sym-930830"></a>

## DFFastToWS

Shaders/Private/WorldSpaceMath.ush, строка 44 · function

```
FWSVector2 DFFastToWS(FDFVector2 In)
```

Возвращает результат DFFastToTileOffset с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает DFFastToTileOffset(In)
```

<a id="sym-930831"></a>

## WSToLWC

Shaders/Private/WorldSpaceMath.ush, строка 45 · function

```
FLWCVector2 WSToLWC(FWSVector2 In)
```

AST · строки 45–45

```
45 Возвращает In
```

<a id="sym-930832"></a>

## WSToDF

Shaders/Private/WorldSpaceMath.ush, строка 46 · function

```
FDFVector2 WSToDF(FWSVector2 In)
```

Возвращает результат DFFromTileOffset с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает DFFromTileOffset(In)
```

<a id="sym-930833"></a>

## LWCToWS

Shaders/Private/WorldSpaceMath.ush, строка 48 · function

```
FWSVector3 LWCToWS(FLWCVector3 In)
```

AST · строки 48–48

```
48 Возвращает In
```

<a id="sym-930834"></a>

## DFToWS

Shaders/Private/WorldSpaceMath.ush, строка 49 · function

```
FWSVector3 DFToWS(FDFVector3 In)
```

Возвращает результат DFToTileOffset с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает DFToTileOffset(In)
```

<a id="sym-930835"></a>

## DFFastToWS

Shaders/Private/WorldSpaceMath.ush, строка 50 · function

```
FWSVector3 DFFastToWS(FDFVector3 In)
```

Возвращает результат DFFastToTileOffset с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает DFFastToTileOffset(In)
```

<a id="sym-930836"></a>

## WSToLWC

Shaders/Private/WorldSpaceMath.ush, строка 51 · function

```
FLWCVector3 WSToLWC(FWSVector3 In)
```

AST · строки 51–51

```
51 Возвращает In
```

<a id="sym-930837"></a>

## WSToDF

Shaders/Private/WorldSpaceMath.ush, строка 52 · function

```
FDFVector3 WSToDF(FWSVector3 In)
```

Возвращает результат DFFromTileOffset с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает DFFromTileOffset(In)
```

<a id="sym-930838"></a>

## LWCToWS

Shaders/Private/WorldSpaceMath.ush, строка 54 · function

```
FWSVector4 LWCToWS(FLWCVector4 In)
```

AST · строки 54–54

```
54 Возвращает In
```

<a id="sym-930839"></a>

## DFToWS

Shaders/Private/WorldSpaceMath.ush, строка 55 · function

```
FWSVector4 DFToWS(FDFVector4 In)
```

Возвращает результат DFToTileOffset с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает DFToTileOffset(In)
```

<a id="sym-930840"></a>

## DFFastToWS

Shaders/Private/WorldSpaceMath.ush, строка 56 · function

```
FWSVector4 DFFastToWS(FDFVector4 In)
```

Возвращает результат DFFastToTileOffset с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает DFFastToTileOffset(In)
```

<a id="sym-930841"></a>

## WSToLWC

Shaders/Private/WorldSpaceMath.ush, строка 57 · function

```
FLWCVector4 WSToLWC(FWSVector4 In)
```

AST · строки 57–57

```
57 Возвращает In
```

<a id="sym-930842"></a>

## WSToDF

Shaders/Private/WorldSpaceMath.ush, строка 58 · function

```
FDFVector4 WSToDF(FWSVector4 In)
```

Возвращает результат DFFromTileOffset с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает DFFromTileOffset(In)
```

<a id="sym-930843"></a>

## LWCToWS

Shaders/Private/WorldSpaceMath.ush, строка 60 · function

```
FWSMatrix LWCToWS(FLWCMatrix In)
```

AST · строки 60–60

```
60 Возвращает In
```

<a id="sym-930844"></a>

## DFToWS

Shaders/Private/WorldSpaceMath.ush, строка 61 · function

```
FWSMatrix DFToWS(FDFMatrix In)
```

Возвращает результат DFToTileOffset с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает DFToTileOffset(In)
```

<a id="sym-930845"></a>

## DFFastToWS

Shaders/Private/WorldSpaceMath.ush, строка 62 · function

```
FWSMatrix DFFastToWS(FDFMatrix In)
```

Возвращает результат DFFastToTileOffset с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает DFFastToTileOffset(In)
```

<a id="sym-930846"></a>

## WSToLWC

Shaders/Private/WorldSpaceMath.ush, строка 63 · function

```
FLWCMatrix WSToLWC(FWSMatrix In)
```

AST · строки 63–63

```
63 Возвращает In
```

<a id="sym-930847"></a>

## WSToDF

Shaders/Private/WorldSpaceMath.ush, строка 64 · function

```
FDFMatrix WSToDF(FWSMatrix In)
```

Возвращает результат DFFromTileOffset с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает DFFromTileOffset(In)
```

<a id="sym-930848"></a>

## LWCToWS

Shaders/Private/WorldSpaceMath.ush, строка 66 · function

```
FWSInverseMatrix LWCToWS(FLWCInverseMatrix In)
```

AST · строки 66–66

```
66 Возвращает In
```

<a id="sym-930849"></a>

## DFToWS

Shaders/Private/WorldSpaceMath.ush, строка 67 · function

```
FWSInverseMatrix DFToWS(FDFInverseMatrix In)
```

Возвращает результат DFToTileOffset с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает DFToTileOffset(In)
```

<a id="sym-930850"></a>

## DFFastToWS

Shaders/Private/WorldSpaceMath.ush, строка 68 · function

```
FWSInverseMatrix DFFastToWS(FDFInverseMatrix In)
```

Возвращает результат DFFastToTileOffset с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает DFFastToTileOffset(In)
```

<a id="sym-930851"></a>

## WSToLWC

Shaders/Private/WorldSpaceMath.ush, строка 69 · function

```
FLWCInverseMatrix WSToLWC(FWSInverseMatrix In)
```

AST · строки 69–69

```
69 Возвращает In
```

<a id="sym-930852"></a>

## WSToDF

Shaders/Private/WorldSpaceMath.ush, строка 70 · function

```
FDFInverseMatrix WSToDF(FWSInverseMatrix In)
```

Возвращает результат DFFromTileOffset с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает DFFromTileOffset(In)
```

<a id="sym-930853"></a>

## LWCToWS

Shaders/Private/WorldSpaceMath.ush, строка 173 · function

```
FWSScalar LWCToWS(FLWCScalar In)
```

Возвращает результат DFFromTileOffset с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–173

```
173 Возвращает DFFromTileOffset(In)
```

<a id="sym-930854"></a>

## DFToWS

Shaders/Private/WorldSpaceMath.ush, строка 174 · function

```
FWSScalar DFToWS(FDFScalar In)
```

AST · строки 174–174

```
174 Возвращает In
```

<a id="sym-930855"></a>

## DFFastToWS

Shaders/Private/WorldSpaceMath.ush, строка 175 · function

```
FWSScalar DFFastToWS(FDFScalar In)
```

AST · строки 175–175

```
175 Возвращает In
```

<a id="sym-930856"></a>

## WSToLWC

Shaders/Private/WorldSpaceMath.ush, строка 176 · function

```
FLWCScalar WSToLWC(FWSScalar In)
```

Возвращает результат DFToTileOffset с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–176

```
176 Возвращает DFToTileOffset(In)
```

<a id="sym-930857"></a>

## WSToDF

Shaders/Private/WorldSpaceMath.ush, строка 177 · function

```
FDFScalar WSToDF(FWSScalar In)
```

AST · строки 177–177

```
177 Возвращает In
```

<a id="sym-930858"></a>

## LWCToWS

Shaders/Private/WorldSpaceMath.ush, строка 179 · function

```
FWSVector2 LWCToWS(FLWCVector2 In)
```

Возвращает результат DFFromTileOffset с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–179

```
179 Возвращает DFFromTileOffset(In)
```

<a id="sym-930859"></a>

## DFToWS

Shaders/Private/WorldSpaceMath.ush, строка 180 · function

```
FWSVector2 DFToWS(FDFVector2 In)
```

AST · строки 180–180

```
180 Возвращает In
```

<a id="sym-930860"></a>

## DFFastToWS

Shaders/Private/WorldSpaceMath.ush, строка 181 · function

```
FWSVector2 DFFastToWS(FDFVector2 In)
```

AST · строки 181–181

```
181 Возвращает In
```

<a id="sym-930861"></a>

## WSToLWC

Shaders/Private/WorldSpaceMath.ush, строка 182 · function

```
FLWCVector2 WSToLWC(FWSVector2 In)
```

Возвращает результат DFToTileOffset с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает DFToTileOffset(In)
```

<a id="sym-930862"></a>

## WSToDF

Shaders/Private/WorldSpaceMath.ush, строка 183 · function

```
FDFVector2 WSToDF(FWSVector2 In)
```

AST · строки 183–183

```
183 Возвращает In
```

<a id="sym-930863"></a>

## LWCToWS

Shaders/Private/WorldSpaceMath.ush, строка 185 · function

```
FWSVector3 LWCToWS(FLWCVector3 In)
```

Возвращает результат DFFromTileOffset с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–185

```
185 Возвращает DFFromTileOffset(In)
```

<a id="sym-930864"></a>

## DFToWS

Shaders/Private/WorldSpaceMath.ush, строка 186 · function

```
FWSVector3 DFToWS(FDFVector3 In)
```

AST · строки 186–186

```
186 Возвращает In
```

<a id="sym-930865"></a>

## DFFastToWS

Shaders/Private/WorldSpaceMath.ush, строка 187 · function

```
FWSVector3 DFFastToWS(FDFVector3 In)
```

AST · строки 187–187

```
187 Возвращает In
```

<a id="sym-930866"></a>

## WSToLWC

Shaders/Private/WorldSpaceMath.ush, строка 188 · function

```
FLWCVector3 WSToLWC(FWSVector3 In)
```

Возвращает результат DFToTileOffset с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–188

```
188 Возвращает DFToTileOffset(In)
```

<a id="sym-930867"></a>

## WSToDF

Shaders/Private/WorldSpaceMath.ush, строка 189 · function

```
FDFVector3 WSToDF(FWSVector3 In)
```

AST · строки 189–189

```
189 Возвращает In
```

<a id="sym-930868"></a>

## LWCToWS

Shaders/Private/WorldSpaceMath.ush, строка 191 · function

```
FWSVector4 LWCToWS(FLWCVector4 In)
```

Возвращает результат DFFromTileOffset с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–191

```
191 Возвращает DFFromTileOffset(In)
```

<a id="sym-930869"></a>

## DFToWS

Shaders/Private/WorldSpaceMath.ush, строка 192 · function

```
FWSVector4 DFToWS(FDFVector4 In)
```

AST · строки 192–192

```
192 Возвращает In
```

<a id="sym-930870"></a>

## DFFastToWS

Shaders/Private/WorldSpaceMath.ush, строка 193 · function

```
FWSVector4 DFFastToWS(FDFVector4 In)
```

AST · строки 193–193

```
193 Возвращает In
```

<a id="sym-930871"></a>

## WSToLWC

Shaders/Private/WorldSpaceMath.ush, строка 194 · function

```
FLWCVector4 WSToLWC(FWSVector4 In)
```

Возвращает результат DFToTileOffset с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–194

```
194 Возвращает DFToTileOffset(In)
```

<a id="sym-930872"></a>

## WSToDF

Shaders/Private/WorldSpaceMath.ush, строка 195 · function

```
FDFVector4 WSToDF(FWSVector4 In)
```

AST · строки 195–195

```
195 Возвращает In
```

<a id="sym-930873"></a>

## LWCToWS

Shaders/Private/WorldSpaceMath.ush, строка 197 · function

```
FWSMatrix LWCToWS(FLWCMatrix In)
```

Возвращает результат DFFromTileOffset с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает DFFromTileOffset(In)
```

<a id="sym-930874"></a>

## DFToWS

Shaders/Private/WorldSpaceMath.ush, строка 198 · function

```
FWSMatrix DFToWS(FDFMatrix In)
```

AST · строки 198–198

```
198 Возвращает In
```

<a id="sym-930875"></a>

## DFFastToWS

Shaders/Private/WorldSpaceMath.ush, строка 199 · function

```
FWSMatrix DFFastToWS(FDFMatrix In)
```

AST · строки 199–199

```
199 Возвращает In
```

<a id="sym-930876"></a>

## WSToLWC

Shaders/Private/WorldSpaceMath.ush, строка 200 · function

```
FLWCMatrix WSToLWC(FWSMatrix In)
```

Возвращает результат DFToTileOffset с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–200

```
200 Возвращает DFToTileOffset(In)
```

<a id="sym-930877"></a>

## WSToDF

Shaders/Private/WorldSpaceMath.ush, строка 201 · function

```
FDFMatrix WSToDF(FWSMatrix In)
```

AST · строки 201–201

```
201 Возвращает In
```

<a id="sym-930878"></a>

## LWCToWS

Shaders/Private/WorldSpaceMath.ush, строка 203 · function

```
FWSInverseMatrix LWCToWS(FLWCInverseMatrix In)
```

Возвращает результат DFFromTileOffset с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–203

```
203 Возвращает DFFromTileOffset(In)
```

<a id="sym-930879"></a>

## DFToWS

Shaders/Private/WorldSpaceMath.ush, строка 204 · function

```
FWSInverseMatrix DFToWS(FDFInverseMatrix In)
```

AST · строки 204–204

```
204 Возвращает In
```

<a id="sym-930880"></a>

## DFFastToWS

Shaders/Private/WorldSpaceMath.ush, строка 205 · function

```
FWSInverseMatrix DFFastToWS(FDFInverseMatrix In)
```

AST · строки 205–205

```
205 Возвращает In
```

<a id="sym-930881"></a>

## WSToLWC

Shaders/Private/WorldSpaceMath.ush, строка 206 · function

```
FLWCInverseMatrix WSToLWC(FWSInverseMatrix In)
```

Возвращает результат DFToTileOffset с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–206

```
206 Возвращает DFToTileOffset(In)
```

<a id="sym-930882"></a>

## WSToDF

Shaders/Private/WorldSpaceMath.ush, строка 207 · function

```
FDFInverseMatrix WSToDF(FWSInverseMatrix In)
```

AST · строки 207–207

```
207 Возвращает In
```

<a id="sym-930883"></a>

## WriteScreenSpaceShadow

Shaders/Private/bend_sss_gpu.ush, строка 77 · prototype

```
void WriteScreenSpaceShadow(struct DispatchParameters inParameters,int3 inGroupID,int inGroupThreadID,out float outResult,out int2 outResultXY,out float2 outHitUV)
```

Комментарий исходника

```
Forward declare:
Generate the shadow
Call this function from a compute shader with thread dimensions: numthreads[WAVE_SIZE, 1, 1]

(int3)	inGroupID:			Compute shader group id register (SV_GroupID)
(int)	inGroupThreadId:	Compute shader group thread id register (SV_GroupThreadID)
```

<a id="sym-930884"></a>

## DispatchParameters::SetDefaults

Shaders/Private/bend_sss_gpu.ush, строка 130 · function

```
void DispatchParameters::SetDefaults()
```

AST · строки 130–143

```
132 Записывает в SurfaceThickness значение 0.005
133 Записывает в BilinearThreshold значение 0.02
134 Записывает в ShadowContrast значение 4
135 Записывает в IgnoreEdgePixels значение false
136 Записывает в UsePrecisionOffset значение false
137 Записывает в BilinearSamplingOffsetMode значение false
138 Записывает в DebugOutputEdgeMask значение false
139 Записывает в DebugOutputThreadIndex значение false
140 Записывает в DebugOutputWaveIndex значение false
141 Записывает в DepthBounds значение float2(0,1)
142 Записывает в UseEarlyOut значение false
```

<a id="sym-930885"></a>

## EarlyOutPixel

Shaders/Private/bend_sss_gpu.ush, строка 169 · function

```
bool EarlyOutPixel(struct DispatchParameters inParameters,int2 pixel_xy,float depth)
```

AST · строки 169–183

```
177 Ветка препроцессора — #if 0 // disabled to workaround compilation issues on some platforms
178   Операция — (void)pixel_xy
182 Возвращает depth >= inParameters.DepthBounds.y || depth <= inParameters.DepthBounds.x
```

<a id="sym-930886"></a>

## ComputeWavefrontExtents

Shaders/Private/bend_sss_gpu.ush, строка 187 · function

```
void ComputeWavefrontExtents(DispatchParameters inParameters,int3 inGroupID,uint inGroupThreadID,out float2 outDeltaXY,out float2 outPixelXY,out float outPixelDistance,out bool outMajorAxisX)
```

AST · строки 187–236

```
189 Объявляет — int2 xy = inGroupID.yz * WAVE_SIZE + inParameters.WaveOffset.xy;
192 Объявляет — float2 light_xy = floor(inParameters.LightCoordinate.xy) + 0.5;
193 Объявляет — float2 light_xy_fraction = inParameters.LightCoordinate.xy - light_xy;
194 Объявляет — bool reverse_direction = inParameters.LightCoordinate.w > 0.0f;
196 Объявляет — int2 sign_xy = sign(xy);
197 Объявляет — bool horizontal = abs(xy.x + sign_xy.y) < abs(xy.y - sign_xy.x);
199 Объявляет — int2 axis;
200 Записывает в axis.x значение horizontal ? (+sign_xy.y) : (0)
201 Записывает в axis.y значение horizontal ? (0) : (-sign_xy.x)
204 Записывает в xy значение axis * (int)inGroupID.x + xy
205 Объявляет — float2 xy_f = (float2)xy;
208 Объявляет — bool x_axis_major = abs(xy_f.x) > abs(xy_f.y);
209 Объявляет — float major_axis = x_axis_major ? xy_f.x : xy_f.y;
211 Объявляет — float major_axis_start = abs(major_axis);
212 Объявляет — float major_axis_end = abs(major_axis) - (float)WAVE_SIZE;
214 Объявляет — float ma_light_frac = x_axis_major ? light_xy_fraction.x : light_xy_fraction.y;
215 Записывает в ma_light_frac значение major_axis > 0 ? -ma_light_frac : ma_light_frac
218 Объявляет — float2 start_xy = xy_f + light_xy;
221 Объявляет — float2 end_xy = lerp(inParameters.LightCoordinate.xy, start_xy, (major_axis_end + ma_light_frac) / (major_axis_start + ma_light_frac));
224 Объявляет — float2 xy_delta = (start_xy - end_xy);
227 Объявляет — float thread_step = (float)(inGroupThreadID ^ (reverse_direction ? 0 : (WAVE_SIZE - 1)));
229 Объявляет — float2 pixel_xy = lerp(start_xy, end_xy, thread_step / (float)WAVE_SIZE);
230 Объявляет — float pixel_distance = major_axis_start - thread_step + ma_light_frac;
232 Записывает в outPixelXY значение pixel_xy
233 Записывает в outPixelDistance значение pixel_distance
234 Записывает в outDeltaXY значение xy_delta
235 Записывает в outMajorAxisX значение x_axis_major
```

<a id="sym-930887"></a>

## WriteScreenSpaceShadow

Shaders/Private/bend_sss_gpu.ush, строка 257 · function

```
void WriteScreenSpaceShadow(DispatchParameters inParameters,int3 inGroupID,int inGroupThreadID,out float outResult,out int2 outResultXY,out float2 outHitUV)
```

AST с фрагментами · строки 257–595

```
259 Записывает в outResult значение 0
260 Записывает в outResultXY значение 0
261 Записывает в outHitUV значение 0
263 Объявляет — float2 xy_delta;
264 Объявляет — float2 pixel_xy;
265 Объявляет — float pixel_distance;
266 Объявляет — bool x_axis_major;
268 Вызывает ComputeWavefrontExtents(inParameters, (int3)inGroupID, inGroupThreadID.x, xy_delta, pixel_xy, pixel_distance, x_axis_major)
271 Объявляет — float sampling_depth[READ_COUNT];
272 Объявляет — float shadowing_depth[READ_COUNT];
273 Объявляет — float depth_thickness_scale[READ_COUNT];
274 Объявляет — float sample_distance[READ_COUNT];
275 Ветка препроцессора — #if DEBUG_HIT_UV
276   Объявляет — float2 sample_uv[READ_COUNT];
279 Объявляет — const float direction = -inParameters.LightCoordinate.w;
280 Объявляет — const float z_sign = inParameters.NearDepthValue > inParameters.FarDepthValue ? -1 : +1;
282 Объявляет — const float2 start_xy = pixel_xy;
284 Объявляет — int i;
285 Объявляет — bool is_edge = false;
286 Объявляет — bool skip_pixel = false;
287 Объявляет — float2 write_xy = floor(pixel_xy);
289 Фрагмент с неоднозначным синтаксисом — [unroll]
289 Цикл — for (i = 0; i < READ_COUNT; i++)
293   Объявляет — float2 read_xy = floor(pixel_xy);
294   Объявляет — float minor_axis = x_axis_major ? pixel_xy.y : pixel_xy.x;
297   Объявляет — const float edge_skip = 1e20;
299   Объявляет — float2 depths;
300   Объявляет — float bilinear = frac(minor_axis) - 0.5;
302   Ветка препроцессора — #if USE_HALF_PIXEL_OFFSET
303     Обновляет read_xy операцией += с 0.5
306   Ветка препроцессора — #if USE_UV_PIXEL_BIAS
307     Объявляет — float bias = bilinear > 0 ? 1 : -1;
308     Объявляет — float2 offset_xy = float2(x_axis_major ? 0 : bias, x_axis_major ? bias : 0);
312     Записывает в depths.x значение inParameters.DepthTexture.SampleLevel(inParameters.PointBorderSampler, read_xy * inParameters.InvDepthTextureSize, 0).r
313     Записывает в depths.y значение inParameters.DepthTexture.SampleLevel(inParameters.PointBorderSampler, (read_xy + offset_xy) * inParameters.InvDepthTextureSize, 0).r
314     Ветка препроцессора — #else
315       Объявляет — int bias = bilinear > 0 ? 1 : -1;
316       Объявляет — int2 offset_xy = int2(x_axis_major ? 0 : bias, x_axis_major ? bias : 0);
318       Записывает в depths.x значение inParameters.DepthTexture.SampleLevel(inParameters.PointBorderSampler, read_xy * inParameters.InvDepthTextureSize, 0).r
319       Записывает в depths.y значение inParameters.DepthTexture.SampleLevel(inParameters.PointBorderSampler, read_xy * inParameters.InvDepthTextureSize, 0, offset_xy).r
323   Записывает в depth_thickness_scale[i] значение abs(inParameters.FarDepthValue - depths.x)
326   Объявляет — bool use_point_filter = abs(depths.x - depths.y) > depth_thickness_scale[i] * inParameters.BilinearThreshold;
329   Если (i == 0)
329     Записывает в is_edge значение use_point_filter
331   Если (inParameters.BilinearSamplingOffsetMode)
333     Записывает в bilinear значение use_point_filter ? 0 : bilinear
335     Записывает в sampling_depth[i] значение lerp(depths.x, depths.y, abs(bilinear))
336     Записывает в shadowing_depth[i] значение (inParameters.IgnoreEdgePixels && use_point_filter) ? edge_skip : sampling_depth[i]
338   Иначе
341     Записывает в sampling_depth[i] значение depths.x
343     Объявляет — float edge_depth = inParameters.IgnoreEdgePixels ? edge_skip : depths.x;
346     Объявляет — float shadow_depth = depths.x + abs(depths.x - depths.y) * z_sign;
349     Записывает в shadowing_depth[i] значение use_point_filter ? edge_depth : shadow_depth
353   Записывает в sample_distance[i] значение pixel_distance + (WAVE_SIZE * i) * direction
354   Ветка препроцессора — #if DEBUG_HIT_UV
355     Записывает в sample_uv[i] значение read_xy * inParameters.InvDepthTextureSize
359   Обновляет pixel_xy операцией += с xy_delta * direction
363 Если (inParameters.UseEarlyOut && (inParameters.DebugOutputWaveIndex == false && inParameters.DebugOutputThreadIndex == false && inParameters.DebugOutputEdgeMask == false))
367   Записывает в skip_pixel значение EarlyOutPixel(inParameters, (int2)write_xy, sampling_depth[0])
370   Объявляет — bool early_out = WaveActiveAnyTrue(!skip_pixel) == false;
373   Если (WaveGetLaneCount() == WAVE_SIZE)
377     Если (early_out == true)
378       Завершает вызов без значения
380   Иначе
384     Записывает в LdsEarlyOut значение true
386     Вызывает GroupMemoryBarrierWithGroupSync()
388     Фрагмент с неоднозначным синтаксисом — [branch]
388     Если (early_out == false)
389       Записывает в LdsEarlyOut значение false
391     Вызывает GroupMemoryBarrierWithGroupSync()
393     Фрагмент с неоднозначным синтаксисом — [branch]
393     Если (LdsEarlyOut)
394       Завершает вызов без значения
399 Фрагмент с неоднозначным синтаксисом — [unroll]
399 Цикл — for (i = 0; i < READ_COUNT; i++)
402   Объявляет — float stored_depth = (shadowing_depth[i] - inParameters.LightCoordinate.z) / sample_distance[i];
404   Если (i != 0)
408     Записывает в stored_depth значение sample_distance[i] > 0 ? stored_depth : 1e10
412   Объявляет — int idx = (i * WAVE_SIZE) + inGroupThreadID.x;
413   Записывает в DepthData[idx] значение stored_depth
414   Ветка препроцессора — #if DEBUG_HIT_UV
415     Записывает в UVData[idx] значение sample_uv[i]
420 Вызывает GroupMemoryBarrierWithGroupSync()
423 Если (skip_pixel)
424   Завершает вызов без значения
426 Объявляет — float start_depth = sampling_depth[0];
429 Если (inParameters.UsePrecisionOffset)
430   Записывает в start_depth значение lerp(start_depth, inParameters.FarDepthValue, -1.0 / 0xFFFF)
433 Записывает в start_depth значение (start_depth - inParameters.LightCoordinate.z) / sample_distance[0]
436 Объявляет — int sample_index = inGroupThreadID.x + 1;
438 Ветка препроцессора — #if TRACK_HIT_UV && PACKED_HIT_INDEX
439   Объявляет — uint4 shadow_value_packed = asuint(1.0f);
440   Объявляет — uint hard_shadow_packed = asuint(1.0f);
441   Ветка препроцессора — #else
442     Объявляет — float4 shadow_value = 1;
443     Объявляет — float hard_shadow = 1;
452 Объявляет — float depth_scale = min(sample_distance[0] + direction, 1.0 / inParameters.SurfaceThickness) * sample_distance[0] / depth_thickness_scale[0];
454 Записывает в start_depth значение start_depth * depth_scale - z_sign
456 Ветка препроцессора — #if TRACK_HIT_UV && !PACKED_HIT_INDEX
457   Объявляет — float hit_shadow = 1.0f;
458   Объявляет — int hit_index = 0;
459   Ветка препроцессора — #if DEBUG_HIT_UV
460     Объявляет — float2 hit_uv = 0.0f;
465 Фрагмент с неоднозначным синтаксисом — [unroll]
465 Цикл — for (i = 0; i < HARD_SHADOW_SAMPLES; i++)
467   Объявляет — float depth_delta = abs(start_depth - DepthData[sample_index + i] * depth_scale);
469   Ветка препроцессора — #if TRACK_HIT_UV && PACKED_HIT_INDEX
470     Объявляет — uint depth_delta_packed = (asuint(depth_delta) & 0xffffff80) | (i + 1);
471     Записывает в hard_shadow_packed значение min(hard_shadow_packed, depth_delta_packed)
472     Ветка препроцессора — #else
474       Записывает в hard_shadow значение min(hard_shadow, depth_delta)
477   Ветка препроцессора — #if TRACK_HIT_UV && !PACKED_HIT_INDEX
478     Если (depth_delta < hit_shadow)
480       Записывает в hit_shadow значение depth_delta
481       Записывает в hit_index значение i + 1
482       Ветка препроцессора — #if DEBUG_HIT_UV
483         Записывает в hit_uv значение UVData[sample_index + i]
491 Фрагмент с неоднозначным синтаксисом — [unroll]
491 Цикл — for (i = HARD_SHADOW_SAMPLES; i < SAMPLE_COUNT - FADE_OUT_SAMPLES; i++)
493   Объявляет — float depth_delta = abs(start_depth - DepthData[sample_index + i] * depth_scale);
495   Ветка препроцессора — #if TRACK_HIT_UV && PACKED_HIT_INDEX
496     Объявляет — uint depth_delta_packed = (asuint(depth_delta) & 0xffffff80) | (i + 1);
497     Записывает в shadow_value_packed[i & 3] значение min(shadow_value_packed[i & 3], depth_delta_packed)
498     Ветка препроцессора — #else
501       Записывает в shadow_value[i & 3] значение min(shadow_value[i & 3], depth_delta)
504   Ветка препроцессора — #if TRACK_HIT_UV && !PACKED_HIT_INDEX
505     Если (depth_delta < hit_shadow)
507       Записывает в hit_shadow значение depth_delta
508       Записывает в hit_index значение i + 1
509       Ветка препроцессора — #if DEBUG_HIT_UV
510         Записывает в hit_uv значение UVData[sample_index + i]
517 Фрагмент с неоднозначным синтаксисом — [unroll]
517 Цикл — for (i = SAMPLE_COUNT - FADE_OUT_SAMPLES; i < SAMPLE_COUNT; i++)
520   Объявляет — const float fade_out = (float)(i + 1 - (SAMPLE_COUNT - FADE_OUT_SAMPLES)) / (float)(FADE_OUT_SAMPLES + 1) * 0.75;
522   Объявляет — float depth_delta = abs(start_depth - DepthData[sample_index + i] * depth_scale) + fade_out;
524   Ветка препроцессора — #if TRACK_HIT_UV && PACKED_HIT_INDEX
525     Объявляет — uint depth_delta_packed = (asuint(depth_delta) & 0xffffff80) | (i + 1);
526     Записывает в shadow_value_packed[i & 3] значение min(shadow_value_packed[i & 3], depth_delta_packed)
527     Ветка препроцессора — #else
528       Записывает в shadow_value[i & 3] значение min(shadow_value[i & 3], depth_delta)
531   Ветка препроцессора — #if TRACK_HIT_UV && !PACKED_HIT_INDEX
532     Если (depth_delta < hit_shadow)
534       Записывает в hit_shadow значение depth_delta
535       Записывает в hit_index значение i + 1
536       Ветка препроцессора — #if DEBUG_HIT_UV
537         Записывает в hit_uv значение UVData[sample_index + i]
543 Ветка препроцессора — #if TRACK_HIT_UV && PACKED_HIT_INDEX
544   Объявляет — uint hit_index = hard_shadow_packed;
545   Записывает в hit_index значение min(hit_index, shadow_value_packed.x)
546   Записывает в hit_index значение min(hit_index, shadow_value_packed.y)
547   Записывает в hit_index значение min(hit_index, shadow_value_packed.z)
548   Записывает в hit_index значение min(hit_index, shadow_value_packed.w)
549   Обновляет hit_index операцией &= с 0x7f
551   Объявляет — float4 shadow_value = asfloat(shadow_value_packed);
552   Объявляет — float hard_shadow = asfloat(hard_shadow_packed);
558 Записывает в shadow_value значение saturate(shadow_value * (inParameters.ShadowContrast) + (1 - inParameters.ShadowContrast))
559 Записывает в hard_shadow значение saturate(hard_shadow * (inParameters.ShadowContrast) + (1 - inParameters.ShadowContrast))
561 Объявляет — float result = 0;
564 Записывает в result значение dot(shadow_value, 0.25)
567 Записывает в result значение min(hard_shadow, result)
571 Если (inParameters.DebugOutputEdgeMask)
572   Записывает в result значение is_edge ? 1 : 0
573 Если (inParameters.DebugOutputThreadIndex)
574   Записывает в result значение (inGroupThreadID / (float)WAVE_SIZE)
575 Если (inParameters.DebugOutputWaveIndex)
576   Записывает в result значение frac(inGroupID.x / (float)WAVE_SIZE)
578 Записывает в outResult значение result
579 Записывает в outResultXY значение (int2)write_xy
581 Ветка препроцессора — #if TRACK_HIT_UV
582   Объявляет — float2 hit_xy = floor(start_xy + hit_index * (xy_delta * direction) / WAVE_SIZE);
583   Ветка препроцессора — #if USE_HALF_PIXEL_OFFSET
584     Обновляет hit_xy операцией += с 0.5
586   Записывает в outHitUV значение hit_xy * inParameters.InvDepthTextureSize
588   Ветка препроцессора — #if DEBUG_HIT_UV
589     Записывает в outHitUV значение hit_uv
591   Ветка препроцессора — #else
592     Записывает в outHitUV значение 0.0f
```

<a id="sym-930888"></a>

## GetDescriptorRangeStartIndex

Shaders/Public/BindlessResources.ush, строка 111 · function

```
uint GetDescriptorRangeStartIndex(FDescriptorRange InDescriptorRange)
```

AST · строки 111–111

```
111 Возвращает InDescriptorRange.x
```

<a id="sym-930889"></a>

## GetDescriptorRangeCount

Shaders/Public/BindlessResources.ush, строка 112 · function

```
uint GetDescriptorRangeCount(FDescriptorRange InDescriptorRange)
```

AST · строки 112–112

```
112 Возвращает InDescriptorRange.y
```

<a id="sym-930890"></a>

## GetCountFromResourceCollection

Shaders/Public/BindlessResources.ush, строка 131 · function

```
uint GetCountFromResourceCollection(FResourceCollection ResourceCollection)
```

Возвращает результат ResourceCollection.Load с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает ResourceCollection.Load(0)
```

<a id="sym-930891"></a>

## GetResourceIndexFromResourceCollection

Shaders/Public/BindlessResources.ush, строка 136 · function

```
uint GetResourceIndexFromResourceCollection(FResourceCollection ResourceCollection,uint CollectionIndex)
```

AST · строки 136–140

```
138 Объявляет — int Offset = (CollectionIndex + 1) * 4;
139 Возвращает ResourceCollection.Load(Offset)
```

<a id="sym-930892"></a>

## GetIndirectVirtualTextureUniform

Shaders/Public/IndirectVirtualTextureCommon.ush, строка 17 · function

```
FIndirectVirtualTextureUniform GetIndirectVirtualTextureUniform(uint4 MaterialTextureCollectionPackedUniforms0,uint4 MaterialTextureCollectionPackedUniforms1,uint4 MaterialTextureCollectionPackedUniforms2,uint4 MaterialTextureCollectionPackedUniforms3)
```

AST · строки 17–28

```
20 Объявляет — FIndirectVirtualTextureUniform Out = (FIndirectVirtualTextureUniform)0;
21 Ветка препроцессора — #if TEXTURE_COLLECTION_PACKED_UNIFORMS
22   Записывает в Out.UniformCountSub1 значение MaterialTextureCollectionPackedUniforms0.w
23   Записывает в Out.PackedPageTableUniform[0] значение MaterialTextureCollectionPackedUniforms1
24   Записывает в Out.PackedPageTableUniform[1] значение MaterialTextureCollectionPackedUniforms2
25   Записывает в Out.PackedUniform значение MaterialTextureCollectionPackedUniforms3
27 Возвращает Out
```

<a id="sym-930893"></a>

## GetIndirectVirtualTextureCount

Shaders/Public/IndirectVirtualTextureCommon.ush, строка 30 · function

```
uint GetIndirectVirtualTextureCount(in FIndirectVirtualTextureUniform Uniform)
```

AST · строки 30–33

```
32 Возвращает Uniform.UniformCountSub1 + 1
```

<a id="sym-930894"></a>

## LoadIndirectVirtualTexture

Shaders/Public/IndirectVirtualTextureCommon.ush, строка 35 · function

```
FIndirectVirtualTextureEntry LoadIndirectVirtualTexture(in FIndirectVirtualTexture Collection,in FIndirectVirtualTextureUniform Uniform,uint CollectionIndex)
```

AST · строки 35–42

```
37 Записывает в CollectionIndex значение min(Uniform.UniformCountSub1, CollectionIndex)
39 Объявляет — FIndirectVirtualTextureEntry Out = (FIndirectVirtualTextureEntry)0;
40 Записывает в Out.PackedCoordinateAndSize значение Collection[CollectionIndex]
41 Возвращает Out
```

<a id="sym-930895"></a>

## UnpackIndirectVirtualTexture

Shaders/Public/IndirectVirtualTextureCommon.ush, строка 44 · function

```
FIndirectVirtualTextureInfo UnpackIndirectVirtualTexture(in FIndirectVirtualTextureEntry Entry)
```

AST · строки 44–53

```
46 Объявляет — FIndirectVirtualTextureInfo Out = (FIndirectVirtualTextureInfo)0;
47 Записывает в Out.BlockX значение Entry.PackedCoordinateAndSize.x & 0xFFFF
48 Записывает в Out.BlockY значение Entry.PackedCoordinateAndSize.x >> 16
49 Записывает в Out.BlockWidth значение Entry.PackedCoordinateAndSize.y & 0xFFF
50 Записывает в Out.BlockHeight значение (Entry.PackedCoordinateAndSize.y >> 12) & 0xFFF
51 Записывает в Out.MaxLevel значение Entry.PackedCoordinateAndSize.y >> 24
52 Возвращает Out
```

<a id="sym-930896"></a>

## UnpackIndirectVirtualTexturePageTableUniform

Shaders/Public/IndirectVirtualTextureCommon.ush, строка 55 · function

```
VTPageTableUniform UnpackIndirectVirtualTexturePageTableUniform(in FIndirectVirtualTextureEntry Entry,uint4 A,uint4 B)
```

AST · строки 55–74

```
57 Объявляет — VTPageTableUniform Out = VTPageTableUniform_Unpack(A, B);
59 Объявляет — FIndirectVirtualTextureInfo Info = UnpackIndirectVirtualTexture(Entry);
64 Записывает в Out.MaxLevel значение Info.MaxLevel
69 Записывает в Out.SizeInPages значение uint2(Info.BlockWidth, Info.BlockHeight)
70 Обновляет Out.XOffsetInPages операцией += с Info.BlockX
71 Обновляет Out.YOffsetInPages операцией += с Info.BlockY
73 Возвращает Out
```

<a id="sym-930897"></a>

## not

Shaders/Public/LaneVectorization.ush, строка 31 · function

```
bool not(bool x)
```

Возвращает результат применения оператора ! к x.

AST · строки 31–34

```
33 Возвращает !x
```

<a id="sym-930898"></a>

## not

Shaders/Public/LaneVectorization.ush, строка 36 · function

```
bool2 not(bool2 x)
```

Возвращает результат применения оператора ! к x.

AST · строки 36–39

```
38 Возвращает !x
```

<a id="sym-930899"></a>

## not

Shaders/Public/LaneVectorization.ush, строка 41 · function

```
bool3 not(bool3 x)
```

Возвращает результат применения оператора ! к x.

AST · строки 41–44

```
43 Возвращает !x
```

<a id="sym-930900"></a>

## not

Shaders/Public/LaneVectorization.ush, строка 46 · function

```
bool4 not(bool4 x)
```

Возвращает результат применения оператора ! к x.

AST · строки 46–49

```
48 Возвращает !x
```

<a id="sym-930901"></a>

## bit_not

Shaders/Public/LaneVectorization.ush, строка 51 · function

```
uint bit_not(uint x)
```

AST · строки 51–54

```
53 Возвращает ~x
```

<a id="sym-930902"></a>

## bit_not

Shaders/Public/LaneVectorization.ush, строка 56 · function

```
uint2 bit_not(uint2 x)
```

AST · строки 56–59

```
58 Возвращает ~x
```

<a id="sym-930903"></a>

## bit_not

Shaders/Public/LaneVectorization.ush, строка 63 · function

```
uint16_t bit_not(uint16_t x)
```

AST · строки 63–66

```
65 Возвращает ~x
```

<a id="sym-930904"></a>

## bit_not

Shaders/Public/LaneVectorization.ush, строка 68 · function

```
uint16_t2 bit_not(uint16_t2 x)
```

AST · строки 68–71

```
70 Возвращает ~x
```

<a id="sym-930905"></a>

## v_pack_b32_b16

Shaders/Public/LaneVectorization.ush, строка 74 · function

```
bool2 v_pack_b32_b16(bool a,bool b)
```

Возвращает результат bool2 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает bool2(a, b)
```

<a id="sym-930906"></a>

## v_pack_b32_b16

Shaders/Public/LaneVectorization.ush, строка 79 · function

```
float2 v_pack_b32_b16(float a,float b)
```

Возвращает результат float2 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает float2(a, b)
```

<a id="sym-930907"></a>

## v_pack_b32_b16

Shaders/Public/LaneVectorization.ush, строка 84 · function

```
uint2 v_pack_b32_b16(uint a,uint b)
```

Возвращает результат uint2 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает uint2(a, b)
```

<a id="sym-930908"></a>

## v_pack_b32_b16

Shaders/Public/LaneVectorization.ush, строка 89 · function

```
int2 v_pack_b32_b16(int a,int b)
```

Возвращает результат int2 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает int2(a, b)
```

<a id="sym-930909"></a>

## fast_sign

Shaders/Public/LaneVectorization.ush, строка 94 · function

```
float fast_sign(float x)
```

AST · строки 94–97

```
96 Возвращает clamp(x * asfloat(0x7f7fffff), float(-1.0), float(1.0))
```

<a id="sym-930910"></a>

## fast_sign

Shaders/Public/LaneVectorization.ush, строка 99 · function

```
float2 fast_sign(float2 x)
```

AST · строки 99–102

```
101 Возвращает clamp(x * asfloat(0x7f7fffff), float(-1.0), float(1.0))
```

<a id="sym-930911"></a>

## fast_sign

Shaders/Public/LaneVectorization.ush, строка 106 · function

```
half fast_sign(half x)
```

AST · строки 106–109

```
108 Возвращает clamp(x * asfloat16(uint16_t(0x7bff)), half(-1.0), half(1.0))
```

<a id="sym-930912"></a>

## fast_sign

Shaders/Public/LaneVectorization.ush, строка 111 · function

```
half2 fast_sign(half2 x)
```

AST · строки 111–114

```
113 Возвращает clamp(x * asfloat16(uint16_t(0x7bff)), half(-1.0), half(1.0))
```

<a id="sym-930913"></a>

## bit_and

Shaders/Public/LaneVectorization.ush, строка 118 · function

```
uint bit_and(uint a,uint b)
```

AST · строки 118–121

```
120 Возвращает a & b
```

<a id="sym-930914"></a>

## bit_and

Shaders/Public/LaneVectorization.ush, строка 123 · function

```
uint2 bit_and(uint2 a,uint2 b)
```

AST · строки 123–126

```
125 Возвращает a & b
```

<a id="sym-930915"></a>

## bit_or

Shaders/Public/LaneVectorization.ush, строка 128 · function

```
uint bit_or(uint a,uint b)
```

AST · строки 128–131

```
130 Возвращает a | b
```

<a id="sym-930916"></a>

## bit_or

Shaders/Public/LaneVectorization.ush, строка 133 · function

```
uint2 bit_or(uint2 a,uint2 b)
```

AST · строки 133–136

```
135 Возвращает a | b
```

<a id="sym-930917"></a>

## bit_and

Shaders/Public/LaneVectorization.ush, строка 140 · function

```
uint16_t bit_and(uint16_t a,uint16_t b)
```

AST · строки 140–143

```
142 Возвращает a & b
```

<a id="sym-930918"></a>

## bit_and

Shaders/Public/LaneVectorization.ush, строка 145 · function

```
uint16_t2 bit_and(uint16_t2 a,uint16_t2 b)
```

AST · строки 145–148

```
147 Возвращает a & b
```

<a id="sym-930919"></a>

## bit_or

Shaders/Public/LaneVectorization.ush, строка 150 · function

```
uint16_t bit_or(uint16_t a,uint16_t b)
```

AST · строки 150–153

```
152 Возвращает a | b
```

<a id="sym-930920"></a>

## bit_or

Shaders/Public/LaneVectorization.ush, строка 155 · function

```
uint16_t2 bit_or(uint16_t2 a,uint16_t2 b)
```

AST · строки 155–158

```
157 Возвращает a | b
```

<a id="sym-930921"></a>

## bit_shift_left

Shaders/Public/LaneVectorization.ush, строка 162 · function

```
uint bit_shift_left(uint a,uint b)
```

AST · строки 162–165

```
164 Возвращает a << b
```

<a id="sym-930922"></a>

## bit_shift_left

Shaders/Public/LaneVectorization.ush, строка 167 · function

```
uint2 bit_shift_left(uint2 a,uint2 b)
```

AST · строки 167–170

```
169 Возвращает a << b
```

<a id="sym-930923"></a>

## bit_shift_right

Shaders/Public/LaneVectorization.ush, строка 172 · function

```
uint bit_shift_right(uint a,uint b)
```

AST · строки 172–175

```
174 Возвращает a >> b
```

<a id="sym-930924"></a>

## bit_shift_right

Shaders/Public/LaneVectorization.ush, строка 177 · function

```
uint2 bit_shift_right(uint2 a,uint2 b)
```

AST · строки 177–180

```
179 Возвращает a >> b
```

<a id="sym-930925"></a>

## bit_shift_left

Shaders/Public/LaneVectorization.ush, строка 184 · function

```
uint16_t bit_shift_left(uint16_t a,uint16_t b)
```

AST · строки 184–187

```
186 Возвращает a << b
```

<a id="sym-930926"></a>

## bit_shift_left

Shaders/Public/LaneVectorization.ush, строка 189 · function

```
uint16_t2 bit_shift_left(uint16_t2 a,uint16_t2 b)
```

AST · строки 189–192

```
191 Возвращает a << b
```

<a id="sym-930927"></a>

## bit_shift_right

Shaders/Public/LaneVectorization.ush, строка 194 · function

```
uint16_t bit_shift_right(uint16_t a,uint16_t b)
```

AST · строки 194–197

```
196 Возвращает a >> b
```

<a id="sym-930928"></a>

## bit_shift_right

Shaders/Public/LaneVectorization.ush, строка 199 · function

```
uint16_t2 bit_shift_right(uint16_t2 a,uint16_t2 b)
```

AST · строки 199–202

```
201 Возвращает a >> b
```

<a id="sym-930929"></a>

## PackRegistersTightly

Shaders/Public/LaneVectorization.ush, строка 209 · function

```
bool PackRegistersTightly(bool v)
```

AST · строки 209–212

```
211 Возвращает v
```

<a id="sym-930930"></a>

## PackRegistersTightly

Shaders/Public/LaneVectorization.ush, строка 214 · function

```
bool2 PackRegistersTightly(bool2 v)
```

AST · строки 214–217

```
216 Возвращает v
```

<a id="sym-930931"></a>

## PackRegistersTightly

Shaders/Public/LaneVectorization.ush, строка 219 · function

```
bool3 PackRegistersTightly(bool3 v)
```

AST · строки 219–222

```
221 Возвращает v
```

<a id="sym-930932"></a>

## PackRegistersTightly

Shaders/Public/LaneVectorization.ush, строка 224 · function

```
bool4 PackRegistersTightly(bool4 v)
```

AST · строки 224–227

```
226 Возвращает v
```

<a id="sym-930933"></a>

## PackRegistersTightly

Shaders/Public/LaneVectorization.ush, строка 229 · function

```
float PackRegistersTightly(float v)
```

AST · строки 229–232

```
231 Возвращает v
```

<a id="sym-930934"></a>

## PackRegistersTightly

Shaders/Public/LaneVectorization.ush, строка 234 · function

```
float2 PackRegistersTightly(float2 v)
```

AST · строки 234–237

```
236 Возвращает v
```

<a id="sym-930935"></a>

## PackRegistersTightly

Shaders/Public/LaneVectorization.ush, строка 239 · function

```
float3 PackRegistersTightly(float3 v)
```

AST · строки 239–242

```
241 Возвращает v
```

<a id="sym-930936"></a>

## PackRegistersTightly

Shaders/Public/LaneVectorization.ush, строка 244 · function

```
float4 PackRegistersTightly(float4 v)
```

AST · строки 244–247

```
246 Возвращает v
```

<a id="sym-930937"></a>

## PackRegistersTightly

Shaders/Public/LaneVectorization.ush, строка 249 · function

```
uint PackRegistersTightly(uint v)
```

AST · строки 249–252

```
251 Возвращает v
```

<a id="sym-930938"></a>

## PackRegistersTightly

Shaders/Public/LaneVectorization.ush, строка 254 · function

```
uint2 PackRegistersTightly(uint2 v)
```

AST · строки 254–257

```
256 Возвращает v
```

<a id="sym-930939"></a>

## PackRegistersTightly

Shaders/Public/LaneVectorization.ush, строка 259 · function

```
uint3 PackRegistersTightly(uint3 v)
```

AST · строки 259–262

```
261 Возвращает v
```

<a id="sym-930940"></a>

## PackRegistersTightly

Shaders/Public/LaneVectorization.ush, строка 264 · function

```
uint4 PackRegistersTightly(uint4 v)
```

AST · строки 264–267

```
266 Возвращает v
```

<a id="sym-930941"></a>

## PackRegistersTightly

Shaders/Public/LaneVectorization.ush, строка 269 · function

```
int PackRegistersTightly(int v)
```

AST · строки 269–272

```
271 Возвращает v
```

<a id="sym-930942"></a>

## PackRegistersTightly

Shaders/Public/LaneVectorization.ush, строка 274 · function

```
int2 PackRegistersTightly(int2 v)
```

AST · строки 274–277

```
276 Возвращает v
```

<a id="sym-930943"></a>

## PackRegistersTightly

Shaders/Public/LaneVectorization.ush, строка 279 · function

```
int3 PackRegistersTightly(int3 v)
```

AST · строки 279–282

```
281 Возвращает v
```

<a id="sym-930944"></a>

## PackRegistersTightly

Shaders/Public/LaneVectorization.ush, строка 284 · function

```
int4 PackRegistersTightly(int4 v)
```

AST · строки 284–287

```
286 Возвращает v
```

<a id="sym-930945"></a>

## PackRegistersTightly

Shaders/Public/LaneVectorization.ush, строка 292 · function

```
half PackRegistersTightly(half v)
```

AST · строки 292–295

```
294 Возвращает v
```

<a id="sym-930946"></a>

## PackRegistersTightly

Shaders/Public/LaneVectorization.ush, строка 297 · function

```
half2 PackRegistersTightly(half2 v)
```

Возвращает результат v_pack_b32_b16 с аргументами v.x, v.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–300

```
299 Возвращает v_pack_b32_b16(v.x, v.y)
```

<a id="sym-930947"></a>

## PackRegistersTightly

Shaders/Public/LaneVectorization.ush, строка 302 · function

```
half3 PackRegistersTightly(half3 v)
```

AST · строки 302–305

```
304 Возвращает half3(v_pack_b32_b16(v.x, v.y), v.z)
```

<a id="sym-930948"></a>

## PackRegistersTightly

Shaders/Public/LaneVectorization.ush, строка 307 · function

```
half4 PackRegistersTightly(half4 v)
```

AST · строки 307–310

```
309 Возвращает half4(v_pack_b32_b16(v.x, v.y), v_pack_b32_b16(v.z, v.w))
```

<a id="sym-930949"></a>

## PackRegistersTightly

Shaders/Public/LaneVectorization.ush, строка 312 · function

```
uint16_t PackRegistersTightly(uint16_t v)
```

AST · строки 312–315

```
314 Возвращает v
```

<a id="sym-930950"></a>

## PackRegistersTightly

Shaders/Public/LaneVectorization.ush, строка 317 · function

```
uint16_t2 PackRegistersTightly(uint16_t2 v)
```

Возвращает результат v_pack_b32_b16 с аргументами v.x, v.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–320

```
319 Возвращает v_pack_b32_b16(v.x, v.y)
```

<a id="sym-930951"></a>

## PackRegistersTightly

Shaders/Public/LaneVectorization.ush, строка 322 · function

```
uint16_t3 PackRegistersTightly(uint16_t3 v)
```

AST · строки 322–325

```
324 Возвращает uint16_t3(v_pack_b32_b16(v.x, v.y), v.z)
```

<a id="sym-930952"></a>

## PackRegistersTightly

Shaders/Public/LaneVectorization.ush, строка 327 · function

```
uint16_t4 PackRegistersTightly(uint16_t4 v)
```

AST · строки 327–330

```
329 Возвращает uint16_t4(v_pack_b32_b16(v.x, v.y), v_pack_b32_b16(v.z, v.w))
```

<a id="sym-930953"></a>

## PackRegistersTightly

Shaders/Public/LaneVectorization.ush, строка 332 · function

```
int16_t PackRegistersTightly(int16_t v)
```

AST · строки 332–335

```
334 Возвращает v
```

<a id="sym-930954"></a>

## PackRegistersTightly

Shaders/Public/LaneVectorization.ush, строка 337 · function

```
int16_t2 PackRegistersTightly(int16_t2 v)
```

Возвращает результат v_pack_b32_b16 с аргументами v.x, v.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–340

```
339 Возвращает v_pack_b32_b16(v.x, v.y)
```

<a id="sym-930955"></a>

## PackRegistersTightly

Shaders/Public/LaneVectorization.ush, строка 342 · function

```
int16_t3 PackRegistersTightly(int16_t3 v)
```

AST · строки 342–345

```
344 Возвращает int16_t3(v_pack_b32_b16(v.x, v.y), v.z)
```

<a id="sym-930956"></a>

## PackRegistersTightly

Shaders/Public/LaneVectorization.ush, строка 347 · function

```
int16_t4 PackRegistersTightly(int16_t4 v)
```

AST · строки 347–350

```
349 Возвращает int16_t4(v_pack_b32_b16(v.x, v.y), v_pack_b32_b16(v.z, v.w))
```

<a id="sym-930957"></a>

## PackVectorToDwords

Shaders/Public/LaneVectorization.ush, строка 365 · function

```
void PackVectorToDwords(uint V,out uint DW[1])
```

AST · строки 365–368

```
367 Записывает в DW[0] значение V
```

<a id="sym-930958"></a>

## PackVectorToDwords

Shaders/Public/LaneVectorization.ush, строка 370 · function

```
void PackVectorToDwords(uint2 V,out uint DW[2])
```

AST · строки 370–374

```
372 Записывает в DW[0] значение V.x
373 Записывает в DW[1] значение V.y
```

<a id="sym-930959"></a>

## PackVectorToDwords

Shaders/Public/LaneVectorization.ush, строка 376 · function

```
void PackVectorToDwords(uint3 V,out uint DW[3])
```

AST · строки 376–381

```
378 Записывает в DW[0] значение V.x
379 Записывает в DW[1] значение V.y
380 Записывает в DW[2] значение V.z
```

<a id="sym-930960"></a>

## PackVectorToDwords

Shaders/Public/LaneVectorization.ush, строка 383 · function

```
void PackVectorToDwords(uint4 V,out uint DW[4])
```

AST · строки 383–389

```
385 Записывает в DW[0] значение V.x
386 Записывает в DW[1] значение V.y
387 Записывает в DW[2] значение V.z
388 Записывает в DW[3] значение V.w
```

<a id="sym-930961"></a>

## UnpackDwordsToVector

Shaders/Public/LaneVectorization.ush, строка 391 · function

```
void UnpackDwordsToVector(uint DW[1],out uint V)
```

AST · строки 391–394

```
393 Записывает в V значение DW[0]
```

<a id="sym-930962"></a>

## UnpackDwordsToVector

Shaders/Public/LaneVectorization.ush, строка 396 · function

```
void UnpackDwordsToVector(uint DW[2],out uint2 V)
```

AST · строки 396–400

```
398 Записывает в V.x значение DW[0]
399 Записывает в V.y значение DW[1]
```

<a id="sym-930963"></a>

## UnpackDwordsToVector

Shaders/Public/LaneVectorization.ush, строка 402 · function

```
void UnpackDwordsToVector(uint DW[3],out uint3 V)
```

AST · строки 402–407

```
404 Записывает в V.x значение DW[0]
405 Записывает в V.y значение DW[1]
406 Записывает в V.z значение DW[2]
```

<a id="sym-930964"></a>

## UnpackDwordsToVector

Shaders/Public/LaneVectorization.ush, строка 409 · function

```
void UnpackDwordsToVector(uint DW[4],out uint4 V)
```

AST · строки 409–415

```
411 Записывает в V.x значение DW[0]
412 Записывает в V.y значение DW[1]
413 Записывает в V.z значение DW[2]
414 Записывает в V.w значение DW[3]
```

<a id="sym-930965"></a>

## PackVectorToDwords

Shaders/Public/LaneVectorization.ush, строка 418 · function

```
void PackVectorToDwords(float V,out uint DW[1])
```

AST · строки 418–421

```
420 Записывает в DW[0] значение asuint(V)
```

<a id="sym-930966"></a>

## PackVectorToDwords

Shaders/Public/LaneVectorization.ush, строка 423 · function

```
void PackVectorToDwords(float2 V,out uint DW[2])
```

AST · строки 423–427

```
425 Записывает в DW[0] значение asuint(V.x)
426 Записывает в DW[1] значение asuint(V.y)
```

<a id="sym-930967"></a>

## PackVectorToDwords

Shaders/Public/LaneVectorization.ush, строка 429 · function

```
void PackVectorToDwords(float3 V,out uint DW[3])
```

AST · строки 429–434

```
431 Записывает в DW[0] значение asuint(V.x)
432 Записывает в DW[1] значение asuint(V.y)
433 Записывает в DW[2] значение asuint(V.z)
```

<a id="sym-930968"></a>

## PackVectorToDwords

Shaders/Public/LaneVectorization.ush, строка 436 · function

```
void PackVectorToDwords(float4 V,out uint DW[4])
```

AST · строки 436–442

```
438 Записывает в DW[0] значение asuint(V.x)
439 Записывает в DW[1] значение asuint(V.y)
440 Записывает в DW[2] значение asuint(V.z)
441 Записывает в DW[3] значение asuint(V.w)
```

<a id="sym-930969"></a>

## UnpackDwordsToVector

Shaders/Public/LaneVectorization.ush, строка 444 · function

```
void UnpackDwordsToVector(uint DW[1],out float V)
```

AST · строки 444–447

```
446 Записывает в V значение asfloat(DW[0])
```

<a id="sym-930970"></a>

## UnpackDwordsToVector

Shaders/Public/LaneVectorization.ush, строка 449 · function

```
void UnpackDwordsToVector(uint DW[2],out float2 V)
```

AST · строки 449–453

```
451 Записывает в V.x значение asfloat(DW[0])
452 Записывает в V.y значение asfloat(DW[1])
```

<a id="sym-930971"></a>

## UnpackDwordsToVector

Shaders/Public/LaneVectorization.ush, строка 455 · function

```
void UnpackDwordsToVector(uint DW[3],out float3 V)
```

AST · строки 455–460

```
457 Записывает в V.x значение asfloat(DW[0])
458 Записывает в V.y значение asfloat(DW[1])
459 Записывает в V.z значение asfloat(DW[2])
```

<a id="sym-930972"></a>

## UnpackDwordsToVector

Shaders/Public/LaneVectorization.ush, строка 462 · function

```
void UnpackDwordsToVector(uint DW[4],out float4 V)
```

AST · строки 462–468

```
464 Записывает в V.x значение asfloat(DW[0])
465 Записывает в V.y значение asfloat(DW[1])
466 Записывает в V.z значение asfloat(DW[2])
467 Записывает в V.w значение asfloat(DW[3])
```

<a id="sym-930973"></a>

## PackVectorToDwords

Shaders/Public/LaneVectorization.ush, строка 475 · function

```
void PackVectorToDwords(uint16_t V,out uint DW[1])
```

AST · строки 475–478

```
477 Записывает в DW[0] значение uint(V)
```

<a id="sym-930974"></a>

## PackVectorToDwords

Shaders/Public/LaneVectorization.ush, строка 480 · function

```
void PackVectorToDwords(uint16_t2 V,out uint DW[1])
```

AST · строки 480–483

```
482 Записывает в DW[0] значение bit_cast_uint(V.xy)
```

<a id="sym-930975"></a>

## PackVectorToDwords

Shaders/Public/LaneVectorization.ush, строка 485 · function

```
void PackVectorToDwords(uint16_t3 V,out uint DW[2])
```

AST · строки 485–489

```
487 Записывает в DW[0] значение bit_cast_uint(V.xy)
488 Записывает в DW[1] значение uint(V.z)
```

<a id="sym-930976"></a>

## PackVectorToDwords

Shaders/Public/LaneVectorization.ush, строка 491 · function

```
void PackVectorToDwords(uint16_t4 V,out uint DW[2])
```

AST · строки 491–495

```
493 Записывает в DW[0] значение bit_cast_uint(V.xy)
494 Записывает в DW[1] значение bit_cast_uint(V.zw)
```

<a id="sym-930977"></a>

## UnpackDwordsToVector

Shaders/Public/LaneVectorization.ush, строка 497 · function

```
void UnpackDwordsToVector(uint DW[1],out uint16_t V)
```

AST · строки 497–500

```
499 Записывает в V значение uint16_t(DW[0])
```

<a id="sym-930978"></a>

## UnpackDwordsToVector

Shaders/Public/LaneVectorization.ush, строка 502 · function

```
void UnpackDwordsToVector(uint DW[1],out uint16_t2 V)
```

AST · строки 502–505

```
504 Записывает в V.xy значение bit_cast_uint16_t2(DW[0])
```

<a id="sym-930979"></a>

## UnpackDwordsToVector

Shaders/Public/LaneVectorization.ush, строка 507 · function

```
void UnpackDwordsToVector(uint DW[2],out uint16_t3 V)
```

AST · строки 507–511

```
509 Записывает в V.xy значение bit_cast_uint16_t2(DW[0])
510 Записывает в V.z значение uint16_t(DW[1])
```

<a id="sym-930980"></a>

## UnpackDwordsToVector

Shaders/Public/LaneVectorization.ush, строка 513 · function

```
void UnpackDwordsToVector(uint DW[2],out uint16_t4 V)
```

AST · строки 513–517

```
515 Записывает в V.xy значение bit_cast_uint16_t2(DW[0])
516 Записывает в V.zw значение bit_cast_uint16_t2(DW[1])
```

<a id="sym-930981"></a>

## PackVectorToDwords

Shaders/Public/LaneVectorization.ush, строка 522 · function

```
void PackVectorToDwords(uint16_t V,out uint DW[1])
```

AST · строки 522–525

```
524 Записывает в DW[0] значение uint(V)
```

<a id="sym-930982"></a>

## PackVectorToDwords

Shaders/Public/LaneVectorization.ush, строка 527 · function

```
void PackVectorToDwords(uint16_t2 V,out uint DW[1])
```

AST · строки 527–530

```
529 Записывает в DW[0] значение uint(V.x) | (uint(V.y) << 16u)
```

<a id="sym-930983"></a>

## PackVectorToDwords

Shaders/Public/LaneVectorization.ush, строка 532 · function

```
void PackVectorToDwords(uint16_t3 V,out uint DW[2])
```

AST · строки 532–536

```
534 Записывает в DW[0] значение uint(V.x) | (uint(V.y) << 16u)
535 Записывает в DW[1] значение uint(V.z)
```

<a id="sym-930984"></a>

## PackVectorToDwords

Shaders/Public/LaneVectorization.ush, строка 538 · function

```
void PackVectorToDwords(uint16_t4 V,out uint DW[2])
```

AST · строки 538–542

```
540 Записывает в DW[0] значение uint(V.x) | (uint(V.y) << 16u)
541 Записывает в DW[1] значение uint(V.z) | (uint(V.w) << 16u)
```

<a id="sym-930985"></a>

## UnpackDwordsToVector

Shaders/Public/LaneVectorization.ush, строка 544 · function

```
void UnpackDwordsToVector(uint DW[1],out uint16_t V)
```

AST · строки 544–547

```
546 Записывает в V значение uint16_t(DW[0])
```

<a id="sym-930986"></a>

## UnpackDwordsToVector

Shaders/Public/LaneVectorization.ush, строка 549 · function

```
void UnpackDwordsToVector(uint DW[1],out uint16_t2 V)
```

AST · строки 549–553

```
551 Записывает в V.x значение uint16_t((DW[0] >> 0u) & 0xFFFFu)
552 Записывает в V.y значение uint16_t((DW[0] >> 16u) & 0xFFFFu)
```

<a id="sym-930987"></a>

## UnpackDwordsToVector

Shaders/Public/LaneVectorization.ush, строка 555 · function

```
void UnpackDwordsToVector(uint DW[2],out uint16_t3 V)
```

AST · строки 555–560

```
557 Записывает в V.x значение uint16_t((DW[0] >> 0u) & 0xFFFFu)
558 Записывает в V.y значение uint16_t((DW[0] >> 16u) & 0xFFFFu)
559 Записывает в V.z значение uint16_t((DW[1] >> 0u) & 0xFFFFu)
```

<a id="sym-930988"></a>

## UnpackDwordsToVector

Shaders/Public/LaneVectorization.ush, строка 562 · function

```
void UnpackDwordsToVector(uint DW[2],out uint16_t4 V)
```

AST · строки 562–568

```
564 Записывает в V.x значение uint16_t((DW[0] >> 0u) & 0xFFFFu)
565 Записывает в V.y значение uint16_t((DW[0] >> 16u) & 0xFFFFu)
566 Записывает в V.z значение uint16_t((DW[1] >> 0u) & 0xFFFFu)
567 Записывает в V.w значение uint16_t((DW[1] >> 16u) & 0xFFFFu)
```

<a id="sym-930989"></a>

## PackVectorToDwords

Shaders/Public/LaneVectorization.ush, строка 573 · function

```
void PackVectorToDwords(half V,out uint DW[1])
```

AST · строки 573–576

```
575 Вызывает PackVectorToDwords(asuint16(V), /* out */ DW)
```

<a id="sym-930990"></a>

## PackVectorToDwords

Shaders/Public/LaneVectorization.ush, строка 578 · function

```
void PackVectorToDwords(half2 V,out uint DW[1])
```

AST · строки 578–581

```
580 Вызывает PackVectorToDwords(uint16_t2(asuint16(V.x), asuint16(V.y)), /* out */ DW)
```

<a id="sym-930991"></a>

## PackVectorToDwords

Shaders/Public/LaneVectorization.ush, строка 583 · function

```
void PackVectorToDwords(half3 V,out uint DW[2])
```

AST · строки 583–586

```
585 Вызывает PackVectorToDwords(uint16_t3(asuint16(V.x), asuint16(V.y), asuint16(V.z)), /* out */ DW)
```

<a id="sym-930992"></a>

## PackVectorToDwords

Shaders/Public/LaneVectorization.ush, строка 588 · function

```
void PackVectorToDwords(half4 V,out uint DW[2])
```

AST · строки 588–591

```
590 Вызывает PackVectorToDwords(uint16_t4(asuint16(V.x), asuint16(V.y), asuint16(V.z), asuint16(V.w)), /* out */ DW)
```

<a id="sym-930993"></a>

## UnpackDwordsToVector

Shaders/Public/LaneVectorization.ush, строка 593 · function

```
void UnpackDwordsToVector(uint DW[1],out half V)
```

AST · строки 593–598

```
595 Объявляет — uint16_t UV;
596 Вызывает UnpackDwordsToVector(DW, /* out */ UV)
597 Записывает в V значение asfloat16(UV)
```

<a id="sym-930994"></a>

## UnpackDwordsToVector

Shaders/Public/LaneVectorization.ush, строка 600 · function

```
void UnpackDwordsToVector(uint DW[1],out half2 V)
```

AST · строки 600–606

```
602 Объявляет — uint16_t2 UV;
603 Вызывает UnpackDwordsToVector(DW, /* out */ UV)
604 Записывает в V.x значение asfloat16(UV.x)
605 Записывает в V.y значение asfloat16(UV.y)
```

<a id="sym-930995"></a>

## UnpackDwordsToVector

Shaders/Public/LaneVectorization.ush, строка 608 · function

```
void UnpackDwordsToVector(uint DW[2],out half3 V)
```

AST · строки 608–615

```
610 Объявляет — uint16_t3 UV;
611 Вызывает UnpackDwordsToVector(DW, /* out */ UV)
612 Записывает в V.x значение asfloat16(UV.x)
613 Записывает в V.y значение asfloat16(UV.y)
614 Записывает в V.z значение asfloat16(UV.z)
```

<a id="sym-930996"></a>

## UnpackDwordsToVector

Shaders/Public/LaneVectorization.ush, строка 617 · function

```
void UnpackDwordsToVector(uint DW[2],out half4 V)
```

AST · строки 617–625

```
619 Объявляет — uint16_t4 UV;
620 Вызывает UnpackDwordsToVector(DW, /* out */ UV)
621 Записывает в V.x значение asfloat16(UV.x)
622 Записывает в V.y значение asfloat16(UV.y)
623 Записывает в V.z значение asfloat16(UV.z)
624 Записывает в V.w значение asfloat16(UV.w)
```

<a id="sym-930997"></a>

## GetDW

Shaders/Public/LaneVectorization.ush, строка 632 · function

```
uint GetDW(uint DW[1],const uint Index)
```

Возвращает результат индексирования DW значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа DW.

AST · строки 632–635

```
634 Возвращает DW[Index]
```

<a id="sym-930998"></a>

## GetDW

Shaders/Public/LaneVectorization.ush, строка 637 · function

```
uint GetDW(uint DW[2],const uint Index)
```

Возвращает результат индексирования DW значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа DW.

AST · строки 637–640

```
639 Возвращает DW[Index]
```

<a id="sym-930999"></a>

## GetDW

Shaders/Public/LaneVectorization.ush, строка 642 · function

```
uint GetDW(uint DW[3],const uint Index)
```

Возвращает результат индексирования DW значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа DW.

AST · строки 642–645

```
644 Возвращает DW[Index]
```

<a id="sym-931000"></a>

## GetDW

Shaders/Public/LaneVectorization.ush, строка 647 · function

```
uint GetDW(uint DW[4],const uint Index)
```

Возвращает результат индексирования DW значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа DW.

AST · строки 647–650

```
649 Возвращает DW[Index]
```

